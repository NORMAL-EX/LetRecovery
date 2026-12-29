use super::*;

/// Resolve the boot mode for a direct install without collapsing an unknown
/// target layout into Legacy.  The injected probe keeps the decision testable
/// and lets production use the shared, documented firmware API boundary.
pub(super) fn resolve_direct_install_uefi_mode_with<E, F>(
    requested: BootModeSelection,
    target_style: PartitionStyle,
    detect_current_firmware: F,
) -> Result<bool, E>
where
    F: FnOnce() -> Result<bool, E>,
{
    match requested {
        BootModeSelection::UEFI => Ok(true),
        BootModeSelection::Legacy => Ok(false),
        BootModeSelection::Auto => match target_style {
            PartitionStyle::GPT => Ok(true),
            PartitionStyle::MBR => Ok(false),
            PartitionStyle::Unknown => detect_current_firmware(),
        },
    }
}

/// NT5 is a property of the validated install intent, not something inferred from a missing
/// directory after image application. A stripped Vista+ image or GHO may omit `Windows\Boot`;
/// that inventory observation is diagnostic only. The real BCDBoot/boot-repair result remains
/// the authoritative compatibility boundary.
pub(super) fn missing_modern_boot_assets_warning(
    validated_is_nt5: bool,
    modern_boot_assets_present: bool,
) -> bool {
    !validated_is_nt5 && !modern_boot_assets_present
}

