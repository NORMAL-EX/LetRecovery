//! 应用根：构建 → 布局 → 局部重绘（三层 + 浮层）→ 合成列表；输入路由、焦点、提示、对话框、通知、触屏手势。
//! 与平台无关：Windows 运行时与 headless 测试共用。
use super::compose::{Draw, FrameOut, LayerId};
use super::core::{mix, Align, Cont, Core, Deco, Id, Kind, Lp, Panel};
use super::draw::{self, ShadowSrc};
use super::misc::Severity;
use super::ui::{Requests, Snapshot, Ui};
use super::{set_touch_input, AppCfg, LayerSpec, PageDef, Proxy};
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::Rect;
use crate::nav::{NavItem, NavView, ShellDamage};
use crate::res::{Palette, Res, Theme};
use crate::scroll::ScrollBar;
use crate::text::FxMap;
use crate::ui::{lr, Ctx, Host, Input};
use crate::vis::V;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode { System, Light, Dark }

/// 页面缓存最大高度（物理像素）；更长的页面只缓存视口附近的一段
const CAP_PX: u32 = 12288;
const TIP_LAYER: u32 = 0x7100_0001;
const DLG_LAYER: u32 = 0x7100_0002;
const CTX_LAYER: u32 = 0x7100_0003;
/// 控件自带合成层（Control::comp_layers）的层号范围
const SUB_LAYER: u32 = 0x4000_0000;
const TOAST_LAYER: u32 = 0x7100_0100;
/// 触屏：移动超过这个距离（DIP）就算拖动
const TOUCH_SLOP: f32 = 8.0;
/// 提示的淡入 / 淡出（PVL FadeIn / FadeOut：WinJS Animations.js 的 250 ms / 167 ms 线性）
const TIP_FADE_IN: f64 = 0.25;
const TIP_FADE_OUT: f64 = 0.167;

struct PopLayer { cv: Canvas, key: u64, lid: u32, seen: bool, acr: Option<(u64, tiny_skia::Pixmap)> }
struct Tip { node: Option<Id>, since: f64, text: String, anchor: Rect, at: (f32, f32), shown: Option<f64>, hide: Option<f64>, cv: Option<Canvas>, key: u64, panel: Rect, touch: bool }
/// TextBox 右键菜单 = TextCommandBarFlyout（条目、布局与绘制见 menu.rs）；at 为左上角（窗口 DIP），acr 为烘好的亚克力底
struct CtxMenu { node: Id, menu: crate::menu::Menu, at: (f32, f32), t0: f64, closing: Option<f64>, cv: Option<Canvas>, key: u64, acr: Option<(u64, tiny_skia::Pixmap)>, mid_anim: bool }
/// body：ui.dialog_with 的自定义内容根节点（面板坐标排版）；nodes：内容子树（树序，每帧排版后更新）；
/// prev_focus：打开前的焦点，关闭后还原（ContentDialog_Partial.cpp:1999-2006）
/// body_cv / body_key：自定义内容的离屏层（内容区 × 缩放）与它的指纹。内容不变时（只滚动、按钮悬停等）不重画内容，只把可见的一段贴到面板上
struct Dlg { id: Id, d: crate::dialog::Dialog, result: Option<u8>, cv: Option<Canvas>, key: u64, body: Option<Id>, nodes: Vec<Id>, prev_focus: Option<Id>, keep: [bool; 3], body_cv: Option<Canvas>, body_key: u64,
    /// LetRecovery 补丁 0005：内容里各控件上一帧的指纹与范围（相对内容层）、面板自己的指纹，用来只重画变了的那几块；弹出动画是否已开始计时
    parts: FxMap<Id, (u64, Rect)>, panel_key: u64, started: bool }
/// 通知：页面标题下面的一条 InfoBar（ui.toast，LetRecovery 补丁 0007）。它占着位置，内容往下让，所以不遮东西，滚动时也一直看得见；
/// 有对话框时放到窗口最上面。同时只显示最新的一条
struct Toast { ib: crate::infobar::InfoBar, sev: Severity, lid: u32, t0: f64, until: f64, closing: Option<f64>, cv: Option<Canvas>, key: u64, w: f32, h: f32, hover: bool, x: f32, y: f32, over: bool }
/// 信息栏展开、收起用的时间；内容自己上面有留白，往上收一点
const BAR_OPENS: f64 = 0.22;
const BAR_CLOSES: f64 = 0.16;
const BAR_GAP: f32 = -6.0;
#[derive(Default)]
struct Touch { active: bool, start: (f32, f32), last: (f32, f32), t0: f64, mode: u8, target: Option<Id>, samples: Vec<(f64, f32, f32)>, long: bool, pan_node: Option<Id> }
struct Kinetic { vx: f32, vy: f32, t: f64, node: Option<Id> }

pub struct Root {
    pub core: Core,
    build: Box<dyn FnMut(&mut Ui, usize)>,
    pub title: String,
    pages: Vec<PageDef>,
    footer: Vec<PageDef>,
    pub nav: Option<NavView>,
    pub page: usize,
    pub theme_mode: ThemeMode,
    pub system_theme: Theme,
    pub palette: Palette,
    /// 窗口背景透明（云母透出）
    pub transparent: bool,
    /// 没有导航、又自绘标题栏的单页窗口：内容和标题栏同一层底色，看不出分界（和 Windows 的“应用安装程序”一样，LetRecovery 补丁 0007）
    seamless: bool,
    need_build: bool,
    need_layout: bool,
    i18n_gen: u64,
    pub win: (f32, f32),
    pub px: (u32, u32),
    pub scale: f32,
    pub viewport: Rect,
    pub extent: (f32, f32),
    pub scroll: f32,
    shift: f32,
    smooth: Option<(f32, f32, f64)>,
    kinetic: Option<Kinetic>,
    pub page_org: (f32, f32),
    vbar: ScrollBar,
    under: Canvas,
    over: Canvas,
    page_cv: Canvas,
    page_top: f32,
    /// 页面画布里已画好的一段（页面坐标 [上, 下)）。整页作废（改宽度、切页）时只画视口附近，段外的等滚到时再画
    page_band: (f32, f32),
    page_valid: bool,
    last_layout_w: f32,
    /// 页面里有会按窗口空余长高的控件时，上次排版用的内容区高度；没有时为 None
    stretched_h: Option<f32>,
    prev: FxMap<Id, (u64, Rect)>,
    prev_nav: Option<ShellDamage>,
    /// 底层内容上次是按多大的窗口（像素）画的；底层画布按容量分配，改大小时只重画新露出的边缘
    under_px: (u32, u32),
    /// 底层指纹里与窗口宽高无关的部分（见 NavView::under_static）
    prev_under_static: u64,
    prev_bar: u64,
    uo_full: bool,
    /// 顶层图集：(整窗一张, 左块宽, 右块在窗口里的 x, 右块宽)（物理像素）。顶层只有左侧导航按钮 / 菜单滚动条与右侧页面滚动条，
    /// 只给这两块分配像素（左块在图集 x = 0，右块紧接其后），不再整窗一张
    over_map: (bool, i32, i32, i32),
    order: Vec<Id>,
    pub hover: Option<Id>,
    capture: Option<Id>,
    pub focus: Option<Id>,
    kbd: bool,
    nav_cap: bool,
    bar_cap: bool,
    pops: FxMap<Id, PopLayer>,
    /// 阴影源图：键 (Z, 圆角, 主题) → (层号, 图)。层号单调递增、永不复用（GPU 端按层号缓存位图）
    shadows: FxMap<(u32, u32, u8), (u32, ShadowSrc)>,
    shadow_next: u32,
    shadow_scale: f32,
    tip: Tip,
    dlg: Option<Dlg>,
    ctx: Option<CtxMenu>,
    /// 诊断：最近一次右键菜单的判定（FLUENT_DEBUG_INPUT 时写进日志）
    pub ctx_diag: String,
    /// 控件合成层：层号 → (节点, 第几层)
    sub_lids: FxMap<u32, (Id, usize)>,
    dlg_result: Option<(Id, u8)>,
    toasts: Vec<Toast>,
    touch: Touch,
    pub host: Host,
    refresh_at: Option<f64>,
    pub proxy: Option<Proxy>,
    prev_draws: Vec<Draw>,
    pub mouse: (f32, f32),
    pub cursor: u8,
    pub quit: bool,
    pub new_title: Option<String>,
    /// 用户能否关窗（ui.set_closable；Windows 端据此置灰关闭按钮并忽略关窗消息）
    pub closable: bool,
    /// 待平台层执行的改窗口大小（DIP）
    pub new_size: Option<(f32, f32)>,
    /// 当前页的标题覆盖（ui.set_page_title / hide_page_title；每次构建重设）
    title_ovr: Option<Option<String>>,
    /// 子窗口（ui.window）：主窗口持有它们的 Root
    pub kids: super::window::Kids,
    /// 这是子窗口的 Root：不自己构建（内容由主窗口构建时提供），要求构建时由平台层转给主窗口
    pub is_kid: bool,
    /// 主窗口是否显示（ui.set_window_visible）
    pub visible: bool,
    /// 应用的界面函数在哪一页连着出错了几次
    failures: (usize, u32),
    /// 关窗时只是藏起来（ui.set_close_hides）
    pub close_hides: bool,
    /// 子窗口：内容四周的边距、高度是否跟着内容走、内容现在的高度（WindowCfg::padding、fit_height）
    pub(crate) pad: Option<f32>,
    pub(crate) fits: bool,
    pub(crate) fit_h: f32,
    /// 小窗口（run_fit）第一次排版好以后，焦点放在第一个能操作的控件上：密码窗口打开就能输入，提示窗口按回车就关
    pub(crate) first_focus: bool,
    last_dark: bool,
    /// 上一帧结束时还有动画在进行（保证动画结束后再画一帧终态）
    anim_tail: bool,
    /// 导航历史（返回按钮）
    history: Vec<usize>,
    /// 当前页接管了返回按钮（ui.page_back）：Some(按钮是否可用)；每次构建重设
    page_back: Option<bool>,
    /// 页面接管返回时用户点了返回：下一次构建交给 ui.page_back
    back_pending: bool,
    /// 隐藏的页面（ui.set_hidden_pages）
    hidden: Vec<usize>,
    /// 导航被锁住（ui.set_nav_locked）
    nav_locked: bool,
    /// FLUENT_PROF：这一帧构建用时与外壳三部分（底层、顶层、窗格层）用时（毫秒）
    prof: [f64; 4],
    /// 当前页的页眉面包屑（ui.page_breadcrumb；每次构建重设）与待交给页面的点击
    crumbs: Vec<String>,
    crumb_pending: Option<usize>,
    /// 统计：构建次数、上次布局耗时等（headless 测试用）
    /// 处在“子树层”里的节点（祖先是动画中的 Expander）：不单独比较指纹、不画进页面、不响应指针；每帧开头重算（没有动画时为空）
    inert_ids: FxMap<Id, ()>,
    pub stats: Stats,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats { pub builds: u64, pub layouts: u64, pub page_px: u64, pub uo_px: u64, pub pop_px: u64, pub frames: u64 }

fn tr(s: &str) -> String { crate::i18n::tr(s) }
fn page_root(p: usize) -> Id { Id(mix(0xA11C_E000, p as u64)) }
fn lid_of(id: Id) -> u32 { (id.0 as u32) & 0x3FFF_FFFF }

/// 界面函数连着出错这么多次就不再调用，换成一页说明；出一次错以后隔多久再试（秒）
const MOST_FAILURES: u32 = 3;
const TRY_AGAIN: f64 = 0.1;
/// 界面函数一直出错时的说明；点了“重试”返回 true
fn failed_page(ui: &mut Ui) -> bool {
    ui.subtitle(&tr("界面出错了"));
    ui.text(&tr("原因已写进日志。正在进行的任务不受影响。"));
    ui.primary(&tr("重试")).clicked()
}
impl Root {
    pub fn new(cfg: AppCfg, build: Box<dyn FnMut(&mut Ui, usize)>, system_theme: Theme, palette: Palette, transparent: bool) -> Root {
        let nav = if cfg.nav { Some(Self::make_nav(&cfg.pages, &cfg.footer)) } else { None };
        let seamless = !cfg.nav && cfg.title_bar.is_some();
        let fits = cfg.fit.is_some();
        Root {
            core: Core::new(), build, title: cfg.title, pages: cfg.pages, footer: cfg.footer, nav, page: 0,
            theme_mode: cfg.theme, system_theme, palette, transparent, seamless, need_build: true, need_layout: true, i18n_gen: 0,
            win: (1.0, 1.0), px: (1, 1), scale: 1.0, viewport: Rect::default(), extent: (0.0, 0.0), scroll: 0.0, shift: 0.0, smooth: None, kinetic: None,
            page_org: (0.0, 0.0), vbar: ScrollBar::new(true), under: Canvas::new(1, 1, 1.0), over: Canvas::new(1, 1, 1.0), page_cv: Canvas::new(1, 1, 1.0),
            page_top: 0.0, page_band: (0.0, 0.0), page_valid: false, last_layout_w: -1.0, stretched_h: None, prev: FxMap::default(), prev_nav: None, under_px: (0, 0), prev_under_static: 0, prev_bar: 0, uo_full: true, over_map: (true, 0, 0, 0), order: Vec::new(),
            hover: None, capture: None, focus: None, kbd: false, nav_cap: false, bar_cap: false, pops: FxMap::default(), shadows: FxMap::default(), shadow_next: 1, shadow_scale: 0.0,
            tip: Tip { node: None, since: 0.0, text: String::new(), anchor: Rect::default(), at: (0.0, 0.0), shown: None, hide: None, cv: None, key: 0, panel: Rect::default(), touch: false },
            dlg: None, ctx: None, ctx_diag: String::new(), sub_lids: FxMap::default(), dlg_result: None, toasts: Vec::new(), touch: Touch::default(), host: Host::none(), refresh_at: None, proxy: None, prev_draws: Vec::new(),
            mouse: (-1.0, -1.0), cursor: 0, quit: false, new_title: None, closable: true, new_size: None, title_ovr: None, kids: Default::default(), is_kid: false, visible: true, failures: (0, 0), close_hides: false, pad: None, fits, fit_h: 0.0, first_focus: fits, last_dark: false, anim_tail: false, history: Vec::new(), page_back: None, back_pending: false, hidden: Vec::new(), nav_locked: false, prof: [0.0; 4], crumbs: Vec::new(), crumb_pending: None, inert_ids: FxMap::default(), stats: Stats::default(),
        }
    }
    fn make_nav(pages: &[PageDef], footer: &[PageDef]) -> NavView {
        let items = pages.iter().map(|p| NavItem::new(&tr(&p.title), p.icon)).collect();
        let foot = footer.iter().map(|p| if p.icon == Some('\u{E713}') { let mut s = NavItem::settings(); s.label = tr(&p.title); s } else { NavItem::new(&tr(&p.title), p.icon) }).collect();
        NavView::new(items, foot)
    }
    pub fn theme(&self) -> Theme { match self.theme_mode { ThemeMode::System => self.system_theme, ThemeMode::Light => Theme::Light, ThemeMode::Dark => Theme::Dark } }
    pub fn res(&self) -> Res { Res { theme: self.theme(), palette: self.palette } }
    /// 窗口底色（不透明时）
    pub fn bg(&self, cx: &Ctx) -> u32 { if self.transparent { 0 } else { draw::col(cx, "SolidBackgroundFillColorBaseBrush", if self.theme() == Theme::Dark { 0xFF20_2020 } else { 0xFFF3_F3F3 }) } }
    /// 窗口尺寸（物理像素）与缩放
    pub fn set_size(&mut self, w: u32, h: u32, scale: f32) {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) == self.px && (scale - self.scale).abs() < 1e-6 { return; }
        if (scale - self.scale).abs() > 1e-6 { self.page_valid = false; self.pops.clear(); self.tip.cv = None; for t in &mut self.toasts { t.cv = None; } if let Some(d) = &mut self.dlg { d.cv = None; } if let Some(m) = &mut self.ctx { m.cv = None; m.acr = None; } }
        let same_scale = (scale - self.scale).abs() < 1e-6;
        self.px = (w, h); self.scale = scale;
        self.win = (w as f32 / scale, h as f32 / scale);
        // 底层画布按容量分配：容量够、缩放没变就留着，update_uo 只重画新露出的边缘（拖动改大小时不再每步整窗重画、整层重传）
        if !(same_scale && under_fits(&self.under, w, h)) { self.under = Canvas::new(1, 1, scale); self.uo_full = true; }
        // 顶层图集按需在 update_uo 里分配（尺寸取决于导航与滚动条的位置）
        self.over = Canvas::new(1, 1, scale);
        self.over_map = (true, 0, 0, 0);
        self.need_layout = true;
        // 窗格层的指纹里有尺寸：尺寸变了它自己会重画（只高度变时只重画底下一段）；缩放变了才整个作废
        if !same_scale { if let Some(n) = &mut self.nav { n.invalidate(); } }
    }
    /// 测试用：把底层整层重画一遍，和增量维护的底层画布（窗口范围内）逐像素比较，返回不同的像素数
    #[doc(hidden)]
    pub fn debug_under_diff(&mut self, cx: &Ctx) -> u64 {
        let (w, h) = self.px;
        let mut fresh = Canvas::new(w, h, cx.scale);
        self.paint_under(&mut fresh, cx);
        let (a, b) = (fresh.pm.data(), self.under.pm.data());
        let cw = self.under.pm.width() as usize;
        if self.under.pm.width() < w || self.under.pm.height() < h { return (w * h) as u64; }
        let mut n = 0u64;
        for y in 0..h as usize { for x in 0..w as usize { let (i, j) = ((y * w as usize + x) * 4, (y * cw + x) * 4); if a[i..i + 4] != b[j..j + 4] { n += 1; } } }
        n
    }
    /// 测试用：页面画布里当前看得见的那几行，和重新画一遍的结果逐像素比较，返回不同的像素数
    #[doc(hidden)]
    pub fn debug_page_diff(&mut self, cx: &Ctx) -> u64 {
        let s = cx.scale;
        let (cw, ch) = (self.page_cv.pm.width(), self.page_cv.pm.height());
        let top_px = (self.page_top * s).round();
        let y0 = (((self.scroll - self.page_top) * s).floor().max(0.0) as u32).min(ch);
        let y1 = ((((self.scroll + self.viewport.h - self.page_top) * s).ceil().max(0.0)) as u32).min(ch);
        if y1 <= y0 || cw == 0 { return 0; }
        // 整块画布一起重画（不只画看得见的几行：控件画到自己范围外的部分要算上），只比较看得见的几行
        let mut sc = Canvas::new(cw, ch, s);
        sc.off = (0.0, top_px);
        let reg = Rect::new(0.0, self.page_top, cw as f32 / s, ch as f32 / s);
        self.core.paint(page_root(self.page), &mut sc, cx, reg);
        let (a, b, w) = (sc.pm.data(), self.page_cv.pm.data(), cw as usize);
        let a = &a[(y0 as usize * w * 4)..];
        let mut n = 0u64;
        for y in 0..(y1 - y0) as usize { let (ra, rb) = (y * w * 4, (y + y0 as usize) * w * 4); for x in 0..w { if a[ra + x * 4..ra + x * 4 + 4] != b[rb + x * 4..rb + x * 4 + 4] { n += 1; } } }
        n
    }
    /// 测试用：窗格层与整层重画的差异像素数（见 NavView::debug_pane_diff）
    #[doc(hidden)]
    pub fn debug_pane_diff(&mut self, cx: &Ctx) -> u64 { self.nav.as_mut().map(|n| n.debug_pane_diff(cx)).unwrap_or(0) }
    /// 主题 / 配色 / 背景改变：全部重画
    pub fn invalidate_all(&mut self) { self.page_valid = false; self.uo_full = true; self.pops.clear(); self.tip.cv = None; for t in &mut self.toasts { t.cv = None; } if let Some(d) = &mut self.dlg { d.cv = None; } if let Some(n) = &mut self.nav { n.invalidate(); } self.need_build = true; }
    pub fn set_system_theme(&mut self, t: Theme) { if self.system_theme != t { self.system_theme = t; self.invalidate_all(); } }
    pub fn set_palette(&mut self, p: Palette) { if self.palette != p { self.palette = p; self.invalidate_all(); } }
    /// 请求重新构建（后台数据变化）
    pub fn refresh(&mut self) { self.need_build = true; }
    pub fn layer(&self, id: LayerId) -> Option<&Canvas> {
        match id {
            LayerId::Under => Some(&self.under), LayerId::Over => Some(&self.over), LayerId::Page => Some(&self.page_cv),
            LayerId::Pane => self.nav.as_ref().and_then(|n| n.pane_layer()),
            LayerId::Pop(l) => {
                if l == TIP_LAYER { return self.tip.cv.as_ref(); }
                if l == DLG_LAYER { return self.dlg.as_ref().and_then(|d| d.cv.as_ref()); }
                if l == CTX_LAYER { return self.ctx.as_ref().and_then(|m| m.cv.as_ref()); }
                if (SUB_LAYER..SUB_LAYER + 0x1000_0000).contains(&l) { let (id, k) = *self.sub_lids.get(&l)?; return self.core.get(id).and_then(|n| n.w.comp_layers().get(k)).map(|c| &c.cv); }
                if (TOAST_LAYER..TOAST_LAYER + 64).contains(&l) { return self.toasts.iter().find(|t| t.lid == l).and_then(|t| t.cv.as_ref()); }
                self.pops.values().find(|p| p.lid == l).map(|p| &p.cv)
            }
            LayerId::Shadow(k) => self.shadows.values().find(|(lid, _)| *lid == k).map(|(_, s)| &s.cv),
            LayerId::Title => None,
        }
    }
    /// 诊断：各层像素缓冲占用的内存（字节），用于查内存
    pub fn mem_stats(&self) -> Vec<(String, usize)> {
        let b = |c: &Canvas| (c.pm.width() as usize) * (c.pm.height() as usize) * 4;
        let mut v: Vec<(String, usize)> = vec![("under".into(), b(&self.under)), ("over".into(), b(&self.over)), ("page".into(), b(&self.page_cv))];
        if let Some(n) = &self.nav { v.push(("nav pane".into(), n.pane_layer().map(b).unwrap_or(0) + n.mem_extra())); }
        v.push(("popups".into(), self.pops.values().map(|p| b(&p.cv) + p.acr.as_ref().map(|a| a.1.data().len()).unwrap_or(0)).sum()));
        v.push(("shadows".into(), self.shadows.values().map(|(_, s)| b(&s.cv)).sum()));
        v.push(("tooltip/dialog/menu/toasts".into(), self.tip.cv.as_ref().map(b).unwrap_or(0) + self.dlg.as_ref().and_then(|d| d.cv.as_ref()).map(b).unwrap_or(0)
            + self.ctx.as_ref().map(|m| m.cv.as_ref().map(b).unwrap_or(0) + m.acr.as_ref().map(|a| a.1.data().len()).unwrap_or(0)).unwrap_or(0)
            + self.toasts.iter().map(|t| t.cv.as_ref().map(b).unwrap_or(0)).sum::<usize>()));
        v.push(("control layers".into(), self.order.iter().filter_map(|id| self.core.get(*id)).map(|n| n.w.comp_layers().iter().map(|l| b(&l.cv)).sum::<usize>()).sum()));
        v
    }
    /// 诊断：输入路由相关的状态一行（FLUENT_DEBUG_INPUT 时写日志）
    pub fn debug_state(&self) -> String {
        format!("page={} nav_cap={} bar_cap={} capture={:?} hover={:?} focus={:?} dlg={} toasts={} touch={} tip={:?}", self.page, self.nav_cap, self.bar_cap, self.capture.map(|i| i.0), self.hover.map(|i| i.0), self.focus.map(|i| i.0), self.dlg.is_some(), self.toasts.len(), self.touch.active, self.tip.shown)
    }
    /// 打开着的对话框面板（窗口坐标；测试 / 诊断用）
    /// 显示中的通知数（测试用）
    pub fn toast_count(&self) -> usize { self.toasts.len() }
    /// 对话框内容的滚动：(当前量, 最大量)；内容放得下时最大量为 0（测试用）
    pub fn dialog_scroll(&self) -> Option<(f32, f32)> { self.dlg.as_ref().map(|d| (d.d.scroll, d.d.scroll_max)) }
    pub fn dialog_panel(&self) -> Option<Rect> { self.dlg.as_ref().map(|d| d.d.panel) }
    /// 对话框自定义内容的节点（树序；节点矩形是面板坐标；测试 / 诊断用）
    pub fn dialog_nodes(&self) -> Vec<Id> { self.dlg.as_ref().map(|d| d.nodes.clone()).unwrap_or_default() }
    /// 对话框底部按钮：(1=Primary 2=Secondary 3=Close, 窗口坐标矩形, 是否可用, 是否有焦点)（测试 / 诊断用）
    pub fn dialog_buttons(&self) -> Vec<(u8, Rect, bool, bool)> {
        let Some(d) = &self.dlg else { return Vec::new() };
        let p = d.d.panel;
        d.d.buttons.iter().map(|(b, id)| (*id, Rect::new(b.rect.x + p.x, b.rect.y + p.y, b.rect.w, b.rect.h), b.enabled, b.focused)).collect()
    }
    /// 提示当前是否可见（测试 / 诊断用）
    /// 用户要关主窗口（平台层的 WM_CLOSE）：true = 真的关掉，false = 不关（被禁止，或者只是藏起来、应用接着运行）
    pub fn close_request(&mut self) -> bool {
        if !self.closable { return false; }
        if self.close_hides { self.visible = false; self.need_build = true; return false; }
        true
    }
    pub fn tip_visible(&self) -> bool { self.tip.shown.is_some() && self.tip.hide.is_none() }
    pub fn page_title(&self) -> String {
        let all: Vec<&PageDef> = self.pages.iter().chain(self.footer.iter()).collect();
        all.get(self.page).map(|p| tr(&p.title)).unwrap_or_default()
    }

