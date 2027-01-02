// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 右下角弹窗的窗口：分层窗口（圆角、阴影和淡入淡出都带透明度），置顶、不抢焦点，鼠标可以穿过去。
use super::{ToastPainter, ToastView, EDGE, MARGIN, WIDTH};
use fluent::canvas::Canvas;
use std::ffi::c_void;
use std::time::Instant;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateSolidBrush, DeleteDC, DeleteObject, FillRect,
    GetDC, GetDeviceCaps, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, LOGPIXELSX,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetSystemMetrics,
    LoadCursorW, MsgWaitForMultipleObjects, PeekMessageW, RegisterClassExW, SetWindowPos,
    ShowWindow, SystemParametersInfoW, TranslateMessage, UpdateLayeredWindow, HWND_TOPMOST,
    IDC_ARROW, MSG, PM_REMOVE, QS_ALLINPUT, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

/// 每帧间隔（毫秒）；读一次状态的间隔（秒）；出现和消失的时长（秒）
const FRAME: u32 = 16;
const POLL: f64 = 0.06;
const APPEAR: f64 = 0.30;
const LEAVE: f64 = 0.24;
/// 出现时从右边滑进来的距离
const SLIDE: f32 = 36.0;

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wp, lp)
}

/// 32 位的内存位图，用来交给系统
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    size: (i32, i32),
}

impl Surface {
    unsafe fn new(width: i32, height: i32) -> Option<Surface> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let screen = GetDC(HWND::default());
        let dc = CreateCompatibleDC(screen);
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, None, 0);
        ReleaseDC(HWND::default(), screen);
        match bitmap {
            Ok(bitmap) if !bits.is_null() => Some(Surface {
                dc,
                bitmap,
                old: SelectObject(dc, HGDIOBJ(bitmap.0)),
                bits: bits as *mut u8,
                size: (width, height),
            }),
            _ => {
                let _ = DeleteDC(dc);
                None
            }
        }
    }

    /// 画布是预乘的 RGBA，系统要预乘的 BGRA
    unsafe fn load(&mut self, canvas: &Canvas) {
        let source = canvas.pm.data();
        let length = (self.size.0 * self.size.1) as usize * 4;
        let target = std::slice::from_raw_parts_mut(self.bits, length);
        for (from, to) in source.chunks_exact(4).zip(target.chunks_exact_mut(4)) {
            to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: the DC and bitmap were created together in `new` and are released once.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.dc);
        }
    }
}

unsafe fn register(class: PCWSTR) -> Option<windows::Win32::Foundation::HMODULE> {
    let module = GetModuleHandleW(PCWSTR::null()).ok()?;
    let info = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(wndproc),
        hInstance: module.into(),
        hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
        lpszClassName: class,
        ..Default::default()
    };
    // 同一个进程里第二次注册会失败，类已经在了，照常使用
    RegisterClassExW(&info);
    Some(module)
}

pub fn show(dark: bool, backdrop: bool, next: impl FnMut() -> Option<ToastView>) -> bool {
    // SAFETY: every handle is created, used and released on this thread inside `run`.
    unsafe { run(dark, backdrop, next) }.is_some()
}

