// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 点：四种点法，从最不打扰用户的开始（[`Method`]）。
use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    mouse_event, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChildWindowFromPointEx, GetCursorPos, GetDlgCtrlID, GetParent, GetWindowLongW, PostMessageW,
    SetCursorPos, SetForegroundWindow, SetWindowPos, BM_CLICK, BN_CLICKED, CWP_SKIPDISABLED,
    CWP_SKIPINVISIBLE, GWL_EXSTYLE, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, WM_CLOSE, WM_COMMAND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WS_EX_TOPMOST,
};

use super::eyes::{hwnd, inside, Eyes};
use super::judge::{Item, Method, Source};

fn post(window: HWND, message: u32, w: usize, l: isize) -> bool {
    // SAFETY: none of the messages posted here carries a pointer.
    unsafe { PostMessageW(window, message, WPARAM(w), LPARAM(l)) }.is_ok()
}

fn pause(ms: u64) {
    sleep(Duration::from_millis(ms));
}

/// 放到最前面：截图时不能被别的窗口挡着，点的时候也要点得到
pub fn raise(window: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: a plain query on a window handle.
    let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32;
    if style & WS_EX_TOPMOST.0 != 0 {
        return;
    }
    // SAFETY: plain window management on a handle; a stale handle just fails.
    let _ = unsafe { SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, flags) };
}

/// 交给用户时不再压在别的窗口上面
pub fn lower(window: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: as in `raise`.
    unsafe {
        let _ = SetWindowPos(window, HWND_NOTOPMOST, 0, 0, 0, 0, flags);
        let _ = SetForegroundWindow(window);
    }
}

pub fn close(window: HWND) {
    post(window, WM_CLOSE, 0, 0);
}

/// 这一点上最里面的子窗口：有的程序把界面画在子窗口里
fn deepest(top: HWND, x: i32, y: i32) -> HWND {
    let mut window = top;
    for _ in 0..8 {
        let (px, py) = inside(window, x, y);
        // SAFETY: a plain query on a window handle.
        let child = unsafe {
            ChildWindowFromPointEx(
                window,
                POINT { x: px, y: py },
                CWP_SKIPINVISIBLE | CWP_SKIPDISABLED,
            )
        };
        if child.is_invalid() || child == window {
            break;
        }
        window = child;
    }
    window
}

fn posted(top: HWND, x: i32, y: i32) -> bool {
    let window = deepest(top, x, y);
    let (px, py) = inside(window, x, y);
    let place = ((py as isize & 0xFFFF) << 16) | (px as isize & 0xFFFF);
    // 先移上去：很多界面要先有“指着它”的状态，按下才算数
    let moved = post(window, WM_MOUSEMOVE, 0, place);
    pause(60);
    // 1 = 左键按着
    let down = post(window, WM_LBUTTONDOWN, 1, place);
    pause(80);
    moved && down && post(window, WM_LBUTTONUP, 0, place)
}

fn mouse(top: HWND, x: i32, y: i32) -> bool {
    raise(top);
    // SAFETY: plain cursor and focus calls; the point is a live local.
    unsafe {
        let _ = SetForegroundWindow(top);
        pause(120);
        let mut before = POINT::default();
        let known = GetCursorPos(&mut before).is_ok();
        // 差一点再到位：要有真的移动，界面才知道鼠标来了
        let there = SetCursorPos(x - 2, y - 1).is_ok() && SetCursorPos(x, y).is_ok();
        pause(80);
        if there {
            mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
            pause(70);
            mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
            pause(70);
        }
        // 鼠标放回原处
        if known {
            let _ = SetCursorPos(before.x, before.y);
        }
        there
    }
}

pub fn press(screen: usize, item: &Item, method: Method, eyes: &mut Eyes) -> bool {
    let top = hwnd(screen);
    let (x, y) = item.area.center();
    match (method, item.source) {
        (Method::Native, Source::Automation) => eyes.press(item.handle),
        (Method::Native, _) => {
            // 对话框没有激活时，BM_CLICK 可能不起作用
            // SAFETY: a plain focus request.
            let _ = unsafe { SetForegroundWindow(top) };
            pause(60);
            post(hwnd(item.handle), BM_CLICK, 0, 0)
        }
        (Method::Command, _) => {
            let control = hwnd(item.handle);
            // SAFETY: plain queries on a window handle.
            let (parent, id) = unsafe { (GetParent(control), GetDlgCtrlID(control)) };
            let Ok(parent) = parent else {
                return false;
            };
            let what = (BN_CLICKED as usize) << 16 | (id as usize & 0xFFFF);
            post(parent, WM_COMMAND, what, item.handle as isize)
        }
        (Method::Posted, _) => posted(top, x, y),
        (Method::Mouse, _) => mouse(top, x, y),
    }
}
