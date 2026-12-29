use super::*;
use crate::core::native_install_controller::{InstallOptions, StartInstallIntent};
use crate::core::ui_state::AdvancedOptionsData;
use lr_core::boot_pca::BootPcaMode;

#[test]
fn authenticated_verification_receipt_is_limited_to_single_file_wim_family() {
    assert!(
        ProductionInstallBackend::supports_authenticated_verify_receipt(Path::new(
            r"D:\install.WIM"
        ))
    );
    assert!(
        ProductionInstallBackend::supports_authenticated_verify_receipt(Path::new(
            r"D:\install.esd"
        ))
    );
    assert!(
        !ProductionInstallBackend::supports_authenticated_verify_receipt(Path::new(
            r"D:\install.swm"
        ))
    );
    assert!(
        !ProductionInstallBackend::supports_authenticated_verify_receipt(Path::new(
            r"D:\backup.gho"
        ))
    );
}

#[test]
fn cached_valid_result_cannot_issue_a_handoff_receipt() {
    let cached_valid = super::super::image_verify::VerifyResult {
        status: super::super::image_verify::VerifyStatus::Valid,
        full_wimlib_verification_performed: false,
        ..super::super::image_verify::VerifyResult::default()
    };
    assert!(!ProductionInstallBackend::verification_result_can_issue_receipt(&cached_valid));

    let fresh_full = super::super::image_verify::VerifyResult {
        full_wimlib_verification_performed: true,
        ..cached_valid
    };
    assert!(ProductionInstallBackend::verification_result_can_issue_receipt(&fresh_full));
}

#[test]
fn receipt_requires_exact_manifest_identity_and_legal_format() {
    let identity = lr_core::install_source_lock::LockedSourceArtifactIdentity {
        path: PathBuf::from(r"D:\LetRecovery_Data\install.wim"),
        length_bytes: 123,
        sha256: [7; 32],
    };
    let receipt = VerifiedStagedImageReceipt {
        identity: identity.clone(),
    };
    let config = super::super::install_config::InstallConfig {
        image_path: "install.wim".into(),
        ..super::super::install_config::InstallConfig::default()
    };
    assert!(
        ProductionInstallBackend::receipt_matches_manifest_identities(
            Some(&receipt),
            Path::new(r"D:\LetRecovery_Data\install.wim"),
            &config,
            std::slice::from_ref(&identity),
        )
        .unwrap()
    );

    let mut changed = identity.clone();
    changed.sha256[0] ^= 1;
    assert!(
        ProductionInstallBackend::receipt_matches_manifest_identities(
            Some(&receipt),
            Path::new(r"D:\LetRecovery_Data\install.wim"),
            &config,
            &[changed],
        )
        .is_err()
    );
    assert!(
        ProductionInstallBackend::receipt_matches_manifest_identities(
            Some(&receipt),
            Path::new(r"D:\LetRecovery_Data\install.swm"),
            &config,
            std::slice::from_ref(&identity),
        )
        .is_err()
    );
}

#[cfg(windows)]
#[test]
fn publication_tamper_window_cannot_create_a_receipt() {
    let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-published-image-receipt-tamper",
    )
    .expect("create temp directory");
    let image = temp.path().join("install.wim");
    let expected = b"copy-stream bytes";
    std::fs::write(&image, b"bytes changed before publication lock")
        .expect("write tampered publication");
    let expected_sha256 = lr_core::hash::sha256_bytes(expected);
    let mut backend = ProductionInstallBackend::new(&intent(InstallMode::ViaPe));

    let error = backend
        .lock_published_verified_image(
            &image,
            expected.len() as u64,
            &expected_sha256,
            &expected_sha256,
        )
        .expect_err("changed bytes must not produce a verification receipt");
    assert_eq!(error.code, "published_verified_image_identity_mismatch");
    assert!(backend.staged_source_image_receipt.is_none());
    assert!(backend.pe_source_lock.is_none());
}

#[cfg(feature = "ci-automation")]
#[test]
fn ci_driver_fixture_selects_a_deterministic_real_storage_controller_id() {
    let device =
        |instance_id: &str, class: &str, hardware_id: &str| lr_core::driver::StoragePathDevice {
            instance_id: instance_id.to_owned(),
            description: instance_id.to_owned(),
            device_class: class.to_owned(),
            class_guid: String::new(),
            hardware_ids: vec![hardware_id.to_owned()],
            compatible_ids: Vec::new(),
            bound_inf: Some("storvsc.inf".to_owned()),
        };
    let selected = ci_drivers::select_ci_storage_fixture_device(vec![
        device("z-controller", "SCSIAdapter", "VMBUS\\{BBBB-BBBB}"),
        device("unrelated", "Net", "ROOT\\UNRELATED"),
        device("a-controller", "SCSIAdapter", "VMBUS\\{AAAA-AAAA}"),
        device("bad-id", "SCSIAdapter", "PCI\\VEN_1234,%Unsafe%"),
    ])
    .expect("one safe storage controller should be selected");
    assert_eq!(selected.0.instance_id, "a-controller");
    assert_eq!(selected.1, "VMBUS\\{AAAA-AAAA}");
}

