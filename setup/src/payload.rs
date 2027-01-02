// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 安装内容：跟在安装程序后面的一个 ZIP（由 `installer/build-installer.ps1` 生成）。
//!
//! ZIP 里有 `setup.json`（文件清单与 SHA-256）和 `app/` 下的全部文件。只支持“存储”和 Deflate 两种方式，不支持 ZIP64。
//! 靠结尾的注释认出自己的内容，所以给安装程序签名（签名追加在文件末尾）以后也能找到。
//! 清单里的路径都要通过 [`safe_path`]，写出的每个文件都按清单核对大小和 SHA-256。
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{anyhow, bail, Context, Result};
use lr_core::update_manifest::{UpdateManifest, RELEASE_MANIFEST_PATH};
use serde::Deserialize;

/// ZIP 结尾的注释
pub const COMMENT: &[u8] = b"LetRecovery setup payload v1";
const MANIFEST: &str = "setup.json";
const PREFIX: &str = "app/";
const SCHEMA: u32 = 1;

const END_SIGNATURE: u32 = 0x0605_4B50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4B50;
const LOCAL_SIGNATURE: u32 = 0x0403_4B50;
const END_LENGTH: usize = 22;
/// 从文件末尾往前找多远：签名一般只有十几 KB
const SEARCH: u64 = 1 << 20;
const MAX_CENTRAL_BYTES: u64 = 16 << 20;
const MAX_MANIFEST_BYTES: u64 = 8 << 20;

