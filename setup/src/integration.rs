// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 与系统有关的部分：找到已经装好的版本、选默认位置、快捷方式、“已安装的应用”里的条目、重启时删除。
use std::path::{Path, PathBuf};

use lr_core::drive_choice::{self, Choice, DriveFacts, Purpose};

use crate::engine::{PROGRAM, UNINSTALLER};

const UNINSTALL_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LetRecovery";
/// 以前用 Inno Setup 做的安装程序留下的条目
const LEGACY_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{F0B9EACD-36A4-4D12-B07E-4D0CC87B4798}_is1";

/// 已经装好的版本
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Existing {
    pub directory: PathBuf,
    pub version: String,
}

#[cfg(windows)]
pub fn existing() -> Option<Existing> {
    use lr_core::registry::OfflineRegistry as Registry;
    let text = |key: &str, name: &str| {
        Registry::query_string_optional(key, name)
            .ok()
            .flatten()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    [UNINSTALL_KEY, LEGACY_KEY].iter().find_map(|key| {
        let directory = PathBuf::from(text(key, "InstallLocation")?);
        // 文件夹已经被删掉时，这条记录不算
        directory.join(PROGRAM).is_file().then(|| Existing {
            directory,
            version: text(key, "DisplayVersion").unwrap_or_default(),
        })
    })
}

#[cfg(not(windows))]
pub fn existing() -> Option<Existing> {
    None
}

fn program_files() -> PathBuf {
    std::env::var_os("ProgramW6432")
        .or_else(|| std::env::var_os("ProgramFiles"))
        .map_or_else(|| PathBuf::from(r"C:\Program Files"), PathBuf::from)
}

/// 在各盘里挑一个安装位置：优先选重装系统后还在的盘。没有别的合适的盘时装到 Program Files
pub fn default_directory(drives: &[DriveFacts], needed: u64) -> (PathBuf, Option<Choice>) {
    let choice = drive_choice::choose(drives, Purpose::Program, needed);
    let directory = match &choice {
        Some(choice) if !choice.drive.system => {
            PathBuf::from(format!("{}:\\LetRecovery", choice.drive.letter))
        }
        _ => program_files().join("LetRecovery"),
    };
    (directory, choice)
}

/// 检查用户选的位置，返回可以直接显示的说明
pub fn check_directory(directory: &Path, drives: &[DriveFacts], needed: u64) -> Result<(), String> {
    use next_ui::t;
    let text = directory.to_string_lossy();
    let mut chars = text.chars();
    let letter = chars.next().map(|c| c.to_ascii_uppercase());
    let rooted = letter.is_some_and(|c| c.is_ascii_alphabetic())
        && chars.next() == Some(':')
        && matches!(chars.next(), Some('\\' | '/'));
    if !rooted {
        return Err(t!("请选择本机磁盘上的文件夹。"));
    }
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from);
    if windows.is_some_and(|windows| {
        directory
            .to_string_lossy()
            .to_lowercase()
            .starts_with(&windows.to_string_lossy().to_lowercase())
    }) {
        return Err(t!("无法安装到 Windows 文件夹中。"));
    }
    // 还没读到磁盘信息时不拦，写文件时会报错
    let Some(drive) = drives.iter().find(|drive| Some(drive.letter) == letter) else {
        return if drives.is_empty() {
            Ok(())
        } else {
            Err(t!("此磁盘无法安装软件。"))
        };
    };
    if !["NTFS", "ReFS"]
        .iter()
        .any(|name| drive.file_system.eq_ignore_ascii_case(name))
    {
        return Err(t!(
            "此磁盘为 {} 格式，请选择 NTFS 格式的磁盘。",
            drive.file_system
        ));
    }
    if drive.free < needed {
        return Err(t!(
            "空间不足：需要 {}，{} 盘仅剩 {}。",
            next_ui::i18n::format_bytes(needed),
            drive.letter,
            next_ui::i18n::format_bytes(drive.free)
        ));
    }
    Ok(())
}

/// 建立安装目录。Program Files 里已经有合适的权限；别的位置要自己设好，普通程序不能替换里面的文件
pub fn create_directory(directory: &Path) -> anyhow::Result<()> {
    let protected = [
        std::env::var_os("ProgramW6432"),
        std::env::var_os("ProgramFiles"),
        std::env::var_os("ProgramFiles(x86)"),
    ]
    .into_iter()
    .flatten()
    .any(|root| directory.starts_with(PathBuf::from(root)));
    if protected {
        std::fs::create_dir_all(directory)?;
        Ok(())
    } else {
        lr_core::program_directory::create(directory)
    }
}

