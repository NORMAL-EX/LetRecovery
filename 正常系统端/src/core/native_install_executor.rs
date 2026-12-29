//! Execution boundary for native system-install intents.
//!
//! This module deliberately keeps Win32 controls away from disk mutation.  It
//! describes the legacy direct and desktop-to-PE workflows as ordered phases
//! and delegates each phase to a backend.  The existing implementation in
//! `ui/install_progress.rs` remains the behavioural reference until its
//! individual operations are moved behind [`InstallExecutionBackend`].

use super::native_install_controller::{InstallMode, StartInstallIntent};

/// Stable partition identity captured immediately before an installation.
///
/// A drive letter is not sufficient because DiskPart and WinPE can reassign
/// letters, and disk/partition numbers can be reused after hot-plug or
/// recreation. Direct installs therefore require the exact physical geometry
/// before the backend is allowed to mutate the target.
#[derive(Clone, Copy, Debug)]
pub struct StableTargetIdentity {
    pub disk_number: u32,
    pub partition_number: u32,
    pub disk_size_bytes: u64,
    pub partition_offset_bytes: u64,
    pub partition_size_bytes: u64,
    pub stable_volume: lr_core::windows_storage::StableVolumeIdentity,
}

/// Compares the immutable physical range used to authorize a later partition write.
///
/// Drive letters, partition numbers, containing-disk capacity and UI capacity snapshots are
/// deliberately excluded. Missing disk/range fields fail closed.
pub fn physical_partition_ranges_match(
    expected_disk_number: Option<u32>,
    expected_offset_bytes: Option<u64>,
    expected_extent_bytes: Option<u64>,
    current_disk_number: Option<u32>,
    current_offset_bytes: Option<u64>,
    current_extent_bytes: Option<u64>,
) -> bool {
    matches!(
        (
            expected_disk_number,
            expected_offset_bytes,
            expected_extent_bytes,
            current_disk_number,
            current_offset_bytes,
            current_extent_bytes,
        ),
        (
            Some(expected_disk),
            Some(expected_offset),
            Some(expected_extent),
            Some(current_disk),
            Some(current_offset),
            Some(current_extent),
        ) if expected_disk == current_disk
            && expected_offset == current_offset
            && expected_extent == current_extent
    )
}

impl StableTargetIdentity {
    pub fn matches_stable_volume(
        self,
        actual: lr_core::windows_storage::StableVolumeIdentity,
    ) -> bool {
        lr_core::windows_storage::same_stable_volume_identity(self.stable_volume, actual)
    }

