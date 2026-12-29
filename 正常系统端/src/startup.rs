//! Argument routing, startup prerequisites, concurrent inventory and native prompts.
use crate::{core, native_ui, utils, PreloadedConfig};
use std::sync::{mpsc::Receiver, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StartupRoute {
    Gui,
    PublicCli,
    InternalCompatibilityCli,
    InternalNativeHelper,
    RejectedLegacyCli,
    UnsupportedArguments,
}

pub(super) fn classify_startup_route(args: &[String]) -> StartupRoute {
    let Some(first) = args.get(1).map(String::as_str) else {
        return StartupRoute::Gui;
    };
    #[cfg(feature = "non-elevated-tests")]
    if first == "--ui-personal-restore-progress-preview" && args.len() == 2 {
        return StartupRoute::InternalNativeHelper;
    }
    #[cfg(feature = "non-elevated-tests")]
    if matches!(
        first,
        "--ui-preview"
            | "--ui-error-preview"
            | "--ui-progress-preview"
            | "--ui-pe-maintenance-preview"
            | "--ui-about-preview"
    ) {
        return StartupRoute::Gui;
    }
    if matches!(
        first,
        "help" | "--help" | "-h" | "install" | "backup" | "config" | "inspect" | "update" | "tool"
    ) || first.eq_ignore_ascii_case("--install")
        || first.eq_ignore_ascii_case("/INSTALL")
    {
        return StartupRoute::PublicCli;
    }
    if is_restore_windows_update_arg(first) && args.len() == 2 {
        return StartupRoute::InternalCompatibilityCli;
    }
    if first == "--internal-prepare-local-rid" && args.len() == 4 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-store-builtin-administrator-secret" && args.len() == 2 {
        return StartupRoute::InternalNativeHelper;
    }
    if matches!(
        first,
        "--internal-begin-builtin-administrator-transition"
            | "--internal-finish-builtin-administrator-transition"
            | "--internal-retire-builtin-administrator-transition"
    ) && args.len() == 4
    {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-begin-builtin-administrator-transition-with-personal-restore"
        && args.len() == 5
    {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-delete-temporary-oobe-account" && args.len() == 3 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-cleanup-disabled-defaultuser0" && args.len() == 2 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-restore-personal-files" && args.len() == 3 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-restore-personal-files-at-shell" && args.len() == 3 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-personal-restore-progress-shell" && args.len() == 3 {
        return StartupRoute::InternalNativeHelper;
    }
    if matches!(
        first,
        "--internal-activate-personal-restore-shell-gate"
            | "--internal-begin-personal-restore-second-logon"
            | "--internal-restore-personal-files-before-shell"
            | "--internal-rearm-personal-restore-before-shell"
    ) && args.len() == 3
    {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-restore-personal-files-after-shell" && args.len() == 4 {
        return StartupRoute::InternalNativeHelper;
    }
    if first == "--internal-register-personal-files-at-shell" && args.len() == 4 {
        return StartupRoute::InternalNativeHelper;
    }
    if (first.eq_ignore_ascii_case("/PEINSTALL")
        || first.eq_ignore_ascii_case("--pe-install")
        || first.eq_ignore_ascii_case("/PEBACKUP")
        || first.eq_ignore_ascii_case("--pe-backup"))
        && args.len() == 2
    {
        return StartupRoute::RejectedLegacyCli;
    }
    StartupRoute::UnsupportedArguments
}

pub(super) const fn should_request_gui_elevation(
    route: StartupRoute,
    already_admin: bool,
    non_elevated_test_build: bool,
) -> bool {
    matches!(route, StartupRoute::Gui) && !already_admin && !non_elevated_test_build
}

/// 预加载所有配置和系统信息
pub(super) fn start_pca_firmware_probe() -> Receiver<lr_core::boot_pca::FirmwarePcaInfo> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let firmware = lr_core::boot_pca::inspect_firmware_pca();
        crate::diagnostics::firmware(&firmware);
        let _ = sender.send(firmware);
    });
    receiver
}

