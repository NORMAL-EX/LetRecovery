use super::*;

impl ProductionInstallBackend {
    pub(super) fn verify_source_image(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        use crate::core::image_verify::{ImageVerifier, VerifyStatus};

        if cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "source image verification was cancelled before it started",
            ));
        }

        // Hold every member of a WIM/ESD/SWM/GHO set without FILE_SHARE_WRITE or
        // FILE_SHARE_DELETE from before verification until the destructive apply phase ends.
        // The apply engines may reopen by path, but Windows cannot replace or mutate those paths
        // while these handles remain alive.
        self.lock_direct_source_set(intent)?;

        if intent.options.is_xp_i386 {
            lr_core::xp_i386::validate_i386_source(Path::new(&intent.image_path))
                .map_err(|error| Self::error("invalid_xp_source", error))?;
            Self::report(
                reporter,
                InstallExecutionPhase::VerifySourceImage,
                100,
                crate::tr!("XP/2003 安装源校验通过"),
            );
            return Ok(());
        }

        if Self::source_verification_is_deferred_to_copy(intent) {
            Self::report(
                reporter,
                InstallExecutionPhase::VerifySourceImage,
                100,
                Path::new(&intent.image_path)
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default(),
            );
            return Ok(());
        }

        let (progress_tx, progress_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let image = self.immutable_image_path(intent);
        let verify_cancel = Arc::new(AtomicBool::new(false));
        let verify_cancel_for_worker = Arc::clone(&verify_cancel);
        std::thread::spawn(move || {
            let result = ImageVerifier::with_cancel_flag(verify_cancel_for_worker)
                .verify(&image, Some(progress_tx));
            let _ = result_tx.send(result);
        });
        let mut cancellation_reported = false;
        let result = loop {
            while let Ok(progress) = progress_rx.try_recv() {
                Self::report(
                    reporter,
                    InstallExecutionPhase::VerifySourceImage,
                    progress.percentage,
                    progress.status,
                );
            }
            match result_rx.try_recv() {
                Ok(result) => break result,
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(InstallBackendError::new(
                        "source_verify_worker_disconnected",
                        "the source verification worker ended without a result",
                    ));
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if cancellation.is_cancelled() && !cancellation_reported {
                cancellation_reported = true;
                verify_cancel.store(true, Ordering::SeqCst);
                Self::report(
                    reporter,
                    InstallExecutionPhase::VerifySourceImage,
                    0,
                    crate::tr!("已请求取消；校验将在安全点停止。"),
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        if result.status == VerifyStatus::Cancelled || cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "source image verification was cancelled",
            ));
        }
        if result.status == VerifyStatus::Valid {
            Ok(())
        } else {
            Err(InstallBackendError::new(
                "source_image_verification_failed",
                format!("{}: {}", result.status, result.message),
            ))
        }
    }

    pub(super) fn copy_source_image(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        self.staged_source_image_receipt = None;
        if intent.options.is_xp_i386 {
            return self.copy_xp_source(intent, reporter, cancellation);
        }
        self.pe_source_lock = None;
        let image_set = source::enumerate_staged_image_set(Path::new(&intent.image_path))
            .map_err(|error| InstallBackendError::new("enumerate_source_image_set", error))?;
        if image_set.volumes.len() > 1 {
            return self.copy_split_source_image(&image_set, reporter, cancellation);
        }
        let file_name = Path::new(&intent.image_path)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                InstallBackendError::new("invalid_image_name", "source image has no file name")
            })?
            .to_string();
        let destination = self.image_data_dir()?.join(&file_name);
        let source_path = Path::new(&intent.image_path);
        let fused_verify_copy = Self::supports_fused_verify_copy(source_path);
        let source_identity = std::fs::canonicalize(source_path)
            .map_err(|error| Self::error("canonicalize_source_image", error))?;
        if destination.exists() {
            let destination_identity = std::fs::canonicalize(&destination)
                .map_err(|error| Self::error("canonicalize_staged_image", error))?;
            if source_identity == destination_identity {
                self.verify_staged_image(&destination, reporter, cancellation, 0, 99)?;
                Self::report(
                    reporter,
                    InstallExecutionPhase::CopySourceImage,
                    100,
                    file_name.clone(),
                );
                self.staged_image_name = Some(file_name);
                return Ok(());
            }
        }
        let source = if fused_verify_copy {
            Self::open_locked_source(&source_identity)
                .map_err(|error| Self::error("lock_source_image", error))?
        } else {
            File::open(&source_identity).map_err(|error| Self::error("open_source_image", error))?
        };
        let source_metadata = source
            .metadata()
            .map_err(|error| Self::error("inspect_source_image", error))?;
        if !source_metadata.is_file() {
            return Err(InstallBackendError::new(
                "source_image_not_regular_file",
                "source image is not a regular file",
            ));
        }
        let total = source_metadata.len();
        let extension = source_path
            .extension()
            .and_then(|value| value.to_str())
            .filter(|value| {
                !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
            .ok_or_else(|| {
                InstallBackendError::new("invalid_image_extension", "unsafe image extension")
            })?;
        let destination_directory = destination.parent().ok_or_else(|| {
            InstallBackendError::new(
                "invalid_staged_image_path",
                "staged image has no parent directory",
            )
        })?;
        let (temporary, destination_file) =
            lr_core::scoped_temp_file::ScopedTempFile::create_writer_in(
                destination_directory,
                "staged-image",
                extension,
            )
            .map_err(|error| Self::error("create_staged_image", error))?;
        let mut reader = BufReader::with_capacity(1024 * 1024, source);
        let mut writer = BufWriter::with_capacity(1024 * 1024, destination_file);

        let verify_cancel = Arc::new(AtomicBool::new(false));
        let mut verify_progress_rx = None;
        let mut verify_result_rx = None;
        if fused_verify_copy {
            use crate::core::image_verify::ImageVerifier;

            let (progress_tx, progress_rx) = mpsc::channel();
            let (result_tx, result_rx) = mpsc::channel();
            let verify_cancel_for_worker = Arc::clone(&verify_cancel);
            let image = source_identity.to_string_lossy().into_owned();
            std::thread::spawn(move || {
                let result = ImageVerifier::with_cancel_flag_without_persistent_cache(
                    verify_cancel_for_worker,
                )
                .verify(&image, Some(progress_tx));
                let _ = result_tx.send(result);
            });
            verify_progress_rx = Some(progress_rx);
            verify_result_rx = Some(result_rx);
        }

        let mut copy_progress = 0_u8;
        let mut verify_progress = 0_u8;
        let copy_result = lr_core::hash::copy_and_sha256(&mut reader, &mut writer, |copied| {
            if cancellation.is_cancelled() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "image copy was cancelled",
                ));
            }
            copy_progress = if total == 0 {
                100
            } else {
                (copied
                    .saturating_mul(100)
                    .checked_div(total)
                    .unwrap_or(0)
                    .min(100)) as u8
            };
            if let Some(progress_rx) = verify_progress_rx.as_ref() {
                while let Ok(progress) = progress_rx.try_recv() {
                    verify_progress = progress.percentage;
                }
            }
            let percentage = if fused_verify_copy {
                ((u16::from(copy_progress) + u16::from(verify_progress)) * 65 / 200) as u8
            } else {
                (u16::from(copy_progress) * 65 / 100) as u8
            };
            Self::report(
                reporter,
                InstallExecutionPhase::CopySourceImage,
                percentage,
                file_name.clone(),
            );
            Ok(())
        });
        if copy_result.is_err() {
            verify_cancel.store(true, Ordering::SeqCst);
        }

        let source_verification = if let Some(result_rx) = verify_result_rx.as_ref() {
            let result = loop {
                if let Some(progress_rx) = verify_progress_rx.as_ref() {
                    while let Ok(progress) = progress_rx.try_recv() {
                        verify_progress = progress.percentage;
                        let percentage = ((u16::from(copy_progress) + u16::from(verify_progress))
                            * 65
                            / 200) as u8;
                        Self::report(
                            reporter,
                            InstallExecutionPhase::CopySourceImage,
                            percentage,
                            progress.status,
                        );
                    }
                }
                match result_rx.try_recv() {
                    Ok(result) => break result,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        return Err(InstallBackendError::new(
                            "source_verify_worker_disconnected",
                            "the fused source verification worker ended without a result",
                        ));
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
                if cancellation.is_cancelled() {
                    verify_cancel.store(true, Ordering::SeqCst);
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            };
            Some(result)
        } else {
            None
        };

        let (copied, copied_sha256) = copy_result.map_err(|error| {
            if error.kind() == std::io::ErrorKind::Interrupted && cancellation.is_cancelled() {
                InstallBackendError::cancelled("image copy was cancelled")
            } else {
                Self::error("copy_staged_image", error)
            }
        })?;

        let full_wimlib_verification_performed = if let Some(result) = source_verification {
            use crate::core::image_verify::VerifyStatus;

            if result.status == VerifyStatus::Cancelled || cancellation.is_cancelled() {
                return Err(InstallBackendError::cancelled(
                    "fused source image verification was cancelled",
                ));
            }
            if result.status != VerifyStatus::Valid {
                return Err(InstallBackendError::new(
                    "source_image_verification_failed",
                    format!("{}: {}", result.status, result.message),
                ));
            }
            if !Self::verification_result_can_issue_receipt(&result) {
                return Err(InstallBackendError::new(
                    "fresh_full_source_verification_missing",
                    "authenticated handoff requires a full uncached wimlib verification from this run",
                ));
            }
            true
        } else {
            false
        };
        drop(reader);
        if cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled("image copy was cancelled"));
        }
        writer
            .flush()
            .map_err(|error| Self::error("flush_staged_image", error))?;
        writer
            .get_ref()
            .sync_all()
            .map_err(|error| Self::error("sync_staged_image", error))?;
        drop(writer);
        Self::report(
            reporter,
            InstallExecutionPhase::CopySourceImage,
            66,
            file_name.clone(),
        );
        let staged_size = std::fs::metadata(temporary.path())
            .map_err(|error| Self::error("inspect_staged_image", error))?
            .len();
        if copied != total || staged_size != total {
            return Err(InstallBackendError::new(
                "staged_image_size_mismatch",
                format!(
                    "expected {total} bytes, copied {copied} bytes, staged {staged_size} bytes"
                ),
            ));
        }
        let staged_hash_span = if fused_verify_copy { 33_u64 } else { 16_u64 };
        let staged_sha256 = lr_core::hash::sha256_file_cancellable(temporary.path(), |hashed| {
            if cancellation.is_cancelled() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "staged image hashing was cancelled",
                ));
            }
            let percentage = if total == 0 {
                66_u8.saturating_add(staged_hash_span as u8)
            } else {
                66 + (hashed
                    .saturating_mul(staged_hash_span)
                    .checked_div(total)
                    .unwrap_or(0)
                    .min(staged_hash_span)) as u8
            };
            Self::report(
                reporter,
                InstallExecutionPhase::CopySourceImage,
                percentage,
                file_name.clone(),
            );
            Ok(())
        })
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::Interrupted && cancellation.is_cancelled() {
                InstallBackendError::cancelled("staged image hashing was cancelled")
            } else {
                Self::error("hash_staged_image", error)
            }
        })?;
        if staged_sha256 != copied_sha256 {
            return Err(InstallBackendError::new(
                "staged_image_hash_mismatch",
                "staged image differs from the source byte stream",
            ));
        }
        if !fused_verify_copy {
            self.verify_staged_image(temporary.path(), reporter, cancellation, 82, 17)?;
        }
        if fused_verify_copy && !full_wimlib_verification_performed {
            return Err(InstallBackendError::new(
                "fresh_full_source_verification_missing",
                "WIM/ESD publication has no fresh full wimlib verification evidence",
            ));
        }
        temporary
            .persist_replace(&destination)
            .map_err(|error| Self::error("commit_staged_image", error))?;
        if fused_verify_copy {
            self.lock_published_verified_image(
                &destination,
                copied,
                &copied_sha256,
                &staged_sha256,
            )?;
        }
        Self::report(
            reporter,
            InstallExecutionPhase::CopySourceImage,
            100,
            file_name.clone(),
        );
        self.staged_image_name = Some(file_name);
        Ok(())
    }

    fn copy_split_source_image(
        &mut self,
        image_set: &source::StagedImageSet,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        if !matches!(
            image_set.kind,
            source::StagedImageSetKind::Swm | source::StagedImageSetKind::Ghost
        ) {
            return Err(InstallBackendError::new(
                "invalid_split_image_kind",
                "multi-volume staging is limited to SWM and GHO/GHS sets",
            ));
        }
        let source = image_set.volumes.first().ok_or_else(|| {
            InstallBackendError::new("empty_split_image_set", "split image set is empty")
        })?;
        let source_set =
            lr_core::install_source_lock::LockedInstallSourceSet::acquire_pinned_original(source)
                .map_err(|error| Self::error("lock_split_image_set", error))?;
        let identities = source_set
            .artifact_identities()
            .map_err(|error| Self::error("capture_split_image_set", error))?;
        if identities.len() != image_set.volumes.len() {
            return Err(InstallBackendError::new(
                "split_image_inventory_changed",
                "split image inventory changed before protected staging",
            ));
        }
        let total = identities.iter().try_fold(0_u64, |total, identity| {
            total.checked_add(identity.length_bytes).ok_or_else(|| {
                InstallBackendError::new(
                    "split_image_set_size_overflow",
                    "split image volume sizes overflow u64",
                )
            })
        })?;

        let data_dir = self.image_data_dir()?;
        let stage = lr_core::scoped_temp_file::ScopedTempDir::create_system_administrators_in(
            &data_dir,
            "install-image-set",
        )
        .map_err(|error| Self::error("create_protected_split_image_stage", error))?;
        let mut completed = 0_u64;
        for (ordinal, identity) in identities.iter().enumerate() {
            if cancellation.is_cancelled() {
                return Err(InstallBackendError::cancelled(
                    "split image staging was cancelled",
                ));
            }
            let file_name = identity
                .path
                .file_name()
                .and_then(|value| value.to_str())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    InstallBackendError::new(
                        "invalid_split_image_name",
                        "split image span has no Unicode file name",
                    )
                })?;
            let destination = stage.path().join(file_name);
            let mut output =
                lr_core::scoped_temp_file::create_system_administrators_file_new(&destination)
                    .map_err(|error| Self::error("create_protected_split_image_span", error))?;
            let completed_before = completed;
            source_set
                .copy_artifact_to_verified_writer_with_progress(ordinal, &mut output, |copied| {
                    if cancellation.is_cancelled() {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::Interrupted,
                            "split image staging was cancelled",
                        ));
                    }
                    let aggregate = completed_before.saturating_add(copied);
                    let percentage = if total == 0 {
                        90
                    } else {
                        (aggregate
                            .saturating_mul(90)
                            .checked_div(total)
                            .unwrap_or(0)
                            .min(90)) as u8
                    };
                    Self::report(
                        reporter,
                        InstallExecutionPhase::CopySourceImage,
                        percentage,
                        file_name,
                    );
                    Ok(())
                })
                .map_err(|error| {
                    if cancellation.is_cancelled() {
                        InstallBackendError::cancelled("split image staging was cancelled")
                    } else {
                        Self::error("copy_protected_split_image_span", error)
                    }
                })?;
            lr_core::scoped_temp_file::verify_system_administrators_file_custody(&output)
                .map_err(|error| Self::error("verify_protected_split_image_span", error))?;
            completed = completed
                .checked_add(identity.length_bytes)
                .ok_or_else(|| {
                    InstallBackendError::new(
                        "split_image_set_size_overflow",
                        "split image copy progress overflow",
                    )
                })?;
        }
        source_set
            .verify_unchanged()
            .map_err(|error| Self::error("split_image_source_changed", error))?;
        stage
            .verify_system_administrators_custody()
            .map_err(|error| Self::error("verify_protected_split_image_stage", error))?;
        let staged_primary = stage.path().join(&image_set.main_name);
        let staged_lock =
            lr_core::install_source_lock::LockedInstallSourceSet::acquire_pinned_original(
                &staged_primary,
            )
            .map_err(|error| Self::error("lock_staged_split_image_set", error))?;
        let staged_identities = staged_lock
            .artifact_identities()
            .map_err(|error| Self::error("verify_staged_split_image_set", error))?;
        if staged_identities
            .iter()
            .zip(&identities)
            .any(|(staged, source)| {
                staged.length_bytes != source.length_bytes || staged.sha256 != source.sha256
            })
            || staged_identities.len() != identities.len()
        {
            return Err(InstallBackendError::new(
                "staged_split_image_mismatch",
                "protected split image set differs from the held source handles",
            ));
        }
        self.verify_staged_image(&staged_primary, reporter, cancellation, 90, 9)?;
        staged_lock
            .verify_unchanged()
            .map_err(|error| Self::error("staged_split_image_changed", error))?;
        let stage_path = stage.into_path();
        let stage_name = stage_path
            .file_name()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                InstallBackendError::new(
                    "invalid_split_image_stage_name",
                    "protected split image stage has no Unicode directory name",
                )
            })?;
        self.staged_image_name = Some(format!("{stage_name}\\{}", image_set.main_name));
        self.pe_source_lock = Some(staged_lock);
        Self::report(
            reporter,
            InstallExecutionPhase::CopySourceImage,
            100,
            image_set.main_name.clone(),
        );
        Ok(())
    }

    fn verify_staged_image(
        &self,
        path: &Path,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
        progress_base: u8,
        progress_span: u8,
    ) -> Result<(), InstallBackendError> {
        use crate::core::image_verify::{ImageVerifier, VerifyStatus};

        if cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "staged image verification was cancelled",
            ));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_for_worker = Arc::clone(&cancel);
        let path = path.to_string_lossy().into_owned();
        let (progress_tx, progress_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result =
                ImageVerifier::with_cancel_flag(cancel_for_worker).verify(&path, Some(progress_tx));
            let _ = result_tx.send(result);
        });
        let result = loop {
            while let Ok(progress) = progress_rx.try_recv() {
                let mapped = progress_base.saturating_add(
                    ((u16::from(progress.percentage) * u16::from(progress_span)) / 100) as u8,
                );
                Self::report(
                    reporter,
                    InstallExecutionPhase::CopySourceImage,
                    mapped.min(progress_base.saturating_add(progress_span)),
                    progress.status,
                );
            }
            match result_rx.try_recv() {
                Ok(result) => break result,
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(InstallBackendError::new(
                        "staged_verify_worker_disconnected",
                        "the staged image verification worker ended without a result",
                    ));
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if cancellation.is_cancelled() {
                cancel.store(true, Ordering::SeqCst);
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        if result.status == VerifyStatus::Cancelled || cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "staged image verification was cancelled",
            ));
        }
        if result.status == VerifyStatus::Valid {
            Ok(())
        } else {
            Err(InstallBackendError::new(
                "staged_image_verification_failed",
                format!("{}: {}", result.status, result.message),
            ))
        }
    }
}
