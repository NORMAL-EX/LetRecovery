// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 安装与卸载程序的界面。画法放在这里，可以无头出图；真正的安装在 `setup/`。
//!
//! 版式照 Windows 的“应用安装程序”（双击 MSIX 时出现的那个窗口）：左上角是大标题、发布者和版本，右上角是图标，
//! 左下角一个“准备就绪后启动”，右下角两个按钮。整个过程都在这一个版面里，只换标题、说明和按钮，不跳页。
use crate::controls_ext::icon;
use crate::modal::{self, ModalButton, ModalPart, ModalSpec, ModalState};
use crate::model::SmartPlace;
use crate::t;
use crate::widgets::{EmojiView, Picture};
use fluent::canvas::Canvas;
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::prelude::*;
use fluent::ui::Ctx;
use fluent::vis::V;
use tiny_skia::{FillRule, Paint, PathBuilder, Stroke};

/// 标题栏下面的窗口大小（DIP）：加上 [`TITLE_BAR`] 就是“应用安装程序”的 652 × 427
pub const WINDOW: (f32, f32) = (652.0, 395.0);
/// 标题栏的高度。里面不写字，和“应用安装程序”一样；任务栏上仍有名字
pub const TITLE_BAR: f32 = 32.0;
const PUBLISHER: &str = "NORMAL-EX";
/// 图标、按钮的大小，按钮的上边到窗口底边多远
const PICTURE: f32 = 90.0;
const BUTTON: f32 = 120.0;
const BOTTOM: f32 = 131.0;
/// 页面里上下两块之间的距离（框架的页面容器）
const PAGE_GAP: f32 = 12.0;

/// 要装的位置上，LetRecovery 正开着
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InUse {
    /// 没有任务，可以关
    Idle,
    /// 有任务在做，要等
    Busy,
    /// 旧版，看不出有没有任务
    Unknown,
}

