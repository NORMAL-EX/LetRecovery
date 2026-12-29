//! Explicit CI-only fault injection, evidence collection and VM shutdown.
use crate::prepare_failure_log_for_ui;
use anyhow::Context;

static CI_TERMINAL_FINALIZED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

static CI_AUTHENTICATED_RUN_CONTEXT: std::sync::OnceLock<CiRunContext> = std::sync::OnceLock::new();

#[derive(Clone, Debug, Eq, PartialEq)]
struct CiRunContext {
    run_id: String,
    started_utc: String,
    result_directory: std::path::PathBuf,
    fault_injection: Option<CiFaultInjection>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CiFaultInjection {
    BeforeTargetWrite,
    AfterTargetFormat,
}

impl CiFaultInjection {
    fn parse(value: &str) -> anyhow::Result<Self> {
        match value {
            "before_target_write" => Ok(Self::BeforeTargetWrite),
            "after_target_format" => Ok(Self::AfterTargetFormat),
            _ => anyhow::bail!("unsupported CI fault injection: {value}"),
        }
    }
}

fn valid_ci_run_id(value: &str) -> bool {
    (32..=64).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

#[cfg(all(feature = "ci-automation", windows))]
fn ci_metadata_is_reparse(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT.0
        != 0
}

#[cfg(all(feature = "ci-automation", not(windows)))]
fn ci_metadata_is_reparse(metadata: &std::fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn ci_plain_directory(path: &std::path::Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|metadata| metadata.is_dir() && !ci_metadata_is_reparse(&metadata))
        .unwrap_or(false)
}

fn find_ci_run_context_in_roots<I>(roots: I, expected_run_id: &str) -> anyhow::Result<CiRunContext>
where
    I: IntoIterator<Item = std::path::PathBuf>,
{
    if !valid_ci_run_id(expected_run_id) {
        anyhow::bail!("authenticated CI run id is invalid");
    }
    let mut matches = Vec::new();
    for root in roots {
        let ci_root = root.join("LR-CI");
        let state_root = ci_root.join("state");
        if !ci_plain_directory(&ci_root) || !ci_plain_directory(&state_root) {
            continue;
        }
        let active_path = state_root.join("active-run.json");
        let metadata = match std::fs::symlink_metadata(&active_path) {
            Ok(metadata)
                if metadata.is_file()
                    && !ci_metadata_is_reparse(&metadata)
                    && metadata.len() <= 64 * 1024 =>
            {
                metadata
            }
            _ => continue,
        };
        let _ = metadata;
        let bytes = match std::fs::read(&active_path) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        let value: serde_json::Value = match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if value
            .get("schema_version")
            .and_then(serde_json::Value::as_u64)
            != Some(1)
            || value.get("phase").and_then(serde_json::Value::as_str) != Some("handoff_committed")
        {
            continue;
        }
        let Some(run_id) = value.get("run_id").and_then(serde_json::Value::as_str) else {
            continue;
        };
        if !valid_ci_run_id(run_id) {
            continue;
        }
        if !run_id.eq_ignore_ascii_case(expected_run_id) {
            continue;
        }
        let started_utc = value
            .get("updated_utc")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        matches.push(CiRunContext {
            run_id: run_id.to_ascii_lowercase(),
            started_utc,
            result_directory: ci_root.join("results").join(run_id),
            fault_injection: None,
        });
    }
    if matches.len() != 1 {
        anyhow::bail!(
            "CI PE terminal publication requires one active handoff record, found {}",
            matches.len()
        );
    }
    Ok(matches.remove(0))
}

fn find_ci_install_context_in_roots<I>(
    roots: I,
    expected_session_id: &str,
) -> anyhow::Result<Option<CiRunContext>>
where
    I: IntoIterator<Item = std::path::PathBuf>,
{
    lr_core::handoff_auth::validate_session_id(expected_session_id)?;
    let mut matches = Vec::new();
    for root in roots {
        let ci_root = root.join("LR-CI");
        let state_root = ci_root.join("state");
        if !ci_plain_directory(&ci_root) || !ci_plain_directory(&state_root) {
            continue;
        }
        let active_path = state_root.join("active-run.json");
        let metadata = match std::fs::symlink_metadata(&active_path) {
            Ok(metadata)
                if metadata.is_file()
                    && !ci_metadata_is_reparse(&metadata)
                    && metadata.len() <= 64 * 1024 =>
            {
                metadata
            }
            _ => continue,
        };
        let _ = metadata;
        let bytes = match std::fs::read(&active_path) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        let value: serde_json::Value = match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if value
            .get("schema_version")
            .and_then(serde_json::Value::as_u64)
            != Some(1)
            || value.get("phase").and_then(serde_json::Value::as_str) != Some("handoff_committed")
            || value.get("session_id").and_then(serde_json::Value::as_str)
                != Some(expected_session_id)
        {
            continue;
        }
        let run_id = value
            .get("run_id")
            .and_then(serde_json::Value::as_str)
            .context("matching CI install fault record has no run id")?;
        if !valid_ci_run_id(run_id) {
            anyhow::bail!("matching CI install fault record has an invalid run id");
        }
        let fault_name = value
            .get("fault_injection")
            .and_then(serde_json::Value::as_str)
            .context("matching CI install record has no fault injection")?;
        let fault_injection = if fault_name == "none" {
            // A session-bound active record is also the durable identity for successful install
            // matrices (including driver recovery). `none` is the explicit no-fault value, not an
            // unknown fault name. Unique SessionId matching above remains the authentication gate.
            None
        } else {
            Some(CiFaultInjection::parse(fault_name)?)
        };
        let started_utc = value
            .get("updated_utc")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned();
        matches.push(CiRunContext {
            run_id: run_id.to_ascii_lowercase(),
            started_utc,
            result_directory: ci_root.join("results").join(run_id),
            fault_injection,
        });
    }
    if matches.len() > 1 {
        anyhow::bail!(
            "CI install fault injection requires at most one session-bound active record, found {}",
            matches.len()
        );
    }
    Ok(matches.pop())
}

pub(crate) fn register_ci_authenticated_backup_context(backup_name: &str) {
    let Some(run_id) = backup_name.strip_prefix("LR-CI-") else {
        return;
    };
    if !valid_ci_run_id(run_id) {
        log::error!("[CI AUTOMATION] authenticated backup name contains an invalid run id");
        return;
    }
    let context = (|| -> anyhow::Result<CiRunContext> {
        let roots = lr_core::windows_storage::volume_guid_paths()
            .context("enumerate volumes for authenticated CI run binding")?
            .into_iter()
            .map(std::path::PathBuf::from);
        find_ci_run_context_in_roots(roots, run_id)
    })();
    match context {
        Ok(context) => {
            if let Err(rejected) = CI_AUTHENTICATED_RUN_CONTEXT.set(context.clone()) {
                if CI_AUTHENTICATED_RUN_CONTEXT.get() != Some(&rejected) {
                    log::error!(
                        "[CI AUTOMATION] refusing to replace the authenticated CI run context"
                    );
                }
            } else {
                log::info!(
                    "[CI AUTOMATION] bound authenticated backup task to run_id={}",
                    context.run_id
                );
            }
        }
        Err(error) => {
            log::error!("[CI AUTOMATION] authenticated CI run binding failed: {error:#}")
        }
    }
}

pub(crate) fn register_ci_authenticated_install_context(session_id: &str) -> anyhow::Result<()> {
    let roots = lr_core::windows_storage::volume_guid_paths()?
        .into_iter()
        .map(std::path::PathBuf::from);
    let Some(context) = find_ci_install_context_in_roots(roots, session_id)? else {
        return Ok(());
    };
    if let Err(rejected) = CI_AUTHENTICATED_RUN_CONTEXT.set(context.clone()) {
        if CI_AUTHENTICATED_RUN_CONTEXT.get() != Some(&rejected) {
            anyhow::bail!("refusing to replace the authenticated CI run context");
        }
    } else if let Some(fault) = context.fault_injection {
        log::warn!(
            "[CI AUTOMATION] armed session-bound install fault {:?} for run_id={}",
            fault,
            context.run_id
        );
    } else {
        log::info!(
            "[CI AUTOMATION] bound authenticated successful install run_id={}",
            context.run_id
        );
    }
    Ok(())
}

pub(crate) fn inject_ci_failure_before_target_write() -> anyhow::Result<()> {
    if CI_AUTHENTICATED_RUN_CONTEXT
        .get()
        .and_then(|context| context.fault_injection)
        == Some(CiFaultInjection::BeforeTargetWrite)
    {
        anyhow::bail!(
            "CI fault injection before_target_write: authenticated inputs passed preflight; no target write has started and reversible cleanup is required"
        );
    }
    Ok(())
}

pub(crate) fn inject_ci_failure_after_target_format() -> anyhow::Result<()> {
    if CI_AUTHENTICATED_RUN_CONTEXT
        .get()
        .and_then(|context| context.fault_injection)
        == Some(CiFaultInjection::AfterTargetFormat)
    {
        anyhow::bail!(
            "CI fault injection after_target_format: target format completed; old-system rollback remains disabled"
        );
    }
    Ok(())
}

fn atomic_write_ci_file(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("CI result path has no parent"))?;
    let (temporary, mut file) =
        lr_core::scoped_temp_file::ScopedTempFile::create_writer_in(parent, "lr-ci", "tmp")?;
    file.write_all(contents)?;
    file.flush()?;
    file.sync_all()?;
    drop(file);
    temporary.persist_replace(path)
}

fn copy_ci_log(source: &std::path::Path, destination: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let parent = destination
        .parent()
        .ok_or_else(|| std::io::Error::other("CI log path has no parent"))?;
    let mut input = std::fs::File::open(source)?;
    let (temporary, mut output) =
        lr_core::scoped_temp_file::ScopedTempFile::create_writer_in(parent, "pe-failure", "tmp")?;
    std::io::copy(&mut input, &mut output)?;
    output.flush()?;
    output.sync_all()?;
    drop(output);
    temporary.persist_replace(destination)
}

fn publish_ci_terminal_failure(
    error_message: &str,
    merged_log: Option<&std::path::Path>,
) -> anyhow::Result<std::path::PathBuf> {
    let context = CI_AUTHENTICATED_RUN_CONTEXT
        .get()
        .cloned()
        .context("no authenticated CI backup context was established")?;
    let results_root = context
        .result_directory
        .parent()
        .context("CI result directory has no results parent")?;
    if results_root.exists() && !ci_plain_directory(results_root) {
        anyhow::bail!("CI results parent is not a plain directory");
    }
    std::fs::create_dir_all(&context.result_directory).context("create CI PE result directory")?;
    if !ci_plain_directory(&context.result_directory) {
        anyhow::bail!("CI run result path is not a plain directory");
    }
    let mut warnings = Vec::new();
    if let Some(log_path) = merged_log {
        if let Err(error) = copy_ci_log(log_path, &context.result_directory.join("pe-failure.log"))
        {
            warnings.push(format!("copy PE failure log: {error}"));
        }
    } else {
        warnings.push("PE failure log was unavailable".to_owned());
    }
    let final_path = context.result_directory.join("final.json");
    let result = serde_json::json!({
        "schema_version": 1,
        "run_id": context.run_id,
        "terminal": true,
        "outcome": "product_failed",
        "stage": "pe",
        "started_utc": context.started_utc,
        "finished_utc": chrono::Utc::now().to_rfc3339(),
        "error": error_message,
        "backup": serde_json::Value::Null,
        "warnings": warnings,
        "shutdown_requested": true,
        "wim_engine": lr_core::active_engine().name(),
        "pe_build": "ci-automation"
    });
    let mut bytes = serde_json::to_vec_pretty(&result)?;
    bytes.push(b'\n');

    atomic_write_ci_file(&final_path, &bytes).context("atomically publish CI final.json")?;
    let readback: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&final_path).context("read back CI final.json")?)?;
    if readback.get("run_id").and_then(serde_json::Value::as_str)
        != result.get("run_id").and_then(serde_json::Value::as_str)
        || readback
            .get("terminal")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
    {
        anyhow::bail!("CI final.json round-trip mismatch");
    }
    Ok(final_path)
}

