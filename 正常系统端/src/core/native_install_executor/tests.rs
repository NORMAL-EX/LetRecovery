use super::*;

#[test]
fn security_block_is_identified_by_its_stable_backend_code_only() {
    let blocked = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::InstallPeBootEntry,
        source: InstallBackendError::new(PE_BOOT_CHANGE_BLOCKED, "bcdedit ended silently"),
    };
    assert!(blocked.boot_change_blocked());
    assert!(blocked.user_message().contains("安全软件"));
    let ordinary = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::InstallPeBootEntry,
        source: InstallBackendError::new("install_pe_boot_entry", "拒绝访问"),
    };
    assert!(!ordinary.boot_change_blocked());
}
use std::cell::Cell;
use std::rc::Rc;

use crate::core::native_install_controller::InstallOptions;
use crate::core::ui_state::{AdvancedOptionsData, BootModeSelection, DriverAction};
use lr_core::boot_pca::BootPcaMode;

fn intent(mode: InstallMode) -> StartInstallIntent {
    StartInstallIntent {
        mode,
        running_in_pe: false,
        target_partition: "E:".to_string(),
        target_disk_number: 1,
        target_partition_number: 2,
        target_disk_size_bytes: 1_000_000_000_000,
        target_partition_offset_bytes: 1_048_576,
        target_partition_size_bytes: 500_000_000_000,
        target_stable_identity: lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                disk_number: 1,
                offset_bytes: 1_048_576,
                extent_length_bytes: 500_000_000_000,
            },
            disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [1; 16] },
            partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                partition_id: [2; 16],
            },
            device_id_hash: Some([3; 32]),
        },
        image_path: "D:\\install.wim".to_string(),
        image_backing_path: String::new(),
        volume_index: 1,
        is_system_partition: mode == InstallMode::ViaPe,
        pe_index: (mode == InstallMode::ViaPe).then_some(0),
        is_gho: false,
        options: InstallOptions {
            format_partition: true,
            repair_boot: true,
            unattended_install: true,
            export_drivers: true,
            auto_reboot: false,
            automation_shutdown_on_terminal: false,
            boot_mode: BootModeSelection::Auto,
            boot_pca_mode: BootPcaMode::Auto,
            advanced_options: AdvancedOptionsData::default(),
            driver_action: DriverAction::AutoImport,
            custom_unattend_path: String::new(),
            is_xp: false,
            is_xp_i386: false,
            run_diskpart_scripts: false,
            custom_install_plan: lr_core::custom_install::CustomInstallPlan::default(),
        },
    }
}

fn direct_context() -> InstallExecutionContext {
    InstallExecutionContext {
        stable_target: Some(StableTargetIdentity {
            disk_number: 2,
            partition_number: 3,
            disk_size_bytes: 2_000_000_000_000,
            partition_offset_bytes: 1_048_576,
            partition_size_bytes: 1_000_000_000_000,
            stable_volume: lr_core::windows_storage::StableVolumeIdentity {
                extent: lr_core::windows_storage::VolumeIdentity {
                    disk_number: 2,
                    offset_bytes: 1_048_576,
                    extent_length_bytes: 1_000_000_000_000,
                },
                disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [1; 16] },
                partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                    partition_id: [2; 16],
                },
                device_id_hash: Some([3; 32]),
            },
        }),
        bitlocker: BitLockerRequirement::Ready,
    }
}

fn add_selected_software(request: &mut StartInstallIntent) {
    request.options.advanced_options.preinstalled_software.push(
        lr_core::software_install::SelectedSoftwarePackage {
            id: "example".into(),
            name: "Example".into(),
            download_url: "https://example.invalid/setup.exe".into(),
            filename: "setup.exe".into(),
            silent_command: "{installer} /S".into(),
            requires_admin: true,
        },
    );
}

