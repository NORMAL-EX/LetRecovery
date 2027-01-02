// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use lr_core::backup_handoff::BackupOutputPolicy;

use crate::app::WorkerMessage;
use crate::core::config::{
    AuthenticatedOperationConfig, AuthenticatedOperationTask, BackupConfig, BackupFormat,
};
use crate::core::dism::{Dism, DismProgress};
use crate::tr;
use crate::ui::progress::BackupStep;
use crate::utils::reboot_pe;

struct ReboundBackupPaths {
    source_root: String,
    target: PathBuf,
    /// 源分区、保存位置所在分区的磁盘号和起始位置：Ghost 不认卷路径，要按它们找编号和盘符
    source: (u32, u64),
    destination: (u32, u64),
}

pub(crate) fn execute_backup_workflow(
    tx: Sender<WorkerMessage>,
    authenticated_handoff: crate::core::config::AuthenticatedOperationGuard,
) {
    log::info!("========== 开始严格 LRBK2 PE 备份流程 ==========");
    let authenticated_task = match authenticated_handoff.into_task() {
        Ok(task) => task,
        Err(error) => {
            let _ = tx.send(WorkerMessage::Failed(tr!("备份任务认证失效: {}", error)));
            return;
        }
    };
    if let Err(error) = run_backup_workflow(&tx, authenticated_task) {
        log::error!("[PE BACKUP] {error:#}");
        let _ = tx.send(WorkerMessage::Failed(tr!("备份失败: {}", error)));
    }
}

fn run_backup_workflow(
    tx: &Sender<WorkerMessage>,
    authenticated_task: AuthenticatedOperationTask,
) -> Result<()> {
    let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::ReadConfig));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("正在读取并验证备份任务...")));
    let config = match authenticated_task.config() {
        AuthenticatedOperationConfig::Backup(config) => config.clone(),
        _ => anyhow::bail!("authenticated task is not a backup operation"),
    };
    log::info!("[PE BACKUP] authenticated language={}", config.language);
    let handoff = config
        .handoff
        .as_ref()
        .context("LRBK2 authorization is absent")?;
    #[cfg(feature = "ci-automation")]
    crate::register_ci_authenticated_backup_context(&config.name);
    lr_core::set_active_engine(lr_core::WimEngine::from_u8(config.wim_engine));
    let selected_engine = lr_core::active_engine();
    log::info!(
        "[PE BACKUP] configured WIM capture engine={}",
        selected_engine.name()
    );
    let bound = rebind_backup_paths(&config)?;
    log::info!(
        "[PE BACKUP] session={} source={} destination={} policy={}",
        handoff.session_id,
        bound.source_root,
        bound.target.display(),
        handoff.output_policy.as_str()
    );
    let _ = tx.send(WorkerMessage::SetProgress(100));
    let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::CaptureImage));
    let program = if config.format == BackupFormat::Gho {
        "Ghost"
    } else {
        selected_engine.name()
    };
    let _ = tx.send(WorkerMessage::SetStatus(tr!(
        "正在使用 {} 捕获系统镜像...",
        program
    )));

    // The one-shot WIM/SDI and BCD objects are required only to reach this already-running X:
    // environment. Remove the exact authenticated session before scanning the source volume. This
    // both closes the PE lifecycle and prevents the running Windows volume's private
    // LetRecovery_PE directory from entering the backup image.
    authenticated_task.verify_unchanged()?;
    crate::cleanup_persistent_pe_boot_payload(authenticated_task.guard())
        .context("clean the authenticated private PE boot payload before backup capture")?;
    require_private_pe_payload_absent_from_source(&bound.source_root)?;

    match config.format {
        BackupFormat::Swm => write_swm_set(&config, &bound, tx)?,
        BackupFormat::Gho => write_ghost_set(&config, &bound, tx)?,
        BackupFormat::Wim | BackupFormat::Esd => {
            let (progress_tx, progress_rx) = channel::<DismProgress>();
            let progress_messages = tx.clone();
            let relay = thread::spawn(move || {
                while let Ok(progress) = progress_rx.recv() {
                    let _ = progress_messages.send(WorkerMessage::SetProgress(progress.percentage));
                }
            });
            let capture_result = capture_and_publish(&config, &bound, Some(progress_tx));
            let _ = relay.join();
            capture_result?;
        }
    }

    let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::VerifyBackup));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("备份已通过检查并保存")));
    // The completed staged bytes were semantically verified before publication, then hashed and
    // renamed by the same locked CAS handle. Reopening the target by pathname here would add a
    // post-commit failure/race window without strengthening that proof.
    authenticated_task.verify_unchanged()?;
    let _ = tx.send(WorkerMessage::SetProgress(100));

    let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::Cleanup));
    let _ = tx.send(WorkerMessage::SetStatus(tr!("正在清理本次备份会话文件...")));
    authenticated_task
        .cleanup_public_control_files()
        .context("delete the exact authenticated LRBK2 config and marker")?;
    let _ = tx.send(WorkerMessage::SetProgress(100));
    let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::Complete));
    let skipped = lr_core::backup_skips::take();
    if skipped.is_empty() {
        let _ = tx.send(WorkerMessage::Completed);
        log::info!("========== LRBK2 PE 备份流程完成 ==========");
        thread::sleep(Duration::from_secs(3));
    } else {
        // 少了文件一定要让人看到：说明多停一会儿，清单留在备份旁边，重启以后还能看
        let _ = tx.send(WorkerMessage::CompletedWithWarning(skipped_warning(
            &bound.target,
            &skipped,
        )));
        log::warn!(
            "========== LRBK2 PE 备份流程完成，跳过了 {} 个文件 ==========",
            skipped.len()
        );
        thread::sleep(Duration::from_secs(20));
    }
    reboot_pe();
    Ok(())
}

