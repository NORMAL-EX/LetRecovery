// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱 - 一键分区：用分区图管理磁盘。
//!
//! 页面上只有磁盘选择、分区图（[`crate::disk_map::DiskMap`]）和选中分区能做的操作；点了某项操作后，填写、确认、
//! 进度和结果都在同一个对话框里一步步完成。扩大 C 盘和“重新划分整个磁盘”也是这样。
//!
//! 哪些分区不能动由正常端判断（`DiskBlock::actions` 与 `note`），执行前还会再核对一次。
use super::*;
use crate::disk_map::{action_label, DiskMap};
use crate::model::{BlockAction, BlockRole, DiskBlock, QuickAction, QuickManage, QuickView};
use crate::widgets::{ActionInfoBar, Tone};

/// 要填写的操作
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Create,
    Resize,
    Letter,
    Format,
}

/// 对话框走到了哪一步
#[derive(Clone)]
enum Step {
    Fill(Form),
    /// 规划整盘重新分区
    Plan,
    /// 扩大 C 盘
    Expand,
    /// 确认；`back` 是“上一步”回到哪里
    Confirm {
        request: ToolRequest,
        text: ToolConfirm,
        back: Option<Box<Step>>,
    },
    /// 正在执行，或显示结果（任务在 `ToolsState::job` 里）
    Job,
}

#[derive(Default)]
pub(super) struct PartitionState {
    loading: bool,
    done: Arc<Mutex<bool>>,
    reload: bool,
    step: Option<Step>,
    /// 上一次点“下一步”没通过的原因
    problem: String,
    /// 规划期间页面上仍显示磁盘现在的样子
    before: Option<(Vec<DiskBlock>, Option<usize>)>,
    // 填写的值
    size: f64,
    letter: usize,
    label: String,
    fs: usize,
    unit: usize,
    fast: bool,
    /// 规划里选中的新分区的编辑值：(大小, 盘符下标, 卷标, 文件系统下标)
    edit: Option<(f64, usize, String, usize)>,
    edit_for: Option<usize>,
}

const FILE_SYSTEMS: [&str; 3] = ["NTFS", "FAT32", "exFAT"];
const NAME_AND_VALUE: [Col; 2] = [Col::Auto, Col::Star(1.0)];

pub(super) fn open(ui: &mut Ui, s: &mut S, expand: bool) {
    s.tools.part = PartitionState {
        step: expand.then_some(Step::Expand),
        fast: true,
        ..PartitionState::default()
    };
    reload(ui, s);
    if expand {
        analyze(ui, s);
    }
}

/// 操作完成后重新读取磁盘
pub(super) fn reload_after_job(s: &mut S) {
    s.tools.part.reload = true;
}

fn reload(ui: &mut Ui, s: &mut S) {
    s.tools.part.loading = true;
    // 重新读取后规划作废，页面显示磁盘的新样子
    s.tools.part.before = None;
    let (be, flag, proxy) = (s.be.clone(), s.tools.part.done.clone(), ui.proxy());
    std::thread::spawn(move || {
        be.quick_load();
        *lock(&flag) = true;
        proxy.refresh();
    });
}