#[test]
fn single_source_dual_boot_adds_staging_to_the_same_shrink_plan() {
    let gib = lr_core::custom_install::GIB;
    let source_offset = 1_048_576_u64;
    let source_length = 500 * gib;
    let windows_length = 100 * gib;
    let request = lr_core::custom_install::DualBootPlan {
        source_drive_letter: 'C',
        source_offset_bytes: source_offset,
        source_length_before_bytes: source_length,
        source_length_after_bytes: source_length - windows_length,
        target_offset_bytes: source_offset + source_length - windows_length,
        target_length_bytes: windows_length,
        data_offset_bytes: None,
        data_length_bytes: 0,
    };
    // Preserve the exact payload + 2 GiB minimum; it need not be an integral MiB because the
    // provider's actual create/readback is authoritative.
    let staging = 18 * gib + 12_345;
    let combined = placement::dual_boot_plan_with_staging(&request, staging).unwrap();
    assert_eq!(combined.data_length_bytes, staging);
    assert_eq!(
        combined.source_length_after_bytes,
        source_length - windows_length - staging
    );
    assert_eq!(
        combined.target_offset_bytes,
        source_offset + combined.source_length_after_bytes
    );
    assert_eq!(
        combined.data_offset_bytes,
        Some(combined.target_offset_bytes + windows_length)
    );
    lr_core::custom_install::validate_dual_boot_plan(&combined).unwrap();

    let staging_at_limit = source_length - windows_length - 2 * lr_core::custom_install::MIB;
    let error = placement::dual_boot_plan_with_staging(&request, staging_at_limit).unwrap_err();
    assert_eq!(error.code, "dual_boot_source_too_small");
    let failure = crate::core::native_install_executor::InstallExecutionError::Backend {
        phase: InstallExecutionPhase::SelectDataPartition,
        source: error,
    };
    assert!(failure.user_message().contains("512000"));
    assert_eq!(
        placement::dual_boot_plan_with_staging(&combined, staging).unwrap(),
        combined
    );
}

#[test]
fn dual_boot_only_exposes_capacity_details_to_the_user() {
    use crate::core::native_install_executor::InstallExecutionError;

    let error = crate::core::disk::dual_boot_shrink_request(
        107_375_230_976,
        100 * lr_core::custom_install::GIB,
        0,
        Some(512),
    )
    .unwrap_err();
    let message = error.to_string();
    let capacity = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::WritePeInstallConfig,
        source: placement::dual_boot_error("prepare_dual_boot_target", error),
    };
    assert_eq!(capacity.user_message(), message);

    let provider = InstallExecutionError::Backend {
        phase: InstallExecutionPhase::WritePeInstallConfig,
        source: placement::dual_boot_error(
            "prepare_dual_boot_target",
            anyhow::anyhow!("private-detail"),
        ),
    };
    assert!(!provider.user_message().contains("private-detail"));
    assert!(provider.to_string().contains("private-detail"));
}

#[test]
fn swm_volume_enumeration_requires_a_contiguous_primary_led_set() {
    let directory = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-swm-volume-set",
    )
    .unwrap();
    for name in ["install.swm", "install2.swm", "install3.swm"] {
        std::fs::write(directory.path().join(name), name.as_bytes()).unwrap();
    }

    let set = source::enumerate_staged_image_set(&directory.path().join("install.swm")).unwrap();
    assert_eq!(set.kind, source::StagedImageSetKind::Swm);
    assert_eq!(set.main_name, "install.swm");
    assert_eq!(set.volumes.len(), 3);
    assert!(set.volumes[0].ends_with("install.swm"));
    assert!(set.volumes[1].ends_with("install2.swm"));
    assert!(set.volumes[2].ends_with("install3.swm"));

    std::fs::remove_file(directory.path().join("install2.swm")).unwrap();
    assert!(source::enumerate_staged_image_set(&directory.path().join("install.swm")).is_err());
}

#[test]
fn ghost_volume_enumeration_uses_primary_gho_and_contiguous_ghs_spans() {
    let directory = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-ghost-volume-set",
    )
    .unwrap();
    for name in ["system.gho", "system001.ghs", "system002.ghs"] {
        std::fs::write(directory.path().join(name), name.as_bytes()).unwrap();
    }

    let set = source::enumerate_staged_image_set(&directory.path().join("system.gho")).unwrap();
    assert_eq!(set.kind, source::StagedImageSetKind::Ghost);
    assert_eq!(set.volumes.len(), 3);
    assert!(set.volumes[1].ends_with("system001.ghs"));
    assert!(source::enumerate_staged_image_set(&directory.path().join("system001.ghs")).is_err());

    std::fs::remove_file(directory.path().join("system001.ghs")).unwrap();
    assert!(source::enumerate_staged_image_set(&directory.path().join("system.gho")).is_err());
}

#[test]
fn every_direct_target_write_phase_requires_fresh_identity() {
    for phase in [
        InstallExecutionPhase::FormatTarget,
        InstallExecutionPhase::ApplyXpTextModeSource,
        InstallExecutionPhase::ApplyGhostImage,
        InstallExecutionPhase::ApplyWimImage,
        InstallExecutionPhase::ProcessDrivers,
        InstallExecutionPhase::RepairBoot,
        InstallExecutionPhase::ApplyAdvancedOptions,
        InstallExecutionPhase::FinishDirectInstall,
    ] {
        assert!(
            direct_phase_requires_target_revalidation(phase),
            "{phase:?}"
        );
    }
    assert!(!direct_phase_requires_target_revalidation(
        InstallExecutionPhase::VerifySourceImage
    ));
}

