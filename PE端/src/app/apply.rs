//! Only an explicit, typed out-of-space result may consume an authorized retry.
use super::payload::cleanup_target_private_pe_residue;
use super::*;
use lr_core::wimlib::CompactMode;

pub(super) fn apply_system_image(
    mut session: InstallSession,
    image_path: String,
    exact_image_spans: Vec<PathBuf>,
    format_target: bool,
    personal_files_prepared: bool,
    apply_ladder: Vec<Option<CompactMode>>,
) {
    let InstallSession {
        ref tx,
        ref config,
        ref target_partition,
        expected_target,
        ref mut terminal_log,
        ..
    } = session;
    let apply_dir = format!("{}\\", target_partition);

    log::info!(
        "event=image.apply_requested index={} ghost={} parts={} formatted={format_target}",
        config.volume_index,
        config.is_gho,
        exact_image_spans.len()
    );
    if !format_target {
        if let Err(error) =
            DiskManager::verify_partition_volume_identity(target_partition, expected_target)
        {
            log::error!("event=install.failed phase=apply code=target_binding");
            let _ = tx.send(WorkerMessage::Failed(tr!(
                "首次写入前目标分区物理身份已变化，安装已停止: {}",
                error
            )));
            return;
        }
        // Applying without formatting still overwrites the old installation. Disable rollback
        // immediately before the image engine receives the target path.
        if !personal_files_prepared {
            log::warn!(
                "[PE INSTALL] irreversible boundary entered: first image write is about to start; old-system rollback is disabled"
            );
            if let Err(error) = cleanup_target_private_pe_residue(target_partition) {
                log::error!("event=install.failed phase=apply code=residue_cleanup");
                let _ = tx.send(WorkerMessage::Failed(tr!(
                    "清理目标分区上次任务遗留的 PE 文件失败: {}",
                    error
                )));
                return;
            }
        }
    }
    // 创建进度通道
    let (progress_tx, progress_rx) = channel::<DismProgress>();
    let tx_clone = tx.clone();

    // 启动进度监控线程
    let progress_handle = thread::spawn(move || {
        while let Ok(progress) = progress_rx.recv() {
            let _ = tx_clone.send(WorkerMessage::SetProgress(progress.percentage));
        }
    });

    let apply_result = if config.is_gho {
        // GHO镜像使用Ghost
        let ghost = Ghost::new();
        let partitions = DiskManager::get_partitions().unwrap_or_default();
        ghost.restore_image_to_letter(
            &image_path,
            target_partition,
            &partitions,
            Some(progress_tx),
        )
    } else {
        // WIM/ESD：按释放方式阶梯写入。格式化路径下若磁盘写满，重新格式化后换用更省空间的
        // WOF 紧凑文件重试；目标已经格式化，重试不会再损失任何数据，只会提高装下的机会。
        let dism = Dism::new();
        let result = apply_with_capacity_retry(
            &apply_ladder,
            format_target,
            |mode| {
                if mode.is_some() {
                    let _ = tx.send(WorkerMessage::SetStatus(tr!(
                        "目标分区空间紧张，正在以压缩方式释放镜像..."
                    )));
                }
                dism.apply_image_with_mode(
                    &image_path,
                    &exact_image_spans,
                    &apply_dir,
                    config.volume_index,
                    mode,
                    Some(progress_tx.clone()),
                )
            },
            || {
                let label =
                    (!config.volume_label.is_empty()).then_some(config.volume_label.as_str());
                DiskManager::format_partition_with_label(target_partition, expected_target, label)
                    .map(|_| ())
            },
        );
        drop(progress_tx);
        result
    };

    // 等待进度监控线程结束
    let _ = progress_handle.join();

    if let Err(e) = apply_result {
        log::error!(
            "event=install.failed phase=apply code=apply_image cause={}",
            lr_core::operation::redact_log_text(&e.to_string())
        );
        let _ = tx.send(WorkerMessage::Failed(tr!("释放镜像失败: {}", e)));
        return;
    }
    log::info!("event=image.target_available");
    terminal_log.mark_target_system_available();
    let _ = tx.send(WorkerMessage::SetProgress(100));

    super::finalize::finish_deployment(session, apply_dir);
}

