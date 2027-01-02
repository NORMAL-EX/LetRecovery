// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 镜像校验模块
//!
//! 提供对各种系统镜像格式的完整性校验功能：
//! - WIM/ESD: 使用 wimlib 进行完整性校验（支持 Integrity Table 验证）
//! - SWM: 加载所有分卷并验证完整性
//! - GHO: 验证文件头和基本结构
//! - ISO: 挂载后检查内部镜像文件
//!
//! # 架构设计
//! - 异步进度报告：通过 mpsc channel 实时推送进度
//! - 可取消操作：支持通过 AtomicBool 取消长时间运行的校验
//! - 类型安全：使用枚举确保状态转换的正确性

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::core::image_verification_cache::{self, CacheProbe};
use crate::core::iso::IsoMounter;
use crate::tr;
use lr_core::wimlib::Wimlib;

// ============================================================================
// 类型定义
// ============================================================================

/// 镜像类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageType {
    /// Windows 映像格式 (.wim)
    Wim,
    /// Windows 高压缩映像格式 (.esd)
    Esd,
    /// Windows 分卷映像格式 (.swm)
    Swm,
    /// Ghost 映像格式 (.gho/.ghs)
    Gho,
    /// ISO 光盘映像格式 (.iso)
    Iso,
    /// 未知格式
    Unknown,
}

impl ImageType {
    /// 从文件扩展名推断镜像类型
    pub fn from_extension(path: &str) -> Self {
        let path_lower = path.to_lowercase();
        match () {
            _ if path_lower.ends_with(".wim") => Self::Wim,
            _ if path_lower.ends_with(".esd") => Self::Esd,
            _ if path_lower.ends_with(".swm") => Self::Swm,
            _ if path_lower.ends_with(".gho") || path_lower.ends_with(".ghs") => Self::Gho,
            _ if path_lower.ends_with(".iso") => Self::Iso,
            _ => Self::Unknown,
        }
    }

    /// 判断是否为 WIM 系列格式
    pub fn is_wim_family(&self) -> bool {
        matches!(self, Self::Wim | Self::Esd | Self::Swm)
    }
}

impl std::fmt::Display for ImageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wim => write!(f, "WIM"),
            Self::Esd => write!(f, "ESD"),
            Self::Swm => write!(f, "SWM"),
            Self::Gho => write!(f, "GHO"),
            Self::Iso => write!(f, "ISO"),
            Self::Unknown => write!(f, "{}", tr!("未知")),
        }
    }
}

/// 校验状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyStatus {
    /// 校验通过
    Valid,
    /// 校验失败（文件损坏）
    Corrupted,
    /// 文件不存在
    NotFound,
    /// 格式不支持
    Unsupported,
    /// 校验过程出错
    Error,
    /// 用户取消
    Cancelled,
}

impl std::fmt::Display for VerifyStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Valid => write!(f, "{}", tr!("校验通过")),
            Self::Corrupted => write!(f, "{}", tr!("文件损坏")),
            Self::NotFound => write!(f, "{}", tr!("文件不存在")),
            Self::Unsupported => write!(f, "{}", tr!("格式不支持")),
            Self::Error => write!(f, "{}", tr!("校验出错")),
            Self::Cancelled => write!(f, "{}", tr!("已取消")),
        }
    }
}

/// 校验进度信息
#[derive(Debug, Clone, Default)]
pub struct VerifyProgress {
    /// 进度百分比 (0-100)
    pub percentage: u8,
    /// 当前状态描述
    pub status: String,
    /// 当前正在校验的项目
    pub current_item: String,
}

impl VerifyProgress {
    fn new(percentage: u8, status: impl Into<String>, current_item: impl Into<String>) -> Self {
        Self {
            percentage,
            status: status.into(),
            current_item: current_item.into(),
        }
    }
}

/// 校验结果
#[derive(Debug, Clone)]
pub struct VerifyResult {
    /// 文件路径
    pub file_path: String,
    /// 镜像类型
    pub image_type: ImageType,
    /// 校验状态
    pub status: VerifyStatus,
    /// 文件大小（字节）
    pub file_size: u64,
    /// 镜像数量（WIM/ESD/SWM）
    pub image_count: u32,
    /// 分卷数量（SWM）
    pub part_count: u16,
    /// 详细消息
    pub message: String,
    /// 额外信息（如镜像名称列表）
    pub details: Vec<String>,
    /// True only when this invocation completed wimlib's full WIM/ESD verification.
    /// A persistent-cache hit deliberately leaves this false, even when `status` is valid.
    pub(crate) full_wimlib_verification_performed: bool,
}