/// 要不要放桌面图标：第一次安装时放；更新时照现在的样子，不把用户删掉的又放回来
#[cfg(windows)]
pub fn wants_desktop_icon(updating: bool) -> bool {
    !updating || desktop_shortcut().exists()
}

#[cfg(not(windows))]
pub fn wants_desktop_icon(_: bool) -> bool {
    true
}

/// 装好以后的收尾：快捷方式、“已安装的应用”。返回没做成的事（不影响使用）
#[cfg(windows)]
pub fn register(directory: &Path, version: &str, bytes: u64, desktop_icon: bool) -> Vec<String> {
    let mut problems = Vec::new();
    let mut note = |what: &str, result: anyhow::Result<()>| {
        if let Err(error) = result {
            log::warn!("[SETUP] {what} 失败: {error:#}");
            problems.push(what.to_owned());
        }
    };
    remove_legacy(directory);
    let program = directory.join(PROGRAM);
    note(
        "start menu shortcut",
        lr_core::shortcut::create(&start_menu_shortcut(), &program, directory),
    );
    if desktop_icon {
        note(
            "desktop shortcut",
            lr_core::shortcut::create(&desktop_shortcut(), &program, directory),
        );
    }
    note("uninstall entry", write_entry(directory, version, bytes));
    problems
}

#[cfg(not(windows))]
pub fn register(_: &Path, _: &str, _: u64, _: bool) -> Vec<String> {
    Vec::new()
}

/// 卸载时撤掉快捷方式和“已安装的应用”里的条目
#[cfg(windows)]
pub fn unregister() {
    for shortcut in [start_menu_shortcut(), desktop_shortcut()] {
        let _ = std::fs::remove_file(shortcut);
    }
    if let Err(error) = lr_core::registry::OfflineRegistry::delete_key_verified(UNINSTALL_KEY) {
        log::warn!("[SETUP] 删除卸载条目失败: {error:#}");
    }
}

#[cfg(not(windows))]
pub fn unregister() {}

#[cfg(windows)]
fn write_entry(directory: &Path, version: &str, bytes: u64) -> anyhow::Result<()> {
    use lr_core::registry::OfflineRegistry as Registry;
    let uninstaller = directory.join(UNINSTALLER);
    let quoted = format!("\"{}\"", uninstaller.display());
    Registry::create_key(UNINSTALL_KEY)?;
    for (name, value) in [
        ("DisplayName", "LetRecovery".to_owned()),
        (
            "DisplayVersion",
            version.trim_start_matches(['v', 'V']).to_owned(),
        ),
        ("Publisher", "NORMAL-EX".to_owned()),
        ("DisplayIcon", directory.join(PROGRAM).display().to_string()),
        ("InstallLocation", directory.display().to_string()),
        ("UninstallString", quoted.clone()),
        ("QuietUninstallString", format!("{quoted} --silent")),
        ("URLInfoAbout", "https://letrecovery.net".to_owned()),
    ] {
        Registry::set_string(UNINSTALL_KEY, name, &value)?;
    }
    let kilobytes = u32::try_from(bytes / 1024).unwrap_or(u32::MAX);
    for (name, value) in [
        ("EstimatedSize", kilobytes),
        ("NoModify", 1),
        ("NoRepair", 1),
    ] {
        Registry::set_dword(UNINSTALL_KEY, name, value)?;
    }
    Ok(())
}

#[cfg(windows)]
fn start_menu() -> PathBuf {
    std::env::var_os("ProgramData")
        .map_or_else(|| PathBuf::from(r"C:\ProgramData"), PathBuf::from)
        .join(r"Microsoft\Windows\Start Menu\Programs")
}

#[cfg(windows)]
fn start_menu_shortcut() -> PathBuf {
    start_menu().join("LetRecovery.lnk")
}

#[cfg(windows)]
fn desktop_shortcut() -> PathBuf {
    std::env::var_os("PUBLIC")
        .map_or_else(|| PathBuf::from(r"C:\Users\Public"), PathBuf::from)
        .join(r"Desktop\LetRecovery.lnk")
}

