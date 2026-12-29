use super::*;

pub(super) fn dual_boot_error(code: &'static str, error: anyhow::Error) -> InstallBackendError {
    if let Some(capacity) = error.downcast_ref::<crate::core::disk::DualBootSourceTooSmall>() {
        InstallBackendError::new("dual_boot_source_too_small", capacity.to_string())
    } else {
        ProductionInstallBackend::error(code, error)
    }
}

/// Add the optional persistent data/staging volume to a UI-built dual-boot request. The normal
/// Windows transaction performs one Shrink for the combined Windows + data minimum and replaces
/// these requested offsets with the provider's actual readback before publishing the handoff.
pub(super) fn dual_boot_plan_with_staging(
    plan: &lr_core::custom_install::DualBootPlan,
    staging_required_bytes: u64,
) -> Result<lr_core::custom_install::DualBootPlan, InstallBackendError> {
    if staging_required_bytes == 0 {
        return Err(InstallBackendError::new(
            "dual_boot_staging_empty",
            "dual-boot staging requirement must be non-zero",
        ));
    }
    if plan.data_offset_bytes.is_some() || plan.data_length_bytes != 0 {
        if plan.data_length_bytes < staging_required_bytes {
            return Err(InstallBackendError::new(
                "dual_boot_staging_too_small",
                format!(
                    "planned dual-boot data volume is {} bytes but staging requires at least {staging_required_bytes} bytes",
                    plan.data_length_bytes
                ),
            ));
        }
        return Ok(plan.clone());
    }
    let budget = crate::core::disk::dual_boot_shrink_request(
        plan.source_length_before_bytes,
        plan.target_length_bytes,
        staging_required_bytes,
        None,
    )
    .map_err(|error| dual_boot_error("dual_boot_combined_size_overflow", error))?;
    let source_length_after_bytes = plan.source_length_before_bytes - budget.partition_bytes;
    let target_offset_bytes = plan
        .source_offset_bytes
        .checked_add(source_length_after_bytes)
        .ok_or_else(|| {
            InstallBackendError::new(
                "dual_boot_target_offset_overflow",
                "dual-boot target offset overflows u64",
            )
        })?;
    let data_offset_bytes = target_offset_bytes
        .checked_add(plan.target_length_bytes)
        .ok_or_else(|| {
            InstallBackendError::new(
                "dual_boot_data_offset_overflow",
                "dual-boot data offset overflows u64",
            )
        })?;
    let prepared = lr_core::custom_install::DualBootPlan {
        source_length_after_bytes,
        target_offset_bytes,
        data_offset_bytes: Some(data_offset_bytes),
        data_length_bytes: staging_required_bytes,
        ..plan.clone()
    };
    lr_core::custom_install::validate_dual_boot_plan(&prepared).map_err(|error| {
        InstallBackendError::new(
            "invalid_dual_boot_staging_plan",
            format!("invalid combined dual-boot layout: {error}"),
        )
    })?;
    Ok(prepared)
}

