/// 生成无人值守XML
///
/// 包含完整的无人值守配置，并根据目标系统版本自动适配：
/// - Windows 10/11: 完整的 OOBE 跳过设置
/// - Windows 7/8/8.1: 兼容的简化配置
///
/// 同时自动检测目标系统架构（x86/amd64/arm64）
///
/// 配置内容包括：
/// - windowsPE pass: 基本设置
/// - specialize pass: 部署脚本执行
/// - oobeSystem pass: OOBE设置、用户账户、首次登录命令
///
/// 应用用户自定义的无人值守文件：复制到目标系统的 Panther 与 Sysprep 目录
pub(crate) fn apply_custom_unattend(target_partition: &str, src: &str) -> anyhow::Result<()> {
    let content = std::fs::read(src)
        .map_err(|e| anyhow::anyhow!("读取自定义无人值守文件失败 {}: {}", src, e))?;

    let panther_dir = format!("{}\\Windows\\Panther", target_partition);
    std::fs::create_dir_all(&panther_dir)?;
    std::fs::write(format!("{}\\unattend.xml", panther_dir), &content)?;

    let sysprep_dir = format!("{}\\Windows\\System32\\Sysprep", target_partition);
    if std::path::Path::new(&sysprep_dir).exists() {
        let _ = std::fs::write(format!("{}\\unattend.xml", sysprep_dir), &content);
    }
    Ok(())
}