pub(super) fn preload_all_config(
    app_config: core::app_config::AppConfig,
    pca_firmware_receiver: Receiver<lr_core::boot_pca::FirmwarePcaInfo>,
) -> PreloadedConfig {
    use std::time::Instant;

    // 窗口显示前并行读取分区、系统和硬件信息。硬件页首次出现时必须已经
    // 有确定的成功或失败状态，不能要求用户再点击一次“刷新”才开始读取。

    let start = Instant::now();
    let partitions_handle = std::thread::spawn(core::disk::DiskManager::get_install_partitions);
    let system_info_handle = std::thread::spawn(|| core::system_info::SystemInfo::collect().ok());
    let hardware_info_handle =
        std::thread::spawn(|| core::hardware_info::HardwareInfo::collect().ok());
    let partitions = partitions_handle.join().ok().and_then(Result::ok);
    let system_info = system_info_handle.join().ok().flatten();
    let hardware_info = hardware_info_handle.join().ok().flatten();
    if app_config.log_enabled {
        crate::diagnostics::log_inventory(
            system_info.as_ref(),
            hardware_info.as_ref(),
            partitions.as_deref(),
        );
        log::info!(
            "event=runtime.preloaded elapsed_ms={}",
            start.elapsed().as_millis()
        );
    }
    let partitions = partitions.unwrap_or_default();

    PreloadedConfig {
        app_config,
        // 网络目录由原生窗口在创建后异步加载。这样超时/错误能够回到页面，且不会
        // 留下一个主线程已经放弃接收、但仍在后台运行的预加载线程。
        remote_config: None,
        system_info,
        hardware_info,
        partitions,
        pca_firmware_receiver: Mutex::new(Some(pca_firmware_receiver)),
    }
}

/// 检查程序依赖文件完整性
/// 返回 Ok(()) 表示所有文件存在，Err(Vec<String>) 包含缺失的文件列表
pub(super) fn check_dependencies() -> Result<(), Vec<String>> {
    let exe_dir = utils::path::get_exe_dir();

    // 必需的依赖文件列表
    let required_files = [
        // bin 目录 - 核心工具
        "bin/bcdedit.exe",
        "bin/bcdboot.exe",
        "bin/bootsect.exe",
        "bin/aria2c.exe",
        "bin/ghost/ghost64.exe",
    ];

    let mut missing_files = Vec::new();

    for file in &required_files {
        let file_path = exe_dir.join(file);
        if !file_path.exists() {
            log::warn!("event=runtime.dependency_missing file={}", file);
            missing_files.push(file.to_string());
        }
    }

    if missing_files.is_empty() {
        Ok(())
    } else {
        Err(missing_files)
    }
}

/// 检查系统核心组件完整性（用于检测极限精简系统）
/// 返回 Ok(()) 表示所有组件存在，Err(Vec<String>) 包含缺失的组件列表
pub(super) fn check_system_components() -> Result<(), Vec<String>> {
    let system32_path = match lr_core::windows_compat::system_directory() {
        Ok(path) => path,
        Err(error) => {
            return Err(vec![format!("无法通过 Windows API 定位系统目录 - {error}")]);
        }
    };

    // 必需的系统组件列表
    // 注：WIM 处理已改用内置的 libwim-15.dll，不再依赖系统 wimgapi.dll
    let required_components = [("advapi32.dll", "高级 Windows API 库")];

    let mut missing_components = Vec::new();

    for (file, description) in &required_components {
        let file_path = system32_path.join(file);
        if !file_path.exists() {
            log::warn!("event=runtime.component_missing file={}", file);
            missing_components.push(format!("{} - {}", file, description));
        }
    }

    if missing_components.is_empty() {
        Ok(())
    } else {
        Err(missing_components)
    }
}

fn is_restore_windows_update_arg(value: &str) -> bool {
    value.eq_ignore_ascii_case("--restore-windows-update")
        || value.eq_ignore_ascii_case("/RESTORE-WINDOWS-UPDATE")
}

/// Parse the fixed, parameterless Windows Update restore maintenance command.
/// Other application arguments retain their existing behavior, but once this command is present
/// it must be the only argument so a caller cannot accidentally combine restoration with install.
pub(super) fn parse_restore_windows_update_cli(args: &[String]) -> anyhow::Result<bool> {
    let matches = args
        .iter()
        .skip(1)
        .filter(|arg| is_restore_windows_update_arg(arg))
        .count();
    if matches == 0 {
        return Ok(false);
    }
    if matches != 1 || args.len() != 2 {
        anyhow::bail!(
            "--restore-windows-update is parameterless and cannot be combined with other commands"
        );
    }
    Ok(true)
}

