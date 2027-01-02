// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 自动选择位置：下载的文件放哪里、软件装到哪里，以及给用户看的理由。
//!
//! 选盘规则在 [`lr_core::drive_choice`]（安装程序也用它），这里只把盘符变成具体的文件夹。用户自己指定过位置时不用这里的结果。
use std::path::{Path, PathBuf};

use lr_core::drive_choice::{self, Choice, DriveFacts, Purpose, Reason, StorageMedia};

/// `D:\…` → 'D'
fn letter_of(path: &Path) -> Option<char> {
    let mut chars = path.to_str()?.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    (letter.is_ascii_alphabetic() && chars.next() == Some(':')).then_some(letter)
}

/// 下载的文件放哪里。
///
/// `program` 是 LetRecovery 自己的目录，`previous` 是上次自动选的位置（还放得下就不换，免得文件散在几个盘里）。
/// 读不到磁盘信息时用程序目录下的 `downloads`。
pub fn downloads(
    drives: &[DriveFacts],
    program: &Path,
    previous: Option<&str>,
    size: u64,
) -> (PathBuf, Option<Choice>) {
    let purpose = Purpose::Downloads;
    let beside = program.join("downloads");
    if let Some(previous) = previous.map(Path::new) {
        if let Some(letter) = letter_of(previous) {
            if drive_choice::still_suitable(drives, letter, purpose, size) {
                let choice = drive_choice::describe(drives, letter, purpose, size);
                return (previous.to_path_buf(), choice);
            }
        }
    }
    let Some(choice) = drive_choice::choose(drives, purpose, size) else {
        return (beside, None);
    };
    let path = if letter_of(program) == Some(choice.drive.letter) {
        beside
    } else {
        PathBuf::from(format!("{}:\\LetRecovery\\downloads", choice.drive.letter))
    };
    (path, Some(choice))
}

/// 软件默认装到哪里；None = 用软件自己的默认位置（系统盘合适，或读不到磁盘信息）
pub fn software_root(drives: &[DriveFacts]) -> (Option<PathBuf>, Option<Choice>) {
    match drive_choice::choose(drives, Purpose::Software, 0) {
        Some(choice) if !choice.drive.system => (
            Some(PathBuf::from(format!(
                "{}:\\Program Files",
                choice.drive.letter
            ))),
            Some(choice),
        ),
        choice => (None, choice),
    }
}

/// 给用户看的理由：“D 盘是固态硬盘，还剩 320 GB。重装系统时不会被清掉。”
pub fn explain(choice: &Choice) -> String {
    let letter = choice.drive.letter;
    let free = next_ui::i18n::format_bytes(choice.drive.free);
    let mut parts = vec![match choice.drive.media {
        StorageMedia::SolidState => crate::tr!("{} 盘为固态硬盘，剩余 {}。", letter, free),
        StorageMedia::Rotational => crate::tr!("{} 盘为机械硬盘，剩余 {}。", letter, free),
        StorageMedia::Unknown => crate::tr!("{} 盘剩余 {}。", letter, free),
    }];
    if !choice.enough {
        parts.push(crate::tr!("空间不足，建议先清理。"));
        return parts.join("");
    }
    // 固态硬盘已经写在前面，“更快”不用再说一遍
    let reason = choice
        .reasons
        .iter()
        .copied()
        .find(|reason| *reason != Reason::Faster);
    match reason {
        Some(Reason::SurvivesReinstall) => parts.push(crate::tr!("重新安装系统时不会被清除。")),
        Some(Reason::MostSpace) => parts.push(crate::tr!("剩余空间最多。")),
        Some(Reason::SystemDriveRoomy) => parts.push(crate::tr!("系统盘空间充足。")),
        Some(Reason::SystemDriveTight) => parts.push(crate::tr!("系统盘剩余空间较少。")),
        Some(Reason::OnlyChoice | Reason::Faster) | None => {}
    }
    parts.join("")
}