/// 进行到哪一步
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SetupPhase {
    #[default]
    Ready,
    /// 要先关掉正在运行的 LetRecovery
    Running(InUse),
    Working {
        percent: u32,
        /// 正在处理的文件
        file: String,
        /// 已经开始替换文件时不能取消
        cancellable: bool,
    },
    Done {
        /// 补充说明，没有就不显示
        note: String,
    },
    Failed {
        message: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupAction {
    /// 选安装位置
    Browse,
    /// 恢复自动选择
    Automatic,
    /// 开始安装或卸载；失败后的“重试”也是它
    Start,
    /// 关掉正在运行的 LetRecovery，接着安装或卸载
    CloseRunning,
    /// 先不装了，回到第一步
    Back,
    Cancel,
    /// 打开 LetRecovery
    Launch,
    Close,
}

/// 这个安装包和已经装着的版本相比
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Relation {
    /// 还没装过
    #[default]
    New,
    Newer,
    /// 同一个版本：覆盖安装，用来修复
    Same,
    /// 装着的比这个新
    Older,
}

#[derive(Default)]
pub struct SetupView {
    pub uninstall: bool,
    /// 要安装的版本；卸载时是装着的版本
    pub version: String,
    /// 已经装着的版本号；没装过、或者没记下版本号时为空
    pub installed: String,
    pub relation: Relation,
    /// 正在看各盘的情况，还没选好位置
    pub locating: bool,
    pub place: SmartPlace,
    /// 这个位置不能用的原因
    pub problem: String,
    /// 需要多少空间
    pub needed: u64,
    /// 准备就绪后启动
    pub launch: bool,
    /// 卸载时同时删除设置、下载的文件和日志
    pub everything: bool,
    pub license: String,
    pub phase: SetupPhase,
    /// 许可证对话框（界面自己管理，调用方不用填）
    pub license_open: bool,
    pub license_dialog: ModalState,
}

impl SetupView {
    /// 画一帧；返回用户点了什么
    pub fn frame(&mut self, ui: &mut Ui) -> Option<SetupAction> {
        ui.hide_page_title();
        // 正在写文件时不能直接关窗，要先取消
        ui.set_closable(!matches!(self.phase, SetupPhase::Working { .. }));
        let mut action = None;
        ui.grid_top(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.column_gap(0.0, |ui| {
                ui.title(&self.title());
                ui.space(3.0);
                ui.text(&t!("发布者：{}", PUBLISHER));
                let version = self.version_line();
                if !version.is_empty() {
                    ui.text(&version);
                }
                ui.space(22.0);
                self.details(ui, &mut action);
            });
            let failed = matches!(self.phase, SetupPhase::Failed { .. });
            ui.custom(|| Badge::new(failed), |w| w.failed = failed);
        });
        let below = BOTTOM + PAGE_GAP;
        // 进度条上面的字，和进行到百分之几（None = 来回移动，说不准还要多久）
        let progress = match self.phase {
            // 换文件和收尾很快
            SetupPhase::Working { .. } if self.uninstall => Some((String::new(), None)),
            SetupPhase::Working { percent, .. } if percent < 100 => {
                Some((t!("正在安装，{}%", percent), Some(percent)))
            }
            SetupPhase::Working { .. } => Some((t!("即将完成"), None)),
            SetupPhase::Running(InUse::Busy) => Some((t!("正在等待任务完成"), None)),
            _ => None,
        };
        if let Some((text, value)) = progress {
            // 进度条和按钮之间多留一点，高度是文字、间距和进度条
            ui.custom(Spring::default, |w| {
                w.below = below + 20.0 + 8.0 + 3.0 + 28.0
            });
            ui.column_gap(8.0, |ui| {
                ui.hint(&text);
                ui.progress(value.map(|v| f64::from(v) / 100.0)).fill();
            });
            ui.space(4.0);
        } else {
            ui.custom(Spring::default, |w| w.below = below);
        }
        self.bottom(ui, &mut action);
        self.footnote(ui);
        self.show_license(ui);
        action
    }

    fn title(&self) -> String {
        match (&self.phase, self.uninstall) {
            (SetupPhase::Ready, true) => t!("卸载 LetRecovery？"),
            (SetupPhase::Ready, false) => match self.relation {
                Relation::New => t!("安装 LetRecovery？"),
                Relation::Newer => t!("更新 LetRecovery？"),
                Relation::Same => t!("覆盖安装 LetRecovery？"),
                Relation::Older => t!("换回旧版 LetRecovery？"),
            },
            (SetupPhase::Running(InUse::Busy), _) => t!("LetRecovery 正在执行任务"),
            (SetupPhase::Running(_), _) => t!("需要关闭 LetRecovery"),
            (SetupPhase::Working { .. }, true) => t!("正在卸载 LetRecovery..."),
            (SetupPhase::Working { .. }, false) if self.relation == Relation::Newer => {
                t!("正在更新 LetRecovery...")
            }
            (SetupPhase::Working { .. }, false) => t!("正在安装 LetRecovery..."),
            (SetupPhase::Done { .. }, true) => t!("LetRecovery 已卸载"),
            (SetupPhase::Done { .. }, false) => t!("LetRecovery 已准备就绪！"),
            (SetupPhase::Failed { .. }, true) => t!("未能卸载 LetRecovery"),
            (SetupPhase::Failed { .. }, false) => t!("未能安装 LetRecovery"),
        }
    }

    fn version_line(&self) -> String {
        let plain = |v: &str| v.trim_start_matches(['v', 'V']).to_owned();
        let old = &self.installed;
        let done = matches!(self.phase, SetupPhase::Done { .. });
        if self.version.is_empty() {
            String::new()
        } else if done {
            // 装好以后，装着的就是它了，不用再和原来的比
            t!("版本：{}", plain(&self.version))
        } else if self.relation == Relation::Same {
            t!("版本：{}（已安装）", plain(&self.version))
        } else if old.is_empty() || same_version(old, &self.version) {
            t!("版本：{}", plain(&self.version))
        } else {
            t!("版本：{}（已安装 {}）", plain(&self.version), plain(old))
        }
    }

    /// 标题下面的几行说明：“应用安装程序”在这里列出应用要用到的功能，我们写装到哪里
    fn details(&self, ui: &mut Ui, action: &mut Option<SetupAction>) {
        let path = self.place.directory.as_ref();
        let path = path.map(|p| p.display().to_string()).unwrap_or_default();
        match &self.phase {
            SetupPhase::Failed { message } => {
                ui.text(message);
            }
            SetupPhase::Running(what) => {
                ui.text(&match what {
                    InUse::Idle => t!("LetRecovery 正在运行，当前没有正在进行的任务。关闭后即可继续。"),
                    InUse::Busy => t!("正在进行安装、备份、下载等任务，现在关闭可能会损坏数据。任务完成后即可继续。"),
                    InUse::Unknown => t!("LetRecovery 正在运行，关闭后即可继续。如果它正在安装、备份或下载，请先等待任务完成。"),
                });
            }
            SetupPhase::Done { note } => {
                if !note.is_empty() {
                    ui.hint(note);
                }
            }
            _ if self.uninstall => {
                ui.text(&t!("将会删除："));
                bullet(ui, &t!("程序文件和快捷方式"));
                bullet(ui, &path);
            }
            phase => {
                let ready = *phase == SetupPhase::Ready;
                let needed = crate::i18n::format_bytes(self.needed);
                ui.text(&t!("安装位置（需要 {}）：", needed));
                if self.locating {
                    bullet(ui, &t!("正在选择合适的位置"));
                    return;
                }
                ui.wrap(|ui| {
                    bullet(ui, &path);
                    if ready && ui.link(&t!("更改")).clicked() {
                        *action = Some(SetupAction::Browse);
                    }
                    let own = !self.place.automatic && self.relation == Relation::New;
                    if ready && own && ui.link(&t!("自动选择")).clicked() {
                        *action = Some(SetupAction::Automatic);
                    }
                });
                if !self.problem.is_empty() {
                    let red = if ui.is_dark() {
                        0xFFFF_99A4
                    } else {
                        0xFFC4_2B1C
                    };
                    ui.colored(&format!("• {}", self.problem), red);
                } else if self.relation != Relation::New {
                    // 装的时候下面多了进度条：只留还用得着的，不然德语里按钮会被挤下去，鼠标点空
                    if ready && self.relation == Relation::Same {
                        bullet(
                            ui,
                            &t!("将会重新写入所有程序文件，可以修复缺失或损坏的文件。"),
                        );
                    }
                    bullet(ui, &t!("原有的设置、下载的文件和日志将会保留。"));
                } else if ready && !self.place.note.is_empty() {
                    bullet(ui, &self.place.note);
                }
            }
        }
    }

    /// 最下面一排：左边的勾选框，右边两个一样大的按钮
    fn bottom(&mut self, ui: &mut Ui, action: &mut Option<SetupAction>) {
        let verb = if self.uninstall {
            t!("卸载")
        } else {
            match self.relation {
                Relation::Newer => t!("更新"),
                Relation::Same => t!("覆盖安装"),
                Relation::New | Relation::Older => t!("安装"),
            }
        };
        let blocked = !self.problem.is_empty() || self.locating;
        // (文字, 能不能点, 点了做什么)
        let buttons: Vec<(String, bool, SetupAction)> = match &self.phase {
            SetupPhase::Ready => vec![
                (verb, !blocked, SetupAction::Start),
                (t!("取消"), true, SetupAction::Close),
            ],
            SetupPhase::Running(InUse::Busy) => vec![(t!("取消"), true, SetupAction::Back)],
            SetupPhase::Running(_) => vec![
                (t!("关闭并继续"), true, SetupAction::CloseRunning),
                (t!("取消"), true, SetupAction::Back),
            ],
            SetupPhase::Working { .. } if self.uninstall => Vec::new(),
            SetupPhase::Working { cancellable, .. } => {
                vec![(t!("取消"), *cancellable, SetupAction::Cancel)]
            }
            SetupPhase::Done { .. } if self.uninstall => {
                vec![(t!("关闭"), true, SetupAction::Close)]
            }
            SetupPhase::Done { .. } => vec![
                (t!("启动"), true, SetupAction::Launch),
                (t!("关闭"), true, SetupAction::Close),
            ],
            SetupPhase::Failed { .. } => vec![
                (t!("重试"), true, SetupAction::Start),
                (t!("关闭"), true, SetupAction::Close),
            ],
        };
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            match (&self.phase, self.uninstall) {
                (SetupPhase::Ready, true) => {
                    ui.checkbox(&mut self.everything, &t!("同时删除设置、下载的文件和日志"));
                }
                (
                    SetupPhase::Ready | SetupPhase::Running(_) | SetupPhase::Working { .. },
                    false,
                ) => {
                    ui.checkbox(&mut self.launch, &t!("准备就绪后启动"));
                }
                _ => {
                    ui.label("");
                }
            }
            ui.row_gap(12.0, |ui| {
                for (i, (text, enabled, what)) in buttons.iter().enumerate() {
                    let clicked = ui.keyed(i, |ui| {
                        ui.primary(text)
                            .min_width(BUTTON)
                            .enabled(*enabled)
                            .clicked()
                    });
                    if clicked {
                        *action = Some(*what);
                    }
                }
            });
        });
    }

    /// 窗口最下面的一行提醒，对应“应用安装程序”提示来源的地方
    fn footnote(&mut self, ui: &mut Ui) {
        if self.phase != SetupPhase::Ready || (self.uninstall && !self.everything) {
            return;
        }
        ui.space(20.0);
        ui.row_gap(12.0, |ui| {
            icon(ui, '\u{E946}');
            if self.uninstall {
                ui.text(&t!("已下载的系统镜像也会删除，且无法恢复。"));
                return;
            }
            ui.row_gap(4.0, |ui| {
                ui.text(&t!("安装即表示同意"));
                if ui.link(&t!("许可证")).clicked() {
                    self.license_open = true;
                }
            });
        });
    }

    fn show_license(&mut self, ui: &mut Ui) {
        let spec = self.license_open.then(|| ModalSpec {
            title: t!("许可证"),
            parts: vec![ModalPart::Text(self.license.clone())],
            buttons: vec![ModalButton::normal(&t!("关闭"))],
        });
        if modal::show(ui, &mut self.license_dialog, spec.as_ref()).is_some() {
            self.license_open = false;
            ui.rebuild();
        }
    }
}