/// 从旧的安装程序升级上来：撤掉它的卸载程序、开始菜单文件夹和卸载条目，不然“已安装的应用”里会有两个
#[cfg(windows)]
fn remove_legacy(directory: &Path) {
    use lr_core::registry::OfflineRegistry as Registry;
    if !Registry::key_exists(LEGACY_KEY).unwrap_or(false) {
        return;
    }
    for name in ["unins000.exe", "unins000.dat", "unins000.msg"] {
        let _ = std::fs::remove_file(directory.join(name));
    }
    let group = start_menu().join("LetRecovery");
    for name in ["LetRecovery.lnk", "卸载 LetRecovery.lnk"] {
        let _ = std::fs::remove_file(group.join(name));
    }
    let _ = std::fs::remove_dir(&group);
    if let Err(error) = Registry::delete_key_verified(LEGACY_KEY) {
        log::warn!("[SETUP] 删除旧的卸载条目失败: {error:#}");
    }
}

/// 现在删不掉的文件（正在使用）等重启时删除
#[cfg(windows)]
pub fn delete_on_restart(path: &Path) {
    platform::delete_on_restart(path);
}

#[cfg(not(windows))]
pub fn delete_on_restart(_: &Path) {}

/// 界面语言：跟随 Windows 的显示语言，没有译文的用英文
#[cfg(windows)]
pub fn language() -> &'static str {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY: no arguments; returns a LANGID.
    language_from_id(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(not(windows))]
pub fn language() -> &'static str {
    "zh-CN"
}

/// LANGID → 语言代码：低 10 位是主语言
#[cfg_attr(not(windows), allow(dead_code))]
fn language_from_id(id: u16) -> &'static str {
    match (id & 0x3FF, id) {
        // 台湾、香港、澳门
        (0x04, 0x0404 | 0x0C04 | 0x1404) => "zh-TW",
        (0x04, _) => "zh-CN",
        (0x11, _) => "ja-JP",
        (0x12, _) => "ko-KR",
        (0x0C, _) => "fr-FR",
        (0x07, _) => "de-DE",
        _ => "en-US",
    }
}

#[cfg(windows)]
mod platform {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_DELAY_UNTIL_REBOOT};

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    pub fn delete_on_restart(path: &Path) {
        let path_wide = wide(path);
        // SAFETY: `path_wide` is NUL-terminated; a null destination means "delete".
        let result = unsafe {
            MoveFileExW(
                PCWSTR(path_wide.as_ptr()),
                PCWSTR::null(),
                MOVEFILE_DELAY_UNTIL_REBOOT,
            )
        };
        if let Err(error) = result {
            log::warn!("[SETUP] 无法安排重启时删除 {}: {error}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use drive_choice::{StorageAttachment, StorageMedia, GIB};

    fn drive(letter: char, file_system: &str, free: u64) -> DriveFacts {
        DriveFacts {
            letter,
            file_system: file_system.into(),
            total: 500 * GIB,
            free: free * GIB,
            media: StorageMedia::SolidState,
            attachment: StorageAttachment::Internal,
            system: letter == 'C',
        }
    }

    #[test]
    fn the_default_place_survives_a_reinstall() {
        let drives = [drive('C', "NTFS", 300), drive('D', "NTFS", 200)];
        assert_eq!(
            default_directory(&drives, GIB).0,
            PathBuf::from(r"D:\LetRecovery")
        );
        assert!(default_directory(&drives[..1], GIB)
            .0
            .ends_with("LetRecovery"));
        assert!(default_directory(&[], GIB).0.ends_with("LetRecovery"));
    }

    #[test]
    fn unsuitable_places_are_explained() {
        let drives = [drive('D', "NTFS", 1), drive('E', "FAT32", 30)];
        let check = |path: &str, needed| check_directory(Path::new(path), &drives, needed);
        assert!(check(r"D:\LetRecovery", GIB / 2).is_ok());
        assert!(check(r"D:\LetRecovery", 2 * GIB).is_err());
        assert!(check(r"E:\LetRecovery", 1).is_err());
        assert!(check(r"F:\LetRecovery", 1).is_err());
        assert!(check(r"\\server\share", 1).is_err());
        assert!(check("LetRecovery", 1).is_err());
    }

    #[test]
    fn languages_follow_windows() {
        for (id, code) in [
            (0x0804, "zh-CN"),
            (0x0404, "zh-TW"),
            (0x0C04, "zh-TW"),
            (0x0409, "en-US"),
            (0x0809, "en-US"),
            (0x0411, "ja-JP"),
            (0x0407, "de-DE"),
            (0x080C, "fr-FR"),
            (0x0419, "en-US"),
        ] {
            assert_eq!(language_from_id(id), code, "{id:#06x}");
        }
    }
}