fn analyze(ui: &mut Ui, s: &mut S) {
    s.tools.expand = None;
    let (be, slot, proxy) = (s.be.clone(), s.tools.expand_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.expand_analyze();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

pub(super) fn page(ui: &mut Ui, s: &mut S, busy: bool) {
    if std::mem::take(&mut *lock(&s.tools.part.done)) {
        s.tools.part.loading = false;
    }
    if s.tools.part.reload && !busy {
        s.tools.part.reload = false;
        reload(ui, s);
    }
    let view = s.be.quick_view();
    // 对话框在最前面：重新读取磁盘时，结果还留在上面
    dialog(ui, s, &view);
    if view.loading || s.tools.part.loading {
        crate::controls_ext::loading_state(ui, &t!("正在读取磁盘"), "");
        return;
    }
    if !view.message.is_empty() && !view.planning {
        ui.infobar("", &view.message, Severity::Warning);
    }
    if view.disks.is_empty() {
        crate::controls_ext::empty_state(ui, '\u{EDA2}', &t!("未找到磁盘"), "");
        return;
    }
    disk_card(ui, s, &view, busy);
    if view.selected_disk.is_some() {
        whole_disk_card(ui, s, &view, busy);
    }
}

/// 磁盘选择、分区图、选中分区的操作
fn disk_card(ui: &mut Ui, s: &mut S, view: &QuickView, busy: bool) {
    let (blocks, selected) = match &s.tools.part.before {
        Some((blocks, selected)) => (blocks.clone(), *selected),
        None => (view.blocks.clone(), view.selected),
    };
    let mut refresh = false;
    let mut switch = None;
    let mut select = None;
    let mut chosen = None;
    ui.card(|ui| {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            if view.disks.len() > 1 {
                let names: Vec<String> = view
                    .disks
                    .iter()
                    .map(|d| format!("{} · {}", d.title, d.detail))
                    .collect();
                let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                let mut index = view.selected_disk;
                if ui
                    .select_opt(&mut index, &refs)
                    .placeholder(&t!("请选择磁盘"))
                    .enabled(!busy)
                    .fill()
                    .changed()
                {
                    switch = index;
                }
            } else if let Some(d) = view.disks.first() {
                ui.column_gap(2.0, |ui| {
                    ui.strong(&d.title);
                    ui.caption(&d.detail);
                });
            }
            refresh = ui
                .icon_button('\u{E72C}')
                .tooltip(&t!("重新读取"))
                .enabled(!busy)
                .clicked();
        });
        if view.selected_disk.is_none() {
            return;
        }
        ui.custom(DiskMap::new, |w| {
            chosen = w.take();
            select = w.take_picked();
            w.set(&blocks, select.or(selected));
        })
        .fill();
        ui.caption(&t!("右键单击分区，或选中后使用下方的按钮进行操作。"));
        let Some(block) = selected.and_then(|i| blocks.get(i)) else {
            return;
        };
        ui.separator();
        ui.grid(&NAME_AND_VALUE, |ui| {
            ui.strong(&block.title);
            ui.wrap(|ui| {
                for action in block.actions.iter().copied() {
                    ui.keyed(action as u32, |ui| {
                        let (label, _) = action_label(action, block);
                        if ui.button(&label).enabled(!busy).clicked() {
                            chosen = selected.map(|i| (i, action));
                        }
                    });
                }
            });
        });
        if !block.note.is_empty() {
            ui.hint(&block.note);
        } else if block.actions.is_empty() {
            ui.hint(&t!("此分区无需手动处理。"));
        }
    });
    if refresh {
        reload(ui, s);
        ui.rebuild();
    }
    if let Some(index) = switch {
        s.be.quick_action(QuickAction::SelectDisk(index));
        ui.rebuild();
    }
    if let Some(index) = select {
        s.be.quick_action(QuickAction::Select(Some(index)));
        ui.rebuild();
    }
    if let Some((index, action)) = chosen.filter(|_| !busy) {
        s.be.quick_action(QuickAction::Select(Some(index)));
        if let Some(block) = blocks.get(index) {
            begin(ui, s, block, action);
        }
        ui.rebuild();
    }
}

/// 整盘重新分区：不常用、后果最重，放在最下面
fn whole_disk_card(ui: &mut Ui, s: &mut S, view: &QuickView, busy: bool) {
    let blocked = !view.plan_blocked.is_empty();
    let mut start = false;
    ui.card(|ui| {
        ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
            crate::controls_ext::icon(ui, '\u{E777}');
            ui.column_gap(2.0, |ui| {
                ui.text(&t!("重新划分整个磁盘"));
                ui.caption(&if blocked {
                    view.plan_blocked.clone()
                } else {
                    t!("清空此磁盘，并按新的方案创建分区")
                });
            });
            start = ui
                .button(&t!("开始规划"))
                .enabled(!busy && !blocked)
                .clicked();
        });
    });
    if start {
        s.tools.part.before = Some((view.blocks.clone(), view.selected));
        s.tools.part.edit_for = None;
        s.be.quick_action(QuickAction::Plan(true));
        s.be.quick_action(QuickAction::AddData);
        go(ui, s, Step::Plan);
    }
}

