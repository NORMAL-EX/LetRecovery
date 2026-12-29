use super::*;

/// Distinguishes an exported driver payload from a verified manifest-only empty export. A real INF
/// tree is always importable even when an older WinPE cannot produce topology evidence; the
/// manifest is required only to prove that an otherwise empty directory is a valid zero-package
/// result rather than a damaged export.
pub(super) fn automatic_driver_export_has_payload(driver_root: &Path) -> anyhow::Result<bool> {
    let inf_count = lr_core::driver::count_exported_driver_inf_files(driver_root)?;
    if inf_count != 0 {
        return Ok(true);
    }
    let requirements = lr_core::driver::load_storage_driver_requirements(driver_root)?;
    if !requirements.is_empty() {
        anyhow::bail!(
            "driver export contains no INF packages but declares {} boot-storage requirements",
            requirements.len()
        );
    }
    Ok(false)
}

/// Scattered form of [`automatic_driver_export_has_payload`]: driver packages may live below every
/// scattered data directory, while the storage requirement manifest stays on the primary volume.
pub(super) fn scattered_driver_export_has_payload(
    data_dirs: &[PathBuf],
    primary_driver_root: &Path,
) -> anyhow::Result<bool> {
    let mut inf_count = 0_usize;
    for directory in data_dirs {
        let drivers = directory.join("drivers");
        if !drivers.is_dir() {
            continue;
        }
        match lr_core::driver::count_exported_driver_inf_files(&drivers) {
            Ok(count) => inf_count = inf_count.saturating_add(count),
            Err(error) => log::warn!(
                "[SCATTER] 统计 {} 中的驱动 INF 失败: {error:#}",
                drivers.display()
            ),
        }
    }
    if inf_count != 0 {
        return Ok(true);
    }
    if !primary_driver_root.is_dir() {
        return Ok(false);
    }
    automatic_driver_export_has_payload(primary_driver_root)
}

pub(super) fn should_include_preserved_driver_tree(
    export_requested: bool,
    driver_action_mode: u8,
    restore_drivers: bool,
) -> bool {
    export_requested && (driver_action_mode != 0 || restore_drivers)
}

/// Replaces the Driver Store preflight inventory with DISM's authoritative materialized result and
/// proves that the selected volume still has room for every unmaterialized payload. The fixed 2 GiB
/// headroom was allocated with the partition and may be consumed by filesystem overhead; requiring
/// it again here would double-count it and reject valid formatted volumes. A larger DISM tree is
/// not itself an error; insufficient current capacity is.
pub(super) fn reconcile_exported_driver_budget(
    budget: &mut StagingPayloadBudget,
    actual_driver_bytes: u64,
    current_free_bytes: u64,
) -> Result<(u64, u64), InstallBackendError> {
    let planned_driver_bytes = budget.exported_driver_bytes;
    let mut reconciled = *budget;
    reconciled.exported_driver_bytes = actual_driver_bytes;
    let materialized_payload_bytes = actual_driver_bytes
        .checked_add(reconciled.pca_bytes)
        .ok_or_else(|| {
            InstallBackendError::new(
                "staging_materialized_size_overflow",
                "materialized PCA and driver bytes overflow u64",
            )
        })?;
    let remaining_required_bytes = reconciled
        .remaining_required_bytes_after(materialized_payload_bytes)
        .ok_or_else(|| {
            InstallBackendError::new(
                "staging_remaining_size_invalid",
                "reconciled staging budget cannot represent the remaining payload",
            )
        })?;
    let remaining_payload_bytes = reconciled
        .remaining_payload_bytes_after(materialized_payload_bytes)
        .ok_or_else(|| {
            InstallBackendError::new(
                "staging_remaining_size_invalid",
                "reconciled staging budget cannot represent the remaining payload",
            )
        })?;
    if current_free_bytes < remaining_payload_bytes {
        return Err(InstallBackendError::new(
            "staging_capacity_after_driver_export",
            format!(
                "DISM materialized {actual_driver_bytes} driver bytes (preflight {planned_driver_bytes}); the selected volume now has {current_free_bytes} free bytes but {remaining_payload_bytes} bytes are still required for the remaining payload (the fixed 2 GiB headroom was already allocated with the volume)"
            ),
        ));
    }
    *budget = reconciled;
    Ok((planned_driver_bytes, remaining_required_bytes))
}

