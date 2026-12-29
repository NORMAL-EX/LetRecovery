//! wimlib (libwim-15.dll) 动态库封装
//!
//! 取代原先基于 wimgapi.dll 的镜像操作。提供：
//! - `Wimlib` / `WimHandle`：只读的完整性校验与信息读取（供 image_verify 使用）
//! - `WimlibManager`：apply（释放）/ capture（备份）/ split（SWM 分卷）/ 信息读取 /
//!   目录树遍历（替代挂载式的目录结构校验）
//!
//! 所有常量、结构体字段偏移、函数签名均严格对照 wimlib.h（1.14.x）。
//!
//! 参考: https://wimlib.net/apidoc/

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(dead_code)]

use std::ffi::c_void;
use std::os::raw::{c_int, c_uint};
use std::os::windows::ffi::OsStrExt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use libloading::Library;

/// 只读校验路径用的全局进度（0-100），供 image_verify 的监控线程读取
static VERIFY_GLOBAL_PROGRESS: AtomicU8 = AtomicU8::new(0);

/// 进程级 wimlib_global_init 只执行一次（多个 Wimlib/WimlibManager 实例共享）。
/// 避免重复 init，以及在某实例 Drop 时调用 global_cleanup 影响其它仍在使用的实例。
static WIMLIB_INIT: std::sync::Once = std::sync::Once::new();
static WIMLIB_INIT_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 确保 wimlib 全局初始化只发生一次；返回是否初始化成功。
fn ensure_global_init(init: FnGlobalInit) -> bool {
    WIMLIB_INIT.call_once(|| {
        let rc = unsafe { init(0) };
        WIMLIB_INIT_OK.store(rc == WIMLIB_ERR_SUCCESS, Ordering::SeqCst);
    });
    WIMLIB_INIT_OK.load(Ordering::SeqCst)
}

use crate::backup_image_catalog::{BackupImageCatalog, BackupImageMetadata};
use crate::image_meta::{parse_image_info_from_xml, ImageInfo, WimProgress};

// ============================================================================
// 常量（严格对照 wimlib.h）
// ============================================================================

/// WOF 紧凑文件的压缩算法（wimlib.h 的 WIMLIB_EXTRACT_FLAG_COMPACT_*）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactMode {
    Xpress4k,
    Lzx,
}

impl CompactMode {
    pub const fn extract_flag(self) -> c_int {
        match self {
            Self::Xpress4k => 0x0100_0000,
            Self::Lzx => 0x0800_0000,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Xpress4k => "XPRESS4K",
            Self::Lzx => "LZX",
        }
    }
}

/// 进度消息类型
mod progress_msg {
    pub const EXTRACT_STREAMS: i32 = 4;
    pub const WRITE_STREAMS: i32 = 12;
    pub const VERIFY_INTEGRITY: i32 = 16;
    /// wimlib_verify_wim() 校验文件数据时发送此消息（info 指向 verify_streams）
    pub const VERIFY_STREAMS: i32 = 29;
}

/// 进度回调返回值
const WIMLIB_PROGRESS_STATUS_CONTINUE: c_int = 0;
const WIMLIB_PROGRESS_STATUS_ABORT: c_int = 1;

/// 压缩类型（与 wimgapi 的 WIM_COMPRESS_* 取值一致：NONE=0/XPRESS=1/LZX=2/LZMS=3）
const WIMLIB_COMPRESSION_TYPE_NONE: c_int = 0;
const WIMLIB_COMPRESSION_TYPE_LZX: c_int = 2;
const WIMLIB_COMPRESSION_TYPE_LZMS: c_int = 3;

/// 特殊镜像索引
const WIMLIB_ALL_IMAGES: c_int = -1;

/// open / write / add / ref flags
const WIMLIB_WRITE_FLAG_SOLID: c_int = 0x0000_1000;
const WIMLIB_WRITE_FLAG_REBUILD: c_int = 0x0000_0040;
const WIMLIB_ADD_FLAG_WINCONFIG: c_int = 0x0000_0800;
const WIMLIB_ITERATE_DIR_TREE_FLAG_RECURSIVE: c_int = 0x0000_0001;

/// 常用错误码（wimlib 真实取值，有跳号）
const WIMLIB_ERR_SUCCESS: c_int = 0;
pub(crate) const WIMLIB_ERR_ABORTED_BY_PROGRESS: c_int = 76;
pub const WIMLIB_ERR_INTEGRITY: c_int = 13;
pub const WIMLIB_ERR_NOMEM: c_int = 39;
const WIMLIB_ERR_PATH_DOES_NOT_EXIST: c_int = 49;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimlibOperationError {
    code: i32,
    message: String,
}