fn go(ui: &mut Ui, s: &mut S, step: Step) {
    s.tools.part.problem.clear();
    s.tools.part.step = Some(step);
    ui.rebuild();
}

/// 选好了一项操作：要填写的打开对应的对话框，不用填写的直接到确认
fn begin(ui: &mut Ui, s: &mut S, block: &DiskBlock, action: BlockAction) {
    let part = &mut s.tools.part;
    let form = match action {
        BlockAction::Open => {
            if let Some(letter) = block.letter {
                s.be.reveal(std::path::Path::new(&format!("{letter}:\\")));
            }
            return;
        }
        BlockAction::ExpandC => {
            analyze(ui, s);
            return go(ui, s, Step::Expand);
        }
        BlockAction::RemoveLetter => return confirm(ui, s, QuickManage::RemoveLetter, None),
        BlockAction::SetActive => return confirm(ui, s, QuickManage::SetActive, None),
        BlockAction::Delete => return confirm(ui, s, QuickManage::Delete, None),
        BlockAction::Create => {
            part.size = round_gb(block.bytes);
            part.letter = 0;
            part.label.clear();
            Form::Create
        }
        BlockAction::Resize => {
            part.size = round_gb(block.bytes);
            Form::Resize
        }
        BlockAction::Letter => {
            part.letter = 0;
            Form::Letter
        }
        BlockAction::Format => {
            part.label = block.label.clone();
            (part.fs, part.unit, part.fast) = (0, 0, true);
            Form::Format
        }
    };
    go(ui, s, Step::Fill(form));
}

fn round_gb(bytes: u64) -> f64 {
    (bytes as f64 / 1_073_741_824.0 * 10.0).floor() / 10.0
}

/// 请正常端核对并给出确认文字；不能执行时留在原来那一步说明原因，没有对话框时弹提示
fn confirm(ui: &mut Ui, s: &mut S, action: QuickManage, back: Option<Step>) {
    match s.be.quick_manage(action) {
        Ok(text) => {
            let back = back.map(Box::new);
            let request = ToolRequest::QuickManage;
            go(
                ui,
                s,
                Step::Confirm {
                    request,
                    text,
                    back,
                },
            );
        }
        Err(e) if back.is_some() => {
            s.tools.part.problem = e;
            ui.rebuild();
        }
        Err(e) => ui.toast(&t!("无法执行此操作"), &e, Severity::Error),
    }
}

// ───────────────────────────── 对话框 ─────────────────────────────

/// 用户在对话框里按了哪个按钮
const PRIMARY: u8 = 0;
const SECONDARY: u8 = 1;