impl ProductionInstallBackend {
    pub(super) fn write_unattend(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let panther = Path::new(&self.target).join("Windows").join("Panther");
        std::fs::create_dir_all(&panther).map_err(|error| Self::error("create_panther", error))?;
        let destination = panther.join("unattend.xml");
        if !intent.options.custom_unattend_path.trim().is_empty() {
            if intent.options.advanced_options.disable_windows_defender {
                return Err(InstallBackendError::new(
                    "required_security_ui_hook_unavailable",
                    "Windows Security UI removal requires LetRecovery's built-in unattended file",
                ));
            }
            if intent.options.advanced_options.disable_reserved_storage {
                log::warn!(
                    "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=custom_unattend_not_modified"
                );
            }
            if intent.options.advanced_options.remove_uwp_apps {
                return Err(InstallBackendError::new(
                    "required_appx_hook_unavailable",
                    "preinstalled application removal requires LetRecovery's built-in unattended file",
                ));
            }
            std::fs::copy(&intent.options.custom_unattend_path, &destination)
                .map_err(|error| Self::error("copy_custom_unattend", error))?;
            return Ok(());
        }

        let architecture = match crate::core::system_utils::get_system_architecture(&self.target) {
            crate::core::system_utils::SystemArchitecture::X86 => UnattendArchitecture::X86,
            crate::core::system_utils::SystemArchitecture::Amd64 => UnattendArchitecture::Amd64,
            crate::core::system_utils::SystemArchitecture::Arm64 => UnattendArchitecture::Arm64,
            crate::core::system_utils::SystemArchitecture::Unknown => {
                log::warn!(
                    "[NATIVE INSTALL] target architecture could not be detected; the answer file uses amd64"
                );
                UnattendArchitecture::Amd64
            }
        };
        let first_logon_software = self
            .direct_staged_software
            .as_deref()
            .unwrap_or(&intent.options.advanced_options.preinstalled_software);
        let temporary_oobe_account = if intent
            .options
            .advanced_options
            .builtin_administrator
            .enabled
        {
            let session = lr_core::handoff_auth::generate_session_id()
                .map_err(|error| Self::error("generate_temporary_oobe_session", error))?;
            Some(
                lr_core::unattend_account::temporary_oobe_account_name(session.as_str()).map_err(
                    |error| InstallBackendError::new("generate_temporary_oobe_account", error),
                )?,
            )
        } else {
            None
        };
        lr_core::first_logon::stage_with_software_shutdown_and_personal_restore_and_builtin(
            &self.target,
            first_logon_software,
            intent.options.automation_shutdown_on_terminal,
            None,
            temporary_oobe_account.as_deref().map(|temporary_name| {
                lr_core::first_logon::BuiltinAdministratorTransitionAccounts {
                    desired_name: intent
                        .options
                        .advanced_options
                        .builtin_administrator
                        .account_name
                        .as_str(),
                    temporary_name,
                    password: &intent
                        .options
                        .advanced_options
                        .builtin_administrator
                        .password,
                }
            }),
        )
        .map_err(|error| Self::error("stage_first_logon_finalizer", error))?;
        // Windows Setup can leave a disabled `defaultuser0` account even for an ordinary
        // unattended local-account install. The first-logon finalizer always owns that bounded
        // cleanup, so its native NetAPI/Profile helper must be staged for every install rather
        // than only for the optional built-in Administrator transition.
        if let Err(error) = lr_core::first_logon::stage_account_helper(&self.target) {
            if temporary_oobe_account.is_some() {
                return Err(Self::error("stage_account_helper", error));
            }
            log::warn!(
                "[NATIVE INSTALL] first-logon account helper staging failed; only the defaultuser0 cleanup is skipped: {error:#}"
            );
        }
        if let Some(ticket) = crate::core::install_stats::current_ticket() {
            match lr_core::first_logon::stage_install_report(&self.target, &ticket) {
                Ok(_) => log::info!("[INSTALL STATS] staged the first-logon success report"),
                Err(error) => log::warn!(
                    "[INSTALL STATS] could not stage the first-logon success report: {error:#}"
                ),
            }
        }
        let ntdll = Path::new(&self.target)
            .join("Windows")
            .join("System32")
            .join("ntdll.dll");
        let target_version = crate::core::system_utils::get_file_version(&ntdll);
        let family = target_version
            .map(|(major, minor, build, _)| {
                native_install_compat::classify_windows_version(major, minor, build)
            })
            .unwrap_or(native_install_compat::WindowsFamily::Unsupported);
        let international = if matches!(
            family,
            native_install_compat::WindowsFamily::Windows10
                | native_install_compat::WindowsFamily::Windows11
        ) {
            match lr_core::offline_international::read_offline_international_settings(&self.target)
            {
                Ok(settings) => Some(settings),
                Err(error) => {
                    log::warn!(
                        "[NATIVE INSTALL] target international settings are unavailable; the answer file omits International-Core and OOBE asks for region/keyboard: {error:#}"
                    );
                    None
                }
            }
        } else {
            None
        };
        let advanced = &intent.options.advanced_options;
        let remove_security_ui = if advanced.disable_windows_defender
            && matches!(
                family,
                native_install_compat::WindowsFamily::Windows10
                    | native_install_compat::WindowsFamily::Windows11
            ) {
            match lr_core::sec_health_ui::stage_online_removal_script(&self.target) {
                Ok(path) => match lr_core::sec_health_ui::online_script_is_staged(&self.target) {
                    Ok(true) => {
                        log::info!(
                            "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=staged path={:?}",
                            path
                        );
                        true
                    }
                    Ok(false) => {
                        log::warn!(
                            "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped reason=script_readback_mismatch; installation continues"
                        );
                        false
                    }
                    Err(error) => {
                        log::warn!(
                            "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped detail={error:#}; installation continues"
                        );
                        false
                    }
                },
                Err(error) => {
                    log::warn!(
                        "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped detail={error:#}; installation continues"
                    );
                    false
                }
            }
        } else {
            false
        };
        let remove_curated_appx = if advanced.remove_uwp_apps
            && matches!(
                family,
                native_install_compat::WindowsFamily::Windows10
                    | native_install_compat::WindowsFamily::Windows11
            ) {
            match lr_core::offline_appx::stage_curated_online_removal_script(&self.target).and_then(
                |path| {
                    if lr_core::offline_appx::curated_online_script_is_staged(&self.target)? {
                        Ok(path)
                    } else {
                        anyhow::bail!("preinstalled application removal script readback mismatch")
                    }
                },
            ) {
                Ok(path) => {
                    log::info!(
                        "[ADVANCED_APPX] phase=online_hook status=staged path={:?}",
                        path
                    );
                    true
                }
                Err(error) => {
                    log::warn!(
                        "[ADVANCED_APPX] phase=online_hook status=skipped detail={error:#}; installation continues"
                    );
                    false
                }
            }
        } else {
            false
        };
        let reserved_storage_support = if advanced.disable_reserved_storage {
            match target_version {
                Some((major, minor, build, _)) => {
                    match lr_core::reserved_storage::SupportedTargetVersion::new(
                        major.into(),
                        minor.into(),
                        build.into(),
                    ) {
                        Some(support) => {
                            match lr_core::reserved_storage::stage_online_disable_script(
                                &self.target,
                            ) {
                                Ok(path) => {
                                    log::info!(
                                "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=staged build={} path={:?}",
                                build,
                                path
                            );
                                    Some(support)
                                }
                                Err(error) => {
                                    log::warn!(
                                "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=script_stage_failed detail={:?}",
                                error.to_string()
                            );
                                    None
                                }
                            }
                        }
                        None => {
                            log::warn!(
                            "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=unsupported_target_version version={}.{}.{} minimum_build=19041",
                            major,
                            minor,
                            build
                        );
                            None
                        }
                    }
                }
                None => {
                    log::warn!(
                        "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=target_version_unconfirmed"
                    );
                    None
                }
            }
        } else {
            None
        };
        let xml = native_install_compat::render_default_unattend(&DefaultUnattendOptions {
            architecture,
            family,
            username: advanced
                .custom_username
                .then_some(advanced.username.as_str()),
            builtin_administrator: advanced
                .builtin_administrator
                .enabled
                .then_some(&advanced.builtin_administrator),
            temporary_oobe_account_name: temporary_oobe_account.as_deref(),
            remove_uwp_apps: remove_curated_appx,
            run_deploy_script: advanced.run_script_during_deploy,
            remove_security_ui,
            reserved_storage_support,
            international: international.as_ref(),
        })
        .map_err(|error| Self::error("render_default_unattend", error))?;
        std::fs::write(&destination, &xml)
            .map_err(|error| Self::error("write_default_unattend", error))?;
        let sysprep = Path::new(&self.target)
            .join("Windows")
            .join("System32")
            .join("Sysprep");
        if sysprep.is_dir() {
            if let Err(error) = std::fs::write(sysprep.join("unattend.xml"), xml) {
                log::warn!("[NATIVE INSTALL] writing Sysprep unattend failed: {error}");
            }
        }
        Ok(())
    }