impl WimlibOperationError {
    pub fn code(&self) -> i32 {
        self.code
    }
}

impl std::fmt::Display for WimlibOperationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for WimlibOperationError {}

/// 把 wimlib 错误码转成中文描述
fn err_description(code: i32) -> &'static str {
    match code {
        0 => "操作成功",
        2 => "解压缩失败",
        13 => "完整性校验失败（镜像可能损坏）",
        17 => "无效的文件头",
        18 => "无效的镜像索引",
        19 => "无效的完整性表",
        21 => "无效的元数据资源",
        28 => "资源哈希校验失败",
        33 => "这是分卷 WIM，需要引入其余分卷",
        39 => "内存不足",
        43 => "不是有效的 WIM 文件",
        49 => "镜像中不存在该路径",
        50 => "读取文件失败",
        55 => "资源未找到（可能缺少分卷）",
        65 => "文件意外结束（可能被截断）",
        72 => "写入失败",
        74 => "WIM 文件已加密",
        _ => "未知错误",
    }
}

// ============================================================================
// FFI 类型
// ============================================================================

type WIMStruct = *mut c_void;

/// enum wimlib_progress_status (*)(enum wimlib_progress_msg, union*, void*)
type ProgressFunc =
    unsafe extern "C" fn(msg: c_int, info: *const c_void, ctx: *mut c_void) -> c_int;

type FnGlobalInit = unsafe extern "C" fn(flags: c_int) -> c_int;
type FnGlobalCleanup = unsafe extern "C" fn();
type FnFree = unsafe extern "C" fn(wim: WIMStruct);
type FnGetErrorString = unsafe extern "C" fn(code: c_int) -> *const u16;
type FnOpenWimWithProgress = unsafe extern "C" fn(
    path: *const u16,
    open_flags: c_int,
    wim_ret: *mut WIMStruct,
    progfunc: Option<ProgressFunc>,
    progctx: *mut c_void,
) -> c_int;
type FnCreateNewWim = unsafe extern "C" fn(ctype: c_int, wim_ret: *mut WIMStruct) -> c_int;
type FnVerifyWim = unsafe extern "C" fn(wim: WIMStruct, flags: c_int) -> c_int;
type FnRegisterProgress =
    unsafe extern "C" fn(wim: WIMStruct, func: ProgressFunc, ctx: *mut c_void);
type FnExtractImage =
    unsafe extern "C" fn(wim: WIMStruct, image: c_int, target: *const u16, flags: c_int) -> c_int;
type FnExtractPaths = unsafe extern "C" fn(
    wim: WIMStruct,
    image: c_int,
    target: *const u16,
    paths: *const *const u16,
    num_paths: usize,
    flags: c_int,
) -> c_int;
type FnAddImage = unsafe extern "C" fn(
    wim: WIMStruct,
    source: *const u16,
    name: *const u16,
    config_file: *const u16,
    add_flags: c_int,
) -> c_int;
type FnWrite = unsafe extern "C" fn(
    wim: WIMStruct,
    path: *const u16,
    image: c_int,
    write_flags: c_int,
    num_threads: c_uint,
) -> c_int;
type FnOverwrite =
    unsafe extern "C" fn(wim: WIMStruct, write_flags: c_int, num_threads: c_uint) -> c_int;
type FnSetParallelDecompression =
    unsafe extern "C" fn(wim: WIMStruct, num_threads: c_uint, max_memory: u64) -> c_int;
type FnSetOutputCompression = unsafe extern "C" fn(wim: WIMStruct, ctype: c_int) -> c_int;
type FnSetImageProperty = unsafe extern "C" fn(
    wim: WIMStruct,
    image: c_int,
    property_name: *const u16,
    property_value: *const u16,
) -> c_int;
type FnSplit = unsafe extern "C" fn(
    wim: WIMStruct,
    swm_name: *const u16,
    part_size: u64,
    write_flags: c_int,
) -> c_int;
type FnReferenceResourceFiles = unsafe extern "C" fn(
    wim: WIMStruct,
    globs: *const *const u16,
    count: c_uint,
    ref_flags: c_int,
    open_flags: c_int,
) -> c_int;
type FnIterateDirTree = unsafe extern "C" fn(
    wim: WIMStruct,
    image: c_int,
    path: *const u16,
    flags: c_int,
    cb: unsafe extern "C" fn(dentry: *const c_void, ctx: *mut c_void) -> c_int,
    user_ctx: *mut c_void,
) -> c_int;
type FnGetXmlData =
    unsafe extern "C" fn(wim: WIMStruct, buf_ret: *mut *mut c_void, size_ret: *mut usize) -> c_int;
