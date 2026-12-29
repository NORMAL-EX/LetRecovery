use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::core::config::{ConfigFileManager, OperationType};
use crate::core::dism::DismProgress;
use crate::tr;
use crate::ui::progress::{BackupStep, InstallStep, ProgressState};
use crate::utils::reboot_pe;
use crate::workflow_journal::PeWorkflowJournal;
use crate::workflow_journal::RecoveryCheckpointSnapshot;

/// 工作线程消息
#[derive(Debug, Clone)]
pub(crate) enum WorkerMessage {
    /// 更新安装步骤
    SetInstallStep(InstallStep),
    /// 更新备份步骤
    SetBackupStep(BackupStep),
    /// 更新步骤进度
    SetProgress(u8),
    /// 更新状态消息
    SetStatus(String),
    /// Atomically publish one external-tool progress sample. DISM commonly emits a percentage and
    /// status line together; keeping them in one message halves channel pressure and prevents the
    /// UI from briefly presenting a percentage from one sample with text from another.
    SetProgressStatus { progress: u8, status: String },
    /// 标记完成
    Completed,
    /// The operation succeeded but automatic reboot is suppressed until the user reviews the
    /// described post-install warning.
    CompletedWithWarning(String),
    /// 标记失败
    Failed(String),
}

/// A worker poll runs on the Win32 UI thread. It must yield before the 16 ms animation timer is
/// starved, even when an image engine produces progress messages faster than they can be painted.
pub(crate) const MAX_WORKER_MESSAGES_PER_POLL: usize = 256;
const MAX_WORKER_POLL_SLICE: Duration = Duration::from_millis(4);

fn should_reboot_after_completion_warning(
    _interactive_auto_reboot: bool,
    automation_shutdown_on_terminal: bool,
) -> bool {
    // An interactive warning is actionable information, not a three-second splash screen. Leave
    // the completed PE session visible until the user has read it and chooses how to restart.
    // Authenticated disposable-VM automation has no reader and must still reach its terminal power
    // state without manual input.
    automation_shutdown_on_terminal
}

mod apply;
mod drivers;
mod finalize;
mod install;
mod payload;
mod prepare;
mod unattend;

use crate::core::{disk::DiskManager, dism::Dism, ghost::Ghost};
use install::{execute_install_workflow, InstallSession};
use std::path::PathBuf;
pub(crate) use unattend::{apply_custom_unattend, generate_unattend_xml};

#[cfg(test)]
mod tests;

pub(crate) struct WorkflowSession {
    /// 进度状态
    progress_state: Arc<Mutex<ProgressState>>,
    /// 消息接收器
    message_rx: Option<Receiver<WorkerMessage>>,
    /// 是否已启动
    started: bool,
    /// Worker handle is retained so display terminal messages cannot be mistaken for the end of
    /// cleanup, delay and reboot tail work.
    worker_handle: Option<thread::JoinHandle<()>>,
    worker_finished: bool,
    terminal_message_seen: bool,
    channel_failure_reported: bool,
    /// 操作类型
    operation_type: Option<OperationType>,
    authenticated_handoff: Option<crate::core::config::AuthenticatedOperationGuard>,
    /// Durable observer for crash diagnostics. Recording failures never block
    /// the existing install, backup, or expand workflow.
    workflow_journal: Option<PeWorkflowJournal>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WorkflowRecoverySnapshot {
    pub checkpoint: Option<RecoveryCheckpointSnapshot>,
    pub worker_started: bool,
    pub worker_finished: bool,
}

impl WorkflowSession {
    pub(crate) fn new_for_operation(
        operation_type: Option<OperationType>,
        authenticated_handoff: crate::core::config::AuthenticatedOperationGuard,
    ) -> Self {
        // A workflow journal may only be placed after the typed task has located its data volume
        // from the WIM-authenticated random token. The former pre-task INI scan was intentionally
        // removed: unrelated same-name files must never influence startup. Until the journal owns
        // a typed-task root, diagnostics stay disabled rather than reintroducing legacy discovery.
        let workflow_journal = None;

        let progress_state = Arc::new(Mutex::new(match operation_type {
            Some(OperationType::Install) => ProgressState::new_install(),
            Some(OperationType::Backup) => ProgressState::new_backup(),
            Some(OperationType::Expand) => ProgressState::new_expand(),
            None => ProgressState::new_install(),
        }));

        WorkflowSession {
            progress_state,
            message_rx: None,
            started: false,
            worker_handle: None,
            worker_finished: false,
            terminal_message_seen: false,
            channel_failure_reported: false,
            operation_type,
            authenticated_handoff: Some(authenticated_handoff),
            workflow_journal,
        }
    }

