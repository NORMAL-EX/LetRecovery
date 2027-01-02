// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱页：按用途分组列出全部工具。新界面已实现的工具在本页完成；其余工具在经典界面中打开。
use super::{lock, S};

#[path = "app_clean.rs"]
mod clean;
#[path = "app_tool_modal.rs"]
mod flow;
#[path = "app_partition.rs"]
mod partition;
#[path = "app_search.rs"]
mod search;
#[path = "app_software.rs"]
mod software;
#[path = "app_usb.rs"]
mod usb;
use crate::controls_ext::{due, empty_state, feedback_button_sized, fit_col, fit_select, FitRows};
use crate::jobs::{self, JobAction, JobHandle};
use crate::model::*;
use crate::{clock, i18n, t};
use fluent::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// 工具目标列表（值, 显示名）或错误
type Targets = Result<Vec<(String, String)>, String>;
type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
pub(super) struct ToolsState {
    open: Option<ToolId>,
    job: Option<(ToolId, JobHandle)>,
    file: Option<PathBuf>,
    expected: String,
    picking: bool,
    picked: Arc<Mutex<Option<Option<PathBuf>>>>,
    table: TableState,
    confirm_reset: bool,
    // 需要选目标的工具（修复引导、驱动备份与恢复）
    targets: Option<Targets>,
    targets_loading: bool,
    /// (请求编号, 结果)：只收编号最新的一次，切换工具后旧的结果丢掉
    targets_slot: Slot<(u64, Targets)>,
    targets_gen: u64,
    targets_for: Option<ToolId>,
    target: usize,
    import: usize,
    folder: Option<PathBuf>,
    folder_picking: bool,
    folder_slot: Arc<Mutex<Option<Option<PathBuf>>>>,
    confirm: bool,
    /// 启动后要打开的工具
    pending: Option<ToolId>,
    // 重置系统密码：所选系统的账户
    accounts: Option<Targets>,
    accounts_for: Option<String>,
    accounts_slot: Slot<(String, Targets)>,
    account: usize,
    // 批量格式化
    volumes: Option<Result<Vec<FormatVolume>, String>>,
    volumes_slot: Slot<Result<Vec<FormatVolume>, String>>,
    volume_table: TableState,
    file_system: usize,
    format_label: String,
    // 移除 APPX：所选系统的应用
    packages: Option<Targets>,
    packages_for: Option<String>,
    /// 刚移除过应用，列表要重新读
    packages_stale: bool,
    packages_slot: Slot<(String, Targets)>,
    package_table: TableState,
    // BitLocker 管理
    locks: Option<Result<Vec<LockVolume>, String>>,
    locks_slot: Slot<Result<Vec<LockVolume>, String>>,
    lock_table: TableState,
    lock_action: usize,
    unlock_for: Option<String>,
    // 一键分区
    part: partition::PartitionState,
    // 清理 C 盘
    search: search::SearchState,
    clean: clean::CleanState,
    usb: usb::UsbState,
    software: software::SoftwareState,
    // 无损扩大 C 盘
    expand: Option<Result<ExpandInfo, String>>,
    expand_slot: Slot<Result<ExpandInfo, String>>,
    expand_gb: f64,
    // 分区对拷：目标的下标（源用 target）
    copy_to: usize,
    // 对话框里完成的工具、直接执行的工具
    modal: Option<flow::ToolModal>,
    direct: flow::DirectState,
    /// 等待确认的请求与确认文字
    confirm_request: Option<(ToolRequest, ToolConfirm)>,
    confirm_open: bool,
    /// 定时静默重读：BitLocker 状态、批量格式化的分区、工具目标
    locks_next: f64,
    locks_loading: bool,
    volumes_next: f64,
    volumes_loading: bool,
    targets_next: f64,
    /// 对话框的状态（选择、勾选、密码）
    modal_ui: crate::modal::ModalState,
    unlock_ui: crate::modal::ModalState,
}

impl ToolsState {
    pub(super) fn opening(tool: Option<ToolId>) -> ToolsState {
        ToolsState {
            pending: tool,
            ..ToolsState::default()
        }
    }
}

/// 工具名（原文，沿用经典界面的翻译键）
pub(super) fn title(id: ToolId) -> &'static str {
    match id {
        ToolId::RepairBoot => "修复系统引导",
        ToolId::DriverBackupRestore => "驱动备份与恢复",
        ToolId::ImportStorageDriver => "导入存储驱动",
        ToolId::TimeSync => "时间同步",
        ToolId::ResetNetwork => "重置网络",
        ToolId::ResetPassword => "重置系统密码",
        ToolId::RemoveNvidia => "卸载 NVIDIA 驱动",
        ToolId::RemoveAppx => "移除 APPX",
        ToolId::EnterPeMaintenance => "重启到维护环境",
        ToolId::FindFiles => "查找文件",
        ToolId::CleanDisk => "清理 C 盘",
        ToolId::MakeUsb => "制作启动 U 盘",
        ToolId::QuickPartition => "一键分区",
        ToolId::PartitionCopy => "分区对拷",
        ToolId::BatchFormat => "批量格式化",
        ToolId::ExpandC => "无损扩大 C 盘",
        ToolId::ManageBitLocker => "管理 BitLocker",
        ToolId::DiskSpace => "磁盘空间分析",
        ToolId::RunGhost => "运行 Ghost",
        ToolId::HardwareInspector => "详细硬件检测",
        ToolId::NetworkInfo => "网络信息",
        ToolId::SoftwareList => "软件列表",
        ToolId::VerifyImage => "校验系统镜像",
        ToolId::FileHash => "文件哈希校验",
        ToolId::GhoPassword => "查看 GHO 密码",
    }
}

fn group(id: ToolId) -> usize {
    match id {
        ToolId::RepairBoot
        | ToolId::DriverBackupRestore
        | ToolId::ImportStorageDriver
        | ToolId::TimeSync
        | ToolId::ResetNetwork
        | ToolId::ResetPassword
        | ToolId::RemoveNvidia
        | ToolId::RemoveAppx
        | ToolId::EnterPeMaintenance
        | ToolId::MakeUsb => 0,
        ToolId::FindFiles
        | ToolId::CleanDisk
        | ToolId::QuickPartition
        | ToolId::PartitionCopy
        | ToolId::BatchFormat
        | ToolId::ExpandC
        | ToolId::ManageBitLocker
        | ToolId::DiskSpace
        | ToolId::RunGhost => 1,
        _ => 2,
    }
}

const GROUPS: [&str; 3] = ["系统维护", "磁盘与分区", "检测与校验"];