pub(crate) fn finalize_ci_failure(error_message: &str) {
    use std::sync::atomic::Ordering;
    if CI_TERMINAL_FINALIZED.swap(true, Ordering::SeqCst) {
        return;
    }
    log::error!("[CI AUTOMATION] terminal=failure error={error_message}");
    let merged_log = prepare_failure_log_for_ui();
    match publish_ci_terminal_failure(error_message, merged_log.as_deref()) {
        Ok(path) => log::info!("[CI AUTOMATION] final result published: {}", path.display()),
        Err(error) => log::error!("[CI AUTOMATION] terminal publication failed: {error:#}"),
    }
    log::logger().flush();
    match lr_core::windows_shutdown::schedule_shutdown(
        5,
        "LetRecovery PE CI reached a terminal failure; this disposable VM will power off.",
    ) {
        Ok(()) => log::info!("[CI AUTOMATION] power-off accepted timeout_seconds=5"),
        Err(error) => log::error!("[CI AUTOMATION] power-off request failed: {error:#}"),
    }
}
pub(super) fn record_personal_restore_ci_probe(
    report: &lr_core::personal_files::PersonalFileRestoreReport,
) -> anyhow::Result<()> {
    use std::io::Write as _;

    let program_data = std::env::var_os("ProgramData")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("ProgramData is unavailable for the CI restore probe"))?;
    let log_directory = program_data.join("LetRecovery").join("Logs");
    std::fs::create_dir_all(&log_directory)?;
    let log_path = log_directory.join("FirstLogon-finalize.log");
    let expected = [
        "lr-preserve-desktop.txt",
        "lr-preserve-documents.txt",
        "lr-preserve-downloads.txt",
        "lr-preserve-pictures.txt",
        "lr-preserve-music.txt",
        "lr-preserve-videos.txt",
    ];
    let mut present = 0_u32;
    let mut observations = Vec::with_capacity(expected.len());
    for (directory, name) in report.personal_directories.iter().zip(expected) {
        let path = directory.join(name);
        let exists = std::fs::symlink_metadata(&path)
            .map(|metadata| metadata.is_file())
            .unwrap_or(false);
        if exists {
            present += 1;
        }
        observations.push(format!("{}={exists}", path.display()));
    }
    let desktop = report
        .personal_directories
        .first()
        .ok_or_else(|| anyhow::anyhow!("CI restore report has no Desktop destination"))?;
    let documents = report
        .personal_directories
        .get(1)
        .ok_or_else(|| anyhow::anyhow!("CI restore report has no Documents destination"))?;
    let inside_shortcut = desktop.join("LR-Preserve-Inside-Users.lnk");
    let canary = documents.join("LetRecovery-CI-post-restore-canary.txt");
    std::fs::write(&canary, b"created-after-personal-restore")?;
    let canary_readback = std::fs::read(&canary)? == b"created-after-personal-restore";
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;
    writeln!(
        log,
        "Personal files restore CI probe: immediate markers={present}/6 inside_shortcut={} canary={} details={}",
        inside_shortcut.is_file(),
        canary_readback,
        observations.join("|")
    )?;
    log.flush()?;
    Ok(())
}