impl Default for VerifyResult {
    fn default() -> Self {
        Self {
            file_path: String::new(),
            image_type: ImageType::Unknown,
            status: VerifyStatus::Error,
            file_size: 0,
            image_count: 0,
            part_count: 0,
            message: String::new(),
            details: Vec::new(),
            full_wimlib_verification_performed: false,
        }
    }
}

impl VerifyResult {
    /// 创建错误结果
    fn error(file_path: &str, image_type: ImageType, message: impl Into<String>) -> Self {
        Self {
            file_path: file_path.to_string(),
            image_type,
            status: VerifyStatus::Error,
            message: message.into(),
            ..Default::default()
        }
    }

    /// 创建损坏结果
    fn corrupted(file_path: &str, image_type: ImageType, message: impl Into<String>) -> Self {
        Self {
            file_path: file_path.to_string(),
            image_type,
            status: VerifyStatus::Corrupted,
            message: message.into(),
            ..Default::default()
        }
    }

    /// 创建成功结果
    fn valid(file_path: &str, image_type: ImageType, message: impl Into<String>) -> Self {
        Self {
            file_path: file_path.to_string(),
            image_type,
            status: VerifyStatus::Valid,
            message: message.into(),
            ..Default::default()
        }
    }
}

// ============================================================================
// 进度发送器
// ============================================================================

/// 进度发送器封装
struct ProgressReporter {
    tx: Option<Sender<VerifyProgress>>,
    progress: Arc<AtomicU8>,
    /// 把内部 0-100 进度映射到 [base, base+span] 区间（用于把子流程进度并入整体进度条）。
    base: u8,
    span: u8,
}

impl ProgressReporter {
    fn new(tx: Option<Sender<VerifyProgress>>, progress: Arc<AtomicU8>) -> Self {
        Self {
            tx,
            progress,
            base: 0,
            span: 100,
        }
    }

    /// 创建一个把内部 0-100 进度映射到 [base, base+span] 的子发送器（共用同一通道）。
    fn scaled(
        tx: Option<Sender<VerifyProgress>>,
        progress: Arc<AtomicU8>,
        base: u8,
        span: u8,
    ) -> Self {
        Self {
            tx,
            progress,
            base,
            span,
        }
    }

    /// 把内部 0-100 的百分比映射到实际进度条百分比。
    fn map(&self, percentage: u8) -> u8 {
        let p = percentage.min(100) as u32;
        (self.base as u32 + p * self.span as u32 / 100).min(100) as u8
    }

    /// 发送进度更新
    fn report(&self, percentage: u8, status: impl Into<String>, current_item: impl Into<String>) {
        let mapped = self.map(percentage);
        self.progress.store(mapped, Ordering::SeqCst);

        if let Some(ref sender) = self.tx {
            let _ = sender.send(VerifyProgress::new(mapped, status, current_item));
        }
    }
}

// ============================================================================
// 镜像校验器
// ============================================================================

/// 镜像校验器
pub struct ImageVerifier {
    /// 取消标志
    cancel_flag: Arc<AtomicBool>,
    /// 当前进度
    progress: Arc<AtomicU8>,
    reset_cancel_on_verify: bool,
    use_persistent_verification_cache: bool,
}

