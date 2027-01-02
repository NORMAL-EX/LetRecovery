//! Win32 平台层：窗口、消息循环与帧节奏、DPI（PMv2 → PerMonitor → System）、DWM（Win11 圆角偏好 / 深色标题栏 / Mica，
//! 不可用即纯色）、GDI 呈现（32bpp DIB，CPU 光栅结果原样输出）、输入、IMM32 输入法、剪贴板。
//! 所有 user32/gdi32/dwmapi/shcore/imm32/ntdll 函数均经 sys.rs 运行期加载；缺失 → 降级，不崩溃。
#![allow(non_snake_case)]
use crate::canvas::Canvas;
use crate::geom::Rect;
use crate::res::*;
use crate::scene::{Action, Scene};
use crate::sys::*;
use crate::menu::Menu;
use crate::text::Fonts;
use crate::ui::*;
use std::ffi::c_void;

const WM_DESTROY: u32 = 0x0002;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_MOVE: u32 = 0x0003;
const WM_ACTIVATE: u32 = 0x0006;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_CONTEXTMENU: u32 = 0x007B;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_SIZE: u32 = 0x0005;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_IME_STARTCOMPOSITION: u32 = 0x010D;
const WM_IME_COMPOSITION: u32 = 0x010F;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DPICHANGED: u32 = 0x02E0;
const WM_DWMCOMPOSITIONCHANGED: u32 = 0x031E;
const WM_QUIT: u32 = 0x0012;
const GCS_RESULTSTR: u32 = 0x0800;
/// ImmNotifyIME(NI_COMPOSITIONSTR, CPS_COMPLETE)：让输入法把当前组字串上屏并关闭候选窗（系统 Edit / RichEdit 在单击与失焦时的做法）
const NI_COMPOSITIONSTR: u32 = 0x0015;
const CPS_COMPLETE: u32 = 0x0001;
const CPS_CANCEL: u32 = 0x0004;
/// 触屏手势（Win7+）：WM_GESTURE、GID_PAN、GF_BEGIN / GF_END
const WM_GESTURE: u32 = 0x0119;
const GID_PAN: u32 = 4;
const GF_BEGIN: u32 = 0x1;
const GF_INERTIA: u32 = 0x2;
const GF_END: u32 = 0x4;

struct App {
    u: User32, g: Gdi32, dwm: Option<Dwm>, imm: Option<Imm32>, adv: Option<Advapi32>, hwnd: HWND, scale: f32, dpi: u32, px: (u32, u32),
    fonts: Fonts, scene: Scene, bgra: Vec<u8>, qpf: f64, t0: i64, dwm_on: bool, force_no_dwm: bool, build: u32, ver: (u32, u32),
    frame: Option<Canvas>, dirty: bool,
    /// GPU 合成（Direct2D；None = CPU 合成 + GDI 呈现）与未启用的原因
    gpu: Option<crate::gpu::Gpu>, gpu_note: String,
    /// GPU 路径的底层 / 顶层草稿画布（整窗大小、原点为窗口原点）：每块“清块 → 画”后只上传这一块（与 CPU 整帧绘制同坐标 → 逐位一致）
    glay: Option<(Canvas, Canvas)>,
    backdrop: bool, tracking: bool, popup: Option<Popup>, popup_tracking: bool, inst: isize, hi: u16, blink_ms: u32, anim: bool, mouse: (f32, f32), dpi_mode: &'static str, missing: Vec<&'static str>,
    /// 输入法组字进行中（WM_IME_STARTCOMPOSITION … WM_IME_ENDCOMPOSITION）；
    /// 触屏手势的上一点（屏幕像素）与方式（Scene::touch_mode_at：0 平移页面、1 当作指针拖动交给控件、2 忽略）
    composing: bool, pan_last: Option<(i32, i32, u8)>,
}
static mut APP: Option<App> = None;
/// TextBox 右键菜单弹出窗口（WinUI 的 CommandBarFlyout 为窗口化 Popup + DesktopAcrylicBackdrop）。
/// Win11 22H2+ 且 DWM 开启：普通 WS_POPUP + DWMSBT_TRANSIENTWINDOW 系统亚克力 + DWM 圆角；否则：分层窗口（逐像素 Alpha）+ 回退纯色。
/// t0：打开时刻；closing：开始关闭（淡出）的时刻；fade：ControlFasterAnimationDuration
struct Popup { hwnd: HWND, menu: Menu, tb: usize, layered: bool, px: (u32, u32), buf: Vec<u8>, t0: f64, closing: Option<f64>, fade: f64, opaque: bool }
static mut DEFPROC: Option<WNDPROC> = None;
fn app() -> Option<&'static mut App> { unsafe { (*std::ptr::addr_of_mut!(APP)).as_mut() } }

impl App {
    fn now(&self) -> f64 { let mut c = 0i64; unsafe { QueryPerformanceCounter(&mut c); } (c - self.t0) as f64 / self.qpf }
    fn res(&self) -> Res { Res { theme: self.scene.theme, palette: self.scene.palette() } }
    fn renderer(&self) -> String {
        match &self.gpu {
            Some(g) => format!("tiny-skia raster + GPU composition (Direct2D, {})", g.name),
            None if self.gpu_note.is_empty() => "CPU (tiny-skia) + GDI present".to_string(),
            None => format!("CPU (tiny-skia) + GDI present [GPU off: {}]", self.gpu_note),
        }
    }
    fn info(&self) -> Vec<String> {
        vec![
            format!("Renderer: {} · DPI {} ({:.0}%, {}) · DWM {} · Backdrop {}", self.renderer(), self.dpi, self.scale * 100.0, self.dpi_mode,
                if self.dwm_on { "on" } else { "off (solid fallback)" }, if self.backdrop { "Mica (DWMSBT_MAINWINDOW)" } else { "solid ApplicationPageBackgroundThemeBrush" }),
            format!("Windows {}.{}.{} · {} · missing/degraded: {}", self.ver.0, self.ver.1, self.build, self.fonts.summary,
                if self.missing.is_empty() { "none".to_string() } else { self.missing.join(", ") }),
        ]
    }
}

const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const ACCENT_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent";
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
/// 系统深浅色：HKCU\...\Themes\Personalize\AppsUseLightTheme（0=深色）；不存在（Win7/8.1/PE）→ 浅色。只读、可缺失。
fn read_system_theme(adv: &Advapi32) -> Theme {
    match reg_dword(adv, "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "AppsUseLightTheme") { Some(0) => Theme::Dark, _ => Theme::Light }
}
/// 系统强调色调色板（AccentPalette，8×RGBA）。只有在"第 4 项 = AccentColorMenu 所示强调色"且 7 项亮度单调递减时才采用，
/// 按 Light3, Light2, Light1, Base, Dark1, Dark2, Dark3 解读；否则返回 None（回退默认调色板，不猜）。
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
fn refresh_system_colors(a: &mut App) {
    if let Some(adv) = &a.adv {
        let t = read_system_theme(adv);
        let pal = read_system_palette(adv);
        a.scene.system_theme_changed(t);
        if let Some(p) = pal { a.scene.replace_palette(p); }
    }
    apply_dwm(a);
    unsafe { (a.u.InvalidateRect)(a.hwnd, std::ptr::null(), 0); }
}
fn repaint_now(a: &mut App) { unsafe { let hdc = (a.u.GetDC)(a.hwnd); render_present(a, hdc); (a.u.ReleaseDC)(a.hwnd, hdc); } }
/// 切换 Mica：关闭时先用纯色背景呈现一帧再撤系统背景——否则切换瞬间上一帧的透明像素被当作不透明黑色显示（浅色下即"闪一下"）。
/// 深浅色切换：只设置 DWMWA_USE_IMMERSIVE_DARK_MODE（20，旧版 19），立即重绘；切换帧关闭动画（颜色直接到位）
fn apply_theme_fast(a: &mut App) {
    if a.dwm_on {
        if let Some(set) = a.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) {
            let dark: BOOL = (a.scene.theme == Theme::Dark) as BOOL;
            unsafe { if set(a.hwnd, 20, &dark as *const BOOL as *const c_void, 4) < 0 { set(a.hwnd, 19, &dark as *const BOOL as *const c_void, 4); } }
        }
    }
    let anim = a.anim;
    a.anim = false;
    repaint_now(a);
    a.anim = anim;
}
/// 切换 Mica：系统背景已由 apply_dwm 常驻，这里只切换绘制方式并立即重绘，不调用任何 DWM 接口。
fn set_backdrop(a: &mut App) {
    a.backdrop = a.dwm_on && a.build >= 22621 && a.scene.mica_on;
    repaint_now(a);
}

