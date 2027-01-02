// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 软件已经开着时又打开一次：新的这个不会真的运行，而是告诉原来那个把窗口提到最前面。
//! 原来那个可能最小化了，也可能关了窗口还在后台下载、安装。用一个命名事件传话。
use std::sync::OnceLock;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_FILE_NOT_FOUND, HANDLE, HLOCAL, WAIT_OBJECT_0,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::System::Threading::{
    CreateEventW, OpenEventW, OpenMutexW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE, SYNCHRONIZATION_SYNCHRONIZE,
};
use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};

const NAME: PCWSTR = w!("Local\\LetRecovery-show-window");
/// 谁能用这个事件：管理员和系统什么都能做，登录着的用户可以发信号（0x00100002 = 等待、发信号），完整性级别放到中。
///
/// 软件以管理员身份运行，而第二次打开的那个一开始是普通权限：让它能直接传话，就不用先点一次“允许此应用更改设备”
/// 才知道软件已经开着。别的程序拿到它，也只能让这个窗口跳出来
const ACCESS: PCWSTR = w!("D:P(A;;GA;;;BA)(A;;GA;;;SY)(A;;0x00100002;;;IU)S:(ML;;NW;;;ME)");
/// 正在运行的这个一直拿着事件：没人拿着时事件就没了，这中间发来的会丢
static HELD: OnceLock<Option<isize>> = OnceLock::new();

fn create() -> Option<HANDLE> {
    // SAFETY: both strings are static and NUL-terminated; the descriptor allocated by the system is
    // freed once, after the event has copied it.
    unsafe {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        let converted = ConvertStringSecurityDescriptorToSecurityDescriptorW(
            ACCESS,
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        );
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        };
        // 自动复位、没有信号。权限设不上时用默认的：那样第二次打开要先过管理员权限才能传话
        let attributes = converted.is_ok().then_some(std::ptr::from_ref(&attributes));
        let event = CreateEventW(attributes, false, false, NAME)
            .or_else(|_| CreateEventW(None, false, false, NAME));
        if !descriptor.is_invalid() {
            let _ = LocalFree(HLOCAL(descriptor.0));
        }
        event.ok()
    }
}

/// 名叫 `mutex` 的单实例锁有没有人拿着。对方权限更高时打不开，但能知道它在
fn held(mutex: &str) -> bool {
    // SAFETY: the name outlives the call; a handle that was opened is closed once.
    unsafe {
        match OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(mutex)) {
            Ok(handle) => {
                let _ = CloseHandle(handle);
                true
            }
            Err(error) => error.code() != ERROR_FILE_NOT_FOUND.to_hresult(),
        }
    }
}

/// 让已经在运行的那个到最前面。没有在运行、正在退出，或者还没准备好时返回 false
///
/// `mutex` 是单实例锁的名字。升级完重新启动时，旧的先放开锁再启动新的：这时它的事件可能还在，但不能再把它当成“已经开着”
pub fn send(mutex: &str) -> bool {
    if !held(mutex) {
        return false;
    }
    // SAFETY: the name is a static NUL-terminated string; the handle is closed once.
    unsafe {
        let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, NAME) else {
            return false;
        };
        // 用户刚点的是我们，到前台的权限在我们手里：让出来，不然原来那个只能闪任务栏按钮
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let sent = SetEvent(event).is_ok();
        let _ = CloseHandle(event);
        sent
    }
}

fn event() -> Option<isize> {
    *HELD.get_or_init(|| create().map(|event| event.0 as isize))
}

/// 先把事件建好：窗口还没出来时用户又点了一次，信号会留着，等 [`wait`] 来收
pub fn prepare() {
    event();
}

/// 等到有人又打开一次软件；出错时返回 false
pub fn wait() -> bool {
    let Some(held) = event() else {
        return false;
    };
    // SAFETY: the handle in `HELD` is never closed while the process runs.
    unsafe { WaitForSingleObject(HANDLE(held as *mut _), INFINITE) == WAIT_OBJECT_0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 第二次打开的那个：锁有人拿着、事件也在，才算“已经开着”
    #[test]
    fn only_a_running_instance_is_called() {
        let mutex = format!("LetRecovery-show-test-{}", std::process::id());
        assert!(!send(&mutex), "没有人拿着锁");
        let owner = single_instance::SingleInstance::new(&mutex).unwrap();
        assert!(owner.is_single());
        prepare();
        // 还没有人在等：信号留着
        assert!(send(&mutex));
        assert!(std::thread::spawn(wait).join().unwrap());
        // 正在退出：锁放开了，事件还在
        drop(owner);
        assert!(!send(&mutex));
    }
}
