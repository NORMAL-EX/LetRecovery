use super::*;

fn map_apply_failure(error: anyhow::Error) -> InstallBackendError {
    if error
        .downcast_ref::<lr_core::wim_engine::ApplyError>()
        .is_some_and(lr_core::wim_engine::ApplyError::is_cancelled)
    {
        log::info!(
            "event=image.cancelled cause={}",
            lr_core::operation::redact_log_text(&format!("{error:#}"))
        );
        InstallBackendError::cancelled("WIM apply was cancelled")
    } else {
        InstallBackendError::from_source("apply_wim", error)
    }
}

impl ProductionInstallBackend {
    pub(super) fn apply_wim(
        &self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        if cancellation.is_cancelled() {
            return Err(InstallBackendError::cancelled(
                "WIM apply was cancelled before it started",
            ));
        }
        let (progress_tx, progress_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let image = self.immutable_image_path(intent);
        let target = format!("{}\\", self.target);
        let volume_index = intent.volume_index;
        Self::report(
            reporter,
            InstallExecutionPhase::ApplyWimImage,
            0,
            crate::tr!("正在启动镜像释放引擎..."),
        );
        let apply_cancel = Arc::new(AtomicBool::new(false));
        let apply_cancel_for_worker = Arc::clone(&apply_cancel);
        std::thread::spawn(move || {
            let result = crate::core::dism::Dism::new().apply_image_cancellable(
                &image,
                &target,
                volume_index,
                Some(progress_tx),
                Some(apply_cancel_for_worker),
            );
            let _ = result_tx.send(result);
        });
        let mut cancellation_reported = false;
        loop {
            while let Ok(progress) = progress_rx.try_recv() {
                Self::report(
                    reporter,
                    InstallExecutionPhase::ApplyWimImage,
                    progress.percentage,
                    progress.status,
                );
            }
            match result_rx.try_recv() {
                Ok(result) => {
                    while let Ok(progress) = progress_rx.try_recv() {
                        Self::report(
                            reporter,
                            InstallExecutionPhase::ApplyWimImage,
                            progress.percentage,
                            progress.status,
                        );
                    }
                    return result.map_err(map_apply_failure);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(InstallBackendError::new(
                        "apply_wim_worker_disconnected",
                        "the WIM apply worker ended without a result",
                    ));
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if cancellation.is_cancelled() && !cancellation_reported {
                cancellation_reported = true;
                apply_cancel.store(true, Ordering::SeqCst);
                Self::report(
                    reporter,
                    InstallExecutionPhase::ApplyWimImage,
                    0,
                    crate::tr!("已请求取消；镜像引擎将在安全点停止。"),
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    pub(super) fn apply_ghost(
        &self,
        intent: &StartInstallIntent,
        reporter: &mut dyn InstallExecutionReporter,
        cancellation: &dyn InstallCancellation,
    ) -> Result<(), InstallBackendError> {
        let ghost = crate::core::ghost::Ghost::new();
        if !ghost.is_available() {
            return Err(InstallBackendError::new(
                "ghost_unavailable",
                "Ghost executable is unavailable",
            ));
        }
        let cancel_flag = ghost.get_cancel_flag();
        let (progress_tx, progress_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let image = self.immutable_image_path(intent);
        let target = self.target.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let result =
                ghost.restore_image_to_letter(&image, &target, &partitions, Some(progress_tx));
            let _ = result_tx.send(result);
        });
        loop {
            while let Ok(progress) = progress_rx.try_recv() {
                Self::report(
                    reporter,
                    InstallExecutionPhase::ApplyGhostImage,
                    progress.percentage,
                    progress.status,
                );
            }
            match result_rx.try_recv() {
                Ok(result) => {
                    return result.map_err(|error| Self::error("apply_ghost", error));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(InstallBackendError::new(
                        "apply_ghost_worker_disconnected",
                        "the Ghost worker ended without a result",
                    ));
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if cancellation.is_cancelled() {
                cancel_flag.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lr_core::wim_engine::{ApplyError, ApplyStep};

    #[test]
    fn apply_uses_the_engine_result_even_without_a_user_cancel_flag() {
        for (code, cancelled) in [(76, true), (72, false)] {
            let source = ApplyError::Wimlib {
                step: ApplyStep::Extract,
                code,
                detail: "operation cancelled".into(),
            };
            let failure = map_apply_failure(anyhow::Error::new(source).context("apply"));
            assert_eq!(failure.is_cancelled(), cancelled);
            if !cancelled {
                assert!(matches!(
                    failure.detail.primary().downcast_ref::<ApplyError>(),
                    Some(ApplyError::Wimlib { code: 72, .. })
                ));
            }
        }
        let source = ApplyError::Win32 {
            step: ApplyStep::Extract,
            source: std::io::Error::from_raw_os_error(1223),
        };
        assert!(map_apply_failure(source.into()).is_cancelled());
        assert!(!map_apply_failure(anyhow::anyhow!("ERROR_CANCELLED 1223")).is_cancelled());
    }
}