#[test]
fn raw_unc_dependencies_fail_closed_but_mapped_drives_keep_their_identity() {
    assert_eq!(
        target::dependency_drive_letter(
            Path::new(r"\\server\share\install.wim"),
            Path::new(r"\\server\share\install.wim")
        ),
        None
    );
    assert_eq!(
        target::dependency_drive_letter(
            Path::new(r"Z:\install.wim"),
            Path::new(r"\\?\UNC\server\share\install.wim")
        ),
        Some('Z')
    );
    assert!(target::dependency_kind_may_lack_local_extent(
        lr_core::windows_storage::DriveKind::RamDisk
    ));
    assert!(target::dependency_kind_may_lack_local_extent(
        lr_core::windows_storage::DriveKind::Optical
    ));
    assert!(!target::dependency_kind_may_lack_local_extent(
        lr_core::windows_storage::DriveKind::Remote
    ));
}

#[test]
fn fused_verification_is_limited_to_single_file_wim_formats() {
    assert!(ProductionInstallBackend::supports_fused_verify_copy(
        Path::new("install.wim")
    ));
    assert!(ProductionInstallBackend::supports_fused_verify_copy(
        Path::new("INSTALL.ESD")
    ));
    assert!(!ProductionInstallBackend::supports_fused_verify_copy(
        Path::new("install.swm")
    ));
    assert!(!ProductionInstallBackend::supports_fused_verify_copy(
        Path::new("system.gho")
    ));
}

#[cfg(windows)]
#[test]
fn fused_source_lock_denies_writers_until_released() {
    let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-fused-source-lock-test",
    )
    .expect("create temp directory");
    let image = temp.path().join("install.wim");
    std::fs::write(&image, b"test image bytes").expect("write test image");

    let locked = ProductionInstallBackend::open_locked_source(&image).expect("lock source image");
    let write_while_locked = OpenOptions::new().write(true).open(&image);
    assert!(
        write_while_locked.is_err(),
        "a writer must not open while verification and copying share the source"
    );

    drop(locked);
    OpenOptions::new()
        .write(true)
        .open(&image)
        .expect("writer should open after the source lock is released");
}

#[cfg(windows)]
#[test]
fn fused_copy_publishes_only_an_exact_fully_verified_wim() {
    let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-fused-copy-test",
    )
    .expect("create temp directory");
    let capture_source = temp.path().join("capture-source");
    std::fs::create_dir_all(&capture_source).expect("create capture source");
    std::fs::write(
        capture_source.join("payload.bin"),
        vec![0x5a_u8; 2 * 1024 * 1024],
    )
    .expect("write capture payload");
    let source_wim = temp.path().join("source.wim");
    let manager = lr_core::wimlib::WimlibManager::new().expect("load embedded wimlib");
    manager
        .capture_image(
            &capture_source.to_string_lossy(),
            &source_wim.to_string_lossy(),
            "test",
            "fused verification test",
            0,
            None,
        )
        .expect("capture test WIM");

    let data_dir = Path::new(
        &super::super::install_config::ConfigFileManager::get_data_dir(
            &temp.path().to_string_lossy(),
        ),
    )
    .to_path_buf();
    std::fs::create_dir_all(&data_dir).expect("create staged data directory");
    let destination = data_dir.join("source.wim");
    let mut install_intent = intent(InstallMode::ViaPe);
    install_intent.image_path = source_wim.to_string_lossy().into_owned();
    let mut backend = ProductionInstallBackend::new(&install_intent);
    backend.data_partition = Some(temp.path().to_string_lossy().into_owned());
    let mut reporter = |_event: InstallExecutionEvent| {};
    let cancellation = || false;

    backend
        .verify_source_image(&install_intent, &mut reporter, &cancellation)
        .expect("defer full verification into copy phase");
    backend
        .copy_source_image(&install_intent, &mut reporter, &cancellation)
        .expect("copy and verify valid WIM");
    assert!(backend.staged_source_image_receipt.is_some());
    assert_eq!(
        std::fs::read(&source_wim).expect("read source WIM"),
        std::fs::read(&destination).expect("read staged WIM")
    );

    backend.pe_source_lock = None;
    backend.staged_source_image_receipt = None;
    let mut same_file_intent = install_intent.clone();
    same_file_intent.image_path = destination.to_string_lossy().into_owned();
    let mut same_file_backend = ProductionInstallBackend::new(&same_file_intent);
    same_file_backend.data_partition = Some(temp.path().to_string_lossy().into_owned());
    same_file_backend
        .copy_source_image(&same_file_intent, &mut reporter, &cancellation)
        .expect("verify an already-staged source without issuing a receipt");
    assert!(same_file_backend.staged_source_image_receipt.is_none());
    same_file_backend.pe_source_lock = None;

    std::fs::remove_file(&destination).expect("remove first staged result");
    let original_len = std::fs::metadata(&source_wim)
        .expect("inspect source WIM")
        .len();
    OpenOptions::new()
        .write(true)
        .open(&source_wim)
        .expect("open source WIM for corruption")
        .set_len(original_len / 2)
        .expect("truncate source WIM");
    let error = backend
        .copy_source_image(&install_intent, &mut reporter, &cancellation)
        .expect_err("a truncated WIM must not be published");
    assert_eq!(error.code, "source_image_verification_failed");
    assert!(!destination.exists());
}