type FnGetWimInfo = unsafe extern "C" fn(wim: WIMStruct, info: *mut WimInfo) -> c_int;
type FnGetImageName = unsafe extern "C" fn(wim: WIMStruct, index: c_int) -> *const u16;
type FnGetImageDescription = unsafe extern "C" fn(wim: WIMStruct, index: c_int) -> *const u16;
type FnGetVersionString = unsafe extern "C" fn() -> *const u8;

type FnUpdateImage = unsafe extern "C" fn(
    wim: WIMStruct,
    image: c_int,
    // Points at an array of 40-byte `struct wimlib_update_command` values: either the ADD-only
    // `WimlibUpdateCommandAdd` or the general `WimlibUpdateCommand` union below.
    cmds: *const c_void,
    num_cmds: usize,
    update_flags: c_int,
) -> c_int;

/// wimlib_update_image 的 ADD 命令布局（仅使用 ADD 变体）。
///
/// C 定义为 `struct { enum wimlib_update_op op; union { add; delete; rename; } }`。
/// 64 位下 enum(4B) 之后需对齐到指针(8B)，联合体自偏移 8 起；下面 `#[repr(C)]`
/// 中 `op`(c_int) 之后会自动补 4 字节，使 `add` 落在偏移 8，布局与 C 端一致。
/// 由于 ADD 是联合体里最大的成员，把指针指向本结构传给 wimlib 完全合法。
#[repr(C)]
#[derive(Clone, Copy)]
struct WimlibAddCommand {
    fs_source_path: *const u16,
    wim_target_path: *const u16,
    config_file: *const u16,
    add_flags: c_int,
}
#[repr(C)]
struct WimlibUpdateCommandAdd {
    op: c_int,
    add: WimlibAddCommand,
}
const WIMLIB_UPDATE_OP_ADD: c_int = 0;

/// struct wimlib_wim_info（前若干字段，足够取 image_count / 完整性表标志）
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WimInfo {
    pub guid: [u8; 16],
    pub image_count: u32,
    pub boot_index: u32,
    pub wim_version: u32,
    pub chunk_size: u32,
    pub part_number: u16,
    pub total_parts: u16,
    pub compression_type: i32,
    pub total_bytes: u64,
    /// 位域区域（最低位 = has_integrity_table）
    pub flags: u32,
    pub reserved: [u32; 9],
}

impl Default for WimInfo {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl WimInfo {
    pub fn has_integrity_table(&self) -> bool {
        self.flags & 0x1 != 0
    }
}

// ============================================================================
// 工具函数
// ============================================================================

fn to_wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn path_to_wide(p: &Path) -> Vec<u16> {
    p.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

unsafe fn utf16_ptr_to_string(ptr: *const u16) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // The wimlib contract is a NUL-terminated string. Never truncate metadata
    // at a guessed length or collapse distinct unpaired UTF-16 units to U+FFFD.
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    let units = std::slice::from_raw_parts(ptr, len);
    if units.is_empty() {
        return None;
    }
    Some(String::from_utf16(units).unwrap_or_else(|_| {
        let mut raw = String::from("utf16-hex:");
        use std::fmt::Write;
        for unit in units {
            write!(raw, "{unit:04X}").expect("writing to String");
        }
        raw
    }))
}

unsafe fn read_u64(base: *const c_void, off: usize) -> u64 {
    ((base as *const u8).add(off) as *const u64).read_unaligned()
}

/// wimlib 压缩、解压和校验用的最优线程数 = 逻辑 CPU 数；探测失败回退 0
/// （由 LetRecovery 的 wimlib 扩展按在线处理器数选择）。
fn optimal_threads() -> c_uint {
    std::thread::available_parallelism()
        .map(|n| n.get() as c_uint)
        .unwrap_or(0)
}

const PARALLEL_MEMORY_FALLBACK: u64 = 256 * 1024 * 1024;
const PARALLEL_MEMORY_LIMIT: u64 = 2 * 1024 * 1024 * 1024;
const PARALLEL_MIN_AVAILABLE_MEMORY: u64 = 2 * 1024 * 1024 * 1024;

fn parallel_memory_budget_from_available(available: u64) -> u64 {
    (available / 4).clamp(1, PARALLEL_MEMORY_LIMIT)
}

fn parallel_decompression_policy_from_available(
    available_threads: c_uint,
    available_memory: u64,
) -> (c_uint, u64) {
    let memory_budget = parallel_memory_budget_from_available(available_memory);
    // The custom wimlib max_memory argument bounds only compressed/uncompressed
    // chunk buffers.  It deliberately does not account for Win32 thread stacks,
    // codec state, blob-index arrays, the caller, or WinPE itself.  In a small
    // RAM disk, selecting all reported vCPUs can therefore fail before the
    // upstream serial verifier gets a chance to run.  The extension's documented
    // value 1 selects that canonical serial path.
    let threads = if available_memory < PARALLEL_MIN_AVAILABLE_MEMORY {
        1
    } else {
        available_threads
    };
    (threads, memory_budget)
}

fn parallel_decompression_policy() -> (c_uint, u64) {
    let available_memory = current_available_memory().unwrap_or(PARALLEL_MEMORY_FALLBACK * 4);
    parallel_decompression_policy_from_available(optimal_threads(), available_memory)
}

fn current_available_memory() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) }.is_err() {
        return None;
    }
    let available = status
        .ullAvailPhys
        .min(status.ullAvailPageFile)
        .min(status.ullAvailVirtual);
    (available != 0).then_some(available)
}