impl ProductionInstallBackend {
    pub(super) fn select_data_partition(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let budget = self.build_staging_payload_budget(intent)?;
        let payload_bytes = budget.payload_bytes().ok_or_else(|| {
            InstallBackendError::new(
                "staging_payload_size_overflow",
                "staging payload component sizes overflow u64",
            )
        })?;
        let required_bytes = budget.required_bytes().ok_or_else(|| {
            InstallBackendError::new(
                "staging_required_size_overflow",
                "staging payload plus 2 GiB headroom overflows u64",
            )
        })?;
        let allow_target_shrink = !matches!(
            intent.options.custom_install_plan,
            lr_core::custom_install::CustomInstallPlan::DualBoot(_)
        );
        #[cfg(feature = "ci-automation")]
        let force_target_shrink = crate::core::pe::ci_force_auto_staging_requested();
        #[cfg(not(feature = "ci-automation"))]
        let force_target_shrink = false;
        // Scattered staging never changes the partition table, so it is available only for an
        // ordinary partition reinstall: a full-disk reinstall erases the other partitions on its
        // disks and a dual-boot installation needs VDS for its new Windows partition anyway.
        let scatter_allowed = matches!(
            intent.options.custom_install_plan,
            lr_core::custom_install::CustomInstallPlan::ReinstallPartition
        ) && !force_target_shrink;
        if scatter_allowed && crate::core::app_config::AppConfig::load().scattered_staging_enabled {
            log::info!(
                "[SCATTER] config.json 已开启 scattered_staging_enabled：不调用 VDS/存储管理 API，直接使用已有分区"
            );
            return self.select_scattered_staging(intent, budget, payload_bytes);
        }
        if scatter_allowed
            && lr_core::windows_storage::physical_storage_restricted(intent.target_disk_number)
        {
            // Filtered storage stacks (hardware-ID spoofers, diskless/restore drivers, or the
            // simulation switch) make VDS / Storage Management unreliable. Never shrink or
            // create partitions there; existing volumes are enough.
            log::warn!(
                "[SCATTER] 目标磁盘 {} 的底层查询受限，不调用 VDS/存储管理 API 改分区，直接使用已有分区暂存",
                intent.target_disk_number
            );
            return self.select_scattered_staging(intent, budget, payload_bytes);
        }
        let shrink_floor = Self::check_target_capacity(intent)?;
        DiskManager::set_target_shrink_floor(shrink_floor);
        let selection = DiskManager::find_suitable_data_partition(
            &intent.target_partition,
            payload_bytes,
            allow_target_shrink,
            force_target_shrink,
        );
        DiskManager::set_target_shrink_floor(0);
        let selected = match selection {
            Ok(selected) => selected,
            Err(error) if scatter_allowed => {
                log::warn!(
                    "[SCATTER] 选择或新建数据分区失败（VDS/存储管理 API 不可用或缩卷失败），改用已有分区分散暂存: {error:#}"
                );
                return self.select_scattered_staging(intent, budget, payload_bytes);
            }
            Err(error) => return Err(Self::error("select_data_partition", error)),
        };
        let selected = if let Some(selected) = selected {
            selected
        } else if scatter_allowed {
            log::warn!(
                "[SCATTER] 没有单个分区能容纳全部文件且无法新建数据分区，改用已有分区分散暂存"
            );
            return self.select_scattered_staging(intent, budget, payload_bytes);
        } else if let lr_core::custom_install::CustomInstallPlan::DualBoot(plan) =
            &intent.options.custom_install_plan
        {
            let plan = dual_boot_plan_with_staging(plan, required_bytes)?;
            let transaction = DiskManager::prepare_dual_boot_target(&plan)
                .map_err(|error| dual_boot_error("prepare_dual_boot_staging", error))?;
            let data_partition = transaction.data_partition().ok_or_else(|| {
                InstallBackendError::new(
                    "dual_boot_staging_missing",
                    "the single dual-boot shrink transaction did not create its data/staging volume",
                )
            })?;
            self.dual_boot_transaction = Some(transaction);
            (data_partition, None)
        } else {
            return Err(InstallBackendError::new(
                "no_data_partition",
                format!(
                    "no data partition has enough space; exact payload is {payload_bytes} bytes and the required total with 2 GiB headroom is {required_bytes} bytes ({:.2} GiB)",
                    required_bytes as f64 / 1024.0 / 1024.0 / 1024.0
                ),
            ));
        };
        self.staging_payload_budget = Some(budget);
        self.staging_transaction = selected.1;
        self.data_partition = Some(selected.0);
        std::fs::create_dir_all(self.data_dir()?)
            .map_err(|error| Self::error("create_data_directory", error))?;
        #[cfg(feature = "ci-automation")]
        if crate::core::pe::ci_force_auto_staging_requested() {
            let transaction = self.staging_transaction.as_ref().ok_or_else(|| {
                InstallBackendError::new(
                    "ci_auto_staging_not_created",
                    "CI requested a target-volume staging transaction but no new staging partition was created",
                )
            })?;
            log::warn!(
                "[CI AUTOMATION] forced auto-staging transaction created: {}",
                transaction.ci_rollback_receipt()
            );
        }
        #[cfg(feature = "ci-automation")]
        if crate::core::pe::ci_after_auto_staging_fault_requested() {
            let transaction = self.staging_transaction.as_ref().ok_or_else(|| {
                InstallBackendError::new(
                    "ci_auto_staging_not_created",
                    "CI fault after_auto_staging requires a newly created staging transaction",
                )
            })?;
            return Err(InstallBackendError::new(
                "ci_fault_after_auto_staging",
                format!(
                    "CI fault injection after_auto_staging: {}; exact rollback remains armed",
                    transaction.ci_rollback_receipt()
                ),
            ));
        }
        Ok(())
    }

