#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Context;

mod app;
mod core;
#[cfg(target_os = "windows")]
pub mod native_ui;
mod ui;
mod utils;
mod workflow_journal;
mod workflows;

#[cfg(feature = "ci-automation")]
mod ci_automation;
mod diagnostics;
mod maintenance;
mod startup;
#[cfg(test)]
mod startup_tests;
mod terminal;
#[cfg(feature = "ci-automation")]
use ci_automation::*;
use maintenance::{cleanup_persistent_pe_boot_payload, save_only_driver_destination};
use startup::*;
use terminal::{
    copy_desktop_install_log_into_pe, prepare_failure_log_for_ui, InstallLogTerminalFinalizer,
};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3
        && matches!(
            args[1].as_str(),
            "--internal-activate-personal-restore-shell-gate"
                | "--internal-begin-personal-restore-second-logon"
                | "--internal-rearm-personal-restore-before-shell"
                | "--internal-personal-restore-progress-shell"
        )
    {
        let result = match args[1].as_str() {
            "--internal-activate-personal-restore-shell-gate" => {
                lr_core::first_logon::activate_personal_restore_shell_gate(&args[2])
            }
            "--internal-begin-personal-restore-second-logon" => {
                lr_core::first_logon::begin_personal_restore_second_logon(&args[2])
            }
            "--internal-rearm-personal-restore-before-shell" => {
                lr_core::first_logon::rearm_personal_restore_before_shell(&args[2])
            }
            "--internal-personal-restore-progress-shell" => {
                lr_core::first_logon::run_personal_restore_progress_shell(&args[2])
            }
            _ => unreachable!("private Shell-gate route was matched above"),
        };
        match result {
            Ok(()) => std::process::exit(0),
            Err(error) => {
                println!("failed: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if (args.len() == 3
        && matches!(
            args[1].as_str(),
            "--internal-restore-personal-files"
                | "--internal-restore-personal-files-at-shell"
                | "--internal-restore-personal-files-before-shell"
        ))
        || (args.len() == 4 && args[1] == "--internal-restore-personal-files-after-shell")
    {
        #[cfg(feature = "ci-automation")]
        if args[1] == "--internal-restore-personal-files-after-shell" {
            if let Err(error) = record_personal_restore_source_ci_probe(&args[2]) {
                eprintln!("LETRECOVERY_PERSONAL_RESTORE_CI_SOURCE_PROBE_FAILURE {error:#}");
            }
        }
        let result = match args[1].as_str() {
            "--internal-restore-personal-files-at-shell" => {
                lr_core::first_logon::restore_personal_files_at_shell(&args[2])
            }
            "--internal-restore-personal-files-before-shell" => {
                lr_core::first_logon::restore_personal_files_before_shell(&args[2])
            }
            "--internal-restore-personal-files-after-shell" => match args[3].as_str() {
                "true" => lr_core::first_logon::restore_personal_files_after_shell(&args[2], true),
                "false" => {
                    lr_core::first_logon::restore_personal_files_after_shell(&args[2], false)
                }
                _ => Err(anyhow::anyhow!(
                    "invalid personal-file Explorer-stage automation flag"
                )),
            },
            _ => {
                lr_core::personal_files::restore_preserved_personal_files_for_current_user(&args[2])
                    .map(Some)
            }
        };
        match result {
            Ok(Some(report)) => {
                #[cfg(feature = "ci-automation")]
                if let Err(error) = record_personal_restore_ci_probe(&report) {
                    eprintln!("LETRECOVERY_PERSONAL_RESTORE_CI_PROBE_FAILURE {error:#}");
                }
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
                std::process::exit(0);
            }
            Ok(None) => {
                println!("completed cleanup-only receipt={}", args[2]);
                std::process::exit(0);
            }
            Err(error) => {
                println!("failed: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if args.len() == 4 && args[1] == "--internal-register-personal-files-at-shell" {
        let exit_code = match lr_core::first_logon::register_personal_restore_at_shell(
            &args[2],
            std::path::Path::new(&args[3]),
        ) {
            Ok(()) => 0,
            Err(error) => {
                println!("failed: {error:#}");
                1
            }
        };
        std::process::exit(exit_code);
    }
    if args.len() == 2 && args[1] == "--internal-store-builtin-administrator-secret" {
        let exit_code = match lr_core::first_logon::protect_staged_builtin_administrator_secret() {
            Ok(()) => 0,
            Err(error) => {
                println!("failed: {error:#}");
                lr_core::unattend_command::REQUIRED_SPECIALIZE_FAILURE_EXIT_CODE
            }
        };
        std::process::exit(exit_code);
    }
    if args.len() == 4 && args[1] == "--internal-prepare-local-rid" {
        let exit_code = if args[2] == "500" {
            match lr_core::windows_accounts::decode_account_name_utf16_hex(&args[3]).and_then(
                |name| lr_core::windows_accounts::prepare_local_account_by_rid(500, &name),
            ) {
                Ok(()) => 0,
                Err(_) => lr_core::unattend_command::REQUIRED_SPECIALIZE_FAILURE_EXIT_CODE,
            }
        } else {
            lr_core::unattend_command::REQUIRED_SPECIALIZE_FAILURE_EXIT_CODE
        };
        std::process::exit(exit_code);
    }
    if args.len() == 5
        && args[1] == "--internal-begin-builtin-administrator-transition-with-personal-restore"
    {
        let result = (|| -> anyhow::Result<()> {
            let desired_name = lr_core::windows_accounts::decode_account_name_utf16_hex(&args[2])?;
            let temporary_name =
                lr_core::windows_accounts::decode_account_name_utf16_hex(&args[3])?;
            lr_core::first_logon::begin_builtin_administrator_transition_with_personal_restore(
                &desired_name,
                &temporary_name,
                &args[4],
            )
        })();
        match result {
            Ok(()) => std::process::exit(0),
            Err(error) => {
                println!("failed: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if args.len() == 4
        && matches!(
            args[1].as_str(),
            "--internal-begin-builtin-administrator-transition"
                | "--internal-finish-builtin-administrator-transition"
                | "--internal-retire-builtin-administrator-transition"
        )
    {
        let result = (|| -> anyhow::Result<()> {
            let desired_name = lr_core::windows_accounts::decode_account_name_utf16_hex(&args[2])?;
            let temporary_name =
                lr_core::windows_accounts::decode_account_name_utf16_hex(&args[3])?;
            match args[1].as_str() {
                "--internal-begin-builtin-administrator-transition" => {
                    lr_core::first_logon::begin_builtin_administrator_transition(
                        &desired_name,
                        &temporary_name,
                    )
                }
                "--internal-finish-builtin-administrator-transition" => {
                    lr_core::first_logon::finish_builtin_administrator_transition(
                        &desired_name,
                        &temporary_name,
                    )
                }
                "--internal-retire-builtin-administrator-transition" => {
                    lr_core::first_logon::retire_builtin_administrator_transition(
                        &desired_name,
                        &temporary_name,
                    )
                }
                _ => unreachable!("private account transition route was matched above"),
            }
        })();
        match result {
            Ok(()) => std::process::exit(0),
            Err(error) => {
                println!("failed: {error:#}");
                std::process::exit(1);
            }
        }
    }
    if args.len() == 2 && args[1] == "--internal-cleanup-disabled-defaultuser0" {
        let exit_code = match lr_core::windows_accounts::cleanup_disabled_default_oobe_account() {
            Ok(removed) => {
                println!("completed removed={removed}");
                0
            }
            Err(error) => {
                println!("failed: {error}");
                1
            }
        };
        std::process::exit(exit_code);
    }
    if args.len() == 3 && args[1] == "--internal-delete-temporary-oobe-account" {
        let exit_code = match lr_core::windows_accounts::decode_account_name_utf16_hex(&args[2])
            .and_then(|name| {
                lr_core::unattend_account::validate_temporary_oobe_account_name(&name)
                    .map_err(|_| lr_core::windows_accounts::AccountUpdateError::InvalidAccount)?;
                lr_core::windows_accounts::delete_local_account(&name)
            }) {
            Ok(()) => 0,
            Err(_) => 1,
        };
        std::process::exit(exit_code);
    }
    if is_removed_pe_cli_invocation(&args) {
        // PE has no destructive command-line mode. Reject a stale legacy entry before logging,
        // driver discovery, handoff authentication, UI initialization or any MessageBox.
        return Ok(());
    }
    // 初始化日志：优先写入程序目录；只读介质自动回退到 WinPE RAM 盘。
    // PE 下 GUI 程序没有控制台，stderr 会被直接丢弃，必须落盘才能事后排查“怎么死的”。
    diagnostics::start();

    // Deterministic, side-effect-free visual entry for the native PE progress shell, including the
    // same elapsed-time loading ring and paint timer used by the production page. It must run before
    // driver loading, BitLocker passthrough and task discovery so desktop QA cannot touch the host
    // storage stack. Release builds do not contain this branch.
    #[cfg(feature = "non-elevated-tests")]
    if args.iter().any(|arg| arg == "--ui-progress-preview-failed") {
        utils::i18n::init("");
        native_ui::progress::run_failed_preview(core::config::OperationType::Install)
            .map_err(anyhow::Error::new)?;
        return Ok(());
    }
    #[cfg(feature = "non-elevated-tests")]
    if args.iter().any(|arg| arg == "--ui-progress-preview") {
        utils::i18n::init("");
        native_ui::progress::run_preview(core::config::OperationType::Install)
            .map_err(anyhow::Error::new)?;
        return Ok(());
    }

    // VMD storage must be visible before BitLocker passthrough, marker discovery or any partition
    // inventory. A matched package is loaded into this booted PE only; offline Windows receives
    // the same package later through the signed DISM boundary.
    if let Err(error) = load_matching_vmd_driver_into_running_pe() {
        log::error!("event=workflow.failed phase=startup code=vmd cause={error:#}");
        show_error_message(&tr!(
            "无法安全加载当前 Intel VMD 存储控制器驱动，已停止启动，未扫描或修改磁盘。\n\n{}",
            format_args!("{error:#}")
        ));
        return Ok(());
    }

    // The fixed X: LRHC1 capsule is the sole operation authority. No disk task file, drive letter,
    // legacy INI, or unscoped recovery material is inspected before this succeeds.

    let authenticated_handoff = match core::config::AuthenticatedOperationGuard::discover() {
        Ok(guard) => guard,
        Err(error) => {
            log::error!("event=workflow.failed phase=authenticate code=handoff cause={error:#}");
            show_error_message(&tr!(
                "PE 任务认证失败，尚未扫描或修改磁盘。请返回正常系统端重新创建任务。\r\n\r\n{}",
                format_args!("{error:#}")
            ));
            return Ok(());
        }
    };
    log::info!(
        "event=handoff.accepted purpose={} config_bytes={} artifacts={}",
        authenticated_handoff.purpose().as_str(),
        authenticated_handoff.exact_config_bytes().len(),
        authenticated_handoff.manifest().artifacts.len()
    );

    // 初始化多语言：从配置文件（正常系统端随重启写入 Language=）读取界面语言；空=简体中文（内置）。
    // 必须在任何 GUI/CLI 分支之前，确保所有模式下文案都按所选语言显示。
    let ui_language = detect_ui_language(&authenticated_handoff);
    utils::i18n::init(&ui_language);

    match unlock_handoff_volumes_best_effort(&authenticated_handoff) {
        Ok((attempted, unlocked)) => log::info!(
            "event=handoff.unlock_finished purpose={} attempted={attempted} unlocked={unlocked}",
            authenticated_handoff.purpose().as_str()
        ),
        Err(error) => log::warn!("event=handoff.unlock_unavailable cause={error:#}"),
    }
    core::pe_network::start_from_handoff(&authenticated_handoff);
    if authenticated_handoff.purpose() == lr_core::handoff_auth::HandoffPurpose::Maintenance {
        remain_in_hidden_pe_maintenance();
    }
    let authenticated_operation = authenticated_handoff
        .operation_type()
        .context("non-maintenance handoff has no executable operation type")?;

    log::info!(
        "event=runtime.operation_selected endpoint=pe purpose={} auto={}",
        authenticated_handoff.purpose().as_str(),
        args.iter().any(|arg| arg == "/AUTO" || arg == "--auto")
    );

    let operation_type = authenticated_operation;
    authenticated_handoff.verify_unchanged()?;

    log::info!("event=runtime.window_starting endpoint=pe");
    if let Err(error) = native_ui::progress::run(operation_type, authenticated_handoff) {
        log::error!("event=workflow.failed phase=window code=pe_ui cause={error}");
        show_error_message(&tr!("启动失败: {} - {}", "LetRecovery PE", error));
    }
    Ok(())
}