/// 有文件打不开、没有备份时给用户看的话；同时把清单写在备份旁边
fn skipped_warning(target: &Path, skipped: &[lr_core::backup_skips::SkippedFile]) -> String {
    let count = skipped.len();
    let heading = tr!("备份时有 {} 个文件打不开，备份里没有它们：", count);
    match lr_core::backup_skips::save_list(target, &heading, skipped) {
        Ok(path) => {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            tr!(
                "有 {} 个文件打不开，备份里没有它们。清单在备份旁边的 {} 里。20 秒后重启。",
                count,
                name
            )
        }
        Err(error) => {
            log::warn!("[PE BACKUP] 写不了跳过文件的清单: {error}");
            tr!(
                "有 {} 个文件打不开，备份里没有它们，第一个是 {}。20 秒后重启。",
                count,
                skipped[0].path
            )
        }
    }
}

fn require_private_pe_payload_absent_from_source(source_root: &str) -> Result<()> {
    let path = PathBuf::from(source_root).join(lr_core::branding::PE_DIR_NAME);
    match std::fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error)
            .with_context(|| format!("inspect private PE payload root {}", path.display())),
        Ok(_) => anyhow::bail!(
            "private PE payload root still exists before capture: {}",
            path.display()
        ),
    }
}

fn rebind_backup_paths(config: &BackupConfig) -> Result<ReboundBackupPaths> {
    let handoff = config.handoff.as_ref().context("missing LRBK2 handoff")?;
    let disk_numbers = lr_core::windows_storage::physical_disk_numbers()
        .context("enumerate complete physical disk inventory")?;
    let (candidates, skipped) = lr_core::backup_handoff::collect_readable_layouts(
        disk_numbers,
        lr_core::windows_storage::disk_layout_snapshot,
    );
    let (source_disk, destination_disk) =
        lr_core::backup_handoff::bind_unique_backup_volumes(handoff, &candidates)
            .with_context(|| format!("unreadable disks: [{}]", skipped.join("; ")))?;
    let source_root = lr_core::windows_storage::volume_guid_path_for_partition(
        source_disk,
        handoff.source.partition_offset_bytes,
    )
    .context("resolve source volume GUID")?;
    let destination_root = lr_core::windows_storage::volume_guid_path_for_partition(
        destination_disk,
        handoff.destination.partition_offset_bytes,
    )
    .context("resolve destination volume GUID")?;
    require_accessible_volume(&source_root).context("source BitLocker access gate")?;
    require_accessible_volume(&destination_root).context("destination BitLocker access gate")?;
    Ok(ReboundBackupPaths {
        source_root,
        target: PathBuf::from(&destination_root).join(&handoff.destination_relative_path),
        source: (source_disk, handoff.source.partition_offset_bytes),
        destination: (destination_disk, handoff.destination.partition_offset_bytes),
    })
}

fn require_accessible_volume(path: &str) -> Result<()> {
    use lr_core::fveapi::{FveError, FveLockStatus};

    let api = lr_core::fveapi::FveApi::instance()
        .map_err(|error| anyhow::anyhow!("load BitLocker status API: {error}"))?;
    match api.get_status_by_path(path) {
        Ok(info) if info.lock_status != FveLockStatus::Locked => Ok(()),
        Err(FveError::NotEncrypted) | Err(FveError::NotBitLockerVolume) => Ok(()),
        Ok(info) => anyhow::bail!(
            "volume remains inaccessible after BitLocker handoff unlock (status={:?})",
            info.lock_status
        ),
        Err(error) => anyhow::bail!("cannot verify BitLocker volume accessibility: {error}"),
    }
}