#[derive(Clone, Debug, Deserialize)]
pub struct PackageFile {
    /// 相对路径，用 `/` 分隔
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Manifest {
    schema: u32,
    /// 显示的版本，如 `v1.0.0.1`
    pub version: String,
    pub files: Vec<PackageFile>,
}

struct Entry {
    /// 本地文件头在安装程序里的位置
    header: u64,
    compressed: u64,
    size: u64,
    method: u16,
}

pub struct Payload {
    file: PathBuf,
    entries: HashMap<String, Entry>,
    pub manifest: Manifest,
    /// 前面安装程序本体的长度；卸载程序就是这一段
    pub program_length: u64,
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16> {
    let slice = bytes
        .get(at..at + 2)
        .ok_or_else(|| anyhow!("ZIP 结构不完整"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32> {
    let slice = bytes
        .get(at..at + 4)
        .ok_or_else(|| anyhow!("ZIP 结构不完整"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

impl Payload {
    /// 打开 `file` 后面带的安装内容；没有带（就是卸载程序）时返回 None
    pub fn open(file: &Path) -> Result<Option<Payload>> {
        let mut source = File::open(file).with_context(|| format!("打开 {}", file.display()))?;
        let length = source.metadata()?.len();
        let start = length.saturating_sub(SEARCH);
        source.seek(SeekFrom::Start(start))?;
        let mut tail = Vec::new();
        Read::by_ref(&mut source)
            .take(SEARCH)
            .read_to_end(&mut tail)?;
        let Some(at) = find_end(&tail) else {
            return Ok(None);
        };
        let count = u16_at(&tail, at + 10)?;
        let central_length = u64::from(u32_at(&tail, at + 12)?);
        let central_offset = u64::from(u32_at(&tail, at + 16)?);
        if count == u16::MAX || central_offset == u64::from(u32::MAX) {
            bail!("安装内容超过 4 GB，不支持");
        }
        if central_length > MAX_CENTRAL_BYTES {
            bail!("安装内容的目录过大");
        }
        // 偏移量从 ZIP 开头算起；ZIP 前面是安装程序本体
        let end = start + at as u64;
        let program_length = end
            .checked_sub(central_length)
            .and_then(|value| value.checked_sub(central_offset))
            .ok_or_else(|| anyhow!("安装内容的位置不对"))?;
        source.seek(SeekFrom::Start(program_length + central_offset))?;
        let mut central = vec![0; central_length as usize];
        source.read_exact(&mut central)?;
        let entries = read_central(&central, usize::from(count), program_length)?;

        let mut payload = Payload {
            file: file.to_path_buf(),
            entries,
            manifest: Manifest {
                schema: SCHEMA,
                version: String::new(),
                files: Vec::new(),
            },
            program_length,
        };
        let mut text = Vec::new();
        payload
            .reader(MANIFEST)?
            .take(MAX_MANIFEST_BYTES)
            .read_to_end(&mut text)?;
        let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&text);
        payload.manifest = serde_json::from_slice(text).context("setup.json 无效")?;
        payload.check()?;
        Ok(Some(payload))
    }

    /// 清单与 ZIP 里的文件一一对应，路径都安全
    fn check(&self) -> Result<()> {
        if self.manifest.schema != SCHEMA {
            bail!("不认识的安装内容版本 {}", self.manifest.schema);
        }
        if self.manifest.files.is_empty() {
            bail!("安装内容是空的");
        }
        let mut seen = HashSet::new();
        for file in &self.manifest.files {
            if safe_path(&file.path).is_none() {
                bail!("不安全的路径: {}", file.path);
            }
            if !seen.insert(file.path.to_lowercase()) {
                bail!("重复的文件: {}", file.path);
            }
            let entry = self
                .entries
                .get(&format!("{PREFIX}{}", file.path))
                .ok_or_else(|| anyhow!("安装内容里没有 {}", file.path))?;
            if entry.size != file.size {
                bail!("{} 的大小与清单不同", file.path);
            }
        }
        Ok(())
    }

    /// 演示界面用：只有版本和大小，没有真正的内容
    pub fn sample() -> Payload {
        Payload {
            file: PathBuf::new(),
            entries: HashMap::new(),
            manifest: Manifest {
                schema: SCHEMA,
                version: concat!("v", env!("SETUP_VERSION")).to_owned(),
                files: vec![PackageFile {
                    path: "LetRecovery.exe".to_owned(),
                    size: 780 << 20,
                    sha256: String::new(),
                }],
            },
            program_length: 12 << 20,
        }
    }

    /// 全部文件的总大小
    pub fn total_bytes(&self) -> u64 {
        self.manifest.files.iter().map(|file| file.size).sum()
    }

    fn reader(&self, name: &str) -> Result<Box<dyn Read>> {
        let entry = self
            .entries
            .get(name)
            .ok_or_else(|| anyhow!("安装内容里没有 {name}"))?;
        let mut file = File::open(&self.file)?;
        file.seek(SeekFrom::Start(entry.header))?;
        let mut header = [0; 30];
        file.read_exact(&mut header)?;
        if u32_at(&header, 0)? != LOCAL_SIGNATURE {
            bail!("{name} 的文件头不对");
        }
        let skip = i64::from(u16_at(&header, 26)?) + i64::from(u16_at(&header, 28)?);
        file.seek(SeekFrom::Current(skip))?;
        let data = BufReader::with_capacity(1 << 18, file.take(entry.compressed));
        match entry.method {
            0 => Ok(Box::new(data)),
            8 => Ok(Box::new(flate2::bufread::DeflateDecoder::new(data))),
            method => bail!("{name} 使用了不支持的压缩方式 {method}"),
        }
    }

    /// 包里 LetRecovery 自己的发布清单，有构建时间。自己临时打的包里可能没有
    pub fn release(&self) -> Option<UpdateManifest> {
        let mut bytes = Vec::new();
        self.reader(&format!("{PREFIX}{RELEASE_MANIFEST_PATH}"))
            .ok()?
            .take(MAX_MANIFEST_BYTES)
            .read_to_end(&mut bytes)
            .ok()?;
        UpdateManifest::parse(&bytes).ok()
    }

    /// 写出一个文件并核对；`on_bytes` 收到这次写了多少字节。取消时返回 Ok(false)
    pub fn copy(
        &self,
        file: &PackageFile,
        output: &mut dyn Write,
        cancel: &AtomicBool,
        on_bytes: &mut dyn FnMut(u64),
    ) -> Result<bool> {
        let mut source = self.reader(&format!("{PREFIX}{}", file.path))?;
        let mut hash = lr_core::hash::Sha256Stream::new();
        let mut buffer = vec![0; 1 << 18];
        let mut written = 0_u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }
            let count = source
                .read(&mut buffer)
                .with_context(|| format!("解压 {}", file.path))?;
            if count == 0 {
                break;
            }
            written += count as u64;
            if written > file.size {
                bail!("{} 大于清单中的大小", file.path);
            }
            hash.update(&buffer[..count]);
            output.write_all(&buffer[..count])?;
            on_bytes(count as u64);
        }
        if written != file.size || !hash.finish_hex().eq_ignore_ascii_case(&file.sha256) {
            bail!("{} 已损坏", file.path);
        }
        Ok(true)
    }

    /// 安装程序本体（不含安装内容），用作卸载程序
    pub fn copy_program(&self, output: &mut dyn Write) -> Result<()> {
        let mut source = File::open(&self.file)?.take(self.program_length);
        let copied = std::io::copy(&mut source, output)?;
        if copied != self.program_length {
            bail!("读取安装程序时长度不对");
        }
        Ok(())
    }
}

/// 从后往前找带有我们注释的 ZIP 结尾
fn find_end(tail: &[u8]) -> Option<usize> {
    let length = END_LENGTH + COMMENT.len();
    let last = tail.len().checked_sub(length)?;
    (0..=last).rev().find(|at| {
        tail[*at..*at + 4] == END_SIGNATURE.to_le_bytes()
            && tail[*at + 20..*at + 22] == (COMMENT.len() as u16).to_le_bytes()
            && tail[*at + END_LENGTH..*at + length] == *COMMENT
    })
}

fn read_central(bytes: &[u8], count: usize, base: u64) -> Result<HashMap<String, Entry>> {
    let mut entries = HashMap::new();
    let mut at = 0;
    for _ in 0..count {
        if u32_at(bytes, at)? != CENTRAL_SIGNATURE {
            bail!("安装内容的目录已损坏");
        }
        let name_length = usize::from(u16_at(bytes, at + 28)?);
        let extra = usize::from(u16_at(bytes, at + 30)?);
        let comment = usize::from(u16_at(bytes, at + 32)?);
        let name = bytes
            .get(at + 46..at + 46 + name_length)
            .ok_or_else(|| anyhow!("安装内容的目录已损坏"))?;
        // 旧版 .NET 写出的 ZIP 用反斜杠
        let name = std::str::from_utf8(name)
            .context("文件名不是 UTF-8")?
            .replace('\\', "/");
        let entry = Entry {
            header: base + u64::from(u32_at(bytes, at + 42)?),
            compressed: u64::from(u32_at(bytes, at + 20)?),
            size: u64::from(u32_at(bytes, at + 24)?),
            method: u16_at(bytes, at + 10)?,
        };
        if !name.ends_with('/') && entries.insert(name.clone(), entry).is_some() {
            bail!("安装内容里有重复的 {name}");
        }
        at += 46 + name_length + extra + comment;
    }
    Ok(entries)
}

/// 清单里的相对路径 → 本机路径。绝对路径、`..`、盘符、保留的设备名和 Windows 不允许的字符都返回 None
pub fn safe_path(path: &str) -> Option<PathBuf> {
    const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];
    if path.is_empty() || path.len() > 240 {
        return None;
    }
    let mut result = PathBuf::new();
    for part in path.split('/') {
        let valid = !part.is_empty()
            && !part.ends_with(['.', ' '])
            && !part
                .chars()
                .any(|c| c.is_control() || r#"<>:"|?*\"#.contains(c));
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let numbered = stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit();
        if !valid || numbered || RESERVED.contains(&stem.as_str()) {
            return None;
        }
        result.push(part);
    }
    Some(result)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// 拼一个测试用的安装程序：假的程序本体 + ZIP（只用“存储”方式）+ 可选的尾巴（模拟签名）
    pub fn build(program: &[u8], files: &[(&str, &[u8])], trailer: &[u8]) -> Vec<u8> {
        let list: Vec<String> = files
            .iter()
            .map(|(path, data)| {
                format!(
                    r#"{{"path":"{path}","size":{},"sha256":"{}"}}"#,
                    data.len(),
                    lr_core::hash::sha256_bytes(data)
                )
            })
            .collect();
        let manifest = format!(
            r#"{{"schema":1,"version":"v9.9.9.9","files":[{}]}}"#,
            list.join(",")
        );
        let mut all: Vec<(String, Vec<u8>)> = vec![(MANIFEST.into(), manifest.into_bytes())];
        all.extend(
            files
                .iter()
                .map(|(path, data)| (format!("{PREFIX}{path}"), data.to_vec())),
        );
        let mut zip = Vec::new();
        let mut central = Vec::new();
        for (name, data) in &all {
            let offset = zip.len() as u32;
            let mut fields = Vec::new();
            // 版本、标志、方式、时间、日期、CRC、两个大小、文件名长度、附加长度
            for value in [20_u16, 0, 0, 0, 0] {
                fields.extend_from_slice(&value.to_le_bytes());
            }
            fields.extend_from_slice(&0_u32.to_le_bytes());
            fields.extend_from_slice(&(data.len() as u32).to_le_bytes());
            fields.extend_from_slice(&(data.len() as u32).to_le_bytes());
            fields.extend_from_slice(&(name.len() as u16).to_le_bytes());
            fields.extend_from_slice(&0_u16.to_le_bytes());
            zip.extend_from_slice(&LOCAL_SIGNATURE.to_le_bytes());
            zip.extend_from_slice(&fields);
            zip.extend_from_slice(name.as_bytes());
            zip.extend_from_slice(data);
            central.extend_from_slice(&CENTRAL_SIGNATURE.to_le_bytes());
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&fields);
            // 注释长度、磁盘号、内部属性、外部属性、偏移
            central.extend_from_slice(&[0; 6]);
            central.extend_from_slice(&0_u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let offset = zip.len() as u32;
        zip.extend_from_slice(&central);
        zip.extend_from_slice(&END_SIGNATURE.to_le_bytes());
        zip.extend_from_slice(&[0; 4]);
        zip.extend_from_slice(&(all.len() as u16).to_le_bytes());
        zip.extend_from_slice(&(all.len() as u16).to_le_bytes());
        zip.extend_from_slice(&(central.len() as u32).to_le_bytes());
        zip.extend_from_slice(&offset.to_le_bytes());
        zip.extend_from_slice(&(COMMENT.len() as u16).to_le_bytes());
        zip.extend_from_slice(COMMENT);
        [program, &zip, trailer].concat()
    }

    pub fn temporary(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("lr-setup-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn finds_its_content_behind_the_program_and_before_a_signature() {
        let root = temporary("payload");
        let file = root.join("setup.exe");
        let files: [(&str, &[u8]); 2] = [("LetRecovery.exe", b"MZ app"), ("bin/a.dll", b"dll")];
        std::fs::write(&file, build(b"MZ setup", &files, &[7; 9000])).unwrap();
        let payload = Payload::open(&file).unwrap().unwrap();
        assert_eq!(payload.program_length, 8);
        assert_eq!(payload.manifest.version, "v9.9.9.9");
        assert_eq!(payload.total_bytes(), 9);
        let mut out = Vec::new();
        let mut seen = 0;
        let cancel = AtomicBool::new(false);
        let entry = &payload.manifest.files[1];
        assert!(payload
            .copy(entry, &mut out, &cancel, &mut |n| seen += n)
            .unwrap());
        assert_eq!((out.as_slice(), seen), (b"dll".as_slice(), 3));
        let mut program = Vec::new();
        payload.copy_program(&mut program).unwrap();
        assert_eq!(program, b"MZ setup");
        // 卸载程序后面没有内容
        std::fs::write(&file, b"MZ setup").unwrap();
        assert!(Payload::open(&file).unwrap().is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn damaged_content_is_reported() {
        let root = temporary("damaged");
        let file = root.join("setup.exe");
        let mut bytes = build(b"MZ", &[("a.txt", b"hello world")], b"");
        let at = bytes.windows(11).position(|w| w == b"hello world").unwrap();
        bytes[at] = b'J';
        std::fs::write(&file, bytes).unwrap();
        let payload = Payload::open(&file).unwrap().unwrap();
        let entry = &payload.manifest.files[0];
        let cancel = AtomicBool::new(false);
        assert!(payload
            .copy(entry, &mut Vec::new(), &cancel, &mut |_| {})
            .is_err());
        // 不安全的路径整个拒绝
        std::fs::write(&file, build(b"MZ", &[("../evil.exe", b"x")], b"")).unwrap();
        assert!(Payload::open(&file).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_plain_relative_paths_are_accepted() {
        assert_eq!(
            safe_path("bin/pe/LetRecovery_PE.wim"),
            Some(Path::new("bin").join("pe").join("LetRecovery_PE.wim"))
        );
        for bad in [
            "",
            "/a",
            "a//b",
            "..",
            "a/../b",
            "C:/a",
            r"a\b",
            "a:b",
            "nul",
            "bin/COM1.txt",
            "a.",
            "a /b",
            "a\u{0}",
        ] {
            assert_eq!(safe_path(bad), None, "{bad:?}");
        }
    }
}
