// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 任务列表：在线下载页点的下载和安装都放在屏幕右下角的一个小窗口里，不占页面，也不挡着用别的功能。
//!
//! - 软件一个接一个装，后点的排队；系统镜像的下载单独一条，可以和软件同时进行；
//! - 关掉主窗口时还有任务，主窗口只是藏起来，任务接着做，小窗口还在。都做完就自己退出；有没做成的，等用户看过关掉
//!   小窗口再退出；
//! - 又打开一次软件，会把原来的窗口提到最前面，藏着、最小化都一样（[`listen`]）；
//! - 都成功时小窗口过几秒自己收走；有失败的一直留着，可以重试。
use super::*;
use crate::controls_ext::{icon_sized, quiet_button, quiet_button_small, text_link};
use crate::item_icon::{Face, ItemIcon};
use crate::jobs::JobHandle;
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::ext::Control;
use fluent::ui::Ctx;
use fluent::vis::V;

/// 小窗口的宽度、内容最高多高、离屏幕边多远
const WIDTH: f32 = 340.0;
const TALLEST: f32 = 460.0;
const EDGE: f32 = 12.0;
const PAD: f32 = 10.0;
const ICON: f32 = 28.0;
/// 标题左边的图标（列表）
const TITLE_ICON: char = '\u{EA37}';
/// 全部成功以后，小窗口再留多久（秒）；主窗口关着的时候多留一会儿再退出
const STAYS: f64 = 6.0;
const STAYS_ALONE: f64 = 12.0;

enum Stage {
    Waiting,
    Running(JobHandle),
    Ended(Ending),
}

/// 结束时的样子
#[derive(Debug)]
struct Ending {
    /// 不用再管了；没做成的要留着，可以重试
    good: bool,
    mark: Mark,
    text: String,
}

struct Task {
    id: u64,
    item: ItemRef,
    name: String,
    face: Face,
    stage: Stage,
}

#[derive(Default)]
pub(super) struct TasksState {
    list: Vec<Task>,
    next: u64,
    folded: bool,
    /// 小窗口开着
    open: bool,
    /// 到这个时刻收走
    leaves_at: Option<f64>,
    listening: bool,
    /// 到现在为止结束了几个
    ended: u64,
}

/// 一个软件现在排在哪一步，卡片上的按钮按它显示
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Waiting,
    Running,
}

pub(super) fn place(s: &S, item: ItemRef) -> Option<Place> {
    s.tasks
        .list
        .iter()
        .find(|t| t.item == item)
        .and_then(|t| match t.stage {
            Stage::Waiting => Some(Place::Waiting),
            Stage::Running(_) => Some(Place::Running),
            Stage::Ended(_) => None,
        })
}

/// 到现在为止结束了几个任务；变了说明装着的软件可能变了
pub(super) fn ended(s: &S) -> u64 {
    s.tasks.ended
}

/// 排进列表；轮到它时才开始
pub(super) fn add(s: &mut S, item: ItemRef, name: String, face: Face) {
    if place(s, item).is_some() {
        return;
    }
    let tasks = &mut s.tasks;
    tasks.list.retain(|t| t.item != item);
    tasks.next += 1;
    tasks.list.push(Task {
        id: tasks.next,
        item,
        name,
        face,
        stage: Stage::Waiting,
    });
    tasks.open = true;
    tasks.folded = false;
    tasks.leaves_at = None;
}

/// 系统镜像开始下载了：小窗口里也要有它
pub(super) fn show(s: &mut S) {
    s.tasks.open = true;
    s.tasks.folded = false;
    s.tasks.leaves_at = None;
}

fn downloading(s: &S) -> bool {
    s.dl_task.is_some()
        && matches!(
            lock(&s.shared.download).as_ref().map(|v| v.phase),
            Some(DlPhase::Running | DlPhase::Verifying)
        )
}

/// 还有没做完的
pub(super) fn active(s: &S) -> bool {
    let working = |t: &Task| !matches!(t.stage, Stage::Ended(_));
    downloading(s) || s.tasks.list.iter().any(working)
}

/// 有没有哪一条没做成
fn troubled(s: &S) -> bool {
    let bad = |t: &Task| matches!(&t.stage, Stage::Ended(e) if !e.good);
    let failed = lock(&s.shared.download)
        .as_ref()
        .is_some_and(|v| matches!(v.phase, DlPhase::Failed));
    failed || s.tasks.list.iter().any(bad)
}

