//! Production side-effect backend for the native direct-install executor.
//!
//! The phase ordering and fail-closed gates live in `native_install_executor`;
//! this module reuses the established image, XP, boot and advanced-option
//! implementations. Desktop-to-PE staging includes both regular image files
//! and session-isolated XP/2003 text-mode source directories.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

#[cfg(feature = "ci-automation")]
use anyhow::Context;
use lr_core::cached_artifact::CachedArtifactStatus;
use lr_core::data_staging::StagingPayloadBudget;
#[cfg(any(feature = "ci-automation", test))]
use lr_core::data_staging::STAGING_OPERATIONAL_HEADROOM_BYTES;
use lr_core::pca_compat::PreparedPcaCompatPackage;

use super::disk::{DiskManager, Partition, PartitionStyle};
use super::native_install_compat::{
    self, DefaultUnattendOptions, PartitionIdentity, UnattendArchitecture,
};
use super::native_install_controller::{InstallMode, PcaCompatConfig, StartInstallIntent};
use super::native_install_executor::{
    InstallBackendError, InstallCancellation, InstallExecutionBackend, InstallExecutionContext,
    InstallExecutionEvent, InstallExecutionPhase, InstallExecutionReporter,
};
use super::ui_state::{BootModeSelection, DriverAction};

mod advanced;
mod apply;
mod bitlocker;
mod boot;
mod capacity;
#[cfg(feature = "ci-automation")]
mod ci_drivers;
mod drivers;
mod handoff;
mod image_copy;
mod payload;
mod placement;
mod scattered_copy;
mod software;
mod source;
mod target;

const UNSUPPORTED_PENDING: &str = "unsupported_pending";
const PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS: usize = 3;
#[cfg(feature = "ci-automation")]
const CI_EXISTING_TARGET_DRIVER_FIXTURE_BUDGET_BYTES: u64 = 0;
#[cfg(not(test))]
const PREINSTALLED_SOFTWARE_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(2);
#[cfg(test)]
const PREINSTALLED_SOFTWARE_RETRY_DELAY: std::time::Duration = std::time::Duration::ZERO;

#[derive(Debug)]
struct DownloadedSoftwareBatch {
    total_bytes: u64,
    packages: Vec<lr_core::software_install::SelectedSoftwarePackage>,
    failures: Vec<String>,
}

fn direct_phase_requires_target_revalidation(phase: InstallExecutionPhase) -> bool {
    matches!(
        phase,
        InstallExecutionPhase::FormatTarget
            | InstallExecutionPhase::ApplyXpTextModeSource
            | InstallExecutionPhase::ApplyGhostImage
            | InstallExecutionPhase::ApplyWimImage
            | InstallExecutionPhase::ProcessDrivers
            | InstallExecutionPhase::RepairBoot
            | InstallExecutionPhase::StageDirectPreinstalledSoftware
            | InstallExecutionPhase::ApplyAdvancedOptions
            | InstallExecutionPhase::FinishDirectInstall
    )
}

