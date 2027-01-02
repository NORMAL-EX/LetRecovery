//! 构建界面的入口 `Ui`：一行一个控件。值用 `&mut` 绑定到应用自己的状态；返回的 `Resp` 可链式设置宽度、提示等，
//! 并查询这次构建前发生的事件（`clicked()` / `changed()`）。
//!
//! 控件身份按“所在容器 + 源码调用位置 + 同位置第几次调用”自动生成，条件显示的控件不会串号；
//! 循环里生成的列表项若会增删重排，用 `ui.keyed(key, |ui| ...)` 给每项一个稳定的键。
use super::core::{hash_str, mix, Align, Col, Cont, Core, Deco, Ev, Id, Kind, Lp, Panel};
use super::widgets::*;
use super::{Proxy, ThemeMode};
use crate::ext::Control;
use crate::ui::Ctx;
use std::marker::PhantomData;

/// 构建期间向框架提出的请求（构建结束后统一处理）
#[derive(Default)]
pub struct Requests {
    pub toasts: Vec<(String, String, super::misc::Severity, f64)>,
    pub theme: Option<ThemeMode>,
    pub page: Option<usize>,
    pub refresh_after: Option<f64>,
    pub dialog: Option<(Id, String, String, String, String, String, u8)>,
    /// ui.dialog_with：(对话框, 自定义内容根节点, 三个按钮是否可用, 三个按钮点了是否保持打开)
    pub dialog_body: Option<(Id, Id, [bool; 3], [bool; 3])>,
    /// 显示中的对话框：标题 / 内容 / 按钮文字（ui.dialog / dialog_with 每次构建都带上，变了就更新）
    pub dialog_update: Option<(Id, String, String, String, String, String, u8)>,
    /// 当前页接管导航栏的返回按钮（ui.page_back）：Some(按钮是否可用)
    pub page_back: Option<bool>,
    /// 隐藏的页面（ui.set_hidden_pages）
    pub hidden_pages: Option<Vec<usize>>,
    /// 锁住导航（ui.set_nav_locked）
    pub nav_locked: Option<bool>,
    /// 改主窗口客户区大小（ui.set_window_size）
    pub window_size: Option<(f32, f32)>,
    /// 页眉面包屑（ui.page_breadcrumb）：每次构建重设
    pub breadcrumb: Option<Vec<String>>,
    pub close_dialog: Option<Id>,
    pub title: Option<String>,
    pub quit: bool,
    /// 允许 / 禁止用户关窗（ui.set_closable）
    pub closable: Option<bool>,
    /// 关主窗口时只是藏起来（ui.set_close_hides）
    pub close_hides: Option<bool>,
    /// 这一页的页面标题：Some(Some(文字)) 改标题，Some(None) 不显示（ui.set_page_title / hide_page_title）
    pub page_title: Option<Option<String>>,
    /// 显示 / 隐藏主窗口（ui.set_window_visible）
    pub window_visible: Option<bool>,
    /// 关闭当前子窗口（在 ui.window 的内容里调用 ui.close_window）
    pub close_window: bool,
    /// 本次构建里处理了事件（点击 / 改值 / 对话框结果）、发了通知或显式要求：同一帧内再构建一次，
    /// 让“事件处理里改了状态，而受影响的控件在前面已经生成”的情况立即反映出来
    pub again: bool,
}
/// 构建时可读的框架状态
#[derive(Clone)]
pub struct Snapshot {
    pub hover: Option<Id>, pub focus: Option<Id>, pub page: usize, pub dark: bool, pub now: f64,
    pub proxy: Option<Proxy>, pub dialog: Option<Id>, pub dialog_result: Option<(Id, u8)>, pub theme_mode: ThemeMode,
    /// 当前页接管了返回（ui.page_back）且用户点了返回：这次构建交给 page_back
    pub back: bool,
    /// 用户点了页眉面包屑的第几级
    pub crumb: Option<usize>,
    /// 主窗口显示着（ui.window_visible）
    pub visible: bool,
}

pub struct Ui<'a> {
    pub(crate) core: &'a mut Core,
    pub cx: &'a Ctx<'a>,
    pub(crate) cont: Id,
    pub(crate) seed: u64,
    pub(crate) enabled: bool,
    pub(crate) reqs: &'a mut Requests,
    pub(crate) snap: &'a Snapshot,
    pub(crate) dialog_taken: bool,
    pub(crate) back_taken: bool,
    pub(crate) crumb_taken: bool,
    /// 主窗口构建时：子窗口表（ui.window）；子窗口自己的构建里为 None
    pub(crate) kids: Option<&'a mut super::window::Kids>,
}

/// 对话框按钮（`ui.dialog_with`）：文字（空串 = 没有这个按钮，自动翻译不在这里做）+ 是否可用
#[derive(Clone, Copy, Debug)]
pub struct DialogButton<'s> { pub text: &'s str, pub enabled: bool, pub keep_open: bool, pub plain: bool }
impl<'s> DialogButton<'s> {
    /// 点这个按钮不关闭对话框（ContentDialog 的 ButtonClick 里 args.Cancel = true）：结果照常返回，`open` 保持为 true，
    /// 应用据此换成下一步的标题、内容与按钮（多步骤的对话框不用关了再开）。Esc 等同于关闭按钮
    pub fn keep_open(mut self) -> Self { self.keep_open = true; self }
    /// 不当默认按钮：内容里已经有一个主要操作时，唯一的“关闭”不该也是强调色（LetRecovery 补丁 0007）
    pub fn plain(mut self) -> Self { self.plain = true; self }
}
impl<'s> From<&'s str> for DialogButton<'s> { fn from(t: &'s str) -> Self { DialogButton { text: t, enabled: true, keep_open: false, plain: false } } }
impl<'s> From<&'s String> for DialogButton<'s> { fn from(t: &'s String) -> Self { DialogButton { text: t.as_str(), enabled: true, keep_open: false, plain: false } } }
impl<'s> From<(&'s str, bool)> for DialogButton<'s> { fn from((t, e): (&'s str, bool)) -> Self { DialogButton { text: t, enabled: e, keep_open: false, plain: false } } }
impl<'s> From<(&'s String, bool)> for DialogButton<'s> { fn from((t, e): (&'s String, bool)) -> Self { DialogButton { text: t.as_str(), enabled: e, keep_open: false, plain: false } } }

