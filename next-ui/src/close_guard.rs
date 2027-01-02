// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 任务进行中阻止关闭窗口。
//!
//! FluentRS 还没有“关闭前询问”的接口（已提改动请求），这里给本线程的 FluentRS 窗口加一个子类过程，
//! 拦截关闭按钮、Alt+F4 与系统菜单的“关闭”。`ui.quit()` 不经过这些消息，不受影响。
//! 一个进程只有一个 FluentRS 窗口，所以状态用全局变量。
use std::sync::atomic::{AtomicBool, Ordering};

static ALLOWED: AtomicBool = AtomicBool::new(true);
/// 对话框里的密码框需要键盘输入时打开（FluentRS 还没有密码输入框，见改动请求第 12 项）
static CAPTURE: AtomicBool = AtomicBool::new(false);
static TYPED: std::sync::Mutex<Vec<Typed>> = std::sync::Mutex::new(Vec::new());

/// 截获的按键
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    Char(char),
    Back,
    Enter,
    Paste,
}

/// 打开或关闭键盘截获（对话框里有密码框时打开）
pub fn set_capture(on: bool) {
    if !on {
        if let Ok(mut q) = TYPED.lock() {
            q.clear();
        }
    }
    CAPTURE.store(on, Ordering::Release);
}

/// 取走截获的按键
pub fn take_typed() -> Vec<Typed> {
    TYPED
        .lock()
        .map(|mut q| std::mem::take(&mut *q))
        .unwrap_or_default()
}

#[allow(dead_code)]
fn push_typed(t: Typed) {
    if let Ok(mut q) = TYPED.lock() {
        q.push(t);
    }
}
static ATTEMPTED: AtomicBool = AtomicBool::new(false);
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// 是否允许关闭（每次构建页面时按任务状态更新）
pub fn set_allowed(allowed: bool) {
    ALLOWED.store(allowed, Ordering::Release);
}

pub fn allowed() -> bool {
    ALLOWED.load(Ordering::Acquire)
}

/// 自上次查询以来，用户是否尝试过关闭但被拦下
pub fn take_attempted() -> bool {
    ATTEMPTED.swap(false, Ordering::AcqRel)
}

/// 在界面线程上调用（第一次构建页面时窗口已经存在）；重复调用无害
pub fn install() {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    #[cfg(windows)]
    imp::install();
}

#[cfg(windows)]
mod imp {
    use super::{Typed, ALLOWED, ATTEMPTED, CAPTURE};
    use std::sync::atomic::Ordering;
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnableMenuItem, EnumThreadWindows, GetClassNameW, GetSystemMenu, MF_BYCOMMAND, MF_ENABLED,
        MF_GRAYED, SC_CLOSE, WM_CLOSE, WM_INITMENUPOPUP, WM_SYSCOMMAND,
    };

    const SUBCLASS_ID: usize = 0x4c52_4e58;

    unsafe extern "system" fn proc(
        hwnd: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        // 密码框：截获字符、退格、回车与 Ctrl+V，不交给 FluentRS
        if CAPTURE.load(Ordering::Acquire) {
            const WM_KEYDOWN: u32 = 0x0100;
            const WM_CHAR: u32 = 0x0102;
            match msg {
                WM_CHAR => {
                    if let Some(c) = char::from_u32(wp.0 as u32) {
                        if c == '\u{16}' {
                            super::push_typed(Typed::Paste);
                        } else if !c.is_control() {
                            super::push_typed(Typed::Char(c));
                        }
                    }
                    crate::close_guard::notify();
                    return LRESULT(0);
                }
                WM_KEYDOWN if wp.0 == 0x08 => {
                    super::push_typed(Typed::Back);
                    crate::close_guard::notify();
                    return LRESULT(0);
                }
                WM_KEYDOWN if wp.0 == 0x0D => {
                    super::push_typed(Typed::Enter);
                    crate::close_guard::notify();
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        let allowed = ALLOWED.load(Ordering::Acquire);
        let blocked = !allowed
            && (msg == WM_CLOSE || (msg == WM_SYSCOMMAND && (wp.0 & 0xFFF0) as u32 == SC_CLOSE));
        if blocked {
            ATTEMPTED.store(true, Ordering::Release);
            // 让界面尽快重建并提示
            crate::close_guard::notify();
            return LRESULT(0);
        }
        if msg == WM_INITMENUPOPUP {
            let menu = GetSystemMenu(hwnd, false);
            if !menu.is_invalid() {
                let flags = if allowed {
                    MF_BYCOMMAND | MF_ENABLED
                } else {
                    MF_BYCOMMAND | MF_GRAYED
                };
                let _ = EnableMenuItem(menu, SC_CLOSE, flags);
            }
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }

    unsafe extern "system" fn each(hwnd: HWND, _: LPARAM) -> BOOL {
        let mut buf = [0u16; 32];
        let n = GetClassNameW(hwnd, &mut buf);
        if n > 0 && String::from_utf16_lossy(&buf[..n as usize]) == "FluentRSApp" {
            let _ = SetWindowSubclass(hwnd, Some(proc), SUBCLASS_ID, 0);
        }
        BOOL(1)
    }

    pub(super) fn install() {
        unsafe {
            let _ = EnumThreadWindows(GetCurrentThreadId(), Some(each), LPARAM(0));
        }
    }
}

static NOTIFY: std::sync::Mutex<Option<fluent::app::Proxy>> = std::sync::Mutex::new(None);

/// 关闭被拦下时用来刷新界面的代理
pub fn set_proxy(proxy: fluent::app::Proxy) {
    if let Ok(mut slot) = NOTIFY.lock() {
        *slot = Some(proxy);
    }
}

#[allow(dead_code)]
fn notify() {
    if let Ok(slot) = NOTIFY.lock() {
        if let Some(proxy) = slot.as_ref() {
            proxy.refresh();
        }
    }
}
