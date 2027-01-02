// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Pure compatibility helpers extracted from the legacy direct-install UI.
//!
//! This module constructs unattended XML and validates typed mutation plans. It never
//! starts a storage utility, writes a disk signature, changes an active flag,
//! injects a driver, or writes into an offline Windows directory.  Production
//! execution remains behind the native install backend; development tests can
//! therefore exercise every branch without touching the host.

use std::path::{Path, PathBuf};

use lr_core::format_command::{FormatCommandError, FormatCommandSpec};
use lr_core::offline_international::OfflineInternationalSettings;
use lr_core::unattend_account::{
    render_builtin_administrator_unattend, BuiltInAdministratorOptions,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsFamily {
    Xp,
    Windows7,
    Windows8,
    Windows10,
    Windows11,
    Unsupported,
}

impl WindowsFamily {
    pub const fn driver_directory(self) -> Option<&'static str> {
        match self {
            Self::Windows7 => Some("win7"),
            Self::Windows8 => Some("win8"),
            Self::Windows10 => Some("win10"),
            Self::Windows11 => Some("win11"),
            // XP uses the dedicated AHCI/NVMe/USB3 integration path.
            Self::Xp | Self::Unsupported => None,
        }
    }
}

pub const fn classify_windows_version(major: u16, minor: u16, build: u16) -> WindowsFamily {
    match (major, minor) {
        (5, _) => WindowsFamily::Xp,
        (6, 1) => WindowsFamily::Windows7,
        (6, 2 | 3) => WindowsFamily::Windows8,
        (10, _) if build >= 22_000 => WindowsFamily::Windows11,
        (10, _) => WindowsFamily::Windows10,
        _ => WindowsFamily::Unsupported,
    }
}

