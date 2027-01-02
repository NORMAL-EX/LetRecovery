//! FluentRS 应用框架：一行一个控件的写法（即时模式），状态与动画由框架保留。
//!
//! ```ignore
//! use fluent::prelude::*;
//! #[derive(Default)] struct S { fmt: usize, name: String, inc: bool }
//! fn main() {
//!     App::new("我的工具").size(960.0, 640.0)
//!         .page("备份", '\u{E8C8}', |ui, s: &mut S| {
//!             ui.select(&mut s.fmt, &["WIM", "ESD", "GHO"]).width(160.0);
//!             ui.input(&mut s.name).placeholder(&tr!("备份名称"));
//!             ui.checkbox(&mut s.inc, &tr!("增量备份"));
//!             if ui.button(&tr!("开始")).primary().clicked() { /* ... */ }
//!         })
//!         .run(S::default());
//! }
//! ```
pub mod core;
pub mod draw;
pub mod root;
pub mod ui;
pub mod widgets;
pub mod select;
/// 带下拉列表的输入框（`Ui::combo`）
pub mod combo;
pub mod table;
pub mod steps;
pub mod tabs;
/// 选择夹（`Ui::tab_view`）
pub mod tab_view;
pub mod misc;
pub mod compose;
pub mod headless;
pub mod title_bar;
/// 自定义控件入口（`Ui::custom`）
pub mod custom;
/// 多窗口（`Ui::window`）
pub mod window;
/// 折叠卡片（`Ui::expander`）
pub mod expander;
/// 弹出菜单（MenuFlyout）
pub mod flyout;
/// 按钮一族与面包屑（ToggleButton / DropDownButton / SplitButton / BreadcrumbBar）
pub mod buttons;
pub(crate) mod guard;
#[cfg(windows)]
pub mod win;

use crate::geom::Rect;
use std::cell::Cell;

pub use self::core::{Align, Col, Id};
pub use self::root::{Root, ThemeMode};
pub use self::ui::{DialogButton, Resp, Ui};
pub use self::window::WindowCfg;
pub use self::table::{Column, TableState};
pub use self::steps::StepStatus;
pub use self::misc::{Severity, TagKind};
pub use self::tab_view::TabItem;

/// 浮层描述（由控件给出，页面坐标；合成器单独成层）
#[derive(Clone, Copy, Debug)]
pub struct LayerSpec {
    /// 层画布覆盖范围（页面坐标）
    pub rect: Rect,
    /// 面板矩形：阴影、亚克力背景、圆角都按它
    pub panel: Rect,
    pub radius: f32,
    /// 内容指纹：变化时才重画层画布
    pub key: u64,
    /// 当前可见区域（动画中变化）
    pub clip: Rect,
    pub opacity: f32,
    pub dx: f32,
    pub dy: f32,
    /// 阴影高度（Translation Z；0 = 无阴影）
    pub shadow: f32,
    /// 面板底为亚克力（模糊背后内容）；否则控件自己画背景
    pub acrylic: bool,
    /// 打开期间独占指针输入（点外面由控件自己关闭）
    pub modal: bool,
    pub animating: bool,
}

thread_local! { static TOUCH: Cell<bool> = const { Cell::new(false) }; }
/// 当前这次指针输入来自触屏（控件可据此加大命中区域、不显示悬停）
pub fn touch_input() -> bool { TOUCH.with(|t| t.get()) }
pub(crate) fn set_touch_input(on: bool) { TOUCH.with(|t| t.set(on)); }
thread_local! { static MODS: Cell<(bool, bool)> = const { Cell::new((false, false)) }; }
/// 当前指针事件时 Ctrl / Shift 是否按着（平台层在每条输入消息时更新）
pub fn win_mods() -> (bool, bool) { MODS.with(|m| m.get()) }
pub fn set_mods(ctrl: bool, shift: bool) { MODS.with(|m| m.set((ctrl, shift))); }

/// 页面定义（标题写原文，显示时自动翻译）
pub struct PageDef { pub title: String, pub icon: Option<char> }

