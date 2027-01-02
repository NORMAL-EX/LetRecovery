// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 程序自己的目录：管理员和系统可以改，普通用户只能读。
//!
//! LetRecovery 以管理员身份运行。装在 `Program Files` 时系统已经保护好了；装到 D 盘这类位置时，磁盘根目录默认允许
//! 普通用户写入，低权限程序就能替换程序文件或刚下载的安装包，等下次以管理员身份运行。所以放到系统盘以外时，
//! 目录要自己设好权限。
use std::path::Path;

use anyhow::{bail, Context, Result};

/// 所有者：管理员组；系统、管理员完全控制，普通用户读取和运行；不继承上级目录的权限，子项继承这里的
#[cfg(windows)]
const SDDL: &str = "O:BAG:BAD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)";

/// 建立受保护的目录；已经存在时把权限改成同样的设置（里面的文件跟着改）。上级目录按普通方式建立。
#[cfg(windows)]
pub fn create(path: &Path) -> Result<()> {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    if platform::create(path)? {
        return Ok(());
    }
    let metadata =
        std::fs::symlink_metadata(path).with_context(|| format!("inspect {}", path.display()))?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        bail!("{} is not a regular directory", path.display());
    }
    platform::protect(path)
}

/// 目录不存在时建立（带上同样的权限）；已经有了就保持原样。用于 `D:\\Program Files` 这种不属于我们、
/// 里面可能已经有别的软件的目录。
pub fn create_if_missing(path: &Path) -> Result<()> {
    if path.is_dir() {
        return Ok(());
    }
    create(path)
}

#[cfg(not(windows))]
pub fn create(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path).with_context(|| format!("create {}", path.display()))?;
    if !std::fs::symlink_metadata(path)?.is_dir() {
        bail!("{} is not a regular directory", path.display());
    }
    Ok(())
}

#[cfg(windows)]
mod platform {
    use super::SDDL;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use anyhow::{bail, Context, Result};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        LocalFree, BOOL, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HLOCAL,
    };
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SetNamedSecurityInfoW,
        SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows::Win32::Security::{
        GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, ACL, DACL_SECURITY_INFORMATION,
        OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        PSID, SECURITY_ATTRIBUTES,
    };
    use windows::Win32::Storage::FileSystem::CreateDirectoryW;

    struct Descriptor(PSECURITY_DESCRIPTOR);

    impl Drop for Descriptor {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: the pointer was allocated by the SDDL conversion and is freed once.
                unsafe {
                    let _ = LocalFree(HLOCAL(self.0 .0));
                }
            }
        }
    }

    fn descriptor() -> Result<Descriptor> {
        let sddl: Vec<u16> = SDDL.encode_utf16().chain(Some(0)).collect();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `sddl` is NUL-terminated and `descriptor` is a live output.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
            .context("build program directory security descriptor")?;
        }
        Ok(Descriptor(descriptor))
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// 建立时就带上权限，中间没有可以钻的空当；已经存在时返回 false
    pub fn create(path: &Path) -> Result<bool> {
        let descriptor = descriptor()?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0 .0,
            bInheritHandle: false.into(),
        };
        let path_wide = wide(path);
        // SAFETY: the path is NUL-terminated; the attributes and descriptor outlive the call.
        match unsafe { CreateDirectoryW(PCWSTR(path_wide.as_ptr()), Some(&attributes)) } {
            Ok(()) => Ok(true),
            Err(_) => {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS.0 as i32) {
                    Ok(false)
                } else {
                    Err(error).with_context(|| format!("create {}", path.display()))
                }
            }
        }
    }

    pub fn protect(path: &Path) -> Result<()> {
        // 目录可能是别的账户建的：需要取得所有权
        crate::personal_files::enable_deletion_privileges();
        let descriptor = descriptor()?;
        let mut owner = PSID::default();
        let mut owner_defaulted = BOOL(0);
        let mut dacl_present = BOOL(0);
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut dacl_defaulted = BOOL(0);
        // SAFETY: every output points to a live local; the results borrow from `descriptor`.
        unsafe {
            GetSecurityDescriptorOwner(descriptor.0, &mut owner, &mut owner_defaulted)
                .context("read owner from program directory descriptor")?;
            GetSecurityDescriptorDacl(
                descriptor.0,
                &mut dacl_present,
                &mut dacl,
                &mut dacl_defaulted,
            )
            .context("read DACL from program directory descriptor")?;
        }
        if !dacl_present.as_bool() || dacl.is_null() {
            bail!("program directory descriptor has no DACL");
        }
        let path_wide = wide(path);
        // SAFETY: owner and DACL stay valid until `descriptor` is dropped below.
        let result = unsafe {
            SetNamedSecurityInfoW(
                PCWSTR(path_wide.as_ptr()),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION
                    | DACL_SECURITY_INFORMATION
                    | PROTECTED_DACL_SECURITY_INFORMATION,
                owner,
                PSID::default(),
                Some(dacl as *const ACL),
                None,
            )
        };
        drop(descriptor);
        if result != ERROR_SUCCESS {
            bail!(
                "protect {} failed with Win32 error {}",
                path.display(),
                result.0
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    /// 测试用的临时目录；断言失败时也会清掉
    struct Root(PathBuf);

    impl Root {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("lr-program-dir-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn creates_once_and_accepts_an_existing_directory() {
        let root = Root::new("create");
        let target = root.0.join("nested").join("LetRecovery");
        #[cfg(windows)]
        if !crate::scoped_temp_file::test_token_is_elevated_administrator().unwrap() {
            // 没有提权的进程不能把所有者设成管理员组（正式程序都是提权运行的）。
            // 这时必须报错停下，不能留下一个没有保护的目录。
            let error = super::create(&target).unwrap_err();
            let code = error
                .chain()
                .find_map(|cause| cause.downcast_ref::<std::io::Error>())
                .and_then(std::io::Error::raw_os_error);
            let invalid_owner = windows::Win32::Foundation::ERROR_INVALID_OWNER.0 as i32;
            assert_eq!(code, Some(invalid_owner), "{error:#}");
            assert!(!target.exists());
            return;
        }
        super::create(&target).unwrap();
        assert!(target.is_dir());
        super::create(&target).unwrap();
        assert!(target.is_dir());
    }

    #[test]
    fn a_file_with_the_same_name_is_not_accepted() {
        // 同名的文件不能当成目录，也不能被改动
        let root = Root::new("file");
        let file = root.0.join("LetRecovery");
        std::fs::write(&file, b"x").unwrap();
        assert!(super::create(&file).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"x");
    }
}