fn ending(outcome: JobOutcome) -> Ending {
    let join = |title: String, detail: String| {
        if detail.trim().is_empty() {
            title
        } else {
            detail
        }
    };
    match outcome {
        JobOutcome::Success { detail, .. } => Ending {
            good: true,
            mark: Mark::Good,
            text: join(t!("已安装"), detail),
        },
        JobOutcome::Failed { detail, .. } => Ending {
            good: false,
            mark: Mark::Bad,
            text: join(t!("安装失败"), detail),
        },
        JobOutcome::Cancelled { detail } => Ending {
            // 用户自己取消的不算失败；安装窗口关了却没装上的要留着给用户看
            good: detail.is_empty(),
            mark: if detail.is_empty() {
                Mark::None
            } else {
                Mark::Bad
            },
            text: join(t!("已取消"), detail),
        },
    }
}

/// 收下做完的，开始下一个
fn drive(ui: &mut Ui, s: &mut S) {
    for task in &mut s.tasks.list {
        if let Stage::Running(handle) = &task.stage {
            if let Some(outcome) = handle.view().outcome {
                task.stage = Stage::Ended(ending(outcome));
                s.tasks.ended += 1;
            }
        }
    }
    let running = |t: &Task| matches!(t.stage, Stage::Running(_));
    if s.tasks.list.iter().any(running) || s.be.busy() || s.be.installing_software() {
        // 上一个刚做完时它的锁可能还没放开
        if s.tasks
            .list
            .iter()
            .any(|t| matches!(t.stage, Stage::Waiting))
        {
            ui.refresh_after(0.4);
        }
        return;
    }
    let waiting = |t: &Task| matches!(t.stage, Stage::Waiting);
    let Some(at) = s.tasks.list.iter().position(waiting) else {
        return;
    };
    let started = s.be.software_install(s.tasks.list[at].item);
    s.tasks.list[at].stage = match started {
        Ok(job) => Stage::Running(JobHandle::spawn(job, ui.proxy())),
        Err(text) => Stage::Ended(Ending {
            good: false,
            mark: Mark::Bad,
            text,
        }),
    };
}

/// 用户又打开了一次软件：新的那个告诉我们一声就退出了，把我们的窗口提到最前面
fn listen(ui: &Ui, s: &mut S) {
    if std::mem::replace(&mut s.tasks.listening, true) {
        return;
    }
    let (be, proxy) = (s.be.clone(), ui.proxy());
    std::thread::spawn(move || {
        while be.wait_for_show() {
            proxy.raise_window();
        }
    });
}

/// 主窗口藏起来以后
fn alone(ui: &mut Ui, s: &mut S, active: bool) {
    s.tasks.open = true;
    // 镜像下载好了、接着要在安装页里设置：把窗口叫回来
    if s.install_after_download && !active {
        ui.set_window_visible(true);
    }
}

pub(super) fn frame(ui: &mut Ui, s: &mut S) {
    listen(ui, s);
    drive(ui, s);
    let active = active(s);
    // 正在重装、备份、改分区时照旧不能关窗；只有下载、安装软件时可以关，任务接着做
    ui.set_close_hides(active);
    let visible = ui.window_visible();
    if !visible {
        alone(ui, s, active);
    }
    let empty = s.tasks.list.is_empty() && lock(&s.shared.download).is_none();
    if empty {
        s.tasks.open = false;
    }
    if active || troubled(s) {
        s.tasks.leaves_at = None;
    } else if s.tasks.open {
        let now = ui.now();
        let stays = if visible { STAYS } else { STAYS_ALONE };
        let at = *s.tasks.leaves_at.get_or_insert(now + stays);
        if now >= at {
            clear(s);
            s.tasks.open = false;
        } else {
            ui.refresh_after(at - now);
        }
    }
    window(ui, s, visible, active);
    // 主窗口关着、事情也做完了、小窗口也收走了：退出
    if !visible && !active && !s.tasks.open {
        ui.quit();
    }
}

/// 去掉做完的
fn clear(s: &mut S) {
    s.tasks.list.retain(|t| !matches!(t.stage, Stage::Ended(_)));
    if !downloading(s) {
        *lock(&s.shared.download) = None;
        s.dl_task = None;
    }
}

