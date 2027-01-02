//! 系统接口层：除 kernel32 外所有系统 DLL 均在运行期按 System32 全路径 LoadLibraryW + GetProcAddress；缺失返回 None → 上层降级。
//! 不使用 LOAD_LIBRARY_SEARCH_SYSTEM32（Win7 SP1 未装 KB2533623 时该标志不可用）。支持 --simulate-missing=a.dll,b.dll 模拟缺失。
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
use std::ffi::c_void;
pub type HANDLE = isize;
pub type HWND = isize;
pub type HDC = isize;
pub type HMODULE = isize;
pub type HIMC = isize;
pub type BOOL = i32;
pub type HRESULT = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[link(name = "kernel32")]
extern "system" {
    pub fn LoadLibraryW(name: *const u16) -> HMODULE;
    pub fn GetProcAddress(m: HMODULE, name: *const u8) -> *mut c_void;
    pub fn GetSystemDirectoryW(buf: *mut u16, n: u32) -> u32;
    pub fn GetWindowsDirectoryW(buf: *mut u16, n: u32) -> u32;
    pub fn GetModuleHandleW(name: *const u16) -> HMODULE;
    pub fn QueryPerformanceCounter(v: *mut i64) -> BOOL;
    pub fn QueryPerformanceFrequency(v: *mut i64) -> BOOL;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
    pub fn GlobalLock(h: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(h: HANDLE) -> BOOL;
    pub fn GlobalFree(h: HANDLE) -> HANDLE;
    pub fn Sleep(ms: u32);
    pub fn CreateFileW(name: *const u16, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, tmpl: HANDLE) -> HANDLE;
    pub fn GetFileSizeEx(h: HANDLE, size: *mut i64) -> BOOL;
    pub fn ReadFile(h: HANDLE, buf: *mut c_void, n: u32, read: *mut u32, ov: *mut c_void) -> BOOL;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn CreateFileMappingW(h: HANDLE, sa: *mut c_void, protect: u32, size_hi: u32, size_lo: u32, name: *const u16) -> HANDLE;
    pub fn MapViewOfFile(h: HANDLE, access: u32, off_hi: u32, off_lo: u32, n: usize) -> *mut c_void;
    pub fn ExitProcess(code: u32) -> !;
    pub fn GetUserDefaultUILanguage() -> u16;
}
/// 把文件只读映射进内存，进程结束前不解除（字体用）。映射页是文件的共享页、用到才调入：不算进程的私有内存
///（任务管理器“内存”列），也不会在启动时把几十 MB 的字体整份读进堆里。CreateFileMappingW / MapViewOfFile 自 XP 起就有。
pub fn map_file(p: &std::path::Path) -> Option<&'static [u8]> {
    let w: Vec<u16> = p.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        // GENERIC_READ；共享读 + 删除（不妨碍系统更新替换字体文件）；OPEN_EXISTING
        let h = CreateFileW(w.as_ptr(), 0x8000_0000, 1 | 4, std::ptr::null_mut(), 3, 0x80, 0);
        if h == -1 || h == 0 { return None; }
        let mut size = 0i64;
        if GetFileSizeEx(h, &mut size) == 0 || size <= 0 || size >= (1i64 << 31) { CloseHandle(h); return None; }
        // PAGE_READONLY；映射对象持有文件，视图持有映射对象，两个句柄都可以马上关
        let m = CreateFileMappingW(h, std::ptr::null_mut(), 0x02, 0, 0, std::ptr::null());
        CloseHandle(h);
        if m == 0 || m == -1 { return None; }
        let v = MapViewOfFile(m, 0x0004, 0, 0, 0);
        CloseHandle(m);
        if v.is_null() { return None; }
        Some(std::slice::from_raw_parts(v as *const u8, size as usize))
    }
}
/// kernel32 直接读文件（GENERIC_READ, FILE_SHARE_READ, OPEN_EXISTING）。
pub fn read_file(p: &std::path::Path) -> Option<Vec<u8>> {
    let w: Vec<u16> = p.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        let h = CreateFileW(w.as_ptr(), 0x8000_0000, 1, std::ptr::null_mut(), 3, 0x80, 0);
        if h == -1 || h == 0 { return None; }
        let mut size = 0i64;
        let mut out = None;
        if GetFileSizeEx(h, &mut size) != 0 && size > 0 && size < (1i64 << 31) {
            let mut buf = vec![0u8; size as usize];
            let mut got = 0usize;
            while got < buf.len() {
                let mut n = 0u32;
                let chunk = (buf.len() - got).min(1 << 24) as u32;
                if ReadFile(h, buf.as_mut_ptr().add(got) as *mut c_void, chunk, &mut n, std::ptr::null_mut()) == 0 || n == 0 { break; }
                got += n as usize;
            }
            if got == buf.len() { out = Some(buf); }
        }
        CloseHandle(h);
        out
    }
}