/// 把一组文件的备份走到哪一步告诉界面
fn report_step(tx: &Sender<WorkerMessage>, step: lr_core::backup_file_set::Step) {
    use lr_core::backup_file_set::Step;
    let status = match step {
        Step::Capture(_) => None,
        Step::Split(_) => Some(tr!("正在拆分镜像...")),
        Step::Check => Some(tr!("正在检查备份...")),
        Step::Publish => Some(tr!("正在保存备份...")),
    };
    if step == Step::Check {
        let _ = tx.send(WorkerMessage::SetBackupStep(BackupStep::VerifyBackup));
    }
    if let Some(status) = status {
        let _ = tx.send(WorkerMessage::SetStatus(status));
    }
    let _ = tx.send(WorkerMessage::SetProgress(step.overall()));
}

/// SWM：先写出整个镜像，再拆成几个文件（见 backup_file_set）
fn write_swm_set(
    config: &BackupConfig,
    bound: &ReboundBackupPaths,
    tx: &Sender<WorkerMessage>,
) -> Result<()> {
    use lr_core::backup_file_set::{write_swm, Destination, Step, SwmBackup};

    let handoff = config.handoff.as_ref().context("missing LRBK2 handoff")?;
    let session = lr_core::handoff_auth::SessionId::parse(&handoff.session_id)
        .context("validate backup publication session")?;
    let report = |step: Step| report_step(tx, step);
    let backup = SwmBackup {
        to: Destination {
            target: &bound.target,
            session: &session,
            base: handoff.base_file.as_ref(),
        },
        part_mb: config.swm_split_size,
        name: &config.name,
        description: &config.description,
    };
    write_swm(&backup, &report, |whole| {
        let (sender, receiver) = channel::<DismProgress>();
        thread::scope(|scope| {
            scope.spawn(move || {
                while let Ok(progress) = receiver.recv() {
                    report(Step::Capture(progress.percentage));
                }
            });
            Dism::new().capture_image_staged(
                &whole.to_string_lossy(),
                &bound.source_root,
                &config.name,
                &config.description,
                false,
                Some(sender),
            )
        })
    })
    .map_err(
        |error| match error.downcast_ref::<lr_core::backup_file_set::NotEnoughSpace>() {
            Some(space) => {
                let missing = space.missing as f64 / 1024.0 / 1024.0 / 1024.0 + 0.05;
                let missing = format!("{missing:.1}");
                anyhow::Error::msg(tr!(
                    "保存位置的空间不足：拆分镜像还需要 {} GB。请换到剩余空间更多的分区，或改用 WIM 格式。",
                    missing
                ))
            }
            None => error,
        },
    )
}

/// Ghost：由 PE 里的 ghost64.exe 写镜像。它只认盘符，按分区位置找到盘符再交给它
fn write_ghost_set(
    config: &BackupConfig,
    bound: &ReboundBackupPaths,
    tx: &Sender<WorkerMessage>,
) -> Result<()> {
    use lr_core::backup_file_set::{write_ghost, Destination, GhostBackup, Step};

    let ghost = crate::core::ghost::Ghost::new();
    if !ghost.is_available() {
        anyhow::bail!(tr!("Ghost工具不可用"));
    }
    let handoff = config.handoff.as_ref().context("missing LRBK2 handoff")?;
    let session = lr_core::handoff_auth::SessionId::parse(&handoff.session_id)
        .context("validate backup publication session")?;
    let (disk, offset) = bound.destination;
    let letter = lr_core::windows_storage::assigned_drive_letters_for_partition(disk, offset)
        .context("find the drive letter of the backup destination")?
        .into_iter()
        .next()
        .context("the backup destination has no drive letter in WinPE")?;
    let home = PathBuf::from(format!("{letter}:\\"));
    let target = home.join(&handoff.destination_relative_path);
    let (disk, offset) = bound.source;
    let source = lr_core::ghost_dump::Source::locate(disk, offset, bound.source_root.as_ref())?;
    let never = std::sync::atomic::AtomicBool::new(false);
    write_ghost(
        &GhostBackup {
            to: Destination {
                target: &target,
                session: &session,
                base: handoff.base_file.as_ref(),
            },
            home: &home,
            used_bytes: source.used_bytes,
        },
        &|step| report_step(tx, step),
        |image| {
            lr_core::ghost_dump::dump(ghost.command(), source, image, &never, &|percent| {
                report_step(tx, Step::Capture(percent));
            })
        },
        |image| lr_core::ghost_dump::check(ghost.command(), image),
    )
}