pub(super) fn run_restore_windows_update_cli() -> anyhow::Result<()> {
    let report = core::cli_update::restore_current_windows_update()?;
    if !report.warnings.is_empty() || !report.missing_services.is_empty() {
        log::error!(
            "[UPDATE_RESTORE] compatibility_exit=partial restored={} missing_services={} warning_count={}",
            report.applied_values,
            report.missing_services.len(),
            report.warnings.len()
        );
        anyhow::bail!("Windows Update restore completed only partially");
    }
    Ok(())
}

/// 检测UEFI模式（使用 Windows API）
fn detect_uefi_mode() -> anyhow::Result<bool> {
    match lr_core::windows_firmware::detect_firmware_type()? {
        lr_core::windows_firmware::FirmwareType::Uefi => Ok(true),
        lr_core::windows_firmware::FirmwareType::Bios => Ok(false),
    }
}

/// 生成无人值守XML (PE版本)
fn generate_unattend_xml_pe(
    target_partition: &str,
    config: &core::install_config::InstallConfig,
) -> anyhow::Result<()> {
    use crate::core::system_utils::{get_file_version, get_system_architecture};
    use anyhow::Context;
    use std::path::Path;

    let username = if config.custom_username.is_empty() {
        "User"
    } else {
        &config.custom_username
    };
    let username = escape_xml_text(username);
    let temporary_oobe_account = config
        .builtin_administrator
        .enabled
        .then(|| lr_core::unattend_account::temporary_oobe_account_name(&config.session_id))
        .transpose()
        .map_err(|error| anyhow::anyhow!("无法生成临时 OOBE 账户: {error}"))?;
    let builtin = lr_core::unattend_account::render_builtin_administrator_unattend(
        &config.builtin_administrator,
        1,
        temporary_oobe_account.as_deref().unwrap_or_default(),
    )
    .map_err(|error| anyhow::anyhow!("内置 Administrator 配置无效: {error}"))?;
    let (specialize_settings, user_accounts, auto_logon) = if let Some(builtin) = builtin {
        let specialize_settings = if builtin.specialize_command.is_empty() {
            String::new()
        } else {
            format!(
                r#"    <settings pass="specialize">
        <component name="Microsoft-Windows-Deployment" processorArchitecture="{{arch}}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <RunSynchronous>{}</RunSynchronous>
        </component>
    </settings>
"#,
                builtin.specialize_command
            )
        };
        (
            specialize_settings,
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

    // 检测目标系统架构
    let arch = get_system_architecture(target_partition);
    let arch_str = arch.as_unattend_str();

    // 通过 ntdll.dll 文件版本检测目标系统版本
    let ntdll_path = Path::new(target_partition)
        .join("Windows")
        .join("System32")
        .join("ntdll.dll");
    let (is_win7, is_win8) = match get_file_version(&ntdll_path) {
        Some((major, minor, _, _)) => {
            let is_win7 = major == 6 && minor == 1;
            let is_win8 = major == 6 && (minor == 2 || minor == 3);
            (is_win7, is_win8)
        }
        None => (false, false),
    };

    let international = if is_win7 || is_win8 {
        None
    } else {
        Some(
            lr_core::offline_international::read_offline_international_settings(target_partition)
                .context("读取目标系统国际化设置失败")?,
        )
    };

    // 根据系统版本生成不同的OOBE配置
    // Win7: 移除HideOEMRegistrationScreen（家庭版不支持）
    let oobe_section = if is_win7 {
        r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>"#
    } else if is_win8 {
        r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideLocalAccountScreen>true</HideLocalAccountScreen>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>"#
    } else {
        r#"<OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
                <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
                <ProtectYourPC>3</ProtectYourPC>
            </OOBE>"#
    };

    let (international_component, time_zone) = if let Some(settings) = international.as_ref() {
        let input_locale = escape_xml_text(&settings.input_locale);
        let system_locale = escape_xml_text(&settings.system_locale);
        let ui_language = escape_xml_text(&settings.ui_language);
        let user_locale = escape_xml_text(&settings.user_locale);
        let time_zone = escape_xml_text(&settings.time_zone);
        (
            format!(
                r#"        <component name="Microsoft-Windows-International-Core" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <InputLocale>{input_locale}</InputLocale>
            <SystemLocale>{system_locale}</SystemLocale>
            <UILanguage>{ui_language}</UILanguage>
            <UserLocale>{user_locale}</UserLocale>
        </component>
"#,
                arch = arch_str,
            ),
            format!("            <TimeZone>{time_zone}</TimeZone>\n"),
        )
    } else {
        (String::new(), String::new())
    };

    let xml_content = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
    <settings pass="windowsPE">
        <component name="Microsoft-Windows-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
            <UserData>
                <ProductKey>
                    <WillShowUI>OnError</WillShowUI>
                </ProductKey>
                <AcceptEula>true</AcceptEula>
            </UserData>
        </component>
    </settings>
{specialize_settings}
    <settings pass="oobeSystem">
{international_component}
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
{time_zone}
            {oobe}
            {user_accounts}
            {auto_logon}
        </component>
    </settings>
</unattend>"#,
        arch = arch_str,
        international_component = international_component,
        time_zone = time_zone,
        oobe = oobe_section,
        specialize_settings = specialize_settings.replace("{arch}", arch_str),
        user_accounts = user_accounts,
        auto_logon = auto_logon
    );

    let panther_dir = format!("{}\\Windows\\Panther", target_partition);
    std::fs::create_dir_all(&panther_dir)?;

    let unattend_path = format!("{}\\unattend.xml", panther_dir);
    std::fs::write(&unattend_path, &xml_content)?;

    Ok(())
}

fn escape_xml_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Licence notices of customised builds, shown with the same dialog UI as the main window.
#[cfg(windows)]
pub(super) fn branding_startup_gate() -> bool {
    use lr_core::branding::{Edition, EDITION};
    let product = crate::build_info::product_name();
    if EDITION == Edition::Personal {
        let _ = native_ui::welcome::show_startup_message(
            &product,
            &crate::tr!("本软件免费，仅供个人使用"),
            &crate::tr!("本软件为免费软件，仅供个人使用，严禁用于任何商业用途。\r\n严禁倒卖、出租或捆绑销售；如果你是花钱买到的，请立即退款并举报卖家。"),
        );
    }
    if !lr_core::branding::password_required() {
        return true;
    }
    for attempt in 0..5 {
        let message = if attempt == 0 {
            crate::tr!("这个版本需要使用密码，请输入后继续。")
        } else {
            crate::tr!("密码不正确，请重新输入。")
        };
        match native_ui::welcome::show_password_prompt(
            &product,
            &crate::tr!("请输入使用密码"),
            &message,
        ) {
            Some(input) if lr_core::branding::password_matches(&input) => return true,
            Some(_) => continue,
            None => return false,
        }
    }
    false
}

/// 显示错误消息框
pub(super) fn show_error_message(message: &str) {
    // 与程序其它窗口一样跟随系统深浅色；对话框创建失败时才退回系统消息框。
    #[cfg(windows)]
    if native_ui::welcome::show_startup_message(
        "LetRecovery",
        &crate::tr!("LetRecovery 无法启动"),
        message,
    ) {
        return;
    }
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::null_mut;

        let wide_message: Vec<u16> = OsStr::new(message)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let wide_title: Vec<u16> = OsStr::new("LetRecovery 错误")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            #[link(name = "user32")]
            extern "system" {
                fn MessageBoxW(
                    hwnd: *mut std::ffi::c_void,
                    text: *const u16,
                    caption: *const u16,
                    utype: u32,
                ) -> i32;
            }
            MessageBoxW(null_mut(), wide_message.as_ptr(), wide_title.as_ptr(), 0x10);
            // MB_ICONERROR
        }
    }

    #[cfg(not(windows))]
    {
        log::error!("错误: {}", message);
    }
}

/// 显示成功消息框
fn show_success_message(message: &str) {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::null_mut;

        let wide_message: Vec<u16> = OsStr::new(message)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let wide_title: Vec<u16> = OsStr::new("LetRecovery")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            #[link(name = "user32")]
            extern "system" {
                fn MessageBoxW(
                    hwnd: *mut std::ffi::c_void,
                    text: *const u16,
                    caption: *const u16,
                    utype: u32,
                ) -> i32;
            }
            MessageBoxW(null_mut(), wide_message.as_ptr(), wide_title.as_ptr(), 0x40);
            // MB_ICONINFORMATION
        }
    }

    #[cfg(not(windows))]
    {
        log::info!("成功: {}", message);
    }
}