#[repr(C)] pub struct WNDCLASSEXW { pub cbSize: u32, pub style: u32, pub lpfnWndProc: WNDPROC, pub cbClsExtra: i32, pub cbWndExtra: i32, pub hInstance: HMODULE, pub hIcon: isize, pub hCursor: isize, pub hbrBackground: isize, pub lpszMenuName: *const u16, pub lpszClassName: *const u16, pub hIconSm: isize }
#[repr(C)] #[derive(Default, Clone, Copy)] pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)] #[derive(Default, Clone, Copy)] pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[repr(C)] pub struct MSG { pub hwnd: HWND, pub message: u32, pub wParam: WPARAM, pub lParam: LPARAM, pub time: u32, pub pt: POINT, pub lPrivate: u32 }
#[repr(C)] pub struct PAINTSTRUCT { pub hdc: HDC, pub fErase: BOOL, pub rcPaint: RECT, pub fRestore: BOOL, pub fIncUpdate: BOOL, pub rgbReserved: [u8; 32] }
#[repr(C)] pub struct BITMAPINFOHEADER { pub biSize: u32, pub biWidth: i32, pub biHeight: i32, pub biPlanes: u16, pub biBitCount: u16, pub biCompression: u32, pub biSizeImage: u32, pub biXPelsPerMeter: i32, pub biYPelsPerMeter: i32, pub biClrUsed: u32, pub biClrImportant: u32 }
#[repr(C)] pub struct TRACKMOUSEEVENT { pub cbSize: u32, pub dwFlags: u32, pub hwndTrack: HWND, pub dwHoverTime: u32 }
#[repr(C)] pub struct MARGINS { pub l: i32, pub r: i32, pub t: i32, pub b: i32 }
#[repr(C)] pub struct COMPOSITIONFORM { pub dwStyle: u32, pub ptCurrentPos: POINT, pub rcArea: RECT }
#[repr(C)] pub struct CANDIDATEFORM { pub dwIndex: u32, pub dwStyle: u32, pub ptCurrentPos: POINT, pub rcArea: RECT }
#[repr(C)] #[derive(Default, Clone, Copy)] pub struct POINTS { pub x: i16, pub y: i16 }
/// WM_GESTURE 的手势信息（Win7+，GetGestureInfo）
#[repr(C)] #[derive(Default, Clone, Copy)] pub struct GESTUREINFO { pub cbSize: u32, pub dwFlags: u32, pub dwID: u32, pub hwndTarget: HWND, pub ptsLocation: POINTS, pub dwInstanceID: u32, pub dwSequenceID: u32, pub ullArguments: u64, pub cbExtraArgs: u32 }
#[repr(C)] pub struct GESTURECONFIG { pub dwID: u32, pub dwWant: u32, pub dwBlock: u32 }
#[repr(C)] #[derive(Default, Clone, Copy)] pub struct SIZE { pub cx: i32, pub cy: i32 }
#[repr(C)] pub struct BLENDFUNCTION { pub op: u8, pub flags: u8, pub alpha: u8, pub format: u8 }
#[repr(C)] #[derive(Default)] pub struct MONITORINFO { pub cbSize: u32, pub rcMonitor: RECT, pub rcWork: RECT, pub dwFlags: u32 }
#[repr(C)] pub struct OSVERSIONINFOW { pub dwOSVersionInfoSize: u32, pub dwMajorVersion: u32, pub dwMinorVersion: u32, pub dwBuildNumber: u32, pub dwPlatformId: u32, pub szCSDVersion: [u16; 128] }

