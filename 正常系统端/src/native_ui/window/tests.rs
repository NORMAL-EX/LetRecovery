use super::super::tool_dialogs_mutating::MutatingToolKind;
use super::{
    active_layout_surface, advanced_state_policy, classify_stable_target_probe,
    dialog_response_matches, easy_catalogue_needs_resolution, image_architecture_label,
    maintenance_pe_from_catalogue, pe_maintenance_status_message, pending_partition_target_disk,
    reconcile_dual_boot_size_gib, remote_image_capacity_requirement_changed,
    remote_metadata_requires_download_before_plan, select_downloaded_installable_position,
    should_apply_auto_discovered_image, should_replay_partition_refresh_error,
    whole_gib_for_capacity, ActiveLayoutSurface, AdvancedStateBoundary, AdvancedStatePolicy,
    HardwareCopyFeedback, Page, StableTargetProbeResult, WriteTaskGate, WriteTaskKind,
};

#[test]
fn layout_selects_exactly_one_visible_surface() {
    assert_eq!(
        active_layout_surface(false, false, false, Page::About),
        ActiveLayoutSurface::Standard(Page::About)
    );
    assert_eq!(
        active_layout_surface(false, false, true, Page::Install),
        ActiveLayoutSurface::Easy
    );
    assert_eq!(
        active_layout_surface(false, true, true, Page::Download),
        ActiveLayoutSurface::Advanced
    );
    assert_eq!(
        active_layout_surface(true, true, true, Page::Tools),
        ActiveLayoutSurface::Progress
    );
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn running_progress_preview_is_nonterminal_and_non_cancellable() {
    let preview = super::progress::running_progress_preview_state();
    assert_eq!(preview.overall.percent(), 46);
    assert_eq!(preview.step.percent(), 58);
    assert_eq!(preview.status, super::ProgressStatus::Running);
    assert!(!preview.cancellable);
}

#[test]
fn pe_maintenance_progress_describes_every_visible_stage() {
    use crate::core::pe::PeMaintenanceProgress;

    for stage in [
        PeMaintenanceProgress::LocatingPe,
        PeMaintenanceProgress::SnapshottingPe,
        PeMaintenanceProgress::CollectingBitLockerKeys,
        PeMaintenanceProgress::CreatingBootEntry,
        PeMaintenanceProgress::SchedulingRestart,
        PeMaintenanceProgress::RestartScheduled,
    ] {
        assert!(!pe_maintenance_status_message(stage).trim().is_empty());
    }
}

#[test]
fn maintenance_entry_never_falls_back_to_an_arbitrary_pe_catalogue_item() {
    let arbitrary = crate::download::config::OnlinePE {
        download_url: "https://example.invalid/other.wim".to_owned(),
        display_name: "Other PE".to_owned(),
        filename: "Other_PE.wim".to_owned(),
        md5: None,
        sha256: None,
    };
    assert!(maintenance_pe_from_catalogue(std::slice::from_ref(&arbitrary)).is_none());

    let official = crate::download::config::OnlinePE {
        filename: "letrecovery_pe.WIM".to_owned(),
        ..arbitrary
    };
    assert_eq!(
        maintenance_pe_from_catalogue(std::slice::from_ref(&official))
            .unwrap()
            .filename,
        official.filename
    );
}

#[test]
fn dual_boot_capacity_rounds_only_the_integer_ui_value_up() {
    let gib = lr_core::custom_install::GIB;
    assert_eq!(whole_gib_for_capacity(31 * gib), 31);
    assert_eq!(whole_gib_for_capacity(31 * gib + 1), 32);
}

#[test]
fn dual_boot_image_change_replaces_only_automatic_or_too_small_values() {
    let gib = lr_core::custom_install::GIB;
    assert_eq!(
        reconcile_dual_boot_size_gib(Some(80), Some(80), 31 * gib + 1),
        (80, Some(80))
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(Some(96), None, 31 * gib + 1),
        (96, None)
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(Some(20), None, 31 * gib + 1),
        (80, Some(80))
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(None, None, 31 * gib + 1),
        (80, Some(80))
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(Some(80), Some(80), 20 * gib),
        (80, Some(80))
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(Some(20), None, 20 * gib),
        (20, None)
    );
    assert_eq!(
        reconcile_dual_boot_size_gib(None, None, 100 * gib),
        (100, Some(100))
    );
}
use crate::download::config::{EasyModeConfig, EasyModeSystem};
use std::collections::HashMap;

fn test_installable_image(index: u32) -> crate::core::dism::ImageInfo {
    crate::core::dism::ImageInfo {
        index,
        name: format!("Windows image {index}"),
        size_bytes: 1,
        hard_link_bytes: 0,
        installation_type: "Client".to_owned(),
        major_version: Some(10),
        minor_version: Some(0),
        build: Some(22621),
        architecture: Some(9),
        image_type: lr_core::image_meta::WimImageType::StandardInstall,
        verified_installable: true,
    }
}

#[test]
fn range_fallback_selects_the_first_downloaded_installable_volume() {
    assert!(remote_metadata_requires_download_before_plan(true));
    assert!(!remote_metadata_requires_download_before_plan(false));
    let volumes = vec![test_installable_image(3), test_installable_image(7)];
    assert_eq!(
        select_downloaded_installable_position(&volumes, None),
        Some(0)
    );
    assert_eq!(
        select_downloaded_installable_position(&volumes, Some(&test_installable_image(7))),
        Some(1)
    );
    assert_eq!(select_downloaded_installable_position(&[], None), None);
}

#[test]
fn remote_custom_install_reconfirms_when_local_capacity_requirement_changes() {
    let gib = lr_core::custom_install::GIB;
    let mut expected = test_installable_image(3);
    expected.size_bytes = 20 * gib;
    expected.hard_link_bytes = 2 * gib;
    let mut same_requirement = expected.clone();
    same_requirement.size_bytes = 24 * gib;
    same_requirement.hard_link_bytes = 6 * gib;
    assert!(!remote_image_capacity_requirement_changed(
        &expected,
        &same_requirement
    ));

    let mut larger = expected.clone();
    larger.size_bytes = 31 * gib + 1;
    larger.hard_link_bytes = 0;
    assert!(remote_image_capacity_requirement_changed(
        &expected, &larger
    ));
}

#[test]
fn custom_install_confirmation_translations_exist_with_matching_placeholders() {
    let catalogues = [
        include_str!("../../../../assets/release/lang/en-US.json"),
        include_str!("../../../../assets/release/lang/de-DE.json"),
        include_str!("../../../../assets/release/lang/fr-FR.json"),
        include_str!("../../../../assets/release/lang/ja-JP.json"),
        include_str!("../../../../assets/release/lang/ko-KR.json"),
    ];
    let required = [
        "全盘重装前最后确认",
        "即将清空以下电脑内置硬盘：\r\n{}\r\n\r\n这些硬盘上现有的 Windows、分区和个人文件都会被删除，请先确认重要文件已经备份。\r\n\r\n新系统将安装到你选择的硬盘，程序会自动分配 Windows 分区和数据分区；其他内置硬盘会重新建立为数据盘。安装过程中请勿关机或拔出硬盘。",
        "我已备份，开始全盘重装",
        "创建双系统前最后确认",
        "将在 {}: 分区末尾划出 {} GB 空间，新建一个 Windows 分区，并把新系统加入开机启动菜单。若没有其它空间足够的数据分区，程序会在同一次缩卷中额外建立一个数据分区，用于存放本次安装文件；其最低大小按实际文件总量加 2 GB 计算。\r\n\r\n原来的 Windows 和其他分区不会被格式化，但缩小分区和修改启动项仍有风险，请先备份重要文件。如果空间不足或磁盘布局不符合要求，程序会在正常 Windows 中停止，不会重启后才报错。",
        "我已备份，开始创建双系统",
        "下载完成，已按本地镜像的实际展开容量刷新安装计划；请确认后再次点击安装。",
        "PE 环境准备完成",
        "显示自动化配置导出（高级）",
        "生成自动化",
        "自动化配置已生成",
        "无法生成自动化配置",
        "请检查当前页面设置后重试：{}",
    ];
    for catalogue in catalogues {
        let document: serde_json::Value =
            serde_json::from_str(catalogue).expect("language catalogue must be valid JSON");
        let translations = document["data"]
            .as_object()
            .expect("language catalogue must contain a data object");
        for key in required {
            let value = translations
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_else(|| panic!("missing custom-install translation: {key}"));
            assert_eq!(
                key.matches("{}").count(),
                value.matches("{}").count(),
                "placeholder count differs for {key:?}"
            );
        }
    }
}

#[test]
fn advanced_state_boundaries_capture_before_refresh_and_persist_only_at_commits() {
    assert_eq!(
        advanced_state_policy(true, AdvancedStateBoundary::ContextRefresh),
        AdvancedStatePolicy {
            capture_install_controls: false,
            capture_advanced_controls: true,
            persist_preferences: false,
        }
    );
    assert_eq!(
        advanced_state_policy(true, AdvancedStateBoundary::StorageDefaultsRefresh),
        AdvancedStatePolicy {
            capture_install_controls: false,
            capture_advanced_controls: true,
            persist_preferences: false,
        }
    );
    assert_eq!(
        advanced_state_policy(true, AdvancedStateBoundary::PageExit),
        AdvancedStatePolicy {
            capture_install_controls: false,
            capture_advanced_controls: true,
            persist_preferences: true,
        }
    );
    assert_eq!(
        advanced_state_policy(false, AdvancedStateBoundary::InstallSnapshot),
        AdvancedStatePolicy {
            capture_install_controls: true,
            capture_advanced_controls: false,
            persist_preferences: true,
        }
    );
    assert_eq!(
        advanced_state_policy(true, AdvancedStateBoundary::WindowClose),
        AdvancedStatePolicy {
            capture_install_controls: true,
            capture_advanced_controls: true,
            persist_preferences: true,
        }
    );
}

#[test]
fn hardware_copy_feedback_expires_back_to_the_normal_caption() {
    let mut feedback = HardwareCopyFeedback::default();
    assert_eq!(feedback.caption_key(), "复制信息");
    feedback.start();
    assert_eq!(feedback.caption_key(), "已复制");
    feedback.expire();
    assert_eq!(feedback.caption_key(), "复制信息");
}

#[test]
fn diagnostic_architecture_labels_match_wim_codes() {
    assert_eq!(image_architecture_label(Some(0)), "x86");
    assert_eq!(image_architecture_label(Some(9)), "x64");
    assert_eq!(image_architecture_label(Some(12)), "ARM64");
    assert_eq!(image_architecture_label(None), "unavailable");
}

#[test]
fn auto_discovery_never_overwrites_user_input_or_a_newer_request() {
    assert!(should_apply_auto_discovered_image(true, 0, 0, ""));
    assert!(should_apply_auto_discovered_image(true, 4, 4, "   "));
    assert!(!should_apply_auto_discovered_image(
        true,
        0,
        0,
        r"D:\manual.wim"
    ));
    assert!(!should_apply_auto_discovered_image(true, 5, 4, ""));
    assert!(!should_apply_auto_discovered_image(false, 0, 0, ""));
}

#[test]
fn url_only_easy_catalogue_requests_remote_volume_resolution() {
    let config = EasyModeConfig {
        system: vec![HashMap::from([(
            "Windows".to_owned(),
            EasyModeSystem {
                os_logo: String::new(),
                os_download: "https://example.com/install.wim".to_owned(),
                volume: Vec::new(),
            },
        )])],
    };
    assert!(easy_catalogue_needs_resolution(&config));
}

#[test]
fn reopened_dialogs_reject_old_generations_and_old_targets() {
    assert!(dialog_response_matches(7, Some("D:"), 7, Some("d:")));
    assert!(!dialog_response_matches(8, Some("D:"), 7, Some("D:")));
    assert!(!dialog_response_matches(7, Some("E:"), 7, Some("D:")));
    assert!(dialog_response_matches(7, None, 7, None));
}

#[test]
fn write_task_gate_allows_only_the_matching_task_to_finish() {
    let mut gate = WriteTaskGate::default();
    let first = gate
        .try_begin(WriteTaskKind::Confirmed(MutatingToolKind::BatchFormat))
        .expect("first task must start");
    assert!(gate.try_begin(WriteTaskKind::BitLockerManage).is_none());
    let stale = super::WriteTaskToken {
        generation: first.generation.wrapping_add(1),
        kind: first.kind,
    };
    assert!(!gate.finish(stale));
    assert_eq!(gate.active(), Some(first));
    assert!(gate.finish(first));
    assert!(gate.try_begin(WriteTaskKind::BitLockerManage).is_some());
}

#[test]
fn quick_partition_message_target_rejects_cross_disk_operation_sets() {
    use crate::core::disk::PartitionStyle;
    use crate::core::native_quick_partition::DiskFingerprint;
    use crate::core::native_quick_partition_dialog::{
        PartitionManagementAction, PartitionManagementRequest, PendingPartitionOperation,
    };

    let operation = |disk_number| {
        PendingPartitionOperation::Manage(PartitionManagementRequest {
            disk: DiskFingerprint {
                disk_number,
                model: format!("disk-{disk_number}"),
                size_bytes: 64 * 1024 * 1024,
                partition_style: PartitionStyle::GPT,
                partitions: Vec::new(),
                layout_snapshot: None,
            },
            action: PartitionManagementAction::CreateNtfs {
                offset_bytes: 1024 * 1024,
                size_bytes: 32 * 1024 * 1024,
                drive_letter: 'T',
                initialize_style: None,
            },
        })
    };
    assert_eq!(pending_partition_target_disk(&[operation(3)]), Some(3));
    assert_eq!(
        pending_partition_target_disk(&[operation(3), operation(4)]),
        None
    );
}

#[test]
fn partition_refresh_error_replays_only_on_visible_install_chrome() {
    assert!(should_replay_partition_refresh_error(
        Page::Install,
        false,
        false,
        Some("disk query failed")
    ));
    assert!(!should_replay_partition_refresh_error(
        Page::Tools,
        false,
        false,
        Some("disk query failed")
    ));
    assert!(!should_replay_partition_refresh_error(
        Page::Install,
        true,
        false,
        Some("disk query failed")
    ));
}

#[test]
fn install_target_probe_distinguishes_changed_identity_from_query_failure() {
    let actual = lr_core::windows_storage::StableVolumeIdentity {
        extent: lr_core::windows_storage::VolumeIdentity {
            disk_number: 2,
            offset_bytes: 1_048_576,
            extent_length_bytes: 500_000_000_000,
        },
        disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [1; 16] },
        partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
            partition_id: [2; 16],
        },
        device_id_hash: Some([3; 32]),
    };
    let expected = super::StableTargetIdentity {
        disk_number: 2,
        partition_number: 9,
        disk_size_bytes: 2_000_000_000_000,
        partition_offset_bytes: 1_048_576,
        partition_size_bytes: 500_000_000_000,
        stable_volume: actual,
    };
    assert_eq!(
        classify_stable_target_probe(expected, Ok(actual)),
        StableTargetProbeResult::Match
    );

    for changed in [
        lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                disk_number: 3,
                ..actual.extent
            },
            ..actual
        },
        lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                offset_bytes: actual.extent.offset_bytes + 4096,
                ..actual.extent
            },
            ..actual
        },
        lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                extent_length_bytes: actual.extent.extent_length_bytes - 4096,
                ..actual.extent
            },
            ..actual
        },
        lr_core::windows_storage::StableVolumeIdentity {
            disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [8; 16] },
            ..actual
        },
        lr_core::windows_storage::StableVolumeIdentity {
            partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                partition_id: [9; 16],
            },
            ..actual
        },
        lr_core::windows_storage::StableVolumeIdentity {
            device_id_hash: Some([7; 32]),
            ..actual
        },
    ] {
        assert_eq!(
            classify_stable_target_probe(expected, Ok(changed)),
            StableTargetProbeResult::Changed(changed)
        );
    }
    assert_eq!(
        classify_stable_target_probe(expected, Err("open volume: access denied (5)".into())),
        StableTargetProbeResult::Unavailable("open volume: access denied (5)".into())
    );
}