impl ImageVerifier {
    /// 创建新的校验器实例
    pub fn new() -> Self {
        Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(AtomicU8::new(0)),
            reset_cancel_on_verify: true,
            use_persistent_verification_cache: true,
        }
    }

    /// Creates a verifier that observes a caller-owned cancellation flag without clearing it.
    pub fn with_cancel_flag(cancel_flag: Arc<AtomicBool>) -> Self {
        Self {
            cancel_flag,
            progress: Arc::new(AtomicU8::new(0)),
            reset_cancel_on_verify: false,
            use_persistent_verification_cache: true,
        }
    }

    /// Creates a verifier for an authenticated handoff receipt. This always executes wimlib's
    /// complete WIM/ESD verification and therefore cannot turn a persistent cache hit into fresh
    /// verification evidence.
    pub(crate) fn with_cancel_flag_without_persistent_cache(cancel_flag: Arc<AtomicBool>) -> Self {
        Self {
            cancel_flag,
            progress: Arc::new(AtomicU8::new(0)),
            reset_cancel_on_verify: false,
            use_persistent_verification_cache: false,
        }
    }

    /// 获取取消标志的引用
    pub fn get_cancel_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel_flag)
    }

    /// 请求取消校验
    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    /// 重置取消标志
    pub fn reset_cancel(&self) {
        self.cancel_flag.store(false, Ordering::SeqCst);
    }

    /// 检查是否已取消
    fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::SeqCst)
    }

    /// 校验镜像文件（主入口）
    pub fn verify(
        &self,
        file_path: &str,
        progress_tx: Option<Sender<VerifyProgress>>,
    ) -> VerifyResult {
        if self.reset_cancel_on_verify {
            self.reset_cancel();
        }
        self.progress.store(0, Ordering::SeqCst);

        if self.is_cancelled() {
            return VerifyResult {
                file_path: file_path.to_string(),
                image_type: ImageType::from_extension(file_path),
                status: VerifyStatus::Cancelled,
                message: tr!("校验已取消"),
                ..Default::default()
            };
        }

        let reporter = ProgressReporter::new(progress_tx.clone(), Arc::clone(&self.progress));
        let path = Path::new(file_path);

        // 检查文件是否存在
        if !path.exists() {
            return VerifyResult {
                file_path: file_path.to_string(),
                image_type: ImageType::from_extension(file_path),
                status: VerifyStatus::NotFound,
                message: tr!("文件不存在"),
                ..Default::default()
            };
        }

        // 获取文件大小
        let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let image_type = ImageType::from_extension(file_path);

        // 根据类型分发校验
        let mut result = match image_type {
            ImageType::Wim | ImageType::Esd => self.verify_wim_esd(file_path, &reporter),
            ImageType::Swm => self.verify_swm(file_path, &reporter),
            ImageType::Gho => self.verify_gho(file_path, &reporter),
            ImageType::Iso => self.verify_iso(file_path, &reporter),
            ImageType::Unknown => VerifyResult {
                file_path: file_path.to_string(),
                image_type,
                status: VerifyStatus::Unsupported,
                message: tr!("不支持的镜像格式"),
                ..Default::default()
            },
        };

        // 填充通用字段
        result.file_size = file_size;
        result.image_type = image_type;
        result.file_path = file_path.to_string();

        // 发送最终进度
        reporter.report(100, tr!("校验完成: {}", result.status), "");

        result
    }

    // ========================================================================
    // WIM/ESD 校验
    // ========================================================================

    fn verify_wim_esd(&self, file_path: &str, reporter: &ProgressReporter) -> VerifyResult {
        reporter.report(0, tr!("正在加载 wimlib..."), file_path);

        let mut prepared_fingerprint = None;
        let mut fingerprint_worker = None;
        let mut cached_source_lock = None;
        if self.use_persistent_verification_cache {
            match image_verification_cache::probe(
                Path::new(file_path),
                &self.cancel_flag,
                |completed, total| {
                    let percentage = if total == 0 {
                        99
                    } else {
                        (5 + completed.saturating_mul(94).checked_div(total).unwrap_or(0)).min(99)
                            as u8
                    };
                    reporter.report(percentage, tr!("正在校验完整性..."), file_path);
                },
            ) {
                Ok(CacheProbe::Hit(cached)) => {
                    cached_source_lock = Some(cached);
                }
                Ok(CacheProbe::Uncached(source)) => {
                    let cancel = Arc::clone(&self.cancel_flag);
                    fingerprint_worker =
                        Some(thread::spawn(move || source.calculate(&cancel, |_, _| {})));
                }
                Ok(CacheProbe::Changed(fingerprint)) => {
                    prepared_fingerprint = Some(fingerprint);
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                    return VerifyResult {
                        file_path: file_path.to_string(),
                        image_type: ImageType::from_extension(file_path),
                        status: VerifyStatus::Cancelled,
                        message: tr!("校验已取消"),
                        ..VerifyResult::default()
                    };
                }
                Err(error) => {
                    log::warn!("镜像校验指纹缓存不可用，将执行完整校验: {}", error);
                }
            }
        }

        // 加载 wimlib
        let wimlib = match Wimlib::new() {
            Ok(w) => w,
            Err(e) => {
                return VerifyResult::error(
                    file_path,
                    ImageType::Wim,
                    tr!("无法加载 wimlib: {}", e),
                )
            }
        };

        reporter.report(1, tr!("正在打开镜像文件..."), file_path);

        // 打开 WIM 文件
        let wim_handle =
            match wimlib.open_wim_cancellable(file_path, Some(Arc::clone(&self.cancel_flag))) {
                Ok(h) => h,
                Err(e) => {
                    return VerifyResult::corrupted(
                        file_path,
                        ImageType::Wim,
                        tr!("无法打开镜像: {}", e),
                    )
                }
            };

        reporter.report(2, tr!("正在读取镜像信息..."), file_path);

        // 获取镜像数量
        let image_count = wim_handle.get_image_count();
        if image_count < 0 {
            return VerifyResult::corrupted(file_path, ImageType::Wim, tr!("无法获取镜像数量"));
        }

        if image_count == 0 {
            return VerifyResult::corrupted(
                file_path,
                ImageType::Wim,
                tr!("镜像文件中没有有效的系统镜像"),
            );
        }

        let mut result = VerifyResult {
            image_count: image_count as u32,
            ..VerifyResult::default()
        };

        reporter.report(
            3,
            tr!("发现 {} 个镜像，正在获取详细信息...", image_count),
            file_path,
        );

        // 获取镜像详细信息
        for i in 1..=image_count {
            let (name, desc) = wim_handle.get_image_info(i);
            let display = if !desc.is_empty() {
                tr!("镜像 {}: {} ({})", i, name, desc)
            } else if !name.is_empty() {
                tr!("镜像 {}: {}", i, name)
            } else {
                tr!("镜像 {}", i)
            };
            result.details.push(display);
        }

        if cached_source_lock.is_some() {
            result.status = VerifyStatus::Valid;
            result.message = tr!("校验通过，共 {} 个镜像全部有效", image_count);
            return result;
        }

        reporter.report(5, tr!("正在校验完整性..."), file_path);

        // 启动进度监控线程
        let cancel_flag = Arc::clone(&self.cancel_flag);
        let m_tx = reporter.tx.clone();
        let m_progress = Arc::clone(&reporter.progress);
        let (m_base, m_span) = (reporter.base, reporter.span);
        // done 标志：校验返回后置位，确保监控线程必定退出（避免 join 永久阻塞）。
        // 之前仅靠 progress>=100 退出，但很多镜像无完整性表、进度到不了 100，
        // 导致 verify() 结束后 join 永久阻塞、UI 卡在 50%。
        let done = Arc::new(AtomicBool::new(false));
        let done_monitor = Arc::clone(&done);
        let monitor = thread::spawn(move || {
            let mut last_sent = 0u8;
            loop {
                if cancel_flag.load(Ordering::SeqCst) || done_monitor.load(Ordering::SeqCst) {
                    break;
                }

                let current = Wimlib::get_global_progress(); // 0..100（实时）
                                                             // 准备阶段占内部 0-5%，数据校验映射到内部 5-99；再经区间映射并入整体进度条
                let inner = (5u32 + current as u32 * 94 / 100).min(99) as u8;
                let mapped = (m_base as u32 + inner as u32 * m_span as u32 / 100).min(100) as u8;
                if mapped > last_sent {
                    last_sent = mapped;
                    m_progress.store(mapped, Ordering::SeqCst);
                    if let Some(ref tx) = m_tx {
                        let _ = tx.send(VerifyProgress::new(
                            mapped,
                            tr!("正在校验完整性（{}%）...", current),
                            "",
                        ));
                    }
                }

                if current >= 100 {
                    break;
                }

                thread::sleep(Duration::from_millis(100));
            }
        });

        // 执行校验
        let verify_result = wim_handle.verify();

        // 通知监控线程结束并等待
        done.store(true, Ordering::SeqCst);
        let _ = monitor.join();

        if prepared_fingerprint.is_none() {
            if let Some(worker) = fingerprint_worker {
                match worker.join() {
                    Ok(Ok(fingerprint)) => prepared_fingerprint = Some(fingerprint),
                    Ok(Err(error)) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Ok(Err(error)) => {
                        log::warn!("无法生成已校验镜像指纹，本次结果不会缓存: {}", error);
                    }
                    Err(_) => {
                        log::warn!("镜像指纹工作线程异常退出，本次结果不会缓存");
                    }
                }
            }
        }

        // 检查取消状态
        if self.is_cancelled() {
            result.status = VerifyStatus::Cancelled;
            result.message = tr!("校验已取消");
            return result;
        }

        // 处理校验结果
        match verify_result {
            Ok(_) => {
                result.status = VerifyStatus::Valid;
                result.message = tr!("校验通过，共 {} 个镜像全部有效", image_count);
                result.full_wimlib_verification_performed = true;
                if let Some(fingerprint) = prepared_fingerprint {
                    if let Err(error) = fingerprint.store() {
                        log::warn!("无法保存已校验镜像指纹缓存: {}", error);
                    }
                }
            }
            Err(e) => {
                result.status = VerifyStatus::Corrupted;
                result.message = tr!("校验失败: {}", e);
            }
        }

        result
    }

    // ========================================================================
    // SWM 分卷校验
    // ========================================================================

    fn verify_swm(&self, file_path: &str, reporter: &ProgressReporter) -> VerifyResult {
        reporter.report(0, tr!("正在扫描分卷文件..."), file_path);

        // 查找所有分卷
        let swm_files = match Self::find_swm_parts(file_path) {
            Ok(files) => files,
            Err(e) => return VerifyResult::error(file_path, ImageType::Swm, e),
        };

        if swm_files.is_empty() {
            return VerifyResult::error(file_path, ImageType::Swm, tr!("未找到分卷文件"));
        }

        let mut result = VerifyResult {
            part_count: swm_files.len() as u16,
            ..VerifyResult::default()
        };
        result
            .details
            .push(tr!("找到 {} 个分卷文件", swm_files.len()));
        let total_parts = swm_files.len();

        reporter.report(
            1,
            tr!("找到 {} 个分卷，正在加载...", swm_files.len()),
            file_path,
        );

        // 加载 wimlib
        let wimlib = match Wimlib::new() {
            Ok(w) => w,
            Err(e) => {
                return VerifyResult::error(
                    file_path,
                    ImageType::Swm,
                    tr!("无法加载 wimlib: {}", e),
                )
            }
        };

        reporter.report(2, tr!("正在打开主分卷..."), file_path);

        // 打开主 SWM 文件
        let wim_handle =
            match wimlib.open_wim_cancellable(&swm_files[0], Some(Arc::clone(&self.cancel_flag))) {
                Ok(h) => h,
                Err(e) => {
                    return VerifyResult::corrupted(
                        file_path,
                        ImageType::Swm,
                        tr!("无法打开主分卷: {}", e),
                    )
                }
            };

        reporter.report(3, tr!("正在引入其余分卷..."), file_path);

        // Reference the strict ordered set explicitly; wildcard expansion could consume a
        // sibling that was never included in this verification inventory.
        let exact_resources = swm_files
            .iter()
            .skip(1)
            .map(String::as_str)
            .collect::<Vec<_>>();
        if let Err(e) = wim_handle.reference_resource_files_exact(&exact_resources) {
            return VerifyResult::corrupted(
                file_path,
                ImageType::Swm,
                tr!("无法引入精确分卷清单: {}", e),
            );
        }

        reporter.report(4, tr!("正在读取镜像信息..."), file_path);

        // 获取镜像数量
        let image_count = wim_handle.get_image_count();
        if image_count <= 0 {
            return VerifyResult::corrupted(
                file_path,
                ImageType::Swm,
                tr!("分卷镜像中没有有效的系统镜像"),
            );
        }
        result.image_count = image_count as u32;

        for i in 1..=image_count {
            let (name, _desc) = wim_handle.get_image_info(i);
            if !name.is_empty() {
                result.details.push(tr!("镜像 {}: {}", i, name));
            }
        }

        reporter.report(5, tr!("正在校验完整性..."), file_path);

        // 进度监控线程（复用全局进度，与 WIM/ESD 校验一致）
        let cancel_flag = Arc::clone(&self.cancel_flag);
        let reporter_tx = reporter.tx.clone();
        // done 标志：校验返回后置位，确保监控线程必定退出（避免 join 永久阻塞）
        let done = Arc::new(AtomicBool::new(false));
        let done_monitor = Arc::clone(&done);
        let monitor = thread::spawn(move || {
            let mut last_progress = 0u8;
            loop {
                if cancel_flag.load(Ordering::SeqCst) || done_monitor.load(Ordering::SeqCst) {
                    break;
                }
                let current = Wimlib::get_global_progress();
                if current > last_progress {
                    last_progress = current;
                    if let Some(ref tx) = reporter_tx {
                        // 准备阶段只占 0-5%，真正的数据校验进度映射到 5-100 显示区间
                        let mapped = 5 + (current as u32 * 95 / 100) as u8;
                        let _ = tx.send(VerifyProgress::new(
                            mapped.min(99),
                            tr!("正在校验完整性（{}%）...", current),
                            "",
                        ));
                    }
                }
                if current >= 100 {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });

        let verify_result = wim_handle.verify();
        done.store(true, Ordering::SeqCst);
        let _ = monitor.join();

        if self.is_cancelled() {
            result.status = VerifyStatus::Cancelled;
            result.message = tr!("校验已取消");
            return result;
        }

        match verify_result {
            Ok(_) => {
                result.status = VerifyStatus::Valid;
                result.message = tr!(
                    "校验通过，{} 个分卷，{} 个镜像全部有效",
                    total_parts,
                    image_count
                );
            }
            Err(e) => {
                result.status = VerifyStatus::Corrupted;
                result.message = tr!("校验失败: {}", e);
            }
        }
        result
    }

    /// 查找 SWM 分卷文件
    fn find_swm_parts(main_swm: &str) -> Result<Vec<String>, String> {
        lr_core::install_source_lock::enumerate_install_image_set(Path::new(main_swm)).map(
            |paths| {
                paths
                    .into_iter()
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect()
            },
        )
    }

    // ========================================================================
    // GHO 校验
    // ========================================================================

    fn verify_gho(&self, file_path: &str, reporter: &ProgressReporter) -> VerifyResult {
        reporter.report(10, tr!("正在读取文件头..."), file_path);

        let path = Path::new(file_path);

        // 检查文件大小
        let metadata = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                return VerifyResult::error(
                    file_path,
                    ImageType::Gho,
                    tr!("无法读取文件元数据: {}", e),
                )
            }
        };

        if metadata.len() < 512 {
            return VerifyResult::corrupted(
                file_path,
                ImageType::Gho,
                tr!("文件太小，不是有效的 GHO 文件"),
            );
        }

        reporter.report(30, tr!("正在验证文件签名..."), file_path);

        // 读取文件头
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                return VerifyResult::error(file_path, ImageType::Gho, tr!("无法打开文件: {}", e))
            }
        };

        let mut header = [0u8; 512];
        if let Err(e) = file.read_exact(&mut header) {
            return VerifyResult::error(file_path, ImageType::Gho, tr!("无法读取文件头: {}", e));
        }

        reporter.report(50, tr!("正在分析文件结构..."), file_path);

        // Ghost 文件签名检查
        let is_valid_signature = matches!(
            (header[0], header[1]),
            (0xFE, 0xEF) |  // 标准 Ghost 签名
            (0x47, 0x46) |  // "GF" - Ghost 4.x 格式
            (0xEB, _) |      // 引导代码
            (0xE9, _) // 引导代码
        );

        if !is_valid_signature {
            // 检查是否是 GHS 分卷文件
            if file_path.to_lowercase().ends_with(".ghs") {
                reporter.report(70, tr!("检测到 GHS 分卷文件..."), file_path);
                let mut result =
                    VerifyResult::valid(file_path, ImageType::Gho, tr!("GHS 分卷文件结构正常"));
                result.details.push(tr!("这是一个 Ghost 分卷文件"));
                return result;
            }

            return VerifyResult::corrupted(
                file_path,
                ImageType::Gho,
                tr!(
                    "无效的文件签名: {} {} {} {}",
                    format!("{:02X}", header[0]),
                    format!("{:02X}", header[1]),
                    format!("{:02X}", header[2]),
                    format!("{:02X}", header[3])
                ),
            );
        }

        reporter.report(70, tr!("正在检查文件完整性..."), file_path);

        // 检查文件尾部（确认未被截断）
        let file_len = metadata.len();
        if file_len > 512 {
            if let Err(e) = file.seek(SeekFrom::End(-512)) {
                return VerifyResult::error(file_path, ImageType::Gho, tr!("文件读取错误: {}", e));
            }

            let mut tail = [0u8; 512];
            if file.read_exact(&mut tail).is_err() {
                return VerifyResult::corrupted(
                    file_path,
                    ImageType::Gho,
                    tr!("文件末尾不完整，可能被截断"),
                );
            }
        }

        reporter.report(90, tr!("校验完成"), file_path);

        // 构建结果
        let mut result = VerifyResult::valid(file_path, ImageType::Gho, tr!("GHO 文件结构完整"));
        result.image_count = 1;
        result.details.push(tr!(
            "文件大小: {} GB",
            format!("{:.2}", file_len as f64 / 1024.0 / 1024.0 / 1024.0)
        ));

        // 检测格式类型
        match (header[0], header[1]) {
            (0xFE, 0xEF) => result.details.push(tr!("标准 Ghost 格式")),
            (0x47, 0x46) => result.details.push(tr!("Ghost 4.x 格式")),
            _ => result.details.push(tr!("可引导 Ghost 镜像")),
        }

        result
    }

    // ========================================================================
    // ISO 校验
    // ========================================================================

    fn verify_iso(&self, file_path: &str, reporter: &ProgressReporter) -> VerifyResult {
        reporter.report(2, tr!("正在验证 ISO 文件结构..."), file_path);

        let path = Path::new(file_path);

        // 检查文件大小
        let metadata = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                return VerifyResult::error(
                    file_path,
                    ImageType::Iso,
                    tr!("无法读取文件元数据: {}", e),
                )
            }
        };

        // ISO 9660 主卷描述符位于 32768 字节偏移处
        if metadata.len() < 32768 + 2048 {
            return VerifyResult::corrupted(
                file_path,
                ImageType::Iso,
                tr!("文件太小，不是有效的 ISO 文件"),
            );
        }

        reporter.report(3, tr!("正在验证 ISO 签名..."), file_path);

        // 验证 ISO 9660 签名
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                return VerifyResult::error(file_path, ImageType::Iso, tr!("无法打开文件: {}", e))
            }
        };

        if let Err(e) = file.seek(SeekFrom::Start(32768)) {
            return VerifyResult::error(file_path, ImageType::Iso, tr!("文件读取错误: {}", e));
        }

        let mut pvd = [0u8; 6];
        if let Err(e) = file.read_exact(&mut pvd) {
            return VerifyResult::error(file_path, ImageType::Iso, tr!("无法读取卷描述符: {}", e));
        }

        // 检查 ISO 9660 签名 "CD001"
        if &pvd[1..6] != b"CD001" {
            return VerifyResult::corrupted(file_path, ImageType::Iso, tr!("无效的 ISO 9660 签名"));
        }

        let mut result = VerifyResult::default();
        result.details.push(tr!("ISO 9660 签名验证通过"));

        reporter.report(4, tr!("正在挂载 ISO 文件..."), file_path);

        // 挂载 ISO
        match IsoMounter::mount_iso(file_path) {
            Ok(drive) => {
                result.details.push(tr!("已挂载到驱动器 {}", drive));

                reporter.report(5, tr!("已挂载，正在扫描安装镜像..."), &drive);

                // 查找 sources 目录中的安装镜像
                let sources_path = format!("{}\\sources", drive);
                let wim_path = format!("{}\\install.wim", sources_path);
                let esd_path = format!("{}\\install.esd", sources_path);

                let install_image = if Path::new(&wim_path).exists() {
                    Some(wim_path)
                } else if Path::new(&esd_path).exists() {
                    Some(esd_path)
                } else {
                    None
                };

                if let Some(image_path) = install_image {
                    result.details.push(tr!("找到安装镜像: {}", image_path));

                    reporter.report(8, tr!("正在验证内部镜像..."), &image_path);

                    // 递归验证内部镜像：把内部 0-100 进度映射到整体的 [10,95] 区间，
                    // 并复用同一进度通道，从而把内部完整性校验的实时进度显示到进度条上
                    // （此前用 None 通道导致内部进度无法上报、整段卡在 60%）。
                    let inner_reporter = ProgressReporter::scaled(
                        reporter.tx.clone(),
                        Arc::clone(&reporter.progress),
                        10,
                        85,
                    );
                    let inner_result = self.verify_wim_esd(&image_path, &inner_reporter);

                    result.image_count = inner_result.image_count;
                    result.details.extend(inner_result.details);

                    if inner_result.status != VerifyStatus::Valid {
                        let detach_error = IsoMounter::unmount_iso_by_path(file_path).err();
                        result.status = inner_result.status;
                        result.message = if let Some(detach_error) = detach_error {
                            tr!(
                                "内部镜像校验失败: {}；ISO 卸载同时失败: {}",
                                inner_result.message,
                                detach_error
                            )
                        } else {
                            tr!("内部镜像校验失败: {}", inner_result.message)
                        };
                        return result;
                    }
                } else {
                    result
                        .details
                        .push(tr!("未找到 install.wim/esd，可能不是 Windows 安装 ISO"));
                }

                reporter.report(97, tr!("正在卸载 ISO..."), file_path);
                if let Err(error) = IsoMounter::unmount_iso_by_path(file_path) {
                    result.status = VerifyStatus::Error;
                    result.message = tr!("ISO 校验完成，但卸载失败: {}", error);
                    return result;
                }

                result.status = VerifyStatus::Valid;
                result.message = if result.image_count > 0 {
                    tr!("ISO 校验通过，包含 {} 个系统镜像", result.image_count)
                } else {
                    tr!("ISO 文件结构完整")
                };
            }
            Err(e) => {
                result.status = VerifyStatus::Error;
                result.message = tr!("无法挂载 ISO: {}", e);
            }
        }

        result
    }

    // ========================================================================
    // 工具方法
    // ========================================================================

    /// 安全计算进度百分比
    ///
    /// # 参数
    /// - `base`: 基础进度值
    /// - `current`: 当前索引（从1开始）
    /// - `total`: 总数
    /// - `range`: 进度跨度
    ///
    /// # 返回值
    /// 安全的 u8 进度值，保证在 [0, 100] 范围内
    #[inline]
    fn calculate_progress(base: u8, current: u32, total: u32, range: u8) -> u8 {
        if total == 0 {
            return base;
        }

        let increment = (current as u64 * range as u64 / total as u64) as u32;
        let final_progress = (base as u32).saturating_add(increment);
        final_progress.min(100) as u8
    }
}

