//! 新框架的 Windows 运行时：窗口、消息循环与帧节奏、DPI、DWM（深色标题栏 / 圆角 / 云母）、GPU（Direct2D）或 CPU 合成、
//! 鼠标 / 键盘 / 输入法 / 剪贴板、触屏（Win8+ WM_POINTER：拖动平移 + 惯性、长按提示，不产生鼠标模拟）。
//!
//! 帧节奏（解决“上了显卡还掉帧”）：
//! 1. 动画时间取“下一次垂直同步的时刻”（DwmGetCompositionTimingInfo），不是“开始画的时刻”——每帧的动画进度间隔恒定，
//!    即使某帧耗时波动，看到的运动也是匀速的；真的错过一次刷新，时间也按实际显示时刻跳过，不会出现忽快忽慢。
//! 2. 动画只改合成参数（裁剪 / 位移 / 缩放 / 透明度），层内容不重画，每帧 CPU 只做很少的事。
//! 3. 呈现后 DwmFlush 等到这次合成完成再开始下一帧；没有 DWM 时按 QPC 对齐 16.7 ms。
//! 4. 空闲时完全不出帧（等消息或定时器），CPU 占用为 0。
#![allow(non_snake_case)]
use super::compose::{compose_cpu, Draw, LayerId};
use super::title_bar::{CaptionButton, TitleBar};
use super::window::WindowCfg;
use super::{AppCfg, Id, Proxy, Root, TitleBarCfg, Ui};
use crate::gpu::Gpu;
use crate::res::{Palette, Theme};
use crate::sys::*;
use crate::text::Fonts;
use crate::ui::{Ctx, Host, Input};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::rc::Rc;
use std::sync::Arc;

const WM_DESTROY: u32 = 0x0002;
const WM_NCCALCSIZE: u32 = 0x0083;
const WM_NCHITTEST: u32 = 0x0084;
const WM_NCACTIVATE: u32 = 0x0086;
const WM_NCMOUSEMOVE: u32 = 0x00A0;
const WM_NCLBUTTONDOWN: u32 = 0x00A1;
const WM_NCLBUTTONUP: u32 = 0x00A2;
const WM_NCLBUTTONDBLCLK: u32 = 0x00A3;
const WM_NCRBUTTONUP: u32 = 0x00A5;
const WM_NCMOUSELEAVE: u32 = 0x02A2;
const WM_CLOSE: u32 = 0x0010;
const WM_SYSCOMMAND: u32 = 0x0112;
const WM_INITMENUPOPUP: u32 = 0x0117;
const SC_CLOSE: u32 = 0xF060;
const WM_SIZE: u32 = 0x0005;
const WM_ACTIVATE: u32 = 0x0006;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SYSCOLORCHANGE: u32 = 0x0015;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_SETCURSOR: u32 = 0x0020;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
const WM_IME_ENDCOMPOSITION: u32 = 0x010E;
const WM_IME_COMPOSITION: u32 = 0x010F;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CONTEXTMENU: u32 = 0x007B;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSEHWHEEL: u32 = 0x020E;
const WM_POINTERUPDATE: u32 = 0x0245;
const WM_POINTERDOWN: u32 = 0x0246;
const WM_POINTERUP: u32 = 0x0247;
const WM_POINTERCAPTURECHANGED: u32 = 0x024C;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_ENTERSIZEMOVE: u32 = 0x0231;
const WM_EXITSIZEMOVE: u32 = 0x0232;
const TIMER_MODAL: usize = 9;
const WM_THEMECHANGED: u32 = 0x031A;
const WM_DWMCOMPOSITIONCHANGED: u32 = 0x031E;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
/// 收到“系统颜色变了”以后，隔这么久（秒）再各核对一次
const RECHECK: [f64; 3] = [0.25, 1.0, 3.0];
const WM_QUIT: u32 = 0x0012;
const WM_APP_WAKE: u32 = 0x8001;
const GCS_RESULTSTR: u32 = 0x0800;
const NI_COMPOSITIONSTR: u32 = 0x0015;
const CPS_COMPLETE: u32 = 0x0001;
const CPS_CANCEL: u32 = 0x0004;
const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const ACCENT_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent";
/// Windows 11 默认强调色（25H2 默认蓝）
pub const PALETTE_WIN11: Palette = Palette { name: "Windows 11", base: 0xFF00_78D4, light: [0xFF00_9CE5, 0xFF4C_C2FF, 0xFF99_EBFF], dark: [0xFF00_5FB8, 0xFF00_3E92, 0xFF00_1A68] };

struct W {
    u: User32, g: Gdi32, dwm: Option<Dwm>, imm: Option<Imm32>, adv: Option<Advapi32>,
    hwnd: HWND, dpi: u32, scale: f32, px: (u32, u32), build: u32,
    /// 字体（主窗口与子窗口共用一份）
    fonts: Rc<Fonts>, root: Root,
    qpf: f64, t0: i64,
    gpu: Option<Gpu>, gpu_note: String,
    /// WM_PAINT 要求重画的区域（CPU 路径只从已合成的缓冲拷贝这一块，不重新合成）
    paint_rc: Option<RECT>,
    /// 上次完整呈现时的客户区尺寸（像素）
    presented_px: (u32, u32),
    back: Option<tiny_skia::Pixmap>, bgra: Vec<u8>,
    dwm_on: bool, mica: bool, want_mica: bool,
    /// 已经写进 DWM 的深浅色（标题栏 DWMWA_USE_IMMERSIVE_DARK_MODE；云母背景跟着它变）。应用内切换主题时必须同步，
    /// 否则云母和标题栏还停在旧主题：导航栏（透明、透出云母）是旧颜色、内容区是新颜色——“半深半浅”
    dwm_theme: Option<Theme>,
    /// 窗口在前台
    active: bool,
    /// 还要在这些时刻核对系统的深浅色与强调色：系统广播时注册表可能还没写完，后台窗口也可能漏掉其中一条
    recheck: Vec<f64>,
    /// 上一帧没有显示出来（窗口被挡住）：下次重试的时刻、再下次隔多久
    retry: (f64, f64),
    tracking: bool, hi: u16, blink_ms: u32, composing: bool,
    /// 组字期间创建的不可见系统插入符（给按 GetCaretPos 定位候选窗的输入法）
    sys_caret: bool,
    dirty: bool, last_t: f64,
    /// 正在拖动 / 改大小（系统模态循环）：用定时器继续出帧，动画不停
    in_modal: bool,
    /// 没有 DWM 时（PE / Win7 经典主题）动画期间提高系统定时器精度，让 16.7 ms 的节拍准确
    winmm: Option<Winmm>, hires: bool,
    /// Direct2D 呈现太慢（软件实现 / 驱动异常）时自动改用 CPU 合成：动画帧的 (帧数, 呈现耗时和, 构建耗时和)
    slow: (u32, f64, f64),
    /// FLUENT_DEBUG_INPUT：每条输入与路由后的状态写到 %TEMP%\fluent_input.txt
    debug_input: bool,
    flag: Arc<AtomicBool>,
    /// 要把主窗口提到最前面（Proxy::raise_window）。子窗口不用
    raise: Arc<AtomicBool>,
    trace: Option<Trace>,
    /// 已经写进系统菜单的“关闭”可用状态（与 root.closable 不同时同步）
    sys_close: bool,
    /// 已经解除了窗口的输入法上下文（焦点在密码框）
    ime_off: bool,
    /// FLUENT_TRACE 时才加载：每秒把进程内存（私有提交、工作集）与界面缓冲写进诊断日志
    psapi: Option<Psapi>,
    /// 子窗口（ui.window）：它在主窗口子窗口表里的标识；主窗口为 None
    kid: Option<Id>,
    /// 子窗口的 Root 正借在本结构的 root 里（处理消息 / 出帧期间；平时在主窗口的子窗口表里）
    swapped: bool,
    /// 窗口已销毁，等主循环移除
    dead: bool,
    /// 无边框（子窗口）：没有非客户区，空白处可拖动，不能改大小
    frameless: bool,
    resizable: bool,
    /// 能改大小时最小能拖到多小（DIP，标题栏以下的内容）
    min: (f32, f32),
    /// 建窗口时的样式，换算内容和整个窗口的大小时用
    style: u32,
    /// 主窗口：当前是否显示、是否显示过（ui.set_window_visible；首次显示用 SW_SHOWNORMAL）
    shown: bool, ever_shown: bool,
    /// 子窗口：已设到窗口上的配置标题（配置里的标题变了就更新）
    title_set: String,
    /// 子窗口：现在的大小是按哪个配置尺寸定的
    size_set: (f32, f32),
    /// 主窗口的高度跟着内容走：(宽, 最多多高)；上次按多高调整过
    fit: Option<(f32, f32)>,
    fitted: f32,
    /// 自绘标题栏（LetRecovery 补丁 0005）：配置（高度、图标）与初始标题；正在用时 bar 有值。子窗口不用
    bar_cfg: TitleBarCfg, bar_title: String, bar: Option<TitleBar>,
    /// 去掉 WS_SYSMENU 之前取好的系统菜单（0 = 样式还在，系统自己会弹）
    sysmenu: isize,
    /// 已经要求系统在指针离开标题栏时通知
    nc_tracking: bool,
}
impl W {
    /// 自绘标题栏占的像素高度；系统标题栏时为 0
    fn bar_px(&self) -> u32 { self.bar.as_ref().map(|b| b.height_px(self.scale)).unwrap_or(0) }
    /// 内容（Root）在标题栏下面：大小 = 客户区减去标题栏
    fn size_root(&mut self) {
        let h = self.px.1.saturating_sub(self.bar_px()).max(1);
        self.root.set_size(self.px.0, h, self.scale);
    }
    /// 窗口所在屏幕的工作区（不含任务栏）
    fn work_area(&self) -> Option<RECT> {
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        (unsafe { (self.u.GetMonitorInfoW)((self.u.MonitorFromWindow)(self.hwnd, 2), &mut mi) } != 0).then_some(mi.rcWork)
    }
    /// 标题栏以下的内容这么大（DIP）时整个窗口的像素大小：加上边框和标题栏。放不下时缩到工作区大小（PE 的分辨率常是 800×600 / 1024×768）
    fn outer_px(&self, w: f32, h: f32) -> (i32, i32) {
        let mut r = RECT { left: 0, top: 0, right: (w * self.scale).round() as i32, bottom: (h * self.scale).round() as i32 };
        unsafe { match self.u.AdjustWindowRectExForDpi { Some(f) => { f(&mut r, self.style, 0, 0, self.dpi); } None => { (self.u.AdjustWindowRectEx)(&mut r, self.style, 0, 0); } } }
        // 自绘标题栏在客户区里，上面没有系统的那一条
        if self.bar.is_some() { r.top = -(self.bar_px() as i32); }
        let (ww, wh) = (r.right - r.left, r.bottom - r.top);
        self.work_area().map_or((ww, wh), |wa| (ww.min(wa.right - wa.left), wh.min(wa.bottom - wa.top)))
    }
    fn zoomed(&self) -> bool { self.u.IsZoomed.map(|f| unsafe { f(self.hwnd) } != 0).unwrap_or(false) }
    /// 窗口边框（改大小用的那一圈）的像素厚度：SM_CYSIZEFRAME + SM_CXPADDEDBORDER
    fn frame_px(&self) -> i32 { self.u.GetSystemMetricsForDpi.map(|f| unsafe { f(33, self.dpi) + f(92, self.dpi) }).filter(|v| *v > 0).unwrap_or((8.0 * self.scale) as i32) }
    /// 系统标题栏（含上边框）的像素高度：SM_CYCAPTION + 上边框。自绘标题栏的按钮用它，与别的窗口一样大
    fn caption_px(&self) -> i32 { self.u.GetSystemMetricsForDpi.map(|f| unsafe { f(4, self.dpi) }).filter(|v| *v > 0).map(|v| v + self.frame_px()).unwrap_or((32.0 * self.scale).round() as i32) }
}
/// 决定用不用自绘标题栏：Windows 10 以上、有 DWM 合成才用；Win7 / 8 和 PE 仍是系统标题栏。调用后要让系统重算一次窗口框架
fn setup_bar(a: &mut W) {
    let Some((height, icon)) = a.bar_cfg else { return };
    let on = a.dwm_on && a.build >= 10240;
    if on == a.bar.is_some() { return; }
    a.bar = if on { Some(TitleBar::new(height, &a.bar_title, icon)) } else { None };
    // 用云母时客户区是透明的，DWM 画在下面的系统标题栏按钮会透出来：去掉 WS_SYSMENU 就不画了。
    // 系统菜单先取好，右键标题栏和 Alt+空格时自己弹（见 system_menu）
    let (Some(get), Some(set), Some(menu)) = (a.u.GetWindowLongW, a.u.SetWindowLongW, a.u.GetSystemMenu) else { return };
    const GWL_STYLE: i32 = -16;
    const WS_SYSMENU: i32 = 0x0008_0000;
    unsafe {
        let style = get(a.hwnd, GWL_STYLE);
        if on && a.mica {
            a.sysmenu = menu(a.hwnd, 0);
            set(a.hwnd, GWL_STYLE, style & !WS_SYSMENU);
        } else if a.sysmenu != 0 {
            a.sysmenu = 0;
            set(a.hwnd, GWL_STYLE, style | WS_SYSMENU);
        }
    }
}
/// WM_NCHITTEST 的结果 ↔ 标题栏按钮（HTMINBUTTON 8、HTMAXBUTTON 9、HTCLOSE 20）
fn caption_of(hit: WPARAM) -> Option<CaptionButton> {
    match hit { 8 => Some(CaptionButton::Minimize), 9 => Some(CaptionButton::Maximize), 20 => Some(CaptionButton::Close), _ => None }
}
/// 弹出系统菜单（还原、移动、大小、最小化、最大化、关闭），选中的命令照系统的方式执行
unsafe fn system_menu(a: &W, x: i32, y: i32) {
    let (Some(track), Some(enable), Some(post)) = (a.u.TrackPopupMenu, a.u.EnableMenuItem, a.u.PostMessageW) else { return };
    let (menu, hwnd, zoomed, closable) = (a.sysmenu, a.hwnd, a.zoomed(), a.root.closable);
    // MF_ENABLED 0 / MF_GRAYED 1
    for (id, on) in [(0xF120, zoomed), (0xF010, !zoomed), (0xF000, !zoomed), (0xF020, true), (0xF030, !zoomed), (SC_CLOSE, closable)] { enable(menu, id, if on { 0 } else { 1 }); }
    // TPM_RETURNCMD | TPM_RIGHTBUTTON
    let cmd = track(menu, 0x0100 | 0x0002, x, y, 0, hwnd, std::ptr::null());
    if cmd != 0 { post(hwnd, WM_SYSCOMMAND, cmd as WPARAM, 0); }
}
#[derive(Default)]
struct Trace { t0: f64, frames: u32, cpu: f64, cpu_max: f64, late: u32, last_present: f64, period: f64, build: f64, upload: f64, present: f64, upload_px: u64 }
static mut WIN: Option<W> = None;
/// 子窗口（ui.window）。每个都有自己的 HWND / 显卡呈现 / 缓冲；Root 平时放在主窗口的子窗口表里，处理消息与出帧时借进来
static mut KIDS: Vec<Box<W>> = Vec::new();
static mut DEFPROC: Option<WNDPROC> = None;
static POST: AtomicUsize = AtomicUsize::new(0);
/// 界面函数运行期间欠下的（见 waiting）。不放在 W 里：外面那一层正拿着 W 的引用，编译器会当它没有变
static OWED: AtomicU32 = AtomicU32::new(0);
/// 大小变了、要重画；系统颜色变了；DWM 合成开关过
const OWED_FRAME: u32 = 1;
const OWED_COLORS: u32 = 2;
const OWED_DWM: u32 = 4;
fn w() -> Option<&'static mut W> { unsafe { (*std::ptr::addr_of_mut!(WIN)).as_mut() } }
fn kids() -> &'static mut Vec<Box<W>> { unsafe { &mut *std::ptr::addr_of_mut!(KIDS) } }
/// 按窗口句柄找窗口结构（主窗口或子窗口）
fn w_of(hwnd: HWND) -> Option<&'static mut W> {
    if let Some(a) = w() { if a.hwnd == hwnd { return Some(a); } }
    kids().iter_mut().find(|k| k.hwnd == hwnd && !k.dead).map(|b| &mut **b)
}
/// 对子窗口：把它的 Root 从主窗口的子窗口表里借进 a.root，执行 f，再放回去（主窗口直接执行）。
/// 子窗口已从表里删掉（正在关闭）时返回 None。f 里同一窗口的消息重入时不会重复借
fn with_kid<R>(a: &mut W, f: impl FnOnce(&mut W) -> R) -> Option<R> {
    let Some(id) = a.kid else { return Some(f(a)) };
    if a.swapped { return Some(f(a)); }
    // 借用期间表里的槽位是空的：万一期间主窗口构建了（例如处理消息时系统同步发来主窗口的消息），这个窗口的内容这次跳过
    let mut b = w()?.root.kids.get_mut(id)?.root.take()?;
    std::mem::swap(&mut a.root, &mut *b);
    a.swapped = true;
    // 出错时也要把两个 Root 换回来（LetRecovery 补丁 0009）
    let out = super::guard::run(|| f(a));
    a.swapped = false;
    std::mem::swap(&mut a.root, &mut *b);
    if out.is_none() { b.recover(); }
    // 条目期间被删掉了（应用不再声明这个窗口）：Root 丢弃，窗口随后由 sync_kids 销毁
    if let Some(k) = w().and_then(|m| m.root.kids.get_mut(id)) { k.root = Some(b); }
    out
}

