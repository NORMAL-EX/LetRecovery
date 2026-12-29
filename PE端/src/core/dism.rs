//! 镜像操作模块
//!
//! 该模块封装了 Windows 系统镜像操作功能：
//! - 镜像释放/应用：使用 wimlib (libwim-15.dll)
//! - 镜像备份/捕获：使用 wimlib (libwim-15.dll)
//! - 驱动导入：使用 dism.exe 命令行（PE 环境兼容性最佳）
//! - CAB 包安装：使用 dism.exe 命令行

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use crate::core::dism_exe::{DismExe, DismExeProgress};
use crate::tr;
use lr_core::image_meta::{WIM_COMPRESS_LZMS, WIM_COMPRESS_LZX};
use lr_core::WimEngineManager;

/// Both endpoints and both engines publish the same progress record.
pub use lr_core::image_meta::WimProgress as DismProgress;

pub struct Dism;

const VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS: u8 = 2;

/// A current ViaPE handoff hashes every locked public artifact against its authenticated manifest.
/// Repeating full decompression in WinPE adds no new fact when the normal endpoint has also
/// authenticated that those exact bytes passed full verification. Legacy handoffs keep the old
/// behavior because the absent receipt defaults to false.
pub(crate) fn requires_pe_image_verification(
    source_image_verified: bool,
    is_gho: bool,
    is_xp_i386: bool,
) -> bool {
    !is_gho && !is_xp_i386 && !source_image_verified
}

fn should_retry_verify_error(error_code: i32, attempt: u8) -> bool {
    error_code == lr_core::wimlib::WIMLIB_ERR_NOMEM && attempt < VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS
}

#[derive(Debug, thiserror::Error)]
pub enum ImageVerificationError {
    #[error("可用内存不足，连续 {attempts} 次无法完成镜像校验：{detail}")]
    OutOfMemory { attempts: u8, detail: String },
    #[error("{0}")]
    Other(String),
}

impl ImageVerificationError {
    pub fn is_out_of_memory(&self) -> bool {
        matches!(self, Self::OutOfMemory { .. })
    }
}

/// Start only after open and resource binding. Dropping the signal wakes the monitor on
/// success, error or unwind, even if the library never reports 100%. A retry gets a fresh monitor.
fn monitor_verification<T>(
    progress: Option<&Sender<DismProgress>>,
    verify: impl FnOnce() -> T,
) -> T {
    let Some(tx) = progress else {
        return verify();
    };
    std::thread::scope(|scope| {
        let (done, signal) = std::sync::mpsc::channel::<()>();
        let monitor = scope.spawn(move || {
            let mut last = 0;
            loop {
                let p = lr_core::wimlib::Wimlib::get_global_progress();
                if p > last {
                    last = p;
                    let _ = tx.send(DismProgress {
                        percentage: p,
                        status: tr!("正在校验镜像 ({}%)...", p),
                    });
                }
                if p >= 100
                    || !matches!(
                        signal.recv_timeout(std::time::Duration::from_millis(100)),
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    )
                {
                    break;
                }
            }
        });
        let result = verify();
        drop(done);
        let _ = monitor.join();
        result
    })
}

impl Dism {
    pub fn new() -> Self {
        Self
    }

    // ========================================================================
    // 镜像操作 - 使用 wimlib (libwim-15.dll)
    // ========================================================================