    /// 启动工作线程
    /// Build a message-driven preview session without starting a worker or touching the workflow
    /// journal. The UI preview uses this to exercise the same bounded receiver and state-transition
    /// path as production while remaining safe on a normal desktop.
    #[cfg(any(test, feature = "non-elevated-tests"))]
    pub(crate) fn new_message_preview(
        operation_type: OperationType,
    ) -> (Self, Sender<WorkerMessage>) {
        let progress_state = Arc::new(Mutex::new(match operation_type {
            OperationType::Install => ProgressState::new_install(),
            OperationType::Backup => ProgressState::new_backup(),
            OperationType::Expand => ProgressState::new_expand(),
        }));
        let (tx, rx) = channel();
        (
            Self {
                progress_state,
                message_rx: Some(rx),
                started: true,
                worker_handle: None,
                worker_finished: false,
                terminal_message_seen: false,
                channel_failure_reported: false,
                operation_type: Some(operation_type),
                authenticated_handoff: None,
                workflow_journal: None,
            },
            tx,
        )
    }

    pub(crate) fn start_worker(&mut self) {
        if self.started {
            return;
        }
        self.started = true;

        let (tx, rx) = channel::<WorkerMessage>();
        self.message_rx = Some(rx);

        let operation_type = self.operation_type;
        let authenticated_handoff = self.authenticated_handoff.take();

        self.worker_handle = Some(thread::spawn(move || {
            match (operation_type, authenticated_handoff) {
                (Some(OperationType::Install), Some(guard)) => {
                    execute_install_workflow(tx, guard);
                }
                (Some(OperationType::Backup), Some(guard)) => {
                    crate::workflows::execute_backup_workflow(tx, guard);
                }
                (Some(OperationType::Expand), Some(guard)) => {
                    crate::workflows::execute_expand_workflow(tx, guard);
                }
                _ => {
                    let _ = tx.send(WorkerMessage::Failed(tr!("未检测到安装或备份配置")));
                }
            }
        }));
    }