pub(super) fn record_personal_restore_source_ci_probe(session_id: &str) -> anyhow::Result<()> {
    use std::io::Write as _;
    use std::os::windows::fs::MetadataExt as _;

    let system_root = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("SystemRoot is unavailable for the CI source probe"))?;
    let volume_root = system_root
        .parent()
        .ok_or_else(|| anyhow::anyhow!("SystemRoot has no volume root for the CI source probe"))?;
    let preserved = volume_root.join(format!("LetRecovery_Preserved_{session_id}"));
    let mut stack = vec![preserved.clone()];
    let mut files = Vec::new();
    let mut marker_count = 0_u32;
    let mut shortcut_count = 0_u32;
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(&directory)? {
            let entry = entry?;
            let metadata = std::fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() && metadata.file_attributes() & 0x0000_0400 == 0 {
                stack.push(entry.path());
                continue;
            }
            let relative = entry
                .path()
                .strip_prefix(&preserved)
                .map_err(|_| anyhow::anyhow!("CI source probe path escaped preservation root"))?
                .display()
                .to_string();
            let lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if lower.starts_with("lr-preserve-") && lower.ends_with(".txt") {
                marker_count += 1;
            }
            if lower == "lr-preserve-inside-users.lnk" {
                shortcut_count += 1;
            }
            if files.len() < 128 {
                files.push(relative);
            }
        }
    }
    files.sort();
    let program_data = std::env::var_os("ProgramData")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("ProgramData is unavailable for the CI source probe"))?;
    let log_directory = program_data.join("LetRecovery").join("Logs");
    std::fs::create_dir_all(&log_directory)?;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_directory.join("FirstLogon-finalize.log"))?;
    writeln!(
        log,
        "Personal files restore CI source probe: markers={marker_count} inside_shortcut={shortcut_count} files={} details={}",
        files.len(),
        files.join("|")
    )?;
    log.flush()?;
    Ok(())
}