enum Act {
    Fold,
    Close,
    ShowMain,
    Cancel(u64),
    Remove(u64),
    Retry(u64),
    PauseImage(bool),
    CancelImage,
    RemoveImage,
    Reveal(PathBuf),
    UseImage(PathBuf),
}

fn window(ui: &mut Ui, s: &mut S, visible: bool, active: bool) {
    let title = t!("任务");
    let cfg = WindowCfg::new(&title)
        .size(WIDTH, 120.0)
        .frameless(true)
        .owned(false)
        .topmost(true)
        .tool(true)
        .corner(EDGE)
        .padding(PAD)
        .fit_height(TALLEST);
    let mut open = s.tasks.open;
    let mut act = None;
    let image = lock(&s.shared.download).clone();
    let (tasks, folded) = (&s.tasks.list, s.tasks.folded);
    ui.window(&mut open, &cfg, |ui| {
        ui.hide_page_title();
        ui.column_gap(8.0, |ui| {
            header(ui, tasks, image.as_ref(), folded, visible, active, &mut act);
            if folded {
                return;
            }
            // 标题下面直接是第一条，几条之间才画线
            if let Some(view) = &image {
                image_row(ui, view, &mut act);
            }
            for (at, task) in tasks.iter().enumerate() {
                ui.keyed(task.id, |ui| {
                    if at > 0 || image.is_some() {
                        ui.separator();
                    }
                    row(ui, task, &mut act);
                });
            }
            if !visible {
                ui.separator();
                ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
                    ui.caption(&if active {
                        t!("完成后自动退出")
                    } else {
                        t!("已全部结束")
                    });
                    if ui.link(&t!("打开 LetRecovery")).clicked() {
                        act = Some(Act::ShowMain);
                    }
                });
            }
        });
    });
    if !open && s.tasks.open {
        // Alt+F4 关掉的：和点关闭一样
        act = Some(Act::Close);
    }
    if let Some(act) = act {
        perform(ui, s, act, active);
        ui.rebuild();
    }
}

fn header(
    ui: &mut Ui,
    tasks: &[Task],
    image: Option<&DlView>,
    folded: bool,
    visible: bool,
    active: bool,
    act: &mut Option<Act>,
) {
    let left = tasks
        .iter()
        .filter(|t| !matches!(t.stage, Stage::Ended(_)))
        .count()
        + usize::from(
            image.is_some_and(|v| matches!(v.phase, DlPhase::Running | DlPhase::Verifying)),
        );
    ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
        // 图标、标题，还没做完的个数放在强调色的圆点里
        ui.row_gap(8.0, |ui| {
            icon_sized(ui, TITLE_ICON, 16.0);
            ui.strong(&t!("任务"));
            if left > 0 {
                ui.badge(Some(u32::try_from(left).unwrap_or(u32::MAX)));
            }
        });
        ui.row_gap(2.0, |ui| {
            let (glyph, tip) = if folded {
                ('\u{E70E}', t!("展开"))
            } else {
                ('\u{E70D}', t!("收起"))
            };
            if quiet_button_small(ui, glyph, &tip, true) {
                *act = Some(Act::Fold);
            }
            // 主窗口关着、事情没做完时不能把小窗口也关掉，不然就什么都看不见了
            let closable = visible || !active;
            if quiet_button_small(ui, '\u{E711}', &t!("关闭"), closable) {
                *act = Some(Act::Close);
            }
        });
    });
    if folded {
        // 收起来时只留一根总的进度条
        let running = tasks.iter().find_map(|t| match &t.stage {
            Stage::Running(handle) => Some(handle.view().percent),
            _ => None,
        });
        let running = running.or_else(|| {
            image
                .filter(|v| matches!(v.phase, DlPhase::Running | DlPhase::Verifying))
                .map(|v| (v.total > 0).then(|| (v.done * 100 / v.total) as u8))
        });
        if let Some(percent) = running {
            ui.progress(percent.map(|p| f64::from(p) / 100.0)).fill();
        }
    }
}

/// 做成了还是没做成，放在结果前面，一眼就能分清
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mark {
    #[default]
    None,
    Good,
    Bad,
}

/// 圆底的对号或叉，和信息栏（InfoBar）里的一样
#[derive(Default)]
struct MarkIcon {
    mark: Mark,
    rect: fluent::geom::Rect,
}

const MARK: f32 = 14.0;