    /// 处理工作线程消息
    pub(crate) fn process_messages(&mut self) {
        let poll_started = Instant::now();
        let mut processed = 0usize;
        let mut disconnected = false;
        let mut pending_progress = None;
        let mut pending_status = None;
        if let Some(ref rx) = self.message_rx {
            loop {
                let msg = match rx.try_recv() {
                    Ok(msg) => msg,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                };
                match msg {
                    WorkerMessage::SetProgress(progress) => {
                        pending_progress = Some(progress);
                    }
                    WorkerMessage::SetStatus(status) => {
                        pending_status = Some(status);
                    }
                    WorkerMessage::SetProgressStatus { progress, status } => {
                        pending_progress = Some(progress);
                        pending_status = Some(status);
                    }
                    transition => {
                        // Preserve ordering at semantic boundaries while collapsing a flood of
                        // intermediate tool samples to the newest visible value.
                        flush_pending_worker_update(
                            &self.progress_state,
                            &mut pending_progress,
                            &mut pending_status,
                        );
                        if matches!(
                            transition,
                            WorkerMessage::Completed
                                | WorkerMessage::CompletedWithWarning(_)
                                | WorkerMessage::Failed(_)
                        ) {
                            self.terminal_message_seen = true;
                        }
                        if let Some(journal) = self.workflow_journal.as_mut() {
                            let result = match &transition {
                                WorkerMessage::SetInstallStep(step) => {
                                    journal.observe_install_step(*step)
                                }
                                WorkerMessage::SetBackupStep(step) => {
                                    journal.observe_backup_step(*step)
                                }
                                WorkerMessage::Completed => journal.complete(),
                                WorkerMessage::CompletedWithWarning(_) => journal.complete(),
                                WorkerMessage::Failed(error) => journal.fail(error),
                                WorkerMessage::SetProgress(_)
                                | WorkerMessage::SetStatus(_)
                                | WorkerMessage::SetProgressStatus { .. } => unreachable!(),
                            };
                            if let Err(error) = result {
                                log::warn!(
                                    "[CHECKPOINT] 记录工作流状态失败，将继续原流程: {}",
                                    error
                                );
                            }
                        }
                        if let Ok(mut state) = self.progress_state.lock() {
                            match transition {
                                WorkerMessage::SetInstallStep(step) => {
                                    state.set_install_step(step);
                                }
                                WorkerMessage::SetBackupStep(step) => {
                                    state.set_backup_step(step);
                                }
                                WorkerMessage::Completed => {
                                    state.mark_completed();
                                }
                                WorkerMessage::CompletedWithWarning(warning) => {
                                    state.mark_completed_with_warning(Some(warning));
                                }
                                WorkerMessage::Failed(error) => {
                                    state.mark_failed(&error);
                                }
                                WorkerMessage::SetProgress(_)
                                | WorkerMessage::SetStatus(_)
                                | WorkerMessage::SetProgressStatus { .. } => unreachable!(),
                            }
                        }
                    }
                }
                // The worker may still finish cleanup and request reboot. Its first
                // terminal result is final even if a progress forwarder is late.
                if self.terminal_message_seen {
                    self.message_rx = None;
                    break;
                }
                processed += 1;
                if processed >= MAX_WORKER_MESSAGES_PER_POLL
                    || poll_started.elapsed() >= MAX_WORKER_POLL_SLICE
                {
                    break;
                }
            }
        }
        flush_pending_worker_update(
            &self.progress_state,
            &mut pending_progress,
            &mut pending_status,
        );
        if disconnected && !self.terminal_message_seen && !self.channel_failure_reported {
            self.channel_failure_reported = true;
            self.terminal_message_seen = true;
            log::error!("event=workflow.failed phase=worker code=worker_disconnected");
            let message = tr!("工作线程异常终止");
            if let Some(journal) = self.workflow_journal.as_mut() {
                if let Err(error) = journal.fail(&message) {
                    log::warn!("[CHECKPOINT] 记录工作线程异常终止失败，将继续显示错误: {error}");
                }
            }
            if let Ok(mut state) = self.progress_state.lock() {
                state.mark_failed(&message);
            }
        }
    }

    pub(crate) fn snapshot(&self) -> ProgressState {
        self.progress_state
            .lock()
            .map(|state| state.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    pub(crate) fn recovery_snapshot(&self) -> WorkflowRecoverySnapshot {
        WorkflowRecoverySnapshot {
            checkpoint: self
                .workflow_journal
                .as_ref()
                .map(PeWorkflowJournal::recovery_snapshot),
            worker_started: self.started,
            worker_finished: self.worker_finished,
        }
    }

    pub(crate) fn reap_worker_if_finished(&mut self) -> bool {
        if self.worker_finished {
            return true;
        }
        let finished = self
            .worker_handle
            .as_ref()
            .is_some_and(thread::JoinHandle::is_finished);
        if !finished {
            return false;
        }
        if let Some(handle) = self.worker_handle.take() {
            if handle.join().is_err() {
                log::error!("PE 工作线程在完成尾处理时发生 panic");
            }
        }
        self.worker_finished = true;
        true
    }
}

fn flush_pending_worker_update(
    progress_state: &Arc<Mutex<ProgressState>>,
    progress: &mut Option<u8>,
    status: &mut Option<String>,
) {
    if progress.is_none() && status.is_none() {
        return;
    }
    if let Ok(mut state) = progress_state.lock() {
        if let Some(progress) = progress.take() {
            state.set_step_progress(progress);
        }
        if let Some(status) = status.take() {
            state.status_message = status;
        }
    }
}