fn intent(mode: InstallMode) -> StartInstallIntent {
    StartInstallIntent {
        mode,
        running_in_pe: false,
        target_partition: "E:".into(),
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
        image_path: "D:\\install.wim".into(),
        image_backing_path: String::new(),
        volume_index: 1,
        is_system_partition: false,
        pe_index: None,
        is_gho: false,
        options: InstallOptions {
            format_partition: false,
            repair_boot: false,
            unattended_install: false,
            export_drivers: false,
            auto_reboot: false,
            automation_shutdown_on_terminal: false,
            boot_mode: BootModeSelection::Auto,
            boot_pca_mode: BootPcaMode::Auto,
            advanced_options: AdvancedOptionsData::default(),
            driver_action: DriverAction::None,
            custom_unattend_path: String::new(),
            is_xp: false,
            is_xp_i386: false,
            run_diskpart_scripts: false,
            custom_install_plan: lr_core::custom_install::CustomInstallPlan::default(),
        },
    }
}

#[test]
fn direct_wim_verification_is_not_deferred_to_a_copy_phase_that_does_not_exist() {
    assert!(
        !ProductionInstallBackend::source_verification_is_deferred_to_copy(&intent(
            InstallMode::Direct
        ))
    );
    assert!(
        ProductionInstallBackend::source_verification_is_deferred_to_copy(&intent(
            InstallMode::ViaPe
        ))
    );
}

#[test]
fn mounted_optical_source_keeps_its_backing_iso_as_a_format_dependency() {
    let mut value = intent(InstallMode::Direct);
    value.target_partition = "F:".into();
    value.image_path = r"E:\sources\install.wim".into();
    value.image_backing_path = r"F:\images\windows.iso".into();

    let dependencies = target::image_format_dependencies(&value);
    assert_eq!(dependencies.len(), 2);
    assert_eq!(dependencies[0].1, Path::new(r"E:\sources\install.wim"));
    assert_eq!(dependencies[1].0, "backing ISO image");
    assert_eq!(dependencies[1].1, Path::new(r"F:\images\windows.iso"));
    assert_eq!(
        lr_core::windows_storage::path_drive_letter(dependencies[1].1),
        value.target_partition.chars().next()
    );
}

#[test]
fn advanced_state_round_trips_to_established_business_type() {
    let mut value = intent(InstallMode::Direct);
    value.options.advanced_options.disable_uac = true;
    value.options.advanced_options.username = "LetRecovery".into();
    value.options.advanced_options.migrate_wifi = true;
    value.options.advanced_options.wifi_ssid = "Test Wi-Fi".into();
    value.options.advanced_options.wifi_profile_xml = "<WLANProfile />".into();
    let converted = ProductionInstallBackend::legacy_advanced(&value);
    assert!(converted.disable_uac);
    assert_eq!(converted.username, "LetRecovery");
    assert!(converted.migrate_wifi);
    assert_eq!(converted.wifi_ssid, "Test Wi-Fi");
    assert_eq!(converted.wifi_profile_xml, "<WLANProfile />");
}

#[test]
fn automatic_driver_restore_accepts_only_a_verified_empty_manifest() {
    let temporary = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-empty-driver-export",
    )
    .expect("temporary driver export");

    assert!(drivers::automatic_driver_export_has_payload(temporary.path()).is_err());
    lr_core::driver::write_storage_driver_requirements(temporary.path(), &[])
        .expect("empty manifest");
    assert!(!drivers::automatic_driver_export_has_payload(temporary.path()).unwrap());

    std::fs::remove_file(
        temporary
            .path()
            .join(lr_core::driver::STORAGE_DRIVER_REQUIREMENTS_FILE),
    )
    .expect("remove manifest to model a minimal WinPE export");
    std::fs::write(temporary.path().join("oem1.inf"), b"[Version]\r\n").expect("driver INF");
    assert!(drivers::automatic_driver_export_has_payload(temporary.path()).unwrap());
}

#[test]
fn via_pe_plan_is_fully_dispatched_and_never_contains_reboot_io() {
    use crate::core::native_install_executor::NativeInstallExecutor;

    let plan = NativeInstallExecutor::build_plan(
        &intent(InstallMode::ViaPe),
        &InstallExecutionContext::default(),
    )
    .expect("ViaPE plan");
    assert!(plan
        .iter()
        .copied()
        .all(ProductionInstallBackend::supports_via_pe_phase));
    assert_eq!(
        plan.last(),
        Some(&InstallExecutionPhase::ReadyToRebootIntoPe)
    );
    assert!(!plan.contains(&InstallExecutionPhase::FinishDirectInstall));
}