/// 备份位置是 exFAT / FAT32：没有访问权限和稳定的文件编号，用“临时文件 + 改名”（见 backup_plain_publish）
fn capture_and_publish_plain(
    config: &BackupConfig,
    bound: &ReboundBackupPaths,
    policy: BackupOutputPolicy,
    progress: Option<Sender<DismProgress>>,
) -> Result<()> {
    log::info!("[PE BACKUP] 备份位置不支持访问权限，使用普通写入方式");
    let solid = match config.format {
        BackupFormat::Wim => false,
        BackupFormat::Esd => true,
        _ => anyhow::bail!("SWM and Ghost backups are written as a file set"),
    };
    let append = policy == BackupOutputPolicy::Append;
    let publish = lr_core::backup_plain_publish::PlainPublish::prepare(
        &bound.target,
        policy == BackupOutputPolicy::Create,
        append,
    )?;
    let written = (|| -> Result<()> {
        let base = if append {
            Some(
                Dism::read_verified_backup_catalog(publish.staged())
                    .context("inspect the existing backup before appending")?,
            )
        } else {
            None
        };
        Dism::new().capture_image_staged(
            &publish.staged().to_string_lossy(),
            &bound.source_root,
            &config.name,
            &config.description,
            solid,
            progress,
        )?;
        let completed = Dism::read_verified_backup_catalog(publish.staged())
            .context("verify completed PE backup staging")?;
        match base.as_ref() {
            Some(base) => lr_core::backup_image_catalog::verify_append_catalog(
                base,
                &completed,
                &config.name,
                &config.description,
            ),
            None => lr_core::backup_image_catalog::verify_fresh_catalog(
                &completed,
                &config.name,
                &config.description,
            ),
        }
        .context("verify completed PE backup catalog semantics")?;
        publish.commit()
    })();
    if written.is_err() {
        publish.discard();
    }
    written
}

