// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! UI-only demo build (`--features ui-demo`).
//!
//! Lets reviewers click through the real windows without administrator rights and without
//! touching the machine: installs run the real phase plan against a backend that only sleeps
//! and reports progress, the easy mode gets a built-in catalogue, and nothing is downloaded,
//! written, booted or restarted. The feature implies `non-elevated-tests`, so every guard that
//! keeps test builds away from destructive paths stays in force.

use std::time::Duration;

use super::native_install_controller::{InstallMode, InstallOptions, StartInstallIntent};
use super::native_install_executor::{
    InstallBackendError, InstallCancellation, InstallExecutionBackend, InstallExecutionContext,
    InstallExecutionEvent, InstallExecutionPhase, InstallExecutionReporter,
};
use crate::core::native_easy_mode_controller::EasyInstallTarget;
use crate::core::ui_state::{AdvancedOptionsData, BootModeSelection, DriverAction};
use crate::download::config::{EasyModeConfig, EasyModeSystem, EasyModeVolume};

const TICK: Duration = Duration::from_millis(100);

/// A plausible install request for the demo: the current system partition through PE, with
/// boot repair and driver export, like the default install page.
pub fn install_intent(preserve_personal_files: bool) -> StartInstallIntent {
    let identity = target()
        .stable_identity
        .expect("demo target has an identity");
    StartInstallIntent {
        mode: InstallMode::ViaPe,
        running_in_pe: false,
        target_partition: "C:".to_owned(),
        target_disk_number: 0,
        target_partition_number: 3,
        target_disk_size_bytes: 512_110_190_592,
        target_partition_offset_bytes: 1_048_576,
        target_partition_size_bytes: 268_435_456_000,
        target_stable_identity: identity,
        image_path: "D:\\LetRecovery\\Windows11.esd".to_owned(),
        image_backing_path: String::new(),
        volume_index: 6,
        is_system_partition: true,
        pe_index: Some(0),
        is_gho: false,
        options: InstallOptions {
            format_partition: !preserve_personal_files,
            repair_boot: true,
            unattended_install: true,
            export_drivers: true,
            auto_reboot: false,
            automation_shutdown_on_terminal: false,
            boot_mode: BootModeSelection::Auto,
            boot_pca_mode: lr_core::boot_pca::BootPcaMode::Auto,
            advanced_options: AdvancedOptionsData {
                preserve_personal_files,
                ..Default::default()
            },
            driver_action: DriverAction::AutoImport,
            custom_unattend_path: String::new(),
            is_xp: false,
            is_xp_i386: false,
            run_diskpart_scripts: false,
            custom_install_plan: lr_core::custom_install::CustomInstallPlan::default(),
        },
    }
}

/// Static IPv4 settings the demo shows when the machine itself has none.
pub fn static_network() -> lr_core::static_network::StaticNetworkConfig {
    use lr_core::static_network::{Ipv4Cidr, MacAddress, StaticIpv4Interface};
    lr_core::static_network::StaticNetworkConfig {
        interfaces: vec![StaticIpv4Interface {
            mac: MacAddress([0x00, 0x15, 0x5d, 0x02, 0x16, 0x00]),
            addresses: vec![Ipv4Cidr {
                address: std::net::Ipv4Addr::new(192, 168, 110, 10),
                prefix_length: 24,
            }],
            gateways: vec![std::net::Ipv4Addr::new(192, 168, 110, 1)],
            dns_servers: vec![std::net::Ipv4Addr::new(202, 102, 24, 68)],
        }],
    }
}

/// The advanced options a Windows 11 image offers; the demo has no image to read.
pub fn target_capabilities() -> crate::core::ui_state::AdvancedOptionCapabilities {
    crate::core::ui_state::AdvancedOptionCapabilities::for_target(
        Some(10),
        Some(0),
        Some(26_100),
        false,
    )
}

