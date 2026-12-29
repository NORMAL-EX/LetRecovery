use super::*;

/// Validate payloads for explicitly selected Direct advanced options and
/// report whether the offline advanced-options transaction is actually
/// needed. Disabled options must not load offline hives or create files.
pub(super) fn validate_direct_advanced_request(
    options: &crate::core::advanced_options::AdvancedOptions,
    validated_is_nt5: bool,
) -> Result<bool, &'static str> {
    let migrate_wifi = options.migrate_wifi && !options.wifi_profile_xml.trim().is_empty();
    if options.migrate_wifi && !migrate_wifi {
        log::warn!(
            "[ADVANCED WIFI] status=skipped reason=missing_session_profile; installation continues"
        );
    }
    if options.run_script_during_deploy && options.deploy_script_path.trim().is_empty() {
        return Err("deployment script execution was selected without a script path");
    }
    if options.run_script_first_login && options.first_login_script_path.trim().is_empty() {
        return Err("first-login script execution was selected without a script path");
    }
    if options.import_custom_drivers && options.custom_drivers_path.trim().is_empty() {
        return Err("custom driver import was selected without a source path");
    }
    if options.import_registry_file && options.registry_file_path.trim().is_empty() {
        return Err("registry import was selected without a .reg path");
    }
    if options.import_custom_files && options.custom_files_path.trim().is_empty() {
        return Err("custom file import was selected without a source path");
    }
    if options.custom_username && options.username.trim().is_empty() {
        return Err("custom user name was selected without a user name");
    }
    if options.custom_volume_label && options.volume_label.trim().is_empty() {
        return Err("custom volume label was selected without a volume label");
    }

    Ok(validated_is_nt5
        || options.remove_shortcut_arrow
        || options.restore_classic_context_menu
        || options.bypass_nro
        || options.disable_windows_update
        || options.disable_windows_defender
        || options.disable_uac
        || options.disable_device_encryption
        || options.remove_uwp_apps
        || migrate_wifi
        || options.run_script_during_deploy
        || options.run_script_first_login
        || options.import_custom_drivers
        || options.import_storage_controller_drivers
        || options.import_registry_file
        || options.import_custom_files
        || options.custom_username
        || options.custom_volume_label
        || options.win7_inject_usb3_driver
        || options.win7_inject_nvme_driver)
}

pub(super) fn run_requested_direct_operation<E, F>(requested: bool, operation: F) -> Result<(), E>
where
    F: FnOnce() -> Result<(), E>,
{
    if requested {
        operation()?;
    }
    Ok(())
}

impl ProductionInstallBackend {
    pub(super) fn legacy_advanced(
        intent: &StartInstallIntent,
    ) -> crate::core::advanced_options::AdvancedOptions {
        (&intent.options.advanced_options).into()
    }

    /// Hard-link when the source already lives on the staging volume (no second copy of the data),
    /// otherwise copy. Any hard-link failure falls back to a plain copy.
    fn link_or_copy_file(source: &Path, destination: &Path) -> std::io::Result<()> {
        if destination.exists() {
            std::fs::remove_file(destination)?;
        }
        if std::fs::hard_link(source, destination).is_ok() {
            return Ok(());
        }
        std::fs::copy(source, destination).map(|_| ())
    }