fn capture_and_publish(
    config: &BackupConfig,
    bound: &ReboundBackupPaths,
    progress: Option<Sender<DismProgress>>,
) -> Result<()> {
    let parent = bound
        .target
        .parent()
        .context("backup destination has no parent")?;
    let metadata =
        std::fs::symlink_metadata(parent).context("inspect backup destination parent")?;
    if !metadata.file_type().is_dir() || metadata.file_type().is_symlink() {
        anyhow::bail!("backup destination parent is not a plain directory");
    }
    let handoff = config.handoff.as_ref().context("missing LRBK2 handoff")?;
    if lr_core::backup_plain_publish::needs_plain_publish(parent) {
        return capture_and_publish_plain(config, bound, handoff.output_policy, progress);
    }
    use lr_core::backup_atomic_publish::ExistingPublishKind;
    let existing_kind = match handoff.output_policy {
        BackupOutputPolicy::Create => None,
        BackupOutputPolicy::Replace => Some(ExistingPublishKind::Replace),
        BackupOutputPolicy::Append => Some(ExistingPublishKind::Append),
    };
    let session_id = lr_core::handoff_auth::SessionId::parse(&handoff.session_id)
        .context("validate backup publication session")?;
    let target_name = bound
        .target
        .file_name()
        .and_then(|value| value.to_str())
        .context("backup destination filename is not valid Unicode")?
        .to_owned();
    let staged_extension = bound
        .target
        .extension()
        .and_then(|value| value.to_str())
        .context("backup destination omits its image extension")?
        .to_ascii_lowercase();
    if let Some(recovery_session) =
        lr_core::backup_atomic_publish::SecurePublishSession::open_if_present(parent, &session_id)
            .context("inspect interrupted PE backup publication")?
    {
        let outcome = match existing_kind {
            Some(kind) => lr_core::backup_atomic_publish::recover_existing(
                &recovery_session,
                kind,
                &target_name,
                &staged_extension,
            ),
            None => lr_core::backup_atomic_publish::recover_create(
                &recovery_session,
                &target_name,
                &staged_extension,
            ),
        }
        .context("recover interrupted PE backup publication")?;
        if outcome == lr_core::backup_atomic_publish::RecoveryOutcome::Committed {
            if let Err(error) = recovery_session.remove_empty() {
                log::warn!(
                    "committed PE backup was recovered but its empty private session remains: {error}"
                );
            }
            return Ok(());
        }
        recovery_session
            .remove_empty()
            .context("remove rolled-back PE backup publication session")?;
    }

    if existing_kind.is_none() && bound.target.exists() {
        anyhow::bail!("create-only destination appeared before capture");
    }

    let mut publish_session =
        lr_core::backup_atomic_publish::SecurePublishSession::create(parent, &session_id)
            .context("create secure PE backup publication session")?;
    let staged = publish_session
        .path()
        .join(format!("staged.{staged_extension}"));
    #[cfg(all(windows, feature = "ci-automation"))]
    ci_probe_backup_namespace(publish_session.path(), parent, "before-capture");
    let (existing_preparation, append_base_catalog) = match existing_kind {
        Some(kind) => {
            let prepared = (|| -> Result<_> {
                let mut preparation = publish_session
                    .prepare_existing_copy(&target_name, &staged_extension)
                    .context("prepare locked existing PE backup copy")?;
                let expected = handoff
                    .base_file
                    .as_ref()
                    .context("existing PE backup authorization omits its base identity")?;
                let observed = preparation.old_expectation();
                if observed.length != expected.length_bytes || observed.sha256 != expected.sha256 {
                    anyhow::bail!(
                        "locked existing PE backup does not match its authenticated base identity"
                    );
                }
                let base_catalog = match kind {
                    ExistingPublishKind::Append => Some(
                        publish_session
                            .inspect_prepared_staged(&mut preparation, |path| {
                                Dism::read_verified_backup_catalog(path)
                            })
                            .context("inspect locked PE append base catalog")?,
                    ),
                    ExistingPublishKind::Replace => {
                        publish_session
                            .discard_copied_staged_for_replace(&mut preparation)
                            .context("reset copied PE staging for replacement")?;
                        None
                    }
                };
                Ok((preparation, base_catalog))
            })();
            match prepared {
                Ok((preparation, base_catalog)) => (Some(preparation), base_catalog),
                Err(error) => {
                    let cleanup = lr_core::backup_atomic_publish::recover_existing(
                        &publish_session,
                        kind,
                        &target_name,
                        &staged_extension,
                    )
                    .and_then(|_| publish_session.remove_empty());
                    return match cleanup {
                        Ok(()) => Err(error),
                        Err(cleanup_error) => Err(anyhow::anyhow!(
                            "{error:#}; exact existing-session rollback also failed: {cleanup_error:#}"
                        )),
                    };
                }
            }
        }
        None => (None, None),
    };
    let staged_text = staged.to_string_lossy();
    let dism = Dism::new();
    let capture_result = match config.format {
        BackupFormat::Wim => dism.capture_image_staged(
            &staged_text,
            &bound.source_root,
            &config.name,
            &config.description,
            false,
            progress,
        ),
        BackupFormat::Esd => dism.capture_image_staged(
            &staged_text,
            &bound.source_root,
            &config.name,
            &config.description,
            true,
            progress,
        ),
        _ => anyhow::bail!("SWM and Ghost backups are written as a file set"),
    };
    let prepared = (|| -> Result<lr_core::backup_atomic_publish::FileExpectation> {
        capture_result?;
        #[cfg(all(windows, feature = "ci-automation"))]
        {
            ci_probe_backup_namespace(publish_session.path(), parent, "after-capture");
            ci_probe_backup_hard_link(&staged, parent, "after-capture");
        }
        let completed_catalog = Dism::read_verified_backup_catalog(&staged)
            .context("verify completed PE backup staging")?;
        #[cfg(all(windows, feature = "ci-automation"))]
        ci_probe_backup_hard_link(&staged, parent, "after-catalog-verification");
        match append_base_catalog.as_ref() {
            Some(base) => lr_core::backup_image_catalog::verify_append_catalog(
                base,
                &completed_catalog,
                &config.name,
                &config.description,
            ),
            None => lr_core::backup_image_catalog::verify_fresh_catalog(
                &completed_catalog,
                &config.name,
                &config.description,
            ),
        }
        .context("verify completed PE backup catalog semantics")?;
        lr_core::scoped_temp_file::restrict_to_system_and_administrators(&staged)
            .context("seal completed PE backup staging custody")?;
        let completed = publish_session
            .inspect_staged_file(&staged_extension)
            .context("lock and hash completed PE backup staging")?;
        #[cfg(all(windows, feature = "ci-automation"))]
        ci_probe_backup_hard_link(&staged, parent, "after-staged-inspection");
        Ok(completed)
    })();
    let completed = match prepared {
        Ok(completed) => completed,
        Err(error) => {
            drop(existing_preparation);
            let cleanup = match existing_kind {
                Some(kind) => lr_core::backup_atomic_publish::recover_existing(
                    &publish_session,
                    kind,
                    &target_name,
                    &staged_extension,
                ),
                None => lr_core::backup_atomic_publish::recover_create(
                    &publish_session,
                    &target_name,
                    &staged_extension,
                ),
            }
            .and_then(|_| publish_session.remove_empty());
            return match cleanup {
                Ok(()) => Err(error),
                Err(cleanup_error) => Err(anyhow::anyhow!(
                    "{error:#}; exact unprepared-session rollback also failed: {cleanup_error:#}"
                )),
            };
        }
    };
    match (existing_kind, existing_preparation) {
        (Some(kind), Some(preparation)) => lr_core::backup_atomic_publish::publish_existing(
            &mut publish_session,
            kind,
            preparation,
            completed,
        ),
        (None, None) => lr_core::backup_atomic_publish::publish_create(
            &mut publish_session,
            &target_name,
            &staged_extension,
            completed,
        ),
        _ => Err(anyhow::anyhow!(
            "PE backup publication preparation does not match its authenticated policy"
        )),
    }
    .context("publish completed PE backup with durable CAS")?;
    if let Err(error) = publish_session.remove_empty() {
        log::warn!("PE backup CAS committed but its empty private session remains: {error}");
    }
    Ok(())
}

