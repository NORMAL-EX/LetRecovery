// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! PE 端进度界面（LetRecovery Next，FluentRS）。
//!
//! 只负责显示：安装、备份、扩容由同一个 [`WorkflowSession`] 在工作线程里执行，规则与经典进度窗口相同——
//! 工作线程结束且处于终态前不能关闭窗口；完成后由工作流自己安排重启；失败时提示日志位置。
//! 窗口创建失败（工作线程尚未启动）时返回 `Err`，调用方改为不显示界面执行（run_headless）。
//! 关闭拦截用 FluentRS 的 `ui.set_closable`（与正常端相同）：关闭按钮、Alt+F4、系统菜单“关闭”、外部发来的关闭消息都无效。
use crate::app::WorkflowSession;
use crate::core::config::{AuthenticatedOperationGuard, ConfigFileManager, OperationType};
use crate::progress_model::{page_content, AdvancedOptionsSummary};
use crate::progress_model::{NativePage, WorkflowKind};
use crate::ui::progress::{BackupStep, InstallStep, ProgressState};
use fluent::prelude::*;
use next_ui::pe_view::{self, Banner, PeAction, PeDetail, PeProgress, WINDOW};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

/// 工作线程已结束且处于终态：允许关闭窗口
static CAN_CLOSE: AtomicBool = AtomicBool::new(false);

/// 界面上的产品名带“(Next)”
fn ui_text(text: String) -> String {
    text.replace("LetRecovery", "LetRecovery (Next)")
}

fn title_for(kind: WorkflowKind) -> String {
    ui_text(match kind {
        WorkflowKind::Install => crate::tr!("LetRecovery PE 安装助手"),
        WorkflowKind::Backup => crate::tr!("LetRecovery PE 备份助手"),
        WorkflowKind::Expand => crate::tr!("LetRecovery PE 扩容助手"),
        WorkflowKind::Missing => crate::tr!("LetRecovery PE"),
    })
}

fn kind_of(state: &ProgressState) -> WorkflowKind {
    if state.is_expand_mode {
        WorkflowKind::Expand
    } else if state.is_install_mode {
        WorkflowKind::Install
    } else {
        WorkflowKind::Backup
    }
}

/// 用户看到的大步骤：(名称, 进行中的标题)。工作流内部分得更细（见 [`InstallStep`]），那些只用来算进度和写日志
const INSTALL_STAGES: [(&str, &str); 4] = [
    ("准备", "正在准备安装"),
    ("安装系统", "正在安装系统"),
    ("配置系统", "正在配置系统"),
    ("完成", "即将完成"),
];
const BACKUP_STAGES: [(&str, &str); 3] = [
    ("准备", "正在准备备份"),
    ("备份系统", "正在备份系统"),
    ("完成", "即将完成"),
];

fn install_stage(step: InstallStep) -> usize {
    match step {
        InstallStep::VerifyImage | InstallStep::FormatPartition => 0,
        InstallStep::ApplyImage => 1,
        InstallStep::ImportDrivers
        | InstallStep::InstallCabPackages
        | InstallStep::RepairBoot
        | InstallStep::ApplyAdvancedOptions
        | InstallStep::GenerateUnattend => 2,
        InstallStep::Cleanup | InstallStep::Complete => 3,
    }
}