/// 工具的一句话说明（原文，翻译键）
pub(super) fn description(id: ToolId) -> &'static str {
    match id {
        ToolId::RepairBoot => "重建 Windows 的启动项",
        ToolId::DriverBackupRestore => "导出或导入另一个 Windows 的驱动",
        ToolId::ImportStorageDriver => "让另一个 Windows 识别硬盘控制器",
        ToolId::TimeSync => "使用网络时间校准系统时钟",
        ToolId::ResetNetwork => "重置网络设置并重新连接",
        ToolId::ResetPassword => "清空本地账户密码并启用账户",
        ToolId::RemoveNvidia => "彻底移除 NVIDIA 显卡驱动",
        ToolId::RemoveAppx => "删除预装的应用",
        ToolId::EnterPeMaintenance => "重启进入维护环境修复系统",
        ToolId::FindFiles => "输入名称，快速查找文件",
        ToolId::CleanDisk => "删除不需要的文件，释放空间",
        ToolId::MakeUsb => "用于在电脑无法进入系统时修复或重新安装",
        ToolId::QuickPartition => "新建、调整、格式化分区，扩大 C 盘",
        ToolId::PartitionCopy => "将分区的全部文件复制到另一个分区",
        ToolId::BatchFormat => "一次格式化多个分区",
        ToolId::ExpandC => "将相邻分区的空间分配给 C 盘",
        ToolId::ManageBitLocker => "读取恢复密钥、暂停保护或解密",
        ToolId::DiskSpace => "查看占用空间的文件",
        ToolId::RunGhost => "启动 Ghost 备份还原工具",
        ToolId::HardwareInspector => "查看处理器、主板、内存等详情",
        ToolId::NetworkInfo => "查看网络适配器与 IP 地址",
        ToolId::SoftwareList => "查看、修改或卸载已安装的软件",
        ToolId::VerifyImage => "检查镜像文件是否完整",
        ToolId::FileHash => "计算文件的 SHA-256 并比对",
        ToolId::GhoPassword => "读取 Ghost 镜像的密码",
    }
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    if let Some(id) = s.tools.pending.take() {
        match flow::kind(id) {
            flow::Kind::Page => open_tool(ui, s, id),
            _ => flow::start(ui, s, id),
        }
    }
    // 文件选择对话框的结果
    if let Some(r) = lock(&s.tools.picked).take() {
        s.tools.picking = false;
        if r.is_some() {
            s.tools.file = r;
        }
    }
    if let Some(r) = lock(&s.tools.folder_slot).take() {
        s.tools.folder_picking = false;
        if r.is_some() {
            s.tools.folder = r;
        }
    }
    let packages = lock(&s.tools.packages_slot).take();
    if let Some((target, r)) = packages {
        if s.tools.packages_for.as_deref() == Some(target.as_str()) {
            s.tools.package_table = TableState {
                version: s.tools.package_table.version + 1,
                ..TableState::default()
            };
            s.tools.packages = Some(r);
        }
    }
    let expand = lock(&s.tools.expand_slot).take();
    if let Some(r) = expand {
        if let Ok(info) = &r {
            s.tools.expand_gb = (info.default_mb as f64 / 1024.0 * 10.0).round() / 10.0;
        }
        s.tools.expand = Some(r);
    }
    let locks = lock(&s.tools.locks_slot).take();
    if let Some(r) = locks {
        s.tools.locks_loading = false;
        s.tools.locks_next = ui.now() + 5.0;
        // 内容没变就不动（保留选中项）；变了按盘符保留原来的选择，没有就选第一个
        let changed = !matches!((&s.tools.locks, &r), (Some(Ok(a)), Ok(b)) if same_locks(a, b));
        // 还是同一批（只是数值或状态变了）：只换数据，不重建表格，免得表格重新排版、页面跳一下
        if changed && matches!((&s.tools.locks, &r), (Some(Ok(a)), Ok(b)) if same_lock_keys(a, b)) {
            s.tools.locks = Some(r);
        } else if changed {
            let keep = s
                .tools
                .lock_table
                .first()
                .and_then(|i| match &s.tools.locks {
                    Some(Ok(a)) => a.get(i).map(|v| v.drive.clone()),
                    _ => None,
                });
            let pick = match &r {
                Ok(list) if !list.is_empty() => Some(
                    keep.and_then(|d| list.iter().position(|v| v.drive == d))
                        .unwrap_or(0),
                ),
                _ => None,
            };
            s.tools.lock_table = TableState {
                selected: pick.into_iter().collect(),
                version: s.tools.lock_table.version + 1,
                ..TableState::default()
            };
            s.tools.locks = Some(r);
        }
    }
    let volumes = lock(&s.tools.volumes_slot).take();
    if let Some(r) = volumes {
        s.tools.volumes_loading = false;
        s.tools.volumes_next = ui.now() + 10.0;
        let changed = !matches!((&s.tools.volumes, &r), (Some(Ok(a)), Ok(b)) if same_volumes(a, b));
        // 还是同一批（只是数值或状态变了）：只换数据，不重建表格，免得表格重新排版、页面跳一下
        if changed
            && matches!((&s.tools.volumes, &r), (Some(Ok(a)), Ok(b)) if same_volume_keys(a, b))
        {
            s.tools.volumes = Some(r);
        } else if changed {
            // 按盘符保留原来勾选的分区（批量格式化不默认勾选）
            let keep: Vec<String> = match &s.tools.volumes {
                Some(Ok(a)) => s
                    .tools
                    .volume_table
                    .selected
                    .iter()
                    .filter_map(|i| a.get(*i).map(|v| v.drive.clone()))
                    .collect(),
                _ => Vec::new(),
            };
            let selected = match &r {
                Ok(b) => b
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| keep.contains(&v.drive))
                    .map(|(i, _)| i)
                    .collect(),
                _ => Vec::new(),
            };
            s.tools.volume_table = TableState {
                selected,
                version: s.tools.volume_table.version + 1,
                ..TableState::default()
            };
            s.tools.volumes = Some(r);
        }
    }
    let accounts = lock(&s.tools.accounts_slot).take();
    if let Some((target, r)) = accounts {
        if s.tools.accounts_for.as_deref() == Some(target.as_str()) {
            s.tools.account = 0;
            s.tools.accounts = Some(r);
        }
    }
    if let Some((gen, r)) = lock(&s.tools.targets_slot).take() {
        if gen == s.tools.targets_gen {
            s.tools.targets_loading = false;
            s.tools.target = 0;
            s.tools.targets = Some(r);
        }
    }
    match s.tools.open {
        Some(id) => detail(ui, s, id),
        None => {
            flow::frame(ui, s);
            let mut run_now: Option<ToolId> = None;
            // 扩大 C 盘在一键分区里
            let tools: Vec<ToolId> =
                s.be.tools()
                    .into_iter()
                    .filter(|id| *id != ToolId::ExpandC)
                    .collect();
            let mut open = None;
            // 卡片按钮一样宽：取所有按钮文字（含“正在同步”、完成后的“对号 + 已同步 / 已启动”）里最宽的
            let btn_w = {
                let w = |t: &str| ui.cx.fonts.shape(t, 14.0, 400).width;
                let mut m = w(&t!("打开")).max(w(&t!("正在同步")));
                for id in tools.iter().copied() {
                    if let flow::Kind::Direct(v) | flow::Kind::Modal(v) = flow::kind(id) {
                        m = m.max(w(&t!(v)));
                    }
                }
                m = m.max(w(&t!("已同步")) + 24.0).max(w(&t!("已启动")) + 24.0);
                (m + 32.0).ceil().max(96.0)
            };
            // 去掉边距、图标、按钮以后，文字至少要有这么宽；德语按钮很长，窗口不够宽时一行就只放一张
            let card_w = 32.0 + 16.0 + 24.0 + 155.0 + btn_w;
            for (g, name) in GROUPS.iter().enumerate() {
                let items: Vec<ToolId> = tools.iter().copied().filter(|t| group(*t) == g).collect();
                if items.is_empty() {
                    continue;
                }
                ui.keyed(g, |ui| {
                    ui.section(&t!(name), |ui| {
                        // 两列卡片：标题、一句话说明，右侧“打开”；在经典界面中提供的工具标出
                        ui.tiles(card_w, 3, |ui| {
                            for id in items.iter().copied() {
                                ui.keyed(id as u32, |ui| {
                                    ui.card_middle(|ui| {
                                        ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                                            crate::controls_ext::icon(ui, tool_icon(id));
                                            ui.column_gap(2.0, |ui| {
                                                ui.text(&t!(title(id)));
                                                ui.caption(&t!(description(id)));
                                            });
                                            ui.row(|ui| {
                                                if !s.be.tool_is_native(id) {
                                                    ui.tag(&t!("经典界面"), TagKind::Neutral);
                                                }
                                                let syncing = id == ToolId::TimeSync && s.syncing();
                                                match flow::kind(id) {
                                                    flow::Kind::Direct(v)
                                                        if s.be.tool_is_native(id) =>
                                                    {
                                                        // 点完短暂显示对号与“已同步 / 已启动”
                                                        let label = if syncing {
                                                            t!("正在同步")
                                                        } else {
                                                            t!(v)
                                                        };
                                                        let (done, at) = flow::direct_done(s, id);
                                                        if feedback_button_sized(
                                                            ui, &label, &done, true, !syncing, at,
                                                            btn_w,
                                                        ) {
                                                            run_now = Some(id);
                                                        }
                                                    }
                                                    flow::Kind::Modal(v)
                                                        if s.be.tool_is_native(id) =>
                                                    {
                                                        if ui.primary(&t!(v)).width(btn_w).clicked()
                                                        {
                                                            run_now = Some(id);
                                                        }
                                                    }
                                                    _ => {
                                                        if ui
                                                            .button(&t!("打开"))
                                                            .width(btn_w)
                                                            .clicked()
                                                        {
                                                            open = Some(id);
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                    });
                                });
                            }
                        });
                    });
                });
            }
            if let Some(id) = open {
                open_tool(ui, s, id);
            }
            if let Some(id) = run_now {
                flow::start(ui, s, id);
            }
        }
    }
}

fn open_tool(ui: &mut Ui, s: &mut S, id: ToolId) {
    // 扩大 C 盘已经并入一键分区
    let expand = id == ToolId::ExpandC;
    let id = if expand { ToolId::QuickPartition } else { id };
    s.tools.open = Some(id);
    s.tools.file = None;
    s.tools.expected.clear();
    s.tools.table = TableState {
        version: s.tools.table.version + 1,
        ..TableState::default()
    };
    s.tools.targets = None;
    s.tools.packages = None;
    s.tools.packages_for = None;
    s.tools.folder = None;
    s.tools.import = 0;
    // 只读列表打开即开始读取；需要目标的工具先读取目标
    if s.be.tool_is_native(id) {
        match id {
            ToolId::SoftwareList => software::open(ui, s),
            ToolId::BatchFormat => load_volumes(ui, s),
            ToolId::ManageBitLocker => load_locks(ui, s),
            ToolId::QuickPartition => partition::open(ui, s, expand),
            ToolId::CleanDisk => clean::open(ui, s),
            ToolId::FindFiles => search::open(s),
            ToolId::MakeUsb => usb::open(ui, s),
            ToolId::HardwareInspector => run(ui, s, id, ToolRequest::HardwareInspector),
            ToolId::NetworkInfo => run(ui, s, id, ToolRequest::NetworkInfo),
            ToolId::RepairBoot
            | ToolId::DriverBackupRestore
            | ToolId::RemoveNvidia
            | ToolId::RemoveAppx => load_targets(ui, s, id, false),
            _ => {}
        }
    }
    ui.rebuild();
}

fn run(ui: &mut Ui, s: &mut S, id: ToolId, request: ToolRequest) {
    if matches!(request, ToolRequest::RemoveAppx { .. }) {
        s.tools.packages_stale = true;
    }
    // 这几项的请求内容由后端在确认前记下，这里只按种类开始
    if matches!(
        request,
        ToolRequest::QuickPartition | ToolRequest::QuickManage
    ) {
        partition::reload_after_job(s);
    }
    let job = match request {
        ToolRequest::ExpandC => s.be.expand_start(),
        ToolRequest::QuickPartition => s.be.quick_start(),
        ToolRequest::QuickManage => s.be.quick_manage_start(),
        other => s.be.run_tool(other),
    };
    match job {
        Ok(job) => s.tools.job = Some((id, JobHandle::spawn(job, ui.proxy()))),
        Err(e) => ui.toast(&t!("无法运行工具"), &e, Severity::Error),
    }
}

/// 读取工具目标；`retry` = 用户点了“重试”或“刷新”（加载状态至少显示 RETRY_MIN）
fn load_targets(ui: &mut Ui, s: &mut S, id: ToolId, retry: bool) {
    if s.tools.targets_loading && s.tools.targets_for == Some(id) {
        return;
    }
    s.tools.targets = None;
    spawn_targets(ui, s, id, retry);
}

/// 读工具目标（后台）。每次读取有编号，结果只在编号仍是最新时才用；旧的读取晚到也不会覆盖新的
fn spawn_targets(ui: &mut Ui, s: &mut S, id: ToolId, retry: bool) {
    s.tools.targets_gen += 1;
    s.tools.targets_for = Some(id);
    s.tools.targets_loading = true;
    let gen = s.tools.targets_gen;
    let (be, slot, proxy) = (s.be.clone(), s.tools.targets_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        let r = be.tool_targets(id);
        if retry {
            jobs::hold(started, jobs::RETRY_MIN);
        }
        let mut g = lock(&slot);
        if g.as_ref().is_none_or(|(old, _)| *old <= gen) {
            *g = Some((gen, r));
        }
        drop(g);
        proxy.refresh();
    });
}

/// 目标选择；返回所选目标（值, 显示名）
fn target_row(
    ui: &mut Ui,
    s: &mut S,
    id: ToolId,
    label: &str,
    empty: &str,
) -> Option<(String, String)> {
    let list = match &s.tools.targets {
        None => {
            crate::controls_ext::loading_state(ui, &t!("正在检测 Windows 分区"), "");
            // 没有人在读就在这里开始读：哪个工具忘了在打开时读取，也不会一直转圈
            if !s.tools.targets_loading {
                spawn_targets(ui, s, id, false);
            }
            return None;
        }
        Some(Err(e)) => {
            let e = e.clone();
            empty_state(ui, '\u{E7BA}', &t!("无法检测 Windows 分区"), &e);
            if due(ui, &mut s.tools.targets_next, s.tools.targets_loading, 10.0) {
                poll_targets(ui, s, id);
            }
            return None;
        }
        Some(Ok(list)) => list.clone(),
    };
    if list.is_empty() {
        // 没有可选的系统 / 分区：空状态，定时自动再找（接上硬盘后不用手动刷新）
        empty_state(ui, '\u{E946}', empty, "");
        if due(ui, &mut s.tools.targets_next, s.tools.targets_loading, 10.0) {
            poll_targets(ui, s, id);
        }
        return None;
    }
    let labels: Vec<&str> = list.iter().map(|(_, l)| l.as_str()).collect();
    ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
        ui.label(label);
        ui.select(&mut s.tools.target, &labels).width(360.0);
    });
    list.get(s.tools.target.min(list.len() - 1)).cloned()
}

/// 解锁 BitLocker：选择密码或恢复密钥并输入（FluentRS 的密码框：圆点显示，可按住查看，不能复制）
fn unlock_modal(ui: &mut Ui, s: &mut S, id: ToolId) {
    use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec};
    let volume = s.tools.unlock_for.clone();
    let method = s.tools.unlock_ui.selection(0).unwrap_or(0);
    let secret = s.tools.unlock_ui.secret(0);
    let spec = volume.as_ref().map(|v| ModalSpec {
        title: t!("解锁 BitLocker"),
        parts: vec![
            ModalPart::Text(crate::i18n::tr_args("分区：{}", std::slice::from_ref(v))),
            ModalPart::Radio {
                id: 0,
                label: String::new(),
                options: vec![t!("密码"), t!("恢复密钥")],
            },
            ModalPart::Secret {
                id: 0,
                label: t!(if method == 1 {
                    "恢复密钥"
                } else {
                    "密码"
                }),
                placeholder: t!(if method == 1 {
                    "输入 48 位恢复密钥"
                } else {
                    "输入密码"
                }),
            },
            ModalPart::Hint(t!(
                "恢复密钥通常保存为文本文件，可能位于 U 盘或其他磁盘中。"
            )),
            ModalPart::Actions(vec![(t!("查找恢复密钥"), t!("查找恢复密钥"))]),
        ],
        buttons: vec![
            ModalButton::primary(&t!("解锁"), !secret.is_empty()),
            ModalButton::normal(&t!("取消")),
        ],
    });
    match modal::show(ui, &mut s.tools.unlock_ui, spec.as_ref()) {
        Some(ModalAction::Button(0)) => {
            if let Some(v) = volume {
                s.tools.unlock_for = None;
                match s.be.bitlocker_unlock(&v, method == 1, secret) {
                    Ok(job) => s.tools.job = Some((id, JobHandle::spawn(job, ui.proxy()))),
                    Err(e) => ui.toast(&t!("无法解锁"), &e, Severity::Error),
                }
                ui.rebuild();
            }
        }
        Some(ModalAction::Action(_)) => {
            if let Some(v) = volume {
                s.tools.unlock_for = None;
                match s.be.bitlocker_find_key(&v) {
                    Ok(job) => s.tools.job = Some((id, JobHandle::spawn(job, ui.proxy()))),
                    Err(e) => ui.toast(&t!("无法查找恢复密钥"), &e, Severity::Error),
                }
                ui.rebuild();
            }
        }
        Some(_) => {
            s.tools.unlock_for = None;
            ui.rebuild();
        }
        None => {}
    }
}

