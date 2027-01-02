// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 启动界面：正常端读取分区、系统与硬件信息时显示。上面是大号产品名，下面是小加载圈。
//!
//! 画面由 FluentRS 的字体、ProgressRing 与 tiny-skia 绘制（与主界面同一套外观）。Windows 上是一个普通的顶层窗口：
//! 边框、圆角（Win11）与阴影都由 DWM 原生绘制，没有标题栏和关闭 / 最小化按钮。背景与文字只画一次，
//! 之后每帧只重画加载圈那一小块，按垂直同步（DwmFlush）出帧；加载圈在自己的线程里转，不受主线程读取信息的影响。
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::geom::Rect;
use fluent::progress::ProgressRing;
use fluent::res::{Palette, Res, Theme};
use fluent::text::Fonts;
use fluent::ui::Ctx;

/// 启动界面大小（DIP，客户区 = 整个窗口）
pub const SIZE: (f32, f32) = (480.0, 280.0);
/// 加载圈直径（DIP）
const RING: f32 = 28.0;

/// 启动界面的文字（均已翻译）
#[derive(Clone, Debug)]
pub struct SplashText {
    /// 产品名（大字）
    pub product: String,
    /// 跟在产品名后的“(Next)”（同字号、次要颜色）
    pub suffix: String,
    /// 底部小字（内部测试版标注）；None = 不显示
    pub note: Option<String>,
}

pub const PALETTE: Palette = Palette {
    name: "Windows 11",
    base: 0xFF00_78D4,
    light: [0xFF00_9CE5, 0xFF4C_C2FF, 0xFF99_EBFF],
    dark: [0xFF00_5FB8, 0xFF00_3E92, 0xFF00_1A68],
};

/// 画启动界面
pub struct SplashPainter {
    fonts: Fonts,
    ring: ProgressRing,
    res: Res,
    text: SplashText,
}

impl SplashPainter {
    pub fn new(fonts: Fonts, dark: bool, text: SplashText) -> SplashPainter {
        let mut ring = ProgressRing::new(true);
        ring.size = Some(RING);
        ring.start(0.0);
        SplashPainter {
            fonts,
            ring,
            res: Res {
                theme: if dark { Theme::Dark } else { Theme::Light },
                palette: PALETTE,
            },
            text,
        }
    }

