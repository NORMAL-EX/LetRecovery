// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/tools/expand_c.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

use crate::core::native_quick_partition::DiskFingerprint;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, RedrawWindow, HFONT, RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, MoveWindow, SendMessageW,
    ShowWindow, ES_AUTOHSCROLL, SW_HIDE, SW_SHOW, WM_SETFONT, WS_TABSTOP,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpandCAnalysis {
    pub found: bool,
    pub current_size_mb: u64,
    pub used_mb: u64,
    pub free_mb: u64,
    pub max_size_mb: u64,
    /// Maximum final size which only consumes already-adjacent unallocated space.
    pub no_move_max_mb: u64,
    pub can_expand: bool,
    pub reason: String,
    /// Move plans that make the range above `no_move_max_mb` reachable, nearest donor first.
    pub move_options: Vec<crate::core::native_expand_c_controller::NativeExpandMoveDonor>,
}

impl From<crate::core::native_expand_c_controller::NativeExpandCAnalysis> for ExpandCAnalysis {
    fn from(value: crate::core::native_expand_c_controller::NativeExpandCAnalysis) -> Self {
        Self {
            found: value.found,
            current_size_mb: value.current_size_mb,
            used_mb: value.used_mb,
            free_mb: value.free_mb,
            max_size_mb: value.max_size_mb,
            no_move_max_mb: value.no_move_max_mb,
            can_expand: value.can_expand,
            reason: value.reason,
            move_options: value.move_options,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExpandCDialogState {
    pub loading: bool,
    pub executing: bool,
    pub message: String,
    pub analysis: ExpandCAnalysis,
    pub target_size_text: String,
    pub target_size_mb: u64,
}

impl ExpandCDialogState {
    /// Expansion never shrinks C:.  The used-space margin is retained from the legacy dialog.
    pub fn min_target_mb(&self) -> u64 {
        self.analysis
            .current_size_mb
            .max(self.analysis.used_mb.saturating_add(1024))
    }

    pub fn apply_analysis(&mut self, mut analysis: ExpandCAnalysis) {
        self.loading = false;
        self.executing = false;
        if analysis.found && analysis.move_options.is_empty() {
            // The range above the adjacent unallocated space is only reachable through a movable
            // donor partition; without one it is not offered.
            analysis.max_size_mb = analysis.max_size_mb.min(analysis.no_move_max_mb);
        }
        if analysis.found && analysis.max_size_mb <= analysis.current_size_mb {
            analysis.can_expand = false;
        }
        self.message = if !analysis.found {
            crate::tr!("未找到当前系统 C 盘")
        } else if !analysis.can_expand {
            if analysis.reason.is_empty() {
                crate::tr!("C 盘后方没有可用于扩容的空间")
            } else {
                analysis.reason.clone()
            }
        } else {
            String::new()
        };
        // Start at the plain extension when there is adjacent space (nothing is moved); otherwise
        // at the largest size the move plan can reach. The warning explains the difference.
        let default_target =
            if analysis.no_move_max_mb > analysis.current_size_mb.saturating_add(1024) {
                analysis.no_move_max_mb.min(analysis.max_size_mb)
            } else {
                analysis.max_size_mb
            };
        self.target_size_mb = default_target;
        self.target_size_text = format_gb_value(default_target);
        self.analysis = analysis;
    }

    /// Synchronizes the typed target with the native trackbar's absolute tenth-GB position.
    ///
    /// `TBM_GETPOS` reports the value configured by `TBM_SETRANGEMIN/MAX`, not an offset from
    /// zero. Clamp defensively to the analyzed range so an early/default notification cannot turn
    /// a 300 GB minimum into 0 GB while controls are being initialized.
    fn apply_slider_position(&mut self, position_tenths: i32) {
        let minimum = tenth_gb(self.min_target_mb());
        let maximum = tenth_gb(self.analysis.max_size_mb).max(minimum);
        let position_tenths = position_tenths.clamp(minimum, maximum);
        self.target_size_mb = mb_from_tenth_gb(position_tenths);
        self.target_size_text = format!("{:.1}", f64::from(position_tenths) / 10.0);
    }

    pub fn request(&self) -> Result<ExpandCRequest, ExpandCValidationError> {
        if self.loading || self.executing || !self.analysis.found || !self.analysis.can_expand {
            return Err(ExpandCValidationError::AnalysisUnavailable);
        }
        let target_gb = self
            .target_size_text
            .trim()
            .parse::<f64>()
            .map_err(|_| ExpandCValidationError::InvalidTarget)?;
        if !target_gb.is_finite() || target_gb <= 0.0 {
            return Err(ExpandCValidationError::InvalidTarget);
        }
        let target_size_mb = (target_gb * 1024.0).round() as u64;
        let minimum = self.min_target_mb();
        let maximum = self.analysis.max_size_mb;
        let requires_partition_move = target_size_mb > self.analysis.no_move_max_mb;
        // The nearest donor that reaches the target moves the least data.
        let donor = self
            .analysis
            .move_options
            .iter()
            .find(|option| requires_partition_move && option.reach_mb >= target_size_mb);
        if target_size_mb < minimum
            || target_size_mb > maximum
            || (requires_partition_move && donor.is_none())
        {
            return Err(ExpandCValidationError::OutsideRange {
                target_size_mb,
                minimum_mb: minimum,
                maximum_mb: maximum,
            });
        }
        Ok(ExpandCRequest {
            target_partition: 'C',
            expected_disk: None,
            expected_partition_number: None,
            target_size_mb,
            // Persist an explicit authenticated size. Legacy `0 = maximum` can include a raw
            // move after the layout changes and therefore is not used by this production path.
            use_maximum: false,
            requires_partition_move,
            borrow_from_left: false,
            donor_target_size_mb: 0,
            expected_donor_partition_number: donor.map_or(0, |donor| donor.partition_number),
            expected_donor_offset_bytes: donor.map_or(0, |donor| donor.offset_bytes),
            expected_donor_size_bytes: donor.map_or(0, |donor| donor.size_bytes),
            donor_drive_letter: donor.map(|donor| donor.drive_letter),
            expected_moved_partitions: donor.map_or_else(Vec::new, |donor| donor.moved_identity()),
            move_description: donor.map(|donor| donor.describe()).unwrap_or_default(),
            minimum_free_mb: 1024,
            analyzed_current_size_mb: self.analysis.current_size_mb,
            analyzed_max_size_mb: self.analysis.max_size_mb,
            analyzed_no_move_max_mb: self.analysis.no_move_max_mb,
            strict_analysis_snapshot: true,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpandCRequest {
    pub target_partition: char,
    pub expected_disk: Option<DiskFingerprint>,
    pub expected_partition_number: Option<u32>,
    pub target_size_mb: u64,
    /// The legacy PE configuration encodes "maximum available" as zero.  The execution
    /// controller, not this UI module, owns that compatibility conversion.
    pub use_maximum: bool,
    pub requires_partition_move: bool,
    /// Move/shrink the immediately preceding data partition and move this target left before
    /// extending it. This is only used by the paired divider-transfer workflow.
    pub borrow_from_left: bool,
    /// Exact final size for the adjacent donor in a divider-transfer request. Zero keeps the
    /// legacy "use only as much donor space as needed" expansion behaviour.
    pub donor_target_size_mb: u64,
    /// Identity of the data partition behind the target that a move plan relocates (shrinking it
    /// first when needed). All zero for a plain extension.
    pub expected_donor_partition_number: u32,
    pub expected_donor_offset_bytes: u64,
    pub expected_donor_size_bytes: u64,
    pub donor_drive_letter: Option<char>,
    /// Partitions between the target and the donor that move along (number, offset, size).
    pub expected_moved_partitions: Vec<(u32, u64, u64)>,
    /// Every partition the plan moves, for the warning and the confirmation.
    pub move_description: String,
    /// Free-space safety margin that must remain inside the expanded target volume.
    pub minimum_free_mb: u64,
    /// Analysis snapshot retained so the execution controller can reject a changed layout.
    pub analyzed_current_size_mb: u64,
    pub analyzed_max_size_mb: u64,
    pub analyzed_no_move_max_mb: u64,
    pub strict_analysis_snapshot: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExpandCValidationError {
    AnalysisUnavailable,
    InvalidTarget,
    OutsideRange {
        target_size_mb: u64,
        minimum_mb: u64,
        maximum_mb: u64,
    },
}

impl std::fmt::Display for ExpandCValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnalysisUnavailable => {
                formatter.write_str(&crate::tr!("尚未获得可用的 C 盘扩容分析结果"))
            }
            Self::InvalidTarget => formatter.write_str(&crate::tr!("请输入有效的目标大小")),
            Self::OutsideRange {
                minimum_mb,
                maximum_mb,
                ..
            } => write!(
                formatter,
                "{}",
                crate::tr!(
                    "目标大小必须在 {} GB 到 {} GB 之间",
                    format_gb_value(*minimum_mb),
                    format_gb_value(*maximum_mb)
                )
            ),
        }
    }
}

impl std::error::Error for ExpandCValidationError {}

impl ExpandCRequest {
    /// Returns true for plans this entry point cannot execute: left-donor divider transfers, or a
    /// size beyond the adjacent space without the pinned identity of the partition to move.
    pub fn requires_unsupported_raw_move(&self) -> bool {
        let beyond_adjacent = self.target_size_mb > self.analyzed_no_move_max_mb;
        self.borrow_from_left
            || self.donor_target_size_mb != 0
            || self.target_size_mb > self.analyzed_max_size_mb
            || (beyond_adjacent
                && (!self.requires_partition_move
                    || self.expected_donor_partition_number == 0
                    || self.expected_donor_offset_bytes == 0
                    || self.expected_donor_size_bytes == 0))
    }
}

fn tenth_gb(value_mb: u64) -> i32 {
    value_mb
        .saturating_mul(10)
        .saturating_add(512)
        .checked_div(1024)
        .unwrap_or(0)
        .min(i32::MAX as u64) as i32
}

fn mb_from_tenth_gb(position_tenths: i32) -> u64 {
    u64::try_from(position_tenths)
        .unwrap_or(0)
        .saturating_mul(1024)
        .saturating_add(5)
        / 10
}

fn format_gb_value(value_mb: u64) -> String {
    format!("{:.1}", value_mb as f64 / 1024.0)
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    // @item donor
    fn donor() -> crate::core::native_expand_c_controller::NativeExpandMoveDonor {
        crate::core::native_expand_c_controller::NativeExpandMoveDonor {
            partition_number: 4,
            offset_bytes: 200 * 1024 * 1024 * 1024,
            size_bytes: 300 * 1024 * 1024 * 1024,
            drive_letter: 'D',
            shrinkable_bytes: 40 * 1024 * 1024 * 1024,
            free_after_bytes: 0,
            moved_before: Vec::new(),
            reach_mb: 160 * 1024,
        }
    }

    // @item available
    fn available() -> ExpandCDialogState {
        let mut state = ExpandCDialogState::default();
        state.apply_analysis(ExpandCAnalysis {
            found: true,
            current_size_mb: 100 * 1024,
            used_mb: 70 * 1024,
            free_mb: 30 * 1024,
            no_move_max_mb: 120 * 1024,
            max_size_mb: 160 * 1024,
            can_expand: true,
            reason: String::new(),
            move_options: vec![donor()],
        });
        state
    }

    // @item default_stops_at_the_no_move_maximum
    #[test]
    fn default_stops_at_the_no_move_maximum() {
        let state = available();
        let request = state.request().unwrap();
        assert_eq!(request.target_size_mb, 120 * 1024);
        assert!(!request.use_maximum);
        assert!(!request.requires_partition_move);
        assert!(!request.requires_unsupported_raw_move());
    }

    // @item adjacent_space_does_not_claim_a_partition_move
    #[test]
    fn adjacent_space_does_not_claim_a_partition_move() {
        let mut state = available();
        state.target_size_text = "115.0".into();
        let request = state.request().unwrap();
        assert!(!request.use_maximum);
        assert!(!request.requires_partition_move);
    }

    // @item target_outside_the_analyzed_range_fails_closed
    #[test]
    fn target_outside_the_analyzed_range_fails_closed() {
        let mut state = available();
        state.target_size_text = "200.0".into();
        assert!(matches!(
            state.request(),
            Err(ExpandCValidationError::OutsideRange { .. })
        ));
    }

    // @item request_retains_analysis_snapshot_for_fresh_revalidation
    #[test]
    fn request_retains_analysis_snapshot_for_fresh_revalidation() {
        let state = available();
        let request = state.request().unwrap();
        assert_eq!(request.analyzed_current_size_mb, 100 * 1024);
        assert_eq!(request.analyzed_no_move_max_mb, 120 * 1024);
        assert_eq!(request.analyzed_max_size_mb, 160 * 1024);
    }

    // @item analysis_with_only_move_space_offers_the_pinned_move
    #[test]
    fn analysis_with_only_move_space_offers_the_pinned_move() {
        let mut state = ExpandCDialogState::default();
        state.apply_analysis(ExpandCAnalysis {
            found: true,
            current_size_mb: 100 * 1024,
            used_mb: 70 * 1024,
            free_mb: 30 * 1024,
            no_move_max_mb: 100 * 1024,
            max_size_mb: 160 * 1024,
            can_expand: true,
            reason: String::new(),
            move_options: vec![donor()],
        });
        assert!(state.analysis.can_expand);
        let request = state.request().unwrap();
        assert_eq!(request.target_size_mb, 160 * 1024);
        assert!(request.requires_partition_move);
        assert_eq!(request.expected_donor_partition_number, 4);
        assert_eq!(request.donor_drive_letter, Some('D'));
        assert!(!request.requires_unsupported_raw_move());
    }

    // @item move_range_without_a_donor_is_not_offered
    #[test]
    fn move_range_without_a_donor_is_not_offered() {
        let mut state = ExpandCDialogState::default();
        state.apply_analysis(ExpandCAnalysis {
            found: true,
            current_size_mb: 100 * 1024,
            used_mb: 70 * 1024,
            free_mb: 30 * 1024,
            no_move_max_mb: 100 * 1024,
            max_size_mb: 160 * 1024,
            can_expand: true,
            reason: String::new(),
            move_options: Vec::new(),
        });
        assert!(!state.analysis.can_expand);
        assert!(matches!(
            state.request(),
            Err(ExpandCValidationError::AnalysisUnavailable)
        ));
    }

    // @item move_request_without_donor_identity_is_unsupported
    #[test]
    fn move_request_without_donor_identity_is_unsupported() {
        let mut request = available().request().unwrap();
        request.target_size_mb = 150 * 1024;
        request.requires_partition_move = true;
        assert!(request.requires_unsupported_raw_move());
        request.expected_donor_partition_number = 4;
        request.expected_donor_offset_bytes = 1;
        request.expected_donor_size_bytes = 1;
        assert!(!request.requires_unsupported_raw_move());
        request.borrow_from_left = true;
        assert!(request.requires_unsupported_raw_move());
    }

    // @item slider_position_is_absolute_and_clamped_to_the_analyzed_range
    #[test]
    fn slider_position_is_absolute_and_clamped_to_the_analyzed_range() {
        let mut state = available();
        state.apply_slider_position(1_150);
        assert_eq!(state.target_size_text, "115.0");
        assert_eq!(state.target_size_mb, 115 * 1024);

        // A spurious/default zero notification must not collapse a 100 GB minimum to zero.
        state.apply_slider_position(0);
        assert_eq!(state.target_size_text, "100.0");
        assert_eq!(state.target_size_mb, 100 * 1024);

        state.apply_slider_position(1_200);
        let request = state.request().unwrap();
        assert!(!request.requires_partition_move);
        assert_eq!(request.expected_donor_partition_number, 0);

        state.apply_slider_position(99_999);
        assert_eq!(state.analysis.max_size_mb, 160 * 1024);
        assert_eq!(state.target_size_text, "160.0");
        assert_eq!(state.target_size_mb, state.analysis.max_size_mb);
        let request = state.request().unwrap();
        assert!(request.requires_partition_move);
        assert_eq!(request.expected_donor_size_bytes, donor().size_bytes);
        assert!(!request.requires_unsupported_raw_move());
    }

    // @item tenth_gb_mapping_is_monotonic_and_round_trips_every_slider_step
    #[test]
    fn tenth_gb_mapping_is_monotonic_and_round_trips_every_slider_step() {
        let mut previous_mb = 0;
        for position in 1_000..=1_600 {
            let megabytes = mb_from_tenth_gb(position);
            assert!(megabytes >= previous_mb);
            assert_eq!(tenth_gb(megabytes), position);
            previous_mb = megabytes;
        }
    }
}
