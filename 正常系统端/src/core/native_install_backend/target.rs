use super::*;

pub(super) fn partition_matches_stable_identity(
    partition: &Partition,
    identity: crate::core::native_install_executor::StableTargetIdentity,
) -> bool {
    if !identity.matches_components(
        partition.disk_number,
        partition.partition_number,
        partition.disk_size_bytes,
        partition.partition_offset_bytes,
        partition.partition_size_bytes,
    ) {
        return false;
    }
    let Some(letter) = partition.letter.chars().next() else {
        return false;
    };
    match lr_core::windows_storage::stable_volume_identity(letter) {
        Ok(actual) => identity.matches_stable_volume(actual),
        Err(error) => {
            // The exact physical range already matched above. An unreadable identity token
            // (filtered storage stack) is not evidence of a different partition.
            log::warn!(
                "[NATIVE INSTALL TARGET] cannot re-probe stable identity for {}: {error}; the exact extent matched, continuing",
                partition.letter
            );
            true
        }
    }
}

pub(super) fn dependency_drive_letter(original: &Path, resolved: &Path) -> Option<char> {
    lr_core::windows_storage::path_drive_letter(resolved)
        .or_else(|| lr_core::windows_storage::path_drive_letter(original))
}

pub(super) fn dependency_kind_may_lack_local_extent(
    kind: lr_core::windows_storage::DriveKind,
) -> bool {
    matches!(
        kind,
        lr_core::windows_storage::DriveKind::Optical | lr_core::windows_storage::DriveKind::RamDisk
    )
}

pub(super) fn image_format_dependencies(intent: &StartInstallIntent) -> Vec<(&'static str, &Path)> {
    let mut dependencies = vec![("source image", Path::new(&intent.image_path))];
    if !intent.image_backing_path.trim().is_empty() {
        dependencies.push(("backing ISO image", Path::new(&intent.image_backing_path)));
    }
    dependencies
}

impl ProductionInstallBackend {
    pub(super) fn refresh_target(
        &mut self,
        context: &InstallExecutionContext,
    ) -> Result<(), InstallBackendError> {
        let identity = context.stable_target.ok_or_else(|| {
            InstallBackendError::new("missing_stable_target", "stable target identity is absent")
        })?;
        let partitions = DiskManager::get_partitions()
            .map_err(|error| Self::error("enumerate_partitions", error))?;
        let target = partitions
            .iter()
            .find(|partition| partition_matches_stable_identity(partition, identity))
            .ok_or_else(|| {
                InstallBackendError::new(
                    "target_identity_changed",
                    format!(
                        "disk {} partition {} no longer exists or has no usable drive letter",
                        identity.disk_number, identity.partition_number
                    ),
                )
            })?;
        let known_service_partition = matches!(
            target.partition_kind,
            Some(
                lr_core::windows_storage::PartitionKind::EfiSystem
                    | lr_core::windows_storage::PartitionKind::MicrosoftReserved
                    | lr_core::windows_storage::PartitionKind::Recovery
            )
        );
        if !target.install_target_eligible && !known_service_partition {
            log::warn!(
                "[NATIVE INSTALL TARGET] the role of {} cannot be read from the partition table (restricted storage); continuing with the user-selected volume",
                target.letter
            );
        } else if !target.install_target_eligible {
            return Err(InstallBackendError::new(
                "target_is_hidden_or_service_partition",
                "the current canonical disk layout no longer identifies the selected extent as an ordinary installable user-data partition",
            ));
        }
        if target.letter.trim().is_empty() {
            return Err(InstallBackendError::new(
                "target_has_no_letter",
                "the verified target partition has no drive letter",
            ));
        }
        self.target.clone_from(&target.letter);
        self.target_style = target.partition_style;
        self.partitions = partitions;
        Ok(())
    }