/// Stateful backend used for one executor run.
///
/// Target identity is resolved again from `disk:partition` before every write
/// branch that depends on a drive letter.  This prevents a DiskPart script or
/// WinPE drive-letter reassignment from redirecting the install.
pub struct ProductionInstallBackend {
    target: String,
    target_style: PartitionStyle,
    partitions: Vec<Partition>,
    pca_package: Option<PreparedPcaCompatPackage>,
    driver_backup: PathBuf,
    pe_path: Option<PathBuf>,
    pe_snapshot: Option<super::pe::LocalPeSnapshot>,
    pe_supports_source_image_verification_receipt: bool,
    pe_supports_install_report: bool,
    pe_display_name: Option<String>,
    data_partition: Option<String>,
    staging_payload_budget: Option<StagingPayloadBudget>,
    prepared_software_directory: Option<lr_core::scoped_temp_file::ScopedTempDir>,
    prepared_software_bytes: u64,
    /// Exact subset whose installers were downloaded and read back successfully before staging.
    /// Package-host failures are optional-component warnings, including when every package fails;
    /// later staging and authenticated PE configuration must never reference a missing installer.
    prepared_software_packages: Option<Vec<lr_core::software_install::SelectedSoftwarePackage>>,
    /// Exact subset staged into an already-applied Direct target. In WinPE, transient network
    /// failures after the destructive boundary are isolated per package, so the first-logon plan
    /// must contain only installers whose non-empty files were read back successfully.
    direct_staged_software: Option<Vec<lr_core::software_install::SelectedSoftwarePackage>>,
    staged_image_name: Option<String>,
    /// Byte identity issued only by this run's uncached full wimlib verification plus copy and
    /// staged readback. The corresponding deny-write/delete guard is held in `pe_source_lock`.
    staged_source_image_receipt: Option<VerifiedStagedImageReceipt>,
    staged_xp_source_arch: Option<String>,
    decrypting_target: Option<char>,
    install_config_transaction: Option<super::install_config::InstallConfigTransaction>,
    pe_boot_transaction: Option<super::pe::PeBootTransaction>,
    handoff_auth_key: Option<lr_core::handoff_auth::SessionAuthKey>,
    direct_source_lock: Option<lr_core::install_source_lock::LockedInstallSourceSet>,
    direct_xp_source_lock: Option<lr_core::install_source_lock::LockedInstallTree>,
    pe_source_lock: Option<lr_core::install_source_lock::LockedInstallSourceSet>,
    pe_xp_source_lock: Option<lr_core::install_source_lock::LockedInstallTree>,
    pe_auxiliary_tree_locks: Vec<lr_core::install_source_lock::LockedInstallTree>,
    pe_auxiliary_file_locks: Vec<lr_core::install_source_lock::LockedPlainArtifact>,
    staging_transaction: Option<super::disk::PreparedStagingTransaction>,
    dual_boot_transaction: Option<super::disk::PreparedDualBootTransaction>,
    /// Present only when the payload is stored on existing volumes instead of one data partition.
    scattered_staging: Option<super::scattered_staging::ScatterStaging>,
    /// Directory (below `LetRecovery_Data` on its volume) that holds the staged image when the
    /// scattered plan put the whole image on a secondary volume.
    image_data_dir_override: Option<PathBuf>,
    /// Exact, handle-held files of a scattered image: split WIM parts or raw image chunks in
    /// manifest order.
    scattered_image_locks: Vec<lr_core::install_source_lock::LockedPlainArtifact>,
    scattered_image_layout: ScatteredImageLayout,
    /// Driver export failed in scattered mode; the installation continues without preserved
    /// drivers instead of failing.
    scattered_drivers_unavailable: bool,
    /// In-place target-drive staging: the payload lives on the target volume itself and PE deletes
    /// the old system in place instead of formatting. Set only for an ordinary partition reinstall.
    in_place_target_staging: bool,
    /// `<target>:\\LetRecovery_Data` of an in-place staging that has not been handed to PE yet.
    /// Dropping the backend before the handoff commits deletes the staged payload from the
    /// system drive (keeping logs), so a failed attempt never leaves gigabytes behind on C:.
    in_place_uncommitted_dir: Option<PathBuf>,
}

