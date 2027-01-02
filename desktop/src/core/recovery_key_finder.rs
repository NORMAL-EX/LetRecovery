// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 帮用户找 BitLocker 恢复密钥文件。
//!
//! Windows 保存的恢复密钥是一个文本文件，名称类似“BitLocker 恢复密钥 XXXXXXXX-….TXT”，用户常常忘了放在哪里。
//! 这里在所有已经打开的盘（包括 U 盘）上找这样的文件，读出里面的 48 位密钥。密钥只交给解锁用，不写日志。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use lr_core::file_index::VolumeIndex;

/// 恢复密钥文件只有 1–2 KB；别的文本文件超过这个大小就不看
const MAX_BYTES: u64 = 256 * 1024;
/// 名称不像密钥文件的文本，每个盘最多看这么多个
const MAX_OTHERS: usize = 4000;

/// 文件里的一个恢复密钥
#[derive(Clone, PartialEq, Eq)]
pub struct FoundKey {
    /// `111111-222222-…`
    pub key: String,
    pub file: PathBuf,
}

/// 密钥不能出现在日志里：调试输出只有文件位置
impl std::fmt::Debug for FoundKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FoundKey")
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

/// 各语言 Windows 保存恢复密钥时用的文件名，以及用户改名后常见的写法
fn looks_like_key_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    [
        "bitlocker",
        "恢复密钥",
        "復原金鑰",
        "修復金鑰",
        "recovery key",
        "recoverykey",
        "回復キー",
        "복구 키",
        "clé de récupération",
        "wiederherstellungsschlüssel",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn is_text_name(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        ["txt", "text", "log", "md", "htm", "html", "csv", "ini"]
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// 名称看不出来的文本文件，只在用户平时放东西的地方找：桌面、文档、下载、网盘同步文件夹和磁盘根目录
fn in_usual_place(path: &str) -> bool {
    let lower = path.to_lowercase();
    let depth = lower.matches('\\').count();
    if depth <= 2 {
        return !lower.contains("\\windows\\") && !lower.contains("\\program files");
    }
    [
        "\\desktop\\",
        "\\documents\\",
        "\\downloads\\",
        "\\onedrive",
        "\\桌面\\",
        "\\文档\\",
        "\\下载\\",
    ]
    .iter()
    .any(|folder| lower.contains(folder))
}

/// 恢复密钥：8 组 6 位数字，每组都是 11 的倍数，商不超过 65535。普通的长数字几乎不可能碰巧满足
fn valid_key(groups: &[&str]) -> bool {
    groups.len() == 8
        && groups.iter().all(|group| {
            group.len() == 6
                && group
                    .parse::<u32>()
                    .is_ok_and(|value| value % 11 == 0 && value / 11 <= 0xFFFF)
        })
}

/// 文字里的全部恢复密钥，去掉重复的
pub fn keys_in(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let is_dash = |c: char| matches!(c, '-' | '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{FF0D}');
    for word in text.split(|c: char| !(c.is_ascii_digit() || is_dash(c))) {
        let mut groups: Vec<&str> = word
            .split(is_dash)
            .filter(|part| !part.is_empty())
            .collect();
        // 有人抄下来时不写横线
        if let [digits] = groups[..] {
            if digits.len() == 48 {
                groups = (0..8).map(|at| &digits[at * 6..at * 6 + 6]).collect();
            }
        }
        let key = groups.join("-");
        if valid_key(&groups) && !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// Windows 写的是 UTF-16；用户自己记的可能是 UTF-8 或 GBK
fn decode(bytes: &[u8]) -> String {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| read([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        // 没有标记的 UTF-16：英文和数字的高字节都是 0
        _ if bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0 => wide(bytes, u16::from_le_bytes),
        // 密钥只有数字和横线，编码猜错也不影响
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn read_keys(path: &Path) -> Vec<String> {
    let Ok(metadata) = std::fs::metadata(path) else {
        return Vec::new();
    };
    if metadata.len() > MAX_BYTES || super::image_finder::is_cloud_only(&metadata) {
        return Vec::new();
    }
    std::fs::read(path).map_or_else(|_| Vec::new(), |bytes| keys_in(&decode(&bytes)))
}

/// 在这些盘上找；`progress` 收到正在找的盘。名称明确的文件排在前面
pub fn find(
    drives: &[(char, usize)],
    cancel: &AtomicBool,
    progress: &(dyn Fn(char) + Sync),
) -> Vec<FoundKey> {
    // (名称是否明确, 密钥)
    let found: Mutex<Vec<(bool, FoundKey)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for (letter, threads) in drives.iter().copied() {
            let found = &found;
            scope.spawn(move || {
                progress(letter);
                let Some(index) =
                    VolumeIndex::read(letter, threads, &is_text_name, cancel, &|_| {})
                else {
                    return;
                };
                let mut others = 0;
                for at in index.files() {
                    if cancel.load(Ordering::Relaxed) {
                        return;
                    }
                    let clear = looks_like_key_file(index.name(at));
                    let Some(path) = index.path(at) else { continue };
                    if !clear {
                        if others >= MAX_OTHERS || !in_usual_place(&path) {
                            continue;
                        }
                        others += 1;
                    }
                    let file = PathBuf::from(path);
                    for key in read_keys(&file) {
                        let item = FoundKey {
                            key,
                            file: file.clone(),
                        };
                        found
                            .lock()
                            .unwrap_or_else(|error| error.into_inner())
                            .push((clear, item));
                    }
                }
            });
        }
    });
    let mut found = found
        .into_inner()
        .unwrap_or_else(|error| error.into_inner());
    found.sort_by_key(|(clear, _)| !clear);
    let mut out: Vec<FoundKey> = Vec::new();
    for (_, item) in found {
        // 同一个密钥常有几份副本
        if !out.iter().any(|known| known.key == item.key) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "000011-000022-110000-220000-330000-440000-550000-720885";

    #[test]
    fn keys_are_recognised_in_windows_files() {
        let text = format!(
            "BitLocker 驱动器加密恢复密钥 \r\n\r\n标识符:\r\n\r\n\t11111111-2222-3333-4444-555555555555\r\n\r\n恢复密钥:\r\n\r\n\t{KEY}\r\n"
        );
        assert_eq!(keys_in(&text), [KEY]);
        let mut wide = vec![0xFF, 0xFE];
        wide.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(keys_in(&decode(&wide)), [KEY]);
        assert_eq!(keys_in(&decode(&wide[2..])), [KEY]);
        assert_eq!(keys_in(&decode(text.as_bytes())), [KEY]);
        // 从网页复制时横线可能变成别的字符；重复的只算一次
        let copied = format!("{} {KEY}", KEY.replace('-', "\u{2013}"));
        assert_eq!(keys_in(&copied), [KEY]);
        assert_eq!(keys_in(&KEY.replace('-', "")), [KEY]);
    }

    #[test]
    fn other_numbers_are_not_keys() {
        // 最后一组不是 11 的倍数；商超过 65535；组数不对
        for text in [
            KEY.replace("720885", "720886"),
            KEY.replace("720885", "720896"),
            KEY.replace("-720885", ""),
            format!("{KEY}-000011"),
            "123456789012345678901234567890123456789012345678".to_owned(),
        ] {
            assert!(keys_in(&text).is_empty(), "{text}");
        }
    }

    #[test]
    fn likely_files_and_places() {
        for name in [
            "BitLocker 恢复密钥 ABCD.TXT",
            "bitlocker.txt",
            "BitLocker Recovery Key 1.TXT",
        ] {
            assert!(looks_like_key_file(name) && is_text_name(name), "{name}");
        }
        assert!(!looks_like_key_file("readme.txt"));
        assert!(!is_text_name("photo.jpg"));
        assert!(in_usual_place(r"E:\密码.txt"));
        assert!(in_usual_place(r"C:\Users\me\Desktop\工作\备忘.txt"));
        assert!(!in_usual_place(r"C:\Program Files\App\readme.txt"));
        assert!(!in_usual_place(r"C:\Windows\a.txt"));
    }

    #[test]
    fn debug_output_never_contains_the_key() {
        let found = FoundKey {
            key: KEY.to_owned(),
            file: PathBuf::from("a.txt"),
        };
        assert!(!format!("{found:?}").contains("000011"));
    }
}
