use super::*;

use super::{
    finalize::suppress_new_install_only_options, payload::*, unattend::generate_win10_unattend_xml,
};
#[test]
fn existing_account_mode_removes_only_new_install_account_and_first_logon_options() {
    let mut config = crate::core::config::InstallConfig {
        unattended: true,
        custom_unattend_file: "custom.xml".to_string(),
        custom_username: "NewUser".to_string(),
        migrate_wifi: true,
        remove_uwp_apps: true,
        disable_windows_defender: true,
        disable_reserved_storage: true,
        preinstalled_software_config: "authenticated-selection".to_string(),
        disable_uac: true,
        ..crate::core::config::InstallConfig::default()
    };
    config.builtin_administrator.enabled = true;
    config.builtin_administrator.password = "secret".into();

    assert!(suppress_new_install_only_options(&mut config));
    assert!(!config.unattended);
    assert!(config.custom_unattend_file.is_empty());
    assert!(config.custom_username.is_empty());
    assert!(!config.builtin_administrator.enabled);
    assert!(config.builtin_administrator.password.is_empty());
    assert!(!config.migrate_wifi);
    assert!(!config.remove_uwp_apps);
    assert!(!config.disable_windows_defender);
    assert!(!config.disable_reserved_storage);
    assert!(config.preinstalled_software_config.is_empty());
    assert!(
        config.disable_uac,
        "independent offline tweaks stay requested"
    );
}

#[test]
fn stale_private_pe_cleanup_is_bounded_and_preserves_foreign_content() {
    let workspace = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "pe-install-stale-private-residue",
    )
    .unwrap();
    let root = workspace.path().join("LetRecovery_PE");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("boot.wim"), b"stale-wim").unwrap();
    std::fs::write(root.join("pe_guid.txt"), b"stale-journal").unwrap();
    std::fs::write(root.join("handoff-config-123-4.ini"), b"stale-config").unwrap();
    std::fs::write(root.join("keep.txt"), b"user-content").unwrap();

    assert_eq!(cleanup_private_pe_residue_root(&root).unwrap(), 3);
    assert!(!root.join("boot.wim").exists());
    assert!(!root.join("pe_guid.txt").exists());
    assert!(!root.join("handoff-config-123-4.ini").exists());
    assert_eq!(
        std::fs::read(root.join("keep.txt")).unwrap(),
        b"user-content"
    );
    assert!(root.exists());
}

#[test]
fn stale_private_pe_cleanup_removes_empty_product_directory() {
    let workspace = lr_core::scoped_temp_file::ScopedTempDir::create_in(
        &std::env::temp_dir(),
        "pe-install-empty-private-residue",
    )
    .unwrap();
    let root = workspace.path().join("LetRecovery_PE");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("boot-01234567-abcd.wim"), b"stale-wim").unwrap();
    std::fs::write(root.join("pe_pending.txt"), b"stale-journal").unwrap();

    assert_eq!(cleanup_private_pe_residue_root(&root).unwrap(), 2);
    assert!(!root.exists());
}

#[test]
fn interactive_completion_warning_waits_for_the_user_instead_of_rebooting() {
    assert!(!should_reboot_after_completion_warning(true, false));
    assert!(!should_reboot_after_completion_warning(false, false));
    assert!(should_reboot_after_completion_warning(true, true));
    assert!(should_reboot_after_completion_warning(false, true));
}

