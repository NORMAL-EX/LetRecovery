use super::*;

pub(super) fn preferred_window_size(dpi: i32, screen_width: i32, screen_height: i32) -> (i32, i32) {
    let dpi = dpi.max(96);
    (
        (860 * dpi / 96).min((screen_width - 16 * dpi / 96).max(640)),
        (600 * dpi / 96).min((screen_height - 40 * dpi / 96).max(480)),
    )
}

pub(super) fn minimum_window_size(dpi: i32, work_width: i32, work_height: i32) -> (i32, i32) {
    let dpi = dpi.max(96);
    // `rcWork` already excludes the taskbar and other app bars. Subtracting another DPI-scaled
    // title-bar allowance here made the minimum client area roughly 80 px too short at 200% DPI,
    // so the last About-page action overlapped the stable command/status bar in low-resolution PE.
    // Clamp directly to the monitor work area; the non-client frame is already part of the tracked
    // window size reported through WM_GETMINMAXINFO.
    let available_width = work_width.max(1);
    let available_height = work_height.max(1);
    (
        (800 * dpi / 96).min(available_width),
        // 600 logical pixels is the compact page/command-bar baseline.  About can need a second
        // measured button row after localization, so the old 560 baseline was not sufficient even
        // on an otherwise roomy 96-DPI monitor.
        (600 * dpi / 96).min(available_height),
    )
}

pub(super) fn centered_window_origin(
    work_left: i32,
    work_top: i32,
    work_width: i32,
    work_height: i32,
    window_width: i32,
    window_height: i32,
) -> (i32, i32) {
    (
        work_left + (work_width - window_width).max(0) / 2,
        work_top + (work_height - window_height).max(0) / 2,
    )
}

pub(super) const fn main_window_ex_style_owns_input(ex_style: isize) -> bool {
    let input_passthrough_bits = WS_EX_LAYERED.0 as isize | WS_EX_TRANSPARENT.0 as isize;
    ex_style & input_passthrough_bits == 0
}