fn popup_render(a: &mut App) {
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let Some(p) = a.popup.as_mut() else { return };
    let mut cv = Canvas::new(p.px.0, p.px.1, a.scale);
    // 非分层（DWM 圆角）窗口：先铺满不透明回退色，圆角外的像素由 DWM 圆角裁掉，避免出现黑角
    if !p.layered { if let Some(R::Acrylic(ac)) = res.get("AcrylicBackgroundFillColorDefaultBrush") { cv.clear(res.color(ac.fallback)); } }
    p.menu.paint(&mut cv, &cx, false);
    let src = cv.pm.data();
    p.buf.resize(src.len(), 0);
    for (d, s) in p.buf.chunks_exact_mut(4).zip(src.chunks_exact(4)) { d[0] = s[2]; d[1] = s[1]; d[2] = s[0]; d[3] = s[3]; }
    if p.layered {
        let (Some(cdc), Some(dib), Some(sel), Some(del), Some(ddc), Some(ulw)) = (a.g.CreateCompatibleDC, a.g.CreateDIBSection, a.g.SelectObject, a.g.DeleteObject, a.g.DeleteDC, a.u.UpdateLayeredWindow) else { return };
        unsafe {
            let sdc = (a.u.GetDC)(0);
            let mdc = cdc(sdc);
            let bih = BITMAPINFOHEADER { biSize: 40, biWidth: p.px.0 as i32, biHeight: -(p.px.1 as i32), biPlanes: 1, biBitCount: 32, biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let hbm = dib(mdc, &bih, 0, &mut bits, 0, 0);
            if hbm != 0 && !bits.is_null() {
                std::ptr::copy_nonoverlapping(p.buf.as_ptr(), bits as *mut u8, p.buf.len());
                let old = sel(mdc, hbm);
                let size = SIZE { cx: p.px.0 as i32, cy: p.px.1 as i32 };
                let src_pt = POINT { x: 0, y: 0 };
                // 打开 / 关闭：OpeningOpacityStoryboard / ClosingOpacityStoryboard —— LayoutRoot.Opacity 0↔1，时长 ControlFasterAnimationDuration
                //（CommandBarFlyout_themeresources.xaml:656-663；CommandBarFlyoutCommandBar.cpp:208-224 选用 Opacity 动画）
                let op = if let Some(tc) = p.closing { 1.0 - ((cx.now - tc) / p.fade).clamp(0.0, 1.0) } else if cx.anim && p.fade > 0.0 { ((cx.now - p.t0) / p.fade).clamp(0.0, 1.0) } else { 1.0 };
                // 淡入画到完全不透明的那一帧才算结束（否则可能停在半透明，要等鼠标悬停才重画）
                p.opaque = p.closing.is_none() && op >= 1.0;
                let bf = BLENDFUNCTION { op: 0, flags: 0, alpha: (op * 255.0).round() as u8, format: 1 };
                ulw(p.hwnd, sdc, std::ptr::null(), &size, mdc, &src_pt, 0, &bf, 2);
                sel(mdc, old);
                del(hbm);
            }
            ddc(mdc);
            (a.u.ReleaseDC)(0, sdc);
        }
    } else {
        unsafe { (a.u.InvalidateRect)(p.hwnd, std::ptr::null(), 0); }
    }
}
/// 轻触消除 / 执行命令后的关闭：先淡出（ClosingOpacityStoryboard），结束后由主循环销毁窗口。
fn dismiss_menu(a: &mut App) {
    let fade = a.anim && a.popup.as_ref().map(|p| p.layered && p.fade > 0.0).unwrap_or(false);
    if !fade { close_menu(a); return; }
    let now = a.now();
    if let Some(p) = a.popup.as_mut() { if p.closing.is_none() { p.closing = Some(now); } }
}
/// 菜单是否还需要逐帧刷新（淡入、淡出、条目背景过渡）
fn popup_busy(a: &App, now: f64) -> bool {
    a.popup.as_ref().map(|p| p.closing.is_some() || (p.layered && !p.opaque) || (a.anim && now - p.t0 < p.fade) || p.menu.animating(now)).unwrap_or(false)
}
fn close_menu(a: &mut App) {
    if let Some(p) = a.popup.take() { unsafe { (a.u.DestroyWindow)(p.hwnd); } a.popup_tracking = false; }
}
/// 打开 TextBox 右键菜单。sx/sy：屏幕坐标（物理像素）；click_x：客户区 DIP 横坐标（键盘打开时为 None）。
fn open_menu(a: &mut App, tb: usize, sx: i32, sy: i32, click_x: Option<f32>) {
    close_menu(a);
    let can_paste = unsafe { (a.u.IsClipboardFormatAvailable)(13) } != 0;
    let zh = (unsafe { GetUserDefaultUILanguage() } & 0x3FF) == 0x04; // LANG_CHINESE → zh-CN 字符串
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let cmds = a.scene.open_context(tb, &cx, click_x, can_paste);
    if cmds.is_empty() { unsafe { (a.u.InvalidateRect)(a.hwnd, std::ptr::null(), 0); } return; }
    let mut menu = Menu::new(&cmds, zh);
    menu.layout(&cx);
    let (w, h) = ((menu.size.0 * a.scale).ceil() as i32, (menu.size.1 * a.scale).ceil() as i32);
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut x, mut y) = (sx, sy);
    unsafe {
        if (a.u.GetMonitorInfoW)((a.u.MonitorFromWindow)(a.hwnd, 2), &mut mi) != 0 {
            let r = mi.rcWork;
            if x + w > r.right { x = (sx - w).max(r.left); }
            if y + h > r.bottom { y = (sy - h).max(r.top); }
        }
    }
    // DesktopAcrylicBackdrop（AcrylicBrush_themeresources.xaml:54/106）的系统默认参数不在 muxc 源码中；按原版截图与
    // AcrylicBackgroundFillColorDefaultBrush 的 FallbackColor（:43/:95）绘制不透明背景。Win11 用 DWM 圆角（带系统阴影），否则分层窗口自绘圆角。
    // 一律用分层窗口（逐像素 Alpha）自绘圆角与边框，不用 DWM 圆角：DWM 圆角窗口带系统阴影，而 WinUI 的弹出菜单是独立窗口，
    // 模板里的 ThemeShadow（OuterOverflowContentRootShadow，CommandBarFlyout_themeresources.xaml:1006）落在窗口之外被裁掉，看不到阴影。
    let dwm_round = false;
    let layered = a.u.UpdateLayeredWindow.is_some() && a.g.CreateDIBSection.is_some();
    let ex = 0x0000_0080 | 0x0000_0008 | 0x0800_0000 | if layered { 0x0008_0000 } else { 0 };
    let cls = wide("FluentRSPopup");
    let hwnd = unsafe { (a.u.CreateWindowExW)(ex, cls.as_ptr(), std::ptr::null(), 0x8000_0000, x, y, w, h, a.hwnd, 0, a.inst, std::ptr::null_mut()) };
    if hwnd == 0 { return; }
    if a.dwm_on && a.build >= 22000 {
        if let Some(set) = a.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) { let c: u32 = 1; unsafe { set(hwnd, 33, &c as *const u32 as *const c_void, 4); } } // DWMWCP_DONOTROUND
    }
    if dwm_round {
        if let Some(set) = a.dwm.as_ref().and_then(|d| d.DwmSetWindowAttribute) {
            unsafe {
                let dark: BOOL = (a.scene.theme == Theme::Dark) as BOOL;
                set(hwnd, 20, &dark as *const BOOL as *const c_void, 4);
                let c: u32 = 2; set(hwnd, 33, &c as *const u32 as *const c_void, 4);         // DWMWCP_ROUND
                let none: u32 = 0xFFFF_FFFE; set(hwnd, 34, &none as *const u32 as *const c_void, 4); // DWMWA_BORDER_COLOR = NONE（边框由模板资源绘制）
            }
        }
    }
    let fade = match res.get("ControlFasterAnimationDuration") { Some(R::Str(v)) => crate::anim::parse_duration(v).unwrap_or(0.0), _ => 0.0 };
    a.popup = Some(Popup { hwnd, menu, tb, layered, px: (w as u32, h as u32), buf: Vec::new(), t0: a.now(), closing: None, fade, opaque: false });
    popup_render(a);
    unsafe { (a.u.ShowWindow)(hwnd, 4); (a.u.InvalidateRect)(a.hwnd, std::ptr::null(), 0); }
}
fn exec_menu(a: &mut App, i: usize) {
    let Some(p) = a.popup.as_ref() else { return };
    let (tb, cmd) = (p.tb, p.menu.items[i].cmd);
    dismiss_menu(a);
    a.scene.exec_cmd(tb, cmd);
    unsafe { (a.u.InvalidateRect)(a.hwnd, std::ptr::null(), 0); }
}
unsafe extern "system" fn popup_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let def = |h, m, w, l| match DEFPROC { Some(f) => f(h, m, w, l), None => 0 };
    match msg {
        WM_MOUSEACTIVATE => 3,
        WM_PAINT | WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
            let Some(a) = app() else { return def(hwnd, msg, wp, lp) };
            if msg != WM_PAINT && a.popup.as_ref().map(|p| p.closing.is_some()).unwrap_or(false) { return 0; } // 淡出中不再响应
            let s = a.scale;
            let (x, y) = (((lp & 0xFFFF) as u16 as i16) as f32 / s, (((lp >> 16) & 0xFFFF) as u16 as i16) as f32 / s);
            match msg {
                WM_PAINT => {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let hdc = (a.u.BeginPaint)(hwnd, &mut ps);
                    if let Some(p) = a.popup.as_ref() {
                        if !p.layered && !p.buf.is_empty() {
                            let bih = BITMAPINFOHEADER { biSize: 40, biWidth: p.px.0 as i32, biHeight: -(p.px.1 as i32), biPlanes: 1, biBitCount: 32, biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
                            (a.g.StretchDIBits)(hdc, 0, 0, p.px.0 as i32, p.px.1 as i32, 0, 0, p.px.0 as i32, p.px.1 as i32, p.buf.as_ptr() as *const c_void, &bih, 0, 0x00CC_0020);
                        }
                    }
                    (a.u.EndPaint)(hwnd, &ps);
                }
                WM_MOUSEMOVE => {
                    if !a.popup_tracking { let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: 2, hwndTrack: hwnd, dwHoverTime: 0 }; (a.u.TrackMouseEvent)(&mut t); a.popup_tracking = true; }
                    let changed = match a.popup.as_mut() { Some(p) => { let h = p.menu.hit(x, y); let c = h != p.menu.hover; p.menu.hover = h; c } None => false };
                    if changed { popup_render(a); }
                }
                WM_MOUSELEAVE => { a.popup_tracking = false; if let Some(p) = a.popup.as_mut() { p.menu.hover = None; p.menu.pressed = None; } popup_render(a); }
                WM_LBUTTONDOWN => { if let Some(p) = a.popup.as_mut() { p.menu.pressed = p.menu.hit(x, y); } popup_render(a); }
                _ => {
                    let hit = a.popup.as_ref().and_then(|p| { let h = p.menu.hit(x, y); if h.is_some() && h == p.menu.pressed { h } else { None } });
                    match hit { Some(i) => exec_menu(a, i), None => { if let Some(p) = a.popup.as_mut() { p.menu.pressed = None; } popup_render(a); } }
                }
            }
            0
        }
        _ => def(hwnd, msg, wp, lp),
    }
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

