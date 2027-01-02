// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 程序意外退出时留下记录，好找出原因。
//!
//! 平常的日志靠不住：写日志的是另一个线程，进程没了，最后几行也来不及写；访问违例、栈溢出由系统直接结束进程，
//! 日志里什么都没有。这里另外写一个文件，每一行写完就在磁盘上：
//!
//! - Rust 代码出错（panic）：说明、代码位置、线程、调用栈。多半不会让程序退出：界面库会截住，后台线程只结束它自己；
//! - 系统异常：异常代码、地址、线程、调用栈，再加一份小型转储（`.dmp`），然后告诉用户。
//!
//! 调用栈写成“模块+偏移”，用发布时留下的符号文件能还原到代码行。每行的格式和平常的日志一样，
//! [`crate::feedback`] 直接就能从里面提取错误报告。转储里可能有用户的内容，只留在本机，不发送也不打包。
//!
//! 出错时堆可能已经坏了，或者出错的线程正拿着堆的锁。所以文件先打开好，最要紧的一行由出错的线程用固定的缓冲区写；
//! 要用到堆的（调用栈、转储、弹窗）交给事先建好的另一个线程，它卡住了也最多等 15 秒。
use std::fmt::Write as _;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;

/// 一次运行最多记这么多次：界面会反复重试，不能写个不停
const MAX_RECORDS: usize = 20;
/// 文件夹里最多留几份转储
const MAX_DUMPS: usize = 3;
/// 没出错时一直是空的；出错以后改名成 `crash-日期-时间.log`
const WAITING: &str = "crash.tmp";
const PREFIX: &str = "crash-";
const SENT: &str = ".sent.log";

pub struct Options {
    /// 写到哪个文件夹；None = 不写文件
    pub folder: Option<PathBuf>,
    /// 写在最前面：软件和 Windows 的版本
    pub environment: String,
    /// 程序要关掉时，用这个参数把自己再开一份来告诉用户，后面跟着写好的文件；出错的这个马上结束，不留在那里接着做事。
    /// None = 不另开
    pub notice: Option<&'static str>,
    /// 不另开、或者开不起来时用系统消息框：给用户看的标题和说明。None = 不弹窗
    pub explain: Option<Explain>,
}

pub type Explain = fn(Option<&Path>) -> (String, String);

struct Sink {
    file: File,
    folder: PathBuf,
    environment: Vec<u8>,
}

static TELL: OnceLock<(Option<&'static str>, Option<Explain>)> = OnceLock::new();
static SINK: OnceLock<Option<Sink>> = OnceLock::new();
/// 改名以后的文件
static PUBLISHED: OnceLock<PathBuf> = OnceLock::new();
static RECORDS: AtomicUsize = AtomicUsize::new(0);

/// 从现在起，出错就留下记录。一个进程只装一次；同一个文件夹同时只能有一个进程用
pub fn install(options: Options) {
    let mut environment = Line::default();
    environment.head("INFO", "crash.rs:0");
    let _ = write!(
        environment,
        "[诊断环境] 软件版本: {}",
        options.environment.replace(['\r', '\n'], " ")
    );
    let sink = options.folder.and_then(|folder| {
        open(&folder)
            .map_err(|error| log::warn!("[CRASH] 无法准备出错记录: {error}"))
            .ok()
            .map(|file| Sink {
                file,
                folder,
                environment: environment.finish().to_vec(),
            })
    });
    if SINK.set(sink).is_err() || TELL.set((options.notice, options.explain)).is_err() {
        return;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        on_panic(info);
        previous(info);
    }));
    #[cfg(windows)]
    system::install();
}

/// 程序正常结束：没出过错的话，空文件不用留着
pub fn finish() {
    if let Some(Some(sink)) = SINK.get() {
        if RECORDS.load(Ordering::Acquire) == 0 {
            let _ = std::fs::remove_file(sink.folder.join(WAITING));
        }
    }
}

/// 告诉用户程序要关掉了；已经说过就不再说。主线程 panic 以后、退出之前调用
pub fn explain() {
    tell(show);
}

