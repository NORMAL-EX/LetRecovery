use super::*;

use crate::core::bitlocker::VolumeStatus;

/// Installation observes only a conversion already started on the selected target.
/// No inventory or decryption capability is passed into the polling loop. The
/// percentage (encrypted, 0..100) is display-only; never infer completion from it.
fn wait_for_target(
    letter: char,
    mut status: impl FnMut(char) -> (VolumeStatus, f32),
    reporter: &mut dyn InstallExecutionReporter,
    cancellation: &dyn InstallCancellation,
    mut pause: impl FnMut(),
) -> Result<(), InstallBackendError> {
    loop {
        if cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "cancelled while waiting for target decryption",
            ));
        }
        let (state, encrypted) = status(letter);
        match state {
            VolumeStatus::NotEncrypted | VolumeStatus::EncryptedUnlocked => return Ok(()),
            VolumeStatus::Decrypting => {}
            VolumeStatus::EncryptedLocked => {
                return Err(InstallBackendError::new(
                    "bitlocker_relocked",
                    "target became locked while decrypting",
                ))
            }
            VolumeStatus::Encrypting => {
                return Err(InstallBackendError::new(
                    "bitlocker_encrypting",
                    "target is encrypting instead of decrypting",
                ))
            }
            VolumeStatus::Unknown => {
                return Err(InstallBackendError::new(
                    "bitlocker_status_unknown",
                    "cannot determine target conversion status",
                ))
            }
        }
        reporter.report(InstallExecutionEvent::Progress {
            phase: InstallExecutionPhase::AwaitBitLockerDecryption,
            percentage: (100.0 - encrypted).clamp(0.0, 100.0) as u8,
            detail: crate::tr!("正在等待 BitLocker 完全解密..."),
        });
        for _ in 0..8 {
            if cancellation.is_cancelled() {
                return Err(InstallBackendError::cancelled(
                    "cancelled while waiting for target decryption",
                ));
            }
            pause();
        }
    }
}

#[cfg(not(feature = "non-elevated-tests"))]
impl ProductionInstallBackend {
    pub(super) fn await_target_decryption(
        &mut self,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let Some(letter) = self.decrypting_target.take() else {
            return Ok(());
        };
        let manager = crate::core::bitlocker::BitLockerManager::new();
        wait_for_target(
            letter,
            |target| manager.get_status_with_percentage(target),
            reporter,
            cancellation,
            || std::thread::sleep(std::time::Duration::from_millis(250)),
        )
    }

    pub(super) fn inspect_bitlocker_fresh(
        &mut self,
        intent: &StartInstallIntent,
        context: &InstallExecutionContext,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let partitions = DiskManager::get_partitions()
            .map_err(|error| Self::error("bitlocker_inventory", error))?;
        let target = if let Some(identity) = context.stable_target {
            partitions
                .iter()
                .find(|partition| target::partition_matches_stable_identity(partition, identity))
        } else {
            partitions.iter().find(|partition| {
                partition
                    .letter
                    .eq_ignore_ascii_case(&intent.target_partition)
            })
        }
        .ok_or_else(|| {
            InstallBackendError::new(
                "bitlocker_target_missing",
                "the verified installation target is no longer present",
            )
        })?;
        let letter = target.letter.chars().next().ok_or_else(|| {
            InstallBackendError::new(
                "bitlocker_target_letter_missing",
                "the verified installation target has no drive letter",
            )
        })?;
        let drive = format!("{}:", letter.to_ascii_uppercase());
        let manager = crate::core::bitlocker::BitLockerManager::new();
        match manager.get_status(letter) {
            VolumeStatus::NotEncrypted => Ok(()),
            VolumeStatus::EncryptedLocked if intent.mode == InstallMode::ViaPe => {
                if manager.get_recovery_key(&drive).is_ok() {
                    log::info!("[NATIVE INSTALL] ViaPE target {drive} will use authenticated BitLocker recovery passthrough");
                    Ok(())
                } else {
                    Err(InstallBackendError::new(
                        "bitlocker_recovery_key_unavailable",
                        format!("{drive} is locked and no Windows-held recovery password is available for ViaPE handoff"),
                    ))
                }
            }
            VolumeStatus::EncryptedLocked => Err(InstallBackendError::new(
                "bitlocker_target_locked",
                format!("{drive} is locked; unlock it before installation"),
            )),
            VolumeStatus::Unknown => {
                // 状态未知但文件系统可以读取，说明卷没有被锁定，可以继续。读不到时才停止。
                if std::path::Path::new(&format!("{}\\", drive.trim_end_matches('\\'))).is_dir() {
                    log::warn!(
                        "[NATIVE INSTALL] cannot determine BitLocker status for {drive}, but the volume is readable; continuing"
                    );
                    Ok(())
                } else {
                    Err(InstallBackendError::new(
                        "bitlocker_status_unknown",
                        format!("cannot determine BitLocker status for {drive} and the volume is not readable"),
                    ))
                }
            }
            VolumeStatus::Encrypting => Err(InstallBackendError::new(
                "bitlocker_target_encrypting",
                format!("{drive} is currently encrypting"),
            )),
            VolumeStatus::Decrypting if intent.mode == InstallMode::ViaPe => {
                log::info!("[NATIVE INSTALL] ViaPE target {drive} remains BitLocker-protected; PE will use the authenticated recovery bundle");
                Ok(())
            }
            VolumeStatus::Decrypting => {
                self.decrypting_target = Some(letter);
                if context.bitlocker
                    == crate::core::native_install_executor::BitLockerRequirement::AwaitDecryption
                {
                    // The existing plan already owns a distinct, cancellable wait phase.
                    Ok(())
                } else {
                    // Conversion started since planning. Observe it here, before any write.
                    self.await_target_decryption(reporter, cancellation)
                }
            }
            VolumeStatus::EncryptedUnlocked if intent.mode == InstallMode::ViaPe => {
                log::info!("[NATIVE INSTALL] ViaPE target {drive} remains BitLocker-protected; PE will use the authenticated recovery bundle");
                Ok(())
            }
            VolumeStatus::EncryptedUnlocked => {
                // An unlocked volume is already readable by the installer.  Possession of a
                // recovery-password record is not a prerequisite for writing it, and must never
                // trigger destructive full-volume decryption as a fallback.
                log::info!("[NATIVE INSTALL] target {drive} is BitLocker-encrypted but unlocked; continuing without decryption");
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_wait_observes_only_the_target_and_never_treats_zero_percent_as_done() {
        for final_state in [VolumeStatus::NotEncrypted, VolumeStatus::EncryptedUnlocked] {
            let mut observed = Vec::new();
            let mut events = Vec::new();
            wait_for_target(
                'D',
                |letter| {
                    observed.push(letter);
                    (
                        if observed.len() == 1 {
                            VolumeStatus::Decrypting
                        } else {
                            final_state
                        },
                        0.0,
                    )
                },
                &mut |event| events.push(event),
                &|| false,
                || {},
            )
            .unwrap();
            assert_eq!(observed, ['D', 'D']);
            assert_eq!(events.len(), 1);
        }
    }

    #[test]
    fn cancelled_wait_stops_before_reading_another_status() {
        let stopped = std::cell::Cell::new(false);
        let error = wait_for_target(
            'D',
            |_| {
                assert!(!stopped.get());
                (VolumeStatus::Decrypting, 50.0)
            },
            &mut |_| {},
            &|| stopped.get(),
            || stopped.set(true),
        )
        .unwrap_err();
        assert!(error.is_cancelled());
    }
}