/// How a scattered image is represented in the authenticated manifest.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
enum ScatteredImageLayout {
    /// Historical layout: one directory, bound by the existing span/tree locks.
    #[default]
    Directory,
    /// Split WIM parts in manifest order on several volumes.
    SpanFiles,
    /// Raw byte chunks of one image file.
    Chunks {
        file_name: String,
        length: u64,
        sha256: String,
        expanded_bytes: u64,
        verified: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct VerifiedStagedImageReceipt {
    identity: lr_core::install_source_lock::LockedSourceArtifactIdentity,
}

impl Drop for ProductionInstallBackend {
    fn drop(&mut self) {
        if let Some(transaction) = self.pe_boot_transaction.take() {
            if let Err(error) = transaction.rollback() {
                log::error!("failed to roll back an uncommitted PE BCD handoff: {error}");
            }
        }
        // A dual-boot data volume can be the staging carrier. Release every locked artifact before
        // rolling back its config directory or deleting that task-created volume; otherwise our
        // own deny-delete handles would turn a recoverable failure into an incomplete rollback.
        self.pe_source_lock.take();
        self.pe_xp_source_lock.take();
        self.pe_auxiliary_tree_locks.clear();
        self.pe_auxiliary_file_locks.clear();
        self.scattered_image_locks.clear();
        if let Some(transaction) = self.install_config_transaction.take() {
            if let Err(error) = transaction.rollback() {
                log::error!("failed to roll back an uncommitted PE install handoff: {error}");
            }
        }
        if let Some(transaction) = self.staging_transaction.take() {
            drop(transaction);
        }
        if let Some(transaction) = self.dual_boot_transaction.take() {
            if let Err(error) = transaction.rollback() {
                log::error!("failed to roll back an uncommitted dual-boot preparation: {error:#}");
            }
        }
        // Every handle on scattered files is gone now; an uncommitted scatter state deletes the
        // directories it created on secondary volumes.
        drop(self.scattered_staging.take());
        if let Some(directory) = self.in_place_uncommitted_dir.take() {
            remove_uncommitted_in_place_payload(&directory);
        }
    }
}

/// Delete an in-place staging payload that never reached PE. Only entries this installer writes
/// are removed and the log directory is kept; failures are logged and never mask the real error.
fn remove_uncommitted_in_place_payload(directory: &Path) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            log::warn!(
                "[SCATTER] 读取未提交的目标盘内暂存目录 {} 失败: {error}",
                directory.display()
            );
            return;
        }
    };
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(lr_core::install_log_handoff::HANDOFF_LOG_DIRECTORY)
        {
            continue;
        }
        let path = entry.path();
        let result = match entry.file_type() {
            Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(&path),
            _ => std::fs::remove_file(&path),
        };
        match result {
            Ok(()) => log::info!(
                "[SCATTER] 安装未交接给 PE，已删除系统盘上的暂存条目 {}",
                path.display()
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => log::warn!(
                "[SCATTER] 删除系统盘上的暂存条目 {} 失败，可以手动删除: {error}",
                path.display()
            ),
        }
    }
}

impl ProductionInstallBackend {
    pub fn new(intent: &StartInstallIntent) -> Self {
        Self {
            target: intent.target_partition.clone(),
            target_style: PartitionStyle::Unknown,
            partitions: Vec::new(),
            pca_package: None,
            driver_backup: std::env::temp_dir().join("LetRecovery_DriverBackup"),
            pe_path: None,
            pe_snapshot: None,
            pe_supports_source_image_verification_receipt: false,
            pe_supports_install_report: false,
            pe_display_name: None,
            data_partition: None,
            staging_payload_budget: None,
            prepared_software_directory: None,
            prepared_software_bytes: 0,
            prepared_software_packages: None,
            direct_staged_software: None,
            staged_image_name: None,
            staged_source_image_receipt: None,
            staged_xp_source_arch: None,
            decrypting_target: None,
            install_config_transaction: None,
            pe_boot_transaction: None,
            handoff_auth_key: None,
            direct_source_lock: None,
            direct_xp_source_lock: None,
            pe_source_lock: None,
            pe_xp_source_lock: None,
            pe_auxiliary_tree_locks: Vec::new(),
            pe_auxiliary_file_locks: Vec::new(),
            staging_transaction: None,
            dual_boot_transaction: None,
            scattered_staging: None,
            image_data_dir_override: None,
            scattered_image_locks: Vec::new(),
            scattered_image_layout: ScatteredImageLayout::Directory,
            scattered_drivers_unavailable: false,
            in_place_target_staging: false,
            in_place_uncommitted_dir: None,
        }
    }

    fn error(code: &'static str, error: impl std::fmt::Display) -> InstallBackendError {
        // `{:#}` keeps the whole anyhow cause chain. `to_string()` kept only the outermost context
        // (e.g. "validate manifest-bound installation handoff") and hid the actual cause in logs.
        InstallBackendError::new(code, format!("{error:#}"))
    }