/// 能另开一份就另开一份，不能时交给 `show`
fn tell(show: impl FnOnce(&str, &str)) {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if TOLD.swap(true, Ordering::AcqRel) {
        return;
    }
    let Some((notice, explain)) = TELL.get() else {
        return;
    };
    let record = PUBLISHED.get().map(PathBuf::as_path);
    let opened = notice.is_some_and(|argument| {
        std::env::current_exe().is_ok_and(|program| {
            std::process::Command::new(program)
                .arg(argument)
                .args(record)
                .spawn()
                .is_ok()
        })
    });
    if let Some(explain) = explain.filter(|_| !opened) {
        let (title, text) = explain(record);
        show(&title, &text);
    }
}

/// 还没有发送过的记录，新的在前
pub fn unsent(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            (name, entry.path())
        })
        .filter(|(name, _)| {
            name.starts_with(PREFIX) && name.ends_with(".log") && !name.ends_with(SENT)
        })
        .collect();
    found.sort_by(|a, b| b.cmp(a));
    found.into_iter().map(|(_, path)| path).collect()
}

/// 发送过了：改个名字，不再发第二次，文件还留着
pub fn mark_sent(path: &Path) {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    if let Err(error) = std::fs::rename(path, path.with_file_name(format!("{name}{SENT}"))) {
        log::warn!("[CRASH] 无法标记已发送的记录: {error}");
    }
}

/// 建好等着用的空文件。上次出错时没来得及改名的，先改名留下来
fn open(folder: &Path) -> std::io::Result<File> {
    std::fs::create_dir_all(folder)?;
    let waiting = folder.join(WAITING);
    if std::fs::metadata(&waiting).is_ok_and(|metadata| metadata.len() > 0) {
        let _ = std::fs::rename(&waiting, unused_name(folder));
    }
    File::create(waiting)
}

/// `crash-20270102-101530.log`；同一秒里有了就往后排
fn unused_name(folder: &Path) -> PathBuf {
    let now = Time::local();
    let stem = format!(
        "{PREFIX}{:04}{:02}{:02}-{:02}{:02}{:02}",
        now.year, now.month, now.day, now.hour, now.minute, now.second
    );
    (1..100)
        .map(|n| match n {
            1 => folder.join(format!("{stem}.log")),
            n => folder.join(format!("{stem}-{n}.log")),
        })
        .find(|path| !path.exists())
        .unwrap_or_else(|| folder.join(format!("{stem}-{}.log", std::process::id())))
}

/// 写完一条以后改名。文件一直开着，改名不影响接着写
fn publish() -> Option<&'static PathBuf> {
    let sink = SINK.get()?.as_ref()?;
    if PUBLISHED.get().is_none() {
        let target = unused_name(&sink.folder);
        if std::fs::rename(sink.folder.join(WAITING), &target).is_ok() {
            let _ = PUBLISHED.set(target);
        }
    }
    PUBLISHED.get()
}

/// 开始一条新记录；记得太多了返回 false。不用堆
fn begin() -> bool {
    let count = RECORDS.fetch_add(1, Ordering::AcqRel);
    if let Some(Some(sink)) = SINK.get() {
        if count == 0 {
            let _ = (&sink.file).write_all(&sink.environment);
        }
    }
    count < MAX_RECORDS
}

/// 不用堆
fn emit(line: &mut Line) {
    if let Some(Some(sink)) = SINK.get() {
        let _ = (&sink.file).write_all(line.finish());
    }
}