    /// Match the physical partition range, not mutable inventory presentation fields.
    ///
    /// Partition numbers may be renumbered by unrelated layout changes and the containing disk
    /// size is not part of the addressed volume. They remain in the snapshot for diagnostics only.
    pub fn matches_components(
        self,
        disk_number: Option<u32>,
        _partition_number: Option<u32>,
        _disk_size_bytes: Option<u64>,
        partition_offset_bytes: Option<u64>,
        partition_size_bytes: Option<u64>,
    ) -> bool {
        physical_partition_ranges_match(
            Some(self.disk_number),
            Some(self.partition_offset_bytes),
            Some(self.partition_size_bytes),
            disk_number,
            partition_offset_bytes,
            partition_size_bytes,
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BitLockerRequirement {
    /// The relevant target/boot volumes are already safe to use.
    #[default]
    Ready,
    /// UI must run the existing unlock dialog before starting an executor.
    UnlockRequired,
    /// Existing decryption has started and must reach NotEncrypted first.
    AwaitDecryption,
}

/// Runtime facts produced by read-only preflight in the native UI/controller.
#[derive(Clone, Copy, Debug, Default)]
pub struct InstallExecutionContext {
    pub stable_target: Option<StableTargetIdentity>,
    pub bitlocker: BitLockerRequirement,
}

/// Ordered operations from the old `install_progress.rs` implementation.
///
/// Variants are intentionally semantic.  The backend is responsible for the
/// existing GHO/WIM/XP, BIOS/UEFI and driver sub-branches using fields already
/// present in `StartInstallIntent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallExecutionPhase {
    InspectBitLocker,
    AwaitBitLockerDecryption,
    VerifyPcaBeforeDiskWrite,

    // Direct workflow.
    ResolveStableTarget,
    RunDiskpartScripts,
    ResolveTargetAfterDiskpart,
    PreparePreinstalledSoftware,
    FormatTarget,
    ExportHostDrivers,
    ApplyXpTextModeSource,
    ApplyGhostImage,
    ApplyWimImage,
    ProcessDrivers,
    RepairBoot,
    StageDirectPreinstalledSoftware,
    ApplyAdvancedOptions,
    FinishDirectInstall,

    // Desktop-to-PE workflow.
    VerifyPeEnvironment,
    InstallPeBootEntry,
    SelectDataPartition,
    PersistPcaCompatibilityPackage,
    ExportDriversToPeData,
    VerifySourceImage,
    CopySourceImage,
    StagePreinstalledSoftware,
    StageUefiSeven,
    StageUserDrivers,
    WritePeInstallConfig,
    ReadyToRebootIntoPe,
}

impl InstallExecutionPhase {
    /// The CLI spellings are a wire contract, independent of Debug formatting.
    pub const fn name(self) -> &'static str {
        match self {
            Self::InspectBitLocker => "InspectBitLocker",
            Self::AwaitBitLockerDecryption => "AwaitBitLockerDecryption",
            Self::VerifyPcaBeforeDiskWrite => "VerifyPcaBeforeDiskWrite",
            Self::ResolveStableTarget => "ResolveStableTarget",
            Self::RunDiskpartScripts => "RunDiskpartScripts",
            Self::ResolveTargetAfterDiskpart => "ResolveTargetAfterDiskpart",
            Self::PreparePreinstalledSoftware => "PreparePreinstalledSoftware",
            Self::FormatTarget => "FormatTarget",
            Self::ExportHostDrivers => "ExportHostDrivers",
            Self::ApplyXpTextModeSource => "ApplyXpTextModeSource",
            Self::ApplyGhostImage => "ApplyGhostImage",
            Self::ApplyWimImage => "ApplyWimImage",
            Self::ProcessDrivers => "ProcessDrivers",
            Self::RepairBoot => "RepairBoot",
            Self::StageDirectPreinstalledSoftware => "StageDirectPreinstalledSoftware",
            Self::ApplyAdvancedOptions => "ApplyAdvancedOptions",
            Self::FinishDirectInstall => "FinishDirectInstall",
            Self::VerifyPeEnvironment => "VerifyPeEnvironment",
            Self::InstallPeBootEntry => "InstallPeBootEntry",
            Self::SelectDataPartition => "SelectDataPartition",
            Self::PersistPcaCompatibilityPackage => "PersistPcaCompatibilityPackage",
            Self::ExportDriversToPeData => "ExportDriversToPeData",
            Self::VerifySourceImage => "VerifySourceImage",
            Self::CopySourceImage => "CopySourceImage",
            Self::StagePreinstalledSoftware => "StagePreinstalledSoftware",
            Self::StageUefiSeven => "StageUefiSeven",
            Self::StageUserDrivers => "StageUserDrivers",
            Self::WritePeInstallConfig => "WritePeInstallConfig",
            Self::ReadyToRebootIntoPe => "ReadyToRebootIntoPe",
        }
    }

    pub const fn is_via_pe_commit_phase(self) -> bool {
        matches!(
            self,
            Self::WritePeInstallConfig | Self::InstallPeBootEntry | Self::ReadyToRebootIntoPe
        )
    }

    pub const fn mutates_machine(self) -> bool {
        !matches!(
            self,
            Self::InspectBitLocker
                | Self::AwaitBitLockerDecryption
                | Self::VerifyPcaBeforeDiskWrite
                | Self::ResolveStableTarget
                | Self::VerifyPeEnvironment
                | Self::VerifySourceImage
                | Self::PreparePreinstalledSoftware
        )
    }

    /// Relative duration used only to divide one concrete execution plan into overall-progress
    /// ranges. The ranges are accumulated in plan order; no phase owns a global fixed percentage.
    const fn estimated_weight(self, intent: &StartInstallIntent) -> u16 {
        match self {
            Self::InspectBitLocker => 1,
            Self::AwaitBitLockerDecryption | Self::VerifyPcaBeforeDiskWrite => 2,
            Self::ResolveStableTarget | Self::ResolveTargetAfterDiskpart => 1,
            Self::RunDiskpartScripts => 2,
            Self::PreparePreinstalledSoftware => 10,
            Self::FormatTarget => 3,
            Self::ExportHostDrivers | Self::ExportDriversToPeData => 6,
            Self::ApplyXpTextModeSource
            | Self::ApplyGhostImage
            | Self::ApplyWimImage
            | Self::CopySourceImage => 42,
            Self::ProcessDrivers | Self::RepairBoot => 6,
            Self::StageDirectPreinstalledSoftware => {
                if intent.running_in_pe {
                    12
                } else {
                    2
                }
            }
            Self::ApplyAdvancedOptions => 3,
            Self::FinishDirectInstall
            | Self::SelectDataPartition
            | Self::StageUefiSeven
            | Self::ReadyToRebootIntoPe => 1,
            Self::VerifyPeEnvironment
            | Self::StagePreinstalledSoftware
            | Self::StageUserDrivers => 2,
            Self::InstallPeBootEntry | Self::PersistPcaCompatibilityPackage => 3,
            Self::VerifySourceImage => 10,
            Self::WritePeInstallConfig => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstallProgressRange {
    pub start: u8,
    pub end: u8,
}

impl InstallProgressRange {
    pub fn map(self, phase_progress: u8) -> u8 {
        let progress = phase_progress.min(100);
        let span = u16::from(self.end.saturating_sub(self.start));
        (u16::from(self.start) + span * u16::from(progress) / 100).min(100) as u8
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallExecutionEvent {
    Started {
        total_phases: usize,
    },
    PhaseStarted {
        index: usize,
        total: usize,
        phase: InstallExecutionPhase,
        cancellable: bool,
        overall: InstallProgressRange,
    },
    Progress {
        phase: InstallExecutionPhase,
        percentage: u8,
        detail: String,
    },
    PhaseCompleted {
        index: usize,
        total: usize,
        phase: InstallExecutionPhase,
        overall_end: u8,
    },
    Failed {
        phase: Option<InstallExecutionPhase>,
        code: &'static str,
        message: String,
        boot_change_blocked: bool,
    },
    Cancelled {
        phase: Option<InstallExecutionPhase>,
    },
    Completed(InstallExecutionOutcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallExecutionOutcome {
    DirectInstallCompleted,
    ReadyToRebootIntoPe,
}

impl InstallExecutionOutcome {
    pub const fn name(self) -> &'static str {
        match self {
            Self::DirectInstallCompleted => "DirectInstallCompleted",
            Self::ReadyToRebootIntoPe => "ReadyToRebootIntoPe",
        }
    }
}

mod errors;
pub use errors::{InstallBackendError, InstallExecutionError, PE_BOOT_CHANGE_BLOCKED};

pub trait InstallExecutionReporter {
    fn report(&mut self, event: InstallExecutionEvent);
}

impl<F> InstallExecutionReporter for F
where
    F: FnMut(InstallExecutionEvent),
{
    fn report(&mut self, event: InstallExecutionEvent) {
        self(event);
    }
}

struct PhaseProgressReporter<'a> {
    downstream: &'a mut dyn InstallExecutionReporter,
    phase: InstallExecutionPhase,
    last_percentage: u8,
}

impl InstallExecutionReporter for PhaseProgressReporter<'_> {
    fn report(&mut self, event: InstallExecutionEvent) {
        // Backends supply detail only. The executor owns phase transitions and the one terminal event.
        if let InstallExecutionEvent::Progress {
            percentage, detail, ..
        } = event
        {
            let percentage = percentage.min(100).max(self.last_percentage);
            self.last_percentage = percentage;
            self.downstream.report(InstallExecutionEvent::Progress {
                phase: self.phase,
                percentage,
                detail,
            });
        }
    }
}

pub trait InstallCancellation {
    fn is_cancelled(&self) -> bool;
}

impl<F> InstallCancellation for F
where
    F: Fn() -> bool,
{
    fn is_cancelled(&self) -> bool {
        self()
    }
}

/// Side-effect implementation supplied by the migrated install workflow.
///
/// Long-running phases must periodically inspect `cancellation` and may emit
/// fine-grained progress through `reporter`.  A backend error must represent a
/// verified failure; it must never report success after a failed write.
pub trait InstallExecutionBackend {
    fn execute_phase(
        &mut self,
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        phase: InstallExecutionPhase,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError>;
}

pub struct NativeInstallExecutor;

#[derive(Default)]
struct ViaPeCommitState {
    started: bool,
}

impl ViaPeCommitState {
    fn should_honor_cancellation(&self, cancellation_requested: bool) -> bool {
        cancellation_requested && !self.started
    }

    fn enter_phase(&mut self, mode: InstallMode, phase: InstallExecutionPhase) {
        if mode == InstallMode::ViaPe && phase == InstallExecutionPhase::WritePeInstallConfig {
            self.started = true;
        }
    }

    fn cancellable(&self) -> bool {
        !self.started
    }
}

impl NativeInstallExecutor {
    /// Builds the exact high-level branch without performing any I/O.
    pub fn build_plan(
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
    ) -> Result<Vec<InstallExecutionPhase>, InstallExecutionError> {
        if context.bitlocker == BitLockerRequirement::UnlockRequired {
            return Err(InstallExecutionError::BitLockerUnlockRequired);
        }
        if intent.mode == InstallMode::Direct && context.stable_target.is_none() {
            return Err(InstallExecutionError::MissingStableTarget);
        }
        if intent.options.is_xp_i386 && !intent.options.repair_boot {
            return Err(InstallExecutionError::XpTextModeRequiresBootRepair);
        }

        let mut phases = vec![InstallExecutionPhase::InspectBitLocker];
        if context.bitlocker == BitLockerRequirement::AwaitDecryption {
            phases.push(InstallExecutionPhase::AwaitBitLockerDecryption);
        }
        if intent.options.repair_boot {
            phases.push(InstallExecutionPhase::VerifyPcaBeforeDiskWrite);
        }

        match intent.mode {
            InstallMode::Direct => Self::append_direct_phases(intent, &mut phases),
            InstallMode::ViaPe => Self::append_via_pe_phases(intent, &mut phases),
        }
        Ok(phases)
    }

    /// Allocate monotonic overall-progress ranges from the exact optional phases that will run.
    /// This avoids the old fixed global bands, which moved backwards whenever two optional phases
    /// shared a band or a PE-hosted Direct download occurred after image and boot work.
    pub fn progress_ranges(
        intent: &StartInstallIntent,
        plan: &[InstallExecutionPhase],
    ) -> Vec<InstallProgressRange> {
        let total_weight = plan
            .iter()
            .map(|phase| u32::from(phase.estimated_weight(intent)))
            .sum::<u32>()
            .max(1);
        let mut completed_weight = 0_u32;
        plan.iter()
            .enumerate()
            .map(|(index, phase)| {
                let start = (completed_weight.saturating_mul(100) / total_weight).min(100) as u8;
                completed_weight =
                    completed_weight.saturating_add(u32::from(phase.estimated_weight(intent)));
                let end = if index + 1 == plan.len() {
                    100
                } else {
                    (completed_weight.saturating_mul(100) / total_weight).min(100) as u8
                };
                InstallProgressRange { start, end }
            })
            .collect()
    }

    fn append_direct_phases(intent: &StartInstallIntent, phases: &mut Vec<InstallExecutionPhase>) {
        phases.push(InstallExecutionPhase::ResolveStableTarget);
        if intent.options.export_drivers && !intent.options.is_xp_i386 {
            // Driver preservation must complete while the source Windows volume is still intact.
            phases.push(InstallExecutionPhase::ExportHostDrivers);
        }
        if intent.options.run_diskpart_scripts {
            phases.push(InstallExecutionPhase::RunDiskpartScripts);
            phases.push(InstallExecutionPhase::ResolveTargetAfterDiskpart);
        }
        phases.push(InstallExecutionPhase::VerifySourceImage);
        let has_preinstalled_software = !intent
            .options
            .advanced_options
            .preinstalled_software
            .is_empty();
        if has_preinstalled_software && !intent.running_in_pe {
            phases.push(InstallExecutionPhase::PreparePreinstalledSoftware);
        }
        phases.push(InstallExecutionPhase::FormatTarget);

        if intent.options.is_xp_i386 {
            // XP text-mode setup owns image copying, AHCI/NVMe/USB3 integration
            // and NT5 boot preparation.  The later generic phases must not run.
            phases.push(InstallExecutionPhase::ApplyXpTextModeSource);
            phases.push(InstallExecutionPhase::FinishDirectInstall);
            return;
        }

        phases.push(if intent.is_gho {
            InstallExecutionPhase::ApplyGhostImage
        } else {
            InstallExecutionPhase::ApplyWimImage
        });
        if intent.options.repair_boot {
            phases.push(InstallExecutionPhase::RepairBoot);
        }
        // The image has already been applied. Complete the boot-critical result before optional
        // driver restoration can report a terminal storage-coverage failure.
        phases.push(InstallExecutionPhase::ProcessDrivers);
        if has_preinstalled_software {
            // On desktop Windows this copies the already downloaded installers. When this normal
            // endpoint runs inside WinPE, this is the real network download into the applied
            // target and therefore receives a larger plan-aware progress weight.
            phases.push(InstallExecutionPhase::StageDirectPreinstalledSoftware);
        }
        phases.push(InstallExecutionPhase::ApplyAdvancedOptions);
        phases.push(InstallExecutionPhase::FinishDirectInstall);
    }

    fn append_via_pe_phases(intent: &StartInstallIntent, phases: &mut Vec<InstallExecutionPhase>) {
        phases.extend([InstallExecutionPhase::VerifyPeEnvironment]);
        if !intent
            .options
            .advanced_options
            .preinstalled_software
            .is_empty()
        {
            phases.push(InstallExecutionPhase::PreparePreinstalledSoftware);
        }
        phases.push(InstallExecutionPhase::SelectDataPartition);
        if intent.options.repair_boot {
            phases.push(InstallExecutionPhase::PersistPcaCompatibilityPackage);
        }
        if intent.options.export_drivers {
            phases.push(InstallExecutionPhase::ExportDriversToPeData);
        }
        phases.extend([
            InstallExecutionPhase::VerifySourceImage,
            InstallExecutionPhase::CopySourceImage,
        ]);
        if !intent
            .options
            .advanced_options
            .preinstalled_software
            .is_empty()
        {
            phases.push(InstallExecutionPhase::StagePreinstalledSoftware);
        }
        if intent.options.repair_boot && intent.options.advanced_options.win7_uefi_patch {
            phases.push(InstallExecutionPhase::StageUefiSeven);
        }
        phases.extend([
            InstallExecutionPhase::StageUserDrivers,
            InstallExecutionPhase::WritePeInstallConfig,
            // Installing the one-shot PE boot entry is the final machine
            // mutation. Every source, package and configuration artifact is
            // fully staged and verified before boot state is touched.
            InstallExecutionPhase::InstallPeBootEntry,
            InstallExecutionPhase::ReadyToRebootIntoPe,
        ]);
    }

    #[cfg(any(test, not(feature = "non-elevated-tests")))]
    fn execute_plan(
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        backend: &mut dyn InstallExecutionBackend,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<InstallExecutionOutcome, InstallExecutionError> {
        log::info!(
            "event=install.started endpoint=desktop mode={}",
            match intent.mode {
                InstallMode::Direct => "direct",
                InstallMode::ViaPe => "via_pe",
            }
        );
        let mut active = None;
        let result = Self::run_phases(
            intent,
            context,
            backend,
            reporter,
            cancellation,
            &mut active,
        );
        Self::finish(result, active, reporter)
    }

    fn finish(
        result: Result<InstallExecutionOutcome, InstallExecutionError>,
        phase: Option<InstallExecutionPhase>,
        reporter: &mut dyn InstallExecutionReporter,
    ) -> Result<InstallExecutionOutcome, InstallExecutionError> {
        let stage = phase.map_or("preflight", InstallExecutionPhase::name);
        let event = match &result {
            Ok(outcome) => {
                log::info!("event=install.completed outcome={}", outcome.name());
                InstallExecutionEvent::Completed(*outcome)
            }
            Err(InstallExecutionError::Cancelled) => {
                log::info!("event=install.cancelled phase={stage}");
                InstallExecutionEvent::Cancelled { phase }
            }
            Err(error) => {
                let code = error.code();
                log::error!(
                    "event=install.failed phase={stage} code={code} cause={}",
                    lr_core::operation::redact_log_text(&error.to_string())
                );
                InstallExecutionEvent::Failed {
                    phase,
                    code,
                    message: error.user_message(),
                    boot_change_blocked: error.boot_change_blocked(),
                }
            }
        };
        reporter.report(event);
        result
    }

    #[cfg(any(test, not(feature = "non-elevated-tests")))]
    fn run_phases(
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        backend: &mut dyn InstallExecutionBackend,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
        active: &mut Option<InstallExecutionPhase>,
    ) -> Result<InstallExecutionOutcome, InstallExecutionError> {
        let plan = Self::build_plan(intent, context)?;
        let progress_ranges = Self::progress_ranges(intent, &plan);
        reporter.report(InstallExecutionEvent::Started {
            total_phases: plan.len(),
        });
        let mut via_pe_commit = ViaPeCommitState::default();
        for (offset, phase) in plan.iter().copied().enumerate() {
            *active = Some(phase);
            if via_pe_commit.should_honor_cancellation(cancellation.is_cancelled()) {
                return Err(InstallExecutionError::Cancelled);
            }
            via_pe_commit.enter_phase(intent.mode, phase);
            let index = offset + 1;
            let overall = progress_ranges[offset];
            log::info!(
                "event=install.phase_started phase={} index={index} total={} cancellable={}",
                phase.name(),
                plan.len(),
                via_pe_commit.cancellable()
            );
            reporter.report(InstallExecutionEvent::PhaseStarted {
                index,
                total: plan.len(),
                phase,
                cancellable: via_pe_commit.cancellable(),
                overall,
            });
            let result = {
                let mut phase_reporter = PhaseProgressReporter {
                    downstream: reporter,
                    phase,
                    last_percentage: 0,
                };
                backend.execute_phase(intent, context, phase, &mut phase_reporter, cancellation)
            };
            if let Err(source) = result {
                if source.is_cancelled() {
                    return Err(InstallExecutionError::Cancelled);
                }
                return Err(InstallExecutionError::Backend { phase, source });
            }
            log::info!(
                "event=install.phase_completed phase={} index={index}",
                phase.name()
            );
            reporter.report(InstallExecutionEvent::PhaseCompleted {
                index,
                total: plan.len(),
                phase,
                overall_end: overall.end,
            });
        }
        let outcome = match intent.mode {
            InstallMode::Direct => InstallExecutionOutcome::DirectInstallCompleted,
            InstallMode::ViaPe => InstallExecutionOutcome::ReadyToRebootIntoPe,
        };
        Ok(outcome)
    }

    /// Runs an already validated intent through the production or injected backend.
    ///
    /// Development builds keep the public execution boundary disabled. Unit tests exercise the
    /// same private state-machine loop with inert backends so every phase can be fault-injected
    /// without invoking a Windows API or mutating a disk.
    pub fn execute(
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        backend: &mut dyn InstallExecutionBackend,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<InstallExecutionOutcome, InstallExecutionError> {
        #[cfg(feature = "non-elevated-tests")]
        {
            let _ = (intent, context, backend, cancellation);
            Self::finish(
                Err(InstallExecutionError::DevelopmentBuildDenied),
                None,
                reporter,
            )
        }

        #[cfg(not(feature = "non-elevated-tests"))]
        {
            Self::execute_plan(intent, context, backend, reporter, cancellation)
        }
    }
}

#[cfg(test)]
mod tests;