pub type PageFn<S> = Box<dyn FnMut(&mut Ui, &mut S)>;

/// 应用：窗口 + （可选）左侧导航 + 页面
pub struct App<S> {
    pub title: String,
    pub size: (f32, f32),
    min: Option<(f32, f32)>,
    pub theme: ThemeMode,
    pub mica: bool,
    title_bar: TitleBarCfg,
    pages: Vec<(PageDef, PageFn<S>)>,
    footer: Vec<(PageDef, PageFn<S>)>,
}
impl<S: 'static> App<S> {
    pub fn new(title: &str) -> App<S> { App { title: title.to_string(), size: (1100.0, 720.0), min: None, theme: ThemeMode::System, mica: true, title_bar: None, pages: Vec::new(), footer: Vec::new() } }
    /// 初始窗口大小（DIP）
    pub fn size(mut self, w: f32, h: f32) -> Self { self.size = (w, h); self }
    /// 最小能拖到多小（DIP）：页面在这个大小下还排得开。屏幕比它还小时以屏幕为准
    pub fn min_size(mut self, w: f32, h: f32) -> Self { self.min = Some((w, h)); self }
    pub fn theme(mut self, t: ThemeMode) -> Self { self.theme = t; self }
    /// Win11 云母背景（系统不支持时自动退回纯色）
    pub fn mica(mut self, on: bool) -> Self { self.mica = on; self }
    /// 自绘标题栏：高度（DIP，WinUI 的高标题栏是 48）与图标；没有图标时也不写标题。Windows 10 以上、有 DWM 时才用，否则仍是系统标题栏。
    /// `size()` 是标题栏下面内容的大小
    pub fn title_bar(mut self, bar: TitleBarCfg) -> Self { self.title_bar = bar; self }
    /// 添加一页（出现在左侧导航）。icon 为 Segoe Fluent Icons 码位，'\0' 表示无图标
    pub fn page(mut self, title: &str, icon: char, f: impl FnMut(&mut Ui, &mut S) + 'static) -> Self {
        self.pages.push((PageDef { title: title.to_string(), icon: if icon == '\0' { None } else { Some(icon) } }, Box::new(f))); self
    }
    /// 添加一页到导航底部（如“设置”）
    pub fn footer_page(mut self, title: &str, icon: char, f: impl FnMut(&mut Ui, &mut S) + 'static) -> Self {
        self.footer.push((PageDef { title: title.to_string(), icon: if icon == '\0' { None } else { Some(icon) } }, Box::new(f))); self
    }
    /// 拆成平台层需要的东西：页面列表 + 统一的构建函数
    pub fn into_parts(self, mut state: S) -> (AppCfg, Box<dyn FnMut(&mut Ui, usize)>) {
        let cfg = AppCfg { title: self.title, size: self.size, min: self.min, fit: None, theme: self.theme, mica: self.mica, title_bar: self.title_bar,
            pages: self.pages.iter().map(|(d, _)| PageDef { title: d.title.clone(), icon: d.icon }).collect(),
            footer: self.footer.iter().map(|(d, _)| PageDef { title: d.title.clone(), icon: d.icon }).collect(), nav: true };
        let mut fns: Vec<PageFn<S>> = self.pages.into_iter().map(|(_, f)| f).chain(self.footer.into_iter().map(|(_, f)| f)).collect();
        (cfg, Box::new(move |ui: &mut Ui, page: usize| { if let Some(f) = fns.get_mut(page) { f(ui, &mut state); } }))
    }
    /// 运行（阻塞到窗口关闭）。返回进程退出码。
    pub fn run(self, state: S) -> i32 {
        let (cfg, build) = self.into_parts(state);
        run_parts(cfg, build)
    }
}
/// 自绘标题栏：高度（DIP）与图标（不给就连标题也不写，左边留空）；None = 系统标题栏
pub type TitleBarCfg = Option<(f32, Option<title_bar::IconFn>)>;
/// 平台无关的应用配置
pub struct AppCfg { pub title: String, pub size: (f32, f32), /// 最小能拖到多小（DIP，标题栏以下的内容）；None = 480×360
    pub min: Option<(f32, f32)>, /// 大小固定、高度跟着内容走的窗口：最多多高
    pub fit: Option<f32>, pub theme: ThemeMode, pub mica: bool, pub title_bar: TitleBarCfg, pub pages: Vec<PageDef>, pub footer: Vec<PageDef>, pub nav: bool }

