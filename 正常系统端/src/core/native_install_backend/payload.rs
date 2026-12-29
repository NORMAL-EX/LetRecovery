use super::*;

pub(super) fn capture_nonempty_auxiliary_tree(
    lock: lr_core::install_source_lock::LockedInstallTree,
) -> Result<
    Option<(
        lr_core::install_source_lock::LockedInstallTree,
        Vec<lr_core::install_source_lock::LockedSourceArtifactIdentity>,
    )>,
    String,
> {
    let artifacts = lock.artifact_identities()?;
    Ok((!artifacts.is_empty()).then_some((lock, artifacts)))
}

impl ProductionInstallBackend {
    pub(super) fn persist_pca_package(&self) -> Result<(), InstallBackendError> {
        let Some(package) = self.pca_package.as_ref() else {
            return Ok(());
        };
        let destination =
            Path::new(&self.data_dir()?).join(lr_core::pca_compat::STAGED_PACKAGE_RELATIVE_PATH);
        package
            .persist_to(&destination)
            .map_err(|error| Self::error("persist_pca_package", error))?;
        let actual = std::fs::symlink_metadata(&destination)
            .map_err(|error| Self::error("measure_staged_pca_package", error))?;
        let expected = self
            .staging_payload_budget
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "staging_budget_missing",
                    "data capacity budget is missing before PCA staging",
                )
            })?
            .pca_bytes;
        if !actual.is_file() || actual.file_type().is_symlink() || actual.len() != expected {
            return Err(InstallBackendError::new(
                "staged_pca_size_changed",
                format!("planned {expected} bytes, staged {} bytes", actual.len()),
            ));
        }
        Ok(())
    }

    pub(super) fn directory_size_checked(source: &Path) -> Result<u64, InstallBackendError> {
        let metadata = std::fs::symlink_metadata(source)
            .map_err(|error| Self::error("inspect_xp_source", error))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(InstallBackendError::new(
                "unsafe_xp_source_entry",
                format!(
                    "XP source is not an ordinary directory: {}",
                    source.display()
                ),
            ));
        }
        let mut size = 0_u64;
        for entry in
            std::fs::read_dir(source).map_err(|error| Self::error("read_xp_source", error))?
        {
            let entry = entry.map_err(|error| Self::error("read_xp_source_entry", error))?;
            let metadata = entry
                .metadata()
                .map_err(|error| Self::error("inspect_xp_source_entry", error))?;
            let file_type = entry
                .file_type()
                .map_err(|error| Self::error("inspect_xp_source_entry", error))?;
            if file_type.is_symlink() {
                return Err(InstallBackendError::new(
                    "unsafe_xp_source_entry",
                    format!("XP source contains a link: {}", entry.path().display()),
                ));
            }
            if file_type.is_dir() {
                size = size
                    .checked_add(Self::directory_size_checked(&entry.path())?)
                    .ok_or_else(|| {
                        InstallBackendError::new(
                            "directory_size_overflow",
                            format!("directory size overflows u64: {}", source.display()),
                        )
                    })?;
            } else if file_type.is_file() {
                size = size.checked_add(metadata.len()).ok_or_else(|| {
                    InstallBackendError::new(
                        "directory_size_overflow",
                        format!("directory size overflows u64: {}", source.display()),
                    )
                })?;
            } else {
                return Err(InstallBackendError::new(
                    "unsafe_xp_source_entry",
                    format!(
                        "XP source contains a special entry: {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(size)
    }

    fn copy_xp_tree(
        source: &Path,
        destination: &Path,
        total: u64,
        copied: &mut u64,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        std::fs::create_dir_all(destination)
            .map_err(|error| Self::error("create_staged_xp_directory", error))?;
        for entry in
            std::fs::read_dir(source).map_err(|error| Self::error("read_xp_source", error))?
        {
            if cancellation.is_cancelled() {
                return Err(InstallBackendError::cancelled(
                    "XP source copy was cancelled",
                ));
            }
            let entry = entry.map_err(|error| Self::error("read_xp_source_entry", error))?;
            let file_type = entry
                .file_type()
                .map_err(|error| Self::error("inspect_xp_source_entry", error))?;
            let target = destination.join(entry.file_name());
            if file_type.is_symlink() {
                return Err(InstallBackendError::new(
                    "unsafe_xp_source_entry",
                    format!("XP source contains a link: {}", entry.path().display()),
                ));
            }
            if file_type.is_dir() {
                Self::copy_xp_tree(
                    &entry.path(),
                    &target,
                    total,
                    copied,
                    reporter,
                    cancellation,
                )?;
            } else if file_type.is_file() {
                let bytes = std::fs::copy(entry.path(), &target)
                    .map_err(|error| Self::error("copy_xp_source_file", error))?;
                *copied = copied.saturating_add(bytes);
                let percentage = if total == 0 {
                    100
                } else {
                    (copied
                        .saturating_mul(100)
                        .checked_div(total)
                        .unwrap_or(0)
                        .min(100)) as u8
                };
                Self::report(
                    reporter,
                    InstallExecutionPhase::CopySourceImage,
                    percentage,
                    crate::tr!("正在暂存 XP/2003 安装源..."),
                );
            } else {
                return Err(InstallBackendError::new(
                    "unsafe_xp_source_entry",
                    format!(
                        "XP source contains a special entry: {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn copy_xp_source(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let source = Path::new(&intent.image_path);
        let arch = lr_core::xp_i386::validate_i386_source(source)
            .map_err(|error| Self::error("invalid_xp_source", error))?;
        let sibling_i386 = (arch == "AMD64")
            .then(|| source.parent().map(|parent| parent.join("I386")))
            .flatten()
            .filter(|path| path.is_dir());
        let mut total = Self::directory_size_checked(source)?;
        if let Some(sibling) = sibling_i386.as_ref() {
            total = total.saturating_add(Self::directory_size_checked(sibling)?);
        }

        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| Self::error("stage_xp_clock", error))?
            .as_nanos();
        let root_name = format!("xp-source-{}-{nonce}", std::process::id());
        let data_dir = PathBuf::from(self.data_dir()?);
        let final_root = data_dir.join(&root_name);
        let temporary_root = data_dir.join(format!(".{root_name}.partial"));
        let mut copied = 0_u64;
        let result = (|| {
            Self::copy_xp_tree(
                source,
                &temporary_root.join(arch),
                total,
                &mut copied,
                reporter,
                cancellation,
            )?;
            if let Some(sibling) = sibling_i386.as_ref() {
                Self::copy_xp_tree(
                    sibling,
                    &temporary_root.join("I386"),
                    total,
                    &mut copied,
                    reporter,
                    cancellation,
                )?;
            }
            if copied != total {
                return Err(InstallBackendError::new(
                    "staged_xp_source_size_mismatch",
                    format!("expected {total} bytes, copied {copied} bytes"),
                ));
            }
            lr_core::xp_i386::validate_i386_source(&temporary_root.join(arch))
                .map_err(|error| Self::error("staged_xp_source_invalid", error))?;
            std::fs::rename(&temporary_root, &final_root)
                .map_err(|error| Self::error("commit_staged_xp_source", error))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&temporary_root);
        }
        result?;
        self.staged_image_name = Some(root_name);
        self.staged_xp_source_arch = Some(arch.to_string());
        Ok(())
    }

    pub(super) fn stage_uefiseven(&self) -> Result<(), InstallBackendError> {
        let source = crate::utils::path::get_uefiseven_dir();
        let destination = Path::new(&self.data_dir()?).join("uefiseven");
        lr_core::boot_pca::verify_uefiseven_package(&source)
            .map_err(|error| Self::error("verify_uefiseven_source", error))?;
        if destination.exists() {
            std::fs::remove_dir_all(&destination)
                .map_err(|error| Self::error("clear_uefiseven_stage", error))?;
        }
        std::fs::create_dir_all(&destination)
            .map_err(|error| Self::error("create_uefiseven_stage", error))?;
        for name in ["bootx64.efi", "UefiSeven.ini"] {
            let from = source.join(name);
            std::fs::copy(&from, destination.join(name))
                .map_err(|error| Self::error("copy_uefiseven_stage", error))?;
        }
        lr_core::boot_pca::verify_uefiseven_package(&destination)
            .map_err(|error| Self::error("verify_staged_uefiseven", error))?;
        let actual = lr_core::driver::measure_plain_tree_logical_bytes(&destination)
            .map_err(|error| Self::error("measure_staged_uefiseven", error))?;
        let expected = self
            .staging_payload_budget
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "staging_budget_missing",
                    "data capacity budget is missing before UefiSeven staging",
                )
            })?
            .uefiseven_bytes;
        if actual != expected {
            return Err(InstallBackendError::new(
                "staged_uefiseven_size_changed",
                format!("planned {expected} bytes, staged {actual} bytes"),
            ));
        }
        Ok(())
    }

    /// Manifest record for a staged file on the primary data volume or on a scattered volume.
    /// The relative path of a scattered file automatically starts with its
    /// `LetRecovery_Scatter_<token>` directory.
    fn scatter_artifact_record(
        &self,
        identity: &lr_core::install_source_lock::LockedSourceArtifactIdentity,
        role: lr_core::handoff_manifest::ArtifactRole,
        ordinal: u32,
    ) -> Result<lr_core::handoff_manifest::ArtifactRecord, InstallBackendError> {
        let primary_error =
            match crate::core::install_config::ConfigFileManager::public_artifact_record(
                self.data_partition()?,
                identity,
                role,
                ordinal,
            ) {
                Ok(record) => return Ok(record),
                Err(error) => error,
            };
        if let Some(scatter) = self.scattered_staging.as_ref() {
            for partition in scatter.secondary_partitions() {
                if let Ok(record) =
                    crate::core::install_config::ConfigFileManager::public_artifact_record(
                        &partition, identity, role, ordinal,
                    )
                {
                    return Ok(record);
                }
            }
        }
        Err(Self::error(
            "build_pe_manifest_record",
            format!("{primary_error:#}"),
        ))
    }

    pub(super) fn write_pe_install_config(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let staged_name = self.staged_image_name.as_deref().ok_or_else(|| {
            InstallBackendError::new("staged_image_missing", "source image has not been staged")
        })?;
        let pca = self.pca_package.as_ref().map(|package| PcaCompatConfig {
            package: lr_core::pca_compat::STAGED_PACKAGE_RELATIVE_PATH.to_string(),
            sha256: package.sha256().to_string(),
            image_index: package.image_index(),
            target_build: package.target().build,
            target_architecture: package.target().architecture,
        });
        let mut prepared_dual_boot_plan = None;
        let effective_target = if let lr_core::custom_install::CustomInstallPlan::DualBoot(plan) =
            &intent.options.custom_install_plan
        {
            if let Some(transaction) = self.dual_boot_transaction.as_ref() {
                prepared_dual_boot_plan = Some(transaction.plan().clone());
                transaction.target_partition()
            } else {
                let transaction = crate::core::disk::DiskManager::prepare_dual_boot_target(plan)
                    .map_err(|error| {
                        placement::dual_boot_error("prepare_dual_boot_target", error)
                    })?;
                let target = transaction.target_partition();
                prepared_dual_boot_plan = Some(transaction.plan().clone());
                self.dual_boot_transaction = Some(transaction);
                target
            }
        } else {
            intent.target_partition.clone()
        };
        let mut config =
            intent.to_install_config(staged_name, lr_core::active_engine().as_u8(), pca.as_ref());
        let staged_software = self
            .prepared_software_packages
            .as_deref()
            .unwrap_or(&intent.options.advanced_options.preinstalled_software);
        config.preinstalled_software_config = if staged_software.is_empty() {
            String::new()
        } else {
            lr_core::software_install::encode_selected_packages(staged_software)
                .map_err(|error| Self::error("encode_preinstalled_software_config", error))?
        };
        config.target_partition.clone_from(&effective_target);
        if self.in_place_target_staging {
            // The payload lives on the target volume itself. PE never formats it; the user's
            // format / personal-file choices are kept and PE maps "format" to an in-place deletion
            // of the old system that preserves every LetRecovery_ directory.
            config.in_place_target_staging = true;
        }
        if let Some(plan) = prepared_dual_boot_plan {
            config.custom_install_plan = lr_core::custom_install::CustomInstallPlan::DualBoot(plan);
        }
        if let lr_core::custom_install::CustomInstallPlan::RepartitionAllDisks(plan) =
            &mut config.custom_install_plan
        {
            let data_letter = lr_core::windows_storage::path_drive_letter(Path::new(&format!(
                "{}\\",
                self.data_partition()?.trim_end_matches(['\\', '/'])
            )))
            .ok_or_else(|| {
                InstallBackendError::new(
                    "invalid_full_disk_staging_partition",
                    "full-disk staging partition has no drive letter",
                )
            })?;
            let staging = lr_core::windows_storage::volume_identity(data_letter)
                .map_err(|error| Self::error("capture_full_disk_staging_extent", error))?;
            plan.preserved_staging = plan
                .disks
                .iter()
                .find(|disk| disk.diagnostic_disk_number == staging.disk_number)
                .map(|disk| lr_core::custom_install::PreservedStagingExtent {
                    disk_locator_token: disk.locator_token.clone(),
                    offset_bytes: staging.offset_bytes,
                    length_bytes: staging.extent_length_bytes,
                });
            lr_core::custom_install::validate_full_disk_plan(plan)
                .map_err(|error| Self::error("validate_full_disk_staging_plan", error))?;
            // PE rebuilds a disk that also holds the staging volume around that volume (in front of
            // it and, when needed, behind it). Check the same staging-aware layout now, in normal
            // Windows, instead of failing after the reboot.
            if let Some(staging_disk) = plan
                .disks
                .iter()
                .find(|disk| disk.diagnostic_disk_number == staging.disk_number)
            {
                let staging_end = staging
                    .offset_bytes
                    .saturating_add(staging.extent_length_bytes);
                // A capacity query failure only makes this pre-check conservative (nothing is
                // planned behind the staging volume); PE plans again with its own reading.
                let disk_capacity =
                    lr_core::windows_storage::disk_layout_snapshot(staging.disk_number)
                        .map(|snapshot| snapshot.disk_size_bytes)
                        .or_else(|_| lr_core::windows_storage::vds_disk_size(staging.disk_number))
                        .unwrap_or(staging_end)
                        .max(staging_end);
                lr_core::custom_install::plan_full_disk_layout_around_staging(
                    staging_disk.style,
                    staging_disk.role,
                    disk_capacity,
                    staging.offset_bytes,
                    staging.extent_length_bytes,
                    plan.windows_partition_bytes,
                )
                .map_err(|error| {
                    InstallBackendError::new(
                        "full_disk_staging_leaves_no_room",
                        format!(
                            "安装文件暂存分区位于要清空的硬盘上，除去暂存分区后剩余空间不足以建立新的系统分区（{error}）。请把安装文件暂存到其它硬盘或 U 盘后再试"
                        ),
                    )
                })?;
            }
        }
        if intent.options.export_drivers && self.scattered_drivers_unavailable {
            config.restore_drivers = false;
            config.driver_action_mode = 0;
            log::warn!("[SCATTER] 当前系统驱动导出失败，PE 配置已设为不导入旧驱动");
        } else if intent.options.export_drivers
            && intent.options.driver_action == DriverAction::AutoImport
        {
            let driver_root = Path::new(&self.data_dir()?).join("drivers");
            let has_payload = match self.scattered_staging.as_ref() {
                Some(scatter) => drivers::scattered_driver_export_has_payload(
                    &scatter.existing_data_dirs(),
                    &driver_root,
                ),
                None => drivers::automatic_driver_export_has_payload(&driver_root),
            };
            if !has_payload.map_err(|error| Self::error("verify_empty_pe_driver_backup", error))? {
                // Older PE packages treat any existing driver directory as importable. Encode the
                // verified empty result explicitly so they never invoke DISM on a manifest-only
                // directory.
                config.restore_drivers = false;
                config.driver_action_mode = 0;
                log::info!("[Driver] 当前系统没有第三方 OEM 驱动；PE 配置已明确跳过驱动导入");
            }
        }
        if intent.options.is_xp_i386 {
            config.xp_source_arch = self.staged_xp_source_arch.clone().ok_or_else(|| {
                InstallBackendError::new(
                    "staged_xp_arch_missing",
                    "XP source architecture has not been staged",
                )
            })?;
        }
        let auth_key = lr_core::handoff_auth::SessionAuthKey::generate()
            .map_err(|error| Self::error("generate_pe_handoff_auth", error))?;
        let staged_root = self.image_data_dir()?.join(staged_name);
        let identities = if intent.options.is_xp_i386 {
            let source_arch = self.staged_xp_source_arch.as_deref().ok_or_else(|| {
                InstallBackendError::new(
                    "staged_xp_arch_missing",
                    "XP source architecture has not been staged",
                )
            })?;
            let lock = lr_core::install_source_lock::LockedInstallTree::acquire(
                &staged_root.join(source_arch),
            )
            .map_err(|error| Self::error("lock_pe_xp_source_manifest", error))?;
            let identities = lock
                .artifact_identities()
                .map_err(|error| Self::error("capture_pe_xp_source_manifest", error))?;
            self.pe_xp_source_lock = Some(lock);
            identities
        } else if self.scattered_image_layout != ScatteredImageLayout::Directory {
            for lock in &self.scattered_image_locks {
                lock.verify_binding_unchanged()
                    .map_err(|error| Self::error("scattered_image_changed", error))?;
            }
            self.scattered_image_locks
                .iter()
                .map(|lock| lock.identity().clone())
                .collect::<Vec<_>>()
        } else if let Some(lock) = self.pe_source_lock.as_ref() {
            let expected = std::fs::canonicalize(&staged_root)
                .map_err(|error| Self::error("canonicalize_pe_install_source", error))?;
            if lock.selected_path() != expected {
                return Err(InstallBackendError::new(
                    "staged_install_source_lock_mismatch",
                    "held PE source lock does not identify the configured staged image",
                ));
            }
            lock.artifact_identities()
                .map_err(|error| Self::error("capture_pe_install_source_manifest", error))?
        } else {
            let lock =
                lr_core::install_source_lock::LockedInstallSourceSet::acquire_pinned_original(
                    &staged_root,
                )
                .map_err(|error| Self::error("lock_pe_install_source_manifest", error))?;
            let identities = lock
                .artifact_identities()
                .map_err(|error| Self::error("capture_pe_install_source_manifest", error))?;
            self.pe_source_lock = Some(lock);
            identities
        };
        let receipt_matches = self.scattered_image_layout == ScatteredImageLayout::Directory
            && Self::receipt_matches_manifest_identities(
                self.staged_source_image_receipt.as_ref(),
                &staged_root,
                &config,
                &identities,
            )?;
        config.source_image_verified =
            receipt_matches && self.pe_supports_source_image_verification_receipt;
        if receipt_matches && !config.source_image_verified {
            log::info!(
                "[IMAGE VERIFY] authenticated PE has no receipt capability; omitting the optional field and retaining legacy PE full verification"
            );
        }
        if let ScatteredImageLayout::Chunks {
            length,
            sha256,
            expanded_bytes,
            verified,
            ..
        } = &self.scattered_image_layout
        {
            config.image_chunked = true;
            config.image_chunked_length = *length;
            config.image_chunked_sha256 = sha256.clone();
            config.image_expanded_bytes = *expanded_bytes;
            config.source_image_verified =
                *verified && self.pe_supports_source_image_verification_receipt;
        }
        if self.scattered_staging.is_some() {
            if let Some(pe_path) = self.pe_path.as_ref() {
                if !crate::core::pe::supports_scattered_staging(pe_path) {
                    log::warn!(
                        "[SCATTER] 所选 PE 没有声明 scattered-staging-v1；如果 PE 里的 LetRecoveryPE 是旧版本，它无法读取放在其他分区的文件，请用新版 PE端 重新打包 PE"
                    );
                }
            }
        }
        let role = if intent.options.is_xp_i386 {
            lr_core::handoff_manifest::ArtifactRole::XpSourceFile
        } else if matches!(
            self.scattered_image_layout,
            ScatteredImageLayout::Chunks { .. }
        ) {
            lr_core::handoff_manifest::ArtifactRole::InstallImageChunk
        } else {
            lr_core::handoff_manifest::ArtifactRole::InstallImageSpan
        };
        let mut source_artifacts = identities
            .iter()
            .enumerate()
            .map(|(ordinal, identity)| {
                let ordinal = u32::try_from(ordinal).map_err(|_| {
                    Self::error(
                        "build_pe_install_source_manifest",
                        "install artifact ordinal overflow",
                    )
                })?;
                self.scatter_artifact_record(identity, role, ordinal)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let data_dir = PathBuf::from(self.data_dir()?);
        #[cfg(feature = "ci-automation")]
        if let Some(run_id) = ci_drivers::ci_stale_disabled_driver_scenario_run_id() {
            if intent.options.export_drivers {
                return Err(InstallBackendError::new(
                    "ci_stale_driver_scenario_mismatch",
                    "CI stale disabled-driver scenario requires driver export to be disabled",
                ));
            }
            ci_drivers::stage_ci_stale_disabled_driver_fixture(&data_dir, &run_id).map_err(
                |error| Self::error("ci_drivers::stage_ci_stale_disabled_driver_fixture", error),
            )?;
        }
        if !config.pca_compat_package.is_empty() {
            let lock = lr_core::install_source_lock::LockedPlainArtifact::acquire(
                &data_dir.join(&config.pca_compat_package),
            )
            .map_err(|error| Self::error("lock_pe_pca_manifest", error))?;
            source_artifacts.push(self.scatter_artifact_record(
                lock.identity(),
                lr_core::handoff_manifest::ArtifactRole::PcaPackage,
                0,
            )?);
            self.pe_auxiliary_file_locks.push(lock);
        }
        let include_preserved_drivers = drivers::should_include_preserved_driver_tree(
            intent.options.export_drivers,
            config.driver_action_mode,
            config.restore_drivers,
        );
        for (relative, role) in [
            (
                "drivers",
                lr_core::handoff_manifest::ArtifactRole::PreservedDriver,
            ),
            (
                "user_drivers",
                lr_core::handoff_manifest::ArtifactRole::UserDriver,
            ),
            (
                "uefiseven",
                lr_core::handoff_manifest::ArtifactRole::UefiSevenFile,
            ),
            (
                "preinstalled_software",
                lr_core::handoff_manifest::ArtifactRole::PreinstalledSoftware,
            ),
        ] {
            // Scattered staging mirrors the same relative layout below every volume's data
            // directory. Ordinals stay contiguous per role across all of them.
            let bases = match self.scattered_staging.as_ref() {
                Some(scatter) => scatter.existing_data_dirs(),
                None => vec![data_dir.clone()],
            };
            if relative == "drivers" && !include_preserved_drivers {
                if bases.iter().any(|base| base.join(relative).exists()) {
                    log::info!(
                        "[PE HANDOFF] ignoring stale preserved-driver directory because the current task has no driver payload"
                    );
                }
                continue;
            }
            let mut next_ordinal = 0_u32;
            for base in bases {
                let root = base.join(relative);
                if !root.is_dir() {
                    continue;
                }
                let lock = lr_core::install_source_lock::LockedInstallTree::acquire(&root)
                    .map_err(|error| Self::error("lock_pe_auxiliary_manifest", error))?;
                let Some((lock, artifacts)) = capture_nonempty_auxiliary_tree(lock)
                    .map_err(|error| Self::error("capture_pe_auxiliary_manifest", error))?
                else {
                    // Optional downloads and optional driver groups may legitimately yield no
                    // files. Their producing phase already enforces any feature-specific
                    // mandatory result; an undeclared empty directory is not an authenticated
                    // artifact and must not convert a usable installation into a failure.
                    log::info!(
                        "[PE HANDOFF] ignoring empty optional auxiliary directory: {}",
                        root.display()
                    );
                    continue;
                };
                for identity in &artifacts {
                    let ordinal = next_ordinal;
                    next_ordinal = next_ordinal.checked_add(1).ok_or_else(|| {
                        Self::error(
                            "build_pe_auxiliary_manifest",
                            "auxiliary artifact ordinal overflow",
                        )
                    })?;
                    source_artifacts.push(self.scatter_artifact_record(identity, role, ordinal)?);
                }
                self.pe_auxiliary_tree_locks.push(lock);
            }
        }
        #[cfg(feature = "ci-automation")]
        let ci_stale_driver_manifest_receipt =
            if let Some(run_id) = ci_drivers::ci_stale_disabled_driver_scenario_run_id() {
                if intent.options.export_drivers
                    || config.driver_action_mode != 0
                    || config.restore_drivers
                    || include_preserved_drivers
                {
                    return Err(InstallBackendError::new(
                    "ci_stale_driver_scenario_mismatch",
                    "CI stale disabled-driver scenario did not retain the disabled driver policy",
                ));
                }
                let preserved_driver_artifact_count = source_artifacts
                    .iter()
                    .filter(|artifact| {
                        artifact.role == lr_core::handoff_manifest::ArtifactRole::PreservedDriver
                    })
                    .count();
                let run_fixture_artifact_count_any_role = source_artifacts
                    .iter()
                    .filter(|artifact| artifact.relative_path.contains(&run_id))
                    .count();
                Some((
                    run_id,
                    source_artifacts.len(),
                    preserved_driver_artifact_count,
                    run_fixture_artifact_count_any_role,
                ))
            } else {
                None
            };
        let private_wifi_profile = intent
            .options
            .advanced_options
            .migrate_wifi
            .then_some(intent.options.advanced_options.wifi_profile_xml.as_bytes());
        let auto_staging_source_length_before_bytes = self
            .staging_transaction
            .as_ref()
            .map(crate::core::disk::PreparedStagingTransaction::source_length_before_bytes);
        let protected_bitlocker_secret =
            crate::core::install_config::collect_bitlocker_secret_best_effort();
        let mut pe_network_payload = None;
        if let Some(pe_path) = self.pe_path.as_deref() {
            let network = crate::core::pe_network::PeNetworkHandoff::prepare(pe_path);
            config.pe_network_payload_length = network.payload_length();
            config.pe_network_payload_sha256 = network.payload_sha256();
            pe_network_payload = network.into_boot_payload();
        }
        // The optional statistics ticket enters the authenticated INI only when the selected PE WIM
        // declares install-report-v1. Older, customized and third-party WIMs validate the INI
        // strictly and would reject the unknown field only after the reboot into PE.
        let install_report =
            crate::core::install_stats::current_ticket().filter(|ticket| ticket.is_valid());
        if install_report.is_some() && !self.pe_supports_install_report {
            log::info!(
                "[INSTALL STATS] 所选 PE 没有声明 install-report-v1，本次不把成功上报凭据交给 PE（安装照常进行）"
            );
        }
        config.install_report = if self.pe_supports_install_report {
            install_report
        } else {
            None
        };
        let mut transaction = crate::core::install_config::ConfigFileManager::write_install_config_transactional_with_private_payloads(
                &effective_target,
                self.data_partition()?,
                &config,
                &auth_key,
                source_artifacts,
                private_wifi_profile,
                auto_staging_source_length_before_bytes,
                protected_bitlocker_secret,
            )
            .map_err(|error| Self::error("write_pe_install_config", error))?;
        #[cfg(feature = "ci-automation")]
        if let Some((run_id, total, preserved, run_fixture)) = ci_stale_driver_manifest_receipt {
            ci_drivers::write_ci_stale_driver_manifest_receipt(
                &run_id,
                total,
                preserved,
                run_fixture,
            )
            .map_err(|error| {
                Self::error("ci_drivers::write_ci_stale_driver_manifest_receipt", error)
            })?;
        }
        self.handoff_auth_key = Some(auth_key);
        if let Some(network) = pe_network_payload {
            transaction.attach_pe_network_payload(network);
        }
        self.install_config_transaction = Some(transaction);
        Ok(())
    }
}