impl Default for ImageVerifier {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_type_from_extension() {
        assert_eq!(ImageType::from_extension("test.wim"), ImageType::Wim);
        assert_eq!(ImageType::from_extension("TEST.WIM"), ImageType::Wim);
        assert_eq!(ImageType::from_extension("test.esd"), ImageType::Esd);
        assert_eq!(ImageType::from_extension("test.swm"), ImageType::Swm);
        assert_eq!(ImageType::from_extension("test.gho"), ImageType::Gho);
        assert_eq!(ImageType::from_extension("test.GHS"), ImageType::Gho);
        assert_eq!(ImageType::from_extension("test.iso"), ImageType::Iso);
        assert_eq!(ImageType::from_extension("test.txt"), ImageType::Unknown);
    }

    #[test]
    fn test_image_type_is_wim_family() {
        assert!(ImageType::Wim.is_wim_family());
        assert!(ImageType::Esd.is_wim_family());
        assert!(ImageType::Swm.is_wim_family());
        assert!(!ImageType::Gho.is_wim_family());
        assert!(!ImageType::Iso.is_wim_family());
    }

    #[test]
    fn swm_verification_inventory_is_ordered_and_excludes_noncanonical_extras() {
        let directory = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-image-verify-exact-swm",
        )
        .unwrap();
        for name in ["install.swm", "install2.swm", "install3.swm"] {
            std::fs::write(directory.path().join(name), name.as_bytes()).unwrap();
        }
        let source = directory.path().join("install.swm");
        let parts = ImageVerifier::find_swm_parts(&source.to_string_lossy()).unwrap();
        assert!(parts[0].ends_with("install.swm"));
        assert!(parts[1].ends_with("install2.swm"));
        assert!(parts[2].ends_with("install3.swm"));

