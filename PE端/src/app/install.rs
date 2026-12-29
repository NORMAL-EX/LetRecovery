//! Validated inputs move together, keeping their handles alive until cleanup.
use super::payload::reassembled_image_path;
use super::*;
use crate::core::config::{AuthenticatedOperationTask, InstallConfig};
use crate::core::pca_preflight::BootPreflight;

pub(super) struct InstallSession {
    // Struct fields drop in declaration order. Publish before any CI power-off.
    pub(super) terminal_log: crate::InstallLogTerminalFinalizer,
    pub(super) automation_failure_shutdown: AutomationFailureShutdown,
    pub(super) tx: Sender<WorkerMessage>,
    pub(super) authenticated_task: AuthenticatedOperationTask,
    pub(super) config: InstallConfig,
    pub(super) target_partition: String,
    pub(super) expected_target: lr_core::windows_storage::VolumeIdentity,
    pub(super) full_disk_staging_cleanup:
        Option<crate::core::custom_install::FullDiskStagingCleanup>,
    pub(super) full_disk_layout_warnings: Vec<String>,
    pub(super) public_data_dir: PathBuf,
    pub(super) data_dir: String,
    pub(super) boot: BootPreflight,
    pub(super) payload: OfflinePayload,
}

pub(super) struct OfflinePayload {
    pub(super) private_wifi_profile: Option<zeroize::Zeroizing<Vec<u8>>>,
    pub(super) selected_preinstalled_software:
        Vec<lr_core::software_install::SelectedSoftwarePackage>,
    pub(super) user_driver_artifacts: Vec<PathBuf>,
    pub(super) preinstalled_software_artifacts: Vec<PathBuf>,
    pub(super) servicing: super::drivers::ServicingFiles,
}

pub(super) struct InstallMedia {
    pub(super) image_path: String,
    pub(super) exact_image_spans: Vec<PathBuf>,
    pub(super) chunked_image: bool,
    pub(super) locked_xp_source: Option<lr_core::install_source_lock::LockedInstallTree>,
    pub(super) xp_custom_sif: Option<PathBuf>,
}

pub(super) fn fail_install_before_destructive_write(
    tx: &Sender<WorkerMessage>,
    task: crate::core::config::AuthenticatedOperationTask,
    code: &'static str,
    reason: String,
) {
    let dual_rollback = task.install_config().ok().and_then(|config| {
        matches!(
            config.custom_install_plan,
            lr_core::custom_install::CustomInstallPlan::DualBoot(_)
        )
        .then(|| {
            task.install_target()
                .map(|(_, identity)| (config.custom_install_plan.clone(), identity))
        })
    });
    let mut rollback_errors = Vec::new();
    if let Err(error) = crate::cleanup_persistent_pe_boot_payload(task.guard()) {
        rollback_errors.push(format!("PE 启动项/私有载荷清理失败: {error:#}"));
    }
    let staging_hint = task.data_volume_identity();
    match task.into_prewrite_cleanup_authorization() {
        Ok(auto_staging) => {
            if let Some(rollback) = dual_rollback {
                match rollback.and_then(|(plan, target)| {
                    crate::core::custom_install::rollback_dual_boot_before_write(&plan, target)
                }) {
                    Ok(_) => {}
                    Err(error) => {
                        rollback_errors.push(format!("双系统预创建卷回退失败: {error:#}"));
                    }
                }
            }
            if let Some(authorization) = auto_staging {
                if let Err(error) =
                    crate::core::disk::DiskManager::cleanup_authenticated_auto_staging(
                        &authorization,
                        Some(staging_hint),
                    )
                {
                    rollback_errors.push(format!("自动暂存卷回退失败: {error:#}"));
                }
            }
        }
        Err(error) => rollback_errors.push(format!("本次随机 marker 清理失败: {error:#}")),
    }
    let rollback_result = if rollback_errors.is_empty() {
        Ok(())
    } else {
        Err(anyhow::anyhow!(rollback_errors.join("；")))
    };
    let recovery = if rollback_result.is_ok() {
        "succeeded"
    } else {
        "failed"
    };
    if let Err(error) = &rollback_result {
        log::warn!(
            "event=install.recovery_failed phase=prewrite code={code} cause={}",
            lr_core::operation::redact_log_text(&error.to_string())
        );
    }
    log::error!("event=install.failed phase=prewrite code={code} recovery={recovery}");
    let message = match rollback_result {
        Ok(()) => tr!(
            "{}；尚未删除、格式化或覆盖原系统，已自动回退本次安装会话。",
            reason
        ),
        Err(rollback_error) => tr!(
            "{}；原系统尚未进入删除、格式化或覆盖阶段，但自动回退本次安装会话未能完整收束: {}",
            reason,
            rollback_error
        ),
    };
    let _ = tx.send(WorkerMessage::Failed(message));
}