/// Disposable-VM-only phase probe for the WinPE sharing violation seen during backup publication.
///
/// `CreateHardLinkW` is one of the exact namespace operations that failed in the real VM.  A
/// short-lived link in the final target parent tells the CI log whether the conflicting handle was
/// introduced by capture, semantic verification, or the later CAS transaction.  Production builds
/// contain neither this probe nor its temporary public name.
#[cfg(all(windows, feature = "ci-automation"))]
fn ci_probe_backup_hard_link(source: &Path, target_parent: &Path, phase: &str) {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{CreateHardLinkW, DeleteFileW};

    let probe = target_parent.join(format!(
        ".lr-ci-hardlink-probe-{}-{phase}.tmp",
        std::process::id()
    ));
    let mut source_wide = source.as_os_str().encode_wide().collect::<Vec<_>>();
    let mut probe_wide = probe.as_os_str().encode_wide().collect::<Vec<_>>();
    if source_wide.contains(&0) || probe_wide.contains(&0) {
        log::error!("[CI BACKUP HANDLE PROBE] phase={phase} path contains embedded NUL");
        return;
    }
    source_wide.push(0);
    probe_wide.push(0);
    let hard_link_failed = match unsafe {
        CreateHardLinkW(
            PCWSTR(probe_wide.as_ptr()),
            PCWSTR(source_wide.as_ptr()),
            None,
        )
    } {
        Ok(()) => {
            match unsafe { DeleteFileW(PCWSTR(probe_wide.as_ptr())) } {
                Ok(()) => log::info!(
                    "[CI BACKUP HANDLE PROBE] phase={phase} hard-link create/delete succeeded"
                ),
                Err(error) => log::error!(
                    "[CI BACKUP HANDLE PROBE] phase={phase} hard-link created but cleanup failed: {error} (HRESULT 0x{:08x})",
                    error.code().0 as u32
                ),
            };
            false
        }
        Err(error) => {
            log::error!(
                "[CI BACKUP HANDLE PROBE] phase={phase} CreateHardLinkW failed: {error} (HRESULT 0x{:08x})",
                error.code().0 as u32
            );
            true
        }
    };

    if phase == "after-capture" && hard_link_failed {
        ci_log_restart_manager_holders(source, phase);
        ci_log_sysinternals_handle(source, phase);
        if let Some(session) = source.parent() {
            ci_log_sysinternals_handle(session, phase);
        }
        ci_log_sysinternals_handle(target_parent, phase);
    }
}

/// Determine whether WinPE rejects namespace changes for the whole authenticated destination or
/// only for the completed WIM object.  Both links use a newly created, closed, tiny ordinary file:
/// one stays inside the private session and the other crosses into the public target parent.  This
/// is CI-only evidence and never changes the production decision.
#[cfg(all(windows, feature = "ci-automation"))]
fn ci_probe_backup_namespace(session: &Path, target_parent: &Path, phase: &str) {
    use std::io::Write;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{CreateHardLinkW, DeleteFileW};

    let stem = format!(".lr-ci-namespace-{}-{phase}", std::process::id());
    let source = session.join(format!("{stem}.source"));
    let private_link = session.join(format!("{stem}.private-link"));
    let public_link = target_parent.join(format!("{stem}.public-link"));

    let create = (|| -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&source)?;
        file.write_all(b"LetRecovery CI namespace probe\n")?;
        file.flush()?;
        file.sync_all()
    })();
    if let Err(error) = create {
        log::error!(
            "[CI BACKUP NAMESPACE PROBE] phase={phase} create closed source failed: {error} raw={:?}",
            error.raw_os_error()
        );
        return;
    }

    let link = |destination: &Path, role: &str| {
        let mut source_wide = source.as_os_str().encode_wide().collect::<Vec<_>>();
        let mut destination_wide = destination.as_os_str().encode_wide().collect::<Vec<_>>();
        source_wide.push(0);
        destination_wide.push(0);
        match unsafe {
            CreateHardLinkW(
                PCWSTR(destination_wide.as_ptr()),
                PCWSTR(source_wide.as_ptr()),
                None,
            )
        } {
            Ok(()) => {
                log::info!(
                    "[CI BACKUP NAMESPACE PROBE] phase={phase} role={role} hard-link succeeded"
                );
                if let Err(error) = unsafe { DeleteFileW(PCWSTR(destination_wide.as_ptr())) } {
                    log::error!(
                        "[CI BACKUP NAMESPACE PROBE] phase={phase} role={role} cleanup failed: {error} (HRESULT 0x{:08x})",
                        error.code().0 as u32
                    );
                }
            }
            Err(error) => log::error!(
                "[CI BACKUP NAMESPACE PROBE] phase={phase} role={role} hard-link failed: {error} (HRESULT 0x{:08x})",
                error.code().0 as u32
            ),
        }
    };
    link(&private_link, "private-session");
    link(&public_link, "public-parent");
    if let Err(error) = std::fs::remove_file(&source) {
        log::error!(
            "[CI BACKUP NAMESPACE PROBE] phase={phase} source cleanup failed: {error} raw={:?}",
            error.raw_os_error()
        );
    }
}