/// Resolves `bin/drivers/<family>` without checking or creating the directory.
pub fn user_driver_source(root: &Path, family: WindowsFamily) -> Option<PathBuf> {
    family.driver_directory().map(|name| root.join(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnattendArchitecture {
    X86,
    Amd64,
    Arm64,
}

impl UnattendArchitecture {
    const fn as_str(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::Amd64 => "amd64",
            Self::Arm64 => "arm64",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultUnattendOptions<'a> {
    pub architecture: UnattendArchitecture,
    pub family: WindowsFamily,
    pub username: Option<&'a str>,
    pub builtin_administrator: Option<&'a BuiltInAdministratorOptions>,
    pub temporary_oobe_account_name: Option<&'a str>,
    pub remove_uwp_apps: bool,
    pub run_deploy_script: bool,
    /// The fixed SecHealthUI online-removal script was staged and may be called from the
    /// built-in Windows 10/11 specialize pass.
    pub remove_security_ui: bool,
    /// Opaque proof that the target passed the centralized Windows 10 2004+ gate. The backend
    /// passes it here only after staging succeeds; `None` makes an unsupported injection
    /// unrepresentable in this renderer.
    pub reserved_storage_support: Option<lr_core::reserved_storage::SupportedTargetVersion>,
    pub international: Option<&'a OfflineInternationalSettings>,
    /// Static IPv4 settings of the current adapters, applied by MAC address in specialize.
    pub static_network: Option<&'a lr_core::static_network::StaticNetworkConfig>,
}

/// Generates the same default answer file used by the old direct workflow.
///
/// The caller writes the returned text to Panther/Sysprep only after image
/// application succeeds. User text is XML-escaped before interpolation.
pub fn render_default_unattend(options: &DefaultUnattendOptions<'_>) -> Result<String, String> {
    let raw_username = options
        .username
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("User");
    lr_core::unattend_account::validate_unattended_local_account_name(raw_username)
        .map_err(|error| format!("invalid unattended local account name: {error}"))?;
    let username = xml_escape(raw_username);
    let first_logon_commands =
        lr_core::first_logon::render_command(1).map_err(|error| error.to_string())?;
    let deploy_specialize_command = if options.run_deploy_script {
        lr_core::unattend_command::render_specialize_run_synchronous_command(
            1,
            r#"cmd /d /c if exist %SystemDrive%\LetRecovery_Scripts\deploy.bat call %SystemDrive%\LetRecovery_Scripts\deploy.bat"#,
            "Run custom deploy script",
        )
        .map_err(|error| error.to_string())?
    } else {
        String::new()
    };

    let oobe = match options.family {
        WindowsFamily::Windows7 => {
            r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>"#
        }
        WindowsFamily::Windows8 => {
            r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideLocalAccountScreen>true</HideLocalAccountScreen>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>"#
        }
        _ => {
            r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
                <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
                <ProtectYourPC>3</ProtectYourPC>
            </OOBE>"#
        }
    };
    let architecture = options.architecture.as_str();

    let (international_component, time_zone) = match options.international.filter(|_| {
        matches!(
            options.family,
            WindowsFamily::Windows10 | WindowsFamily::Windows11
        )
    }) {
        // Missing international data only means OOBE asks for region/keyboard; it must not make
        // an already applied installation fail.
        Some(international) => {
            let input_locale = xml_escape(&international.input_locale);
            let system_locale = xml_escape(&international.system_locale);
            let ui_language = xml_escape(&international.ui_language);
            let user_locale = xml_escape(&international.user_locale);
            let time_zone = international.time_zone.trim();
            (
                format!(
                    r#"        <component name="Microsoft-Windows-International-Core" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
            <InputLocale>{input_locale}</InputLocale>
            <SystemLocale>{system_locale}</SystemLocale>
            <UILanguage>{ui_language}</UILanguage>
            <UserLocale>{user_locale}</UserLocale>
        </component>
"#
                ),
                if time_zone.is_empty() {
                    String::new()
                } else {
                    format!("\t\t\t<TimeZone>{}</TimeZone>\n", xml_escape(time_zone))
                },
            )
        }
        None => (String::new(), String::new()),
    };

    let builtin = options
        .builtin_administrator
        .map(|administrator| {
            render_builtin_administrator_unattend(
                administrator,
                2,
                options.temporary_oobe_account_name.unwrap_or_default(),
            )
        })
        .transpose()
        .map_err(|error| error.to_string())?
        .flatten();
    let (specialize_account_command, user_accounts, auto_logon) = if let Some(builtin) = builtin {
        (
            builtin.specialize_command,
            builtin.user_accounts,
            builtin.auto_logon,
        )
    } else {
        (
            String::new(),
            format!(
                r#"<UserAccounts><LocalAccounts><LocalAccount wcm:action="add"><Password><Value></Value><PlainText>true</PlainText></Password><Description>Local User</Description><DisplayName>{username}</DisplayName><Group>Administrators</Group><Name>{username}</Name></LocalAccount></LocalAccounts></UserAccounts>"#
            ),
            format!(
                r#"<AutoLogon><Password><Value></Value><PlainText>true</PlainText></Password><Enabled>true</Enabled><LogonCount>1</LogonCount><Username>{username}</Username></AutoLogon>"#
            ),
        )
    };
    let specialize_security_ui_command = if options.remove_security_ui
        && matches!(
            options.family,
            WindowsFamily::Windows10 | WindowsFamily::Windows11
        ) {
        lr_core::sec_health_ui::render_specialize_command(3).map_err(|error| error.to_string())?
    } else {
        String::new()
    };
    let specialize_reserved_storage_command = if options.reserved_storage_support.is_some()
        && matches!(
            options.family,
            WindowsFamily::Windows10 | WindowsFamily::Windows11
        ) {
        lr_core::reserved_storage::render_specialize_command(4)
            .map_err(|error| error.to_string())?
    } else {
        String::new()
    };
    let specialize_curated_appx_command = if options.remove_uwp_apps
        && matches!(
            options.family,
            WindowsFamily::Windows10 | WindowsFamily::Windows11
        ) {
        lr_core::offline_appx::render_curated_specialize_command(6)
            .map_err(|error| error.to_string())?
    } else {
        String::new()
    };

    // Optional: a value that cannot be rendered only loses the static IP migration.
    let static_network_components = match options.static_network {
        Some(network) => match network.render_specialize_components(architecture) {
            Ok(components) => components,
            Err(error) => {
                log::warn!(
                    "[STATIC NETWORK] 固定 IP 设置无法写入无人值守文件，已跳过（新系统自动获取地址）: {error:#}"
                );
                String::new()
            }
        },
        None => String::new(),
    };

    Ok(format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
    <settings pass="windowsPE">
        <component name="Microsoft-Windows-Setup" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <UserData><ProductKey><WillShowUI>OnError</WillShowUI></ProductKey><AcceptEula>true</AcceptEula></UserData>
        </component>
    </settings>
    <settings pass="specialize">
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS"><ComputerName>*</ComputerName></component>
        <component name="Microsoft-Windows-Deployment" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
            <RunSynchronous>{deploy_specialize_command}{specialize_account_command}{specialize_security_ui_command}{specialize_reserved_storage_command}{specialize_curated_appx_command}</RunSynchronous>
        </component>{static_network_components}
    </settings>
    <settings pass="oobeSystem">
{international_component}
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{architecture}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
{time_zone}
            {oobe}
            {user_accounts}
            {auto_logon}
            <FirstLogonCommands>{first_logon_commands}
            </FirstLogonCommands>
        </component>
    </settings>
</unattend>"#
    ))
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Builds a non-zero replacement ID from injected entropy for deterministic tests.
pub const fn replacement_mbr_signature(entropy: u32) -> u32 {
    entropy | 0x1000_0000
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionIdentity<'a> {
    pub letter: &'a str,
    pub disk_number: Option<u32>,
}

/// Selects every other lettered partition on the target MBR disk for best-effort
/// active-flag clearing through the shared WinAPI storage boundary.
pub fn sibling_inactive_letters(
    target_letter: &str,
    partitions: &[PartitionIdentity<'_>],
) -> Vec<String> {
    let target = normalize_letter(target_letter);
    let Some(target_disk) = partitions
        .iter()
        .find(|partition| normalize_letter(partition.letter).eq_ignore_ascii_case(&target))
        .and_then(|partition| partition.disk_number)
    else {
        return Vec::new();
    };
    partitions
        .iter()
        .filter_map(|partition| {
            let letter = normalize_letter(partition.letter);
            (partition.disk_number == Some(target_disk)
                && !letter.is_empty()
                && !letter.eq_ignore_ascii_case(&target))
            .then_some(letter)
        })
        .collect()
}

fn normalize_letter(value: &str) -> String {
    value
        .trim()
        .trim_end_matches(['\\', '/', ':'])
        .to_ascii_uppercase()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatCompatibilityPlan {
    pub drive: String,
    pub volume_label: String,
}

/// Validates the drive and optional volume label before the WinAPI formatting call.
pub fn build_format_plan(
    drive: &str,
    volume_label: Option<&str>,
) -> Result<FormatCompatibilityPlan, FormatCommandError> {
    let label = volume_label.filter(|label| !label.trim().is_empty());
    let validated = FormatCommandSpec::new(drive, "NTFS", label)?;
    Ok(FormatCompatibilityPlan {
        drive: validated.drive().to_string(),
        volume_label: validated.volume_label().unwrap_or_default().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_family_preserves_driver_matrix() {
        assert_eq!(classify_windows_version(5, 1, 2600), WindowsFamily::Xp);
        assert_eq!(
            classify_windows_version(6, 1, 7601),
            WindowsFamily::Windows7
        );
        assert_eq!(
            classify_windows_version(6, 3, 9600),
            WindowsFamily::Windows8
        );
        assert_eq!(
            classify_windows_version(10, 0, 19045),
            WindowsFamily::Windows10
        );
        assert_eq!(
            classify_windows_version(10, 0, 22621),
            WindowsFamily::Windows11
        );
        assert_eq!(
            user_driver_source(Path::new("bin/drivers"), WindowsFamily::Windows11),
            Some(PathBuf::from("bin/drivers/win11"))
        );
        assert_eq!(
            user_driver_source(Path::new("bin/drivers"), WindowsFamily::Xp),
            None
        );
    }

    #[test]
    fn unattend_carries_static_ipv4_settings_into_specialize() {
        use lr_core::static_network::{
            Ipv4Cidr, MacAddress, StaticIpv4Interface, StaticNetworkConfig,
        };
        let network = StaticNetworkConfig {
            interfaces: vec![StaticIpv4Interface {
                mac: MacAddress([0x00, 0x15, 0x5d, 0x02, 0x16, 0x00]),
                addresses: vec![Ipv4Cidr::parse("192.168.110.10/24").unwrap()],
                gateways: vec!["192.168.110.1".parse().unwrap()],
                dns_servers: vec!["202.102.24.68".parse().unwrap()],
            }],
        };
        let xml = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::Amd64,
            family: WindowsFamily::Windows11,
            username: Some("User"),
            builtin_administrator: None,
            temporary_oobe_account_name: None,
            remove_uwp_apps: false,
            run_deploy_script: false,
            remove_security_ui: false,
            reserved_storage_support: None,
            international: None,
            static_network: Some(&network),
        })
        .unwrap();
        let specialize = xml.find(r#"<settings pass="specialize">"#).unwrap();
        let oobe = xml.find(r#"<settings pass="oobeSystem">"#).unwrap();
        let tcpip = xml.find("Microsoft-Windows-TCPIP").unwrap();
        let dns = xml.find("Microsoft-Windows-DNS-Client").unwrap();
        assert!(specialize < tcpip && tcpip < dns && dns < oobe);
        assert_eq!(
            xml.matches("<Identifier>00-15-5D-02-16-00</Identifier>")
                .count(),
            2
        );
    }

    #[test]
    fn unattend_varies_oobe_and_accepts_valid_username() {
        let win7 = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::Amd64,
            family: WindowsFamily::Windows7,
            username: Some("A-B_User"),
            builtin_administrator: None,
            temporary_oobe_account_name: None,
            remove_uwp_apps: true,
            run_deploy_script: false,
            remove_security_ui: false,
            reserved_storage_support: None,
            international: None,
            static_network: None,
        })
        .unwrap();
        assert!(win7.contains("processorArchitecture=\"amd64\""));
        assert!(win7.contains("A-B_User"));
        assert!(!win7.contains("HideOnlineAccountScreens"));

        let international = OfflineInternationalSettings {
            ui_language: "zh-CN".to_string(),
            system_locale: "zh-CN".to_string(),
            user_locale: "zh-CN".to_string(),
            input_locale: "0804:00000804".to_string(),
            time_zone: "China Standard Time".to_string(),
        };
        let win11 = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::X86,
            family: WindowsFamily::Windows11,
            username: None,
            builtin_administrator: None,
            temporary_oobe_account_name: None,
            remove_uwp_apps: true,
            run_deploy_script: false,
            remove_security_ui: true,
            reserved_storage_support: lr_core::reserved_storage::SupportedTargetVersion::new(
                10, 0, 22_621,
            ),
            international: Some(&international),
            static_network: None,
        })
        .unwrap();
        assert!(win11.contains("HideOnlineAccountScreens"));
        assert!(!win11.contains("<Order>2</Order>"));
        assert!(win11.contains(lr_core::first_logon::LAUNCHER_FILE_NAME));
        assert!(!win11.contains(lr_core::first_logon::SCRIPT_FILE_NAME));
        assert!(win11.contains("cmd.exe /d /c %SystemDrive%"));
        assert!(win11.contains("<UILanguage>zh-CN</UILanguage>"));
        assert!(win11.contains("<InputLocale>0804:00000804</InputLocale>"));
        assert!(win11.contains("<TimeZone>China Standard Time</TimeZone>"));
        assert!(!win11.contains("HideLocalAccountScreen"));
        assert!(win11.contains("--internal-online-task security-ui"));
        assert!(win11.contains("<Order>3</Order>"));
        assert!(win11.contains("--internal-online-task reserved-storage"));
        assert!(win11.contains("<Order>4</Order>"));
        assert!(win11.contains("--internal-online-task preinstalled-apps"));
        assert!(win11.contains("<Order>6</Order>"));
        let order3 = win11.find("<Order>3</Order>").unwrap();
        let order4 = win11.find("<Order>4</Order>").unwrap();
        let order6 = win11.find("<Order>6</Order>").unwrap();
        assert!(order3 < order4 && order4 < order6);
    }

    #[test]
    fn unattended_rendering_rejects_windows_owned_account_names() {
        let international = OfflineInternationalSettings {
            ui_language: "zh-CN".to_string(),
            system_locale: "zh-CN".to_string(),
            user_locale: "zh-CN".to_string(),
            input_locale: "0804:00000804".to_string(),
            time_zone: "China Standard Time".to_string(),
        };
        for username in ["SYSTEM", "TrustedInstaller", "UMFD-0"] {
            let result = render_default_unattend(&DefaultUnattendOptions {
                architecture: UnattendArchitecture::Amd64,
                family: WindowsFamily::Windows11,
                username: Some(username),
                builtin_administrator: None,
                temporary_oobe_account_name: None,
                remove_uwp_apps: false,
                run_deploy_script: false,
                remove_security_ui: false,
                reserved_storage_support: None,
                international: Some(&international),
                static_network: None,
            });
            assert!(result.is_err(), "{username}");
        }
    }

    #[test]
    fn windows_11_unattend_omits_unavailable_international_settings() {
        let xml = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::Amd64,
            family: WindowsFamily::Windows11,
            username: None,
            builtin_administrator: None,
            temporary_oobe_account_name: None,
            remove_uwp_apps: false,
            run_deploy_script: false,
            remove_security_ui: false,
            reserved_storage_support: None,
            international: None,
            static_network: None,
        })
        .unwrap();
        assert!(!xml.contains("Microsoft-Windows-International-Core"));
        assert!(!xml.contains("<TimeZone>"));
        assert!(xml.contains("HideOnlineAccountScreens"));
        let arm64 = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::Arm64,
            family: WindowsFamily::Windows11,
            username: None,
            builtin_administrator: None,
            temporary_oobe_account_name: None,
            remove_uwp_apps: false,
            run_deploy_script: false,
            remove_security_ui: false,
            reserved_storage_support: None,
            international: None,
            static_network: None,
        })
        .unwrap();
        assert!(arm64.contains("processorArchitecture=\"arm64\""));
    }

    #[test]
    fn builtin_administrator_uses_temporary_oobe_account_and_defers_rid_500() {
        let international = OfflineInternationalSettings {
            ui_language: "en-US".to_string(),
            system_locale: "en-US".to_string(),
            user_locale: "en-US".to_string(),
            input_locale: "0409:00000409".to_string(),
            time_zone: "Pacific Standard Time".to_string(),
        };
        let builtin = BuiltInAdministratorOptions {
            enabled: true,
            account_name: "RecoveryAdmin".to_string(),
            password: "temporary-secret".into(),
            // Legacy preferences may still contain false. Rendering must force exactly one first
            // logon so Windows 10/11 does not reopen OOBE account creation.
            auto_logon: false,
        };
        let temporary_oobe_account = lr_core::unattend_account::temporary_oobe_account_name(
            "0123456789abcdef0123456789abcdef",
        )
        .unwrap();
        let xml = render_default_unattend(&DefaultUnattendOptions {
            architecture: UnattendArchitecture::Amd64,
            family: WindowsFamily::Windows11,
            username: None,
            builtin_administrator: Some(&builtin),
            temporary_oobe_account_name: Some(&temporary_oobe_account),
            remove_uwp_apps: false,
            run_deploy_script: false,
            remove_security_ui: true,
            reserved_storage_support: lr_core::reserved_storage::SupportedTargetVersion::new(
                10, 0, 22_621,
            ),
            international: Some(&international),
            static_network: None,
        })
        .unwrap();

        assert!(xml.contains("<AdministratorPassword>"));
        assert!(xml.contains("<Value>temporary-secret</Value>"));
        assert!(xml.contains("<Username>LrOOBE-0123456789ab</Username>"));
        assert!(xml.contains("<Name>LrOOBE-0123456789ab</Name>"));
        assert!(xml.contains("<LogonCount>1</LogonCount>"));
        assert!(!xml.contains("--internal-prepare-local-rid 500"));
        assert!(!xml.contains("Win32_UserAccount"));
        assert!(xml.contains("--internal-online-task security-ui"));
        assert!(xml.contains(lr_core::first_logon::LAUNCHER_FILE_NAME));
        assert!(!xml.contains(lr_core::first_logon::SCRIPT_FILE_NAME));
        assert!(xml.contains("<Order>3</Order>"));
        assert!(xml.contains("--internal-online-task reserved-storage"));
        assert!(xml.contains("<Order>4</Order>"));
        assert!(xml.contains("<LocalAccounts>"));
        assert_eq!(xml.matches("<LocalAccount wcm:action=\"add\">").count(), 1);

        let document = roxmltree::Document::parse(&xml).unwrap();
        let paths = document
            .descendants()
            .filter(|node| node.tag_name().name() == "Path")
            .map(|node| node.text().unwrap())
            .collect::<Vec<_>>();
        assert!(!paths.is_empty());
        assert!(paths.iter().all(|path| {
            path.encode_utf16().count() <= lr_core::unattend_command::RUN_SYNCHRONOUS_PATH_MAX_UTF16
        }));
        let secret_path = paths
            .iter()
            .find(|path| path.contains(lr_core::first_logon::ACCOUNT_HELPER_FILE_NAME))
            .unwrap();
        assert!(secret_path.contains("--internal-store-builtin-administrator-secret"));
        assert!(!secret_path.contains("temporary-secret"));
        let first_logon_commands = document
            .descendants()
            .filter(|node| node.tag_name().name() == "FirstLogonCommands")
            .flat_map(|node| node.children())
            .filter(|node| node.tag_name().name() == "SynchronousCommand")
            .count();
        assert_eq!(first_logon_commands, 1);
    }

    #[test]
    fn mbr_signature_is_changed_only_when_exactly_zero() {
        assert_eq!(replacement_mbr_signature(0), 0x1000_0000);
        assert_eq!(replacement_mbr_signature(0x0234_5678), 0x1234_5678);
    }

    #[test]
    fn active_cleanup_is_limited_to_siblings_on_target_disk() {
        let partitions = [
            PartitionIdentity {
                letter: "C:",
                disk_number: Some(0),
            },
            PartitionIdentity {
                letter: "W:\\",
                disk_number: Some(0),
            },
            PartitionIdentity {
                letter: "D:",
                disk_number: Some(1),
            },
        ];
        let letters = sibling_inactive_letters("W:", &partitions);
        assert_eq!(letters, ["C"]);
    }

    #[test]
    fn format_plan_validates_the_typed_winapi_request() {
        let plan = build_format_plan("e:\\", Some("Windows 11")).unwrap();
        assert_eq!(plan.drive, "E:");
        assert_eq!(plan.volume_label, "Windows 11");
    }
}