unsafe fn run(
    dark: bool,
    backdrop: bool,
    mut next: impl FnMut() -> Option<ToastView>,
) -> Option<()> {
    let screen = GetDC(HWND::default());
    let scale = GetDeviceCaps(screen, LOGPIXELSX).max(96) as f32 / 96.0;
    ReleaseDC(HWND::default(), screen);
    let backdrop = if backdrop { Backdrop::show() } else { None };
    let class = w!("LetRecoveryToast");
    let module = register(class)?;
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
        class,
        w!("LetRecovery"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        None,
        None,
        module,
        None,
    )
    .ok()?;
    let fonts = std::env::var_os("WINDIR").map(|w| std::path::PathBuf::from(w).join("Fonts"));
    let mut painter = ToastPainter::new(fluent::text::Fonts::load(fonts.as_deref()), dark);

    let start = Instant::now();
    let clock = || start.elapsed().as_secs_f64();
    let mut view = next()?;
    painter.set(view.clone(), clock());
    let pixels = |painter: &ToastPainter| {
        let (w, h) = painter.size();
        ((w * scale).ceil() as i32, (h * scale).ceil() as i32)
    };
    let (width, height) = pixels(&painter);
    let mut surface = Surface::new(width, height)?;
    let mut polled = clock();
    let mut raised = clock();
    let mut leaving: Option<f64> = None;
    let mut visible = false;
    loop {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let now = clock();
        if leaving.is_none() && now - polled >= POLL {
            polled = now;
            match next() {
                Some(changed) if changed != view => {
                    view = changed.clone();
                    painter.set(changed, now);
                }
                Some(_) => {}
                None => leaving = Some(now),
            }
        }
        if leaving.is_some_and(|at| now - at >= LEAVE) {
            break;
        }
        // 从右边滑进来，离开时原路退回
        let appear = super::ease_out((now / APPEAR) as f32);
        let leave = leaving.map_or(0.0, |at| super::ease_out(((now - at) / LEAVE) as f32));
        let shown = appear * (1.0 - leave);
        // 从一件事变成一张单子时高度会变
        let (width, height) = pixels(&painter);
        if surface.size != (width, height) {
            surface = Surface::new(width, height)?;
        }
        surface.load(&painter.paint(scale, now));
        let mut work = RECT::default();
        if SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut _ as *mut c_void),
            Default::default(),
        )
        .is_err()
            || work.right <= work.left
        {
            work.right = GetSystemMetrics(SM_CXSCREEN);
            work.bottom = GetSystemMetrics(SM_CYSCREEN);
        }
        let place = |value: f32| (value * scale).round() as i32;
        let position = POINT {
            x: work.right - place(WIDTH + MARGIN + EDGE - SLIDE * (1.0 - shown)),
            y: work.bottom - place(painter.size().1 - MARGIN + EDGE),
        };
        let size = windows::Win32::Foundation::SIZE {
            cx: width,
            cy: height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: (shown * 255.0).round() as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            None,
            Some(&position),
            Some(&size),
            surface.dc,
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        if !visible {
            visible = true;
            // 父进程要求隐藏启动时，进程里第一次 ShowWindow 的参数会被忽略：多叫一次
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        // 别的程序也会置顶：隔一会儿把自己放回最上面
        if now - raised > 2.0 {
            raised = now;
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        let _ = MsgWaitForMultipleObjects(None, BOOL(0), FRAME, QS_ALLINPUT);
    }
    let _ = DestroyWindow(hwnd);
    drop(backdrop);
    Some(())
}

// ───────────────────────────── 壁纸 ─────────────────────────────

type GpStatus = i32;
type Startup = unsafe extern "system" fn(*mut usize, *const GdiplusInput, *mut c_void) -> GpStatus;
type Shutdown = unsafe extern "system" fn(usize);
type FromFile = unsafe extern "system" fn(*const u16, *mut *mut c_void) -> GpStatus;
type FromDc = unsafe extern "system" fn(HDC, *mut *mut c_void) -> GpStatus;
type GetSize = unsafe extern "system" fn(*mut c_void, *mut u32) -> GpStatus;
type SetMode = unsafe extern "system" fn(*mut c_void, i32) -> GpStatus;
type DrawImage =
    unsafe extern "system" fn(*mut c_void, *mut c_void, i32, i32, i32, i32) -> GpStatus;
type Delete = unsafe extern "system" fn(*mut c_void) -> GpStatus;

#[repr(C)]
struct GdiplusInput {
    version: u32,
    callback: *mut c_void,
    no_thread: i32,
    no_codecs: i32,
}

/// 桌面启动之前盖住黑屏的一层：Windows 的默认壁纸，读不到就用深灰色
struct Backdrop(HWND);

impl Drop for Backdrop {
    fn drop(&mut self) {
        // SAFETY: created by `show` on this thread and destroyed once.
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

impl Backdrop {
    unsafe fn show() -> Option<Backdrop> {
        let (width, height) = (
            GetSystemMetrics(SM_CXSCREEN).max(1),
            GetSystemMetrics(SM_CYSCREEN).max(1),
        );
        let class = w!("LetRecoveryBackdrop");
        let module = register(class)?;
        // 也用分层窗口：内容交给系统以后不用处理重画
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("LetRecovery"),
            WS_POPUP,
            0,
            0,
            width,
            height,
            None,
            None,
            module,
            None,
        )
        .ok()?;
        let window = Backdrop(hwnd);
        let surface = Surface::new(width, height)?;
        let brush = CreateSolidBrush(COLORREF(0x0024_1F1C));
        let all = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        FillRect(surface.dc, &all, brush);
        let _ = DeleteObject(brush);
        let _ = draw_wallpaper(surface.dc, width, height);
        // GDI 不写透明度：整张都设为不透明
        let length = (surface.size.0 * surface.size.1) as usize * 4;
        for pixel in std::slice::from_raw_parts_mut(surface.bits, length).chunks_exact_mut(4) {
            pixel[3] = 0xFF;
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let size = windows::Win32::Foundation::SIZE {
            cx: width,
            cy: height,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            None,
            Some(&POINT::default()),
            Some(&size),
            surface.dc,
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        Some(window)
    }
}

/// 用 GDI+ 把默认壁纸铺满（按比例放大，居中裁剪）
unsafe fn draw_wallpaper(dc: HDC, width: i32, height: i32) -> Option<()> {
    let file = std::path::PathBuf::from(std::env::var_os("WINDIR")?)
        .join(r"Web\Wallpaper\Windows\img0.jpg");
    if !file.is_file() {
        return None;
    }
    let library = LoadLibraryW(w!("gdiplus.dll")).ok()?;
    macro_rules! function {
        ($name:literal, $kind:ty) => {
            std::mem::transmute::<unsafe extern "system" fn() -> isize, $kind>(GetProcAddress(
                library,
                windows::core::s!($name),
            )?)
        };
    }
    let startup = function!("GdiplusStartup", Startup);
    let shutdown = function!("GdiplusShutdown", Shutdown);
    let from_file = function!("GdipCreateBitmapFromFile", FromFile);
    let from_dc = function!("GdipCreateFromHDC", FromDc);
    let image_width = function!("GdipGetImageWidth", GetSize);
    let image_height = function!("GdipGetImageHeight", GetSize);
    let set_mode = function!("GdipSetInterpolationMode", SetMode);
    let draw_image = function!("GdipDrawImageRectI", DrawImage);
    let dispose = function!("GdipDisposeImage", Delete);
    let delete_graphics = function!("GdipDeleteGraphics", Delete);

    let input = GdiplusInput {
        version: 1,
        callback: std::ptr::null_mut(),
        no_thread: 0,
        no_codecs: 0,
    };
    let mut token = 0_usize;
    if startup(&mut token, &input, std::ptr::null_mut()) != 0 {
        return None;
    }
    let path: Vec<u16> = file
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut image = std::ptr::null_mut();
    let mut graphics = std::ptr::null_mut();
    if from_file(path.as_ptr(), &mut image) == 0 && from_dc(dc, &mut graphics) == 0 {
        let (mut w0, mut h0) = (0_u32, 0_u32);
        image_width(image, &mut w0);
        image_height(image, &mut h0);
        if w0 > 0 && h0 > 0 {
            const HIGH_QUALITY_BICUBIC: i32 = 7;
            set_mode(graphics, HIGH_QUALITY_BICUBIC);
            let scale = (width as f32 / w0 as f32).max(height as f32 / h0 as f32);
            let (w1, h1) = (
                (w0 as f32 * scale).ceil() as i32,
                (h0 as f32 * scale).ceil() as i32,
            );
            draw_image(graphics, image, (width - w1) / 2, (height - h1) / 2, w1, h1);
        }
    }
    if !graphics.is_null() {
        delete_graphics(graphics);
    }
    if !image.is_null() {
        dispose(image);
    }
    shutdown(token);
    Some(())
}