pub(crate) fn generate_unattend_xml(
    target_partition: &str,
    config: &crate::core::config::InstallConfig,
) -> anyhow::Result<()> {
    use crate::core::system_utils::{get_file_version, get_offline_system_architecture};
    use std::path::Path;

    let selected_preinstalled_software = config.selected_preinstalled_software()?;
    let temporary_oobe_account = config
        .builtin_administrator
        .enabled
        .then(|| lr_core::unattend_account::temporary_oobe_account_name(&config.session_id))
        .transpose()
        .map_err(|error| anyhow::anyhow!("无法生成临时 OOBE 账户: {error}"))?;
    lr_core::first_logon::stage_with_software_shutdown_and_personal_restore_and_builtin(
        target_partition,
        &selected_preinstalled_software,
        config.automation_shutdown_on_terminal,
        config
            .preserve_personal_files
            .then_some(config.session_id.as_str()),
        temporary_oobe_account.as_deref().map(|temporary_name| {
            lr_core::first_logon::BuiltinAdministratorTransitionAccounts {
                desired_name: config.builtin_administrator.account_name.as_str(),
                temporary_name,
                password: &config.builtin_administrator.password,
            }
        }),
    )?;
    // Windows Setup can leave a disabled `defaultuser0` account even for an ordinary
    // unattended local-account install. The first-logon finalizer always owns that bounded
    // cleanup, so its native NetAPI/Profile helper must be staged for every install rather
    // than only for personal-file restore or the built-in Administrator transition.
    if let Err(error) = lr_core::first_logon::stage_account_helper(target_partition) {
        if temporary_oobe_account.is_some() || config.preserve_personal_files {
            return Err(error.context("暂存首次登录账户辅助程序失败"));
        }
        log::warn!(
            "[UNATTEND] 首次登录账户辅助程序暂存失败，仅跳过 defaultuser0 清理，安装继续: {error:#}"
        );
    }
    if let Some(ticket) = config.install_report.as_ref() {
        match lr_core::first_logon::stage_install_report(target_partition, ticket) {
            Ok(_) => log::info!("[INSTALL STATS] 已暂存新系统首次登录后的成功上报"),
            Err(error) => log::warn!("[INSTALL STATS] 暂存成功上报失败（不影响安装）: {error:#}"),
        }
    }

    let builtin = lr_core::unattend_account::render_builtin_administrator_unattend(
        &config.builtin_administrator,
        2,
        temporary_oobe_account.as_deref().unwrap_or_default(),
    )
    .map_err(|error| anyhow::anyhow!("内置 Administrator 配置无效: {error}"))?;
    let (mut specialize_account_command, user_accounts, auto_logon) = if let Some(builtin) = builtin
    {
        log::info!(
            "[UNATTEND] 使用内置 RID-500 Administrator，账户名={}，首次自动登录=true（跳过 OOBE），密码=已设置",
            config.builtin_administrator.account_name,
        );
        (
            builtin.specialize_command,
            builtin.user_accounts,
            builtin.auto_logon,
        )
    } else {
        let raw_username = if config.custom_username.is_empty() {
            "User"
        } else {
            &config.custom_username
        };
        lr_core::unattend_account::validate_unattended_local_account_name(raw_username)
            .map_err(|error| anyhow::anyhow!("自定义用户名无效: {error}"))?;
        let username = escape_xml_text(raw_username);
        (
            String::new(),
            format!(
                r#"<UserAccounts>
                <LocalAccounts>
                    <LocalAccount wcm:action="add">
                        <Password><Value></Value><PlainText>true</PlainText></Password>
                        <Description>Local User</Description>
                        <DisplayName>{username}</DisplayName>
                        <Group>Administrators</Group>
                        <Name>{username}</Name>
                    </LocalAccount>
                </LocalAccounts>
            </UserAccounts>"#
            ),
            format!(
                r#"<AutoLogon>
                <Password><Value></Value><PlainText>true</PlainText></Password>
                <Enabled>true</Enabled>
                <LogonCount>1</LogonCount>
                <Username>{username}</Username>
            </AutoLogon>"#
            ),
        )
    };

    // 检测目标系统架构
    let arch = get_offline_system_architecture(Path::new(target_partition));
    let arch_str = arch.as_unattend_str();
    log::info!("[UNATTEND] 检测到目标系统架构: {}", arch_str);

    // 通过 ntdll.dll 文件版本检测目标系统版本
    // Windows 7: 6.1.x, Windows 8: 6.2.x, Windows 8.1: 6.3.x, Windows 10/11: 10.0.x
    let ntdll_path = Path::new(target_partition)
        .join("Windows")
        .join("System32")
        .join("ntdll.dll");
    let (is_win7, is_win8, is_win10_or_11, target_version) = match get_file_version(&ntdll_path) {
        Some((major, minor, build, _)) => {
            log::info!(
                "[UNATTEND] 检测到目标系统版本 (ntdll.dll): {}.{}.{}",
                major,
                minor,
                build
            );

            let is_win7 = major == 6 && minor == 1;
            let is_win8 = major == 6 && (minor == 2 || minor == 3);
            (
                is_win7,
                is_win8,
                major == 10 && minor == 0,
                Some((major, minor, build)),
            )
        }
        None => {
            log::warn!(
                "[UNATTEND] 无法读取 ntdll.dll 版本: {:?}, 默认使用 Win10/11 配置",
                ntdll_path
            );
            (false, false, false, None)
        }
    };

    if config.disable_windows_defender {
        if !is_win10_or_11 {
            log::warn!(
                "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped reason=target_version_unconfirmed; installation continues"
            );
        } else {
            let staged = (|| -> anyhow::Result<(std::path::PathBuf, String)> {
                let path = lr_core::sec_health_ui::stage_online_removal_script(target_partition)?;
                if !lr_core::sec_health_ui::online_script_is_staged(target_partition)? {
                    anyhow::bail!("Windows Security UI removal script readback mismatch");
                }
                Ok((path, lr_core::sec_health_ui::render_specialize_command(3)?))
            })();
            match staged {
                Ok((path, command)) => {
                    specialize_account_command.push_str(&command);
                    log::info!(
                        "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=staged path={:?}",
                        path
                    );
                }
                Err(error) => log::warn!(
                    "[ADVANCED_SEC_HEALTH_UI] phase=online_hook status=skipped detail={error:#}; installation continues"
                ),
            }
        }
    }

    if config.disable_reserved_storage {
        match target_version {
            Some((major, minor, build))
                if lr_core::reserved_storage::is_supported_target_version(
                    major, minor, build,
                ) =>
            {
                match lr_core::reserved_storage::stage_online_disable_script(target_partition) {
                    Ok(path) => match lr_core::reserved_storage::render_specialize_command(4) {
                        Ok(command) => {
                            specialize_account_command.push_str(&command);
                            log::info!(
                                "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=staged build={} path={:?}",
                                build,
                                path
                            );
                        }
                        Err(error) => log::warn!(
                            "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=command_render_failed detail={:?}",
                            error.to_string()
                        ),
                    },
                    Err(error) => log::warn!(
                        "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=script_stage_failed detail={:?}",
                        error.to_string()
                    ),
                }
            }
            Some((major, minor, build)) => log::warn!(
                "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=unsupported_target_version version={}.{}.{} minimum_build=19041",
                major,
                minor,
                build
            ),
            None => log::warn!(
                "[ADVANCED_RESERVED_STORAGE] phase=online_hook status=skipped reason=target_version_unconfirmed"
            ),
        }
    }

    if config.remove_uwp_apps {
        if !is_win10_or_11 {
            let reason = if target_version.is_some() {
                "unsupported_target_version"
            } else {
                "target_version_unconfirmed"
            };
            log::warn!(
                "[ADVANCED_APPX] phase=online_hook status=skipped reason={}",
                reason
            );
        } else {
            let staged = (|| -> anyhow::Result<(std::path::PathBuf, String)> {
                let appx_path =
                    lr_core::offline_appx::stage_curated_online_removal_script(target_partition)?;
                if !lr_core::offline_appx::curated_online_script_is_staged(target_partition)? {
                    anyhow::bail!("preinstalled application removal script readback mismatch");
                }
                Ok((
                    appx_path,
                    lr_core::offline_appx::render_curated_specialize_command(6)?,
                ))
            })();
            match staged {
                Ok((appx_path, command)) => {
                    specialize_account_command.push_str(&command);
                    log::info!(
                        "[ADVANCED_APPX] phase=online_hook status=staged path={:?}",
                        appx_path
                    );
                }
                Err(error) => log::warn!(
                    "[ADVANCED_APPX] phase=online_hook status=skipped detail={error:#}; installation continues"
                ),
            }
        }
    }

    // 构建 FirstLogonCommands
    // Keep script execution and directory cleanup in one staged launcher. The answer-file field
    // only invokes that fixed launcher, avoiding nested `cmd /s /c` quoting differences while the
    // launcher preserves failures and removes staging only after the PowerShell process exits.
    let first_logon_commands = lr_core::first_logon::render_command(1)?;
    // The advanced "run script during deployment" payload is copied to LetRecovery_Scripts before
    // this answer file is generated (see `apply_authenticated_advanced_inputs`).
    let deploy_specialize_command = if std::path::PathBuf::from(format!(
        "{}\\LetRecovery_Scripts\\deploy.bat",
        target_partition.trim_end_matches('\\')
    ))
    .is_file()
    {
        lr_core::unattend_command::render_specialize_run_synchronous_command(
            1,
            r#"cmd /d /c if exist %SystemDrive%\LetRecovery_Scripts\deploy.bat call %SystemDrive%\LetRecovery_Scripts\deploy.bat"#,
            "Run custom deploy script",
        )
        .unwrap_or_else(|error| {
            log::warn!("[UNATTEND] 部署脚本命令生成失败，已跳过: {error:#}");
            String::new()
        })
    } else {
        String::new()
    };

    // 根据系统版本生成不同的 XML 内容
    let xml_content = if is_win7 {
        // Windows 7 专用无人值守配置
        // Win7 不支持: HideOnlineAccountScreens, HideWirelessSetupInOOBE, SkipMachineOOBE, SkipUserOOBE, HideLocalAccountScreen, HideOEMRegistrationScreen(家庭版)
        generate_win7_unattend_xml(
            &deploy_specialize_command,
            &first_logon_commands,
            arch_str,
            &specialize_account_command,
            &user_accounts,
            &auto_logon,
        )
    } else if is_win8 {
        // Windows 8/8.1 无人值守配置
        // Win8 支持部分 Win10 的选项，但不支持所有
        generate_win8_unattend_xml(
            &deploy_specialize_command,
            &first_logon_commands,
            arch_str,
            &specialize_account_command,
            &user_accounts,
            &auto_logon,
        )
    } else {
        // Windows 10/11 无人值守配置（默认）
        let international = read_target_international_settings(target_partition);
        generate_win10_unattend_xml(
            &deploy_specialize_command,
            &first_logon_commands,
            arch_str,
            international.as_ref(),
            &specialize_account_command,
            &user_accounts,
            &auto_logon,
        )
    };

    let panther_dir = format!("{}\\Windows\\Panther", target_partition);
    std::fs::create_dir_all(&panther_dir)?;

    let unattend_path = format!("{}\\unattend.xml", panther_dir);
    std::fs::write(&unattend_path, &xml_content)?;
    log::info!(
        "[UNATTEND] 已写入: {} ({})",
        unattend_path,
        if is_win7 {
            "Win7配置"
        } else if is_win8 {
            "Win8配置"
        } else {
            "Win10/11配置"
        }
    );

    // 同时写入到 Sysprep 目录
    let sysprep_dir = format!("{}\\Windows\\System32\\Sysprep", target_partition);
    if std::path::Path::new(&sysprep_dir).exists() {
        let sysprep_unattend = format!("{}\\unattend.xml", sysprep_dir);
        let _ = std::fs::write(&sysprep_unattend, &xml_content);
        log::info!("[UNATTEND] 已写入: {}", sysprep_unattend);
    }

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

/// Read the applied image's international defaults for the Windows 10/11 answer file. DISM is
/// preferred and the shared offline-registry reader is the fallback. When neither can read the
/// image the International-Core component is omitted: OOBE then asks for region and keyboard
/// instead of the whole installation failing after the image was already applied.
fn read_target_international_settings(
    target_partition: &str,
) -> Option<crate::core::dism_exe::OfflineInternationalSettings> {
    let dism_result = crate::core::dism_exe::DismExe::new()
        .and_then(|dism| dism.get_offline_international_settings(target_partition));
    let settings = match dism_result {
        Ok(settings) => Some(settings),
        Err(dism_error) => {
            log::warn!(
                "[UNATTEND] 无法通过 DISM 读取目标系统国际化设置，改用共享离线注册表读取: {dism_error:#}"
            );
            match lr_core::offline_international::read_offline_international_settings(
                target_partition,
            ) {
                Ok(settings) => Some(crate::core::dism_exe::OfflineInternationalSettings {
                    ui_language: settings.ui_language,
                    system_locale: settings.system_locale,
                    user_locale: settings.user_locale,
                    input_locale: settings.input_locale,
                    time_zone: settings.time_zone,
                }),
                Err(registry_error) => {
                    log::warn!(
                        "[UNATTEND] 目标系统国际化设置不可用，无人值守省略 International-Core（OOBE 将询问区域/键盘），安装继续: {registry_error:#}"
                    );
                    None
                }
            }
        }
    };
    if let Some(international) = settings.as_ref() {
        log::info!(
            "[UNATTEND] 目标系统国际化设置: UI={}, system={}, user={}, input={}, timezone={}",
            international.ui_language,
            international.system_locale,
            international.user_locale,
            international.input_locale,
            international.time_zone
        );
    }
    settings
}

/// Apply the deploy script, first-logon script, registry file and custom files that the normal
/// endpoint staged below `user_drivers\__advanced`. Every item is optional: a failure is logged,
/// returned as a completion warning, and the installation continues.
pub(super) fn apply_authenticated_advanced_inputs(
    target_partition: &str,
    artifacts: &[std::path::PathBuf],
) -> Vec<String> {
    let mut warnings = Vec::new();
    let root = std::path::PathBuf::from(format!("{}\\", target_partition.trim_end_matches('\\')));
    let scripts = root.join("LetRecovery_Scripts");
    let mut registry_files = Vec::new();
    for artifact in artifacts {
        let components = artifact
            .components()
            .filter_map(|component| component.as_os_str().to_str())
            .collect::<Vec<_>>();
        let Some(position) = components.windows(2).position(|pair| {
            pair[0].eq_ignore_ascii_case("user_drivers")
                && pair[1].eq_ignore_ascii_case("__advanced")
        }) else {
            continue;
        };
        let rest = &components[position + 2..];
        if rest.len() < 2 {
            continue;
        }
        let kind = rest[0].to_ascii_lowercase();
        let relative = rest[1..].iter().collect::<std::path::PathBuf>();
        let destination = match kind.as_str() {
            "deploy_script" => scripts.join("deploy.bat"),
            "first_login_script" => scripts.join("firstlogon.bat"),
            "registry_import" => {
                registry_files.push(artifact.clone());
                continue;
            }
            "custom_files" => root.join(&relative),
            _ => continue,
        };
        let result = destination
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::copy(artifact, &destination).map(|_| ()));
        match result {
            Ok(()) => log::info!("[ADVANCED INPUT] {} -> {}", kind, destination.display()),
            Err(error) => {
                log::warn!(
                    "[ADVANCED INPUT] {} 复制失败，已跳过: {} ({error})",
                    kind,
                    destination.display()
                );
                warnings.push(format!("{kind}: {error}"));
            }
        }
    }
    for registry_file in registry_files {
        if let Err(error) = import_registry_file_offline(&root, &registry_file) {
            log::warn!("[ADVANCED INPUT] 注册表导入失败，已跳过: {error:#}");
            warnings.push(format!("registry_import: {error:#}"));
        }
    }
    warnings
}