fn bullet(ui: &mut Ui, text: &str) {
    ui.hint(&format!("• {text}"));
}

fn same_version(a: &str, b: &str) -> bool {
    a.trim_start_matches(['v', 'V']) == b.trim_start_matches(['v', 'V'])
}

/// 右上角：平时是 Logo，失败时是红圈里一个叉
struct Badge {
    failed: bool,
    logo: EmojiView,
    rect: Rect,
}
impl Badge {
    fn new(failed: bool) -> Badge {
        Badge {
            failed,
            logo: EmojiView::new(Picture::Logo, PICTURE),
            rect: Rect::default(),
        }
    }
}
impl Control for Badge {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (PICTURE, PICTURE)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
        self.logo.set_rect(r);
    }
    fn interactive(&self) -> bool {
        false
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect).u(u64::from(self.failed));
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if !self.failed {
            self.logo.paint(cv, cx);
            return;
        }
        let (x, y) = (self.rect.x + PICTURE * 0.5, self.rect.y + PICTURE * 0.5);
        let at = cv.xf();
        let mut ink = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        ink.set_color(fluent::canvas::color(0xFFD9_4A1E));
        if let Some(disc) = PathBuilder::from_circle(x, y, 34.0) {
            cv.pm.fill_path(&disc, &ink, FillRule::Winding, at, None);
        }
        let mut cross = PathBuilder::new();
        for side in [-1.0, 1.0] {
            cross.move_to(x - 11.0 * side, y - 11.0);
            cross.line_to(x + 11.0 * side, y + 11.0);
        }
        ink.set_color(fluent::canvas::color(0xFFFF_FFFF));
        let stroke = Stroke {
            width: 6.0,
            line_cap: tiny_skia::LineCap::Round,
            ..Stroke::default()
        };
        if let Some(cross) = cross.finish() {
            cv.pm.stroke_path(&cross, &ink, &stroke, at, None);
        }
    }
}