fn dialog(ui: &mut Ui, s: &mut S, view: &QuickView) {
    let step = s.tools.part.step.clone();
    let block = view
        .selected
        .and_then(|i| view.blocks.get(i))
        .cloned()
        .unwrap_or_default();
    // (标题, 主按钮, 主按钮可用, 次按钮, 关闭按钮, 关闭按钮可用)
    let next = t!("下一步");
    let cancel = t!("取消");
    let mut stay = false;
    let (title, primary, ready, secondary, close, can_close) = match &step {
        None => Default::default(),
        Some(Step::Fill(form)) => {
            let ready = match form {
                Form::Create | Form::Letter => !view.letters.is_empty(),
                Form::Resize => block.resize.is_some_and(|(min, max)| max > min),
                Form::Format => true,
            };
            let title = match form {
                Form::Create => t!("新建分区"),
                Form::Resize => t!("调整 {} 的大小", block.title),
                Form::Letter if block.letter.is_none() => t!("分配盘符"),
                Form::Letter => t!("更改 {} 的盘符", block.title),
                Form::Format => t!("格式化 {}", block.title),
            };
            (title, next, ready, String::new(), cancel, true)
        }
        Some(Step::Plan) => {
            let title = t!("重新划分整个磁盘");
            (title, next, true, String::new(), cancel, true)
        }
        Some(Step::Expand) => {
            let ready = matches!(&s.tools.expand, Some(Ok(info)) if info.can_expand);
            (t!("扩大 C 盘"), next, ready, String::new(), cancel, true)
        }
        Some(Step::Confirm { text, back, .. }) => {
            let previous = back.as_ref().map(|_| t!("上一步")).unwrap_or_default();
            let (title, verb) = (text.title.clone(), text.primary.clone());
            (title, verb, true, previous, cancel, true)
        }
        Some(Step::Job) => {
            let job = s.tools.job.as_ref().map(|(_, h)| h.view());
            match job.as_ref().map(|v| (v, &v.outcome)) {
                Some((v, None)) => {
                    stay = true;
                    let can = v.cancellable && !v.cancelling;
                    let none = String::new();
                    (t!("正在处理"), none.clone(), false, none, cancel, can)
                }
                Some((_, Some(outcome))) => {
                    let (title, restart) = match outcome {
                        JobOutcome::Success { title, restart, .. } => (title.clone(), *restart),
                        JobOutcome::Failed { title, .. } => (title.clone(), false),
                        JobOutcome::Cancelled { .. } => (t!("已取消"), false),
                    };
                    let restart = if restart {
                        t!("立即重启")
                    } else {
                        String::new()
                    };
                    (title, restart, true, String::new(), t!("关闭"), true)
                }
                None => {
                    let none = String::new();
                    (none.clone(), none.clone(), false, none, t!("关闭"), true)
                }
            }
        }
    };
    let mut open = step.is_some();
    let mut close = DialogButton::from((close.as_str(), can_close));
    if stay {
        close = close.keep_open();
    }
    let pressed = ui.dialog_with(
        &mut open,
        &title,
        |ui| match &step {
            None => {}
            Some(Step::Fill(form)) => {
                ui.keyed(*form as u32, |ui| fill_form(ui, s, view, &block, *form));
                problem(ui, s);
            }
            Some(Step::Plan) => {
                plan(ui, s, view);
                // 没点“下一步”时，说的是刚才那处修改为什么不行
                if s.tools.part.problem.is_empty() {
                    reason(ui, &view.message);
                }
                problem(ui, s);
            }
            Some(Step::Expand) => {
                expand(ui, s);
                problem(ui, s);
            }
            Some(Step::Confirm { text, .. }) => {
                ui.text(&text.content).fill();
            }
            Some(Step::Job) => job(ui, s),
        },
        DialogButton::from((primary.as_str(), ready)).keep_open(),
        DialogButton::from(secondary.as_str()).keep_open(),
        close,
    );
    let (Some(pressed), Some(step)) = (pressed, step) else {
        return;
    };
    match (pressed, step) {
        (PRIMARY, Step::Fill(form)) => submit(ui, s, view, form),
        (PRIMARY, Step::Plan) => {
            let checked = s.be.quick_check();
            check(ui, s, checked, ToolRequest::QuickPartition, Step::Plan);
        }
        (PRIMARY, Step::Expand) => {
            let checked = s.be.expand_check(s.tools.expand_gb);
            check(ui, s, checked, ToolRequest::ExpandC, Step::Expand);
        }
        (PRIMARY, Step::Confirm { request, .. }) => {
            run(ui, s, ToolId::QuickPartition, request);
            // 没能开始时已经弹出原因
            let started = s.tools.job.as_ref().is_some_and(|(_, h)| !h.finished());
            s.tools.part.step = started.then_some(Step::Job);
            ui.rebuild();
        }
        (PRIMARY, Step::Job) => s.be.restart(),
        (SECONDARY, Step::Confirm { back, .. }) => {
            if let Some(back) = back {
                go(ui, s, *back);
            }
        }
        (_, Step::Job) if stay => {
            if let Some((_, h)) = &s.tools.job {
                h.cancel();
            }
            ui.rebuild();
        }
        // 关闭
        (_, step) => {
            if matches!(step, Step::Job) {
                s.tools.job = None;
            }
            if s.tools.part.before.take().is_some() {
                s.be.quick_action(QuickAction::Plan(false));
            }
            s.tools.part.step = None;
            ui.rebuild();
        }
    }
}