#[test]
fn missing_pe_is_returned_as_download_preparation_boundary() {
    let error = ProductionInstallBackend::require_cached_pe(
        CachedArtifactStatus::Missing,
        "LetRecovery_PE.wim",
    )
    .expect_err("missing PE must not be accepted");
    assert_eq!(error.code, "pe_download_required");
    assert!(error.detail.to_string().contains("LetRecovery_PE.wim"));
}

#[test]
fn every_direct_executor_phase_has_a_production_dispatch_branch() {
    use crate::core::native_install_executor::{
        BitLockerRequirement, NativeInstallExecutor, StableTargetIdentity,
    };

    let context = InstallExecutionContext {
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
    };
    let plan = NativeInstallExecutor::build_plan(&intent(InstallMode::Direct), &context)
        .expect("direct plan");
    assert!(plan
        .into_iter()
        .all(ProductionInstallBackend::supports_direct_phase));
    assert!(!ProductionInstallBackend::supports_direct_phase(
        InstallExecutionPhase::InstallPeBootEntry
    ));
}

#[test]
fn direct_format_stage_validates_the_custom_label_for_winapi() {
    let mut value = intent(InstallMode::Direct);
    value.options.format_partition = true;
    value.options.advanced_options.custom_volume_label = true;
    value.options.advanced_options.volume_label = "Windows 11".into();
    let plan = ProductionInstallBackend::format_plan_for_intent("E:", &value).unwrap();
    assert_eq!(plan.drive, "E:");
    assert_eq!(plan.volume_label, "Windows 11");
}

#[test]
fn software_download_progress_uses_length_only_for_smooth_display() {
    assert_eq!(
        software::software_download_progress(0, 1, 0, Some(1_000)),
        0
    );
    assert_eq!(
        software::software_download_progress(0, 1, 500, Some(1_000)),
        50
    );
    assert_eq!(
        software::software_download_progress(0, 1, 1_000, Some(1_000)),
        99
    );
    assert_eq!(software::software_download_progress(1, 2, 0, None), 50);
    assert_eq!(
        software::software_download_progress(1, 2, 1_000, Some(1)),
        99
    );
    assert_eq!(
        software::software_download_progress(0, 1, u64::MAX, Some(1)),
        99
    );
}

/// Accept one loopback package request or fail after a bounded wait. A request that never
/// arrives (for example because a system proxy captured it) must fail the test with a reason
/// instead of blocking the whole test binary.
fn accept_within(listener: &std::net::TcpListener, seconds: u64) -> std::net::TcpStream {
    listener
        .set_nonblocking(true)
        .expect("make the loopback listener non-blocking");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream
                    .set_nonblocking(false)
                    .expect("restore a blocking package stream");
                return stream;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    std::time::Instant::now() < deadline,
                    "no package request reached the loopback server within {seconds} s"
                );
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) => panic!("accept package request: {error}"),
        }
    }
}

#[test]
fn software_download_retries_and_isolates_one_package_failure() {
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;

    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind loopback test server");
    let address = listener.local_addr().expect("read loopback address");
    let server = std::thread::spawn(move || {
        for _ in 0..4 {
            let mut stream = accept_within(&listener, 30);
            let mut request = [0_u8; 2048];
            let count = stream.read(&mut request).expect("read package request");
            let request = String::from_utf8_lossy(&request[..count]);
            let response = if request.contains("GET /ok.exe ") {
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
            } else {
                "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            };
            stream
                .write_all(response.as_bytes())
                .expect("write package response");
        }
    });
    let packages = vec![
        lr_core::software_install::SelectedSoftwarePackage {
            id: "unavailable".into(),
            name: "Unavailable".into(),
            download_url: format!("http://{address}/missing.exe"),
            filename: "missing.exe".into(),
            silent_command: "\"{installer}\" /S".into(),
            requires_admin: true,
        },
        lr_core::software_install::SelectedSoftwarePackage {
            id: "available".into(),
            name: "Available".into(),
            download_url: format!("http://{address}/ok.exe"),
            filename: "ok.exe".into(),
            silent_command: "\"{installer}\" /S".into(),
            requires_admin: true,
        },
    ];
    let destination = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-software-download-isolation",
    )
    .expect("create software test directory");
    let mut events = Vec::new();
    let mut reporter = |event| events.push(event);
    let cancellation = || false;

    let batch = ProductionInstallBackend::download_software_packages(
        destination.path(),
        &packages,
        InstallExecutionPhase::StageDirectPreinstalledSoftware,
        &mut reporter,
        &cancellation,
    )
    .expect("one failed package must not abort the remaining package");
    server.join().expect("join package test server");

    assert_eq!(batch.total_bytes, 2);
    assert_eq!(batch.packages, vec![packages[1].clone()]);
    assert_eq!(batch.failures.len(), 1);
    assert!(batch.failures[0].contains("unavailable"));
    assert!(!destination.path().join("missing.exe").exists());
    assert_eq!(
        std::fs::read(destination.path().join("ok.exe")).expect("read successful package"),
        b"ok"
    );
    assert!(events.iter().any(|event| matches!(
        event,
        InstallExecutionEvent::Progress { detail, .. }
            if detail.contains("成功 1 个，失败 1 个")
    )));
}

