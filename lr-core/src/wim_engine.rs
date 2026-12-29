//! WIM 引擎选择与统一封装（libwim / wimgapi 运行时切换 + 失败回退）。
//!
//! - [`WimEngine`]：引擎枚举（默认 libwim）。
//! - 进程级全局选择：[`set_active_engine`] / [`active_engine`]。两端在读取配置后设置，
//!   之后所有镜像操作都按该选择执行；正常系统端从 `config.json` 设置，PE 端从随重启
//!   传递过来的安装/备份配置设置，从而做到“切到 wimgapi 后 PE 端也用 wimgapi”。
//! - [`WimEngineManager`]：对外暴露与 [`crate::wimlib::WimlibManager`] 同形的
//!   `apply_image` / `capture_image`。当选择 wimgapi 时优先用 wimgapi；若 wimgapi
//!   **加载/初始化失败**或**操作失败**，自动回退到 libwim，保证功能始终可用。

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use crate::image_meta::WimProgress;
use crate::wimgapi::WimgapiManager;
use crate::wimlib::WimlibManager;

mod apply;
pub use apply::{ApplyError, ApplyStep};

pub const WIM_OPERATION_CANCELLED: &str = "WIM operation cancelled";

fn cancellation_requested(cancel: Option<&Arc<AtomicBool>>) -> bool {
    cancel.is_some_and(|cancel| cancel.load(Ordering::SeqCst))
}

fn capture_with_safe_fallback<P, F, C>(
    existed_before: bool,
    primary: P,
    cleanup_new_output: C,
    fallback: F,
) -> Result<(), String>
where
    P: FnOnce() -> Result<(), String>,
    F: FnOnce() -> Result<(), String>,
    C: FnOnce(),
{
    match primary() {
        Ok(()) => Ok(()),
        Err(error) if existed_before => Err(format!(
            "wimgapi capture failed while appending to an existing staged image; the staged file may be partially modified, so libwim fallback is disabled and the staged session must be discarded: {error}"
        )),
        Err(error) => {
            log::warn!("wimgapi capture failed before fallback: {error}");
            cleanup_new_output();
            fallback().map_err(|fallback_error| {
                format!(
                    "wimgapi capture failed: {error}; libwim fallback failed: {fallback_error}"
                )
            })
        }
    }
}

/// 镜像引擎
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WimEngine {
    /// 内置 libwim（libwim-15.dll）——默认，跨环境一致。
    #[default]
    Libwim,
    /// 系统 wimgapi（wimgapi.dll）——可选，Windows 原生 API。
    Wimgapi,
}

impl WimEngine {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => WimEngine::Wimgapi,
            _ => WimEngine::Libwim,
        }
    }
    pub fn as_u8(self) -> u8 {
        match self {
            WimEngine::Libwim => 0,
            WimEngine::Wimgapi => 1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            WimEngine::Libwim => "libwim",
            WimEngine::Wimgapi => "wimgapi",
        }
    }
}

/// 进程级当前引擎（0=libwim，1=wimgapi）。
static ACTIVE_ENGINE: AtomicU8 = AtomicU8::new(0);

/// 设置当前进程的镜像引擎选择。
pub fn set_active_engine(engine: WimEngine) {
    ACTIVE_ENGINE.store(engine.as_u8(), Ordering::SeqCst);
    log::info!("event=image.engine_selected engine={}", engine.name());
}

/// 读取当前进程的镜像引擎选择。
pub fn active_engine() -> WimEngine {
    WimEngine::from_u8(ACTIVE_ENGINE.load(Ordering::SeqCst))
}

/// 统一镜像管理器：按所选引擎执行，必要时回退 libwim。
pub struct WimEngineManager {
    /// 实际生效的引擎（可能因 wimgapi 不可用而回退为 libwim）。
    active: WimEngine,
    /// libwim 始终初始化，作为主引擎或回退引擎。
    libwim: WimlibManager,
    /// 仅在选择并成功初始化 wimgapi 时存在。
    wimgapi: Option<WimgapiManager>,
}

impl WimEngineManager {
    /// 按指定引擎构造。libwim 始终初始化；若指定 wimgapi 但其初始化失败，则回退 libwim。
    pub fn new(engine: WimEngine) -> Result<Self, String> {
        let libwim =
            WimlibManager::new().map_err(|e| format!("libwim initialization failed: {}", e))?;

        let mut active = WimEngine::Libwim;
        let mut wimgapi = None;

        if engine == WimEngine::Wimgapi {
            match WimgapiManager::new() {
                Ok(w) => {
                    wimgapi = Some(w);
                    active = WimEngine::Wimgapi;
                    log::info!("event=image.engine_ready engine=wimgapi");
                }
                Err(e) => {
                    log::warn!(
                        "event=image.engine_fallback from=wimgapi to=libwim cause={}",
                        e
                    );
                }
            }
        }

        Ok(Self {
            active,
            libwim,
            wimgapi,
        })
    }

    /// 按当前进程全局选择的引擎构造。
    pub fn new_current() -> Result<Self, String> {
        Self::new(active_engine())
    }

    /// WOF flags and exact split-resource lists are libwim-only operations.
    pub fn apply_engine(
        &self,
        image: &str,
        compact: Option<crate::wimlib::CompactMode>,
    ) -> WimEngine {
        if compact.is_some() || image.to_ascii_lowercase().ends_with(".swm") {
            WimEngine::Libwim
        } else {
            self.active
        }
    }

    /// 实际生效的引擎。
    pub fn active_engine(&self) -> WimEngine {
        self.active
    }

