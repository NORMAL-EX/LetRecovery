// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把排查问题要用的日志打成一个压缩包，方便附到反馈里。
//!
//! 装进去的有：程序日志、上次重装留下的安装日志、电脑配置和程序设置。写进去之前先去掉能认出人的内容：用户名、
//! 电脑名、邮箱、Wi-Fi 名称和密码、BitLocker 恢复密钥、产品密钥、账户 SID、MAC 地址。
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use super::zip::Zip;

/// 每个文件最多取最后这么多；最多装这么多个程序日志
const MAX_FILE: u64 = 4 << 20;
const MAX_LOGS: usize = 12;

/// 去掉能认出人的内容
pub struct Redactor {
    /// (原文, 换成什么)；长的先换
    words: Vec<(String, &'static str)>,
}

impl Redactor {
    pub fn current() -> Self {
        let variable = |name: &str| std::env::var(name).unwrap_or_default();
        Self::new(&variable("USERNAME"), &variable("COMPUTERNAME"))
    }

    fn new(user: &str, computer: &str) -> Self {
        let mut words: Vec<(String, &'static str)> = [(user, "<user>"), (computer, "<computer>")]
            .into_iter()
            // 太短的名字会误伤普通文字
            .filter(|(word, _)| word.chars().count() >= 3)
            .map(|(word, with)| (word.to_lowercase(), with))
            .collect();
        words.sort_by_key(|(word, _)| std::cmp::Reverse(word.len()));
        Self { words }
    }

    pub fn clean(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for line in text.split_inclusive('\n') {
            out.push_str(&self.clean_line(line));
        }
        out
    }

    fn clean_line(&self, line: &str) -> String {
        let mut line = line.to_owned();
        for (word, with) in &self.words {
            line = replace_word(&line, word, with);
        }
        line = after_key(&line);
        tokens(&line)
    }
}

/// 不分大小写地替换；只换 ASCII 大小写，其他文字照原样比较
fn replace_word(line: &str, word: &str, with: &str) -> String {
    let lower: String = line.chars().map(|c| c.to_ascii_lowercase()).collect();
    let word = word.to_ascii_lowercase();
    // ASCII 小写不改变长度，位置可以直接对应回原文
    let (mut out, mut from) = (String::new(), 0);
    while let Some(at) = lower[from..].find(&word) {
        out.push_str(&line[from..from + at]);
        out.push_str(with);
        from += at + word.len();
    }
    out.push_str(&line[from..]);
    out
}

/// “ssid=”“password:”这类字段后面的内容整段去掉
fn after_key(line: &str) -> String {
    const KEYS: [&str; 8] = [
        "ssid",
        "password",
        "passwd",
        "keymaterial",
        "token",
        "product_key",
        "productkey",
        "密码",
    ];
    let lower: String = line.chars().map(|c| c.to_ascii_lowercase()).collect();
    for key in KEYS {
        let Some(at) = lower.find(key) else { continue };
        let rest = &line[at + key.len()..];
        // 字段名后面隔几个符号就是值；普通句子里提到这个词的不动
        let gap = rest
            .char_indices()
            .take_while(|(_, c)| matches!(c, '"' | ' ' | '=' | ':' | '：' | '>'))
            .last()
            .map(|(index, c)| index + c.len_utf8())
            .unwrap_or(0);
        let separated = rest[..gap].contains(['=', ':', '：', '>']);
        if separated && gap < rest.trim_end().len() {
            let end = if line.ends_with('\n') { "\n" } else { "" };
            return format!("{}{}<removed>{end}", &line[..at + key.len()], &rest[..gap]);
        }
    }
    line.to_owned()
}

/// 逐段检查：密钥、SID、MAC、邮箱
fn tokens(line: &str) -> String {
    let is_part =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '@' | '.' | '_' | '+');
    let (mut out, mut token) = (String::new(), String::new());
    for c in line.chars().chain(Some('\0')) {
        if is_part(c) {
            token.push(c);
            continue;
        }
        if !token.is_empty() {
            // 句子末尾的标点不算在内
            let core = token.trim_end_matches(['.', ':', '-', '_', '+']);
            out.push_str(identify(core).unwrap_or(core));
            out.push_str(&token[core.len()..]);
            token.clear();
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

fn identify(token: &str) -> Option<&'static str> {
    let groups = |separator: char, count: usize, length: usize, ok: fn(char) -> bool| {
        let parts: Vec<&str> = token.split(separator).collect();
        parts.len() == count
            && parts
                .iter()
                .all(|part| part.len() == length && part.chars().all(ok))
    };
    if groups('-', 8, 6, |c| c.is_ascii_digit()) {
        return Some("<recovery-key>");
    }
    if groups('-', 5, 5, |c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        return Some("<product-key>");
    }
    if groups('-', 6, 2, |c| c.is_ascii_hexdigit()) || groups(':', 6, 2, |c| c.is_ascii_hexdigit())
    {
        return Some("<mac>");
    }
    if token.starts_with("S-1-5-21-") {
        return Some("<sid>");
    }
    let (name, host) = token.split_once('@')?;
    (!name.is_empty() && host.contains('.')).then_some("<email>")
}

/// 读文件的最后一段；程序正在写的日志也能读
fn tail(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    if length > MAX_FILE {
        file.seek(SeekFrom::Start(length - MAX_FILE))?;
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE).read_to_end(&mut bytes)?;
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    Ok(match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => lr_core::encoding::gbk_to_utf8(error.as_bytes()),
    })
}

/// 文件夹（含子文件夹）里的日志，新的在前
fn logs_in(folder: &Path) -> Vec<PathBuf> {
    let (mut found, mut folders) = (Vec::new(), vec![folder.to_path_buf()]);
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if metadata.is_dir() {
                folders.push(path);
            } else if [".log", ".json", ".txt"]
                .iter()
                .any(|end| name.ends_with(end))
            {
                found.push((metadata.modified().ok(), path));
            }
        }
    }
    found.sort_by(|a, b| b.cmp(a));
    found.into_iter().map(|(_, path)| path).collect()
}