    fn cx(&self, scale: f32, now: f64) -> Ctx<'_> {
        Ctx {
            res: &self.res,
            fonts: &self.fonts,
            scale,
            now,
            anim: true,
            blink_ms: 530,
        }
    }

    fn background(&self, scale: f32) -> u32 {
        let dark = self.res.theme == Theme::Dark;
        draw::col(
            &self.cx(scale, 0.0),
            "SolidBackgroundFillColorBaseBrush",
            if dark { 0xFF20_2020 } else { 0xFF_F3F3F3 },
        )
    }

    /// 文字块的顶端（产品名、加载圈、底部小字按它排）
    fn layout(&self, scale: f32) -> (f32, f32) {
        let cx = self.cx(scale, 0.0);
        let line = draw::line_h(&cx, 40.0, 600);
        let block = line + 28.0 + RING;
        let top = ((SIZE.1 - block) * 0.5 - 6.0).max(16.0);
        (top, line)
    }

    /// 加载圈的位置（DIP）
    pub fn ring_rect(&self, scale: f32) -> Rect {
        let (top, line) = self.layout(scale);
        Rect::new((SIZE.0 - RING) * 0.5, top + line + 28.0, RING, RING)
    }

    /// 不动的部分：底色、产品名、底部小字（不含加载圈）。`border`：窗口没有系统边框时（Win10 以前、没有 DWM）
    /// 自己画一圈 1 像素描边
    pub fn paint_static(&self, scale: f32, border: bool) -> Canvas {
        let (w, h) = SIZE;
        let mut cv = Canvas::new(
            (w * scale).round() as u32,
            (h * scale).round() as u32,
            scale,
        );
        let bg = self.background(scale);
        cv.clear(bg);
        let (top, _) = self.layout(scale);
        let cx = self.cx(scale, 0.0);
        let dark = self.res.theme == Theme::Dark;
        if border {
            let stroke = draw::col(&cx, "SurfaceStrokeColorDefaultBrush", 0x66_757575);
            let px = 1.0 / scale;
            draw::panel(
                &mut cv,
                Rect::new(px * 0.5, px * 0.5, w - px, h - px),
                0.0,
                bg,
                stroke,
            );
        }
        // 产品名：TitleLarge（40 / SemiBold），“(Next)” 同字号常规字重、次要颜色，同一基线
        let (size, gap) = (40.0, 10.0);
        let primary = draw::col(
            &cx,
            "TextFillColorPrimaryBrush",
            if dark { 0xFFFF_FFFF } else { 0xE400_0000 },
        );
        let secondary = draw::col(
            &cx,
            "TextFillColorSecondaryBrush",
            if dark { 0xC5FF_FFFF } else { 0x9E00_0000 },
        );
        let w1 = draw::text_w(&cx, &self.text.product, size, 600);
        let w2 = if self.text.suffix.is_empty() {
            0.0
        } else {
            draw::text_w(&cx, &self.text.suffix, size, 400)
        };
        let total = w1 + if w2 > 0.0 { gap + w2 } else { 0.0 };
        let x0 = (w - total) * 0.5;
        draw::text(
            &mut cv,
            &cx,
            &self.text.product,
            x0,
            top,
            size,
            600,
            primary,
        );
        if w2 > 0.0 {
            draw::text(
                &mut cv,
                &cx,
                &self.text.suffix,
                x0 + w1 + gap,
                top,
                size,
                400,
                secondary,
            );
        }
        if let Some(note) = &self.text.note {
            let nw = draw::text_w(&cx, note, 12.0, 400);
            draw::text(
                &mut cv,
                &cx,
                note,
                (w - nw) * 0.5,
                h - 16.0 - draw::line_h(&cx, 12.0, 400),
                12.0,
                400,
                secondary,
            );
        }
        cv
    }

    /// 在已画好静态部分的画布上画 `now` 时刻的加载圈（只动加载圈那一块）
    pub fn paint_ring(&mut self, cv: &mut Canvas, scale: f32, now: f64) {
        self.ring.rect = self.ring_rect(scale);
        let cx = Ctx {
            res: &self.res,
            fonts: &self.fonts,
            scale,
            now,
            anim: true,
            blink_ms: 530,
        };
        self.ring.paint(cv, &cx);
    }

    /// 画一整帧（无头预览用）：带一圈描边，便于在截图里看出窗口边界
    pub fn paint(&mut self, scale: f32, now: f64) -> Canvas {
        let mut cv = self.paint_static(scale, true);
        self.paint_ring(&mut cv, scale, now);
        cv
    }
}