#[cfg(all(test, feature = "ci-automation"))]
mod ci_automation_tests {
    use super::{
        atomic_write_ci_file, find_ci_install_context_in_roots, find_ci_run_context_in_roots,
        valid_ci_run_id, CiFaultInjection,
    };

    #[test]
    fn ci_fault_parser_accepts_only_supported_boundaries() {
        assert_eq!(
            CiFaultInjection::parse("before_target_write").unwrap(),
            CiFaultInjection::BeforeTargetWrite
        );
        assert_eq!(
            CiFaultInjection::parse("after_target_format").unwrap(),
            CiFaultInjection::AfterTargetFormat
        );
        assert!(CiFaultInjection::parse("before_target_format").is_err());
    }

    fn write_active(root: &std::path::Path, run_id: &str, phase: &str) {
        let state = root.join("LR-CI").join("state");
        std::fs::create_dir_all(&state).unwrap();
        std::fs::write(
            state.join("active-run.json"),
            serde_json::to_vec(&serde_json::json!({
                "schema_version": 1,
                "run_id": run_id,
                "phase": phase,
                "updated_utc": "2026-08-20T00:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn ci_run_id_and_active_record_selection_are_strict_and_unique() {
        assert!(valid_ci_run_id("0123456789abcdef0123456789abcdef"));
        assert!(!valid_ci_run_id("short"));
        assert!(!valid_ci_run_id("0123456789abcdef0123456789abcdeg"));
        let first = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-ci-context-first",
        )
        .unwrap();
        let second = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-ci-context-second",
        )
        .unwrap();
        let run_id = "0123456789abcdef0123456789abcdef";
        write_active(first.path(), run_id, "handoff_committed");
        let selected = find_ci_run_context_in_roots(vec![first.path().to_owned()], run_id).unwrap();
        assert_eq!(selected.run_id, run_id);
        let stale_run_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        write_active(second.path(), stale_run_id, "handoff_committed");
        let selected = find_ci_run_context_in_roots(
            vec![first.path().to_owned(), second.path().to_owned()],
            run_id,
        )
        .unwrap();
        assert_eq!(selected.run_id, run_id);
        write_active(second.path(), run_id, "handoff_committed");
        assert!(find_ci_run_context_in_roots(
            vec![first.path().to_owned(), second.path().to_owned()],
            run_id
        )
        .is_err());
    }

    #[test]
    fn ci_final_file_replaces_atomically_and_round_trips() {
        let directory = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-ci-final",
        )
        .unwrap();
        let path = directory.path().join("final.json");
        atomic_write_ci_file(&path, br#"{"terminal":false}"#).unwrap();
        atomic_write_ci_file(&path, br#"{"terminal":true}"#).unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(value["terminal"], true);
    }

    #[test]
    fn install_fault_record_requires_exact_session_and_unique_plain_record() {
        let first = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-ci-install-fault-first",
        )
        .unwrap();
        let second = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "lr-ci-install-fault-second",
        )
        .unwrap();
        let run_id = "0123456789abcdef0123456789abcdef";
        let session_id = "11111111111111111111111111111111";
        let write_fault =
            |root: &std::path::Path, session: &str, fault: &str, preserve_personal_files: bool| {
                let state = root.join("LR-CI").join("state");
                std::fs::create_dir_all(&state).unwrap();
                std::fs::write(
                    state.join("active-run.json"),
                    serde_json::to_vec(&serde_json::json!({
                        "schema_version": 1,
                        "run_id": run_id,
                        "phase": "handoff_committed",
                        "session_id": session,
                        "fault_injection": fault,
                        "preserve_personal_files": preserve_personal_files,
                        "updated_utc": "2026-08-23T00:00:00Z"
                    }))
                    .unwrap(),
                )
                .unwrap();
            };
        write_fault(first.path(), session_id, "after_target_format", false);
        let selected = find_ci_install_context_in_roots(vec![first.path().to_owned()], session_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            selected.fault_injection,
            Some(CiFaultInjection::AfterTargetFormat)
        );
        assert!(find_ci_install_context_in_roots(
            vec![first.path().to_owned()],
            "22222222222222222222222222222222"
        )
        .unwrap()
        .is_none());
        write_fault(second.path(), session_id, "after_target_format", false);
        assert!(find_ci_install_context_in_roots(
            vec![first.path().to_owned(), second.path().to_owned()],
            session_id
        )
        .is_err());
        write_fault(second.path(), session_id, "unknown", false);
        assert!(
            find_ci_install_context_in_roots(vec![second.path().to_owned()], session_id).is_err()
        );
        write_fault(second.path(), session_id, "none", true);
        let preservation =
            find_ci_install_context_in_roots(vec![second.path().to_owned()], session_id)
                .unwrap()
                .unwrap();
        assert_eq!(preservation.fault_injection, None);
        write_fault(second.path(), session_id, "none", false);
        let ordinary_success =
            find_ci_install_context_in_roots(vec![second.path().to_owned()], session_id)
                .unwrap()
                .unwrap();
        assert_eq!(ordinary_success.fault_injection, None);
    }
}