/// 在 wimlib 重负载操作（apply/capture/split/verify）期间，临时把**进程**优先级提升到
/// HIGH，结束后恢复原值。让 wimlib 内部的压缩/解压工作线程获得更激进的 CPU 调度，
/// 在与其它进程争用时也能顶到更高占用，提升吞吐。RAII：drop 时自动恢复。
#[cfg(windows)]
struct HighPriorityGuard {
    previous: u32,
    raised: bool,
}

#[cfg(windows)]
impl HighPriorityGuard {
    fn new() -> Self {
        use windows::Win32::System::Threading::{
            GetCurrentProcess, GetPriorityClass, SetPriorityClass, HIGH_PRIORITY_CLASS,
        };
        unsafe {
            let h = GetCurrentProcess();
            let previous = GetPriorityClass(h);
            let raised = SetPriorityClass(h, HIGH_PRIORITY_CLASS).is_ok();
            if raised {
                log::info!("wimlib 操作：已临时提升进程优先级为 HIGH（结束后恢复）");
            }
            HighPriorityGuard {
                previous,
                raised: raised && previous != 0,
            }
        }
    }
}

#[cfg(windows)]
impl Drop for HighPriorityGuard {
    fn drop(&mut self) {
        if self.raised {
            use windows::Win32::System::Threading::{
                GetCurrentProcess, SetPriorityClass, PROCESS_CREATION_FLAGS,
            };
            unsafe {
                let _ =
                    SetPriorityClass(GetCurrentProcess(), PROCESS_CREATION_FLAGS(self.previous));
            }
        }
    }
}

#[cfg(not(windows))]
struct HighPriorityGuard;
#[cfg(not(windows))]
impl HighPriorityGuard {
    fn new() -> Self {
        HighPriorityGuard
    }
}

// ============================================================================
// 进度回调
// ============================================================================

/// 通过 ctx 指针传递给回调的状态
struct ProgressCtx {
    tx: Option<Sender<WimProgress>>,
    last: u8,
    status_prefix: &'static str,
    cancel: Option<Arc<AtomicBool>>,
}

unsafe extern "C" fn progress_callback(msg: c_int, info: *const c_void, ctx: *mut c_void) -> c_int {
    if !ctx.is_null() {
        let state = &*(ctx as *const ProgressCtx);
        if state
            .cancel
            .as_ref()
            .is_some_and(|cancel| cancel.load(Ordering::SeqCst))
        {
            return WIMLIB_PROGRESS_STATUS_ABORT;
        }
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        if ctx.is_null() || info.is_null() {
            return;
        }
        let state = &mut *(ctx as *mut ProgressCtx);

        let (completed, total) = match msg {
            // extract: completed_bytes@48, total_bytes@40
            progress_msg::EXTRACT_STREAMS => (read_u64(info, 48), read_u64(info, 40)),
            // write_streams: total_bytes@0, completed_bytes@16
            progress_msg::WRITE_STREAMS => (read_u64(info, 16), read_u64(info, 0)),
            // verify integrity: total_bytes@0, completed_bytes@8
            progress_msg::VERIFY_INTEGRITY => (read_u64(info, 8), read_u64(info, 0)),
            _ => return,
        };

        if total > 0 {
            let percent = ((completed as f64 / total as f64) * 100.0).min(100.0) as u8;
            if percent != state.last {
                state.last = percent;
                if let Some(ref tx) = state.tx {
                    let _ = tx.send(WimProgress {
                        percentage: percent,
                        status: format!("{} {}%", state.status_prefix, percent),
                    });
                }
            }
        }
    }));

    match result {
        Ok(()) => WIMLIB_PROGRESS_STATUS_CONTINUE,
        Err(_) => WIMLIB_PROGRESS_STATUS_ABORT,
    }
}

struct VerifyProgressCtx {
    cancel: Option<Arc<AtomicBool>>,
}

