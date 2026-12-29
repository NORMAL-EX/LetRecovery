#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod build_info;
mod core;
mod diagnostics;
mod download;
mod native_ui;
mod startup;
#[cfg(test)]
mod startup_tests;
mod utils;
mod win7_import_compat;

use startup::*;
use std::sync::Arc;
use std::sync::{mpsc::Receiver, Mutex};

/// 预加载的配置数据
pub struct PreloadedConfig {
    pub app_config: core::app_config::AppConfig,
    pub remote_config: Option<download::server_config::RemoteConfig>,
    pub system_info: Option<core::system_info::SystemInfo>,
    pub hardware_info: Option<core::hardware_info::HardwareInfo>,
    pub partitions: Vec<core::disk::Partition>,
    /// PCA firmware probing starts alongside the other startup preloads. The native window takes
    /// this receiver after its HWND exists and forwards the already-running result into the normal
    /// message path without delaying first presentation.
    pub pca_firmware_receiver: Mutex<Option<Receiver<lr_core::boot_pca::FirmwarePcaInfo>>>,
}

fn main() -> anyhow::Result<()> {
    // Route arguments before loading configuration, initializing logging, or entering any GUI
    // elevation path. CLI and internal compatibility routes never self-elevate.
    let args: Vec<String> = std::env::args().collect();
    let startup_route = classify_startup_route(&args);
    if startup_route == StartupRoute::InternalNativeHelper {
        let required_specialize_account_prepare = matches!(
            args.get(1).map(String::as_str),
            Some("--internal-prepare-local-rid")
                | Some("--internal-store-builtin-administrator-secret")
        );
        #[cfg(feature = "non-elevated-tests")]
        let personal_restore_progress_preview =
            args.get(1).map(String::as_str) == Some("--ui-personal-restore-progress-preview");
        #[cfg(not(feature = "non-elevated-tests"))]
        let personal_restore_progress_preview = false;
        let result = if personal_restore_progress_preview {
            lr_core::first_logon::run_personal_restore_progress_preview()
        } else if args.get(1).map(String::as_str)
            == Some("--internal-store-builtin-administrator-secret")
        {
            lr_core::first_logon::protect_staged_builtin_administrator_secret()
        } else if args.get(1).map(String::as_str)
            == Some("--internal-personal-restore-progress-shell")
        {
            match args.get(2) {
                Some(session_id) => {
                    lr_core::first_logon::run_personal_restore_progress_shell(session_id)
                }
                None => Err(anyhow::anyhow!(
                    "missing personal-file progress Shell session id"
                )),
            }
        } else if matches!(
            args.get(1).map(String::as_str),
            Some("--internal-activate-personal-restore-shell-gate")
                | Some("--internal-begin-personal-restore-second-logon")
                | Some("--internal-rearm-personal-restore-before-shell")
        ) {
            match args.get(2) {
                Some(session_id) => match args.get(1).map(String::as_str) {
                    Some("--internal-activate-personal-restore-shell-gate") => {
                        lr_core::first_logon::activate_personal_restore_shell_gate(session_id)
                    }
                    Some("--internal-begin-personal-restore-second-logon") => {
                        lr_core::first_logon::begin_personal_restore_second_logon(session_id)
                    }
                    Some("--internal-rearm-personal-restore-before-shell") => {
                        lr_core::first_logon::rearm_personal_restore_before_shell(session_id)
                    }
                    _ => unreachable!("startup route already classified the helper switch"),
                },
                None => Err(anyhow::anyhow!(
                    "missing personal-file Shell gate session id"
                )),
            }
        } else if matches!(
            args.get(1).map(String::as_str),
            Some("--internal-restore-personal-files")
                | Some("--internal-restore-personal-files-at-shell")
                | Some("--internal-restore-personal-files-before-shell")
                | Some("--internal-restore-personal-files-after-shell")
        ) {
            match args.get(2) {
                Some(session_id) => {
                    let report = match args.get(1).map(String::as_str) {
                        Some("--internal-restore-personal-files-at-shell") => {
                            lr_core::first_logon::restore_personal_files_at_shell(session_id)?
                        }
                        Some("--internal-restore-personal-files-before-shell") => {
                            lr_core::first_logon::restore_personal_files_before_shell(session_id)?
                        }
                        Some("--internal-restore-personal-files-after-shell") => {
                            let automation = match args.get(3).map(String::as_str) {
                                Some("true") => true,
                                Some("false") => false,
                                _ => anyhow::bail!(
                                    "invalid personal-file Explorer-stage automation flag"
                                ),
                            };
                            lr_core::first_logon::restore_personal_files_after_shell(
                                session_id,
                                automation,
                            )?
                        }
                        _ => Some(
                            lr_core::personal_files::restore_preserved_personal_files_for_current_user(
                                session_id,
                            )?,
                        ),
                    };
                    if let Some(report) = report {
                        println!(
                            "completed profile={} sources={} directories={} files={} conflicts={}",
                            report.current_profile_root.display(),
                            report.source_profiles,
                            report.restored_directories,
                            report.restored_files,
                            report.renamed_conflicts
                        );
                        for (name, path) in [
                            "Desktop",
                            "Documents",
                            "Downloads",
                            "Pictures",
                            "Music",
                            "Videos",
                        ]
                        .into_iter()
                        .zip(report.personal_directories.iter())
                        {
                            println!(
                                "destination scope=personal name={name} path={}",
                                path.display()
                            );
                        }
                        for (name, path) in [
                            "Desktop",
                            "Documents",
                            "Downloads",
                            "Pictures",
                            "Music",
                            "Videos",
                        ]
                        .into_iter()
                        .zip(report.public_directories.iter())
                        {
                            println!(
                                "destination scope=public name={name} path={}",
                                path.display()
                            );
                        }
                    } else {
                        println!("completed cleanup-only receipt={session_id}");
                    }
                    Ok(())
                }
                None => Err(anyhow::anyhow!("missing personal-file restore session id")),
            }
        } else if args.get(1).map(String::as_str)
            == Some("--internal-register-personal-files-at-shell")
        {
            match (args.get(2), args.get(3)) {
                (Some(session_id), Some(launcher)) => {
                    lr_core::first_logon::register_personal_restore_at_shell(
                        session_id,
                        std::path::Path::new(launcher),
                    )
                }
                _ => Err(anyhow::anyhow!(
                    "missing personal-file Explorer-stage registration arguments"
                )),
            }
        } else if matches!(
            args.get(1).map(String::as_str),
            Some("--internal-begin-builtin-administrator-transition")
                | Some("--internal-begin-builtin-administrator-transition-with-personal-restore")
                | Some("--internal-finish-builtin-administrator-transition")
                | Some("--internal-retire-builtin-administrator-transition")
        ) {
            match (args.get(2), args.get(3)) {
                (Some(desired_name), Some(temporary_name)) => {
                    let desired_name =
                        lr_core::windows_accounts::decode_account_name_utf16_hex(desired_name)
                            .map_err(anyhow::Error::from)?;
                    let temporary_name =
                        lr_core::windows_accounts::decode_account_name_utf16_hex(temporary_name)
                            .map_err(anyhow::Error::from)?;
                    match args.get(1).map(String::as_str) {
                        Some("--internal-begin-builtin-administrator-transition") => {
                            lr_core::first_logon::begin_builtin_administrator_transition(
                                &desired_name,
                                &temporary_name,
                            )
                        }
                        Some(
                            "--internal-begin-builtin-administrator-transition-with-personal-restore",
                        ) => match args.get(4) {
                            Some(session_id) => lr_core::first_logon::begin_builtin_administrator_transition_with_personal_restore(
                                &desired_name,
                                &temporary_name,
                                session_id,
                            ),
                            None => Err(anyhow::anyhow!(
                                "missing built-in Administrator personal-file session id"
                            )),
                        },
                        Some("--internal-finish-builtin-administrator-transition") => {
                            lr_core::first_logon::finish_builtin_administrator_transition(
                                &desired_name,
                                &temporary_name,
                            )
                        }
                        Some("--internal-retire-builtin-administrator-transition") => {
                            lr_core::first_logon::retire_builtin_administrator_transition(
                                &desired_name,
                                &temporary_name,
                            )
                        }
                        _ => unreachable!("startup route already classified the helper switch"),
                    }
                }
                _ => Err(anyhow::anyhow!(
                    "missing built-in Administrator transition identities"
                )),
            }
        } else if args.get(1).map(String::as_str)
            == Some("--internal-cleanup-disabled-defaultuser0")
        {
            lr_core::windows_accounts::cleanup_disabled_default_oobe_account()
                .map(|removed| println!("completed removed={removed}"))
                .map_err(anyhow::Error::from)
        } else if args.get(1).map(String::as_str)
            == Some("--internal-delete-temporary-oobe-account")
        {
            match args.get(2) {
                Some(name) => lr_core::windows_accounts::decode_account_name_utf16_hex(name)
                    .and_then(|name| {
                        lr_core::unattend_account::validate_temporary_oobe_account_name(&name)
                            .map_err(|_| {
                                lr_core::windows_accounts::AccountUpdateError::InvalidAccount
                            })?;
                        lr_core::windows_accounts::delete_local_account(&name)
                    })
                    .map_err(anyhow::Error::from),
                None => Err(anyhow::anyhow!("missing temporary OOBE account identity")),
            }
        } else {
            match (args.get(2).map(String::as_str), args.get(3)) {
                (Some("500"), Some(name)) => {
                    lr_core::windows_accounts::decode_account_name_utf16_hex(name)
                        .and_then(|name| {
                            lr_core::windows_accounts::prepare_local_account_by_rid(500, &name)
                        })
                        .map_err(anyhow::Error::from)
                }
                _ => Err(anyhow::anyhow!("invalid internal account-helper arguments")),
            }
        };
        if let Err(error) = result {
            println!("failed: {error:#}");
            std::process::exit(if required_specialize_account_prepare {
                lr_core::unattend_command::REQUIRED_SPECIALIZE_FAILURE_EXIT_CODE
            } else {
                1
            });
        }
        std::process::exit(0);
    }
    if startup_route == StartupRoute::UnsupportedArguments {
        std::process::exit(core::cli::startup_usage_error(
            "unrecognized arguments; use 'help' for the public normal-Windows CLI",
        ));
    }
    if startup_route == StartupRoute::RejectedLegacyCli {
        std::process::exit(core::cli::startup_usage_error(
            "deprecated normal-endpoint PE install/backup switches are permanently rejected; use the public normal-Windows install/backup CLI",
        ));
    }
    let restore_windows_update = match parse_restore_windows_update_cli(&args) {
        Ok(value) => value,
        Err(error) => std::process::exit(core::cli::startup_usage_error(error)),
    };

    #[cfg(feature = "non-elevated-tests")]
    let non_elevated_test_build = true;
    #[cfg(not(feature = "non-elevated-tests"))]
    let non_elevated_test_build = false;

    if startup_route == StartupRoute::InternalCompatibilityCli {
        if non_elevated_test_build {
            std::process::exit(core::cli::development_run_denied());
        }
        if !utils::privilege::is_admin() {
            std::process::exit(core::cli::administrator_required_for(
                "the internal compatibility command",
            ));
        }
    }

    if should_request_gui_elevation(
        startup_route,
        utils::privilege::is_admin(),
        non_elevated_test_build,
    ) {
        if let Err(error) = utils::privilege::restart_gui_as_admin() {
            native_ui::enable_process_dpi_awareness();
            show_error_message(&format!("无法获取管理员权限：{error}"));
        }
        return Ok(());
    }

    // Suppress the system's modal "No disk" critical-error dialog before any background
    // preload probes drive letters. Empty/ejected optical drives are valid and must be skipped,
    // not allowed to block the whole process behind a system-owned retry dialog.
    unsafe {
        use windows::Win32::System::Diagnostics::Debug::{
            SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOOPENFILEERRORBOX,
        };
        let required = SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX;
        let previous = SetErrorMode(required);
        let _ = SetErrorMode(previous | required);
    }

    // Startup validation and elevation failures can display MessageBoxW before the main window
    // exists. Establish PMv2 awareness first so those dialogs are rendered at the monitor's native
    // DPI instead of being bitmap-scaled and blurred by USER32.
    native_ui::enable_process_dpi_awareness();

    if startup_route == StartupRoute::PublicCli {
        if let Some(exit_code) = core::cli::execute_args(&args) {
            std::process::exit(exit_code);
        }
        #[cfg(feature = "non-elevated-tests")]
        if core::cli::is_destructive_run_request(&args) {
            std::process::exit(core::cli::development_run_denied());
        }
        #[cfg(not(feature = "non-elevated-tests"))]
        if core::cli::requires_administrator(&args) && !utils::privilege::is_admin() {
            std::process::exit(core::cli::administrator_required());
        }
    }

    // 加载应用配置（用于获取日志设置）
    let app_config = core::app_config::AppConfig::load();

    // 初始化日志系统
    if let Err(e) = utils::logger::LogManager::init(app_config.log_enabled) {
        if startup_route == StartupRoute::PublicCli {
            core::cli::emit_progress(serde_json::json!({
                "event": "warning",
                "code": "logger_initialization_failed",
                "message": e.to_string(),
            }));
        } else {
            eprintln!("日志系统初始化失败: {}", e);
        }
        // 即使日志初始化失败，程序也应该继续运行
    }

    // 清理旧日志文件
    if app_config.log_enabled {
        if let Err(e) = utils::logger::LogManager::cleanup_old_logs(app_config.log_retention_days) {
            log::warn!("event=diagnostics.retention_failed cause={}", e);
        }
    }

    // 初始化国际化系统
    utils::i18n::init(&app_config.language);

    // 应用 WIM 镜像引擎选择（libwim / wimgapi），供后续所有镜像操作使用
    app_config.apply_wim_engine();

    diagnostics::start(startup_route);
    if startup_route == StartupRoute::PublicCli {
        if let Some(exit_code) =
            core::cli::execute_runtime_args(&args).or_else(|| core::cli::execute_run_args(&args))
        {
            diagnostics::finish_cli(exit_code);
            std::process::exit(exit_code);
        }
    }

    #[cfg(feature = "non-elevated-tests")]
    if args.iter().any(|arg| arg == "--ui-error-preview") {
        show_error_message(
            "程序文件不完整，无法正常运行。\n\n\
             缺少以下文件：\n\
             bin/bcdedit.exe\n\
             bin/bcdboot.exe\n\
             bin/bootsect.exe\n\
             bin/aria2c.exe\n\
             bin/ghost/ghost64.exe\n\n\
             请重新下载完整安装包或修复程序文件。",
        );
        return Ok(());
    }

    if restore_windows_update {
        let result = run_restore_windows_update_cli();
        diagnostics::finish_cli(i32::from(result.is_err()));
        return result;
    }

    // 检查是否为64位系统
    if !cfg!(target_arch = "x86_64") {
        log::error!("event=runtime.unsupported_architecture");
        return Ok(());
    }

    #[cfg(feature = "non-elevated-tests")]
    {
        let progress_preview = args.iter().any(|arg| arg == "--ui-progress-preview");
        let pe_maintenance_preview = args.iter().any(|arg| arg == "--ui-pe-maintenance-preview");
        let about_preview = args.iter().any(|arg| arg == "--ui-about-preview");
        if args.iter().any(|arg| arg == "--ui-preview")
            || progress_preview
            || pe_maintenance_preview
            || about_preview
            || std::env::var_os("LETRECOVERY_UI_SKIP_PRELOAD").is_some()
        {
            // Deterministic visual-regression entry: bypass single-instance state and vendor
            // WMI/SetupAPI providers, but retain the real config, native controls and message loop.
            // This branch is absent from release builds and the dangerous CLI guard has already run.
            // Visual/non-elevated runs must not change the host wallpaper or start packaged audio.
            // The production path below still synchronizes the easter egg for the selected language.
            let preview_config = Arc::new(PreloadedConfig {
                app_config: app_config.clone(),
                remote_config: None,
                system_info: None,
                hardware_info: None,
                partitions: Vec::new(),
                pca_firmware_receiver: Mutex::new(None),
            });
            let run_result = if progress_preview {
                native_ui::run_progress_preview(preview_config)
            } else if pe_maintenance_preview {
                native_ui::run_pe_maintenance_preview(preview_config)
            } else if about_preview {
                native_ui::run_about_preview(preview_config)
            } else {
                native_ui::run(preview_config)
            };
            utils::dprk_easter_egg::shutdown();
            run_result?;
            return Ok(());
        }
    }

    // 防止重复运行。互斥锁必须先于依赖检查取得：被中断的增量升级只能由独占实例恢复，
    // 并且必须在依赖检查之前把升级事务移走的程序文件放回原位。
    #[cfg(not(feature = "non-elevated-tests"))]
    let mutex_name = "LetRecovery-mutex-2025";
    #[cfg(feature = "non-elevated-tests")]
    let mutex_name = "LetRecovery-native-ui-preview-mutex";

    let _mutex = match single_instance::SingleInstance::new(mutex_name) {
        Ok(m) => {
            if !m.is_single() {
                log::warn!("event=runtime.already_running");
                return Ok(());
            }
            m
        }
        Err(e) => {
            log::error!("event=runtime.lock_failed cause={}", e);
            return Ok(());
        }
    };

    #[cfg(not(feature = "non-elevated-tests"))]
    core::app_update::recover_interrupted_update_at_startup();

    #[cfg(not(feature = "non-elevated-tests"))]
    // 检查依赖文件完整性
    if let Err(missing_files) = check_dependencies() {
        log::error!(
            "event=runtime.dependencies_missing count={}",
            missing_files.len()
        );
        let message = crate::tr!(
            "程序文件不完整，无法正常运行。\n\n缺少以下文件：\n{}\n\n请重新下载完整安装包或修复程序文件。",
            missing_files.join("\n")
        );
        show_error_message(&message);
        return Ok(());
    }

    log::info!("event=runtime.dependencies_checked");

    #[cfg(not(feature = "non-elevated-tests"))]
    // 检查系统核心组件（极限精简系统检测）
    if let Err(missing_components) = check_system_components() {
        log::error!(
            "event=runtime.components_missing count={}",
            missing_components.len()
        );
        let message = crate::tr!(
            "很抱歉，该软件目前暂时不支持您所使用的极限精简系统使用。\n\n缺少以下系统组件：\n{}",
            missing_components.join("\n")
        );
        show_error_message(&message);
        return Ok(());
    }

    log::info!("event=runtime.components_checked");

    // 首次启动：问候用户、选择使用模式并同意用户协议。PE 中运行的正常端由维护人员使用，不显示。
    #[cfg(not(feature = "non-elevated-tests"))]
    let app_config = {
        let mut app_config = app_config;
        if app_config.needs_welcome() && !core::disk::DiskManager::is_pe_environment() {
            match native_ui::welcome::run() {
                Ok(Some(mode)) => app_config.complete_welcome(mode),
                Ok(None) => {
                    log::info!("event=runtime.welcome_declined");
                    return Ok(());
                }
                Err(error) => log::warn!("event=runtime.welcome_failed cause={error}"),
            }
        }
        app_config
    };

    log::info!("event=runtime.preloading");

    // 在显示窗口前先加载服务器配置和系统信息
    #[cfg(not(feature = "non-elevated-tests"))]
    let preloaded_config = {
        let pca_firmware_receiver = start_pca_firmware_probe();
        preload_all_config(app_config.clone(), pca_firmware_receiver)
    };

    // 原生 UI 开发预览不联网、不枚举安装目标分区；系统与硬件摘要仍在窗口
    // 显示前只读加载，确保无 UAC 的测试产物与正式版硬件页行为一致。
    #[cfg(feature = "non-elevated-tests")]
    let preloaded_config = {
        let system_info = std::thread::spawn(|| core::system_info::SystemInfo::collect().ok());
        let hardware_info =
            std::thread::spawn(|| core::hardware_info::HardwareInfo::collect().ok());
        PreloadedConfig {
            app_config: app_config.clone(),
            remote_config: None,
            system_info: system_info.join().ok().flatten(),
            hardware_info: hardware_info.join().ok().flatten(),
            partitions: Vec::new(),
            pca_firmware_receiver: Mutex::new(None),
        }
    };
    let preloaded_config = Arc::new(preloaded_config);

    log::info!("event=runtime.ui_initializing");

    log::info!("event=runtime.window_starting");
    if let Err(error) = utils::dprk_easter_egg::sync_for_language(&app_config.language) {
        log::warn!("event=runtime.language_effect_failed cause={error:#}");
    }
    #[cfg(windows)]
    if !branding_startup_gate() {
        return Ok(());
    }
    let run_result = native_ui::run(preloaded_config);
    utils::dprk_easter_egg::shutdown();
    if core::app_update::restart_requested() {
        // The updated executable checks the same single-instance mutex on startup.
        drop(_mutex);
        core::app_update::relaunch_updated_executable();
    }
    run_result?;
    Ok(())
}
