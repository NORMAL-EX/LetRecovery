// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Narrow Windows Security UI removal support for the Defender advanced option.
//!
//! The offline phase delegates to the exact-identity provisioned AppX boundary. The online phase
//! runs in the staged helper program (`online_tasks`): it removes the exact package families through
//! the Windows PackageManager and hides the KB5007651 offer that is current at that moment. It never
//! deletes package directories or changes WindowsApps/AppRepository ACLs.

use std::path::PathBuf;

use anyhow::Result;

use crate::offline_appx::{
    remove_exact_provisioned_appx, CuratedAppxIdentity, CuratedAppxRemovalReport, OfflineAppxError,
};

pub const SEC_HEALTH_UI_IDENTITIES: &[CuratedAppxIdentity] = &[
    CuratedAppxIdentity {
        id: "windows_security_ui_modern",
        package_name: "Microsoft.SecHealthUI",
        package_family_name: "Microsoft.SecHealthUI_8wekyb3d8bbwe",
    },
    CuratedAppxIdentity {
        id: "windows_security_ui_legacy",
        package_name: "Microsoft.Windows.SecHealthUI",
        package_family_name: "Microsoft.Windows.SecHealthUI_cw5n1h2txyewy",
    },
];

pub fn remove_offline_provisioning(
    target: &str,
) -> Result<CuratedAppxRemovalReport, OfflineAppxError> {
    remove_exact_provisioned_appx(target, SEC_HEALTH_UI_IDENTITIES)
}

/// 安排新系统第一次启动时再移除一次（OOBE 期间可能又注册了）；返回执行它的辅助程序
pub fn stage_online_removal(target_partition: &str) -> Result<PathBuf> {
    crate::online_tasks::request(
        target_partition,
        crate::online_tasks::OnlineTask::SecurityUi,
    )
}

/// Fixed specialize command for Windows 10/11. It is deliberately not load-bearing after image
/// application: aborting specialize here would produce an unusable installation, so the helper
/// always reports success and first logon retries once more.
pub fn render_specialize_command(order: u32) -> Result<String> {
    let path = crate::online_tasks::command_line(crate::online_tasks::OnlineTask::SecurityUi);
    crate::unattend_command::render_specialize_run_synchronous_command(
        order,
        &path,
        "Remove Windows Security UI package",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_are_exact_and_version_independent() {
        assert_eq!(SEC_HEALTH_UI_IDENTITIES.len(), 2);
        assert!(SEC_HEALTH_UI_IDENTITIES.iter().all(|identity| {
            !identity.package_name.contains('*')
                && !identity.package_family_name.contains('*')
                && !identity
                    .package_family_name
                    .chars()
                    .any(char::is_whitespace)
        }));
    }

    #[test]
    fn specialize_hook_is_fixed_and_rejects_zero_order() {
        assert!(render_specialize_command(0).is_err());
        let command = render_specialize_command(3).unwrap();
        assert!(command.contains("<Order>3</Order>"));
        assert!(command.contains("--internal-online-task security-ui"));
        assert!(!command.to_ascii_lowercase().contains("powershell"));
        assert!(!command.contains("<WillReboot>"));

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
