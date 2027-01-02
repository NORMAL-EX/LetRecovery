// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/welcome.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

//! 首次启动欢迎页：问候用户、选择使用模式（小白 / 正常 / 高级），同意用户协议后才进入主界面。
//!
//! 与程序里其它对话框一样使用 `DialogShell`：同一套标题、按钮、字体和深浅色主题。使用模式是
//! 一列可点击的卡片，只有选中的那一张有蓝色卡片包裹；复选框也由对话框按当前主题统一着色。用户协议不再塞进编辑框，勾选框后面的“《用户协议》”
//! 可以点击，打开一个单独的窗口显示全文。协议版本记录在 `config.json` 的 `accepted_terms_version`，协议
//! 更新时提高 [`crate::core::app_config::CURRENT_TERMS_VERSION`] 即可让所有用户重新确认。

use crate::core::app_config::UiMode;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontIndirectW, CreateSolidBrush, DeleteObject, FillRect, GetObjectW, InvalidateRect,
    SelectObject, SetTextColor, DT_END_ELLIPSIS, DT_NOPREFIX, DT_SINGLELINE, DT_WORDBREAK, HDC,
    HFONT, LOGFONTW,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES,
    INITCOMMONCONTROLSEX, ODS_FOCUS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::Shell::{
    DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetParent, LoadCursorW, MoveWindow, SendMessageW, SetCursor, BS_OWNERDRAW,
    IDC_HAND, WM_DRAWITEM, WM_GETFONT, WM_NCDESTROY, WS_TABSTOP, WS_VSCROLL,
};

/// 这些是电脑厂商、学校机房和系统镜像常见的默认账户名，不是用户自己的名字。
const GENERIC_USER_NAMES: &[&str] = &[
    "admin",
    "administrator",
    "administration",
    "adminstrator",
    "user",
    "users",
    "asus",
    "seewo",
    "owner",
    "guest",
    "default",
    "defaultuser",
    "test",
    "pc",
    "lenovo",
    "dell",
    "hp",
    "acer",
    "msi",
    "huawei",
    "honor",
    "xiaomi",
    "mechrevo",
    "thinkpad",
    "windows",
    "win",
    "system",
    "root",
    "student",
    "teacher",
    "sysprep",
    "学生",
    "老师",
    "教师",
    "用户",
    "管理员",
    "电脑",
];

/// 账户名是不是用户自己的名字。默认账户名、机器名式的名字和纯数字都按“没有用户名”处理。
pub fn is_personal_name(name: &str) -> bool {
    let name = name.trim();
    let lower = name.to_lowercase();
    let base = lower.trim_end_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '_');
    !name.is_empty()
        && name.chars().count() <= 24
        && name.chars().any(char::is_alphabetic)
        && !GENERIC_USER_NAMES.contains(&base)
        && !["desktop-", "laptop-", "win-", "pc-", "user-"]
            .iter()
            .any(|prefix| lower.starts_with(prefix))
}

pub fn greeting(user_name: Option<&str>) -> String {
    match user_name
        .map(str::trim)
        .filter(|name| is_personal_name(name))
    {
        Some(name) => crate::tr!("{}，欢迎使用 LetRecovery", name),
        None => crate::tr!("欢迎使用 LetRecovery"),
    }
}

/// 用户协议原文来自仓库根目录的 USER_TERMS.md，编译进程序，避免发布包缺文件时无法显示。
pub(crate) fn terms_text() -> String {
    let language = crate::utils::i18n::current_language();
    let source = terms_source(&language);
    let mut text = String::new();
    for line in source.lines() {
        let heading = line.trim_start().starts_with('#');
        let line = line.trim_start_matches('#').trim_start_matches('>').trim();
        if heading && !text.is_empty() {
            text.push_str("\r\n");
        }
        text.push_str(&line.replace("**", ""));
        text.push_str("\r\n");
    }
    text.trim_end().to_string()
}