fn import_registry_file_offline(
    root: &std::path::Path,
    registry_file: &std::path::Path,
) -> anyhow::Result<()> {
    use lr_core::registry::OfflineRegistry;
    let converted =
        lr_core::reg_file::convert_reg_file_for_offline_hives(&std::fs::read(registry_file)?);
    let temporary = root
        .join("LetRecovery_Scripts")
        .join("lr-advanced-registry-import.reg");
    if let Some(parent) = temporary.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&temporary, &converted)?;
    let config = root.join("Windows").join("System32").join("config");
    let hives = [
        ("pc-soft", config.join("SOFTWARE")),
        ("pc-sys", config.join("SYSTEM")),
        (
            "pc-default",
            root.join("Users").join("Default").join("NTUSER.DAT"),
        ),
    ];
    let mut loaded = Vec::new();
    for (name, hive) in &hives {
        match OfflineRegistry::load_hive(name, &hive.to_string_lossy()) {
            Ok(()) => loaded.push(*name),
            Err(error) => log::warn!("[ADVANCED INPUT] 加载离线注册表 {name} 失败: {error:#}"),
        }
    }
    let result = OfflineRegistry::import_reg_file(&temporary.to_string_lossy());
    for name in loaded.into_iter().rev() {
        if let Err(error) = OfflineRegistry::unload_hive(name) {
            log::warn!("[ADVANCED INPUT] 卸载离线注册表 {name} 失败: {error:#}");
        }
    }
    let _ = std::fs::remove_file(&temporary);
    result
}