    const fn supports_direct_phase(phase: InstallExecutionPhase) -> bool {
        matches!(
            phase,
            InstallExecutionPhase::InspectBitLocker
                | InstallExecutionPhase::AwaitBitLockerDecryption
                | InstallExecutionPhase::VerifyPcaBeforeDiskWrite
                | InstallExecutionPhase::ResolveStableTarget
                | InstallExecutionPhase::RunDiskpartScripts
                | InstallExecutionPhase::ResolveTargetAfterDiskpart
                | InstallExecutionPhase::VerifySourceImage
                | InstallExecutionPhase::PreparePreinstalledSoftware
                | InstallExecutionPhase::FormatTarget
                | InstallExecutionPhase::ExportHostDrivers
                | InstallExecutionPhase::ApplyXpTextModeSource
                | InstallExecutionPhase::ApplyGhostImage
                | InstallExecutionPhase::ApplyWimImage
                | InstallExecutionPhase::ProcessDrivers
                | InstallExecutionPhase::RepairBoot
                | InstallExecutionPhase::StageDirectPreinstalledSoftware
                | InstallExecutionPhase::ApplyAdvancedOptions
                | InstallExecutionPhase::FinishDirectInstall
        )
    }

    const fn supports_via_pe_phase(phase: InstallExecutionPhase) -> bool {
        matches!(
            phase,
            InstallExecutionPhase::InspectBitLocker
                | InstallExecutionPhase::AwaitBitLockerDecryption
                | InstallExecutionPhase::VerifyPcaBeforeDiskWrite
                | InstallExecutionPhase::VerifyPeEnvironment
                | InstallExecutionPhase::InstallPeBootEntry
                | InstallExecutionPhase::SelectDataPartition
                | InstallExecutionPhase::PersistPcaCompatibilityPackage
                | InstallExecutionPhase::ExportDriversToPeData
                | InstallExecutionPhase::VerifySourceImage
                | InstallExecutionPhase::CopySourceImage
                | InstallExecutionPhase::PreparePreinstalledSoftware
                | InstallExecutionPhase::StagePreinstalledSoftware
                | InstallExecutionPhase::StageUefiSeven
                | InstallExecutionPhase::StageUserDrivers
                | InstallExecutionPhase::WritePeInstallConfig
                | InstallExecutionPhase::ReadyToRebootIntoPe
        )
    }

    fn data_partition(&self) -> Result<&str, InstallBackendError> {
        self.data_partition.as_deref().ok_or_else(|| {
            InstallBackendError::new(
                "data_partition_missing",
                "PE data partition is not selected",
            )
        })
    }

    fn data_dir(&self) -> Result<String, InstallBackendError> {
        Ok(super::install_config::ConfigFileManager::get_data_dir(
            self.data_partition()?,
        ))
    }

    /// `LetRecovery_Data` directory that receives the staged image. It is the primary data
    /// directory except when a scattered plan put the complete image on another volume.
    fn image_data_dir(&self) -> Result<PathBuf, InstallBackendError> {
        match &self.image_data_dir_override {
            Some(directory) => Ok(directory.clone()),
            None => Ok(PathBuf::from(self.data_dir()?)),
        }
    }

    fn report(
        reporter: &mut dyn InstallExecutionReporter,
        phase: InstallExecutionPhase,
        percentage: u8,
        detail: impl Into<String>,
    ) {
        reporter.report(InstallExecutionEvent::Progress {
            phase,
            percentage,
            detail: detail.into(),
        });
    }
}

