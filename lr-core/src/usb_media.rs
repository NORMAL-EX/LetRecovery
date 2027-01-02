// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 启动 U 盘上两端约定的位置：桌面端制作时写好，PE 端从 U 盘启动时据此找到要打开的程序。
use std::path::{Path, PathBuf};

/// U 盘上放程序的文件夹
pub const PROGRAM_FOLDER: &str = "LetRecovery";
/// 这个文件说明它是 LetRecovery 制作的启动 U 盘
pub const MARKER: &str = "usb-media.txt";
const PROGRAM: &str = "LetRecovery.exe";

/// `root` 是不是启动 U 盘；是的话返回上面的程序
fn program_on(root: &Path) -> Option<PathBuf> {
    let folder = root.join(PROGRAM_FOLDER);
    let program = folder.join(PROGRAM);
    let complete = folder.join(MARKER).is_file()
        && program.is_file()
        && root.join("sources").join("boot.wim").is_file();
    complete.then_some(program)
}

/// 逐个盘找启动 U 盘
pub fn find_program() -> Option<PathBuf> {
    ('A'..='Z').find_map(|letter| program_on(Path::new(&format!("{letter}:\\"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_complete_drive_counts() {
        let root = std::env::temp_dir().join(format!("lr-usb-media-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["LetRecovery", "sources"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("LetRecovery/LetRecovery.exe"), b"MZ").unwrap();
        std::fs::write(root.join("sources/boot.wim"), b"x").unwrap();
        // 没有标记：可能只是有人把程序放在了安装盘里
        assert_eq!(program_on(&root), None);
        std::fs::write(root.join("LetRecovery").join(MARKER), b"1").unwrap();
        assert!(program_on(&root).is_some());
        std::fs::remove_dir_all(root).unwrap();
    }
}