#[test]
fn plan_derived_progress_ranges_are_contiguous_and_monotonic() {
    for mut request in [intent(InstallMode::Direct), intent(InstallMode::ViaPe)] {
        add_selected_software(&mut request);
        let context = if request.mode == InstallMode::Direct {
            direct_context()
        } else {
            InstallExecutionContext::default()
        };
        let plan = NativeInstallExecutor::build_plan(&request, &context).unwrap();
        let ranges = NativeInstallExecutor::progress_ranges(&request, &plan);
        assert_eq!(ranges.len(), plan.len());
        assert_eq!(ranges.first().unwrap().start, 0);
        assert_eq!(ranges.last().unwrap().end, 100);
        for pair in ranges.windows(2) {
            assert_eq!(pair[0].end, pair[1].start);
            assert_eq!(pair[0].map(100), pair[1].map(0));
            assert!(pair[0].start <= pair[0].end);
        }
        assert!(ranges.last().unwrap().start <= ranges.last().unwrap().end);
    }
}

#[test]
fn pe_hosted_direct_software_download_is_a_post_image_phase_without_regression() {
    let mut request = intent(InstallMode::Direct);
    request.running_in_pe = true;
    add_selected_software(&mut request);
    let plan = NativeInstallExecutor::build_plan(&request, &direct_context()).unwrap();
    assert!(!plan.contains(&InstallExecutionPhase::PreparePreinstalledSoftware));
    let image = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::ApplyWimImage)
        .unwrap();
    let boot = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::RepairBoot)
        .unwrap();
    let drivers = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::ProcessDrivers)
        .unwrap();
    let software = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::StageDirectPreinstalledSoftware)
        .unwrap();
    let advanced = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::ApplyAdvancedOptions)
        .unwrap();
    assert!(image < boot && boot < drivers && drivers < software && software < advanced);
    let ranges = NativeInstallExecutor::progress_ranges(&request, &plan);
    assert!(ranges[image].end <= ranges[software].start);
    assert!(ranges[software].end > ranges[software].start);
}

#[test]
fn direct_install_completes_boot_before_driver_postprocessing() {
    let request = intent(InstallMode::Direct);
    let plan = NativeInstallExecutor::build_plan(&request, &direct_context()).unwrap();
    let boot = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::RepairBoot)
        .unwrap();
    let drivers = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::ProcessDrivers)
        .unwrap();
    assert!(boot < drivers);
}

#[test]
fn ready_bitlocker_context_never_schedules_decryption() {
    let request = intent(InstallMode::Direct);
    let plan = NativeInstallExecutor::build_plan(&request, &direct_context()).unwrap();
    assert!(!plan.contains(&InstallExecutionPhase::AwaitBitLockerDecryption));
}

#[test]
fn desktop_direct_downloads_before_write_and_stages_after_boot() {
    let mut request = intent(InstallMode::Direct);
    add_selected_software(&mut request);
    let plan = NativeInstallExecutor::build_plan(&request, &direct_context()).unwrap();
    let prepare = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::PreparePreinstalledSoftware)
        .unwrap();
    let format = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::FormatTarget)
        .unwrap();
    let boot = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::RepairBoot)
        .unwrap();
    let stage = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::StageDirectPreinstalledSoftware)
        .unwrap();
    assert!(prepare < format && boot < stage);
}

#[test]
fn stable_target_identity_rejects_reused_numbers_with_changed_geometry() {
    let identity = direct_context().stable_target.unwrap();
    assert!(identity.matches_components(
        Some(2),
        Some(3),
        Some(2_000_000_000_000),
        Some(1_048_576),
        Some(1_000_000_000_000),
    ));
    assert!(!identity.matches_components(
        Some(2),
        Some(3),
        Some(2_000_000_000_000),
        Some(1_048_576),
        Some(999_999_995_904),
    ));
    assert!(identity.matches_components(
        Some(2),
        Some(99),
        Some(3_000_000_000_000),
        Some(1_048_576),
        Some(1_000_000_000_000),
    ));
    assert!(!identity.matches_components(
        Some(2),
        Some(3),
        Some(2_000_000_000_000),
        Some(2_097_152),
        Some(1_000_000_000_000),
    ));
    assert!(!identity.matches_components(
        None,
        Some(3),
        Some(2_000_000_000_000),
        Some(1_048_576),
        Some(1_000_000_000_000),
    ));
}