impl InstallExecutionBackend for ProductionInstallBackend {
    fn execute_phase(
        &mut self,
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        phase: InstallExecutionPhase,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        #[cfg(feature = "non-elevated-tests")]
        {
            let _ = (intent, context, phase, reporter, cancellation);
            Err(InstallBackendError::new(
                "development_build_denied",
                "production install backend is disabled in non-elevated development builds",
            ))
        }

        #[cfg(not(feature = "non-elevated-tests"))]
        {
            let supported = match intent.mode {
                InstallMode::Direct => Self::supports_direct_phase(phase),
                InstallMode::ViaPe => Self::supports_via_pe_phase(phase),
            };
            if !supported {
                return Err(InstallBackendError::new(
                    UNSUPPORTED_PENDING,
                    format!("phase {phase:?} does not belong to the selected install mode"),
                ));
            }
            if cancellation.is_cancelled()
                && !(intent.mode == InstallMode::ViaPe && phase.is_via_pe_commit_phase())
            {
                return Err(InstallBackendError::cancelled("installation cancelled"));
            }
            if intent.mode == InstallMode::Direct
                && direct_phase_requires_target_revalidation(phase)
            {
                self.refresh_target(context)?;
            }
            if intent.mode == InstallMode::Direct
                && matches!(
                    phase,
                    InstallExecutionPhase::ApplyXpTextModeSource
                        | InstallExecutionPhase::ApplyGhostImage
                        | InstallExecutionPhase::ApplyWimImage
                )
            {
                self.verify_direct_source_set_unchanged(intent)?;
            }
            match phase {
                InstallExecutionPhase::InspectBitLocker => {
                    self.inspect_bitlocker_fresh(intent, context, reporter, cancellation)
                }
                InstallExecutionPhase::AwaitBitLockerDecryption => {
                    self.await_target_decryption(reporter, cancellation)
                }
                InstallExecutionPhase::VerifyPcaBeforeDiskWrite => {
                    Self::verify_storage_driver_preflight(intent)?;
                    let may_use_uefi = intent.options.boot_mode != BootModeSelection::Legacy;
                    self.pca_package = super::pca_preflight::verify_before_disk_write(
                        &intent.image_path,
                        intent.volume_index,
                        intent.is_gho,
                        intent.options.is_xp || intent.options.is_xp_i386,
                        may_use_uefi,
                        intent.options.boot_pca_mode,
                    )
                    .map_err(|error| Self::error("pca_preflight", error))?;
                    Ok(())
                }
                InstallExecutionPhase::ResolveStableTarget => self.refresh_target(context),
                InstallExecutionPhase::ResolveTargetAfterDiskpart => {
                    self.refresh_target_after_partition_scripts(context)
                }
                InstallExecutionPhase::RunDiskpartScripts => {
                    let directory = crate::utils::path::get_diskpart_scripts_dir();
                    lr_core::diskpart::run_scripts_in_dir(&directory)
                        .map(|_| ())
                        .map_err(|error| Self::error("legacy_partition_scripts_disabled", error))
                }
                InstallExecutionPhase::FormatTarget => {
                    // This guard protects every later input, even when the user deliberately keeps
                    // the existing file system. Applying an image over the volume that carries its
                    // own source or a later script/driver is just as unsafe as formatting it.
                    self.validate_direct_target_dependencies(intent, context)?;
                    if !intent.options.format_partition {
                        return Ok(());
                    }
                    self.format_target_compat(intent, context)
                }
                InstallExecutionPhase::ExportHostDrivers => {
                    if self.driver_backup.exists() {
                        std::fs::remove_dir_all(&self.driver_backup)
                            .map_err(|error| Self::error("clear_driver_backup", error))?;
                    }
                    self.scattered_drivers_unavailable = false;
                    let dism = super::dism::Dism::new();
                    let export_result = if dism.is_pe_environment() {
                        dism.export_drivers_from_system(
                            &format!("{}\\", self.target),
                            &self.driver_backup.to_string_lossy(),
                        )
                    } else if intent.options.driver_action == DriverAction::AutoImport {
                        dism.export_drivers_for_automatic_restore(
                            &self.driver_backup.to_string_lossy(),
                        )
                    } else {
                        dism.export_drivers(&self.driver_backup.to_string_lossy())
                    };
                    if let Err(error) = export_result {
                        // Old drivers are optional; continue with Windows' inbox drivers.
                        log::warn!(
                            "[Driver] 导出当前系统驱动失败，本次安装继续但不恢复旧驱动: {error:#}"
                        );
                        if self.driver_backup.exists() {
                            if let Err(cleanup) = std::fs::remove_dir_all(&self.driver_backup) {
                                log::warn!(
                                    "[Driver] 清理未完成的驱动目录 {} 失败: {cleanup}",
                                    self.driver_backup.display()
                                );
                            }
                        }
                        self.scattered_drivers_unavailable = true;
                    }
                    Ok(())
                }
                InstallExecutionPhase::ApplyXpTextModeSource => {
                    self.deactivate_xp_sibling_partitions()?;
                    let custom = (!intent.options.custom_unattend_path.trim().is_empty())
                        .then(|| Path::new(&intent.options.custom_unattend_path));
                    let locked = self.direct_xp_source_lock.as_ref().ok_or_else(|| {
                        InstallBackendError::new(
                            "direct_xp_source_lock_missing",
                            "XP apply reached without its verification tree manifest",
                        )
                    })?;
                    lr_core::xp_i386::install_from_i386_locked(
                        locked,
                        &self.target,
                        &crate::utils::path::get_bin_dir(),
                        custom,
                    )
                    .map(|_| ())
                    .map_err(|error| Self::error("apply_xp_i386", error))
                }
                InstallExecutionPhase::ApplyGhostImage => {
                    self.apply_ghost(intent, reporter, cancellation)
                }
                InstallExecutionPhase::ApplyWimImage => {
                    self.apply_wim(intent, reporter, cancellation)
                }
                InstallExecutionPhase::ProcessDrivers => self.process_drivers(intent),
                InstallExecutionPhase::RepairBoot => self.repair_boot(intent),
                InstallExecutionPhase::StageDirectPreinstalledSoftware => {
                    // Desktop Windows copies the installers downloaded before destructive work.
                    // When the normal endpoint runs in WinPE, this phase downloads them directly
                    // into the already applied target instead of wasting RAM-disk space on X:.
                    self.stage_preinstalled_software_for_direct(intent, reporter, cancellation)
                }
                InstallExecutionPhase::ApplyAdvancedOptions => {
                    let advanced = Self::legacy_advanced(intent);
                    let is_nt5 = intent.options.is_xp || intent.options.is_xp_i386;
                    let advanced_requested =
                        advanced::validate_direct_advanced_request(&advanced, is_nt5)
                            .map_err(|error| Self::error("invalid_advanced_option", error))?;
                    if let Err(error) =
                        advanced::run_requested_direct_operation(advanced_requested, || {
                            advanced.apply_to_system(&self.target, is_nt5)
                        })
                    {
                        // The target image and boot files already exist at this phase. Advanced
                        // customizations are optional and must not turn a usable installation into
                        // a failed one. Preserve the exact cause as a warning and continue.
                        log::warn!(
                            "[ADVANCED] status=warning detail={error:#}; optional advanced options were not fully applied; installation continues"
                        );
                    }
                    if advanced.disable_windows_defender && !intent.options.unattended_install {
                        return Err(InstallBackendError::new(
                            "required_security_ui_hook_unavailable",
                            "Windows Security UI removal requires unattended installation",
                        ));
                    }
                    if advanced.disable_reserved_storage && !intent.options.unattended_install {
                        log::warn!(
                            "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=unattended_install_disabled"
                        );
                    }
                    if advanced.remove_uwp_apps && !intent.options.unattended_install {
                        return Err(InstallBackendError::new(
                            "required_appx_hook_unavailable",
                            "preinstalled application removal requires unattended installation",
                        ));
                    }
                    self.inject_versioned_user_drivers(is_nt5)?;
                    if intent.options.unattended_install {
                        self.write_unattend(intent)?;
                    }
                    Ok(())
                }
                InstallExecutionPhase::FinishDirectInstall => Ok(()),
                InstallExecutionPhase::VerifyPeEnvironment => self.verify_pe_environment(intent),
                InstallExecutionPhase::InstallPeBootEntry => self.install_pe_boot_entry(),
                InstallExecutionPhase::SelectDataPartition => self.select_data_partition(intent),
                InstallExecutionPhase::PersistPcaCompatibilityPackage => self.persist_pca_package(),
                InstallExecutionPhase::ExportDriversToPeData => {
                    if self.scattered_staging.is_some() {
                        return self.export_drivers_scattered(intent);
                    }
                    let destination = Path::new(&self.data_dir()?).join("drivers");
                    if destination.exists() {
                        std::fs::remove_dir_all(&destination)
                            .map_err(|error| Self::error("clear_pe_driver_backup", error))?;
                    }
                    self.scattered_drivers_unavailable = false;
                    let dism = super::dism::Dism::new();
                    let result = if intent.options.driver_action == DriverAction::AutoImport {
                        dism.export_drivers_for_automatic_restore(&destination.to_string_lossy())
                    } else {
                        dism.export_drivers(&destination.to_string_lossy())
                    };
                    if let Err(error) = result {
                        // Restoring the old drivers is optional. A damaged Driver Store or a
                        // third-party package that DISM cannot export must not block the
                        // reinstall; PE is told not to import old drivers instead.
                        log::warn!(
                            "[Driver] 导出当前系统驱动失败，本次安装继续但不恢复旧驱动: {error:#}"
                        );
                        if destination.exists() {
                            if let Err(cleanup) = std::fs::remove_dir_all(&destination) {
                                log::warn!(
                                    "[Driver] 清理未完成的驱动目录 {} 失败: {cleanup}",
                                    destination.display()
                                );
                            }
                        }
                        self.scattered_drivers_unavailable = true;
                        return Ok(());
                    }
                    #[cfg(feature = "ci-automation")]
                    if let Some(run_id) = ci_drivers::ci_existing_target_driver_scenario_run_id() {
                        ci_drivers::stage_ci_existing_target_driver_fixture(&destination, &run_id)
                            .map_err(|error| Self::error("stage_ci_driver_fixture", error))?;
                    }
                    let actual = lr_core::driver::measure_plain_tree_logical_bytes(&destination)
                        .map_err(|error| Self::error("measure_exported_drivers", error))?;
                    let current_free = DiskManager::current_directory_free_bytes(&destination)
                        .map_err(|error| Self::error("recheck_driver_export_capacity", error))?;
                    let reconciled_budget =
                        self.staging_payload_budget.as_mut().ok_or_else(|| {
                            InstallBackendError::new(
                                "staging_budget_missing",
                                "data capacity budget is missing before driver export",
                            )
                        })?;
                    let (planned, remaining_required) = drivers::reconcile_exported_driver_budget(
                        reconciled_budget,
                        actual,
                        current_free,
                    )?;
                    #[cfg(feature = "ci-automation")]
                    let reconciled_budget = *reconciled_budget;
                    #[cfg(feature = "ci-automation")]
                    if let Some(run_id) = ci_drivers::ci_existing_target_driver_scenario_run_id() {
                        ci_drivers::write_ci_driver_budget_receipt(
                            &run_id,
                            planned,
                            actual,
                            current_free,
                            remaining_required,
                            reconciled_budget,
                        )
                        .map_err(|error| {
                            Self::error("ci_drivers::write_ci_driver_budget_receipt", error)
                        })?;
                    }
                    if actual != planned {
                        log::warn!(
                            "[DATA CAPACITY] reconciled Driver Store preflight to authoritative DISM export: planned={}, actual={}, current_free={}, remaining_required={}",
                            planned,
                            actual,
                            current_free,
                            remaining_required
                        );
                    }
                    Ok(())
                }
                InstallExecutionPhase::VerifySourceImage => {
                    self.verify_source_image(intent, reporter, cancellation)
                }
                InstallExecutionPhase::PreparePreinstalledSoftware => {
                    self.prepare_preinstalled_software(intent, reporter, cancellation)
                }
                InstallExecutionPhase::CopySourceImage => {
                    self.verify_late_payloads_fit_plan(intent)?;
                    if self.scattered_staging.is_some() {
                        self.copy_source_image_scattered(intent, reporter, cancellation)?;
                    } else {
                        self.copy_source_image(intent, reporter, cancellation)?;
                    }
                    self.verify_staged_source_payload_size(intent)
                }
                InstallExecutionPhase::StagePreinstalledSoftware => {
                    self.stage_preinstalled_software_for_pe(intent)
                }
                InstallExecutionPhase::StageUefiSeven => self.stage_uefiseven(),
                InstallExecutionPhase::StageUserDrivers => self.stage_user_drivers(intent),
                InstallExecutionPhase::WritePeInstallConfig => self.write_pe_install_config(intent),
                // Deliberately does not call shutdown/reboot. The UI owns the
                // explicit user confirmation after ReadyToReboot is reported.
                InstallExecutionPhase::ReadyToRebootIntoPe => self.commit_pe_handoff(),
            }
        }
    }
}

#[cfg(test)]
mod tests;