#[test]
fn all_software_download_failures_leave_an_empty_nonfatal_plan() {
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;

    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind loopback test server");
    let address = listener.local_addr().expect("read loopback address");
    let server = std::thread::spawn(move || {
        for _ in 0..PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS {
            let mut stream = accept_within(&listener, 30);
            let mut request = [0_u8; 2048];
            let request_bytes = stream.read(&mut request).expect("read package request");
            assert!(request_bytes > 0, "package request must not be empty");
            stream
                .write_all(
                    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .expect("write package response");
        }
    });
    let package = lr_core::software_install::SelectedSoftwarePackage {
        id: "unavailable".into(),
        name: "Unavailable".into(),
        download_url: format!("http://{address}/missing.exe"),
        filename: "missing.exe".into(),
        silent_command: "\"{installer}\" /S".into(),
        requires_admin: true,
    };
    let mut install_intent = intent(InstallMode::ViaPe);
    install_intent.options.unattended_install = true;
    install_intent
        .options
        .advanced_options
        .preinstalled_software
        .push(package);
    let mut backend = ProductionInstallBackend::new(&install_intent);
    let mut events = Vec::new();
    let mut reporter = |event| events.push(event);
    let cancellation = || false;

    backend
        .prepare_preinstalled_software(&install_intent, &mut reporter, &cancellation)
        .expect("all package-host failures must remain nonfatal");
    server.join().expect("join package test server");

    assert_eq!(backend.prepared_software_bytes, 0);
    assert_eq!(backend.prepared_software_packages, Some(Vec::new()));
    assert!(backend
        .prepared_software_directory
        .as_ref()
        .is_some_and(|directory| directory.path().is_dir()));
    let staged = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-empty-software-stage",
    )
    .expect("create empty software staging root");
    let destination = staged.path().join("preinstalled_software");
    std::fs::create_dir_all(&destination).expect("create stale empty staging directory");
    assert_eq!(
        backend
            .copy_prepared_software_to(&destination, &[])
            .expect("an empty optional result must stage successfully"),
        0
    );
    assert!(
        !destination.exists(),
        "an empty optional result must not leave a PE artifact directory"
    );
    assert!(events.iter().any(|event| matches!(
        event,
        InstallExecutionEvent::Progress { detail, .. }
            if detail.contains("成功 0 个，失败 1 个")
    )));
}

#[test]
fn empty_optional_auxiliary_tree_is_omitted_from_handoff() {
    let root = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-empty-auxiliary-tree",
    )
    .expect("create empty auxiliary tree");
    let lock = lr_core::install_source_lock::LockedInstallTree::acquire(root.path())
        .expect("lock empty optional tree");

    assert!(
        payload::capture_nonempty_auxiliary_tree(lock)
            .expect("inspect empty optional tree")
            .is_none(),
        "empty optional trees must not become manifest artifacts or fatal errors"
    );
}

#[test]
fn zero_byte_file_remains_an_authenticated_auxiliary_tree_member() {
    let root = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-zero-byte-auxiliary-tree",
    )
    .expect("create auxiliary tree");
    std::fs::write(root.path().join("empty.dll"), []).expect("write empty ordinary file");
    let lock = lr_core::install_source_lock::LockedInstallTree::acquire(root.path())
        .expect("lock auxiliary tree");
    let (_, artifacts) = payload::capture_nonempty_auxiliary_tree(lock)
        .expect("capture auxiliary tree")
        .expect("a zero-byte file is still a real artifact");
    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0].length_bytes, 0);
}

#[test]
fn disabled_driver_task_never_includes_a_stale_driver_tree() {
    assert!(!drivers::should_include_preserved_driver_tree(
        false, 0, false
    ));
    assert!(!drivers::should_include_preserved_driver_tree(
        false, 2, true
    ));
    assert!(!drivers::should_include_preserved_driver_tree(
        true, 0, false
    ));
    assert!(drivers::should_include_preserved_driver_tree(
        true, 1, false
    ));
    assert!(drivers::should_include_preserved_driver_tree(true, 2, true));
}

#[test]
fn dism_export_rebases_one_budget_without_double_counting_headroom() {
    let gib = 1024_u64 * 1024 * 1024;
    let mut budget = StagingPayloadBudget {
        image_bytes: 5 * gib,
        exported_driver_bytes: 3 * gib,
        pca_bytes: 100,
        user_driver_bytes: 200,
        uefiseven_bytes: 300,
        preinstalled_software_bytes: 400,
    };
    let actual = 3 * gib + 263_055_629;
    let expected_remaining = 7 * gib + 900;
    let remaining_payload = budget.image_bytes
        + budget.user_driver_bytes
        + budget.uefiseven_bytes
        + budget.preinstalled_software_bytes;
    let (planned, remaining) =
        drivers::reconcile_exported_driver_budget(&mut budget, actual, remaining_payload).unwrap();
    assert_eq!(planned, 3 * gib);
    assert_eq!(remaining, expected_remaining);
    assert_eq!(budget.exported_driver_bytes, actual);

    let mut insufficient = budget;
    let before_failure = insufficient;
    let error =
        drivers::reconcile_exported_driver_budget(&mut insufficient, actual, remaining_payload - 1)
            .unwrap_err();
    assert_eq!(error.code, "staging_capacity_after_driver_export");
    assert_eq!(insufficient, before_failure);
}

