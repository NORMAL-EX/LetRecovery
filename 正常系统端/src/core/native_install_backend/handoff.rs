use super::*;

impl ProductionInstallBackend {
    pub(super) fn require_cached_pe(
        status: CachedArtifactStatus,
        filename: &str,
    ) -> Result<PathBuf, InstallBackendError> {
        match status {
            CachedArtifactStatus::Ready { path, .. } => Ok(path),
            CachedArtifactStatus::Missing => Err(InstallBackendError::new(
                "pe_download_required",
                format!(
                    "PE file {filename} is missing; schedule the existing verified download workflow first"
                ),
            )),
        }
    }

    pub(super) fn verify_pe_environment(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        let pe_index = intent.pe_index.ok_or_else(|| {
            InstallBackendError::new("missing_pe_index", "automatic PE index is missing")
        })?;
        let entries = crate::download::config::PeCache::load_strict()
            .map_err(|error| Self::error("pe_catalog_invalid", error))?
            .ok_or_else(|| {
                InstallBackendError::new(
                    "pe_catalog_missing",
                    "the cached PE catalog is unavailable; refresh the online PE list",
                )
            })?;
        let pe = entries.get(pe_index).ok_or_else(|| {
            InstallBackendError::new("invalid_pe_index", "automatic PE index is no longer valid")
        })?;
        let status = crate::core::pe::PeManager::check_cached_pe(
            &pe.filename,
            pe.sha256.as_deref(),
            pe.md5.as_deref(),
        )
        .map_err(|error| Self::error("pe_cache_rejected", error))?;
        let verified_path = Self::require_cached_pe(status, &pe.filename)?;
        let snapshot = crate::core::pe::snapshot_local_pe(&verified_path, &pe.filename)
            .map_err(|error| Self::error("snapshot_local_pe", error))?;
        let snapshot_path = snapshot.path.clone();
        self.pe_supports_source_image_verification_receipt =
            crate::core::pe::supports_source_image_verification_receipt(&snapshot_path);
        log::info!(
            "[PE] authenticated source verification receipt capability: {}",
            self.pe_supports_source_image_verification_receipt
        );
        self.pe_supports_install_report = crate::core::pe::supports_install_report(&snapshot_path);
        log::info!(
            "[PE] install statistics ticket capability: {}",
            self.pe_supports_install_report
        );
        self.pe_path = Some(snapshot_path);
        self.pe_snapshot = Some(snapshot);
        self.pe_display_name = Some(pe.display_name.clone());
        Ok(())
    }

