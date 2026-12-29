//! Service the applied system, then release authenticated input handles and clean staging.
use super::*;
use super::{install::OfflinePayload, payload::*, unattend::apply_authenticated_advanced_inputs};
use crate::{
    core::{bcdedit::BootManager, pca_preflight::BootPreflight},
    ui::advanced_options::apply_advanced_options,
};
pub(super) fn suppress_new_install_only_options(
    config: &mut crate::core::config::InstallConfig,
) -> bool {
    let requested = config.unattended
        || !config.custom_unattend_file.is_empty()
        || !config.custom_username.is_empty()
        || config.builtin_administrator.enabled
        || config.migrate_wifi
        || config.remove_uwp_apps
        || config.disable_windows_defender
        || config.disable_reserved_storage
        || !config.preinstalled_software_config.is_empty();

    config.unattended = false;
    config.custom_unattend_file.clear();
    config.custom_username.clear();
    config.builtin_administrator.enabled = false;
    config.builtin_administrator.password.clear();
    config.migrate_wifi = false;
    config.remove_uwp_apps = false;
    config.disable_windows_defender = false;
    config.disable_reserved_storage = false;
    config.preinstalled_software_config.clear();
    requested
}

pub(super) fn finish_deployment(session: InstallSession, apply_dir: String) {
    let InstallSession {
        mut automation_failure_shutdown,
        mut terminal_log,
        tx,
        mut authenticated_task,
        mut config,
        target_partition,
        mut full_disk_staging_cleanup,
        full_disk_layout_warnings,
        public_data_dir,
        data_dir,
        boot:
            BootPreflight {
                pca_compat_package,
                uefiseven_source,
                secure_boot_disable_required,
            },
        payload:
            OfflinePayload {
                mut private_wifi_profile,
                mut selected_preinstalled_software,
                user_driver_artifacts,
                preinstalled_software_artifacts,
                servicing,
            },
        ..
    } = session;
    let mut completion_warnings = Vec::new();
    if !full_disk_layout_warnings.is_empty() {
        completion_warnings.push(tr!(
            "全盘重装时有可选的数据分区未能创建，对应空间保持未分配，可在新系统的磁盘管理中新建分区: {}",
            full_disk_layout_warnings.join("; ")
        ));
    }
    let account_inspection =
        crate::core::account_fix::inspect_offline_image_accounts(&target_partition, config.is_gho);
    log::info!(
        "[ACCOUNT MODE] mode={:?} image_state={:?} local_accounts={} ordinary_accounts={} detail={}",
        account_inspection.mode,
        account_inspection.image_state,
        account_inspection.local_account_count,
        account_inspection.ordinary_local_account_count,
        account_inspection.diagnostic
    );
    if !account_inspection.allows_new_install_unattended() {
        // A captured installation owns its existing SAM and login state. Never try to make an
        // answer file "work" by blanking passwords, enabling accounts, or replacing Winlogon.
        // Indeterminate evidence follows the same non-mutating path while the core image/boot
        // installation continues normally.
        let requested_unattended_features = suppress_new_install_only_options(&mut config);
        selected_preinstalled_software.clear();
        private_wifi_profile = None;

        if requested_unattended_features {
            completion_warnings.push(tr!(
                "检测到该镜像包含已有账户或不属于可确认的新装状态，已保留原账户与密码，并跳过无人值守、账户修改、预装软件和首次登录任务。"
            ));
        }
    }

    let driver_path = format!("{}\\drivers", data_dir);

    let mut critical_storage_failure = super::drivers::service_offline_image(
        &tx,
        &config,
        &target_partition,
        &apply_dir,
        &driver_path,
        servicing,
        &mut completion_warnings,
    );
    if let Some(package) = pca_compat_package.as_ref() {
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "正在升级 PCA2023 引导文件..."
        )));
        log::info!(
            "[PE安装] 为 Windows build {} / architecture {} 注入 PCA2023 BootEx",
            package.target().build,
            package.target().architecture
        );
        if let Err(error) = package.inject_into_offline_windows(std::path::Path::new(&apply_dir)) {
            log::error!("[PE安装] PCA2023 兼容包注入失败: {error}");
            log::error!("event=install.failed phase=boot code=pca_inject");
            let _ = tx.send(WorkerMessage::Failed(tr!(
                "升级 PCA2023 引导文件失败：{}",
                error
            )));
            return;
        }
    }

    // Step 5: 修复引导
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::RepairBoot));
    if config.repair_boot {
        let _ = tx.send(WorkerMessage::SetStatus(tr!("正在修复引导...")));

        let boot_manager = BootManager::new();
        let use_uefi =
            match DiskManager::resolve_install_uefi_mode(config.boot_mode, &target_partition) {
                Ok(value) => value,
                Err(error) => {
                    log::error!("[PE安装] 无法可靠确定引导模式: {error}");
                    log::error!("event=install.failed phase=boot code=resolve_mode");
                    let _ = tx.send(WorkerMessage::Failed(tr!(
                        "无法可靠确定引导模式，已停止安装：{}",
                        error
                    )));
                    return;
                }
            };

        // NT5 只能来自已经验证并写入交接配置的安装意图。不能再通过目录缺失
        // 猜测 XP，否则损坏或精简的现代镜像会被错误写入 NTLDR 引导。
        let is_xp = config.is_xp || config.is_xp_i386;
        let boot_result = if is_xp {
            if use_uefi {
                log::info!("[PE安装] 识别为 XP/2003 + UEFI，写入 XP UEFI/GPT 引导");
                boot_manager.write_xp_uefi_gpt_boot(&target_partition)
            } else {
                log::info!("[PE安装] 识别为 XP/2003(Legacy)，写入 XP 引导(ntldr/boot.ini)");
                boot_manager.write_xp_boot(&target_partition)
            }
        } else {
            boot_manager.repair_boot_advanced(&target_partition, use_uefi, config.boot_pca_mode)
        };
        if let Err(e) = boot_result {
            log::error!("[PE安装] 修复引导失败: {e}");
            log::error!("event=install.failed phase=boot code=repair");
            let _ = tx.send(WorkerMessage::Failed(tr!("修复引导失败: {}", e)));
            return;
        }

        if use_uefi && uefiseven_source.is_some() {
            log::info!("[PE安装] 部署 Win7 x64 UEFI 兼容加载器 UefiSeven");
            if let Err(error) = crate::ui::advanced_options::apply_uefiseven_patch(
                uefiseven_source.as_deref().expect("checked above"),
                &target_partition,
            ) {
                log::error!("[PE安装] UefiSeven 部署失败: {error}");
                log::error!("event=install.failed phase=boot code=uefiseven");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "部署 Windows 7 UEFI 兼容加载器失败: {}",
                    error
                )));
                return;
            }
            if secure_boot_disable_required {
                completion_warnings.push(tr!("Windows 7 UEFI 已安装完成，但当前 Secure Boot（安全启动）仍处于开启状态。请先进入 BIOS/UEFI 关闭 Secure Boot，再启动新系统。程序不会自动重启。"));
            }
        }
    } else {
        log::info!("[PE安装] 用户已关闭添加引导，跳过引导模式探测和引导写入");
    }
    let _ = tx.send(WorkerMessage::SetProgress(100));

    if !config.import_storage_controller_drivers {
        let ntdll = std::path::Path::new(&target_partition)
            .join("Windows")
            .join("System32")
            .join("ntdll.dll");
        if crate::core::system_utils::get_file_version(&ntdll)
            .is_some_and(|(major, _, _, _)| major == 10)
        {
            log::info!(
                "[DRIVER] 自动检查本机 Intel VMD/RAID 等存储控制器，匹配时注入内置存储控制器驱动"
            );
            config.import_storage_controller_drivers = true;
        }
    }

    // Step 6: 应用高级选项
    let _ = tx.send(WorkerMessage::SetInstallStep(
        InstallStep::ApplyAdvancedOptions,
    ));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("正在应用高级选项...")));

    if config.has_requested_advanced_options() {
        if let Err(e) = apply_advanced_options(&target_partition, &config) {
            log::warn!("部分高级可选项未能应用，安装继续: {e:#}");
            let _ = tx.send(WorkerMessage::SetStatus(tr!(
                "部分高级选项未能应用，正在继续完成安装"
            )));
        }
    } else {
        log::info!("未启用高级选项，跳过离线注册表加载");
    }
    // Only LetRecovery's built-in answer file stages the first-logon finalizer that imports
    // LR_WiFi.xml and then deletes LetRecovery_Scripts. With a custom answer file (or unattended
    // setup disabled) the plaintext-key profile would stay on the target and never be imported.
    let built_in_first_logon = config.unattended && config.custom_unattend_file.is_empty();
    if private_wifi_profile.is_some() && !built_in_first_logon {
        log::warn!(
            "[ADVANCED WIFI] status=skipped reason=built_in_unattend_not_used; the private profile is not written to the target"
        );
        private_wifi_profile = None;
    }
    if let Some(profile) = private_wifi_profile.as_deref() {
        match lr_core::first_logon::stage_wifi_profile(&target_partition, profile) {
            Ok(_) => log::info!(
                "[ADVANCED WIFI] status=staged source=authenticated_private_boot_payload"
            ),
            Err(error) => {
                log::warn!(
                    "[ADVANCED WIFI] status=warning detail=failed_to_stage_authenticated_profile: {error:#}"
                );
                completion_warnings.push(tr!("系统已安装，但当前 Wi-Fi 配置未能迁移: {}", error));
            }
        }
    }
    // 仅消费 typed task 中 exact、仍由句柄锁定的用户驱动清单。
    for warning in apply_authenticated_advanced_inputs(&target_partition, &user_driver_artifacts) {
        completion_warnings.push(tr!("部分自定义内容未能应用：{}", warning));
    }
    if let Err(error) = crate::ui::advanced_options::inject_user_drivers_from_authenticated_paths(
        &target_partition,
        &user_driver_artifacts,
    ) {
        log::warn!("可选用户驱动恢复不可用，安装继续: {error:#}");
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "部分用户驱动未能恢复，正在继续完成安装"
        )));
    }
    if let Err(error) = stage_authenticated_preinstalled_software(
        &target_partition,
        &selected_preinstalled_software,
        &preinstalled_software_artifacts,
    ) {
        // Preinstalled applications are optional extras. Never turn an applied system into a failed
        // installation because one of them could not be staged.
        log::warn!("预装软件暂存失败，已跳过预装软件并继续安装: {error:#}");
        selected_preinstalled_software.clear();
        config.preinstalled_software_config.clear();
        completion_warnings.push(tr!("预装软件未能暂存，已跳过：{}", error));
    }
    let _ = tx.send(WorkerMessage::SetProgress(100));

    // Step 7: 生成无人值守配置
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::GenerateUnattend));

    if config.unattended {
        if !config.custom_unattend_file.is_empty() {
            if config.disable_windows_defender {
                log::warn!(
                    "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped reason=custom_unattend_not_modified"
                );
                completion_warnings.push(tr!(
                    "使用自定义应答文件时无法在首次开机移除 Windows 安全中心界面，已跳过该项"
                ));
            }
            if config.disable_reserved_storage {
                log::warn!(
                    "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=custom_unattend_not_modified"
                );
            }
            if config.remove_uwp_apps {
                log::warn!(
                    "[ADVANCED_APPX] phase=online_hook status=skipped reason=custom_unattend_not_modified"
                );
                completion_warnings.push(tr!(
                    "使用自定义应答文件时无法在部署阶段移除预装应用，已跳过该项"
                ));
            }
            // 用户提供了自定义无人值守文件：直接复制到目标系统（不再内置生成）
            let _ = tx.send(WorkerMessage::SetStatus(tr!(
                "正在应用自定义无人值守配置..."
            )));
            let src = match ConfigFileManager::resolve_staged_file(
                &data_dir,
                &config.custom_unattend_file,
            ) {
                Ok(path) => path,
                Err(error) => {
                    log::error!("event=install.failed phase=unattend code=custom_name");
                    let _ = tx.send(WorkerMessage::Failed(tr!(
                        "自定义无人值守文件名无效: {}",
                        error
                    )));
                    return;
                }
            };
            match apply_custom_unattend(&target_partition, &src.to_string_lossy()) {
                Ok(_) => log::info!("[UNATTEND] 已应用自定义无人值守文件: {}", src.display()),
                Err(e) => {
                    log::error!("应用自定义无人值守文件失败: {}", e);
                    log::error!("event=install.failed phase=unattend code=apply_custom");
                    let _ = tx.send(WorkerMessage::Failed(tr!(
                        "应用自定义无人值守配置失败: {}",
                        e
                    )));
                    return;
                }
            }
        } else {
            let _ = tx.send(WorkerMessage::SetStatus(tr!("正在生成无人值守配置...")));
            if let Err(e) = generate_unattend_xml(&target_partition, &config) {
                log::error!("生成无人值守配置失败: {}", e);
                log::error!("event=install.failed phase=unattend code=generate");
                let _ = tx.send(WorkerMessage::Failed(tr!("生成无人值守配置失败: {}", e)));
                return;
            }
        }
    } else {
        let _ = tx.send(WorkerMessage::SetStatus(tr!("跳过无人值守配置")));
    }

    if !config.unattended && config.disable_windows_defender {
        log::warn!(
            "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped reason=unattended_install_disabled"
        );
        completion_warnings.push(tr!(
            "未启用无人值守安装，已跳过首次开机移除 Windows 安全中心界面"
        ));
    }
    if !config.unattended && config.disable_reserved_storage {
        log::warn!(
            "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=unattended_install_disabled"
        );
    }
    if !config.unattended && config.remove_uwp_apps {
        log::warn!(
            "[ADVANCED_APPX] phase=online_hook status=skipped reason=unattended_install_disabled"
        );
        completion_warnings.push(tr!("未启用无人值守安装，已跳过部署阶段移除预装应用"));
    }

    let _ = tx.send(WorkerMessage::SetProgress(100));

    // Give BCDBoot and minimum offline setup a chance to finish first. Only
    // unresolved requirements need another check after the later injections.
    if critical_storage_failure.is_some() {
        // Built-in storage-controller packages and user drivers are injected after the preserved
        // driver import. Re-check the boot-storage requirements against the target DriverStore
        // before declaring the installation unbootable.
        match lr_core::driver::verify_offline_storage_driver_requirements(
            std::path::Path::new(&target_partition),
            std::path::Path::new(&driver_path),
        ) {
            Ok(requirements) => {
                log::info!(
                    "[DRIVER] 后续注入的存储控制器驱动已覆盖全部 {} 项启动存储需求，解除启动存储失败标记",
                    requirements.len()
                );
                critical_storage_failure = None;
            }
            Err(error) => log::warn!("[DRIVER] 启动存储需求仍未全部覆盖: {error:#}"),
        }
    }
    if let Some(detail) = critical_storage_failure {
        // A missing storage-controller driver (typically Intel VMD) must not fail an otherwise
        // complete installation: switching VMD off (AHCI) in the firmware setup lets the new
        // system boot with Windows' inbox NVMe/AHCI drivers.
        log::warn!(
            "[PE INSTALL] boot-storage driver coverage is unconfirmed; the installation completes with a warning: {detail}"
        );
        completion_warnings.push(tr!(
            "系统已安装，但没有确认到硬盘控制器驱动（常见于 Intel VMD）。如果新系统开机蓝屏或反复进入自动修复，请进入 BIOS 关闭 VMD（改为 AHCI）后再启动：{}",
            detail
        ));
    }

    // Step 8: 清理临时文件
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::Cleanup));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("正在清理临时文件...")));

    // Delete only the two control files represented by the live authenticated kernel handles.
    // Auto-staging partition deletion remains fail-closed until the move-only canonical staging
    // authorization can be transferred to the checked PhysicalDrive transaction.
    let mut cleanup_verified = true;
    authenticated_task.remove_scatter_payload();
    remove_reassembled_image(&target_partition);
    let staging_hint = authenticated_task.data_volume_identity();
    let auto_staging = match authenticated_task.into_install_cleanup_authorization() {
        Ok(authorization) => authorization,
        Err(error) => {
            log::warn!(
                "[PE INSTALL] installation succeeded but session cleanup could not finish: {error:#}"
            );
            completion_warnings.push(tr!(
                "系统已安装完成，但本次会话清理未完成；请手动重启后处理残留临时文件: {}",
                error
            ));
            cleanup_verified = false;
            None
        }
    };
    if config.in_place_target_staging {
        remove_in_place_payload(&public_data_dir);
    }
    if let Some(authorization) = full_disk_staging_cleanup.take() {
        match crate::core::custom_install::cleanup_full_disk_staging(&authorization) {
            Ok(_) => {}
            Err(error) => {
                log::warn!(
                    "[PE INSTALL] installation succeeded but full-disk staging cleanup failed: {error:#}"
                );
                completion_warnings.push(tr!(
                    "系统已安装完成，但临时分区未能清理；请手动重启后处理: {}",
                    format!("{error:#}")
                ));
                cleanup_verified = false;
            }
        }
    } else if let Some(authorization) = auto_staging {
        match DiskManager::cleanup_authenticated_auto_staging(&authorization, Some(staging_hint)) {
            Ok(_) => {}
            Err(error) => {
                log::warn!(
                    "[PE INSTALL] installation succeeded but authenticated staging cleanup failed: {error:#}"
                );
                completion_warnings.push(tr!(
                    "系统已安装完成，但临时分区未能清理；请手动重启后处理: {}",
                    format!("{error:#}")
                ));
                cleanup_verified = false;
            }
        }
    }
    let _ = tx.send(WorkerMessage::SetProgress(100));

    // 完成
    let _ = tx.send(WorkerMessage::SetInstallStep(InstallStep::Complete));
    if !selected_preinstalled_software.is_empty() {
        let _ = tx.send(WorkerMessage::SetStatus(tr!(
            "Windows 离线部署已完成，即将重启。预装软件将在首次登录阶段继续安装。"
        )));
    }
    complete_deployment(
        &tx,
        &config,
        &mut terminal_log,
        &mut automation_failure_shutdown,
        cleanup_verified,
        completion_warnings,
    );
}

/// Both XP and offline image deployment must capture the restart intent before
/// publishing the final log. A warning and an incomplete cleanup are distinct.
pub(super) fn complete_deployment(
    tx: &Sender<WorkerMessage>,
    config: &crate::core::config::InstallConfig,
    terminal_log: &mut crate::InstallLogTerminalFinalizer,
    automation: &mut super::install::AutomationFailureShutdown,
    cleanup_verified: bool,
    warnings: Vec<String>,
) {
    automation.disarm();
    let warning = warnings.join("\n");
    let (outcome, restart) = if warning.is_empty() {
        (
            WorkerMessage::Completed,
            config.auto_reboot || config.automation_shutdown_on_terminal,
        )
    } else {
        (
            WorkerMessage::CompletedWithWarning(warning),
            should_reboot_after_completion_warning(
                config.auto_reboot,
                config.automation_shutdown_on_terminal,
            ),
        )
    };
    log::info!(
        "event=install.restart_planned automatic={restart} warning_count={}",
        warnings.len()
    );
    let _ = tx.send(outcome);
    terminal_log.finish_success(cleanup_verified);
    if restart {
        std::thread::sleep(std::time::Duration::from_secs(3));
        reboot_pe();
    }
}
