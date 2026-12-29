//! One-shot publication of the combined desktop/PE log at the existing write boundaries.
use crate::diagnostics::{active_log_path, runtime_log_directory};

static ACTIVE_INSTALL_LOG_SESSION: std::sync::OnceLock<std::sync::Mutex<Option<String>>> =
    std::sync::OnceLock::new();
static LAST_PUBLISHED_INSTALL_LOG: std::sync::OnceLock<
    std::sync::Mutex<Option<std::path::PathBuf>>,
> = std::sync::OnceLock::new();

pub(crate) fn copy_desktop_install_log_into_pe(data_partition: &str, session_id: &str) {
    if let Ok(mut active) = ACTIVE_INSTALL_LOG_SESSION
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
    {
        *active = Some(session_id.to_owned());
    }
    let Some(pe_directory) = runtime_log_directory() else {
        log::warn!("event=diagnostics.copy_skipped reason=directory_unavailable");
        return;
    };
    let data_directory = crate::core::config::ConfigFileManager::get_data_dir(data_partition);
    match lr_core::install_log_handoff::copy_desktop_log_to_pe(
        std::path::Path::new(&data_directory),
        &pe_directory,
        session_id,
    ) {
        Ok(_) => log::info!("event=diagnostics.desktop_copied endpoint=pe"),
        Err(error) => {
            log::warn!("event=diagnostics.copy_failed cause={error:#}")
        }
    }
}

fn remember_published_install_log(path: &std::path::Path) {
    if let Ok(mut published) = LAST_PUBLISHED_INSTALL_LOG
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
    {
        *published = Some(path.to_owned());
    }
}

fn publish_install_log_to_root(output_root: &std::path::Path, session_id: &str, label: &str) {
    let Some(pe_directory) = runtime_log_directory() else {
        log::warn!("event=diagnostics.publish_skipped reason=directory_unavailable");
        return;
    };
    log::info!("event=diagnostics.publishing destination={label}");
    log::logger().flush();
    let desktop = pe_directory.join(format!("NormalEndpoint.{session_id}.log"));
    let pe_log = active_log_path()
        .cloned()
        .unwrap_or_else(|| pe_directory.join(lr_core::install_log_handoff::PE_LOG_FILE));
    match lr_core::install_log_handoff::publish_combined_install_log(
        desktop.is_file().then_some(desktop.as_path()),
        pe_log.is_file().then_some(pe_log.as_path()),
        output_root,
        session_id,
    ) {
        Ok(path) => {
            remember_published_install_log(&path);
            log::info!("event=diagnostics.published destination={label}");
        }
        Err(error) => {
            log::warn!("event=diagnostics.publish_failed destination={label} cause={error:#}")
        }
    }
}

/// Returns the best available normal+PE diagnostic for the terminal error prompt.
///
/// Destructive install paths normally already published the same combined file to the verified
/// target/data volume. Pre-write failures have no armed target finalizer, so they receive a
/// RAM-disk combined copy here. This diagnostic fallback must never change the workflow result.
pub(crate) fn prepare_failure_log_for_ui() -> Option<std::path::PathBuf> {
    log::logger().flush();
    if let Some(path) = LAST_PUBLISHED_INSTALL_LOG
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .ok()
        .and_then(|published| published.clone())
        .filter(|path| path.is_file())
    {
        return Some(path);
    }

    let pe_directory = runtime_log_directory()?;
    let session_id = ACTIVE_INSTALL_LOG_SESSION
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .ok()
        .and_then(|active| active.clone())
        .unwrap_or_else(|| format!("pe-runtime-{}", std::process::id()));
    let desktop = pe_directory.join(format!("NormalEndpoint.{session_id}.log"));
    let pe_log = active_log_path()
        .cloned()
        .unwrap_or_else(|| pe_directory.join(lr_core::install_log_handoff::PE_LOG_FILE));
    let output_root = pe_directory.join("FailureReport");
    match lr_core::install_log_handoff::publish_combined_install_log(
        desktop.is_file().then_some(desktop.as_path()),
        pe_log.is_file().then_some(pe_log.as_path()),
        &output_root,
        &session_id,
    ) {
        Ok(path) => {
            remember_published_install_log(&path);
            Some(path)
        }
        Err(error) => {
            log::warn!("event=diagnostics.publish_failed destination=prompt cause={error:#}");
            pe_log.is_file().then_some(pe_log)
        }
    }
}

pub(crate) fn publish_final_install_log(target_partition: &str, session_id: &str) {
    publish_install_log_to_root(
        &std::path::PathBuf::from(format!("{}\\", target_partition)),
        session_id,
        "target",
    );
}

#[derive(Debug, Default)]
struct TerminalLogPublishGate {
    pending: bool,
}

impl TerminalLogPublishGate {
    fn armed() -> Self {
        Self { pending: true }
    }