/// 匿名统计一节的英文（USER_TERMS.md 里这一节只有中文）
const STATS_EN: &str = "## Anonymous Statistics and Error Reports\n\nAfter a successful installation, LetRecovery sends one anonymous installation count (software version, installation method and environment); when an operation fails it sends an error report (the cause and a summary of the computer environment). Neither contains your files, accounts or passwords, and you can turn them off at any time on the About page.";

/// 按界面语言选用户协议：简体 / 繁体中文用中文一节（繁体由简体转换），英语用英文一节，
/// 德语、法语、日语、韩语用仓库根目录的 USER_TERMS.<语言>.md（译文，开头注明以中文、英文版为准）
fn terms_source(language: &str) -> String {
    const ORIGINAL: &str = include_str!("../../../USER_TERMS.md");
    let section = |name: &str| -> String {
        let start = ORIGINAL.find(&format!("\n## {name}\n"));
        let Some(start) = start else {
            return String::new();
        };
        let body = &ORIGINAL[start + 1..];
        let end = body[3..].find("\n## ").map(|i| i + 3).unwrap_or(body.len());
        body[..end].to_string()
    };
    match language {
        "de-DE" => include_str!("../../../USER_TERMS.de-DE.md").to_string(),
        "fr-FR" => include_str!("../../../USER_TERMS.fr-FR.md").to_string(),
        "ja-JP" => include_str!("../../../USER_TERMS.ja-JP.md").to_string(),
        "ko-KR" => include_str!("../../../USER_TERMS.ko-KR.md").to_string(),
        lang if lang.starts_with("zh") => {
            let zh = format!(
                "{}\n{}",
                section("中文").replacen("## 中文", "# LetRecovery 附加使用与分发条款", 1),
                section("匿名统计与错误报告")
            );
            if lang == "zh-CN" || lang == "zh-SG" {
                zh
            } else {
                lr_core::traditional_chinese::to_traditional_chinese(&zh)
            }
        }
        _ => {
            let intro_end = ORIGINAL.find("\n## ").unwrap_or(ORIGINAL.len());
            format!(
                "{}\n{}\n{}",
                &ORIGINAL[..intro_end],
                section("English").replacen("## English\n", "", 1),
                STATS_EN
            )
        }
    }
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    /// 协议按标题切分：新增的一节不能在某种语言里丢掉
    #[test]
    fn every_language_says_what_is_never_licensed() {
        for (language, heading) in [
            ("zh-CN", "### 不定制、不授权的功能"),
            ("en-US", "### Features We Do Not Customize or License"),
            (
                "de-DE",
                "## Funktionen, die wir weder anpassen noch lizenzieren",
            ),
            (
                "fr-FR",
                "## Fonctions que nous ne personnalisons ni n’autorisons",
            ),
            ("ja-JP", "## カスタマイズも許可もしない機能"),
            ("ko-KR", "## 맞춤 제작하거나 허가하지 않는 기능"),
        ] {
            let text = terms_source(language).replace("\r\n", "\n");
            let start = text
                .find(&format!("\n{heading}\n"))
                .unwrap_or_else(|| panic!("{language}"));
            let body = &text[start + 1 + heading.len()..];
            let section = &body[..body.find("\n#").unwrap_or(body.len())];
            assert_eq!(section.matches("\n- ").count(), 3, "{language}");
            assert!(section.contains("KMS"), "{language}");
        }
    }

    // @item default_account_names_are_not_used_in_the_greeting
    #[test]
    fn default_account_names_are_not_used_in_the_greeting() {
        for name in [
            "admin",
            "Administrator",
            "administration",
            "USER",
            "user01",
            "asus",
            "seewo",
            "DESKTOP-8F2K1Q",
            "123",
            "",
        ] {
            assert!(!is_personal_name(name), "{name}");
        }
        for name in ["小明", "Alice", "zhang_san"] {
            assert!(is_personal_name(name), "{name}");
        }
    }
}