#[test]
fn dism_export_reconciliation_covers_smaller_equal_zero_and_overflow_edges() {
    let base = StagingPayloadBudget {
        image_bytes: 10,
        exported_driver_bytes: 100,
        pca_bytes: 20,
        user_driver_bytes: 30,
        uefiseven_bytes: 40,
        preinstalled_software_bytes: 50,
    };
    let remaining = 10 + 30 + 40 + 50;
    let diagnostic_remaining = STAGING_OPERATIONAL_HEADROOM_BYTES + remaining;
    for actual in [50_u64, 100] {
        let mut budget = base;
        let (planned, observed_remaining) =
            drivers::reconcile_exported_driver_budget(&mut budget, actual, remaining).unwrap();
        assert_eq!(planned, 100);
        assert_eq!(observed_remaining, diagnostic_remaining);
        assert_eq!(budget.exported_driver_bytes, actual);
    }

    let mut zero = StagingPayloadBudget::default();
    assert_eq!(
        drivers::reconcile_exported_driver_budget(&mut zero, 0, STAGING_OPERATIONAL_HEADROOM_BYTES)
            .unwrap(),
        (0, STAGING_OPERATIONAL_HEADROOM_BYTES)
    );

    let mut materialized_overflow = StagingPayloadBudget {
        pca_bytes: u64::MAX,
        ..StagingPayloadBudget::default()
    };
    let unchanged = materialized_overflow;
    let error = drivers::reconcile_exported_driver_budget(&mut materialized_overflow, 1, u64::MAX)
        .unwrap_err();
    assert_eq!(error.code, "staging_materialized_size_overflow");
    assert_eq!(materialized_overflow, unchanged);

    let mut total_overflow = StagingPayloadBudget {
        image_bytes: u64::MAX,
        ..StagingPayloadBudget::default()
    };
    let unchanged = total_overflow;
    let error =
        drivers::reconcile_exported_driver_budget(&mut total_overflow, 0, u64::MAX).unwrap_err();
    assert_eq!(error.code, "staging_remaining_size_invalid");
    assert_eq!(total_overflow, unchanged);
}

#[cfg(feature = "ci-automation")]
#[test]
fn ci_driver_budget_receipt_is_create_new_run_bound_and_exact() {
    let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-ci-driver-budget-receipt",
    )
    .expect("create receipt directory");
    let path = temp.path().join("driver-budget-reconciliation.json");
    let budget = StagingPayloadBudget {
        image_bytes: 4,
        exported_driver_bytes: 67_108_864,
        pca_bytes: 5,
        user_driver_bytes: 6,
        uefiseven_bytes: 7,
        preinstalled_software_bytes: 8,
    };
    let remaining = 4 + 6 + 7 + 8 + STAGING_OPERATIONAL_HEADROOM_BYTES;
    ci_drivers::write_ci_driver_budget_receipt_to(
        &path,
        "00112233445566778899aabbccddeeff",
        0,
        67_108_864,
        9_000_000_000,
        remaining,
        budget,
    )
    .expect("write receipt");
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("read receipt"))
            .expect("parse receipt");
    assert_eq!(value["schema_version"], 2);
    assert_eq!(value["run_id"], "00112233445566778899aabbccddeeff");
    assert_eq!(value["planned_driver_bytes"], 0);
    assert_eq!(value["actual_driver_bytes"], 67_108_864_u64);
    assert_eq!(value["current_free_bytes"], 9_000_000_000_u64);
    assert_eq!(value["remaining_required_bytes"], remaining);
    assert_eq!(value["image_bytes"], 4);
    assert_eq!(value["materialized_pca_bytes"], 5);
    assert_eq!(value["user_driver_bytes"], 6);
    assert_eq!(value["uefiseven_bytes"], 7);
    assert_eq!(value["preinstalled_software_bytes"], 8);
    assert_eq!(
        value["operational_headroom_bytes"],
        STAGING_OPERATIONAL_HEADROOM_BYTES
    );
    assert!(ci_drivers::write_ci_driver_budget_receipt_to(
        &path,
        "00112233445566778899aabbccddeeff",
        0,
        1,
        2,
        1,
        budget,
    )
    .is_err());
}

#[cfg(feature = "ci-automation")]
#[test]
fn ci_stale_driver_product_receipt_proves_manifest_exclusion() {
    let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "lr-ci-stale-driver-product-receipt",
    )
    .expect("create receipt directory");
    let path = temp
        .path()
        .join("stale-disabled-driver-product-receipt.json");
    ci_drivers::write_ci_stale_driver_manifest_receipt_to(
        &path,
        "00112233445566778899aabbccddeeff",
        3,
        0,
        0,
    )
    .expect("write stale-driver product receipt");
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("read receipt"))
            .expect("parse receipt");
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["run_id"], "00112233445566778899aabbccddeeff");
    assert_eq!(value["drivers_directory_skipped"], true);
    assert_eq!(value["manifest_artifact_count"], 3);
    assert_eq!(value["preserved_driver_artifact_count"], 0);
    assert_eq!(value["run_fixture_artifact_count_any_role"], 0);
    assert!(ci_drivers::write_ci_stale_driver_manifest_receipt_to(
        &temp.path().join("unexpected.json"),
        "00112233445566778899aabbccddeeff",
        3,
        0,
        0,
    )
    .is_err());
    let rejected = temp.path().join("rejected");
    std::fs::create_dir(&rejected).expect("create rejected receipt directory");
    assert!(ci_drivers::write_ci_stale_driver_manifest_receipt_to(
        &rejected.join("stale-disabled-driver-product-receipt.json"),
        "00112233445566778899aabbccddeeff",
        3,
        1,
        0,
    )
    .is_err());
}