/// Armed only by the authenticated CLI automation field. Declared before the terminal log
/// finalizer so Rust drops/flushed the latter first on destructive-stage failures, then asks the
/// disposable VM to power off. Success paths explicitly disarm it before rebooting into the new
/// system, where the first-logon finalizer performs the terminal shutdown after software setup.
pub(super) struct AutomationFailureShutdown {
    armed: bool,
}

impl AutomationFailureShutdown {
    fn new(enabled: bool) -> Self {
        // A production PE must leave a validation or pre-write failure visible so the user can
        // read the error and retrieve the log. Only the explicitly feature-gated disposable-VM
        // runner may request an automatic terminal power-off.
        #[cfg(feature = "ci-automation")]
        {
            Self { armed: enabled }
        }
        #[cfg(not(feature = "ci-automation"))]
        {
            let _ = enabled;
            Self { armed: false }
        }
    }

    pub(super) fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for AutomationFailureShutdown {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        match lr_core::windows_shutdown::schedule_shutdown(
            15,
            "LetRecovery PE automation reached a terminal failure; this test machine will power off.",
        ) {
            Ok(()) => log::info!(
                "[AUTOMATION] terminal=failure action=shutdown status=accepted timeout_seconds=15"
            ),
            Err(error) => log::error!(
                "[AUTOMATION] terminal=failure action=shutdown status=failed error={error:#}"
            ),
        }
    }
}