fn apply_dwm(a: &mut App) {
    a.dwm_on = false;
    a.backdrop = false;
    if a.force_no_dwm { return; }
    let Some(d) = &a.dwm else { return };
    let mut en: BOOL = 0;
    let enabled = match d.DwmIsCompositionEnabled { Some(f) => (unsafe { f(&mut en) }) >= 0 && en != 0, None => false };
    if !enabled { return; }
    a.dwm_on = true;
    let mut mica_ok = false;
    unsafe {
        if let Some(set) = d.DwmSetWindowAttribute {
            let dark: BOOL = (a.scene.theme == Theme::Dark) as BOOL;
            // DWMWA_USE_IMMERSIVE_DARK_MODE = 20（Win10 20H1+/Win11），19（Win10 1809–1909）
            if set(a.hwnd, 20, &dark as *const BOOL as *const c_void, 4) < 0 { set(a.hwnd, 19, &dark as *const BOOL as *const c_void, 4); }
            // DWMWA_WINDOW_CORNER_PREFERENCE = 33 → DWMWCP_ROUND = 2（Win11 22000+）
            if a.build >= 22000 { let pref: u32 = 2; set(a.hwnd, 33, &pref as *const u32 as *const c_void, 4); }
            // DWMWA_SYSTEMBACKDROP_TYPE = 38 → DWMSBT_MAINWINDOW(Mica) = 2 / DWMSBT_NONE = 1（Win11 22621+）
            // 系统背景（DWMSBT_MAINWINDOW）与扩展边框只设一次、不随 Mica 开关改变：开关时只切换绘制（透明 ↔ 不透明背景），
            // DWM 不必重建窗口合成方式，反复快速切换不再闪烁。
            if a.build >= 22621 {
                let t: u32 = 2;
                if set(a.hwnd, 38, &t as *const u32 as *const c_void, 4) >= 0 { mica_ok = true; a.backdrop = a.scene.mica_on; }
            }
        }
        if let Some(ext) = d.DwmExtendFrameIntoClientArea {
            let m = if mica_ok { MARGINS { l: -1, r: -1, t: -1, b: -1 } } else { MARGINS { l: 0, r: 0, t: 0, b: 0 } };
            ext(a.hwnd, &m);
        }
    }
}

