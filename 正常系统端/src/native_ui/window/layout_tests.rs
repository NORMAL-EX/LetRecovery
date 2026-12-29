use super::{
    automation_information_layout, bitlocker_gate_completion, catalogue_status_message,
    centered_command_button_x, centered_window_origin, command_bar_layout, command_bar_visibility,
    command_button_role, command_button_width, command_status_right_edge,
    confirmed_tool_backend_request, custom_install_mode_visibility,
    device_change_requests_partition_refresh, download_failure_message,
    effective_easy_mode_enabled, footer_state_refresh_for_page, footer_status_layout,
    footer_status_vertical, image_request_start_publishes_chrome, initial_mutating_tool_state,
    install_mode_supplement_layout, install_partition_heading_y, install_primary_enabled,
    list_view_item_became_selected, list_view_selection_state_changed,
    list_view_state_image_changed, main_window_ex_style_owns_input, may_publish_install_chrome,
    minimum_window_size, navigation_visibility, network_speed_text, pca_pending_status,
    pca_target_error_blocks, pca_target_probe_required, pca_target_result_is_current,
    pca_target_uses_uefi, preferred_window_size, primary_state_refresh_for_page,
    remote_image_chrome_for_page, reusable_pca_target_result, shared_install_mode_label_width,
    tool_backend_result_succeeded, unattended_checked_for_source_preference,
    BitLockerGateCompletion, FooterStateRefresh, InstallControlSnapshot,
    InstallModeSupplementMetrics, Page, PcaPendingStatus, PcaTargetCacheEntry, PcaTargetContext,
    PcaTargetKey, PcaTargetMessage, PrimaryStateRefresh, RemoteImageChrome, DBT_CONFIGCHANGED,
    DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE, DBT_DEVNODES_CHANGED, LVIF_STATE, LVIF_TEXT,
    LVIS_SELECTED, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};
use crate::core::disk::PartitionStyle;
use crate::core::native_download_controller::CatalogueState;
use crate::core::native_download_executor::{DownloadFailureStage, DownloadWorkerError};
use crate::core::native_tool_backend::NativeToolBackendRequest;
use crate::core::ui_state::{BootModeSelection, DriverAction, InstallPrefs};
use crate::native_ui::tool_dialogs_mutating::{MutatingToolIntent, MutatingToolKind};

#[test]
fn catalogue_status_text_always_tracks_the_terminal_controller_state() {
    assert!(catalogue_status_message(&CatalogueState::NotLoaded).is_empty());
    assert_eq!(
        catalogue_status_message(&CatalogueState::Loading),
        crate::tr!("正在刷新在线资源目录...")
    );
    assert_eq!(
        catalogue_status_message(&CatalogueState::Ready),
        crate::tr!("在线资源目录已刷新。")
    );
    assert_eq!(
        catalogue_status_message(&CatalogueState::Failed("network failed".into())),
        "network failed"
    );
}

#[test]
fn footer_status_band_is_identical_for_full_and_chrome_relayouts() {
    assert_eq!(footer_status_vertical(600, 56, 96), (602, 52));
    assert_eq!(footer_status_vertical(900, 84, 144), (903, 78));
}

#[test]
fn footer_status_centres_one_or_multiple_measured_lines_on_the_buttons() {
    assert_eq!(
        footer_status_layout(112, 28, 17, 44),
        super::FooterStatusLayout { y: 117, height: 17 }
    );
    assert_eq!(
        footer_status_layout(112, 28, 34, 44),
        super::FooterStatusLayout { y: 109, height: 34 }
    );
    assert_eq!(
        footer_status_layout(112, 28, 80, 44),
        super::FooterStatusLayout { y: 104, height: 44 }
    );
}

#[test]
fn footer_status_keeps_a_24px_left_inset_and_8px_right_gap() {
    assert_eq!(
        super::footer_status_horizontal_layout(600, 96),
        super::FooterStatusHorizontalLayout { x: 24, width: 568 }
    );
    assert_eq!(
        super::footer_status_horizontal_layout(900, 144),
        super::FooterStatusHorizontalLayout { x: 36, width: 852 }
    );
}

#[test]
fn automation_information_keeps_the_path_and_note_above_the_command_bar() {
    let layout = automation_information_layout(640, 110, 96);
    assert_eq!(layout.location_label.y, 0);
    assert_eq!(layout.path.y, 22);
    assert_eq!(layout.path.height, 20);
    assert_eq!(layout.note.y, 54);
    assert_eq!(layout.note.height, 56);
}