/// 生成 Windows 7 专用的无人值守配置
///
/// Win7 的 OOBE 配置与 Win10/11 有显著差异：
/// - 不支持 HideOnlineAccountScreens
/// - 不支持 HideWirelessSetupInOOBE
/// - 不支持 SkipMachineOOBE / SkipUserOOBE
/// - 不支持 HideLocalAccountScreen
/// - 不支持 HideOEMRegistrationScreen（家庭版不支持）
/// - 需要设置 NetworkLocation 来跳过网络位置选择
fn generate_win7_unattend_xml(
    deploy_specialize_command: &str,
    first_logon_commands: &str,
    arch: &str,
    specialize_account_command: &str,
    user_accounts: &str,
    auto_logon: &str,
) -> String {
    // Win7 使用最小化的OOBE配置以确保兼容所有版本（包括家庭版）
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
    <settings pass="windowsPE">
        <component name="Microsoft-Windows-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <UserData>
                <ProductKey>
                    <WillShowUI>OnError</WillShowUI>
                </ProductKey>
                <AcceptEula>true</AcceptEula>
            </UserData>
        </component>
    </settings>
    <settings pass="specialize">
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <ComputerName>*</ComputerName>
        </component>
        <component name="Microsoft-Windows-Deployment" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <RunSynchronous>
                {deploy_specialize_command}
                {specialize_account_command}
            </RunSynchronous>
        </component>
    </settings>
    <settings pass="oobeSystem">
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <OOBE>
                <HideEULAPage>true</HideEULAPage>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>
            {user_accounts}
            {auto_logon}
            <FirstLogonCommands>{first_logon_commands}
            </FirstLogonCommands>
        </component>
    </settings>
</unattend>"#,
        arch = arch,
        deploy_specialize_command = deploy_specialize_command,
        first_logon_commands = first_logon_commands,
        specialize_account_command = specialize_account_command,
        user_accounts = user_accounts,
        auto_logon = auto_logon
    )
}