/// 整帧绘制并呈现。帧缓冲（frame）与"不含加载圈的底图"（base）跨帧复用，避免每帧分配。
fn render_present(a: &mut App, hdc: HDC) { render_frame(a, hdc, false); }
/// partial=true：动画循环中、自上次整帧后没有任何输入/状态变化，且只有加载圈在动 → 只重绘加载圈所在的小块区域
///（底图拷回 + 画加载圈 + 只呈现这几块），每帧开销与窗口大小无关，低配机器也能稳定 60fps。
fn render_frame(a: &mut App, hdc: HDC, partial: bool) { update(a, hdc, !partial); }
/// 局部重绘：Scene::damage 给出变化区域，逐块绘制并呈现；没有变化时什么也不做（空闲零开销）。full=true 时整窗。
fn update(a: &mut App, hdc: HDC, full: bool) { update_ex(a, hdc, full, false) }
/// force：即使没有变化也呈现一次（GPU 路径响应 WM_PAINT）
fn update_ex(a: &mut App, hdc: HDC, full: bool, force: bool) {
    let (w, h) = a.px;
    if w == 0 || h == 0 { return; }
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let info = a.info();
    a.scene.set_info(&info);
    let s = a.scale;
    let win = (w as f32 / s, h as f32 / s);
    if full { a.scene.invalidate_all(); }
    let t_start = a.now();
    let mut d = a.scene.damage(&cx, win);
    // GPU 合成：只重画并上传底层 / 顶层变化的块，页面缓存按偏移合成；任何一步失败 → 退回 CPU（整窗重画）
    if let Some(g) = a.gpu.as_mut() {
        match gpu_frame(&mut a.scene, g, &mut a.glay, &cx, a.backdrop, win, (w, h), &d, force) {
            Ok(area) => {
                if g.need_full { a.dirty = true; }
                if let Some(area) = area { trace(t_start, a.now(), area as f64 / (w as f64 * h as f64), w, h, a.scale); }
                return;
            }
            Err(e) => {
                a.gpu = None;
                a.gpu_note = e;
                a.scene.set_cache_tracking(false);
                d = crate::scene::Damage { full: true, rects: Vec::new(), layer: Vec::new(), moved: true };
            }
        }
    }
    let rects: Vec<(u32, u32, u32, u32)> = if d.full { vec![(0, 0, w, h)] } else { d.rects.iter().filter_map(|r| px_rect(r, s, w, h)).collect() };
    let area: u64 = rects.iter().map(|r| ((r.2 - r.0) as u64) * ((r.3 - r.1) as u64)).sum();
    let painted = !rects.is_empty();
    for (x0, y0, x1, y1) in rects { paint_rect(&mut a.scene, &mut a.frame, &mut a.bgra, &a.g, a.px, a.scale, a.backdrop, hdc, &cx, win, x0, y0, x1, y1); }
    if painted { trace(t_start, a.now(), area as f64 / (w as f64 * h as f64), w, h, a.scale); }
}
/// DIP 矩形 → 物理像素 (x0, y0, x1, y1)（外扩取整、裁到窗口内）
fn px_rect(r: &Rect, s: f32, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let x0 = ((r.x * s).floor().max(0.0) as u32).min(w); let y0 = ((r.y * s).floor().max(0.0) as u32).min(h);
    let x1 = ((r.right() * s).ceil().max(0.0) as u32).min(w); let y1 = ((r.bottom() * s).ceil().max(0.0) as u32).min(h);
    if x1 > x0 && y1 > y0 { Some((x0, y0, x1, y1)) } else { None }
}
/// GPU 合成的一帧：底层 / 顶层变化的块画进区域大小的离屏画布（画布边界即裁剪）并上传；补画页面缓存的可见部分并上传；整窗合成呈现。
/// Ok(Some(上传面积)) = 已呈现；Ok(None) = 没有变化，未呈现。
#[allow(clippy::too_many_arguments)]
fn gpu_frame(scene: &mut Scene, g: &mut crate::gpu::Gpu, glay: &mut Option<(Canvas, Canvas)>, cx: &Ctx, backdrop: bool, win: (f32, f32), px: (u32, u32), d: &crate::scene::Damage, force: bool) -> Result<Option<u64>, String> {
    use crate::gpu::{OVER, PAGE, UNDER};
    let (w, h) = px;
    let s = cx.scale;
    // 旧框架演示：改尺寸后整窗重画并上传（gpu.resize 不再自动要求整层重传）
    if g.size() != px { if !g.resize(w, h) { return Err("ID2D1HwndRenderTarget::Resize failed".into()); } g.need_full = true; }
    let full = d.full || g.need_full;
    if g.need_full { scene.mark_page_dirty_all(); }
    let rects: Vec<(u32, u32, u32, u32)> = if full { vec![(0, 0, w, h)] } else { d.layer.iter().filter_map(|r| px_rect(r, s, w, h)).collect() };
    let mut area = 0u64;
    if !glay.as_ref().map(|(u, _)| u.pm.width() == w && u.pm.height() == h && u.scale == s).unwrap_or(false) { *glay = Some((Canvas::new(w, h, s), Canvas::new(w, h, s))); }
    let Some((u, o)) = glay.as_mut() else { return Err("layer canvas".into()) };
    for &(x0, y0, x1, y1) in &rects {
        let (rw, rh) = (x1 - x0, y1 - y0);
        let reg = Rect::new(x0 as f32 / s, y0 as f32 / s, rw as f32 / s, rh as f32 / s);
        u.off = (0.0, 0.0); o.off = (0.0, 0.0);
        u.region = Some(reg); o.region = Some(reg);
        scene.paint_split(u, Some(&mut *o), cx, backdrop, win);
        u.region = None; o.region = None;
        let r = [x0 as i32, y0 as i32, x1 as i32, y1 as i32];
        if !g.upload(UNDER, w, h, u, 0, 0, r) || !g.upload(OVER, w, h, o, 0, 0, r) { return Err("ID2D1Bitmap upload failed".into()); }
        area += rw as u64 * rh as u64;
    }
    let pv = scene.page_view(cx);
    let dirty = scene.take_page_dirty();
    if let Some(c) = scene.page_cache() {
        let (cw, ch) = (c.pm.width(), c.pm.height());
        for r in &dirty {
            if !g.upload(PAGE, cw, ch, c, 0, 0, *r) { return Err("ID2D1Bitmap upload failed".into()); }
            area += ((r[2] - r[0]).max(0) * (r[3] - r[1]).max(0)) as u64;
        }
    }
    if rects.is_empty() && dirty.is_empty() && !d.moved && !force { return Ok(None); }
    match g.present(pv) {
        Ok(()) => { g.need_full = false; Ok(Some(area)) }
        // 设备丢失、已重建：need_full 已置位，下一帧整窗重传
        Err(true) => Ok(Some(area)),
        Err(false) => Err("ID2D1RenderTarget::EndDraw failed".into()),
    }
}
/// 帧耗时记录：设置环境变量 FLUENT_TRACE=1 后，每段连续绘制（间隔 < 0.25 s）结束时向 %TEMP%\fluent_trace.txt 追加一行统计。
fn trace(t0: f64, t1: f64, area: f64, w: u32, h: u32, scale: f32) {
    static mut ON: Option<bool> = None;
    static mut ACC: (f64, f64, u32, f64, f64, f64) = (0.0, 0.0, 0, 0.0, 0.0, 0.0); // (段开始, 上次结束, 帧数, 总耗时, 最大耗时, 总面积)
    unsafe {
        let on = *(*std::ptr::addr_of_mut!(ON)).get_or_insert_with(|| std::env::var_os("FLUENT_TRACE").is_some());
        if !on { return; }
        let acc = &mut *std::ptr::addr_of_mut!(ACC);
        if acc.2 > 0 && t0 - acc.1 > 0.25 {
            let line = format!("{} frames in {:.3} s · paint+present avg {:.2} ms, max {:.2} ms · avg area {:.1}% · window {}x{} px @{:.0}%\r\n",
                acc.2, acc.1 - acc.0, acc.3 / acc.2 as f64 * 1000.0, acc.4 * 1000.0, acc.5 / acc.2 as f64 * 100.0, w, h, scale * 100.0);
            let path = std::env::temp_dir().join("fluent_trace.txt");
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { use std::io::Write; let _ = f.write_all(line.as_bytes()); }
            *acc = (0.0, 0.0, 0, 0.0, 0.0, 0.0);
        }
        if acc.2 == 0 { acc.0 = t0; }
        acc.1 = t1; acc.2 += 1; acc.3 += t1 - t0; acc.4 = acc.4.max(t1 - t0); acc.5 += area;
    }
}
/// 系统要求重画的区域（初次显示、尺寸变化、被遮挡后恢复）：整窗时同时刷新指纹，否则按当前状态画这一块。
fn update_rect(a: &mut App, hdc: HDC, r: RECT) {
    let (w, h) = a.px;
    if w == 0 || h == 0 { return; }
    // GPU：各层像素都在显存里，系统要求重画时重新合成呈现一次即可
    if a.gpu.is_some() { update_ex(a, hdc, false, true); if a.gpu.is_some() { return; } }
    let (x0, y0) = ((r.left.max(0) as u32).min(w), (r.top.max(0) as u32).min(h));
    let (x1, y1) = ((r.right.max(0) as u32).min(w), (r.bottom.max(0) as u32).min(h));
    if x1 <= x0 || y1 <= y0 { return; }
    if x0 == 0 && y0 == 0 && x1 == w && y1 == h { update(a, hdc, true); return; }
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let win = (w as f32 / a.scale, h as f32 / a.scale);
    a.scene.arrange(&cx, win);
    paint_rect(&mut a.scene, &mut a.frame, &mut a.bgra, &a.g, a.px, a.scale, a.backdrop, hdc, &cx, win, x0, y0, x1, y1);
}
/// 画一块（物理像素区域）并呈现：整窗复用帧缓冲，局部区域用同样大小的小画布（cv.off = 左上角）。
#[allow(clippy::too_many_arguments)]
fn paint_rect(scene: &mut Scene, frame: &mut Option<Canvas>, bgra: &mut Vec<u8>, g: &Gdi32, px: (u32, u32), scale: f32, backdrop: bool, hdc: HDC, cx: &Ctx, win: (f32, f32), x0: u32, y0: u32, x1: u32, y1: u32) {
    let (w, h) = px;
    let s = scale;
    let (rw, rh) = (x1 - x0, y1 - y0);
    // 整窗大小的帧缓冲跨帧复用；局部更新只清除并重画区域（路径坐标与整帧绘制完全相同 → 逐位一致）
    if !frame.as_ref().map(|c| c.pm.width() == w && c.pm.height() == h && c.scale == s).unwrap_or(false) { *frame = Some(Canvas::new(w, h, s)); }
    let Some(cv) = frame.as_mut() else { return };
    cv.off = (0.0, 0.0);
    cv.region = if rw == w && rh == h { None } else { Some(Rect::new(x0 as f32 / s, y0 as f32 / s, rw as f32 / s, rh as f32 / s)) };
    scene.paint_region(cv, cx, backdrop, win);
    cv.region = None;
    let src = cv.pm.data();
    bgra.resize((rw * rh * 4) as usize, 0);
    for y in 0..rh {
        let so = (((y0 + y) * w + x0) * 4) as usize;
        let row = &src[so..so + (rw * 4) as usize];
        crate::canvas::rgba_to_bgra(row, &mut bgra[(y * rw * 4) as usize..((y + 1) * rw * 4) as usize]);
    }
    let bih = BITMAPINFOHEADER { biSize: 40, biWidth: rw as i32, biHeight: -(rh as i32), biPlanes: 1, biBitCount: 32, biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 };
    unsafe { (g.StretchDIBits)(hdc, x0 as i32, y0 as i32, rw as i32, rh as i32, 0, 0, rw as i32, rh as i32, bgra.as_ptr() as *const c_void, &bih, 0, 0x00CC_0020); }
}

