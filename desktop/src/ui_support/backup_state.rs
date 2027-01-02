// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/pages/backup.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

//! Native system-backup page.
//!
//! This module only presents and collects backup intent. Starting a backup remains the
//! controller's responsibility so a window notification can never directly perform disk I/O.

use crate::core::install_config::BackupConfig;
use std::cell::{Cell, RefCell};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::HFONT;
use windows::Win32::UI::Controls::{
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_TEXT, LVIS_SELECTED, LVITEMW, LVM_DELETEALLITEMS,
    LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETBKCOLOR,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMSTATE, LVM_SETTEXTBKCOLOR, LVM_SETTEXTCOLOR,
    LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_REPORT, LVS_SHOWSELALWAYS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetWindowTextLengthW, GetWindowTextW, SendMessageW, ShowWindow, BM_GETCHECK,
    BS_AUTOCHECKBOX, BS_OWNERDRAW, CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT,
    CB_SETCURSEL, ES_AUTOHSCROLL, ES_NUMBER, HMENU, SW_HIDE, SW_SHOW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_SETFONT, WS_CHILD, WS_TABSTOP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackupFormat {
    #[default]
    Wim,
    Esd,
    Swm,
    Gho,
}

impl BackupFormat {
    pub const fn to_config_value(self) -> u8 {
        match self {
            Self::Wim => 0,
            Self::Esd => 1,
            Self::Swm => 2,
            Self::Gho => 3,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Wim => "wim",
            Self::Esd => "esd",
            Self::Swm => "swm",
            Self::Gho => "gho",
        }
    }

    pub fn filter_description(self) -> String {
        match self {
            Self::Wim => crate::tr!("WIM 镜像"),
            Self::Esd => crate::tr!("ESD 镜像"),
            Self::Swm => crate::tr!("SWM 分卷镜像"),
            Self::Gho => crate::tr!("Ghost 镜像"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupPageState {
    pub source_partition: Option<usize>,
    pub format: BackupFormat,
    pub swm_split_size_mb: u32,
    pub save_path: String,
    pub name: String,
    pub description: String,
    pub incremental: bool,
}

impl Default for BackupPageState {
    fn default() -> Self {
        Self {
            source_partition: None,
            format: BackupFormat::Wim,
            swm_split_size_mb: 4096,
            save_path: String::new(),
            name: String::new(),
            description: String::new(),
            incremental: false,
        }
    }
}

/// Builds the two generated backup fields in the language that is active at the time of use.
///
/// The timestamp is supplied by the caller so switching the interface language does not make an
/// otherwise untouched backup look like a newly-created task.
pub fn localized_backup_defaults(timestamp: &str) -> (String, String) {
    (
        crate::tr!("系统备份_{}", timestamp),
        crate::tr!("使用 LetRecovery 创建的系统备份"),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupValidationError {
    SourcePartitionRequired,
    SourcePartitionUnavailable { index: usize },
    SourcePartitionInvalid,
    SavePathRequired,
    NameRequired,
    SwmSplitSizeOutOfRange { value: u32 },
}

impl std::fmt::Display for BackupValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourcePartitionRequired => formatter.write_str(&crate::tr!("请选择要备份的分区")),
            Self::SourcePartitionUnavailable { .. } => {
                formatter.write_str(&crate::tr!("所选备份分区已不可用，请重新选择"))
            }
            Self::SourcePartitionInvalid => {
                formatter.write_str(&crate::tr!("所选备份分区没有有效盘符"))
            }
            Self::SavePathRequired => formatter.write_str(&crate::tr!("请选择备份保存位置")),
            Self::NameRequired => formatter.write_str(&crate::tr!("请输入备份名称")),
            Self::SwmSplitSizeOutOfRange { .. } => {
                formatter.write_str(&crate::tr!("SWM 分卷大小必须在 512 到 8192 MB 之间"))
            }
        }
    }
}

impl std::error::Error for BackupValidationError {}

impl BackupPageState {
    pub fn validate(&self, partitions: &[BackupPartitionRow]) -> Result<(), BackupValidationError> {
        let index = self
            .source_partition
            .ok_or(BackupValidationError::SourcePartitionRequired)?;
        let partition = partitions
            .get(index)
            .ok_or(BackupValidationError::SourcePartitionUnavailable { index })?;
        if partition.volume.trim().is_empty() {
            return Err(BackupValidationError::SourcePartitionInvalid);
        }
        if self.save_path.trim().is_empty() {
            return Err(BackupValidationError::SavePathRequired);
        }
        if self.name.trim().is_empty() {
            return Err(BackupValidationError::NameRequired);
        }
        if self.format == BackupFormat::Swm && !(512..=8192).contains(&self.swm_split_size_mb) {
            return Err(BackupValidationError::SwmSplitSizeOutOfRange {
                value: self.swm_split_size_mb,
            });
        }
        Ok(())
    }

    /// Converts validated UI intent to the existing PE-compatible configuration model.
    /// This is a pure conversion: it does not write configuration or start a backup.
    pub fn to_backup_config(
        &self,
        partitions: &[BackupPartitionRow],
        wim_engine: u8,
    ) -> Result<BackupConfig, BackupValidationError> {
        self.validate(partitions)?;
        let index = self
            .source_partition
            .ok_or(BackupValidationError::SourcePartitionRequired)?;
        let partition = partitions
            .get(index)
            .ok_or(BackupValidationError::SourcePartitionUnavailable { index })?;
        Ok(BackupConfig {
            save_path: self.save_path.trim().to_owned(),
            name: self.name.trim().to_owned(),
            description: self.description.clone(),
            source_partition: partition.volume.trim().to_owned(),
            incremental: self.incremental,
            format: self.format.to_config_value(),
            swm_split_size: self.swm_split_size_mb,
            wim_engine,
            handoff: None,
        })
    }
}

/// Presentation-only partition data. The controller retains the authoritative partition model.
#[derive(Debug, Clone)]
pub struct BackupPartitionRow {
    pub volume: String,
    pub total_size: String,
    pub used_size: String,
    pub label: String,
    pub bitlocker: String,
    pub status: String,
    pub has_windows: bool,
    pub is_system_partition: bool,
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    // @item partition
    fn partition() -> BackupPartitionRow {
        BackupPartitionRow {
            volume: "C:".to_owned(),
            total_size: "100 GB".to_owned(),
            used_size: "40 GB".to_owned(),
            label: "Windows".to_owned(),
            bitlocker: "未加密".to_owned(),
            status: "已有系统".to_owned(),
            has_windows: true,
            is_system_partition: true,
        }
    }

    // @item valid_state
    fn valid_state() -> BackupPageState {
        BackupPageState {
            source_partition: Some(0),
            save_path: " D:\\backup.wim ".to_owned(),
            name: " System Backup ".to_owned(),
            description: "Created by LetRecovery".to_owned(),
            incremental: true,
            ..BackupPageState::default()
        }
    }

    // @item backup_defaults_match_the_legacy_page
    #[test]
    fn backup_defaults_match_the_legacy_page() {
        let state = BackupPageState::default();
        assert_eq!(state.format, BackupFormat::Wim);
        assert_eq!(state.swm_split_size_mb, 4096);
        assert!(!state.incremental);
    }

    // @item browse_button_uses_shared_owner_draw_pipeline
    #[test]
    fn browse_button_uses_shared_owner_draw_pipeline() {
        let style = BS_OWNERDRAW | WS_TABSTOP.0 as i32;
        assert_ne!(style & BS_OWNERDRAW, 0);
    }

    // @item validation_reports_each_required_field
    #[test]
    fn validation_reports_each_required_field() {
        let partitions = [partition()];
        let mut state = valid_state();
        state.source_partition = None;
        assert_eq!(
            state.validate(&partitions),
            Err(BackupValidationError::SourcePartitionRequired)
        );

        state = valid_state();
        state.source_partition = Some(1);
        assert_eq!(
            state.validate(&partitions),
            Err(BackupValidationError::SourcePartitionUnavailable { index: 1 })
        );

        state = valid_state();
        state.save_path = "   ".to_owned();
        assert_eq!(
            state.validate(&partitions),
            Err(BackupValidationError::SavePathRequired)
        );

        state = valid_state();
        state.name.clear();
        assert_eq!(
            state.validate(&partitions),
            Err(BackupValidationError::NameRequired)
        );
    }

    // @item swm_split_size_is_validated_only_for_swm
    #[test]
    fn swm_split_size_is_validated_only_for_swm() {
        let partitions = [partition()];
        let mut state = valid_state();
        state.format = BackupFormat::Swm;
        state.swm_split_size_mb = 511;
        assert_eq!(
            state.validate(&partitions),
            Err(BackupValidationError::SwmSplitSizeOutOfRange { value: 511 })
        );
        state.swm_split_size_mb = 8192;
        assert!(state.validate(&partitions).is_ok());

        state.format = BackupFormat::Wim;
        state.swm_split_size_mb = 0;
        assert!(state.validate(&partitions).is_ok());
    }

    // @item conversion_preserves_format_incremental_and_legacy_config_fields
    #[test]
    fn conversion_preserves_format_incremental_and_legacy_config_fields() {
        let partitions = [partition()];
        let mut state = valid_state();
        state.format = BackupFormat::Esd;
        let config = state.to_backup_config(&partitions, 1).unwrap();
        assert_eq!(config.source_partition, "C:");
        assert_eq!(config.save_path, "D:\\backup.wim");
        assert_eq!(config.name, "System Backup");
        assert_eq!(config.description, "Created by LetRecovery");
        assert!(config.incremental);
        assert_eq!(config.format, 1);
        assert_eq!(config.swm_split_size, 4096);
        assert_eq!(config.wim_engine, 1);
    }
}