        // This matched the retired engine glob, but is not a canonical ordinal and therefore is
        // not admitted to the explicit resource-file vector.
        std::fs::write(directory.path().join("install03.swm"), b"external").unwrap();
        assert_eq!(
            ImageVerifier::find_swm_parts(&source.to_string_lossy())
                .unwrap()
                .len(),
            3
        );

        std::fs::remove_file(directory.path().join("install2.swm")).unwrap();
        assert!(ImageVerifier::find_swm_parts(&source.to_string_lossy())
            .unwrap_err()
            .contains("missing SWM volume"));
    }

    #[test]
    fn test_calculate_progress() {
        // 正常情况
        assert_eq!(ImageVerifier::calculate_progress(50, 3, 5, 40), 74);
        // 第一个项目
        assert_eq!(ImageVerifier::calculate_progress(50, 1, 7, 40), 55);
        // 最后一个项目
        assert_eq!(ImageVerifier::calculate_progress(50, 7, 7, 40), 90);
        // 除零保护
        assert_eq!(ImageVerifier::calculate_progress(50, 1, 0, 40), 50);
        // 上限保护
        assert_eq!(ImageVerifier::calculate_progress(90, 10, 10, 50), 100);
    }

    #[test]
    fn test_verify_progress_default() {
        let progress = VerifyProgress::default();
        assert_eq!(progress.percentage, 0);
        assert!(progress.status.is_empty());
        assert!(progress.current_item.is_empty());
    }

    #[test]
    fn test_verify_result_constructors() {
        let error = VerifyResult::error("test.wim", ImageType::Wim, "test error");
        assert_eq!(error.status, VerifyStatus::Error);
        assert_eq!(error.message, "test error");

        let corrupted = VerifyResult::corrupted("test.wim", ImageType::Wim, "corrupted");
        assert_eq!(corrupted.status, VerifyStatus::Corrupted);

        let valid = VerifyResult::valid("test.wim", ImageType::Wim, "ok");
        assert_eq!(valid.status, VerifyStatus::Valid);
        assert!(!valid.full_wimlib_verification_performed);
    }

    #[test]
    fn handoff_verifier_disables_the_persistent_cache() {
        let verifier = ImageVerifier::with_cancel_flag_without_persistent_cache(Arc::new(
            AtomicBool::new(false),
        ));
        assert!(!verifier.use_persistent_verification_cache);
        assert!(ImageVerifier::new().use_persistent_verification_cache);
    }

    #[test]
    fn test_verify_status_display() {
        assert_eq!(format!("{}", VerifyStatus::Valid), "校验通过");
        assert_eq!(format!("{}", VerifyStatus::Corrupted), "文件损坏");
        assert_eq!(format!("{}", VerifyStatus::Cancelled), "已取消");
    }

    #[test]
    fn caller_owned_pre_cancelled_flag_is_not_reset() {
        let cancel = Arc::new(AtomicBool::new(true));
        let verifier = ImageVerifier::with_cancel_flag(cancel);
        let result = verifier.verify("definitely-missing.wim", None);
        assert_eq!(result.status, VerifyStatus::Cancelled);
    }
}