/// 控件的返回值：链式设置布局 / 提示，查询事件
pub struct Resp<'u, 'a, T> { pub(crate) ui: &'u mut Ui<'a>, pub id: Id, pub(crate) ev: Ev, _t: PhantomData<T> }
impl<'u, 'a, T: 'static> Resp<'u, 'a, T> {
    pub(crate) fn new(ui: &'u mut Ui<'a>, id: Id, ev: Ev) -> Self { Resp { ui, id, ev, _t: PhantomData } }
    fn lp(self, f: impl FnOnce(&mut Lp)) -> Self { if let Some(n) = self.ui.core.get_mut(self.id) { f(&mut n.lp); } self }
    /// 这次构建前被点击过（按钮、链接、卡片…）
    pub fn clicked(&self) -> bool { self.ev.clicked }
    /// 值被用户改动过（复选框、输入框、下拉…；值已写回你绑定的变量）
    pub fn changed(&self) -> bool { self.ev.changed }
    /// 双击 / 回车确认（表格行、输入框回车）
    pub fn activated(&self) -> bool { self.ev.activated }
    /// 指针正停在上面
    pub fn hovered(&self) -> bool { self.ui.snap.hover == Some(self.id) }
    /// 有键盘焦点
    pub fn focused(&self) -> bool { self.ui.snap.focus == Some(self.id) }
    /// 固定宽度（DIP）
    pub fn width(self, w: f32) -> Self { self.lp(|l| l.w = Some(w)) }
    pub fn height(self, h: f32) -> Self { self.lp(|l| l.h = Some(h)) }
    /// 窗口里还有空余时长高，最高 `most`；不够时至少是前面 `height` 给的那么高。一页只有第一个标了它的起作用
    pub fn stretch(self, most: f32) -> Self { self.lp(|l| l.stretch = Some((l.h.unwrap_or(0.0), most))) }
    pub fn min_width(self, w: f32) -> Self { self.lp(|l| l.min_w = w) }
    pub fn max_width(self, w: f32) -> Self { self.lp(|l| l.max_w = w) }
    /// 占满所在列的宽度 / 在行里分剩余宽度
    pub fn fill(self) -> Self { self.lp(|l| l.fill = true) }
    /// 在行里按权重分剩余宽度
    pub fn grow(self, g: f32) -> Self { self.lp(|l| l.grow = g) }
    pub fn align(self, a: Align) -> Self { self.lp(|l| l.align = Some(a)) }
    /// 外边距（左、上、右、下）
    pub fn margin(self, m: [f32; 4]) -> Self { self.lp(|l| l.margin = m) }
    /// 悬停提示（自动翻译）
    pub fn tooltip(self, text: &str) -> Self { let t = crate::i18n::tr(text); if let Some(n) = self.ui.core.get_mut(self.id) { n.tip = if t.is_empty() { None } else { Some(t) }; } self }
    /// 启用 / 禁用
    pub fn enabled(self, on: bool) -> Self { let on = on && self.ui.enabled; if let Some(n) = self.ui.core.get_mut(self.id) { n.enabled = on; if n.w.is_enabled() != on { n.w.set_enabled(on); } } self }
    pub(crate) fn w(&mut self) -> Option<&mut T> { self.ui.core.get_mut(self.id).and_then(|n| n.w.as_any_mut().downcast_mut::<T>()) }
    pub fn id(&self) -> Id { self.id }
}