#[test]
fn direct_plan_preflights_pca_before_first_mutation() {
    let plan =
        NativeInstallExecutor::build_plan(&intent(InstallMode::Direct), &direct_context()).unwrap();
    let pca = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::VerifyPcaBeforeDiskWrite)
        .unwrap();
    let first_write = plan
        .iter()
        .position(|phase| phase.mutates_machine())
        .unwrap();
    assert!(pca < first_write);
    assert!(plan.contains(&InstallExecutionPhase::ApplyWimImage));
    assert!(!plan.contains(&InstallExecutionPhase::ApplyGhostImage));
}

#[test]
fn direct_plan_exports_requested_drivers_before_target_writes() {
    let plan =
        NativeInstallExecutor::build_plan(&intent(InstallMode::Direct), &direct_context()).unwrap();
    let export = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::ExportHostDrivers)
        .unwrap();
    let format = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::FormatTarget)
        .unwrap();
    assert!(export < format);
}

#[test]
fn direct_plan_verifies_source_before_any_target_write() {
    let plan =
        NativeInstallExecutor::build_plan(&intent(InstallMode::Direct), &direct_context()).unwrap();
    let verify = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::VerifySourceImage)
        .unwrap();
    let format = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::FormatTarget)
        .unwrap();
    assert!(verify < format);
}

#[test]
fn xp_text_mode_without_boot_repair_is_rejected_before_planning() {
    for mode in [InstallMode::Direct, InstallMode::ViaPe] {
        let mut request = intent(mode);
        request.options.is_xp_i386 = true;
        request.options.repair_boot = false;
        assert!(matches!(
            NativeInstallExecutor::build_plan(&request, &direct_context()),
            Err(InstallExecutionError::XpTextModeRequiresBootRepair)
        ));
    }
}

#[test]
fn direct_gho_and_xp_paths_are_mutually_exclusive() {
    let mut gho = intent(InstallMode::Direct);
    gho.is_gho = true;
    let gho_plan = NativeInstallExecutor::build_plan(&gho, &direct_context()).unwrap();
    assert!(gho_plan.contains(&InstallExecutionPhase::ApplyGhostImage));
    assert!(!gho_plan.contains(&InstallExecutionPhase::ApplyWimImage));

    let mut xp = intent(InstallMode::Direct);
    xp.options.is_xp = true;
    xp.options.is_xp_i386 = true;
    let xp_plan = NativeInstallExecutor::build_plan(&xp, &direct_context()).unwrap();
    assert!(xp_plan.contains(&InstallExecutionPhase::ApplyXpTextModeSource));
    assert!(!xp_plan.contains(&InstallExecutionPhase::ProcessDrivers));
    assert!(!xp_plan.contains(&InstallExecutionPhase::RepairBoot));
}

#[test]
fn via_pe_plan_keeps_staging_and_config_order() {
    let plan = NativeInstallExecutor::build_plan(
        &intent(InstallMode::ViaPe),
        &InstallExecutionContext::default(),
    )
    .unwrap();
    let boot = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::InstallPeBootEntry)
        .unwrap();
    let verify = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::VerifySourceImage)
        .unwrap();
    let copy = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::CopySourceImage)
        .unwrap();
    let config = plan
        .iter()
        .position(|phase| *phase == InstallExecutionPhase::WritePeInstallConfig)
        .unwrap();
    assert!(verify < copy && copy < config && config < boot);
}

#[test]
fn via_pe_commit_state_honors_only_pre_boundary_cancellation() {
    let mut state = ViaPeCommitState::default();
    assert!(state.cancellable());
    assert!(state.should_honor_cancellation(true));

    state.enter_phase(InstallMode::ViaPe, InstallExecutionPhase::StageUserDrivers);
    assert!(state.should_honor_cancellation(true));

    state.enter_phase(
        InstallMode::ViaPe,
        InstallExecutionPhase::WritePeInstallConfig,
    );
    assert!(!state.cancellable());
    assert!(!state.should_honor_cancellation(true));

    for phase in [
        InstallExecutionPhase::InstallPeBootEntry,
        InstallExecutionPhase::ReadyToRebootIntoPe,
    ] {
        state.enter_phase(InstallMode::ViaPe, phase);
        assert!(!state.should_honor_cancellation(true));
        assert!(!state.cancellable());
    }
}