    pub(super) fn install_pe_boot_entry(&mut self) -> Result<(), InstallBackendError> {
        let path = self.pe_path.as_ref().ok_or_else(|| {
            InstallBackendError::new("pe_not_verified", "PE cache verification has not completed")
        })?;
        let display_name = self.pe_display_name.as_deref().ok_or_else(|| {
            InstallBackendError::new("pe_name_missing", "PE display name is unavailable")
        })?;
        let session_id = self
            .install_config_transaction
            .as_ref()
            .map(|transaction| transaction.session_id())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                InstallBackendError::new(
                    "pe_session_missing",
                    "PE boot journal cannot be created before the install handoff session",
                )
            })?
            .to_owned();
        let config_bytes = self
            .install_config_transaction
            .as_mut()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "pe_config_transaction_missing",
                    "authenticated PE install config is unavailable",
                )
            })?
            .take_boot_config_bytes()
            .map_err(|error| Self::error("take_authenticated_install_config", error))?;
        let manifest_bytes = self
            .install_config_transaction
            .as_mut()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "pe_config_transaction_missing",
                    "authenticated PE install manifest is unavailable",
                )
            })?
            .take_boot_manifest_bytes()
            .map_err(|error| Self::error("take_authenticated_install_manifest", error))?;
        let auth_key = self.handoff_auth_key.take().ok_or_else(|| {
            InstallBackendError::new(
                "pe_handoff_auth_missing",
                "authenticated PE handoff key is unavailable",
            )
        })?;
        let private_wifi_profile = self
            .install_config_transaction
            .as_mut()
            .and_then(|transaction| transaction.take_private_wifi_profile());
        let protected_administrator_secret = self
            .install_config_transaction
            .as_mut()
            .and_then(|transaction| transaction.take_protected_administrator_secret());
        let protected_bitlocker_secret = self
            .install_config_transaction
            .as_mut()
            .and_then(|transaction| transaction.take_protected_bitlocker_secret());
        let payload = crate::core::pe::HandoffBootPayload::new(
            auth_key,
            lr_core::handoff_auth::HandoffPurpose::Install,
            &session_id,
            config_bytes,
            manifest_bytes,
            None,
            private_wifi_profile,
        )
        .map_err(|error| Self::error("build_authenticated_install_boot_payload", error))?;
        let payload = match protected_administrator_secret {
            Some(secret) => payload
                .with_administrator_secret(secret)
                .map_err(|error| Self::error("bind_protected_administrator_boot_secret", error))?,
            None => payload,
        };
        let payload = match protected_bitlocker_secret {
            Some(secret) => payload
                .with_bitlocker_secret(secret)
                .map_err(|error| Self::error("bind_protected_bitlocker_boot_secret", error))?,
            None => payload,
        };
        let pe_network_payload = self
            .install_config_transaction
            .as_mut()
            .and_then(|transaction| transaction.take_pe_network_payload());
        let payload = match pe_network_payload {
            Some(network) => payload
                .with_pe_network_payload(network)
                .map_err(|error| Self::error("bind_pe_network_boot_payload", error))?,
            None => payload,
        };
        let result = crate::core::pe::PeManager::new()
            .boot_to_pe_for_install(&path.to_string_lossy(), display_name, payload)
            .map_err(|error| {
                let code = if crate::core::pe::boot_change_was_blocked(&error) {
                    crate::core::native_install_executor::PE_BOOT_CHANGE_BLOCKED
                } else {
                    "install_pe_boot_entry"
                };
                InstallBackendError::from_source(code, error)
            });
        match result {
            Ok(transaction) => {
                self.pe_boot_transaction = Some(transaction);
                Ok(())
            }
            Err(boot_error) => {
                let rollback = self
                    .install_config_transaction
                    .take()
                    .map(|transaction| transaction.rollback());
                Err(match rollback {
                    None => boot_error,
                    Some(result) => boot_error
                        .with_rollback("install_pe_boot_entry_and_config_rollback", result),
                })
            }
        }
    }

    pub(super) fn commit_pe_handoff(&mut self) -> Result<(), InstallBackendError> {
        let boot = self.pe_boot_transaction.take().ok_or_else(|| {
            InstallBackendError::new(
                "pe_boot_transaction_missing",
                "PE boot transaction is unavailable at commit",
            )
        })?;
        let config = self.install_config_transaction.take().ok_or_else(|| {
            InstallBackendError::new(
                "pe_config_transaction_missing",
                "PE install config transaction is unavailable at commit",
            )
        })?;
        let committed = commit_handoff(
            config,
            || boot.commit(),
            |config| config.rollback(),
            |config| {
                let directory = config.data_directory().to_path_buf();
                let session_id = config.session_id().to_owned();
                config.commit();
                if let Some(scatter) = self.scattered_staging.as_mut() {
                    scatter.mark_committed();
                }
                self.in_place_uncommitted_dir = None;
                if let Some(transaction) = self.staging_transaction.take() {
                    transaction.commit();
                }
                if let Some(transaction) = self.dual_boot_transaction.take() {
                    transaction.commit();
                }
                (directory, session_id)
            },
        )?;
        committed.stage_diagnostics(
            |(directory, session_id)| {
                let snapshot = crate::utils::logger::LogManager::flush_barrier()?;
                let manifest = lr_core::install_log_handoff::stage_desktop_log_from_snapshot(
                    snapshot.file(),
                    snapshot.end(),
                    directory,
                    session_id,
                    env!("BUILD_VERSION"),
                )?;
                log::info!(
                    "event=handoff.log_staged bytes={} sha256={}",
                    manifest.bytes,
                    manifest.sha256
                );
                Ok(())
            },
            std::thread::sleep,
        );
        Ok(())
    }
}

/// Only the commit path can issue this receipt. Consuming it cannot re-enter
/// BCD/config mutation, even when all attempts at diagnostic publication fail.
struct CommittedHandoff<T>(T);