/// Use the Microsoft-signed Sysinternals Handle utility in the disposable CI image when stripped
/// WinPE does not expose Restart Manager.  The command only searches; no handle-closing switch is
/// ever passed. Its test-only binary is supplied and hash-verified by the disposable VM harness;
/// it never enters production WIMs.
#[cfg(all(windows, feature = "ci-automation"))]
fn ci_log_sysinternals_handle(path: &Path, phase: &str) {
    let tool = match std::env::current_exe().ok().and_then(|value| {
        value
            .parent()
            .map(|parent| parent.join("lr-ci-handle64.exe"))
    }) {
        Some(tool) if tool.is_file() => tool,
        Some(tool) => {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} Sysinternals Handle is absent at {}",
                tool.display()
            );
            return;
        }
        None => {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} cannot resolve the CI executable directory"
            );
            return;
        }
    };
    let fragment = match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => match parent.file_name() {
            Some(directory) => PathBuf::from(directory).join(name),
            None => PathBuf::from(name),
        },
        _ => path.to_path_buf(),
    };
    let output = match std::process::Command::new(&tool)
        .arg("-accepteula")
        .arg("-nobanner")
        .arg("-a")
        .arg(&fragment)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} failed to start Microsoft Sysinternals Handle: {error}"
            );
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    log::warn!(
        "[CI BACKUP HANDLE OWNER] phase={phase} Sysinternals Handle exit={:?} query={} stdout={:?} stderr={:?}",
        output.status.code(),
        fragment.display(),
        stdout.trim(),
        stderr.trim()
    );
}