#[test]
fn via_pe_commit_boundary_ignores_late_cancellation_and_marks_ui_noncancellable() {
    struct CancellingBackend {
        cancelled: Rc<Cell<bool>>,
        phases: Vec<InstallExecutionPhase>,
    }

    impl InstallExecutionBackend for CancellingBackend {
        fn execute_phase(
            &mut self,
            _: &StartInstallIntent,
            _: &InstallExecutionContext,
            phase: InstallExecutionPhase,
            _: &mut dyn InstallExecutionReporter,
            _: &dyn InstallCancellation,
        ) -> Result<(), InstallBackendError> {
            self.phases.push(phase);
            if phase == InstallExecutionPhase::WritePeInstallConfig {
                self.cancelled.set(true);
            }
            Ok(())
        }
    }

    let cancelled = Rc::new(Cell::new(false));
    let mut backend = CancellingBackend {
        cancelled: cancelled.clone(),
        phases: Vec::new(),
    };
    let mut started = Vec::new();
    let mut reporter = |event| {
        if let InstallExecutionEvent::PhaseStarted {
            phase, cancellable, ..
        } = event
        {
            started.push((phase, cancellable));
        }
    };
    let cancellation = || cancelled.get();

    assert!(matches!(
        NativeInstallExecutor::execute_plan(
            &intent(InstallMode::ViaPe),
            &InstallExecutionContext::default(),
            &mut backend,
            &mut reporter,
            &cancellation,
        ),
        Ok(InstallExecutionOutcome::ReadyToRebootIntoPe)
    ));
    assert!(backend
        .phases
        .contains(&InstallExecutionPhase::InstallPeBootEntry));
    assert!(backend
        .phases
        .contains(&InstallExecutionPhase::ReadyToRebootIntoPe));
    for phase in [
        InstallExecutionPhase::WritePeInstallConfig,
        InstallExecutionPhase::InstallPeBootEntry,
        InstallExecutionPhase::ReadyToRebootIntoPe,
    ] {
        assert_eq!(
            started.iter().find(|(candidate, _)| *candidate == phase),
            Some(&(phase, false))
        );
    }
}

#[test]
fn via_pe_cancellation_before_commit_never_writes_handoff_config() {
    struct CancellingBackend {
        cancelled: Rc<Cell<bool>>,
        phases: Vec<InstallExecutionPhase>,
    }

    impl InstallExecutionBackend for CancellingBackend {
        fn execute_phase(
            &mut self,
            _: &StartInstallIntent,
            _: &InstallExecutionContext,
            phase: InstallExecutionPhase,
            _: &mut dyn InstallExecutionReporter,
            _: &dyn InstallCancellation,
        ) -> Result<(), InstallBackendError> {
            self.phases.push(phase);
            if phase == InstallExecutionPhase::StageUserDrivers {
                self.cancelled.set(true);
            }
            Ok(())
        }
    }

    let cancelled = Rc::new(Cell::new(false));
    let mut backend = CancellingBackend {
        cancelled: cancelled.clone(),
        phases: Vec::new(),
    };
    let mut reporter = |_: InstallExecutionEvent| {};
    let cancellation = || cancelled.get();

    assert!(matches!(
        NativeInstallExecutor::execute_plan(
            &intent(InstallMode::ViaPe),
            &InstallExecutionContext::default(),
            &mut backend,
            &mut reporter,
            &cancellation,
        ),
        Err(InstallExecutionError::Cancelled)
    ));
    assert!(!backend
        .phases
        .contains(&InstallExecutionPhase::WritePeInstallConfig));
    assert!(!backend
        .phases
        .contains(&InstallExecutionPhase::InstallPeBootEntry));
}

#[test]
fn unsafe_runtime_facts_fail_closed() {
    assert!(matches!(
        NativeInstallExecutor::build_plan(
            &intent(InstallMode::Direct),
            &InstallExecutionContext::default()
        ),
        Err(InstallExecutionError::MissingStableTarget)
    ));
    let locked = InstallExecutionContext {
        stable_target: direct_context().stable_target,
        bitlocker: BitLockerRequirement::UnlockRequired,
    };
    assert!(matches!(
        NativeInstallExecutor::build_plan(&intent(InstallMode::Direct), &locked),
        Err(InstallExecutionError::BitLockerUnlockRequired)
    ));
}

