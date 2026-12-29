use super::*;

impl ProductionInstallBackend {
    fn scattered_state_missing() -> InstallBackendError {
        InstallBackendError::new(
            "scattered_staging_missing",
            "scattered staging state is missing",
        )
    }

    /// Stage the image according to the scattered plan: whole on one volume, split WIM parts on
    /// several volumes, or raw byte chunks that WinPE concatenates on the formatted target.
    pub(super) fn copy_source_image_scattered(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let placement = self
            .scattered_staging
            .as_ref()
            .map(|scatter| scatter.image_placement().clone())
            .ok_or_else(Self::scattered_state_missing)?;
        self.scattered_image_locks.clear();
        self.scattered_image_layout = ScatteredImageLayout::Directory;
        self.image_data_dir_override = None;
        match placement {
            lr_core::data_staging::ScatterImagePlacement::Whole(letter) => {
                let scatter = self
                    .scattered_staging
                    .as_mut()
                    .ok_or_else(Self::scattered_state_missing)?;
                if !letter.eq_ignore_ascii_case(&scatter.primary_letter()) {
                    let directory = scatter.data_dir_for(letter).map_err(|error| {
                        Self::error("prepare_scattered_image_directory", format!("{error:#}"))
                    })?;
                    self.image_data_dir_override = Some(directory);
                }
                self.copy_source_image(intent, reporter, cancellation)?;
                let bytes = self
                    .staging_payload_budget
                    .as_ref()
                    .map_or(0, |budget| budget.image_bytes);
                if let Some(scatter) = self.scattered_staging.as_mut() {
                    scatter.record_placed(letter, bytes);
                    scatter.release_image_reservations();
                }
                log::info!("[SCATTER] 镜像整体暂存到 {letter}:");
                Ok(())
            }
            lr_core::data_staging::ScatterImagePlacement::PerFile(letters) => {
                self.copy_swm_parts_scattered(intent, &letters, reporter, cancellation)
            }
            lr_core::data_staging::ScatterImagePlacement::Chunked => {
                self.copy_image_chunks_scattered(intent, reporter, cancellation)
            }
        }
    }