/// 撑开中间的空白，让最下面一排始终离窗口底边那么远，拉大窗口时也一样
struct Spring {
    /// 自己的下边到窗口底边多远
    below: f32,
    height: f32,
    rect: Rect,
    /// 高度变了，要重新排一次
    moved: bool,
}
impl Default for Spring {
    fn default() -> Spring {
        Spring {
            below: BOTTOM,
            height: 60.0,
            rect: Rect::default(),
            moved: false,
        }
    }
}
impl Control for Spring {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (0.0, self.height)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn set_viewport(&mut self, view: Rect) {
        // 内容多、窗口小时放不下：不再撑开，页面可以滚动
        let height = (view.h - self.rect.y - self.below).max(0.0);
        if (height - self.height).abs() > 0.5 {
            (self.height, self.moved) = (height, true);
        }
    }
    fn animating(&self, _now: f64) -> bool {
        self.moved
    }
    fn pre_frame(&mut self, _now: f64) -> bool {
        std::mem::take(&mut self.moved)
    }
    fn interactive(&self) -> bool {
        false
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect);
    }
    fn paint(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_says_what_is_going_on() {
        let working = SetupPhase::Working {
            percent: 3,
            file: String::new(),
            cancellable: true,
        };
        let title = |uninstall, relation, phase: &SetupPhase| {
            SetupView {
                uninstall,
                relation,
                phase: phase.clone(),
                ..SetupView::default()
            }
            .title()
        };
        for (relation, text) in [
            (Relation::New, "安装 LetRecovery？"),
            (Relation::Newer, "更新 LetRecovery？"),
            // 装好以后再打开同一个安装包
            (Relation::Same, "覆盖安装 LetRecovery？"),
            (Relation::Older, "换回旧版 LetRecovery？"),
        ] {
            assert_eq!(title(false, relation, &SetupPhase::Ready), text);
        }
        assert_eq!(
            title(false, Relation::Newer, &working),
            "正在更新 LetRecovery..."
        );
        assert_eq!(
            title(false, Relation::Same, &working),
            "正在安装 LetRecovery..."
        );
        assert_eq!(
            title(true, Relation::New, &working),
            "正在卸载 LetRecovery..."
        );
        // 安装和卸载说法相同；有任务时不说“需要关闭”
        for uninstall in [false, true] {
            let text = |what| title(uninstall, Relation::Same, &SetupPhase::Running(what));
            assert_eq!(text(InUse::Idle), "需要关闭 LetRecovery");
            assert_eq!(text(InUse::Unknown), "需要关闭 LetRecovery");
            assert_eq!(text(InUse::Busy), "LetRecovery 正在执行任务");
        }
    }

    #[test]
    fn the_version_line_mentions_the_installed_one_only_when_it_differs() {
        let line = |version: &str, installed: &str, relation| {
            SetupView {
                version: version.into(),
                installed: installed.into(),
                relation,
                ..SetupView::default()
            }
            .version_line()
        };
        assert_eq!(
            line("v1.0.0.2", "1.0.0.1", Relation::Newer),
            "版本：1.0.0.2（已安装 1.0.0.1）"
        );
        assert_eq!(
            line("v1.0.0.1", "1.0.0.1", Relation::Same),
            "版本：1.0.0.1（已安装）"
        );
        assert_eq!(line("v1.0.0.1", "", Relation::New), "版本：1.0.0.1");
        // 换回旧版，装好以后
        let done = SetupView {
            version: "v1.0.0.0".into(),
            installed: "1.0.0.1".into(),
            relation: Relation::Older,
            phase: SetupPhase::Done {
                note: String::new(),
            },
            ..SetupView::default()
        };
        assert_eq!(done.version_line(), "版本：1.0.0.0");
        assert_eq!(line("", "", Relation::New), "");
    }

    #[test]
    fn versions_compare_without_their_prefix() {
        assert!(super::same_version("1.0.0.1", "v1.0.0.1"));
        assert!(!super::same_version("1.0.0.1", "v1.0.0.2"));
    }
}