    /// Multi-volume scattering, raw image chunks and in-place staging need the PE helper that
    /// declares `scattered-staging-v1`. Checking before any file is written turns an old PE into
    /// a clear message now instead of a failure after the reboot.
    fn require_pe_scatter_support(&self) -> Result<(), InstallBackendError> {
        let Some(pe_path) = self.pe_path.as_deref() else {
            return Ok(());
        };
        if crate::core::pe::supports_scattered_staging(pe_path) {
            return Ok(());
        }
        Err(InstallBackendError::new(
            "scatter_requires_new_pe",
            format!(
                "the selected PE ({}) does not declare scattered-staging-v1; rebuild the PE with the current LetRecoveryPE",
                pe_path.display()
            ),
        ))
    }

    /// Store the payload on existing volumes without creating a partition. One volume is used
    /// when it can hold everything; otherwise the scattered plan distributes it.
    fn select_scattered_staging(
        &mut self,
        intent: &StartInstallIntent,
        budget: StagingPayloadBudget,
        payload_bytes: u64,
    ) -> Result<(), InstallBackendError> {
        use lr_core::data_staging::{ScatterImageDemand, ScatterRequest};

        self.scattered_staging = None;
        self.image_data_dir_override = None;
        self.scattered_image_layout = ScatteredImageLayout::Directory;
        let mut excluded = intent
            .target_partition
            .chars()
            .next()
            .map(|letter| letter.to_ascii_uppercase())
            .into_iter()
            .collect::<Vec<_>>();
        if intent.running_in_pe || DiskManager::is_pe_environment() {
            excluded.push('X');
        }
        let inventory = crate::core::scattered_staging::inventory_existing_volumes(&excluded);
        if inventory.is_empty() {
            log::warn!(
                "[SCATTER] 目标分区之外没有可用的固定分区，尝试目标盘内暂存（不格式化，原地删除旧系统）"
            );
            return self.select_in_place_target_staging(intent, budget, payload_bytes);
        }
        let volumes = inventory
            .iter()
            .map(crate::core::scattered_staging::InventoryVolume::as_scatter_volume)
            .collect::<Vec<_>>();
        let (image_files, image_kind) = if intent.options.is_xp_i386 {
            (vec![budget.image_bytes], None)
        } else {
            Self::source_image_file_sizes(intent)?
        };
        let largest_image_file = image_files.iter().copied().max().unwrap_or(0);
        if let Some(letter) = lr_core::data_staging::select_single_existing_volume(
            &volumes,
            payload_bytes,
            largest_image_file,
        ) {
            log::info!(
                "[SCATTER] 已有分区 {letter}: 能容纳全部文件（{payload_bytes} 字节另加 2 GiB 余量），不分散"
            );
            return self.finish_existing_volume_selection(format!("{letter}:"), budget);
        }
        let image = if intent.options.is_xp_i386 {
            ScatterImageDemand::PrimaryTree {
                bytes: budget.image_bytes,
            }
        } else if image_files.len() > 1 {
            if image_kind == Some(source::StagedImageSetKind::Swm) {
                ScatterImageDemand::IndependentFiles { files: image_files }
            } else {
                ScatterImageDemand::TogetherFiles { files: image_files }
            }
        } else {
            ScatterImageDemand::SingleFile {
                bytes: budget.image_bytes,
                // In-place staging keeps the whole image on the target and never chunks; this
                // branch is only reached for cross-volume scattering.
                chunkable: Self::image_chunking_supported(intent, budget.image_bytes),
            }
        };
        let flexible_bytes = budget
            .exported_driver_bytes
            .saturating_add(budget.user_driver_bytes)
            .saturating_add(budget.preinstalled_software_bytes);
        let request = ScatterRequest {
            volumes,
            image,
            primary_fixed_bytes: budget.pca_bytes.saturating_add(budget.uefiseven_bytes),
            flexible_bytes,
        };
        self.require_pe_scatter_support()?;
        let plan = match lr_core::data_staging::plan_scattered_staging(&request) {
            Ok(plan) => plan,
            Err(error) => {
                log::warn!(
                    "[SCATTER] 已有分区无法容纳全部文件（{error}），尝试目标盘内暂存（不格式化，原地删除旧系统）"
                );
                return self.select_in_place_target_staging(intent, budget, payload_bytes);
            }
        };
        let scatter = crate::core::scattered_staging::ScatterStaging::new(plan, &inventory);
        log::info!("[SCATTER] 分散暂存计划: {}", scatter.describe());
        let primary = scatter.primary_partition();
        self.scattered_staging = Some(scatter);
        self.finish_existing_volume_selection(primary, budget)
    }

