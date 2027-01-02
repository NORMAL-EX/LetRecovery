// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 随程序附带的微软运行库（vcruntime140.dll 等）是不是微软签名的原版。
//!
//! 恶意软件常把同名文件换成自己的，等程序以管理员身份运行时一起被加载。
use std::path::Path;

/// 微软发布、自带嵌入签名的运行库。系统自带的工具（bcdboot 等）多用目录签名，换一台电脑就验证不了，不在此列
pub fn is_microsoft_runtime(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".dll")
        && [
            "vcruntime",
            "msvcp",
            "msvcr",
            "vccorlib",
            "concrt",
            "vcomp",
            "ucrtbase",
            "api-ms-win-",
        ]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

/// 签名者和颁发者都是微软。微软的“ID Verified”证书是发给其他开发者的，不算
#[cfg_attr(not(windows), allow(dead_code))]
fn names_are_microsoft(subject: &str, issuer: &str) -> bool {
    subject.starts_with("Microsoft ")
        && issuer.starts_with("Microsoft ")
        && !issuer.contains("ID Verified")
}

/// 有没有有效的微软签名
#[cfg(windows)]
pub fn has_microsoft_signature(path: &Path) -> bool {
    let Ok((subject, issuer)) = crate::boot_pca::embedded_signer_names(path) else {
        return false;
    };
    if !names_are_microsoft(&subject, &issuer) {
        return false;
    }
    // 没有装过 SHA-2 更新的 Windows 7 / 8 验证不了新的签名：只看签名者，不误报
    const WINDOWS_8_1: u32 = 9600;
    crate::boot_pca::authenticode_is_trusted(path)
        || crate::registry::OfflineRegistry::query_string_optional(
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
        )
        .ok()
        .flatten()
        .and_then(|build| build.trim().parse::<u32>().ok())
        .is_some_and(|build| build < WINDOWS_8_1)
}

#[cfg(not(windows))]
pub fn has_microsoft_signature(_path: &Path) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_names_are_recognised() {
        for name in [
            "vcruntime140.dll",
            "VCRUNTIME140_1.dll",
            "msvcp140.dll",
            "ucrtbase.dll",
        ] {
            assert!(is_microsoft_runtime(name), "{name}");
        }
        for name in [
            "libwim-15.dll",
            "vcruntime140.txt",
            "aria2c.exe",
            "offreg.dll",
        ] {
            assert!(!is_microsoft_runtime(name), "{name}");
        }
    }

    #[test]
    fn only_certificates_of_microsoft_itself_count() {
        assert!(names_are_microsoft(
            "Microsoft Corporation",
            "Microsoft Code Signing PCA 2011"
        ));
        assert!(!names_are_microsoft(
            "Contoso",
            "Microsoft ID Verified CS EOC CA 01"
        ));
        assert!(!names_are_microsoft(
            "Microsoft Corporation",
            "Microsoft ID Verified CS EOC CA 01"
        ));
        assert!(!names_are_microsoft(
            "Microsoft Corporation",
            "Some Other CA"
        ));
    }
}