fn same_lock_keys(a: &[LockVolume], b: &[LockVolume]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.drive == y.drive)
}

fn same_volume_keys(a: &[FormatVolume], b: &[FormatVolume]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.drive == y.drive)
}

fn same_locks(a: &[LockVolume], b: &[LockVolume]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (&x.drive, &x.label, &x.total, &x.status, &x.protection)
                == (&y.drive, &y.label, &y.total, &y.status, &y.protection)
        })
}

fn same_volumes(a: &[FormatVolume], b: &[FormatVolume]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (&x.drive, &x.label, &x.file_system, &x.total, &x.free)
                == (&y.drive, &y.label, &y.file_system, &y.total, &y.free)
        })
}

/// 静默重读 BitLocker 状态（不清空当前列表；手动解锁、加密后几秒内自动更新）
fn reload_locks(ui: &mut Ui, s: &mut S) {
    s.tools.locks_loading = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.locks_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.bitlocker_volumes();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

/// 静默重读批量格式化的分区
fn reload_volumes(ui: &mut Ui, s: &mut S) {
    s.tools.volumes_loading = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.volumes_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.format_volumes();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

/// 静默重读工具目标（列表为空或读取失败时定时再试，不显示加载中）
fn poll_targets(ui: &mut Ui, s: &mut S, id: ToolId) {
    if s.tools.targets_loading {
        return;
    }
    spawn_targets(ui, s, id, false);
}

fn load_locks(ui: &mut Ui, s: &mut S) {
    s.tools.locks = None;
    let (be, slot, proxy) = (s.be.clone(), s.tools.locks_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.bitlocker_volumes();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

fn load_volumes(ui: &mut Ui, s: &mut S) {
    s.tools.volumes = None;
    let (be, slot, proxy) = (s.be.clone(), s.tools.volumes_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.format_volumes();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

/// 向后端要确认文字并弹出确认对话框
fn ask(ui: &mut Ui, s: &mut S, request: ToolRequest) {
    match s.be.tool_confirmation(&request) {
        Some(c) => {
            s.tools.confirm_request = Some((request, c));
            s.tools.confirm_open = true;
        }
        None => ui.toast(&t!("所选系统分区已不可用，请重新选择"), "", Severity::Error),
    }
}

fn running(s: &S) -> bool {
    s.tools.job.as_ref().is_some_and(|(_, h)| !h.finished())
        || clean::busy(s)
        || usb::busy(s)
        || super::uninstall::busy(s)
}

/// 从主页跳到某个工具：打开工具箱时直接进入
pub(super) fn request(s: &mut S, id: ToolId) {
    s.tools.pending = Some(id);
}

/// 界面调试：打开 BitLocker 的解锁对话框
pub(super) fn show_unlock(s: &mut S) {
    s.tools.unlock_for = Some("D:".into());
}

/// 离开工具箱页：收起打开的工具（工具还在运行时保留）
pub(super) fn leave(s: &mut S) {
    if s.tools.open.is_some() && !running(s) {
        s.tools.open = None;
        if s.tools.job.as_ref().is_some_and(|(_, h)| h.finished()) {
            s.tools.job = None;
        }
    }
}

fn pick_file(ui: &mut Ui, s: &mut S, title: String, filters: Vec<(String, Vec<String>)>) {
    if s.tools.picking {
        return;
    }
    s.tools.picking = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.picked.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.pick_file(&title, &filters);
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

/// “选择文件”一行：按钮 + 已选文件
fn file_row(ui: &mut Ui, s: &mut S, title: &str, filters: Vec<(String, Vec<String>)>) {
    let mut click = false;
    ui.row(|ui| {
        click = ui
            .button(&t!("选择文件"))
            .enabled(!s.tools.picking && !running(s))
            .clicked();
        match &s.tools.file {
            Some(p) => ui.text(&p.display().to_string()),
            None => ui.hint(&t!("未选择文件")),
        };
    });
    if click {
        pick_file(ui, s, title.to_string(), filters);
    }
}

fn detail(ui: &mut Ui, s: &mut S, id: ToolId) {
    // 页眉换成面包屑“工具箱 › 工具名”：导航栏的返回按钮、点“工具箱”都回到工具列表（工具运行中不可用）
    let crumb = ui.page_breadcrumb(&[t!("工具箱"), t!(title(id))]);
    if ui.page_back(!running(s)) || (crumb == Some(0) && !running(s)) {
        s.tools.open = None;
        if s.tools.job.as_ref().is_some_and(|(_, h)| h.finished()) {
            s.tools.job = None;
        }
        ui.rebuild();
        return;
    }
    let busy = running(s);
    match id {
        ToolId::FileHash => {
            let mut start = false;
            ui.card(|ui| {
                file_row(
                    ui,
                    s,
                    &t!("选择文件"),
                    vec![(t!("所有文件"), vec!["*".into()])],
                );
                ui.input(&mut s.tools.expected)
                    .placeholder(&t!("期望的 SHA-256（可选）"))
                    .width(520.0);
                start = ui.right(|ui| {
                    ui.primary(&t!("开始校验"))
                        .enabled(s.tools.file.is_some() && !busy)
                        .clicked()
                });
            });
            if start {
                if let Some(path) = s.tools.file.clone() {
                    let expected = s.tools.expected.trim().to_string();
                    run(ui, s, id, ToolRequest::FileHash { path, expected });
                }
            }
        }
        ToolId::GhoPassword => {
            let mut start = false;
            ui.card(|ui| {
                file_row(
                    ui,
                    s,
                    &t!("选择文件"),
                    vec![(t!("Ghost 镜像"), vec!["gho".into()])],
                );
                start = ui.right(|ui| {
                    ui.primary(&t!("读取"))
                        .enabled(s.tools.file.is_some() && !busy)
                        .clicked()
                });
            });
            if start {
                if let Some(path) = s.tools.file.clone() {
                    run(ui, s, id, ToolRequest::GhoPassword { path });
                }
            }
        }
        ToolId::VerifyImage => {
            let mut start = false;
            ui.card(|ui| {
                let exts = ["wim", "esd", "swm", "iso", "gho"]
                    .iter()
                    .map(|e| e.to_string())
                    .collect();
                file_row(ui, s, &t!("选择文件"), vec![(t!("系统镜像"), exts)]);
                start = ui.right(|ui| {
                    ui.primary(&t!("开始校验"))
                        .enabled(s.tools.file.is_some() && !busy)
                        .clicked()
                });
            });
            if start {
                if let Some(path) = s.tools.file.clone() {
                    run(ui, s, id, ToolRequest::VerifyImage { path });
                }
            }
        }
        ToolId::SoftwareList => software::page(ui, s),
        ToolId::NetworkInfo => {
            let refresh = ui.right(|ui| ui.button(&t!("刷新")).enabled(!busy).clicked());
            if refresh {
                s.tools.table = TableState {
                    version: s.tools.table.version + 1,
                    ..TableState::default()
                };
                run(ui, s, id, ToolRequest::NetworkInfo);
            }
        }
        ToolId::ResetNetwork => {
            let mut start = false;
            ui.card(|ui| {
                ui.text(&t!("重置网络设置并重新连接网络适配器。网络会短暂中断。"));
                start = ui.right(|ui| ui.primary(&t!("重置网络")).enabled(!busy).clicked());
            });
            if start {
                s.tools.confirm_reset = true;
            }
            if s.tools.confirm_reset {
                let r = ui.dialog(
                    &mut s.tools.confirm_reset,
                    &t!("重置网络"),
                    &t!("网络会短暂中断。是否继续？"),
                    &t!("重置"),
                    "",
                    &t!("取消"),
                );
                if r == Some(0) {
                    run(ui, s, id, ToolRequest::ResetNetwork);
                }
            }
        }
        ToolId::TimeSync => time_sync(ui, s),
        ToolId::RepairBoot => {
            let mut start = None;
            ui.card(|ui| {
                ui.text(&t!(
                    "LetRecovery 会根据目标磁盘和系统环境自动选择修复方式。"
                ));
                if let Some((value, _)) = target_row(
                    ui,
                    s,
                    id,
                    &t!("目标系统"),
                    &t!("未检测到包含Windows系统的分区"),
                ) {
                    if ui.right(|ui| ui.primary(&t!("开始修复")).enabled(!busy).clicked()) {
                        start = Some(value);
                    }
                }
            });
            if let Some(value) = start {
                s.tools.expected = value;
                s.tools.confirm = true;
            }
            if s.tools.confirm {
                let content = i18n::tr_args("目标系统分区：{}\n\nLetRecovery 将自动根据目标磁盘和系统环境选择正确的引导修复方式。", std::slice::from_ref(&s.tools.expected));
                let r = ui.dialog(
                    &mut s.tools.confirm,
                    &t!("确认修复 Windows 引导"),
                    &content,
                    &t!("确认修复"),
                    "",
                    &t!("返回检查"),
                );
                if r == Some(0) {
                    let target = s.tools.expected.clone();
                    run(ui, s, id, ToolRequest::RepairBoot { target });
                }
            }
        }
        ToolId::BatchFormat => {
            let list = match &s.tools.volumes {
                None => {
                    crate::controls_ext::loading_state(ui, &t!("正在读取分区"), "");
                    Vec::new()
                }
                Some(Err(e)) => {
                    let e = e.clone();
                    ui.infobar(&t!("无法读取分区"), &e, Severity::Error);
                    Vec::new()
                }
                Some(Ok(list)) => list.clone(),
            };
            if s.tools.volumes.as_ref().is_some_and(|r| r.is_ok()) {
                // 列宽按各列想要的宽度分，和安装页的分区表一样
                let fit = |ui: &Ui, h: &str, f: fn(&FormatVolume) -> &str, min: f32, max: f32| {
                    fit_col(ui, h, list.iter().map(f), min, max)
                };
                let (h0, h1, h2) = (t!("分区卷"), t!("卷标"), t!("文件系统"));
                let (h3, h4) = (t!("总空间"), t!("可用空间"));
                let cols = [
                    Column::new(&h0).fill(fit(ui, &h0, |v| &v.drive, 80.0, 170.0)),
                    Column::new(&h1).fill(fit(ui, &h1, |v| &v.label, 140.0, 260.0)),
                    Column::new(&h2).fill(fit(ui, &h2, |v| &v.file_system, 90.0, 170.0)),
                    Column::new(&h3)
                        .fill(fit(ui, &h3, |v| &v.total, 90.0, 150.0))
                        .right(),
                    Column::new(&h4)
                        .fill(fit(ui, &h4, |v| &v.free, 90.0, 150.0))
                        .right(),
                ];
                ui.table(&mut s.tools.volume_table, &cols, list.len(), |r, c| {
                    let Some(v) = list.get(r) else {
                        return String::new();
                    };
                    match c {
                        0 => v.drive.clone(),
                        1 => v.label.clone(),
                        2 => v.file_system.clone(),
                        3 => v.total.clone(),
                        _ => v.free.clone(),
                    }
                })
                .checkboxes()
                .empty(
                    '\u{EDA2}',
                    &t!("未找到可格式化的分区"),
                    &t!("Windows 所在的分区不会列出。"),
                )
                .fit_rows(list.len(), 480.0);
                let systems = ["NTFS", "FAT32", "exFAT"];
                let mut start = false;
                ui.card(|ui| {
                    ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                        ui.label(&t!("文件系统"));
                        ui.select(&mut s.tools.file_system, &systems).width(240.0);
                        ui.label(&t!("卷标"));
                        ui.input(&mut s.tools.format_label).width(240.0);
                    });
                    let any = !s.tools.volume_table.selected.is_empty();
                    start =
                        ui.right(|ui| ui.primary(&t!("格式化")).enabled(any && !busy).clicked());
                });
                if start {
                    let drives: Vec<String> = s
                        .tools
                        .volume_table
                        .selected
                        .iter()
                        .filter_map(|i| list.get(*i).map(|v| v.drive.clone()))
                        .collect();
                    let file_system = systems[s.tools.file_system.min(2)].to_string();
                    let label = s.tools.format_label.trim().to_string();
                    ask(
                        ui,
                        s,
                        ToolRequest::BatchFormat {
                            drives,
                            file_system,
                            label,
                        },
                    );
                }
            }
            if s.tools.volumes.is_some()
                && due(ui, &mut s.tools.volumes_next, s.tools.volumes_loading, 10.0)
            {
                reload_volumes(ui, s);
            }
        }
        ToolId::QuickPartition => partition::page(ui, s, busy),
        // 打开时已经换成一键分区
        ToolId::ExpandC => {}
        ToolId::CleanDisk => clean::page(ui, s, busy),
        ToolId::MakeUsb => usb::page(ui, s, busy),
        ToolId::FindFiles => search::page(ui, s),
        ToolId::HardwareInspector => {
            if ui.right(|ui| ui.button(&t!("刷新")).enabled(!busy).clicked()) {
                s.tools.table = TableState {
                    version: s.tools.table.version + 1,
                    ..TableState::default()
                };
                run(ui, s, id, ToolRequest::HardwareInspector);
            }
        }
        ToolId::RemoveAppx => {
            if s.tools.packages_stale && !busy {
                s.tools.packages_stale = false;
                s.tools.packages_for = None;
            }
            let mut target = None;
            ui.card(|ui| {
                target = target_row(ui, s, id, &t!("目标系统"), &t!("未检测到 Windows 系统"));
            });
            if let Some((value, label)) = target {
                if s.tools.packages_for.as_deref() != Some(value.as_str()) {
                    s.tools.packages_for = Some(value.clone());
                    s.tools.packages = None;
                    let (be, slot, proxy, t) = (
                        s.be.clone(),
                        s.tools.packages_slot.clone(),
                        ui.proxy(),
                        value.clone(),
                    );
                    std::thread::spawn(move || {
                        let r = be.appx_packages(&t);
                        *lock(&slot) = Some((t, r));
                        proxy.refresh();
                    });
                }
                match s.tools.packages.clone() {
                    None => {
                        crate::controls_ext::loading_state(ui, &t!("正在读取应用"), "");
                    }
                    Some(Err(e)) => {
                        ui.infobar(&t!("无法读取应用"), &e, Severity::Error);
                    }
                    Some(Ok(list)) => {
                        let cols = [
                            Column::new(&t!("应用")).fill(1.0),
                            Column::new(&t!("包名")).fill(1.0),
                        ];
                        ui.table(&mut s.tools.package_table, &cols, list.len(), |r, c| {
                            let Some((name, label)) = list.get(r) else {
                                return String::new();
                            };
                            if c == 0 {
                                label.clone()
                            } else {
                                name.clone()
                            }
                        })
                        .checkboxes()
                        .empty(
                            '\u{E71D}',
                            &t!("没有可移除的应用"),
                            &t!("受保护的系统应用不会列出。"),
                        )
                        .fit_rows(list.len(), 300.0);
                        let picked: Vec<String> = s
                            .tools
                            .package_table
                            .selected
                            .iter()
                            .filter_map(|i| list.get(*i).map(|(n, _)| n.clone()))
                            .collect();
                        if ui.right(|ui| {
                            ui.primary(&t!("移除"))
                                .enabled(!picked.is_empty() && !busy)
                                .clicked()
                        }) {
                            ask(
                                ui,
                                s,
                                ToolRequest::RemoveAppx {
                                    target: value,
                                    target_label: label,
                                    packages: picked,
                                },
                            );
                        }
                    }
                }
            }
        }
        ToolId::ManageBitLocker => {
            // 状态自动更新（例如打开软件后手动解锁了分区）
            if s.tools.locks.is_some()
                && due(ui, &mut s.tools.locks_next, s.tools.locks_loading, 5.0)
            {
                reload_locks(ui, s);
            }
            let list = match &s.tools.locks {
                None => {
                    crate::controls_ext::loading_state(ui, &t!("正在读取分区"), "");
                    None
                }
                Some(Err(e)) => {
                    let e = e.clone();
                    ui.infobar(&t!("无法读取分区"), &e, Severity::Error);
                    None
                }
                Some(Ok(list)) => Some(list.clone()),
            };
            if let Some(list) = list {
                let fit = |ui: &Ui, h: &str, f: fn(&LockVolume) -> &str, min: f32, max: f32| {
                    fit_col(ui, h, list.iter().map(f), min, max)
                };
                let (h0, h1, h2) = (t!("分区卷"), t!("卷标"), t!("总空间"));
                let (h3, h4) = (t!("状态"), t!("保护方式"));
                let cols = [
                    Column::new(&h0).fill(fit(ui, &h0, |v| &v.drive, 80.0, 170.0)),
                    Column::new(&h1).fill(fit(ui, &h1, |v| &v.label, 140.0, 260.0)),
                    Column::new(&h2)
                        .fill(fit(ui, &h2, |v| &v.total, 90.0, 150.0))
                        .right(),
                    Column::new(&h3).fill(fit(ui, &h3, |v| &v.status, 90.0, 230.0)),
                    Column::new(&h4).fill(fit(ui, &h4, |v| &v.protection, 90.0, 230.0)),
                ];
                ui.table(&mut s.tools.lock_table, &cols, list.len(), |r, c| {
                    let Some(v) = list.get(r) else {
                        return String::new();
                    };
                    match c {
                        0 => v.drive.clone(),
                        1 => v.label.clone(),
                        2 => v.total.clone(),
                        3 => v.status.clone(),
                        _ => v.protection.clone(),
                    }
                })
                .empty(
                    '\u{E72E}',
                    &t!("没有加密的分区"),
                    &t!("此电脑的分区均未使用 BitLocker 加密。"),
                )
                .fit_rows(list.len(), 480.0);
                let actions = [
                    t!("解锁"),
                    t!("读取恢复密钥"),
                    t!("暂停保护"),
                    t!("恢复保护"),
                    t!("解密"),
                ];
                let actions: Vec<&str> = actions.iter().map(|a| a.as_str()).collect();
                // 操作、执行、刷新放在表格下面的一行里
                let mut start = false;
                // 一个加密的分区都没有：没有可以操作的东西，不放这一行
                if !list.is_empty() {
                    let width = fit_select(ui, &actions, 220.0);
                    ui.row(|ui| {
                        ui.label(&t!("操作"));
                        ui.select(&mut s.tools.lock_action, &actions).width(width);
                        let selected = s.tools.lock_table.first().is_some();
                        start = ui.primary(&t!("执行")).enabled(selected && !busy).clicked();
                    });
                }
                if start {
                    if let Some(v) = s.tools.lock_table.first().and_then(|i| list.get(i)) {
                        if s.tools.lock_action == 0 {
                            s.tools.unlock_for = Some(v.drive.clone());
                        } else {
                            let action = match s.tools.lock_action {
                                2 => BitLockerAction::Suspend,
                                3 => BitLockerAction::Resume,
                                4 => BitLockerAction::Decrypt,
                                _ => BitLockerAction::ReadRecoveryKey,
                            };
                            let request = ToolRequest::BitLocker {
                                volume: v.drive.clone(),
                                action,
                            };
                            if matches!(action, BitLockerAction::Suspend | BitLockerAction::Decrypt)
                            {
                                ask(ui, s, request);
                            } else {
                                run(ui, s, id, request);
                            }
                        }
                    }
                }
            }
            if cfg!(debug_assertions)
                && std::env::var_os("PREVIEW_UNLOCK").is_some()
                && s.tools.unlock_for.is_none()
            {
                s.tools.unlock_for = Some("D:".into());
            }
            unlock_modal(ui, s, id);
        }
        ToolId::PartitionCopy => {
            let mut start = None;
            ui.card(|ui| {
                let list = match &s.tools.targets {
                    Some(Ok(list)) => list.clone(),
                    _ => Vec::new(),
                };
                // 源分区（含加载中 / 错误提示）
                if let Some((source, _)) = target_row(ui, s, id, &t!("源分区"), &t!("未找到分区"))
                {
                    let labels: Vec<&str> = list.iter().map(|(_, l)| l.as_str()).collect();
                    ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                        ui.label(&t!("目标分区"));
                        ui.select(&mut s.tools.copy_to, &labels).width(360.0);
                    });
                    let target = list
                        .get(s.tools.copy_to.min(list.len().saturating_sub(1)))
                        .map(|(v, _)| v.clone())
                        .unwrap_or_default();
                    let same = target.eq_ignore_ascii_case(&source);
                    if same {
                        ui.hint(&t!("源分区和目标分区不能相同"));
                    }
                    if ui.right(|ui| {
                        ui.primary(&t!("开始对拷"))
                            .enabled(!busy && !same && !target.is_empty())
                            .clicked()
                    }) {
                        start = Some((source, target));
                    }
                }
            });
            if let Some((source, target)) = start {
                ask(ui, s, ToolRequest::PartitionCopy { source, target });
            }
        }
        ToolId::ImportStorageDriver => {
            let mut start = None;
            ui.card(|ui| {
                ui.text(&t!("将 LetRecovery 附带的存储控制器驱动导入另一个 Windows，解决该系统无法识别硬盘的问题。"));
                if let Some((value, _)) = target_row(ui, s, id, &t!("目标系统"), &t!("未检测到其他 Windows 分区")) {
                    if ui.right(|ui| ui.primary(&t!("导入")).enabled(!busy).clicked()) {
                        start = Some(value);
                    }
                }
            });
            if let Some(target) = start {
                ask(ui, s, ToolRequest::ImportStorageDriver { target });
            }
        }
        ToolId::ResetPassword => {
            let mut start = None;
            let mut target_value = None;
            ui.card(|ui| {
                if let Some((value, _)) =
                    target_row(ui, s, id, &t!("目标系统"), &t!("未检测到 Windows 系统"))
                {
                    target_value = Some(value);
                }
            });
            if let Some(target) = target_value {
                // 目标变了就重新读取账户
                if s.tools.accounts_for.as_deref() != Some(target.as_str()) {
                    s.tools.accounts_for = Some(target.clone());
                    s.tools.accounts = None;
                    let (be, slot, proxy, t) = (
                        s.be.clone(),
                        s.tools.accounts_slot.clone(),
                        ui.proxy(),
                        target.clone(),
                    );
                    std::thread::spawn(move || {
                        let r = be.tool_accounts(&t);
                        *lock(&slot) = Some((t, r));
                        proxy.refresh();
                    });
                }
                ui.card(|ui| match &s.tools.accounts {
                    None => {
                        crate::controls_ext::loading_state(ui, &t!("正在读取账户"), "");
                    }
                    Some(Err(e)) => {
                        ui.infobar(&t!("无法读取账户"), e, Severity::Error);
                    }
                    Some(Ok(list)) if list.is_empty() => {
                        ui.hint(&t!("未找到本地账户"));
                    }
                    Some(Ok(list)) => {
                        let labels: Vec<&str> = list.iter().map(|(_, l)| l.as_str()).collect();
                        ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                            ui.label(&t!("账户"));
                            ui.select(&mut s.tools.account, &labels).width(360.0);
                        });
                        ui.hint(&t!("将清空该账户密码并启用账户。"));
                        if ui.right(|ui| ui.primary(&t!("重置")).enabled(!busy).clicked()) {
                            if let Some((name, _)) = list.get(s.tools.account.min(list.len() - 1)) {
                                start = Some((target.clone(), name.clone()));
                            }
                        }
                    }
                });
            }
            if let Some((target, account)) = start {
                ask(ui, s, ToolRequest::ResetPassword { target, account });
            }
        }
        ToolId::EnterPeMaintenance => {
            let mut start = false;
            ui.card(|ui| {
                ui.text(&t!(
                    "电脑将重启并进入维护环境，可在其中使用工具箱修复系统。"
                ));
                start = ui.right(|ui| ui.primary(&t!("重启")).enabled(!busy).clicked());
            });
            if start {
                s.tools.confirm_request = Some((
                    ToolRequest::EnterMaintenance,
                    ToolConfirm {
                        title: t!("重启到维护环境"),
                        content: t!("请先保存正在进行的工作。是否立即重启？"),
                        primary: t!("重启"),
                    },
                ));
                s.tools.confirm_open = true;
            }
        }
        ToolId::RemoveNvidia => {
            let mut start = None;
            ui.card(|ui| {
                if let Some((value, _)) =
                    target_row(ui, s, id, &t!("目标系统"), &t!("未检测到 Windows 系统"))
                {
                    if ui.right(|ui| ui.primary(&t!("卸载")).enabled(!busy).clicked()) {
                        start = Some(value);
                    }
                }
            });
            if let Some(target) = start {
                let request = ToolRequest::RemoveNvidia { target };
                match s.be.tool_confirmation(&request) {
                    Some(c) => {
                        s.tools.confirm_request = Some((request, c));
                        s.tools.confirm_open = true;
                    }
                    None => ui.toast(&t!("所选系统分区已不可用，请重新选择"), "", Severity::Error),
                }
            }
        }
        ToolId::DriverBackupRestore => {
            let ops = [t!("导出驱动"), t!("导入驱动")];
            let ops: Vec<&str> = ops.iter().map(|o| o.as_str()).collect();
            let mut start = None;
            let mut browse = false;
            ui.card(|ui| {
                ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                    ui.label(&t!("操作"));
                    ui.select(&mut s.tools.import, &ops).width(240.0);
                });
                let target =
                    target_row(ui, s, id, &t!("目标系统"), &t!("未检测到其他 Windows 分区"));
                ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                    ui.label(&t!("文件夹"));
                    ui.row(|ui| {
                        match &s.tools.folder {
                            Some(p) => ui.text(&p.display().to_string()),
                            None => ui.hint(&t!("未选择")),
                        };
                        browse = ui
                            .button(&t!("浏览..."))
                            .enabled(!s.tools.folder_picking && !busy)
                            .clicked();
                    });
                });
                if let Some((value, _)) = target {
                    let ready = s.tools.folder.is_some() && !busy;
                    if ui.right(|ui| ui.primary(&t!("开始")).enabled(ready).clicked()) {
                        start = Some(value);
                    }
                }
            });
            if browse {
                s.tools.folder_picking = true;
                let (be, slot, proxy) = (s.be.clone(), s.tools.folder_slot.clone(), ui.proxy());
                std::thread::spawn(move || {
                    let r = be.pick_folder(std::path::Path::new(""));
                    *lock(&slot) = Some(r);
                    proxy.refresh();
                });
            }
            if let Some(value) = start {
                s.tools.expected = value;
                s.tools.confirm = true;
            }
            if s.tools.confirm {
                let folder = s
                    .tools
                    .folder
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let op = ops[s.tools.import.min(1)].to_string();
                let content = i18n::tr_args(
                    "操作：{}\n系统分区：{}\n目录：{}\n\n请确认目标和目录正确。",
                    &[op, s.tools.expected.clone(), folder],
                );
                let r = ui.dialog(
                    &mut s.tools.confirm,
                    &t!("确认驱动操作"),
                    &content,
                    &t!("确认执行"),
                    "",
                    &t!("返回检查"),
                );
                if r == Some(0) {
                    if let Some(directory) = s.tools.folder.clone() {
                        let target = s.tools.expected.clone();
                        run(
                            ui,
                            s,
                            id,
                            ToolRequest::TransferDrivers {
                                export: s.tools.import == 0,
                                target,
                                directory,
                            },
                        );
                    }
                }
            }
        }
        ToolId::RunGhost | ToolId::DiskSpace => {
            let start = ui.right(|ui| ui.primary(&t!("启动")).enabled(!busy).clicked());
            if start {
                run(
                    ui,
                    s,
                    id,
                    if id == ToolId::RunGhost {
                        ToolRequest::RunGhost
                    } else {
                        ToolRequest::DiskSpace
                    },
                );
            }
        }
    }
    // 后端给出的确认对话框
    if s.tools.confirm_open {
        if let Some((request, c)) = s.tools.confirm_request.clone() {
            let r = ui.dialog(
                &mut s.tools.confirm_open,
                &c.title,
                &c.content,
                &c.primary,
                "",
                &t!("返回检查"),
            );
            if r == Some(0) {
                s.tools.confirm_request = None;
                run(ui, s, id, request);
            }
        }
    }
    let mut dismiss = false;
    if let Some((tool, h)) = &s.tools.job {
        // 一键分区的进度和结果在它自己的对话框里
        if *tool == id && id != ToolId::QuickPartition {
            let name = t!(title(id));
            match jobs::show(ui, &name, h, &mut s.tools.table) {
                JobAction::Dismiss => dismiss = true,
                JobAction::Copy => {
                    if let Some(JobOutcome::Success {
                        report: Some(r), ..
                    }) = h.view().outcome
                    {
                        let _ = s.be.copy_text(&jobs::report_text(&r));
                    }
                }
                JobAction::Restart => s.be.restart(),
                JobAction::None => {}
            }
        }
    }
    if dismiss {
        s.tools.job = None;
    }
}

