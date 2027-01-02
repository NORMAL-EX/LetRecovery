// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 重装后在新系统里保留 LetRecovery。
//!
//! 程序在别的盘上时，重装不会动它，新系统里建一个桌面快捷方式就行（`lr_core::desktop_stage`）。
//! 程序就在要重装的盘上时，把现在这个文件夹打成一个安装程序，当作一个预装软件带过去：安装程序本体后面跟一个 ZIP，
//! 格式与 `installer/build-installer.ps1` 生成的相同（见 `setup/src/payload.rs`）。不带 PE 镜像、下载的文件和日志，
//! PE 镜像在新系统里用到时会重新下载。
use std::fs::File;
use std::io::{BufWriter, Read};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use lr_core::software_install::SelectedSoftwarePackage;

use super::zip::{crc32, crc_step, Zip};

/// 预装软件列表里代表 LetRecovery 自己的编号；它的安装包在本机生成，不下载
pub const PACKAGE_ID: &str = "letrecovery-self";
const FILE_NAME: &str = "LetRecovery-Setup-x64.exe";
/// 与 `setup/src/payload.rs` 的 COMMENT 相同
const COMMENT: &[u8] = b"LetRecovery setup payload v1";
/// 不带过去的文件夹（相对程序目录，小写）
const SKIPPED_FOLDERS: [&str; 4] = ["downloads", "log", "update", "logs"];