/// 单页应用（没有导航栏）：`fluent::app::run("标题", (800.0, 600.0), move |ui| { ... })`
pub fn run(title: &str, size: (f32, f32), f: impl FnMut(&mut Ui) + 'static) -> i32 { run_with_title_bar(title, size, None, f) }
/// 同 `run`，可以指定自绘标题栏（见 `App::title_bar`）。单页窗口的内容是按 `size` 排的，只能拖大，不能拖得更小
pub fn run_with_title_bar(title: &str, size: (f32, f32), title_bar: TitleBarCfg, mut f: impl FnMut(&mut Ui) + 'static) -> i32 {
    let cfg = AppCfg { title: title.to_string(), size, min: Some(size), fit: None, theme: ThemeMode::System, mica: true, title_bar, pages: vec![PageDef { title: title.to_string(), icon: None }], footer: Vec::new(), nav: false };
    run_parts(cfg, Box::new(move |ui: &mut Ui, _| f(ui)))
}
/// 只有几行字和按钮的小窗口：大小固定，高度跟着内容走，最多 `most`（LetRecovery 补丁 0009）
pub fn run_fit(title: &str, width: f32, most: f32, mut f: impl FnMut(&mut Ui) + 'static) -> i32 {
    let cfg = AppCfg { title: title.to_string(), size: (width, most.min(240.0)), min: None, fit: Some(most), theme: ThemeMode::System, mica: true, title_bar: None, pages: vec![PageDef { title: title.to_string(), icon: None }], footer: Vec::new(), nav: false };
    run_parts(cfg, Box::new(move |ui: &mut Ui, _| f(ui)))
}
pub fn run_parts(cfg: AppCfg, build: Box<dyn FnMut(&mut Ui, usize)>) -> i32 {
    #[cfg(windows)]
    { win::run(cfg, build) }
    #[cfg(not(windows))]
    { headless::run_offscreen(cfg, build) }
}

/// 后台线程通知界面刷新（例如下载进度更新后）：`let p = ui.proxy(); std::thread::spawn(move || { ...; p.refresh(); });`
#[derive(Clone)]
pub struct Proxy { pub(crate) hwnd: isize, pub(crate) flag: std::sync::Arc<std::sync::atomic::AtomicBool>, pub(crate) raise: std::sync::Arc<std::sync::atomic::AtomicBool> }
impl Proxy {
    /// 主窗口句柄（Win32 HWND，按 isize 给出），用于 IFileDialog 的 owner、任务栏进度（ITaskbarList3）等。
    /// 窗口创建后、第一次构建前就已可用；无头测试里为 0。
    pub fn hwnd(&self) -> isize { self.hwnd }
    pub fn refresh(&self) {
        self.flag.store(true, std::sync::atomic::Ordering::Release);
        #[cfg(windows)]
        win::wake(self.hwnd);
    }
    /// 把主窗口提到最前面：藏着的显示出来，最小化的还原。窗口最小化时应用不构建，所以不走 Ui，直接通知主循环。
    /// 别的程序正在前台、又没有把前台权限给过来时，系统只闪任务栏按钮（LetRecovery 补丁 0009）
    pub fn raise_window(&self) {
        self.raise.store(true, std::sync::atomic::Ordering::Release);
        self.refresh();
    }
}

pub mod prelude {
    pub use super::{App, DialogButton, Proxy, Resp, Ui, ThemeMode, Column, TableState, StepStatus, Severity, TagKind, Align, Col, WindowCfg};
    pub use super::flyout::MenuItem;
    pub use crate::tr;
}