/// 后台线程唤醒界面线程（Proxy::refresh 调用）
pub fn wake(hwnd: isize) {
    let f = POST.load(Ordering::Acquire);
    if f != 0 && hwnd != 0 {
        let post: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> BOOL = unsafe { std::mem::transmute(f) };
        unsafe { post(hwnd, WM_APP_WAKE, 0, 0); }
    }
}

impl W {
    fn now(&self) -> f64 { let mut c = 0i64; unsafe { QueryPerformanceCounter(&mut c); } (c - self.t0) as f64 / self.qpf }
    /// 下一次垂直同步的时刻（本程序时间轴，秒）与刷新周期
    fn vblank(&self) -> Option<(f64, f64)> {
        if !self.dwm_on { return None; }
        let f = self.dwm.as_ref()?.DwmGetCompositionTimingInfo?;
        let mut ti: DwmTiming = unsafe { std::mem::zeroed() };
        ti.cb = std::mem::size_of::<DwmTiming>() as u32;
        if unsafe { f(0, &mut ti) } < 0 { return None; }
        let (vb, per) = (ti.qpc_vblank, ti.qpc_refresh_period);
        if per == 0 || vb == 0 { return None; }
        let per_s = per as f64 / self.qpf;
        if !(0.002..0.1).contains(&per_s) { return None; }
        let vb_s = (vb as i64 - self.t0) as f64 / self.qpf;
        let now = self.now();
        let k = ((now - vb_s) / per_s).ceil().max(0.0);
        Some((vb_s + k * per_s, per_s))
    }
    fn ctx_parts(&self) -> crate::res::Res { self.root.res() }
}

fn reg_dword(adv: &Advapi32, sub: &str, val: &str) -> Option<u32> {
    let (s, v) = (wide(sub), wide(val));
    let (mut d, mut cb) = (0u32, 4u32);
    let r = unsafe { (adv.RegGetValueW)(HKCU, s.as_ptr(), v.as_ptr(), 0x10, std::ptr::null_mut(), &mut d as *mut u32 as *mut c_void, &mut cb) };
    if r == 0 { Some(d) } else { None }
}
fn reg_binary(adv: &Advapi32, sub: &str, val: &str) -> Option<Vec<u8>> {
    let (s, v) = (wide(sub), wide(val));
    let mut buf = vec![0u8; 64];
    let mut cb = buf.len() as u32;
    let r = unsafe { (adv.RegGetValueW)(HKCU, s.as_ptr(), v.as_ptr(), 0x08, std::ptr::null_mut(), buf.as_mut_ptr() as *mut c_void, &mut cb) };
    if r == 0 { buf.truncate(cb as usize); Some(buf) } else { None }
}
fn read_system_theme(adv: &Advapi32) -> Theme {
    match reg_dword(adv, "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme") { Some(0) => Theme::Dark, _ => Theme::Light }
}
fn read_system_palette(adv: &Advapi32) -> Option<Palette> {
    let p = reg_binary(adv, ACCENT_KEY, "AccentPalette")?;
    if p.len() < 28 { return None; }
    let col = |i: usize| 0xFF00_0000u32 | ((p[i * 4] as u32) << 16) | ((p[i * 4 + 1] as u32) << 8) | p[i * 4 + 2] as u32;
    let m = reg_dword(adv, ACCENT_KEY, "AccentColorMenu")?;
    let base = 0xFF00_0000u32 | ((m & 0xFF) << 16) | (m & 0xFF00) | ((m >> 16) & 0xFF);
    if col(3) != base { return None; }
    let lum = |c: u32| 0.2126 * ((c >> 16) & 0xFF) as f32 + 0.7152 * ((c >> 8) & 0xFF) as f32 + 0.0722 * (c & 0xFF) as f32;
    if !(0..6).all(|i| lum(col(i)) >= lum(col(i + 1))) { return None; }
    Some(Palette { name: "System", base, light: [col(2), col(1), col(0)], dark: [col(4), col(5), col(6)] })
}
fn query_dpi(u: &User32, g: &Gdi32, sh: Option<&Shcore>, hwnd: HWND) -> u32 {
    unsafe {
        if let Some(f) = u.GetDpiForWindow { let d = f(hwnd); if d > 0 { return d; } }
        if let Some(f) = sh.and_then(|s| s.GetDpiForMonitor) {
            let (mut x, mut y) = (0u32, 0u32);
            if f((u.MonitorFromWindow)(hwnd, 2), 0, &mut x, &mut y) >= 0 && x > 0 { return x; }
        }
        let dc = (u.GetDC)(0);
        let d = (g.GetDeviceCaps)(dc, 88);
        (u.ReleaseDC)(0, dc);
        if d > 0 { d as u32 } else { 96 }
    }
}
fn apply_dwm(a: &mut W) {
    let changed = a.dwm_theme.is_some() && a.dwm_theme != Some(a.root.theme());
    a.dwm_theme = Some(a.root.theme());
    // 只是深浅色变了：只改标题栏 / 云母的深色属性，不再重设背景类型与边框扩展（重设会让 DWM 重建云母层，切换要等它重新取样，显得慢）
    if changed && a.dwm_on {
        if let Some(set) = a.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) {
            let dark: BOOL = (a.root.theme() == Theme::Dark) as BOOL;
            unsafe { if set(a.hwnd, 20, &dark as *const BOOL as *const c_void, 4) < 0 { set(a.hwnd, 19, &dark as *const BOOL as *const c_void, 4); } }
        }
        // 窗口不在前台时云母是一块纯色，只改深浅属性它要等下一次激活才换：重设背景类型，让 DWM 现在就换。
        // 前台窗口不用（见上，重设要重新取样，反而慢）
        let behind = a.mica && !a.active;
        if behind {
            if let Some(set) = a.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) { for kind in [1u32, 2] { unsafe { set(a.hwnd, 38, &kind as *const u32 as *const c_void, 4); } } }
        }
        // Win10 只改属性时标题栏要等下一次激活才换色：让系统立刻重画非客户区
        if a.build < 22000 || behind { unsafe { (a.u.SetWindowPos)(a.hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020); } }
        return;
    }
    a.dwm_on = false;
    a.mica = false;
    let Some(d) = &a.dwm else { a.root.transparent = false; return };
    let mut en: BOOL = 0;
    let enabled = match d.DwmIsCompositionEnabled { Some(f) => (unsafe { f(&mut en) }) >= 0 && en != 0, None => false };
    if !enabled { a.root.transparent = false; return; }
    a.dwm_on = true;
    unsafe {
        if let Some(set) = d.DwmSetWindowAttribute {
            let dark: BOOL = (a.root.theme() == Theme::Dark) as BOOL;
            if set(a.hwnd, 20, &dark as *const BOOL as *const c_void, 4) < 0 { set(a.hwnd, 19, &dark as *const BOOL as *const c_void, 4); }
            if a.build >= 22000 { let pref: u32 = 2; set(a.hwnd, 33, &pref as *const u32 as *const c_void, 4); }
            if a.build >= 22621 && a.want_mica {
                let t: u32 = 2;
                if set(a.hwnd, 38, &t as *const u32 as *const c_void, 4) >= 0 { a.mica = true; }
            }
        }
        if let Some(ext) = d.DwmExtendFrameIntoClientArea {
            // 无边框窗口扩展 1 像素：没有非客户区时 DWM 靠它继续画窗口阴影（客户区整片不透明，盖住这 1 像素）
            let m = if a.mica { MARGINS { l: -1, r: -1, t: -1, b: -1 } } else if a.frameless { MARGINS { l: 1, r: 1, t: 1, b: 1 } } else { MARGINS { l: 0, r: 0, t: 0, b: 0 } };
            ext(a.hwnd, &m);
        }
    }
    if a.root.transparent != a.mica { a.root.transparent = a.mica; a.root.invalidate_all(); }
}
/// 系统说颜色变了：现在就换，过一会儿再核对几次
fn system_colors_changed(a: &mut W) {
    let now = a.now();
    a.recheck = RECHECK.iter().map(|d| now + d).collect();
    refresh_system_colors(a);
}
/// 读一遍系统的深浅色与强调色，和现在用的不同才换（子窗口跟着主窗口，不自己读）
fn refresh_system_colors(a: &mut W) {
    if a.kid.is_some() { return; }
    if let Some(adv) = &a.adv {
        let t = read_system_theme(adv);
        let pal = read_system_palette(adv);
        a.root.set_system_theme(t);
        if let Some(p) = pal { a.root.set_palette(p); }
    }
    if a.dwm_theme != Some(a.root.theme()) { apply_dwm(a); }
    present_again(a);
}
/// 内容没变也重新呈现一次（Direct2D 每次都画整个窗口，几毫秒）
fn present_again(a: &mut W) {
    if let Some(g) = a.gpu.as_mut() { g.need_present = true; }
    a.dirty = true;
}
fn layer_key(l: LayerId) -> u64 {
    match l { LayerId::Under => 1, LayerId::Page => 2, LayerId::Over => 3, LayerId::Pane => 4, LayerId::Pop(i) => 0x1_0000_0000 | i as u64, LayerId::Shadow(i) => 0x2_0000_0000 | i as u64, LayerId::Title => 5 }
}