/// 系统是否用深色应用主题（读不到按浅色）
pub fn system_prefers_dark() -> bool {
    #[cfg(windows)]
    {
        win::apps_use_dark_theme()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
pub use win::Splash;

/// 非 Windows：没有窗口，只保留同样的接口（预览程序直接调用 [`SplashPainter`] 出图）
#[cfg(not(windows))]
pub struct Splash;
#[cfg(not(windows))]
impl Splash {
    pub fn show(_text: SplashText, _dark: bool) -> Option<Splash> {
        None
    }
    pub fn close(&self) {}
}

#[cfg(windows)]
mod win {
    use super::{SplashPainter, SplashText, SIZE};
    use fluent::canvas::Canvas;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use windows::core::{s, w, PCSTR, PCWSTR};
    use windows::Win32::Foundation::{BOOL, HMODULE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EndPaint,
        GetDC, GetDeviceCaps, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, LOGPIXELSX, PAINTSTRUCT, SRCCOPY,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    use windows::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetSystemMetrics,
        KillTimer, LoadCursorW, MsgWaitForMultipleObjects, PeekMessageW, PostMessageW,
        PostQuitMessage, RegisterClassExW, SetTimer, SetWindowPos, ShowWindow, TranslateMessage,
        HWND_NOTOPMOST, IDC_APPSTARTING, MSG, PM_REMOVE, QS_ALLINPUT, SM_CXSCREEN, SM_CYSCREEN,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_SHOWNOACTIVATE, WM_APP, WM_DESTROY,
        WM_ERASEBKGND, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_QUIT, WM_TIMER,
        WNDCLASSEXW, WS_CAPTION, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const WM_SPLASH_CLOSE: u32 = WM_APP + 0x51;
    /// 收到关闭请求后再留多久（主窗口第一帧露面需要一点时间，先撤掉置顶让主窗口盖上来，再销毁）
    const CLOSE_DELAY_MS: u32 = 200;
    const TIMER_CLOSE: usize = 2;

    pub fn apps_use_dark_theme() -> bool {
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        r.is_ok() && value == 0
    }

    /// 启动界面窗口（自己的线程和消息循环）
    pub struct Splash {
        hwnd: Arc<AtomicIsize>,
        closing: Arc<AtomicBool>,
    }

    impl Splash {
        /// 显示启动界面；创建失败返回 None（不影响程序继续启动）
        pub fn show(text: SplashText, dark: bool) -> Option<Splash> {
            let hwnd = Arc::new(AtomicIsize::new(0));
            let closing = Arc::new(AtomicBool::new(false));
            let (h2, c2) = (hwnd.clone(), closing.clone());
            let (ready_tx, ready_rx) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .name("splash".into())
                .spawn(move || {
                    let ok = unsafe { run(text, dark, &h2, &c2, &ready_tx) };
                    if !ok {
                        let _ = ready_tx.send(false);
                    }
                })
                .ok()?;
            match ready_rx.recv_timeout(Duration::from_secs(3)) {
                Ok(true) => Some(Splash { hwnd, closing }),
                _ => None,
            }
        }

        /// 关闭（可从任何线程调用，立即返回）
        pub fn close(&self) {
            if self.closing.swap(true, Ordering::AcqRel) {
                return;
            }
            let h = self.hwnd.load(Ordering::Acquire);
            if h != 0 {
                unsafe {
                    let _ = PostMessageW(HWND(h as *mut _), WM_SPLASH_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
        }
    }

    impl Drop for Splash {
        fn drop(&mut self) {
            self.close();
        }
    }

    // ── 运行时加载的系统函数（dwmapi / winmm：没有 DWM 的系统与 PE 里可能缺，缺了就不用） ──
    type DwmIsCompositionEnabledFn = unsafe extern "system" fn(*mut BOOL) -> i32;
    type DwmExtendFrameIntoClientAreaFn = unsafe extern "system" fn(HWND, *const Margins) -> i32;
    type DwmSetWindowAttributeFn =
        unsafe extern "system" fn(HWND, u32, *const core::ffi::c_void, u32) -> i32;
    type DwmFlushFn = unsafe extern "system" fn() -> i32;
    type TimePeriodFn = unsafe extern "system" fn(u32) -> u32;

    #[repr(C)]
    struct Margins {
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    }

    #[derive(Default)]
    struct Sys {
        composition: Option<DwmIsCompositionEnabledFn>,
        extend: Option<DwmExtendFrameIntoClientAreaFn>,
        set_attr: Option<DwmSetWindowAttributeFn>,
        flush: Option<DwmFlushFn>,
        time_begin: Option<TimePeriodFn>,
        time_end: Option<TimePeriodFn>,
    }

    unsafe fn proc_addr(
        module: HMODULE,
        name: PCSTR,
    ) -> Option<unsafe extern "system" fn() -> isize> {
        GetProcAddress(module, name)
    }

    impl Sys {
        unsafe fn load() -> Sys {
            let mut s = Sys::default();
            if let Ok(dwm) = LoadLibraryW(w!("dwmapi.dll")) {
                s.composition = proc_addr(dwm, s!("DwmIsCompositionEnabled"))
                    .map(|f| std::mem::transmute::<_, DwmIsCompositionEnabledFn>(f));
                s.extend = proc_addr(dwm, s!("DwmExtendFrameIntoClientArea"))
                    .map(|f| std::mem::transmute::<_, DwmExtendFrameIntoClientAreaFn>(f));
                s.set_attr = proc_addr(dwm, s!("DwmSetWindowAttribute"))
                    .map(|f| std::mem::transmute::<_, DwmSetWindowAttributeFn>(f));
                s.flush =
                    proc_addr(dwm, s!("DwmFlush")).map(|f| std::mem::transmute::<_, DwmFlushFn>(f));
            }
            if let Ok(mm) = LoadLibraryW(w!("winmm.dll")) {
                s.time_begin = proc_addr(mm, s!("timeBeginPeriod"))
                    .map(|f| std::mem::transmute::<_, TimePeriodFn>(f));
                s.time_end = proc_addr(mm, s!("timeEndPeriod"))
                    .map(|f| std::mem::transmute::<_, TimePeriodFn>(f));
            }
            s
        }
        unsafe fn composition_enabled(&self) -> bool {
            let mut on = BOOL(0);
            self.composition
                .map(|f| f(&mut on) >= 0 && on.as_bool())
                .unwrap_or(false)
        }
        unsafe fn attr(&self, hwnd: HWND, id: u32, value: u32) -> bool {
            self.set_attr
                .map(|f| f(hwnd, id, &value as *const u32 as *const _, 4) >= 0)
                .unwrap_or(false)
        }
    }

    struct State {
        painter: SplashPainter,
        scale: f32,
        t0: Instant,
        /// 静态部分（底色、文字）
        base: Canvas,
        /// 当前帧（静态部分 + 加载圈）
        frame: Canvas,
        /// 窗口内容的副本（32 位 DIB，WM_PAINT 与逐帧贴图都从这里拷）
        mem: HDC,
        dib: HBITMAP,
        old: HGDIOBJ,
        bits: *mut u8,
        size: (i32, i32),
        /// 加载圈所在的像素矩形
        ring_px: (i32, i32, i32, i32),
        closing: bool,
    }

    static mut STATE: Option<State> = None;

    #[allow(static_mut_refs)]
    unsafe fn state() -> Option<&'static mut State> {
        STATE.as_mut()
    }

    /// 把画布的一块（像素坐标）转成 DIB 的 BGRA（tiny-skia：预乘 RGBA；不透明，alpha 保持 255）
    unsafe fn copy_to_dib(st: &State, cv: &Canvas, (x0, y0, x1, y1): (i32, i32, i32, i32)) {
        let (w, h) = st.size;
        let src = cv.pm.data();
        let dst = std::slice::from_raw_parts_mut(st.bits, (w * h * 4) as usize);
        for y in y0.max(0)..y1.min(h) {
            let row = (y * w) as usize * 4;
            for x in x0.max(0)..x1.min(w) {
                let i = row + x as usize * 4;
                dst[i] = src[i + 2];
                dst[i + 1] = src[i + 1];
                dst[i + 2] = src[i];
                dst[i + 3] = 255;
            }
        }
    }

    /// 出一帧：只重画加载圈那一块并贴到窗口上
    unsafe fn present_frame(hwnd: HWND, st: &mut State) {
        let now = st.t0.elapsed().as_secs_f64();
        let (x0, y0, x1, y1) = st.ring_px;
        let (w, h) = (x1 - x0, y1 - y0);
        // 先用静态部分盖掉上一帧的加载圈，再画这一帧
        st.frame.copy_from(&st.base, x0, y0, x0, y0, w, h);
        st.painter.paint_ring(&mut st.frame, st.scale, now);
        copy_to_dib(st, &st.frame, st.ring_px);
        let dc = GetDC(hwnd);
        let _ = BitBlt(dc, x0, y0, w, h, st.mem, x0, y0, SRCCOPY);
        ReleaseDC(hwnd, dc);
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            // 整个窗口都是客户区：没有标题栏；DWM 仍按有边框的窗口画边框、圆角与阴影
            WM_NCCALCSIZE if wp.0 != 0 => LRESULT(0),
            // 激活状态变化时不让系统重画非客户区（避免闪出标题栏）
            WM_NCACTIVATE => DefWindowProcW(hwnd, msg, wp, LPARAM(-1)),
            // 不能拖动、不能改大小
            WM_NCHITTEST => LRESULT(1),
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                if let Some(st) = state() {
                    let (w, h) = st.size;
                    let _ = BitBlt(dc, 0, 0, w, h, st.mem, 0, 0, SRCCOPY);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_SPLASH_CLOSE => {
                if let Some(st) = state() {
                    if !st.closing {
                        st.closing = true;
                        // 撤掉置顶：主窗口露面时会盖在上面；稍后再销毁，中间不会出现什么都没有的空档
                        let _ = SetWindowPos(
                            hwnd,
                            HWND_NOTOPMOST,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                        SetTimer(hwnd, TIMER_CLOSE, CLOSE_DELAY_MS, None);
                    }
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == TIMER_CLOSE => {
                let _ = KillTimer(hwnd, TIMER_CLOSE);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe fn run(
        text: SplashText,
        dark: bool,
        hwnd_out: &AtomicIsize,
        closing: &AtomicBool,
        ready: &std::sync::mpsc::Sender<bool>,
    ) -> bool {
        // 主线程这时在读分区、系统与硬件信息：加载圈的线程优先级稍高，转动不被拖慢（每帧的活很少）
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
            return false;
        };
        let sys = Sys::load();
        let screen = GetDC(HWND::default());
        let dpi = GetDeviceCaps(screen, LOGPIXELSX).max(96);
        ReleaseDC(HWND::default(), screen);
        let scale = dpi as f32 / 96.0;
        let fonts_dir =
            std::env::var_os("WINDIR").map(|w| std::path::PathBuf::from(w).join("Fonts"));
        let fonts = fluent::text::Fonts::load(fonts_dir.as_deref());
        let class = w!("LetRecoverySplash");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_APPSTARTING).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let (w, h) = (
            (SIZE.0 * scale).round() as i32,
            (SIZE.1 * scale).round() as i32,
        );
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let title: Vec<u16> = text.product.encode_utf16().chain(Some(0)).collect();
        // 有标题栏样式（WS_CAPTION）但没有系统菜单：DWM 按普通窗口画边框与阴影，没有关闭、最小化按钮；
        // 标题栏本身由 WM_NCCALCSIZE 去掉。工具窗口：不出现在任务栏与 Alt+Tab 里
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_CAPTION,
            ((sw - w) / 2).max(0),
            ((sh - h) / 2).max(0),
            w,
            h,
            None,
            None,
            module,
            None,
        ) else {
            return false;
        };
        // DWM：深浅色边框；Win11 圆角；边框扩进客户区 1 像素（去掉标题栏的窗口要靠它保留阴影）
        let dwm = sys.composition_enabled();
        let mut native_border = false;
        if dwm {
            if !sys.attr(hwnd, 20, dark as u32) {
                sys.attr(hwnd, 19, dark as u32);
            }
            // DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND：Win11 才有，成功就说明边框、圆角由系统画
            native_border = sys.attr(hwnd, 33, 2);
            if let Some(f) = sys.extend {
                let m = Margins {
                    left: 0,
                    right: 0,
                    top: 1,
                    bottom: 0,
                };
                f(hwnd, &m);
            }
        }
        // 刷新一次框架，让 WM_NCCALCSIZE 生效
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE
                | SWP_NOSIZE
                | SWP_NOACTIVATE
                | windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER
                | windows::Win32::UI::WindowsAndMessaging::SWP_FRAMECHANGED,
        );
        let painter = SplashPainter::new(fonts, dark, text);
        // Win10 及以前（直角、系统不画可见的描边）与没有 DWM 时自己画一圈细边框
        let base = painter.paint_static(scale, !native_border);
        let mut frame = Canvas::new(base.pm.width(), base.pm.height(), scale);
        frame.copy_from(&base, 0, 0, 0, 0, w, h);
        let r = painter.ring_rect(scale);
        let ring_px = (
            (r.x * scale).floor() as i32 - 1,
            (r.y * scale).floor() as i32 - 1,
            ((r.x + r.w) * scale).ceil() as i32 + 1,
            ((r.y + r.h) * scale).ceil() as i32 + 1,
        );
        // 窗口内容的 32 位 DIB（BitBlt 保留 alpha = 255：扩展进客户区的那一条边框不会透出去）
        let screen = GetDC(HWND::default());
        let mem = CreateCompatibleDC(screen);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(screen, &bmi, DIB_RGB_COLORS, &mut bits, None, 0);
        ReleaseDC(HWND::default(), screen);
        let Ok(dib) = dib
            .map_err(|_| ())
            .and_then(|d| if bits.is_null() { Err(()) } else { Ok(d) })
        else {
            let _ = DeleteDC(mem);
            let _ = DestroyWindow(hwnd);
            return false;
        };
        let old = SelectObject(mem, HGDIOBJ(dib.0));
        STATE = Some(State {
            painter,
            scale,
            t0: Instant::now(),
            base,
            frame,
            mem,
            dib,
            old,
            bits: bits as *mut u8,
            size: (w, h),
            ring_px,
            closing: false,
        });
        if let Some(st) = state() {
            st.painter.paint_ring(&mut st.frame, scale, 0.0);
            copy_to_dib(st, &st.frame, (0, 0, w, h));
        }
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        hwnd_out.store(hwnd.0 as isize, Ordering::Release);
        let _ = ready.send(true);
        // close() 可能在窗口建好之前就被调用
        if closing.load(Ordering::Acquire) {
            let _ = PostMessageW(hwnd, WM_SPLASH_CLOSE, WPARAM(0), LPARAM(0));
        }
        // 没有 DWM 时按 16 ms 节拍等，临时提高定时器精度
        let hires = !dwm && sys.time_begin.map(|f| f(1) == 0).unwrap_or(false);
        let mut msg = MSG::default();
        'run: loop {
            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'run;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if let Some(st) = state() {
                present_frame(hwnd, st);
            }
            // 等下一次合成（与显示器刷新同步）；DwmFlush 失败或立刻返回（窗口被盖住等）时自己等满一帧
            let t = Instant::now();
            let flushed = dwm && sys.flush.map(|f| f() >= 0).unwrap_or(false);
            let spent = t.elapsed();
            if !flushed || spent < Duration::from_millis(4) {
                let rest = Duration::from_millis(16).saturating_sub(spent);
                let _ = MsgWaitForMultipleObjects(
                    None,
                    BOOL(0),
                    rest.as_millis().max(1) as u32,
                    QS_ALLINPUT,
                );
            }
        }
        if hires {
            if let Some(f) = sys.time_end {
                f(1);
            }
        }
        if let Some(st) = state() {
            SelectObject(st.mem, st.old);
            let _ = DeleteObject(HGDIOBJ(st.dib.0));
            let _ = DeleteDC(st.mem);
        }
        STATE = None;
        true
    }
}
