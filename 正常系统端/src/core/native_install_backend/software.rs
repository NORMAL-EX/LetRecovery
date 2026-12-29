use super::*;

/// Content-Length is advisory display data only. The downloaded file is still accepted solely
/// from the actual bytes written and the ordinary-file readback; a missing or inaccurate header
/// can make the display less smooth but can never admit, reject or truncate a package.
pub(super) fn software_download_progress(
    package_index: usize,
    package_count: usize,
    written: u64,
    content_length: Option<u64>,
) -> u8 {
    let count = package_count.max(1) as u128;
    let within = content_length
        .filter(|length| *length != 0)
        .map(|length| (u128::from(written).saturating_mul(100) / u128::from(length)).min(100))
        .unwrap_or(0);
    ((package_index as u128)
        .saturating_mul(100)
        .saturating_add(within)
        / count)
        .min(99) as u8
}

impl ProductionInstallBackend {
    pub(super) fn download_software_packages(
        destination: &Path,
        packages: &[lr_core::software_install::SelectedSoftwarePackage],
        progress_phase: InstallExecutionPhase,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<DownloadedSoftwareBatch, InstallBackendError> {
        lr_core::software_install::validate_selected_packages(packages)
            .map_err(|error| Self::error("validate_preinstalled_software", error))?;
        std::fs::create_dir_all(destination)
            .map_err(|error| Self::error("create_preinstalled_software_directory", error))?;
        let metadata = std::fs::symlink_metadata(destination)
            .map_err(|error| Self::error("inspect_preinstalled_software_directory", error))?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(InstallBackendError::new(
                "unsafe_preinstalled_software_directory",
                format!("{} is not an ordinary directory", destination.display()),
            ));
        }

        let builder = reqwest::blocking::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            .timeout(std::time::Duration::from_secs(60 * 60));
        // The unit tests serve packages from an in-process loopback listener. On a machine with a
        // system proxy (Clash, v2rayN, WinINET/PAC settings) reqwest sent those requests to the
        // proxy, the listener never saw them and the test blocked in `accept` until it was killed.
        // Production downloads keep using the system proxy.
        #[cfg(test)]
        let builder = builder.no_proxy();
        let client = builder
            .build()
            .map_err(|error| Self::error("build_preinstalled_software_client", error))?;
        let mut total = 0_u64;
        let mut downloaded = Vec::with_capacity(packages.len());
        let mut failures = Vec::new();
        for (index, package) in packages.iter().enumerate() {
            if cancellation.is_cancelled() {
                return Err(InstallBackendError::cancelled(
                    "preinstalled software download was cancelled",
                ));
            }
            let percentage = u8::try_from(index.saturating_mul(100) / packages.len().max(1))
                .unwrap_or(99)
                .min(99);
            reporter.report(InstallExecutionEvent::Progress {
                phase: progress_phase,
                percentage,
                detail: crate::tr!("正在下载 {}", package.name),
            });
            let path = destination.join(&package.filename);
            let mut final_result = None;
            for attempt in 1..=PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS {
                if cancellation.is_cancelled() {
                    return Err(InstallBackendError::cancelled(
                        "preinstalled software download was cancelled",
                    ));
                }
                let result = (|| {
                    let mut output = OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&path)
                        .map_err(|error| Self::error("create_preinstalled_software_file", error))?;
                    let mut response = client
                        .get(&package.download_url)
                        .send()
                        .and_then(reqwest::blocking::Response::error_for_status)
                        .map_err(|error| Self::error("download_preinstalled_software", error))?;
                    let content_length = response.content_length();
                    let mut buffer = vec![0_u8; 1024 * 1024];
                    let mut written = 0_u64;
                    let mut last_percentage = percentage;
                    loop {
                        if cancellation.is_cancelled() {
                            return Err(InstallBackendError::cancelled(
                                "preinstalled software download was cancelled",
                            ));
                        }
                        let count = response.read(&mut buffer).map_err(|error| {
                            Self::error("read_preinstalled_software_response", error)
                        })?;
                        if count == 0 {
                            break;
                        }
                        output.write_all(&buffer[..count]).map_err(|error| {
                            Self::error("write_preinstalled_software_file", error)
                        })?;
                        written = written.checked_add(count as u64).ok_or_else(|| {
                            InstallBackendError::new(
                                "preinstalled_software_size_overflow",
                                "downloaded software sizes overflow u64",
                            )
                        })?;
                        let percentage = software_download_progress(
                            index,
                            packages.len(),
                            written,
                            content_length,
                        );
                        if percentage > last_percentage {
                            last_percentage = percentage;
                            reporter.report(InstallExecutionEvent::Progress {
                                phase: progress_phase,
                                percentage,
                                detail: crate::tr!("正在下载 {}", package.name),
                            });
                        }
                    }
                    if written == 0 {
                        return Err(InstallBackendError::new(
                            "empty_preinstalled_software_download",
                            format!("{} returned an empty installer", package.name),
                        ));
                    }
                    output
                        .flush()
                        .and_then(|_| output.sync_all())
                        .map_err(|error| Self::error("flush_preinstalled_software_file", error))?;
                    let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
                        Self::error("inspect_preinstalled_software_file", error)
                    })?;
                    if !metadata.is_file()
                        || metadata.file_type().is_symlink()
                        || metadata.len() != written
                    {
                        return Err(InstallBackendError::new(
                            "preinstalled_software_readback_mismatch",
                            format!("downloaded installer readback failed for {}", package.name),
                        ));
                    }
                    Ok(written)
                })();
                match result {
                    Ok(written) => {
                        final_result = Some(Ok(written));
                        break;
                    }
                    Err(error) => {
                        if let Err(cleanup) = std::fs::remove_file(&path) {
                            if cleanup.kind() != std::io::ErrorKind::NotFound {
                                log::warn!(
                                    "[PREINSTALL SOFTWARE] partial download cleanup failed for {}: {cleanup}",
                                    path.display()
                                );
                            }
                        }
                        if error.is_cancelled() {
                            return Err(error);
                        }
                        if attempt < PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS {
                            log::warn!(
                                "[PREINSTALL SOFTWARE] package={} attempt={}/{} status=retry code={} detail={}",
                                package.id,
                                attempt,
                                PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS,
                                error.code,
                                error.detail
                            );
                            reporter.report(InstallExecutionEvent::Progress {
                                phase: progress_phase,
                                percentage,
                                detail: format!(
                                    "下载 {} 失败，正在重试 ({}/{})",
                                    package.name,
                                    attempt + 1,
                                    PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS
                                ),
                            });
                            std::thread::sleep(PREINSTALLED_SOFTWARE_RETRY_DELAY);
                        } else {
                            final_result = Some(Err(error));
                        }
                    }
                }
            }
            let written = match final_result.expect("bounded download loop always completes") {
                Ok(written) => written,
                Err(error) => {
                    let failure = format!("{}:{}:{}", package.id, error.code, error.detail);
                    log::warn!(
                        "[PREINSTALL SOFTWARE] package={} status=skipped_after_retries attempts={} code={} detail={}",
                        package.id,
                        PREINSTALLED_SOFTWARE_DOWNLOAD_ATTEMPTS,
                        error.code,
                        error.detail
                    );
                    failures.push(failure);
                    let completed_percentage =
                        u8::try_from((index + 1).saturating_mul(100) / packages.len().max(1))
                            .unwrap_or(99)
                            .min(99);
                    reporter.report(InstallExecutionEvent::Progress {
                        phase: progress_phase,
                        percentage: completed_percentage,
                        detail: format!("已跳过下载失败的软件 {}", package.name),
                    });
                    continue;
                }
            };
            total = total.checked_add(written).ok_or_else(|| {
                InstallBackendError::new(
                    "preinstalled_software_size_overflow",
                    "downloaded software sizes overflow u64",
                )
            })?;
            downloaded.push(package.clone());
            let completed_percentage =
                u8::try_from((index + 1).saturating_mul(100) / packages.len().max(1))
                    .unwrap_or(99)
                    .min(99);
            reporter.report(InstallExecutionEvent::Progress {
                phase: progress_phase,
                percentage: completed_percentage,
                detail: format!("已下载 {}", package.name),
            });
        }
        reporter.report(InstallExecutionEvent::Progress {
            phase: progress_phase,
            percentage: 100,
            detail: format!(
                "预装软件下载完成：成功 {} 个，失败 {} 个",
                downloaded.len(),
                failures.len()
            ),
        });
        Ok(DownloadedSoftwareBatch {
            total_bytes: total,
            packages: downloaded,
            failures,
        })
    }

    pub(super) fn prepare_preinstalled_software(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let packages = &intent.options.advanced_options.preinstalled_software;
        lr_core::software_install::validate_selected_packages(packages)
            .map_err(|error| Self::error("validate_preinstalled_software", error))?;
        if !intent.options.unattended_install
            || !intent.options.custom_unattend_path.trim().is_empty()
        {
            // The applications are installed by LetRecovery's own first-logon finalizer, which
            // exists only with the built-in answer file. Skip them instead of refusing the whole
            // installation.
            log::warn!(
                "[PREINSTALL SOFTWARE] phase=pre_destructive status=skipped reason=built_in_unattend_not_used selected={}",
                packages.len()
            );
            self.prepared_software_directory = None;
            self.prepared_software_bytes = 0;
            self.prepared_software_packages = Some(Vec::new());
            return Ok(());
        }
        self.prepared_software_directory = None;
        self.prepared_software_bytes = 0;
        self.prepared_software_packages = None;
        let temp = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "LetRecovery-preinstalled-software",
        )
        .map_err(|error| Self::error("create_preinstalled_software_temp", error))?;
        let batch = Self::download_software_packages(
            temp.path(),
            packages,
            InstallExecutionPhase::PreparePreinstalledSoftware,
            reporter,
            cancellation,
        )?;
        if !batch.failures.is_empty() {
            // Preinstalled applications are optional to the core Windows result. A package host
            // may be temporarily unavailable (or every selected host may be unavailable), so a
            // bounded download failure must not stop the system installation. Persist only the
            // exact successful subset; structural/path/authentication errors still return above.
            log::warn!(
                "[PREINSTALL SOFTWARE] phase=pre_destructive status=warning selected={} downloaded={} skipped={} detail={}",
                packages.len(),
                batch.packages.len(),
                batch.failures.len(),
                batch.failures.join("; ")
            );
        }
        self.prepared_software_bytes = batch.total_bytes;
        self.prepared_software_packages = Some(batch.packages);
        self.prepared_software_directory = Some(temp);
        Ok(())
    }

    pub(super) fn copy_prepared_software_to(
        &self,
        destination: &Path,
        packages: &[lr_core::software_install::SelectedSoftwarePackage],
    ) -> Result<u64, InstallBackendError> {
        let prepared = self.prepared_software_directory.as_ref().ok_or_else(|| {
            InstallBackendError::new(
                "preinstalled_software_not_prepared",
                "preinstalled software download directory is missing",
            )
        })?;
        if destination.exists() {
            std::fs::remove_dir_all(destination)
                .map_err(|error| Self::error("clear_preinstalled_software_destination", error))?;
        }
        // A completely unavailable optional package set is a valid empty result. Do not create an
        // empty PE artifact directory: the authenticated handoff should describe only installers
        // that were actually downloaded and copied.
        if packages.is_empty() {
            return Ok(0);
        }
        std::fs::create_dir_all(destination)
            .map_err(|error| Self::error("create_preinstalled_software_destination", error))?;
        let mut total = 0_u64;
        for package in packages {
            let source = prepared.path().join(&package.filename);
            let target = destination.join(&package.filename);
            let source_metadata = match std::fs::symlink_metadata(&source) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    // 预装软件是可选组件：某个安装包没下载下来只跳过它，不让整次安装失败。
                    log::warn!(
                        "[PREINSTALL] 预装软件 {} 不存在，已跳过: {error}",
                        package.filename
                    );
                    continue;
                }
                Err(error) => return Err(Self::error("inspect_prepared_software", error)),
            };
            if !source_metadata.is_file()
                || source_metadata.file_type().is_symlink()
                || source_metadata.len() == 0
            {
                return Err(InstallBackendError::new(
                    "unsafe_prepared_software_file",
                    format!("{} is not an ordinary non-empty file", source.display()),
                ));
            }
            let mut input = File::open(&source)
                .map_err(|error| Self::error("open_prepared_software", error))?;
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|error| Self::error("create_staged_software", error))?;
            let copied = std::io::copy(&mut input, &mut output)
                .map_err(|error| Self::error("copy_preinstalled_software", error))?;
            output
                .flush()
                .and_then(|_| output.sync_all())
                .map_err(|error| Self::error("flush_staged_software", error))?;
            let target_metadata = std::fs::symlink_metadata(&target)
                .map_err(|error| Self::error("inspect_staged_software", error))?;
            if copied != source_metadata.len()
                || !target_metadata.is_file()
                || target_metadata.file_type().is_symlink()
                || target_metadata.len() != source_metadata.len()
            {
                return Err(InstallBackendError::new(
                    "staged_software_readback_mismatch",
                    format!("staged installer readback failed for {}", package.name),
                ));
            }
            total = total.checked_add(copied).ok_or_else(|| {
                InstallBackendError::new(
                    "preinstalled_software_size_overflow",
                    "staged software sizes overflow u64",
                )
            })?;
        }
        Ok(total)
    }

    /// Scattered installer staging: every installer is one indivisible unit.
    fn stage_preinstalled_software_scattered(&mut self) -> Result<(), InstallBackendError> {
        let prepared = self
            .prepared_software_directory
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "preinstalled_software_not_prepared",
                    "preinstalled software download directory is missing",
                )
            })?
            .path()
            .to_path_buf();
        let packages = self.prepared_software_packages.clone().ok_or_else(|| {
            InstallBackendError::new(
                "preinstalled_software_subset_missing",
                "preinstalled software download result is missing",
            )
        })?;
        let expected_total = self.prepared_software_bytes;
        let scatter = self.scattered_staging.as_mut().ok_or_else(|| {
            InstallBackendError::new(
                "scattered_staging_missing",
                "scattered staging state is missing before installer staging",
            )
        })?;
        for directory in scatter.existing_data_dirs() {
            let old = directory.join("preinstalled_software");
            if old.exists() {
                std::fs::remove_dir_all(&old).map_err(|error| {
                    Self::error("clear_preinstalled_software_destination", error)
                })?;
            }
        }
        let mut total = 0_u64;
        for package in &packages {
            let source = prepared.join(&package.filename);
            let source_metadata = match std::fs::symlink_metadata(&source) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    // 预装软件是可选组件：某个安装包没下载下来只跳过它，不让整次安装失败。
                    log::warn!(
                        "[PREINSTALL] 预装软件 {} 不存在，已跳过: {error}",
                        package.filename
                    );
                    continue;
                }
                Err(error) => return Err(Self::error("inspect_prepared_software", error)),
            };
            if !source_metadata.is_file()
                || source_metadata.file_type().is_symlink()
                || source_metadata.len() == 0
            {
                return Err(InstallBackendError::new(
                    "unsafe_prepared_software_file",
                    format!("{} is not an ordinary non-empty file", source.display()),
                ));
            }
            let length = source_metadata.len();
            let letter = scatter.choose_for_unit(length, length);
            let directory = scatter
                .data_dir_for(letter)
                .map_err(|error| Self::error("prepare_scattered_software_directory", error))?
                .join("preinstalled_software");
            std::fs::create_dir_all(&directory)
                .map_err(|error| Self::error("create_preinstalled_software_destination", error))?;
            let target = directory.join(&package.filename);
            let mut input = File::open(&source)
                .map_err(|error| Self::error("open_prepared_software", error))?;
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|error| Self::error("create_staged_software", error))?;
            let copied = std::io::copy(&mut input, &mut output)
                .map_err(|error| Self::error("copy_preinstalled_software", error))?;
            output
                .flush()
                .and_then(|_| output.sync_all())
                .map_err(|error| Self::error("flush_staged_software", error))?;
            drop(output);
            let target_length = std::fs::symlink_metadata(&target)
                .map_err(|error| Self::error("inspect_staged_software", error))?
                .len();
            if copied != length || target_length != length {
                return Err(InstallBackendError::new(
                    "staged_software_readback_mismatch",
                    format!("staged installer readback failed for {}", package.name),
                ));
            }
            scatter.record_placed(letter, length);
            total = total.saturating_add(length);
        }
        if total != expected_total {
            return Err(InstallBackendError::new(
                "staged_software_budget_mismatch",
                format!("downloaded {expected_total} bytes but staged {total} bytes"),
            ));
        }
        self.prepared_software_directory = None;
        Ok(())
    }

    pub(super) fn stage_preinstalled_software_for_pe(
        &mut self,
        _intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        if self.scattered_staging.is_some() {
            return self.stage_preinstalled_software_scattered();
        }
        let destination = Path::new(&self.data_dir()?).join("preinstalled_software");
        let packages = self.prepared_software_packages.as_deref().ok_or_else(|| {
            InstallBackendError::new(
                "preinstalled_software_subset_missing",
                "preinstalled software download result is missing",
            )
        })?;
        let actual = self.copy_prepared_software_to(&destination, packages)?;
        if actual != self.prepared_software_bytes {
            return Err(InstallBackendError::new(
                "staged_software_budget_mismatch",
                format!(
                    "downloaded {} bytes but staged {actual} bytes",
                    self.prepared_software_bytes
                ),
            ));
        }
        self.prepared_software_directory = None;
        Ok(())
    }

    pub(super) fn stage_preinstalled_software_for_direct(
        &mut self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let packages = &intent.options.advanced_options.preinstalled_software;
        if packages.is_empty() {
            self.direct_staged_software = Some(Vec::new());
            return Ok(());
        }
        let scripts = Path::new(&self.target).join("LetRecovery_Scripts");
        let destination = scripts.join(lr_core::software_install::STAGING_DIRECTORY_NAME);
        if self.prepared_software_directory.is_some() {
            let prepared_packages =
                self.prepared_software_packages.as_deref().ok_or_else(|| {
                    InstallBackendError::new(
                        "preinstalled_software_subset_missing",
                        "preinstalled software download result is missing",
                    )
                })?;
            let actual = self.copy_prepared_software_to(&destination, prepared_packages)?;
            if actual != self.prepared_software_bytes {
                return Err(InstallBackendError::new(
                    "direct_staged_software_size_mismatch",
                    format!(
                        "downloaded {} bytes but copied {actual} bytes",
                        self.prepared_software_bytes
                    ),
                ));
            }
            self.prepared_software_directory = None;
            self.direct_staged_software = Some(prepared_packages.to_vec());
        } else {
            if destination.exists() {
                std::fs::remove_dir_all(&destination).map_err(|error| {
                    Self::error("clear_direct_preinstalled_software_destination", error)
                })?;
            }
            let batch = Self::download_software_packages(
                &destination,
                packages,
                InstallExecutionPhase::StageDirectPreinstalledSoftware,
                reporter,
                cancellation,
            )?;
            if !batch.failures.is_empty() {
                // The Windows image and boot files already exist. Transient package-host failures
                // are isolated after bounded retries and must not convert a bootable installation
                // into a total failure. The exact successful subset is embedded into first logon.
                log::warn!(
                    "[PREINSTALL SOFTWARE] phase=post_destructive status=warning selected={} staged={} skipped={} detail={}",
                    packages.len(),
                    batch.packages.len(),
                    batch.failures.len(),
                    batch.failures.join("; ")
                );
            }
            self.prepared_software_bytes = batch.total_bytes;
            if batch.packages.is_empty() {
                match std::fs::remove_dir(&destination) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => log::warn!(
                        "[PREINSTALL SOFTWARE] optional empty staging directory cleanup failed for {}: {error}",
                        destination.display()
                    ),
                }
            }
            self.direct_staged_software = Some(batch.packages);
        }
        Ok(())
    }
}