/// “下一步”之前的核对结果
fn check(
    ui: &mut Ui,
    s: &mut S,
    checked: Result<ToolConfirm, String>,
    request: ToolRequest,
    from: Step,
) {
    match checked {
        Ok(text) => {
            let back = Some(Box::new(from));
            go(
                ui,
                s,
                Step::Confirm {
                    request,
                    text,
                    back,
                },
            );
        }
        Err(e) => {
            s.tools.part.problem = e;
            ui.rebuild();
        }
    }
}

/// 点“下一步”没通过：在内容下面说明原因
fn problem(ui: &mut Ui, s: &S) {
    reason(ui, &s.tools.part.problem);
}

fn reason(ui: &mut Ui, text: &str) {
    if !text.is_empty() {
        ui.custom(ActionInfoBar::new, |w| {
            w.set(text, "", Tone::Error, "", false)
        })
        .fill();
    }
}

/// 新建、调整大小、改盘符、格式化要填的内容
fn fill_form(ui: &mut Ui, s: &mut S, view: &QuickView, block: &DiskBlock, form: Form) {
    let letters: Vec<String> = view.letters.iter().map(|c| format!("{c}:")).collect();
    let letter_refs: Vec<&str> = letters.iter().map(String::as_str).collect();
    let part = &mut s.tools.part;
    match form {
        Form::Create => {
            ui.grid(&NAME_AND_VALUE, |ui| {
                ui.label(&t!("大小（GB）"));
                ui.number(&mut part.size, 0.1, round_gb(block.bytes).max(0.1))
                    .fill();
                ui.label(&t!("盘符"));
                ui.select(&mut part.letter, &letter_refs).fill();
                ui.label(&t!("卷标"));
                ui.input(&mut part.label).placeholder(&t!("可选")).fill();
            });
        }
        Form::Resize => {
            let (min, max) = block.resize.unwrap_or((0.0, 0.0));
            ui.grid(&NAME_AND_VALUE, |ui| {
                ui.label(&t!("大小（GB）"));
                ui.number(&mut part.size, min, max).fill();
            });
            ui.hint(&t!(
                "可以调整为 {} – {} GB，分区中的文件不受影响。",
                format_args!("{min:.1}"),
                format_args!("{max:.1}")
            ));
        }
        Form::Letter => {
            ui.grid(&NAME_AND_VALUE, |ui| {
                ui.label(&t!("新的盘符"));
                ui.select(&mut part.letter, &letter_refs).fill();
            });
            if block.letter.is_some() {
                ui.hint(&t!("安装在此分区中的软件可能需要重新安装。"));
            }
        }
        Form::Format => {
            let units: Vec<String> = UNIT_SIZES
                .iter()
                .map(|n| {
                    if *n == 0 {
                        t!("默认")
                    } else {
                        format!("{} KB", n / 1024)
                    }
                })
                .collect();
            let unit_refs: Vec<&str> = units.iter().map(String::as_str).collect();
            ui.grid(&NAME_AND_VALUE, |ui| {
                ui.label(&t!("文件系统"));
                ui.select(&mut part.fs, &FILE_SYSTEMS).fill();
                ui.label(&t!("卷标"));
                ui.input(&mut part.label).placeholder(&t!("可选")).fill();
                ui.label(&t!("分配单元大小"));
                ui.select(&mut part.unit, &unit_refs).fill();
                ui.label("");
                ui.checkbox(&mut part.fast, &t!("快速格式化"));
            });
        }
    }
}

