// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱的对话框流程（与经典界面一样，工具在对话框里完成）：
//! 读取目标 → 选择 → 确认 → 运行（进度）→ 结果。内容多的工具（批量格式化、移除 APPX、管理 BitLocker 等）仍进入单独页面。
use super::super::{lock, S};
use super::{title, ToolsState};
use crate::jobs::{report_text, JobHandle};
use crate::modal::{ModalAction, ModalButton, ModalPart, ModalSpec};
use crate::model::*;
use crate::t;
use fluent::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type Slot<T> = Arc<Mutex<Option<T>>>;
type Targets = Result<Vec<(String, String)>, String>;

/// 卡片上按钮的样式与文字
pub(super) enum Kind {
    /// 直接执行（不弹对话框）
    Direct(&'static str),
    /// 在对话框里完成
    Modal(&'static str),
    /// 进入单独页面
    Page,
}

pub(super) fn kind(id: ToolId) -> Kind {
    match id {
        ToolId::RunGhost | ToolId::DiskSpace => Kind::Direct("启动"),
        ToolId::TimeSync => Kind::Direct("同步"),
        ToolId::ResetNetwork | ToolId::ResetPassword => Kind::Modal("重置"),
        ToolId::EnterPeMaintenance => Kind::Modal("重启"),
        ToolId::FileHash | ToolId::VerifyImage => Kind::Modal("校验"),
        ToolId::GhoPassword | ToolId::NetworkInfo => Kind::Modal("查看"),
        ToolId::HardwareInspector => Kind::Modal("检测"),
        ToolId::RepairBoot => Kind::Modal("修复"),
        ToolId::RemoveNvidia => Kind::Modal("卸载"),
        ToolId::ImportStorageDriver => Kind::Modal("导入"),
        ToolId::DriverBackupRestore | ToolId::PartitionCopy => Kind::Modal("开始"),
        _ => Kind::Page,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Loading,
    Choose,
    Confirm,
    Running,
    Done,
}

pub(super) struct ToolModal {
    tool: ToolId,
    stage: Stage,
    targets: Option<Targets>,
    targets_slot: Slot<Targets>,
    second: Option<Targets>,
    second_for: Option<String>,
    second_slot: Slot<(String, Targets)>,
    folder: Option<PathBuf>,
    folder_slot: Slot<Option<PathBuf>>,
    confirm: Option<(ToolRequest, ToolConfirm)>,
    job: Option<JobHandle>,
    /// 返回时回到哪一步（确认后返回选择）
    back_to_choose: bool,
    /// 结果上次复制的时刻：按钮短暂显示“已复制”
    copied_at: Option<f64>,
}

/// “已复制”显示多久（秒）
const COPIED: f64 = 2.0;

impl ToolModal {
    fn new(tool: ToolId, stage: Stage) -> ToolModal {
        ToolModal {
            tool,
            stage,
            targets: None,
            targets_slot: Arc::new(Mutex::new(None)),
            second: None,
            second_for: None,
            second_slot: Arc::new(Mutex::new(None)),
            folder: None,
            folder_slot: Arc::new(Mutex::new(None)),
            confirm: None,
            job: None,
            back_to_choose: false,
            copied_at: None,
        }
    }
}

/// 直接执行的工具（启动 Ghost、磁盘空间分析）的结果
#[derive(Default)]
pub(super) struct DirectState {
    job: Option<JobHandle>,
    picked_for: Option<ToolId>,
    picked: Slot<Option<PathBuf>>,
    sync_started: bool,
    /// 正在运行的直接执行工具，以及上一次成功的工具与时刻（卡片按钮短暂显示“已启动”）
    job_tool: Option<ToolId>,
    done: Option<(ToolId, f64)>,
}

fn spawn<T: Send + 'static>(ui: &mut Ui, slot: &Slot<T>, f: impl FnOnce() -> T + Send + 'static) {
    let (slot, proxy) = (slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = f();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

fn run(ui: &mut Ui, s: &mut S, request: ToolRequest) {
    let Some(m) = s.tools.modal.as_mut() else {
        return;
    };
    match s.be.run_tool(request) {
        Ok(job) => {
            m.job = Some(JobHandle::spawn(job, ui.proxy()));
            m.stage = Stage::Running;
        }
        Err(e) => {
            ui.toast(&t!("无法运行工具"), &e, Severity::Error);
            if m.stage == Stage::Confirm && m.back_to_choose {
                m.stage = Stage::Choose;
            } else {
                s.tools.modal = None;
            }
        }
    }
}

/// 卡片按钮
pub(super) fn start(ui: &mut Ui, s: &mut S, id: ToolId) {
    match id {
        ToolId::RunGhost | ToolId::DiskSpace => {
            let request = if id == ToolId::RunGhost {
                ToolRequest::RunGhost
            } else {
                ToolRequest::DiskSpace
            };
            match s.be.run_tool(request) {
                Ok(job) => {
                    s.tools.direct.job = Some(JobHandle::spawn(job, ui.proxy()));
                    s.tools.direct.job_tool = Some(id);
                }
                Err(e) => ui.toast(&t!("无法运行工具"), &e, Severity::Error),
            }
        }
        ToolId::TimeSync => {
            s.tools.direct.sync_started = true;
            s.start_sync(ui.proxy());
        }
        ToolId::FileHash | ToolId::GhoPassword | ToolId::VerifyImage => {
            // 先用系统对话框选文件，选好后在对话框里运行
            let filters = match id {
                ToolId::GhoPassword => vec![(t!("Ghost 镜像"), vec!["gho".to_string()])],
                ToolId::VerifyImage => {
                    vec![(
                        t!("系统镜像"),
                        ["wim", "esd", "swm", "iso", "gho"]
                            .iter()
                            .map(|e| e.to_string())
                            .collect(),
                    )]
                }
                _ => vec![(t!("所有文件"), vec!["*".to_string()])],
            };
            s.tools.direct.picked_for = Some(id);
            let (be, title) = (s.be.clone(), t!("选择文件"));
            spawn(ui, &s.tools.direct.picked, move || {
                be.pick_file(&title, &filters)
            });
        }
        ToolId::ResetNetwork => {
            let mut m = ToolModal::new(id, Stage::Confirm);
            m.confirm = Some((
                ToolRequest::ResetNetwork,
                ToolConfirm {
                    title: t!("重置网络"),
                    content: t!("重置网络设置并重新连接网络适配器。网络会短暂中断。"),
                    primary: t!("重置"),
                },
            ));
            s.tools.modal = Some(m);
        }
        ToolId::EnterPeMaintenance => {
            let mut m = ToolModal::new(id, Stage::Confirm);
            m.confirm = Some((
                ToolRequest::EnterMaintenance,
                ToolConfirm {
                    title: t!("重启到维护环境"),
                    content: t!("电脑将重启并进入维护环境，可在其中使用工具箱修复系统。请先保存正在进行的工作。"),
                    primary: t!("重启"),
                },
            ));
            s.tools.modal = Some(m);
        }
        ToolId::NetworkInfo | ToolId::HardwareInspector => {
            s.tools.modal = Some(ToolModal::new(id, Stage::Running));
            let request = match id {
                ToolId::NetworkInfo => ToolRequest::NetworkInfo,
                _ => ToolRequest::HardwareInspector,
            };
            run(ui, s, request);
        }
        ToolId::RepairBoot
        | ToolId::RemoveNvidia
        | ToolId::ImportStorageDriver
        | ToolId::DriverBackupRestore
        | ToolId::PartitionCopy
        | ToolId::ResetPassword => {
            let m = ToolModal::new(id, Stage::Loading);
            let be = s.be.clone();
            spawn(ui, &m.targets_slot, move || be.tool_targets(id));
            s.tools.modal = Some(m);
        }
        _ => {}
    }
    ui.rebuild();
}

fn options(list: &Option<Targets>) -> Vec<String> {
    match list {
        Some(Ok(v)) => v.iter().map(|(_, l)| l.clone()).collect(),
        _ => Vec::new(),
    }
}

fn value(list: &Option<Targets>, index: Option<usize>) -> Option<(String, String)> {
    match (list, index) {
        (Some(Ok(v)), Some(i)) => v.get(i).cloned(),
        _ => None,
    }
}

/// 每次构建：直接执行的结果、对话框的内容与按钮
pub(super) fn frame(ui: &mut Ui, s: &mut S) {
    // —— 直接执行
    let picked = lock(&s.tools.direct.picked).take();
    if let (Some(Some(path)), Some(id)) = (picked, s.tools.direct.picked_for) {
        s.tools.direct.picked_for = None;
        s.tools.modal = Some(ToolModal::new(id, Stage::Running));
        let request = match id {
            ToolId::GhoPassword => ToolRequest::GhoPassword { path },
            ToolId::VerifyImage => ToolRequest::VerifyImage { path },
            _ => ToolRequest::FileHash {
                path,
                expected: String::new(),
            },
        };
        run(ui, s, request);
    }
    if s.tools.direct.sync_started && !s.syncing() {
        // 成功时应用会提示“时间已同步”；这里只补充失败的提示
        s.tools.direct.sync_started = false;
        if s.clock_offset()
            .is_none_or(|o| o.abs() >= crate::clock::THRESHOLD_MS)
        {
            ui.toast(
                &t!("无法同步时间"),
                &t!("请检查网络连接后重试。"),
                Severity::Warning,
            );
        }
    }
    if let Some(h) = &s.tools.direct.job {
        if let Some(outcome) = h.view().outcome {
            s.tools.direct.job = None;
            match outcome {
                JobOutcome::Success { .. } => {
                    if let Some(t) = s.tools.direct.job_tool.take() {
                        s.tools.direct.done = Some((t, ui.now()));
                    }
                }
                JobOutcome::Failed { title, detail } => ui.toast(&title, &detail, Severity::Error),
                JobOutcome::Cancelled { .. } => {}
            }
        }
    }

    // —— 对话框
    let mut preset: Option<(ToolId, usize)> = None;
    let mut second_preset = false;
    if let Some(m) = s.tools.modal.as_mut() {
        if let Some(r) = lock(&m.targets_slot).take() {
            m.stage = Stage::Choose;
            // 默认选第一个；分区对拷的目标默认选第二个（与源分区不同）
            if let Ok(list) = &r {
                if !list.is_empty() {
                    preset = Some((m.tool, list.len()));
                }
            }
            m.targets = Some(r);
        }
        if let Some((target, r)) = lock(&m.second_slot).take() {
            if m.second_for.as_deref() == Some(target.as_str()) {
                // 重置密码：账户默认选第一个
                if matches!(&r, Ok(list) if !list.is_empty()) {
                    second_preset = true;
                }
                m.second = Some(r);
            }
        }
        if let Some(r) = lock(&m.folder_slot).take() {
            if r.is_some() {
                m.folder = r;
            }
        }
        if m.stage == Stage::Running && m.job.as_ref().is_some_and(|h| h.finished()) {
            m.stage = Stage::Done;
        }
    }
    if let Some((tool, n)) = preset {
        s.tools.modal_ui.select(0, Some(0));
        if tool == ToolId::PartitionCopy && n > 1 {
            s.tools.modal_ui.select(1, Some(1));
        }
    }
    if second_preset {
        s.tools.modal_ui.select(1, Some(0));
    }
    let sel = [s.tools.modal_ui.selection(0), s.tools.modal_ui.selection(1)];
    let now = ui.now();
    let copied = s
        .tools
        .modal
        .as_ref()
        .and_then(|m| m.copied_at)
        .filter(|at| now - at < COPIED);
    if let Some(at) = copied {
        ui.refresh_after(at + COPIED - now);
    }
    let spec = s
        .tools
        .modal
        .as_ref()
        .map(|m| build_spec(m, sel, copied.is_some()));
    let action = crate::modal::show(ui, &mut s.tools.modal_ui, spec.as_ref());
    let sel = [s.tools.modal_ui.selection(0), s.tools.modal_ui.selection(1)];
    // 重置密码：选了系统就读取账户
    if let Some(m) = s.tools.modal.as_mut() {
        if m.tool == ToolId::ResetPassword && m.stage == Stage::Choose {
            if let Some((target, _)) = value(&m.targets, sel[0]) {
                if m.second_for.as_deref() != Some(target.as_str()) {
                    m.second_for = Some(target.clone());
                    m.second = None;
                    // 换了系统：账户列表重新读取，原来选的账户作废
                    s.tools.modal_ui.select(1, None);
                    let be = s.be.clone();
                    let t2 = target.clone();
                    spawn(ui, &m.second_slot, move || {
                        (t2.clone(), be.tool_accounts(&t2))
                    });
                }
            }
        }
    }
    if let Some(a) = action {
        handle(ui, s, a, sel);
    }
    // 读取和任务的进展会自己通知界面（`spawn`、`JobHandle`）；不要在这里定时刷新：每次刷新都要重建整个工具箱页面
}

fn verb(id: ToolId) -> String {
    match kind(id) {
        Kind::Modal(v) | Kind::Direct(v) => t!(v),
        Kind::Page => t!("打开"),
    }
}

/// 对话框内容。`sel`：两个选择（目标 / 第二项）的当前值，决定主按钮能不能点；`copied`：刚复制过结果
fn build_spec(m: &ToolModal, sel: [Option<usize>; 2], copied: bool) -> ModalSpec {
    let name = t!(title(m.tool));
    let close = || vec![ModalButton::primary(&t!("关闭"), true)];
    match m.stage {
        Stage::Loading => ModalSpec {
            title: name,
            parts: vec![ModalPart::Progress(None, t!("正在检测 Windows 分区"))],
            buttons: vec![ModalButton::normal(&t!("取消"))],
        },
        Stage::Choose => {
            let list = options(&m.targets);
            if let Some(Err(e)) = &m.targets {
                return ModalSpec {
                    title: name,
                    parts: vec![ModalPart::Text(e.clone())],
                    buttons: close(),
                };
            }
            if list.is_empty() {
                let text = match m.tool {
                    ToolId::RepairBoot => t!("未检测到包含Windows系统的分区"),
                    ToolId::PartitionCopy => t!("未找到分区"),
                    ToolId::RemoveNvidia | ToolId::ResetPassword => t!("未检测到 Windows 系统"),
                    _ => t!("未检测到其他 Windows 分区"),
                };
                return ModalSpec {
                    title: name,
                    parts: vec![ModalPart::Empty('\u{E946}', text, String::new())],
                    buttons: close(),
                };
            }
            let target = |label: &str, list: Vec<String>| ModalPart::Choice {
                id: 0,
                label: t!(label),
                options: list,
            };
            let mut parts = Vec::new();
            let mut ready = sel[0].is_some();
            match m.tool {
                ToolId::RepairBoot => {
                    parts.push(ModalPart::Hint(t!(
                        "LetRecovery 会根据目标磁盘和系统环境自动选择修复方式。"
                    )));
                    parts.push(target("目标系统", list));
                }
                ToolId::ImportStorageDriver => {
                    parts.push(ModalPart::Hint(t!("将 LetRecovery 附带的存储控制器驱动导入另一个 Windows，解决该系统无法识别硬盘的问题。")));
                    parts.push(target("目标系统", list));
                }
                ToolId::RemoveNvidia => parts.push(target("目标系统", list)),
                ToolId::DriverBackupRestore => {
                    parts.push(ModalPart::Radio {
                        id: 1,
                        label: t!("操作"),
                        options: vec![t!("导出驱动"), t!("导入驱动")],
                    });
                    parts.push(target("目标系统", list));
                    parts.push(ModalPart::Field {
                        label: t!("文件夹"),
                        value: m
                            .folder
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                        button: t!("浏览..."),
                    });
                    ready = ready && m.folder.is_some();
                }
                ToolId::PartitionCopy => {
                    parts.push(target("源分区", list.clone()));
                    parts.push(ModalPart::Choice {
                        id: 1,
                        label: t!("目标分区"),
                        options: list,
                    });
                    ready = matches!(sel, [Some(a), Some(b)] if a != b);
                    if matches!(sel, [Some(a), Some(b)] if a == b) {
                        parts.push(ModalPart::Hint(t!("源分区和目标分区不能相同")));
                    }
                }
                ToolId::ResetPassword => {
                    parts.push(target("目标系统", list));
                    match &m.second {
                        None if m.second_for.is_some() => {
                            parts.push(ModalPart::Progress(None, t!("正在读取账户")))
                        }
                        Some(Err(e)) => parts.push(ModalPart::Text(e.clone())),
                        Some(Ok(accounts)) if accounts.is_empty() => {
                            parts.push(ModalPart::Text(t!("未找到本地账户")))
                        }
                        Some(Ok(accounts)) => {
                            parts.push(ModalPart::Choice {
                                id: 1,
                                label: t!("账户"),
                                options: accounts.iter().map(|(_, l)| l.clone()).collect(),
                            });
                            parts.push(ModalPart::Hint(t!("将清空该账户密码并启用账户。")));
                        }
                        None => {}
                    }
                    ready = ready
                        && sel[1].is_some()
                        && matches!(&m.second, Some(Ok(a)) if !a.is_empty());
                }
                _ => {}
            }
            ModalSpec {
                title: name,
                parts,
                // 主按钮进入确认（同一个对话框里切换）；选好之前不能点
                buttons: vec![
                    ModalButton::primary(&verb(m.tool), ready).keep_open(),
                    ModalButton::normal(&t!("取消")),
                ],
            }
        }
        Stage::Confirm => {
            let (_, c) = m.confirm.clone().expect("confirm");
            let back = ModalButton::normal(&t!(if m.back_to_choose {
                "返回检查"
            } else {
                "取消"
            }));
            ModalSpec {
                title: c.title,
                parts: vec![ModalPart::Text(c.content)],
                buttons: vec![
                    ModalButton::primary(&c.primary, true).keep_open(),
                    // “返回检查”回到选择，对话框不关闭
                    if m.back_to_choose {
                        back.keep_open()
                    } else {
                        back
                    },
                ],
            }
        }
        Stage::Running => {
            let v = m.job.as_ref().map(|h| h.view()).unwrap_or_default();
            let text = if v.text.is_empty() {
                t!("正在处理")
            } else {
                v.text.clone()
            };
            ModalSpec {
                title: name,
                parts: vec![ModalPart::Progress(v.percent, text)],
                // 不能取消的任务：取消按钮不可用，Esc 也不会关闭
                buttons: vec![ModalButton::normal(&t!("取消"))
                    .enabled(v.cancellable)
                    .keep_open()],
            }
        }
        Stage::Done => {
            let outcome = m.job.as_ref().and_then(|h| h.view().outcome);
            match outcome {
                Some(JobOutcome::Success {
                    title: t,
                    detail,
                    report,
                    restart,
                }) => {
                    let mut parts = Vec::new();
                    if !detail.is_empty() {
                        parts.push(ModalPart::Text(detail));
                    }
                    // 底部依次是：立即重启、复制、关闭。“关闭”总在最后，Esc 等于点它；复制不占内容的位置
                    let mut buttons = Vec::new();
                    if restart {
                        buttons.push(ModalButton::primary(&t!("立即重启"), true));
                    }
                    if report.is_some() {
                        let label = if copied {
                            t!("已复制")
                        } else {
                            t!("复制")
                        };
                        buttons.push(ModalButton::normal(&label).keep_open());
                    }
                    buttons.push(ModalButton::normal(&t!("关闭")));
                    if let Some(r) = &report {
                        parts.push(match r {
                            Report::Pairs(p) => ModalPart::Pairs(p.clone()),
                            Report::Table { columns, rows } => ModalPart::Table {
                                columns: columns.clone(),
                                rows: rows.clone(),
                            },
                        });
                    }
                    ModalSpec {
                        title: t,
                        parts,
                        buttons,
                    }
                }
                Some(JobOutcome::Failed { title: t, detail }) => ModalSpec {
                    title: t,
                    parts: vec![ModalPart::Text(if detail.is_empty() {
                        t!("请稍后重试。")
                    } else {
                        detail
                    })],
                    buttons: close(),
                },
                Some(JobOutcome::Cancelled { detail }) => ModalSpec {
                    title: t!("已取消"),
                    parts: if detail.is_empty() {
                        Vec::new()
                    } else {
                        vec![ModalPart::Text(detail)]
                    },
                    buttons: close(),
                },
                None => ModalSpec {
                    title: name,
                    parts: Vec::new(),
                    buttons: close(),
                },
            }
        }
    }
}

fn handle(ui: &mut Ui, s: &mut S, action: ModalAction, sel: [Option<usize>; 2]) {
    let Some(m) = s.tools.modal.as_mut() else {
        return;
    };
    let tool = m.tool;
    match (m.stage, action) {
        (Stage::Loading, _) => s.tools.modal = None,
        (Stage::Choose, ModalAction::Field(_)) => {
            let be = s.be.clone();
            spawn(ui, &m.folder_slot, move || {
                be.pick_folder(std::path::Path::new(""))
            });
        }
        (Stage::Choose, ModalAction::Button(0)) => {
            let target = value(&m.targets, sel[0]);
            let request = match tool {
                ToolId::RepairBoot => target.map(|(v, _)| ToolRequest::RepairBoot { target: v }),
                ToolId::RemoveNvidia => {
                    target.map(|(v, _)| ToolRequest::RemoveNvidia { target: v })
                }
                ToolId::ImportStorageDriver => {
                    target.map(|(v, _)| ToolRequest::ImportStorageDriver { target: v })
                }
                ToolId::DriverBackupRestore => match (target, sel[1], m.folder.clone()) {
                    (Some((v, _)), Some(op), Some(directory)) => {
                        Some(ToolRequest::TransferDrivers {
                            export: op == 0,
                            target: v,
                            directory,
                        })
                    }
                    _ => None,
                },
                ToolId::PartitionCopy => match (target, value(&m.targets, sel[1])) {
                    (Some((a, _)), Some((b, _))) if !a.eq_ignore_ascii_case(&b) => {
                        Some(ToolRequest::PartitionCopy {
                            source: a,
                            target: b,
                        })
                    }
                    (Some(_), Some(_)) => {
                        ui.toast(&t!("源分区和目标分区不能相同"), "", Severity::Warning);
                        None
                    }
                    _ => None,
                },
                ToolId::ResetPassword => match (target, value(&m.second, sel[1])) {
                    (Some((v, _)), Some((account, _))) => {
                        Some(ToolRequest::ResetPassword { target: v, account })
                    }
                    _ => None,
                },
                _ => None,
            };
            let Some(request) = request else {
                ui.toast(&t!("请先选择"), "", Severity::Warning);
                return;
            };
            // 确认文字：后端给出的与经典界面一致；修复引导、驱动操作的文字在这里拼
            let confirm = match &request {
                ToolRequest::RepairBoot { target } => Some(ToolConfirm {
                    title: t!("确认修复 Windows 引导"),
                    content: crate::i18n::tr_args(
                        "目标系统分区：{}\n\nLetRecovery 将自动根据目标磁盘和系统环境选择正确的引导修复方式。",
                        std::slice::from_ref(target),
                    ),
                    primary: t!("确认修复"),
                }),
                ToolRequest::TransferDrivers { export, target, directory } => Some(ToolConfirm {
                    title: t!("确认驱动操作"),
                    content: crate::i18n::tr_args(
                        "操作：{}\n系统分区：{}\n目录：{}\n\n请确认目标和目录正确。",
                        &[t!(if *export { "导出驱动" } else { "导入驱动" }), target.clone(), directory.display().to_string()],
                    ),
                    primary: t!("确认执行"),
                }),
                other => s.be.tool_confirmation(other),
            };
            let Some(m) = s.tools.modal.as_mut() else {
                return;
            };
            match confirm {
                Some(c) => {
                    m.confirm = Some((request, c));
                    m.stage = Stage::Confirm;
                    m.back_to_choose = true;
                }
                None => ui.toast(&t!("所选系统分区已不可用，请重新选择"), "", Severity::Error),
            }
        }
        (Stage::Choose, _) => s.tools.modal = None,
        (Stage::Confirm, ModalAction::Button(0)) => {
            if let Some((request, _)) = m.confirm.clone() {
                run(ui, s, request);
            }
        }
        (Stage::Confirm, _) => {
            if m.back_to_choose {
                m.stage = Stage::Choose;
            } else {
                s.tools.modal = None;
            }
        }
        (Stage::Running, _) => {
            if let Some(h) = &m.job {
                h.cancel();
            }
        }
        (Stage::Done, ModalAction::Button(i)) => {
            let (restart, report) = match m.job.as_ref().and_then(|h| h.view().outcome) {
                Some(JobOutcome::Success {
                    restart, report, ..
                }) => (restart, report),
                _ => (false, None),
            };
            match report {
                // “复制”：对话框不关闭，按钮短暂显示“已复制”
                Some(report) if i == usize::from(restart) => {
                    if s.be.copy_text(&report_text(&report)) {
                        m.copied_at = Some(ui.now());
                    }
                }
                _ => {
                    if i == 0 && restart {
                        s.be.restart();
                    }
                    s.tools.modal = None;
                }
            }
        }
        (Stage::Done, _) => s.tools.modal = None,
    }
    let _ = ToolsState::default;
    ui.rebuild();
}

/// 直接执行的工具卡片按钮完成后的文字与时刻：时间同步“已同步”，启动 Ghost / 磁盘空间分析“已启动”
pub(super) fn direct_done(s: &S, id: ToolId) -> (String, Option<f64>) {
    match id {
        ToolId::TimeSync => (t!("已同步"), s.sync_done),
        _ => (
            t!("已启动"),
            s.tools
                .direct
                .done
                .filter(|(t, _)| *t == id)
                .map(|(_, at)| at),
        ),
    }
}

/// 时间同步是不是从工具箱的“同步”按钮发起的（按钮自己显示“已同步”，应用不再弹通知）
pub(super) fn sync_from_tools(s: &S) -> bool {
    s.tools.direct.sync_started
}