fn on_panic(info: &std::panic::PanicHookInfo) {
    let location = info.location();
    let message = info
        .payload()
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| info.payload().downcast_ref::<String>().cloned())
        .unwrap_or_default();
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("未命名");
    // 平常的日志里也写一份，多半来得及；不带这里的标记，免得同一个错误报告两次
    log::error!(
        "[PANIC] 线程 {thread} 出错，位于 {}：{message}",
        location.map_or_else(|| "未知位置".into(), ToString::to_string)
    );
    if !begin() {
        return;
    }
    #[cfg(windows)]
    for (at, address) in system::stack_here().into_iter().enumerate() {
        frame(at, address);
    }
    let (file, line_number) = location.map_or(("unknown.rs", 0), |l| (l.file(), l.line()));
    let mut line = Line::default();
    line.head("ERROR", format_args!("{file}:{line_number}"));
    let _ = write!(
        line,
        "[CRASH] {file} 线程 {thread}：{}",
        message.replace(['\r', '\n'], " ")
    );
    emit(&mut line);
    publish();
    // 接下来进程会被直接结束，不会再有别的机会告诉用户
    if message.starts_with("panic in a function that cannot unwind")
        || message.starts_with("panic in a destructor during cleanup")
    {
        explain();
    }
}

/// 调用栈的一层
#[cfg(windows)]
fn frame(at: usize, address: usize) {
    let mut line = Line::default();
    line.head("INFO", "crash.rs:0");
    let _ = write!(line, "#{at} {}", system::place(address));
    emit(&mut line);
}

/// 一行文字，放在固定大小的缓冲区里；放不下的截掉
struct Line {
    bytes: [u8; 1400],
    used: usize,
}

impl Default for Line {
    fn default() -> Self {
        Line::new()
    }
}

impl Line {
    const fn new() -> Self {
        Line {
            bytes: [0; 1400],
            used: 0,
        }
    }

    /// 和平常的日志一样的开头：时间、级别、模块、代码位置
    fn head(&mut self, level: &str, place: impl std::fmt::Display) {
        let now = Time::utc();
        let _ = write!(
            self,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}000Z {level:>5} lr_core::crash: {place}: ",
            now.year, now.month, now.day, now.hour, now.minute, now.second, now.millisecond
        );
    }

    fn finish(&mut self) -> &[u8] {
        // 留了两个字节给换行，记事本在 Windows 7 上只认 CRLF
        self.bytes[self.used..self.used + 2].copy_from_slice(b"\r\n");
        &self.bytes[..self.used + 2]
    }
}

impl std::fmt::Write for Line {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let mut end = text.len().min(self.bytes.len() - 2 - self.used);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        self.bytes[self.used..self.used + end].copy_from_slice(&text.as_bytes()[..end]);
        self.used += end;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Time {
    year: u16,
    month: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    millisecond: u16,
}

#[cfg(windows)]
impl Time {
    fn utc() -> Time {
        Self::from(unsafe { windows::Win32::System::SystemInformation::GetSystemTime() })
    }
    fn local() -> Time {
        Self::from(unsafe { windows::Win32::System::SystemInformation::GetLocalTime() })
    }
}

#[cfg(windows)]
impl From<windows::Win32::Foundation::SYSTEMTIME> for Time {
    fn from(time: windows::Win32::Foundation::SYSTEMTIME) -> Self {
        Time {
            year: time.wYear,
            month: time.wMonth,
            day: time.wDay,
            hour: time.wHour,
            minute: time.wMinute,
            second: time.wSecond,
            millisecond: time.wMilliseconds,
        }
    }
}

#[cfg(not(windows))]
impl Time {
    fn utc() -> Time {
        Time::default()
    }
    fn local() -> Time {
        Time::default()
    }
}

/// 系统自带的消息框：界面库可能就是出错的地方，不用它
#[cfg(windows)]
fn show(title: &str, text: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_SETFOREGROUND, MB_TOPMOST,
    };
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() };
    let (title, text) = (wide(title), wide(text));
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

#[cfg(not(windows))]
fn show(_: &str, _: &str) {}