/// 填好了：换成要执行的操作，去确认
fn submit(ui: &mut Ui, s: &mut S, view: &QuickView, form: Form) {
    let part = &s.tools.part;
    let letter = view.letters.get(part.letter).copied();
    let action = match (form, letter) {
        (Form::Create, Some(letter)) => QuickManage::Create {
            size_gb: part.size,
            letter,
            label: part.label.trim().to_string(),
        },
        (Form::Letter, Some(letter)) => QuickManage::AssignLetter(letter),
        (Form::Resize, _) => QuickManage::Resize { size_gb: part.size },
        (Form::Format, _) => QuickManage::Format {
            file_system: FILE_SYSTEMS[part.fs.min(2)].to_string(),
            label: part.label.trim().to_string(),
            allocation_unit: UNIT_SIZES[part.unit.min(UNIT_SIZES.len() - 1)],
            quick: part.fast,
        },
        (Form::Create | Form::Letter, None) => return,
    };
    confirm(ui, s, action, Some(Step::Fill(form)));
}

/// 扩大 C 盘
fn expand(ui: &mut Ui, s: &mut S) {
    let gb = |mb: u64| format!("{:.1} GB", mb as f64 / 1024.0);
    let info = match s.tools.expand.clone() {
        None => {
            ui.row(|ui| {
                ui.spinner(None).width(20.0).height(20.0);
                ui.hint(&t!("正在分析 C 盘"));
            });
            return;
        }
        Some(Err(e)) => {
            ui.text(&e).fill();
            return;
        }
        Some(Ok(info)) => info,
    };
    ui.text(&t!(
        "当前 {}，已用 {}。",
        gb(info.current_mb),
        gb(info.used_mb)
    ));
    if !info.can_expand {
        ui.text(&info.message).fill();
        return;
    }
    ui.grid(&NAME_AND_VALUE, |ui| {
        ui.label(&t!("目标大小（GB）"));
        let (min, max) = (info.min_mb as f64 / 1024.0, info.max_mb as f64 / 1024.0);
        ui.number(&mut s.tools.expand_gb, min, max).fill();
    });
    let target_mb = (s.tools.expand_gb * 1024.0).round() as u64;
    ui.hint(&if target_mb > info.no_move_max_mb {
        t!(
            "最大 {}。超过 {} 时需要移动后方的分区，耗时较长。",
            gb(info.max_mb),
            gb(info.no_move_max_mb)
        )
    } else {
        t!("最大 {}。此大小仅使用相邻的未分配空间。", gb(info.max_mb))
    });
    ui.hint(&t!("扩容在重启后的 PE 环境中完成，请先备份重要数据。"));
}

/// 规划整盘重新分区：分区图上选一段，下面改它的大小、盘符等
fn plan(ui: &mut Ui, s: &mut S, view: &QuickView) {
    let mut action = None;
    ui.text(&t!("请先规划新的分区。确认之前，磁盘不会发生任何更改。"))
        .fill();
    ui.custom(DiskMap::new, |w| {
        if let Some((index, chosen)) = w.take() {
            action = match chosen {
                BlockAction::Create => Some(QuickAction::AddData),
                BlockAction::Delete => Some(QuickAction::RemovePlanned),
                _ => Some(QuickAction::Select(Some(index))),
            };
        }
        let select = w.take_picked();
        if select.is_some() && action.is_none() {
            action = Some(QuickAction::Select(select));
        }
        w.set(&view.blocks, select.or(view.selected));
    })
    .fill();
    let selected = view
        .selected
        .and_then(|i| view.blocks.get(i))
        .filter(|b| b.role == BlockRole::New);
    ui.row(|ui| {
        if ui.button(&t!("添加分区")).clicked() {
            action = Some(QuickAction::AddData);
        }
        if view.can_add_esp && ui.button(&t!("添加 ESP 分区")).clicked() {
            action = Some(QuickAction::AddEsp);
        }
        if ui
            .button(&t!("移除所选分区"))
            .enabled(selected.is_some())
            .clicked()
        {
            action = Some(QuickAction::RemovePlanned);
        }
    });
    ui.grid(&NAME_AND_VALUE, |ui| {
        ui.label(&t!("分区表"));
        let mut style = usize::from(!view.gpt);
        if ui.select(&mut style, &["GPT", "MBR"]).fill().changed() {
            action = Some(QuickAction::SetGpt(style == 0));
        }
        if let (Some(editing), Some(_)) = (&view.editing, selected) {
            if let Some(edit) = edit_planned(ui, s, view, editing) {
                action = Some(edit);
            }
        }
    });
    if let Some(action) = action {
        // 大小、盘符等在控件里已经是新值；其余操作会换选中项，重新取一次编辑值
        if !matches!(action, QuickAction::Edit { .. }) {
            s.tools.part.edit_for = None;
        }
        s.tools.part.problem.clear();
        s.be.quick_action(action);
        ui.rebuild();
    }
}