    #[cfg(not(feature = "non-elevated-tests"))]
    pub(super) fn refresh_target_after_partition_scripts(
        &mut self,
        context: &InstallExecutionContext,
    ) -> Result<(), InstallBackendError> {
        let identity = context.stable_target.ok_or_else(|| {
            InstallBackendError::new("missing_stable_target", "stable target identity is absent")
        })?;
        for attempt in 0..4 {
            std::thread::sleep(std::time::Duration::from_millis(if attempt == 0 {
                800
            } else {
                500
            }));
            if self.refresh_target(context).is_ok() {
                return Ok(());
            }
        }

        let free = DiskManager::find_available_drive_letter().ok_or_else(|| {
            InstallBackendError::new(
                "no_free_drive_letter",
                "no free drive letter is available for the verified target partition",
            )
        })?;
        let offset = crate::core::quick_partition::get_physical_disks()
            .into_iter()
            .find(|disk| disk.disk_number == identity.disk_number)
            .and_then(|disk| {
                disk.partitions
                    .into_iter()
                    .find(|partition| partition.partition_number == identity.partition_number)
            })
            .map(|partition| partition.offset_bytes)
            .ok_or_else(|| {
                InstallBackendError::new(
                    "target_identity_changed",
                    "verified target partition disappeared before drive-letter assignment",
                )
            })?;
        let expected_layout = lr_core::windows_storage::disk_layout_snapshot(identity.disk_number)
            .map_err(|error| Self::error("target_layout_snapshot", error))?;
        lr_core::windows_storage::assign_partition_drive_letter_checked(
            identity.disk_number,
            offset,
            free,
            &expected_layout,
        )
        .map_err(|error| Self::error("assign_target_letter", error))?;
        log::info!(
            "[NATIVE INSTALL] assigned drive {free}: to disk {} partition {} through VDS",
            identity.disk_number,
            identity.partition_number,
        );

        for attempt in 0..4 {
            std::thread::sleep(std::time::Duration::from_millis(if attempt == 0 {
                800
            } else {
                500
            }));
            if self.refresh_target(context).is_ok() {
                return Ok(());
            }
        }
        Err(InstallBackendError::new(
            "target_identity_changed",
            format!(
                "disk {} partition {} no longer exists or could not be assigned a drive letter",
                identity.disk_number, identity.partition_number,
            ),
        ))
    }

    fn reject_format_dependency_on_target(
        target_letter: char,
        target_identity: lr_core::windows_storage::VolumeIdentity,
        name: &str,
        path: &Path,
    ) -> Result<(), InstallBackendError> {
        let resolved = std::fs::canonicalize(path)
            .map_err(|error| Self::error("resolve_format_dependency", error))?;
        let Some(source_letter) = dependency_drive_letter(path, &resolved) else {
            return Err(InstallBackendError::new(
                "unverifiable_format_dependency",
                format!(
                    "cannot prove that {name} is separate from the local target because it has no drive-letter identity"
                ),
            ));
        };
        if source_letter.eq_ignore_ascii_case(&target_letter) {
            return Err(InstallBackendError::new(
                "format_dependency_on_target",
                format!("{name} is stored on the target volume {target_letter}:"),
            ));
        }
        if matches!(
            lr_core::windows_storage::drive_kind(source_letter),
            Ok(lr_core::windows_storage::DriveKind::Remote)
        ) {
            return Err(InstallBackendError::new(
                "unverifiable_network_format_dependency",
                format!(
                    "cannot prove that network-mapped {name} is not backed by a loopback share on target {target_letter}:"
                ),
            ));
        }
        match lr_core::windows_storage::volume_identity(source_letter) {
            Ok(source_identity)
                if source_identity.disk_number == target_identity.disk_number
                    && source_identity.offset_bytes == target_identity.offset_bytes =>
            {
                Err(InstallBackendError::new(
                    "format_dependency_on_target",
                    format!("{name} resolves to the target volume {target_letter}:"),
                ))
            }
            Ok(_) => Ok(()),
            Err(error) => {
                if matches!(
                    lr_core::windows_storage::drive_kind(source_letter),
                    Ok(kind) if dependency_kind_may_lack_local_extent(kind)
                ) {
                    // A mounted read-only ISO cannot alias the selected writable local target. A
                    // WinPE RAM disk also cannot be the selected local-disk target once the drive
                    // letters differ; it commonly has no physical disk extent for the IOCTL.
                    // Network mappings remain fail-closed because a loopback share can reside on
                    // the target volume even though GetDriveTypeW reports DRIVE_REMOTE.
                    log::debug!(
                        "[NATIVE INSTALL] physical identity unavailable for {name} on {source_letter}: {error}"
                    );
                    Ok(())
                } else {
                    Err(InstallBackendError::new(
                        "resolve_format_dependency_identity",
                        format!(
                            "cannot prove that {name} on {source_letter}: is separate from target {target_letter}: {error}"
                        ),
                    ))
                }
            }
        }
    }