    /// 校验镜像完整性（WIM/ESD）。会逐流解压并核对 SHA-1，能发现“解压到一半损坏”
    /// 这类块级损坏（即使 ESD 没有完整性表）。校验失败即说明镜像已损坏/不完整。
    pub fn verify_image(
        &self,
        image_file: &str,
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<(), ImageVerificationError> {
        self.verify_image_with_resources(image_file, &[], progress_tx)
    }

    /// Same as [`Self::verify_image`], but split WIM parts after the first one are referenced
    /// first, so the whole SWM set (also when scattered over several volumes) is verified.
    pub fn verify_image_with_resources(
        &self,
        image_file: &str,
        resources: &[PathBuf],
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<(), ImageVerificationError> {
        use lr_core::wimlib::Wimlib;
        use std::time::Duration;

        log::info!("[Dism] 校验镜像完整性: {}", image_file);

        let lib = Wimlib::new()
            .map_err(|error| ImageVerificationError::Other(tr!("wimlib 初始化失败: {}", error)))?;

        let result = 'verify: {
            for attempt in 1..=VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS {
                let handle = lib.open_wim(image_file).map_err(|error| {
                    ImageVerificationError::Other(tr!("打开镜像失败: {}", error))
                })?;
                if resources.len() > 1 {
                    if let Err(error) = handle.reference_resource_files_exact(&resources[1..]) {
                        break 'verify Err(ImageVerificationError::Other(tr!(
                            "引用镜像分卷失败: {}",
                            error
                        )));
                    }
                }
                match monitor_verification(progress_tx.as_ref(), || handle.verify_detailed()) {
                    Ok(()) => break 'verify Ok(()),
                    Err(error) if should_retry_verify_error(error.code(), attempt) => {
                        log::warn!(
                            "[Dism] 镜像校验遇到瞬时内存不足，将在释放句柄后重试 ({}/{}): {}",
                            attempt,
                            VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS,
                            error
                        );
                        if let Some(ref sender) = progress_tx {
                            let _ = sender.send(DismProgress {
                                percentage: 0,
                                status: tr!("可用内存不足，正在释放资源并重试镜像校验..."),
                            });
                        }
                        drop(handle);
                        std::thread::sleep(Duration::from_secs(2));
                    }
                    Err(error) if error.code() == lr_core::wimlib::WIMLIB_ERR_NOMEM => {
                        break 'verify Err(ImageVerificationError::OutOfMemory {
                            attempts: attempt,
                            detail: error.to_string(),
                        });
                    }
                    Err(error) => {
                        break 'verify Err(ImageVerificationError::Other(error.to_string()));
                    }
                }
            }
            unreachable!("bounded verification attempts always return on their final attempt");
        };

        match result {
            Ok(_) => {
                log::info!("[Dism] 镜像校验通过");
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// 按容量规划选择的方式释放：`None` 为普通释放，`Some` 为 WOF 紧凑文件。
    pub fn apply_image_with_mode(
        &self,
        image_file: &str,
        exact_resource_files: &[PathBuf],
        apply_dir: &str,
        index: u32,
        compact: Option<lr_core::wimlib::CompactMode>,
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<()> {
        self.apply_image_internal(
            image_file,
            Some(exact_resource_files),
            apply_dir,
            index,
            progress_tx,
            compact,
        )
    }

    fn apply_image_internal(
        &self,
        image_file: &str,
        exact_resource_files: Option<&[PathBuf]>,
        apply_dir: &str,
        index: u32,
        progress_tx: Option<Sender<DismProgress>>,
        compact: Option<lr_core::wimlib::CompactMode>,
    ) -> Result<()> {
        let wim_manager = WimEngineManager::new_current().map_err(|error| {
            lr_core::wim_engine::ApplyError::initialize(lr_core::WimEngine::Libwim, error)
        })?;
        log::info!(
            "event=image.apply_started engine={} index={index}",
            wim_manager.apply_engine(image_file, compact).name()
        );
        if let Some(mode) = compact {
            wim_manager.apply_image_compact(
                image_file,
                exact_resource_files,
                apply_dir,
                index,
                mode,
                progress_tx,
            )?;
        } else if let Some(files) =
            exact_resource_files.filter(|_| image_file.to_ascii_lowercase().ends_with(".swm"))
        {
            wim_manager.apply_image_with_exact_swm_resources(
                image_file,
                files,
                apply_dir,
                index,
                progress_tx,
            )?;
        } else {
            wim_manager.apply_image(image_file, apply_dir, index, progress_tx)?;
        }
        log::info!("event=image.apply_completed index={index}");
        Ok(())
    }

    fn capture_image_raw(
        &self,
        image_file: &str,
        capture_dir: &str,
        name: &str,
        description: &str,
        compression: u32,
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<()> {
        log::info!("[Dism] 捕获镜像: {} -> {}", capture_dir, image_file);

        let wim_manager = WimEngineManager::new_current()
            .map_err(|e| anyhow::anyhow!("{}", tr!("镜像引擎初始化失败: {}", e)))?;

        let result = wim_manager.capture_image(
            capture_dir,
            image_file,
            name,
            description,
            compression,
            progress_tx,
        );

        match result {
            Ok(_) => {
                log::info!("[Dism] 镜像捕获成功");
                Ok(())
            }
            Err(e) => {
                anyhow::bail!("{}", tr!("镜像捕获失败: {}", e))
            }
        }
    }

    /// Capture directly into an already private, same-volume publication directory.
    /// The backup workflow performs completed-image verification and handle-bound CAS.
    pub(crate) fn capture_image_staged(
        &self,
        image_file: &str,
        capture_dir: &str,
        name: &str,
        description: &str,
        esd: bool,
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<()> {
        self.capture_image_raw(
            image_file,
            capture_dir,
            name,
            description,
            if esd {
                WIM_COMPRESS_LZMS
            } else {
                WIM_COMPRESS_LZX
            },
            progress_tx,
        )
    }

    pub fn read_verified_backup_catalog(
        path: &Path,
    ) -> Result<lr_core::backup_image_catalog::BackupImageCatalog> {
        lr_core::wimlib::read_verified_backup_catalog(path).map_err(anyhow::Error::msg)
    }

    pub fn add_drivers_offline(&self, image_path: &str, driver_path: &str) -> Result<()> {
        log::info!(
            "[Dism] 使用 dism.exe 离线导入驱动: {} -> {}",
            driver_path,
            image_path
        );

        // 使用 dism.exe 命令行方式导入驱动
        let dism_exe =
            DismExe::new().map_err(|e| anyhow::anyhow!("{}", tr!("dism.exe 初始化失败: {}", e)))?;

        dism_exe.add_drivers_from_directory_resilient(image_path, driver_path, None)?;

        log::info!("[Dism] 离线驱动导入完成");
        Ok(())
    }

    pub fn add_preserved_driver_inf_files_offline_with_progress(
        &self,
        image_path: &str,
        inf_files: &[std::path::PathBuf],
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<super::dism_exe::PreservedDriverImportResult> {
        let dism_exe =
            DismExe::new().map_err(|e| anyhow::anyhow!("{}", tr!("dism.exe 初始化失败: {}", e)))?;
        let (exe_tx, exe_rx) = std::sync::mpsc::channel::<DismExeProgress>();
        let progress_tx_clone = progress_tx.clone();
        let forward_thread = std::thread::spawn(move || {
            while let Ok(progress) = exe_rx.recv() {
                if let Some(ref tx) = progress_tx_clone {
                    let _ = tx.send(DismProgress {
                        percentage: progress.percentage,
                        status: progress.status,
                    });
                }
            }
        });
        let result =
            dism_exe.add_preserved_driver_inf_files_resilient(image_path, inf_files, Some(exe_tx));
        let _ = forward_thread.join();
        result
    }

    /// 在一个 DISM servicing 会话中按依赖顺序添加多个 CAB 更新包。
    pub fn add_packages_offline_ordered(
        &self,
        image_path: &str,
        cab_paths: &[std::path::PathBuf],
    ) -> Result<()> {
        if cab_paths.is_empty() {
            anyhow::bail!("no ordered CAB packages were supplied");
        }
        log::info!(
            "[Dism] 在单个 servicing 会话中按顺序安装 {} 个 CAB 更新包 -> {}",
            cab_paths.len(),
            image_path
        );
        for (index, cab) in cab_paths.iter().enumerate() {
            log::info!(
                "[Dism] 有序 CAB {}/{}: {}",
                index + 1,
                cab_paths.len(),
                cab.display()
            );
        }
        let dism_exe =
            DismExe::new().map_err(|error| anyhow::anyhow!("dism.exe 初始化失败: {error}"))?;
        dism_exe.add_packages_offline_ordered(image_path, cab_paths, false, None)?;
        log::info!("[Dism] 有序 CAB servicing 会话完成");
        Ok(())
    }

    /// Install only the exact package paths retained by the authenticated task.
    /// No directory enumeration is performed here, so a late same-directory CAB cannot be
    /// incorporated into the servicing operation.
    pub fn add_optional_package_paths_offline(
        &self,
        image_path: &str,
        package_paths: &[std::path::PathBuf],
        progress_tx: Option<Sender<DismProgress>>,
    ) -> Result<(usize, usize)> {
        if package_paths.is_empty() {
            return Ok((0, 0));
        }
        let dism_exe =
            DismExe::new().map_err(|e| anyhow::anyhow!("{}", tr!("dism.exe 初始化失败: {}", e)))?;
        let (exe_tx, exe_rx) = std::sync::mpsc::channel::<DismExeProgress>();
        let progress_tx_clone = progress_tx.clone();
        let forward_thread = std::thread::spawn(move || {
            while let Ok(progress) = exe_rx.recv() {
                if let Some(ref tx) = progress_tx_clone {
                    let _ = tx.send(DismProgress {
                        percentage: progress.percentage,
                        status: progress.status,
                    });
                }
            }
        });
        let result = dism_exe.add_packages_batch(image_path, package_paths, Some(exe_tx));
        let _ = forward_thread.join();
        result
    }
}

impl Default for Dism {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        requires_pe_image_verification, should_retry_verify_error,
        VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS,
    };

    #[test]
    fn a_failed_verification_releases_the_progress_channel_before_returning() {
        let (tx, rx) = std::sync::mpsc::channel();
        let failure = super::monitor_verification(Some(&tx), || Err::<(), _>("read failed"));
        drop(tx);
        assert_eq!(failure, Err("read failed"));
        while rx.try_recv().is_ok() {}
        assert_eq!(
            rx.try_recv().unwrap_err(),
            std::sync::mpsc::TryRecvError::Disconnected
        );
    }

    #[test]
    fn authenticated_normal_endpoint_receipt_stops_duplicate_pe_verification() {
        assert!(!requires_pe_image_verification(true, false, false));
        assert!(requires_pe_image_verification(false, false, false));
    }

    #[test]
    fn non_wim_sources_never_enter_wimlib_verification() {
        assert!(!requires_pe_image_verification(false, true, false));
        assert!(!requires_pe_image_verification(false, false, true));
    }

    #[test]
    fn retries_only_the_first_explicit_out_of_memory_failure() {
        assert!(should_retry_verify_error(
            lr_core::wimlib::WIMLIB_ERR_NOMEM,
            1
        ));
        assert!(!should_retry_verify_error(
            lr_core::wimlib::WIMLIB_ERR_NOMEM,
            VERIFY_OUT_OF_MEMORY_MAX_ATTEMPTS
        ));
        assert!(!should_retry_verify_error(
            lr_core::wimlib::WIMLIB_ERR_INTEGRITY,
            1
        ));
    }
}