impl Control for MarkIcon {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        // 高度等于一行小字，和第一行对齐
        (MARK, 16.0)
    }
    fn rect(&self) -> fluent::geom::Rect {
        self.rect
    }
    fn set_rect(&mut self, r: fluent::geom::Rect) {
        self.rect = r;
    }
    fn interactive(&self) -> bool {
        false
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (glyph, fill) = match self.mark {
            Mark::None => return,
            Mark::Good => (
                '\u{E73E}',
                draw::col(cx, "SystemFillColorSuccessBrush", 0xFF0F_7B0F),
            ),
            Mark::Bad => (
                '\u{E711}',
                draw::col(cx, "SystemFillColorCriticalBrush", 0xFFC4_2B1C),
            ),
        };
        let r = self.rect;
        let (x, y) = (r.x + MARK * 0.5, r.y + r.h * 0.5);
        draw::fill_circle(cv, x, y, MARK * 0.5, fill);
        let ink = draw::col(cx, "TextOnAccentFillColorPrimaryBrush", 0xFFFF_FFFF);
        draw::glyph(cv, cx, glyph, x - 4.0, y - 4.0, 8.0, ink);
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect).u(self.mark as u64);
    }
}

fn result(ui: &mut Ui, mark: Mark, text: &str) {
    if mark == Mark::None {
        ui.caption(text);
        return;
    }
    ui.grid_gap(6.0, &[Col::Auto, Col::Star(1.0)], |ui| {
        ui.custom(MarkIcon::default, |w| w.mark = mark);
        ui.caption(text);
    });
}

/// 一条任务：图标、名称、进度或结果，右边是能做的事
fn line(
    ui: &mut Ui,
    face: &Face,
    name: &str,
    body: impl FnOnce(&mut Ui),
    actions: impl FnOnce(&mut Ui),
) {
    ui.grid_top(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
        let first = face.clone();
        ui.custom(|| ItemIcon::new(first), |w| w.set(face.clone()))
            .width(ICON)
            .height(ICON);
        ui.column_gap(4.0, |ui| {
            ui.text(name);
            body(ui);
        });
        ui.row_gap(2.0, actions);
    });
}

fn row(ui: &mut Ui, task: &Task, act: &mut Option<Act>) {
    let id = task.id;
    match &task.stage {
        Stage::Waiting => line(
            ui,
            &task.face,
            &task.name,
            |ui| {
                ui.caption(&t!("等待中"));
            },
            |ui| {
                if quiet_button(ui, '\u{E711}', &t!("移除"), true) {
                    *act = Some(Act::Remove(id));
                }
            },
        ),
        Stage::Running(handle) => {
            let view = handle.view();
            line(
                ui,
                &task.face,
                &task.name,
                |ui| {
                    ui.progress(view.percent.map(|p| f64::from(p) / 100.0))
                        .fill();
                    ui.caption(&view.text);
                },
                |ui| {
                    if view.cancellable
                        && quiet_button(ui, '\u{E711}', &t!("取消"), !view.cancelling)
                    {
                        *act = Some(Act::Cancel(id));
                    }
                },
            );
        }
        Stage::Ended(end) => line(
            ui,
            &task.face,
            &task.name,
            |ui| {
                result(ui, end.mark, &end.text);
            },
            |ui| {
                if !end.good && quiet_button(ui, '\u{E72C}', &t!("重试"), true) {
                    *act = Some(Act::Retry(id));
                }
                if quiet_button(ui, '\u{E711}', &t!("移除"), true) {
                    *act = Some(Act::Remove(id));
                }
            },
        ),
    }
}

