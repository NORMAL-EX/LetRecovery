// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 取消后撤销：安装 / 备份在“正常端”阶段被取消时，删掉这次运行在各分区上新建的暂存文件。
//!
//! 开始时记下每个固定分区上 `LetRecovery_Data` 目录里已有哪些条目、有哪些 `LetRecovery_Scatter_*` 目录；
//! 取消后只删这次新出现的：原来就没有的数据目录整个删掉，原来就有的只删新增的条目，新出现的分散暂存目录整个删掉。
//! 开始前就有的东西一律不碰（例如上一次还没执行完的 PE 任务）。

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// 一个目录开始时的样子
enum Before {
    /// 确实不存在：之后出现的整个删掉
    Missing,
    /// 存在，里面这些条目：之后新增的删掉
    Entries(HashSet<OsString>),
    /// 存在但读不出来（被占用、没有权限……）：不知道原来有什么，撤销时一律不碰
    Unknown,
}

/// 开始时的暂存状态
pub struct StagingSnapshot {
    /// (数据目录, 开始时的样子)
    data_dirs: Vec<(PathBuf, Before)>,
    /// (分区根目录, 开始时已有的分散暂存目录；None = 根目录读不出来，撤销时不碰)
    scatter: Vec<(PathBuf, Option<HashSet<OsString>>)>,
}

/// 撤销的结果
#[derive(Debug, Default)]
pub struct RollbackReport {
    pub removed: Vec<PathBuf>,
    pub failed: Vec<(PathBuf, String)>,
}

fn fixed_volume_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
        // 固定磁盘与可移动磁盘（暂存也可能放在 U 盘 / 移动硬盘上）；网络驱动器、光驱不算
        const DRIVE_REMOVABLE: u32 = 2;
        const DRIVE_FIXED: u32 = 3;
        let mask = unsafe { GetLogicalDrives() };
        (0..26u32)
            .filter(|i| mask & (1 << i) != 0)
            .filter_map(|i| {
                let root = format!("{}:\\", (b'A' + i as u8) as char);
                let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
                let kind = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
                (kind == DRIVE_FIXED || kind == DRIVE_REMOVABLE).then(|| PathBuf::from(root))
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn entries(dir: &Path) -> Option<HashSet<OsString>> {
    std::fs::read_dir(dir)
        .ok()
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.file_name()).collect())
}

fn before(dir: &Path) -> Before {
    match std::fs::symlink_metadata(dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Before::Missing,
        Err(_) => Before::Unknown,
        Ok(_) => entries(dir).map(Before::Entries).unwrap_or(Before::Unknown),
    }
}

fn scatter_dirs(root: &Path) -> Option<HashSet<OsString>> {
    let prefix = lr_core::data_staging::SCATTER_DIRECTORY_PREFIX;
    std::fs::read_dir(root).ok().map(|rd| {
        rd.filter_map(|e| e.ok())
            .map(|e| e.file_name())
            .filter(|n| n.to_string_lossy().starts_with(prefix))
            .collect()
    })
}

fn remove(path: &Path, report: &mut RollbackReport) {
    let result = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(_) => return,
    };
    match result {
        Ok(()) => report.removed.push(path.to_path_buf()),
        Err(error) => report.failed.push((path.to_path_buf(), error.to_string())),
    }
}

impl StagingSnapshot {
    /// 记下所有固定分区上的暂存状态（只列目录，不读文件内容）
    pub fn capture() -> Self {
        Self::capture_roots(&fixed_volume_roots())
    }

    pub fn capture_roots(roots: &[PathBuf]) -> Self {
        let mut data_dirs = Vec::new();
        let mut scatter = Vec::new();
        for root in roots {
            let letter = root.to_string_lossy().trim_end_matches('\\').to_string();
            let dir = PathBuf::from(
                crate::core::install_config::ConfigFileManager::get_data_dir(&letter),
            );
            data_dirs.push((dir.clone(), before(&dir)));
            scatter.push((root.clone(), scatter_dirs(root)));
        }
        Self { data_dirs, scatter }
    }

    /// 删掉开始之后新出现的暂存内容
    pub fn rollback(&self) -> RollbackReport {
        let mut report = RollbackReport::default();
        for (dir, before) in &self.data_dirs {
            match before {
                Before::Missing => remove(dir, &mut report),
                Before::Entries(before) => {
                    for name in entries(dir).unwrap_or_default() {
                        if !before.contains(&name) {
                            remove(&dir.join(&name), &mut report);
                        }
                    }
                }
                Before::Unknown => {}
            }
        }
        for (root, before) in &self.scatter {
            let Some(before) = before else { continue };
            for name in scatter_dirs(root).unwrap_or_default() {
                if !before.contains(&name) {
                    remove(&root.join(&name), &mut report);
                }
            }
        }
        for path in &report.removed {
            log::info!("[取消] 已删除本次新建的暂存内容: {}", path.display());
        }
        for (path, error) in &report.failed {
            log::warn!("[取消] 无法删除 {}: {error}", path.display());
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_removes_only_what_this_run_created() {
        let base = std::env::temp_dir().join(format!("lr_rollback_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let vol = base.join("vol");
        let data = PathBuf::from(
            crate::core::install_config::ConfigFileManager::get_data_dir(&vol.to_string_lossy()),
        );
        std::fs::create_dir_all(data.join("old_task")).unwrap();
        std::fs::write(data.join("old.ini"), b"keep").unwrap();
        std::fs::create_dir_all(vol.join(format!(
            "{}old",
            lr_core::data_staging::SCATTER_DIRECTORY_PREFIX
        )))
        .unwrap();
        let snapshot = StagingSnapshot::capture_roots(std::slice::from_ref(&vol));
        // 这次运行新建的
        std::fs::create_dir_all(data.join("drivers")).unwrap();
        std::fs::write(data.join("install.wim"), b"new").unwrap();
        let new_scatter = vol.join(format!(
            "{}new",
            lr_core::data_staging::SCATTER_DIRECTORY_PREFIX
        ));
        std::fs::create_dir_all(new_scatter.join("LetRecovery_Data")).unwrap();
        let report = snapshot.rollback();
        assert!(report.failed.is_empty());
        assert!(data.join("old_task").exists() && data.join("old.ini").exists());
        assert!(!data.join("drivers").exists() && !data.join("install.wim").exists());
        assert!(vol
            .join(format!(
                "{}old",
                lr_core::data_staging::SCATTER_DIRECTORY_PREFIX
            ))
            .exists());
        assert!(!new_scatter.exists());
        // 开始时没有数据目录：整个删掉
        let vol2 = base.join("vol2");
        std::fs::create_dir_all(&vol2).unwrap();
        let snap2 = StagingSnapshot::capture_roots(std::slice::from_ref(&vol2));
        let data2 = PathBuf::from(
            crate::core::install_config::ConfigFileManager::get_data_dir(&vol2.to_string_lossy()),
        );
        std::fs::create_dir_all(data2.join("x")).unwrap();
        snap2.rollback();
        assert!(!data2.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