    /// Copy every split WIM part to the volume chosen for it. Each part is copied from the held
    /// source handle, read back and compared by SHA-256; wimlib later references the exact list.
    fn copy_swm_parts_scattered(
        &mut self,
        intent: &StartInstallIntent,
        letters: &[char],
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        self.staged_source_image_receipt = None;
        self.pe_source_lock = None;
        let image_set = source::enumerate_staged_image_set(Path::new(&intent.image_path))
            .map_err(|error| InstallBackendError::new("enumerate_source_image_set", error))?;
        if image_set.kind != source::StagedImageSetKind::Swm
            || image_set.volumes.len() != letters.len()
        {
            return Err(InstallBackendError::new(
                "split_image_inventory_changed",
                "split image inventory changed after scattered planning",
            ));
        }
        let first = image_set.volumes.first().ok_or_else(|| {
            InstallBackendError::new("empty_split_image_set", "split image set is empty")
        })?;
        let source_set =
            lr_core::install_source_lock::LockedInstallSourceSet::acquire_pinned_original(first)
                .map_err(|error| Self::error("lock_split_image_set", error))?;
        let identities = source_set
            .artifact_identities()
            .map_err(|error| Self::error("capture_split_image_set", error))?;
        if identities.len() != letters.len() {
            return Err(InstallBackendError::new(
                "split_image_inventory_changed",
                "split image inventory changed before scattered staging",
            ));
        }
        let total = identities
            .iter()
            .map(|identity| identity.length_bytes)
            .fold(0_u64, u64::saturating_add);
        let mut completed = 0_u64;
        let mut locks = Vec::with_capacity(identities.len());
        let mut first_directory = None;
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
                })?
                .to_owned();
            let letter = letters[ordinal];
            let directory = self
                .scattered_staging
                .as_mut()
                .ok_or_else(Self::scattered_state_missing)?
                .data_dir_for(letter)
                .map_err(|error| {
                    Self::error("prepare_scattered_image_directory", format!("{error:#}"))
                })?;
            if ordinal == 0 {
                first_directory = Some(directory.clone());
            }
            let destination = directory.join(&file_name);
            if destination.exists() {
                std::fs::remove_file(&destination)
                    .map_err(|error| Self::error("clear_scattered_split_part", error))?;
            }
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)
                .map_err(|error| Self::error("create_scattered_split_part", error))?;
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
                    let percentage = aggregate
                        .saturating_mul(95)
                        .checked_div(total)
                        .unwrap_or(95)
                        .min(95) as u8;
                    Self::report(
                        reporter,
                        InstallExecutionPhase::CopySourceImage,
                        percentage,
                        file_name.as_str(),
                    );
                    Ok(())
                })
                .map_err(|error| {
                    if cancellation.is_cancelled() {
                        InstallBackendError::cancelled("split image staging was cancelled")
                    } else {
                        Self::error("copy_scattered_split_part", error)
                    }
                })?;
            output
                .sync_all()
                .map_err(|error| Self::error("sync_scattered_split_part", error))?;
            drop(output);
            let lock = lr_core::install_source_lock::LockedPlainArtifact::acquire(&destination)
                .map_err(|error| Self::error("lock_scattered_split_part", error))?;
            if lock.identity().length_bytes != identity.length_bytes
                || lock.identity().sha256 != identity.sha256
            {
                return Err(InstallBackendError::new(
                    "scattered_split_part_mismatch",
                    format!(
                        "staged split part differs from its source: {}",
                        destination.display()
                    ),
                ));
            }
            if let Some(scatter) = self.scattered_staging.as_mut() {
                scatter.record_placed(letter, identity.length_bytes);
            }
            log::info!("[SCATTER] 镜像分卷 {} 已写入 {letter}:", ordinal + 1);
            locks.push(lock);
            completed = completed.saturating_add(identity.length_bytes);
        }
        source_set
            .verify_unchanged()
            .map_err(|error| Self::error("split_image_source_changed", error))?;
        self.scattered_image_locks = locks;
        self.image_data_dir_override = first_directory;
        self.staged_image_name = Some(image_set.main_name.clone());
        self.scattered_image_layout = ScatteredImageLayout::SpanFiles;
        if let Some(scatter) = self.scattered_staging.as_mut() {
            scatter.release_image_reservations();
        }
        Self::report(
            reporter,
            InstallExecutionPhase::CopySourceImage,
            100,
            image_set.main_name.clone(),
        );
        Ok(())
    }

    /// Split one image file into raw byte chunks on the volumes that still have room. No
    /// conversion or temporary copy is involved; WIM/ESD sources are fully verified by wimlib in
    /// parallel with the copy, exactly like the ordinary single-file staging path.
    fn copy_image_chunks_scattered(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        use crate::core::image_verify::{ImageVerifier, VerifyStatus};

        self.staged_source_image_receipt = None;
        self.pe_source_lock = None;
        let source_path = Path::new(&intent.image_path);
        let file_name = source_path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                InstallBackendError::new("invalid_image_name", "source image has no file name")
            })?
            .to_owned();
        let source_identity = std::fs::canonicalize(source_path)
            .map_err(|error| Self::error("canonicalize_source_image", error))?;
        let source = Self::open_locked_source(&source_identity)
            .map_err(|error| Self::error("lock_source_image", error))?;
        let metadata = source
            .metadata()
            .map_err(|error| Self::error("inspect_source_image", error))?;
        if !metadata.is_file() {
            return Err(InstallBackendError::new(
                "source_image_not_regular_file",
                "source image is not a regular file",
            ));
        }
        let total = metadata.len();
        let fused_verify = Self::supports_fused_verify_copy(source_path);
        let verify_cancel = Arc::new(AtomicBool::new(false));
        let (verify_progress_rx, verify_result_rx) = if fused_verify {
            let (progress_tx, progress_rx) = mpsc::channel();
            let (result_tx, result_rx) = mpsc::channel();
            let flag = Arc::clone(&verify_cancel);
            let image = source_identity.to_string_lossy().into_owned();
            std::thread::spawn(move || {
                let result = ImageVerifier::with_cancel_flag_without_persistent_cache(flag)
                    .verify(&image, Some(progress_tx));
                let _ = result_tx.send(result);
            });
            (Some(progress_rx), Some(result_rx))
        } else {
            (None, None)
        };
        let mut reader = BufReader::with_capacity(4 << 20, source);
        let written = self.write_image_chunks(
            &mut reader,
            total,
            &file_name,
            verify_progress_rx.as_ref(),
            reporter,
            cancellation,
        );
        let (locks, sha256, _) = match written {
            Ok(value) => value,
            Err(error) => {
                verify_cancel.store(true, Ordering::SeqCst);
                return Err(error);
            }
        };
        drop(reader);
        let verified = if let Some(result_rx) = verify_result_rx {
            let result = loop {
                if let Some(progress_rx) = verify_progress_rx.as_ref() {
                    while let Ok(progress) = progress_rx.try_recv() {
                        Self::report(
                            reporter,
                            InstallExecutionPhase::CopySourceImage,
                            90_u8.saturating_add(progress.percentage / 10).min(99),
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
            Self::verification_result_can_issue_receipt(&result)
        } else {
            false
        };
        let expanded_bytes = Self::expanded_image_bytes(intent);
        log::info!(
            "[SCATTER] 镜像已按原始字节分成 {} 块分散保存: 总长度={total} SHA-256={sha256} 正常端完整校验={verified}",
            locks.len()
        );
        self.scattered_image_locks = locks;
        self.scattered_image_layout = ScatteredImageLayout::Chunks {
            file_name: file_name.clone(),
            length: total,
            sha256,
            expanded_bytes,
            verified,
        };
        self.staged_image_name = Some(file_name.clone());
        self.image_data_dir_override = None;
        Self::report(
            reporter,
            InstallExecutionPhase::CopySourceImage,
            100,
            file_name,
        );
        Ok(())
    }

    /// Write `total` bytes from `reader` as consecutive chunks. Every chunk is flushed, locked,
    /// read back and compared with the SHA-256 of the bytes written into it.
    fn write_image_chunks(
        &mut self,
        reader: &mut BufReader<File>,
        total: u64,
        file_name: &str,
        verify_progress_rx: Option<&mpsc::Receiver<crate::core::image_verify::VerifyProgress>>,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<
        (
            Vec<lr_core::install_source_lock::LockedPlainArtifact>,
            String,
            u8,
        ),
        InstallBackendError,
    > {
        use std::io::Read;

        let cancelled = || InstallBackendError::cancelled("image chunk staging was cancelled");
        let mut whole = lr_core::hash::Sha256Stream::new();
        let mut buffer = vec![0_u8; 4 << 20];
        let mut locks = Vec::new();
        let mut remaining = total;
        let mut copied = 0_u64;
        let mut ordinal = 0_u32;
        let mut verify_progress = 0_u8;
        let scatter = self
            .scattered_staging
            .as_mut()
            .ok_or_else(Self::scattered_state_missing)?;
        while remaining > 0 {
            if cancellation.is_cancelled() {
                return Err(cancelled());
            }
            let best = scatter.candidates(false).into_iter().max_by_key(
                |(letter, available, max_file)| {
                    ((*available).min(*max_file), std::cmp::Reverse(*letter))
                },
            );
            let length = best.and_then(|(_, available, max_file)| {
                lr_core::data_staging::next_image_chunk_len(remaining, available, max_file)
            });
            let (Some((letter, _, _)), Some(length)) = (best, length) else {
                return Err(InstallBackendError::new(
                    "scatter_no_space",
                    format!(
                        "existing volumes have no room left for the remaining {remaining} image bytes"
                    ),
                ));
            };
            let directory = scatter
                .data_dir_for(letter)
                .map_err(|error| {
                    Self::error("prepare_image_chunk_directory", format!("{error:#}"))
                })?
                .join(lr_core::data_staging::IMAGE_CHUNK_DIRECTORY);
            std::fs::create_dir_all(&directory)
                .map_err(|error| Self::error("create_image_chunk_directory", error))?;
            let path = directory.join(lr_core::data_staging::image_chunk_file_name(
                file_name, ordinal,
            ));
            if path.exists() {
                std::fs::remove_file(&path)
                    .map_err(|error| Self::error("clear_image_chunk", error))?;
            }
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|error| Self::error("create_image_chunk", error))?;
            let mut writer = BufWriter::with_capacity(4 << 20, file);
            let mut chunk_hash = lr_core::hash::Sha256Stream::new();
            let mut written = 0_u64;
            while written < length {
                if cancellation.is_cancelled() {
                    return Err(cancelled());
                }
                let want = usize::try_from((length - written).min(buffer.len() as u64))
                    .unwrap_or(buffer.len());
                let count = reader
                    .read(&mut buffer[..want])
                    .map_err(|error| Self::error("read_source_image", error))?;
                if count == 0 {
                    return Err(InstallBackendError::new(
                        "source_image_truncated",
                        format!(
                            "source image ended after {} of {total} bytes",
                            copied.saturating_add(written)
                        ),
                    ));
                }
                writer
                    .write_all(&buffer[..count])
                    .map_err(|error| Self::error("write_image_chunk", error))?;
                chunk_hash.update(&buffer[..count]);
                whole.update(&buffer[..count]);
                written = written.saturating_add(count as u64);
                if let Some(progress_rx) = verify_progress_rx {
                    while let Ok(progress) = progress_rx.try_recv() {
                        verify_progress = progress.percentage;
                    }
                }
                let copy_percent = (copied.saturating_add(written).saturating_mul(100)
                    / total.max(1))
                .min(100) as u16;
                let percentage = if verify_progress_rx.is_some() {
                    ((copy_percent + u16::from(verify_progress)) * 90 / 200) as u8
                } else {
                    (copy_percent * 90 / 100) as u8
                };
                Self::report(
                    reporter,
                    InstallExecutionPhase::CopySourceImage,
                    percentage,
                    file_name,
                );
            }
            writer
                .flush()
                .map_err(|error| Self::error("flush_image_chunk", error))?;
            writer
                .get_ref()
                .sync_all()
                .map_err(|error| Self::error("sync_image_chunk", error))?;
            drop(writer);
            let expected = lr_core::install_handoff::decode_hex_array::<32>(
                &chunk_hash.finish_hex(),
                "image chunk SHA-256",
            )
            .map_err(|error| Self::error("decode_image_chunk_digest", error))?;
            let lock = lr_core::install_source_lock::LockedPlainArtifact::acquire(&path)
                .map_err(|error| Self::error("lock_image_chunk", error))?;
            if lock.identity().length_bytes != length || lock.identity().sha256 != expected {
                return Err(InstallBackendError::new(
                    "image_chunk_readback_mismatch",
                    format!(
                        "staged image chunk differs from the source stream: {}",
                        path.display()
                    ),
                ));
            }
            scatter.record_placed(letter, length);
            log::info!(
                "[SCATTER] 镜像分块 {} 已写入 {letter}: {length} 字节",
                u64::from(ordinal) + 1
            );
            locks.push(lock);
            copied = copied.saturating_add(length);
            remaining -= length;
            ordinal = ordinal.checked_add(1).ok_or_else(|| {
                InstallBackendError::new("image_chunk_count_overflow", "too many image chunks")
            })?;
        }
        Ok((locks, whole.finish_hex(), verify_progress))
    }
}
