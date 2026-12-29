//! Prepare the authorized target and rebuild scattered sources before application.
use super::*;
use super::{
    install::{fail_install_before_destructive_write, InstallMedia},
    payload::*,
};

pub(super) fn prepare_target(
    mut session: InstallSession,
    media: InstallMedia,
    personal_file_plan: Option<lr_core::personal_files::PreservationPlan>,
) {
    let InstallMedia {
        mut image_path,
        mut exact_image_spans,
        chunked_image,
        locked_xp_source,
        xp_custom_sif,
    } = media;
    let InstallSession {
        ref tx,
        ref config,
        ref target_partition,
        expected_target,
        ref mut terminal_log,
        ref mut automation_failure_shutdown,
        ref mut full_disk_staging_cleanup,
        ref full_disk_layout_warnings,
        ref data_dir,
        ..
    } = session;
    macro_rules! fail_prewrite {
        ($code:literal, $message:expr) => {{
            fail_install_before_destructive_write(tx, session.authenticated_task, $code, $message);
            return;
        }};
    }
    // Step 1: 格式化分区
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::FormatPartition));
    // In-place target staging keeps the payload on the target itself, so the volume is never
    // formatted; a requested format becomes an in-place deletion of the old system instead.
    let format_target = config.format_partition
        && !config.in_place_target_staging
        && matches!(
            &config.custom_install_plan,
            lr_core::custom_install::CustomInstallPlan::ReinstallPartition
        );
    // 释放方式阶梯：先按容量规划选择最省事的方式；格式化路径下遇到“磁盘空间不足”时，
    // 重新格式化后依次换用更省空间的 WOF 紧凑文件重试。
    let mut apply_ladder: Vec<Option<lr_core::wimlib::CompactMode>> = vec![None];
    let personal_files_prepared = if let Some(plan) = personal_file_plan.as_ref() {
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在保留个人文件并快速删除旧系统..."
        )));
        if let Err(error) =
            DiskManager::verify_partition_volume_identity(target_partition, expected_target)
        {
            fail_prewrite!(
                "preservation_target",
                tr!(
                    "保留个人文件前目标分区物理身份已变化，安装已停止: {}",
                    error
                )
            );
        }
        if let Err(error) = cleanup_target_private_pe_residue(target_partition) {
            fail_prewrite!(
                "preservation_cleanup",
                tr!("清理目标分区上次任务遗留的 PE 文件失败: {}", error)
            );
        }
        match lr_core::personal_files::execute_personal_file_preservation(plan, || {
            log::warn!(
                "[PE INSTALL] irreversible boundary entered: personal files preserved and old-system deletion started; old-system rollback is disabled"
            );
        }) {
            Ok(report) => {
                log::info!(
                    "[PE PERSONAL FILES] complete: destination={} directories={} files={} bytes={} deleted_roots={} deleted_entries={} deleted_desktop_shortcuts={} unresolved_desktop_shortcuts={}",
                    report.preserved_root.display(),
                    report.preserved_directories,
                    report.preserved_files,
                    report.preserved_bytes,
                    report.deleted_roots,
                    report.deleted_entries,
                    report.deleted_desktop_shortcuts,
                    report.unresolved_desktop_shortcuts
                );
                true
            }
            Err(error) if error.stage == lr_core::personal_files::PreservationStage::Reversible => {
                fail_prewrite!(
                    "preservation_rolled_back",
                    tr!(
                        "保留个人文件失败，已恢复所有已移动目录且尚未删除旧系统: {}",
                        error
                    )
                );
            }
            Err(error) => {
                log::error!(
                    "[PE PERSONAL FILES] partial state stage={:?} destination={}: {:#}",
                    error.stage,
                    error.preserved_root.display(),
                    error
                );
                log::error!("event=install.failed phase=prepare_target code=preservation_partial");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "保留个人文件任务已进入部分完成状态，禁止自动回退；保留目录位于 {}。错误: {}",
                    error.preserved_root.display(),
                    error
                )));
                return;
            }
        }
    } else {
        false
    };
    if config.in_place_target_staging && config.format_partition && !personal_files_prepared {
        // Target-drive staging with a requested format: never format (that would erase the
        // staged image); delete the old system in place instead. LetRecovery_ directories,
        // including the staged data, are preserved by the deletion routine.
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在原地删除旧系统（保留已暂存的安装文件）..."
        )));
        if let Err(error) =
            DiskManager::verify_partition_volume_identity(target_partition, expected_target)
        {
            log::error!("event=install.failed phase=prepare_target code=in_place_binding");
            let _ = tx.send(WorkerMessage::Failed(tr!(
                "原地删除旧系统前目标分区物理身份已变化，安装已停止: {}",
                error
            )));
            return;
        }
        log::warn!(
            "[PE INSTALL] irreversible boundary entered: in-place old-system deletion started; old-system rollback is disabled"
        );
        match lr_core::personal_files::delete_old_system_in_place(std::path::Path::new(&format!(
            "{}\\",
            target_partition.trim_end_matches(['\\', '/'])
        ))) {
            Ok(report) => {
                log::info!(
                    "[PE INSTALL] 原地删除旧系统完成: roots={} entries={} 未能删除={}",
                    report.deleted_roots,
                    report.deleted_entries,
                    report.failures.len()
                );
                for failure in report.failures.iter().take(8) {
                    log::warn!("[PE INSTALL] 旧系统条目未能删除，将由镜像覆盖: {failure}");
                }
            }
            Err(error) => {
                log::error!("[PE INSTALL] 原地删除旧系统失败: {error:#}");
                log::error!(
                    "event=install.failed phase=prepare_target code=delete_previous_system"
                );
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "原地删除旧系统失败，安装已停止: {}",
                    error
                )));
                return;
            }
        }
    } else if format_target {
        if !config.is_gho && !config.is_xp_i386 && !chunked_image {
            let (plan, compact_supported) = plan_target_capacity(
                &image_path,
                config.volume_index,
                expected_target.extent_length_bytes,
            );
            use lr_core::apply_capacity::ApplyPlan;
            use lr_core::wimlib::CompactMode;
            apply_ladder = match plan {
                ApplyPlan::TooSmall { required_bytes } => {
                    fail_prewrite!("target_too_small", tr!(
                        "目标分区放不下这个镜像：展开后至少需要约 {} GB（已按压缩释放估算），目标分区只有 {} GB。请换一个更大的分区，或先扩大目标分区再安装。尚未格式化，原系统保持不变。",
                        lr_core::apply_capacity::gib(required_bytes),
                        lr_core::apply_capacity::gib(expected_target.extent_length_bytes)
                    ));
                }
                ApplyPlan::CompactXpress4k => {
                    vec![Some(CompactMode::Xpress4k), Some(CompactMode::Lzx)]
                }
                ApplyPlan::CompactLzx => vec![Some(CompactMode::Lzx)],
                ApplyPlan::Normal | ApplyPlan::Unknown if compact_supported => {
                    vec![None, Some(CompactMode::Xpress4k), Some(CompactMode::Lzx)]
                }
                ApplyPlan::Normal | ApplyPlan::Unknown => vec![None],
            };
            log::info!(
                "event=image.modes_planned count={} first={}",
                apply_ladder.len(),
                apply_ladder
                    .first()
                    .copied()
                    .flatten()
                    .map_or("normal", CompactMode::label)
            );
        }
        let _ = tx.send(WorkerMessage::SetStatus(tr!("正在格式化目标分区...")));
        // Point of no return. A failed format can already have destroyed file-system metadata, so
        // no later error path is allowed to restore the old OS, old boot state, or pre-write
        // session transaction. From here on we preserve diagnostics and report the actual failure.
        log::warn!(
            "[PE INSTALL] irreversible boundary entered: target format started; old-system rollback is disabled"
        );

        // 使用卷标参数（如果有配置的话）
        let volume_label = if config.volume_label.is_empty() {
            None
        } else {
            Some(config.volume_label.as_str())
        };

        match DiskManager::format_partition_with_label(
            target_partition,
            expected_target,
            volume_label,
        ) {
            Ok(_) => log::info!("分区格式化成功"),
            Err(e) => {
                log::error!("[PE安装] 格式化分区失败: {}", e);
                log::error!("event=install.failed phase=prepare_target code=format");
                let _ = tx.send(WorkerMessage::Failed(tr!("格式化分区失败: {}", e)));
                return;
            }
        }
        #[cfg(feature = "ci-automation")]
        if let Err(error) = crate::inject_ci_failure_after_target_format() {
            log::error!("[CI AUTOMATION] {error:#}");
            log::error!("event=install.failed phase=prepare_target code=ci_after_format");
            let _ = tx.send(WorkerMessage::Failed(tr!("安装故障注入: {}", error)));
            return;
        }
    } else {
        log::info!("[PE安装] 用户已关闭格式化目标分区，跳过格式化");
    }
    let _ = tx.send(WorkerMessage::SetProgress(100));

    if chunked_image {
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在把分散保存的镜像分块拼回目标分区..."
        )));
        match reassemble_chunked_image(&session.authenticated_task, target_partition, config, tx) {
            Ok(path) => {
                log::info!(
                    "[SCATTER] 镜像已在目标分区拼回，长度与 SHA-256 均与认证值一致: {}",
                    path.display()
                );
                image_path = path.to_string_lossy().into_owned();
                exact_image_spans = vec![path];
            }
            Err(error) => {
                log::error!("[SCATTER] 拼回镜像失败: {error:#}");
                log::error!("event=install.failed phase=reassemble code=image_join");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "拼回分散保存的镜像失败: {}",
                    error
                )));
                return;
            }
        }
        if crate::core::dism::requires_pe_image_verification(
            config.source_image_verified,
            config.is_gho,
            config.is_xp_i386,
        ) {
            let _ = tx.send(WorkerMessage::SetStatus(tr!(
                "正在校验拼回的系统镜像完整性（可能需要几分钟）..."
            )));
            if let Err(error) = Dism::new().verify_image(&image_path, None) {
                log::error!("[SCATTER] 拼回的镜像校验失败: {error}");
                log::error!("event=install.failed phase=reassemble code=verify_source");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "拼回的系统镜像校验失败，镜像可能已损坏: {}",
                    error
                )));
                return;
            }
        } else {
            log::info!("[SCATTER] 拼回镜像与正常端完整校验过的字节 SHA-256 一致，跳过重复校验");
        }
        if config.repair_boot {
            let staged_pca_compat = match crate::core::pca_preflight::staged_config(
                config,
                std::path::Path::new(data_dir),
            ) {
                Ok(staged) => staged,
                Err(error) => {
                    log::error!("event=install.failed phase=reassemble code=pca_configuration");
                    let _ = tx.send(WorkerMessage::Failed(tr!(
                        "读取启动签名兼容包配置失败: {}",
                        error
                    )));
                    return;
                }
            };
            match crate::core::pca_preflight::verify_before_disk_write(
                &image_path,
                config.volume_index,
                config.is_gho,
                config.is_xp,
                config.boot_mode != 2,
                config.boot_pca_mode,
                staged_pca_compat.as_ref(),
                std::path::Path::new(data_dir),
            ) {
                Ok(preflight) => {
                    session.boot = preflight;
                }
                Err(error) => {
                    log::error!("event=install.failed phase=reassemble code=pca_preflight");
                    let _ = tx.send(WorkerMessage::Failed(tr!(
                        "启动签名兼容性检查失败: {}",
                        error
                    )));
                    return;
                }
            }
        }
    }

    // Step 2: 释放镜像
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::ApplyImage));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("正在释放系统镜像...")));
    if config.is_xp_i386 {
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在准备 XP/2003 文本模式安装..."
        )));
        let locked = locked_xp_source
            .as_ref()
            .expect("XP source lock was checked before the irreversible boundary");
        if !format_target {
            if let Err(error) =
                DiskManager::verify_partition_volume_identity(target_partition, expected_target)
            {
                log::error!("event=install.failed phase=apply_xp code=target_binding");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "首次写入前目标分区物理身份已变化，安装已停止: {}",
                    error
                )));
                return;
            }
            log::warn!(
                "[PE INSTALL] irreversible boundary entered: first XP source write is about to start; old-system rollback is disabled"
            );
            if let Err(error) = cleanup_target_private_pe_residue(target_partition) {
                log::error!("event=install.failed phase=apply_xp code=residue_cleanup");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "清理目标分区上次任务遗留的 PE 文件失败: {}",
                    error
                )));
                return;
            }
        }
        match lr_core::xp_i386::install_from_i386_locked(
            locked,
            target_partition,
            &crate::utils::path::get_bin_dir(),
            xp_custom_sif.as_deref(),
        ) {
            Ok(log_output) => log::info!("[PE安装/XP文本模式] {log_output}"),
            Err(error) => {
                log::error!("event=install.failed phase=apply_xp code=copy");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "准备 XP/2003 文本模式安装失败: {}",
                    error
                )));
                return;
            }
        }
        // The locked XP source tree lives on the staging volume. Release every handle on it
        // before that volume is deleted by the cleanup below.
        drop(locked_xp_source);
        terminal_log.mark_target_system_available();
        let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::Cleanup));
        let mut completion_warnings = Vec::new();
        if !full_disk_layout_warnings.is_empty() {
            completion_warnings.push(tr!(
                "全盘重装时有可选的数据分区未能创建，对应空间保持未分配，可在新系统的磁盘管理中新建分区: {}",
                full_disk_layout_warnings.join("; ")
            ));
        }
        let mut cleanup_verified = true;
        session.authenticated_task.remove_scatter_payload();
        remove_reassembled_image(target_partition);
        let staging_hint = session.authenticated_task.data_volume_identity();
        let auto_staging = match session
            .authenticated_task
            .into_install_cleanup_authorization()
        {
            Ok(authorization) => authorization,
            Err(error) => {
                log::warn!(
                    "[PE INSTALL/XP TEXTMODE] installation succeeded but session cleanup could not finish: {error:#}"
                );
                cleanup_verified = false;
                completion_warnings.push(tr!(
                    "XP/2003 系统已安装完成，但本次会话清理未完成；请手动重启后处理残留临时文件: {}",
                    error
                ));
                None
            }
        };
        if let Some(authorization) = full_disk_staging_cleanup.take() {
            match crate::core::custom_install::cleanup_full_disk_staging(&authorization) {
                Ok(_) => {}
                Err(error) => {
                    log::warn!(
                        "[PE INSTALL/XP TEXTMODE] installation succeeded but full-disk staging cleanup failed: {error:#}"
                    );
                    cleanup_verified = false;
                    completion_warnings.push(tr!(
                        "XP/2003 系统已安装完成，但临时分区未能清理；请手动重启后处理: {}",
                        format!("{error:#}")
                    ));
                }
            }
        } else if let Some(authorization) = auto_staging {
            match DiskManager::cleanup_authenticated_auto_staging(
                &authorization,
                Some(staging_hint),
            ) {
                Ok(_) => {}
                Err(error) => {
                    log::warn!(
                        "[PE INSTALL/XP TEXTMODE] installation succeeded but authenticated staging cleanup failed: {error:#}"
                    );
                    cleanup_verified = false;
                    completion_warnings.push(tr!(
                        "XP/2003 系统已安装完成，但临时分区未能清理；请手动重启后处理: {}",
                        format!("{error:#}")
                    ));
                }
            }
        }
        let _ = tx.send(WorkerMessage::SetProgress(100));
        let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::Complete));
        super::finalize::complete_deployment(
            tx,
            config,
            terminal_log,
            automation_failure_shutdown,
            cleanup_verified,
            completion_warnings,
        );
        return;
    }

    super::apply::apply_system_image(
        session,
        image_path,
        exact_image_spans,
        format_target,
        personal_files_prepared,
        apply_ladder,
    );
}