#[test]
fn user_messages_are_localized_by_error_category_without_losing_log_context() {
    assert_eq!(
        InstallExecutionError::MissingStableTarget.user_message(),
        crate::tr!("目标分区状态已变化，安装已在写入前停止。请刷新分区后重试。")
    );
    assert_eq!(
        InstallExecutionError::BitLockerUnlockRequired.user_message(),
        crate::tr!("目标分区已被 BitLocker 锁定。请先解锁分区，再重新开始安装。")
    );

    let error = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::ApplyWimImage,
        source: InstallBackendError::new("wim_apply_failed", "diagnostic-only-detail-0x80070005"),
    };
    assert_eq!(
        error.user_message(),
        crate::tr!("释放系统镜像失败，安装已停止。")
    );
    assert!(!error.user_message().contains("diagnostic-only-detail"));
    let diagnostic = error.to_string();
    assert!(diagnostic.contains("wim_apply_failed"));
    assert!(diagnostic.contains("diagnostic-only-detail-0x80070005"));
    assert!(diagnostic.contains("ApplyWimImage"));

    let image_error = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::VerifySourceImage,
        source: InstallBackendError::new(
            "source_image_verification_failed",
            "private-source-path-and-low-level-detail",
        ),
    };
    let image_message = image_error.user_message();
    assert!(image_message.contains("IMG_VERIFY_FAILED"));
    assert!(image_message.contains(&crate::tr!("可能原因")));
    assert!(!image_message.contains("private-source-path"));
    assert!(!image_message.contains("source_image_verification_failed"));

    let storage_error = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::VerifyPcaBeforeDiskWrite,
        source: InstallBackendError::new(
            "storage_driver_package_verification",
            "private-package-path",
        ),
    };
    let storage_message = storage_error.user_message();
    assert!(storage_message.contains(&crate::tr!("启动存储控制器驱动检查失败")));
    assert!(!storage_message.contains("private-package-path"));
    assert!(!storage_message.contains("PCA"));

    let fragmented = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::SelectDataPartition,
        source: InstallBackendError::new(
            "no_data_partition",
            "aggregate free bytes are diagnostic-only",
        ),
    };
    let fragmented_message = fragmented.user_message();
    assert!(fragmented_message.contains(&crate::tr!("多个分区末尾的空闲区彼此不连续")));
    assert!(fragmented_message.contains(&crate::tr!("不会把磁盘转换为动态跨区卷")));
    assert!(!fragmented_message.contains("diagnostic-only"));
}

#[test]
fn every_install_phase_has_a_nonempty_user_failure_boundary() {
    let phases = [
        InstallExecutionPhase::InspectBitLocker,
        InstallExecutionPhase::AwaitBitLockerDecryption,
        InstallExecutionPhase::VerifyPcaBeforeDiskWrite,
        InstallExecutionPhase::ResolveStableTarget,
        InstallExecutionPhase::RunDiskpartScripts,
        InstallExecutionPhase::ResolveTargetAfterDiskpart,
        InstallExecutionPhase::PreparePreinstalledSoftware,
        InstallExecutionPhase::FormatTarget,
        InstallExecutionPhase::ExportHostDrivers,
        InstallExecutionPhase::ApplyXpTextModeSource,
        InstallExecutionPhase::ApplyGhostImage,
        InstallExecutionPhase::ApplyWimImage,
        InstallExecutionPhase::ProcessDrivers,
        InstallExecutionPhase::RepairBoot,
        InstallExecutionPhase::StageDirectPreinstalledSoftware,
        InstallExecutionPhase::ApplyAdvancedOptions,
        InstallExecutionPhase::FinishDirectInstall,
        InstallExecutionPhase::VerifyPeEnvironment,
        InstallExecutionPhase::InstallPeBootEntry,
        InstallExecutionPhase::SelectDataPartition,
        InstallExecutionPhase::PersistPcaCompatibilityPackage,
        InstallExecutionPhase::ExportDriversToPeData,
        InstallExecutionPhase::VerifySourceImage,
        InstallExecutionPhase::CopySourceImage,
        InstallExecutionPhase::StagePreinstalledSoftware,
        InstallExecutionPhase::StageUefiSeven,
        InstallExecutionPhase::StageUserDrivers,
        InstallExecutionPhase::WritePeInstallConfig,
        InstallExecutionPhase::ReadyToRebootIntoPe,
    ];
    for phase in phases {
        let message = InstallExecutionError::Backend {
            phase,
            source: InstallBackendError::new("secret-code", "secret-detail"),
        }
        .user_message();
        assert!(!message.trim().is_empty(), "missing message for {phase:?}");
        assert!(!message.contains("secret-code"));
        assert!(!message.contains("secret-detail"));
    }
}