#[cfg(windows)]
mod system {
    use super::{begin, emit, frame, publish, tell, Line, MAX_DUMPS, PREFIX};
    use std::cell::UnsafeCell;
    use std::ffi::c_void;
    use std::fmt::Write as _;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicPtr, AtomicU32, Ordering};

    use windows::core::{s, PCWSTR};
    use windows::Win32::Foundation::{BOOL, HANDLE, HMODULE, WAIT_OBJECT_0};
    use windows::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, RtlCaptureStackBackTrace, RtlLookupFunctionEntry,
        RtlVirtualUnwind, SetUnhandledExceptionFilter, CONTEXT, EXCEPTION_CONTINUE_SEARCH,
        EXCEPTION_EXECUTE_HANDLER, EXCEPTION_POINTERS, EXCEPTION_RECORD,
        MINIDUMP_EXCEPTION_INFORMATION, UNW_FLAG_NHANDLER,
    };
    use windows::Win32::System::LibraryLoader::{
        GetModuleFileNameW, GetModuleHandleExW, GetModuleHandleW, GetProcAddress, LoadLibraryW,
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, SetEvent,
        SetThreadStackGuarantee, Sleep, WaitForSingleObject, INFINITE,
    };

    /// 最多记多少层调用
    const DEPTH: usize = 48;
    /// 记录的线程最多做这么久，超时就不等了
    const PATIENCE: u32 = 15_000;
    /// 窗口过程里的异常穿过内核以后，系统换成这个代码重新抛出，原来的位置就丢了
    const USER_CALLBACK: u32 = 0xC000_041D;

    /// 第一个出错的线程已经在处理了
    static HANDLING: AtomicBool = AtomicBool::new(false);
    static INFO: AtomicPtr<EXCEPTION_POINTERS> = AtomicPtr::new(std::ptr::null_mut());
    static THREAD: AtomicU32 = AtomicU32::new(0);
    static RECORDER: AtomicU32 = AtomicU32::new(0);
    /// 三个事件：有异常要记、记完了、用户看完了
    static START: AtomicIsize = AtomicIsize::new(0);
    static RECORDED: AtomicIsize = AtomicIsize::new(0);
    static DONE: AtomicIsize = AtomicIsize::new(0);
    /// 出错的线程写的那一行放在这里
    struct FirstLine(UnsafeCell<Line>);
    // 只有抢到 `HANDLING` 的线程用
    unsafe impl Sync for FirstLine {}
    static FIRST_LINE: FirstLine = FirstLine(UnsafeCell::new(Line::new()));
    /// 程序自己在内存里的范围；其他模块要查，查的时候要拿锁
    static OWN: (AtomicIsize, AtomicIsize) = (AtomicIsize::new(0), AtomicIsize::new(0));

    /// 最近一次严重的异常，出错的当时就记下来（见 [`USER_CALLBACK`]）
    struct Latest {
        thread: AtomicU32,
        record: UnsafeCell<EXCEPTION_RECORD>,
        context: UnsafeCell<Aligned>,
        pointers: UnsafeCell<EXCEPTION_POINTERS>,
    }
    /// `windows` 里的 CONTEXT 没有标对齐，系统要求 16 字节
    #[derive(Clone, Copy)]
    #[repr(C, align(16))]
    struct Aligned(CONTEXT);
    // 写的时候先用 `thread` 占住，别的线程看到不是自己的就不读
    unsafe impl Sync for Latest {}
    static LATEST: Latest = Latest {
        thread: AtomicU32::new(0),
        record: UnsafeCell::new(unsafe { std::mem::zeroed() }),
        context: UnsafeCell::new(unsafe { std::mem::zeroed() }),
        pointers: UnsafeCell::new(unsafe { std::mem::zeroed() }),
    };

    pub(super) fn install() {
        unsafe {
            if let Ok(module) = GetModuleHandleW(None) {
                OWN.0.store(module.0 as isize, Ordering::Release);
                OWN.1.store(image_size(module), Ordering::Release);
            }
            for event in [&START, &RECORDED, &DONE] {
                if let Ok(handle) = CreateEventW(None, true, false, PCWSTR::null()) {
                    event.store(handle.0 as isize, Ordering::Release);
                }
            }
            let _ = std::thread::Builder::new()
                .name("crash".into())
                .spawn(recorder);
            // 现在这个线程画界面，调用层次最深：溢出时给上面的处理多留一些栈（别的线程标准库留了 20 KB）
            let mut reserve = 64 * 1024;
            let _ = SetThreadStackGuarantee(&mut reserve);
            AddVectoredExceptionHandler(1, Some(remember));
            SetUnhandledExceptionFilter(Some(on_exception));
        }
    }

    /// 模块占多大（PE 头里的 SizeOfImage）
    unsafe fn image_size(module: HMODULE) -> isize {
        let base = module.0 as *const u8;
        let header = base.add(0x3C).cast::<u32>().read_unaligned() as usize;
        base.add(header + 24 + 56).cast::<u32>().read_unaligned() as isize
    }

    fn event(event: &AtomicIsize) -> HANDLE {
        HANDLE(event.load(Ordering::Acquire) as *mut c_void)
    }

    fn is_serious(code: u32) -> bool {
        matches!(
            code,
            0xC000_0005 | 0xC000_0006 | 0xC000_001D | 0xC000_0094..=0xC000_0096 | 0xC000_00FD
        )
    }

    /// 每个异常都先到这里，包括后面有人接住的。只记下来，不处理
    unsafe extern "system" fn remember(info: *mut EXCEPTION_POINTERS) -> i32 {
        let record = (*info).ExceptionRecord;
        if is_serious((*record).ExceptionCode.0 as u32) && !HANDLING.load(Ordering::Acquire) {
            LATEST.thread.store(0, Ordering::Release);
            std::ptr::copy_nonoverlapping(record, LATEST.record.get(), 1);
            let context = LATEST.context.get().cast::<CONTEXT>();
            std::ptr::copy_nonoverlapping((*info).ContextRecord, context, 1);
            LATEST.thread.store(GetCurrentThreadId(), Ordering::Release);
        }
        EXCEPTION_CONTINUE_SEARCH
    }

    /// 没有人接住的异常，进程要结束了。这时还在出错的线程里，栈可能只剩几 KB，不能用堆
    unsafe extern "system" fn on_exception(info: *const EXCEPTION_POINTERS) -> i32 {
        let thread = GetCurrentThreadId();
        if HANDLING.swap(true, Ordering::AcqRel) {
            // 记录的线程自己也出错了：没有别的办法，结束。其他线程等着，进程会一起结束
            if thread != RECORDER.load(Ordering::Acquire) {
                Sleep(INFINITE);
            }
            return EXCEPTION_EXECUTE_HANDLER;
        }
        let mut info = info.cast_mut();
        let code = (*(*info).ExceptionRecord).ExceptionCode.0 as u32;
        if code == USER_CALLBACK && LATEST.thread.load(Ordering::Acquire) == thread {
            *LATEST.pointers.get() = EXCEPTION_POINTERS {
                ExceptionRecord: LATEST.record.get(),
                ContextRecord: LATEST.context.get().cast(),
            };
            info = LATEST.pointers.get();
        }
        begin();
        // 栈溢出时只剩不到 20 KB，缓冲区不放在栈上；只有第一个出错的线程走到这里
        let line = &mut *FIRST_LINE.0.get();
        reason(&*(*info).ExceptionRecord, thread, &own_offset, line);
        INFO.store(info, Ordering::Release);
        THREAD.store(thread, Ordering::Release);
        if RECORDER.load(Ordering::Acquire) != 0 {
            let _ = SetEvent(event(&START));
            if WaitForSingleObject(event(&RECORDED), PATIENCE) == WAIT_OBJECT_0 {
                WaitForSingleObject(event(&DONE), INFINITE);
            }
        }
        EXCEPTION_EXECUTE_HANDLER
    }

    /// 写一行“为什么”；`place` 把地址写成看得懂的样子
    fn reason(
        record: &EXCEPTION_RECORD,
        thread: u32,
        place: &dyn Fn(usize, &mut Line),
        line: &mut Line,
    ) {
        let code = record.ExceptionCode.0 as u32;
        line.head("ERROR", "crash.rs:0");
        let _ = write!(line, "[CRASH] {} {code:#X} 位于 ", describe(code));
        place(record.ExceptionAddress as usize, line);
        if matches!(code, 0xC000_0005 | 0xC000_0006) && record.NumberParameters >= 2 {
            let what = match record.ExceptionInformation[0] {
                0 => "读取",
                1 => "写入",
                _ => "执行",
            };
            let _ = write!(line, "，{what} {:#X}", record.ExceptionInformation[1]);
        }
        let _ = write!(line, "，线程 {thread}");
        emit(line);
    }

    fn describe(code: u32) -> &'static str {
        match code {
            0xC000_0005 => "访问违例",
            0xC000_0006 => "读取文件内容失败（磁盘或网络断开）",
            0xC000_001D => "非法指令",
            0xC000_0094 => "整数除以零",
            0xC000_00FD => "栈溢出",
            0xC06D_007E => "找不到 DLL",
            0xC06D_007F => "找不到 DLL 里的函数",
            0xE06D_7363 => "C++ 异常",
            USER_CALLBACK => "窗口过程里的异常",
            _ => "异常",
        }
    }

    /// 在程序自己里面的写成偏移，其余只写地址。不用堆，也不拿锁
    fn own_offset(address: usize, line: &mut Line) {
        let base = OWN.0.load(Ordering::Acquire) as usize;
        let size = OWN.1.load(Ordering::Acquire) as usize;
        let _ = match address.checked_sub(base).filter(|offset| *offset < size) {
            Some(offset) => write!(line, "程序+{offset:#X}"),
            None => write!(line, "{address:#X}"),
        };
    }

    /// `LetRecovery.exe+0x1A2B3C`
    pub(super) fn place(address: usize) -> String {
        let mut module = HMODULE::default();
        let mut name = [0_u16; 512];
        let found = unsafe {
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                    | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                PCWSTR(address as *const u16),
                &mut module,
            )
            .is_ok()
        };
        // 出错处理里不能再出错：查到的模块不对时只写地址
        let Some(offset) = address.checked_sub(module.0 as usize).filter(|_| found) else {
            return format!("{address:#X}");
        };
        let length = unsafe { GetModuleFileNameW(module, &mut name) } as usize;
        let name = String::from_utf16_lossy(&name[..length.min(name.len())]);
        // 只要文件名：路径里可能有用户名
        let name = name.rsplit(['\\', '/']).next().unwrap_or_default();
        format!("{name}+{offset:#X}")
    }

    /// 现在这个线程的调用栈
    pub(super) fn stack_here() -> Vec<usize> {
        let mut frames = [std::ptr::null_mut(); DEPTH];
        let count = unsafe { RtlCaptureStackBackTrace(1, &mut frames, None) };
        frames[..usize::from(count)]
            .iter()
            .map(|address| *address as usize)
            .collect()
    }

    /// 出错的线程的调用栈：从出错时的寄存器一层层往回推，只读内存
    unsafe fn stack_from(context: &CONTEXT) -> Vec<usize> {
        let mut context = Aligned(*context);
        let now = &mut context.0;
        let mut frames = vec![now.Rip as usize];
        while frames.len() < DEPTH {
            let mut base = 0;
            let function = RtlLookupFunctionEntry(now.Rip, &mut base, None);
            if function.is_null() {
                // 没有展开信息的（叶子函数，或者跳到了不是代码的地方）：返回地址就在栈顶
                now.Rip = (now.Rsp as *const u64).read_unaligned();
                now.Rsp += 8;
            } else {
                let (mut data, mut establisher) = (std::ptr::null_mut(), 0);
                RtlVirtualUnwind(
                    UNW_FLAG_NHANDLER,
                    base,
                    now.Rip,
                    function,
                    now,
                    &mut data,
                    &mut establisher,
                    None,
                );
            }
            if now.Rip == 0 {
                break;
            }
            frames.push(now.Rip as usize);
        }
        frames
    }

    type WriteDump = unsafe extern "system" fn(
        HANDLE,
        u32,
        HANDLE,
        i32,
        *const MINIDUMP_EXCEPTION_INFORMATION,
        *const c_void,
        *const c_void,
    ) -> BOOL;

    /// 等着记异常的线程
    fn recorder() {
        unsafe {
            RECORDER.store(GetCurrentThreadId(), Ordering::Release);
            // 先加载好：出错以后加载 DLL 的锁可能拿不到
            let write_dump = crate::windows_compat::system_directory()
                .ok()
                .and_then(|folder| {
                    let path: Vec<u16> = folder
                        .join("dbghelp.dll")
                        .as_os_str()
                        .encode_wide()
                        .chain(Some(0))
                        .collect();
                    LoadLibraryW(PCWSTR(path.as_ptr())).ok()
                })
                .and_then(|library| GetProcAddress(library, s!("MiniDumpWriteDump")))
                .map(|address| std::mem::transmute::<_, WriteDump>(address));
            WaitForSingleObject(event(&START), INFINITE);
            let info = INFO.load(Ordering::Acquire);
            let thread = THREAD.load(Ordering::Acquire);
            for (at, address) in stack_from(&*(*info).ContextRecord).into_iter().enumerate() {
                frame(at, address);
            }
            let full = |address, line: &mut Line| {
                let _ = line.write_str(&place(address));
            };
            reason(
                &*(*info).ExceptionRecord,
                thread,
                &full,
                &mut Line::default(),
            );
            let file = publish();
            if let (Some(file), Some(write_dump)) = (file, write_dump) {
                dump(&file.with_extension("dmp"), write_dump, info, thread);
            }
            tell(|title, text| {
                // 说明已经准备好了，接下来等用户看完，多久都行
                let _ = SetEvent(event(&RECORDED));
                super::show(title, text);
            });
            let _ = SetEvent(event(&RECORDED));
            let _ = SetEvent(event(&DONE));
        }
    }

    unsafe fn dump(path: &Path, write: WriteDump, info: *mut EXCEPTION_POINTERS, thread: u32) {
        // 线程的栈、寄存器、模块列表，加上栈里指针指向的一小块内存：几 MB 以内
        const KIND: i32 = 0x0020 | 0x0040 | 0x1000;
        let Ok(file) = std::fs::File::create(path) else {
            return;
        };
        let exception = MINIDUMP_EXCEPTION_INFORMATION {
            ThreadId: thread,
            ExceptionPointers: info,
            ClientPointers: false.into(),
        };
        let written = write(
            GetCurrentProcess(),
            GetCurrentProcessId(),
            HANDLE(file.as_raw_handle()),
            KIND,
            &exception,
            std::ptr::null(),
            std::ptr::null(),
        );
        drop(file);
        if !written.as_bool() {
            let _ = std::fs::remove_file(path);
        }
        if let Some(folder) = path.parent() {
            remove_old_dumps(folder);
        }
    }

    pub(super) fn remove_old_dumps(folder: &Path) {
        let mut dumps: Vec<_> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                name.starts_with(PREFIX) && name.ends_with(".dmp")
            })
            .collect();
        // 名字里是日期和时间
        dumps.sort();
        for old in dumps.iter().rev().skip(MAX_DUMPS) {
            let _ = std::fs::remove_file(old);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_line_is_cut_at_a_character_and_still_ends() {
        let mut line = Line::default();
        line.head("ERROR", "a.rs:1");
        let _ = write!(line, "{}", "字".repeat(1000));
        let bytes = line.finish();
        assert!(bytes.len() <= 1400 && bytes.ends_with(b"\r\n"));
        assert!(std::str::from_utf8(bytes).unwrap().contains("字字"));
    }

    #[test]
    fn only_unsent_records_are_offered() {
        let folder = std::env::temp_dir().join(format!("lr-crash-list-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in [
            "crash-20270101-000000.log",
            "crash-20270102-000000.log",
            "crash-20270103-000000.sent.log",
            "crash-20270103-000000.dmp",
            "crash.tmp",
            "LetRecovery.2027-01-01.log",
        ] {
            std::fs::write(folder.join(name), "x").unwrap();
        }
        let found = unsent(&folder);
        assert_eq!(found.len(), 2);
        assert!(found[0].ends_with("crash-20270102-000000.log"));
        mark_sent(&found[0]);
        assert_eq!(unsent(&folder).len(), 1);
        assert!(folder.join("crash-20270102-000000.sent.log").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// 真的出错一次：把测试程序自己再开一份，让它按 `LR_CRASH_TEST` 说的出错
    #[cfg(windows)]
    #[test]
    fn child() {
        let Some(kind) = std::env::var_os("LR_CRASH_TEST") else {
            return;
        };
        install(Options {
            folder: std::env::var_os("LR_CRASH_FOLDER").map(PathBuf::from),
            environment: "version=test".into(),
            notice: None,
            explain: None,
        });
        // 等记录的线程准备好
        std::thread::sleep(std::time::Duration::from_millis(300));
        #[inline(never)]
        fn deeper(n: u64) -> u64 {
            let block = std::hint::black_box([n; 512]);
            if std::hint::black_box(n) == u64::MAX {
                return 0;
            }
            block[(n % 512) as usize] + deeper(n + 1)
        }
        extern "C" fn cannot_unwind() {
            panic!("不能穿过去");
        }
        let run = |f: fn()| {
            std::thread::Builder::new()
                .name("worker".into())
                .spawn(f)
                .unwrap()
                .join()
        };
        match kind.to_str().unwrap() {
            "panic" => {
                assert!(run(|| panic!("故意的 {}", 7)).is_err());
                finish();
            }
            "access" => {
                let _ = run(|| unsafe {
                    std::ptr::write_volatile(std::hint::black_box(0x10 as *mut u32), 1)
                });
            }
            "stack" => {
                let _ = run(|| {
                    std::hint::black_box(deeper(0));
                });
            }
            "abort" => {
                // 两种函数的调用约定不同，不能直接传
                let _ = run(|| {
                    cannot_unwind();
                });
            }
            _ => finish(),
        }
    }

    #[cfg(windows)]
    #[test]
    fn real_failures_leave_a_record() {
        let run = |kind: &str| {
            let folder =
                std::env::temp_dir().join(format!("lr-crash-{kind}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "crash::tests::child", "--nocapture"])
                .env("LR_CRASH_TEST", kind)
                .env("LR_CRASH_FOLDER", &folder)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap();
            let records = unsent(&folder);
            let text = records
                .first()
                .map(|path| std::fs::read_to_string(path).unwrap())
                .unwrap_or_default();
            let dump = records
                .first()
                .is_some_and(|path| path.with_extension("dmp").exists());
            let left = std::fs::read_dir(&folder).unwrap().count();
            std::fs::remove_dir_all(&folder).unwrap();
            (status.success(), text, dump, left)
        };
        // 没出错：什么都不留下
        let (ok, text, _, left) = run("none");
        assert!(ok && text.is_empty() && left == 0);
        // 后台线程 panic：程序接着用，原因和位置都有
        let (ok, text, dump, _) = run("panic");
        assert!(ok && !dump, "{text}");
        assert!(text.contains("故意的 7") && text.contains("线程 worker"));
        assert!(text.contains("crash.rs") && text.contains("version=test"));
        let report = crate::feedback::build_report(&text, "v1", "normal").unwrap();
        assert_eq!(report.errors.len(), 1);
        assert!(!report.context.is_empty() && !report.environment.is_empty());
        // 系统异常：进程没了，记录和转储还在
        for (kind, words) in [
            ("access", &["访问违例 0xC0000005", "写入 0x10"][..]),
            ("stack", &["栈溢出 0xC00000FD"][..]),
        ] {
            let (ok, text, dump, _) = run(kind);
            assert!(!ok && dump, "{kind}: {text}");
            for word in words {
                assert!(text.contains(word), "{kind}: {text}");
            }
            let own = std::env::current_exe().unwrap();
            let own = own.file_name().unwrap().to_string_lossy().into_owned();
            assert!(text.contains(&format!("{own}+0x")), "{kind}: {text}");
            assert!(crate::feedback::build_report(&text, "v1", "normal").is_some());
        }
        // 不能展开的 panic：系统直接结束进程，原因已经写下来了
        let (ok, text, _, _) = run("abort");
        assert!(!ok && text.contains("不能穿过去"), "{text}");
    }
}