/// 打包到 `target`。`summary` 是电脑配置，`settings` 是程序设置（JSON）；返回装了几个文件
pub fn write(
    target: &Path,
    program_logs: &Path,
    install_logs: &[PathBuf],
    summary: &str,
    settings: &str,
    redactor: &Redactor,
) -> Result<usize> {
    let file = File::create(target).with_context(|| format!("create {}", target.display()))?;
    let mut output = BufWriter::new(file);
    let mut zip = Zip::default();
    let mut count = 0;
    let mut add = |name: String, text: &str| -> Result<()> {
        zip.add_text(&mut output, &name, redactor.clean(text).as_bytes())?;
        count += 1;
        Ok(())
    };
    add("computer.txt".into(), summary)?;
    add("settings.json".into(), settings)?;
    let mut groups = vec![("program".to_owned(), program_logs.to_path_buf())];
    groups.extend(
        install_logs
            .iter()
            .enumerate()
            .map(|(index, folder)| (format!("install-{}", index + 1), folder.clone())),
    );
    for (group, folder) in groups {
        for path in logs_in(&folder).into_iter().take(MAX_LOGS) {
            let relative = path.strip_prefix(&folder).unwrap_or(&path);
            let name = relative.to_string_lossy().replace('\\', "/");
            match tail(&path) {
                Ok(text) => add(format!("{group}/{name}"), &text)?,
                Err(error) => log::warn!("[LOGS] 跳过 {}: {error:#}", path.display()),
            }
        }
    }
    zip.finish(&mut output, b"LetRecovery logs")?;
    if count <= 2 {
        bail!("no logs were found");
    }
    output
        .into_inner()
        .map_err(|error| error.into_error())?
        .sync_all()?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_details_are_removed() {
        let redactor = Redactor::new("Zhangsan", "ZHANG-PC");
        for (line, expected) in [
            (r"C:\Users\zhangsan\Desktop", r"C:\Users\<user>\Desktop"),
            ("host zhang-pc ready", "host <computer> ready"),
            ("SSID=\"Home 5G\" ok\n", "SSID=\"<removed>\n"),
            ("密码：abc123", "密码：<removed>"),
            ("mail a.b@example.com.", "mail <email>."),
            ("mail a.b@example.com sent", "mail <email> sent"),
            ("nic 00-1A-2B-3C-4D-5E up", "nic <mac> up"),
            ("sid S-1-5-21-1-2-3-1001 x", "sid <sid> x"),
            ("key AAAAA-BBBBB-CCCCC-DDDDD-12345", "key <product-key>"),
            (
                "id 000000-000011-000022-000033-000044-000055-000066-000077",
                "id <recovery-key>",
            ),
            // 普通内容不动
            (
                "[INFO] 2026-12-25 15:04:05 started",
                "[INFO] 2026-12-25 15:04:05 started",
            ),
            ("the password box is empty", "the password box is empty"),
            ("版本 v1.0.0 磁盘 0", "版本 v1.0.0 磁盘 0"),
        ] {
            assert_eq!(redactor.clean(line), expected);
        }
        // 太短的用户名不替换
        assert_eq!(Redactor::new("pc", "").clean("pc cpc"), "pc cpc");
    }

    #[test]
    fn the_bundle_holds_every_group() {
        let root = std::env::temp_dir().join(format!("lr-bundle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["log", "install/sub"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        std::fs::write(root.join("log/a.log"), "one").unwrap();
        std::fs::write(root.join("log/image.wim"), "skip").unwrap();
        std::fs::write(root.join("install/sub/b.log"), "two").unwrap();
        let target = root.join("out.zip");
        let redactor = Redactor::new("", "");
        let write =
            |install: &[PathBuf], logs: &Path| write(&target, logs, install, "pc", "{}", &redactor);
        assert_eq!(
            write(&[root.join("install")], &root.join("log")).unwrap(),
            4
        );
        let text = String::from_utf8_lossy(&std::fs::read(&target).unwrap()).into_owned();
        assert!(text.contains("program/a.log") && text.contains("install-1/sub/b.log"));
        assert!(!text.contains("image.wim"));
        assert!(write(&[], &root.join("missing")).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