impl<'a> Ui<'a> {
    pub(crate) fn new(core: &'a mut Core, cx: &'a Ctx<'a>, root: Id, reqs: &'a mut Requests, snap: &'a Snapshot, kids: Option<&'a mut super::window::Kids>) -> Ui<'a> {
        Ui { core, cx, cont: root, seed: root.0, enabled: true, reqs, snap, dialog_taken: false, back_taken: false, crumb_taken: false, kids }
    }
    #[track_caller]
    pub(crate) fn next_id(&mut self) -> Id {
        let loc = std::panic::Location::caller();
        let site = mix(mix(self.seed, hash_str(loc.file())), ((loc.line() as u64) << 32) | loc.column() as u64);
        let n = self.core.counters.entry(site).or_insert(0);
        let k = *n;
        *n += 1;
        let mut id = Id(mix(site, k as u64));
        let g = self.core.gen;
        while self.core.nodes.get(&id).map(|n| n.gen == g).unwrap_or(false) { id = Id(mix(id.0, 0x5555)); }
        id
    }
    /// 取得 / 创建类型为 T 的控件节点，返回 (控件, 本轮事件, 是否新建)
    pub(crate) fn widget<T: Control + 'static>(&mut self, id: Id, make: impl FnOnce() -> T) -> (&mut T, Ev, bool) {
        let mut mk = Some(make);
        let mut f = || -> Box<dyn Control> { Box::new((mk.take().expect("make once"))()) };
        let (n, fresh) = self.core.ensure(id, self.cont, &mut f, &|c| c.as_any().is::<T>());
        let mut ev = std::mem::take(&mut n.ev);
        if n.w.take_changed() { ev.changed = true; }
        if ev.changed || ev.clicked || ev.activated || ev.right_click { self.reqs.again = true; }
        n.enabled = self.enabled;
        if n.w.is_enabled() != self.enabled { n.w.set_enabled(self.enabled); }
        let w = n.w.as_any_mut().downcast_mut::<T>().expect("widget type");
        (w, ev, fresh)
    }
    /// 当前时刻（秒）
    pub fn now(&self) -> f64 { self.cx.now }
    /// 深色主题
    pub fn is_dark(&self) -> bool { self.snap.dark }
    /// 当前页序号
    pub fn page_index(&self) -> usize { self.snap.page }
    pub fn theme_mode(&self) -> ThemeMode { self.snap.theme_mode }
    /// 切换主题（跟随系统 / 浅色 / 深色）
    pub fn set_theme(&mut self, t: ThemeMode) { self.reqs.theme = Some(t); }
    /// 跳到第 n 页
    pub fn navigate(&mut self, page: usize) { self.reqs.page = Some(page); }
    /// seconds 秒后再构建一次（倒计时、轮询状态等）
    pub fn refresh_after(&mut self, seconds: f64) { let t = self.cx.now + seconds.max(0.0); self.reqs.refresh_after = Some(self.reqs.refresh_after.map(|o: f64| o.min(t)).unwrap_or(t)); }
    /// 给后台线程用的刷新句柄
    pub fn proxy(&self) -> Proxy { self.snap.proxy.clone().unwrap_or_else(|| Proxy { hwnd: 0, flag: Default::default(), raise: Default::default() }) }
    pub fn set_title(&mut self, t: &str) { self.reqs.title = Some(t.to_string()); }
    pub fn quit(&mut self) { self.reqs.quit = true; }
    /// 改这一页的页面标题（导航栏右侧的大标题，默认是页面名；自动翻译）。每次构建都要调用，不调用就恢复默认
    pub fn set_page_title(&mut self, t: &str) { self.reqs.page_title = Some(Some(crate::i18n::tr(t))); }
    /// 这一页不显示页面标题（页面内容上移到标题的位置；NavigationView Header 为空时折叠标题行）。每次构建都要调用
    pub fn hide_page_title(&mut self) { self.reqs.page_title = Some(None); }
    /// 允许 / 禁止用户关闭窗口（默认允许）。禁止时标题栏关闭按钮与系统菜单“关闭”置灰，Alt+F4、系统菜单“关闭”、
    /// 任务栏缩略图关闭与外部发来的 WM_CLOSE 都被忽略；`ui.quit()` 不受影响。状态一直保持到下次调用，可每次构建都调用。
    pub fn set_closable(&mut self, on: bool) { self.reqs.closable = Some(on); }
    /// 把主窗口改成这个大小（DIP；窗口中心不动，最大化时不改）。只在需要改的那次构建调用
    pub fn set_window_size(&mut self, w: f32, h: f32) { self.reqs.window_size = Some((w, h)); }
    /// 隐藏一些页面（下标：`page` 在前、`footer_page` 在后，与 `navigate` 相同）：导航栏不显示、不能切过去，导航历史里也去掉；
    /// 当前页被隐藏时回到第一个可见的页。状态保持到下次调用，可以每次构建都调用（例如按使用模式精简界面）
    pub fn set_hidden_pages(&mut self, pages: &[usize]) { self.reqs.hidden_pages = Some(pages.to_vec()); }
    /// 锁住导航（LetRecovery）：除当前页外的导航项与返回按钮都不可用（正在执行操作时不能切页）；窗格开合仍可用。
    /// 状态保持到下次调用，可以每次构建都调用。锁着时应用自己切了页，新的当前页保持可用
    pub fn set_nav_locked(&mut self, on: bool) { self.reqs.nav_locked = Some(on); }
    /// 页眉显示面包屑（WinUI BreadcrumbBar，Win11 设置的页眉写法）：`items` 从第一级到当前页，最后一级是当前页（不可点），
    /// 位置、字号与页面标题相同。用户点了前面某一级时这次构建返回它的序号。进入 / 返回一级时有过渡动画。
    /// 每次构建都要调用（文字自动翻译），不调用就恢复为页面标题
    pub fn page_breadcrumb(&mut self, items: &[String]) -> Option<usize> {
        self.reqs.breadcrumb = Some(items.iter().map(|t| crate::i18n::tr(t)).collect());
        match self.snap.crumb { Some(i) if i + 1 < items.len() && !self.crumb_taken => { self.crumb_taken = true; self.reqs.again = true; Some(i) } _ => None }
    }
    /// 这一页有自己的“返回”（例如从详情回到列表）：调用后导航栏的返回按钮由页面接管——`enabled` 决定按钮是否可用，
    /// 用户点返回时这次构建返回 true（不切页、不动导航历史），由页面自己回到上一级。每次构建都要调用；
    /// 不调用时返回按钮照常按导航历史回到上一页（NavigationView 的 IsBackEnabled / BackRequested 交给应用处理）。
    pub fn page_back(&mut self, enabled: bool) -> bool {
        self.reqs.page_back = Some(enabled);
        if enabled && self.snap.back && !self.back_taken { self.back_taken = true; self.reqs.again = true; return true; }
        false
    }

    // ── 容器 ─────────────────────────────────────────
    #[track_caller]
    pub(super) fn container<R>(&mut self, cont: Cont, deco: Deco, lp: Option<Lp>, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let id = self.next_id();
        let d2 = deco.clone();
        let mut mk = Some(move || Panel::new(d2));
        let mut fm = || -> Box<dyn Control> { Box::new((mk.take().expect("once"))()) };
        let (n, _) = self.core.ensure(id, self.cont, &mut fm, &|c| c.as_any().is::<Panel>());
        if n.cont.as_ref() != Some(&cont) { n.cont = Some(cont); }
        if let Some(lp) = lp { n.lp = lp; }
        if let Some(p) = n.w.as_any_mut().downcast_mut::<Panel>() { if p.deco != deco { p.deco = deco; } }
        let saved = (self.cont, self.seed);
        self.cont = id; self.seed = id.0;
        let r = f(self);
        self.cont = saved.0; self.seed = saved.1;
        r
    }
    /// 横排（子项竖直居中，间距 8）
    #[track_caller]
    pub fn row<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.container(Cont::row(8.0), Deco::None, None, f) }
    /// 横排，指定间距
    #[track_caller]
    pub fn row_gap<R>(&mut self, gap: f32, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.container(Cont::row(gap), Deco::None, None, f) }
    /// 横排，子项顶端对齐（默认是垂直居中）：左边一段多行说明、右边一个按钮这类排法
    #[track_caller]
    pub fn row_top<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::row(8.0); c.align = Align::Start; self.container(c, Deco::None, None, f) }
    /// 自动换行的横排（标签、按钮组）
    #[track_caller]
    pub fn wrap<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::row(8.0); c.kind = Kind::Row { wrap: true }; self.container(c, Deco::None, None, f) }
    /// 靠右的横排（对话框按钮条、工具栏右侧）
    #[track_caller]
    pub fn right<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::row(8.0); c.justify = Align::End; self.container(c, Deco::None, Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 居中的横排
    #[track_caller]
    pub fn center<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::row(8.0); c.justify = Align::Center; self.container(c, Deco::None, Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 竖排（间距 8）
    #[track_caller]
    pub fn column<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.container(Cont::column(8.0), Deco::None, None, f) }
    #[track_caller]
    pub fn column_gap<R>(&mut self, gap: f32, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.container(Cont::column(gap), Deco::None, None, f) }
    /// 网格：`ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| { ... })`，子项按行依次填入
    #[track_caller]
    pub fn grid<R>(&mut self, cols: &[Col], f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let c = Cont { kind: Kind::Grid(cols.to_vec()), gap: 12.0, row_gap: 8.0, pad: [0.0; 4], align: Align::Center, justify: Align::Start };
        self.container(c, Deco::None, Some(Lp { fill: true, ..Lp::default() }), f)
    }
    /// 同 `grid`，但每行里的子项顶端对齐（默认是在行内垂直居中）。单个子项也可以用 `.align(Align::Start)`
    #[track_caller]
    pub fn grid_top<R>(&mut self, cols: &[Col], f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.grid_gap(12.0, cols, f) }
    /// 同 `grid_top`，列间距自己定：图标紧挨着会换行的文字时用（LetRecovery 补丁 0007）
    #[track_caller]
    pub fn grid_gap<R>(&mut self, gap: f32, cols: &[Col], f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let c = Cont { kind: Kind::Grid(cols.to_vec()), gap, row_gap: 8.0, pad: [0.0; 4], align: Align::Start, justify: Align::Start };
        self.container(c, Deco::None, Some(Lp { fill: true, ..Lp::default() }), f)
    }
    /// 一格一张的卡片：宽度平分，一行放几张看有多宽（每张至少 `min`，最多 `most` 张），同一行的拉到一样高
    #[track_caller]
    pub fn tiles<R>(&mut self, min: f32, most: usize, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let c = Cont { kind: Kind::Tiles { min, most }, gap: 12.0, row_gap: 8.0, pad: [0.0; 4], align: Align::Stretch, justify: Align::Start };
        self.container(c, Deco::None, Some(Lp { fill: true, ..Lp::default() }), f)
    }
    /// 同 `card`，被 `tiles` 拉高时最后一项（一排按钮）贴着底边，并排的几张对得齐
    #[track_caller]
    pub fn card_bottom<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::column(12.0); c.justify = Align::End; self.container(c, Deco::Card, Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 同 `card`，里面只放一项（例如一行图标、说明和按钮）；被 `tiles` 拉高时这一项放在正中
    #[track_caller]
    pub fn card_middle<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let mut c = Cont::column(12.0); c.justify = Align::Center; self.container(c, Deco::Card, Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 卡片（圆角 8、内边距 16，占满宽度）
    #[track_caller]
    pub fn card<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { self.container(Cont::column(12.0), Deco::Card, Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 带小标题的分组（自动翻译标题）
    #[track_caller]
    pub fn group<R>(&mut self, title: &str, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let t = crate::i18n::tr(title); self.container(Cont::column(8.0), Deco::Group(t), Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 带大标题的段落（自动翻译标题）
    #[track_caller]
    pub fn section<R>(&mut self, title: &str, f: impl FnOnce(&mut Ui<'a>) -> R) -> R { let t = crate::i18n::tr(title); self.container(Cont::column(12.0), Deco::Section(t), Some(Lp { fill: true, ..Lp::default() }), f) }
    /// 给一段控件一个稳定的键（列表项增删重排时保持各自的状态）
    pub fn keyed<R>(&mut self, key: impl std::hash::Hash, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        use std::hash::Hasher;
        let mut h = crate::text::Fx::default();
        key.hash(&mut h);
        let saved = self.seed;
        self.seed = mix(self.seed, h.finish() ^ 0x4B45_5945);
        let r = f(self);
        self.seed = saved;
        r
    }
    /// 一段控件整体启用 / 禁用
    pub fn enabled<R>(&mut self, on: bool, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let saved = self.enabled;
        self.enabled = saved && on;
        let r = f(self);
        self.enabled = saved;
        r
    }

    // ── 文字 ─────────────────────────────────────────
    #[track_caller]
    fn text_impl(&mut self, s: &str, st: TextStyle, color: Option<u32>, brush: &'static str, wrap: bool) -> Resp<'_, 'a, TextW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || TextW::new(s, st));
        w.set(s, st);
        w.color = color; w.brush = brush; w.wrap = wrap;
        Resp::new(self, id, ev)
    }
    /// 页内大标题（28）
    #[track_caller]
    pub fn title(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Title, None, "TextFillColorPrimaryBrush", true) }
    /// 副标题（20）
    #[track_caller]
    pub fn subtitle(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Subtitle, None, "TextFillColorPrimaryBrush", true) }
    /// 正文（14，自动换行）
    #[track_caller]
    pub fn text(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Body, None, "TextFillColorPrimaryBrush", true) }
    /// 加粗正文
    #[track_caller]
    pub fn strong(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::BodyStrong, None, "TextFillColorPrimaryBrush", true) }
    /// 次要说明文字（灰色）
    #[track_caller]
    pub fn hint(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Body, None, "TextFillColorSecondaryBrush", true) }
    /// 小字（12，灰色）
    #[track_caller]
    pub fn caption(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Caption, None, "TextFillColorSecondaryBrush", true) }
    /// 不换行的标签（放在行里配合输入控件）
    #[track_caller]
    pub fn label(&mut self, s: &str) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Body, None, "TextFillColorPrimaryBrush", false) }
    /// 指定颜色（0xAARRGGBB）的文字
    #[track_caller]
    pub fn colored(&mut self, s: &str, argb: u32) -> Resp<'_, 'a, TextW> { self.text_impl(s, TextStyle::Body, Some(argb), "TextFillColorPrimaryBrush", true) }
    /// 空白
    #[track_caller]
    pub fn space(&mut self, h: f32) {
        let id = self.next_id();
        let (w, _, _) = self.widget(id, || Space { rect: Default::default(), w: 0.0, h });
        w.h = h; w.w = 0.0;
    }
    /// 水平分隔线
    #[track_caller]
    pub fn separator(&mut self) { let id = self.next_id(); self.widget(id, || Sep { rect: Default::default(), vertical: false }); if let Some(n) = self.core.get_mut(id) { n.lp.fill = true; } }
    /// 竖直分隔线（放在行里）
    #[track_caller]
    pub fn vseparator(&mut self) { let id = self.next_id(); self.widget(id, || Sep { rect: Default::default(), vertical: true }); }

    // ── 按钮 ─────────────────────────────────────────
    #[track_caller]
    pub fn button(&mut self, text: &str) -> Resp<'_, 'a, ButtonW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || ButtonW::new(text));
        w.set_text(text);
        w.set_kind(BtnKind::Standard);
        Resp::new(self, id, ev)
    }
    /// 图标按钮（内容为 FontIcon：Segoe Fluent Icons 码位，16 DIP）。Win11 取系统字形，Win7 / 8.1 / PE 用随包矢量（码位需在 ext_b/icons.manifest 登记）。
    /// 不要用 emoji / 符号文字（◀ ▶ ✓ …）代替图标：Windows 的字体回退会把它们画成彩色 emoji。
    #[track_caller]
    pub fn icon_button(&mut self, glyph: char) -> Resp<'_, 'a, ButtonW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || ButtonW::new(""));
        w.set_text("");
        w.set_kind(BtnKind::Standard);
        if w.b.glyph != Some((glyph, 16.0)) { w.b.glyph = Some((glyph, 16.0)); }
        Resp::new(self, id, ev)
    }
    /// 主按钮（强调色）
    #[track_caller]
    pub fn primary(&mut self, text: &str) -> Resp<'_, 'a, ButtonW> { let id = self.next_id(); let (w, ev, _) = self.widget(id, || ButtonW::new(text)); w.set_text(text); w.set_kind(BtnKind::Primary); Resp::new(self, id, ev) }
    /// 红色的主按钮：会删掉东西的操作（卸载、删除）
    #[track_caller]
    pub fn danger(&mut self, text: &str) -> Resp<'_, 'a, ButtonW> { let id = self.next_id(); let (w, ev, _) = self.widget(id, || ButtonW::new(text)); w.set_text(text); w.set_kind(BtnKind::Danger); Resp::new(self, id, ev) }
    /// 超链接样式按钮
    #[track_caller]
    pub fn link(&mut self, text: &str) -> Resp<'_, 'a, LinkW> { let id = self.next_id(); let (w, ev, _) = self.widget(id, || LinkW::new(text)); if w.text != text { w.text = text.into(); } Resp::new(self, id, ev) }

    // ── 选择类 ───────────────────────────────────────
    #[track_caller]
    pub fn checkbox(&mut self, value: &mut bool, text: &str) -> Resp<'_, 'a, CheckW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || CheckW::new(text, Some(*value), false));
        w.set_text(text);
        if ev.changed { *value = w.c.checked == Some(true); } else if w.c.checked != Some(*value) { w.c.checked = Some(*value); }
        Resp::new(self, id, ev)
    }
    /// 三态复选框（None = 不确定）
    #[track_caller]
    pub fn checkbox3(&mut self, value: &mut Option<bool>, text: &str) -> Resp<'_, 'a, CheckW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || CheckW::new(text, *value, true));
        w.set_text(text);
        if ev.changed { *value = w.c.checked; } else if w.c.checked != *value { w.c.checked = *value; }
        Resp::new(self, id, ev)
    }
    /// 开关；header 为空串时不显示标题
    #[track_caller]
    pub fn toggle(&mut self, value: &mut bool, header: &str) -> Resp<'_, 'a, Track<crate::toggle::ToggleSwitch>> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || Track::new(crate::toggle::ToggleSwitch::new(if header.is_empty() { None } else { Some(header) }, *value), |t| t.on as u64, true));
        let h = if header.is_empty() { None } else { Some(header.to_string()) };
        if w.c.header != h { w.c.header = h; }
        let (on_t, off_t) = (crate::i18n::tr("开"), crate::i18n::tr("关"));
        if w.c.on_text != on_t { w.c.on_text = on_t; w.c.off_text = off_t; }
        if ev.changed { *value = w.c.on; } else if w.c.on != *value { w.c.on = *value; }
        Resp::new(self, id, ev)
    }
    /// 单选组（竖排）
    #[track_caller]
    pub fn radio<S: AsRef<str>>(&mut self, value: &mut usize, items: &[S]) -> Resp<'_, 'a, Track<crate::ext_b::radio::RadioButtons>> {
        let id = self.next_id();
        let strs: Vec<&str> = items.iter().map(|s| s.as_ref()).collect();
        let (w, ev, _) = self.widget(id, || Track::new(crate::ext_b::radio::RadioButtons::new(None, &strs, Some(*value)), |r| r.selected.map(|v| v as u64 + 1).unwrap_or(0), false));
        let same = w.c.items.len() == strs.len() && w.c.items.iter().zip(&strs).all(|(a, b)| a.text == *b);
        if !same { let h = w.c.header.clone(); w.c = crate::ext_b::radio::RadioButtons::new(h.as_deref(), &strs, Some(*value)); }
        if ev.changed { if let Some(v) = w.c.selected { *value = v; } } else if w.c.selected != Some(*value) { w.c.selected = Some(*value); }
        Resp::new(self, id, ev)
    }
    /// 滑块
    #[track_caller]
    pub fn slider(&mut self, value: &mut f64, min: f64, max: f64) -> Resp<'_, 'a, Track<crate::ext_b::slider::Slider>> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || { let mut s = crate::ext_b::slider::Slider::new(200.0); s.set_range(min, max, *value); Track::new(s, |s| s.value.to_bits(), true) });
        if w.c.minimum != min || w.c.maximum != max { w.c.set_range(min, max, *value); }
        if ev.changed { *value = w.c.value; } else if (w.c.value - *value).abs() > 1e-12 { w.c.set_value(*value); }
        Resp::new(self, id, ev)
    }
    /// 数字输入框（带上下箭头）
    #[track_caller]
    pub fn number(&mut self, value: &mut f64, min: f64, max: f64) -> Resp<'_, 'a, Track<crate::ext_b::numberbox::NumberBox>> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || {
            let mut n = crate::ext_b::numberbox::NumberBox::new();
            n.minimum = min; n.maximum = max; n.spin = crate::ext_b::numberbox::SpinMode::Inline; n.width = 160.0; n.set_value(*value);
            Track::new(n, |n| n.value.to_bits(), false)
        });
        w.c.minimum = min; w.c.maximum = max;
        if ev.changed { *value = w.c.value; } else if (w.c.value - *value).abs() > 1e-12 { w.c.set_value(*value); }
        Resp::new(self, id, ev)
    }
    /// 评分（0..5）
    #[track_caller]
    pub fn rating(&mut self, value: &mut f64) -> Resp<'_, 'a, Track<crate::ext_b::rating::RatingControl>> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || { let mut r = crate::ext_b::rating::RatingControl::new(); r.set_value(*value); Track::new(r, |r| r.value.to_bits(), true) });
        if ev.changed { *value = w.c.value; } else if (w.c.value - *value).abs() > 1e-12 { w.c.set_value(*value); }
        Resp::new(self, id, ev)
    }

    // ── 输入 ─────────────────────────────────────────
    /// 单行输入框
    #[track_caller]
    pub fn input(&mut self, value: &mut String) -> Resp<'_, 'a, InputW> {
        let id = self.next_id();
        let (w, mut ev, _) = self.widget(id, || InputW::new(value));
        if ev.changed { if w.t.text != *value { *value = w.t.text.clone(); } } else { w.set_text(value); }
        if std::mem::take(&mut w.submitted) { ev.activated = true; }
        Resp::new(self, id, ev)
    }

    /// 多行输入框（TextBox AcceptsReturn=True、TextWrapping=Wrap），`rows` 行高；内容更多时上下滚动
    #[track_caller]
    pub fn text_area(&mut self, value: &mut String, rows: u16) -> Resp<'_, 'a, InputW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || InputW::new(value));
        w.t.rows = rows.max(1);
        if ev.changed { if w.t.text != *value { *value = w.t.text.clone(); } } else { w.set_text(value); }
        Resp::new(self, id, ev)
    }

    // ── 进度 ─────────────────────────────────────────
    /// 进度条：Some(0..=1) 确定进度；None 不确定进度（来回滑动）
    #[track_caller]
    pub fn progress(&mut self, value: Option<f64>) -> Resp<'_, 'a, Track<crate::ext_b::progressbar::ProgressBar>> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || { let mut p = crate::ext_b::progressbar::ProgressBar::new(200.0, value.is_none()); p.maximum = 1.0; Track::new(p, |_| 0, false) });
        let ind = value.is_none();
        if w.c.indeterminate != ind { w.c.indeterminate = ind; }
        if let Some(v) = value { if (w.c.value - v).abs() > 1e-9 { w.c.set_value(v); } }
        Resp::new(self, id, ev).fill()
    }
    /// 加载圈：None 不确定（旋转）；Some(0..=1) 确定进度
    #[track_caller]
    pub fn spinner(&mut self, value: Option<f64>) -> Resp<'_, 'a, RingW> {
        let id = self.next_id();
        let now = self.cx.now;
        let (w, ev, fresh) = self.widget(id, || RingW { r: crate::progress::ProgressRing::new(value.is_none()), size: 0.0 });
        if fresh { w.r.start(now); }
        if let Some(v) = value { w.r.set_value(v as f32 * 100.0, now, true); }
        Resp::new(self, id, ev)
    }
    /// 图片（预乘 RGBA 位图，见 `canvas::Image`）：默认按位图像素数作 DIP 尺寸，可用宽度不够时等比缩小；
    /// `.size(w, h)` 指定显示尺寸，图片等比放进去并居中
    #[track_caller]
    pub fn image(&mut self, img: &crate::canvas::Image) -> Resp<'_, 'a, ImageW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, ImageW::new);
        if w.img.as_ref().map(|i| i.key) != Some(img.key) { w.img = Some(img.clone()); }
        Resp::new(self, id, ev)
    }
    /// 信息栏（WinUI InfoBar）；关闭按钮被点后 `changed()` 为 true，可据此不再显示；`.action(文字)` 加操作按钮
    #[track_caller]
    pub fn infobar(&mut self, title: &str, message: &str, sev: super::misc::Severity) -> Resp<'_, 'a, InfoW> {
        let id = self.next_id();
        let s = sev.legacy();
        let (w, mut ev, _) = self.widget(id, || InfoW::new(title, message, s));
        if w.b.title != title || w.b.message != message || w.b.severity != s { w.b = crate::infobar::InfoBar::new(title, message, s, w.b.width); }
        // 关闭按钮：淡出播完才报告（clicked / changed），这次构建收到
        if w.take_changed() { ev.changed = true; ev.clicked = true; }
        Resp::new(self, id, ev).fill()
    }

    // ── 对话框 / 通知 ─────────────────────────────────
    /// 对话框：`*open == true` 时显示；用户点了按钮返回 Some(序号)（0 = 主按钮，1 = 次按钮，2 = 关闭按钮），并把 open 置回 false。
    /// 按钮文字传空串表示不要这个按钮。
    #[track_caller]
    pub fn dialog(&mut self, open: &mut bool, title: &str, content: &str, primary: &str, secondary: &str, close: &str) -> Option<u8> {
        let id = self.next_id();
        if let Some((rid, r)) = self.snap.dialog_result { if rid == id && !self.dialog_taken { self.dialog_taken = true; *open = false; self.reqs.again = true; return Some(r); } }
        let showing = self.snap.dialog == Some(id);
        if *open && !showing && self.reqs.dialog.is_none() { self.reqs.dialog = Some((id, title.into(), content.into(), primary.into(), secondary.into(), close.into(), if primary.is_empty() { 2 } else { 0 })); }
        // 显示期间改了标题、内容或按钮文字：更新到对话框（ContentDialog 打开后仍可改 Title / Content / *ButtonText）
        if *open && showing { self.reqs.dialog_update = Some((id, title.into(), content.into(), primary.into(), secondary.into(), close.into(), if primary.is_empty() { 2 } else { 0 })); }
        if !*open && showing { self.reqs.close_dialog = Some(id); }
        None
    }
    /// 自定义内容的对话框（ContentDialog）：`content` 里像页面一样放控件（输入框、复选框、下拉…），
    /// 按钮可单独禁用——`&str` 是可用的按钮，`(&str, bool)` 指定是否可用，空串表示没有这个按钮：
    /// ```ignore
    /// if let Some(r) = ui.dialog_with(&mut s.rename, &tr!("重命名"), |ui| {
    ///     ui.input(&mut s.new_name).header(&tr!("新名称")).width(320.0);
    /// }, (tr!("确定").as_str(), !s.new_name.is_empty()), "", &tr!("取消")) { /* r：0 主按钮、1 次按钮、2 关闭按钮或 Esc */ }
    /// ```
    /// 打开时焦点进内容里第一个可聚焦的控件（没有就在默认按钮），Tab 在内容与按钮间循环，关闭后焦点回到原处；
    /// 内容里的输入框按 Enter 会触发默认按钮（主按钮，可用时）；关闭按钮被禁用时 Esc 不关。返回值与 `dialog` 相同。
    /// 显示期间每次构建都按参数更新标题与按钮文字；按钮用 `DialogButton::keep_open()` 时点了不关闭（多步骤对话框）。
    /// 内容高于可用高度（MaxHeight 与窗口高度）时内容区可以滚动：标题与按钮固定，滚轮、滚动条、Tab 移焦点都会滚动。
    #[track_caller]
    pub fn dialog_with<'s>(&mut self, open: &mut bool, title: &str, content: impl FnOnce(&mut Ui<'a>), primary: impl Into<DialogButton<'s>>, secondary: impl Into<DialogButton<'s>>, close: impl Into<DialogButton<'s>>) -> Option<u8> {
        let id = self.next_id();
        let (p, s, c) = (primary.into(), secondary.into(), close.into());
        let keep = [p.keep_open, s.keep_open, c.keep_open];
        let mut result = None;
        if let Some((rid, r)) = self.snap.dialog_result {
            if rid == id && !self.dialog_taken {
                self.dialog_taken = true; self.reqs.again = true; result = Some(r);
                // keep_open 的按钮：对话框还开着，照常构建内容（应用可能已换成下一步）
                if !keep[(r as usize).min(2)] { *open = false; return result; }
            }
        }
        let showing = self.snap.dialog == Some(id);
        let def = if !p.text.is_empty() { 0 } else if c.plain { 3 } else { 2 };
        if *open && !showing && self.reqs.dialog.is_none() { self.reqs.dialog = Some((id, title.into(), String::new(), p.text.into(), s.text.into(), c.text.into(), def)); }
        if *open && showing { self.reqs.dialog_update = Some((id, title.into(), String::new(), p.text.into(), s.text.into(), c.text.into(), def)); }
        if !*open && showing { self.reqs.close_dialog = Some(id); }
        // 正在显示的是它，或者这次就打开它。还在等别的对话框关掉的不画内容，不然会顶掉正在显示的那个的（LetRecovery 补丁 0009）
        let opening = *open && self.snap.dialog.is_none() && self.reqs.dialog.as_ref().is_some_and(|d| d.0 == id);
        if showing || opening {
            // 内容放在单独的根节点下（不挂在页面上）：框架按对话框面板排版、绘制、命中
            let body = Id(mix(id.0, 0xD1A1_0B0D_C0DE));
            let mut mk = || -> Box<dyn Control> { Box::new(Panel::new(Deco::None)) };
            let (n, _) = self.core.ensure(body, body, &mut mk, &|w| w.as_any().is::<Panel>());
            let cont = Cont::column(12.0);
            if n.cont.as_ref() != Some(&cont) { n.cont = Some(cont); }
            n.lp = Lp::default();
            let saved = (self.cont, self.seed, self.enabled);
            self.cont = body; self.seed = body.0; self.enabled = true;
            content(self);
            self.cont = saved.0; self.seed = saved.1; self.enabled = saved.2;
            self.reqs.dialog_body = Some((id, body, [p.enabled, s.enabled, c.enabled], keep));
        }
        result
    }
    /// 有对话框正在显示，或这次构建里刚请求打开一个（公告等不急的内容应当先等着，否则会把它顶掉）
    pub fn dialog_open(&self) -> bool { self.snap.dialog.is_some() || self.reqs.dialog.is_some() }
    /// 右下角弹出通知（几秒后自动消失）
    pub fn toast(&mut self, title: &str, message: &str, sev: super::misc::Severity) {
        use super::misc::Severity;
        // 说清楚了就收走；出错的多留一会儿，要看得完
        let stays = match sev { Severity::Success | Severity::Info => 4.0, Severity::Warning => 8.0, _ => 12.0 };
        self.reqs.toasts.push((title.into(), message.into(), sev, stays)); self.reqs.again = true;
    }
    /// 构建过程中改了状态、而受影响的控件已经在前面生成过：调用它，同一帧内再构建一次（只在状态真的变了时调用）
    pub fn rebuild(&mut self) { self.reqs.again = true; }
}

