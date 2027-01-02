// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 备份到 exFAT / FAT32 分区时的写入方式。
//!
//! `backup_atomic_publish` 靠访问权限和改名后不变的文件编号来保证“只发布自己写的那个文件”，这两样
//! exFAT、FAT32 都没有，所以以前备份到这类分区一开始就失败。这里改用普通做法：先写到同一目录里的临时
//! 文件，核对镜像目录后再改名；替换已有备份时，旧文件先改名留着，新文件就位后才删除。
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// 目标分区的文件系统
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetFileSystem {
    pub name: String,
    /// 支持访问权限（NTFS、ReFS）
    pub has_acls: bool,
}

impl TargetFileSystem {
    /// 单个文件不能超过 4 GB
    pub fn limits_file_to_4gb(&self) -> bool {
        self.name.eq_ignore_ascii_case("FAT32") || self.name.eq_ignore_ascii_case("FAT")
    }
}

/// 读取 `directory` 所在分区的文件系统；读不到时返回 None，调用方按支持权限处理
#[cfg(windows)]
pub fn target_file_system(directory: &Path) -> Option<TargetFileSystem> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetVolumeInformationW, GetVolumePathNameW};

    /// winnt.h FILE_PERSISTENT_ACLS
    const FILE_PERSISTENT_ACLS: u32 = 0x0000_0008;
    let wide: Vec<u16> = directory.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut root = vec![0_u16; wide.len().max(260) + 1];
    unsafe { GetVolumePathNameW(PCWSTR(wide.as_ptr()), &mut root) }.ok()?;
    let mut flags = 0_u32;
    let mut name = [0_u16; 64];
    unsafe {
        GetVolumeInformationW(
            PCWSTR(root.as_ptr()),
            None,
            None,
            None,
            Some(&mut flags),
            Some(&mut name),
        )
    }
    .ok()?;
    let end = name
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(name.len());
    Some(TargetFileSystem {
        name: String::from_utf16_lossy(&name[..end]),
        has_acls: flags & FILE_PERSISTENT_ACLS != 0,
    })
}

#[cfg(not(windows))]
pub fn target_file_system(_directory: &Path) -> Option<TargetFileSystem> {
    None
}

/// 目标目录需要用这里的普通写入方式
pub fn needs_plain_publish(directory: &Path) -> bool {
    target_file_system(directory).is_some_and(|file_system| !file_system.has_acls)
}

/// 一次写入：临时文件与最终文件
#[derive(Debug)]
pub struct PlainPublish {
    staged: PathBuf,
    previous: PathBuf,
    target: PathBuf,
}

impl PlainPublish {
    /// 准备临时文件。`append` 时先复制现有备份，之后在副本上追加；`create_only` 时目标不能已存在
    pub fn prepare(target: &Path, create_only: bool, append: bool) -> Result<PlainPublish> {
        let stem = target
            .file_stem()
            .and_then(|value| value.to_str())
            .context("backup destination filename is not valid Unicode")?;
        let extension = target
            .extension()
            .and_then(|value| value.to_str())
            .context("backup destination omits its image extension")?;
        let publish = PlainPublish {
            staged: target.with_file_name(format!("{stem}.lr-partial.{extension}")),
            previous: target.with_file_name(format!("{stem}.lr-previous.{extension}")),
            target: target.to_path_buf(),
        };
        publish.restore_interrupted()?;
        remove_if_present(&publish.staged)?;
        if create_only && publish.target.exists() {
            bail!("create-only destination appeared before capture");
        }
        if append {
            std::fs::copy(&publish.target, &publish.staged)
                .context("copy the existing backup before appending")?;
        }
        Ok(publish)
    }

    /// 上次替换到一半断电：旧备份还叫临时名字，先改回来
    fn restore_interrupted(&self) -> Result<()> {
        if !self.previous.exists() {
            return Ok(());
        }
        if self.target.exists() {
            remove_if_present(&self.previous)
        } else {
            std::fs::rename(&self.previous, &self.target)
                .context("restore the previous backup of an interrupted replacement")
        }
    }

    /// 镜像写到这个文件
    pub fn staged(&self) -> &Path {
        &self.staged
    }

    /// 镜像已经写好并核对过：换成最终文件名
    pub fn commit(&self) -> Result<()> {
        std::fs::OpenOptions::new()
            .write(true)
            .open(&self.staged)
            .and_then(|file| file.sync_all())
            .context("flush the completed backup")?;
        let replacing = self.target.exists();
        if replacing {
            std::fs::rename(&self.target, &self.previous)
                .context("set the previous backup aside")?;
        }
        if let Err(error) = std::fs::rename(&self.staged, &self.target) {
            if replacing {
                let _ = std::fs::rename(&self.previous, &self.target);
            }
            return Err(error).context("publish the completed backup");
        }
        if replacing {
            if let Err(error) = remove_if_present(&self.previous) {
                log::warn!("[BACKUP] 旧备份没能删除，可以手动删除: {error:#}");
            }
        }
        Ok(())
    }

    /// 失败或取消：删掉临时文件，原来的备份不动
    pub fn discard(&self) {
        if let Err(error) = remove_if_present(&self.staged) {
            log::warn!("[BACKUP] 未完成的备份文件没能删除: {error:#}");
        }
    }
}

fn remove_if_present(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("remove {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lr-plain-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn create_replace_and_append_publish_only_completed_images() {
        let root = root("publish");
        let target = root.join("system.wim");

        let publish = PlainPublish::prepare(&target, true, false).unwrap();
        std::fs::write(publish.staged(), b"one").unwrap();
        assert!(!target.exists());
        publish.commit().unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"one");
        assert!(PlainPublish::prepare(&target, true, false).is_err());

        let publish = PlainPublish::prepare(&target, false, true).unwrap();
        assert_eq!(std::fs::read(publish.staged()).unwrap(), b"one");
        std::fs::write(publish.staged(), b"one two").unwrap();
        publish.commit().unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"one two");

        let publish = PlainPublish::prepare(&target, false, false).unwrap();
        std::fs::write(publish.staged(), b"half").unwrap();
        publish.discard();
        assert_eq!(std::fs::read(&target).unwrap(), b"one two");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_interrupted_replacement_gets_its_old_backup_back() {
        let root = root("interrupted");
        let target = root.join("system.wim");
        std::fs::write(root.join("system.lr-previous.wim"), b"old").unwrap();
        let publish = PlainPublish::prepare(&target, false, false).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        publish.discard();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fat32_is_limited_and_exfat_is_not() {
        let fs = |name: &str| TargetFileSystem {
            name: name.into(),
            has_acls: false,
        };
        assert!(fs("FAT32").limits_file_to_4gb());
        assert!(!fs("exFAT").limits_file_to_4gb());
    }
}