fn image_row(ui: &mut Ui, v: &DlView, act: &mut Option<Act>) {
    let face =
        crate::item_icon::system_version(&v.name).map_or(Face::Glyph('\u{E958}'), |version| {
            crate::item_icon::windows_logo(&version).map_or(Face::System(version), Face::Logo)
        });
    let amount = if v.total > 0 {
        format!(
            "{} / {}",
            i18n::format_bytes(v.done),
            i18n::format_bytes(v.total)
        )
    } else {
        i18n::format_bytes(v.done)
    };
    // 两个闭包都要写它
    let chosen = std::cell::Cell::new(None);
    line(
        ui,
        &face,
        &v.name,
        |ui| match v.phase {
            DlPhase::Running => {
                let part = (v.total > 0).then(|| v.done as f64 / v.total as f64);
                ui.progress(part).fill();
                ui.caption(&if v.paused {
                    t!("{}，已暂停", amount)
                } else {
                    t!("{}，{}/s", amount, i18n::format_bytes(v.speed))
                });
            }
            DlPhase::Verifying => {
                ui.progress(None).fill();
                ui.caption(&t!("正在校验文件"));
            }
            DlPhase::Completed => {
                result(ui, Mark::Good, &t!("下载完成"));
                ui.row_gap(12.0, |ui| {
                    let Some(path) = &v.path else { return };
                    if install::is_image(path) && text_link(ui, &t!("安装此镜像")) {
                        chosen.set(Some(Act::UseImage(path.clone())));
                    }
                    if text_link(ui, &t!("打开文件夹")) {
                        chosen.set(Some(Act::Reveal(path.clone())));
                    }
                });
            }
            DlPhase::Cancelled => {
                ui.caption(&t!("已取消下载"));
            }
            DlPhase::Failed => {
                result(ui, Mark::Bad, &v.why);
            }
        },
        |ui| match v.phase {
            DlPhase::Running => {
                let (glyph, tip) = if v.paused {
                    ('\u{E768}', t!("继续"))
                } else {
                    ('\u{E769}', t!("暂停"))
                };
                if quiet_button(ui, glyph, &tip, true) {
                    chosen.set(Some(Act::PauseImage(!v.paused)));
                }
                if quiet_button(ui, '\u{E711}', &t!("取消"), true) {
                    chosen.set(Some(Act::CancelImage));
                }
            }
            DlPhase::Verifying => {}
            _ => {
                if quiet_button(ui, '\u{E711}', &t!("移除"), true) {
                    chosen.set(Some(Act::RemoveImage));
                }
            }
        },
    );
    if let Some(chosen) = chosen.take() {
        *act = Some(chosen);
    }
}

fn perform(ui: &mut Ui, s: &mut S, act: Act, active: bool) {
    let find = |s: &mut S, id: u64| s.tasks.list.iter().position(|t| t.id == id);
    match act {
        Act::Fold => s.tasks.folded = !s.tasks.folded,
        // 事情没做完时只是收起来，任务还在；做完了的一起清掉
        Act::Close if active => s.tasks.folded = true,
        Act::Close => {
            clear(s);
            s.tasks.open = false;
        }
        Act::ShowMain => ui.set_window_visible(true),
        Act::Cancel(id) => {
            if let Some(Stage::Running(handle)) = find(s, id).map(|at| &s.tasks.list[at].stage) {
                handle.cancel();
            }
        }
        Act::Remove(id) => s.tasks.list.retain(|t| t.id != id),
        Act::Retry(id) => {
            if let Some(at) = find(s, id) {
                s.tasks.list[at].stage = Stage::Waiting;
            }
        }
        Act::PauseImage(pause) => {
            if let Some(task) = &s.dl_task {
                if pause {
                    task.pause()
                } else {
                    task.resume()
                }
            }
        }
        Act::CancelImage => {
            if let Some(task) = &s.dl_task {
                task.cancel();
            }
        }
        Act::RemoveImage => {
            *lock(&s.shared.download) = None;
            s.dl_task = None;
        }
        Act::Reveal(path) => s.be.reveal(&path),
        Act::UseImage(path) => {
            ui.set_window_visible(true);
            install::open_image(s, path);
            if let Some(page) = s.page(PageId::Install) {
                ui.navigate(page);
            }
            *lock(&s.shared.download) = None;
            s.dl_task = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 没做成的一定留着能重试，并且和做成的看起来不一样
    #[test]
    fn success_and_failure_look_different() {
        let done = ending(JobOutcome::Success {
            title: "a".into(),
            detail: String::new(),
            report: None,
            restart: false,
        });
        assert!(done.good && done.mark == Mark::Good && !done.text.is_empty());
        let failed = ending(JobOutcome::Failed {
            title: "a".into(),
            detail: "damaged".into(),
        });
        assert!(!failed.good && failed.mark == Mark::Bad);
        assert!(failed.text.contains("damaged"));
        // 自己取消的不用提醒；安装窗口关了却没装上的要提醒
        let cancelled = ending(JobOutcome::Cancelled {
            detail: String::new(),
        });
        assert!(cancelled.good && cancelled.mark == Mark::None);
        let closed = ending(JobOutcome::Cancelled {
            detail: "closed".into(),
        });
        assert!(!closed.good && closed.mark == Mark::Bad);
    }
}