#[test]
fn windows_11_unattend_fully_specifies_international_oobe() {
    let international = crate::core::dism_exe::OfflineInternationalSettings {
        ui_language: "zh-CN".to_string(),
        system_locale: "zh-CN".to_string(),
        user_locale: "zh-CN".to_string(),
        input_locale: "0804:00000804".to_string(),
        time_zone: "China Standard Time".to_string(),
    };
    let mut security_ui_command = lr_core::sec_health_ui::render_specialize_command(3).unwrap();
    security_ui_command.push_str(&lr_core::reserved_storage::render_specialize_command(4).unwrap());
    let first_logon_commands = lr_core::first_logon::render_command(1).unwrap();
    let deploy_specialize_command = String::new();
    let xml = generate_win10_unattend_xml(
        &deploy_specialize_command,
        &first_logon_commands,
        "amd64",
        Some(&international),
        &security_ui_command,
        "<UserAccounts><AdministratorPassword><Value>test</Value><PlainText>true</PlainText></AdministratorPassword></UserAccounts>",
        "<AutoLogon><Enabled>true</Enabled><Username>Administrator</Username></AutoLogon>",
    );
    assert!(xml.contains("<UILanguage>zh-CN</UILanguage>"));
    assert!(xml.contains("<InputLocale>0804:00000804</InputLocale>"));
    assert!(xml.contains("<TimeZone>China Standard Time</TimeZone>"));
    assert!(xml.contains("<HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>"));
    assert!(!xml.contains("<HideLocalAccountScreen>"));
    assert!(!xml.contains("<ComputerName>*</ComputerName>"));
    assert!(!xml.contains("<SkipMachineOOBE>"));
    assert!(!xml.contains("<SkipUserOOBE>"));
    assert!(xml.contains("remove-sec-health-ui.ps1"));
    assert!(xml.contains("<Order>3</Order>"));
    assert!(xml.contains("disable-reserved-storage.ps1"));
    assert!(xml.contains("<Order>4</Order>"));
    let order3 = xml.find("<Order>3</Order>").unwrap();
    let order4 = xml.find("<Order>4</Order>").unwrap();
    assert!(order3 < order4);
    assert!(!xml.contains("remove-onedrive-win32.ps1"));
    let decode_xml_text = |value: &str| {
        value
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
    };
    let paths = xml
        .split("<Path>")
        .skip(1)
        .map(|tail| tail.split_once("</Path>").unwrap().0)
        .map(decode_xml_text)
        .collect::<Vec<_>>();
    assert!(paths.iter().all(|path| {
        path.encode_utf16().count() <= lr_core::unattend_command::RUN_SYNCHRONOUS_PATH_MAX_UTF16
    }));
    let command_lines = xml
        .split("<CommandLine>")
        .skip(1)
        .map(|tail| tail.split_once("</CommandLine>").unwrap().0)
        .map(decode_xml_text)
        .collect::<Vec<_>>();
    assert_eq!(command_lines.len(), 1);
    assert!(command_lines[0].contains(lr_core::first_logon::LAUNCHER_FILE_NAME));
    assert!(command_lines[0].contains("cmd.exe /d /c"));
    assert!(!command_lines[0].contains("powershell.exe"));
    assert!(
        command_lines[0].encode_utf16().count()
            <= lr_core::unattend_command::FIRST_LOGON_COMMAND_LINE_MAX_UTF16
    );

    let without_optional_hooks = generate_win10_unattend_xml(
        &deploy_specialize_command,
        "",
        "amd64",
        Some(&international),
        "",
        "<UserAccounts><AdministratorPassword><Value>test</Value><PlainText>true</PlainText></AdministratorPassword></UserAccounts>",
        "<AutoLogon><Enabled>true</Enabled><Username>Administrator</Username></AutoLogon>",
    );
    assert!(!without_optional_hooks.contains("remove-onedrive-win32.ps1"));
    assert!(!without_optional_hooks.contains("<Order>5</Order>"));
}

fn disconnected_session() -> (WorkflowSession, Sender<WorkerMessage>) {
    let (tx, rx) = channel();
    (
        WorkflowSession {
            progress_state: Arc::new(Mutex::new(ProgressState::new_install())),
            message_rx: Some(rx),
            started: true,
            worker_handle: None,
            worker_finished: false,
            terminal_message_seen: false,
            channel_failure_reported: false,
            operation_type: Some(OperationType::Install),
            authenticated_handoff: None,
            workflow_journal: None,
        },
        tx,
    )
}