/// Sample partitions for the install and backup pages: the system and a data partition on one
/// SSD.
pub fn partitions() -> Vec<crate::core::disk::Partition> {
    use crate::core::bitlocker::VolumeStatus;
    use crate::core::disk::{Partition, PartitionStyle};
    use lr_core::windows_storage::{
        PartitionKind, StableDiskIdentity, StablePartitionIdentity, StableVolumeIdentity,
        VolumeIdentity,
    };
    const MIB: u64 = 1_048_576;
    const DISK: u64 = 512_110_190_592;
    let partition = |letter: &str,
                     label: &str,
                     number: u32,
                     offset: u64,
                     size: u64,
                     free_mb: u64,
                     system: bool| Partition {
        letter: letter.to_owned(),
        total_size_mb: size / MIB,
        free_size_mb: free_mb,
        free_size_bytes: free_mb * MIB,
        label: label.to_owned(),
        is_system_partition: system,
        has_windows: system,
        partition_style: PartitionStyle::GPT,
        disk_number: Some(0),
        partition_number: Some(number),
        disk_size_bytes: Some(DISK),
        partition_offset_bytes: Some(offset),
        partition_size_bytes: Some(size),
        partition_kind: Some(PartitionKind::BasicData),
        install_target_eligible: true,
        storage_media: lr_core::data_staging::StorageMedia::SolidState,
        stable_identity: Some(StableVolumeIdentity {
            extent: VolumeIdentity {
                disk_number: 0,
                offset_bytes: offset,
                extent_length_bytes: size,
            },
            disk: StableDiskIdentity::Gpt { disk_id: [7; 16] },
            partition: StablePartitionIdentity::Gpt {
                partition_id: [8 + number as u8; 16],
            },
            device_id_hash: Some([9; 32]),
        }),
        bitlocker_status: VolumeStatus::NotEncrypted,
    };
    let system_size = 268_435_456_000;
    let data_offset = MIB + system_size;
    vec![
        partition("C:", "Windows", 3, MIB, system_size, 118_000, true),
        partition(
            "D:",
            "Data",
            4,
            data_offset,
            DISK - data_offset - MIB,
            176_000,
            false,
        ),
    ]
}

/// Built-in download catalogue: a few system images and software in two categories.
pub fn online_catalogue() -> crate::download::config::ConfigManager {
    let systems = serde_json::json!([
        {"display_name": "Windows 11 专业版 25H2", "download_url": "https://example.invalid/Win11_25H2.esd", "is_win11": true, "filename": "Win11_25H2.esd"},
        {"display_name": "Windows 11 LTSC 2024", "download_url": "https://example.invalid/Win11_LTSC_2024.esd", "is_win11": true, "filename": "Win11_LTSC_2024.esd"},
        {"display_name": "Windows 10 专业版 22H2", "download_url": "https://example.invalid/Win10_22H2.esd", "is_win11": false, "filename": "Win10_22H2.esd"}
    ]);
    let software = serde_json::json!([
        {"id": "tools", "name": "常用工具", "items": [
            {"id": "7zip", "name": "7-Zip", "description": "压缩和解压", "file_size": "1.6 MB", "download_url": "https://example.invalid/7z.exe"},
            {"id": "everything", "name": "Everything", "description": "按文件名秒搜", "file_size": "1.8 MB", "download_url": "https://example.invalid/Everything.exe"}
        ]},
        {"id": "media", "name": "影音", "items": [
            {"id": "vlc", "name": "VLC media player", "description": "播放常见音视频格式", "file_size": "42 MB", "download_url": "https://example.invalid/vlc.exe"}
        ]}
    ]);
    crate::download::config::ConfigManager {
        systems: serde_json::from_value(systems).unwrap_or_default(),
        software_categories: serde_json::from_value(software).unwrap_or_default(),
        ..Default::default()
    }
}

/// The current system partition as easy mode would see it.
pub fn target() -> EasyInstallTarget {
    EasyInstallTarget {
        partition: "C:".to_owned(),
        disk_number: Some(0),
        partition_number: Some(3),
        total_size_mb: 256_000,
        disk_size_bytes: Some(512_110_190_592),
        partition_offset_bytes: Some(1_048_576),
        partition_size_bytes: Some(268_435_456_000),
        stable_identity: Some(lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                disk_number: 0,
                offset_bytes: 1_048_576,
                extent_length_bytes: 268_435_456_000,
            },
            disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [7; 16] },
            partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                partition_id: [8; 16],
            },
            device_id_hash: Some([9; 32]),
        }),
    }
}