    /// 出过错以后：画到一半的都作废，整个重来
    #[cfg_attr(not(windows), allow(dead_code))]
    pub(crate) fn recover(&mut self) {
        self.invalidate_all();
        (self.need_build, self.need_layout) = (true, true);
        (self.capture, self.hover) = (None, None);
    }

    // ── 构建 / 布局 ─────────────────────────────────────
    fn run_build(&mut self, cx: &Ctx) {
        let mut build = std::mem::replace(&mut self.build, Box::new(|_, _| {}));
        let page = self.page;
        self.kids.begin();
        // 界面函数出错时（LetRecovery 补丁 0009）：函数要放回去，不然窗口从此是空的；建好的部分照常显示，过一会儿再建一次。
        // 连着几次都这样就换成说明，不一直重试。换了一页重新算
        if self.failures.0 != page { self.failures = (page, 0); }
        let broken = self.failures.1 >= MOST_FAILURES;
        let (mut ok, mut retry) = (true, false);
        let inside = super::guard::Building::start();
        let reqs = self.build_core(cx, &mut |ui: &mut Ui| {
            if broken { retry |= failed_page(ui); } else { ok &= super::guard::run(|| build(ui, page)).is_some(); }
        });
        drop(inside);
        if broken {
            if retry { self.failures.1 = 0; self.need_build = true; }
        } else if ok {
            self.kids.end();
            self.failures.1 = 0;
        } else {
            self.failures.1 += 1;
            // 最后一次：马上换成说明
            if self.failures.1 >= MOST_FAILURES { self.need_build = true; } else { self.refresh_at = Some(self.refresh_at.map_or(cx.now + TRY_AGAIN, |t| t.min(cx.now + TRY_AGAIN))); }
        }
        self.build = build;
        self.apply(reqs, cx);
    }
    /// 子窗口：用主窗口构建时给的内容闭包构建一次。作用于整个应用的请求（退出、主题、切页、定时刷新、再构建一次）返回给主窗口，
    /// 其余（标题、能否关闭、通知、对话框…）作用于子窗口自己
    pub(crate) fn build_kid(&mut self, cx: &Ctx, f: &mut dyn FnMut(&mut Ui)) -> Requests {
        let mut reqs = self.build_core(cx, f);
        let fwd = Requests { quit: std::mem::take(&mut reqs.quit), theme: reqs.theme.take(), page: reqs.page.take(), refresh_after: reqs.refresh_after.take(), again: std::mem::take(&mut reqs.again), close_window: std::mem::take(&mut reqs.close_window), ..Requests::default() };
        reqs.window_visible = None;
        self.need_build = false;
        self.apply(reqs, cx);
        fwd
    }
    /// 子窗口要求重新构建（点击、输入、动画结束……）：平台层据此让主窗口构建
    pub fn wants_build(&self) -> bool { self.need_build }
    /// 指针在 (x, y)（窗口 DIP）时要不要交给界面（无边框窗口据此决定是客户区还是可拖动的“标题栏”）：
    /// 有对话框 / 右键菜单 / 浮层开着，或指针下有可交互的控件 / 滚动条
    pub fn wants_pointer(&self, x: f32, y: f32) -> bool {
        self.dlg.is_some() || self.ctx.is_some() || !self.pops.is_empty() || self.hit(x, y).is_some() || (self.vbar.visible && self.vbar.rect.contains(x, y))
            || !self.toasts.is_empty()
    }
    /// 构建一次：准备页面根节点，跑构建闭包，收尾；返回这次构建发出的请求（由调用方 apply）
    fn build_core(&mut self, cx: &Ctx, f: &mut dyn FnMut(&mut Ui)) -> Requests {
        self.stats.builds += 1;
        let root = page_root(self.page);
        self.core.begin();
        {
            let mut mk = || -> Box<dyn Control> { Box::new(Panel::new(Deco::None)) };
            let (n, _) = self.core.ensure(root, root, &mut mk, &|c| c.as_any().is::<Panel>());
            // LetRecovery：页眉与内容之间留出 24（原为 4），左边距与页眉对齐（crate::nav::PAGE_PAD_LEFT）
            let pad = if self.nav.is_some() { [crate::nav::PAGE_PAD_LEFT, 24.0, 36.0, 36.0] } else { self.pad.map_or([24.0, 20.0, 24.0, 24.0], |p| [p; 4]) };
            let c = Cont { kind: Kind::Column, gap: 12.0, row_gap: 12.0, pad, align: Align::Start, justify: Align::Start };
            if n.cont.as_ref() != Some(&c) { n.cont = Some(c); }
            n.lp = Lp { fill: true, ..Lp::default() };
        }
        let snap = Snapshot { visible: self.visible, hover: self.hover, focus: self.focus, page: self.page, dark: self.theme() == Theme::Dark, now: cx.now, proxy: self.proxy.clone(),
            dialog: self.dlg.as_ref().filter(|d| d.result.is_none()).map(|d| d.id), dialog_result: self.dlg_result.take(), theme_mode: self.theme_mode, back: std::mem::take(&mut self.back_pending), crumb: self.crumb_pending.take() };
        let mut reqs = Requests::default();
        {
            let kids = if self.is_kid { None } else { Some(&mut self.kids) };
            let mut ui = Ui::new(&mut self.core, cx, root, &mut reqs, &snap, kids);
            f(&mut ui);
        }
        self.core.end();
        // 删掉的节点不能还拿着焦点 / 捕获 / 悬停
        for slot in [&mut self.focus, &mut self.capture, &mut self.hover] { if let Some(i) = *slot { if !self.core.nodes.contains_key(&i) { *slot = None; } } }
        if let Some(t) = self.tip.node { if !self.core.nodes.contains_key(&t) { self.tip.node = None; } }
        self.pops.retain(|k, _| self.core.nodes.contains_key(k));
        self.need_layout = true;
        reqs
    }
    fn apply(&mut self, r: Requests, cx: &Ctx) {
        for (t, m, sev, dur) in r.toasts {
            // 只留最新的一条：正显示着的话直接换内容，不重新展开一次
            let open = self.toasts.iter().any(|t| t.closing.is_none());
            self.toasts.clear();
            let t0 = if open { cx.now - BAR_OPENS } else { cx.now };
            self.toasts.push(Toast { ib: crate::infobar::InfoBar::new(&tr(&t), &tr(&m), sev.legacy(), 360.0), sev, lid: TOAST_LAYER, t0, until: cx.now + dur, closing: None, cv: None, key: 0, w: 0.0, h: 0.0, hover: false, x: 0.0, y: 0.0, over: false });
        }
        // 只作废一次：同步 last_dark，下一帧开头的深浅色检查就不会再整窗重画一遍（以前切主题会连着整窗重画两帧）
        if let Some(t) = r.theme { if t != self.theme_mode { self.theme_mode = t; self.last_dark = self.theme() == Theme::Dark; self.invalidate_all(); } }
        if let Some(h) = r.hidden_pages { self.set_hidden_pages(&h, cx); }
        if let Some(on) = r.nav_locked { if self.nav_locked != on { self.nav_locked = on; self.apply_nav_lock(); } }
        if let Some(sz) = r.window_size { self.new_size = Some(sz); }
        if let Some(p) = r.page { self.switch_page(p, cx); }
        if let Some(t) = r.refresh_after { self.refresh_at = Some(self.refresh_at.map(|o| o.min(t)).unwrap_or(t)); }
        if let Some((id, title, content, p, s, c, def)) = r.dialog {
            if self.dlg.is_none() {
                let d = crate::dialog::Dialog::new(cx, &tr(&title), &tr(&content), &tr(&p), &tr(&s), &tr(&c), def + 1);
                self.dlg = Some(Dlg { id, d, result: None, cv: None, key: 0, body: None, nodes: Vec::new(), prev_focus: None, keep: [false; 3], body_cv: None, body_key: 0, parts: FxMap::default(), panel_key: 0, started: false });
                self.tip_hide(cx.now);
                if let Some(c) = self.capture.take() { self.send(c, &Input::Leave, cx); }
            }
        }
        if let Some((id, title, content, p, s, c, def)) = r.dialog_update {
            if let Some(d) = self.dlg.as_mut() { if d.id == id && d.result.is_none() && !d.d.hiding() { d.d.update(&tr(&title), &tr(&content), &tr(&p), &tr(&s), &tr(&c), def + 1); } }
        }
        if let Some((id, body, en, keep)) = r.dialog_body {
            let fresh = match self.dlg.as_mut() { Some(d) if d.id == id => { d.d.set_btn_enabled(en); d.keep = keep; let f = d.body.is_none(); d.body = Some(body); f } _ => false };
            if fresh {
                // 初始焦点：内容里第一个可聚焦的控件，没有就留在默认按钮（ContentDialog_Partial.cpp:1995-2066 SetInitialFocusElement）
                let mut o = Vec::new();
                self.core.walk(body, &mut o);
                let first = o.iter().copied().find(|i| self.core.get(*i).map(|n| n.enabled && n.w.focusable()).unwrap_or(false));
                let prev = self.focus;
                if let Some(d) = self.dlg.as_mut() { d.nodes = o; d.prev_focus = prev; if first.is_some() { d.d.set_btn_focus(None, false); } }
                self.set_focus(first, false, cx);
            }
        }
        if let Some(id) = r.close_dialog { if let Some(d) = &mut self.dlg { if d.id == id && !d.d.hiding() { d.d.hide(cx); } } }
        if let Some(t) = r.title { self.new_title = Some(t); }
        if r.quit { self.quit = true; }
        if let Some(c) = r.closable { self.closable = c; }
        if let Some(h) = r.close_hides { self.close_hides = h; }
        // 应用下一次构建时才知道自己又显示（或藏起来）了，所以变了就再构建一次
        if let Some(v) = r.window_visible { if !self.is_kid && self.visible != v { self.visible = v; self.need_build = true; } }
        self.title_ovr = r.page_title;
        self.crumbs = r.breadcrumb.unwrap_or_default();
        self.page_back = r.page_back;
        if r.again { self.need_build = true; }
    }
    pub(crate) fn switch_page(&mut self, p: usize, cx: &Ctx) {
        let n = self.pages.len() + self.footer.len();
        if p >= n || p == self.page || self.hidden.contains(&p) { return; }
        // 导航历史（WinUI Gallery：Frame.BackStack；NavigationView.IsBackEnabled = Frame.CanGoBack）
        self.history.push(self.page);
        if self.history.len() > 64 { self.history.remove(0); }
        self.show_page(p, cx);
    }
    /// 返回上一页（返回按钮）：不再压栈
    fn go_back(&mut self, cx: &Ctx) {
        let n = self.pages.len() + self.footer.len();
        while let Some(p) = self.history.pop() { if p < n && p != self.page && !self.hidden.contains(&p) { self.show_page(p, cx); return; } }
    }
    /// 隐藏页面：导航栏不显示、不能切过去，导航历史里去掉；当前页被隐藏时回到第一个可见的页（不压栈）
    fn set_hidden_pages(&mut self, h: &[usize], cx: &Ctx) {
        if self.hidden == h { return; }
        self.hidden = h.to_vec();
        if let Some(nv) = &mut self.nav { if nv.set_hidden(h) { self.uo_full = true; self.prev_nav = None; } }
        self.history.retain(|p| !h.contains(p));
        if self.hidden.contains(&self.page) {
            let n = self.pages.len() + self.footer.len();
            if let Some(p) = (0..n).find(|p| !self.hidden.contains(p)) { self.show_page(p, cx); }
        }
        self.need_layout = true;
    }
    /// 按 nav_locked 设导航项是否可用（锁着时只有当前页可用）。变了时导航外壳整个重画一次
    fn apply_nav_lock(&mut self) {
        let (on, p) = (self.nav_locked, self.page);
        if let Some(nv) = &mut self.nav { if nv.set_locked(on, p) { self.uo_full = true; self.prev_nav = None; } }
        self.need_layout = true;
    }
    fn show_page(&mut self, p: usize, cx: &Ctx) {
        self.page = p;
        // 锁着时应用自己切了页：新的当前页保持可用
        if self.nav_locked { self.apply_nav_lock(); }
        self.scroll = 0.0; self.smooth = None; self.kinetic = None;
        self.focus = None; self.capture = None; self.hover = None;
        self.tip_hide(cx.now);
        self.page_valid = false;
        if let Some(nv) = &mut self.nav { if nv.selected != p { nv.select(p, cx.now, cx.anim); } }
        self.need_build = true;
    }
    /// 直接切到第 p 页（不带导航动画）。隐藏的页（ui.set_hidden_pages）切不过去
    pub fn goto(&mut self, p: usize) {
        let n = self.pages.len() + self.footer.len();
        if p >= n || self.hidden.contains(&p) { return; }
        if p != self.page { self.page = p; self.scroll = 0.0; self.smooth = None; self.kinetic = None; self.focus = None; self.capture = None; self.hover = None; self.page_valid = false; self.tip.node = None; }
        if let Some(nv) = &mut self.nav { if nv.selected != p { nv.select(p, 0.0, false); } }
        self.need_build = true;
    }
    fn layout(&mut self, cx: &Ctx) {
        self.stats.layouts += 1;
        let root = page_root(self.page);
        let w = self.viewport.w.max(1.0);
        let mut o = Vec::new();
        self.core.walk(root, &mut o);
        self.order = o;
        let (_, mut h) = self.core.measure(root, w, cx);
        // 窗口还有空余时，标了 stretch 的那个（多半是表格）长高，把窗口用满；窗口变小时再缩回来（LetRecovery 补丁 0009）。
        // 只看页面里的：对话框不在页面里，它里面的表格不能按页面的空余长高
        self.stretched_h = None;
        if !self.fits {
            let found = self.order.iter().find_map(|id| self.core.get(*id).and_then(|n| n.lp.stretch.map(|(least, most)| (*id, n.lp.h.unwrap_or(least), least, most))));
            if let Some((id, now, least, most)) = found {
                self.stretched_h = Some(self.viewport.h);
                let want = (now + self.viewport.h - h).floor().min(most).max(least);
                if (want - now).abs() >= 0.5 {
                    if let Some(n) = self.core.get_mut(id) { n.lp.h = Some(want); }
                    h = self.core.measure(root, w, cx).1;
                }
            }
        }
        self.core.arrange(root, Rect::new(0.0, 0.0, w, h), cx);
        self.extent = (w, h);
        // 高度跟着内容走的子窗口：内容高度变了，让主窗口再构建一次把窗口改成这么高
        if self.fits && (h - self.fit_h).abs() > 0.5 { self.fit_h = h; self.need_build = true; }
        self.last_layout_w = w;
        self.need_layout = false;
        if std::mem::take(&mut self.first_focus) {
            let first = self.order.iter().copied().find(|i| self.core.get(*i).is_some_and(|n| n.enabled && n.w.focusable()));
            self.set_focus(first, false, cx);
        }
    }
    fn arrange_shell(&mut self, cx: &Ctx) {
        let title = match &self.title_ovr { Some(Some(t)) => t.clone(), Some(None) => String::new(), None => self.page_title() };
        let s = cx.scale;
        if let Some(nav) = &mut self.nav {
            if nav.header != title { nav.header = title; }
            if nav.crumb.items != self.crumbs { nav.crumb.items = self.crumbs.clone(); }
            nav.layout(cx, self.win);
            let (ox, oy) = nav.page_origin(cx);
            self.viewport = Rect::new(ox, oy, (self.win.0 - ox).max(0.0), (self.win.1 - oy).max(0.0));
            self.shift = nav.content_shift_px(cx) as f32 / s;
        } else {
            self.viewport = Rect::new(0.0, 0.0, self.win.0, self.win.1);
            self.shift = 0.0;
        }
        self.place_bar(cx);
    }
    /// 信息栏现在在哪里；内容的可视区从它下面开始
    fn place_bar(&mut self, cx: &Ctx) {
        let (win, vp, now) = (self.win, self.viewport, cx.now);
        let nav = self.nav.is_some();
        let over = self.dlg.is_some();
        for t in &mut self.toasts { if t.closing.is_none() && now >= t.until && !t.hover { t.closing = Some(now); } }
        self.toasts.retain(|t| t.closing.map(|c| now - c < BAR_CLOSES).unwrap_or(true));
        let Some(t) = self.toasts.last_mut() else { return };
        let (left, right) = if over { ((win.0 - 560.0).max(64.0) * 0.5, (win.0 - 560.0).max(64.0) * 0.5) } else if nav { (vp.x + crate::nav::PAGE_PAD_LEFT, 36.0) } else { (vp.x + 24.0, 24.0) };
        let w = lr((win.0 - left - right).max(200.0), cx.scale);
        if (t.ib.width - w).abs() > 0.01 { t.ib.width = w; }
        let (_, h) = t.ib.measure(cx);
        let part = match t.closing { Some(c) => 1.0 - ((now - c) / BAR_CLOSES).clamp(0.0, 1.0), None => ((now - t.t0) / BAR_OPENS).clamp(0.0, 1.0) } as f32;
        let part = crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], part);
        let top = if over { 48.0 } else { vp.y + if nav { 14.0 } else { 8.0 } };
        (t.x, t.w, t.h, t.over) = (left, w, h, over);
        // 从上面滑下来
        t.y = lr(top - (1.0 - part) * (h * 0.5), cx.scale);
        if !over {
            let taken = lr((h + BAR_GAP + if nav { 14.0 } else { 8.0 }) * part, cx.scale).min(vp.h);
            self.viewport = Rect::new(vp.x, vp.y + taken, vp.w, vp.h - taken);
        }
    }
    pub fn max_scroll(&self) -> f32 { (self.extent.1 - self.viewport.h).max(0.0) }
    fn step_scroll(&mut self, cx: &Ctx) {
        let now = cx.now;
        if let Some((from, to, t0)) = self.smooth {
            let p = (((now - t0) / 0.25) as f32).clamp(0.0, 1.0);
            let e = crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], p);
            self.scroll = from + (to - from) * e;
            if p >= 1.0 { self.smooth = None; }
        }
        if let Some(k) = &mut self.kinetic {
            let dt = ((now - k.t) as f32).clamp(0.0, 0.1);
            k.t = now;
            let (dx, dy) = (k.vx * dt, k.vy * dt);
            let decay = (-dt / 0.325).exp();
            k.vx *= decay; k.vy *= decay;
            let node = k.node;
            let stop = k.vx.abs() < 20.0 && k.vy.abs() < 20.0;
            let mut hit_edge = false;
            match node {
                Some(id) => {
                    let (ux, uy) = self.mouse;
                    let (lx, ly) = (ux - self.page_org.0, uy - self.page_org.1);
                    let used = self.core.get_mut(id).map(|n| n.w.pan(dx, dy, lx, ly, cx)).unwrap_or((0.0, 0.0));
                    if used.1.abs() < dy.abs() * 0.5 && used.0.abs() < dx.abs() * 0.5 { hit_edge = true; }
                }
                None => {
                    let before = self.scroll;
                    self.scroll = (self.scroll + dy).clamp(0.0, self.max_scroll());
                    if (self.scroll - before).abs() < dy.abs() * 0.5 { hit_edge = true; }
                    self.vbar.active_at = now;
                }
            }
            if stop || hit_edge { self.kinetic = None; }
        }
        let s = cx.scale;
        self.scroll = lr(self.scroll.clamp(0.0, self.max_scroll()), s);
        self.page_org = (lr(self.viewport.x + self.shift, s), lr(self.viewport.y - self.scroll, s));
        let size = cx.res.num("ScrollBarSize").unwrap_or(12.0);
        let vp = self.viewport;
        self.vbar.visible = self.extent.1 > vp.h + 0.5;
        self.vbar.viewport = vp.h; self.vbar.extent = self.extent.1; self.vbar.offset = self.scroll;
        self.vbar.rect = Rect::new(vp.right() - size, vp.y, size, vp.h);
    }
    fn scroll_by(&mut self, dy: f32, now: f64) {
        let base = self.smooth.map(|s| s.1).unwrap_or(self.scroll);
        let to = (base + dy).clamp(0.0, self.max_scroll());
        if (to - self.scroll).abs() < 0.01 { return; }
        self.smooth = Some((self.scroll, to, now));
        self.kinetic = None;
        self.vbar.active_at = now;
    }
    fn scroll_into_view(&mut self, id: Id, now: f64) {
        let Some(n) = self.core.get(id) else { return };
        let r = n.w.rect();
        let (top, bottom) = (self.scroll, self.scroll + self.viewport.h);
        let m = 12.0;
        let to = if r.y - m < top { r.y - m } else if r.bottom() + m > bottom { r.bottom() + m - self.viewport.h } else { return };
        let to = to.clamp(0.0, self.max_scroll());
        self.smooth = Some((self.scroll, to, now));
    }

    // ── 一帧 ─────────────────────────────────────────────
    /// 推进一帧：必要时构建与排版，重画变化的区域，生成合成列表。
    pub fn frame(&mut self, cx: &Ctx) -> FrameOut {
        self.stats.frames += 1;
        let now = cx.now;
        let out = FrameOut::default();
        // 推迟开始的动画（选中指示条、页眉面包屑）：切页那一帧之后才开始计时
        if let Some(nv) = &mut self.nav { nv.begin_frame(now); }
        let g = crate::i18n::generation();
        if g != self.i18n_gen {
            // 只换导航项文字：选中项、窗格开合（含用户手动收起）、显示模式、菜单滚动都保留。
            // 以前整个导航栏重建，“手动收起”的状态丢了，展开模式下窗格又自己打开。
            // 第一帧也要换：应用可能在建窗口之后才装语言包（LetRecovery 的德语界面导航栏曾停在中文原文）
            let items: Vec<String> = self.pages.iter().map(|p| tr(&p.title)).collect();
            let foot: Vec<String> = self.footer.iter().map(|p| tr(&p.title)).collect();
            if let Some(nv) = &mut self.nav { nv.relabel(&items, &foot); }
            if self.i18n_gen != 0 { self.invalidate_all(); self.prev_nav = None; }
            self.i18n_gen = g; self.need_build = true;
        }
        let dark = self.theme() == Theme::Dark;
        if dark != self.last_dark { self.last_dark = dark; self.invalidate_all(); }
        if let Some(t) = self.refresh_at { if now >= t { self.refresh_at = None; self.need_build = true; } }
        // 子窗口的 proxy 是主窗口的那个：刷新标志留给主窗口取
        if !self.is_kid { if let Some(p) = &self.proxy { if p.flag.swap(false, std::sync::atomic::Ordering::AcqRel) { self.need_build = true; } } }
        for id in &self.order { if let Some(n) = self.core.nodes.get_mut(id) { if n.w.pre_frame(now) { self.need_build = true; } } }
        // 子窗口里的点击 / 输入：需要主窗口构建（子窗口的内容在主窗口构建时更新）
        if !self.is_kid && self.kids.want_build() { self.need_build = true; }
        // 子窗口不自己构建：need_build 留着，平台层看到后让主窗口构建
        let tb = prof_on().then(std::time::Instant::now);
        if !self.is_kid { for _ in 0..3 { if !self.need_build { break; } self.need_build = false; self.run_build(cx); } }
        self.prof[0] = tb.map(|t| t.elapsed().as_secs_f64() * 1e3).unwrap_or(0.0);
        // 构建里改了主题 / 强调色（例如设置页的主题下拉）：这一帧剩下的排版与重画立即改用新主题的资源。
        // 否则会拿旧主题的颜色把整页重画一遍，而“已应用”的标记已经更新，之后不再重画——就是 v19 的“半浅半深”。
        if self.theme() != cx.res.theme || self.palette != cx.res.palette {
            let res = self.res();
            let cx2 = Ctx { res: &res, fonts: cx.fonts, scale: cx.scale, now: cx.now, anim: cx.anim, blink_ms: cx.blink_ms };
            return self.frame_rest(&cx2, out);
        }
        self.frame_rest(cx, out)
    }
    /// 一帧里构建之后的部分：排版、滚动、各层更新与合成列表
    fn frame_rest(&mut self, cx: &Ctx, mut out: FrameOut) -> FrameOut {
        let now = cx.now;
        // 返回按钮可用 = 有导航历史
        let can_back = match self.page_back { Some(e) => e, None => !self.history.is_empty() };
        let can_back = can_back && !self.nav_locked;
        if let Some(nv) = &mut self.nav { if nv.back_enabled != can_back { nv.back_enabled = can_back; } }
        let t0 = prof_on().then(std::time::Instant::now);
        self.arrange_shell(cx);
        let taller = self.stretched_h.is_some_and(|h| (h - self.viewport.h).abs() > 0.5);
        if self.need_layout || taller || (self.viewport.w - self.last_layout_w).abs() > 0.01 { self.layout(cx); }
        let t_layout = t0.map(|t| t.elapsed().as_secs_f64() * 1e3);
        self.step_scroll(cx);
        // 浮层需要知道窗口范围（页面坐标）
        let vpl = Rect::new(-self.page_org.0, -self.page_org.1, self.win.0, self.win.1);
        for id in &self.order { if let Some(n) = self.core.nodes.get_mut(id) { n.w.set_viewport(vpl); } }
        // 触屏长按
        if self.touch.active && self.touch.mode == 0 && !self.touch.long && now - self.touch.t0 > 0.55 {
            self.touch.long = true;
            if let Some(t) = self.touch.target { if let Some(txt) = self.core.get(t).and_then(|n| n.tip.clone()) { self.tip_show_for(t, txt, self.touch.start, true, now); } }
        }
        // 动画中的子树层（Expander）：先算出哪些节点在层里（没有动画时什么都不做）
        self.inert_ids.clear();
        for i in 0..self.order.len() {
            let id = self.order[i];
            if self.core.get(id).map(|n| n.cont.is_some() && n.w.child_layer().is_some()).unwrap_or(false) {
                let mut sub = Vec::new();
                self.core.walk(id, &mut sub);
                for k in sub.into_iter().skip(1) { self.inert_ids.insert(k, ()); }
            }
        }
        // 控件自带的合成层（表格表体等）：先更新，页面指纹里就不再含这些内容
        for id in &self.order { if let Some(n) = self.core.nodes.get_mut(id) { n.w.update_layers(cx); } }
        self.update_child_layers(cx);
        let t1 = prof_on().then(std::time::Instant::now);
        self.update_page(cx, &mut out);
        let t_page = t1.map(|t| t.elapsed().as_secs_f64() * 1e3);
        self.update_uo(cx, &mut out);
        // FLUENT_PROF（LetRecovery 补丁 0003 第 20 项附带）：每帧打印构建 / 排版 / 页面 / 外壳各用多少毫秒
        if let (Some(l), Some(p)) = (t_layout, t_page) {
            let (b, u, o, n) = (self.prof[0], self.prof[1], self.prof[2], self.prof[3]);
            eprintln!("FLUENT_PROF build {b:.1} ms, layout {l:.1} ms, page {p:.1} ms, shell {:.1} ms (under {u:.1}, over {o:.1}, pane {n:.1})", u + o + n);
        }
        let mut draws = Vec::with_capacity(16);
        let s = cx.scale;
        let (pw, ph) = (self.px.0 as f32, self.px.1 as f32);
        // 窗口底色（不透明时；云母时为透明，显卡清屏即可）
        let bg = self.bg(cx);
        if bg >> 24 != 0 { draws.push(Draw { layer: LayerId::Under, src: [0, 0, 1, 1], dst: [0.0, 0.0, pw, ph], opacity: 1.0, clip: None, fill: Some(bg) }); }
        // 内容区：按窗格开合动画的 TranslateX 整像素平移
        let sh = (self.shift * s).round();
        draws.push(Draw { layer: LayerId::Under, src: [0, 0, self.px.0 as i32, self.px.1 as i32], dst: [sh, 0.0, sh + pw, ph], opacity: 1.0, clip: Some([0.0, 0.0, pw, ph]), fill: None });
        {
            let (cw, ch) = (self.page_cv.pm.width() as i32, self.page_cv.pm.height() as i32);
            let ox = (self.page_org.0 * s).round();
            let oy = ((self.page_org.1 + self.page_top) * s).round();
            let v = self.viewport;
            let clip = [((v.x + self.shift) * s).round(), (v.y * s).round(), ((v.right() + self.shift) * s).round().min(self.px.0 as f32), (v.bottom() * s).round()];
            draws.push(Draw { layer: LayerId::Page, src: [0, 0, cw, ch], dst: [ox, oy, ox + cw as f32, oy + ch as f32], opacity: 1.0, clip: Some(clip), fill: None });
            // 控件合成层：紧跟页面层（在导航窗格、浮层之下），按 自身裁剪 ∩ 页面视口 裁剪
            self.sub_lids.clear();
            let (po, sub) = (self.page_org, &mut self.sub_lids);
            let inert = &self.inert_ids;
            for id in &self.order {
                // 子树层里的控件：它们的合成层已贴进子树层
                if !inert.is_empty() && inert.contains_key(id) { continue; }
                let Some(n) = self.core.nodes.get_mut(id) else { continue };
                if n.w.comp_layers().is_empty() { continue; }
                let ops: Vec<f32> = (0..n.w.comp_layers().len()).map(|k| n.w.layer_opacity(k, cx.now)).collect();
                for (k, l) in n.w.comp_layers_mut().iter_mut().enumerate() {
                    if l.parts.is_empty() { l.dirty.clear(); continue; }
                    let op = ops.get(k).copied().unwrap_or(1.0);
                    let lid = SUB_LAYER | ((mix(id.0, k as u64) as u32) & 0x0FFF_FFFF);
                    sub.insert(lid, (*id, k));
                    for r in l.dirty.drain(..) { out.dirty.push((LayerId::Pop(lid), r)); }
                    let c = [((po.0 + l.clip.x) * s).round().max(clip[0]), ((po.1 + l.clip.y) * s).round().max(clip[1]), ((po.0 + l.clip.right()) * s).round().min(clip[2]), ((po.1 + l.clip.bottom()) * s).round().min(clip[3])];
                    if c[2] <= c[0] || c[3] <= c[1] { continue; }
                    let (ax, ay) = (((po.0 + l.anchor.0) * s).round(), ((po.1 + l.anchor.1) * s).round());
                    for (src, off) in &l.parts {
                        let (x, y) = (ax + off.0 as f32, ay + off.1 as f32);
                        draws.push(Draw { layer: LayerId::Pop(lid), src: *src, dst: [x, y, x + (src[2] - src[0]) as f32, y + (src[3] - src[1]) as f32], opacity: op, clip: Some(c), fill: None });
                    }
                }
            }
        }
        // 导航窗格：阴影（紧凑 / 最小模式浮起时）+ 窗格层（开合动画 = 合成裁剪宽度 / 平移）
        if self.nav.is_some() {
            let (shadow, (lw, dx, vis), lh) = { let n = self.nav.as_ref().expect("nav"); (n.pane_shadow(cx), n.pane_composite(cx), n.pane_layer().map(|c| (c.pm.height() as i32).min(self.px.1 as i32)).unwrap_or(0)) };
            if let Some((c, op)) = shadow {
                let d = [(c.x * s).round(), (c.y * s).round(), (c.right() * s).round(), (c.bottom() * s).round()];
                self.push_shadow(crate::nav::PANE_SHADOW_Z, 0.0, d, op, cx, &mut out, &mut draws);
            }
            if vis && lh > 0 {
                let dxf = dx as f32;
                draws.push(Draw { layer: LayerId::Pane, src: [0, 0, lw, lh], dst: [dxf, 0.0, dxf + lw as f32, lh as f32], opacity: 1.0, clip: Some([0.0, 0.0, pw, ph]), fill: None });
            }
        }
        let (ofull, lw, rx, rw) = self.over_map;
        if ofull {
            draws.push(Draw { layer: LayerId::Over, src: [0, 0, self.px.0 as i32, self.px.1 as i32], dst: [0.0, 0.0, pw, ph], opacity: 1.0, clip: None, fill: None });
        } else {
            let hh = self.px.1 as i32;
            if lw > 0 { draws.push(Draw { layer: LayerId::Over, src: [0, 0, lw, hh], dst: [0.0, 0.0, lw as f32, ph], opacity: 1.0, clip: None, fill: None }); }
            if rw > 0 { draws.push(Draw { layer: LayerId::Over, src: [lw, 0, lw + rw, hh], dst: [rx as f32, 0.0, (rx + rw) as f32, ph], opacity: 1.0, clip: None, fill: None }); }
        }
        self.update_pops(cx, &mut out, &mut draws);
        self.update_dialog(cx, &mut out, &mut draws);
        self.update_dlg_pops(cx, &mut out, &mut draws);
        // 提示在对话框之上（对话框内容里的控件也有提示；对话框打开时页面不响应悬停，不会出页面的提示）
        self.update_tip(cx, &mut out, &mut draws);
        // 右键菜单画在对话框之上（对话框内容里的输入框也有右键菜单）
        self.update_ctx(cx, &mut out, &mut draws);
        self.update_toasts(cx, &mut out, &mut draws);
        // 窗口上要重新合成的区域：层内容变了的块 + 绘制列表里变了的贴图（新旧位置）
        let mut dmg: Vec<[f32; 4]> = Vec::new();
        for (l, r) in &out.dirty {
            let rf = [r[0] as f32, r[1] as f32, r[2] as f32, r[3] as f32];
            for d in draws.iter().filter(|d| d.layer == *l) {
                let (sw, sh) = ((d.src[2] - d.src[0]).max(1) as f32, (d.src[3] - d.src[1]).max(1) as f32);
                let (kx, ky) = ((d.dst[2] - d.dst[0]) / sw, (d.dst[3] - d.dst[1]) / sh);
                let m = [d.dst[0] + (rf[0] - d.src[0] as f32) * kx - 1.0, d.dst[1] + (rf[1] - d.src[1] as f32) * ky - 1.0, d.dst[0] + (rf[2] - d.src[0] as f32) * kx + 1.0, d.dst[1] + (rf[3] - d.src[1] as f32) * ky + 1.0];
                let b = d.bounds();
                if let Some(x) = super::compose::isect(m, b) { dmg.push(x); }
            }
        }
        let keys: std::collections::HashSet<u64> = draws.iter().map(|d| d.key()).collect();
        let pkeys: std::collections::HashSet<u64> = self.prev_draws.iter().map(|d| d.key()).collect();
        for d in &draws { if !pkeys.contains(&d.key()) { dmg.push(d.bounds()); } }
        for d in &self.prev_draws { if !keys.contains(&d.key()) { dmg.push(d.bounds()); } }
        let (pw, ph) = (self.px.0 as f32, self.px.1 as f32);
        let mut rects: Vec<[i32; 4]> = dmg.iter().filter_map(|r| super::compose::isect(*r, [0.0, 0.0, pw, ph])).map(|r| [r[0].floor() as i32, r[1].floor() as i32, r[2].ceil() as i32, r[3].ceil() as i32]).collect();
        rects = merge_px(rects);
        let area: i64 = rects.iter().map(|r| ((r[2] - r[0]) as i64) * ((r[3] - r[1]) as i64)).sum();
        out.full = area as f32 > pw * ph * 0.6;
        out.present = !rects.is_empty();
        out.damage = if out.full { vec![[0, 0, self.px.0 as i32, self.px.1 as i32]] } else { rects };
        self.prev_draws = draws.clone();
        out.draws = draws;
        self.anim_tail = self.animating_inner(cx);
        out
    }

    fn update_page(&mut self, cx: &Ctx, out: &mut FrameOut) {
        let s = cx.scale;
        let cw = (self.viewport.w * s).round().max(1.0) as u32;
        let full_h = (self.extent.1.max(self.viewport.h) * s).ceil().max(1.0) as u32;
        let ch = full_h.min(CAP_PX);
        if self.page_cv.pm.width() != cw || self.page_cv.pm.height() != ch || (self.page_cv.scale - s).abs() > 1e-6 { self.page_cv = Canvas::new(cw, ch, s); self.page_valid = false; }
        // 过长的页面：缓存视口附近的一段（顶边对齐物理像素）
        if full_h > CAP_PX {
            let cap = CAP_PX as f32 / s;
            let (a, b) = (self.scroll, self.scroll + self.viewport.h);
            if a < self.page_top || b > self.page_top + cap {
                let top = (self.scroll - (cap - self.viewport.h) * 0.5).clamp(0.0, (self.extent.1 - cap).max(0.0));
                self.page_top = (top * s).floor() / s;
                self.page_valid = false;
            }
        } else if self.page_top != 0.0 { self.page_top = 0.0; self.page_valid = false; }
        // 节点指纹比较 → 变化区域（页面坐标）
        let mut rects: Vec<Rect> = Vec::new();
        let mut cur: FxMap<Id, (u64, Rect)> = FxMap::default();
        cur.reserve(self.order.len());
        for id in &self.order {
            // 子树层里的节点：画在层里，页面上不比较（动画结束、离开层时按新节点整块重画）
            if !self.inert_ids.is_empty() && self.inert_ids.contains_key(id) { continue; }
            let Some(n) = self.core.nodes.get(id) else { continue };
            let mut v = V::default();
            n.w.vis(&mut v, cx);
            v.b(n.enabled);
            let key = v.key();
            let b = n.w.bounds();
            match self.prev.get(id) {
                Some(&(k0, b0)) if k0 == key && b0 == b => {}
                // 范围没变：控件能说出变了的几块就只重画那几块（表格的一行、一个表头格、滚动条）
                Some(&(_, b0)) if b0 == b => match n.w.damage(cx) { Some(d) => rects.extend(d), None => rects.push(b) },
                Some(&(_, b0)) => { rects.push(b0); rects.push(b); }
                None => rects.push(b),
            }
            cur.insert(*id, (key, b));
        }
        for (id, (_, b)) in &self.prev { if !cur.contains_key(id) { rects.push(*b); } }
        rects.append(&mut self.core.removed);
        self.prev = cur;
        let pcv_h = ch as f32 / s;
        // 页面画布缓存整页（最多 CAP_PX），但整页作废时（改宽度、切页、换主题）不再一次画完：先只画视口（上下各多 8），
        // 段外的部分滚动露出时再补画（每次多画 96，够几帧滚动用）。拖动改窗口大小时每步只画看得见的部分
        let (ctop, cbot) = (self.page_top, self.page_top + pcv_h);
        let (v0, v1) = (self.scroll.max(ctop), (self.scroll + self.viewport.h).min(cbot));
        // 已画好那一段新加的条（整页作废后的视口、滚动露出的部分）：单独画，上下多画一圈当上下文（见下面的绘制）
        let mut strips: Vec<(f32, f32)> = Vec::new();
        if !self.page_valid {
            let b = ((v0 - 8.0).max(ctop), (v1 + 8.0).min(cbot));
            rects.clear();
            if b.1 > b.0 { strips.push(b); }
            self.page_band = b;
            self.page_valid = true;
        } else {
            let (b0, b1) = self.page_band;
            // 控件的变化：整个在已画好那一段之外的不画（等露出时按当时的样子画）；和这一段相交的照常整块画
            // （不在段边上截断：截断处没有上下文，圆角描边等效果的边缘行会和整页画的不一样）
            if b0 > ctop || b1 < cbot { rects.retain(|r| r.bottom() > b0 && r.y < b1); }
            if v0 < b0 || v1 > b1 {
                let m = 96.0;
                if v1 < b0 - self.viewport.h || v0 > b1 + self.viewport.h {
                    // 跳得很远（拖滚动条、Home / End）：围绕新视口重新开一段，中间的不画
                    let nb = ((v0 - m).max(ctop), (v1 + m).min(cbot));
                    rects.clear();
                    strips.push(nb);
                    self.page_band = nb;
                } else {
                    let nb = (if v0 < b0 { (v0 - m).max(ctop) } else { b0 }, if v1 > b1 { (v1 + m).min(cbot) } else { b1 });
                    if nb.0 < b0 { strips.push((nb.0, b0)); }
                    if nb.1 > b1 { strips.push((b1, nb.1)); }
                    self.page_band = nb;
                }
            }
        }
        let root = page_root(self.page);
        let top_px = (self.page_top * s).round();
        let mut px_rects: Vec<[i32; 4]> = Vec::new();
        for r in rects {
            let x0 = ((r.x * s).floor() as i32).max(0);
            let y0 = (((r.y - self.page_top) * s).floor() as i32).max(0);
            let x1 = ((r.right() * s).ceil() as i32).min(cw as i32);
            let y1 = (((r.bottom() - self.page_top) * s).ceil() as i32).min(ch as i32);
            if x1 > x0 && y1 > y0 { px_rects.push([x0, y0, x1, y1]); }
        }
        for r in merge_px(px_rects) {
            let (w, h) = ((r[2] - r[0]) as u32, (r[3] - r[1]) as u32);
            let mut sc = Canvas::new(w, h, s);
            sc.off = (r[0] as f32, r[1] as f32 + top_px);
            let reg = Rect::new(r[0] as f32 / s, self.page_top + r[1] as f32 / s, w as f32 / s, h as f32 / s);
            self.core.paint(root, &mut sc, cx, reg);
            crate::canvas::xfer(&sc.pm, 0, 0, &mut self.page_cv.pm, r[0], r[1], w as i32, h as i32, false);
            self.stats.page_px += (w * h) as u64;
            out.dirty.push((LayerId::Page, r));
        }
        // 新加的条：上下各多画 32 当上下文，只拷回条本身。条的边界会横穿控件，有些效果（圆角描边、阴影）按画布范围取样，
        // 不带上下文画出来的边缘行和整页画的不一样；多画一圈后条内每一行都和整页画的结果一致，接缝处不留痕迹
        let mctx = (32.0 * s).ceil() as i32;
        for (a, b) in strips {
            let y0 = (((a - self.page_top) * s).floor() as i32).clamp(0, ch as i32);
            let y1 = (((b - self.page_top) * s).ceil() as i32).clamp(0, ch as i32);
            if y1 <= y0 || cw == 0 { continue; }
            let (py0, py1) = ((y0 - mctx).max(0), (y1 + mctx).min(ch as i32));
            let (w, ph) = (cw, (py1 - py0) as u32);
            let mut sc = Canvas::new(w, ph, s);
            sc.off = (0.0, py0 as f32 + top_px);
            let reg = Rect::new(0.0, self.page_top + py0 as f32 / s, w as f32 / s, ph as f32 / s);
            self.core.paint(root, &mut sc, cx, reg);
            crate::canvas::xfer(&sc.pm, 0, y0 - py0, &mut self.page_cv.pm, 0, y0, w as i32, y1 - y0, false);
            self.stats.page_px += (w * ph) as u64;
            out.dirty.push((LayerId::Page, [0, y0, w as i32, y1]));
        }
        // 颜色过渡在画的时候才开始计时，而要不要重画是在画之前判断的：开始过渡以后隔了很久才出下一帧（窗口藏着、电脑卡了一下），
        // 过渡已经结束，指纹和开始前一样，就会停在旧颜色上。所以画完还在动的，下一帧一定重画（LetRecovery 补丁 0007）
        for id in &self.order {
            if let (Some(n), Some(p)) = (self.core.nodes.get(id), self.prev.get_mut(id)) { if n.w.animating(cx.now) { p.0 = !p.0; } }
        }
    }
    /// 底层某个像素的不透明度（测试用）
    #[cfg(test)]
    pub(crate) fn under_pixel(&self, x: u32, y: u32) -> u8 { self.under.pm.pixel(x, y).map_or(0, |p| p.alpha()) }
    /// 底层：内容区（ContentGrid 背景 / 边框 + Header），按未平移的位置画；窗格开合时内容区的 TranslateX 在合成时做。
    /// 窗口底色不在层里（不透明时由合成列表开头的纯色填充给出），所以这一层在动画中不用重画
    fn paint_under(&mut self, sc: &mut Canvas, cx: &Ctx) {
        sc.clear(0);
        if let Some(nav) = &mut self.nav {
            nav.paint_content(sc, cx);
        } else if self.transparent && !self.seamless {
            // 单页 + 云母：内容区铺一层 LayerFill（与 NavigationView 内容区一致）
            let c = draw::col(cx, "LayerFillColorDefaultBrush", 0x80FFFFFF);
            draw::fill_rect(sc, Rect::new(0.0, 0.0, self.win.0, self.win.1), c);
        }
    }
    /// 顶层：汉堡 / 返回按钮、菜单滚动条、页面滚动条（窗格本身是单独的 Pane 层）
    fn paint_over(&mut self, sc: &mut Canvas, cx: &Ctx) {
        sc.clear(0);
        if let Some(nav) = &mut self.nav { nav.paint_overlay(sc, cx); }
        self.vbar.paint(sc, cx);
    }
    /// 底层 / 顶层的局部重绘。窗格开合动画期间：底层（内容区）只在动画开始那一帧因栏宽变化重画一次，
    /// 之后只改合成平移；顶层只有按钮 / 滚动条的状态变化才重画对应的小块
    fn update_uo(&mut self, cx: &Ctx, out: &mut FrameOut) {
        let s = cx.scale;
        let full = std::mem::take(&mut self.uo_full);
        let (mut full_u, mut full_o) = (full, full);
        let mut rects: Vec<Rect> = Vec::new();
        let mut urects: Vec<Rect> = Vec::new();
        let ustatic = self.nav.as_ref().map(|n| n.under_static(cx)).unwrap_or(0) ^ (self.transparent as u64) ^ ((cx.res.theme as u64) << 8);
        if ustatic != self.prev_under_static { full_u = true; self.prev_under_static = ustatic; }
        if !under_fits(&self.under, self.px.0, self.px.1) || (self.under.scale - s).abs() > 1e-6 { full_u = true; }
        if let Some(nav) = &self.nav {
            let nd = nav.shell_damage(cx);
            match self.prev_nav.take() {
                None => { full_u = true; full_o = true; }
                Some(p) => {
                    if p.parts.len() != nd.parts.len() { full_u = true; full_o = true; }
                    if p.size != nd.size { full_o = true; }
                    // 内容区指纹变了：只是窗口宽高变了（与尺寸无关的部分没变）时由下面的边缘条补画，否则整层
                    if p.under != nd.under && p.size == nd.size { full_u = true; }
                    if p.head.0 != nd.head.0 { urects.push(p.head.1); urects.push(nd.head.1); }
                    for (a, b) in nd.parts.iter().zip(p.parts.iter()) { if a.0 != b.0 || a.1 != b.1 { rects.push(a.1); rects.push(b.1); } }
                }
            }
            self.prev_nav = Some(nd);
        }
        let mut v = V::default();
        self.vbar.vis(&mut v, cx);
        let bk = v.key();
        if bk != self.prev_bar { rects.push(crate::vis::inflate(self.vbar.rect, 2.0)); self.prev_bar = bk; }
        let (w, h) = self.px;
        let to_px = |rs: &[Rect]| -> Vec<[i32; 4]> {
            merge_px(rs.iter().filter_map(|r| {
                let x0 = ((r.x * s).floor() as i32).max(0); let y0 = ((r.y * s).floor() as i32).max(0);
                let x1 = ((r.right() * s).ceil() as i32).min(w as i32); let y1 = ((r.bottom() * s).ceil() as i32).min(h as i32);
                if x1 > x0 && y1 > y0 { Some([x0, y0, x1, y1]) } else { None }
            }).collect())
        };
        let all = vec![[0, 0, w as i32, h as i32]];
        let tq = prof_on().then(std::time::Instant::now);
        if full_u {
            // 整层：直接画进层画布（不另开整窗临时画布再拷贝）。画布按容量分配（宽高各留至少 256 像素余量），之后改大小多半不用重新分配
            let mut sc = std::mem::replace(&mut self.under, Canvas::new(1, 1, s));
            if !under_fits(&sc, w, h) || (sc.scale - s).abs() > 1e-6 { sc = Canvas::new(under_cap(w), under_cap(h), s); }
            sc.off = (0.0, 0.0);
            self.paint_under(&mut sc, cx);
            let (cw, ch) = (sc.pm.width(), sc.pm.height());
            self.under = sc;
            self.under_px = (w, h);
            self.stats.uo_px += (cw * ch) as u64;
            out.dirty.push((LayerId::Under, [0, 0, cw as i32, ch as i32]));
        } else {
            // 窗口改了大小：新露出的右边 / 下边（多补 2 个逻辑像素，盖住旧边上的抗锯齿）
            let mut px_rects = to_px(&urects);
            let (uw, uh) = (self.under_px.0 as i32, self.under_px.1 as i32);
            let (wi, hi, m) = (w as i32, h as i32, (2.0 * s).ceil() as i32);
            if uw != wi { let x0 = (uw.min(wi) - m).max(0); if x0 < wi { px_rects.push([x0, 0, wi, hi]); } }
            if uh != hi { let y0 = (uh.min(hi) - m).max(0); if y0 < hi { px_rects.push([0, y0, wi, hi]); } }
            self.under_px = (w, h);
            for r in merge_px(px_rects) {
                let (rw, rh) = ((r[2] - r[0]) as u32, (r[3] - r[1]) as u32);
                let mut sc = Canvas::new(rw, rh, s);
                sc.off = (r[0] as f32, r[1] as f32);
                self.paint_under(&mut sc, cx);
                crate::canvas::xfer(&sc.pm, 0, 0, &mut self.under.pm, r[0], r[1], rw as i32, rh as i32, false);
                self.stats.uo_px += (rw * rh) as u64;
                out.dirty.push((LayerId::Under, r));
            }
        }
        if let Some(t) = tq { self.prof[1] = t.elapsed().as_secs_f64() * 1e3; }
        let tq = prof_on().then(std::time::Instant::now);
        // 顶层图集：左块 = 导航按钮 / 菜单滚动条能到的宽度，右块 = 页面滚动条那一条；两块重叠（窗口很窄）时退回整窗一张
        let map = {
            let lw = self.nav.as_ref().map(|n| (n.overlay_extent() * s).ceil() as i32).unwrap_or(0).clamp(0, w as i32);
            let bar = crate::vis::inflate(self.vbar.rect, 2.0);
            let (rx, rw) = if self.vbar.rect.w > 0.0 && self.vbar.rect.h > 0.0 {
                let x0 = ((bar.x * s).floor() as i32).clamp(0, w as i32);
                (x0, (((bar.right() * s).ceil() as i32).clamp(0, w as i32) - x0).max(0))
            } else { (w as i32, 0) };
            if lw > rx { (true, w as i32, 0, 0) } else { (false, lw, rx, rw) }
        };
        let aw = if map.0 { w } else { ((map.1 + map.3).max(1)) as u32 };
        if map != self.over_map || self.over.pm.width() != aw || self.over.pm.height() != h {
            self.over_map = map;
            self.over = Canvas::new(aw, h, s);
            full_o = true;
        }
        // 窗口像素矩形 → (窗口里的部分, 图集里的 x)
        let (ofull, lw, rx, rw) = self.over_map;
        let split = |r: [i32; 4]| -> Vec<([i32; 4], i32)> {
            if ofull { return vec![(r, r[0])]; }
            let mut v = Vec::new();
            let a = [r[0].max(0), r[1], r[2].min(lw), r[3]];
            if a[2] > a[0] { v.push((a, a[0])); }
            let b = [r[0].max(rx), r[1], r[2].min(rx + rw), r[3]];
            if b[2] > b[0] { v.push((b, lw + (b[0] - rx))); }
            v
        };
        let over_rects = if full_o { all } else { to_px(&rects) };
        for r0 in over_rects {
            for (r, ax) in split(r0) {
                let (rw2, rh) = ((r[2] - r[0]) as u32, (r[3] - r[1]) as u32);
                let mut so = Canvas::new(rw2, rh, s);
                so.off = (r[0] as f32, r[1] as f32);
                self.paint_over(&mut so, cx);
                crate::canvas::xfer(&so.pm, 0, 0, &mut self.over.pm, ax, r[1], rw2 as i32, rh as i32, false);
                self.stats.uo_px += (rw2 * rh) as u64;
                out.dirty.push((LayerId::Over, [ax, r[1], ax + rw2 as i32, r[3]]));
            }
        }
        if let Some(t) = tq { self.prof[2] = t.elapsed().as_secs_f64() * 1e3; }
        let tq = prof_on().then(std::time::Instant::now);
        // 窗格层：只在条目状态 / 布局变化时重画（开合动画中不变）
        if let Some(nav) = &mut self.nav {
            for b in nav.update_pane_layer(cx) {
                self.stats.uo_px += ((b[2] - b[0]).max(0) * (b[3] - b[1]).max(0)) as u64;
                out.dirty.push((LayerId::Pane, b));
            }
        }
        if let Some(t) = tq { self.prof[3] = t.elapsed().as_secs_f64() * 1e3; }
    }
    /// 浮层阴影源图（按 Z、圆角、主题缓存），返回其层号
    fn shadow_layer(&mut self, z: f32, radius: f32, cx: &Ctx, out: &mut FrameOut) -> u32 {
        if (self.shadow_scale - cx.scale).abs() > 1e-6 { self.shadows.clear(); self.shadow_scale = cx.scale; }
        let key = (z.to_bits(), radius.to_bits(), self.theme() as u8);
        if let Some((lid, _)) = self.shadows.get(&key) { return *lid; }
        let src = draw::shadow_src(z, radius, self.theme(), cx.scale);
        let (w, h) = (src.cv.pm.width() as i32, src.cv.pm.height() as i32);
        let lid = self.shadow_next;
        self.shadow_next = self.shadow_next.wrapping_add(1).max(1);
        self.shadows.insert(key, (lid, src));
        out.dirty.push((LayerId::Shadow(lid), [0, 0, w, h]));
        lid
    }
    fn push_shadow(&mut self, z: f32, radius: f32, panel_px: [f32; 4], opacity: f32, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        if z <= 0.0 || opacity <= 0.0 { return; }
        let lid = self.shadow_layer(z, radius, cx, out);
        let key = (z.to_bits(), radius.to_bits(), self.theme() as u8);
        let Some((_, src)) = self.shadows.get(&key) else { return };
        for (sr, dr) in draw::nine(src, panel_px) { draws.push(Draw { layer: LayerId::Shadow(lid), src: sr, dst: dr, opacity, clip: None, fill: None }); }
    }
    /// 窗口像素矩形 r 背后的内容（底层 + 页面）合成出来，给亚克力模糊用
    fn backdrop(&self, r: [i32; 4], bg: u32) -> Option<tiny_skia::Pixmap> {
        let (w, h) = ((r[2] - r[0]).max(1) as u32, (r[3] - r[1]).max(1) as u32);
        let mut pm = tiny_skia::Pixmap::new(w, h)?;
        let draws: Vec<Draw> = self.prev_draws.iter().filter(|d| matches!(d.layer, LayerId::Under | LayerId::Page)).cloned().collect();
        let get = |l: LayerId| -> Option<&tiny_skia::Pixmap> { match l { LayerId::Under => Some(&self.under.pm), LayerId::Page => Some(&self.page_cv.pm), _ => None } };
        // 云母窗口自己没有底色，取样时用云母的后备色（SolidBackgroundFillColorBase）；固定用浅色的话，深色主题里浮层会发灰
        let bg = if bg >> 24 != 0 { bg } else if self.theme() == Theme::Dark { 0xFF20_2020 } else { 0xFFF3_F3F3 };
        super::compose::compose_cpu(&mut pm, (r[0], r[1]), r, bg, &draws, &get);
        Some(pm)
    }
    /// 亚克力取样：窗口像素矩形 px 背后的内容（多取一圈约 2σ 再模糊、再裁回：边缘不会因为夹取出现条纹），按 key 的亚克力参数调色、加噪点
    fn bake_acrylic(&self, cx: &Ctx, key: &str, px: [i32; 4]) -> Option<tiny_skia::Pixmap> {
        let s = cx.scale;
        let m = (30.0 * s) as i32;
        let big = [px[0] - m, px[1] - m, px[2] + m, px[3] + m];
        let bg = self.bg(cx);
        self.backdrop(big, bg).and_then(|mut b| {
            draw::blur(&mut b, 30.0 * s * 0.5);
            let mut out = tiny_skia::Pixmap::new((px[2] - px[0]).max(1) as u32, (px[3] - px[1]).max(1) as u32)?;
            crate::canvas::xfer(&b, m, m, &mut out, 0, 0, px[2] - px[0], px[3] - px[1], false);
            draw::acrylic_bake(cx, key, out, (px[0], px[1]))
        })
    }
    fn update_pops(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        for p in self.pops.values_mut() { p.seen = false; }
        let org = self.page_org;
        let ids: Vec<(Id, (f32, f32))> = self.order.iter().map(|i| (*i, org)).collect();
        self.pops_of(&ids, cx, out, draws);
    }
    /// 对话框自定义内容里的浮层（下拉等）：画在对话框之上（面板坐标 → 窗口坐标）。之后清掉这一帧没出现的浮层
    fn update_dlg_pops(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let ids: Vec<(Id, (f32, f32))> = match &self.dlg { Some(d) if d.body.is_some() && !d.d.hiding() => { let o = (d.d.panel.x, d.d.panel.y); d.nodes.iter().map(|i| (*i, o)).collect() } _ => Vec::new() };
        if !ids.is_empty() { self.pops_of(&ids, cx, out, draws); }
        self.pops.retain(|_, p| p.seen);
    }
    fn pops_of(&mut self, ids: &[(Id, (f32, f32))], cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let s = cx.scale;
        let specs: Vec<(Id, (f32, f32), LayerSpec, Option<(f32, bool)>)> = ids.iter().filter_map(|(id, o)| self.core.get(*id).and_then(|n| n.w.layer(cx).map(|sp| (*id, *o, sp, n.w.layer_cap(cx))))).collect();
        for (id, org, sp, cap) in specs {
            let key = mix(sp.key, (self.theme() as u64) << 40 ^ s.to_bits() as u64);
            let (w, h) = ((sp.rect.w * s).ceil().max(1.0) as u32, (sp.rect.h * s).ceil().max(1.0) as u32);
            let need = match self.pops.get(&id) { Some(p) => p.key != key || p.cv.pm.width() != w || p.cv.pm.height() != h, None => true };
            if need {
                let mut cv = Canvas::new(w, h, s);
                cv.off = ((sp.rect.x * s).round(), (sp.rect.y * s).round());
                let mut acr = self.pops.get_mut(&id).and_then(|p| p.acr.take());
                if sp.acrylic {
                    // 面板背后的窗口像素（多取一圈约 2σ 再模糊、再裁回面板：边缘不会因为夹取出现条纹）。按面板位置缓存：悬停等内容变化不必重新模糊
                    let px = [((sp.panel.x + org.0) * s).round() as i32, ((sp.panel.y + org.1) * s).round() as i32, ((sp.panel.right() + org.0) * s).round() as i32, ((sp.panel.bottom() + org.1) * s).round() as i32];
                    let ak = { let mut v = V::default(); for x in px { v.u(x as u64); } v.u(self.theme() as u64).f(s); v.key() };
                    if acr.as_ref().map(|a| a.0 != ak).unwrap_or(true) {
                        acr = self.bake_acrylic(cx, "ComboBoxDropDownBackground", px).map(|b| (ak, b));
                    }
                    draw::acrylic_fill(&mut cv, cx, "ComboBoxDropDownBackground", sp.panel, sp.radius, acr.as_ref().map(|a| &a.1));
                }
                if let Some(n) = self.core.get_mut(id) { n.w.paint_layer(&mut cv, cx); }
                self.stats.pop_px += (w * h) as u64;
                let lid = lid_of(id);
                out.dirty.push((LayerId::Pop(lid), [0, 0, w as i32, h as i32]));
                self.pops.insert(id, PopLayer { cv, key, lid, seen: true, acr });
            }
            let lid = match self.pops.get_mut(&id) { Some(p) => { p.seen = true; p.lid } None => continue };
            let ox = ((sp.rect.x + org.0 + sp.dx) * s).round();
            let oy = ((sp.rect.y + org.1 + sp.dy) * s).round();
            let vis = Rect::new(sp.clip.x + org.0 + sp.dx, sp.clip.y + org.1 + sp.dy, sp.clip.w, sp.clip.h);
            let clip = [(vis.x * s).round(), (vis.y * s).round(), (vis.right() * s).round(), (vis.bottom() * s).round()];
            // 阴影跟着可见的面板部分走
            let pv = crate::vis::intersects(sp.panel, sp.clip).then(|| {
                let a = Rect::new(sp.panel.x.max(sp.clip.x), sp.panel.y.max(sp.clip.y), 0.0, 0.0);
                let b = (sp.panel.right().min(sp.clip.right()), sp.panel.bottom().min(sp.clip.bottom()));
                [((a.x + org.0 + sp.dx) * s).round(), ((a.y + org.1 + sp.dy) * s).round(), ((b.0 + org.0 + sp.dx) * s).round(), ((b.1 + org.1 + sp.dy) * s).round()]
            });
            if let Some((cap, cap_bottom)) = cap.filter(|c| c.0 > 0.0) {
                // 靠近目标的一条边（含圆角）不动，其余部分按 dy 平移（MenuPopupThemeTransition：边框 ScaleY 0.5→1、内容滑出）
                let pb = Rect::new(sp.panel.x + org.0, sp.panel.y + org.1, sp.panel.w, sp.panel.h);
                let rc = |r: Rect| [(r.x * s).round(), (r.y * s).round(), (r.right() * s).round(), (r.bottom() * s).round()];
                let (strip, rest, shown) = if cap_bottom {
                    (Rect::new(pb.x, pb.bottom() - cap, pb.w, cap), Rect::new(vis.x, vis.y, vis.w, (pb.bottom() - cap - vis.y).max(0.0)), Rect::new(pb.x, vis.y, pb.w, (pb.bottom() - vis.y).max(0.0)))
                } else {
                    (Rect::new(pb.x, pb.y, pb.w, cap), Rect::new(vis.x, pb.y + cap, vis.w, (vis.bottom() - pb.y - cap).max(0.0)), Rect::new(pb.x, pb.y, pb.w, (vis.bottom() - pb.y).max(0.0)))
                };
                self.push_shadow(sp.shadow, sp.radius, rc(shown), sp.opacity, cx, out, draws);
                let (ux, uy) = (((sp.rect.x + org.0 + sp.dx) * s).round(), ((sp.rect.y + org.1) * s).round());
                draws.push(Draw { layer: LayerId::Pop(lid), src: [0, 0, w as i32, h as i32], dst: [ox, oy, ox + w as f32, oy + h as f32], opacity: sp.opacity, clip: Some(rc(rest)), fill: None });
                draws.push(Draw { layer: LayerId::Pop(lid), src: [0, 0, w as i32, h as i32], dst: [ux, uy, ux + w as f32, uy + h as f32], opacity: sp.opacity, clip: Some(rc(strip)), fill: None });
                continue;
            }
            if let Some(pv) = pv { self.push_shadow(sp.shadow, sp.radius, pv, sp.opacity, cx, out, draws); }
            draws.push(Draw { layer: LayerId::Pop(lid), src: [0, 0, w as i32, h as i32], dst: [ox, oy, ox + w as f32, oy + h as f32], opacity: sp.opacity, clip: Some(clip), fill: None });
        }
    }

    // ── 提示 ─────────────────────────────────────────────
    fn tip_hide(&mut self, now: f64) { if self.tip.shown.is_some() && self.tip.hide.is_none() { self.tip.hide = Some(now); } self.tip.node = None; }
    fn tip_show_for(&mut self, id: Id, text: String, at: (f32, f32), touch: bool, now: f64) {
        let anchor = self.core.get(id).map(|n| n.w.rect()).unwrap_or_default();
        let (ox, oy) = self.org_of(id);
        let anchor = Rect::new(anchor.x + ox, anchor.y + oy, anchor.w, anchor.h);
        self.tip.node = Some(id); self.tip.text = text; self.tip.anchor = anchor; self.tip.at = at; self.tip.shown = Some(now); self.tip.hide = None; self.tip.cv = None; self.tip.touch = touch;
    }
    /// 提示：按 DefaultToolTipStyle（ToolTip_themeresources.xaml:43-75）与 ToolTip_Partial.cpp：
    /// - 背景 ToolTipBackgroundBrush = AcrylicInAppFillColorDefaultBrush（应用内亚克力，取样窗口内容），BackgroundSizing=InnerBorderEdge；
    ///   边框 SurfaceStrokeColorFlyoutBrush 1、圆角 ControlCornerRadius、内边距 ToolTipBorderPadding 9,6,9,8、字号 12、最宽 320 折行（ext_b/tooltip.rs 测量与绘制）；
    /// - 阴影：Open 时对 LayoutRoot 调用 ApplyElevationEffect（:634-652）；投影模式下 depth 0、baseElevation 16（WinUI 3 用投影模式，见 shadow.rs）；
    /// - 位置：鼠标打开时停靠在指针点上，外扩 DEFAULT_MOUSE_OFFSET 20（触屏 44，且停靠点上移 5），放在上方、水平居中，放不下翻到下方（:1066-1290）；
    /// - 开 / 关：FadeIn / FadeOutThemeAnimation（模板 :59-66）。时长是系统动画库（uxtheme）的值，muxc 源码里没有：取 WinJS Animations.js
    ///   里同一套 PVL 参数（fadeIn 250 ms 线性、fadeOut 167 ms 线性）。
    fn update_tip(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let now = cx.now;
        let s = cx.scale;
        // 悬停满 0.5 秒显示
        if self.tip.shown.is_none() && !self.touch.active {
            if let Some(id) = self.tip.node {
                if now - self.tip.since >= 0.5 { if let Some(t) = self.core.get(id).and_then(|n| n.tip.clone()) { let at = self.mouse; self.tip_show_for(id, t, at, false, now); } }
            }
        }
        let Some(t0) = self.tip.shown else { return };
        let (fin, fout) = (TIP_FADE_IN, TIP_FADE_OUT);
        let op = match self.tip.hide {
            Some(h) => { let o0 = if cx.anim { ((h - t0) / fin).clamp(0.0, 1.0) as f32 } else { 1.0 }; if cx.anim { o0 * (1.0 - ((now - h) / fout).clamp(0.0, 1.0) as f32) } else { 0.0 } }
            None => if cx.anim { ((now - t0) / fin).clamp(0.0, 1.0) as f32 } else { 1.0 },
        };
        if self.tip.hide.is_some() && op <= 0.0 { self.tip.shown = None; self.tip.hide = None; self.tip.cv = None; return; }
        let mut tt = crate::ext_b::tooltip::ToolTip::new(&self.tip.text);
        let (pw, ph) = tt.measure(cx);
        let mode = if self.tip.touch { crate::ext_b::tooltip::InputMode::Touch } else { crate::ext_b::tooltip::InputMode::Mouse };
        let (ax, ay) = (self.tip.at.0, self.tip.at.1 + if self.tip.touch { -5.0 } else { 0.0 });
        tt.place(Rect::new(ax, ay, 0.0, 0.0), mode, Some(Rect::new(0.0, 0.0, self.win.0, self.win.1)));
        let panel = Rect::new(lr(tt.rect.x, s), lr(tt.rect.y, s), pw, ph);
        let (w, h) = ((pw * s).ceil() as u32, (ph * s).ceil() as u32);
        let px = [(panel.x * s).round() as i32, (panel.y * s).round() as i32, (panel.x * s).round() as i32 + w as i32, (panel.y * s).round() as i32 + h as i32];
        let key = mix(mix(crate::app::core::hash_str(&self.tip.text), (pw.to_bits() as u64) << 32 | ph.to_bits() as u64), ((px[0] as u64) << 32 | px[1] as u32 as u64) ^ ((self.theme() as u64) << 62));
        if self.tip.cv.is_none() || self.tip.key != key {
            let mut cv = Canvas::new(w, h, s);
            let local = Rect::new(0.0, 0.0, pw, ph);
            tt.rect = local;
            let (bt, cr) = tt.frame(cx);
            let baked = self.bake_acrylic(cx, "ToolTipBackgroundBrush", px);
            draw::acrylic_fill_in(&mut cv, cx, "ToolTipBackgroundBrush", local, local.deflate(bt), (cr[0] - bt[0]).max(0.0), baked.as_ref());
            tt.paint_content(&mut cv, cx);
            self.tip.cv = Some(cv); self.tip.key = key;
            out.dirty.push((LayerId::Pop(TIP_LAYER), [0, 0, w as i32, h as i32]));
        }
        self.tip.panel = panel;
        let d = [px[0] as f32, px[1] as f32, px[0] as f32 + w as f32, px[1] as f32 + h as f32];
        let cr = tt.frame(cx).1[0];
        self.push_shadow(crate::ext_b::tooltip::SHADOW_Z, cr, d, op, cx, out, draws);
        draws.push(Draw { layer: LayerId::Pop(TIP_LAYER), src: [0, 0, w as i32, h as i32], dst: d, opacity: op, clip: None, fill: None });
    }

    // ── TextBox 右键菜单 ─────────────────────────────────
    /// 右键菜单是否打开着（淡出中不算）
    pub fn context_open(&self) -> bool { self.ctx.as_ref().map(|m| m.closing.is_none()).unwrap_or(false) }
    fn ctx_dismiss(&mut self, now: f64, anim: bool) {
        if !anim { self.ctx = None; return; }
        if let Some(m) = self.ctx.as_mut() { if m.closing.is_none() { m.closing = Some(now); } }
    }
    /// 鼠标右键按下：关掉已打开的右键菜单
    pub fn right_down(&mut self, cx: &Ctx) { self.tip_hide(cx.now); self.ctx_dismiss(cx.now, cx.anim); }
    /// Alt+F8 按住显示密码（PasswordBox_Partial.cpp:369-388 OnKeyDown：F8 且 Alt 按下 → RevealPassword(TRUE)；
    /// :349-361 OnKeyUp：F8 抬起 → RevealPassword(FALSE)）。只对有焦点、可用、带显示密码按钮（PasswordRevealMode=Peek）的
    /// 密码框起作用；正按着显示密码按钮时 F8 抬起不收回。返回是否处理了
    pub fn password_peek(&mut self, on: bool) -> bool {
        let Some(f) = self.focus else { return false };
        let Some(n) = self.core.nodes.get_mut(&f) else { return false };
        let Some(w) = super::widgets::text_input_mut(n.w.as_mut()) else { return false };
        let t = &mut w.t;
        if !t.password || !t.reveal_button || !t.enabled { return false; }
        if on { t.revealed = true; } else if !t.rev_pressed { t.revealed = false; }
        true
    }
    /// 有焦点的输入框允许输入法（密码框关闭输入法：与 PasswordBox 相同，组字串不显示在屏幕上）
    pub fn ime_allowed(&self) -> bool {
        self.focus.and_then(|id| self.core.get(id)).and_then(|n| super::widgets::text_input(n.w.as_ref())).map(|w| !w.t.password).unwrap_or(true)
    }
    /// 打开 TextBox 右键菜单（TextCommandBarFlyout，命令集合与顺序见 menu.rs）。at：右键抬起处（窗口 DIP）；None = 键盘（Shift+F10 / 菜单键），
    /// 在插入点下方打开。鼠标打开时先按 TextBox 的规则移动插入点（点在选区外才移动）。没有可用命令时不打开，返回 false。
    /// 对话框打开时只认对话框自定义内容里的输入框（页面在遮罩下面，不能响应）。
    pub fn context_menu(&mut self, at: Option<(f32, f32)>, cx: &Ctx) -> bool {
        self.ctx_diag.clear();
        self.ctx = None;
        self.tip_hide(cx.now);
        let node = if let Some(d) = &self.dlg {
            if d.d.hiding() { None } else {
                let o = (d.d.panel.x, d.d.panel.y);
                match at {
                    Some((x, y)) => d.nodes.iter().rev().copied().find(|i| self.core.get(*i).map(|n| n.enabled && n.w.interactive() && n.w.hit(x - o.0, y - o.1)).unwrap_or(false)),
                    None => self.focus.filter(|f| d.nodes.contains(f)),
                }
            }
        } else { match at { Some((x, y)) => self.hit(x, y), None => self.focus } };
        let Some(node) = node else { self.ctx_diag = format!("{} 处没有控件", if at.is_some() { "指针" } else { "焦点" }); return false };
        let ok = self.core.get(node).map(|n| n.enabled && super::widgets::text_input(n.w.as_ref()).is_some()).unwrap_or(false);
        if !ok {
            // 自定义控件可以有自己的右键菜单（Control::context_open）
            let (ox, oy) = self.org_of(node);
            let opened = self.core.nodes.get_mut(&node).map(|n| n.enabled && n.w.context_open(at.map(|(x, y)| (x - ox, y - oy)), cx)).unwrap_or(false);
            if opened {
                self.ctx_diag = format!("目标 {:?} 打开了自己的右键菜单", node);
                if self.focus != Some(node) { self.set_focus(Some(node), false, cx); }
                self.need_build = true;
                return true;
            }
            self.ctx_diag = format!("目标 {:?} 不是可用的输入框", node);
            return false;
        }
        if self.focus != Some(node) { self.set_focus(Some(node), false, cx); if let Some(d) = self.dlg.as_mut() { d.d.set_btn_focus(None, false); } }
        let can_paste = (self.host.clip_get)().map(|t| !t.is_empty()).unwrap_or(false);
        let (ox, oy) = self.org_of(node);
        let Some(w) = self.core.nodes.get_mut(&node).and_then(|n| super::widgets::text_input_mut(n.w.as_mut())) else { return false };
        if let Some((x, y)) = at { w.t.context_click(cx, x - ox, y - oy); }
        use crate::menu::Cmd;
        let t = &w.t;
        let mut cmds = Vec::new();
        if t.password {
            // 密码框只有粘贴 / 全选（TextCommandBarFlyout.cpp:496-511 GetPasswordBoxButtonsToAdd）
            if can_paste { cmds.push(Cmd::Paste); }
            if !t.text.is_empty() { cmds.push(Cmd::SelectAll); }
        } else {
            if t.sel_len() > 0 { cmds.push(Cmd::Cut); cmds.push(Cmd::Copy); }
            if can_paste { cmds.push(Cmd::Paste); }
            if t.can_undo() { cmds.push(Cmd::Undo); }
            if t.can_redo() { cmds.push(Cmd::Redo); }
            if !t.text.is_empty() { cmds.push(Cmd::SelectAll); }
        }
        let caret = t.caret_rect(cx);
        self.need_build = true;
        self.ctx_diag = format!("输入框 {:?}{}：文字 {} 字、选中 {}、剪贴板有文字 {}、可撤消 {}、可恢复 {} → 命令 {:?}", node, if t.password { "（密码）" } else { "" }, t.text.chars().count(), t.sel_len(), can_paste, t.can_undo(), t.can_redo(), cmds);
        // 与 TextCommandBarFlyout 相同：没有可用命令就不弹（TextCommandBarFlyout.cpp Opened 里 Hide()）
        if cmds.is_empty() { return false; }
        let mut menu = crate::menu::Menu::new(&cmds, crate::i18n::current().starts_with("zh"));
        menu.layout(cx);
        let (mw, mh) = menu.size;
        let (ax, ay) = at.unwrap_or((caret.x + ox, caret.bottom() + oy));
        // 放在指针右下；右 / 下放不下就翻到左 / 上（与旧版运行时 open_menu 相同，只是限制在窗口内）
        let (ww, wh) = self.win;
        let x = if ax + mw > ww { (ax - mw).max(0.0) } else { ax };
        let y = if ay + mh > wh { (ay - mh).max(0.0) } else { ay };
        self.ctx = Some(CtxMenu { node, menu, at: (x, y), t0: cx.now, closing: None, cv: None, key: 0, acr: None, mid_anim: false });
        true
    }
    /// 右键菜单打开时的输入；返回 true 表示已处理（不再往下传）
    fn ctx_input(&mut self, ev: &Input, cx: &Ctx) -> bool {
        let now = cx.now;
        let Some(m) = self.ctx.as_mut() else { return false };
        let (ax, ay) = m.at;
        let inside = |x: f32, y: f32| Rect::new(ax, ay, m.menu.size.0, m.menu.size.1).contains(x, y);
        match *ev {
            Input::Move(x, y) => {
                let h = m.menu.hit(x - ax, y - ay);
                let over = inside(x, y);
                if over || m.menu.hover.is_some() && h.is_none() && m.menu.pressed.is_none() { m.menu.hover = h; }
                if over { self.cursor = 0; if let Some(o) = self.hover.take() { self.send(o, &Input::Leave, cx); } return true; }
                false
            }
            Input::Down(x, y, _) => {
                if inside(x, y) { m.menu.pressed = m.menu.hit(x - ax, y - ay); return true; }
                self.ctx_dismiss(now, cx.anim);
                false
            }
            Input::Up(x, y) => {
                let p = m.menu.pressed.take();
                if let Some(i) = p { if m.menu.hit(x - ax, y - ay) == Some(i) { self.ctx_exec(i, cx); } return true; }
                inside(x, y)
            }
            Input::Leave => { m.menu.hover = None; m.menu.pressed = None; false }
            Input::Wheel(..) | Input::Blur => { self.ctx_dismiss(now, cx.anim); false }
            Input::Key { vk, down, .. } => {
                if down {
                    let n = m.menu.items.len();
                    match vk {
                        0x1B => self.ctx_dismiss(now, cx.anim),
                        0x26 | 0x28 if n > 0 => { m.menu.hover = Some(match (m.menu.hover, vk) { (None, 0x28) => 0, (None, _) => n - 1, (Some(i), 0x28) => (i + 1) % n, (Some(i), _) => (i + n - 1) % n }); }
                        0x0D | 0x20 => { if let Some(i) = m.menu.hover { self.ctx_exec(i, cx); } }
                        _ => {}
                    }
                }
                true
            }
            Input::Char(_) | Input::Ime(_) | Input::ImeComp(..) => true,
        }
    }
    /// 执行菜单命令（剪切 / 复制 / 粘贴 / 撤消 / 恢复 / 全选），然后关闭菜单
    fn ctx_exec(&mut self, i: usize, cx: &Ctx) {
        let Some((node, cmd)) = self.ctx.as_ref().and_then(|m| m.menu.items.get(i).map(|it| (m.node, it.cmd))) else { return };
        self.ctx_dismiss(cx.now, cx.anim);
        let host = &self.host;
        if let Some(n) = self.core.nodes.get_mut(&node) {
            if let Some(w) = super::widgets::text_input_mut(n.w.as_mut()) { w.exec(cmd, host); }
            if n.w.take_changed() { n.ev.changed = true; }
        }
        self.need_build = true;
    }
    /// 右键菜单浮层：背景 = AcrylicBackgroundFillColorDefaultBrush 亚克力（旧版运行时取它的 FallbackColor；WinUI 是系统亚克力 DesktopAcrylicBackdrop），
    /// 边框 / 条目 / 快捷键文字由 menu.rs 画；阴影 = OuterOverflowContentRootV2 的 ThemeShadow，Translation Z 32（CommandBarFlyout_themeresources.xaml:1008、:1064）；
    /// 打开 / 关闭 = OpeningOpacityStoryboard / ClosingOpacityStoryboard，Opacity 0↔1、ControlFasterAnimationDuration、线性（:656-663）。
    /// 右键菜单以 Standard 模式打开时 m_commandBarFlyoutIsOpening 让展开态不带过渡（CommandBarFlyout.cpp:182-198、CommandBarFlyoutCommandBar.cpp:121），所以只有淡入。
    fn update_ctx(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let Some(mut m) = self.ctx.take() else { return };
        if !self.core.nodes.contains_key(&m.node) { return; }
        let now = cx.now;
        let s = cx.scale;
        let fade = match cx.res.get("ControlFasterAnimationDuration") { Some(crate::res::R::Str(v)) => crate::anim::parse_duration(v).unwrap_or(0.0), _ => 0.0 };
        let op = match m.closing {
            Some(tc) => if cx.anim && fade > 0.0 { 1.0 - ((now - tc) / fade).clamp(0.0, 1.0) as f32 } else { 0.0 },
            None => if cx.anim && fade > 0.0 { ((now - m.t0) / fade).clamp(0.0, 1.0) as f32 } else { 1.0 },
        };
        if m.closing.is_some() && op <= 0.0 { return; }
        let (pw, ph) = m.menu.size;
        let (w, h) = ((pw * s).ceil() as u32, (ph * s).ceil() as u32);
        let px = [(m.at.0 * s).round() as i32, (m.at.1 * s).round() as i32, (m.at.0 * s).round() as i32 + w as i32, (m.at.1 * s).round() as i32 + h as i32];
        let bt = crate::ui::lr_thick(cx.res.get("CommandBarFlyoutBorderThemeThickness").and_then(|r| cx.res.v_thick(crate::res::Val::R(r))).unwrap_or([1.0; 4]), s);
        let cr = cx.res.get("OverlayCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).unwrap_or([8.0; 4]);
        let hk = m.menu.hover.map(|v| v as u64 + 1).unwrap_or(0) | m.menu.pressed.map(|v| v as u64 + 1).unwrap_or(0) << 16;
        let akey = mix(((px[0] as u64) << 32) | px[1] as u32 as u64, ((w as u64) << 32 | h as u64) ^ ((self.theme() as u64) << 62));
        let key = mix(akey, hk);
        // 条目底色过渡（BrushTransition 83 ms）在两帧之间结束时，再画一次终态（mid_anim：上次是在过渡途中画的）
        if m.cv.is_none() || m.key != key || m.menu.animating(now) || m.mid_anim {
            if m.acr.as_ref().map(|a| a.0 != akey).unwrap_or(true) { m.acr = self.bake_acrylic(cx, "AcrylicBackgroundFillColorDefaultBrush", px).map(|p| (akey, p)); }
            let mut cv = Canvas::new(w, h, s);
            let local = Rect::new(0.0, 0.0, pw, ph);
            draw::acrylic_fill_in(&mut cv, cx, "AcrylicBackgroundFillColorDefaultBrush", local, local.deflate(bt), (cr[0] - bt[0]).max(0.0), m.acr.as_ref().map(|a| &a.1));
            m.menu.paint(&mut cv, cx, true);
            m.mid_anim = m.menu.animating(now);
            m.cv = Some(cv); m.key = key;
            out.dirty.push((LayerId::Pop(CTX_LAYER), [0, 0, w as i32, h as i32]));
        }
        let d = [px[0] as f32, px[1] as f32, px[2] as f32, px[3] as f32];
        self.push_shadow(crate::shadow::elevation_z(0), cr[0], d, op, cx, out, draws);
        draws.push(Draw { layer: LayerId::Pop(CTX_LAYER), src: [0, 0, w as i32, h as i32], dst: d, opacity: op, clip: None, fill: None });
        self.ctx = Some(m);
    }

    // ── 对话框 ───────────────────────────────────────────
    fn update_dialog(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let s = cx.scale;
        let win = self.win;
        let theme = self.theme();
        let Some(d) = self.dlg.as_mut() else { return };
        // 第一帧画完了：弹出动画从现在开始
        if !d.started && d.cv.is_some() { d.started = true; d.d.begin_show(cx); }
        if d.d.done(cx.now, cx.anim) {
            if let Some(r) = d.result { self.dlg_result = Some((d.id, r)); self.need_build = true; }
            let restore = d.body.map(|_| d.prev_focus);
            self.dlg = None;
            // 自定义内容对话框关闭后，焦点回到打开前的控件（还在的话）
            if let Some(pf) = restore { let pf = pf.filter(|i| self.core.nodes.contains_key(i)); self.set_focus(pf, false, cx); }
            return;
        }
        // 自定义内容：按最大内容宽度测量 → 定面板 → 按实际内容宽度再量高度 → 排列（面板坐标）
        d.d.step_scroll(cx.now);
        if let Some(b) = d.body {
            let maxw = d.d.max_content_w(cx);
            let (bw, bh) = self.core.measure(b, maxw, cx);
            d.d.body = Some((bw, bh));
            d.d.layout(cx, win);
            let cw = d.d.body_rect.w;
            if (cw - bw).abs() > 0.5 {
                let (_, h2) = self.core.measure(b, cw, cx);
                if (h2 - bh).abs() > 0.5 { d.d.body = Some((bw, h2)); d.d.layout(cx, win); }
            }
            self.core.arrange(b, d.d.body_rect, cx);
            d.nodes.clear();
            self.core.walk(b, &mut d.nodes);
            // 浮层（下拉等）按窗口范围定位：窗口在面板坐标里的位置
            let vp = Rect::new(-d.d.panel.x, -d.d.panel.y, win.0, win.1);
            for id in &d.nodes { if let Some(n) = self.core.nodes.get_mut(id) { n.w.set_viewport(vp); n.w.update_layers(cx); } }
        } else {
            d.d.layout(cx, win);
        }
        let (op, sc) = d.d.anim(cx);
        let p = d.d.panel;
        // 自定义内容的离屏层：覆盖的面板区域 reg（不滚动时 = DialogSpace 第 0 行；滚动时 = 整段内容，按当前滚动量的位置）与贴到面板上的可见区 view。
        // 指纹里的位置都相对 reg，所以只滚动时指纹不变、内容不重画，每帧只贴可见的一段（与页面滚动同一思路）
        let scrolling = d.d.scroll_max > 0.0;
        let reg = if scrolling { Rect::new(d.d.row.x, d.d.body_rect.y, d.d.row.w, d.d.body_rect.h) } else { d.d.row };
        let view = if scrolling { Rect::new(d.d.row.x, d.d.body_view.y, d.d.row.w, d.d.body_view.h) } else { d.d.row };
        let (rx0, ry0) = ((reg.x * s).round() as i32, (reg.y * s).round() as i32);
        let (rx1, ry1) = (((reg.x + reg.w) * s).round() as i32, ((reg.y + reg.h) * s).round() as i32);
        let mut parts: FxMap<Id, (u64, Rect)> = FxMap::default();
        // 控件自带合成层（表格）时不按块重画：层里的变化不在控件范围的比较里
        let mut layered = false;
        let body_key = if d.body.is_some() {
            let mut all = V::default();
            all.f(reg.w).f(reg.h).f(s).u(theme as u64);
            parts.reserve(d.nodes.len());
            for id in &d.nodes {
                if let Some(n) = self.core.get(*id) {
                    let mut v = V::default();
                    n.w.vis(&mut v, cx);
                    let r = n.w.rect();
                    v.r(Rect::new(r.x - reg.x, r.y - reg.y, r.w, r.h)).b(n.enabled);
                    // 控件自带合成层（表格的表体与滚动条）：块的位置、裁剪，以及这一帧改过的块
                    for l in n.w.comp_layers() {
                        layered = true;
                        v.f(l.anchor.0 - reg.x).f(l.anchor.1 - reg.y).r(Rect::new(l.clip.x - reg.x, l.clip.y - reg.y, l.clip.w, l.clip.h)).u(l.parts.len() as u64).u(l.dirty.len() as u64);
                        for (src, off) in &l.parts { v.u(src[0] as u64).u(src[1] as u64).u(src[2] as u64).u(src[3] as u64).u(off.0 as u64).u(off.1 as u64); }
                    }
                    let (k, b) = (v.key(), n.w.bounds());
                    all.u(k);
                    parts.insert(*id, (k, Rect::new(b.x - reg.x, b.y - reg.y, b.w, b.h)));
                }
            }
            all.key()
        } else { 0 };
        let panel_key = {
            let mut v = V::default();
            for (b, _) in &d.d.buttons { b.vis(&mut v, cx.now); }
            v.f(p.w).f(p.h).f(s).u(theme as u64).s(&d.d.title).s(&d.d.content);
            v.f(d.d.scroll); d.d.sbar.vis(&mut v, cx);
            // 内容层的大小或位置变了：整块重画
            v.u(rx0 as u64).u(ry0 as u64).u(rx1 as u64).u(ry1 as u64);
            v.key()
        };
        let key = { let mut v = V::default(); v.u(panel_key).u(body_key); v.key() };
        let (w, h) = ((p.w * s).round().max(1.0) as u32, (p.h * s).round().max(1.0) as u32);
        let fits = d.cv.as_ref().map(|c| c.pm.width() == w && c.pm.height() == h).unwrap_or(false);
        // 自定义内容对话框关闭动画期间不再重画面板（内容可能已被应用撤掉）
        let frozen = d.body.is_some() && d.d.hiding() && fits;
        // 面板没变、只是内容里几个控件变了（最常见的是进度条、转圈，每帧都在变）：只重画那几块、只上传那几块。
        // 以前整块面板连文字带按钮每帧重画一遍，高分屏上一帧要十几毫秒，对话框一打开就掉帧（LetRecovery 补丁 0005）
        let mut patched = false;
        if let (Some(body), false, true) = (d.body, frozen, fits && d.key != key && d.panel_key == panel_key && !layered && !d.parts.is_empty()) {
            let (bw, bh) = (rx1 - rx0, ry1 - ry0);
            let mut px: Vec<[i32; 4]> = Vec::new();
            let mut add = |r: Rect| {
                let c = [((r.x * s).floor() as i32).max(0), ((r.y * s).floor() as i32).max(0), ((r.right() * s).ceil() as i32).min(bw), ((r.bottom() * s).ceil() as i32).min(bh)];
                if c[2] > c[0] && c[3] > c[1] { px.push(c); }
            };
            for (id, (k, b)) in &parts {
                match d.parts.get(id) {
                    Some((k0, b0)) if k0 == k && b0 == b => {}
                    Some((_, b0)) => { add(*b0); if b0 != b { add(*b); } }
                    None => add(*b),
                }
            }
            for (id, (_, b)) in &d.parts { if !parts.contains_key(id) { add(*b); } }
            let px = merge_px(px);
            let area: i64 = px.iter().map(|r| (r[2] - r[0]) as i64 * (r[3] - r[1]) as i64).sum();
            let fits_body = d.body_cv.as_ref().map(|c| c.pm.width() as i32 == bw && c.pm.height() as i32 == bh).unwrap_or(false);
            // 变了一大半时整块画更快
            if let (true, Some(cv), Some(bc)) = (fits_body && area * 2 < bw as i64 * bh as i64, d.cv.as_mut(), d.body_cv.as_mut()) {
                let vis_px = [(view.x * s).round() as i32, (view.y * s).round() as i32, ((view.x + view.w) * s).round() as i32, ((view.y + view.h) * s).round() as i32];
                for r in px {
                    let (rw, rh) = (r[2] - r[0], r[3] - r[1]);
                    // 面板坐标（像素）
                    let (ox, oy) = (rx0 + r[0], ry0 + r[1]);
                    let mut part = Canvas::new(rw as u32, rh as u32, s);
                    part.off = (ox as f32, oy as f32);
                    self.core.paint(body, &mut part, cx, Rect::new(ox as f32 / s, oy as f32 / s, rw as f32 / s, rh as f32 / s));
                    crate::canvas::xfer(&part.pm, 0, 0, &mut bc.pm, r[0], r[1], rw, rh, false);
                    // 滚动到看不见的地方：内容层更新了就行，面板上没有它
                    let c = [ox.max(vis_px[0]), oy.max(vis_px[1]), (ox + rw).min(vis_px[2]), (oy + rh).min(vis_px[3])];
                    if c[2] <= c[0] || c[3] <= c[1] { continue; }
                    let (cw, ch) = (c[2] - c[0], c[3] - c[1]);
                    let mut under = Canvas::new(cw as u32, ch as u32, s);
                    under.off = (c[0] as f32, c[1] as f32);
                    d.d.paint_panel(&mut under, cx);
                    crate::canvas::xfer(&part.pm, c[0] - ox, c[1] - oy, &mut under.pm, 0, 0, cw, ch, true);
                    if scrolling { d.d.sbar.paint(&mut under, cx); }
                    crate::canvas::xfer(&under.pm, 0, 0, &mut cv.pm, c[0], c[1], cw, ch, false);
                    out.dirty.push((LayerId::Pop(DLG_LAYER), [c[0].max(0), c[1].max(0), c[2].min(w as i32), c[3].min(h as i32)]));
                }
                d.body_key = body_key;
                d.key = key;
                patched = true;
            }
        }
        if !frozen && !patched && (!fits || d.key != key) {
            // 面板画布尺寸不变时复用（不每帧分配）
            let mut cv = match d.cv.take() { Some(mut c) if fits => { c.clear(0); c.off = (0.0, 0.0); c } _ => Canvas::new(w, h, s) };
            d.d.paint_panel(&mut cv, cx);
            if d.body.is_none() && d.d.scroll_max > 0.0 { d.d.sbar.paint(&mut cv, cx); }
            if let Some(b) = d.body {
                if rx1 > rx0 && ry1 > ry0 {
                    let (bw, bh) = ((rx1 - rx0) as u32, (ry1 - ry0) as u32);
                    let bfits = d.body_cv.as_ref().map(|c| c.pm.width() == bw && c.pm.height() == bh).unwrap_or(false);
                    if !bfits || d.body_key != body_key {
                        let mut bc = match d.body_cv.take() { Some(mut c) if bfits => { c.clear(0); c } _ => Canvas::new(bw, bh, s) };
                        bc.off = (rx0 as f32, ry0 as f32);
                        self.core.paint(b, &mut bc, cx, reg);
                        // 控件自带合成层（表格的表体 / 滚动条）按块贴进内容层，裁剪 = 控件给的裁剪 ∩ 内容层
                        for id in &d.nodes {
                            if let Some(n) = self.core.nodes.get_mut(id) {
                                for l in n.w.comp_layers_mut().iter_mut() {
                                    l.dirty.clear();
                                    let c = [((l.clip.x * s).round() as i32).max(rx0), ((l.clip.y * s).round() as i32).max(ry0), ((l.clip.right() * s).round() as i32).min(rx1), ((l.clip.bottom() * s).round() as i32).min(ry1)];
                                    if c[2] <= c[0] || c[3] <= c[1] { continue; }
                                    let (ax, ay) = ((l.anchor.0 * s).round() as i32, (l.anchor.1 * s).round() as i32);
                                    for (src, off) in &l.parts {
                                        let (x0, y0) = (ax + off.0, ay + off.1);
                                        let (x1, y1) = (x0 + src[2] - src[0], y0 + src[3] - src[1]);
                                        let (cx0, cy0, cx1, cy1) = (x0.max(c[0]), y0.max(c[1]), x1.min(c[2]), y1.min(c[3]));
                                        if cx1 <= cx0 || cy1 <= cy0 { continue; }
                                        crate::canvas::xfer(&l.cv.pm, src[0] + (cx0 - x0), src[1] + (cy0 - y0), &mut bc.pm, cx0 - rx0, cy0 - ry0, cx1 - cx0, cy1 - cy0, true);
                                    }
                                }
                            }
                        }
                        d.body_cv = Some(bc); d.body_key = body_key;
                    }
                    // 只贴可见区（不滚动时就是整层）：内容只出现在第 0 行 / 滚动视口里，不盖住标题与按钮区
                    if let Some(bc) = &d.body_cv {
                        let (vx0, vy0) = ((view.x * s).round() as i32, (view.y * s).round() as i32);
                        let (vx1, vy1) = (((view.x + view.w) * s).round() as i32, ((view.y + view.h) * s).round() as i32);
                        let (x0, y0, x1, y1) = (vx0.max(rx0), vy0.max(ry0), vx1.min(rx1), vy1.min(ry1));
                        if x1 > x0 && y1 > y0 { crate::canvas::xfer(&bc.pm, x0 - rx0, y0 - ry0, &mut cv.pm, x0, y0, x1 - x0, y1 - y0, true); }
                    }
                }
                if scrolling { d.d.sbar.paint(&mut cv, cx); }
            }
            d.cv = Some(cv); d.key = key; d.panel_key = panel_key;
            out.dirty.push((LayerId::Pop(DLG_LAYER), [0, 0, w as i32, h as i32]));
        }
        if !frozen {
            d.parts = parts;
            // 同 update_page：画完还在动的，下一帧一定重画
            let bar = d.d.buttons.iter().any(|(b, _)| b.animating(cx.now));
            let mut inside = false;
            for id in &d.nodes {
                if self.core.get(*id).is_some_and(|n| n.w.animating(cx.now)) {
                    inside = true;
                    if let Some(p) = d.parts.get_mut(id) { p.0 = !p.0; }
                }
            }
            if bar { d.panel_key = !d.panel_key; }
            if inside { d.body_key = !d.body_key; }
            if bar || inside { d.key = !d.key; }
        }
        let smoke = draw::col(cx, "ContentDialogSmokeFill", 0x4D000000);
        let smoke = if smoke >> 24 == 0 { 0x4D000000 } else { smoke };
        draws.push(Draw { layer: LayerId::Pop(DLG_LAYER), src: [0, 0, 1, 1], dst: [0.0, 0.0, self.px.0 as f32, self.px.1 as f32], opacity: op, clip: None, fill: Some(smoke) });
        let (cxp, cyp) = ((p.x + p.w * 0.5) * s, (p.y + p.h * 0.5) * s);
        let (hw, hh) = (w as f32 * 0.5 * sc, h as f32 * 0.5 * sc);
        let dst = [cxp - hw, cyp - hh, cxp + hw, cyp + hh];
        let dst = if (sc - 1.0).abs() < 1e-4 { [(p.x * s).round(), (p.y * s).round(), (p.x * s).round() + w as f32, (p.y * s).round() + h as f32] } else { dst };
        let corner = 8.0;
        self.push_shadow(crate::dialog::SHADOW_Z, corner, dst, op, cx, out, draws);
        draws.push(Draw { layer: LayerId::Pop(DLG_LAYER), src: [0, 0, w as i32, h as i32], dst, opacity: op, clip: None, fill: None });
    }

    // ── 通知 ─────────────────────────────────────────────
    fn update_toasts(&mut self, cx: &Ctx, out: &mut FrameOut, draws: &mut Vec<Draw>) {
        let (now, s, theme) = (cx.now, cx.scale, self.theme());
        let Some(t) = self.toasts.last_mut() else { return };
        let (w, h) = (t.w, t.h);
        t.ib.place(Rect::new(0.0, 0.0, w, h));
        let (pw, ph) = ((w * s).ceil() as u32, (h * s).ceil() as u32);
        let key = { let mut v = V::default(); t.ib.vis(&mut v, now); v.u(t.sev as u64).f(w).f(h).u(theme as u64).b(t.over); v.key() };
        if t.cv.is_none() || t.key != key {
            let mut cv = Canvas::new(pw, ph, s);
            // 压在对话框的遮罩上时先垫一层不透明的底：有的底色是半透明的
            if t.over { draw::fill_rrect(&mut cv, Rect::new(0.0, 0.0, w, h), 4.0, draw::col(cx, "SolidBackgroundFillColorBaseBrush", 0xFFF3_F3F3)); }
            t.ib.paint(&mut cv, cx);
            t.cv = Some(cv); t.key = key;
            out.dirty.push((LayerId::Pop(t.lid), [0, 0, pw as i32, ph as i32]));
        }
        let op = match t.closing { Some(c) => 1.0 - ((now - c) / BAR_CLOSES).clamp(0.0, 1.0), None => ((now - t.t0) / BAR_OPENS).clamp(0.0, 1.0) } as f32;
        let (ox, oy) = ((t.x * s).round(), (t.y * s).round());
        draws.push(Draw { layer: LayerId::Pop(t.lid), src: [0, 0, pw as i32, ph as i32], dst: [ox, oy, ox + pw as f32, oy + ph as f32], opacity: op, clip: None, fill: None });
    }
    fn toast_at(&self, x: f32, y: f32) -> Option<usize> {
        let t = self.toasts.last()?;
        (t.closing.is_none() && Rect::new(t.x, t.y, t.w, t.h).contains(x, y)).then(|| self.toasts.len() - 1)
    }

    // ── 输入 ─────────────────────────────────────────────
    /// 节点所在坐标系的原点（窗口 DIP）：页面节点 = 页面原点；对话框自定义内容 = 面板左上角
    fn org_of(&self, id: Id) -> (f32, f32) {
        if let Some(d) = &self.dlg { if d.nodes.contains(&id) { return (d.d.panel.x, d.d.panel.y); } }
        self.page_org
    }
    /// 把事件交给节点（节点坐标），记录点击 / 改动
    fn send(&mut self, id: Id, e: &Input, cx: &Ctx) -> bool {
        let (dx, dy) = self.org_of(id);
        let le = match *e { Input::Move(x, y) => Input::Move(x - dx, y - dy), Input::Down(x, y, n) => Input::Down(x - dx, y - dy, n), Input::Up(x, y) => Input::Up(x - dx, y - dy), Input::Wheel(x, y, d, h) => Input::Wheel(x - dx, y - dy, d, h), ref o => o.clone() };
        let host = &self.host;
        let Some(n) = self.core.nodes.get_mut(&id) else { return false };
        let r = n.w.input(&le, cx, host);
        let mut act = false;
        if r { n.ev.clicked = true; act = true; }
        if n.w.take_changed() { n.ev.changed = true; act = true; }
        if let Some(crate::ext::Request::Activate) = n.w.take_request() { n.ev.activated = true; act = true; }
        if act { self.need_build = true; }
        r
    }
    fn hit(&self, x: f32, y: f32) -> Option<Id> {
        if !self.viewport.contains(x - self.shift, y) { return None; }
        let (lx, ly) = (x - self.page_org.0, y - self.page_org.1);
        for id in self.order.iter().rev() {
            let Some(n) = self.core.get(*id) else { continue };
            if !n.w.interactive() || !n.enabled { continue; }
            if n.w.hit(lx, ly) { return if self.inert(*id) { None } else { Some(*id) }; }
        }
        None
    }
    /// 指针下有提示的节点（禁用的控件也显示提示）
    fn tip_node(&self, x: f32, y: f32) -> Option<Id> {
        if !self.viewport.contains(x - self.shift, y) { return None; }
        let (lx, ly) = (x - self.page_org.0, y - self.page_org.1);
        for id in self.order.iter().rev() {
            let Some(n) = self.core.get(*id) else { continue };
            if n.tip.is_some() && n.w.rect().contains(lx, ly) { return if self.inert(*id) { None } else { Some(*id) }; }
        }
        None
    }
    /// 节点在动画中的子树层里（不在布局位置上，不响应指针）
    fn inert(&self, id: Id) -> bool { !self.inert_ids.is_empty() && self.inert_ids.contains_key(&id) }
    /// 容器的子树层（Control::child_layer，Expander 动画期间）：
    /// 子树指纹（位置相对层区域）或区域尺寸变了才重画；只滑动时指纹不变，每帧只改贴图偏移（控件在 update_layers 里给），不重画
    fn update_child_layers(&mut self, cx: &Ctx) {
        if self.inert_ids.is_empty() { return; }
        let s = cx.scale;
        let theme = self.theme();
        let owners: Vec<(Id, Rect)> = self.order.iter().filter_map(|id| self.core.get(*id).and_then(|n| if n.cont.is_some() { n.w.child_layer().map(|a| (*id, a)) } else { None })).collect();
        for (id, area) in owners {
            let mut sub = Vec::new();
            self.core.walk(id, &mut sub);
            let key = {
                let mut v = V::default();
                v.f(area.w).f(area.h).f(s).u(theme as u64).u(self.palette.base as u64);
                for k in sub.iter().skip(1) {
                    if let Some(n) = self.core.get(*k) {
                        n.w.vis(&mut v, cx);
                        let r = n.w.rect();
                        v.r(Rect::new(r.x - area.x, r.y - area.y, r.w, r.h)).b(n.enabled);
                        for l in n.w.comp_layers() {
                            v.f(l.anchor.0 - area.x).f(l.anchor.1 - area.y).r(Rect::new(l.clip.x - area.x, l.clip.y - area.y, l.clip.w, l.clip.h)).u(l.parts.len() as u64).u(l.dirty.len() as u64);
                            for (src, off) in &l.parts { v.u(src[0] as u64).u(src[1] as u64).u(src[2] as u64).u(src[3] as u64).u(off.0 as u64).u(off.1 as u64); }
                        }
                    }
                }
                v.key()
            };
            let (pw, ph) = (((area.w * s).round() as u32).max(1), ((area.h * s).round() as u32).max(1));
            let stale = self.core.get(id).and_then(|n| n.w.comp_layers().first()).map(|l| l.key != key || l.cv.pm.width() != pw || l.cv.pm.height() != ph).unwrap_or(false);
            if !stale { continue; }
            let (x0, y0) = ((area.x * s).round() as i32, (area.y * s).round() as i32);
            let (x1, y1) = (x0 + pw as i32, y0 + ph as i32);
            // 画布尺寸不变时复用
            let mut cv = match self.core.nodes.get_mut(&id).and_then(|n| n.w.comp_layers_mut().first_mut().map(|l| std::mem::replace(&mut l.cv, Canvas::new(1, 1, s)))) {
                Some(mut c) if c.pm.width() == pw && c.pm.height() == ph && (c.scale - s).abs() < 1e-6 => { c.clear(0); c }
                _ => Canvas::new(pw, ph, s),
            };
            cv.off = (x0 as f32, y0 as f32);
            if let Some(n) = self.core.nodes.get_mut(&id) { n.w.paint_layer_bg(&mut cv, cx); }
            let kids = self.core.get(id).map(|n| n.children.clone()).unwrap_or_default();
            for k in kids { self.core.paint(k, &mut cv, cx, area); }
            // 子树里控件自带的合成层（表格表体等）贴进这一层：动画期间它们随内容一起平移，不单独合成
            for k in sub.iter().skip(1) {
                if let Some(n) = self.core.nodes.get_mut(k) {
                    for l in n.w.comp_layers_mut().iter_mut() {
                        l.dirty.clear();
                        let c = [((l.clip.x * s).round() as i32).max(x0), ((l.clip.y * s).round() as i32).max(y0), ((l.clip.right() * s).round() as i32).min(x1), ((l.clip.bottom() * s).round() as i32).min(y1)];
                        if c[2] <= c[0] || c[3] <= c[1] { continue; }
                        let (ax, ay) = ((l.anchor.0 * s).round() as i32, (l.anchor.1 * s).round() as i32);
                        for (src, off) in &l.parts {
                            let (sx0, sy0) = (ax + off.0, ay + off.1);
                            let (sx1, sy1) = (sx0 + src[2] - src[0], sy0 + src[3] - src[1]);
                            let (cx0, cy0, cx1, cy1) = (sx0.max(c[0]), sy0.max(c[1]), sx1.min(c[2]), sy1.min(c[3]));
                            if cx1 <= cx0 || cy1 <= cy0 { continue; }
                            crate::canvas::xfer(&l.cv.pm, src[0] + (cx0 - sx0), src[1] + (cy0 - sy0), &mut cv.pm, cx0 - x0, cy0 - y0, cx1 - cx0, cy1 - cy0, true);
                        }
                    }
                }
            }
            if let Some(l) = self.core.nodes.get_mut(&id).and_then(|n| n.w.comp_layers_mut().first_mut()) {
                l.cv = cv; l.key = key;
                l.dirty.clear(); l.dirty.push([0, 0, pw as i32, ph as i32]);
            }
        }
    }
    fn popup_owner(&self, cx: &Ctx) -> Option<(Id, bool)> { self.popup_owner_in(&self.order, cx) }
    fn popup_owner_in(&self, ids: &[Id], cx: &Ctx) -> Option<(Id, bool)> {
        for id in ids { if let Some(sp) = self.core.get(*id).and_then(|n| n.w.layer(cx)) { if sp.modal || sp.opacity > 0.0 { return Some((*id, sp.modal)); } } }
        None
    }
    fn set_focus(&mut self, id: Option<Id>, kbd: bool, cx: &Ctx) {
        if self.focus == id { if let Some(i) = id { if let Some(n) = self.core.get_mut(i) { n.w.set_focus(true, kbd, cx.now); } } self.kbd = kbd; return; }
        // 离开时可能提交了新的值（可编辑下拉框）：像输入引起的改动一样通知应用
        if let Some(o) = self.focus { if let Some(n) = self.core.get_mut(o) { n.w.set_focus(false, false, cx.now); if n.w.take_changed() { n.ev.changed = true; self.need_build = true; } } }
        self.focus = id; self.kbd = kbd;
        if let Some(i) = id { if let Some(n) = self.core.get_mut(i) { n.w.set_focus(true, kbd, cx.now); } }
    }
    fn focus_next(&mut self, fwd: bool, cx: &Ctx) {
        // 控件内部还有停靠点（折叠卡片头部的开关）：先在控件里换
        if let Some(f) = self.focus { if let Some(n) = self.core.nodes.get_mut(&f) { if n.w.tab_inner(fwd, false) { self.kbd = true; self.scroll_into_view(f, cx.now); return; } } }
        let stops: Vec<Id> = self.order.iter().filter(|id| self.core.get(**id).map(|n| n.enabled && n.w.focusable()).unwrap_or(false)).cloned().collect();
        if stops.is_empty() { return; }
        let cur = self.focus.and_then(|f| stops.iter().position(|s| *s == f));
        let i = match cur { None => if fwd { 0 } else { stops.len() - 1 }, Some(i) => if fwd { (i + 1) % stops.len() } else { (i + stops.len() - 1) % stops.len() } };
        let id = stops[i];
        self.set_focus(Some(id), true, cx);
        if let Some(n) = self.core.nodes.get_mut(&id) { n.w.tab_inner(fwd, true); }
        self.scroll_into_view(id, cx.now);
    }
    /// 鼠标 / 键盘输入（窗口坐标，DIP）
    pub fn input(&mut self, ev: Input, cx: &Ctx) {
        set_touch_input(false);
        self.input_inner(ev, cx);
    }
    fn input_inner(&mut self, ev: Input, cx: &Ctx) {
        let now = cx.now;
        if let Input::Move(x, y) | Input::Down(x, y, _) | Input::Up(x, y) | Input::Wheel(x, y, _, _) = ev { if x > -1e5 { self.mouse = (x, y); } }
        match ev { Input::Down(..) | Input::Wheel(..) | Input::Key { down: true, .. } => { if !self.touch.long { self.tip_hide(now); } self.kinetic = if matches!(ev, Input::Wheel(..)) { self.kinetic.take() } else { None }; } _ => {} }
        // 右键菜单：打开时独占键盘；指针在菜单上时归菜单，按在菜单外先关菜单、这次点击照常处理（与旧版运行时一致）
        if self.ctx.as_ref().map(|m| m.closing.is_none()).unwrap_or(false) && self.ctx_input(&ev, cx) { return; }
        // 通知
        if let Input::Move(x, y) | Input::Down(x, y, _) | Input::Up(x, y) = ev {
            let hit = self.toast_at(x, y);
            for (i, t) in self.toasts.iter_mut().enumerate() {
                let on = hit == Some(i);
                t.hover = on;
                // InfoBar 的关闭按钮（Button 的悬停 / 按下 / 点击）：转成通知内的局部坐标
                let (ox, oy) = (t.x, t.y);
                let local = |e: &Input| match *e { Input::Move(x, y) => Input::Move(x - ox, y - oy), Input::Down(x, y, n) => Input::Down(x - ox, y - oy, n), Input::Up(x, y) => Input::Up(x - ox, y - oy), ref o => o.clone() };
                let e = if on { local(&ev) } else { Input::Move(-1e6, -1e6) };
                if t.ib.input(&e) && t.closing.is_none() { t.closing = Some(now); }
            }
            if hit.is_some() { self.cursor = 0; return; }
        }
        // 对话框（模态）
        if self.dlg.as_ref().map(|d| d.body.is_some()).unwrap_or(false) { self.dlg_body_input(ev, cx); return; }
        if self.dlg.is_some() {
            // 纯文字内容放不下时：滚轮与滚动条滚动内容（与 dialog_with 相同）
            if let Some(d) = self.dlg.as_mut() {
                if d.d.scroll_max > 0.0 && !d.d.hiding() {
                    let (org, now) = ((d.d.panel.x, d.d.panel.y), cx.now);
                    if let Input::Wheel(_, _, dd, false) = ev { d.d.scroll_by(-dd * 3.0 * crate::scroll::LINE, now); d.d.sbar.active_at = now; return; }
                    let local = match ev { Input::Move(x, y) => Some(Input::Move(x - org.0, y - org.1)), Input::Down(x, y, n) => Some(Input::Down(x - org.0, y - org.1, n)), Input::Up(x, y) => Some(Input::Up(x - org.0, y - org.1)), Input::Leave => Some(Input::Leave), _ => None };
                    if let Some(le) = local {
                        let (lx, ly) = match le { Input::Move(x, y) | Input::Down(x, y, _) | Input::Up(x, y) => (x, y), _ => (-1.0, -1.0) };
                        let was_cap = d.d.sbar.capturing();
                        let on_bar = d.d.sbar.hit(cx, lx, ly);
                        if matches!(le, Input::Move(..)) && (on_bar || d.d.body_view.contains(lx, ly)) { d.d.sbar.active_at = now; }
                        if let Some(o) = d.d.sbar.input(&le, cx) { d.d.scroll_to(o); }
                        if was_cap || (on_bar && matches!(le, Input::Down(..))) { self.cursor = 0; return; }
                    }
                }
            }
            let r = self.dlg.as_mut().and_then(|d| d.d.input(&ev));
            if let Some(code) = r {
                if let Some(d) = self.dlg.as_mut() { d.result = Some(if code == 0 { 2 } else { code - 1 }); d.d.hide(cx); }
            }
            self.cursor = 0;
            return;
        }
        // 打开着的浮层（下拉等）：独占指针
        if let Some((owner, modal)) = self.popup_owner(cx) {
            if modal {
                match ev {
                    Input::Move(..) | Input::Down(..) | Input::Up(..) | Input::Leave | Input::Wheel(..) => {
                        if let Input::Wheel(x, y, d, h) = ev { let (lx, ly) = (x - self.page_org.0, y - self.page_org.1); let host_cx = cx; if let Some(n) = self.core.nodes.get_mut(&owner) { n.w.wheel(lx, ly, d, h, host_cx); if n.w.take_changed() { n.ev.changed = true; self.need_build = true; } } return; }
                        self.send(owner, &ev, cx);
                        if let Input::Move(x, y) = ev { let (lx, ly) = (x - self.page_org.0, y - self.page_org.1); self.cursor = self.core.get(owner).map(|n| n.w.cursor(cx, lx, ly)).unwrap_or(0); }
                        return;
                    }
                    Input::Key { vk: 0x1B, down: true, .. } => { if let Some(n) = self.core.get_mut(owner) { n.w.escape(now); } return; }
                    _ => {}
                }
            }
        }
        match ev {
            Input::Move(x, y) => {
                if self.bar_cap { if let Some(o) = self.vbar.input(&ev, cx) { self.scroll = o; self.smooth = None; } return; }
                if self.nav_cap { if let Some(nv) = &mut self.nav { if let Some(p) = nv.input(&ev, cx) { self.switch_page(p, cx); } } return; }
                if self.viewport.contains(x, y) { self.vbar.active_at = now; }
                self.vbar.input(&ev, cx);
                if let Some(nv) = &mut self.nav { nv.input(&ev, cx); }
                if let Some(c) = self.capture { self.send(c, &ev, cx); let (lx, ly) = (x - self.page_org.0, y - self.page_org.1); self.cursor = self.core.get(c).map(|n| n.w.cursor(cx, lx, ly)).unwrap_or(0); return; }
                let over_bar = self.vbar.hit(cx, x, y);
                let over_nav = self.nav.as_ref().map(|n| n.hit(cx, x, y)).unwrap_or(false);
                let h = if over_bar || over_nav { None } else { self.hit(x, y) };
                if h != self.hover {
                    if let Some(o) = self.hover { self.send(o, &Input::Leave, cx); }
                    self.hover = h;
                }
                if let Some(c) = h { self.send(c, &ev, cx); }
                // 提示：换了目标就重新计时
                let tn = if over_bar || over_nav { None } else { self.tip_node(x, y) };
                if tn != self.tip.node || (tn.is_none() && self.tip.shown.is_some()) {
                    if self.tip.shown.is_some() { self.tip_hide(now); }
                    self.tip.node = tn; self.tip.since = now;
                }
                let (lx, ly) = (x - self.page_org.0, y - self.page_org.1);
                self.cursor = h.and_then(|c| self.core.get(c)).map(|n| n.w.cursor(cx, lx, ly)).unwrap_or(0);
            }
            Input::Down(x, y, _) => {
                if self.vbar.hit(cx, x, y) { self.bar_cap = true; if let Some(o) = self.vbar.input(&ev, cx) { self.scroll = o; self.smooth = None; } return; }
                if self.nav.as_ref().map(|n| n.hit(cx, x, y)).unwrap_or(false) {
                    self.nav_cap = true;
                    if let Some(nv) = &mut self.nav { if let Some(p) = nv.input(&ev, cx) { self.switch_page(p, cx); } }
                    return;
                }
                let h = self.hit(x, y);
                if let Some(c) = h {
                    self.capture = Some(c);
                    let foc = self.core.get(c).map(|n| n.w.focusable()).unwrap_or(false);
                    if foc { self.set_focus(Some(c), false, cx); } else if self.focus.is_some() { self.set_focus(None, false, cx); }
                    self.send(c, &ev, cx);
                } else if self.focus.is_some() { self.set_focus(None, false, cx); }
            }
            Input::Up(x, y) => {
                if self.bar_cap { self.bar_cap = false; if let Some(o) = self.vbar.input(&ev, cx) { self.scroll = o; } return; }
                if self.nav_cap {
                    self.nav_cap = false;
                    let mut back = false;
                    if let Some(nv) = &mut self.nav { if let Some(p) = nv.input(&ev, cx) { self.switch_page(p, cx); } }
                    if let Some(nv) = &mut self.nav { back = std::mem::take(&mut nv.back_requested); }
                    // 点了页眉面包屑的前面一级：交给页面（ui.page_breadcrumb）
                    if let Some(i) = self.nav.as_mut().and_then(|nv| nv.crumb.clicked.take()) { self.crumb_pending = Some(i); self.need_build = true; }
                    // 页面接管了返回（ui.page_back）：交给页面；否则按导航历史回到上一页
                    if back { if self.page_back.is_some() { self.back_pending = true; self.need_build = true; } else { self.go_back(cx); } }
                    return;
                }
                if let Some(c) = self.capture.take() {
                    self.send(c, &ev, cx);
                    // 松开后指针所在的控件刷新悬停
                    let h = self.hit(x, y);
                    if h != Some(c) { self.send(c, &Input::Leave, cx); }
                    if h != self.hover { self.hover = h; if let Some(n) = h { self.send(n, &Input::Move(x, y), cx); } }
                }
            }
            Input::Wheel(x, y, d, horiz) => {
                if self.nav.as_ref().map(|n| n.hit(cx, x, y)).unwrap_or(false) { if let Some(nv) = &mut self.nav { nv.wheel(cx, x, y, d); } return; }
                // 先给指针下的控件（表格、下拉列表等可滚动的）
                if let Some(h) = self.hit(x, y) {
                    let (lx, ly) = (x - self.page_org.0, y - self.page_org.1);
                    let used = self.core.nodes.get_mut(&h).map(|n| { let r = n.w.wheel(lx, ly, d, horiz, cx); if n.w.take_changed() { n.ev.changed = true; } r }).unwrap_or(false);
                    if used { self.need_build |= self.core.get(h).map(|n| n.ev.changed).unwrap_or(false); return; }
                }
                if !horiz { self.scroll_by(-d * 3.0 * crate::scroll::LINE * 1.0, now); }
            }
            Input::Leave => {
                if let Some(o) = self.hover.take() { self.send(o, &Input::Leave, cx); }
                if let Some(nv) = &mut self.nav { nv.input(&Input::Leave, cx); }
                self.vbar.input(&ev, cx);
                self.tip_hide(now);
                self.mouse = (-1.0, -1.0);
            }
            Input::Key { vk, down, shift, ctrl } => {
                if down && vk == 0x09 && !ctrl { self.focus_next(!shift, cx); return; }
                let text_focus = self.focus.and_then(|f| self.core.get(f)).map(|n| n.w.wants_blink()).unwrap_or(false);
                if down && !text_focus && self.focus.map(|f| !self.core.get(f).map(|n| n.w.popup().is_some()).unwrap_or(false)).unwrap_or(true) {
                    let page = self.viewport.h * 0.85;
                    let handled = match vk { 0x21 => { self.scroll_by(-page, now); true } 0x22 => { self.scroll_by(page, now); true } 0x24 if ctrl || self.focus.is_none() => { self.scroll_by(-1e7, now); true } 0x23 if ctrl || self.focus.is_none() => { self.scroll_by(1e7, now); true } _ => false };
                    if handled && self.focus.is_none() { return; }
                }
                if let Some(f) = self.focus { self.send(f, &ev, cx); }
            }
            Input::Char(_) | Input::Ime(_) | Input::ImeComp(..) => { if let Some(f) = self.focus { self.send(f, &ev, cx); } }
            Input::Blur => { if let Some(f) = self.focus { self.send(f, &ev, cx); } if let Some(c) = self.capture.take() { self.send(c, &Input::Leave, cx); } self.bar_cap = false; self.nav_cap = false; }
        }
    }
    /// 自定义内容对话框（ui.dialog_with）的输入：内容里的控件与底部按钮共用一条焦点顺序（内容在前）；
    /// Esc 关闭（ExecuteCloseAction；关闭按钮被禁用时不关），Enter 没被内容控件处理时按默认按钮（按钮可用时）——
    /// ContentDialog_Partial.cpp:1747-1795 ProcessLayoutRootKey；关闭动画期间不响应（隐藏期间 IsHitTestVisible=False）
    fn dlg_body_input(&mut self, ev: Input, cx: &Ctx) {
        let now = cx.now;
        let Some(d) = self.dlg.as_ref() else { return };
        if d.d.hiding() { self.cursor = 0; return; }
        let org = (d.d.panel.x, d.d.panel.y);
        let nodes = d.nodes.clone();
        // 内容里打开着的浮层（下拉等）：独占指针
        if let Some((owner, true)) = self.popup_owner_in(&nodes, cx) {
            match ev {
                Input::Wheel(x, y, dd, h) => { if let Some(n) = self.core.nodes.get_mut(&owner) { n.w.wheel(x - org.0, y - org.1, dd, h, cx); if n.w.take_changed() { n.ev.changed = true; self.need_build = true; } } return; }
                Input::Move(x, y) => { self.send(owner, &ev, cx); self.cursor = self.core.get(owner).map(|n| n.w.cursor(cx, x - org.0, y - org.1)).unwrap_or(0); return; }
                Input::Down(..) | Input::Up(..) | Input::Leave => { self.send(owner, &ev, cx); return; }
                Input::Key { vk: 0x1B, down: true, .. } => { if let Some(n) = self.core.get_mut(owner) { n.w.escape(now); } return; }
                _ => {}
            }
        }
        // 只认看得见的部分：不滚动时是 DialogSpace 第 0 行，滚动时是内容视口（滚出去的内容不响应）
        let row = if d.d.scroll_max > 0.0 { Rect::new(d.d.row.x, d.d.body_view.y, d.d.row.w, d.d.body_view.h) } else { d.d.row };
        // 内容放不下时的滚动条（面板坐标）：拖动 / 点击轨道与箭头；指针在内容区活动时显示（LetRecovery 补丁）
        if d.d.scroll_max > 0.0 {
            let local = match ev { Input::Move(x, y) => Some(Input::Move(x - org.0, y - org.1)), Input::Down(x, y, n) => Some(Input::Down(x - org.0, y - org.1, n)), Input::Up(x, y) => Some(Input::Up(x - org.0, y - org.1)), Input::Leave => Some(Input::Leave), _ => None };
            if let (Some(le), Some(d)) = (local, self.dlg.as_mut()) {
                let (lx, ly) = match le { Input::Move(x, y) | Input::Down(x, y, _) | Input::Up(x, y) => (x, y), _ => (-1.0, -1.0) };
                let was_cap = d.d.sbar.capturing();
                let on_bar = d.d.sbar.hit(cx, lx, ly);
                if matches!(le, Input::Move(..)) && (on_bar || d.d.body_view.contains(lx, ly)) { d.d.sbar.active_at = now; }
                if let Some(o) = d.d.sbar.input(&le, cx) { d.d.scroll_to(o); }
                if was_cap || (on_bar && matches!(le, Input::Down(..))) { self.cursor = 0; return; }
            }
        }
        let hit = |r: &Root, x: f32, y: f32| -> Option<Id> {
            if !row.contains(x - org.0, y - org.1) { return None; }
            nodes.iter().rev().copied().find(|i| r.core.get(*i).map(|n| n.w.interactive() && n.enabled && n.w.hit(x - org.0, y - org.1)).unwrap_or(false))
        };
        // 提示：内容里带提示的控件（与页面相同：悬停 0.5 秒出现，换了目标重新计时）
        let tip_at = |r: &Root, x: f32, y: f32| -> Option<Id> {
            if !row.contains(x - org.0, y - org.1) { return None; }
            nodes.iter().rev().copied().find(|i| r.core.get(*i).map(|n| n.tip.is_some() && n.w.rect().contains(x - org.0, y - org.1)).unwrap_or(false))
        };
        let body_focus = self.focus.filter(|f| nodes.contains(f));
        match ev {
            Input::Move(x, y) => {
                if let Some(c) = self.capture { self.send(c, &ev, cx); self.cursor = self.core.get(c).map(|n| n.w.cursor(cx, x - org.0, y - org.1)).unwrap_or(0); return; }
                let h = hit(self, x, y);
                if h != self.hover { if let Some(o) = self.hover { self.send(o, &Input::Leave, cx); } self.hover = h; }
                if let Some(c) = h { self.send(c, &ev, cx); }
                if let Some(d) = self.dlg.as_mut() { d.d.input(&ev); }
                let tn = tip_at(self, x, y);
                if tn != self.tip.node || (tn.is_none() && self.tip.shown.is_some()) {
                    if self.tip.shown.is_some() { self.tip_hide(now); }
                    self.tip.node = tn; self.tip.since = now;
                }
                self.cursor = h.and_then(|c| self.core.get(c)).map(|n| n.w.cursor(cx, x - org.0, y - org.1)).unwrap_or(0);
            }
            Input::Down(x, y, _) => {
                self.tip_hide(now);
                if let Some(h) = hit(self, x, y) {
                    self.capture = Some(h);
                    let foc = self.core.get(h).map(|n| n.w.focusable()).unwrap_or(false);
                    if foc { self.set_focus(Some(h), false, cx); if let Some(d) = self.dlg.as_mut() { d.d.set_btn_focus(None, false); } }
                    self.send(h, &ev, cx);
                } else {
                    if let Some(d) = self.dlg.as_mut() { d.d.input(&ev); }
                    // 按在底部按钮上：焦点移到按钮
                    if self.dlg.as_ref().and_then(|d| d.d.btn_focus()).is_some() && body_focus.is_some() { self.set_focus(None, false, cx); }
                }
            }
            Input::Up(x, y) => {
                if let Some(c) = self.capture.take() {
                    self.send(c, &ev, cx);
                    let h = hit(self, x, y);
                    if h != Some(c) { self.send(c, &Input::Leave, cx); }
                    if h != self.hover { self.hover = h; if let Some(n) = h { self.send(n, &Input::Move(x, y), cx); } }
                } else if let Some(code) = self.dlg.as_mut().and_then(|d| d.d.input(&ev)) { self.dlg_finish(code, cx); }
            }
            Input::Wheel(x, y, dd, h) => {
                let mut used = false;
                if let Some(t) = hit(self, x, y) { if let Some(n) = self.core.nodes.get_mut(&t) { used = n.w.wheel(x - org.0, y - org.1, dd, h, cx); if n.w.take_changed() { n.ev.changed = true; self.need_build = true; } } }
                // 控件没用掉的滚轮：滚动对话框内容（与页面相同的步长与缓动）
                if !used && !h { if let Some(d) = self.dlg.as_mut() { if d.d.scroll_max > 0.0 { d.d.scroll_by(-dd * 3.0 * crate::scroll::LINE, now); d.d.sbar.active_at = now; } } }
            }
            Input::Leave => {
                if let Some(o) = self.hover.take() { self.send(o, &Input::Leave, cx); }
                if let Some(d) = self.dlg.as_mut() { d.d.input(&ev); }
                self.tip_hide(now);
                self.mouse = (-1.0, -1.0);
            }
            Input::Key { vk: 0x09, down: true, shift, ctrl: false } => self.dlg_tab(!shift, cx),
            Input::Key { vk: 0x1B, down: true, .. } => {
                // 关闭按钮被禁用时 Esc 不关（ContentDialog 没有 IsCloseButtonEnabled，这是本库的扩展）
                if self.dlg.as_ref().and_then(|d| d.d.btn_enabled(3)) != Some(false) { self.dlg_finish(0, cx); }
            }
            Input::Key { vk: 0x0D, down: true, .. } if body_focus.is_some() || self.dlg.as_ref().and_then(|d| d.d.btn_focus()).is_none() => {
                // 多行输入框里回车是换行，不触发默认按钮
                let multi = body_focus.and_then(|f| self.core.get(f)).and_then(|n| super::widgets::text_input(n.w.as_ref())).is_some_and(|w| w.t.rows > 0);
                let handled = match body_focus { Some(f) => self.send(f, &ev, cx) || multi, None => false };
                if !handled {
                    let def = self.dlg.as_ref().map(|d| d.d.default_btn).unwrap_or(0);
                    if def != 0 && self.dlg.as_ref().and_then(|d| d.d.btn_enabled(def)) == Some(true) { self.dlg_finish(def, cx); }
                }
            }
            Input::Key { .. } | Input::Char(_) | Input::Ime(_) | Input::ImeComp(..) => {
                if let Some(f) = body_focus { self.send(f, &ev, cx); }
                else if let Input::Key { .. } = ev { if let Some(code) = self.dlg.as_mut().and_then(|d| d.d.input(&ev)) { self.dlg_finish(code, cx); } }
            }
            Input::Blur => {
                if let Some(f) = body_focus { self.send(f, &ev, cx); }
                if let Some(c) = self.capture.take() { self.send(c, &Input::Leave, cx); }
            }
        }
    }
    /// 关闭自定义内容对话框（code：0 = Esc，1/2/3 = 按钮）；结果在关闭动画结束后交给应用
    fn dlg_finish(&mut self, code: u8, cx: &Ctx) {
        let r = if code == 0 { 2 } else { code - 1 };
        if let Some(d) = self.dlg.as_mut() {
            // 按钮设了 keep_open（ButtonClick 里 args.Cancel = true）：不关闭，结果立即交给应用
            if d.keep[(r as usize).min(2)] { self.dlg_result = Some((d.id, r)); self.need_build = true; } else { d.result = Some(r); d.d.hide(cx); }
        }
        if let Some(c) = self.capture.take() { self.send(c, &Input::Leave, cx); }
        if let Some(o) = self.hover.take() { self.send(o, &Input::Leave, cx); }
        self.cursor = 0;
    }
    /// Tab / Shift+Tab：内容里可聚焦的控件（树序）→ 可用的底部按钮，循环
    fn dlg_tab(&mut self, fwd: bool, cx: &Ctx) {
        let Some(d) = self.dlg.as_ref() else { return };
        let mut stops: Vec<(Option<Id>, usize)> = d.nodes.iter().filter(|i| self.core.get(**i).map(|n| n.enabled && n.w.focusable()).unwrap_or(false)).map(|i| (Some(*i), 0)).collect();
        for (k, (b, _)) in d.d.buttons.iter().enumerate() { if b.enabled { stops.push((None, k)); } }
        if stops.is_empty() { return; }
        let bf = d.d.btn_focus();
        let cur = stops.iter().position(|s| match s { (Some(i), _) => self.focus == Some(*i), (None, k) => bf == Some(*k) });
        let n = stops.len();
        let i = match cur { None => if fwd { 0 } else { n - 1 }, Some(i) => if fwd { (i + 1) % n } else { (i + n - 1) % n } };
        match stops[i] {
            (Some(id), _) => {
                if let Some(d) = self.dlg.as_mut() { d.d.set_btn_focus(None, false); }
                self.set_focus(Some(id), true, cx);
                // 焦点移到滚出可见区的控件：滚进来（ScrollViewer BringIntoView）
                if let Some(r) = self.core.get(id).map(|n| n.w.rect()) { if let Some(d) = self.dlg.as_mut() { d.d.reveal(r, cx.now); } }
            }
            (None, k) => { if self.focus.is_some() { self.set_focus(None, false, cx); } if let Some(d) = self.dlg.as_mut() { d.d.set_btn_focus(Some(k), true); } }
        }
    }
    /// 触屏（phase：0 按下、1 移动、2 抬起、3 取消；窗口坐标 DIP）
    pub fn touch(&mut self, phase: u8, x: f32, y: f32, cx: &Ctx) {
        set_touch_input(true);
        let now = cx.now;
        match phase {
            0 => {
                self.kinetic = None;
                self.touch = Touch { active: true, start: (x, y), last: (x, y), t0: now, mode: 0, target: self.hit(x, y).or_else(|| self.tip_node(x, y)), samples: vec![(now, x, y)], long: false, pan_node: None };
                self.input_inner(Input::Move(x, y), cx);
                self.input_inner(Input::Down(x, y, 1), cx);
            }
            1 => {
                if !self.touch.active { return; }
                let (dx, dy) = (x - self.touch.last.0, y - self.touch.last.1);
                self.touch.last = (x, y);
                self.touch.samples.push((now, x, y));
                if self.touch.samples.len() > 12 { self.touch.samples.remove(0); }
                if self.touch.mode == 0 {
                    let d = ((x - self.touch.start.0).powi(2) + (y - self.touch.start.1).powi(2)).sqrt();
                    if d < TOUCH_SLOP { return; }
                    // 对话框内容放不下、手指从内容区开始拖：滚动对话框内容（不当作按住控件拖动，也不触发点击）
                    let dlg_pan = self.popup_owner(cx).is_none() && self.dlg.as_ref().map(|d| d.d.scroll_max > 0.0 && !d.d.hiding() && d.d.body_view.contains(self.touch.start.0 - d.d.panel.x, self.touch.start.1 - d.d.panel.y)).unwrap_or(false);
                    if dlg_pan {
                        self.touch.mode = 3;
                        if let Some(c) = self.capture.take() { self.send(c, &Input::Up(-1e6, -1e6), cx); self.send(c, &Input::Leave, cx); }
                        if let Some(h) = self.hover.take() { self.send(h, &Input::Leave, cx); }
                        let total = y - self.touch.start.1;
                        if let Some(d) = self.dlg.as_mut() { let s0 = d.d.scroll; d.d.scroll_to(s0 - total); d.d.sbar.active_at = now; }
                        return;
                    }
                    let modal = self.dlg.is_some() || self.popup_owner(cx).map(|o| o.1).unwrap_or(false);
                    let (lx, ly) = (self.touch.start.0 - self.page_org.0, self.touch.start.1 - self.page_org.1);
                    let drag = self.touch.target.and_then(|t| self.core.get(t)).map(|n| n.w.wants_drag(lx, ly)).unwrap_or(false);
                    if modal || drag || self.bar_cap || self.nav_cap { self.touch.mode = 1; } else {
                        // 变成平移：取消按下的控件（不触发点击）
                        self.touch.mode = 2;
                        if let Some(c) = self.capture.take() { self.send(c, &Input::Up(-1e6, -1e6), cx); self.send(c, &Input::Leave, cx); }
                        if let Some(h) = self.hover.take() { self.send(h, &Input::Leave, cx); }
                        self.tip_hide(now);
                        // 能自己滚动的控件（表格等）优先
                        self.touch.pan_node = self.touch.target.filter(|t| self.core.get(*t).map(|n| n.w.wants_drag(-1e6, -1e6) || true).unwrap_or(false));
                        let total = (x - self.touch.start.0, y - self.touch.start.1);
                        self.pan(-total.0, -total.1, cx);
                        return;
                    }
                }
                if self.touch.mode == 3 { if let Some(d) = self.dlg.as_mut() { let s0 = d.d.scroll; d.d.scroll_to(s0 - dy); d.d.sbar.active_at = now; } return; }
                if self.touch.mode == 1 { self.input_inner(Input::Move(x, y), cx); } else { self.pan(-dx, -dy, cx); }
            }
            _ => {
                if !self.touch.active { return; }
                let mode = self.touch.mode;
                self.touch.active = false;
                // 对话框内容的触屏滚动结束：不点击（按下的控件在开始滚动时已取消）
                if mode == 3 { self.mouse = (x, y); return; }
                if phase == 3 { if let Some(c) = self.capture.take() { self.send(c, &Input::Up(-1e6, -1e6), cx); self.send(c, &Input::Leave, cx); } return; }
                if mode != 2 {
                    self.input_inner(Input::Up(x, y), cx);
                    // 触屏没有悬停：抬起后清掉
                    if let Some(h) = self.hover.take() { self.send(h, &Input::Leave, cx); }
                    if self.touch.long { self.tip_hide(now + 1.0); }
                } else {
                    // 惯性：取最后约 80ms 的平均速度
                    let s = &self.touch.samples;
                    let last = *s.last().unwrap_or(&(now, x, y));
                    let first = s.iter().find(|p| last.0 - p.0 <= 0.08).cloned().unwrap_or(last);
                    let dt = (last.0 - first.0) as f32;
                    if dt > 0.005 {
                        let (vx, vy) = (-(last.1 - first.1) / dt, -(last.2 - first.2) / dt);
                        if vx.abs() > 100.0 || vy.abs() > 100.0 { self.kinetic = Some(Kinetic { vx, vy, t: now, node: self.touch.pan_node }); }
                    }
                }
                self.mouse = (x, y);
            }
        }
    }
    /// 平移（触屏拖动 / 惯性）：先给手指下能滚动的控件，剩下的滚页面
    fn pan(&mut self, dx: f32, dy: f32, cx: &Ctx) {
        let (lx, ly) = (self.touch.start.0 - self.page_org.0, self.touch.start.1 - self.page_org.1);
        let mut rest = (dx, dy);
        if let Some(id) = self.touch.pan_node {
            if let Some(n) = self.core.get_mut(id) {
                let used = n.w.pan(dx, dy, lx, ly, cx);
                rest = (dx - used.0, dy - used.1);
                if used != (0.0, 0.0) { self.mouse = self.touch.start; }
                else { self.touch.pan_node = None; }
            }
        }
        if rest.1.abs() > 0.0 {
            self.scroll = (self.scroll + rest.1).clamp(0.0, self.max_scroll());
            self.smooth = None;
            self.vbar.active_at = cx.now;
        }
    }
    /// 需要继续出帧（动画中）
    /// 还要不要出下一帧。动画结束后再多出一帧（anim_tail）：帧间隔里结束的动画（淡入、底色过渡等）
    /// 一定会画到终态，不会停在中间值上（v19 提示偶发半透明就是停在了约 80%）。
    pub fn animating(&self, cx: &Ctx) -> bool { self.anim_tail || self.animating_inner(cx) }
    fn animating_inner(&self, cx: &Ctx) -> bool {
        let now = cx.now;
        if self.need_build || self.smooth.is_some() || self.kinetic.is_some() { return true; }
        if self.order.iter().any(|id| self.core.get(*id).map(|n| n.w.animating(now)).unwrap_or(false)) { return true; }
        if self.nav.as_ref().map(|n| n.animating(now)).unwrap_or(false) || self.vbar.animating(cx) { return true; }
        if self.order.iter().any(|id| self.core.get(*id).and_then(|n| n.w.layer(cx)).map(|l| l.animating).unwrap_or(false)) { return true; }
        if let Some(t0) = self.tip.shown { if self.tip.hide.is_some() || now - t0 < TIP_FADE_IN { return true; } }
        if let Some(m) = &self.ctx { if m.closing.is_some() || now - m.t0 < 0.2 || m.menu.animating(now) || m.mid_anim { return true; } }
        if self.dlg.as_ref().map(|d| d.d.animating(now) || d.d.hiding() || d.d.sbar.animating(cx)).unwrap_or(false) { return true; }
        if let Some(d) = &self.dlg { if d.nodes.iter().any(|id| self.core.get(*id).map(|n| n.w.animating(now) || n.w.layer(cx).map(|l| l.animating).unwrap_or(false)).unwrap_or(false)) { return true; } }
        if self.toasts.iter().any(|t| t.closing.is_some() || now - t.t0 < BAR_OPENS + 0.05 || t.ib.close.animating(now)) { return true; }
        false
    }
    /// 下一次需要醒来的时刻（提示延时、定时刷新、通知到期）
    pub fn next_wake(&self, _now: f64) -> Option<f64> {
        let mut t: Option<f64> = self.refresh_at;
        let mut push = |v: f64| { t = Some(t.map(|o| o.min(v)).unwrap_or(v)); };
        if self.tip.node.is_some() && self.tip.shown.is_none() { push(self.tip.since + 0.5); }
        for to in &self.toasts { if to.closing.is_none() { push(to.until); } }
        if self.touch.active && self.touch.mode == 0 && !self.touch.long { push(self.touch.t0 + 0.56); }
        t
    }
    /// 输入法候选窗定位用的插入点（窗口坐标）
    pub fn caret_rect(&self, cx: &Ctx) -> Option<Rect> {
        let f = self.focus?;
        let r = self.core.get(f)?.w.caret_rect(cx)?;
        let (ox, oy) = self.org_of(f);
        Some(Rect::new(r.x + ox, r.y + oy, r.w, r.h))
    }
    pub fn wants_blink(&self) -> bool { self.focus.and_then(|f| self.core.get(f)).map(|n| n.w.wants_blink()).unwrap_or(false) }
}