#[test]
fn worker_poll_yields_before_a_progress_flood_can_starve_ui_timers() {
    let (mut session, tx) = WorkflowSession::new_message_preview(OperationType::Install);
    for index in 0..(MAX_WORKER_MESSAGES_PER_POLL * 2) {
        tx.send(WorkerMessage::SetStatus(format!("flood-{index}")))
            .unwrap();
    }
    tx.send(WorkerMessage::SetInstallStep(InstallStep::ApplyImage))
        .unwrap();

    session.process_messages();
    assert!(session
        .message_rx
        .as_ref()
        .is_some_and(|receiver| receiver.try_recv().is_ok()));

    for _ in 0..(MAX_WORKER_MESSAGES_PER_POLL * 2 + 1) {
        session.process_messages();
        if session.snapshot().has_current_step {
            break;
        }
    }
    let state = session.snapshot();
    assert!(state.has_current_step);
    assert_eq!(state.current_install_step, InstallStep::ApplyImage);
}

#[test]
fn worker_poll_collapses_tool_samples_to_the_latest_atomic_update() {
    let (mut session, tx) = WorkflowSession::new_message_preview(OperationType::Install);
    tx.send(WorkerMessage::SetInstallStep(InstallStep::ImportDrivers))
        .unwrap();
    for percentage in 1..=80 {
        tx.send(WorkerMessage::SetProgressStatus {
            progress: percentage,
            status: format!("driver-sample-{percentage}"),
        })
        .unwrap();
    }

    session.process_messages();

    let state = session.snapshot();
    assert_eq!(state.current_install_step, InstallStep::ImportDrivers);
    assert_eq!(state.step_progress, 80);
    assert_eq!(state.status_message, "driver-sample-80");
}

#[test]
fn progress_coalescing_preserves_step_boundary_order() {
    let (mut session, tx) = WorkflowSession::new_message_preview(OperationType::Install);
    tx.send(WorkerMessage::SetInstallStep(InstallStep::VerifyImage))
        .unwrap();
    tx.send(WorkerMessage::SetProgress(100)).unwrap();
    tx.send(WorkerMessage::SetInstallStep(InstallStep::FormatPartition))
        .unwrap();
    tx.send(WorkerMessage::SetProgress(25)).unwrap();

    session.process_messages();

    let state = session.snapshot();
    assert_eq!(state.current_install_step, InstallStep::FormatPartition);
    assert_eq!(state.step_progress, 25);
}

#[test]
fn unexpected_worker_disconnect_becomes_a_terminal_failure() {
    let (mut session, tx) = disconnected_session();
    drop(tx);

    session.process_messages();

    let state = session.snapshot();
    assert!(state.is_failed);
    assert_eq!(state.error_message, Some(tr!("工作线程异常终止")));
    assert!(session.terminal_message_seen);
    assert!(session.channel_failure_reported);
}

#[test]
fn disconnect_after_completed_does_not_replace_the_terminal_result() {
    let (mut session, tx) = disconnected_session();
    tx.send(WorkerMessage::Completed).unwrap();
    drop(tx);

    session.process_messages();

    let state = session.snapshot();
    assert!(state.is_completed);
    assert!(!state.is_failed);
    assert!(!session.channel_failure_reported);
}

#[test]
fn late_completion_and_progress_cannot_replace_a_failure() {
    let (mut session, tx) = disconnected_session();
    tx.send(WorkerMessage::Failed("primary cause".into()))
        .unwrap();
    tx.send(WorkerMessage::SetStatus("late update".into()))
        .unwrap();
    tx.send(WorkerMessage::Completed).unwrap();
    for _ in 0..2 {
        session.process_messages();
    }
    let state = session.snapshot();
    assert!(state.is_failed && !state.is_completed);
    assert_eq!(state.error_message.as_deref(), Some("primary cause"));
    assert_ne!(state.status_message, "late update");
}