/// Built-in easy-mode catalogue, so the easy page can be tried without the online service.
pub fn easy_catalogue() -> EasyModeConfig {
    let system = |logo: &str, file: &str, major: u16, build: u32| EasyModeSystem {
        os_logo: logo.to_owned(),
        // Never downloaded: the demo starts the simulated install after the confirmation.
        os_download: format!("https://example.invalid/{file}"),
        volume: vec![
            EasyModeVolume {
                number: 6,
                name: "专业版".to_owned(),
                major_version: Some(major),
                minor_version: Some(0),
                build: Some(build),
                ..Default::default()
            },
            EasyModeVolume {
                number: 1,
                name: "家庭版".to_owned(),
                major_version: Some(major),
                minor_version: Some(0),
                build: Some(build),
                ..Default::default()
            },
        ],
    };
    EasyModeConfig {
        system: vec![
            std::collections::HashMap::from([(
                "Windows 11 24H2".to_owned(),
                system("LOGO_WINDOWS11", "windows11.esd", 10, 26100),
            )]),
            std::collections::HashMap::from([(
                "Windows 10 22H2".to_owned(),
                system("LOGO_WINDOWS10", "windows10.esd", 10, 19045),
            )]),
        ],
    }
}

/// Runs each phase as a short timed progress loop. It never reads or writes anything.
pub struct DemoInstallBackend;

impl DemoInstallBackend {
    /// Demo duration of a phase in 100 ms ticks; copying the image takes the longest, as in a
    /// real install.
    pub const fn ticks(phase: InstallExecutionPhase) -> u32 {
        match phase {
            InstallExecutionPhase::CopySourceImage
            | InstallExecutionPhase::ApplyWimImage
            | InstallExecutionPhase::ApplyGhostImage
            | InstallExecutionPhase::ApplyXpTextModeSource => 60,
            InstallExecutionPhase::VerifySourceImage => 25,
            InstallExecutionPhase::ExportDriversToPeData
            | InstallExecutionPhase::ExportHostDrivers => 20,
            _ => 8,
        }
    }
}

impl InstallExecutionBackend for DemoInstallBackend {
    fn execute_phase(
        &mut self,
        _intent: &StartInstallIntent,
        _context: &InstallExecutionContext,
        phase: InstallExecutionPhase,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let ticks = Self::ticks(phase).max(1);
        for tick in 0..=ticks {
            if cancellation.is_cancelled() && !phase.is_via_pe_commit_phase() {
                return Err(InstallBackendError::new("cancelled", "UI demo cancelled"));
            }
            reporter.report(InstallExecutionEvent::Progress {
                phase,
                percentage: (tick * 100 / ticks) as u8,
                detail: String::new(),
            });
            std::thread::sleep(TICK);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::native_install_executor::{
        install_stages, InstallStage, NativeInstallExecutor,
    };

    #[test]
    fn demo_install_plans_through_pe_and_shows_every_stage() {
        for preserve in [false, true] {
            let intent = install_intent(preserve);
            let plan =
                NativeInstallExecutor::build_plan(&intent, &InstallExecutionContext::default())
                    .expect("the demo intent is a valid plan");
            assert_eq!(
                install_stages(&plan),
                [
                    InstallStage::Prepare,
                    InstallStage::CopyFiles,
                    InstallStage::PrepareRestart,
                    InstallStage::InstallAfterRestart,
                ]
            );
            assert_eq!(intent.options.format_partition, !preserve);
            assert!(!intent.options.auto_reboot);
        }
    }

    #[test]
    fn demo_catalogue_offers_installable_systems() {
        let catalogue = easy_catalogue();
        assert_eq!(catalogue.system.len(), 2);
        assert!(catalogue
            .system
            .iter()
            .flat_map(|entry| entry.values())
            .all(|system| !system.volume.is_empty() && system.os_download.ends_with(".esd")));
    }
}
