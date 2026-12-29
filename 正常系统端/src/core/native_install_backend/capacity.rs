use super::*;

impl ProductionInstallBackend {
    fn source_payload_bytes(intent: &StartInstallIntent) -> Result<u64, InstallBackendError> {
        if intent.options.is_xp_i386 {
            let source = Path::new(&intent.image_path);
            let arch = lr_core::xp_i386::validate_i386_source(source)
                .map_err(|error| Self::error("invalid_xp_source", error))?;
            let mut size = Self::directory_size_checked(source)?;
            if arch == "AMD64" {
                let sibling = source
                    .parent()
                    .map(|parent| parent.join("I386"))
                    .filter(|path| path.is_dir());
                if let Some(sibling) = sibling {
                    size = size
                        .checked_add(Self::directory_size_checked(&sibling)?)
                        .ok_or_else(|| {
                            InstallBackendError::new(
                                "xp_source_size_overflow",
                                "XP source tree sizes overflow u64",
                            )
                        })?;
                }
            }
            Ok(size)
        } else {
            let image_set = source::enumerate_staged_image_set(Path::new(&intent.image_path))
                .map_err(|error| InstallBackendError::new("enumerate_source_image_set", error))?;
            image_set.volumes.iter().try_fold(0_u64, |total, path| {
                let metadata = std::fs::symlink_metadata(path)
                    .map_err(|error| Self::error("inspect_source_image_volume", error))?;
                if !metadata.is_file() || metadata.file_type().is_symlink() {
                    return Err(InstallBackendError::new(
                        "source_image_volume_not_regular",
                        format!(
                            "source image volume is not a regular file: {}",
                            path.display()
                        ),
                    ));
                }
                total.checked_add(metadata.len()).ok_or_else(|| {
                    InstallBackendError::new(
                        "source_image_set_size_overflow",
                        "source image volume sizes overflow u64",
                    )
                })
            })
        }
    }

    fn planned_user_driver_bytes() -> Result<u64, InstallBackendError> {
        let mut total = 0_u64;
        for version in ["win7", "win8", "win10", "win11"] {
            let source = crate::utils::path::get_drivers_dir().join(version);
            let has_inf = match Self::directory_has_inf_checked(&source) {
                Ok(value) => value,
                Err(error) => {
                    log::warn!(
                        "[DATA CAPACITY] optional user-driver directory {version} is unavailable and will be skipped: {}",
                        error.detail
                    );
                    continue;
                }
            };
            if !has_inf {
                continue;
            }
            let size = match Self::directory_size_checked(&source) {
                Ok(value) => value,
                Err(error) => {
                    log::warn!(
                        "[DATA CAPACITY] optional user-driver directory {version} cannot be measured and will be skipped: {}",
                        error.detail
                    );
                    continue;
                }
            };
            total = total.checked_add(size).ok_or_else(|| {
                InstallBackendError::new(
                    "user_driver_size_overflow",
                    "versioned user driver sizes overflow u64",
                )
            })?;
        }
        Ok(total)
    }

    /// The advanced "import custom driver directory" payload, staged for PE next to the versioned
    /// user drivers. A missing or unreadable directory is skipped, never fatal.
    fn planned_custom_driver_bytes(intent: &StartInstallIntent) -> u64 {
        let advanced = &intent.options.advanced_options;
        let path = advanced.custom_drivers_path.trim();
        if !advanced.import_custom_drivers || path.is_empty() {
            return 0;
        }
        let source = Path::new(path);
        match Self::directory_has_inf_checked(source) {
            Ok(true) => match Self::directory_size_checked(source) {
                Ok(size) => size,
                Err(error) => {
                    log::warn!(
                        "[DATA CAPACITY] custom driver directory cannot be measured and will be skipped: {}",
                        error.detail
                    );
                    0
                }
            },
            Ok(false) => 0,
            Err(error) => {
                log::warn!(
                    "[DATA CAPACITY] custom driver directory is unavailable and will be skipped: {}",
                    error.detail
                );
                0
            }
        }
    }