static mut SIMULATE_MISSING: Vec<String> = Vec::new();
pub fn set_simulate_missing(v: Vec<String>) { unsafe { *std::ptr::addr_of_mut!(SIMULATE_MISSING) = v; } }
pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
pub fn windows_dir() -> Option<String> {
    let mut b = [0u16; 260];
    let n = unsafe { GetWindowsDirectoryW(b.as_mut_ptr(), 260) } as usize;
    if n == 0 || n >= 260 { None } else { Some(String::from_utf16_lossy(&b[..n])) }
}
/// 按 System32 全路径加载；被 --simulate-missing 列出的 DLL 视为缺失。
pub fn load(name: &str) -> Option<HMODULE> {
    if unsafe { (*std::ptr::addr_of!(SIMULATE_MISSING)).iter().any(|m| m.eq_ignore_ascii_case(name)) } { return None; }
    let mut b = [0u16; 260];
    let n = unsafe { GetSystemDirectoryW(b.as_mut_ptr(), 260) } as usize;
    if n == 0 || n >= 260 { return None; }
    let mut p: Vec<u16> = b[..n].to_vec();
    p.push(b'\\' as u16);
    p.extend(name.encode_utf16());
    p.push(0);
    let h = unsafe { LoadLibraryW(p.as_ptr()) };
    if h == 0 { None } else { Some(h) }
}
pub unsafe fn sym<T: Copy>(m: HMODULE, name: &str) -> Option<T> {
    let mut n = name.as_bytes().to_vec();
    n.push(0);
    let p = GetProcAddress(m, n.as_ptr());
    if p.is_null() { None } else { Some(std::mem::transmute_copy::<*mut c_void, T>(&p)) }
}
macro_rules! api {
    ($name:ident, $dll:literal, req { $($f:ident : fn($($a:ty),*) -> $r:ty;)* } opt { $($of:ident : fn($($oa:ty),*) -> $or:ty;)* }) => {
        pub struct $name { $(pub $f: unsafe extern "system" fn($($a),*) -> $r,)* $(pub $of: Option<unsafe extern "system" fn($($oa),*) -> $or>,)* }
        impl $name {
            pub fn load() -> Option<$name> {
                let m = load($dll)?;
                unsafe { Some($name { $($f: sym(m, stringify!($f))?,)* $($of: sym(m, stringify!($of)),)* }) }
            }
        }
    };
}
api!(User32, "user32.dll", req {
    RegisterClassExW: fn(*const WNDCLASSEXW) -> u16;
    CreateWindowExW: fn(u32, *const u16, *const u16, u32, i32, i32, i32, i32, HWND, isize, HMODULE, *mut c_void) -> HWND;
    DefWindowProcW: fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
    GetMessageW: fn(*mut MSG, HWND, u32, u32) -> BOOL;
    PeekMessageW: fn(*mut MSG, HWND, u32, u32, u32) -> BOOL;
    TranslateMessage: fn(*const MSG) -> BOOL;
    DispatchMessageW: fn(*const MSG) -> LRESULT;
    PostQuitMessage: fn(i32) -> ();
    ShowWindow: fn(HWND, i32) -> BOOL;
    BeginPaint: fn(HWND, *mut PAINTSTRUCT) -> HDC;
    EndPaint: fn(HWND, *const PAINTSTRUCT) -> BOOL;
    GetDC: fn(HWND) -> HDC;
    ReleaseDC: fn(HWND, HDC) -> i32;
    InvalidateRect: fn(HWND, *const RECT, BOOL) -> BOOL;
    SetCapture: fn(HWND) -> HWND;
    ReleaseCapture: fn() -> BOOL;
    TrackMouseEvent: fn(*mut TRACKMOUSEEVENT) -> BOOL;
    LoadCursorW: fn(HMODULE, *const u16) -> isize;
    SetCursor: fn(isize) -> isize;
    GetKeyState: fn(i32) -> i16;
    SetTimer: fn(HWND, usize, u32, *const c_void) -> usize;
    GetCaretBlinkTime: fn() -> u32;
    SetWindowPos: fn(HWND, HWND, i32, i32, i32, i32, u32) -> BOOL;
    AdjustWindowRectEx: fn(*mut RECT, u32, BOOL, u32) -> BOOL;
    OpenClipboard: fn(HWND) -> BOOL;
    CloseClipboard: fn() -> BOOL;
    EmptyClipboard: fn() -> BOOL;
    GetClipboardData: fn(u32) -> HANDLE;
    SetClipboardData: fn(u32, HANDLE) -> HANDLE;
    MonitorFromWindow: fn(HWND, u32) -> isize;
    DestroyWindow: fn(HWND) -> BOOL;
    GetCursorPos: fn(*mut POINT) -> BOOL;
    ClientToScreen: fn(HWND, *mut POINT) -> BOOL;
    IsClipboardFormatAvailable: fn(u32) -> BOOL;
    GetMonitorInfoW: fn(isize, *mut MONITORINFO) -> BOOL;
} opt {
    UpdateLayeredWindow: fn(HWND, HDC, *const POINT, *const SIZE, HDC, *const POINT, u32, *const BLENDFUNCTION, u32) -> BOOL;
    SetProcessDpiAwarenessContext: fn(isize) -> BOOL;
    SetProcessDPIAware: fn() -> BOOL;
    GetDpiForWindow: fn(HWND) -> u32;
    AdjustWindowRectExForDpi: fn(*mut RECT, u32, BOOL, u32, u32) -> BOOL;
    GetGestureInfo: fn(HANDLE, *mut GESTUREINFO) -> BOOL;
    CloseGestureInfoHandle: fn(HANDLE) -> BOOL;
    SetGestureConfig: fn(HWND, u32, u32, *const GESTURECONFIG, u32) -> BOOL;
    ScreenToClient: fn(HWND, *mut POINT) -> BOOL;
    PostMessageW: fn(HWND, u32, WPARAM, LPARAM) -> BOOL;
    KillTimer: fn(HWND, usize) -> BOOL;
    MsgWaitForMultipleObjectsEx: fn(u32, *const HANDLE, u32, u32, u32) -> u32;
    GetPointerType: fn(u32, *mut u32) -> BOOL;
    SetWindowTextW: fn(HWND, *const u16) -> BOOL;
    LoadImageW: fn(HMODULE, *const u16, u32, i32, i32, u32) -> HANDLE;
    // 输入法定位（与 Chromium ImeInput::MoveImeWindow 相同的做法）：部分中文 / 日文输入法按系统插入符定位候选窗
    CreateCaret: fn(HWND, isize, i32, i32) -> BOOL;
    SetCaretPos: fn(i32, i32) -> BOOL;
    DestroyCaret: fn() -> BOOL;
    GetKeyboardLayout: fn(u32) -> isize;
    // 启动时把窗口带到前台：首帧是在 DWM 隐身（cloak）状态下画的，ShowWindow 激活隐身窗口时系统不一定把它放到最前
    SetForegroundWindow: fn(HWND) -> BOOL;
    BringWindowToTop: fn(HWND) -> BOOL;
    // ui.set_closable：系统菜单“关闭”置灰（标题栏关闭按钮随之变灰）
    GetSystemMenu: fn(HWND, BOOL) -> isize;
    EnableMenuItem: fn(isize, u32, u32) -> BOOL;
    // 子窗口（ui.window）：放在主窗口中央、主窗口最小化时改放在屏幕中央
    GetWindowRect: fn(HWND, *mut RECT) -> BOOL;
    IsIconic: fn(HWND) -> BOOL;
    // ui.set_window_size：最大化时不改大小
    IsZoomed: fn(HWND) -> BOOL;
    // 自绘标题栏（title_bar.rs）
    GetSystemMetricsForDpi: fn(i32, u32) -> i32;
    GetWindowLongW: fn(HWND, i32) -> i32;
    SetWindowLongW: fn(HWND, i32, i32) -> i32;
    TrackPopupMenu: fn(isize, u32, i32, i32, i32, HWND, *const RECT) -> BOOL;
});
api!(Gdi32, "gdi32.dll", req {
    StretchDIBits: fn(HDC, i32, i32, i32, i32, i32, i32, i32, i32, *const c_void, *const BITMAPINFOHEADER, u32, u32) -> i32;
    GetDeviceCaps: fn(HDC, i32) -> i32;
} opt {
    CreateCompatibleDC: fn(HDC) -> HDC;
    CreateDIBSection: fn(HDC, *const BITMAPINFOHEADER, u32, *mut *mut c_void, HANDLE, u32) -> isize;
    SelectObject: fn(HDC, isize) -> isize;
    DeleteObject: fn(isize) -> BOOL;
    DeleteDC: fn(HDC) -> BOOL;
});
api!(Dwm, "dwmapi.dll", req {} opt {
    DwmIsCompositionEnabled: fn(*mut BOOL) -> HRESULT;
    DwmSetWindowAttribute: fn(HWND, u32, *const c_void, u32) -> HRESULT;
    DwmExtendFrameIntoClientArea: fn(HWND, *const MARGINS) -> HRESULT;
    DwmFlush: fn() -> HRESULT;
    DwmGetCompositionTimingInfo: fn(HWND, *mut DwmTiming) -> HRESULT;
});
/// DWM_TIMING_INFO（dwmapi.h，1 字节对齐）
#[repr(C, packed)] #[derive(Clone, Copy)]
pub struct DwmTiming { pub cb: u32, pub rate_refresh: [u32; 2], pub qpc_refresh_period: u64, pub rate_compose: [u32; 2], pub qpc_vblank: u64, pub c_refresh: u64, pub c_dx_refresh: u32,
    pub qpc_compose: u64, pub c_frame: u64, pub c_dx_present: u32, pub c_refresh_frame: u64, pub c_frame_submitted: u64, pub c_dx_present_submitted: u32, pub c_frame_confirmed: u64,
    pub c_dx_present_confirmed: u32, pub c_refresh_confirmed: u64, pub c_dx_refresh_confirmed: u32, pub c_frames_late: u64, pub c_frames_outstanding: u32, pub c_frame_displayed: u64,
    pub qpc_frame_displayed: u64, pub c_refresh_frame_displayed: u64, pub c_frame_complete: u64, pub qpc_frame_complete: u64, pub c_frame_pending: u64, pub qpc_frame_pending: u64,
    pub c_frames_displayed: u64, pub c_frames_complete: u64, pub c_frames_pending: u64, pub c_frames_available: u64, pub c_frames_dropped: u64, pub c_frames_missed: u64,
    pub c_refresh_next_displayed: u64, pub c_refresh_next_presented: u64, pub c_refreshes_displayed: u64, pub c_refreshes_presented: u64, pub c_refresh_started: u64,
    pub c_pixels_received: u64, pub c_pixels_drawn: u64, pub c_buffers_empty: u64 }