/// 生成 Windows 8/8.1 专用的无人值守配置
///
/// Win8/8.1 支持部分 Win10 的选项：
/// - 支持 HideLocalAccountScreen
/// - 不支持 HideOnlineAccountScreens
/// - 不支持 HideWirelessSetupInOOBE
/// - 不支持 SkipMachineOOBE / SkipUserOOBE
fn generate_win8_unattend_xml(
    deploy_specialize_command: &str,
    first_logon_commands: &str,
    arch: &str,
    specialize_account_command: &str,
    user_accounts: &str,
    auto_logon: &str,
) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
    <settings pass="windowsPE">
        <component name="Microsoft-Windows-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <UserData>
                <ProductKey>
                    <WillShowUI>OnError</WillShowUI>
                </ProductKey>
                <AcceptEula>true</AcceptEula>
            </UserData>
        </component>
    </settings>
    <settings pass="specialize">
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <ComputerName>*</ComputerName>
        </component>
        <component name="Microsoft-Windows-Deployment" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <RunSynchronous>
                {deploy_specialize_command}
                {specialize_account_command}
            </RunSynchronous>
        </component>
    </settings>
    <settings pass="oobeSystem">
        <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideLocalAccountScreen>true</HideLocalAccountScreen>
                <ProtectYourPC>3</ProtectYourPC>
                <NetworkLocation>Home</NetworkLocation>
            </OOBE>
            {user_accounts}
            {auto_logon}
            <FirstLogonCommands>{first_logon_commands}
            </FirstLogonCommands>
        </component>
    </settings>