#[test]
fn direct_auto_boot_mode_uses_target_layout_when_known() {
    let detector_must_not_run = || -> Result<bool, &'static str> {
        panic!("known target layout must not query current firmware")
    };
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Auto,
            PartitionStyle::GPT,
            detector_must_not_run,
        ),
        Ok(true)
    );
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Auto,
            PartitionStyle::MBR,
            detector_must_not_run,
        ),
        Ok(false)
    );
}

#[test]
fn direct_auto_boot_mode_probes_firmware_when_target_layout_is_unknown() {
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Auto,
            PartitionStyle::Unknown,
            || Ok::<_, &'static str>(true),
        ),
        Ok(true)
    );
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Auto,
            PartitionStyle::Unknown,
            || Ok::<_, &'static str>(false),
        ),
        Ok(false)
    );
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Auto,
            PartitionStyle::Unknown,
            || Err("firmware probe failed"),
        ),
        Err("firmware probe failed")
    );
}

#[test]
fn explicit_direct_boot_mode_never_queries_firmware() {
    let detector_must_not_run = || -> Result<bool, &'static str> {
        panic!("explicit boot mode must not query current firmware")
    };
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::UEFI,
            PartitionStyle::Unknown,
            detector_must_not_run,
        ),
        Ok(true)
    );
    assert_eq!(
        boot::resolve_direct_install_uefi_mode_with(
            BootModeSelection::Legacy,
            PartitionStyle::Unknown,
            detector_must_not_run,
        ),
        Ok(false)
    );
}

#[test]
fn missing_boot_directory_never_reclassifies_a_validated_modern_source_as_nt5() {
    assert!(!boot::missing_modern_boot_assets_warning(true, false));
    assert!(!boot::missing_modern_boot_assets_warning(false, true));
    assert!(boot::missing_modern_boot_assets_warning(false, false));
}

#[test]
fn disabled_direct_advanced_options_do_not_start_an_offline_transaction() {
    use std::cell::Cell;

    let options = super::super::advanced_options::AdvancedOptions::default();
    assert_eq!(
        advanced::validate_direct_advanced_request(&options, false),
        Ok(false)
    );

    let called = Cell::new(false);
    advanced::run_requested_direct_operation(false, || -> Result<(), &'static str> {
        called.set(true);
        Err("must not run")
    })
    .expect("disabled options must not run their transaction");
    assert!(!called.get());
}

#[test]
fn selected_direct_advanced_operation_preserves_error_for_outer_warning_policy() {
    let mut options = super::super::advanced_options::AdvancedOptions {
        disable_uac: true,
        ..Default::default()
    };
    assert_eq!(
        advanced::validate_direct_advanced_request(&options, false),
        Ok(true)
    );
    assert_eq!(
        advanced::run_requested_direct_operation(true, || Err("offline write failed")),
        Err("offline write failed")
    );

    options.disable_uac = false;
    options.migrate_wifi = true;
    assert_eq!(
        advanced::validate_direct_advanced_request(&options, false),
        Ok(false)
    );

    options.wifi_profile_xml = "<WLANProfile />".to_string();
    assert_eq!(
        advanced::validate_direct_advanced_request(&options, false),
        Ok(true)
    );
}

#[test]
fn explicitly_selected_direct_file_inputs_cannot_be_empty() {
    let cases = [
        (
            "deploy",
            "deployment script execution was selected without a script path",
        ),
        (
            "first_login",
            "first-login script execution was selected without a script path",
        ),
        (
            "drivers",
            "custom driver import was selected without a source path",
        ),
        (
            "registry",
            "registry import was selected without a .reg path",
        ),
        (
            "files",
            "custom file import was selected without a source path",
        ),
    ];

    for (case, expected) in cases {
        let mut options = super::super::advanced_options::AdvancedOptions::default();
        match case {
            "deploy" => options.run_script_during_deploy = true,
            "first_login" => options.run_script_first_login = true,
            "drivers" => options.import_custom_drivers = true,
            "registry" => options.import_registry_file = true,
            "files" => options.import_custom_files = true,
            _ => unreachable!(),
        }
        assert_eq!(
            advanced::validate_direct_advanced_request(&options, false),
            Err(expected),
            "case {case} must fail before the Direct transaction"
        );
    }
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn development_backend_refuses_before_any_io() {
    let intent = intent(InstallMode::Direct);
    let mut backend = ProductionInstallBackend::new(&intent);
    let mut reporter = |_: InstallExecutionEvent| {};
    let cancelled = || false;
    let error = backend
        .execute_phase(
            &intent,
            &InstallExecutionContext::default(),
            InstallExecutionPhase::FormatTarget,
            &mut reporter,
            &cancelled,
        )
        .unwrap_err();
    assert_eq!(error.code, "development_build_denied");
}