/// 安装程序本体：发布包自带一份；用安装程序装的，`Uninstall.exe` 就是它
fn setup_program(root: &Path) -> Option<PathBuf> {
    [
        root.join(r"bin\LetRecovery-Setup.exe"),
        root.join("Uninstall.exe"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

/// 怎样在新系统里保留 LetRecovery
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeepPlan {
    /// 在别的盘上：除盘符以外的文件夹
    Shortcut(String),
    /// 带过去重新安装
    Package,
    /// 没有安装程序本体，带不过去
    Unavailable,
}

/// `erased` 是会被清掉的盘符
pub fn plan(root: &Path, erased: &[char]) -> KeepPlan {
    let text = root.to_string_lossy();
    let letter = text.chars().next().unwrap_or(' ');
    let folder = text.get(3..).unwrap_or("").trim_end_matches('\\');
    let survives = letter.is_ascii_alphabetic()
        && !folder.is_empty()
        && !erased
            .iter()
            .any(|drive| drive.eq_ignore_ascii_case(&letter));
    if survives {
        KeepPlan::Shortcut(folder.to_owned())
    } else if setup_program(root).is_some() {
        KeepPlan::Package
    } else {
        KeepPlan::Unavailable
    }
}

/// 这次安装会清掉哪些盘
pub fn erased_drives(
    plan: &lr_core::custom_install::CustomInstallPlan,
    target_partition: &str,
) -> Vec<char> {
    use lr_core::custom_install::CustomInstallPlan as Plan;
    match plan {
        Plan::ReinstallPartition => target_partition.chars().next().into_iter().collect(),
        // 硬盘会重新划分：当作哪个盘都不保留
        Plan::RepartitionAllDisks(_) => ('A'..='Z').collect(),
        Plan::DualBoot(_) => Vec::new(),
    }
}

pub fn package() -> SelectedSoftwarePackage {
    SelectedSoftwarePackage {
        id: PACKAGE_ID.to_owned(),
        name: "LetRecovery".to_owned(),
        download_url: "https://letrecovery.net/".to_owned(),
        filename: FILE_NAME.to_owned(),
        silent_command: "\"{installer}\" --silent".to_owned(),
        requires_admin: true,
        auto_install: None,
        sha256: None,
    }
}

struct Packed {
    /// 用 `/` 分隔的相对路径
    path: String,
    file: PathBuf,
    size: u64,
    crc: u32,
    sha256: String,
}

/// 把 `root` 里的程序打成安装程序写到 `target`；返回大小
pub fn write(root: &Path, target: &Path) -> Result<u64> {
    let program = setup_program(root).context("the setup program is missing")?;
    let mut files = Vec::new();
    collect(root, "", &mut files)?;
    if files.is_empty() {
        bail!("no program files were found in {}", root.display());
    }
    let list: Vec<serde_json::Value> = files
        .iter()
        .map(
            |file| serde_json::json!({"path": file.path, "size": file.size, "sha256": file.sha256}),
        )
        .collect();
    let manifest = serde_json::to_vec(&serde_json::json!({
        "schema": 1,
        "version": env!("BUILD_VERSION"),
        "files": list,
    }))?;

    let mut output = BufWriter::new(
        File::create(target).with_context(|| format!("create {}", target.display()))?,
    );
    std::io::copy(&mut File::open(&program)?, &mut output)?;
    let mut zip = Zip::default();
    zip.add(
        &mut output,
        "setup.json",
        manifest.len() as u64,
        crc32(&manifest),
        &mut &manifest[..],
    )?;
    for file in &files {
        zip.add(
            &mut output,
            &format!("app/{}", file.path),
            file.size,
            file.crc,
            &mut File::open(&file.file)?,
        )?;
    }
    zip.finish(&mut output, COMMENT)?;
    let output = output.into_inner().map_err(|error| error.into_error())?;
    output.sync_all()?;
    Ok(output.metadata()?.len())
}

fn collect(folder: &Path, prefix: &str, files: &mut Vec<Packed>) -> Result<()> {
    let mut entries = std::fs::read_dir(folder)
        .with_context(|| format!("read {}", folder.display()))?
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type()?;
        let path = format!("{prefix}{name}");
        if kind.is_dir() {
            if !(prefix.is_empty() && SKIPPED_FOLDERS.contains(&name.to_lowercase().as_str())) {
                collect(&entry.path(), &format!("{path}/"), files)?;
            }
            continue;
        }
        let lower = name.to_lowercase();
        // PE 镜像太大，新系统里用到时再下载；卸载程序由安装程序自己放
        if !kind.is_file() || lower.ends_with(".wim") || path.eq_ignore_ascii_case("Uninstall.exe")
        {
            continue;
        }
        let file = entry.path();
        let mut reader = File::open(&file).with_context(|| format!("open {}", file.display()))?;
        let mut hash = lr_core::hash::Sha256Stream::new();
        let (mut crc, mut size) = (u32::MAX, 0);
        let mut buffer = vec![0; 1 << 18];
        loop {
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
            crc = crc_step(crc, &buffer[..count]);
            size += count as u64;
        }
        files.push(Packed {
            path,
            file,
            size,
            crc: !crc,
            sha256: hash.finish_hex(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_on_another_drive_only_needs_a_shortcut() {
        let root = Path::new(r"D:\Tools\LetRecovery\");
        assert_eq!(
            plan(root, &['C']),
            KeepPlan::Shortcut(r"Tools\LetRecovery".into())
        );
        assert_eq!(plan(root, &['c', 'd']), KeepPlan::Unavailable);
        assert_eq!(plan(Path::new(r"D:\"), &['C']), KeepPlan::Unavailable);
    }

    #[test]
    fn the_package_is_accepted_as_preinstalled_software() {
        lr_core::software_install::validate_selected_packages(&[package()]).unwrap();
    }

    #[test]
    fn packed_files_can_be_found_again() {
        let root = std::env::temp_dir().join(format!("lr-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("bin/pe")).unwrap();
        std::fs::create_dir_all(root.join("downloads")).unwrap();
        for (path, text) in [
            ("LetRecovery.exe", "program"),
            ("bin/LetRecovery-Setup.exe", "MZ setup"),
            ("bin/pe/LetRecovery_PE.wim", "image"),
            ("downloads/a.iso", "iso"),
        ] {
            std::fs::write(root.join(path), text).unwrap();
        }
        // Windows 以外的测试环境里反斜杠不是分隔符，把本体放到能找到的位置
        std::fs::write(root.join("Uninstall.exe"), "MZ setup").unwrap();
        let target = root.join("out.exe");
        let size = write(&root, &target).unwrap();
        let bytes = std::fs::read(&target).unwrap();
        assert_eq!(bytes.len() as u64, size);
        assert!(bytes.starts_with(b"MZ setup") && bytes.ends_with(COMMENT));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("app/LetRecovery.exe") && text.contains("setup.json"));
        assert!(!text.contains(".wim") && !text.contains("downloads"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