/// The first format has already been authorized and completed. Never derive
/// permission to repeat it from localized text, an earlier engine, or the
/// nested OS cause of a failed cleanup. The outer typed error owns the verdict.
fn apply_with_capacity_retry(
    modes: &[Option<CompactMode>],
    formatted: bool,
    mut apply: impl FnMut(Option<CompactMode>) -> anyhow::Result<()>,
    mut reformat: impl FnMut() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let mut attempt = 0;
    loop {
        let mode = modes.get(attempt).copied().flatten();
        let label = mode.map_or("normal", CompactMode::label);
        log::info!(
            "event=image.attempt_started attempt={} mode={label}",
            attempt + 1
        );
        let Err(error) = apply(mode) else {
            log::info!(
                "event=image.attempt_completed attempt={} mode={label}",
                attempt + 1
            );
            return Ok(());
        };
        let full = error
            .downcast_ref::<lr_core::wim_engine::ApplyError>()
            .is_some_and(lr_core::wim_engine::ApplyError::is_target_full);
        let retry = formatted && full && attempt + 1 < modes.len();
        log::warn!("event=image.attempt_failed attempt={} mode={label} target_full={full} retry={retry} cause={error:#}",attempt+1);
        if !retry {
            return Err(error);
        }
        if let Err(secondary) = reformat() {
            return Err(lr_core::operation::Failure::new(error)
                .with_recovery(Err(secondary.context("reformat before compact extraction")))
                .into());
        }
        attempt += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lr_core::wim_engine::{ApplyError, ApplyStep};
    use std::cell::RefCell;

    const MODES: &[Option<CompactMode>] =
        &[None, Some(CompactMode::Xpress4k), Some(CompactMode::Lzx)];

    fn api(step: ApplyStep, code: i32) -> ApplyError {
        ApplyError::Win32 {
            step,
            source: std::io::Error::from_raw_os_error(code),
        }
    }

    #[test]
    fn format_only_occurs_between_an_authorized_capacity_failure_and_the_next_mode() {
        let trace = RefCell::new(Vec::new());
        apply_with_capacity_retry(
            MODES,
            true,
            |mode| {
                trace
                    .borrow_mut()
                    .push(mode.map_or("normal", CompactMode::label));
                if mode.is_none() {
                    Err(anyhow::Error::new(api(ApplyStep::Extract, 112)).context("applying image"))
                } else {
                    Ok(())
                }
            },
            || {
                trace.borrow_mut().push("format");
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(trace.into_inner(), ["normal", "format", "XPRESS4K"]);
    }

    #[test]
    fn write_or_setup_failure_and_missing_authority_cannot_restart_extraction() {
        let text = "failed to write data; os error 112; not enough space; 磁盘空间不足; 错误码 72";
        for err in [
            anyhow::anyhow!(text),
            ApplyError::Wimlib {
                step: ApplyStep::Extract,
                code: 72,
                detail: text.into(),
            }
            .into(),
            api(ApplyStep::Configure, 112).into(),
            api(ApplyStep::Extract, 5).into(),
            ApplyError::Cancelled(Some(Box::new(api(ApplyStep::Extract, 39)))).into(),
            ApplyError::Fallback {
                first: Box::new(api(ApplyStep::Extract, 112)),
                last: Box::new(api(ApplyStep::Open, 112)),
            }
            .into(),
            ApplyError::Cleanup {
                primary: Box::new(api(ApplyStep::Extract, 112)),
                cleanup: Box::new(api(ApplyStep::CloseImage, 5)),
            }
            .into(),
        ] {
            let original = err.to_string();
            let mut once = Some(err);
            let result = apply_with_capacity_retry(
                MODES,
                true,
                |_| Err(once.take().expect("second write")),
                || panic!("unauthorized format"),
            );
            assert_eq!(result.unwrap_err().to_string(), original);
        }
        for (modes, formatted) in [(MODES, false), (&MODES[2..], true)] {
            let failure = apply_with_capacity_retry(
                modes,
                formatted,
                |_| Err(api(ApplyStep::Extract, 39).into()),
                || panic!("unauthorized format"),
            )
            .unwrap_err();
            assert!(failure
                .downcast_ref::<ApplyError>()
                .unwrap()
                .is_target_full());
        }
    }

    #[test]
    fn reformat_failure_retains_the_actual_apply_error_and_stops() {
        use lr_core::operation::{Failure, Recovery};
        let err = apply_with_capacity_retry(
            MODES,
            true,
            |mode| {
                assert_eq!(mode, None);
                Err(api(ApplyStep::Extract, 112).into())
            },
            || Err(std::io::Error::from_raw_os_error(5).into()),
        )
        .unwrap_err();
        let stopped = err.downcast_ref::<Failure>().unwrap();
        assert!(stopped
            .primary()
            .downcast_ref::<ApplyError>()
            .unwrap()
            .is_target_full());
        let Recovery::Failed(error) = stopped.recovery() else {
            panic!("lost reformat cause")
        };
        assert_eq!(
            error
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error(),
            Some(5)
        );
    }
}