/// 读取镜像元数据并按目标分区大小做容量规划。返回规划结果和镜像是否支持紧凑文件
/// （Windows 10 及以上）。
fn plan_target_capacity(
    image_path: &str,
    volume_index: u32,
    partition_bytes: u64,
) -> (lr_core::apply_capacity::ApplyPlan, bool) {
    let info = lr_core::wimlib::WimlibManager::new()
        .and_then(|manager| manager.get_image_info(image_path))
        .ok()
        .and_then(|images| images.into_iter().find(|image| image.index == volume_index));
    let Some(info) = info else {
        log::warn!("event=image.capacity_unavailable reason=metadata_unavailable");
        return (lr_core::apply_capacity::ApplyPlan::Unknown, false);
    };
    let expanded = info.size_bytes.saturating_sub(info.hard_link_bytes);
    let compact_supported = info
        .build
        .is_some_and(|build| build >= lr_core::apply_capacity::MIN_COMPACT_BUILD);
    let image_bytes = std::fs::metadata(image_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    let solid = image_path.to_ascii_lowercase().ends_with(".esd");
    let plan = lr_core::apply_capacity::plan(
        expanded,
        image_bytes,
        solid,
        partition_bytes,
        compact_supported,
    );
    use lr_core::apply_capacity::ApplyPlan;
    let decision = match plan {
        ApplyPlan::Normal => "normal",
        ApplyPlan::CompactXpress4k => "xpress4k",
        ApplyPlan::CompactLzx => "lzx",
        ApplyPlan::TooSmall { required_bytes } => {
            log::info!("event=image.capacity_required required_bytes={required_bytes}");
            "too_small"
        }
        ApplyPlan::Unknown => "unknown",
    };
    log::info!("event=image.capacity_planned expanded_bytes={expanded} image_bytes={image_bytes} target_bytes={partition_bytes} compact_supported={compact_supported} decision={decision}");
    (plan, compact_supported)
}
