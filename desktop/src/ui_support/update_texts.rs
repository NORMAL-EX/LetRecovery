// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/update_dialog.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

use crate::core::app_update::{
    display_package_path, install_update, RollbackStatus, UpdateFailure, UpdateOffer, UpdatePhase,
    UpdateProgress, UpdateProgressSnapshot, UpdateSuccess,
};
use lr_core::update_manifest::{changelog_text_for_language, ChangelogText};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Controls::{PBM_SETPOS, PBM_SETRANGE32};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetClientRect, IsDialogMessageW, IsWindow, MoveWindow,
    MsgWaitForMultipleObjects, PeekMessageW, PostQuitMessage, SendMessageW, SetWindowTextW,
    TranslateMessage, MSG, PM_REMOVE, QS_ALLINPUT, WM_QUIT, WM_SETFONT,
};

/// Fewer lines keep the question short; the rest is summarised in one line.
const MAX_CHANGELOG_LINES: usize = 8;

pub(crate) fn changelog_text(offer: &UpdateOffer) -> String {
    let language = crate::utils::i18n::current_language();
    let mut lines: Vec<String> = offer
        .manifest
        .changelog
        .iter()
        .filter_map(|entry| changelog_text_for_language(entry, &language))
        .map(|text| match text {
            ChangelogText::Native(text) => text.to_owned(),
            ChangelogText::NeedsTraditionalConversion(text) => {
                lr_core::traditional_chinese::to_traditional_chinese(text)
            }
        })
        .map(|text| format!("• {text}"))
        .collect();
    if lines.is_empty() {
        return crate::tr!("本次更新没有提供更新日志。");
    }
    if lines.len() > MAX_CHANGELOG_LINES {
        let hidden = lines.len() - MAX_CHANGELOG_LINES;
        lines.truncate(MAX_CHANGELOG_LINES);
        lines.push(crate::tr!("……以及另外 {} 项改进", hidden));
    }
    lines.join("\r\n")
}

pub(crate) fn status_text(snapshot: &UpdateProgressSnapshot) -> String {
    use crate::utils::logger::LogManager;
    match snapshot.phase {
        UpdatePhase::Preparing => crate::tr!("正在检查本地文件…"),
        UpdatePhase::Downloading => crate::tr!(
            "正在下载更新文件：{} / {}",
            LogManager::format_size(snapshot.completed_bytes),
            LogManager::format_size(snapshot.total_bytes)
        ),
        UpdatePhase::BuildingImage => crate::tr!("正在更新安装环境…"),
        UpdatePhase::VerifyingImage => crate::tr!("正在校验安装环境…"),
        UpdatePhase::Applying => crate::tr!("正在替换程序文件，请勿关闭电源…"),
        UpdatePhase::Finished => crate::tr!("升级完成"),
    }
}
