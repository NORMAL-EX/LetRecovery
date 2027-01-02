// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 建立快捷方式（`.lnk`）。
use std::path::Path;

use anyhow::Result;

#[cfg(windows)]
pub fn create(shortcut: &Path, program: &Path, directory: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;

    use anyhow::Context;
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    /// 在当前线程使用 COM；成功初始化过才配对释放
    struct Com(bool);
    impl Drop for Com {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx below.
                unsafe { CoUninitialize() };
            }
        }
    }

    let wide =
        |path: &Path| -> Vec<u16> { path.as_os_str().encode_wide().chain(Some(0)).collect() };
    let (target, work, file) = (wide(program), wide(directory), wide(shortcut));
    // SAFETY: every string is NUL-terminated and outlives the calls that borrow it; the COM objects
    // are released before `_com`.
    unsafe {
        let _com = Com(CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok());
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).context("create ShellLink")?;
        link.SetPath(PCWSTR(target.as_ptr())).context("SetPath")?;
        link.SetWorkingDirectory(PCWSTR(work.as_ptr()))
            .context("SetWorkingDirectory")?;
        link.SetIconLocation(PCWSTR(target.as_ptr()), 0)
            .context("SetIconLocation")?;
        let persist: IPersistFile = link.cast().context("IPersistFile")?;
        persist
            .Save(PCWSTR(file.as_ptr()), true)
            .with_context(|| format!("save {}", shortcut.display()))?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn create(_shortcut: &Path, _program: &Path, _directory: &Path) -> Result<()> {
    anyhow::bail!("shortcuts exist only on Windows")
}