    fn link_or_copy_directory(source: &Path, destination: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(destination)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            let target = destination.join(entry.file_name());
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                Self::link_or_copy_directory(&entry.path(), &target)?;
            } else if file_type.is_file() {
                Self::link_or_copy_file(&entry.path(), &target)?;
            }
        }
        Ok(())
    }

    pub(super) fn same_volume(left: &Path, right: &Path) -> bool {
        let letter = |path: &Path| {
            path.to_str()
                .filter(|text| text.as_bytes().get(1) == Some(&b':'))
                .and_then(|text| text.chars().next())
                .map(|letter| letter.to_ascii_uppercase())
        };
        letter(left).is_some() && letter(left) == letter(right)
    }

    /// Deploy script, first-logon script, registry file and custom files staged for PE.
    pub(super) fn planned_advanced_input_bytes(intent: &StartInstallIntent) -> u64 {
        let advanced = &intent.options.advanced_options;
        let mut total = 0_u64;
        for (enabled, path) in [
            (
                advanced.run_script_during_deploy,
                advanced.deploy_script_path.trim(),
            ),
            (
                advanced.run_script_first_login,
                advanced.first_login_script_path.trim(),
            ),
            (
                advanced.import_registry_file,
                advanced.registry_file_path.trim(),
            ),
        ] {
            if enabled && !path.is_empty() {
                total = total.saturating_add(
                    std::fs::metadata(path)
                        .map(|metadata| metadata.len())
                        .unwrap_or(0),
                );
            }
        }
        let custom_files = advanced.custom_files_path.trim();
        if advanced.import_custom_files && !custom_files.is_empty() {
            total = total
                .saturating_add(Self::directory_size_checked(Path::new(custom_files)).unwrap_or(0));
        }
        total
    }

    /// "Import custom driver directory": staged below `user_drivers\custom`, which PE injects for
    /// every target version. A source on the staging volume is hard-linked, not copied again.
    pub(super) fn stage_custom_driver_directory(
        intent: &StartInstallIntent,
        root_for: &dyn Fn(&str) -> PathBuf,
    ) {
        let advanced = &intent.options.advanced_options;
        let custom_path = advanced.custom_drivers_path.trim();
        if !advanced.import_custom_drivers || custom_path.is_empty() {
            return;
        }
        let source = Path::new(custom_path);
        match Self::directory_has_inf_checked(source) {
            Ok(true) => {
                let destination = root_for(custom_path).join("custom");
                match Self::link_or_copy_directory(source, &destination) {
                    Ok(()) => log::info!(
                        "[Driver] custom driver directory staged for PE: {} -> {}",
                        source.display(),
                        destination.display()
                    ),
                    Err(error) => log::warn!(
                        "[Driver] custom driver directory could not be staged and was skipped: {error}"
                    ),
                }
            }
            Ok(false) => log::warn!(
                "[Driver] custom driver directory contains no INF and was skipped: {}",
                source.display()
            ),
            Err(error) => log::warn!(
                "[Driver] custom driver directory is unavailable and was skipped: {}",
                error.detail
            ),
        }
    }

    /// Deploy script, first-logon script, registry file and custom files for PE. They travel in
    /// the authenticated user-driver tree below `__advanced`; PE applies each one best-effort.
    pub(super) fn stage_advanced_inputs(
        intent: &StartInstallIntent,
        root_for: &dyn Fn(&str) -> PathBuf,
    ) {
        let advanced = &intent.options.advanced_options;
        for (enabled, source, kind, name) in [
            (
                advanced.run_script_during_deploy,
                advanced.deploy_script_path.trim(),
                "deploy_script",
                "deploy.bat",
            ),
            (
                advanced.run_script_first_login,
                advanced.first_login_script_path.trim(),
                "first_login_script",
                "firstlogon.bat",
            ),
            (
                advanced.import_registry_file,
                advanced.registry_file_path.trim(),
                "registry_import",
                "import.reg",
            ),
        ] {
            if !enabled || source.is_empty() {
                continue;
            }
            let directory = root_for(source).join("__advanced").join(kind);
            let result = std::fs::create_dir_all(&directory)
                .and_then(|()| Self::link_or_copy_file(Path::new(source), &directory.join(name)));
            match result {
                Ok(()) => log::info!("[ADVANCED INPUT] staged {kind} for PE: {source}"),
                Err(error) => log::warn!(
                    "[ADVANCED INPUT] {kind} could not be staged and was skipped: {error}"
                ),
            }
        }
        let custom_files = advanced.custom_files_path.trim();
        if advanced.import_custom_files && !custom_files.is_empty() {
            let destination = root_for(custom_files)
                .join("__advanced")
                .join("custom_files");
            match Self::link_or_copy_directory(Path::new(custom_files), &destination) {
                Ok(()) => log::info!("[ADVANCED INPUT] staged custom files for PE: {custom_files}"),
                Err(error) => log::warn!(
                    "[ADVANCED INPUT] custom files could not be staged and were skipped: {error}"
                ),
            }
        }
    }

    pub(super) fn copy_directory(source: &Path, destination: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(destination)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            let destination = destination.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                Self::copy_directory(&entry.path(), &destination)?;
            } else {
                std::fs::copy(entry.path(), destination)?;
            }
        }
        Ok(())
    }
}