/// 主窗口的样式
fn window_style(fixed: bool) -> u32 { if fixed { 0x00CA_0000 } else { 0x00CF_0000 } }
/// 高度跟着内容走的主窗口：内容高度变了就改窗口，宽度和中心不动；屏幕放不下时以屏幕为准，里面滚动（PE 常常只有 800×600）。
/// 会当场发来 WM_SIZE，调用的人手里不能拿着 W 的引用
fn fit_window() {
    let Some(a) = w() else { return };
    let Some((width, most)) = a.fit else { return };
    let want = a.root.fit_h.ceil().min(most).max(24.0);
    if a.root.fit_h <= 0.0 || (want - a.fitted).abs() < 0.5 { return; }
    a.fitted = want;
    let (hwnd, set) = (a.hwnd, a.u.SetWindowPos);
    let (wide, tall) = a.outer_px(width, want);
    let mut now = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let known = a.u.GetWindowRect.map(|f| unsafe { f(hwnd, &mut now) } != 0).unwrap_or(false);
    let (x, y) = match a.work_area() { Some(wa) => centred_in(wa, now, wide, tall), None => ((now.left + now.right - wide) / 2, (now.top + now.bottom - tall) / 2) };
    // SWP_NOZORDER | SWP_NOACTIVATE；读不到现在的位置时加 SWP_NOMOVE
    unsafe { set(hwnd, 0, x, y, wide, tall, if known { 0x0014 } else { 0x0016 }); }
    if let Some(a) = w() { a.dirty = true; }
}

/// 出一帧：t 为这帧的动画时间（下一次垂直同步时刻）。返回 (CPU 耗时秒, 是否呈现)
fn frame(a: &mut W, t: f64, force: bool) -> (f64, bool) {
    let (cpu, presented, _) = frame3(a, t, force);
    (cpu, presented)
}
/// 同 frame，另返回 (构建耗时, 合成+呈现耗时)
fn frame3(a: &mut W, t: f64, force: bool) -> (f64, bool, (f64, f64)) {
    // 排版、画图时出错：没画完的作废，下一帧整个重画。应用的界面函数出错不到这里，在 Root 里就截住了（LetRecovery 补丁 0009）
    super::guard::run(|| frame_parts(a, t, force)).unwrap_or_else(|| {
        if let Some(a) = w() { a.root.recover(); a.dirty = true; }
        (0.0, false, (0.0, 0.0))
    })
}
fn frame_parts(a: &mut W, t: f64, force: bool) -> (f64, bool, (f64, f64)) {
    let t_start = a.now();
    let out = { let res = a.ctx_parts(); let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: t, anim: true, blink_ms: a.blink_ms }; a.root.frame(&cx) };
    // 界面函数里开过系统的对话框，窗口的大小、颜色可能已经变了：手上这一帧是按旧的算的，作废，下一帧整个重来（LetRecovery 补丁 0009）
    if settle() { return (0.0, false, (0.0, 0.0)); }
    // 主题在这次构建里变了（设置页切换浅色 / 深色）：同一帧里同步 DWM（标题栏、云母），不让窗口出现“半深半浅”
    if a.dwm_theme != Some(a.root.theme()) { apply_dwm(a); a.dirty = true; }
    let res = a.ctx_parts();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: t, anim: true, blink_ms: a.blink_ms };
    let (qpf, qt0) = (a.qpf, a.t0);
    let clock = move || { let mut c = 0i64; unsafe { QueryPerformanceCounter(&mut c); } (c - qt0) as f64 / qpf };
    let t_built = clock();
    let mut t_up = t_built;
    let mut up_px = 0u64;
    let bg = a.root.bg(&cx);
    if let Some(tt) = a.root.new_title.take() { if let Some(b) = a.bar.as_mut() { b.title.clone_from(&tt); } let w = wide(&tt); if let Some(f) = a.u.SetWindowTextW { unsafe { f(a.hwnd, w.as_ptr()); } } }
    if a.root.quit { a.root.quit = false; unsafe { (a.u.DestroyWindow)(a.hwnd); } return (0.0, false, (0.0, 0.0)); }
    if a.root.closable != a.sys_close { a.sys_close = a.root.closable; sync_close_menu(a, 0); }
    // ui.set_window_size：按当前缩放换成像素，窗口中心不动；最大化、最小化时不改
    if let Some((w, h)) = a.root.new_size.take() {
        let zoomed = a.u.IsZoomed.map(|f| unsafe { f(a.hwnd) } != 0).unwrap_or(false) || a.u.IsIconic.map(|f| unsafe { f(a.hwnd) } != 0).unwrap_or(false);
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if !zoomed && a.u.GetWindowRect.map(|f| unsafe { f(a.hwnd, &mut r) } != 0).unwrap_or(false) {
            // 和刚打开时同一个算法，不超过工作区，也不跑出工作区
            let (nw, nh) = a.outer_px(w, h);
            let (mut cxw, mut cyw) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            if let Some(wa) = a.work_area() {
                // min / max 而不是 clamp：工作区异常（宽高为负）时 clamp 会 panic
                cxw = cxw.min(wa.right - nw / 2).max(wa.left + nw / 2); cyw = cyw.min(wa.bottom - nh / 2).max(wa.top + nh / 2);
            }
            // 系统会当场发来 WM_SIZE，在里面按新尺寸排版、出一帧。这一帧是按旧尺寸算的，到此为止：接着画会把旧的排版盖上去，
            // 要再点一下才恢复（LetRecovery 补丁 0009）。返回以前不能再碰 a，它在 WM_SIZE 里已经变了
            let (set, hwnd) = (a.u.SetWindowPos, a.hwnd);
            unsafe { set(hwnd, 0, cxw - nw / 2, cyw - nh / 2, nw, nh, 0x0004 | 0x0010); }
            if let Some(a) = self::w() { a.root.refresh(); a.dirty = true; }
            return (0.0, false, (0.0, 0.0));
        }
    }
    sync_ime(a);
    let (pw, ph) = a.px;
    if pw == 0 || ph == 0 { return (0.0, false, (0.0, 0.0)); }
    // 自绘标题栏：内容整体下移，标题栏是单独的一层，文字或按钮状态变了才重画
    let mut out = out;
    let caption = a.caption_px() as f32 / a.scale;
    if let Some(b) = a.bar.as_mut() {
        b.closable = a.root.closable;
        b.button_h = caption.min(b.height);
        let top = b.height_px(a.scale);
        let painted = b.update(&Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: t, anim: true, blink_ms: a.blink_ms });
        super::title_bar::shift(&mut out.draws, top as f32);
        // 窗口底色（用云母时是透明的，不用填）
        if bg >> 24 != 0 { out.draws.insert(0, Draw { layer: LayerId::Under, src: [0, 0, 1, 1], dst: [0.0, 0.0, pw as f32, top as f32], opacity: 1.0, clip: None, fill: Some(bg) }); }
        out.draws.extend(b.draws(pw, a.scale));
        for r in &mut out.damage { r[1] += top as i32; r[3] += top as i32; }
        if painted {
            if let Some(cv) = b.layer() { out.dirty.push((LayerId::Title, [0, 0, cv.pm.width() as i32, cv.pm.height() as i32])); }
            out.damage.push([0, 0, pw as i32, top as i32]);
            out.present = true;
        }
        if out.full { out.damage = vec![[0, 0, pw as i32, ph as i32]]; }
    }
    let mut presented = false;
    if let Some(g) = a.gpu.as_mut() {
        let mut ok = true;
        if g.size() != (pw, ph) && !g.resize(pw, ph) { ok = false; }
        if ok {
            let full = g.need_full;
            let (root, bar) = (&a.root, a.bar.as_ref());
            let layer = |l: LayerId| if l == LayerId::Title { bar.and_then(|b| b.layer()) } else { root.layer(l) };
            let mut keys: Vec<u64> = Vec::new();
            for d in &out.draws { if d.fill.is_none() { let k = layer_key(d.layer); if !keys.contains(&k) { keys.push(k); } } }
            // 上传：设备重建 / 层尺寸变了 → 整层（每层一次，同一层被多个合成项引用也只传一次）；否则只传本帧改动的块
            let mut whole: Vec<u64> = Vec::new();
            for d in &out.draws {
                if d.fill.is_some() { continue; }
                let k = layer_key(d.layer);
                if whole.contains(&k) { continue; }
                let Some(cv) = layer(d.layer) else { continue };
                let (lw, lh) = (cv.pm.width(), cv.pm.height());
                // 页面层改了尺寸：页面只画了视口附近（见 Root::update_page），只传这一帧画过的块，不整层上传
                if !full && d.layer == LayerId::Page && !g.has_layer(k, lw, lh) { g.ensure_layer(k, lw, lh); continue; }
                if full || !g.has_layer(k, lw, lh) {
                    let single = matches!(d.layer, LayerId::Pop(_) | LayerId::Shadow(_));
                    if !g.upload_layer(k, lw, lh, &cv.pm, [0, 0, lw as i32, lh as i32], single) { ok = false; break; }
                    up_px += lw as u64 * lh as u64;
                    whole.push(k);
                }
            }
            if ok {
                for (l, r) in &out.dirty {
                    let k = layer_key(*l);
                    // 这一帧已整层上传过的层：脏块已经包含在内，不再重复传
                    if !keys.contains(&k) || whole.contains(&k) { continue; }
                    let Some(cv) = layer(*l) else { continue };
                    let single = matches!(l, LayerId::Pop(_) | LayerId::Shadow(_));
                    if !g.upload_layer(k, cv.pm.width(), cv.pm.height(), &cv.pm, *r, single) { ok = false; break; }
                    up_px += ((r[2] - r[0]).max(0) as u64) * ((r[3] - r[1]).max(0) as u64);
                }
            }
            t_up = clock();
            if ok {
                g.retain_layers(&|k| keys.contains(&k));
                if out.present || full || force || g.need_present {
                    let list: Vec<(Option<u64>, [i32; 4], [f32; 4], f32, Option<[f32; 4]>, u32)> = out.draws.iter().map(|d: &Draw| (if d.fill.is_some() { None } else { Some(layer_key(d.layer)) }, d.src, d.dst, d.opacity, d.clip, d.fill.unwrap_or(0))).collect();
                    match g.present_list(&list) { Ok(()) => { presented = true; } Err(true) => { a.dirty = true; } Err(false) => ok = false }
                }
            }
        }
        if !ok { a.gpu = None; a.gpu_note = "Direct2D 呈现失败，已改用 CPU 合成".into(); a.root.invalidate_all(); a.dirty = true; }
    }
    if a.gpu.is_none() {
        let fresh = a.back.as_ref().map(|b| b.width() != pw || b.height() != ph).unwrap_or(true);
        if fresh { a.back = tiny_skia::Pixmap::new(pw, ph); }
        // 合成：缓冲是新的 → 整窗；否则只合成本帧损坏的区域（缓冲其余部分一直是最新的）。
        // 拷贝到窗口：合成过的区域；强制呈现（WM_PAINT / WM_SIZE）时再加上系统要求重画的区域（没有给出就整窗），这部分直接从缓冲拷贝，不重新合成
        let all = [0, 0, pw as i32, ph as i32];
        let damage: Vec<[i32; 4]> = if fresh { vec![all] } else { out.damage.clone() };
        let mut blits: Vec<[i32; 4]> = damage.clone();
        if force && !fresh {
            let pr = a.paint_rc.map(|r| [r.left.max(0), r.top.max(0), r.right.min(pw as i32), r.bottom.min(ph as i32)]).unwrap_or(all);
            if pr[2] > pr[0] && pr[3] > pr[1] { blits = merge_rects(&damage, pr); }
        }
        if let Some(back) = a.back.as_mut() {
            let (root, bar) = (&a.root, a.bar.as_ref());
            let get = |l: LayerId| if l == LayerId::Title { bar.and_then(|b| b.layer()) } else { root.layer(l) }.map(|c| &c.pm);
            for r in &damage { compose_cpu(back, (0, 0), *r, bg, &out.draws, &get); }
            unsafe {
                let hdc = (a.u.GetDC)(a.hwnd);
                for r in &blits {
                    let (x0, y0, x1, y1) = (r[0].max(0) as u32, r[1].max(0) as u32, (r[2] as u32).min(pw), (r[3] as u32).min(ph));
                    if x1 <= x0 || y1 <= y0 { continue; }
                    let (rw, rh) = (x1 - x0, y1 - y0);
                    a.bgra.resize((rw * rh * 4) as usize, 0);
                    let src = back.data();
                    for y in 0..rh {
                        let so = (((y0 + y) * pw + x0) * 4) as usize;
                        crate::canvas::rgba_to_bgra(&src[so..so + (rw * 4) as usize], &mut a.bgra[(y * rw * 4) as usize..((y + 1) * rw * 4) as usize]);
                    }
                    let bih = BITMAPINFOHEADER { biSize: 40, biWidth: rw as i32, biHeight: -(rh as i32), biPlanes: 1, biBitCount: 32, biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
                    (a.g.StretchDIBits)(hdc, x0 as i32, y0 as i32, rw as i32, rh as i32, 0, 0, rw as i32, rh as i32, a.bgra.as_ptr() as *const c_void, &bih, 0, 0x00CC_0020);
                    presented = true;
                }
                (a.u.ReleaseDC)(a.hwnd, hdc);
            }
        }
    }
    let t_end = a.now();
    // 完整呈现：显卡路径每次都重画整个渲染目标；CPU 路径缓冲是新的（尺寸变了）时整窗拷贝
    if presented && (a.gpu.is_some() || force) { a.presented_px = (pw, ph); }
    if presented { if let Some(tr) = a.trace.as_mut() { tr.build += t_built - t_start; tr.upload += (t_up - t_built).max(0.0); tr.present += (t_end - t_up.max(t_built)).max(0.0); tr.upload_px += up_px; } }
    let cpu = t_end - t_start;
    (cpu, presented, (t_built - t_start, (t_end - t_up.max(t_built)).max(0.0)))
}

