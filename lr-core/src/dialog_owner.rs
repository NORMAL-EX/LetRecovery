// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 系统的“选择文件”“选择文件夹”归属于用户正在用的那个窗口：总在它前面，关掉以前不能操作它。
//!
//! 这些对话框在后台线程里打开。不归属的话，点一下原来的窗口它就被盖到后面找不着，而页面上的“更改”还是灰的，
//! 看起来像软件坏了。归属的窗口可以在另一个线程，系统会处理好。
use std::num::NonZeroIsize;

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
    Win32WindowHandle, WindowHandle,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// 对话框归属的窗口，交给 `rfd::FileDialog::set_parent`
pub struct Owner(NonZeroIsize);

/// 用户刚点过的窗口，也就是现在最前面的那个。最前面的是别的程序时没有
pub fn current() -> Option<Owner> {
    let mut process = 0;
    // SAFETY: the calls only read; for a window that is already gone the process stays 0.
    let (window, own) = unsafe {
        let window = GetForegroundWindow();
        GetWindowThreadProcessId(window, Some(&mut process));
        (window, GetCurrentProcessId())
    };
    if process != own {
        return None;
    }
    NonZeroIsize::new(window.0 as isize).map(Owner)
}

impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let handle = RawWindowHandle::Win32(Win32WindowHandle::new(self.0));
        // SAFETY: the handle is a window of this process. If it is destroyed in the meantime, the
        // dialog functions notice and report an error instead of using it.
        Ok(unsafe { WindowHandle::borrow_raw(handle) })
    }
}

impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}