    /// 只读：判断镜像某卷是否包含任意给定路径（始终走 libwim，仅读元数据、不挂载）。
    /// 用于廉价探测内置应答文件等。与 apply/capture 的引擎选择无关。
    pub fn image_contains_any_path(
        &self,
        image_file: &str,
        index: u32,
        paths: &[&str],
    ) -> Result<bool, String> {
        self.libwim
            .image_contains_any_path(image_file, index, paths)
    }

    /// 应用/释放镜像；wimgapi 失败时回退 libwim。
    pub fn apply_image(
        &self,
        image_file: &str,
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        self.apply_image_cancellable(image_file, target_dir, index, progress_tx, None)
    }

    pub fn apply_image_cancellable(
        &self,
        image_file: &str,
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<(), ApplyError> {
        let libwim = || {
            self.libwim.apply_image_cancellable(
                image_file,
                target_dir,
                index,
                progress_tx.clone(),
                cancel.clone(),
            )
        };
        if image_file.to_ascii_lowercase().ends_with(".swm") {
            return libwim();
        }
        let windows = |manager: &WimgapiManager| {
            manager.apply_image_cancellable(
                image_file,
                target_dir,
                index,
                progress_tx.clone(),
                cancel.clone(),
            )
        };
        match &self.wimgapi {
            Some(manager) => apply::with_fallback(cancel.as_ref(), || windows(manager), libwim),
            None => apply::with_fallback(cancel.as_ref(), libwim, || {
                let manager = WimgapiManager::new()
                    .map_err(|error| ApplyError::initialize(WimEngine::Wimgapi, error))?;
                windows(&manager)
            }),
        }
    }

    /// Compact extraction must use the same libwim instance and authenticated resources.
    pub fn apply_image_compact(
        &self,
        image_file: &str,
        resources: Option<&[PathBuf]>,
        target: &str,
        index: u32,
        mode: crate::wimlib::CompactMode,
        progress: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        self.libwim
            .apply_image_compact(image_file, resources, target, index, mode, progress)
    }

    /// Apply an authenticated SWM set by referencing only the exact ordered paths supplied by
    /// the caller. WIMGAPI has no exact-resource-list adapter in this crate, so split WIM apply
    /// deliberately stays on libwim rather than allowing either engine to rediscover siblings.
    pub fn apply_image_with_exact_swm_resources(
        &self,
        image_file: &str,
        exact_resource_files: &[PathBuf],
        target_dir: &str,
        index: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), ApplyError> {
        if self.active == WimEngine::Wimgapi {
            log::info!(
                "authenticated SWM apply uses libwim because exact resource binding is required"
            );
        }
        self.libwim.apply_image_with_exact_swm_resources(
            image_file,
            exact_resource_files,
            target_dir,
            index,
            progress_tx,
        )
    }

    /// 捕获/备份镜像；wimgapi 失败时回退 libwim（回退前清理 wimgapi 产生的半成品文件）。
    pub fn capture_image(
        &self,
        source_dir: &str,
        image_file: &str,
        name: &str,
        description: &str,
        compression: u32,
        progress_tx: Option<Sender<WimProgress>>,
    ) -> Result<(), String> {
        let existed_before = std::path::Path::new(image_file).exists();

        if self.active == WimEngine::Wimgapi {
            if let Some(w) = &self.wimgapi {
                let primary_progress = progress_tx.clone();
                let fallback_progress = progress_tx;
                let result = capture_with_safe_fallback(
                    existed_before,
                    || {
                        w.capture_image(
                            source_dir,
                            image_file,
                            name,
                            description,
                            compression,
                            primary_progress,
                        )
                    },
                    || {
                        // Create/replace did not have a staged file before WIMGAPI. Remove its
                        // private partial output before handing the empty slot to libwim.
                        if std::path::Path::new(image_file).exists() {
                            let _ = std::fs::remove_file(image_file);
                        }
                    },
                    || {
                        self.libwim.capture_image(
                            source_dir,
                            image_file,
                            name,
                            description,
                            compression,
                            fallback_progress,
                        )
                    },
                );
                if let Err(error) = &result {
                    log::warn!("wimgapi capture failed safely: {error}");
                }
                return result;
            }
        }
        self.libwim.capture_image(
            source_dir,
            image_file,
            name,
            description,
            compression,
            progress_tx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_state_is_detected_before_any_fallback_can_start() {
        let cancel = Arc::new(AtomicBool::new(false));
        assert!(!cancellation_requested(Some(&cancel)));
        cancel.store(true, Ordering::SeqCst);
        assert!(cancellation_requested(Some(&cancel)));
    }

    #[test]
    fn existing_staged_capture_error_never_invokes_fallback() {
        use std::sync::atomic::AtomicUsize;

        let fallback_calls = AtomicUsize::new(0);
        let cleanup_calls = AtomicUsize::new(0);
        let result = capture_with_safe_fallback(
            true,
            || Err("metadata write failed after capture completed".to_owned()),
            || {
                cleanup_calls.fetch_add(1, Ordering::SeqCst);
            },
            || {
                fallback_calls.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
        );

        assert!(result.unwrap_err().contains("fallback is disabled"));
        assert_eq!(fallback_calls.load(Ordering::SeqCst), 0);
        assert_eq!(cleanup_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn new_staged_capture_error_cleans_then_falls_back_once() {
        use std::sync::atomic::AtomicUsize;

        let fallback_calls = AtomicUsize::new(0);
        let cleanup_calls = AtomicUsize::new(0);
        capture_with_safe_fallback(
            false,
            || Err("capture failed".to_owned()),
            || {
                cleanup_calls.fetch_add(1, Ordering::SeqCst);
            },
            || {
                fallback_calls.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
        )
        .unwrap();

        assert_eq!(cleanup_calls.load(Ordering::SeqCst), 1);
        assert_eq!(fallback_calls.load(Ordering::SeqCst), 1);
    }
}