fn backup_stage(step: BackupStep) -> usize {
    match step {
        BackupStep::ReadConfig => 0,
        BackupStep::CaptureImage => 1,
        BackupStep::VerifyBackup
        | BackupStep::RepairBoot
        | BackupStep::Cleanup
        | BackupStep::Complete => 2,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Terminal {
    Running,
    Completed,
    Failed,
}

fn terminal_of(state: &ProgressState) -> Terminal {
    if state.is_failed {
        Terminal::Failed
    } else if state.is_completed {
        Terminal::Completed
    } else {
        Terminal::Running
    }
}

struct PeUi {
    op: OperationType,
    guard: Rc<RefCell<Option<AuthenticatedOperationGuard>>>,
    preview: bool,
    session: Option<WorkflowSession>,
    /// 预览：保持消息通道打开
    #[cfg(feature = "non-elevated-tests")]
    #[allow(dead_code)]
    preview_sender: Option<std::sync::mpsc::Sender<crate::app::WorkerMessage>>,
    finished: bool,
    advanced: Option<AdvancedOptionsSummary>,
    page: NativePage,
    log_dialog: bool,
    log_text: String,
    log_handled: bool,
    /// 出错时日志文件的位置（对话框里可以复制）
    log_path: Option<String>,
    /// 演示脚本：Some(是否以失败结束)
    #[cfg_attr(not(feature = "non-elevated-tests"), allow(dead_code))]
    demo: Option<bool>,
}

impl PeUi {
    fn start(&mut self) {
        if self.session.is_some() {
            return;
        }
        if self.preview {
            #[cfg(feature = "non-elevated-tests")]
            {
                let (session, sender) = WorkflowSession::new_message_preview(self.op);
                match self.demo {
                    // 演示：在后台线程里按脚本发进度，最后成功或失败；不碰磁盘、不重启
                    Some(fail) => spawn_demo_script(sender.clone(), self.op, fail),
                    None => crate::progress_model::seed_running_preview(&sender, self.op),
                }
                self.preview_sender = Some(sender);
                self.session = Some(session);
            }
            return;
        }
        let Some(guard) = self.guard.borrow_mut().take() else {
            return;
        };
        let mut session = WorkflowSession::new_for_operation(Some(self.op), guard);
        session.start_worker();
        self.session = Some(session);
    }

    fn frame(&mut self, ui: &mut Ui) {
        self.start();
        let Some(session) = self.session.as_mut() else {
            return;
        };
        session.process_messages();
        let snap = session.snapshot();
        let recovery = session.recovery_snapshot();
        if !self.finished {
            self.finished = session.reap_worker_if_finished();
        }
        let kind = kind_of(&snap);
        let terminal = terminal_of(&snap);
        let can_close = terminal != Terminal::Running && self.finished;
        CAN_CLOSE.store(can_close, Ordering::Release);
        // 工作线程结束且处于终态前不能关窗（以前的窗口子类拦截没有设“不允许”，实际拦不住）
        ui.set_closable(can_close);
        if terminal == Terminal::Running || !self.finished {
            ui.refresh_after(0.1);
        }
        self.failure_prompt(terminal, &snap);

        if self.page == NativePage::Progress {
            self.progress_page(ui, kind, terminal, &snap);
        } else {
            self.detail_page(ui, kind, &snap, &recovery);
        }
        if self.log_dialog {
            let title = crate::tr!("操作出错");
            let text = self.log_text.clone();
            let path = self.log_path.clone();
            let ok = crate::tr!("确定");
            let (copy, copied) = (crate::tr!("复制路径"), crate::tr!("已复制"));
            let _ = ui.dialog_with(
                &mut self.log_dialog,
                &title,
                |ui| {
                    ui.text(&text);
                    // 日志路径一键复制（PE 里没有资源管理器时也方便抄给开发者）
                    if let Some(p) = &path {
                        ui.right(|ui| next_ui::controls_ext::copy_button(ui, &copy, &copied, p));
                    }
                },
                "",
                "",
                ok.as_str(),
            );
        }
    }

    fn failure_prompt(&mut self, terminal: Terminal, snap: &ProgressState) {
        if terminal != Terminal::Failed || !self.finished || self.log_handled {
            return;
        }
        self.log_handled = true;
        #[cfg(feature = "ci-automation")]
        {
            crate::finalize_ci_failure(
                snap.error_message
                    .as_deref()
                    .unwrap_or("PE workflow reported a terminal failure without an error message"),
            );
        }
        #[cfg(not(feature = "ci-automation"))]
        {
            let _ = snap;
            let published = crate::prepare_failure_log_for_ui();
            self.log_path = published.as_ref().map(|p| p.display().to_string());
            self.log_text = match published {
                Some(path) => crate::tr!(
                    "操作已停止。请把下面的日志文件发给开发者。\r\n\r\n日志文件：{}",
                    path.display()
                ),
                None => crate::tr!(
                    "操作已停止，但错误日志无法发布。请保留当前界面并将此情况告知开发者。"
                ),
            };
            self.log_dialog = true;
        }
    }

    fn progress_page(
        &mut self,
        ui: &mut Ui,
        kind: WorkflowKind,
        terminal: Terminal,
        snap: &ProgressState,
    ) {
        let (steps, stage) = match kind {
            WorkflowKind::Install => (
                Some(&INSTALL_STAGES[..]),
                install_stage(snap.current_install_step),
            ),
            WorkflowKind::Backup => (
                Some(&BACKUP_STAGES[..]),
                backup_stage(snap.current_backup_step),
            ),
            _ => (None, 0),
        };
        let stage = if snap.has_current_step { stage } else { 0 };
        let status = match terminal {
            Terminal::Failed => crate::tr!("操作失败"),
            Terminal::Completed => match kind {
                WorkflowKind::Backup => crate::tr!("备份完成，即将重启"),
                WorkflowKind::Install => crate::tr!("安装完成，即将重启"),
                _ => crate::tr!("操作已完成，即将重启。"),
            },
            Terminal::Running => match steps {
                Some(steps) => crate::tr!(steps[stage].1),
                None if !snap.status_message.is_empty() => snap.status_message.clone(),
                None => crate::tr!("正在准备操作..."),
            },
        };
        let banner = match terminal {
            Terminal::Completed => Some(match &snap.completion_warning {
                Some(warning) => Banner::Warning {
                    title: match kind {
                        WorkflowKind::Backup => crate::tr!("备份已完成，但少了一些文件"),
                        _ => crate::tr!("安装已完成，但有警告"),
                    },
                    message: warning.clone(),
                },
                None => Banner::Success(String::new()),
            }),
            Terminal::Failed => Some(Banner::Error {
                title: String::new(),
                message: snap.error_message.clone().unwrap_or_default(),
            }),
            Terminal::Running => None,
        };
        let view = PeProgress {
            status,
            hint: if terminal == Terminal::Running {
                crate::tr!("请不要关闭电源，完成后会自动重启。")
            } else {
                String::new()
            },
            steps: steps.map(|steps| {
                let current = if terminal == Terminal::Completed {
                    steps.len()
                } else {
                    stage
                };
                let names = steps.iter().map(|(name, _)| crate::tr!(*name)).collect();
                (names, current)
            }),
            failed: terminal == Terminal::Failed,
            percent: (terminal != Terminal::Running || snap.overall_progress > 0)
                .then_some(snap.overall_progress),
            banner,
        };
        pe_view::progress(ui, &view);
    }

    fn detail_page(
        &mut self,
        ui: &mut Ui,
        kind: WorkflowKind,
        snap: &ProgressState,
        recovery: &crate::app::WorkflowRecoverySnapshot,
    ) {
        let content = page_content(self.page, kind, snap, recovery, self.advanced.as_ref());
        let view = PeDetail {
            title: content.title,
            subtitle: content.subtitle,
            rows: content
                .rows
                .into_iter()
                .map(|r| (r.label, r.value))
                .collect(),
            note: content.note,
            next_label: if matches!(self.page, NativePage::AdvancedOptions | NativePage::Error) {
                page_label(NativePage::Recovery)
            } else {
                String::new()
            },
        };
        match pe_view::detail(ui, &view, &crate::tr!("返回")) {
            PeAction::Back => {
                self.page = NativePage::Progress;
                ui.rebuild();
            }
            PeAction::Next => {
                self.page = NativePage::Recovery;
                ui.rebuild();
            }
            _ => {}
        }
    }
}

/// 详细信息页的名称（与经典进度窗口相同）
fn page_label(page: NativePage) -> String {
    match page {
        NativePage::AdvancedOptions => crate::tr!("高级选项"),
        NativePage::Error => crate::tr!("错误详情"),
        NativePage::Recovery => crate::tr!("恢复信息"),
        NativePage::Overview | NativePage::Progress => String::new(),
    }
}

fn run_with(
    op: OperationType,
    guard: Option<AuthenticatedOperationGuard>,
    preview: bool,
    demo: Option<bool>,
) -> Result<(), Option<Box<AuthenticatedOperationGuard>>> {
    // 摘要只从经过认证的交接字节解析，与经典进度窗口相同
    let advanced = if op == OperationType::Install {
        guard
            .as_ref()
            .and_then(|g| ConfigFileManager::install_config_from_guard(g).ok())
            .map(|config| AdvancedOptionsSummary::from_install_config(&config))
    } else {
        None
    };
    let shared = Rc::new(RefCell::new(guard));
    let state = PeUi {
        op,
        guard: shared.clone(),
        preview,
        session: None,
        #[cfg(feature = "non-elevated-tests")]
        preview_sender: None,
        finished: false,
        advanced,
        page: NativePage::Progress,
        log_dialog: false,
        log_text: String::new(),
        log_handled: false,
        log_path: None,
        demo,
    };
    let kind = match op {
        OperationType::Install => WorkflowKind::Install,
        OperationType::Backup => WorkflowKind::Backup,
        OperationType::Expand => WorkflowKind::Expand,
    };
    let title = title_for(kind);
    let cell = RefCell::new(Some(state));
    let state = Rc::new(cell);
    let inner = state.clone();
    let code = fluent::app::run(&title, WINDOW, move |ui| {
        if let Some(s) = inner.borrow_mut().as_mut() {
            s.frame(ui);
        }
    });
    // 窗口没建起来（工作线程尚未启动）：把交接凭据交还调用方，改用经典进度窗口
    let unused = shared.borrow_mut().take();
    if code != 0 && unused.is_some() {
        return Err(unused.map(Box::new));
    }
    // 消息循环已结束：等工作线程安全结束（与经典窗口异常退出时相同）
    if let Some(mut s) = state.borrow_mut().take() {
        if let Some(session) = s.session.as_mut() {
            while !session.reap_worker_if_finished() {
                session.process_messages();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    Ok(())
}

/// 正式运行：失败（窗口未建起）时返回交接凭据，由调用方改用经典进度窗口
pub fn run(
    op: OperationType,
    guard: AuthenticatedOperationGuard,
) -> Result<(), Box<AuthenticatedOperationGuard>> {
    run_with(op, Some(guard), false, None).map_err(|g| g.expect("unused guard"))
}

/// 界面预览（测试构建）：不启动真正的工作线程
#[cfg(feature = "non-elevated-tests")]
pub fn run_preview(op: OperationType) {
    let _ = run_with(op, None, true, None);
}

/// PE 端界面演示（测试构建）：完整走一遍安装 / 备份 / 扩容的步骤，最后成功或失败。不碰磁盘、不重启
#[cfg(feature = "non-elevated-tests")]
pub fn run_demo(op: OperationType, fail: bool) {
    let _ = run_with(op, None, true, Some(fail));
}

#[cfg(feature = "non-elevated-tests")]
fn spawn_demo_script(
    tx: std::sync::mpsc::Sender<crate::app::WorkerMessage>,
    op: OperationType,
    fail: bool,
) {
    use crate::app::WorkerMessage as M;
    std::thread::spawn(move || {
        let tick = std::time::Duration::from_millis(60);
        let step_run = |tx: &std::sync::mpsc::Sender<M>, status: &str| {
            for p in (0..=100).step_by(4) {
                let _ = tx.send(M::SetProgressStatus {
                    progress: p as u8,
                    status: format!("{status} {p}%"),
                });
                std::thread::sleep(tick);
            }
        };
        std::thread::sleep(std::time::Duration::from_millis(600));
        match op {
            OperationType::Install => {
                let steps = [
                    (InstallStep::VerifyImage, "正在校验镜像"),
                    (InstallStep::FormatPartition, "正在格式化分区"),
                    (InstallStep::ApplyImage, "正在释放系统镜像"),
                    (InstallStep::ImportDrivers, "正在导入驱动"),
                    (InstallStep::RepairBoot, "正在修复引导"),
                    (InstallStep::ApplyAdvancedOptions, "正在应用高级选项"),
                    (InstallStep::GenerateUnattend, "正在生成无人值守配置"),
                    (InstallStep::Cleanup, "正在清理"),
                ];
                for (i, (step, status)) in steps.iter().enumerate() {
                    let _ = tx.send(M::SetInstallStep(*step));
                    if fail && i == 2 {
                        for p in (0..=46).step_by(4) {
                            let _ = tx.send(M::SetProgressStatus {
                                progress: p as u8,
                                status: format!("{status} {p}%"),
                            });
                            std::thread::sleep(tick);
                        }
                        let _ = tx.send(M::Failed(
                            "演示：释放镜像时读取源文件失败（模拟的错误，没有真的改动任何东西）。"
                                .into(),
                        ));
                        return;
                    }
                    step_run(&tx, status);
                }
                let _ = tx.send(M::SetInstallStep(InstallStep::Complete));
            }
            OperationType::Backup => {
                let steps = [
                    (BackupStep::ReadConfig, "正在读取配置"),
                    (BackupStep::CaptureImage, "正在备份分区"),
                    (BackupStep::VerifyBackup, "正在校验备份"),
                    (BackupStep::RepairBoot, "正在修复引导"),
                    (BackupStep::Cleanup, "正在清理"),
                ];
                for (i, (step, status)) in steps.iter().enumerate() {
                    let _ = tx.send(M::SetBackupStep(*step));
                    if fail && i == 1 {
                        let _ = tx.send(M::Failed(
                            "演示：目标磁盘空间不足（模拟的错误，没有真的改动任何东西）。".into(),
                        ));
                        return;
                    }
                    step_run(&tx, status);
                }
                let _ = tx.send(M::SetBackupStep(BackupStep::Complete));
            }
            OperationType::Expand => {
                for status in ["正在检查分区", "正在移动分区", "正在扩大 C 盘"] {
                    if fail && status == "正在移动分区" {
                        let _ = tx.send(M::Failed(
                            "演示：移动分区失败（模拟的错误，没有真的改动任何东西）。".into(),
                        ));
                        return;
                    }
                    step_run(&tx, status);
                }
            }
        }
        let _ = tx.send(M::Completed);
    });
}

/// 启动失败的提示窗口，和正常端的是同一个。窗口建不起来时返回 false，由调用方改用系统消息框
pub fn show_error(message: &str) -> bool {
    let title = crate::tr!("LetRecovery 无法启动");
    next_ui::standalone::message("LetRecovery PE", &title, message)
}

/// 新界面窗口建不起来时（例如图形环境不完整）：不显示界面照常执行，结束后用提示窗口 / 系统消息框报告失败。
/// 成功时由工作流自己安排重启，与有界面时相同
pub fn run_headless(op: OperationType, guard: AuthenticatedOperationGuard) -> Result<(), String> {
    log::warn!("[PE] 新进度界面无法创建窗口，改为不显示界面执行");
    let mut session = WorkflowSession::new_for_operation(Some(op), guard);
    session.start_worker();
    loop {
        session.process_messages();
        if session.reap_worker_if_finished() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let snap = session.snapshot();
    if terminal_of(&snap) == Terminal::Failed {
        return Err(snap
            .error_message
            .clone()
            .unwrap_or_else(|| crate::tr!("操作失败")));
    }
    Ok(())
}