    fn planned_uefiseven_bytes(intent: &StartInstallIntent) -> Result<u64, InstallBackendError> {
        if !(intent.options.repair_boot && intent.options.advanced_options.win7_uefi_patch) {
            return Ok(0);
        }
        let source = crate::utils::path::get_uefiseven_dir();
        lr_core::boot_pca::verify_uefiseven_package(&source)
            .map_err(|error| Self::error("verify_uefiseven_source_for_capacity", error))?;
        ["bootx64.efi", "UefiSeven.ini"]
            .iter()
            .try_fold(0_u64, |total, name| {
                let metadata = std::fs::symlink_metadata(source.join(name))
                    .map_err(|error| Self::error("measure_uefiseven_source", error))?;
                if !metadata.is_file() || metadata.file_type().is_symlink() {
                    return Err(InstallBackendError::new(
                        "unsafe_uefiseven_source",
                        format!("UefiSeven input is not an ordinary file: {name}"),
                    ));
                }
                total.checked_add(metadata.len()).ok_or_else(|| {
                    InstallBackendError::new(
                        "uefiseven_size_overflow",
                        "UefiSeven source sizes overflow u64",
                    )
                })
            })
    }

    pub(super) fn build_staging_payload_budget(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<StagingPayloadBudget, InstallBackendError> {
        let image_bytes = Self::source_payload_bytes(intent)?;
        let exported_driver_bytes = if intent.options.export_drivers {
            // A damaged Driver Store must not block the installation. Reserve a conservative
            // budget instead; the real export is reconciled against free space afterwards.
            const DRIVER_EXPORT_FALLBACK_BYTES: u64 = 2 * 1024 * 1024 * 1024;
            match lr_core::driver::estimate_online_oem_driver_export() {
                Ok(estimate) => estimate.bytes,
                Err(error) => {
                    log::warn!(
                        "[DATA CAPACITY] Driver Store size could not be measured; reserving {} bytes and continuing: {error:#}",
                        DRIVER_EXPORT_FALLBACK_BYTES
                    );
                    DRIVER_EXPORT_FALLBACK_BYTES
                }
            }
        } else {
            0
        };
        #[cfg(feature = "ci-automation")]
        let exported_driver_bytes =
            if ci_drivers::ci_existing_target_driver_scenario_run_id().is_some() {
                // The existing-target VM lane intentionally adds its authenticated fixture only after
                // DISM completes. Keeping the fixture out of preflight proves the production
                // reconciliation path with actual > planned instead of allowing the test to bypass
                // the real-world failure mode.
                exported_driver_bytes
                    .checked_add(CI_EXISTING_TARGET_DRIVER_FIXTURE_BUDGET_BYTES)
                    .ok_or_else(|| {
                        InstallBackendError::new(
                            "ci_driver_fixture_budget_overflow",
                            "CI driver fixture capacity budget overflows u64",
                        )
                    })?
            } else {
                exported_driver_bytes
            };
        let pca_bytes = self
            .pca_package
            .as_ref()
            .map(|package| {
                std::fs::symlink_metadata(package.path())
                    .map_err(|error| Self::error("measure_pca_package", error))
                    .and_then(|metadata| {
                        if metadata.is_file() && !metadata.file_type().is_symlink() {
                            Ok(metadata.len())
                        } else {
                            Err(InstallBackendError::new(
                                "unsafe_pca_package",
                                "prepared PCA package is not an ordinary file",
                            ))
                        }
                    })
            })
            .transpose()?
            .unwrap_or(0);
        let user_driver_bytes = Self::planned_user_driver_bytes()?
            .saturating_add(Self::planned_custom_driver_bytes(intent))
            .saturating_add(Self::planned_advanced_input_bytes(intent));
        let uefiseven_bytes = Self::planned_uefiseven_bytes(intent)?;
        let budget = StagingPayloadBudget {
            image_bytes,
            exported_driver_bytes,
            pca_bytes,
            user_driver_bytes,
            uefiseven_bytes,
            preinstalled_software_bytes: self.prepared_software_bytes,
        };
        let payload = budget.payload_bytes().ok_or_else(|| {
            InstallBackendError::new(
                "staging_payload_size_overflow",
                "staging payload component sizes overflow u64",
            )
        })?;
        let required = budget.required_bytes().ok_or_else(|| {
            InstallBackendError::new(
                "staging_required_size_overflow",
                "staging payload plus 2 GiB headroom overflows u64",
            )
        })?;
        log::info!(
            "[DATA CAPACITY] exact payload: image={} drivers={} pca={} user_drivers={} uefiseven={} preinstalled_software={} payload={} headroom={} required={}",
            budget.image_bytes,
            budget.exported_driver_bytes,
            budget.pca_bytes,
            budget.user_driver_bytes,
            budget.uefiseven_bytes,
            budget.preinstalled_software_bytes,
            payload,
            lr_core::data_staging::STAGING_OPERATIONAL_HEADROOM_BYTES,
            required
        );
        Ok(budget)
    }

    /// Image files in source order: one entry for WIM/ESD/GHO, every part for SWM/GHS sets.
    pub(super) fn source_image_file_sizes(
        intent: &StartInstallIntent,
    ) -> Result<(Vec<u64>, Option<source::StagedImageSetKind>), InstallBackendError> {
        let image_set = source::enumerate_staged_image_set(Path::new(&intent.image_path))
            .map_err(|error| InstallBackendError::new("enumerate_source_image_set", error))?;
        let sizes = image_set
            .volumes
            .iter()
            .map(|path| {
                std::fs::metadata(path)
                    .map(|metadata| metadata.len())
                    .map_err(|error| Self::error("measure_source_image_volume", error))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((sizes, Some(image_set.kind)))
    }

    /// 目标分区容量预检（规则见 `lr_core::apply_capacity`）。镜像展开后即使压缩释放也装不下时，
    /// 在改动任何分区之前停止；返回自动暂存时目标分区缩小后必须保留的容量。
    pub(super) fn check_target_capacity(
        intent: &StartInstallIntent,
    ) -> Result<u64, InstallBackendError> {
        if intent.is_gho || intent.options.is_xp_i386 {
            return Ok(0);
        }
        let info = lr_core::wimlib::WimlibManager::new()
            .and_then(|manager| manager.get_image_info(&intent.image_path))
            .ok()
            .and_then(|images| {
                images
                    .into_iter()
                    .find(|image| image.index == intent.volume_index)
            });
        let Some(info) = info else {
            return Ok(0);
        };
        let expanded = info.size_bytes.saturating_sub(info.hard_link_bytes);
        let compact_supported = info
            .build
            .is_some_and(|build| build >= lr_core::apply_capacity::MIN_COMPACT_BUILD);
        let image_bytes = std::fs::metadata(&intent.image_path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        let solid = intent.image_path.to_ascii_lowercase().ends_with(".esd");
        let partition = intent.target_partition_size_bytes;
        let plan = lr_core::apply_capacity::plan(
            expanded,
            image_bytes,
            solid,
            partition,
            compact_supported,
        );
        log::info!(
            "[CAPACITY] target={} partition={} expanded={} image_file={} compact_supported={} plan={:?}",
            intent.target_partition,
            partition,
            expanded,
            image_bytes,
            compact_supported,
            plan
        );
        use lr_core::apply_capacity::ApplyPlan;
        match plan {
            ApplyPlan::TooSmall { required_bytes } => Err(InstallBackendError::new(
                "target_too_small",
                crate::tr!(
                    "这个镜像展开后至少需要约 {} GB（已按压缩释放估算），目标分区 {} 只有 {} GB。请换一个更大的分区，或先扩大该分区再安装。尚未改动任何分区。",
                    lr_core::apply_capacity::gib(required_bytes),
                    intent.target_partition,
                    lr_core::apply_capacity::gib(partition)
                ),
            )),
            // 普通释放能装下：缩卷暂存后也必须能装下，不能把它逼到只能压缩释放。
            ApplyPlan::Normal => Ok(expanded.saturating_add(lr_core::apply_capacity::ALLOWANCE_BYTES)),
            // 已经需要压缩释放：目标分区一字节都不能再让给暂存。
            ApplyPlan::CompactXpress4k | ApplyPlan::CompactLzx => Ok(u64::MAX),
            ApplyPlan::Unknown => Ok(0),
        }
    }

    /// Bytes the selected image occupies after it is applied, or 0 when unknown.
    pub(super) fn expanded_image_bytes(intent: &StartInstallIntent) -> u64 {
        let result = lr_core::wimlib::WimlibManager::new()
            .and_then(|manager| manager.get_image_info(&intent.image_path))
            .map(|images| {
                images
                    .into_iter()
                    .find(|image| image.index == intent.volume_index)
                    .map(|image| image.size_bytes.saturating_sub(image.hard_link_bytes))
                    .unwrap_or(0)
            });
        match result {
            Ok(bytes) => bytes,
            Err(error) => {
                log::warn!("[SCATTER] 读取镜像释放后大小失败，按未知处理: {error}");
                0
            }
        }
    }

    /// Raw chunks are reassembled on the target after WinPE formats it, so they are possible only
    /// for an ordinary, formatting partition reinstall of a single WIM/ESD-style file whose
    /// target is large enough for the reassembled file plus the applied image.
    pub(super) fn image_chunking_supported(intent: &StartInstallIntent, image_bytes: u64) -> bool {
        if intent.is_gho || intent.options.is_xp || intent.options.is_xp_i386 {
            return false;
        }
        if !intent.options.format_partition
            || intent.options.advanced_options.preserve_personal_files
            || !matches!(
                intent.options.custom_install_plan,
                lr_core::custom_install::CustomInstallPlan::ReinstallPartition
            )
        {
            log::warn!(
                "[SCATTER] 本次不格式化目标分区，PE 无处拼回镜像分块；镜像必须整体放进某个已有分区"
            );
            return false;
        }
        let expanded = Self::expanded_image_bytes(intent);
        let required = image_bytes
            .saturating_add(expanded)
            .saturating_add(lr_core::data_staging::IMAGE_REASSEMBLY_HEADROOM_BYTES);
        let target_letter = intent
            .target_partition
            .chars()
            .next()
            .map(|letter| letter.to_ascii_uppercase());
        let target_size = target_letter
            .and_then(crate::core::scattered_staging::volume_total_bytes)
            .or((intent.target_partition_size_bytes != 0)
                .then_some(intent.target_partition_size_bytes));
        match target_size {
            Some(size) if size < required => {
                log::warn!(
                    "[SCATTER] 目标分区只有 {size} 字节，放不下拼回的镜像 {image_bytes} 字节加释放后约 {expanded} 字节，不能使用镜像分块"
                );
                false
            }
            Some(_) => true,
            None => {
                log::warn!("[SCATTER] 读不到目标分区容量，仍允许镜像分块，PE 写盘前会再次核对");
                true
            }
        }
    }

    pub(super) fn verify_staged_source_payload_size(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let expected = self
            .staging_payload_budget
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "staging_budget_missing",
                    "data capacity budget is missing after source staging",
                )
            })?
            .image_bytes;
        let staged_name = self.staged_image_name.as_deref().ok_or_else(|| {
            InstallBackendError::new("staged_image_missing", "staged image name is missing")
        })?;
        if self.scattered_image_layout != ScatteredImageLayout::Directory {
            // Split parts and raw chunks were read back and compared with the source stream
            // while they were written to their volumes.
            return Ok(());
        }
        let staged = self.image_data_dir()?.join(staged_name);
        let actual = if intent.options.is_xp_i386 {
            Self::directory_size_checked(&staged)?
        } else if let Some(lock) = self.pe_source_lock.as_ref() {
            lock.artifact_identities()
                .map_err(|error| Self::error("measure_staged_image_set", error))?
                .into_iter()
                .try_fold(0_u64, |total, identity| {
                    total.checked_add(identity.length_bytes).ok_or_else(|| {
                        InstallBackendError::new(
                            "staged_image_size_overflow",
                            "staged image set sizes overflow u64",
                        )
                    })
                })?
        } else {
            let metadata = std::fs::symlink_metadata(&staged)
                .map_err(|error| Self::error("measure_staged_image", error))?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(InstallBackendError::new(
                    "unsafe_staged_image",
                    format!("staged image is not an ordinary file: {}", staged.display()),
                ));
            }
            metadata.len()
        };
        if actual != expected {
            return Err(InstallBackendError::new(
                "staged_source_size_changed",
                format!("planned {expected} bytes, staged {actual} bytes"),
            ));
        }
        Ok(())
    }

    pub(super) fn verify_late_payloads_fit_plan(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let planned = self.staging_payload_budget.as_ref().ok_or_else(|| {
            InstallBackendError::new(
                "staging_budget_missing",
                "data capacity budget is missing before image copy",
            )
        })?;
        let user_driver_bytes = Self::planned_user_driver_bytes()?
            .saturating_add(Self::planned_custom_driver_bytes(intent))
            .saturating_add(Self::planned_advanced_input_bytes(intent));
        let uefiseven_bytes = Self::planned_uefiseven_bytes(intent)?;
        if user_driver_bytes > planned.user_driver_bytes {
            return Err(InstallBackendError::new(
                "user_driver_payload_grew_after_plan",
                format!(
                    "versioned user drivers grew after capacity planning: planned {} bytes, current {} bytes",
                    planned.user_driver_bytes, user_driver_bytes
                ),
            ));
        }
        if uefiseven_bytes > planned.uefiseven_bytes {
            return Err(InstallBackendError::new(
                "uefiseven_payload_grew_after_plan",
                format!(
                    "UefiSeven payload grew after capacity planning: planned {} bytes, current {} bytes",
                    planned.uefiseven_bytes, uefiseven_bytes
                ),
            ));
        }
        Ok(())
    }
}