/// iterate_dir_tree 用的空回调（只关心路径是否存在，由返回码判断）
unsafe extern "C" fn noop_iterate_cb(_dentry: *const c_void, _ctx: *mut c_void) -> c_int {
    0
}

/// 只读校验进度回调：把完整性校验进度写入全局变量
unsafe extern "C" fn verify_progress_callback(
    msg: c_int,
    info: *const c_void,
    ctx: *mut c_void,
) -> c_int {
    if !ctx.is_null() {
        let state = &*(ctx as *const VerifyProgressCtx);
        if state
            .cancel
            .as_ref()
            .is_some_and(|cancel| cancel.load(Ordering::SeqCst))
        {
            return WIMLIB_PROGRESS_STATUS_ABORT;
        }
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        if info.is_null() {
            return;
        }
        // 不同消息的 info 结构体布局不同：
        // - VERIFY_INTEGRITY (整完整性表)：integrity { total_bytes@0, completed_bytes@8 }
        //   仅在用 CHECK_INTEGRITY 打开时才会收到。
        // - VERIFY_STREAMS  (校验文件数据)：verify_streams {
        //     wimfile@0, total_streams@8, total_bytes@16, completed_streams@24, completed_bytes@32 }
        //   wimlib_verify_wim() 实际发送的是这个消息。
        let (total, completed) = match msg {
            progress_msg::VERIFY_INTEGRITY => (read_u64(info, 0), read_u64(info, 8)),
            progress_msg::VERIFY_STREAMS => (read_u64(info, 16), read_u64(info, 32)),
            _ => return,
        };
        if total > 0 {
            let percent = ((completed as f64 / total as f64) * 100.0).min(100.0) as u8;
            let cur = VERIFY_GLOBAL_PROGRESS.load(Ordering::SeqCst);
            if percent > cur {
                VERIFY_GLOBAL_PROGRESS.store(percent, Ordering::SeqCst);
            }
        }
    }));
    match result {
        Ok(()) => WIMLIB_PROGRESS_STATUS_CONTINUE,
        Err(_) => WIMLIB_PROGRESS_STATUS_ABORT,
    }
}

// ============================================================================
// DLL 加载（共享给 Wimlib 与 WimlibManager）
// ============================================================================

fn find_and_load_dll() -> Result<Library, String> {
    // 先确保 DLL 就位（PE 环境兜底，内置并释放），再尝试加载
    crate::ensure_dll_available();
    let names = ["libwim-15.dll", "wimlib-15.dll", "libwim.dll", "wimlib.dll"];
    let mut last = String::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for n in names {
                let p = dir.join(n);
                if p.exists() {
                    match unsafe { Library::new(&p) } {
                        Ok(l) => return Ok(l),
                        Err(e) => last = format!("{:?}: {}", p, e),
                    }
                }
            }
        }
    }
    for n in names {
        match unsafe { Library::new(n) } {
            Ok(l) => return Ok(l),
            Err(e) => last = format!("{}: {}", n, e),
        }
    }
    Err(format!("无法加载 wimlib DLL（libwim-15.dll 等）：{}", last))
}

macro_rules! load_sym {
    ($lib:expr, $name:literal, $ty:ty) => {{
        let s: libloading::Symbol<$ty> = unsafe {
            $lib.get($name)
                .map_err(|e| format!("符号 {} 解析失败: {}", stringify!($ty), e))?
        };
        *s
    }};
}

fn load_optional_sym<T: Copy>(lib: &Library, name: &[u8]) -> Option<T> {
    unsafe { lib.get::<T>(name).ok().map(|symbol| *symbol) }
}

// ============================================================================
// 只读封装：Wimlib / WimHandle（供 image_verify 使用，保持原 API）
// ============================================================================

pub struct Wimlib {
    _lib: Library,
    global_cleanup: FnGlobalCleanup,
    open_wim: FnOpenWimWithProgress,
    free_wim: FnFree,
    verify_wim: FnVerifyWim,
    get_error_string: FnGetErrorString,
    get_wim_info: FnGetWimInfo,
    get_image_name: FnGetImageName,
    get_image_description: FnGetImageDescription,
    reference_resource_files: FnReferenceResourceFiles,
    set_parallel_decompression: Option<FnSetParallelDecompression>,
}