fn dispatch(a: &mut App, ev: Input) {
    if let Input::Move(x, y) = ev { a.mouse = (x, y); }
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let focus0 = a.scene.focus;
    let act = a.scene.input(ev, &cx);
    match act { Action::ToggleTheme => apply_theme_fast(a), Action::ToggleMica => set_backdrop(a), Action::None => {} }
    a.dirty = true; // 主循环按变化区域更新：外观没变（如鼠标在空白处移动）就不画
    // 焦点换了控件（Tab、切页、打开对话框等）：结束进行中的组字
    if a.scene.focus != focus0 { finish_ime(a); }
}

fn position_ime(a: &mut App) {
    let res = a.res();
    let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
    let (Some(imm), Some(r)) = (&a.imm, a.scene.caret_rect(&cx)) else { return };
    unsafe {
        let himc = (imm.ImmGetContext)(a.hwnd);
        if himc == 0 { return; }
        // 与 app/win.rs position_ime 相同（Chromium MoveImeWindow 的做法）：中文输入法 CFS_CANDIDATEPOS 给插入符左上角，
        // 再对所有输入法设 CFS_EXCLUDE = 插入符矩形。原来给插入符底边，中文输入法又往下让一行，候选窗离输入框隔了一行
        let (x, y) = ((r.x * a.scale).round() as i32, (r.y * a.scale).round() as i32);
        let (w, h) = (((r.w * a.scale).round() as i32).max(1), ((r.h * a.scale).round() as i32).max(1));
        let lang = a.u.GetKeyboardLayout.map(|f| f(0) as u32 & 0x3FF).unwrap_or(0);
        if lang == 0x04 { let cand = CANDIDATEFORM { dwIndex: 0, dwStyle: 0x0040, ptCurrentPos: POINT { x, y }, rcArea: RECT::default() }; (imm.ImmSetCandidateWindow)(himc, &cand); }
        let ky = if lang == 0x12 { y + 1 } else { y };
        let ex = CANDIDATEFORM { dwIndex: 0, dwStyle: 0x0080, ptCurrentPos: POINT { x, y: ky }, rcArea: RECT { left: x, top: ky, right: x + w, bottom: ky + h } };
        (imm.ImmSetCandidateWindow)(himc, &ex);
        (imm.ImmReleaseContext)(a.hwnd, himc);
    }
}
/// 结束进行中的组字：单击、焦点换控件、窗口失焦时让输入法上屏（CPS_COMPLETE）并关闭候选窗。
/// 多数输入法在 ImmNotifyIME 里同步发出 WM_IME_COMPOSITION（GCS_RESULTSTR）与 WM_IME_ENDCOMPOSITION，上屏文字因此先于这次点击交给原焦点控件。
fn finish_ime(a: &mut App) {
    if !std::mem::take(&mut a.composing) { return; }
    let Some((get, release, notify, gcs)) = a.imm.as_ref().and_then(|m| m.ImmNotifyIME.map(|n| (m.ImmGetContext, m.ImmReleaseContext, n, m.ImmGetCompositionStringW))) else { return };
    let hwnd = a.hwnd;
    unsafe {
        let himc = get(hwnd);
        if himc == 0 { return; }
        notify(himc, NI_COMPOSITIONSTR, CPS_COMPLETE, 0);
        // 不响应 CPS_COMPLETE 的输入法（调用后组字串 GCS_COMPSTR 仍在）：改为取消组字，保证候选窗关闭（未上屏的字母丢弃）
        if gcs(himc, 0x0008, std::ptr::null_mut(), 0) > 0 { notify(himc, NI_COMPOSITIONSTR, CPS_CANCEL, 0); }
        release(hwnd, himc);
    }
}
/// 屏幕像素 → 客户区 DIP（手势坐标是屏幕坐标）
fn screen_to_client(a: &App, x: i32, y: i32) -> (f32, f32) {
    let mut pt = POINT { x, y };
    if let Some(f) = a.u.ScreenToClient { unsafe { f(a.hwnd, &mut pt); } }
    (pt.x as f32 / a.scale, pt.y as f32 / a.scale)
}
/// 当前组字串（GCS_COMPSTR）、每个字符的组字属性（GCS_COMPATTR，按 UTF-16 单元给出）、组字内光标（GCS_CURSORPOS，UTF-16 单元）
fn ime_comp(a: &App) -> (String, Vec<u8>, usize) {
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
        // UTF-16 单元 → 字符：属性取字符首单元的属性；光标换算成字符序号
        let s = String::from_utf16_lossy(&u);
        let (mut attrs, mut cur, mut i16) = (Vec::new(), s.chars().count(), 0usize);
        for (k, ch) in s.chars().enumerate() {
            if i16 == cur16 { cur = k; }
            attrs.push(at.get(i16).copied().unwrap_or(0));
            i16 += ch.len_utf16();
        }
        (s, attrs, cur)
    }
}
fn ime_result(a: &App) -> Option<String> {
    let imm = a.imm.as_ref()?;
    unsafe {
        let himc = (imm.ImmGetContext)(a.hwnd);
        if himc == 0 { return None; }
        let n = (imm.ImmGetCompositionStringW)(himc, GCS_RESULTSTR, std::ptr::null_mut(), 0);
        let mut out = None;
        if n > 0 {
            let mut buf = vec![0u16; n as usize / 2];
            (imm.ImmGetCompositionStringW)(himc, GCS_RESULTSTR, buf.as_mut_ptr() as *mut c_void, n as u32);
            out = Some(String::from_utf16_lossy(&buf));
        }
        (imm.ImmReleaseContext)(a.hwnd, himc);
        out
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return match DEFPROC { Some(f) => f(hwnd, msg, wp, lp), None => 0 } };
    let xy = |a: &App| (((lp & 0xFFFF) as u16 as i16) as f32 / a.scale, (((lp >> 16) & 0xFFFF) as u16 as i16) as f32 / a.scale);
    if msg != WM_PAINT { a.dirty = true; }
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = (a.u.BeginPaint)(hwnd, &mut ps);
            update_rect(a, hdc, ps.rcPaint);
            (a.u.EndPaint)(hwnd, &ps);
            0
        }
        WM_ERASEBKGND => 1,
        // 尺寸变化：不再整窗失效——系统只让新露出的区域失效（窗口类无 CS_HREDRAW/CS_VREDRAW），其余按变化区域当场重画（拖动改大小时处于系统的模态循环，不能等主循环）
        WM_SIZE => { close_menu(a); a.px = ((lp & 0xFFFF) as u32, ((lp >> 16) & 0xFFFF) as u32); let hdc = (a.u.GetDC)(hwnd); update(a, hdc, false); (a.u.ReleaseDC)(hwnd, hdc); 0 }
        WM_DPICHANGED => {
            a.dpi = (wp & 0xFFFF) as u32;
            a.scale = a.dpi as f32 / 96.0;
            let r = &*(lp as *const RECT);
            (a.u.SetWindowPos)(hwnd, 0, r.left, r.top, r.right - r.left, r.bottom - r.top, 0x0004 | 0x0010);
            (a.u.InvalidateRect)(hwnd, std::ptr::null(), 0);
            0
        }
        WM_MOUSEMOVE => {
            if !a.tracking {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: 2, hwndTrack: hwnd, dwHoverTime: 0 };
                (a.u.TrackMouseEvent)(&mut t);
                a.tracking = true;
            }
            let (x, y) = xy(a);
            dispatch(a, Input::Move(x, y));
            0
        }
        WM_MOUSELEAVE => { a.tracking = false; dispatch(a, Input::Leave); 0 }
        // 滚轮：wParam 高字为增量（120 = 一格），低字含 MK_SHIFT（0x0004）；坐标用最近一次的客户区指针位置
        0x020A | 0x020E => { let d = ((wp >> 16) & 0xFFFF) as u16 as i16 as f32 / 120.0; let horiz = msg == 0x020E || (wp & 0x0004) != 0; let d = if msg == 0x020E { -d } else { d }; let (mx, my) = a.mouse; dispatch(a, Input::Wheel(mx, my, d, horiz)); 0 }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => { dismiss_menu(a); finish_ime(a); (a.u.SetCapture)(hwnd); let (x, y) = xy(a); dispatch(a, Input::Down(x, y, if msg == WM_LBUTTONDBLCLK { 2 } else { 1 })); 0 }
        WM_LBUTTONUP => { (a.u.ReleaseCapture)(); let (x, y) = xy(a); dispatch(a, Input::Up(x, y)); 0 }
        WM_RBUTTONDOWN => { dismiss_menu(a); finish_ime(a); 0 }
        WM_RBUTTONUP => {
            let (x, y) = xy(a);
            if let Some(tb) = a.scene.textbox_at(x, y) {
                let mut pt = POINT { x: (lp & 0xFFFF) as u16 as i16 as i32, y: ((lp >> 16) & 0xFFFF) as u16 as i16 as i32 };
                (a.u.ClientToScreen)(hwnd, &mut pt);
                open_menu(a, tb, pt.x, pt.y, Some(x));
            }
            0
        }
        WM_CONTEXTMENU => {
            // Shift+F10 / 菜单键：在插入点处打开
            if (lp as u32) == 0xFFFF_FFFF {
                let res = a.res();
                let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
                let tb = a.scene.focus.filter(|_| a.scene.focused_text().is_some());
                if let (Some(tb), Some(r)) = (tb, a.scene.caret_rect(&cx)) {
                    let mut pt = POINT { x: (r.x * a.scale) as i32, y: ((r.y + r.h) * a.scale) as i32 };
                    (a.u.ClientToScreen)(hwnd, &mut pt);
                    open_menu(a, tb, pt.x, pt.y, None);
                }
                return 0;
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_ACTIVATE => { if wp & 0xFFFF == 0 { dismiss_menu(a); } (a.u.DefWindowProcW)(hwnd, msg, wp, lp) }
        WM_MOVE => { close_menu(a); 0 }
        WM_KEYDOWN | WM_KEYUP if a.popup.is_some() => {
            if msg == WM_KEYDOWN {
                let n = a.popup.as_ref().map(|p| p.menu.items.len()).unwrap_or(0);
                match wp as u32 {
                    0x1B => dismiss_menu(a),
                    0x26 | 0x28 if n > 0 => {
                        if let Some(p) = a.popup.as_mut() { let cur = p.menu.hover; p.menu.hover = Some(match (cur, wp as u32) { (None, 0x28) => 0, (None, _) => n - 1, (Some(i), 0x28) => (i + 1) % n, (Some(i), _) => (i + n - 1) % n }); }
                        popup_render(a);
                    }
                    0x0D | 0x20 => { if let Some(i) = a.popup.as_ref().and_then(|p| p.menu.hover) { exec_menu(a, i); } }
                    _ => {}
                }
            }
            0
        }
        WM_CHAR if a.popup.is_some() => 0,
        WM_KEYDOWN | WM_KEYUP => {
            let shift = ((a.u.GetKeyState)(0x10) as u16 & 0x8000) != 0;
            let ctrl = ((a.u.GetKeyState)(0x11) as u16 & 0x8000) != 0;
            dispatch(a, Input::Key { vk: wp as u32, down: msg == WM_KEYDOWN, shift, ctrl });
            0
        }
        WM_CHAR => {
            let u = wp as u32 as u16;
            if (0xD800..0xDC00).contains(&u) { a.hi = u; return 0; }
            let c = if (0xDC00..0xE000).contains(&u) && a.hi != 0 { let v = 0x10000 + (((a.hi as u32) - 0xD800) << 10) + (u as u32 - 0xDC00); a.hi = 0; char::from_u32(v) } else { char::from_u32(u as u32) };
            if let Some(c) = c { if !c.is_control() { dispatch(a, Input::Char(c)); } }
            0
        }
        WM_KILLFOCUS => { dismiss_menu(a); finish_ime(a); dispatch(a, Input::Blur); 0 }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u16 == 1 {
                let res = a.res();
                let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: a.now(), anim: a.anim, blink_ms: a.blink_ms };
                let ib = a.scene.ibeam_at(&cx, a.mouse.0, a.mouse.1);
                let c = (a.u.LoadCursorW)(0, (if ib { 32513usize } else { 32512usize }) as *const u16);
                (a.u.SetCursor)(c);
                return 1;
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        // 触屏平移（GID_PAN）：页面随手指移动；松手后的惯性由系统按 GC_PAN_WITH_INERTIA 继续发送（GF_INERTIA），同样走这里。
        // 其它手势（GID_BEGIN / GID_END / 缩放 / 旋转 / 双指轻触 / 按住）交给 DefWindowProc（它负责关闭句柄）。
        WM_GESTURE => {
            let (Some(get), close) = (a.u.GetGestureInfo, a.u.CloseGestureInfoHandle) else { return (a.u.DefWindowProcW)(hwnd, msg, wp, lp) };
            let mut gi = GESTUREINFO { cbSize: std::mem::size_of::<GESTUREINFO>() as u32, ..Default::default() };
            if get(lp as HANDLE, &mut gi) == 0 || gi.dwID != GID_PAN { return (a.u.DefWindowProcW)(hwnd, msg, wp, lp); }
            let (x, y) = (gi.ptsLocation.x as i32, gi.ptsLocation.y as i32);
            if gi.dwFlags & GF_BEGIN != 0 {
                // 起点决定方式：按在自行处理拖动的通用控件（Slider / ToggleSwitch / RatingControl / NumberBox 等）或打开的浮层上 → 当作指针拖动；
                // 页面视口里的其它地方 → 平移页面；导航窗格 / 对话框 → 忽略
                let (cx_, cy_) = screen_to_client(a, x, y);
                let mode = a.scene.touch_mode_at(cx_, cy_);
                if mode == 1 { a.mouse = (cx_, cy_); dispatch(a, Input::Down(cx_, cy_, 1)); }
                a.pan_last = Some((x, y, mode));
            } else if let Some((lx, ly, mode)) = a.pan_last {
                if mode == 1 {
                    let (cx_, cy_) = screen_to_client(a, x, y);
                    if gi.dwFlags & GF_INERTIA != 0 {
                        // 手指已抬起（之后是系统生成的惯性）：拖动到此结束
                        dispatch(a, Input::Up(cx_, cy_));
                        a.pan_last = Some((x, y, 2));
                    } else {
                        a.mouse = (cx_, cy_);
                        dispatch(a, Input::Move(cx_, cy_));
                        a.pan_last = Some((x, y, 1));
                    }
                } else if mode == 0 {
                    let (s, now) = (a.scale, a.now());
                    a.scene.pan((x - lx) as f32 / s, (y - ly) as f32 / s, now);
                    a.pan_last = Some((x, y, 0));
                }
            }
            if gi.dwFlags & GF_END != 0 {
                if let Some((_, _, 1)) = a.pan_last { let (cx_, cy_) = screen_to_client(a, x, y); dispatch(a, Input::Up(cx_, cy_)); }
                a.pan_last = None;
            }
            if let Some(c) = close { c(lp as HANDLE); }
            0
        }
        WM_TIMER => 0, // dirty 已置位：主循环只重绘光标所在的文本框
        // 组字：不交给 DefWindowProc（否则输入法弹出自带的组字窗）；组字串画在文本框里（内联组字），候选窗跟随组字光标
        WM_IME_STARTCOMPOSITION => { a.composing = true; position_ime(a); 0 }
        WM_IME_COMPOSITION => {
            let f = lp as u32;
            if f & GCS_RESULTSTR != 0 { if let Some(s) = ime_result(a) { dispatch(a, Input::Ime(s)); } }
            if f & 0x0008 != 0 { let (s, at, cur) = ime_comp(a); dispatch(a, Input::ImeComp(s, at, cur)); } // GCS_COMPSTR
            position_ime(a);
            0
        }
        0x010E => { a.composing = false; dispatch(a, Input::ImeComp(String::new(), Vec::new(), 0)); 0 } // WM_IME_ENDCOMPOSITION
        WM_SETTINGCHANGE => {
            if lp != 0 {
                let p = lp as *const u16;
                let mut n = 0usize;
                while n < 64 && *p.add(n) != 0 { n += 1; }
                if String::from_utf16_lossy(std::slice::from_raw_parts(p, n)) == "ImmersiveColorSet" { refresh_system_colors(a); }
            }
            (a.u.DefWindowProcW)(hwnd, msg, wp, lp)
        }
        WM_DWMCOMPOSITIONCHANGED => { apply_dwm(a); (a.u.InvalidateRect)(hwnd, std::ptr::null(), 0); 0 }
        WM_DESTROY => { (a.u.PostQuitMessage)(0); 0 }
        _ => (a.u.DefWindowProcW)(hwnd, msg, wp, lp),
    }
}