#[test]
fn every_supported_install_phase_stops_on_injected_api_error() {
    struct FailAtPhase {
        fail_at: InstallExecutionPhase,
        code: &'static str,
        detail: &'static str,
        observed: Vec<InstallExecutionPhase>,
    }

    impl InstallExecutionBackend for FailAtPhase {
        fn execute_phase(
            &mut self,
            _: &StartInstallIntent,
            _: &InstallExecutionContext,
            phase: InstallExecutionPhase,
            reporter: &mut dyn InstallExecutionReporter,
            _: &dyn InstallCancellation,
        ) -> Result<(), InstallBackendError> {
            self.observed.push(phase);
            if phase == self.fail_at {
                // Even a backend with a delayed terminal notification cannot own the result.
                reporter.report(InstallExecutionEvent::Cancelled { phase: Some(phase) });
                return Err(InstallBackendError::new(self.code, self.detail));
            }
            Ok(())
        }
    }

    let mut direct = intent(InstallMode::Direct);
    add_selected_software(&mut direct);
    let awaiting_decryption = InstallExecutionContext {
        stable_target: direct_context().stable_target,
        bitlocker: BitLockerRequirement::AwaitDecryption,
    };

    let mut ghost = intent(InstallMode::Direct);
    ghost.is_gho = true;

    let mut xp = intent(InstallMode::Direct);
    xp.options.is_xp = true;
    xp.options.is_xp_i386 = true;

    let mut via_pe = intent(InstallMode::ViaPe);
    add_selected_software(&mut via_pe);
    via_pe.options.advanced_options.win7_uefi_patch = true;

    let scenarios = [
        (direct, awaiting_decryption),
        (ghost, direct_context()),
        (xp, direct_context()),
        (via_pe, InstallExecutionContext::default()),
    ];
    let modeled_api_errors = [
        (
            "modeled_access_denied",
            "private-path ERROR_ACCESS_DENIED 5",
        ),
        (
            "modeled_sharing_violation",
            "private-path ERROR_SHARING_VIOLATION 32",
        ),
        ("modeled_disk_full", "private-path ERROR_DISK_FULL 112"),
        ("modeled_timeout", "private-path WAIT_TIMEOUT 258"),
        (
            "modeled_device_removed",
            "private-path ERROR_DEVICE_NOT_CONNECTED 1167",
        ),
        ("modeled_com_failure", "private-path E_FAIL 0x80004005"),
    ];
    let mut covered = Vec::new();

    for (request, context) in scenarios {
        let plan = NativeInstallExecutor::build_plan(&request, &context).unwrap();
        for (failure_offset, fail_at) in plan.iter().copied().enumerate() {
            for (code, detail) in modeled_api_errors {
                let mut backend = FailAtPhase {
                    fail_at,
                    code,
                    detail,
                    observed: Vec::new(),
                };
                let mut events = Vec::new();
                let mut reporter = |event| events.push(event);
                let cancellation = || false;
                let result = NativeInstallExecutor::execute_plan(
                    &request,
                    &context,
                    &mut backend,
                    &mut reporter,
                    &cancellation,
                );

                let expected = result.unwrap_err();
                assert!(
                    matches!(&expected, InstallExecutionError::Backend { phase, source }
                    if *phase == fail_at && source.code == code && source.detail.to_string() == detail)
                );
                assert_eq!(
                    backend.observed,
                    plan[..=failure_offset],
                    "a later phase ran after {code} at {fail_at:?}"
                );

                let started = events
                    .iter()
                    .filter_map(|event| match event {
                        InstallExecutionEvent::PhaseStarted { phase, .. } => Some(*phase),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let completed = events
                    .iter()
                    .filter_map(|event| match event {
                        InstallExecutionEvent::PhaseCompleted { phase, .. } => Some(*phase),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(started, plan[..=failure_offset]);
                assert_eq!(completed, plan[..failure_offset]);
                assert!(!events
                    .iter()
                    .any(|event| matches!(event, InstallExecutionEvent::Completed(_))));

                let terminal = events
                    .iter()
                    .filter(|event| {
                        matches!(
                            event,
                            InstallExecutionEvent::Completed(_)
                                | InstallExecutionEvent::Cancelled { .. }
                                | InstallExecutionEvent::Failed { .. }
                        )
                    })
                    .count();
                assert_eq!(terminal, 1);
                assert!(
                    matches!(events.last(), Some(InstallExecutionEvent::Failed { phase: Some(failed), code: emitted, .. }) if *failed == fail_at && *emitted == code)
                );
                let user_message = expected.user_message();
                assert!(!user_message.trim().is_empty());
                assert!(!user_message.contains(code));
                assert!(!user_message.contains("private-path"));
                assert!(!user_message.contains(detail));
                let diagnostic = expected.to_string();
                assert!(diagnostic.contains(&format!("{fail_at:?}")));
                assert!(diagnostic.contains(code));
                assert!(diagnostic.contains(detail));
            }

            if !covered.contains(&fail_at) {
                covered.push(fail_at);
            }
        }
    }

    // The two DiskPart-named phases are intentionally excluded: they only deserialize old
    // state and new intents are forbidden from enabling script execution.
    let supported_phases = [
        InstallExecutionPhase::InspectBitLocker,
        InstallExecutionPhase::AwaitBitLockerDecryption,
        InstallExecutionPhase::VerifyPcaBeforeDiskWrite,
        InstallExecutionPhase::ResolveStableTarget,
        InstallExecutionPhase::PreparePreinstalledSoftware,
        InstallExecutionPhase::FormatTarget,
        InstallExecutionPhase::ExportHostDrivers,
        InstallExecutionPhase::ApplyXpTextModeSource,
        InstallExecutionPhase::ApplyGhostImage,
        InstallExecutionPhase::ApplyWimImage,
        InstallExecutionPhase::ProcessDrivers,
        InstallExecutionPhase::RepairBoot,
        InstallExecutionPhase::StageDirectPreinstalledSoftware,
        InstallExecutionPhase::ApplyAdvancedOptions,
        InstallExecutionPhase::FinishDirectInstall,
        InstallExecutionPhase::VerifyPeEnvironment,
        InstallExecutionPhase::InstallPeBootEntry,
        InstallExecutionPhase::SelectDataPartition,
        InstallExecutionPhase::PersistPcaCompatibilityPackage,
        InstallExecutionPhase::ExportDriversToPeData,
        InstallExecutionPhase::VerifySourceImage,
        InstallExecutionPhase::CopySourceImage,
        InstallExecutionPhase::StagePreinstalledSoftware,
        InstallExecutionPhase::StageUefiSeven,
        InstallExecutionPhase::StageUserDrivers,
        InstallExecutionPhase::WritePeInstallConfig,
        InstallExecutionPhase::ReadyToRebootIntoPe,
    ];
    for phase in supported_phases {
        assert!(
            covered.contains(&phase),
            "phase lacks fault injection: {phase:?}"
        );
    }
    assert_eq!(covered.len(), supported_phases.len());
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn development_build_never_calls_backend() {
    struct PanicBackend;
    impl InstallExecutionBackend for PanicBackend {
        fn execute_phase(
            &mut self,
            _: &StartInstallIntent,
            _: &InstallExecutionContext,
            _: InstallExecutionPhase,
            _: &mut dyn InstallExecutionReporter,
            _: &dyn InstallCancellation,
        ) -> Result<(), InstallBackendError> {
            panic!("backend must not run in a development build")
        }
    }

    let mut backend = PanicBackend;
    let mut reporter = |_: InstallExecutionEvent| {};
    let cancellation = || false;
    assert!(matches!(
        NativeInstallExecutor::execute(
            &intent(InstallMode::Direct),
            &direct_context(),
            &mut backend,
            &mut reporter,
            &cancellation,
        ),
        Err(InstallExecutionError::DevelopmentBuildDenied)
    ));
}