</unattend>"#,
        arch = arch,
        deploy_specialize_command = deploy_specialize_command,
        first_logon_commands = first_logon_commands,
        specialize_account_command = specialize_account_command,
        user_accounts = user_accounts,
        auto_logon = auto_logon
    )
}

/// 生成 Windows 10/11 无人值守配置
///
/// 通过预置 LocalAccount、目标镜像的完整国际化设置和以下 OOBE 选项跳过账户/隐私等屏幕：
/// - HideOnlineAccountScreens
/// - HideWirelessSetupInOOBE
///
/// 注：SkipMachineOOBE / SkipUserOOBE 已被微软弃用且在 Win11 上不可靠，故不再使用。
pub(super) fn generate_win10_unattend_xml(
    deploy_specialize_command: &str,
    first_logon_commands: &str,
    arch: &str,
    international: Option<&crate::core::dism_exe::OfflineInternationalSettings>,
    specialize_account_command: &str,
    user_accounts: &str,
    auto_logon: &str,
) -> String {
    // Missing international data only means OOBE asks for region/keyboard. It must never turn an
    // already applied installation into a failed one.
    let (international_component, time_zone_element) = match international {
        Some(international) => {
            let ui_language = escape_xml_text(&international.ui_language);
            let system_locale = escape_xml_text(&international.system_locale);
            let user_locale = escape_xml_text(&international.user_locale);
            let input_locale = escape_xml_text(&international.input_locale);
            let time_zone = international.time_zone.trim();
            (
                format!(
                    r#"<component name="Microsoft-Windows-International-Core" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <InputLocale>{input_locale}</InputLocale>
            <SystemLocale>{system_locale}</SystemLocale>
            <UILanguage>{ui_language}</UILanguage>
            <UserLocale>{user_locale}</UserLocale>
        </component>"#
                ),
                if time_zone.is_empty() {
                    String::new()
                } else {
                    format!("<TimeZone>{}</TimeZone>", escape_xml_text(time_zone))
                },
            )
        }
        None => (String::new(), String::new()),
    };
    // Without any command the specialize pass is omitted instead of writing an empty
    // RunSynchronous list.
    let specialize_commands = format!("{deploy_specialize_command}{specialize_account_command}");
    let specialize_settings = if specialize_commands.trim().is_empty() {
        String::new()
    } else {
        format!(
            r#"<settings pass="specialize">
        <component name="Microsoft-Windows-Deployment" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
            <RunSynchronous>{specialize_commands}
            </RunSynchronous>
        </component>
    </settings>"#
        )
    };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
    <settings pass="windowsPE">
        <component name="Microsoft-Windows-Setup" processorArchitecture="{arch}" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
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
            {time_zone_element}
            <OOBE>
                <HideEULAPage>true</HideEULAPage>
                <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>
                <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
                <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
                <ProtectYourPC>3</ProtectYourPC>
            </OOBE>
            {user_accounts}
            {auto_logon}
            <FirstLogonCommands>{first_logon_commands}
            </FirstLogonCommands>
        </component>
    </settings>
</unattend>"#
    )
}