    fn take(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TerminalLogDestination {
    TargetSystem,
    VerifiedDataFallback,
}

fn terminal_log_destination(
    completed: bool,
    target_system_available: bool,
) -> TerminalLogDestination {
    if completed || target_system_available {
        TerminalLogDestination::TargetSystem
    } else {
        TerminalLogDestination::VerifiedDataFallback
    }
}

fn terminal_success_outcome(cleanup_verified: bool) -> &'static str {
    if cleanup_verified {
        "completed cleanup=verified"
    } else {
        "completed cleanup=incomplete"
    }
}

/// One-shot, best-effort terminal log publisher for the target-write phase.
///
/// Construct this immediately before formatting or the first target write. Any
/// later early return publishes a failure outcome from `Drop`; explicit terminal
/// paths publish a more precise outcome and disarm the fallback first.
pub(crate) struct InstallLogTerminalFinalizer {
    target_partition: String,
    data_volume_root: std::path::PathBuf,
    data_directory: std::path::PathBuf,
    expected_data_identity: Option<lr_core::windows_storage::StableVolumeIdentity>,
    session_id: String,
    target_system_available: bool,
    gate: TerminalLogPublishGate,
}

impl InstallLogTerminalFinalizer {
    pub(crate) fn armed(
        target_partition: &str,
        data_volume_root: &std::path::Path,
        data_directory: &std::path::Path,
        session_id: &str,
    ) -> Self {
        let expected_data_identity = match stable_log_volume_identity(data_volume_root) {
            Ok(identity) => Some(identity),
            Err(error) => {
                log::warn!(
                    "[INSTALL LOG] cannot bind failure-log fallback to a stable data volume; fallback publication will be skipped: {error}"
                );
                None
            }
        };
        Self {
            target_partition: target_partition.to_owned(),
            data_volume_root: data_volume_root.to_owned(),
            data_directory: data_directory.to_owned(),
            expected_data_identity,
            session_id: session_id.to_owned(),
            target_system_available: false,
            gate: TerminalLogPublishGate::armed(),
        }
    }

    /// Publish the first target-side checkpoint immediately after the new system exists.
    ///
    /// This is diagnostic-only and must never change the installation result. It closes the
    /// failure window where a later driver/boot/advanced-option error previously left the useful
    /// PE log only on the RAM disk or an unrelated data-volume fallback.
    pub(crate) fn mark_target_system_available(&mut self) {
        if self.target_system_available {
            return;
        }
        self.target_system_available = true;
        log::info!(
            "[INSTALL LOG] target system is available; publishing the first target-side checkpoint"
        );
        publish_final_install_log(&self.target_partition, &self.session_id);
    }

    fn publish_to_verified_data_fallback(&self, label: &str) {
        let actual = match stable_log_volume_identity(&self.data_volume_root) {
            Ok(identity) => Some(identity),
            Err(error) => {
                log::warn!(
                    "[INSTALL LOG] data-volume fallback identity query failed; no fallback log was written: {error}"
                );
                None
            }
        };
        if !lr_core::install_log_handoff::stable_log_destination_matches(
            self.expected_data_identity,
            actual,
        ) {
            log::warn!(
                "[INSTALL LOG] data-volume fallback is missing or no longer maps to the armed stable volume; no fallback log was written"
            );
            return;
        }
        publish_install_log_to_root(&self.data_directory, &self.session_id, label);
    }

    fn publish_once(&mut self, completed: bool, outcome: &str) {
        if !self.gate.take() {
            return;
        }
        if completed {
            log::info!(
                "event=install.completed endpoint=pe [PE INSTALL] terminal_outcome={outcome}"
            );
        } else {
            log::error!("[PE INSTALL] terminal_outcome={outcome}");
        }
        if terminal_log_destination(completed, self.target_system_available)
            == TerminalLogDestination::TargetSystem
        {
            // Image and boot deployment have already completed. Re-querying mutable inventory
            // here cannot protect another destructive write and can only create a false failure.
            publish_final_install_log(&self.target_partition, &self.session_id);
        } else {
            // A formatting failure can leave the target unmountable or only partially changed.
            // The data partition is the already-validated diagnostic fallback and is deliberately
            // preserved on every failure path.
            self.publish_to_verified_data_fallback("verified_data");
        }
    }

    pub(crate) fn finish_success(&mut self, cleanup_verified: bool) {
        self.publish_once(true, terminal_success_outcome(cleanup_verified));
    }
}

fn stable_log_volume_identity(
    data_volume_root: &std::path::Path,
) -> Result<lr_core::windows_storage::StableVolumeIdentity, lr_core::windows_storage::StorageError>
{
    if let Some(letter) = lr_core::windows_storage::path_drive_letter(data_volume_root) {
        lr_core::windows_storage::stable_volume_identity(letter)
    } else {
        let volume_guid_root = data_volume_root.as_os_str().to_string_lossy();
        lr_core::windows_storage::stable_volume_identity_from_guid_path(&volume_guid_root)
    }
}

impl Drop for InstallLogTerminalFinalizer {
    fn drop(&mut self) {
        let outcome = if self.target_system_available {
            "failed stage=post_image_apply_early_return"
        } else {
            "failed stage=target_write_before_image_available"
        };
        self.publish_once(false, outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_log_publish_gate_is_one_shot() {
        let mut gate = TerminalLogPublishGate::armed();
        assert!(gate.take());
        assert!(!gate.take());

        let mut unarmed = TerminalLogPublishGate::default();
        assert!(!unarmed.take());
    }

    #[test]
    fn terminal_log_moves_to_target_as_soon_as_the_image_exists() {
        assert_eq!(
            terminal_log_destination(false, false),
            TerminalLogDestination::VerifiedDataFallback
        );
        assert_eq!(
            terminal_log_destination(false, true),
            TerminalLogDestination::TargetSystem
        );
        assert_eq!(
            terminal_log_destination(true, true),
            TerminalLogDestination::TargetSystem
        );
    }

    #[test]
    fn terminal_success_never_claims_verified_cleanup_after_a_cleanup_warning() {
        assert_eq!(terminal_success_outcome(true), "completed cleanup=verified");
        assert_eq!(
            terminal_success_outcome(false),
            "completed cleanup=incomplete"
        );
    }
}