/// 执行安装工作流
pub(super) fn execute_install_workflow(
    tx: Sender<WorkerMessage>,
    authenticated_handoff: crate::core::config::AuthenticatedOperationGuard,
) {
    log::info!("event=install.started endpoint=pe");
    // The move-only task is the sole authority. Converting the X: LRHC1 guard locks and hashes
    // every exact public artifact once. Later consumers keep using that held exact set; large
    // driver/XP trees are never copied into the X: RAM disk.
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::VerifyImage));
    let _ = tx.send(WorkerMessage::SetProgressStatus {
        progress: 0,
        status: tr!("正在定位本次安装卷并认证安装文件..."),
    });
    let mut last_auth_progress = u8::MAX;
    let mut authenticated_task = match authenticated_handoff.into_task_with_progress(|event| {
        use crate::core::config::TaskAuthenticationProgress;
        match event {
            TaskAuthenticationProgress::LocatingVolumes => {
                let _ = tx.send(WorkerMessage::SetStatus(tr!("正在定位本次安装卷...")));
            }
            TaskAuthenticationProgress::AuthenticatingArtifacts {
                completed_bytes,
                total_bytes,
                current_path,
            } => {
                let percent = if total_bytes == 0 {
                    100
                } else {
                    completed_bytes
                        .saturating_mul(100)
                        .saturating_div(total_bytes)
                        .min(100) as u8
                };
                if percent != last_auth_progress {
                    last_auth_progress = percent;
                    let name = std::path::Path::new(&current_path)
                        .file_name()
                        .and_then(|value| value.to_str())
                        .unwrap_or(&current_path);
                    let _ = tx.send(WorkerMessage::SetProgressStatus {
                        progress: percent,
                        status: tr!("正在认证安装文件: {} ({}%)", name, percent),
                    });
                }
            }
            TaskAuthenticationProgress::Finalizing => {
                let _ = tx.send(WorkerMessage::SetProgressStatus {
                    progress: 100,
                    status: tr!("安装文件认证完成"),
                });
            }
        }
    }) {
        Ok(task) => task,
        Err(e) => {
            log::error!("event=install.failed phase=authenticate code=task");
            let _ = tx.send(WorkerMessage::Failed(tr!("认证安装任务失败: {}", e)));
            return;
        }
    };
    macro_rules! fail_prewrite {
        ($code:literal, $message:expr) => {{
            fail_install_before_destructive_write(&tx, authenticated_task, $code, $message);
            return;
        }};
    }
    let mut config = match authenticated_task.install_config() {
        Ok(config) => config.clone(),
        Err(error) => {
            fail_prewrite!("invalid_install_task", tr!("安装任务类型无效: {}", error));
        }
    };
    #[cfg(feature = "ci-automation")]
    if let Err(error) = crate::register_ci_authenticated_install_context(&config.session_id) {
        fail_prewrite!(
            "ci_authentication",
            tr!(
                "CI 安装故障注入记录无法绑定到本次认证会话，尚未写入目标: {}",
                error
            )
        );
    }
    let automation_failure_shutdown =
        AutomationFailureShutdown::new(config.automation_shutdown_on_terminal);
    let private_wifi_profile = match authenticated_task.private_wifi_profile_bytes() {
        Ok(Some(bytes)) => Some(zeroize::Zeroizing::new(bytes.to_vec())),
        Ok(None) => None,
        Err(error) => {
            fail_prewrite!(
                "wifi_profile",
                tr!("无法认证本次 Wi-Fi 迁移配置: {}", error)
            );
        }
    };
    let mut selected_preinstalled_software = match config.selected_preinstalled_software() {
        Ok(packages) => packages,
        Err(error) => {
            fail_prewrite!(
                "software_selection",
                tr!("无法读取本次预装软件选择: {}", error)
            );
        }
    };
    let required_online_cleanup = config.remove_uwp_apps
        || config.disable_windows_defender
        || !selected_preinstalled_software.is_empty();
    if let Err(error) = lr_core::unattend_command::validate_required_builtin_unattend(
        required_online_cleanup,
        config.unattended,
        !config.custom_unattend_file.is_empty(),
        config.is_gho || config.is_xp || config.is_xp_i386,
    ) {
        use lr_core::unattend_command::RequiredBuiltinUnattendError as Error;
        let message = match error {
            Error::UnattendedDisabled => {
                tr!("预装软件、移除预装应用或移除 Windows 安全中心需要启用 LetRecovery 内置无人值守安装。")
            }
            Error::CustomUnattend => {
                tr!("预装软件、移除预装应用或移除 Windows 安全中心不能与自定义应答文件同时使用。")
            }
            Error::UnsupportedSource => {
                tr!("预装软件、移除预装应用或移除 Windows 安全中心不支持 GHO/GHS 或 XP 文本模式来源。")
            }
        };
        // These options only add optional first-logon work. Drop them instead of refusing the
        // whole installation after the reboot into PE.
        log::warn!("[PE INSTALL] {message} 已跳过这些可选项，安装继续");
        let _ = tx.send(WorkerMessage::SetStatus(message.clone()));
        config.remove_uwp_apps = false;
        config.disable_windows_defender = false;
        config.preinstalled_software_config.clear();
        selected_preinstalled_software.clear();
    }
    let (mut target_partition, mut expected_target) = match authenticated_task.install_target() {
        Ok((partition, identity)) => (partition.to_owned(), identity),
        Err(error) => {
            fail_prewrite!(
                "target_binding",
                tr!("无法找到与本次随机标记完全匹配的唯一安装分区: {}", error)
            );
        }
    };
    let mut full_disk_staging_cleanup = None;
    let mut full_disk_layout_warnings: Vec<String> = Vec::new();
    let public_data_root = authenticated_task.data_volume_root().to_path_buf();
    let data_partition = public_data_root
        .to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_owned();
    let public_data_dir = public_data_root.join("LetRecovery_Data");
    if config.is_xp_i386 && !config.repair_boot {
        fail_prewrite!(
            "xp_boot_required",
            tr!("XP/2003 文本模式安装必须启用“添加引导”，尚未写入目标分区。")
        );
    }
    let _ = tx.send(WorkerMessage::SetStatus(tr!(
        "数据分区: {}",
        data_partition
    )));

    // 切换到正常系统端选定的镜像引擎（随重启传入），使 PE 端使用相同引擎
    crate::copy_desktop_install_log_into_pe(&data_partition, &config.session_id);
    lr_core::set_active_engine(lr_core::WimEngine::from_u8(config.wim_engine));

    log::info!(
        "event=device.snapshot role=install_target source={} image_index={} requested_format={} boot_mode={} boot_signature={} pca_build={} pca_arch={} target_extent_bytes={}",
        if config.is_xp_i386 { "xp_i386" } else if config.is_gho { "ghost" } else { "wim" },
        config.volume_index, config.format_partition,
        match config.boot_mode {1 => "uefi", 2 => "legacy", _ => "auto"},
        config.boot_pca_mode.as_config_value(), config.pca_compat_target_build, config.pca_compat_target_architecture,
        expected_target.extent_length_bytes,
    );

    let data_dir = match authenticated_task.install_data_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(error) => {
            fail_prewrite!(
                "install_directory",
                tr!("解析认证安装数据目录失败: {}", error)
            );
        }
    };
    let preserved_driver_artifacts = match authenticated_task
        .install_artifact_paths(lr_core::handoff_manifest::ArtifactRole::PreservedDriver)
    {
        Ok(paths) => paths,
        Err(error) => {
            fail_prewrite!("driver_manifest", tr!("读取认证驱动清单失败: {}", error));
        }
    };
    let preserved_driver_infs = preserved_driver_artifacts
        .iter()
        .filter(|path| {
            path.extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("inf"))
        })
        .cloned()
        .collect::<Vec<_>>();
    let preserved_driver_cabs = preserved_driver_artifacts
        .iter()
        .filter(|path| {
            path.extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("cab"))
        })
        .cloned()
        .collect::<Vec<_>>();
    let user_driver_artifacts = match authenticated_task
        .install_artifact_paths(lr_core::handoff_manifest::ArtifactRole::UserDriver)
    {
        Ok(paths) => paths,
        Err(error) => {
            fail_prewrite!(
                "user_driver_manifest",
                tr!("读取认证用户驱动清单失败: {}", error)
            );
        }
    };
    let preinstalled_software_artifacts = match authenticated_task
        .install_artifact_paths(lr_core::handoff_manifest::ArtifactRole::PreinstalledSoftware)
    {
        Ok(paths) => paths,
        Err(error) => {
            fail_prewrite!(
                "software_manifest",
                tr!("读取认证预装软件清单失败: {}", error)
            );
        }
    };
    let update_package_artifacts = match authenticated_task
        .install_artifact_paths(lr_core::handoff_manifest::ArtifactRole::UpdatePackage)
    {
        Ok(paths) => paths,
        Err(error) => {
            fail_prewrite!("package_manifest", tr!("读取认证更新包清单失败: {}", error));
        }
    };
    // Scattered staging may store one image file as raw chunks. They are concatenated on the
    // target after it is formatted, so every pre-write image check is deferred until then.
    let chunked_image = config.image_chunked && !config.is_xp_i386;
    let mut image_path = if chunked_image {
        if !(config.format_partition
            && matches!(
                config.custom_install_plan,
                lr_core::custom_install::CustomInstallPlan::ReinstallPartition
            ))
        {
            fail_prewrite!("reassembly_requires_format", tr!(
                "镜像以分块形式分散保存，但本次安装不格式化目标分区，无法拼回镜像。尚未写入目标分区。"
            ));
        }
        let required = config
            .image_chunked_length
            .saturating_add(config.image_expanded_bytes)
            .saturating_add(lr_core::data_staging::IMAGE_REASSEMBLY_HEADROOM_BYTES);
        if expected_target.extent_length_bytes != 0
            && expected_target.extent_length_bytes < required
        {
            fail_prewrite!("reassembly_target_too_small", tr!(
                "目标分区容量不足以拼回分散保存的镜像：需要 {} 字节，分区只有 {} 字节。尚未写入目标分区。",
                required,
                expected_target.extent_length_bytes
            ));
        }
        if config.image_expanded_bytes == 0 {
            log::warn!("[SCATTER] 镜像释放后大小未知，只按镜像本身大小核对目标分区容量");
        }
        log::info!(
            "[SCATTER] 镜像以分块形式保存（{} 字节），格式化目标分区后拼回",
            config.image_chunked_length
        );
        reassembled_image_path(&target_partition, &config.image_path)
            .to_string_lossy()
            .into_owned()
    } else {
        match authenticated_task.install_source_path() {
            Ok(path) => path.to_string_lossy().into_owned(),
            Err(error) => {
                fail_prewrite!("source_lookup", tr!("解析认证安装源失败: {}", error));
            }
        }
    };

    if !chunked_image && !std::path::Path::new(&image_path).exists() {
        fail_prewrite!("source_missing", tr!("镜像文件不存在: {}", image_path));
    }

    // The task already owns the exact manifest image handle. Never rediscover a span set from
    // the public directory here: doing so could incorporate an unmanifested SWM/GHS sibling.
    let locked_xp_source = if config.is_xp_i386 {
        match lr_core::install_source_lock::LockedInstallTree::acquire(std::path::Path::new(
            &image_path,
        )) {
            Ok(locked) => {
                image_path = locked.selected_path().to_string_lossy().into_owned();
                Some(locked)
            }
            Err(error) => {
                fail_prewrite!(
                    "xp_lock",
                    tr!("无法锁定 XP/2003 目录源，已停止写盘: {}", error)
                );
            }
        }
    } else {
        None
    };

    // Step 0: 校验镜像完整性（WIM/ESD）。放在格式化之前——镜像损坏就提前失败，
    // 不会白白格式化目标盘，也能给出明确“镜像损坏”而不是释放到一半才崩。
    // GHO 不是 WIM，跳过 wimlib 校验。
    let xp_custom_sif = if config.is_xp_i386 && !config.custom_unattend_file.is_empty() {
        match ConfigFileManager::resolve_staged_file(&data_dir, &config.custom_unattend_file) {
            Ok(path) => Some(path),
            Err(error) => {
                fail_prewrite!("xp_answer_file", tr!("自定义 XP 应答文件名无效: {}", error));
            }
        }
    } else {
        None
    };
    if config.is_xp_i386 {
        if let Err(error) =
            lr_core::xp_i386::validate_i386_source(std::path::Path::new(&image_path))
        {
            fail_prewrite!("xp_source", tr!("XP/2003 安装源校验失败: {}", error));
        }
    }

    if config.is_gho {
        let ghost = Ghost::new();
        if !ghost.is_available() {
            fail_prewrite!("ghost_unavailable", tr!("Ghost工具不可用"));
        }
        if let Err(error) = ghost.verify_image_integrity(&image_path) {
            fail_prewrite!("ghost_preflight", tr!("GHO 镜像预检失败: {}", error));
        }
        log::info!("[PE安装] GHO 镜像预检通过，尚未修改目标分区");
    } else if chunked_image {
        log::info!("[SCATTER] 分块镜像的完整性校验推迟到格式化目标分区并拼回之后");
    } else if crate::core::dism::requires_pe_image_verification(
        config.source_image_verified,
        config.is_gho,
        config.is_xp_i386,
    ) {
        let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::VerifyImage));
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在校验系统镜像完整性（可能需要几分钟）..."
        )));
        log::info!("[PE安装] 开始校验镜像: {}", image_path);

        let (verify_tx, verify_rx) = channel::<DismProgress>();
        let tx_v = tx.clone();
        let verify_handle = thread::spawn(move || {
            while let Ok(progress) = verify_rx.recv() {
                let _ = tx_v.send(WorkerMessage::SetProgressStatus {
                    progress: progress.percentage,
                    status: progress.status,
                });
            }
        });

        let verify_spans = if config.is_xp_i386 {
            Vec::new()
        } else {
            authenticated_task
                .install_image_span_paths()
                .unwrap_or_default()
        };
        let verify_result =
            Dism::new().verify_image_with_resources(&image_path, &verify_spans, Some(verify_tx));
        let _ = verify_handle.join();

        if let Err(e) = verify_result {
            log::error!("[PE安装] 镜像校验失败: {}", e);
            if e.is_out_of_memory() {
                fail_prewrite!("verify_out_of_memory", tr!(
                    "镜像校验因可用内存不足而无法完成（{}）。请重启 PE 后重试，或为设备提供更多内存。",
                    e
                ));
            } else {
                fail_prewrite!(
                    "verify_source",
                    tr!(
                        "镜像校验失败：镜像可能已损坏或不完整（{}）。请重新获取镜像后重试。",
                        e
                    )
                );
            }
        }
        log::info!("[PE安装] 镜像校验通过");
        let _ = tx.send(WorkerMessage::SetProgress(100));
    } else if config.source_image_verified {
        // Authentication already hashed the locked staged artifact against the HMAC-protected
        // manifest. The normal endpoint verified that same byte stream before publishing the
        // handoff, so a second full decompression in constrained WinPE would only add a duplicate
        // failure point.
        log::info!(
            "[PE安装] 使用认证的正常端镜像校验结果；当前锁定镜像的长度与 SHA-256 已由交接清单回读确认"
        );
        log::info!(
            "[IMAGE VERIFY] source=authenticated_normal_endpoint status=accepted artifact_binding=length_sha256"
        );
    } else {
        log::info!("[PE安装] XP/2003 目录源已完成结构校验，跳过 wimlib 校验");
    }

    // PCA/EFI validation only protects a later boot write. When the user
    // explicitly disabled boot repair, neither validate nor stage boot assets.
    let boot_preflight = if !config.repair_boot || config.is_xp_i386 || chunked_image {
        crate::core::pca_preflight::BootPreflight {
            pca_compat_package: None,
            uefiseven_source: None,
            secure_boot_disable_required: false,
        }
    } else {
        // Auto mode can become UEFI after target preparation, so preflight all
        // modes except explicit Legacy before the first target-disk mutation.
        let staged_pca_compat = match crate::core::pca_preflight::staged_config(
            &config,
            std::path::Path::new(&data_dir),
        ) {
            Ok(staged) => staged,
            Err(error) => {
                fail_prewrite!("pca_configuration", error);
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
            std::path::Path::new(&data_dir),
        ) {
            Ok(package) => package,
            Err(error) => {
                fail_prewrite!("pca_preflight", error);
            }
        }
    };

    // Before formatting, check only deterministic tree safety. Package signature and target
    // compatibility are deliberately left to Microsoft's actual DISM import result; duplicating
    // that policy here caused valid Wi-Fi/network/VMware packages to be rejected in WinPE.
    if config.should_import_drivers() {
        let driver_path = std::path::Path::new(&data_dir).join("drivers");
        if !driver_path.is_dir() {
            log::warn!(
                "驱动目录 {} 不存在；驱动包仍按认证清单中的文件导入",
                driver_path.display()
            );
        }
        if !preserved_driver_infs.is_empty() {
            log::info!(
                "驱动目录结构预检完成: total={}；签名与兼容性以微软 DISM 实际导入结果为准",
                preserved_driver_infs.len()
            );
        } else {
            // Nothing importable was staged; continue with Windows' inbox drivers.
            log::warn!("认证驱动清单中没有 INF 文件，本次安装跳过旧驱动导入");
            config.restore_drivers = false;
            config.driver_action_mode = crate::core::config::DriverActionMode::None;
        }
    }

    let exact_image_spans = if config.is_xp_i386 || chunked_image {
        Vec::new()
    } else {
        match authenticated_task.install_image_span_paths() {
            Ok(paths) => paths,
            Err(error) => {
                fail_prewrite!(
                    "span_manifest",
                    tr!("无法取得认证镜像分卷清单，已停止释放: {}", error)
                );
            }
        }
    };
    if let Err(error) = crate::core::custom_install::validate_dual_boot_target(
        &config.custom_install_plan,
        expected_target,
        authenticated_task.data_volume_identity(),
    ) {
        fail_prewrite!(
            "dual_boot_target",
            tr!("预创建的双系统目标已变化，尚未写入目标: {}", error)
        );
    }
    let full_disk_preflight = match authenticated_task.full_disk_execution_targets() {
        Ok(targets) => match crate::core::custom_install::preflight_full_disk_install(
            &config.custom_install_plan,
            targets,
            authenticated_task.data_volume_identity(),
            expected_target,
        ) {
            Ok(value) => value,
            Err(error) => {
                fail_prewrite!(
                    "full_disk_preflight",
                    tr!("全盘重装布局预检失败，尚未清空任何硬盘: {}", error)
                );
            }
        },
        Err(error) => {
            fail_prewrite!(
                "full_disk_locators",
                tr!("读取全盘重装随机定位标志失败: {}", error)
            );
        }
    };
    if config.is_xp_i386 && locked_xp_source.is_none() {
        fail_prewrite!(
            "xp_manifest",
            tr!("XP/2003 安装源未建立不可变目录清单，已停止复制")
        );
    }

    // Historical compatibility gate: arbitrary partition scripts are no longer executable.
    if config.run_diskpart_scripts {
        let _ = tx.send(WorkerMessage::SetStatus(tr!("正在检查旧分区脚本兼容性...")));
        let scripts_dir = std::path::Path::new(&data_dir).join("diskpart");
        log::info!("[PE安装] 检查已停用的旧分区脚本: {}", scripts_dir.display());
        match lr_core::diskpart::run_scripts_in_dir(&scripts_dir) {
            Ok(out) => log::info!("[PE安装] 旧分区脚本兼容检查完成:\n{}", out),
            Err(e) => {
                log::error!("[PE安装] 旧分区脚本已停用: {}", e);
                fail_prewrite!("legacy_script", tr!("旧分区脚本已停用: {}", e));
            }
        }
    }

    if config.in_place_target_staging {
        // In-place staging deliberately keeps the image inside the target's own LetRecovery_Data.
        // The cross-volume dependency check would reject that, so only the target's physical
        // identity is confirmed here; the staged image stays locked and the old-system deletion
        // below never touches LetRecovery_ directories.
        if let Err(error) =
            DiskManager::verify_partition_volume_identity(&target_partition, expected_target)
        {
            fail_prewrite!(
                "in_place_binding",
                tr!(
                    "目标盘内暂存前目标分区物理身份已变化，安装已停止: {}",
                    error
                )
            );
        }
    } else if let Err(error) = DiskManager::validate_install_target_dependencies(
        &target_partition,
        expected_target,
        if chunked_image {
            std::path::Path::new(&data_dir)
        } else {
            std::path::Path::new(&image_path)
        },
    ) {
        fail_prewrite!(
            "target_input_overlap",
            tr!("安装来源或目标分区安全检查失败，尚未写入目标: {}", error)
        );
    }

    if let Err(error) = authenticated_task.verify_unchanged() {
        fail_prewrite!(
            "input_changed",
            tr!("首次写入前安装授权或输入已变化: {}", error)
        );
    }
    let personal_file_plan = if config.preserve_personal_files {
        let target_root = std::path::PathBuf::from(format!(
            "{}\\",
            target_partition.trim().trim_end_matches(['\\', '/'])
        ));
        match lr_core::personal_files::plan_personal_file_preservation(
            &target_root,
            &config.session_id,
        ) {
            Ok(plan) => {
                log::info!(
                    "[PE PERSONAL FILES] preflight complete: directories={} files={} bytes={} destination={}",
                    plan.directories.len(),
                    plan.files,
                    plan.bytes,
                    plan.preserved_root.display()
                );
                Some(plan)
            }
            Err(error) => {
                fail_prewrite!(
                    "personal_files_preflight",
                    tr!(
                        "保留个人文件预检失败，尚未删除、格式化或覆盖原系统: {}",
                        error
                    )
                );
            }
        }
    } else {
        None
    };
    #[cfg(feature = "ci-automation")]
    if let Err(error) = crate::inject_ci_failure_before_target_write() {
        log::error!("[CI AUTOMATION] {error:#}");
        fail_prewrite!("ci_before_write", tr!("安装故障注入: {}", error));
    }
    // Install may format the persistent PE carrier. Remove only the LRPE4 objects authenticated
    // by the still-live X: capsule after every public input/preflight has succeeded and immediately
    // before arming the first target-side write.
    if let Err(error) = crate::cleanup_persistent_pe_boot_payload(authenticated_task.guard()) {
        fail_prewrite!(
            "pe_boot_cleanup",
            tr!("清理本次 PE 启动项失败，尚未写入目标分区: {}", error)
        );
    }
    // Ordinary/dual installs keep the selected volume, so remove their exact marker before
    // writing it. Full-disk mode is different: the checked topology transaction immediately
    // removes the old partition. Deleting locator files one-by-one first has no safety benefit
    // and can leave a half-unpublished task if one deletion fails; its release method therefore
    // only closes the verified handles.
    if full_disk_preflight.is_none() {
        if let Err(error) = authenticated_task.release_install_target_marker() {
            fail_prewrite!(
                "target_marker",
                tr!("释放本次安装目标标记失败，尚未写入目标分区: {}", error)
            );
        }
    }

    if let Some(prepared) = full_disk_preflight {
        let released = match authenticated_task.release_full_disk_markers() {
            Ok(targets) => targets,
            Err(error) => {
                fail_prewrite!(
                    "full_disk_markers",
                    tr!("释放全盘重装随机定位标志失败，尚未清空硬盘: {}", error)
                );
            }
        };
        log::warn!(
            "[PE INSTALL] irreversible boundary entered: full-disk repartition started; old-system rollback is disabled"
        );
        match crate::core::custom_install::execute_full_disk_install(prepared, &released) {
            Ok(target) => {
                target_partition = target.partition;
                expected_target = target.identity;
                full_disk_staging_cleanup = target.staging_cleanup;
                full_disk_layout_warnings = target.layout_warnings;
            }
            Err(error) => {
                log::error!(
                    "[FULL DISK] repartition failed after the irreversible boundary: {error:#}"
                );
                // The full-disk transaction has already deleted the old system layout, but the
                // ordinary destructive-stage finalizer is armed only after a new Windows target
                // exists. Persist this exact failure to the authenticated staging volume before
                // automation powers the disposable VM off; otherwise the only useful VDS error
                // remains on X: and is lost with the PE RAM disk.
                let terminal_log = crate::InstallLogTerminalFinalizer::armed(
                    &target_partition,
                    &public_data_root,
                    &public_data_dir,
                    &config.session_id,
                );
                log::error!("event=install.failed phase=prepare_target code=full_disk_repartition");
                drop(terminal_log);
                let _ = tx.send(WorkerMessage::Failed(tr!("全盘重装分区失败: {}", error)));
                return;
            }
        }
    }

    // Arm before formatting so a destructive-stage failure keeps the PE tail on the validated
    // data partition instead of losing it with the RAM disk.
    let terminal_log = crate::InstallLogTerminalFinalizer::armed(
        &target_partition,
        &public_data_root,
        &public_data_dir,
        &config.session_id,
    );

    let session = InstallSession {
        terminal_log,
        automation_failure_shutdown,
        tx,
        authenticated_task,
        config,
        target_partition,
        expected_target,
        full_disk_staging_cleanup,
        full_disk_layout_warnings,
        public_data_dir,
        data_dir,
        boot: boot_preflight,
        payload: OfflinePayload {
            private_wifi_profile,
            selected_preinstalled_software,
            user_driver_artifacts,
            preinstalled_software_artifacts,
            servicing: super::drivers::ServicingFiles {
                preserved_driver_infs,
                preserved_driver_cabs,
                update_package_artifacts,
            },
        },
    };
    let media = InstallMedia {
        image_path,
        exact_image_spans,
        chunked_image,
        locked_xp_source,
        xp_custom_sif,
    };
    super::prepare::prepare_target(session, media, personal_file_plan);
}