impl Wimlib {
    pub fn new() -> Result<Self, String> {
        let lib = find_and_load_dll()?;
        let global_init = load_sym!(lib, b"wimlib_global_init\0", FnGlobalInit);
        let global_cleanup = load_sym!(lib, b"wimlib_global_cleanup\0", FnGlobalCleanup);
        let open_wim = load_sym!(
            lib,
            b"wimlib_open_wim_with_progress\0",
            FnOpenWimWithProgress
        );
        let free_wim = load_sym!(lib, b"wimlib_free\0", FnFree);
        let verify_wim = load_sym!(lib, b"wimlib_verify_wim\0", FnVerifyWim);
        let get_error_string = load_sym!(lib, b"wimlib_get_error_string\0", FnGetErrorString);
        let get_wim_info = load_sym!(lib, b"wimlib_get_wim_info\0", FnGetWimInfo);
        let get_image_name = load_sym!(lib, b"wimlib_get_image_name\0", FnGetImageName);
        let get_image_description = load_sym!(
            lib,
            b"wimlib_get_image_description\0",
            FnGetImageDescription
        );
        let reference_resource_files = load_sym!(
            lib,
            b"wimlib_reference_resource_files\0",
            FnReferenceResourceFiles
        );
        let set_parallel_decompression = load_optional_sym::<FnSetParallelDecompression>(
            &lib,
            b"wimlib_set_parallel_decompression\0",
        );

        if !ensure_global_init(global_init) {
            return Err("wimlib 全局初始化失败".to_string());
        }

        Ok(Self {
            _lib: lib,
            global_cleanup,
            open_wim,
            free_wim,
            verify_wim,
            get_error_string,
            get_wim_info,
            get_image_name,
            get_image_description,
            reference_resource_files,
            set_parallel_decompression,
        })
    }

    fn error_message(&self, code: c_int) -> String {
        let msg = unsafe {
            let p = (self.get_error_string)(code);
            utf16_ptr_to_string(p)
        };
        match msg {
            Some(m) if !m.is_empty() => {
                format!("{}（{}，错误码 {}）", m, err_description(code), code)
            }
            _ => format!("{}（错误码 {}）", err_description(code), code),
        }
    }

    pub fn open_wim(&self, path: impl AsRef<Path>) -> Result<WimHandle<'_>, String> {
        self.open_wim_cancellable(path, None)
    }

    pub fn open_wim_cancellable(
        &self,
        path: impl AsRef<Path>,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<WimHandle<'_>, String> {
        VERIFY_GLOBAL_PROGRESS.store(0, Ordering::SeqCst);
        let wpath = path_to_wide(path.as_ref());
        let mut wim: WIMStruct = null_mut();
        let mut progress_ctx = Box::new(VerifyProgressCtx { cancel });
        // 注册校验进度回调（用于后续 verify 的进度上报）
        let rc = unsafe {
            (self.open_wim)(
                wpath.as_ptr(),
                0,
                &mut wim,
                Some(verify_progress_callback),
                &mut *progress_ctx as *mut VerifyProgressCtx as *mut c_void,
            )
        };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.error_message(rc));
        }
        if wim.is_null() {
            return Err("打开 WIM 失败：返回空句柄".to_string());
        }
        if let Some(configure) = self.set_parallel_decompression {
            let (threads, max_memory) = parallel_decompression_policy();
            let rc = unsafe { configure(wim, threads, max_memory) };
            if rc != WIMLIB_ERR_SUCCESS {
                unsafe { (self.free_wim)(wim) };
                return Err(self.error_message(rc));
            }
        }
        Ok(WimHandle {
            wim,
            lib: self,
            _progress_ctx: progress_ctx,
        })
    }

    /// 当前完整性校验进度（0-100）
    pub fn get_global_progress() -> u8 {
        VERIFY_GLOBAL_PROGRESS.load(Ordering::SeqCst)
    }
}

// 不在 Drop 中调用 wimlib_global_cleanup：
// 它是进程级全局操作，多个实例并存时提前 cleanup 会影响其它仍在使用的实例。
// wimlib 文档说明 cleanup 非必需，进程退出即可释放。

pub struct WimHandle<'a> {
    wim: WIMStruct,
    lib: &'a Wimlib,
    _progress_ctx: Box<VerifyProgressCtx>,
}

impl<'a> WimHandle<'a> {
    /// 校验完整性（无完整性表时 wimlib 直接返回成功）
    pub fn verify(&self) -> Result<(), String> {
        self.verify_detailed().map_err(|error| error.to_string())
    }

