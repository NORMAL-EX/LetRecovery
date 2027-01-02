// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/layout.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

//! Shared responsive layout primitives for the native Win32 frontend.
//!
//! This module deliberately owns measurements and geometry only.  It never creates controls or
//! performs business actions, so tool dialogs can share one spacing and text-measurement contract
//! without becoming coupled to each other's state.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    DrawTextW, GetDC, ReleaseDC, SelectObject, DT_CALCRECT, DT_NOPREFIX, DT_SINGLELINE,
    DT_WORDBREAK, HFONT,
};

/// A capacity given in MB, for display: below 1 GB in whole MB (a 16 MB MSR partition used to read
/// "0.0 GB"), from 1 GB on in GB with one decimal.
pub fn format_capacity_mb(value_mb: u64) -> String {
    if value_mb < 1024 {
        format!("{value_mb} MB")
    } else {
        format!("{:.1} GB", value_mb as f64 / 1024.0)
    }
}

/// The same for a capacity given in GB.
pub fn format_capacity_gb(value_gb: f64) -> String {
    let value_gb = value_gb.max(0.0);
    if value_gb < 1.0 {
        format!("{:.0} MB", value_gb * 1024.0)
    } else {
        format!("{value_gb:.1} GB")
    }
}