/// 合并重叠 / 相邻的像素矩形（简单迭代）
/// 环境变量 FLUENT_PROF：每帧打印各阶段用时（只在启动时读一次）
fn prof_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("FLUENT_PROF").is_some()) }
/// 底层画布的容量：至少比窗口多 256 像素，按 256 取整
fn under_cap(v: u32) -> u32 { (v + 256).div_ceil(256) * 256 }
/// 底层画布还能用：放得下窗口，也不会大得太多（缩得很小后重新分配，不一直占着大画布）
fn under_fits(cv: &Canvas, w: u32, h: u32) -> bool {
    let (cw, ch) = (cv.pm.width(), cv.pm.height());
    cw >= w && ch >= h && cw > 1 && cw <= 2 * w + 512 && ch <= 2 * h + 512
}
pub fn merge_px(mut rs: Vec<[i32; 4]>) -> Vec<[i32; 4]> {
    let mut changed = true;
    while changed {
        changed = false;
        'o: for i in 0..rs.len() {
            for j in (i + 1)..rs.len() {
                let (a, b) = (rs[i], rs[j]);
                let u = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
                let area = |r: [i32; 4]| ((r[2] - r[0]) as i64) * ((r[3] - r[1]) as i64);
                let overlap = a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
                if overlap && area(u) <= (area(a) + area(b)) * 3 / 2 + 64 { rs[i] = u; rs.remove(j); changed = true; break 'o; }
            }
        }
    }
    rs
}