/// 拷贝区域：损坏区域加上一个额外区域（与损坏区域重叠的部分合并成外包矩形，避免同一像素拷贝两次）
fn merge_rects(damage: &[[i32; 4]], extra: [i32; 4]) -> Vec<[i32; 4]> {
    let mut e = extra;
    let mut out: Vec<[i32; 4]> = Vec::new();
    for r in damage {
        if r[0] < e[2] && e[0] < r[2] && r[1] < e[3] && e[1] < r[3] { e = [e[0].min(r[0]), e[1].min(r[1]), e[2].max(r[2]), e[3].max(r[3])]; } else { out.push(*r); }
    }
    out.push(e);
    out
}

fn dispatch(a: &mut W, ev: Input) {
    let res = a.ctx_parts();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now().max(a.last_t), anim: true, blink_ms: a.blink_ms };
    let f0 = a.root.focus;
    let dbg = if a.debug_input { Some(format!("{:?}", ev)) } else { None };
    a.root.input(ev, &cx);
    if let Some(e) = dbg {
        let line = format!("{:.3} {} -> {}\r\n", cx.now, e, a.root.debug_state());
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("fluent_input.txt")) { use std::io::Write; let _ = f.write_all(line.as_bytes()); }
    }
    a.dirty = true;
    if a.root.focus != f0 { finish_ime(a); }
    sync_ime(a);
}
/// 焦点进出密码框时解除 / 恢复窗口的输入法上下文（ImmAssociateContextEx：hIMC 为空且不带标志 = 解除；IACE_DEFAULT = 恢复默认上下文）。
/// 解除前先让正在组的字上屏
fn sync_ime(a: &mut W) {
    let off = !a.root.ime_allowed();
    if off == a.ime_off { return; }
    if off { finish_ime(a); }
    if let Some(f) = a.imm.as_ref().and_then(|m| m.ImmAssociateContextEx) { unsafe { f(a.hwnd, 0, if off { 0 } else { 0x0010 }); } }
    a.ime_off = off;
}
/// FLUENT_DEBUG_INPUT：追加一行到 %TEMP%\fluent_input.txt
fn debug_log(line: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("fluent_input.txt")) { use std::io::Write; let _ = f.write_all(line.as_bytes()); }
}
/// 系统菜单“关闭”项置灰 / 恢复（标题栏关闭按钮随它一起变灰）。menu 为 0 时取窗口的系统菜单
fn sync_close_menu(a: &W, menu: isize) {
    let (Some(get), Some(en)) = (a.u.GetSystemMenu, a.u.EnableMenuItem) else { return };
    unsafe {
        let m = if menu != 0 { menu } else if a.sysmenu != 0 { a.sysmenu } else { get(a.hwnd, 0) };
        // MF_BYCOMMAND 0；MF_ENABLED 0 / MF_GRAYED 1
        if m != 0 { en(m, SC_CLOSE, if a.root.closable { 0 } else { 1 }); }
        // 应用里切换时让标题栏按钮立即按新状态重画（SWP_NOSIZE|NOMOVE|NOZORDER|NOACTIVATE|FRAMECHANGED）
        if menu == 0 { (a.u.SetWindowPos)(a.hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020); }
    }
}
/// 直接调 Root 的方法（右键菜单等不走 Input 的入口）
fn root_call(a: &mut W, f: impl FnOnce(&mut Root, &Ctx)) {
    let res = a.ctx_parts();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now().max(a.last_t), anim: true, blink_ms: a.blink_ms };
    f(&mut a.root, &cx);
    a.dirty = true;
}
fn touch(a: &mut W, phase: u8, x: f32, y: f32) {
    let res = a.ctx_parts();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now().max(a.last_t), anim: true, blink_ms: a.blink_ms };
    a.root.touch(phase, x, y, &cx);
    a.dirty = true;
}
/// 输入法候选窗定位（照 Chromium ui/base/ime/win/imm32_manager.cc MoveImeWindow 的做法，它与本程序一样自己画组字串）：
/// - 中文输入法：CFS_CANDIDATEPOS，位置给插入符的**左上角**（输入法自己再往下让出一行）。原来给的是插入符底边，
///   输入法又加了一行高，候选窗因此离输入框隔了一行；
/// - 所有输入法：CFS_EXCLUDE，排除区 = 插入符矩形（日文 / 韩文输入法按它把候选窗放在正下方、放不下时放上方）；
/// - 部分中文 / 日文输入法按 GetCaretPos 定位：放一个不可见的系统插入符（中文放左上角，日文放左下角）。
/// 组字中用组字串开头的位置（候选窗不随打字左右跳）。
fn position_ime(a: &mut W) {
    let res = a.ctx_parts();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: true, blink_ms: a.blink_ms };
    let (Some(imm), Some(r)) = (&a.imm, a.root.caret_rect(&cx)) else { return };
    let s = a.scale;
    let (x, y) = ((r.x * s).round() as i32, (r.y * s).round() as i32 + a.bar_px() as i32);
    let (w, h) = (((r.w * s).round() as i32).max(1), ((r.h * s).round() as i32).max(1));
    let lang = a.u.GetKeyboardLayout.map(|f| unsafe { f(0) } as u32 & 0x3FF).unwrap_or(0);
    unsafe {
        let himc = (imm.ImmGetContext)(a.hwnd);
        if himc == 0 { return; }
        if lang == 0x04 {
            let cand = CANDIDATEFORM { dwIndex: 0, dwStyle: 0x0040, ptCurrentPos: POINT { x, y }, rcArea: RECT::default() };
            (imm.ImmSetCandidateWindow)(himc, &cand);
        }
        if lang == 0x04 || lang == 0x11 {
            if !a.sys_caret { if let Some(f) = a.u.CreateCaret { a.sys_caret = f(a.hwnd, 0, 1, 1) != 0; } }
            if a.sys_caret { if let Some(f) = a.u.SetCaretPos { f(x, if lang == 0x11 { y + h } else { y }); } }
        }
        let ky = if lang == 0x12 { y + 1 } else { y };
        let ex = CANDIDATEFORM { dwIndex: 0, dwStyle: 0x0080, ptCurrentPos: POINT { x, y: ky }, rcArea: RECT { left: x, top: ky, right: x + w, bottom: ky + h } };
        (imm.ImmSetCandidateWindow)(himc, &ex);
        (imm.ImmReleaseContext)(a.hwnd, himc);
    }
}
fn destroy_sys_caret(a: &mut W) { if std::mem::take(&mut a.sys_caret) { if let Some(f) = a.u.DestroyCaret { unsafe { f(); } } } }
fn finish_ime(a: &mut W) {
    if !std::mem::take(&mut a.composing) { return; }
    let Some((get, release, notify, gcs)) = a.imm.as_ref().and_then(|m| m.ImmNotifyIME.map(|n| (m.ImmGetContext, m.ImmReleaseContext, n, m.ImmGetCompositionStringW))) else { return };
    let hwnd = a.hwnd;
    unsafe {
        let himc = get(hwnd);
        if himc == 0 { return; }
        notify(himc, NI_COMPOSITIONSTR, CPS_COMPLETE, 0);
        if gcs(himc, 0x0008, std::ptr::null_mut(), 0) > 0 { notify(himc, NI_COMPOSITIONSTR, CPS_CANCEL, 0); }
        release(hwnd, himc);
    }
}
fn ime_comp(a: &W) -> (String, Vec<u8>, usize) {
    let Some(imm) = a.imm.as_ref() else { return (String::new(), Vec::new(), 0) };
    unsafe {
        let himc = (imm.ImmGetContext)(a.hwnd);
        if himc == 0 { return (String::new(), Vec::new(), 0); }
        let n = (imm.ImmGetCompositionStringW)(himc, 0x0008, std::ptr::null_mut(), 0);
        let mut u = vec![0u16; (n.max(0) as usize) / 2];
        if n > 0 { (imm.ImmGetCompositionStringW)(himc, 0x0008, u.as_mut_ptr() as *mut c_void, n as u32); }
        let na = (imm.ImmGetCompositionStringW)(himc, 0x0010, std::ptr::null_mut(), 0);
        let mut at = vec![0u8; na.max(0) as usize];
        if na > 0 { (imm.ImmGetCompositionStringW)(himc, 0x0010, at.as_mut_ptr() as *mut c_void, na as u32); }
        let cur16 = (imm.ImmGetCompositionStringW)(himc, 0x0080, std::ptr::null_mut(), 0).max(0) as usize;
        (imm.ImmReleaseContext)(a.hwnd, himc);
        let s = String::from_utf16_lossy(&u);
        let (mut attrs, mut cur, mut i16) = (Vec::new(), s.chars().count(), 0usize);
        for (k, ch) in s.chars().enumerate() { if i16 == cur16 { cur = k; } attrs.push(at.get(i16).copied().unwrap_or(0)); i16 += ch.len_utf16(); }
        (s, attrs, cur)
    }
}
fn ime_result(a: &W) -> Option<String> {
    let imm = a.imm.as_ref()?;
    unsafe {
        let himc = (imm.ImmGetContext)(a.hwnd);
        if himc == 0 { return None; }
        let n = (imm.ImmGetCompositionStringW)(himc, GCS_RESULTSTR, std::ptr::null_mut(), 0);
        let mut out = None;
        if n > 0 { let mut buf = vec![0u16; n as usize / 2]; (imm.ImmGetCompositionStringW)(himc, GCS_RESULTSTR, buf.as_mut_ptr() as *mut c_void, n as u32); out = Some(String::from_utf16_lossy(&buf)); }
        (imm.ImmReleaseContext)(a.hwnd, himc);
        out
    }
}
fn mods(a: &W) -> (bool, bool) {
    let shift = (unsafe { (a.u.GetKeyState)(0x10) } as u16 & 0x8000) != 0;
    let ctrl = (unsafe { (a.u.GetKeyState)(0x11) } as u16 & 0x8000) != 0;
    (ctrl, shift)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let def = || match DEFPROC { Some(f) => f(hwnd, msg, wp, lp), None => 0 };
    let Some(a) = w_of(hwnd) else { return def() };
    // panic 不能从系统调用进来的函数里传出去，否则整个进程立刻消失（LetRecovery 补丁 0009）
    match super::guard::run(|| on_message(a, hwnd, msg, wp, lp)) {
        Some(r) => r,
        None => {
            if let Some(a) = w() { a.root.recover(); a.dirty = true; }
            def()
        }
    }
}
/// 应用的界面函数还没返回，就又来了消息：它打开了系统的对话框，那边在转自己的消息循环（见 guard.rs）。这时不进界面：窗口保持原样，
/// 点它没有反应，和有模态对话框时一样；欠下的记在 OWED 里，界面函数返回以后补上（settle）。
/// 返回 None 的照常处理，只和边框、大小限制有关，碰不到界面（LetRecovery 补丁 0009）
unsafe fn waiting(a: &mut W, hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    let owe = |what: u32| { OWED.fetch_or(what, Ordering::AcqRel); };
    match msg {
        WM_NCCALCSIZE | WM_GETMINMAXINFO | WM_ERASEBKGND | WM_NCACTIVATE | WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE | WM_DESTROY => return None,
        WM_NCHITTEST if !a.frameless => return None,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            (a.u.BeginPaint)(hwnd, &mut ps);
            (a.u.EndPaint)(hwnd, &ps);
            owe(OWED_FRAME);
            return Some(0);
        }
        WM_SIZE => {
            a.px = ((lp & 0xFFFF) as u32, ((lp >> 16) & 0xFFFF) as u32);
            if let Some(b) = a.bar.as_mut() { b.zoomed = wp == 2; }
            owe(OWED_FRAME);
            return Some(0);
        }
        WM_DPICHANGED => {
            a.dpi = (wp & 0xFFFF) as u32;
            a.scale = a.dpi as f32 / 96.0;
            let (r, set) = (&*(lp as *const RECT), a.u.SetWindowPos);
            set(hwnd, 0, r.left, r.top, r.right - r.left, r.bottom - r.top, 0x0004 | 0x0010);
            owe(OWED_FRAME);
            return Some(0);
        }
        WM_ACTIVATE => { a.active = wp & 0xFFFF != 0; owe(OWED_FRAME); }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => owe(OWED_COLORS),
        WM_DWMCOMPOSITIONCHANGED => { owe(OWED_DWM); return Some(0); }
        // 后台线程叫醒我们的消息、定时器：之后补一帧就行
        WM_TIMER | WM_APP_WAKE => { owe(OWED_FRAME); return Some(0); }
        WM_CLOSE => return Some(0),
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCLBUTTONUP if a.bar.is_some() && caption_of(wp).is_some() => return Some(0),
        _ => {}
    }
    Some((a.u.DefWindowProcW)(hwnd, msg, wp, lp))
}
/// 补上 waiting 欠下的：按现在的大小、颜色整个重来。没有欠的返回 false
fn settle() -> bool {
    let owed = OWED.swap(0, Ordering::AcqRel);
    if owed == 0 { return false; }
    let redo = |a: &mut W| {
        // 这期间的“指针离开”没有处理：下次移动时重新登记
        (a.tracking, a.nc_tracking) = (false, false);
        if let Some(b) = a.bar.as_mut() { b.hover = None; b.pressed = None; }
        if a.px.0 > 0 && a.px.1 > 0 { a.size_root(); }
        a.root.recover();
        present_again(a);
        // 这两种让它们照平常的办法再处理一遍
        if let Some(post) = a.u.PostMessageW {
            for (what, msg) in [(OWED_COLORS, WM_THEMECHANGED), (OWED_DWM, WM_DWMCOMPOSITIONCHANGED)] { if owed & what != 0 { unsafe { post(a.hwnd, msg, 0, 0); } } }
        }
    };
    if let Some(a) = w() { redo(a); }
    for k in kids().iter_mut().filter(|k| !k.dead) { with_kid(k, redo); }
    true
}
unsafe fn on_message(a: &mut W, hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let def = || match DEFPROC { Some(f) => f(hwnd, msg, wp, lp), None => 0 };
    if super::guard::building() { return match waiting(a, hwnd, msg, wp, lp) { Some(r) => r, None => handle(a, hwnd, msg, wp, lp) }; }
    if a.kid.is_some() {
        // 子窗口：借进它的 Root 再处理；Root 已不在表里（正在关闭）时只做最基本的处理
        return match with_kid(a, |a| handle(a, hwnd, msg, wp, lp)) {
            Some(r) => r,
            None => { if msg == WM_DESTROY { a.dead = true; } def() }
        };
    }
    handle(a, hwnd, msg, wp, lp)
}
/// 一个窗口（主窗口或借好 Root 的子窗口）的消息处理
unsafe fn handle(a: &mut W, hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // 内容坐标：标题栏下面从 0 开始
    let xy = |a: &W| (((lp & 0xFFFF) as u16 as i16) as f32 / a.scale, ((((lp >> 16) & 0xFFFF) as u16 as i16) as i32 - a.bar_px() as i32) as f32 / a.scale);
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            (a.u.BeginPaint)(hwnd, &mut ps);
            (a.u.EndPaint)(hwnd, &ps);
            let t = a.now().max(a.last_t);
            a.paint_rc = Some(ps.rcPaint);
            // 拖动改大小（系统模态循环）且有 DWM 合成：WM_SIZE 那一帧已按新尺寸完整呈现，DWM 保留着窗口内容，
            // 窗口变大时系统补发的 WM_PAINT 不用再呈现一遍（有变化照常出帧）。没有 DWM 时窗口内容不保留，照旧整块重画
            let force = !(a.in_modal && a.dwm_on && a.presented_px == a.px);
            frame(a, t, force);
            a.paint_rc = None;
            0
        }
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            a.px = ((lp & 0xFFFF) as u32, ((lp >> 16) & 0xFFFF) as u32);
            // SIZE_MAXIMIZED = 2：最大化按钮换成“还原”
            if let Some(b) = a.bar.as_mut() { b.zoomed = wp == 2; }
            if a.px.0 > 0 && a.px.1 > 0 {
                a.size_root();
                // 拖动改大小时在系统的模态循环里：当场出帧
                let t = a.now().max(a.last_t);
                a.last_t = t;
                frame(a, t, true);
            }
            0
        }
        WM_DPICHANGED => {
            a.dpi = (wp & 0xFFFF) as u32;
            a.scale = a.dpi as f32 / 96.0;
            let r = &*(lp as *const RECT);
            // 会当场发来 WM_SIZE，在里面改这个窗口：不跨着它拿引用
            let set = a.u.SetWindowPos;
            set(hwnd, 0, r.left, r.top, r.right - r.left, r.bottom - r.top, 0x0004 | 0x0010);
            if let Some(a) = w_of(hwnd) { a.size_root(); a.dirty = true; }
            0
        }
        WM_GETMINMAXINFO => {
            // 拖边框时最小到这里。屏幕比它还小时 outer_px 已经缩到工作区，窗口还放得下
            if a.fit.is_none() && a.resizable && !a.frameless {
                let (w, h) = a.outer_px(a.min.0, a.min.1);
                let p = lp as *mut i32;
                *p.add(6) = w;
                *p.add(7) = h;
            }
            0
        }
        // ── 自绘标题栏 ──
        // 左右和下边照系统的算（看不见的缩放边、阴影），只把上边收进客户区
        WM_NCCALCSIZE if a.bar.is_some() && wp != 0 => {
            let rc = lp as *mut RECT;
            let top = (*rc).top;
            let r = (a.u.DefWindowProcW)(hwnd, msg, wp, lp);
            if r != 0 { return r; }
            (*rc).top = top;
            if a.zoomed() {
                // 最大化的窗口四边各超出屏幕一个边框的厚度
                (*rc).top += a.frame_px();
                // 工作区就是整个屏幕（任务栏自动隐藏）：少占一像素，否则系统把它当成全屏窗口，任务栏唤不出来
                let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
                if (a.u.GetMonitorInfoW)((a.u.MonitorFromWindow)(hwnd, 2), &mut mi) != 0 {
                    let (m, w) = (mi.rcMonitor, mi.rcWork);
                    if (m.left, m.top, m.right, m.bottom) == (w.left, w.top, w.right, w.bottom) { (*rc).bottom -= 1; }
                }
            }
            0
        }
        // 报告指针在哪个按钮上：Win11 据此在最大化按钮旁弹出贴靠布局；空白处当标题栏，拖动、双击、贴边都由系统处理
        WM_NCHITTEST if a.bar.is_some() => {
            let def = (a.u.DefWindowProcW)(hwnd, msg, wp, lp);
            if def != 1 { return def; }
            let mut pt = POINT { x: (lp & 0xFFFF) as u16 as i16 as i32, y: ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 };
            if let Some(f) = a.u.ScreenToClient { f(hwnd, &mut pt); }
            if pt.y >= a.bar_px() as i32 { return 1; }
            let s = a.scale;
            let button = a.bar.as_ref().and_then(|b| b.button_at(pt.x as f32 / s, pt.y as f32 / s, a.px.0 as f32 / s));
            // 上边缘用来改大小；按钮上只留最上面一点，免得点按钮时误拖
            let edge = if button.is_some() { (2.0 * s) as i32 } else { a.frame_px() };
            if pt.y < edge && !a.zoomed() { return 12; }
            match button { Some(CaptionButton::Minimize) => 8, Some(CaptionButton::Maximize) => 9, Some(CaptionButton::Close) => 20, None => 2 }
        }
        WM_NCMOUSEMOVE if a.bar.is_some() => {
            let on = caption_of(wp);
            if on.is_some() && !a.nc_tracking {
                // TME_LEAVE | TME_NONCLIENT
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: 0x0002 | 0x0010, hwndTrack: hwnd, dwHoverTime: 0 };
                (a.u.TrackMouseEvent)(&mut t);
                a.nc_tracking = true;
            }
            let held = (a.u.GetKeyState)(1) as u16 & 0x8000 != 0;
            if let Some(b) = a.bar.as_mut() {
                let pressed = if held { b.pressed } else { None };
                if b.hover != on || b.pressed != pressed { b.hover = on; b.pressed = pressed; a.dirty = true; }
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_NCMOUSELEAVE if a.bar.is_some() => {
            a.nc_tracking = false;
            if let Some(b) = a.bar.as_mut() { b.hover = None; b.pressed = None; }
            a.dirty = true;
            0
        }
        // 按钮由自己处理：交给系统的话，它会在这里画出旧式的标题栏按钮
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if a.bar.is_some() && caption_of(wp).is_some() => {
            finish_ime(a);
            if let Some(b) = a.bar.as_mut() { b.hover = caption_of(wp); b.pressed = b.hover; }
            a.dirty = true;
            0
        }
        WM_NCLBUTTONUP if a.bar.is_some() && caption_of(wp).is_some() => {
            let on = caption_of(wp);
            let hit = a.bar.as_mut().map(|b| b.pressed.take() == on).unwrap_or(false);
            a.dirty = true;
            if hit {
                let command = match on { Some(CaptionButton::Minimize) => 0xF020, Some(CaptionButton::Maximize) if a.zoomed() => 0xF120, Some(CaptionButton::Maximize) => 0xF030, _ => SC_CLOSE };
                // 窗口马上要变：不留着高亮
                if let Some(b) = a.bar.as_mut() { b.hover = None; }
                if let Some(f) = a.u.PostMessageW { f(hwnd, WM_SYSCOMMAND, command as WPARAM, 0); }
            }
            0
        }
        WM_NCRBUTTONUP if a.sysmenu != 0 && wp == 2 => { system_menu(a, (lp & 0xFFFF) as u16 as i16 as i32, ((lp >> 16) & 0xFFFF) as u16 as i16 as i32); 0 }
        // Alt+空格
        WM_SYSCOMMAND if a.sysmenu != 0 && (wp as u32 & 0xFFF0) == 0xF100 && lp == 0x20 => {
            let mut r = RECT::default();
            if let Some(f) = a.u.GetWindowRect { f(hwnd, &mut r); }
            system_menu(a, r.left + a.frame_px(), r.top + a.bar_px() as i32);
            0
        }
        // lParam = -1：只改状态，不让系统重画标题栏
        WM_NCACTIVATE if a.bar.is_some() => {
            if let Some(b) = a.bar.as_mut() { b.active = wp != 0; }
            a.dirty = true;
            (a.u.DefWindowProcW)(hwnd, msg, wp, -1)
        }
        // 无边框子窗口：整个窗口都是客户区（DWM 仍画阴影：边框扩展 1 像素，见 apply_dwm）
        WM_NCCALCSIZE if a.frameless && wp != 0 => 0,
        // 无边框且没有 DWM 合成：不让默认处理在激活 / 失去激活时重画标题栏（会画到客户区上）
        WM_NCACTIVATE if a.frameless && !a.dwm_on => 1,
        // 无边框子窗口：指针下有控件（或对话框 / 菜单 / 浮层开着）时是客户区，空白处当标题栏，按住可拖动窗口；不给改大小的边
        WM_NCHITTEST if a.frameless => {
            let mut pt = POINT { x: (lp & 0xFFFF) as u16 as i16 as i32, y: ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 };
            if let Some(f) = a.u.ScreenToClient { f(hwnd, &mut pt); }
            let (x, y) = (pt.x as f32 / a.scale, pt.y as f32 / a.scale);
            if a.root.wants_pointer(x, y) { 1 } else { 2 }
        }
        WM_MOUSEMOVE => {
            if !a.tracking {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: 2, hwndTrack: hwnd, dwHoverTime: 0 };
                (a.u.TrackMouseEvent)(&mut t);
                a.tracking = true;
            }
            super::set_mods(wp & 0x8 != 0, wp & 0x4 != 0);
            let (x, y) = xy(a);
            dispatch(a, Input::Move(x, y));
            0
        }
        WM_MOUSELEAVE => { a.tracking = false; dispatch(a, Input::Leave); 0 }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let d = ((wp >> 16) & 0xFFFF) as u16 as i16 as f32 / 120.0;
            let horiz = msg == WM_MOUSEHWHEEL || (wp & 0x0004) != 0;
            let d = if msg == WM_MOUSEHWHEEL { -d } else { d };
            let mut pt = POINT { x: (lp & 0xFFFF) as u16 as i16 as i32, y: ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 };
            if let Some(f) = a.u.ScreenToClient { f(hwnd, &mut pt); }
            dispatch(a, Input::Wheel(pt.x as f32 / a.scale, (pt.y - a.bar_px() as i32) as f32 / a.scale, d, horiz));
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            finish_ime(a);
            (a.u.SetCapture)(hwnd);
            super::set_mods(wp & 0x8 != 0, wp & 0x4 != 0);
            let (x, y) = xy(a);
            dispatch(a, Input::Down(x, y, if msg == WM_LBUTTONDBLCLK { 2 } else { 1 }));
            0
        }
        // 右键：按下关掉已开的右键菜单；抬起时在 TextBox 上打开 TextCommandBarFlyout（自己处理抬起，不再由 DefWindowProc 转成 WM_CONTEXTMENU）
        WM_RBUTTONDOWN => { finish_ime(a); root_call(a, |r, cx| r.right_down(cx)); 0 }
        WM_RBUTTONUP => {
            let (x, y) = xy(a);
            let mut opened = false;
            root_call(a, |r, cx| { opened = r.context_menu(Some((x, y)), cx); });
            if a.debug_input { debug_log(&format!("{:.3} RBUTTONUP ({:.0},{:.0}) 打开右键菜单 {}：{}\r\n", a.now(), x, y, opened, a.root.ctx_diag)); }
            0
        }
        // Shift+F10 / 菜单键（lParam = -1）：在插入点处打开
        WM_CONTEXTMENU => {
            if (lp as u32) == 0xFFFF_FFFF {
                finish_ime(a);
                let mut opened = false;
                root_call(a, |r, cx| { opened = r.context_menu(None, cx); });
                if a.debug_input { debug_log(&format!("{:.3} CONTEXTMENU（键盘）打开右键菜单 {}：{}\r\n", a.now(), opened, a.root.ctx_diag)); }
                return 0;
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_LBUTTONUP => { (a.u.ReleaseCapture)(); super::set_mods(wp & 0x8 != 0, wp & 0x4 != 0); let (x, y) = xy(a); dispatch(a, Input::Up(x, y)); 0 }
        // 触屏（Win8+）：只处理手指；笔与鼠标交给系统（产生正常的鼠标消息）
        WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP | WM_POINTERCAPTURECHANGED => {
            let id = (wp & 0xFFFF) as u32;
            let mut ty = 0u32;
            let is_touch = a.u.GetPointerType.map(|f| f(id, &mut ty) != 0 && ty == 2).unwrap_or(false);
            let primary = (wp >> 16) & 0x2000 != 0;
            if !is_touch || !primary && msg != WM_POINTERCAPTURECHANGED { return (a.u.DefWindowProcW)(hwnd, msg, wp, lp); }
            let mut pt = POINT { x: (lp & 0xFFFF) as u16 as i16 as i32, y: ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 };
            if let Some(f) = a.u.ScreenToClient { f(hwnd, &mut pt); }
            let (x, y) = (pt.x as f32 / a.scale, (pt.y - a.bar_px() as i32) as f32 / a.scale);
            let phase = match msg { WM_POINTERDOWN => 0, WM_POINTERUPDATE => 1, WM_POINTERUP => 2, _ => 3 };
            if phase == 0 { finish_ime(a); }
            touch(a, phase, x, y);
            0
        }
        WM_KEYDOWN | WM_KEYUP => {
            let (ctrl, shift) = mods(a);
            dispatch(a, Input::Key { vk: wp as u32, down: msg == WM_KEYDOWN, shift, ctrl });
            // F8 抬起：结束 Alt+F8 显示密码（Alt 先松开时 F8 抬起是 WM_KEYUP）
            if msg == WM_KEYUP && wp == 0x77 { root_call(a, |r, _| { r.password_peek(false); }); }
            0
        }
        // Alt+↓ / Alt+↑：打开 / 关闭下拉（翻成 F4）
        WM_SYSKEYDOWN if wp == 0x28 || wp == 0x26 => { dispatch(a, Input::Key { vk: 0x73, down: true, shift: false, ctrl: false }); 0 }
        // Alt+F8：按住显示密码框的明文（PasswordBox）；不是密码框时照常交给系统
        WM_SYSKEYDOWN | WM_SYSKEYUP if wp == 0x77 => {
            let mut done = false;
            root_call(a, |r, _| { done = r.password_peek(msg == WM_SYSKEYDOWN); });
            if done { 0 } else { (a.u.DefWindowProcW)(hwnd, msg, wp, lp) }
        }
        WM_CHAR => {
            let u = wp as u32 as u16;
            if (0xD800..0xDC00).contains(&u) { a.hi = u; return 0; }
            let c = if (0xDC00..0xE000).contains(&u) && a.hi != 0 { let v = 0x10000 + (((a.hi as u32) - 0xD800) << 10) + (u as u32 - 0xDC00); a.hi = 0; char::from_u32(v) } else { char::from_u32(u as u32) };
            if let Some(c) = c { if !c.is_control() { dispatch(a, Input::Char(c)); } }
            0
        }
        WM_KILLFOCUS => { finish_ime(a); destroy_sys_caret(a); dispatch(a, Input::Blur); 0 }
        WM_ACTIVATE => {
            // 在后台时可能漏了系统的颜色通知，也可能有一帧没显示出来：回到前台时核对一遍，并重新呈现
            a.active = wp & 0xFFFF != 0;
            if a.active { refresh_system_colors(a); }
            present_again(a);
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u16 == 1 {
                let id = match a.root.cursor { 1 => 32513usize, 2 => 32649, 3 => 32644, _ => 32512 };
                (a.u.SetCursor)((a.u.LoadCursorW)(0, id as *const u16));
                return 1;
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_TIMER => {
            a.dirty = true;
            // 系统模态循环里（拖动窗口 / 改大小）主循环不转：由定时器出帧，动画不会冻住
            if wp == TIMER_MODAL && a.in_modal && a.px.0 > 0 && a.px.1 > 0 {
                let t = a.now().max(a.last_t);
                a.last_t = t;
                a.dirty = false;
                frame(a, t, false);
            }
            0
        }
        WM_ENTERSIZEMOVE => { a.in_modal = true; (a.u.SetTimer)(hwnd, TIMER_MODAL, 15, std::ptr::null()); 0 }
        WM_EXITSIZEMOVE => { a.in_modal = false; if let Some(k) = a.u.KillTimer { k(hwnd, TIMER_MODAL); } a.dirty = true; 0 }
        WM_APP_WAKE => { a.root.refresh(); a.dirty = true; 0 }
        WM_IME_STARTCOMPOSITION => { a.composing = true; position_ime(a); 0 }
        WM_IME_COMPOSITION => {
            let f = lp as u32;
            if f & GCS_RESULTSTR != 0 { if let Some(s) = ime_result(a) { dispatch(a, Input::Ime(s)); } }
            if f & 0x0008 != 0 { let (s, at, cur) = ime_comp(a); dispatch(a, Input::ImeComp(s, at, cur)); }
            position_ime(a);
            0
        }
        WM_IME_ENDCOMPOSITION => { a.composing = false; destroy_sys_caret(a); dispatch(a, Input::ImeComp(String::new(), Vec::new(), 0)); 0 }
        WM_SETTINGCHANGE => {
            if lp != 0 {
                let p = lp as *const u16;
                let mut n = 0usize;
                while n < 64 && *p.add(n) != 0 { n += 1; }
                if String::from_utf16_lossy(std::slice::from_raw_parts(p, n)) == "ImmersiveColorSet" { system_colors_changed(a); }
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => {
            system_colors_changed(a);
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_DWMCOMPOSITIONCHANGED => {
            apply_dwm(a);
            let had = a.bar.is_some();
            setup_bar(a);
            if had != a.bar.is_some() {
                if a.px.0 > 0 && a.px.1 > 0 { a.size_root(); }
                (a.u.SetWindowPos)(hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020);
            }
            a.dirty = true;
            0
        }
        // 主窗口销毁 = 退出应用；子窗口销毁只是这个窗口没了（主循环随后移除）
        WM_DESTROY => { if a.kid.is_some() { a.dead = true; } else { (a.u.PostQuitMessage)(0); } 0 }
        // 子窗口被用户关掉（×、Alt+F4、系统菜单）：记下来让下一次构建把应用的 open 置为 false，窗口立即销毁
        WM_CLOSE if a.kid.is_some() => {
            if a.root.closable {
                if let (Some(id), Some(m)) = (a.kid, w()) { m.root.kids.mark_closed(id); m.dirty = true; }
                (a.u.DestroyWindow)(hwnd);
                a.dead = true;
            }
            0
        }
        // ui.set_closable(false)：X 按钮、Alt+F4、系统菜单“关闭”、任务栏缩略图关闭都走 WM_SYSCOMMAND(SC_CLOSE) → WM_CLOSE，两处都拦下；
        // ui.quit() 直接 DestroyWindow，不经过这里
        // ui.set_close_hides(true)：主窗口藏起来，下一轮循环里真正隐藏，应用接着运行
        WM_CLOSE if !a.root.close_request() => { a.dirty = true; 0 }
        WM_SYSCOMMAND if !a.root.closable && (wp as u32 & 0xFFF0) == SC_CLOSE => 0,
        // 系统菜单弹出前系统会按窗口状态刷新各项（还原 / 最大化…）：之后再把“关闭”置灰一次
        WM_INITMENUPOPUP => { let r = (a.u.DefWindowProcW)(hwnd, msg, wp, lp); if (lp >> 16) & 0xFFFF != 0 && !a.root.closable { sync_close_menu(a, wp as isize); } r }
        _ => (a.u.DefWindowProcW)(hwnd, msg, wp, lp),
    }
}

/// 剪贴板（CF_UNICODETEXT），以 hwnd 为剪贴板所有者
fn clip_host(u: &User32, hwnd: HWND) -> Host {
    let (open, close, empty, getd, setd) = (u.OpenClipboard, u.CloseClipboard, u.EmptyClipboard, u.GetClipboardData, u.SetClipboardData);
    Host {
        clip_get: Box::new(move || unsafe {
            if open(hwnd) == 0 { return None; }
            let h = getd(13);
            let mut out = None;
            if h != 0 { let p = GlobalLock(h) as *const u16; if !p.is_null() { let mut n = 0usize; while *p.add(n) != 0 { n += 1; } out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n))); GlobalUnlock(h); } }
            close();
            out
        }),
        clip_set: Box::new(move |s: &str| unsafe {
            if open(hwnd) == 0 { return; }
            empty();
            let w: Vec<u16> = s.encode_utf16().chain(Some(0)).collect();
            let h = GlobalAlloc(0x0002, w.len() * 2);
            if h != 0 { let p = GlobalLock(h) as *mut u16; if !p.is_null() { std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len()); GlobalUnlock(h); if setd(13, h) == 0 { GlobalFree(h); } } }
            close();
        }),
    }
}
/// 窗口所在屏幕的工作区（不含任务栏）
fn work_area(u: &User32, hwnd: HWND) -> RECT {
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { (u.GetMonitorInfoW)((u.MonitorFromWindow)(hwnd, 2), &mut mi) };
    mi.rcWork
}
/// 大小换成 ww × wh，中心不动，不跑出工作区
fn centred_in(wa: RECT, now: RECT, ww: i32, wh: i32) -> (i32, i32) {
    // min / max 而不是 clamp：工作区异常（宽高为负）时 clamp 会 panic
    (((now.left + now.right - ww) / 2).min(wa.right - ww).max(wa.left), ((now.top + now.bottom - wh) / 2).min(wa.bottom - wh).max(wa.top))
}
/// 工作区右下角、离边 margin 像素
fn corner_of(wa: RECT, ww: i32, wh: i32, margin: f32) -> (i32, i32) {
    let m = margin.round() as i32;
    ((wa.right - ww - m).max(wa.left), (wa.bottom - wh - m).max(wa.top))
}
/// 主窗口的子窗口表与真正的窗口对齐：表里没了的销毁，新出现的创建，标题变了的更新
fn sync_kids() {
    let Some(main) = w() else { return };
    let want: Vec<(Id, WindowCfg, bool)> = main.root.kids.list.iter().map(|k| (k.id, k.cfg.clone(), k.closed_by_user)).collect();
    for kw in kids().iter_mut() {
        if kw.dead { continue; }
        if !want.iter().any(|(id, _, _)| Some(*id) == kw.kid) { unsafe { (kw.u.DestroyWindow)(kw.hwnd); } kw.dead = true; }
    }
    kids().retain(|kw| !kw.dead);
    for (id, cfg, closed) in &want {
        if *closed { continue; }
        if let Some(kw) = kids().iter_mut().find(|k| k.kid == Some(*id)) {
            if kw.title_set != cfg.title {
                kw.title_set = cfg.title.clone();
                let t = wide(&crate::i18n::tr(&cfg.title));
                if let Some(f) = kw.u.SetWindowTextW { unsafe { f(kw.hwnd, t.as_ptr()); } }
            }
            // 无边框的、高度跟着内容走的，配置尺寸变了要跟着改；放在右下角的右下角不动，其余的中心不动。
            // 有标题栏、跟着内容走的以前漏了：高度算出来了，窗口还是刚打开时那么高，下面空一大块（LetRecovery 补丁 0009）
            if kw.size_set != cfg.size && (kw.frameless || cfg.fit.is_some()) {
                kw.size_set = cfg.size;
                let (hwnd, scale, setpos) = (kw.hwnd, kw.scale, kw.u.SetWindowPos);
                let (ww, wh) = if kw.frameless { ((cfg.size.0 * scale).round() as i32, (cfg.size.1 * scale).round() as i32) } else { kw.outer_px(cfg.size.0, cfg.size.1) };
                let mut now = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                let known = !kw.frameless && kw.u.GetWindowRect.map(|f| unsafe { f(hwnd, &mut now) } != 0).unwrap_or(false);
                let at = cfg.corner.map(|margin| { let wa = work_area(&kw.u, hwnd); corner_of(wa, ww, wh, margin * scale) })
                    .or_else(|| known.then(|| centred_in(work_area(&kw.u, hwnd), now, ww, wh)));
                let (x, y) = at.unwrap_or((0, 0));
                // SWP_NOZORDER | SWP_NOACTIVATE（没有指定位置时加 SWP_NOMOVE）。会同步发来 WM_SIZE，不跨着它持有引用
                unsafe { setpos(hwnd, 0, x, y, ww, wh, 0x0004 | 0x0010 | if at.is_none() { 0x0002 } else { 0 }); }
            }
            continue;
        }
        let Some(kw) = w().and_then(|m| create_kid(m, *id, cfg)) else { continue };
        let (hwnd, frameless, setpos) = (kw.hwnd, kw.frameless, kw.u.SetWindowPos);
        // 先登记再显示：ShowWindow 同步发来的 WM_SIZE 等消息要能找到这个窗口
        kids().push(kw);
        // 无边框：创建时的 WM_NCCALCSIZE 发生在登记之前（按普通边框算的），登记后让系统重算一次框架（SWP_FRAMECHANGED），整个窗口成为客户区
        if frameless { unsafe { setpos(hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020); } }
        show_kid(hwnd);
    }
}
/// 创建子窗口（先不显示）。样式：普通 = WS_OVERLAPPEDWINDOW；不能改大小 = 去掉 WS_THICKFRAME / WS_MAXIMIZEBOX；
/// 无边框 = WS_POPUP | WS_THICKFRAME | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX，非客户区在 WM_NCCALCSIZE 里去掉（保留 DWM 阴影与圆角）。
/// 归属主窗口时以主窗口为所有者（不占任务栏按钮），否则带 WS_EX_APPWINDOW
fn create_kid(main: &W, id: Id, cfg: &WindowCfg) -> Option<Box<W>> {
    let u = User32::load()?;
    let g = Gdi32::load()?;
    // 无边框：有 DWM 合成时保留 WS_CAPTION（DWM 据此画阴影、Win11 圆角）；没有合成（Win7 基本主题 / PE）时不要标题栏样式，
    // 否则激活时系统会把标题栏画到客户区上（见 WM_NCACTIVATE）
    let comp = Dwm::load().and_then(|d| d.DwmIsCompositionEnabled).map(|f| { let mut b: BOOL = 0; unsafe { f(&mut b) >= 0 && b != 0 } }).unwrap_or(false);
    let style: u32 = if cfg.frameless { 0x8000_0000 | 0x0004_0000 | if comp { 0x00C0_0000 } else { 0 } | 0x0008_0000 | 0x0002_0000 } else if cfg.resizable { 0x00CF_0000 } else { 0x00CA_0000 };
    let ex: u32 = if cfg.topmost { 0x0000_0008 } else { 0 } | if cfg.tool { 0x0000_0080 } else if cfg.owned { 0 } else { 0x0004_0000 };
    let owner = if cfg.owned { main.hwnd } else { 0 };
    let inst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let cls = wide("FluentRSApp");
    let title = wide(&crate::i18n::tr(&cfg.title));
    let cw = 0x8000_0000u32 as i32;
    let hwnd = unsafe { (u.CreateWindowExW)(ex, cls.as_ptr(), title.as_ptr(), style, cw, cw, 320, 240, owner, 0, inst, std::ptr::null_mut()) };
    if hwnd == 0 { return None; }
    let shcore = Shcore::load();
    let dpi = query_dpi(&u, &g, shcore.as_ref(), hwnd);
    let scale = dpi as f32 / 96.0;
    // 尺寸：客户区 = 配置尺寸 × 缩放；位置：主窗口中央（主窗口隐藏 / 最小化时放在它所在屏幕的工作区中央）
    let (cwpx, chpx) = ((cfg.size.0 * scale).round() as i32, (cfg.size.1 * scale).round() as i32);
    let mut r = RECT { left: 0, top: 0, right: cwpx, bottom: chpx };
    if !cfg.frameless { unsafe { match u.AdjustWindowRectExForDpi { Some(f) => { f(&mut r, style, 0, ex, dpi); } None => { (u.AdjustWindowRectEx)(&mut r, style, 0, ex); } } } }
    let (ww, wh) = (r.right - r.left, r.bottom - r.top);
    let iconic = main.u.IsIconic.map(|f| unsafe { f(main.hwnd) } != 0).unwrap_or(false);
    let mut mr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let over_main = main.shown && !iconic && main.u.GetWindowRect.map(|f| unsafe { f(main.hwnd, &mut mr) } != 0).unwrap_or(false);
    let (x, y) = unsafe {
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mon = (u.MonitorFromWindow)(main.hwnd, 2);
        let wa = if (u.GetMonitorInfoW)(mon, &mut mi) != 0 { mi.rcWork } else { RECT { left: 0, top: 0, right: ww, bottom: wh } };
        if let Some(margin) = cfg.corner { corner_of(wa, ww, wh, margin * scale) } else {
        let (cx0, cy0) = if over_main { ((mr.left + mr.right) / 2, (mr.top + mr.bottom) / 2) } else { ((wa.left + wa.right) / 2, (wa.top + wa.bottom) / 2) };
        ((cx0 - ww / 2).clamp(wa.left, (wa.right - ww).max(wa.left)), (cy0 - wh / 2).clamp(wa.top, (wa.bottom - wh).max(wa.top)))
        }
    };
    unsafe { (u.SetWindowPos)(hwnd, 0, x, y, ww, wh, 0x0004 | 0x0010); }
    let gpu = if main.gpu.is_some() { Gpu::new(hwnd, 1, 1).ok() } else { None };
    let blink = main.blink_ms;
    let placeholder = Root::new_kid(cfg, main.root.theme_mode, main.root.system_theme, main.root.palette);
    let kw = W { u, g, dwm: Dwm::load(), imm: Imm32::load(), adv: Advapi32::load(), hwnd, dpi, scale, px: (0, 0), build: main.build, fonts: main.fonts.clone(), root: placeholder,
        qpf: main.qpf, t0: main.t0, gpu, gpu_note: String::new(), paint_rc: None, presented_px: (0, 0), back: None, bgra: Vec::new(),
        dwm_on: false, mica: false, want_mica: cfg.mica && !cfg.frameless, dwm_theme: None, active: false, recheck: Vec::new(), retry: (f64::INFINITY, 0.25), tracking: false, hi: 0, blink_ms: blink, composing: false, sys_caret: false, dirty: true, last_t: main.last_t, in_modal: false,
        winmm: None, hires: false, slow: (0, 0.0, 0.0), debug_input: main.debug_input, flag: main.flag.clone(), raise: Default::default(), trace: None, sys_close: true, ime_off: false, psapi: None,
        fit: None, fitted: 0.0, kid: Some(id), swapped: false, dead: false, frameless: cfg.frameless, resizable: cfg.resizable && !cfg.frameless, min: cfg.min, style, shown: true, ever_shown: true, title_set: cfg.title.clone(), size_set: cfg.size,
        bar_cfg: None, bar_title: String::new(), bar: None, sysmenu: 0, nc_tracking: false };
    Some(Box::new(kw))
}
/// 子窗口第一次露面：剪贴板、DWM，显示后按客户区尺寸出第一帧，画好再解除隐身（与主窗口相同）。
/// ShowWindow 会同步发来 WM_SIZE 等消息（它们自己借 Root），所以前后分两次借，不跨着 ShowWindow 持有引用
fn show_kid(hwnd: HWND) {
    let cloak = |kw: &W, on: bool| { if let Some(f) = kw.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) { let v: BOOL = on as BOOL; unsafe { f(kw.hwnd, 13, &v as *const BOOL as *const c_void, 4); } } };
    let Some(kw) = w_of(hwnd) else { return };
    let show = kw.u.ShowWindow;
    let _ = with_kid(kw, |kw| {
        kw.root.host = clip_host(&kw.u, hwnd);
        apply_dwm(kw);
        cloak(kw, true);
    });
    unsafe { show(hwnd, 1); }
    let Some(kw) = w_of(hwnd) else { return };
    let _ = with_kid(kw, |kw| {
        let t = kw.now().max(kw.last_t);
        kw.last_t = t;
        kw.dirty = false;
        frame(kw, t, true);
        cloak(kw, false);
        unsafe {
            if let Some(f) = kw.u.SetForegroundWindow { f(hwnd); }
            if let Some(f) = kw.u.BringWindowToTop { f(hwnd); }
        }
    });
}
/// 子窗口的状态（借好 Root 后求）：(要出帧：脏 / 动画中, 下一次定时唤醒, 要闪插入点)
fn kid_state(kw: &mut W) -> Option<(bool, Option<f64>, bool)> {
    with_kid(kw, |kw| {
        if kw.px.0 == 0 || kw.px.1 == 0 { return (false, None, false); }
        let now = kw.now();
        let res = kw.ctx_parts();
        let cx = Ctx { res: &res, fonts: &kw.fonts, scale: kw.scale, now, anim: true, blink_ms: kw.blink_ms };
        (kw.dirty || kw.root.animating(&cx), kw.root.next_wake(now), kw.root.wants_blink())
    })
}
/// 运行应用（阻塞到窗口关闭）
pub fn run(cfg: AppCfg, build: Box<dyn FnMut(&mut Ui, usize)>) -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let Some(u) = User32::load() else { return 10 };
    let Some(g) = Gdi32::load() else { return 11 };
    let dwm = Dwm::load();
    let shcore = Shcore::load();
    let imm = Imm32::load();
    let nt = Ntdll::load();
    let adv = Advapi32::load();
    let winmm = Winmm::load();
    unsafe { *std::ptr::addr_of_mut!(DEFPROC) = Some(u.DefWindowProcW); }
    if let Some(p) = u.PostMessageW { POST.store(p as usize, Ordering::Release); }
    unsafe {
        let mut ok = false;
        if let Some(f) = u.SetProcessDpiAwarenessContext { ok = f(-4) != 0; }
        if !ok { if let Some(f) = shcore.as_ref().and_then(|s| s.SetProcessDpiAwareness) { ok = f(2) >= 0; } }
        if !ok && u.GetDpiForWindow.is_none() { if let Some(f) = u.SetProcessDPIAware { f(); } }
    }
    let mut build_no = 0u32;
    if let Some(n) = &nt {
        let mut vi: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
        vi.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        if unsafe { (n.RtlGetVersion)(&mut vi) } == 0 { build_no = vi.dwBuildNumber; }
    }
    let font_dir = windows_dir().map(|w| std::path::PathBuf::from(w).join("Fonts"));
    let fonts = Fonts::load(font_dir.as_deref());
    let sys_theme = adv.as_ref().map(read_system_theme).unwrap_or(Theme::Light);
    let palette = adv.as_ref().and_then(read_system_palette).unwrap_or(PALETTE_WIN11);
    let want_mica = cfg.mica && !args.iter().any(|a| a == "--no-mica");
    let (w0, h0) = cfg.size;
    let min = cfg.min.unwrap_or((480.0, 360.0));
    let fit = cfg.fit;
    let (bar_cfg, bar_title) = (cfg.title_bar, crate::i18n::tr(&cfg.title));
    let title = wide(&bar_title);
    let root = Root::new(cfg, build, sys_theme, palette, false);
    let inst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let cls = wide("FluentRSApp");
    let cursor = unsafe { (u.LoadCursorW)(0, 32512usize as *const u16) };
    let icon = u.LoadImageW.map(|f| unsafe { f(inst, 1usize as *const u16, 1, 0, 0, 0x40) }).unwrap_or(0);
    let wc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style: 0x0008, lpfnWndProc: wndproc, cbClsExtra: 0, cbWndExtra: 0, hInstance: inst, hIcon: icon, hCursor: cursor, hbrBackground: 0, lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: icon };
    if unsafe { (u.RegisterClassExW)(&wc) } == 0 { return 12; }
    // 高度跟着内容走的小窗口不能改大小，也不能最大化
    let style = window_style(fit.is_some());
    let cw = 0x8000_0000u32 as i32;
    let hwnd = unsafe { (u.CreateWindowExW)(0, cls.as_ptr(), title.as_ptr(), style, cw, cw, 960, 720, 0, 0, inst, std::ptr::null_mut()) };
    if hwnd == 0 { return 13; }
    let dpi = query_dpi(&u, &g, shcore.as_ref(), hwnd);
    let scale = dpi as f32 / 96.0;
    let blink = unsafe { (u.GetCaretBlinkTime)() };
    let mut qpf = 0i64;
    let mut t0 = 0i64;
    unsafe { QueryPerformanceFrequency(&mut qpf); QueryPerformanceCounter(&mut t0); }
    let (flag, raise) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let mut a = W { u, g, dwm, imm, adv, hwnd, dpi, scale, px: (0, 0), build: build_no, fonts: Rc::new(fonts), root, qpf: qpf.max(1) as f64, t0, gpu: None, gpu_note: String::new(), paint_rc: None, presented_px: (0, 0), back: None, bgra: Vec::new(),
        dwm_on: false, mica: false, want_mica, dwm_theme: None, active: false, recheck: Vec::new(), retry: (f64::INFINITY, 0.25), tracking: false, hi: 0, blink_ms: if blink == 0 || blink == u32::MAX { 530 } else { blink }, composing: false, sys_caret: false, dirty: true, last_t: 0.0, in_modal: false, winmm, hires: false, slow: (0, 0.0, 0.0), debug_input: std::env::var_os("FLUENT_DEBUG_INPUT").is_some(), flag: flag.clone(), raise: raise.clone(),
        trace: std::env::var_os("FLUENT_TRACE").map(|_| Trace::default()), sys_close: true, ime_off: false,
        psapi: if std::env::var_os("FLUENT_TRACE").is_some() { Psapi::load() } else { None },
        fit: fit.map(|most| (w0, most)), fitted: 0.0, kid: None, swapped: false, dead: false, frameless: false, resizable: true, min, style, shown: false, ever_shown: false, title_set: String::new(), size_set: (0.0, 0.0), bar_cfg, bar_title, bar: None, sysmenu: 0, nc_tracking: false };
    a.root.proxy = Some(Proxy { hwnd, flag, raise });
    a.root.host = clip_host(&a.u, hwnd);
    apply_dwm(&mut a);
    setup_bar(&mut a);
    // 窗口大小（内容 = 配置尺寸 × 缩放），放在工作区中央
    unsafe {
        let (ww, wh) = a.outer_px(w0, h0);
        let (x, y) = a.work_area().map_or((0, 0), |wa| (wa.left + ((wa.right - wa.left - ww) / 2).max(0), wa.top + ((wa.bottom - wa.top - wh) / 2).max(0)));
        (a.u.SetWindowPos)(hwnd, 0, x, y, ww, wh, 0x0004 | 0x0010);
    }
    if args.iter().any(|x| x == "--renderer=cpu") { a.gpu_note = "--renderer=cpu".into(); }
    else { match Gpu::new(hwnd, 1, 1) { Ok(gp) => a.gpu = Some(gp), Err(e) => a.gpu_note = e } }
    unsafe { *std::ptr::addr_of_mut!(WIN) = Some(a); }
    // 登记之后让系统重算一次框架：创建时按系统标题栏算的
    if let Some(a) = w() { if a.bar.is_some() { let f = a.u.SetWindowPos; unsafe { f(hwnd, 0, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020); } } }
    let (peek, trans, disp, showw) = { let a = w().expect("app"); (a.u.PeekMessageW, a.u.TranslateMessage, a.u.DispatchMessageW, a.u.ShowWindow) };
    // 首帧画好再露面（DWMWA_CLOAK）
    let cloak = |on: bool| { if let Some(f) = w().and_then(|a| a.dwm.as_ref()).and_then(|d| d.DwmSetWindowAttribute) { let v: BOOL = on as BOOL; unsafe { f(hwnd, 13, &v as *const BOOL as *const c_void, 4); } } };
    // 先按客户区尺寸构建一次（还不显示、不呈现）：应用可以在第一次构建里 ui.set_window_visible(false)，
    // 主窗口就从头到尾不露面（例如先只显示启动界面）。显示后 WM_SIZE 给的是同一尺寸，不会重复排版
    if let Some(a) = w() {
        a.root.set_size(((w0 * a.scale).round() as u32).max(1), ((h0 * a.scale).round() as u32).max(1), a.scale);
        let t = a.now(); a.last_t = t; frame(a, t, true);
    }
    // 显示主窗口（隐身显示 → 出帧 → 解除隐身 → 要前台）。first：第一次显示（SW_SHOWNORMAL）
    let show_main = |first: bool| {
        if first { cloak(true); }
        let iconic = w().and_then(|a| a.u.IsIconic).map(|f| unsafe { f(hwnd) } != 0).unwrap_or(false);
        if let Some(a) = w() { a.shown = true; a.ever_shown = true; a.dirty = true; }
        unsafe { showw(hwnd, if first { 1 } else if iconic { 9 } else { 5 }); }
        if let Some(a) = w() {
            // ShowWindow 已经发来 WM_SIZE；再出一帧保证内容完整
            let t = a.now().max(a.last_t); a.last_t = t; frame(a, t, true);
        }
        if first { cloak(false); }
        // 解除隐身后再要一次前台：启动时窗口隐身显示，激活不会把它提到其他窗口之上（表现为“打开 exe 窗口在后面”）。
        // 由用户启动的进程有前台权限（启动它的资源管理器是前台进程）；拿不到权限时系统只闪任务栏按钮，不抢焦点。
        if let Some(a) = w() {
            unsafe {
                if let Some(f) = a.u.SetForegroundWindow { f(hwnd); }
                if let Some(f) = a.u.BringWindowToTop { f(hwnd); }
            }
        }
    };
    fit_window();
    if w().map(|a| a.root.visible).unwrap_or(true) { show_main(true); }
    sync_kids();
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let Some(a) = w() else { return 0 };
        // 1. 空闲：等消息（或到下一个定时时刻）。最小化 / 隐藏时主窗口什么都不画，只等消息
        let visible = a.shown && a.px.0 > 0 && a.px.1 > 0;
        let now = a.now();
        if a.recheck.first().is_some_and(|t| *t <= now) { a.recheck.remove(0); refresh_system_colors(a); }
        if a.retry.0 <= now { a.dirty = true; }
        // 主窗口看不见但仍要构建：有子窗口（子窗口的内容在主窗口构建里产生），或应用把它隐藏了（定时刷新照常）
        let bg_build = !visible && (!kids().is_empty() || !a.root.visible);
        let mut busy = visible && (a.dirty || { let res = a.ctx_parts(); let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: true, blink_ms: a.blink_ms }; a.root.animating(&cx) });
        // 子窗口里的操作（或子窗口出帧时的控件状态变化）要主窗口构建；主窗口隐藏时它自己的构建请求也算
        if a.root.kids.want_build() || (bg_build && a.root.wants_build()) { busy = true; }
        let now = a.now();
        let mut wake = if visible || bg_build { a.root.next_wake(now) } else { None };
        if visible && a.root.wants_blink() { let b = now + a.blink_ms as f64 / 1000.0 * 0.5; wake = Some(wake.map(|x| x.min(b)).unwrap_or(b)); }
        for t in a.recheck.first().copied().into_iter().chain(Some(a.retry.0).filter(|t| visible && t.is_finite())) { wake = Some(wake.map(|x| x.min(t)).unwrap_or(t)); }
        for kw in kids().iter_mut() {
            if kw.dead { continue; }
            if let Some((b, nw, bl)) = kid_state(kw) {
                busy |= b;
                if let Some(t) = nw { wake = Some(wake.map(|x| x.min(t)).unwrap_or(t)); }
                if bl { let b = now + kw.blink_ms as f64 / 1000.0 * 0.5; wake = Some(wake.map(|x| x.min(b)).unwrap_or(b)); }
            }
        }
        let Some(a) = w() else { return 0 };
        if !busy {
            if a.hires { a.hires = false; if let Some(f) = a.winmm.as_ref().and_then(|m| m.timeEndPeriod) { unsafe { f(1); } } }
            let ms = wake.map(|t| (((t - now) * 1000.0).ceil().max(0.0) as u32).min(60_000)).unwrap_or(u32::MAX);
            match a.u.MsgWaitForMultipleObjectsEx {
                Some(f) => unsafe { f(0, std::ptr::null(), ms, 0x04FF, 0x0004); },
                None => unsafe {
                    if ms != u32::MAX { (a.u.SetTimer)(hwnd, 7, ms.max(1), std::ptr::null()); }
                    let r = (a.u.GetMessageW)(&mut msg, 0, 0, 0);
                    if r <= 0 { return msg.wParam as i32; }
                    trans(&msg); disp(&msg);
                },
            }
            if let Some(a) = w() { a.dirty = true; }
            for kw in kids().iter_mut() { kw.dirty = true; }
        }
        // 2. 取完所有消息
        unsafe {
            while peek(&mut msg, 0, 0, 0, 1) != 0 {
                if msg.message == WM_QUIT { return msg.wParam as i32; }
                trans(&msg);
                disp(&msg);
            }
        }
        // 3. 出帧：动画时间取下一次垂直同步时刻
        let Some(a) = w() else { return 0 };
        if a.flag.swap(false, Ordering::AcqRel) { a.root.refresh(); }
        // 又打开了一次软件（Proxy::raise_window）。应用要知道自己又显示了，所以再构建一次
        if a.raise.swap(false, Ordering::AcqRel) {
            a.root.visible = true; a.root.refresh();
            let first = !a.ever_shown;
            show_main(first);
        }
        let Some(a) = w() else { return 0 };
        let visible = a.shown && a.px.0 > 0 && a.px.1 > 0;
        let builds0 = a.root.stats.builds;
        let now = a.now();
        let vb = a.vblank();
        let t = match vb { Some((next, per)) if next - now < per * 1.5 => next, _ => now }.max(a.last_t);
        if !visible {
            // 主窗口看不见：只在需要构建（子窗口里的操作、定时刷新到点、代理唤醒）时构建，不呈现主窗口
            if !kids().is_empty() || !a.root.visible {
                let due = a.root.wants_build() || a.root.kids.want_build() || a.root.next_wake(now).map(|x| x <= now).unwrap_or(false);
                if due { a.last_t = t; frame3(a, t, false); }
            }
            let Some(a) = w() else { return 0 };
            let built = a.root.stats.builds != builds0;
            let want = a.root.visible;
            if want && !a.shown { let first = !a.ever_shown; show_main(first); }
            let anim = after_main(built, t);
            if anim { wait_frame(t, vb); }
            continue;
        }
        a.last_t = t;
        a.dirty = false;
        let (cpu, presented, (t_build, t_present)) = frame3(a, t, false);
        fit_window();
        let Some(a) = w() else { return 0 };
        // 没显示出来的帧：0.25 秒后重试，一直被挡住就逐渐放慢到 2 秒一次
        a.retry = match a.gpu.as_ref() { Some(g) if g.need_present => (a.now() + a.retry.1, (a.retry.1 * 2.0).min(2.0)), _ => (f64::INFINITY, 0.25) };
        let mut animating = { let res = a.ctx_parts(); let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: t, anim: true, blink_ms: a.blink_ms }; a.root.animating(&cx) };
        // Direct2D 每帧呈现都要 10 ms 以上（且远超构建耗时）：多半是软件实现或驱动有问题，改用 CPU 合成更流畅
        if a.gpu.is_some() && animating && presented {
            a.slow.0 += 1; a.slow.1 += t_present; a.slow.2 += t_build;
            if a.slow.0 >= 45 {
                let (n, p, b) = (a.slow.0 as f64, a.slow.1, a.slow.2);
                if p / n > 0.010 && p > 2.0 * b {
                    a.gpu = None;
                    a.gpu_note = format!("Direct2D 呈现平均 {:.1} ms/帧，已自动改用 CPU 合成", p / n * 1000.0);
                    a.root.invalidate_all();
                    a.dirty = true;
                    if let Some(tr) = a.trace.as_ref() { let _ = tr; let line = format!("{}\r\n", a.gpu_note); if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("fluent_trace.txt")) { use std::io::Write; let _ = f.write_all(line.as_bytes()); } }
                }
                a.slow = (0, 0.0, 0.0);
            }
        }
        if let Some(tr) = a.trace.as_mut() {
            if presented {
                tr.frames += 1; tr.cpu += cpu; tr.cpu_max = tr.cpu_max.max(cpu);
                if let Some((_, per)) = vb { tr.period = per; if tr.last_present > 0.0 && t - tr.last_present > per * 1.5 && t - tr.last_present < 0.2 { tr.late += 1; } }
                tr.last_present = t;
            }
            if now - tr.t0 >= 1.0 {
                if tr.frames > 0 {
                    let n = tr.frames as f64;
                    let mut line = format!("{:.1}s: {} frames, cpu avg {:.2} ms (build+raster {:.2} / upload {:.2} [{} kpx] / compose+present {:.2}) max {:.2} ms, skipped vblanks {}, refresh {:.1} Hz, renderer {}\r\n", now, tr.frames, tr.cpu / n * 1000.0, tr.build / n * 1000.0, tr.upload / n * 1000.0, tr.upload_px / 1000, tr.present / n * 1000.0, tr.cpu_max * 1000.0, tr.late, if tr.period > 0.0 { 1.0 / tr.period } else { 0.0 }, if a.gpu.is_some() { "Direct2D" } else { "CPU/GDI" });
                    // 内存：PrivateUsage = 进程私有提交（任务管理器“提交大小”），WorkingSetSize = 工作集；界面缓冲 = 各层 CPU 位图
                    if let Some(f) = a.psapi.as_ref().and_then(|p| p.GetProcessMemoryInfo) {
                        let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
                        if unsafe { f(-1, &mut m, m.cb) } != 0 {
                            let st = a.root.mem_stats();
                            let mb = |b: usize| b as f64 / 1048576.0;
                            let parts: Vec<String> = st.iter().filter(|x| x.1 > 0).map(|(k, v)| format!("{k} {:.1}", mb(*v))).collect();
                            line.push_str(&format!("      memory: private {:.1} MB, working set {:.1} MB (peak {:.1}), UI buffers {:.1} MB [{}], scale {:.2}\r\n", mb(m.PrivateUsage), mb(m.WorkingSetSize), mb(m.PeakWorkingSetSize), mb(st.iter().map(|x| x.1).sum()), parts.join(", "), a.scale));
                        }
                    }
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("fluent_trace.txt")) { use std::io::Write; let _ = f.write_all(line.as_bytes()); }
                }
                *tr = Trace { t0: now, period: tr.period, ..Default::default() };
            }
        }
        // 主窗口这次构建后：应用要隐藏主窗口、子窗口开关 / 出帧
        let built = a.root.stats.builds != builds0;
        if !a.root.visible && a.shown {
            unsafe { showw(hwnd, 0); }
            if let Some(a) = w() { a.shown = false; }
        }
        if after_main(built, t) { animating = true; }
        // 4. 动画中：等这次合成完成（≈ 垂直同步），再出下一帧
        if animating {
            wait_frame(t, vb);
            if let Some(a) = w() { if a.shown && a.px.0 > 0 { a.dirty = true; } }
        }
    }
}
/// 主窗口出帧（或在后台构建）之后：子窗口与子窗口表对齐，跟随主窗口主题，需要的出帧。返回是否有子窗口在动画中
fn after_main(main_built: bool, t: f64) -> bool {
    sync_kids();
    let Some(a) = w() else { return false };
    let (mode, theme, palette) = (a.root.theme_mode, a.root.theme(), a.root.palette);
    let mut anim = false;
    for kw in kids().iter_mut() {
        if kw.dead { continue; }
        let _ = with_kid(kw, |kw| {
            kw.root.follow_theme(mode, theme, palette);
            if kw.px.0 == 0 || kw.px.1 == 0 { return; }
            let now = kw.now();
            let before = { let res = kw.ctx_parts(); let cx = Ctx { res: &res, fonts: &kw.fonts, scale: kw.scale, now, anim: true, blink_ms: kw.blink_ms }; kw.root.animating(&cx) };
            if !(kw.dirty || main_built || before) { return; }
            let t = t.max(kw.last_t);
            kw.last_t = t;
            kw.dirty = false;
            frame3(kw, t, false);
            let after = { let res = kw.ctx_parts(); let cx = Ctx { res: &res, fonts: &kw.fonts, scale: kw.scale, now: t, anim: true, blink_ms: kw.blink_ms }; kw.root.animating(&cx) };
            if after { kw.dirty = true; anim = true; }
        });
    }
    anim
}
/// 动画中：等这次合成完成（≈ 垂直同步），再出下一帧
fn wait_frame(t: f64, vb: Option<(f64, f64)>) {
    let Some(a) = w() else { return };
    let period = vb.map(|v| v.1).unwrap_or(1.0 / 60.0);
    let mut waited = false;
    if let Some(f) = a.dwm.as_ref().and_then(|d| d.DwmFlush).filter(|_| a.dwm_on) {
        let t0 = a.now();
        let ok = unsafe { f() } >= 0;
        // DwmFlush 偶尔会立刻返回（窗口被完全遮住、显示器关闭等）：那就按刷新周期自己等，避免空转占满 CPU
        waited = ok && a.now() - t0 > 0.0005;
    }
    if !waited {
        if !a.dwm_on && !a.hires { if let Some(f) = a.winmm.as_ref().and_then(|m| m.timeBeginPeriod) { unsafe { f(1); } a.hires = true; } }
        let next = (t + period).max(a.now() + 0.002);
        while a.now() < next - 0.0008 { unsafe { Sleep(1); } }
    }
}