/// 使用自动选好的位置之前：放在磁盘根目录下的文件夹带上权限，普通程序不能替换里面的安装包。
/// 失败时只记日志，后面建立下载目录时还会报错。
pub fn prepare(directory: &Path, program: &Path) {
    if directory.starts_with(program) {
        return;
    }
    // `D:` + `\` + 第一级文件夹
    let top: PathBuf = directory.components().take(3).collect();
    let result = match top.file_name().and_then(|name| name.to_str()) {
        Some("LetRecovery") => lr_core::program_directory::create(&top),
        Some("Program Files") => lr_core::program_directory::create_if_missing(&top),
        _ => Ok(()),
    };
    if let Err(error) = result {
        log::warn!("[LOCATION] 无法建立 {}: {error:#}", top.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use drive_choice::{StorageAttachment, GIB};

    fn drive(letter: char, media: StorageMedia, total: u64, free: u64) -> DriveFacts {
        DriveFacts {
            letter,
            file_system: "NTFS".into(),
            total: total * GIB,
            free: free * GIB,
            media,
            attachment: StorageAttachment::Internal,
            system: letter == 'C',
        }
    }

    #[test]
    fn downloads_go_next_to_the_program_when_its_drive_is_best() {
        let drives = [
            drive('C', StorageMedia::SolidState, 500, 300),
            drive('D', StorageMedia::SolidState, 500, 300),
        ];
        let (path, _) = downloads(&drives, Path::new(r"D:\LetRecovery"), None, 0);
        assert_eq!(path, Path::new(r"D:\LetRecovery").join("downloads"));
        let (path, choice) = downloads(&drives, Path::new(r"C:\Tools"), None, 0);
        assert_eq!(path, PathBuf::from(r"D:\LetRecovery\downloads"));
        assert!(choice.unwrap().reasons.contains(&Reason::SurvivesReinstall));
        // 读不到磁盘信息：和以前一样放在程序旁边
        let (path, choice) = downloads(&[], Path::new(r"C:\Tools"), None, 0);
        assert_eq!(path, Path::new(r"C:\Tools").join("downloads"));
        assert!(choice.is_none());
    }

    #[test]
    fn the_previous_place_is_kept_until_it_is_full() {
        let mut drives = vec![
            drive('C', StorageMedia::SolidState, 500, 300),
            drive('D', StorageMedia::Rotational, 1000, 100),
            drive('E', StorageMedia::SolidState, 1000, 900),
        ];
        let previous = r"D:\LetRecovery\downloads";
        let program = Path::new(r"C:\Tools");
        assert_eq!(
            downloads(&drives, program, Some(previous), 0).0,
            PathBuf::from(previous)
        );
        drives[1].free = 5 * GIB;
        assert_eq!(
            downloads(&drives, program, Some(previous), 0).0,
            PathBuf::from(r"E:\LetRecovery\downloads")
        );
    }

    #[test]
    fn software_uses_its_own_default_while_the_system_drive_is_roomy() {
        let roomy = [
            drive('C', StorageMedia::SolidState, 500, 300),
            drive('D', StorageMedia::Rotational, 1000, 900),
        ];
        assert_eq!(software_root(&roomy).0, None);
        let tight = [
            drive('C', StorageMedia::SolidState, 120, 12),
            drive('D', StorageMedia::Rotational, 1000, 900),
        ];
        assert_eq!(
            software_root(&tight).0,
            Some(PathBuf::from(r"D:\Program Files"))
        );
        assert_eq!(software_root(&[]).0, None);
    }

    #[test]
    fn explanations_name_the_drive_and_the_reason() {
        let drives = [
            drive('C', StorageMedia::SolidState, 500, 300),
            drive('D', StorageMedia::SolidState, 500, 320),
        ];
        let choice = drive_choice::choose(&drives, Purpose::Downloads, 0).unwrap();
        let text = explain(&choice);
        assert!(text.contains('D') && text.contains("320"), "{text}");
        let full = [drive('C', StorageMedia::Rotational, 100, 2)];
        let choice = drive_choice::choose(&full, Purpose::Software, 0).unwrap();
        assert!(!choice.enough);
        assert!(!explain(&choice).is_empty());
    }
}