#[test]
fn window_scales_to_monitor_dpi_when_space_allows() {
    assert_eq!(preferred_window_size(144, 1920, 1080), (1290, 900));
    assert_eq!(preferred_window_size(192, 2560, 1440), (1720, 1200));
}

#[test]
fn low_resolution_window_stays_inside_the_compact_bounds() {
    assert_eq!(preferred_window_size(96, 800, 600), (784, 560));
    assert_eq!(preferred_window_size(144, 1280, 720), (1256, 660));
}

#[test]
fn minimum_window_tracks_dpi_but_never_exceeds_the_work_area() {
    assert_eq!(minimum_window_size(96, 1920, 1080), (800, 600));
    assert_eq!(minimum_window_size(144, 1280, 720), (1200, 720));
    assert_eq!(minimum_window_size(192, 1280, 720), (1280, 720));
}

#[test]
fn main_window_rejects_every_click_through_extended_style() {
    assert!(main_window_ex_style_owns_input(0));
    assert!(main_window_ex_style_owns_input(0x0001_0000));
    assert!(!main_window_ex_style_owns_input(WS_EX_LAYERED.0 as isize));
    assert!(!main_window_ex_style_owns_input(
        WS_EX_TRANSPARENT.0 as isize
    ));
    assert!(!main_window_ex_style_owns_input(
        (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as isize
    ));
}

#[test]
fn partition_refresh_only_accepts_inventory_changing_device_events() {
    for event in [
        DBT_DEVNODES_CHANGED,
        DBT_CONFIGCHANGED,
        DBT_DEVICEARRIVAL,
        DBT_DEVICEREMOVECOMPLETE,
    ] {
        assert!(device_change_requests_partition_refresh(event));
    }
    // Query/remove-pending notifications require their normal DefWindowProc contract and
    // must not start an expensive inventory scan.
    assert!(!device_change_requests_partition_refresh(0x8001));
    assert!(!device_change_requests_partition_refresh(0x8003));
}

#[test]
fn install_selection_work_is_limited_to_real_selected_bit_transitions() {
    assert!(list_view_selection_state_changed(
        LVIF_STATE.0,
        0,
        LVIS_SELECTED.0
    ));
    assert!(list_view_selection_state_changed(
        LVIF_STATE.0,
        LVIS_SELECTED.0,
        0
    ));
    assert!(!list_view_selection_state_changed(LVIF_STATE.0, 1, 1));
    assert!(!list_view_selection_state_changed(
        LVIF_TEXT.0,
        0,
        LVIS_SELECTED.0
    ));
}

#[test]
fn unattended_default_uses_configured_preference_and_selected_source_only() {
    assert!(unattended_checked_for_source_preference(true, false));
    assert!(!unattended_checked_for_source_preference(false, false));
    assert!(!unattended_checked_for_source_preference(true, true));
    assert!(!unattended_checked_for_source_preference(false, true));
}

#[test]
fn command_bar_packs_only_visible_buttons_from_the_right() {
    let hardware = command_bar_layout(1_000, 8, 120, [false, true, false, true]);
    assert_eq!(hardware.x, [None, Some(752), None, Some(880)]);
    assert_eq!(hardware.left_edge, 752);

    let install = command_bar_layout(1_000, 8, 120, [false, true, true, true]);
    assert_eq!(install.x, [None, Some(624), Some(752), Some(880)]);
    assert_eq!(install.left_edge, 624);

    let backup = command_bar_layout(1_000, 8, 120, [false, false, false, true]);
    assert_eq!(backup.x, [None, None, None, Some(880)]);
    assert_eq!(backup.left_edge, 880);

    let automated = command_bar_layout(1_000, 8, 120, [true; 4]);
    assert_eq!(automated.x, [Some(496), Some(624), Some(752), Some(880)]);
    assert_eq!(command_button_width(300, 8, 120, [true; 4]), 69);
}

#[test]
fn boot_mode_and_signature_labels_share_the_widest_measured_column() {
    assert_eq!(shared_install_mode_label_width(56, 56, 2, 60, 132), 60);
    assert_eq!(shared_install_mode_label_width(72, 94, 2, 60, 132), 96);
    assert_eq!(shared_install_mode_label_width(72, 180, 2, 60, 132), 132);
}

#[test]
fn command_visibility_matches_every_install_shell_state() {
    assert_eq!(
        command_bar_visibility(Page::Install, false, false, false, false),
        [false, true, true, true]
    );
    assert_eq!(
        command_bar_visibility(Page::Install, false, true, false, false),
        [true, true, true, true]
    );
    assert_eq!(
        command_bar_visibility(Page::Backup, false, true, false, false),
        [true, false, false, true]
    );
    assert_eq!(
        command_bar_visibility(Page::Install, true, true, false, false),
        [false, false, false, false]
    );
    assert_eq!(
        command_bar_visibility(Page::Install, false, true, true, false),
        [false, true, false, false]
    );
    assert_eq!(
        command_bar_visibility(Page::Install, false, true, false, true),
        [false, false, false, false]
    );
}

#[test]
fn install_mode_controls_require_a_ready_image_and_never_leak_into_progress() {
    assert_eq!(
        custom_install_mode_visibility(true, false, false),
        [false; 5]
    );
    assert_eq!(
        custom_install_mode_visibility(true, true, false),
        [true, true, false, false, false]
    );
    assert_eq!(custom_install_mode_visibility(true, true, true), [true; 5]);
    assert_eq!(
        custom_install_mode_visibility(false, true, true),
        [false; 5]
    );
}

#[test]
fn pca_shares_the_install_mode_row_except_for_dual_boot() {
    let metrics = InstallModeSupplementMetrics {
        content_left: 20,
        content_right: 620,
        custom_mode_x: 104,
        preferred_custom_mode_width: 190,
        desired_pca_label_width: 132,
        preferred_pca_combo_width: 144,
        minimum_combo_width: 96,
        custom_mode_row_y: 300,
        inline_gap: 12,
        label_gap: 4,
        next_row_offset: 34,
        dual_boot_selected: false,
    };
    let inline = install_mode_supplement_layout(metrics);
    assert_eq!(inline.pca_x, 306);
    assert_eq!(inline.pca_row_y, 300);
    assert!(104 + inline.custom_mode_width + 12 <= inline.pca_x);
    assert!(inline.pca_combo_width > 0);
    assert!(inline.pca_combo_x + inline.pca_combo_width <= 620);

    let dual_boot = install_mode_supplement_layout(InstallModeSupplementMetrics {
        dual_boot_selected: true,
        ..metrics
    });
    assert_eq!(dual_boot.pca_x, 20);
    assert_eq!(dual_boot.pca_row_y, 334);
    assert!(dual_boot.pca_combo_x + dual_boot.pca_combo_width <= 620);
}

#[test]
fn inline_install_and_pca_fields_remain_non_overlapping_at_minimum_width() {
    for content_right in [588, 620, 760] {
        let layout = install_mode_supplement_layout(InstallModeSupplementMetrics {
            content_left: 20,
            content_right,
            custom_mode_x: 132,
            preferred_custom_mode_width: 190,
            desired_pca_label_width: 156,
            preferred_pca_combo_width: 144,
            minimum_combo_width: 88,
            custom_mode_row_y: 300,
            inline_gap: 12,
            label_gap: 4,
            next_row_offset: 34,
            dual_boot_selected: false,
        });
        assert!(layout.custom_mode_width > 0);
        assert!(132 + layout.custom_mode_width + 12 <= layout.pca_x);
        assert!(layout.pca_label_width > 0);
        assert!(layout.pca_combo_width > 0);
        assert!(layout.pca_combo_x + layout.pca_combo_width <= content_right);
    }
}

#[test]
fn easy_mode_navigation_hides_download_and_tools_without_leaving_other_rows_hidden() {
    assert_eq!(
        navigation_visibility(false, false),
        [true, true, true, true, true, true]
    );
    assert_eq!(
        navigation_visibility(true, false),
        [true, false, false, false, true, true]
    );
    assert_eq!(navigation_visibility(true, true), [false; 6]);
}

#[test]
fn startup_window_is_centered_inside_monitor_work_area() {
    assert_eq!(
        centered_window_origin(0, 0, 1920, 1040, 1280, 900),
        (320, 70)
    );
    assert_eq!(
        centered_window_origin(-1920, 40, 1920, 1040, 1280, 900),
        (-1600, 110)
    );
    assert_eq!(centered_window_origin(0, 0, 800, 600, 860, 640), (0, 0));
}

#[test]
fn pe_environment_disables_configured_easy_mode_without_rewriting_the_preference() {
    assert!(effective_easy_mode_enabled(true, false));
    assert!(!effective_easy_mode_enabled(true, true));
    assert!(!effective_easy_mode_enabled(false, false));
    assert!(!effective_easy_mode_enabled(false, true));
}

#[test]
fn startup_pca_probe_is_silent_until_the_install_selection_is_relevant() {
    assert_eq!(pca_pending_status(false, true, false), None);
    assert_eq!(
        pca_pending_status(true, true, false),
        Some(PcaPendingStatus::FirmwareCompatibility)
    );
    assert_eq!(
        pca_pending_status(true, false, true),
        Some(PcaPendingStatus::TargetEfiSignature)
    );
    assert_eq!(pca_pending_status(true, false, false), None);
}

#[test]
fn install_primary_never_enables_while_a_relevant_pca_probe_is_pending() {
    assert!(install_primary_enabled(true, false));
    assert!(!install_primary_enabled(true, true));
    assert!(!install_primary_enabled(false, false));
    assert!(!install_primary_enabled(false, true));
}

#[test]
fn unavailable_network_rate_is_not_misreported_as_zero_mbps() {
    assert_eq!(network_speed_text(0), crate::tr!("未知"));
    assert_eq!(network_speed_text(1_000_000_000), "1000 Mbps");
}

#[test]
fn hardware_save_and_copy_remain_adjacent_at_supported_dpi() {
    for dpi in [96, 144, 192] {
        let scale = |value: i32| value * dpi / 96;
        let layout = command_bar_layout(
            scale(1_000),
            scale(8),
            scale(136),
            [false, true, false, true],
        );
        let save_x = layout.x[1].expect("hardware Save must be visible");
        let copy_x = layout.x[3].expect("hardware Copy must be visible");
        assert_eq!(copy_x - (save_x + scale(136)), scale(8));
        assert_eq!(copy_x + scale(136), scale(1_000));
    }
}

#[test]
fn advanced_save_and_return_is_centered_without_changing_normal_command_packing() {
    assert_eq!(centered_command_button_x(272, 960, 136), 684);
    assert_eq!(centered_command_button_x(41, 501, 100), 241);
    assert_eq!(centered_command_button_x(20, 60, 96), 20);

    let normal = command_bar_layout(1_232, 8, 136, [false, true, true, true]);
    assert_eq!(normal.x, [None, Some(808), Some(952), Some(1_096)]);
}

#[test]
fn advanced_status_slot_stops_before_the_centered_save_button() {
    let advanced_x = centered_command_button_x(272, 960, 136);
    let packed = command_bar_layout(1_232, 8, 136, [false, false, false, true]);
    assert_eq!(packed.left_edge, 1_096);
    assert_eq!(
        command_status_right_edge(true, advanced_x, packed.left_edge),
        advanced_x
    );
    assert_eq!(
        command_status_right_edge(false, advanced_x, packed.left_edge),
        packed.left_edge
    );
}

#[test]
fn returning_to_install_requests_live_primary_state_recalculation() {
    assert_eq!(
        primary_state_refresh_for_page(Page::Install),
        PrimaryStateRefresh::Install
    );
    assert_eq!(
        primary_state_refresh_for_page(Page::Backup),
        PrimaryStateRefresh::Backup
    );
    for page in [Page::Download, Page::Tools, Page::Hardware, Page::About] {
        assert_eq!(
            primary_state_refresh_for_page(page),
            PrimaryStateRefresh::None
        );
    }
}

#[test]
fn global_machine_status_remains_visible_on_every_page() {
    assert_eq!(
        footer_state_refresh_for_page(Page::Install),
        FooterStateRefresh::Install
    );
    for page in [
        Page::Backup,
        Page::Download,
        Page::Tools,
        Page::Hardware,
        Page::About,
    ] {
        assert_eq!(
            footer_state_refresh_for_page(page),
            FooterStateRefresh::Status
        );
    }
}

#[test]
fn category_and_checkbox_notifications_are_filtered_by_state_bit() {
    assert!(list_view_item_became_selected(
        LVIF_STATE.0,
        0,
        LVIS_SELECTED.0
    ));
    assert!(!list_view_item_became_selected(
        LVIF_STATE.0,
        LVIS_SELECTED.0,
        0
    ));
    assert!(!list_view_item_became_selected(
        LVIF_TEXT.0,
        0,
        LVIS_SELECTED.0
    ));
    assert!(list_view_state_image_changed(LVIF_STATE.0, 0x1000, 0x2000));
    assert!(!list_view_state_image_changed(
        LVIF_STATE.0,
        LVIS_SELECTED.0,
        0
    ));
}

#[test]
fn install_async_results_never_overwrite_other_page_chrome() {
    assert!(may_publish_install_chrome(Page::Install, false, false));
    assert!(!may_publish_install_chrome(Page::About, false, false));
    assert!(!may_publish_install_chrome(Page::Hardware, false, false));
    assert!(!may_publish_install_chrome(Page::Install, true, false));
    assert!(!may_publish_install_chrome(Page::Install, false, true));
}

#[test]
fn remote_image_results_only_publish_chrome_on_the_visible_install_page() {
    for chrome in [
        RemoteImageChrome::NoInstallableVolumes,
        RemoteImageChrome::Ready,
        RemoteImageChrome::Failed,
    ] {
        assert_eq!(
            remote_image_chrome_for_page(Page::Install, false, false, chrome),
            Some(chrome)
        );
        assert_eq!(
            remote_image_chrome_for_page(Page::Install, true, false, chrome),
            None
        );
        assert_eq!(
            remote_image_chrome_for_page(Page::Install, false, true, chrome),
            None
        );
        for page in [
            Page::Backup,
            Page::Download,
            Page::Tools,
            Page::Hardware,
            Page::About,
        ] {
            assert_eq!(
                remote_image_chrome_for_page(page, false, false, chrome),
                None
            );
        }
    }
}

#[test]
fn late_auto_discovery_keeps_other_page_chrome_untouched() {
    assert!(image_request_start_publishes_chrome(
        Page::Install,
        false,
        false
    ));
    assert!(!image_request_start_publishes_chrome(
        Page::Install,
        true,
        false
    ));
    assert!(!image_request_start_publishes_chrome(
        Page::Install,
        false,
        true
    ));
    for page in [
        Page::Backup,
        Page::Download,
        Page::Tools,
        Page::Hardware,
        Page::About,
    ] {
        assert!(!image_request_start_publishes_chrome(page, false, false));
    }
}

#[test]
fn visible_install_defaults_override_stale_cached_preferences_without_notifications() {
    let mut prefs = InstallPrefs {
        format_partition: false,
        repair_boot: false,
        unattended_install: false,
        auto_reboot: false,
        run_diskpart_scripts: true,
        driver_action: DriverAction::None,
        boot_mode: BootModeSelection::Legacy,
        boot_pca_mode: lr_core::boot_pca::BootPcaMode::Pca2011,
        ..InstallPrefs::default()
    };
    InstallControlSnapshot {
        custom_mode_index: 0,
        format_partition: true,
        repair_boot: true,
        unattended_install: true,
        auto_reboot: true,
        driver_index: 0,
        boot_mode_index: 0,
        pca_mode_index: 2,
    }
    .apply_to(&mut prefs);

    assert!(prefs.format_partition);
    assert!(prefs.repair_boot);
    assert!(prefs.unattended_install);
    assert!(prefs.auto_reboot);
    assert!(!prefs.run_diskpart_scripts);
    assert_eq!(prefs.driver_action, DriverAction::AutoImport);
    assert_eq!(prefs.boot_mode, BootModeSelection::Auto);
    assert_eq!(prefs.boot_pca_mode, lr_core::boot_pca::BootPcaMode::Pca2023);
}

#[test]
fn hidden_image_volume_row_has_zero_layout_occupancy_at_supported_dpi() {
    for dpi in [96, 120, 144, 192] {
        let image_y = 40 * dpi as i32 / 96;
        let hidden = install_partition_heading_y(image_y, dpi, 0);
        let visible = install_partition_heading_y(image_y, dpi, 34);

        assert_eq!(hidden, image_y + 32 * dpi as i32 / 96);
        assert_eq!(visible - hidden, 34 * dpi as i32 / 96);
    }
}

#[test]
fn image_volume_layout_transition_is_short_linear_and_interruptible() {
    let mut showing = super::InstallVolumeLayoutTransition::new(0, true);
    assert_eq!(showing.expansion(), 0);
    assert!(!showing.advance());
    assert_eq!(showing.expansion(), 11);
    assert!(!showing.advance());
    assert_eq!(showing.expansion(), 22);

    let mut interrupted = super::InstallVolumeLayoutTransition::new(showing.expansion(), false);
    assert_eq!(interrupted.expansion(), 22);
    assert!(!interrupted.advance());
    assert_eq!(interrupted.expansion(), 15);
    assert!(!interrupted.advance());
    assert_eq!(interrupted.expansion(), 8);
    assert!(interrupted.advance());
    assert_eq!(interrupted.expansion(), 0);
}

#[test]
fn dead_remote_resource_is_presented_as_a_localized_actionable_failure() {
    let error = DownloadWorkerError {
        stage: DownloadFailureStage::Transfer,
        message: "Resource not found".into(),
    };
    assert_eq!(
        download_failure_message(&error),
        crate::tr!("服务器中的资源文件不存在或链接已失效，请刷新后重试。")
    );
}

#[test]
fn pca_target_probe_only_runs_for_repaired_uefi_supported_images() {
    let base = PcaTargetContext {
        repair_boot: true,
        boot_mode: BootModeSelection::Auto,
        partition_style: PartitionStyle::GPT,
        image_supports_pca: true,
    };
    assert!(pca_target_probe_required(base));
    assert!(!pca_target_probe_required(PcaTargetContext {
        repair_boot: false,
        ..base
    }));
    assert!(!pca_target_probe_required(PcaTargetContext {
        boot_mode: BootModeSelection::Legacy,
        ..base
    }));
    assert!(!pca_target_probe_required(PcaTargetContext {
        partition_style: PartitionStyle::MBR,
        ..base
    }));
    assert!(!pca_target_probe_required(PcaTargetContext {
        image_supports_pca: false,
        ..base
    }));
    assert!(pca_target_uses_uefi(
        BootModeSelection::Auto,
        PartitionStyle::Unknown
    ));
}

#[test]
fn target_efi_detection_errors_always_fail_closed() {
    assert!(pca_target_error_blocks(true));
    assert!(!pca_target_error_blocks(false));
}

#[test]
fn stale_pca_target_results_are_rejected_by_generation_and_identity() {
    let target = PcaTargetKey {
        partition: "D:".into(),
        disk_number: Some(1),
        partition_number: Some(3),
    };
    let message = PcaTargetMessage {
        generation: 7,
        target: target.clone(),
        result: Ok(()),
    };
    assert!(pca_target_result_is_current(7, Some(&target), &message));
    assert!(!pca_target_result_is_current(8, Some(&target), &message));
    let replaced = PcaTargetKey {
        partition: "D:".into(),
        disk_number: Some(2),
        partition_number: Some(1),
    };
    assert!(!pca_target_result_is_current(7, Some(&replaced), &message));
}

#[test]
fn completed_pca_target_probe_is_reused_only_for_the_same_target() {
    let target = PcaTargetKey {
        partition: "D:".into(),
        disk_number: Some(1),
        partition_number: Some(3),
    };
    let success = PcaTargetCacheEntry {
        target: target.clone(),
        result: Ok(()),
    };
    assert_eq!(
        reusable_pca_target_result(Some(&success), &target),
        Some(Ok(()))
    );

    let failed = PcaTargetCacheEntry {
        target: target.clone(),
        result: Err("ESP unavailable".into()),
    };
    assert_eq!(
        reusable_pca_target_result(Some(&failed), &target),
        Some(Err("ESP unavailable".into()))
    );

    let other_target = PcaTargetKey {
        partition: "E:".into(),
        disk_number: Some(2),
        partition_number: Some(1),
    };
    assert_eq!(
        reusable_pca_target_result(Some(&success), &other_target),
        None
    );
    assert_eq!(reusable_pca_target_result(None, &target), None);
}

#[test]
fn bitlocker_gate_only_continues_after_successful_unlock_and_refresh() {
    assert_eq!(
        bitlocker_gate_completion(false, true, 0),
        BitLockerGateCompletion::KeepDialog
    );
    assert_eq!(
        bitlocker_gate_completion(true, false, 0),
        BitLockerGateCompletion::KeepDialog
    );
    assert_eq!(
        bitlocker_gate_completion(true, true, 1),
        BitLockerGateCompletion::PromptNext
    );
    assert_eq!(
        bitlocker_gate_completion(true, true, 0),
        BitLockerGateCompletion::ContinuePending
    );
    assert!(!tool_backend_result_succeeded(
        &crate::core::native_tool_backend::NativeToolBackendResult::BitLocker {
            success: false,
            message: "denied".into(),
            error_code: Some(1),
        }
    ));
}

#[test]
fn confirmed_batch_format_maps_to_typed_backend_request() {
    let request = confirmed_tool_backend_request(
        MutatingToolKind::BatchFormat,
        &MutatingToolIntent::BatchFormat {
            partitions: vec!["D:".into(), "E:".into()],
            file_system: "NTFS".into(),
            volume_label: "Data".into(),
        },
    )
    .unwrap();

    match request {
        NativeToolBackendRequest::BatchFormat { plan, request } => {
            assert_eq!(
                plan.action,
                crate::core::native_tools_controller::NativeToolAction::BatchFormat
            );
            assert_eq!(request.drives, ["D:", "E:"]);
            assert_eq!(request.file_system, "NTFS");
            assert_eq!(request.volume_label, "Data");
        }
        other => panic!("expected batch format request, got {other:?}"),
    }
}

#[test]
fn confirmed_appx_intent_preserves_typed_online_and_offline_targets() {
    for (root, expected) in [
        (
            "__CURRENT__",
            crate::core::native_appx::AppxTarget::CurrentSystem,
        ),
        (
            "D:",
            crate::core::native_appx::AppxTarget::OfflineWindows("D:".into()),
        ),
    ] {
        let request = confirmed_tool_backend_request(
            MutatingToolKind::RemoveAppx,
            &MutatingToolIntent::RemoveAppx {
                packages: vec!["Contoso.App_1.0_x64__test".into()],
                offline_root: root.into(),
            },
        )
        .unwrap();
        match request {
            NativeToolBackendRequest::RemoveAppx { request, .. } => {
                assert_eq!(request.target, expected);
                assert_eq!(request.packages, ["Contoso.App_1.0_x64__test"]);
            }
            other => panic!("expected APPX backend request, got {other:?}"),
        }
    }
}

#[test]
fn confirmed_partition_copy_maps_to_typed_backend_request() {
    let request = confirmed_tool_backend_request(
        MutatingToolKind::PartitionCopy,
        &MutatingToolIntent::CopyPartition {
            source: "D:".into(),
            target: "E:".into(),
        },
    )
    .unwrap();
    match request {
        NativeToolBackendRequest::PartitionCopy { plan, request } => {
            assert_eq!(
                plan.action,
                crate::core::native_tools_controller::NativeToolAction::PartitionCopy
            );
            assert_eq!(request.source, "D:");
            assert_eq!(request.target, "E:");
        }
        other => panic!("expected partition-copy request, got {other:?}"),
    }
}

#[test]
fn backup_browse_routes_to_secondary_owner_draw_visual() {
    assert_eq!(
        command_button_role(crate::native_ui::pages::backup::ID_BROWSE),
        crate::native_ui::controls::ButtonRole::Secondary
    );
    assert_eq!(
        command_button_role(super::ID_PRIMARY),
        crate::native_ui::controls::ButtonRole::Primary
    );
}

#[test]
fn mutating_dialog_partition_inventory_is_routed_to_choices_and_lists() {
    let partitions = vec![
        crate::core::disk::Partition {
            letter: "C:".into(),
            total_size_mb: 100,
            free_size_mb: 50,
            free_size_bytes: 50 * 1024 * 1024,
            label: "Windows".into(),
            is_system_partition: true,
            has_windows: true,
            partition_style: crate::core::disk::PartitionStyle::GPT,
            disk_number: Some(0),
            partition_number: Some(1),
            disk_size_bytes: Some(500_000_000_000),
            partition_offset_bytes: Some(1_048_576),
            partition_size_bytes: Some(100 * 1024 * 1024),
            partition_kind: Some(lr_core::windows_storage::PartitionKind::BasicData),
            install_target_eligible: true,
            storage_media: lr_core::data_staging::StorageMedia::SolidState,
            stable_identity: None,
            bitlocker_status: crate::core::bitlocker::VolumeStatus::NotEncrypted,
        },
        crate::core::disk::Partition {
            letter: "D:".into(),
            total_size_mb: 200,
            free_size_mb: 100,
            free_size_bytes: 100 * 1024 * 1024,
            label: "Data".into(),
            is_system_partition: false,
            has_windows: false,
            partition_style: crate::core::disk::PartitionStyle::GPT,
            disk_number: Some(1),
            partition_number: Some(1),
            disk_size_bytes: Some(1_000_000_000_000),
            partition_offset_bytes: Some(1_048_576),
            partition_size_bytes: Some(200 * 1024 * 1024),
            partition_kind: Some(lr_core::windows_storage::PartitionKind::BasicData),
            install_target_eligible: true,
            storage_media: lr_core::data_staging::StorageMedia::Rotational,
            stable_identity: None,
            bitlocker_status: crate::core::bitlocker::VolumeStatus::EncryptedUnlocked,
        },
    ];
    let copy = initial_mutating_tool_state(MutatingToolKind::PartitionCopy, &partitions, false);
    assert_eq!(copy.first_choices, ["D:"]);
    assert_eq!(copy.second_choices, ["D:"]);
    let format = initial_mutating_tool_state(MutatingToolKind::BatchFormat, &partitions, false);
    assert_eq!(format.available_items, ["D:"]);
    let repair = initial_mutating_tool_state(MutatingToolKind::RepairBoot, &partitions, false);
    assert_eq!(repair.first_choices, ["C:"]);
    let quick = initial_mutating_tool_state(MutatingToolKind::QuickPartition, &partitions, false);
    assert_eq!(quick.first_choices, ["0", "1"]);
}

#[test]
fn english_catalogue_covers_native_pages_tools_and_runtime_messages() {
    let document: serde_json::Value =
        serde_json::from_str(include_str!("../../../../assets/release/lang/en-US.json"))
            .expect("en-US.json must remain valid JSON");
    let data = document["data"]
        .as_object()
        .expect("en-US.json must contain a data object");

    for key in [
        "系统安装",
        "系统备份",
        "在线下载",
        "工具箱",
        "硬件信息",
        "关于",
        "卸载 NVIDIA 驱动",
        "分区对拷",
        "批量格式化",
        "导入存储驱动",
        "一键分区",
        "移除 APPX",
        "驱动备份与恢复",
        "修复系统引导",
        "网络信息",
        "软件列表",
        "时间同步",
        "运行 Ghost",
        "查看 GHO 密码",
        "重置网络",
        "磁盘空间分析",
        "校验系统镜像",
        "管理 BitLocker",
        "文件哈希校验",
        "重置系统密码",
        "选择要移除的 NVIDIA 设备和组件。",
        "确认源分区和目标分区；目标内容将被覆盖。",
        "选择分区、文件系统和卷标。",
        "选择包含 INF 的存储控制器驱动目录。",
        "选择物理磁盘并复核完整分区布局。",
        "选择备份或恢复模式以及驱动目录。",
        "选择 Windows 分区并确认 BIOS/UEFI 模式。",
        "同步系统时间",
        "从指定 NTP 服务器读取并设置系统时间。",
        "启动随包提供的 Ghost 工具。",
        "将重置网络组件和适配器配置。",
        "运行 SpaceSniffer",
        "启动随包提供的磁盘空间分析工具。",
        "选择卷和要执行的 BitLocker 操作。",
        "选择离线 Windows 和账户；不会显示或保存密码。",
        "源分区",
        "目标分区",
        "我已核对目标分区",
        "快速格式化",
        "离线 Windows（可选）",
        "驱动目录",
        "包含子目录",
        "恢复驱动",
        "Windows 分区",
        "自动检测启动模式",
        "NTP 服务器",
        "当前状态",
        "同步后重新读取",
        "BitLocker 卷",
        "使用恢复密钥解锁",
        "系统目标（当前系统或 Windows 目录）",
        "账户筛选",
        "同时启用所选账户",
        "检测到的设备",
        "移除范围",
        "同时移除 NVIDIA 软件",
        "应用筛选",
        "说明",
        "我了解此操作的影响",
        "系统镜像:",
        "选择安装分区:",
        "选择要备份的分区:",
        "选择要下载的资源。",
        "选择要运行的系统维护、修复或诊断工具。",
        "当前计算机的系统和硬件摘要。",
        "界面语言:",
        "下载线程:",
        "名称：{}\r\n描述：{}\r\n类型：{}\r\n状态：{}\r\n速度：{}\r\nMAC：{}\r\nIP：{}",
        "{}不能为空",
        "请至少选择一项",
        "请从列表中选择{}",
        "源分区和目标分区不能相同",
        "目标磁盘编号无效",
        "目标磁盘指纹不存在，请刷新磁盘列表",
        "恢复驱动时必须选择离线 Windows",
        "解锁 BitLocker 时必须填写密码或恢复密钥",
        "BitLocker 恢复密钥必须是 8 组、每组 6 位数字",
        "请选择当前系统或离线 Windows 目录",
        "请再次确认目标和选项。此操作尚未执行。\r\n{}",
        "显示自动化配置导出（高级）",
        "生成自动化",
        "自动化配置已生成",
        "无法生成自动化配置",
        "请检查当前页面设置后重试：{}",
    ] {
        let translated = data
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_else(|| panic!("missing English translation for {key:?}"));
        assert!(
            !translated
                .chars()
                .any(|character| ('\u{4e00}'..='\u{9fff}').contains(&character)),
            "English translation for {key:?} still contains CJK text: {translated:?}"
        );
    }
}
