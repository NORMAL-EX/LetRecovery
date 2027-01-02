// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Supported, warning-only reserved-storage control for a newly installed Windows image.
//!
//! Microsoft documents `/Set-ReservedStorageState` and `/Get-ReservedStorageState` as online-only
//! operations available starting with Windows 10 version 2004. Consequently this module never
//! edits ReserveManager's implementation-detail registry values in an offline image. The staged
//! helper program runs DISM once, which may only be wired into LetRecovery's built-in Win10/11
//! specialize pass.
//!
//! Microsoft references checked for this boundary:
//! <https://learn.microsoft.com/windows-hardware/manufacture/desktop/dism-storage-reserve>

use std::path::PathBuf;

use anyhow::Result;

pub const MINIMUM_SUPPORTED_BUILD: u32 = 19_041;

/// Opaque proof that a target version satisfies Microsoft's online Reserved Storage boundary.
/// Callers cannot construct this token without passing the centralized version gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportedTargetVersion {
    build: u32,
}

impl SupportedTargetVersion {
    pub const fn new(major: u32, minor: u32, build: u32) -> Option<Self> {
        if is_supported_target_version(major, minor, build) {
            Some(Self { build })
        } else {
            None
        }
    }

    pub const fn build(self) -> u32 {
        self.build
    }
}

pub const fn is_supported_target_version(major: u32, minor: u32, build: u32) -> bool {
    major == 10 && minor == 0 && build >= MINIMUM_SUPPORTED_BUILD
}

/// 安排新系统第一次启动时关闭；返回执行它的辅助程序
pub fn stage_online_disable(target_partition: &str) -> Result<PathBuf> {
    crate::online_tasks::request(
        target_partition,
        crate::online_tasks::OnlineTask::ReservedStorage,
    )
}

/// Render the fixed specialize command. Callers must only include it for a confirmed supported
/// target and a built-in answer file.
pub fn render_specialize_command(order: u32) -> Result<String> {
    let path = crate::online_tasks::command_line(crate::online_tasks::OnlineTask::ReservedStorage);
    crate::unattend_command::render_specialize_run_synchronous_command(
        order,
        &path,
        "Disable reserved storage",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_gate_matches_microsoft_minimum() {
        assert!(!is_supported_target_version(10, 0, 18_363));
        assert!(!is_supported_target_version(10, 0, 19_040));
        assert!(is_supported_target_version(10, 0, 19_041));
        assert!(is_supported_target_version(10, 0, 26_100));
        assert!(!is_supported_target_version(10, 1, 26_100));
        assert!(!is_supported_target_version(6, 3, 19_041));
        assert!(SupportedTargetVersion::new(10, 0, 19_040).is_none());
        assert_eq!(
            SupportedTargetVersion::new(10, 0, 19_041)
                .expect("Windows 10 2004 is supported")
                .build(),
            19_041
        );
    }

    #[test]
    fn specialize_hook_is_fixed_and_rejects_zero_order() {
        assert!(render_specialize_command(0).is_err());
        let command = render_specialize_command(4).unwrap();
        assert!(command.contains("<Order>4</Order>"));
        assert!(command.contains("--internal-online-task reserved-storage"));
        assert!(!command.to_ascii_lowercase().contains("powershell"));

        let document = format!(
            r#"<root xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">{command}</root>"#
        );
        let parsed = roxmltree::Document::parse(&document).unwrap();
        let path = parsed
            .descendants()
            .find(|node| node.tag_name().name() == "Path")
            .and_then(|node| node.text())
            .unwrap();
        assert!(path.contains(crate::first_logon::ACCOUNT_HELPER_FILE_NAME));
        assert!(
            path.encode_utf16().count() <= crate::unattend_command::RUN_SYNCHRONOUS_PATH_MAX_UTF16
        );
    }
}