    /// 校验完整性并保留 wimlib 原始错误码，供调用方只对明确可恢复的资源错误重试。
    pub fn verify_detailed(&self) -> Result<(), WimlibOperationError> {
        let _prio = HighPriorityGuard::new();
        let rc = unsafe { (self.lib.verify_wim)(self.wim, 0) };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(WimlibOperationError {
                code: rc,
                message: self.lib.error_message(rc),
            });
        }
        Ok(())
    }

    /// Reference exact resource-file paths without wildcard expansion.
    pub fn reference_resource_files_exact(&self, paths: &[impl AsRef<Path>]) -> Result<(), String> {
        let wide: Vec<Vec<u16>> = paths
            .iter()
            .map(|path| path_to_wide(path.as_ref()))
            .collect();
        let ptrs: Vec<*const u16> = wide.iter().map(|v| v.as_ptr()).collect();
        let rc = unsafe {
            (self.lib.reference_resource_files)(self.wim, ptrs.as_ptr(), ptrs.len() as c_uint, 0, 0)
        };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.lib.error_message(rc));
        }
        Ok(())
    }

    pub fn get_info(&self) -> Option<WimInfo> {
        let mut info = WimInfo::default();
        let rc = unsafe { (self.lib.get_wim_info)(self.wim, &mut info) };
        if rc == WIMLIB_ERR_SUCCESS {
            Some(info)
        } else {
            None
        }
    }

    pub fn get_image_count(&self) -> i32 {
        self.get_info().map(|i| i.image_count as i32).unwrap_or(-1)
    }

    pub fn get_image_name(&self, index: i32) -> Option<String> {
        unsafe { utf16_ptr_to_string((self.lib.get_image_name)(self.wim, index)) }
    }

    pub fn get_image_description(&self, index: i32) -> Option<String> {
        unsafe { utf16_ptr_to_string((self.lib.get_image_description)(self.wim, index)) }
    }

    pub fn get_image_info(&self, index: i32) -> (String, String) {
        (
            self.get_image_name(index).unwrap_or_default(),
            self.get_image_description(index).unwrap_or_default(),
        )
    }

    /// Read the complete ordered image catalog. Missing optional string properties are
    /// normalized to empty strings, matching wimlib's user-visible metadata semantics.
    pub fn backup_image_catalog(&self) -> Result<BackupImageCatalog, String> {
        let count = self.get_image_count();
        if count <= 0 {
            return Err("backup image contains no image".to_owned());
        }
        let capacity =
            usize::try_from(count).map_err(|_| "backup image count is out of range".to_owned())?;
        let mut images = Vec::with_capacity(capacity);
        for index in 1..=count {
            images.push(BackupImageMetadata::new(
                self.get_image_name(index).unwrap_or_default(),
                self.get_image_description(index).unwrap_or_default(),
            ));
        }
        Ok(BackupImageCatalog::new(images))
    }
}

/// Open and fully verify a WIM/ESD before returning its complete ordered semantic catalog.
pub fn read_verified_backup_catalog(path: &Path) -> Result<BackupImageCatalog, String> {
    let library =
        Wimlib::new().map_err(|error| format!("captured image verifier unavailable: {error}"))?;
    let handle = library
        .open_wim(path)
        .map_err(|error| format!("cannot reopen captured image: {error}"))?;
    handle
        .verify()
        .map_err(|error| format!("captured image verification failed: {error}"))?;
    handle.backup_image_catalog()
}

impl<'a> Drop for WimHandle<'a> {
    fn drop(&mut self) {
        if !self.wim.is_null() {
            unsafe { (self.lib.free_wim)(self.wim) };
        }
    }
}

// ============================================================================
// 读写封装：WimlibManager（替代 wimgapi 的 WimManager）
// ============================================================================

pub struct WimlibManager {
    _lib: Library,
    global_cleanup: FnGlobalCleanup,
    open_wim: FnOpenWimWithProgress,
    create_new_wim: FnCreateNewWim,
    free_wim: FnFree,
    get_error_string: FnGetErrorString,
    get_wim_info: FnGetWimInfo,
    register_progress: FnRegisterProgress,
    extract_image: FnExtractImage,
    extract_paths: FnExtractPaths,
    add_image: FnAddImage,
    write: FnWrite,
    overwrite: FnOverwrite,
    set_output_compression: FnSetOutputCompression,
    set_image_property: FnSetImageProperty,
    split: FnSplit,
    reference_resource_files: FnReferenceResourceFiles,
    iterate_dir_tree: FnIterateDirTree,
    get_xml_data: FnGetXmlData,
    update_image: FnUpdateImage,
    set_parallel_decompression: Option<FnSetParallelDecompression>,
}

