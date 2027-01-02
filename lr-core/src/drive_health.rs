// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 硬盘自检（S.M.A.R.T.）有没有报告快要坏了。只读查询，不改动硬盘。

/// 自检报告有问题的硬盘编号。很多移动硬盘和虚拟磁盘不支持这项查询，当作没有问题
#[cfg(windows)]
pub fn failing_disks() -> Vec<u32> {
    crate::windows_storage::physical_disk_numbers()
        .unwrap_or_default()
        .into_iter()
        .filter(|number| platform::predicts_failure(*number))
        .collect()
}

#[cfg(not(windows))]
pub fn failing_disks() -> Vec<u32> {
    Vec::new()
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    /// CTL_CODE(IOCTL_STORAGE_BASE, 0x0440, METHOD_BUFFERED, FILE_ANY_ACCESS)
    const IOCTL_STORAGE_PREDICT_FAILURE: u32 = 0x002D_1100;

    /// `STORAGE_PREDICT_FAILURE`
    #[repr(C)]
    struct Prediction {
        failing: u32,
        vendor: [u8; 512],
    }

    pub fn predicts_failure(number: u32) -> bool {
        let path: Vec<u16> = format!("\\\\.\\PhysicalDrive{number}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut answer = Prediction {
            failing: 0,
            vendor: [0; 512],
        };
        let mut returned = 0_u32;
        // SAFETY: `path` is NUL-terminated; the output buffer is a live local whose exact size is
        // passed; the handle is closed exactly once.
        unsafe {
            let handle = match CreateFileW(
                PCWSTR::from_raw(path.as_ptr()),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            ) {
                Ok(handle) if handle != INVALID_HANDLE_VALUE => handle,
                _ => return false,
            };
            let result = DeviceIoControl(
                handle,
                IOCTL_STORAGE_PREDICT_FAILURE,
                None,
                0,
                Some(&mut answer as *mut _ as *mut c_void),
                std::mem::size_of::<Prediction>() as u32,
                Some(&mut returned),
                None,
            );
            let _ = CloseHandle(handle);
            result.is_ok() && returned >= 4 && answer.failing != 0
        }
    }
}