/// Ask Windows Restart Manager which processes or services currently use the captured file.
///
/// The DLL is loaded dynamically because stripped WinPE images are allowed to omit Restart
/// Manager.  This diagnostic is CI-only, never shuts down an application, and never changes the
/// production decision: absence or failure merely leaves an explicit error code in the VM log.
#[cfg(all(windows, feature = "ci-automation"))]
fn ci_log_restart_manager_holders(path: &Path, phase: &str) {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::System::RestartManager::RM_PROCESS_INFO;

    type RmStartSession = unsafe extern "system" fn(*mut u32, u32, PWSTR) -> u32;
    type RmRegisterResources = unsafe extern "system" fn(
        u32,
        u32,
        *const PCWSTR,
        u32,
        *const c_void,
        u32,
        *const PCWSTR,
    ) -> u32;
    type RmGetList =
        unsafe extern "system" fn(u32, *mut u32, *mut u32, *mut RM_PROCESS_INFO, *mut u32) -> u32;
    type RmEndSession = unsafe extern "system" fn(u32) -> u32;

    const ERROR_SUCCESS: u32 = 0;
    const ERROR_MORE_DATA: u32 = 234;
    const MAX_REPORTED_HOLDERS: u32 = 1024;

    let library = match unsafe { libloading::Library::new("rstrtmgr.dll") } {
        Ok(library) => library,
        Err(error) => {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} Restart Manager unavailable: {error}"
            );
            return;
        }
    };
    let start = match unsafe { library.get::<RmStartSession>(b"RmStartSession\0") } {
        Ok(symbol) => symbol,
        Err(error) => {
            log::warn!("[CI BACKUP HANDLE OWNER] phase={phase} RmStartSession missing: {error}");
            return;
        }
    };
    let register = match unsafe { library.get::<RmRegisterResources>(b"RmRegisterResources\0") } {
        Ok(symbol) => symbol,
        Err(error) => {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} RmRegisterResources missing: {error}"
            );
            return;
        }
    };
    let get_list = match unsafe { library.get::<RmGetList>(b"RmGetList\0") } {
        Ok(symbol) => symbol,
        Err(error) => {
            log::warn!("[CI BACKUP HANDLE OWNER] phase={phase} RmGetList missing: {error}");
            return;
        }
    };
    let end = match unsafe { library.get::<RmEndSession>(b"RmEndSession\0") } {
        Ok(symbol) => symbol,
        Err(error) => {
            log::warn!("[CI BACKUP HANDLE OWNER] phase={phase} RmEndSession missing: {error}");
            return;
        }
    };

    let mut session = 0_u32;
    let mut session_key = [0_u16; 33];
    let start_code = unsafe { start(&mut session, 0, PWSTR(session_key.as_mut_ptr())) };
    if start_code != ERROR_SUCCESS {
        log::warn!(
            "[CI BACKUP HANDLE OWNER] phase={phase} RmStartSession failed: Win32={start_code}"
        );
        return;
    }

    (|| {
        let mut path_wide = path.as_os_str().encode_wide().collect::<Vec<_>>();
        if path_wide.contains(&0) {
            log::warn!("[CI BACKUP HANDLE OWNER] phase={phase} path contains embedded NUL");
            return;
        }
        path_wide.push(0);
        let resources = [PCWSTR(path_wide.as_ptr())];
        let register_code = unsafe {
            register(
                session,
                resources.len() as u32,
                resources.as_ptr(),
                0,
                std::ptr::null(),
                0,
                std::ptr::null(),
            )
        };
        if register_code != ERROR_SUCCESS {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} RmRegisterResources failed: Win32={register_code}"
            );
            return;
        }

        let mut needed = 0_u32;
        let mut count = 0_u32;
        let mut reboot_reasons = 0_u32;
        let first_code = unsafe {
            get_list(
                session,
                &mut needed,
                &mut count,
                std::ptr::null_mut(),
                &mut reboot_reasons,
            )
        };
        if first_code == ERROR_SUCCESS && needed == 0 {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} Restart Manager reported no user-mode holder; reboot_reasons=0x{reboot_reasons:08x}"
            );
            return;
        }
        if first_code != ERROR_MORE_DATA || needed == 0 || needed > MAX_REPORTED_HOLDERS {
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} initial RmGetList failed or returned an invalid count: Win32={first_code}, needed={needed}, reboot_reasons=0x{reboot_reasons:08x}"
            );
            return;
        }

        for attempt in 1..=3 {
            let mut entries = vec![RM_PROCESS_INFO::default(); needed as usize];
            count = needed;
            let code = unsafe {
                get_list(
                    session,
                    &mut needed,
                    &mut count,
                    entries.as_mut_ptr(),
                    &mut reboot_reasons,
                )
            };
            if code == ERROR_MORE_DATA && needed <= MAX_REPORTED_HOLDERS {
                continue;
            }
            if code != ERROR_SUCCESS {
                log::warn!(
                    "[CI BACKUP HANDLE OWNER] phase={phase} RmGetList attempt={attempt} failed: Win32={code}, needed={needed}, capacity={count}, reboot_reasons=0x{reboot_reasons:08x}"
                );
                return;
            }
            entries.truncate(count as usize);
            log::warn!(
                "[CI BACKUP HANDLE OWNER] phase={phase} holders={} reboot_reasons=0x{reboot_reasons:08x}",
                entries.len()
            );
            for entry in entries {
                let app_end = entry
                    .strAppName
                    .iter()
                    .position(|value| *value == 0)
                    .unwrap_or(entry.strAppName.len());
                let service_end = entry
                    .strServiceShortName
                    .iter()
                    .position(|value| *value == 0)
                    .unwrap_or(entry.strServiceShortName.len());
                log::warn!(
                    "[CI BACKUP HANDLE OWNER] phase={phase} pid={} app={} service={} type={} status=0x{:08x} ts_session={} restartable={}",
                    entry.Process.dwProcessId,
                    String::from_utf16_lossy(&entry.strAppName[..app_end]),
                    String::from_utf16_lossy(&entry.strServiceShortName[..service_end]),
                    entry.ApplicationType.0,
                    entry.AppStatus,
                    entry.TSSessionId,
                    entry.bRestartable.as_bool()
                );
            }
            return;
        }
        log::warn!(
            "[CI BACKUP HANDLE OWNER] phase={phase} holder list changed on all bounded retries"
        );
    })();

    let end_code = unsafe { end(session) };
    if end_code != ERROR_SUCCESS {
        log::warn!("[CI BACKUP HANDLE OWNER] phase={phase} RmEndSession failed: Win32={end_code}");
    }
}

#[cfg(test)]
mod tests {
    use super::require_private_pe_payload_absent_from_source;

    #[test]
    fn backup_refuses_to_scan_a_source_that_still_contains_private_pe_payload() {
        let source = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "backup-pe-exclusion-test",
        )
        .unwrap();
        let root = source.path().to_string_lossy();
        assert!(require_private_pe_payload_absent_from_source(&root).is_ok());
        std::fs::create_dir(source.path().join("LetRecovery_PE")).unwrap();
        assert!(require_private_pe_payload_absent_from_source(&root).is_err());
    }
}
