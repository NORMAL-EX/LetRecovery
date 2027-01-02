// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 窗口内的对话框：把一份声明（标题、几段内容、按钮）交给 FluentRS 的 ContentDialog（`ui.dialog_with`）显示。
//!
//! 外观、位置（窗口居中，不随页面滚动）、遮罩、弹出动画、键盘（Tab / Enter / Esc）都由 FluentRS 按 WinUI 的
//! ContentDialog 处理，这里只把每段内容换成标准控件：正文、说明、名称—内容、只读表格、下拉选择、单选、复选、
//! 密码框、带按钮的字段、进度条。内容高于窗口时内容区可以滚动，标题与底部按钮固定。
//!
//! 按钮按 ContentDialog 的三个位置摆放：标为 primary 的按钮是主按钮（默认按钮，强调色），其余依次为次按钮、
//! 关闭按钮（Esc 等同于关闭按钮）；只有一个按钮时它放在关闭按钮的位置。`keep_open` 的按钮点了不关闭对话框，
//! 用于多步骤的流程（选择 → 确认 → 进度 → 结果）在同一个对话框里切换。
use crate::controls_ext::feedback_button;
use crate::t;
use fluent::prelude::*;
use std::collections::{BTreeSet, HashMap};

/// 对话框里的一段内容
#[derive(Clone, Debug, PartialEq)]
pub enum ModalPart {
    /// 正文（`\n` 分段）
    Text(String),
    /// 次要说明（小字）
    Hint(String),
    /// Markdown 正文；点了链接得到 `ModalAction::Link`
    Markdown(String),
    /// 进度（None = 不确定）与说明
    Progress(Option<u8>, String),
    /// 名称—内容
    Pairs(Vec<(String, String)>),
    /// 只读表格（对话框里不能放 `ui.table`，按网格逐行显示文字）
    Table {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    /// 从列表里选一项（下拉框，未选时显示“请选择”）；id 用来读取选择
    Choice {
        id: usize,
        label: String,
        options: Vec<String>,
    },
    /// 几个互斥的选项（单选按钮，默认选第一项）；与 Choice 共用一套选择，id 不要重复
    Radio {
        id: usize,
        label: String,
        options: Vec<String>,
    },
    /// 密码框（显示为圆点，可按住查看，不能复制）；id 用来读取内容
    Secret {
        id: usize,
        label: String,
        placeholder: String,
    },
    /// 多选；id 用来读取勾选
    Checks {
        id: usize,
        label: String,
        options: Vec<String>,
    },
    /// 按分类的多选：左边是分类（侧向导航，名称后带已选数），右边是所选分类里的选项。
    /// 选项序号与 `Checks` 相同（全局序号），`ModalState::checked(id)` 照样取
    GroupedChecks {
        id: usize,
        groups: Vec<(String, Vec<(usize, String)>)>,
    },
    /// 名称、当前值与右侧按钮（如“文件夹 — 路径 — 浏览...”）；点按钮得到 `ModalAction::Field(序号)`
    Field {
        label: String,
        value: String,
        button: String,
    },
    /// 空状态：图标 + 标题 + 可选的一句说明（例如没有找到可选的系统或分区）
    Empty(char, String, String),
    /// 内容里靠右的一排按钮：(文字, 完成后显示的文字)，如结果里的（“复制”, “已复制”）。点了得到 `ModalAction::Action(序号)`，
    /// 对话框不关闭；应用做完后调用 `ModalState::flash`，按钮短暂显示对号与完成文字
    Actions(Vec<(String, String)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModalButton {
    pub label: String,
    pub primary: bool,
    pub enabled: bool,
    /// 点了不关闭对话框（多步骤流程：应用接着换成下一步的标题、内容与按钮）
    pub keep_open: bool,
    /// 只有一个按钮时也不用强调色：内容里已经有主要操作
    pub plain: bool,
}

impl ModalButton {
    pub fn primary(label: &str, enabled: bool) -> ModalButton {
        ModalButton {
            label: label.into(),
            primary: true,
            enabled,
            keep_open: false,
            plain: false,
        }
    }
    pub fn normal(label: &str) -> ModalButton {
        ModalButton {
            label: label.into(),
            primary: false,
            enabled: true,
            keep_open: false,
            plain: false,
        }
    }
    /// 点了不关闭对话框
    pub fn keep_open(mut self) -> ModalButton {
        self.keep_open = true;
        self
    }
    pub fn plain(mut self) -> ModalButton {
        self.plain = true;
        self
    }
    /// 是否可用（不可用的关闭按钮也让 Esc 失效）
    pub fn enabled(mut self, on: bool) -> ModalButton {
        self.enabled = on;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ModalSpec {
    pub title: String,
    pub parts: Vec<ModalPart>,
    pub buttons: Vec<ModalButton>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModalAction {
    /// 点了 `buttons` 里的第几个按钮（Esc 等同于放在关闭位置的按钮）
    Button(usize),
    /// 点了第几个 Field 的按钮
    Field(usize),
    /// 点了 Actions 里的第几个按钮
    Action(usize),
    /// 点了 Markdown 正文里的链接（对话框不关闭）
    Link(String),
    /// 没有按钮时按了 Esc
    Dismiss,
}

/// 对话框的状态：打开与否、选择、勾选与密码框内容。对话框不再显示时自动清空
#[derive(Default)]
pub struct ModalState {
    open: bool,
    selections: HashMap<usize, usize>,
    checks: HashMap<usize, BTreeSet<usize>>,
    secrets: HashMap<usize, String>,
    /// Actions 按钮上次完成的时刻（按序号）
    done: HashMap<usize, f64>,
}

impl ModalState {
    pub fn selection(&self, id: usize) -> Option<usize> {
        self.selections.get(&id).copied()
    }
    pub fn select(&mut self, id: usize, index: Option<usize>) {
        match index {
            Some(i) => {
                self.selections.insert(id, i);
            }
            None => {
                self.selections.remove(&id);
            }
        }
    }
    pub fn checked(&self, id: usize) -> Vec<usize> {
        self.checks
            .get(&id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }
    pub fn set_checked(&mut self, id: usize, items: &[usize]) {
        self.checks.insert(id, items.iter().copied().collect());
    }
    pub fn has_checks(&self, id: usize) -> bool {
        self.checks.contains_key(&id)
    }
    pub fn secret(&self, id: usize) -> String {
        self.secrets.get(&id).cloned().unwrap_or_default()
    }
    /// 清空选择、勾选与密码（密码不留在内存里）
    pub fn reset(&mut self) {
        self.selections.clear();
        self.checks.clear();
        for v in self.secrets.values_mut() {
            v.clear();
        }
        self.secrets.clear();
        self.done.clear();
    }
    /// Actions 里第 `index` 个按钮的操作完成了：按钮短暂显示对号与完成文字
    pub fn flash(&mut self, index: usize, now: f64) {
        self.done.insert(index, now);
    }
}

/// ContentDialog 的按钮参数
fn dialog_button(b: Option<&ModalButton>) -> DialogButton<'_> {
    match b {
        Some(b) => {
            let mut d = DialogButton::from((&b.label, b.enabled));
            d.keep_open = b.keep_open;
            d.plain = b.plain;
            d
        }
        None => DialogButton::from(""),
    }
}

/// 每次构建调用一次：`spec` 为 Some 时显示（内容变了就地更新），None 时关闭。返回这次构建里用户的操作。
/// 对话框的身份取调用位置（同一页里的几个对话框各用各的调用位置）。
#[track_caller]
pub fn show(ui: &mut Ui, st: &mut ModalState, spec: Option<&ModalSpec>) -> Option<ModalAction> {
    show_with(ui, st, spec, |_| {})
}

/// 同上，`extra` 画在各段内容之后：不是固定几种内容的（公告里的脚本）用它
#[track_caller]
pub fn show_with(
    ui: &mut Ui,
    st: &mut ModalState,
    spec: Option<&ModalSpec>,
    extra: impl FnOnce(&mut Ui),
) -> Option<ModalAction> {
    let Some(spec) = spec else {
        st.open = false;
        // 正在显示时让框架收起（关闭动画期间保留最后一帧的画面）
        let _ = ui.dialog_with(&mut st.open, "", |_| {}, "", "", "");
        if !st.selections.is_empty()
            || !st.checks.is_empty()
            || !st.secrets.is_empty()
            || !st.done.is_empty()
        {
            st.reset();
        }
        return None;
    };
    // 按钮位置：主按钮、次按钮、关闭按钮（Esc）
    let primary = spec.buttons.iter().position(|b| b.primary);
    let others: Vec<usize> = (0..spec.buttons.len())
        .filter(|i| Some(*i) != primary)
        .collect();
    let (p, sec, close) = match (primary, others.as_slice()) {
        (Some(i), []) => (None, None, Some(i)),
        (Some(i), [c]) => (Some(i), None, Some(*c)),
        (Some(i), [s, c, ..]) => (Some(i), Some(*s), Some(*c)),
        (None, []) => (None, None, None),
        (None, [c]) => (None, None, Some(*c)),
        (None, [s, c, ..]) => (None, Some(*s), Some(*c)),
    };
    let get = |i: Option<usize>| i.and_then(|i| spec.buttons.get(i));
    // (Field 按钮的序号计数, 这次构建里用户的操作)
    let mut out: (usize, Option<ModalAction>) = (0, None);
    st.open = true;
    let ModalState {
        open,
        selections,
        checks,
        secrets,
        done,
    } = st;
    let r = ui.dialog_with(
        open,
        &spec.title,
        |ui| {
            for (i, part) in spec.parts.iter().enumerate() {
                ui.keyed(i, |ui| {
                    part_ui(ui, part, selections, checks, secrets, done, &mut out)
                });
            }
            extra(ui);
        },
        dialog_button(get(p)),
        dialog_button(get(sec)),
        dialog_button(get(close)),
    );
    if let Some(r) = r {
        let index = match r {
            0 => p,
            1 => sec,
            _ => close,
        };
        return Some(
            index
                .map(ModalAction::Button)
                .unwrap_or(ModalAction::Dismiss),
        );
    }
    out.1
}

/// 一段内容
fn part_ui(
    ui: &mut Ui,
    part: &ModalPart,
    selections: &mut HashMap<usize, usize>,
    checks: &mut HashMap<usize, BTreeSet<usize>>,
    secrets: &mut HashMap<usize, String>,
    done: &HashMap<usize, f64>,
    out: &mut (usize, Option<ModalAction>),
) {
    match part {
        ModalPart::Text(t) => {
            ui.text(t).fill();
        }
        ModalPart::Hint(t) => {
            ui.caption(t).fill();
        }
        ModalPart::Markdown(source) => {
            if let Some(link) = crate::markdown::show(ui, source) {
                out.1 = Some(ModalAction::Link(link));
            }
        }
        ModalPart::Progress(p, text) => {
            ui.column_gap(4.0, |ui| {
                ui.progress(p.map(|v| v as f64 / 100.0)).fill();
                if !text.is_empty() {
                    ui.caption(text).fill();
                }
            });
        }
        ModalPart::Pairs(rows) => {
            ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                for (i, (k, v)) in rows.iter().enumerate() {
                    ui.keyed(i, |ui| {
                        ui.hint(k);
                        ui.text(v).fill();
                    });
                }
            });
        }
        ModalPart::Table { columns, rows } => {
            let cols: Vec<Col> = (0..columns.len().max(1))
                .map(|i| Col::Star(if i == 0 { 1.6 } else { 1.0 }))
                .collect();
            ui.grid(&cols, |ui| {
                for c in columns {
                    ui.caption(c);
                }
                for (ri, row) in rows.iter().enumerate() {
                    ui.keyed(ri, |ui| {
                        for ci in 0..columns.len().max(1) {
                            ui.text(row.get(ci).map(|s| s.as_str()).unwrap_or(""))
                                .fill();
                        }
                    });
                }
            });
        }
        ModalPart::Choice { id, label, options } => {
            let mut sel = selections.get(id).copied().filter(|i| *i < options.len());
            let r = ui
                .select_opt(&mut sel, options)
                .placeholder(&t!("请选择"))
                .header(label)
                .fill();
            if r.changed() {
                match sel {
                    Some(i) => {
                        selections.insert(*id, i);
                    }
                    None => {
                        selections.remove(id);
                    }
                }
            }
        }
        ModalPart::Radio { id, label, options } => {
            let mut v = selections
                .get(id)
                .copied()
                .filter(|i| *i < options.len())
                .unwrap_or(0);
            ui.radio(&mut v, options).header(label);
            selections.insert(*id, v);
        }
        ModalPart::Secret {
            id,
            label,
            placeholder,
        } => {
            let s = secrets.entry(*id).or_default();
            ui.input(s)
                .header(label)
                .placeholder(placeholder)
                .password()
                .fill();
        }
        ModalPart::Checks { id, label, options } => {
            if !label.is_empty() {
                ui.strong(label);
            }
            let set = checks.entry(*id).or_default();
            for (oi, opt) in options.iter().enumerate() {
                let mut on = set.contains(&oi);
                let changed = ui.keyed(oi, |ui| ui.checkbox(&mut on, opt).changed());
                if changed {
                    if on {
                        set.insert(oi);
                    } else {
                        set.remove(&oi);
                    }
                }
            }
        }
        ModalPart::GroupedChecks { id, groups } => {
            let set = checks.entry(*id).or_default();
            // 当前分类存在 selections 里（与单选的键错开）
            let key = 1_000_000 + *id;
            let mut sel = selections
                .get(&key)
                .copied()
                .unwrap_or(0)
                .min(groups.len().saturating_sub(1));
            let labels: Vec<String> = groups
                .iter()
                .map(|(name, items)| {
                    let n = items.iter().filter(|(i, _)| set.contains(i)).count();
                    if n > 0 {
                        format!("{name} ({n})")
                    } else {
                        name.clone()
                    }
                })
                .collect();
            ui.grid_top(&[Col::Px(200.0), Col::Star(1.0)], |ui| {
                crate::controls_ext::side_nav(ui, &mut sel, &labels);
                ui.column(|ui| {
                    if let Some((_, items)) = groups.get(sel) {
                        for (oi, label) in items {
                            let mut on = set.contains(oi);
                            let changed = ui.keyed(*oi, |ui| ui.checkbox(&mut on, label).changed());
                            if changed {
                                if on {
                                    set.insert(*oi);
                                } else {
                                    set.remove(oi);
                                }
                            }
                        }
                    }
                });
            });
            selections.insert(key, sel);
        }
        ModalPart::Field {
            label,
            value,
            button,
        } => {
            let index = out.0;
            out.0 += 1;
            ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                ui.hint(label);
                ui.text(if value.is_empty() { "—" } else { value }).fill();
                if ui.button(button).clicked() {
                    out.1 = Some(ModalAction::Field(index));
                }
            });
        }
        ModalPart::Empty(glyph, title, subtitle) => {
            crate::controls_ext::empty_state(ui, *glyph, title, subtitle);
        }
        ModalPart::Actions(labels) => {
            ui.right(|ui| {
                for (i, (label, finished)) in labels.iter().enumerate() {
                    let at = done.get(&i).copied();
                    if ui.keyed(i, |ui| {
                        feedback_button(ui, label, finished, false, true, at)
                    }) {
                        out.1 = Some(ModalAction::Action(i));
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent::app::headless::Headless;
    use fluent::app::App;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Demo {
        first: bool,
        second: bool,
        /// 第二个已经显示出来了
        shown: bool,
        both: bool,
        states: [ModalState; 2],
        log: Rc<RefCell<Vec<String>>>,
    }

    fn spec(title: &str, lines: usize) -> ModalSpec {
        ModalSpec {
            title: title.into(),
            parts: vec![ModalPart::Text(title.into()); lines],
            buttons: vec![ModalButton::normal("确定")],
        }
    }

    /// 两个对话框，各有各的调用位置：第一个 5 段文字，第二个 2 段。`both` = 同时要打开
    fn window(both: bool) -> (Headless, Rc<RefCell<Vec<String>>>) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let app = App::new("t").page("t", '\0', |ui, s: &mut Demo| {
            let (a, b) = (spec("第一个", 5), spec("第二个", 2));
            if show(ui, &mut s.states[0], s.first.then_some(&a)).is_some() {
                s.log.borrow_mut().push("第一个".into());
                (s.first, s.second) = (false, true);
                ui.rebuild();
            }
            s.shown |= s.second && (s.both || !ui.dialog_open());
            if show_with(ui, &mut s.states[1], s.shown.then_some(&b), |_| {}).is_some() {
                s.log.borrow_mut().push("第二个".into());
                (s.second, s.shown) = (false, false);
                ui.rebuild();
            }
        });
        let (cfg, build) = app.into_parts(Demo {
            first: true,
            second: both,
            both,
            log: log.clone(),
            ..Demo::default()
        });
        let fonts = fluent::text::Fonts::load(None);
        let theme = fluent::res::Theme::Light;
        let mut h = Headless::new(cfg, build, 900.0, 700.0, 1.0, theme, fonts);
        h.settle(1.0);
        (h, log)
    }

    fn confirm(h: &mut Headless) {
        let (_, button, ..) = h.root.dialog_buttons()[0];
        h.click(button.x + 10.0, button.y + 10.0);
        h.settle(1.0);
    }

    /// 关掉一个、紧接着打开另一个：后一个的内容要在，点一次就关，不会再弹出来
    #[test]
    fn the_next_dialog_comes_with_its_content() {
        let (mut h, log) = window(false);
        // 根节点，加上每段文字
        assert_eq!(h.root.dialog_nodes().len(), 1 + 5);
        confirm(&mut h);
        assert_eq!(h.root.dialog_nodes().len(), 1 + 2);
        confirm(&mut h);
        assert!(h.root.dialog_panel().is_none());
        assert_eq!(log.borrow().as_slice(), ["第一个", "第二个"]);
    }

    /// 两个同时要打开：先显示前一个，它的内容不被后一个换掉；前一个关了再显示后一个
    #[test]
    fn a_waiting_dialog_does_not_take_over() {
        let (mut h, log) = window(true);
        assert_eq!(h.root.dialog_nodes().len(), 1 + 5);
        confirm(&mut h);
        assert_eq!(h.root.dialog_nodes().len(), 1 + 2);
        confirm(&mut h);
        assert_eq!(log.borrow().as_slice(), ["第一个", "第二个"]);
    }
}