pub(super) unsafe fn center_window_in_nearest_work_area(hwnd: HWND, width: i32, height: i32) {
    let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut monitor_info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (left, top, work_width, work_height) =
        if GetMonitorInfoW(monitor, &mut monitor_info).as_bool() {
            (
                monitor_info.rcWork.left,
                monitor_info.rcWork.top,
                monitor_info.rcWork.right - monitor_info.rcWork.left,
                monitor_info.rcWork.bottom - monitor_info.rcWork.top,
            )
        } else {
            (
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        };
    let (x, y) = centered_window_origin(left, top, work_width, work_height, width, height);
    let _ = SetWindowPos(
        hwnd,
        HWND::default(),
        x,
        y,
        width,
        height,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CommandBarLayout {
    /// Automation, Advanced/Save, Refresh, Primary/Copy positions in control order.
    pub(super) x: [Option<i32>; 4],
    pub(super) left_edge: i32,
}

pub(super) const fn effective_easy_mode_enabled(configured: bool, is_pe_environment: bool) -> bool {
    configured && !is_pe_environment
}

pub(super) const fn navigation_visibility(
    easy_mode_enabled: bool,
    progress_visible: bool,
) -> [bool; 6] {
    if progress_visible {
        [false; 6]
    } else {
        use lr_core::branding::feature;
        [
            true,
            // 小白模式只保留一键重装：系统备份、在线下载和工具箱都隐藏。定制版还可以关掉其中任意一项。
            !easy_mode_enabled && feature::BACKUP,
            !easy_mode_enabled && (feature::SYSTEM_DOWNLOAD || feature::SOFTWARE_DOWNLOAD),
            !easy_mode_enabled && feature::TOOLS,
            feature::HARDWARE_INFO,
            true,
        ]
    }
}

pub(super) const fn command_bar_visibility(
    page: Page,
    easy_mode_enabled: bool,
    automation_export_enabled: bool,
    advanced_visible: bool,
    progress_visible: bool,
) -> [bool; 4] {
    if progress_visible {
        [false, false, false, false]
    } else if advanced_visible {
        [false, true, false, false]
    } else {
        let easy_visible = matches!(page, Page::Install) && easy_mode_enabled;
        let install_visible = matches!(page, Page::Install) && !easy_visible;
        [
            automation_export_enabled && (install_visible || matches!(page, Page::Backup)),
            install_visible || matches!(page, Page::Hardware),
            install_visible,
            !matches!(page, Page::Download | Page::Tools) && !easy_visible,
        ]
    }
}

pub(super) fn command_bar_layout(
    content_right: i32,
    button_gap: i32,
    button_width: i32,
    visible: [bool; 4],
) -> CommandBarLayout {
    let mut x = [None; 4];
    let mut next_right = content_right;
    for index in (0..x.len()).rev() {
        if visible[index] {
            let button_x = next_right - button_width;
            x[index] = Some(button_x);
            next_right = button_x - button_gap;
        }
    }
    let left_edge = x.into_iter().flatten().min().unwrap_or(content_right);
    CommandBarLayout { x, left_edge }
}

pub(super) fn command_button_width(
    content_width: i32,
    button_gap: i32,
    preferred_width: i32,
    visible: [bool; 4],
) -> i32 {
    let count = visible.into_iter().filter(|value| *value).count() as i32;
    if count == 0 {
        return 0;
    }
    preferred_width
        .min(((content_width - button_gap.saturating_mul(count.saturating_sub(1))) / count).max(0))
}

pub(super) fn centered_command_button_x(
    content_left: i32,
    content_width: i32,
    button_width: i32,
) -> i32 {
    content_left + (content_width - button_width).max(0) / 2
}

pub(super) fn command_status_right_edge(
    advanced_visible: bool,
    advanced_x: i32,
    packed_left_edge: i32,
) -> i32 {
    if advanced_visible {
        advanced_x
    } else {
        packed_left_edge
    }
}

pub(super) fn shared_install_mode_label_width(
    boot_label_text_width: i32,
    pca_label_text_width: i32,
    padding: i32,
    minimum: i32,
    maximum: i32,
) -> i32 {
    boot_label_text_width
        .max(pca_label_text_width)
        .saturating_add(padding.max(0))
        .clamp(minimum.max(0), maximum.max(minimum.max(0)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InstallModeSupplementLayout {
    pub(super) custom_mode_width: i32,
    pub(super) pca_x: i32,
    pub(super) pca_label_width: i32,
    pub(super) pca_combo_x: i32,
    pub(super) pca_combo_width: i32,
    pub(super) pca_row_y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InstallModeSupplementMetrics {
    pub(super) content_left: i32,
    pub(super) content_right: i32,
    pub(super) custom_mode_x: i32,
    pub(super) preferred_custom_mode_width: i32,
    pub(super) desired_pca_label_width: i32,
    pub(super) preferred_pca_combo_width: i32,
    pub(super) minimum_combo_width: i32,
    pub(super) custom_mode_row_y: i32,
    pub(super) inline_gap: i32,
    pub(super) label_gap: i32,
    pub(super) next_row_offset: i32,
    pub(super) dual_boot_selected: bool,
}

pub(super) fn install_mode_supplement_layout(
    metrics: InstallModeSupplementMetrics,
) -> InstallModeSupplementLayout {
    let InstallModeSupplementMetrics {
        content_left,
        content_right,
        custom_mode_x,
        preferred_custom_mode_width,
        desired_pca_label_width,
        preferred_pca_combo_width,
        minimum_combo_width,
        custom_mode_row_y,
        inline_gap,
        label_gap,
        next_row_offset,
        dual_boot_selected,
    } = metrics;
    let available_right = content_right.max(content_left);
    let inline_gap = inline_gap.max(0);
    let label_gap = label_gap.max(0);
    let desired_pca_label_width = desired_pca_label_width.max(0);
    let preferred_custom_mode_width = preferred_custom_mode_width.max(0);
    let preferred_pca_combo_width = preferred_pca_combo_width.max(0);
    let minimum_combo_width = minimum_combo_width.max(0);
    if dual_boot_selected {
        let custom_mode_width =
            preferred_custom_mode_width.min((available_right - custom_mode_x).max(0));
        let pca_x = content_left;
        let pca_label_width = desired_pca_label_width
            .min((available_right - pca_x - label_gap - minimum_combo_width).max(0));
        let pca_combo_x = pca_x + pca_label_width + label_gap;
        InstallModeSupplementLayout {
            custom_mode_width,
            pca_x,
            pca_label_width,
            pca_combo_x,
            pca_combo_width: preferred_pca_combo_width.min((available_right - pca_combo_x).max(0)),
            pca_row_y: custom_mode_row_y + next_row_offset.max(0),
        }
    } else {
        let fixed_width = inline_gap
            .saturating_add(desired_pca_label_width)
            .saturating_add(label_gap);
        let combo_budget = (available_right - custom_mode_x - fixed_width).max(0);
        let preferred_combo_total = preferred_custom_mode_width + preferred_pca_combo_width;
        let (custom_mode_width, pca_combo_width) = if combo_budget >= preferred_combo_total {
            (preferred_custom_mode_width, preferred_pca_combo_width)
        } else if combo_budget >= minimum_combo_width.saturating_mul(2) {
            let custom = preferred_custom_mode_width
                .min((combo_budget - minimum_combo_width).max(minimum_combo_width));
            (custom, combo_budget - custom)
        } else {
            let custom = combo_budget / 2;
            (custom, combo_budget - custom)
        };
        let pca_x = custom_mode_x + custom_mode_width + inline_gap;
        let pca_combo_x = pca_x + desired_pca_label_width + label_gap;
        InstallModeSupplementLayout {
            custom_mode_width,
            pca_x,
            pca_label_width: desired_pca_label_width,
            pca_combo_x,
            pca_combo_width,
            pca_row_y: custom_mode_row_y,
        }
    }
}

/// Returns the top of the installation partition heading relative to the image row.
///
/// The optional image-volume row must be a true zero-height row while no WIM volume
/// inventory is available. Keeping this geometry pure makes both visibility states
/// deterministic and avoids exposing an intermediate blank slot during repaint.
pub(super) fn install_partition_heading_y(image_row_y: i32, dpi: u32, row_expansion: i32) -> i32 {
    image_row_y + (32 + row_expansion.clamp(0, 34)) * dpi as i32 / 96
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FooterStatusLayout {
    pub(super) y: i32,
    pub(super) height: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FooterStatusHorizontalLayout {
    pub(super) x: i32,
    pub(super) width: i32,
}

pub(super) fn footer_status_horizontal_layout(
    status_right_edge: i32,
    dpi: u32,
) -> FooterStatusHorizontalLayout {
    let scale = |value: i32| ((i64::from(value) * i64::from(dpi.max(1)) + 48) / 96) as i32;
    let x = scale(24);
    FooterStatusHorizontalLayout {
        x,
        width: (status_right_edge - x - scale(8)).max(0),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct AutomationInformationLayout {
    pub(super) location_label: crate::native_ui::dialog::LogicalRect,
    pub(super) path: crate::native_ui::dialog::LogicalRect,
    pub(super) note: crate::native_ui::dialog::LogicalRect,
}

pub(super) fn automation_information_layout(
    width: i32,
    height: i32,
    dpi: u32,
) -> AutomationInformationLayout {
    let s = |value: i32| ((i64::from(value) * i64::from(dpi.max(1)) + 48) / 96) as i32;
    let width = width.max(0);
    let height = height.max(0);
    let label_height = s(20).min(height);
    let path_y = (label_height + s(2)).min(height);
    let path_height = s(20).min(height.saturating_sub(path_y));
    let note_y = (path_y + path_height + s(12)).min(height);
    AutomationInformationLayout {
        location_label: crate::native_ui::dialog::LogicalRect {
            x: 0,
            y: 0,
            width,
            height: label_height,
        },
        path: crate::native_ui::dialog::LogicalRect {
            x: 0,
            y: path_y,
            width,
            height: path_height,
        },
        note: crate::native_ui::dialog::LogicalRect {
            x: 0,
            y: note_y,
            width,
            height: height.saturating_sub(note_y),
        },
    }
}

/// Vertical band of the footer status STATIC below the command-bar top. The full layout and the
/// chrome-only relayout (used when a setting shows or hides a footer button) must share it: they
/// used to place the status 2 px and 6 px below the bar, so ticking "Show the Export automation
/// config button" moved the boot-mode text down until the next page switch.
pub(super) fn footer_status_vertical(footer_y: i32, command_height: i32, dpi: u32) -> (i32, i32) {
    let scale = |value: i32| value * dpi as i32 / 96;
    (footer_y + scale(2), (command_height - scale(4)).max(0))
}

/// Vertically aligns the complete wrapped status block with the command buttons.
///
/// The STATIC control draws wrapped text from its own top edge. Giving it the measured text
/// height, instead of the whole footer height, makes one line and several lines share the same
/// visual centre as the neighbouring buttons.
pub(super) fn footer_status_layout(
    button_top: i32,
    button_height: i32,
    measured_text_height: i32,
    maximum_height: i32,
) -> FooterStatusLayout {
    let height = measured_text_height.max(0).min(maximum_height.max(0));
    FooterStatusLayout {
        y: button_top + (button_height.saturating_sub(height)) / 2,
        height,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InstallVolumeLayoutTransition {
    pub(super) start: i32,
    pub(super) target: i32,
    pub(super) frame: u8,
}

impl InstallVolumeLayoutTransition {
    pub(super) fn new(start: i32, visible: bool) -> Self {
        Self {
            start: start.clamp(0, 34),
            target: if visible { 34 } else { 0 },
            frame: 0,
        }
    }

    pub(super) fn expansion(self) -> i32 {
        let distance = self.target - self.start;
        self.start + distance * i32::from(self.frame) / i32::from(INSTALL_VOLUME_LAYOUT_FRAMES)
    }

    pub(super) fn advance(&mut self) -> bool {
        self.frame = self
            .frame
            .saturating_add(1)
            .min(INSTALL_VOLUME_LAYOUT_FRAMES);
        self.frame == INSTALL_VOLUME_LAYOUT_FRAMES
    }
}