impl<'u, 'a> Resp<'u, 'a, ButtonW> {
    /// 改成主按钮样式
    pub fn primary(mut self) -> Self { if let Some(w) = self.w() { w.set_kind(BtnKind::Primary); } self }
}
impl<'u, 'a> Resp<'u, 'a, InputW> {
    /// 占位提示（自动翻译）
    pub fn placeholder(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { if w.t.placeholder != t { w.t.placeholder = t; } } self }
    /// 最多输入几个字；0 = 不限
    pub fn max_length(mut self, n: usize) -> Self { if let Some(w) = self.w() { w.t.max = n; } self }
    /// 输入框上方的标题（自动翻译）
    pub fn header(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { let h = if t.is_empty() { None } else { Some(t) }; if w.t.header != h { w.t.header = h; } } self }
    /// 密码模式（PasswordBox）：显示为圆点 ●；不能剪切 / 复制（键盘与右键菜单都没有，右键菜单只有粘贴 / 全选），不记撤消，
    /// 输入法关闭；默认带“显示密码”按钮（按住显示明文，PasswordRevealMode=Peek），不要按钮用 `.reveal_button(false)`
    pub fn password(mut self) -> Self { if let Some(w) = self.w() { if !w.t.password { w.t.password = true; w.t.undo_clear(); } } self }
    /// 密码模式下是否显示“显示密码”按钮（默认显示）
    pub fn reveal_button(mut self, on: bool) -> Self { if let Some(w) = self.w() { if w.t.reveal_button != on { w.t.reveal_button = on; if !on { w.t.revealed = false; w.t.rev_pressed = false; } } } self }
}
impl<'u, 'a> Resp<'u, 'a, InfoW> {
    /// 信息栏的操作按钮（InfoBar.ActionButton，放在消息之后；自动翻译）。点击用 `action_clicked()` 查询；关闭按钮仍是 `clicked()` / `changed()`
    pub fn action(mut self, text: &str) -> Self { let t = crate::i18n::tr(text); if let Some(w) = self.w() { w.set_action(if t.is_empty() { None } else { Some(&t) }); } self }
    /// 操作按钮在这次构建前被点击过
    pub fn action_clicked(&self) -> bool { self.ev.activated }
}
impl<'u, 'a> Resp<'u, 'a, ImageW> {
    /// 显示尺寸（DIP）：图片等比缩放放进去并居中
    pub fn size(mut self, w: f32, h: f32) -> Self { if let Some(x) = self.w() { if x.size != Some((w, h)) { x.size = Some((w, h)); } } self }
}
impl<'u, 'a> Resp<'u, 'a, Track<crate::toggle::ToggleSwitch>> {
    /// 开关右侧的文字（默认“开 / 关”）
    /// 设置卡片里的开关（Community Toolkit SettingsCard 的 RightAlignedCompactToggleSwitchStyle）：不占 MinWidth，开 / 关文字放在开关左边，开关贴着右边
    pub fn compact(mut self) -> Self { if let Some(w) = self.w() { if !w.c.compact { w.c.compact = true; } } self }
    pub fn labels(mut self, on: &str, off: &str) -> Self { let (a, b) = (crate::i18n::tr(on), crate::i18n::tr(off)); if let Some(w) = self.w() { w.c.on_text = a; w.c.off_text = b; } self }
}
impl<'u, 'a> Resp<'u, 'a, Track<crate::ext_b::radio::RadioButtons>> {
    /// 单选组标题
    pub fn header(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { let h = if t.is_empty() { None } else { Some(t) }; if w.c.header != h { w.c.header = h; } } self }
}
impl<'u, 'a> Resp<'u, 'a, Track<crate::ext_b::slider::Slider>> {
    /// 步长
    pub fn step(mut self, s: f64) -> Self { if let Some(w) = self.w() { w.c.step_frequency = s; } self }
    pub fn header(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { let h = if t.is_empty() { None } else { Some(t) }; if w.c.header != h { w.c.header = h; } } self }
}
impl<'u, 'a> Resp<'u, 'a, Track<crate::ext_b::numberbox::NumberBox>> {
    pub fn header(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { let h = if t.is_empty() { None } else { Some(t) }; if w.c.header != h { w.c.header = h; } } self }
    /// 步长（上下箭头 / 方向键）
    pub fn step(mut self, s: f64) -> Self { if let Some(w) = self.w() { w.c.small_change = s; } self }
}