    pub(super) fn repair_boot(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let is_xp = intent.options.is_xp || intent.options.is_xp_i386;
        let modern_boot_assets_present = Path::new(&self.target)
            .join("Windows")
            .join("Boot")
            .is_dir();
        if missing_modern_boot_assets_warning(is_xp, modern_boot_assets_present) {
            log::warn!(
                "[NATIVE INSTALL] target is validated as Vista+ but Windows\\Boot is absent; treating the directory shape as advisory and continuing to the authoritative boot-repair operation"
            );
        }

        let use_uefi = resolve_direct_install_uefi_mode_with(
            intent.options.boot_mode,
            self.target_style,
            || {
                let firmware = lr_core::windows_firmware::detect_firmware_type()
                    .map_err(|error| Self::error("detect_firmware_mode", error))?;
                Ok(matches!(
                    firmware,
                    lr_core::windows_firmware::FirmwareType::Uefi
                ))
            },
        )?;
        if intent.options.boot_mode == BootModeSelection::Auto
            && self.target_style == PartitionStyle::Unknown
        {
            log::warn!(
                "[NATIVE INSTALL] target partition style is unknown; Auto boot mode used the current firmware probe: {}",
                if use_uefi { "UEFI" } else { "Legacy" }
            );
        }

        if let Some(package) = self.pca_package.as_ref() {
            package
                .inject_into_offline_windows(Path::new(&format!("{}\\", self.target)))
                .map_err(|error| Self::error("inject_pca2023", error))?;
        }
        let manager = crate::core::bcdedit::BootManager::new();
        if !use_uefi {
            if let Some(disk_number) = self
                .partitions
                .iter()
                .find(|partition| partition.letter.eq_ignore_ascii_case(&self.target))
                .and_then(|partition| partition.disk_number)
            {
                // A zero or unreadable MBR identity cannot be repaired safely by reopening only
                // a mutable disk number here. The checked partitioning workflow must establish a
                // stable identity first; boot repair fails closed instead of guessing a disk.
                self.ensure_mbr_signature(disk_number)?;
            }
        }
        if is_xp {
            if use_uefi {
                manager
                    .write_xp_uefi_gpt_boot(&self.target)
                    .map_err(|error| Self::error("repair_xp_uefi_boot", error))?;
            } else {
                manager
                    .write_xp_boot(&self.target)
                    .map_err(|error| Self::error("repair_xp_boot", error))?;
            }
        } else {
            manager
                .repair_boot_advanced(&self.target, use_uefi, intent.options.boot_pca_mode)
                .map_err(|error| Self::error("repair_boot", error))?;
        }

        if use_uefi && intent.options.advanced_options.win7_uefi_patch {
            let advanced = Self::legacy_advanced(intent);
            advanced
                .apply_uefiseven_patch(&self.target)
                .map_err(|error| Self::error("apply_win7_uefi_patch", error))?;
        }
        Ok(())
    }
}
