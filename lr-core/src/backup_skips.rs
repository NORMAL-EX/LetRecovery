// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 备份时打不开、只好跳过的文件。
//!
//! 一个文件坏了或者被占用，不该让整个备份失败；但是少了哪些文件必须告诉用户。捕获镜像时记在这里，
//! 备份流程结束时取走：写进日志，在备份旁边放一份清单，并在结果里说明。
//! 同一时间只会有一个备份在跑，所以放一份就够。

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// 一次最多跳过多少个。再多就不是个别文件的问题，是磁盘或权限有毛病，应当停下
pub const MAX_SKIPPED: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedFile {
    /// 从卷的根目录开始的路径，如 `\Users\a\b.txt`
    pub path: String,
    /// 系统说的原因
    pub reason: String,
}

static SKIPPED: Mutex<Vec<SkippedFile>> = Mutex::new(Vec::new());

fn list() -> MutexGuard<'static, Vec<SkippedFile>> {
    SKIPPED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 开始一次新的捕获
pub fn clear() {
    list().clear();
}

/// 取走这次跳过的文件
pub fn take() -> Vec<SkippedFile> {
    std::mem::take(&mut *list())
}

/// 决定一个打不开的文件能不能跳过；能的话记下来。`code` 是 wimlib 的错误码
pub(crate) fn skip(path: &str, is_dir: bool, code: i32, reason: &str) -> bool {
    let mut skipped = list();
    if !may_skip(path, is_dir, code, skipped.len()) {
        return false;
    }
    log::warn!("[备份] 打不开，已跳过：{path}（{reason}，错误码 {code}）");
    skipped.push(SkippedFile {
        path: path.to_owned(),
        reason: reason.to_owned(),
    });
    true
}

/// 打不开、读不了、属性或重解析点有毛病的可以跳过。
///
/// 少了会让备份没有意义的不行：整个顶层文件夹，还有注册表文件（没有它们，恢复以后启动不了）。
fn may_skip(path: &str, is_dir: bool, code: i32, already: usize) -> bool {
    // wimlib.h：INVALID_REPARSE_DATA、OPEN、OPENDIR、READ、READLINK、STAT、UNSUPPORTED_FILE
    if !matches!(code, 27 | 47 | 48 | 50 | 51 | 63 | 69) || already >= MAX_SKIPPED {
        return false;
    }
    let parts: Vec<String> = path
        .split('\\')
        .filter(|part| !part.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    match parts.as_slice() {
        [] => false,
        [_] => !is_dir,
        [windows, system32] if windows == "windows" && system32 == "system32" => false,
        [windows, system32, config, rest @ ..]
            if windows == "windows" && system32 == "system32" && config == "config" =>
        {
            // 只有这几个是启动要用的；同一个文件夹里的日志、备份少了没关系
            match rest {
                [] => false,
                [hive] => !matches!(
                    hive.as_str(),
                    "system" | "software" | "sam" | "security" | "default"
                ),
                _ => true,
            }
        }
        _ => true,
    }
}

/// 去掉源卷的前缀，只留从根目录开始的路径。认不出来时原样返回
pub(crate) fn relative(source: &str, path: &str) -> String {
    let plain = |text: &str| {
        text.strip_prefix(r"\\?\")
            .or_else(|| text.strip_prefix(r"\??\"))
            .unwrap_or(text)
            .to_owned()
    };
    let root = plain(source);
    let root = root.trim_end_matches('\\');
    let full = plain(path);
    match full.get(..root.len()) {
        Some(head) if head.eq_ignore_ascii_case(root) => full[root.len()..].to_owned(),
        _ => full,
    }
}

/// 在备份旁边写一份清单，返回它的位置。`heading` 写在最前面
pub fn save_list(backup: &Path, heading: &str, skipped: &[SkippedFile]) -> io::Result<PathBuf> {
    let name = backup
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "backup".to_owned());
    let path = backup.with_file_name(format!("{name}-skipped.txt"));
    // 让老版本的记事本也认得出是 UTF-8
    let mut text = String::from('\u{feff}');
    text.push_str(heading);
    text.push_str("\r\n\r\n");
    for file in skipped {
        text.push_str(&format!("{}\r\n    {}\r\n", file.path, file.reason));
    }
    std::fs::write(&path, text)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_shown_from_the_root_of_the_volume() {
        let volume = r"\\?\Volume{90b9cdce-1125-42b3-9f29-37c260513392}\";
        let file = r"\\?\Volume{90b9cdce-1125-42b3-9f29-37c260513392}\Users\张三\a.txt";
        assert_eq!(relative(volume, file), r"\Users\张三\a.txt");
        assert_eq!(relative(r"C:\", r"\\?\c:\Windows"), r"\Windows");
        assert_eq!(relative(r"C:\", r"\??\C:\"), r"\");
        assert_eq!(relative(r"C:\", r"D:\a"), r"D:\a");
        // 前缀正好断在汉字中间时不能出错
        assert_eq!(relative(r"C:\ab", r"C:\张"), r"C:\张");
    }

    /// 个别文件可以跳过，少了会让备份没有意义的不行
    #[test]
    fn only_harmless_files_are_skipped() {
        assert!(may_skip(r"\Users\a\b.txt", false, 47, 0));
        assert!(may_skip(r"\Users\a\folder", true, 48, 0));
        assert!(may_skip(r"\leftover.log", false, 47, 0));
        assert!(may_skip(r"\Windows\System32\config\BBI.LOG1", false, 47, 0));
        assert!(!may_skip(r"\Windows", true, 48, 0));
        assert!(!may_skip(r"\", true, 47, 0));
        assert!(!may_skip(r"\Windows\System32", true, 48, 0));
        assert!(!may_skip(r"\Windows\System32\config", true, 48, 0));
        assert!(!may_skip(r"\Windows\System32\config\SYSTEM", false, 47, 0));
        // 内存不足、卷被锁定这些不是某个文件的问题
        assert!(!may_skip(r"\a", false, 39, 0));
        assert!(!may_skip(r"\a", false, 82, 0));
        assert!(!may_skip(r"\a", false, 47, MAX_SKIPPED));
    }

    #[test]
    fn the_list_sits_next_to_the_backup() {
        let folder = std::env::temp_dir().join(format!("lr-skips-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let skipped = [SkippedFile {
            path: r"\Users\a\b.txt".into(),
            reason: "文件或目录损坏且无法读取。".into(),
        }];
        let path = save_list(&folder.join("我的系统.wim"), "没有备份的文件：", &skipped).unwrap();
        assert_eq!(path.file_name().unwrap(), "我的系统-skipped.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(r"\Users\a\b.txt") && text.contains("损坏"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