    /// Estimated bytes the current old system occupies on the target volume, i.e. what the
    /// pre-write in-place old-system deletion will reclaim. Unknown or query failure yields 0,
    /// which only makes the capacity check stricter.
    fn target_old_system_bytes(intent: &StartInstallIntent) -> u64 {
        let letter = match intent.target_partition.chars().next() {
            Some(letter) => letter.to_ascii_uppercase(),
            None => return 0,
        };
        let (free, total) = match DiskManager::get_volume_space_bytes_public(letter) {
            Some(values) => values,
            None => return 0,
        };
        // Used space is a safe lower bound on what the old-system deletion can reclaim; the real
        // deletion keeps LetRecovery_ directories, but at selection time none exist yet.
        total.saturating_sub(free)
    }

    /// Last-resort staging on the target volume itself. Valid only for an ordinary partition
    /// reinstall (never dual-boot, full-disk or XP text mode): the payload is written into the
    /// target's own LetRecovery_Data, PE deletes the old system in place and applies the image
    /// without formatting. The whole image is stored as one file because it is applied back to the
    /// same volume; raw chunking would add no benefit here.
    fn select_in_place_target_staging(
        &mut self,
        intent: &StartInstallIntent,
        budget: StagingPayloadBudget,
        payload_bytes: u64,
    ) -> Result<(), InstallBackendError> {
        self.scattered_staging = None;
        self.image_data_dir_override = None;
        self.scattered_image_layout = ScatteredImageLayout::Directory;
        // GHO restores sector content over the whole partition and XP text mode owns its own
        // copy step; both would destroy an image staged on the same volume.
        if !matches!(
            intent.options.custom_install_plan,
            lr_core::custom_install::CustomInstallPlan::ReinstallPartition
        ) || intent.options.is_xp_i386
            || intent.is_gho
        {
            return Err(InstallBackendError::new(
                "scatter_no_space",
                "no volume other than the target can hold the installation files and this install mode cannot stage in place",
            ));
        }
        let letter = intent
            .target_partition
            .chars()
            .next()
            .map(|letter| letter.to_ascii_uppercase())
            .ok_or_else(|| {
                InstallBackendError::new(
                    "no_data_partition",
                    "target partition has no drive letter",
                )
            })?;
        let target_free = crate::core::scattered_staging::volume_free_bytes(letter).unwrap_or(0);
        let old_system = Self::target_old_system_bytes(intent);
        let expanded = Self::expanded_image_bytes(intent);
        if !lr_core::data_staging::target_can_host_in_place(
            target_free,
            old_system,
            payload_bytes,
            expanded,
        ) {
            return Err(InstallBackendError::new(
                "scatter_no_space",
                format!(
                    "target volume cannot host installation files in place: free={target_free}, reclaimable_old_system={old_system}, payload={payload_bytes}, applied_image={expanded}"
                ),
            ));
        }
        self.require_pe_scatter_support()?;
        self.in_place_target_staging = true;
        log::info!(
            "[SCATTER] 目标盘内暂存：把安装文件放在目标分区 {letter}: 自身，PE 不格式化，先原地删除旧系统再释放镜像。当前空闲={target_free} 可回收旧系统≈{old_system} 全部文件={payload_bytes} 释放后镜像≈{expanded}"
        );
        // The target IS the data partition. Chunking is disabled: the whole image is staged once
        // and applied back to the same volume after the old system is deleted.
        self.finish_existing_volume_selection(format!("{letter}:"), budget)?;
        let data_dir = PathBuf::from(self.data_dir()?);
        // Never arm the failure cleanup when the user's own source image already lives inside
        // this directory: deleting it on a failed attempt would destroy user data.
        let source_inside = match (
            std::fs::canonicalize(&intent.image_path),
            std::fs::canonicalize(&data_dir),
        ) {
            (Ok(source), Ok(directory)) => source.starts_with(&directory),
            _ => Path::new(&intent.image_path)
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(&data_dir.to_string_lossy().to_ascii_lowercase()),
        };
        if source_inside {
            log::info!(
                "[SCATTER] 源镜像本身位于 {}，失败时不自动清理该目录",
                data_dir.display()
            );
        } else {
            self.in_place_uncommitted_dir = Some(data_dir);
        }
        Ok(())
    }

    fn finish_existing_volume_selection(
        &mut self,
        data_partition: String,
        budget: StagingPayloadBudget,
    ) -> Result<(), InstallBackendError> {
        self.staging_payload_budget = Some(budget);
        self.staging_transaction = None;
        self.data_partition = Some(data_partition);
        std::fs::create_dir_all(self.data_dir()?)
            .map_err(|error| Self::error("create_data_directory", error))?;
        Ok(())
    }
}