    pub(super) fn validate_direct_target_dependencies(
        &self,
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
    ) -> Result<(), InstallBackendError> {
        let plan = Self::format_plan_for_intent(&self.target, intent)?;
        let letter =
            plan.drive.chars().next().ok_or_else(|| {
                InstallBackendError::new("format_target", "target drive is empty")
            })?;
        let stable = context.stable_target.ok_or_else(|| {
            InstallBackendError::new("missing_stable_target", "stable target identity is absent")
        })?;
        if !lr_core::windows_storage::same_stable_volume_identity(
            stable.stable_volume,
            intent.target_stable_identity,
        ) {
            return Err(InstallBackendError::new(
                "stable_target_token_mismatch",
                "execution context and install intent authorize different stable volumes",
            ));
        }
        let target_identity = lr_core::windows_storage::VolumeIdentity {
            disk_number: stable.disk_number,
            offset_bytes: stable.partition_offset_bytes,
            extent_length_bytes: stable.partition_size_bytes,
        };
        let running_windows = lr_core::windows_storage::current_windows_drive_letter()
            .map_err(|error| Self::error("resolve_running_windows_volume", error))?;
        if running_windows.eq_ignore_ascii_case(&letter) {
            return Err(InstallBackendError::new(
                "format_running_windows_volume",
                format!("target {letter}: is the current running Windows volume"),
            ));
        }
        match lr_core::windows_storage::volume_identity(running_windows) {
            Ok(running_identity)
                if running_identity.disk_number == target_identity.disk_number
                    && running_identity.offset_bytes == target_identity.offset_bytes =>
            {
                return Err(InstallBackendError::new(
                    "format_running_windows_volume",
                    format!(
                        "target {letter}: resolves to the current running Windows physical volume"
                    ),
                ));
            }
            Ok(_) => {}
            Err(error)
                if matches!(
                    lr_core::windows_storage::drive_kind(running_windows),
                    Ok(lr_core::windows_storage::DriveKind::RamDisk)
                ) =>
            {
                log::debug!(
                    "[NATIVE INSTALL] running Windows is on RAM disk {running_windows}: physical extents unavailable: {error}"
                );
            }
            Err(error) => {
                return Err(Self::error("resolve_running_windows_identity", error));
            }
        }
        for (name, path) in image_format_dependencies(intent) {
            Self::reject_format_dependency_on_target(letter, target_identity, name, path)?;
        }
        let executable = std::env::current_exe()
            .map_err(|error| Self::error("resolve_running_executable", error))?;
        Self::reject_format_dependency_on_target(
            letter,
            target_identity,
            "running executable and log directory",
            &executable,
        )?;
        if !intent.options.custom_unattend_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "custom unattended file",
                Path::new(&intent.options.custom_unattend_path),
            )?;
        }
        let advanced = &intent.options.advanced_options;
        if advanced.import_custom_drivers && !advanced.custom_drivers_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "custom driver directory",
                Path::new(&advanced.custom_drivers_path),
            )?;
        }
        if advanced.run_script_during_deploy && !advanced.deploy_script_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "deployment script",
                Path::new(&advanced.deploy_script_path),
            )?;
        }
        if advanced.run_script_first_login && !advanced.first_login_script_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "first-login script",
                Path::new(&advanced.first_login_script_path),
            )?;
        }
        if advanced.import_registry_file && !advanced.registry_file_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "registry file",
                Path::new(&advanced.registry_file_path),
            )?;
        }
        if advanced.import_custom_files && !advanced.custom_files_path.trim().is_empty() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "custom file directory",
                Path::new(&advanced.custom_files_path),
            )?;
        }
        if self.driver_backup.exists() {
            Self::reject_format_dependency_on_target(
                letter,
                target_identity,
                "exported driver backup",
                &self.driver_backup,
            )?;
        }
        Ok(())
    }

    pub(super) fn format_target_compat(
        &self,
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
    ) -> Result<(), InstallBackendError> {
        let plan = Self::format_plan_for_intent(&self.target, intent)?;
        let letter =
            plan.drive.chars().next().ok_or_else(|| {
                InstallBackendError::new("format_target", "target drive is empty")
            })?;
        let stable = context.stable_target.ok_or_else(|| {
            InstallBackendError::new("missing_stable_target", "stable target identity is absent")
        })?;
        if !lr_core::windows_storage::same_stable_volume_identity(
            stable.stable_volume,
            intent.target_stable_identity,
        ) {
            return Err(InstallBackendError::new(
                "stable_target_token_mismatch",
                "execution context and install intent authorize different stable volumes",
            ));
        }
        lr_core::windows_storage::format_drive_with_options_stable_checked(
            letter,
            intent.target_stable_identity,
            &lr_core::windows_storage::FormatOptions {
                file_system: lr_core::windows_storage::FileSystem::Ntfs,
                label: plan.volume_label,
                allocation_unit_size: 0,
                quick: true,
                force_dismount: true,
            },
        )
        .map_err(|error| Self::error("format_target", error))
    }

    pub(super) fn format_plan_for_intent(
        target: &str,
        intent: &StartInstallIntent,
    ) -> Result<native_install_compat::FormatCompatibilityPlan, InstallBackendError> {
        let advanced = &intent.options.advanced_options;
        let label = (advanced.custom_volume_label && !advanced.volume_label.trim().is_empty())
            .then_some(advanced.volume_label.as_str());
        native_install_compat::build_format_plan(target, label)
            .map_err(|error| Self::error("invalid_format_plan", error))
    }

    pub(super) fn deactivate_xp_sibling_partitions(&self) -> Result<(), InstallBackendError> {
        let identities = self
            .partitions
            .iter()
            .map(|partition| PartitionIdentity {
                letter: partition.letter.as_str(),
                disk_number: partition.disk_number,
            })
            .collect::<Vec<_>>();
        let inventory = crate::core::quick_partition::get_physical_disks();
        let mut changed = Vec::new();
        for letter in native_install_compat::sibling_inactive_letters(&self.target, &identities) {
            let letter_char = letter
                .chars()
                .next()
                .map(|value| value.to_ascii_uppercase());
            let partition = inventory.iter().find_map(|disk| {
                disk.partitions
                    .iter()
                    .find(|partition| {
                        partition
                            .drive_letter
                            .map(|value| value.to_ascii_uppercase())
                            == letter_char
                    })
                    .map(|partition| {
                        (
                            disk.disk_number,
                            partition.offset_bytes,
                            partition.is_active,
                        )
                    })
            });
            let result = partition
                .ok_or_else(|| anyhow::anyhow!("cannot resolve sibling partition {letter}:"))
                .and_then(|(disk_number, offset, was_active)| {
                    let expected_layout =
                        lr_core::windows_storage::disk_layout_snapshot(disk_number)?;
                    lr_core::windows_storage::set_mbr_active_checked(
                        disk_number,
                        offset,
                        false,
                        &expected_layout,
                    )
                    .map_err(anyhow::Error::from)?;
                    changed.push((disk_number, offset, was_active));
                    Ok(())
                });
            if let Err(error) = result {
                let mut rollback_errors = Vec::new();
                for (disk_number, offset, was_active) in changed.into_iter().rev() {
                    let rollback = lr_core::windows_storage::disk_layout_snapshot(disk_number)
                        .and_then(|layout| {
                            lr_core::windows_storage::set_mbr_active_checked(
                                disk_number,
                                offset,
                                was_active,
                                &layout,
                            )
                        });
                    if let Err(rollback) = rollback {
                        rollback_errors.push(rollback.to_string());
                    }
                }
                let detail = if rollback_errors.is_empty() {
                    error.to_string()
                } else {
                    format!(
                        "{error}; additionally failed to restore sibling active flags: {}",
                        rollback_errors.join("; ")
                    )
                };
                return Err(Self::error("deactivate_xp_sibling_partition", detail));
            }
        }
        Ok(())
    }

    pub(super) fn ensure_mbr_signature(&self, disk_number: u32) -> Result<(), InstallBackendError> {
        match lr_core::windows_storage::mbr_signature(disk_number)
            .map_err(|error| Self::error("read_mbr_signature", error))?
        {
            Some(signature) if signature != 0 => {
                log::info!(
                    "[NATIVE INSTALL] disk {disk_number} keeps MBR signature {signature:08X}"
                );
                Ok(())
            }
            None => {
                // Legacy BCDBoot/Bootsect and VDS bootIndicator are MBR-only operations. A GPT
                // readback here is not an optional signature condition: continuing would write
                // BIOS files and then fail (or partially mutate state) while setting active.
                Err(InstallBackendError::new(
                    "legacy_boot_requires_mbr",
                    format!(
                        "disk {disk_number} is not MBR; refusing the Legacy boot and active-partition path"
                    ),
                ))
            }
            Some(0) => {
                // A zero-signature disk cannot produce the stable MBR identity required by the
                // direct-install authorization. Do not reopen a possibly reused PhysicalDriveN
                // and invent an identity during boot repair.
                Err(InstallBackendError::new(
                    "unstable_zero_mbr_signature",
                    format!(
                        "disk {disk_number} has a zero MBR signature and cannot be safely rebound; initialize its signature in the checked partitioning workflow and restart installation"
                    ),
                ))
            }
            Some(_) => unreachable!("the non-zero signature guard covers every other u32"),
        }
    }
}