api!(Shcore, "shcore.dll", req {} opt {
    SetProcessDpiAwareness: fn(i32) -> HRESULT;
    GetDpiForMonitor: fn(isize, i32, *mut u32, *mut u32) -> HRESULT;
});
api!(Imm32, "imm32.dll", req {
    ImmGetContext: fn(HWND) -> HIMC;
    ImmReleaseContext: fn(HWND, HIMC) -> BOOL;
    ImmSetCompositionWindow: fn(HIMC, *const COMPOSITIONFORM) -> BOOL;
    ImmSetCandidateWindow: fn(HIMC, *const CANDIDATEFORM) -> BOOL;
    ImmGetCompositionStringW: fn(HIMC, u32, *mut c_void, u32) -> i32;
} opt {
    ImmNotifyIME: fn(HIMC, u32, u32, u32) -> BOOL;
    // 密码框关闭输入法（与 PasswordBox 相同）：解除 / 恢复窗口的输入法上下文
    ImmAssociateContextEx: fn(HWND, HIMC, u32) -> BOOL;
});
api!(Winmm, "winmm.dll", req {} opt { timeBeginPeriod: fn(u32) -> u32; timeEndPeriod: fn(u32) -> u32; });
api!(Ntdll, "ntdll.dll", req { RtlGetVersion: fn(*mut OSVERSIONINFOW) -> i32; } opt {});
/// PROCESS_MEMORY_COUNTERS_EX（psapi.h）：FLUENT_TRACE 时把进程内存写进诊断日志
#[repr(C)] #[derive(Default)] pub struct PROCESS_MEMORY_COUNTERS_EX { pub cb: u32, pub PageFaultCount: u32, pub PeakWorkingSetSize: usize, pub WorkingSetSize: usize, pub QuotaPeakPagedPoolUsage: usize, pub QuotaPagedPoolUsage: usize, pub QuotaPeakNonPagedPoolUsage: usize, pub QuotaNonPagedPoolUsage: usize, pub PagefileUsage: usize, pub PeakPagefileUsage: usize, pub PrivateUsage: usize }
api!(Psapi, "psapi.dll", req {} opt { GetProcessMemoryInfo: fn(HANDLE, *mut PROCESS_MEMORY_COUNTERS_EX, u32) -> BOOL; });
api!(Advapi32, "advapi32.dll", req { RegGetValueW: fn(isize, *const u16, *const u16, u32, *mut u32, *mut c_void, *mut u32) -> i32; } opt {});