fn commit_handoff<C, T>(
    config: C,
    commit_boot: impl FnOnce() -> anyhow::Result<()>,
    rollback_config: impl FnOnce(C) -> anyhow::Result<()>,
    commit_remaining: impl FnOnce(C) -> T,
) -> Result<CommittedHandoff<T>, InstallBackendError> {
    if let Err(error) = commit_boot() {
        return Err(
            InstallBackendError::from_source("commit_pe_boot_transaction", error).with_rollback(
                "commit_pe_boot_and_config_rollback",
                rollback_config(config),
            ),
        );
    }
    Ok(CommittedHandoff(commit_remaining(config)))
}

impl<T> CommittedHandoff<T> {
    fn stage_diagnostics(
        self,
        mut stage: impl FnMut(&T) -> anyhow::Result<()>,
        mut pause: impl FnMut(std::time::Duration),
    ) {
        const ATTEMPTS: u8 = 3;
        log::info!("event=handoff.committed status=ready_to_reboot");
        for attempt in 1..=ATTEMPTS {
            match stage(&self.0) {
                Ok(()) => return,
                Err(error) => log::warn!("event=handoff.log_stage_failed attempt={attempt} limit={ATTEMPTS} reboot_allowed=true cause={error:#}"),
            }
            if attempt < ATTEMPTS {
                pause(std::time::Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lr_core::operation::Recovery;
    use std::cell::RefCell;

    #[test]
    fn log_faults_can_retry_only_the_snapshot_after_commit() {
        for succeed_on in [1, 2, 3, 4] {
            let actions = RefCell::new(Vec::new());
            let receipt = commit_handoff(
                "config",
                || {
                    actions.borrow_mut().push("boot");
                    Ok(())
                },
                |_| panic!("a diagnostic failure must never roll back the handoff"),
                |config| {
                    actions.borrow_mut().push(config);
                    "ready"
                },
            )
            .unwrap();
            let mut attempts = 0;
            receipt.stage_diagnostics(
                |state| {
                    assert_eq!(*state, "ready");
                    attempts += 1;
                    actions.borrow_mut().push("snapshot");
                    if attempts == succeed_on {
                        Ok(())
                    } else {
                        anyhow::bail!("log unavailable")
                    }
                },
                |_| actions.borrow_mut().push("wait"),
            );
            let expected = [
                "boot", "config", "snapshot", "wait", "snapshot", "wait", "snapshot",
            ];
            assert_eq!(actions.into_inner(), expected[..1 + 2 * succeed_on.min(3)]);
        }
    }

    #[test]
    fn failed_boot_preserves_both_native_codes_and_is_never_committed() {
        for rollback_ok in [true, false] {
            let mut restored = false;
            let result = commit_handoff(
                (),
                || {
                    Err(anyhow::Error::new(std::io::Error::from_raw_os_error(5))
                        .context("commit BCD"))
                },
                |_| {
                    restored = true;
                    if rollback_ok {
                        Ok(())
                    } else {
                        Err(anyhow::Error::new(std::io::Error::from_raw_os_error(32))
                            .context("restore config"))
                    }
                },
                |_| panic!("failed boot must not issue a receipt"),
            );
            let Err(error) = result else {
                panic!("expected a boot error")
            };
            assert!(restored);
            assert_eq!(
                error
                    .detail
                    .primary()
                    .downcast_ref::<std::io::Error>()
                    .unwrap()
                    .raw_os_error(),
                Some(5)
            );
            assert!(error.to_string().contains("commit BCD"));
            match error.detail.recovery() {
                Recovery::Succeeded if rollback_ok => {
                    assert_eq!(error.code, "commit_pe_boot_transaction")
                }
                Recovery::Failed(rollback) if !rollback_ok => {
                    assert_eq!(error.code, "commit_pe_boot_and_config_rollback");
                    assert!(error.to_string().contains("restore config"));
                    assert_eq!(
                        rollback
                            .downcast_ref::<std::io::Error>()
                            .unwrap()
                            .raw_os_error(),
                        Some(32)
                    );
                }
                other => panic!("incorrect rollback outcome: {other:?}"),
            }
        }
    }
}