/// 规划里选中的新分区：大小、盘符、卷标、文件系统
fn edit_planned(
    ui: &mut Ui,
    s: &mut S,
    view: &QuickView,
    (size, letter, label, fs): &(f64, Option<char>, String, String),
) -> Option<QuickAction> {
    let mut letters: Vec<String> = vec![t!("不分配")];
    letters.extend(view.letters.iter().map(|c| format!("{c}:")));
    let refs: Vec<&str> = letters.iter().map(String::as_str).collect();
    let part = &mut s.tools.part;
    if part.edit_for != view.selected || part.edit.is_none() {
        part.edit_for = view.selected;
        part.edit = Some((
            *size,
            letter
                .and_then(|c| view.letters.iter().position(|x| *x == c))
                .map_or(0, |i| i + 1),
            label.clone(),
            FILE_SYSTEMS.iter().position(|x| x == fs).unwrap_or(0),
        ));
    }
    let edit = part.edit.as_mut()?;
    let esp = letter.is_none() && fs == "FAT32" && label == "EFI";
    ui.label(&t!("大小（GB）"));
    let mut changed = ui.number(&mut edit.0, 0.5, 1_000_000.0).fill().changed();
    if !esp {
        ui.label(&t!("盘符"));
        changed |= ui.select(&mut edit.1, &refs).fill().changed();
        ui.label(&t!("卷标"));
        changed |= ui
            .input(&mut edit.2)
            .placeholder(&t!("可选"))
            .fill()
            .changed();
        ui.label(&t!("文件系统"));
        changed |= ui.select(&mut edit.3, &FILE_SYSTEMS).fill().changed();
    }
    changed.then(|| QuickAction::Edit {
        size_gb: edit.0,
        letter: edit
            .1
            .checked_sub(1)
            .and_then(|i| view.letters.get(i).copied()),
        label: edit.2.clone(),
        file_system: FILE_SYSTEMS[edit.3.min(2)].to_string(),
    })
}

/// 进度，或结果的说明
fn job(ui: &mut Ui, s: &S) {
    let Some(v) = s.tools.job.as_ref().map(|(_, h)| h.view()) else {
        return;
    };
    let detail = match v.outcome {
        None => {
            ui.progress(v.percent.map(|p| f64::from(p) / 100.0)).fill();
            v.text
        }
        Some(JobOutcome::Success { detail, .. } | JobOutcome::Cancelled { detail }) => detail,
        Some(JobOutcome::Failed { detail, .. }) if detail.is_empty() => t!("请稍后重试。"),
        Some(JobOutcome::Failed { detail, .. }) => detail,
    };
    if !detail.is_empty() {
        ui.text(&detail).fill();
    }
}

#[cfg(test)]
mod tests {
    use super::round_gb;

    #[test]
    fn sizes_never_round_above_the_real_space() {
        assert_eq!(round_gb(107_374_182_400), 100.0);
        assert_eq!(round_gb(107_374_182_400 - 1), 99.9);
    }
}