/// 返回进程退出码。10/11：user32/gdi32 缺失（无法建窗，直接退出而非崩溃）。
pub fn run_demo() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)).map(|s| s.to_string());
    if let Some(m) = get("--simulate-missing=") { set_simulate_missing(m.split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect()); }
    let force_no_dwm = args.iter().any(|a| a == "--force-no-dwm");
    let Some(u) = User32::load() else { return 10 };
    let Some(g) = Gdi32::load() else { return 11 };
    let dwm = Dwm::load();
    let shcore = Shcore::load();
    let imm = Imm32::load();
    let nt = Ntdll::load();
    let adv = Advapi32::load();
    let mut missing = Vec::new();
    if dwm.is_none() { missing.push("dwmapi"); }
    if shcore.is_none() { missing.push("shcore"); }
    if imm.is_none() { missing.push("imm32"); }
    if nt.is_none() { missing.push("ntdll!RtlGetVersion"); }
    unsafe { *std::ptr::addr_of_mut!(DEFPROC) = Some(u.DefWindowProcW); }
    // DPI 感知：清单已声明 PMv2/PM/System；API 仅作兜底（清单生效时调用返回失败属正常）。
    let mut dpi_mode = "manifest";
    unsafe {
        if let Some(f) = u.SetProcessDpiAwarenessContext { if f(-4) != 0 { dpi_mode = "PerMonitorV2(API)"; } }
        if dpi_mode == "manifest" { if let Some(f) = shcore.as_ref().and_then(|s| s.SetProcessDpiAwareness) { if f(2) >= 0 { dpi_mode = "PerMonitor(API)"; } } }
        if dpi_mode == "manifest" && u.GetDpiForWindow.is_none() && shcore.is_none() { if let Some(f) = u.SetProcessDPIAware { if f() != 0 { dpi_mode = "System(API)"; } } }
    }
    let (mut ver, mut build) = ((0u32, 0u32), 0u32);
    if let Some(n) = &nt {
        let mut vi: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
        vi.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        if unsafe { (n.RtlGetVersion)(&mut vi) } == 0 { ver = (vi.dwMajorVersion, vi.dwMinorVersion); build = vi.dwBuildNumber; }
    }
    let font_dir = windows_dir().map(|w| std::path::PathBuf::from(w).join("Fonts"));
    let fonts = Fonts::load(font_dir.as_deref());
    // 深浅色：默认跟随系统（可在程序内切换为固定浅色/深色）；--theme=light|dark 固定。
    let sys_theme = adv.as_ref().map(read_system_theme).unwrap_or(Theme::Light);
    let explicit = args.iter().find_map(|a| a.strip_prefix("--theme=")).map(|t| if t == "dark" { Theme::Dark } else { Theme::Light });
    let theme = explicit.unwrap_or(sys_theme);
    // 强调色：--accent= 自定义 > 系统调色板（可读且校验通过时）> Windows 11 25H2 默认蓝 > 上游测试调色板
    let mut palettes = vec![PALETTE_WIN11_DEFAULT, PALETTE_UPSTREAM_TEST];
    if let Some(p) = adv.as_ref().and_then(read_system_palette) { palettes.insert(0, p); }
    if let Some(p) = get("--accent=").and_then(|s| Palette::parse(&s)) { palettes.insert(0, p); }
    let mica_available = build >= 22621 && dwm.is_some() && !force_no_dwm;
    let mica_on = mica_available && !args.iter().any(|a| a == "--no-mica");
    let mut scene = Scene::new(&["".to_string(), "".to_string()], mica_available, mica_on, palettes, theme);
    if explicit.is_none() { scene.set_follow_system(true, sys_theme); }
    let inst = unsafe { GetModuleHandleW(std::ptr::null()) };
    let cls = wide("FluentRSDemo");
    let cursor = unsafe { (u.LoadCursorW)(0, 32512usize as *const u16) };
    let wc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style: 0x0008, lpfnWndProc: wndproc, cbClsExtra: 0, cbWndExtra: 0, hInstance: inst, hIcon: 0, hCursor: cursor, hbrBackground: 0, lpszMenuName: std::ptr::null(), lpszClassName: cls.as_ptr(), hIconSm: 0 };
    if unsafe { (u.RegisterClassExW)(&wc) } == 0 { return 12; }
    let pcls = wide("FluentRSPopup");
    let pwc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style: 0, lpfnWndProc: popup_proc, cbClsExtra: 0, cbWndExtra: 0, hInstance: inst, hIcon: 0, hCursor: cursor, hbrBackground: 0, lpszMenuName: std::ptr::null(), lpszClassName: pcls.as_ptr(), hIconSm: 0 };
    unsafe { (u.RegisterClassExW)(&pwc); }
    let title = wide("Fluent RS — Button · CheckBox · TextBox (vertical slice)");
    let style = 0x00CF_0000u32;
    let cw = 0x8000_0000u32 as i32;
    let hwnd = unsafe { (u.CreateWindowExW)(0, cls.as_ptr(), title.as_ptr(), style, cw, cw, 960, 720, 0, 0, inst, std::ptr::null_mut()) };
    if hwnd == 0 { return 13; }
    // 触屏：单指横向、竖向平移都识别为 GID_PAN（默认只有竖向），带惯性、不锁定方向
    //（GC_PAN_WITH_SINGLE_FINGER_VERTICALLY 0x2 | HORIZONTALLY 0x4 | GC_PAN_WITH_INERTIA 0x10，屏蔽 GC_PAN_WITH_GUTTER 0x8）
    if let Some(f) = u.SetGestureConfig {
        let gc = GESTURECONFIG { dwID: GID_PAN, dwWant: 0x02 | 0x04 | 0x10, dwBlock: 0x08 };
        unsafe { f(hwnd, 0, 1, &gc, std::mem::size_of::<GESTURECONFIG>() as u32); }
    }
    let dpi = query_dpi(&u, &g, shcore.as_ref(), hwnd);
    let blink = unsafe { (u.GetCaretBlinkTime)() };
    let (getm, peek, trans, disp, getdc, reldc, showw) = (u.GetMessageW, u.PeekMessageW, u.TranslateMessage, u.DispatchMessageW, u.GetDC, u.ReleaseDC, u.ShowWindow);
    let (open, close, empty, getd, setd) = (u.OpenClipboard, u.CloseClipboard, u.EmptyClipboard, u.GetClipboardData, u.SetClipboardData);
    let mut qpf = 0i64;
    let mut t0 = 0i64;
    unsafe { QueryPerformanceFrequency(&mut qpf); QueryPerformanceCounter(&mut t0); }
    let mut a = App { gpu: None, gpu_note: String::new(), glay: None, u, g, dwm, imm, adv, hwnd, scale: dpi as f32 / 96.0, dpi, px: (0, 0), fonts, scene, bgra: Vec::new(), frame: None, dirty: true, qpf: qpf.max(1) as f64, t0, dwm_on: false, force_no_dwm,
        build, ver, backdrop: false, tracking: false, popup: None, popup_tracking: false, inst, hi: 0, blink_ms: blink, anim: !args.iter().any(|a| a == "--no-animations"), mouse: (-1.0, -1.0), dpi_mode, missing, composing: false, pan_last: None };
    a.scene.host = Host {
        clip_get: Box::new(move || unsafe {
            if open(hwnd) == 0 { return None; }
            let h = getd(13);
            let mut out = None;
            if h != 0 {
                let p = GlobalLock(h) as *const u16;
                if !p.is_null() { let mut n = 0usize; while *p.add(n) != 0 { n += 1; } out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n))); GlobalUnlock(h); }
            }
            close();
            out
        }),
        clip_set: Box::new(move |s: &str| unsafe {
            if open(hwnd) == 0 { return; }
            empty();
            let w: Vec<u16> = s.encode_utf16().chain(Some(0)).collect();
            let h = GlobalAlloc(0x0002, w.len() * 2);
            if h != 0 {
                let p = GlobalLock(h) as *mut u16;
                if !p.is_null() { std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len()); GlobalUnlock(h); if setd(13, h) == 0 { GlobalFree(h); } }
            }
            close();
        }),
    };
    // 首次布局 → 按内容尺寸设定客户区（DIP × 缩放）
    {
        let res = a.res();
        let cx = Ctx { res: &res, fonts: &a.fonts, scale: a.scale, now: 0.0, anim: false, blink_ms: 0 };
        let info = a.info();
        a.scene.set_info(&info);
        a.scene.layout(&cx);
        let (w, h) = a.scene.size;
        let mut r = RECT { left: 0, top: 0, right: (w.max(720.0) * a.scale).ceil() as i32, bottom: (h * a.scale).ceil() as i32 };
        unsafe {
            match a.u.AdjustWindowRectExForDpi { Some(f) => { f(&mut r, style, 0, 0, a.dpi); } None => { (a.u.AdjustWindowRectEx)(&mut r, style, 0, 0); } }
            (a.u.SetWindowPos)(hwnd, 0, 0, 0, r.right - r.left, r.bottom - r.top, 0x0002 | 0x0004 | 0x0010);
        }
    }
    // GPU 合成：有硬件显卡驱动 → Direct2D 合成并呈现；否则（或 --renderer=cpu）CPU 合成 + GDI 呈现。控件光栅两条路径相同（tiny-skia）。
    if args.iter().any(|x| x == "--renderer=cpu") { a.gpu_note = "--renderer=cpu".into(); }
    else { match crate::gpu::Gpu::new(hwnd, a.px.0.max(1), a.px.1.max(1)) { Ok(gp) => a.gpu = Some(gp), Err(e) => a.gpu_note = e } }
    a.scene.set_cache_tracking(a.gpu.is_some());
    apply_dwm(&mut a);
    if blink != 0 && blink != u32::MAX { unsafe { (a.u.SetTimer)(hwnd, 1, blink, std::ptr::null()); } }
    unsafe { *std::ptr::addr_of_mut!(APP) = Some(a); }
    // 首帧画好再露面：先隐身（DWMWA_CLOAK = 13，Win8+）显示窗口，同步画完首帧再取消隐身——否则打开时先看到一帧白底。
    // 没有 DWM 或 Win7：隐身调用无效，照旧直接显示。
    let cloak = |on: bool| {
        if let Some(f) = app().and_then(|a| a.dwm.as_ref()).and_then(|d| d.DwmSetWindowAttribute) {
            let v: BOOL = on as BOOL;
            unsafe { f(hwnd, 13, &v as *const BOOL as *const c_void, std::mem::size_of::<BOOL>() as u32); }
        }
    };
    cloak(true);
    unsafe { showw(hwnd, 1); }
    if let Some(a) = app() { let hdc = unsafe { getdc(hwnd) }; update(a, hdc, true); unsafe { reldc(hwnd, hdc); } }
    cloak(false);
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let animating = app().map(|a| { let now = a.now(); a.dirty || a.scene.animating(now) || popup_busy(a, now) }).unwrap_or(false);
        unsafe {
            if animating {
                while peek(&mut msg, 0, 0, 0, 1) != 0 {
                    if msg.message == WM_QUIT { return msg.wParam as i32; }
                    trans(&msg);
                    disp(&msg);
                }
                if let Some(a) = app() {
                    let now = a.now();
                    let moving = a.scene.animating(now);
                    if moving || a.dirty {
                        a.dirty = false;
                        let hdc = getdc(a.hwnd);
                        render_frame(a, hdc, true);
                        reldc(a.hwnd, hdc);
                    }
                    // 右键菜单：淡入 / 淡出 / 条目背景过渡；淡出结束后销毁
                    if popup_busy(a, now) {
                        let done = a.popup.as_ref().map(|p| p.closing.map(|t| now - t >= p.fade).unwrap_or(false)).unwrap_or(false);
                        if done { close_menu(a); } else { popup_render(a); }
                    }
                    // 帧节奏：DWM 开启时 DwmFlush 等待下一合成帧（垂直同步）；否则以约 16ms 间隔
                    let flush = if a.dwm_on { a.dwm.as_ref().and_then(|d| d.DwmFlush) } else { None };
                    // 只有动画时才按帧节奏等待；单纯的输入更新立即返回去取下一条消息
                    if moving || popup_busy(a, a.now()) { match flush { Some(f) => { f(); } None => Sleep(15) } }
                }
            } else {
                if getm(&mut msg, 0, 0, 0) <= 0 { return msg.wParam as i32; }
                trans(&msg);
                disp(&msg);
            }
        }
    }
}