impl WimlibManager {
    pub fn new() -> Result<Self, String> {
        let lib = find_and_load_dll()?;
        let global_init = load_sym!(lib, b"wimlib_global_init\0", FnGlobalInit);
        let global_cleanup = load_sym!(lib, b"wimlib_global_cleanup\0", FnGlobalCleanup);
        let open_wim = load_sym!(
            lib,
            b"wimlib_open_wim_with_progress\0",
            FnOpenWimWithProgress
        );
        let create_new_wim = load_sym!(lib, b"wimlib_create_new_wim\0", FnCreateNewWim);
        let free_wim = load_sym!(lib, b"wimlib_free\0", FnFree);
        let get_error_string = load_sym!(lib, b"wimlib_get_error_string\0", FnGetErrorString);
        let get_wim_info = load_sym!(lib, b"wimlib_get_wim_info\0", FnGetWimInfo);
        let register_progress = load_sym!(
            lib,
            b"wimlib_register_progress_function\0",
            FnRegisterProgress
        );
        let extract_image = load_sym!(lib, b"wimlib_extract_image\0", FnExtractImage);
        let extract_paths = load_sym!(lib, b"wimlib_extract_paths\0", FnExtractPaths);
        let add_image = load_sym!(lib, b"wimlib_add_image\0", FnAddImage);
        let write = load_sym!(lib, b"wimlib_write\0", FnWrite);
        let overwrite = load_sym!(lib, b"wimlib_overwrite\0", FnOverwrite);
        let set_output_compression = load_sym!(
            lib,
            b"wimlib_set_output_compression_type\0",
            FnSetOutputCompression
        );
        let set_image_property = load_sym!(lib, b"wimlib_set_image_property\0", FnSetImageProperty);
        let split = load_sym!(lib, b"wimlib_split\0", FnSplit);
        let reference_resource_files = load_sym!(
            lib,
            b"wimlib_reference_resource_files\0",
            FnReferenceResourceFiles
        );
        let iterate_dir_tree = load_sym!(lib, b"wimlib_iterate_dir_tree\0", FnIterateDirTree);
        let get_xml_data = load_sym!(lib, b"wimlib_get_xml_data\0", FnGetXmlData);
        let update_image = load_sym!(lib, b"wimlib_update_image\0", FnUpdateImage);
        let set_parallel_decompression = load_optional_sym::<FnSetParallelDecompression>(
            &lib,
            b"wimlib_set_parallel_decompression\0",
        );

        if !ensure_global_init(global_init) {
            return Err("wimlib 全局初始化失败".to_string());
        }

        Ok(Self {
            _lib: lib,
            global_cleanup,
            open_wim,
            create_new_wim,
            free_wim,
            get_error_string,
            get_wim_info,
            register_progress,
            extract_image,
            extract_paths,
            add_image,
            write,
            overwrite,
            set_output_compression,
            set_image_property,
            split,
            reference_resource_files,
            iterate_dir_tree,
            get_xml_data,
            update_image,
            set_parallel_decompression,
        })
    }

    fn error_message(&self, code: c_int) -> String {
        let msg = unsafe { utf16_ptr_to_string((self.get_error_string)(code)) };
        match msg {
            Some(m) if !m.is_empty() => {
                format!("{}（{}，错误码 {}）", m, err_description(code), code)
            }
            _ => format!("{}（错误码 {}）", err_description(code), code),
        }
    }

    /// 打开 WIM（不带进度）
    fn open(&self, path: &str) -> Result<WIMStruct, String> {
        self.open_detailed(path).map_err(|e| e.to_string())
    }

    fn native_failure(&self, step: ApplyStep, code: i32) -> ApplyError {
        let detail = unsafe { utf16_ptr_to_string((self.get_error_string)(code)) }
            .unwrap_or_else(|| "wimlib did not provide a message".to_owned());
        ApplyError::Wimlib { step, code, detail }
    }

    fn open_detailed(&self, path: &str) -> Result<WIMStruct, ApplyError> {
        let wpath = to_wide(path);
        let mut wim: WIMStruct = null_mut();
        let rc = unsafe { (self.open_wim)(wpath.as_ptr(), 0, &mut wim, None, null_mut()) };
        if rc != WIMLIB_ERR_SUCCESS {
            return Err(self.native_failure(ApplyStep::Open, rc));
        }
        if wim.is_null() {
            return Err(ApplyError::Setup {
                engine: crate::WimEngine::Libwim,
                step: ApplyStep::Open,
                detail: "wimlib returned a null handle".into(),
            });
        }
        if let Some(configure) = self.set_parallel_decompression {
            let (threads, max_memory) = parallel_decompression_policy();
            let rc = unsafe { configure(wim, threads, max_memory) };
            if rc != WIMLIB_ERR_SUCCESS {
                unsafe { (self.free_wim)(wim) };
                return Err(self.native_failure(ApplyStep::Configure, rc));
            }
        }
        Ok(wim)
    }
}

use crate::wim_engine::{ApplyError, ApplyStep};
mod apply;
mod archive;
mod update;
pub use update::WimImageListing;
#[cfg(test)]
mod tests;