fn time_sync(ui: &mut Ui, s: &mut S) {
    let offset = s.clock_offset();
    let syncing = s.syncing();
    let mut sync = false;
    ui.card(|ui| {
        match offset {
            Some(o) if o.abs() >= clock::THRESHOLD_MS => ui.text(&super::skew_message(o, false)),
            Some(_) => ui.text(&t!("系统时间准确。")),
            None => ui.hint(&t!("正在检测时间偏差")),
        };
        sync = ui.right(|ui| {
            ui.primary(&t!(if syncing {
                "正在同步"
            } else {
                "同步时间"
            }))
            .enabled(!syncing)
            .clicked()
        });
    });
    if sync {
        s.start_sync(ui.proxy());
    }
}

/// 格式化的分配单元大小（字节；0 = 让 Windows 选默认值），与经典界面的选项相同
const UNIT_SIZES: [u32; 6] = [0, 4096, 8192, 16384, 32768, 65536];

/// 工具卡片左侧的图标（Segoe Fluent Icons 码位）
pub(super) fn tool_icon(id: ToolId) -> char {
    match id {
        ToolId::RepairBoot => '\u{E90F}',
        ToolId::DriverBackupRestore => '\u{E7B8}',
        ToolId::ImportStorageDriver => '\u{EDA2}',
        ToolId::TimeSync => '\u{E823}',
        ToolId::ResetNetwork => '\u{E968}',
        ToolId::ResetPassword => '\u{E8D7}',
        ToolId::RemoveNvidia => '\u{E7F4}',
        ToolId::RemoveAppx => '\u{E74D}',
        ToolId::EnterPeMaintenance => '\u{E777}',
        ToolId::CleanDisk => '\u{EA99}',
        ToolId::MakeUsb => '\u{E88E}',
        ToolId::FindFiles => '\u{E721}',
        ToolId::QuickPartition => '\u{EDA2}',
        ToolId::PartitionCopy => '\u{E8C8}',
        ToolId::BatchFormat => '\u{E75C}',
        ToolId::ExpandC => '\u{E740}',
        ToolId::ManageBitLocker => '\u{E72E}',
        ToolId::DiskSpace => '\u{E9D2}',
        ToolId::RunGhost => '\u{E768}',
        ToolId::HardwareInspector => '\u{E9D9}',
        ToolId::NetworkInfo => '\u{E968}',
        ToolId::SoftwareList => '\u{E71D}',
        ToolId::VerifyImage => '\u{E930}',
        ToolId::FileHash => '\u{E943}',
        ToolId::GhoPassword => '\u{E8D7}',
    }
}

/// 时间同步是不是从工具箱发起的
pub(super) fn sync_from_tools(s: &S) -> bool {
    flow::sync_from_tools(s)
}

/// 换语言后：BitLocker 与批量格式化的列表到页面时马上重新读（状态文字按新语言）
pub(super) fn relocalize(s: &mut S) {
    s.tools.locks_next = 0.0;
    s.tools.volumes_next = 0.0;
}