impl ProductionInstallBackend {
    fn run_driver_export(intent: &StartInstallIntent, destination: &Path) -> anyhow::Result<()> {
        let dism = crate::core::dism::Dism::new();
        let destination = destination.to_string_lossy();
        if intent.options.driver_action == DriverAction::AutoImport {
            dism.export_drivers_for_automatic_restore(&destination)
        } else {
            dism.export_drivers(&destination)
        }
        .map(|_| ())
    }

    /// Scattered driver export. DISM writes one destination directory, so the export goes
    /// directly to a volume that can hold the whole estimate (primary first). When no single volume
    /// can, DISM writes into a temporary directory on the target partition, which WinPE formats
    /// anyway, and whole driver packages are then moved to volumes that have room. A failure is
    /// only a warning: the installation continues without restoring the old drivers.
    pub(super) fn export_drivers_scattered(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let estimate = self
            .staging_payload_budget
            .as_ref()
            .map_or(0, |budget| budget.exported_driver_bytes);
        let result = self.export_drivers_scattered_inner(intent, estimate);
        match result {
            Ok(actual) => {
                log::info!(
                    "[SCATTER] 当前系统驱动已导出并分散保存: 预估={estimate} 实际={actual} 字节"
                );
            }
            Err(error) => {
                log::warn!("[SCATTER] 导出当前系统驱动失败，本次安装继续但不恢复旧驱动: {error:#}");
                self.scattered_drivers_unavailable = true;
                if let Some(scatter) = self.scattered_staging.as_ref() {
                    for directory in scatter.existing_data_dirs() {
                        let drivers = directory.join("drivers");
                        if drivers.exists() {
                            if let Err(error) = std::fs::remove_dir_all(&drivers) {
                                log::warn!(
                                    "[SCATTER] 清理未完成的驱动目录 {} 失败: {error}",
                                    drivers.display()
                                );
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn export_drivers_scattered_inner(
        &mut self,
        intent: &StartInstallIntent,
        estimate: u64,
    ) -> anyhow::Result<u64> {
        use anyhow::Context as _;

        self.scattered_drivers_unavailable = false;
        let scatter = self
            .scattered_staging
            .as_mut()
            .context("scattered staging state is missing")?;
        for directory in scatter.existing_data_dirs() {
            let drivers = directory.join("drivers");
            if drivers.exists() {
                std::fs::remove_dir_all(&drivers)
                    .with_context(|| format!("clear old driver directory {}", drivers.display()))?;
            }
        }
        let primary = scatter.primary_letter();
        let primary_drivers = scatter.data_dir_for(primary)?.join("drivers");
        let candidates = scatter.candidates(true);
        if let Some(letter) =
            lr_core::data_staging::choose_volume_for_unit(&candidates, estimate, 0, Some(primary))
        {
            let destination = scatter.data_dir_for(letter)?.join("drivers");
            Self::run_driver_export(intent, &destination)?;
            if letter != primary {
                Self::move_driver_requirements_to_primary(&destination, &primary_drivers)?;
            }
            let (actual, _) = crate::core::scattered_staging::measure_tree(&destination);
            scatter.record_placed(letter, actual);
            log::info!("[SCATTER] 驱动整体导出到 {letter}:");
            return Ok(actual);
        }

        let target_letter = intent
            .target_partition
            .chars()
            .next()
            .map(|letter| letter.to_ascii_uppercase())
            .context("target partition has no drive letter")?;
        let target_free =
            crate::core::scattered_staging::volume_free_bytes(target_letter).unwrap_or(0);
        if target_free
            < estimate.saturating_add(lr_core::data_staging::SCATTER_SECONDARY_RESERVE_BYTES)
        {
            let (letter, _, _) = candidates
                .iter()
                .copied()
                .max_by_key(|(letter, available, _)| (*available, std::cmp::Reverse(*letter)))
                .context("no scattered volume is available for drivers")?;
            log::warn!(
                "[SCATTER] 没有分区能确定放下约 {estimate} 字节的驱动，目标分区也没有临时空间；尝试直接导出到剩余最多的 {letter}:"
            );
            let destination = scatter.data_dir_for(letter)?.join("drivers");
            Self::run_driver_export(intent, &destination)?;
            if letter != primary {
                Self::move_driver_requirements_to_primary(&destination, &primary_drivers)?;
            }
            let (actual, _) = crate::core::scattered_staging::measure_tree(&destination);
            scatter.record_placed(letter, actual);
            return Ok(actual);
        }

        struct ScratchDirectory(PathBuf);
        impl Drop for ScratchDirectory {
            fn drop(&mut self) {
                if let Err(error) = std::fs::remove_dir_all(&self.0) {
                    if error.kind() != std::io::ErrorKind::NotFound {
                        log::warn!(
                            "[SCATTER] 删除驱动临时目录 {} 失败，可手动删除: {error}",
                            self.0.display()
                        );
                    }
                }
            }
        }
        let scratch = ScratchDirectory(PathBuf::from(format!(
            "{target_letter}:\\LetRecovery_DriverExport_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |value| value.as_millis())
        )));
        std::fs::create_dir_all(&scratch.0)
            .with_context(|| format!("create driver scratch {}", scratch.0.display()))?;
        log::info!(
            "[SCATTER] 驱动先导出到目标分区临时目录 {}，再按驱动包分散到各分区",
            scratch.0.display()
        );
        Self::run_driver_export(intent, &scratch.0)?;
        let requirements_name = lr_core::driver::STORAGE_DRIVER_REQUIREMENTS_FILE;
        let mut total = 0_u64;
        let mut entries = std::fs::read_dir(&scratch.0)
            .with_context(|| format!("enumerate driver scratch {}", scratch.0.display()))?
            .collect::<std::io::Result<Vec<_>>>()
            .context("read driver scratch entry")?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name();
            let source = entry.path();
            if name
                .to_str()
                .is_some_and(|value| value.eq_ignore_ascii_case(requirements_name))
            {
                std::fs::create_dir_all(&primary_drivers)?;
                crate::core::scattered_staging::move_entry(&source, &primary_drivers.join(&name))
                    .with_context(|| format!("move {}", source.display()))?;
                continue;
            }
            let (bytes, largest) = crate::core::scattered_staging::measure_tree(&source);
            let letter = scatter.choose_for_unit(bytes, largest);
            let destination = scatter.data_dir_for(letter)?.join("drivers").join(&name);
            crate::core::scattered_staging::move_entry(&source, &destination)
                .with_context(|| format!("move driver package {}", source.display()))?;
            scatter.record_placed(letter, bytes);
            total = total.saturating_add(bytes);
        }
        drop(scratch);
        Ok(total)
    }

    fn move_driver_requirements_to_primary(
        exported: &Path,
        primary_drivers: &Path,
    ) -> anyhow::Result<()> {
        let name = lr_core::driver::STORAGE_DRIVER_REQUIREMENTS_FILE;
        let source = exported.join(name);
        if !source.is_file() {
            log::warn!("[SCATTER] 驱动导出目录中没有 {name}，PE 将无法确认启动存储驱动覆盖情况");
            return Ok(());
        }
        std::fs::create_dir_all(primary_drivers)?;
        crate::core::scattered_staging::move_entry(&source, &primary_drivers.join(name))?;
        Ok(())
    }

    pub(super) fn directory_has_inf_checked(directory: &Path) -> Result<bool, InstallBackendError> {
        if !directory.exists() {
            return Ok(false);
        }
        let mut pending = vec![directory.to_path_buf()];
        while let Some(path) = pending.pop() {
            let metadata = std::fs::symlink_metadata(&path)
                .map_err(|error| Self::error("inspect_user_driver_directory", error))?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(InstallBackendError::new(
                    "unsafe_user_driver_directory",
                    format!(
                        "user driver path is not an ordinary directory: {}",
                        path.display()
                    ),
                ));
            }
            let entries = std::fs::read_dir(&path)
                .map_err(|error| Self::error("read_user_driver_directory", error))?;
            for entry in entries {
                let entry = entry
                    .map_err(|error| Self::error("read_user_driver_directory_entry", error))?;
                let path = entry.path();
                let file_type = entry
                    .file_type()
                    .map_err(|error| Self::error("inspect_user_driver_entry", error))?;
                if file_type.is_symlink() {
                    return Err(InstallBackendError::new(
                        "unsafe_user_driver_entry",
                        format!("user driver tree contains a link: {}", path.display()),
                    ));
                }
                if file_type.is_dir() {
                    pending.push(path);
                } else if file_type.is_file()
                    && path
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("inf"))
                {
                    return Ok(true);
                } else if !file_type.is_file() {
                    return Err(InstallBackendError::new(
                        "unsafe_user_driver_entry",
                        format!(
                            "user driver tree contains a special entry: {}",
                            path.display()
                        ),
                    ));
                }
            }
        }
        Ok(false)
    }

    /// Scattered user-driver staging. A version directory with loose INF files at its top level
    /// stays together because such an INF may reference files in its subdirectories; otherwise
    /// every top-level package directory is placed independently. Any failure skips only the
    /// affected optional package.
    fn stage_user_drivers_scattered(&mut self) -> Result<(), InstallBackendError> {
        let scatter = self.scattered_staging.as_mut().ok_or_else(|| {
            InstallBackendError::new(
                "scattered_staging_missing",
                "scattered staging state is missing before user-driver staging",
            )
        })?;
        for directory in scatter.existing_data_dirs() {
            let old = directory.join("user_drivers");
            if old.exists() {
                if let Err(error) = std::fs::remove_dir_all(&old) {
                    log::warn!(
                        "[SCATTER] 清理旧用户驱动目录 {} 失败: {error}",
                        old.display()
                    );
                }
            }
        }
        for version in ["win7", "win8", "win10", "win11"] {
            let source = crate::utils::path::get_drivers_dir().join(version);
            match Self::directory_has_inf_checked(&source) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(error) => {
                    log::warn!(
                        "[Driver] optional user-driver directory {version} is unavailable and was skipped: {}",
                        error.detail
                    );
                    continue;
                }
            }
            let entries = match std::fs::read_dir(&source) {
                Ok(entries) => entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .collect::<Vec<_>>(),
                Err(error) => {
                    log::warn!(
                        "[SCATTER] 读取用户驱动目录 {} 失败，已跳过: {error}",
                        source.display()
                    );
                    continue;
                }
            };
            let root_has_inf = entries.iter().any(|path| {
                path.is_file()
                    && path
                        .extension()
                        .and_then(|value| value.to_str())
                        .is_some_and(|value| value.eq_ignore_ascii_case("inf"))
            });
            let units: Vec<(PathBuf, PathBuf)> = if root_has_inf {
                vec![(source.clone(), PathBuf::new())]
            } else {
                let mut units = Vec::new();
                let loose = entries
                    .iter()
                    .filter(|path| path.is_file())
                    .cloned()
                    .collect::<Vec<_>>();
                for path in entries.iter().filter(|path| path.is_dir()) {
                    if let Some(name) = path.file_name() {
                        units.push((path.clone(), PathBuf::from(name)));
                    }
                }
                for path in loose {
                    if let Some(name) = path.file_name() {
                        units.push((path.clone(), PathBuf::from(name)));
                    }
                }
                units
            };
            for (unit_source, relative) in units {
                let (bytes, largest) = crate::core::scattered_staging::measure_tree(&unit_source);
                let letter = scatter.choose_for_unit(bytes, largest);
                let base = match scatter.data_dir_for(letter) {
                    Ok(base) => base.join("user_drivers").join(version),
                    Err(error) => {
                        log::warn!(
                            "[SCATTER] 无法在 {letter}: 准备用户驱动目录，已跳过: {error:#}"
                        );
                        continue;
                    }
                };
                let destination = if relative.as_os_str().is_empty() {
                    base
                } else {
                    base.join(&relative)
                };
                match crate::core::scattered_staging::copy_entry(&unit_source, &destination) {
                    Ok(()) => scatter.record_placed(letter, bytes),
                    Err(error) => {
                        log::warn!(
                            "[SCATTER] 用户驱动 {} 复制到 {letter}: 失败，已跳过: {error}",
                            unit_source.display()
                        );
                        let _ = if destination.is_dir() {
                            std::fs::remove_dir_all(&destination)
                        } else {
                            std::fs::remove_file(&destination)
                        };
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn stage_user_drivers(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        if self.scattered_staging.is_some() {
            self.stage_user_drivers_scattered()?;
            // Optional user payloads go to the data directory on the same volume as their source
            // (hard links, no second copy of the data); otherwise to the first data directory.
            let data_dirs = self
                .scattered_staging
                .as_ref()
                .map(|scatter| scatter.existing_data_dirs())
                .unwrap_or_default();
            if let Some(first) = data_dirs.first() {
                let root_for = |source: &str| {
                    data_dirs
                        .iter()
                        .find(|directory| Self::same_volume(Path::new(source), directory))
                        .unwrap_or(first)
                        .join("user_drivers")
                };
                Self::stage_custom_driver_directory(intent, &root_for);
                Self::stage_advanced_inputs(intent, &root_for);
            }
            return Ok(());
        }
        let root = Path::new(&self.data_dir()?).join("user_drivers");
        if root.exists() {
            std::fs::remove_dir_all(&root)
                .map_err(|error| Self::error("clear_user_driver_stage", error))?;
        }
        for version in ["win7", "win8", "win10", "win11"] {
            let source = crate::utils::path::get_drivers_dir().join(version);
            let has_inf = match Self::directory_has_inf_checked(&source) {
                Ok(value) => value,
                Err(error) => {
                    log::warn!(
                        "[Driver] optional user-driver directory {version} is unavailable and was skipped: {}",
                        error.detail
                    );
                    continue;
                }
            };
            if !has_inf {
                continue;
            }
            if let Err(error) = Self::copy_directory(&source, &root.join(version)) {
                log::warn!(
                    "[Driver] optional user-driver directory {version} could not be staged and was skipped: {error}"
                );
            }
        }
        let staging_root = root.clone();
        let root_for = |_: &str| staging_root.clone();
        Self::stage_custom_driver_directory(intent, &root_for);
        Self::stage_advanced_inputs(intent, &root_for);
        let actual = if root.exists() {
            lr_core::driver::measure_plain_tree_logical_bytes(&root)
                .map_err(|error| Self::error("measure_staged_user_drivers", error))?
        } else {
            0
        };
        let expected = self
            .staging_payload_budget
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "staging_budget_missing",
                    "data capacity budget is missing before user-driver staging",
                )
            })?
            .user_driver_bytes;
        if actual > expected {
            return Err(InstallBackendError::new(
                "staged_user_driver_size_exceeded_plan",
                format!("planned {expected} bytes, staged {actual} bytes"),
            ));
        }
        if actual != expected {
            log::warn!(
                "[DATA CAPACITY] optional user drivers used fewer bytes than planned: planned={}, actual={}",
                expected,
                actual
            );
        }
        Ok(())
    }

    pub(super) fn verify_storage_driver_preflight(
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        if !intent
            .options
            .advanced_options
            .import_storage_controller_drivers
        {
            return Ok(());
        }
        let hardware_ids = lr_core::driver::list_present_hardware_ids()
            .map_err(|error| Self::error("storage_driver_hardware_enumeration", error))?;
        let packages = lr_core::storage_driver_match::select_builtin_storage_driver_packages(
            hardware_ids.iter().map(String::as_str),
        )
        .map_err(|error| Self::error("storage_driver_selection", error))?;
        let root = crate::utils::path::get_drivers_dir().join("storage_controller");
        for package in packages {
            let directory = root.join(package.directory_name());
            lr_core::storage_driver_match::verify_builtin_storage_driver_package(
                package, &directory,
            )
            .map_err(|error| Self::error("storage_driver_package_verification", error))?;
        }
        Ok(())
    }

    pub(super) fn process_drivers(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        if !self.driver_backup.exists() {
            // `scattered_drivers_unavailable` also records a tolerated export failure.
            return if intent.options.export_drivers
                && intent.options.driver_action != DriverAction::None
                && !self.scattered_drivers_unavailable
            {
                Err(InstallBackendError::new(
                    "driver_backup_missing",
                    "the requested driver backup directory is missing",
                ))
            } else {
                Ok(())
            };
        }
        let backup = self.driver_backup.to_string_lossy();
        match intent.options.driver_action {
            DriverAction::AutoImport => {
                if !automatic_driver_export_has_payload(&self.driver_backup)
                    .map_err(|error| Self::error("verify_empty_driver_backup", error))?
                {
                    std::fs::remove_dir_all(&self.driver_backup)
                        .map_err(|error| Self::error("clear_empty_driver_backup", error))?;
                    log::info!(
                        "[Driver] 当前系统没有第三方 OEM 驱动；直接安装路径安全跳过驱动导入"
                    );
                    return Ok(());
                }
                let import_result = crate::core::dism::Dism::new()
                    .add_drivers_offline(&format!("{}\\", self.target), &backup);
                match import_result {
                    Ok(()) => {
                        // Standard DISM accepted the complete exported set. This is authoritative
                        // and is the stop condition; a second inventory gate would only add a
                        // mutable postcondition after the supported write already succeeded.
                        log::info!(
                            "[Driver] standard DISM accepted every preserved INF; no additional storage inventory gate is required"
                        );
                    }
                    Err(import_error) => {
                        match lr_core::driver::load_storage_driver_requirements(&self.driver_backup)
                        {
                            Err(manifest_error) => {
                                // An old/minimal WinPE may export OEM packages but be unable to
                                // establish the source disk's ConfigMgr ancestry. Without proven
                                // requirements there is no factual basis for promoting one rejected
                                // optional package to a boot-storage failure.
                                log::warn!(
                                    "[Driver] some preserved packages were rejected, and this WinPE could not produce topology-proven boot-storage requirements; installation continues with the drivers accepted by DISM: import={import_error:#}; evidence={manifest_error:#}"
                                );
                            }
                            Ok(requirements) => {
                                let proven = requirements
                                    .iter()
                                    .filter(|requirement| requirement.is_topology_proven())
                                    .count();
                                if proven == 0 {
                                    log::warn!(
                                        "[Driver] some preserved packages were rejected, but the manifest contains no topology-proven boot-storage requirement; installation continues: {import_error:#}"
                                    );
                                } else {
                                    match lr_core::driver::verify_offline_storage_driver_requirements(
                                        Path::new(&self.target),
                                        &self.driver_backup,
                                    ) {
                                        Ok(_) => log::warn!(
                                            "[Driver] optional packages were rejected, but all {proven} topology-proven boot-storage requirements are covered by the offline DriverStore; installation continues: {import_error:#}"
                                        ),
                                        Err(error) => log::warn!(
                                            "[Driver] boot-storage driver coverage is unconfirmed (for example Intel VMD); installation continues, switch VMD off in the firmware setup if the new system cannot boot: {error:#}; import={import_error:#}"
                                        ),
                                    }
                                }
                            }
                        }
                    }
                }
                if let Err(error) = std::fs::remove_dir_all(&self.driver_backup) {
                    log::warn!(
                        "[Driver] imported driver staging cleanup failed after the boot-critical result was completed; installation continues: {error}"
                    );
                }
            }
            DriverAction::SaveOnly => {
                let destination = PathBuf::from(format!("{}\\LetRecovery_Drivers", self.target));
                if let Err(error) = Self::copy_directory(&self.driver_backup, &destination) {
                    log::warn!(
                        "[Driver] 保存旧驱动到 {} 失败，安装继续: {error}",
                        destination.display()
                    );
                }
                if let Err(error) = std::fs::remove_dir_all(&self.driver_backup) {
                    log::warn!(
                        "[Driver] preserved driver staging cleanup failed after the requested copy completed; installation continues: {error}"
                    );
                }
            }
            DriverAction::None => {}
        }
        Ok(())
    }

    pub(super) fn inject_versioned_user_drivers(
        &self,
        is_xp: bool,
    ) -> Result<(), InstallBackendError> {
        if is_xp {
            return Ok(());
        }
        let ntdll = Path::new(&self.target)
            .join("Windows")
            .join("System32")
            .join("ntdll.dll");
        let Some((major, minor, build, _)) = crate::core::system_utils::get_file_version(&ntdll)
        else {
            log::warn!("[NATIVE INSTALL] cannot identify target version for user drivers");
            return Ok(());
        };
        let family = native_install_compat::classify_windows_version(major, minor, build);
        let Some(source) = native_install_compat::user_driver_source(
            &crate::utils::path::get_drivers_dir(),
            family,
        ) else {
            return Ok(());
        };
        if !match Self::directory_has_inf_checked(&source) {
            Ok(value) => value,
            Err(error) => {
                log::warn!(
                    "[NATIVE INSTALL] optional user drivers were skipped: {}",
                    error.detail
                );
                false
            }
        } {
            return Ok(());
        }
        if let Err(error) = crate::core::dism::Dism::new()
            .add_drivers_offline(&format!("{}\\", self.target), &source.to_string_lossy())
        {
            log::warn!("[NATIVE INSTALL] optional user drivers were skipped: {error}");
        }
        Ok(())
    }
}
