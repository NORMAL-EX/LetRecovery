//! NavigationView（PaneDisplayMode=Auto，左侧窗格）—— controls/dev/NavigationView（NavigationView.xaml / NavigationView_themeresources.xaml /
//! NavigationView.cpp）+ controls/dev/SplitView（SplitView_themeresources.xaml）+ NavigationBackButton.xaml。
//! 样式数值全部经 gen::tokens 取自 microsoft-ui-xaml@1ca29b7；C++ 中的常量与布局逻辑在此逐条注明 file:line。
//! 显示模式（NavigationView.cpp:1624-1703、:3077-3104）：宽 ≥ ExpandedModeThresholdWidth → Expanded（SplitView CompactInline）；
//! 宽 < CompactModeThresholdWidth → Minimal（Overlay）；其余 Compact（CompactOverlay）。
use crate::anim::{bezier_ease, parse_duration};
use crate::canvas::Canvas;
use crate::controls::weight_of;
use crate::geom::*;
use crate::gen::anim_back::BACK;
use crate::gen::anim_globalnav::GLOBAL_NAV;
use crate::gen::anim_settings::SETTINGS;
use crate::gen::tokens;
use crate::lottie::{AnimatedVisual, IconState};
use crate::res::*;
use crate::text::{IconSrc, Shaped};
use crate::ui::*;

const NV: &StyleDef = &tokens::STYLE_NAVVIEW;
const NVI: &StyleDef = &tokens::STYLE_NAVVIEW_ITEM;
const PR: &StyleDef = &tokens::STYLE_NAV_ITEM_PRESENTER_LEFT;
const TG: &StyleDef = &tokens::STYLE_NAV_PANE_TOGGLE;
const BK: &StyleDef = &tokens::STYLE_NAV_BACK_BUTTON;
const HD: &StyleDef = &tokens::STYLE_NAV_HEADER;

/// NavigationView.cpp:90-91 c_backButtonHeight / c_backButtonWidth
const C_BACK_BUTTON_HEIGHT: f32 = 40.0;
const C_BACK_BUTTON_WIDTH: f32 = 40.0;
/// 阈值默认值：controls/dev/Generated/NavigationView.properties.cpp:101（641）/ :145（1008）
pub const COMPACT_MODE_THRESHOLD: f32 = 641.0;
pub const EXPANDED_MODE_THRESHOLD: f32 = 1008.0;
/// OpenPaneLength 默认值：NavigationView.properties.cpp:343；TemplateSettings.OpenPaneLength = max(0, min(宽, OpenPaneLength))（NavigationView.cpp:1604-1613）
pub const OPEN_PANE_LENGTH: f32 = 320.0;
/// 浮层窗格动画（SplitView_themeresources.xaml:55-79 / 111-140 打开 0:0:0.35；177-199 / 229-258 关闭 0:0:0.12；KeySpline 0.1,0.9 0.2,1.0）
const OVERLAY_OPEN: f64 = 0.35;
const OVERLAY_CLOSE: f64 = 0.12;
const OVERLAY_SPLINE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// 内联窗格动画 KeySpline（SplitView_themeresources.xaml:355-405：0.0,0.35 0.15,1.0）
const INLINE_SPLINE: [f32; 4] = [0.0, 0.35, 0.15, 1.0];
/// 选中指示条动画（NavigationView.cpp:2218-2221 缓动点，2410-2460 PlayIndicatorAnimations：600ms、第 0.333 处单步、CenterPoint 200ms）
const IND_DURATION: f64 = 0.6;
/// 推迟开始的动画在重活那一帧之后的第一帧走一帧（60 Hz）
const FRAME: f64 = 1.0 / 60.0;
const IND_CENTER_DURATION: f64 = 0.2;
const IND_STEP: f32 = 0.333;
const IND_FRAME1: [f32; 4] = [0.9, 0.1, 1.0, 0.2];
const IND_FRAME2: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// 菜单区滚轮平滑滚动时长（与页面 ScrollViewer 相同的推断值）
const MENU_SMOOTH: f64 = 0.25;
/// 窗格浮起阴影的高度：PaneOverlayShadowDepth 默认值（NavigationView.cpp:97）
pub const PANE_SHADOW_Z: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Minimal, Compact, Expanded }

pub struct NavItem {
    pub label: String, pub glyph: Option<char>, pub anim_icon: Option<&'static AnimatedVisual>, pub enabled: bool,
    /// 不显示（不占位置，不能用键盘或指针选中）
    pub hidden: bool,
    pub over: bool, pub pressed: bool, icon: IconState, sh: Option<Shaped>, rect: Rect,
}
impl NavItem {
    pub fn new(label: &str, glyph: Option<char>) -> NavItem {
        NavItem { label: label.into(), glyph, anim_icon: None, enabled: true, hidden: false, over: false, pressed: false, icon: IconState::new(), sh: None, rect: Rect::default() }
    }
    /// 设置项：AnimatedIcon(AnimatedSettingsVisualSource)，文字 SR_SettingsButtonName（NavigationView.cpp:1431-1447；Strings/en-us/Resources.resw:132-133）
    pub fn settings() -> NavItem { NavItem { anim_icon: Some(&SETTINGS), ..NavItem::new("Settings", None) } }
}

#[derive(Default)]
struct Btn { over: bool, pressed: bool, key: bool, icon: IconState, rect: Rect }

/// 键盘焦点所在的 NavigationView 部件
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavFocus { Toggle, Item(usize) }

struct PaneAnim { opening: bool, t0: f64 }
struct IndAnim { prev: usize, next: usize, t0: f64 }

/// 某一时刻窗格与内容的几何（SplitView 状态 + 过渡动画求值）
#[derive(Clone, Copy, Debug)]
pub struct PaneVis { pub col: f32, pub clip: f32, pub pane_dx: f32, pub content_dx: f32, pub list_full: bool, pub overlay: bool, pub visible: bool }

pub struct NavView {
    pub items: Vec<NavItem>, pub footer: Vec<NavItem>, pub selected: usize, pub header: String,
    /// 菜单项 / 页脚项各自所在 ScrollViewer 的视口（MenuItemsScrollViewer / FooterItemsScrollViewer，NavigationView.xaml:363、380）
    menu_view: Rect, footer_view: Rect,
    /// 窗格离屏层（跨帧复用，按打开宽度 × 窗口高度分配）
    layer: Option<Canvas>, layer_key: Option<(u64, Vec<u64>)>,
    /// 窗格层的草稿画布（与层同尺寸、同原点）：只重画某几块时在这里画再拷进层
    pscratch: Option<Canvas>,
    /// 窗格层上次的几何：(与高度无关的指纹, 窗口高度, 菜单视口, 各条目矩形)。只有窗口高度变了时，只重画菜单视口底边以下那一段
    pane_geo: Option<(u64, f32, Rect, Vec<Rect>)>,
    /// 窗格层上一帧把指示条画在了哪些条目里。动画没播完又切换时 `ind` 换成新的一对，原来那两条还留在层上，要靠它擦掉
    /// （LetRecovery 补丁 0005：以前没有记，快速切换、连点返回之后会留下好几条）
    ind_shown: Vec<usize>,
    /// 菜单区子画布（重画窗格的一块时复用，不每帧分配）
    mscratch: Option<Canvas>,
    /// 指示条动画的开始时刻延后：2 = 刚切换（下一帧按 0 进度画），1 = 再下一帧把开始时刻定为“上一帧”——切页那一帧（新页面构建、排版、整页重画）
    /// 多慢都不吃掉动画的开头。WinUI 的组合动画也是 UI 线程提交那一帧之后才开始走
    ind_defer: u8,
    /// 窗格浮起阴影的模糊结果缓存
    pshadow: [crate::shadow::ShadowCache; 2],
    /// 菜单区与页脚之间的分隔线（VisualItemsSeparator；菜单放不下时显示）
    sep: Option<Rect>,
    pub open: bool, force_closed: bool, pub mode: Mode, mode_set: bool, pane: Option<PaneAnim>, ind: Option<IndAnim>,
    toggle: Btn, back: Btn, pub back_enabled: bool, pub back_requested: bool, pub focus: Option<NavFocus>, pub kbd: bool, pub size: (f32, f32), hsh: Option<Shaped>, pub crumb: Crumbs, hsh_text: String,
    /// 菜单区 ScrollViewer（MenuItemsScrollViewer，VerticalScrollBarVisibility=Auto）：滚动偏移（DIP）、内容高、滚动条、滚轮平滑滚动 (起点, 终点, 开始时刻)、
    /// 滚动条过渡结束时刻；上次看到的键盘焦点（焦点移到菜单项时滚到可见）
    menu_scroll: f32, menu_ext: f32, pub mbar: crate::scroll::ScrollBar, msmooth: Option<(f32, f32, f64)>, mbar_until: f64, last_focus: Option<NavFocus>,
    /// fluent::app 的窗格层指纹（update_pane_layer）
    app_keys: Option<(u64, u64, Vec<u64>)>,
}

fn ev(cx: &Ctx, st: &'static StyleDef, e: Option<&'static str>) -> Val { match e { Some(e) => cx.res.eval(e, st, &|_| None), None => Val::None } }
fn res_num(cx: &Ctx, k: &str) -> f32 { cx.res.num(k).unwrap_or(0.0) }
fn res_thick(cx: &Ctx, k: &str) -> [f32; 4] { cx.res.get(k).and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]) }
fn res_corner(cx: &Ctx, k: &str) -> [f32; 4] { cx.res.get(k).and_then(|r| cx.res.v_corner(Val::R(r))).unwrap_or([0.0; 4]) }
fn res_dur(cx: &Ctx, k: &str) -> f64 { match cx.res.get(k) { Some(R::Str(s)) => parse_duration(s).unwrap_or(0.0), _ => 0.0 } }
/// 画刷资源；AcrylicBrush 暂用其 FallbackColor（应用内亚克力的模糊/噪点未实现，见剩余差异）
fn res_brush(cx: &Ctx, k: &str) -> Option<Brush> {
    match cx.res.get(k)? { R::Acrylic(a) => Some(Brush::Solid(cx.res.color(a.fallback))), r => cx.res.brush_of(r) }
}
/// 视觉状态 Setter / 动画终值 > 模板属性
fn st_val(cx: &Ctx, st: &'static StyleDef, states: &[&str], el: &str, prop: &str) -> Val {
    let key = format!("{el}.{prop}");
    if let Some(v) = state_setter(st, states, &key) { return ev(cx, st, Some(v)); }
    ev(cx, st, element_prop(st, states, el, prop))
}
fn icon_state(st: &'static StyleDef, states: &[&str], el: &str) -> &'static str {
    state_setter(st, states, &format!("{el}.(controls:AnimatedIcon.State)"))
        .or_else(|| st.named.iter().find(|n| n.name == el).and_then(|n| n.attrs.iter().find(|(k, _)| k.ends_with("AnimatedIcon.State")).map(|(_, v)| *v)))
        .unwrap_or("Normal")
}
fn solid(b: Option<Brush>) -> u32 { b.and_then(|b| b.solid()).unwrap_or(0) }

impl NavView {
    pub fn new(items: Vec<NavItem>, footer: Vec<NavItem>) -> NavView {
        NavView { items, footer, menu_view: Rect::default(), footer_view: Rect::default(), layer: None, layer_key: None, selected: 0, header: String::new(), open: true, force_closed: false, mode: Mode::Expanded, mode_set: false, pane: None, ind: None,
            toggle: Btn::default(), back: Btn::default(), back_enabled: false, back_requested: false, focus: None, kbd: false, size: (0.0, 0.0), hsh: None, crumb: Crumbs::default(), hsh_text: String::new(),
            sep: None, pscratch: None, pane_geo: None, ind_shown: Vec::new(), mscratch: None, ind_defer: 0, pshadow: Default::default(), menu_scroll: 0.0, menu_ext: 0.0, mbar: crate::scroll::ScrollBar::new(true), msmooth: None, mbar_until: 0.0, last_focus: None, app_keys: None }
    }
    pub fn count(&self) -> usize { self.items.len() + self.footer.len() }
    /// 显示出来的菜单项数（隐藏的不占位置）
    fn visible_items(&self) -> usize { self.items.iter().filter(|i| !i.hidden).count() }
    /// 设置隐藏的条目（下标：菜单项在前、页脚项在后）；变了返回 true 并整个重画
    /// 锁住 / 解锁（LetRecovery）：除 `current` 外的条目都不可用；变了返回 true 并整个重画
    pub fn set_locked(&mut self, locked: bool, current: usize) -> bool {
        let mut changed = false;
        for i in 0..self.count() { let e = !locked || i == current; let it = self.item_mut(i); if it.enabled != e { it.enabled = e; it.over = false; it.pressed = false; changed = true; } }
        if changed { if let Some(NavFocus::Item(i)) = self.focus { if locked && i != current { self.focus = None; } } self.invalidate(); }
        changed
    }
    pub fn set_hidden(&mut self, hidden: &[usize]) -> bool {
        let mut changed = false;
        for i in 0..self.count() { let h = hidden.contains(&i); let it = self.item_mut(i); if it.hidden != h { it.hidden = h; it.over = false; it.pressed = false; changed = true; } }
        if changed { if let Some(NavFocus::Item(i)) = self.focus { if hidden.contains(&i) { self.focus = None; } } self.invalidate(); }
        changed
    }
    fn item(&self, i: usize) -> &NavItem { if i < self.items.len() { &self.items[i] } else { &self.footer[i - self.items.len()] } }
    fn item_mut(&mut self, i: usize) -> &mut NavItem { let n = self.items.len(); if i < n { &mut self.items[i] } else { &mut self.footer[i - n] } }
    fn compact_len(&self, cx: &Ctx) -> f32 { cx.res.v_num(ev(cx, NV, setter(NV, "CompactPaneLength"))).unwrap_or(0.0) }
    fn open_len(&self) -> f32 { OPEN_PANE_LENGTH.min(self.size.0).max(0.0) }
    /// IsBackButtonVisible=Auto（NavigationView.idl:244）且非 Xbox → 显示（NavigationView.cpp:2119-2123）；Minimal 且窗格打开时不显示（:2085-2088）
    fn show_back(&self) -> bool { !(self.mode == Mode::Minimal && self.open) }
    /// 关闭按钮：窗格打开、PaneDisplayMode=Auto 且 DisplayMode=Minimal（NavigationView.cpp:2096-2117）
    fn show_close(&self) -> bool { self.open && self.mode == Mode::Minimal }

    /// UpdateAdaptiveLayout（NavigationView.cpp:1624-1703）+ 按钮事件规则（:1872-1885、:5293-5299）
    pub fn set_width(&mut self, w: f32) {
        let m = if w >= EXPANDED_MODE_THRESHOLD { Mode::Expanded } else if w > 0.0 && w < COMPACT_MODE_THRESHOLD { Mode::Minimal } else { Mode::Compact };
        if !self.mode_set {
            self.mode_set = true;
            self.mode = m;
            self.open = m == Mode::Expanded; // 初始非强制更新：Minimal/Compact 关闭窗格（:1673-1678），Expanded 打开（:1684-1690）
            return;
        }
        if m == self.mode { return; }
        let prev = self.mode;
        self.mode = m;
        self.pane = None; // 显示模式切换按无过渡处理（UpdateVisualStateForDisplayModeGroup useTransitions=false，:3077-3130）
        if m == Mode::Expanded && !self.force_closed { self.open = true; }
        if (prev == Mode::Expanded && m == Mode::Compact) || m == Mode::Minimal { self.open = false; }
    }
    fn set_open(&mut self, v: bool, now: f64, anim: bool) {
        if self.open == v { return; }
        self.open = v;
        self.pane = if anim { Some(PaneAnim { opening: v, t0: now }) } else { None };
    }
    /// 换语言：只换各项文字（清掉它们的排版缓存与窗格层指纹），其余状态不动
    pub fn relabel(&mut self, items: &[String], footer: &[String]) {
        for (it, l) in self.items.iter_mut().zip(items) { if it.label != *l { it.label = l.clone(); it.sh = None; } }
        for (it, l) in self.footer.iter_mut().zip(footer) { if it.label != *l { it.label = l.clone(); it.sh = None; } }
        self.layer_key = None;
    }
    pub fn toggle_pane(&mut self, now: f64, anim: bool) {
        // OnPaneToggleButtonClick（NavigationView.cpp:1872-1885）
        if self.open { self.force_closed = true; self.set_open(false, now, anim); } else { self.force_closed = false; self.set_open(true, now, anim); }
    }
    /// 窗格几何求值（SplitView 视觉状态与过渡）
    pub fn pane_vis(&self, cx: &Ctx) -> PaneVis {
        let (c, o) = (self.compact_len(cx), self.open_len());
        let d = (o - c).max(0.0);
        let t = |a: &PaneAnim| (cx.now - a.t0) as f32;
        let active = |a: &PaneAnim, dur: f64| cx.anim && (cx.now - a.t0) < dur;
        match self.mode {
            Mode::Expanded => {
                // 只在开始时排版一次（逐帧排版太耗时）。收起：内容排成最终宽度，跟着窗格边缘左移（WinUI 原样）；
                // 展开：内容排成最终宽度、直接放在最终位置，窗格伸出来补上空位——内容不会先往左再往右来回动
                let full = res_dur(cx, "SplitViewPaneAnimationOpenDuration");
                let e = |a: &PaneAnim, dur: f64| if dur <= 0.0 { 1.0 } else { bezier_ease(INLINE_SPLINE, (t(a) / dur as f32).clamp(0.0, 1.0)) };
                match &self.pane {
                    // ClosedCompactLeft→OpenInlineLeft（SplitView_themeresources.xaml:355-381）：窗格裁剪 −Δ→0（OpenDuration）；内容一开始就在最终位置
                    Some(a) if a.opening && active(a, full) => PaneVis { col: o, clip: o - d * (1.0 - e(a, full)), pane_dx: 0.0, content_dx: 0.0, list_full: true, overlay: false, visible: true },
                    // OpenInlineLeft→ClosedCompactLeft（:382-405）：裁剪 0→−Δ，内容 +Δ→0 跟着窗格边缘；ListSizeCompact 在 PaneClosing 时生效（NavigationView.cpp:1977-1986）
                    Some(a) if !a.opening && active(a, full) => PaneVis { col: c, clip: o - d * e(a, full), pane_dx: 0.0, content_dx: d * (1.0 - e(a, full)), list_full: false, overlay: false, visible: true },
                    _ => if self.open { PaneVis { col: o, clip: o, pane_dx: 0.0, content_dx: 0.0, list_full: true, overlay: false, visible: true } }
                         else { PaneVis { col: c, clip: c, pane_dx: 0.0, content_dx: 0.0, list_full: false, overlay: false, visible: true } },
                }
            }
            Mode::Compact => {
                let e = |a: &PaneAnim, dur: f64| bezier_ease(OVERLAY_SPLINE, (t(a) / dur as f32).clamp(0.0, 1.0));
                match &self.pane {
                    // ClosedCompactLeft→OpenCompactOverlayLeft（:111-140）：裁剪 −Δ→0；PaneOverlaying（NavigationView.cpp:5523-5535）
                    Some(a) if a.opening && active(a, OVERLAY_OPEN) => PaneVis { col: c, clip: c + d * e(a, OVERLAY_OPEN), pane_dx: 0.0, content_dx: 0.0, list_full: true, overlay: true, visible: true },
                    // OpenCompactOverlayLeft→ClosedCompactLeft（:229-258）：裁剪 0→−Δ；IsPaneOpen=false 时即 PaneNotOverlaying
                    Some(a) if !a.opening && active(a, OVERLAY_CLOSE) => PaneVis { col: c, clip: o - d * e(a, OVERLAY_CLOSE), pane_dx: 0.0, content_dx: 0.0, list_full: false, overlay: false, visible: true },
                    _ => if self.open { PaneVis { col: c, clip: o, pane_dx: 0.0, content_dx: 0.0, list_full: true, overlay: true, visible: true } }
                         else { PaneVis { col: c, clip: c, pane_dx: 0.0, content_dx: 0.0, list_full: false, overlay: false, visible: true } },
                }
            }
            Mode::Minimal => {
                let e = |a: &PaneAnim, dur: f64| bezier_ease(OVERLAY_SPLINE, (t(a) / dur as f32).clamp(0.0, 1.0));
                match &self.pane {
                    // Closed→OpenOverlayLeft（:55-79）：PaneTransform −OpenPaneLength→0
                    Some(a) if a.opening && active(a, OVERLAY_OPEN) => PaneVis { col: 0.0, clip: o, pane_dx: -o * (1.0 - e(a, OVERLAY_OPEN)), content_dx: 0.0, list_full: true, overlay: true, visible: true },
                    // OpenOverlayLeft→Closed（:177-199）：PaneTransform 0→−OpenPaneLength
                    Some(a) if !a.opening && active(a, OVERLAY_CLOSE) => PaneVis { col: 0.0, clip: o, pane_dx: -o * e(a, OVERLAY_CLOSE), content_dx: 0.0, list_full: true, overlay: false, visible: true },
                    _ => PaneVis { col: 0.0, clip: o, pane_dx: 0.0, content_dx: 0.0, list_full: true, overlay: self.open, visible: self.open },
                }
            }
        }
    }
    pub fn animating(&self, now: f64) -> bool {
        if self.ind_defer != 0 || self.crumb_animating(now) { return true; }
        self.pane.as_ref().map(|a| now - a.t0 < OVERLAY_OPEN.max(0.25)).unwrap_or(false)
            || self.ind.as_ref().map(|a| now - a.t0 < IND_DURATION).unwrap_or(false)
            || self.toggle.icon.animating(now) || self.back.icon.animating(now)
            || self.items.iter().chain(self.footer.iter()).any(|i| i.icon.animating(now))
            || self.msmooth.is_some() || now < self.mbar_until
    }

    // ---------- 布局 ----------
    /// 内容区（ContentGrid）矩形：SplitView 第 1 列（含内容 TranslateX）
    pub fn content_rect(&self, cx: &Ctx) -> Rect {
        let v = self.pane_vis(cx);
        let s = cx.scale;
        // 内容的 TranslateX（窗格开合动画）不参与排版，在绘制时按整像素平移（content_shift_px），与 WinUI 的 RenderTransform 一致
        let _ = v.content_dx;
        Rect::new(lr(v.col, s), 0.0, (self.size.0 - v.col).max(0.0), self.size.1)
    }
    fn minimal(&self) -> bool { self.mode == Mode::Minimal }
    /// ContentGrid 边框 / 圆角 / 外边距（Minimal 视觉状态改用 NavigationViewMinimal*，NavigationView.xaml:15-22）
    fn content_border(&self, cx: &Ctx) -> [f32; 4] {
        lr_thick(res_thick(cx, if self.minimal() { "NavigationViewMinimalContentGridBorderThickness" } else { "NavigationViewContentGridBorderThickness" }), cx.scale)
    }
    fn content_corner(&self, cx: &Ctx) -> [f32; 4] { res_corner(cx, if self.minimal() { "NavigationViewMinimalContentGridCornerRadius" } else { "NavigationViewContentGridCornerRadius" }) }
    fn header_font(&self, cx: &Ctx) -> (f32, u16) { (cx.res.v_num(ev(cx, HD, setter(HD, "FontSize"))).unwrap_or(0.0), weight_of(cx.res.v_str(ev(cx, HD, setter(HD, "FontWeight"))))) }
    /// HeaderContent 矩形（第 1 行，MinHeight=PaneToggleButtonHeight，Margin=NavigationViewHeaderMargin / Minimal: NavigationViewMinimalHeaderMargin）
    pub fn header_rect(&self, cx: &Ctx) -> Rect {
        let s = cx.scale;
        let cr = self.content_rect(cx);
        let bt = self.content_border(cx);
        let m = if self.minimal() { res_thick(cx, "NavigationViewMinimalHeaderMargin") } else { cx.res.v_thick(ev(cx, HD, setter(HD, "Margin"))).unwrap_or([0.0; 4]) };
        let (fs, fw) = self.header_font(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        let h = res_num(cx, "PaneToggleButtonHeight").max(lr_ceil(lh, s));
        // 页眉与页面内容左对齐（页面左内边距 PAGE_PAD_LEFT，见 app/root.rs）。最小模式的页眉在窗格按钮下面一行（上边距 44），不用再往右让
        let x = cr.x + bt[0] + PAGE_PAD_LEFT;
        Rect::new(lr(x, s), lr(cr.y + bt[1] + m[1], s), (cr.right() - x - m[2]).max(0.0), h)
    }
    /// 页面（ContentPresenter，第 2 行）左上角
    pub fn page_origin(&self, cx: &Ctx) -> (f32, f32) {
        let cr = self.content_rect(cx);
        let bt = self.content_border(cx);
        let hr = self.header_rect(cx);
        let visible = !self.header.is_empty(); // UpdateHeaderVisibility：Header 非空且 AlwaysShowHeader(默认 true)（NavigationView.cpp:5007-5012）
        // 最小模式没有窗格，返回和菜单按钮直接浮在页面左上角：没有页眉的页面往下让，不然和自己的标题叠在一起（LetRecovery 补丁 0009）
        let bar = if self.minimal() { res_thick(cx, "NavigationViewMinimalHeaderMargin")[1] } else { 0.0 };
        (cr.x + bt[0], if visible { hr.bottom() } else { cr.y + bt[1] + bar })
    }
    fn item_font(&self, cx: &Ctx) -> (f32, u16) {
        (cx.res.v_num(ev(cx, NVI, setter(NVI, "FontSize"))).unwrap_or(0.0), weight_of(cx.res.v_str(ev(cx, NVI, setter(NVI, "FontWeight")))))
    }
    /// 窗格内各行（PaneContentGrid，NavigationView.xaml:291-389）
    pub fn layout(&mut self, cx: &Ctx, win: (f32, f32)) {
        let s = cx.scale;
        self.size = win;
        self.set_width(win.0);
        let v = self.pane_vis(cx);
        let c = self.compact_len(cx);
        let (fs, fw) = self.item_font(cx);
        for i in 0..self.count() { let it = self.item_mut(i); if it.sh.is_none() { it.sh = Some(cx.fonts.shape(&it.label, fs, fw)); } }
        if self.header != self.hsh_text || (self.hsh.is_none() && !self.header.is_empty()) {
            let (hfs, hfw) = self.header_font(cx);
            self.hsh = if self.header.is_empty() { None } else { Some(cx.fonts.shape(&self.header, hfs, hfw)) };
            self.hsh_text = self.header.clone();
        }
        self.crumb_update(cx);
        // PaneRoot 边框 1（RootSplitView.BorderThickness=NavigationViewBorderThickness，NavigationView.xaml:289）+ PaneContentGrid 外边距 −1,3（NavigationViewPaneContentGridMargin）
        let pb = lr_thick(res_thick(cx, "NavigationViewBorderThickness"), s);
        let pm = res_thick(cx, "NavigationViewPaneContentGridMargin");
        // 窗格滑入（最小模式）的平移不参与排版：条目按最终位置排，合成窗格层时整像素平移
        let _ = v.pane_dx;
        let px = pb[0] + pm[0];
        let pw = if v.list_full { self.open_len() - pb[0] - pb[2] - pm[0] - pm[2] } else { c }; // ListSizeCompact：PaneContentGrid.Width=CompactPaneLength（NavigationView.xaml:84）
        let top = pb[1] + pm[1];
        let bottom = win.1 - pb[3] - pm[3];
        // 第 1 行：返回按钮行，非 Overlay 且显示返回按钮时 c_backButtonHeight（NavigationView.cpp:5178-5196）
        let row1 = if self.mode != Mode::Minimal && self.show_back() { C_BACK_BUTTON_HEIGHT } else { 0.0 };
        // 第 2 行：TogglePaneButtonVisible → MinHeight NavigationViewPaneHeaderRowMinHeight（NavigationView.xaml:30-35）；内部 PaneHeaderContentBorderRow MinHeight=PaneToggleButtonHeight（cpp:5101-5104）
        let row2 = res_num(cx, "NavigationViewPaneHeaderRowMinHeight").max(res_num(cx, "PaneToggleButtonHeight"));
        // 条目：LayoutRoot MinHeight=NavigationViewItemOnLeftMinHeight，Margin=NavigationViewItemButtonMargin（主题资源 :451）
        let ih = res_num(cx, "NavigationViewItemOnLeftMinHeight");
        let im = res_thick(cx, "NavigationViewItemButtonMargin");
        let row_h = ih + im[1] + im[3];
        // 两个视口：菜单区（ItemsContainerGrid 第 0 行，* 高）与页脚区（第 3 行）；其间 FooterContentBorder 的外边距（xaml:377）
        let foot_top = bottom - self.footer.len() as f32 * row_h;
        let fm = cx.res.v_thick(ev(cx, NV, attr(NV, "FooterContentBorder", "Margin"))).unwrap_or([0.0; 4]);
        let menu_top = top + row1 + row2;
        // UpdatePaneLayout（NavigationView.cpp:1705-1850）：菜单项与页脚放不下时显示 VisualItemsSeparator（模板第 1 行，NavigationView.xaml:375，
        // 视觉状态 SeparatorVisible :172），菜单区（第 0 行，*）让出它的高度 = 元素 Margin + NavigationViewItemSeparatorMargin + Height
        let avail = (foot_top - fm[1] - fm[3] - menu_top).max(0.0);
        let sep_vis = self.visible_items() as f32 * row_h > avail + 0.5;
        let (sm, sth) = (res_thick(cx, "NavigationViewItemSeparatorMargin"), res_num(cx, "NavigationViewItemSeparatorHeight"));
        let em = cx.res.v_thick(ev(cx, NV, attr(NV, "VisualItemsSeparator", "Margin"))).unwrap_or([0.0; 4]);
        let sep_h = if sep_vis { em[1] + sm[1] + sth + sm[3] + em[3] } else { 0.0 };
        self.menu_view = Rect::new(px, lr(menu_top, s), pw, lr((avail - sep_h).max(0.0), s));
        self.sep = if sep_vis { Some(Rect::new(px + em[0] + sm[0], lr(self.menu_view.bottom() + em[1] + sm[1], s), (pw - em[0] - em[2] - sm[0] - sm[2]).max(0.0), lr(sth, s).max(1.0 / s))) } else { None };
        self.footer_view = Rect::new(px, foot_top, pw, (bottom - foot_top).max(0.0));
        // 菜单项放不下时菜单区可滚动（MenuItemsScrollViewer），偏移对齐物理像素；滚轮按页面同样的 0.25 s 缓出
        self.menu_ext = self.visible_items() as f32 * row_h;
        let maxs = (self.menu_ext - self.menu_view.h).max(0.0);
        if let Some((from, to, t0)) = self.msmooth {
            let p = (((cx.now - t0) / MENU_SMOOTH) as f32).clamp(0.0, 1.0);
            self.menu_scroll = from + (to - from) * bezier_ease([0.0, 0.0, 0.0, 1.0], p);
            if p >= 1.0 || !cx.anim { self.menu_scroll = to; self.msmooth = None; }
        }
        // 键盘焦点移到菜单项上：滚到可见（BringIntoView）
        if self.focus != self.last_focus {
            if let Some(NavFocus::Item(i)) = self.focus {
                if i < self.items.len() {
                    let vi = self.items[..i].iter().filter(|x| !x.hidden).count() as f32;
                    let (a, b) = (vi * row_h, (vi + 1.0) * row_h);
                    if a < self.menu_scroll { self.menu_scroll = a; self.msmooth = None; } else if b > self.menu_scroll + self.menu_view.h { self.menu_scroll = b - self.menu_view.h; self.msmooth = None; }
                }
            }
            self.last_focus = self.focus;
        }
        self.menu_scroll = self.menu_scroll.clamp(0.0, maxs);
        let ms = lr(self.menu_scroll, s);
        let mut y = menu_top - ms;
        for i in 0..self.items.len() {
            if self.items[i].hidden { self.items[i].rect = Rect::default(); continue; }
            self.items[i].rect = Rect::new(lr(px + im[0], s), lr(y + im[1], s), lr(pw - im[0] - im[2], s), ih);
            y += row_h;
        }
        // 页脚：FooterContentBorder Margin 0,0,0,4（xaml:377）+ 页脚条目贴底（ItemsContainerGrid 第 3 行）
        let mut fy = foot_top;
        for f in self.footer.iter_mut() { if f.hidden { f.rect = Rect::default(); continue; } f.rect = Rect::new(lr(px + im[0], s), lr(fy + im[1], s), lr(pw - im[0] - im[2], s), ih); fy += row_h; }
        // 菜单滚动条：与页面相同的 ScrollBar（指针在菜单区活动时显示细条，悬停展开）
        let size = res_num(cx, "ScrollBarSize");
        let mv = self.menu_view;
        self.mbar.visible = maxs > 0.5 && mv.h > 0.0;
        self.mbar.viewport = mv.h; self.mbar.extent = self.menu_ext; self.mbar.offset = ms;
        self.mbar.rect = Rect::new(mv.right() - size, mv.y, size, mv.h);
        self.mbar_until = self.mbar.busy_until(cx);
        // 按钮栏 ButtonHolderGrid（xaml:186，Margin=NavigationViewButtonHolderGridMargin）
        let hm = res_thick(cx, "NavigationViewButtonHolderGridMargin");
        let bm = if self.minimal() { [4.0, 2.0, 0.0, 2.0] } else { cx.res.v_thick(ev(cx, BK, setter(BK, "Margin"))).unwrap_or([0.0; 4]) }; // Minimal：NavigationBackButtonSmallStyle Margin 4,2,0,2
        let bh = cx.res.v_num(ev(cx, BK, setter(BK, "Height"))).unwrap_or(0.0);
        let bw = c - 8.0; // Width = TemplateSettings.SmallerPaneToggleButtonWidth（NavigationView.cpp:2029-2049）
        self.back.rect = Rect::new(bm[0], hm[1] + bm[1], bw, bh);
        // 汉堡按钮：Width = PaneToggleButtonWidth = CompactPaneLength（UpdatePaneToggleSize，cpp:5038-5079）；Overlay 时左边距 c_backButtonWidth，否则上边距 c_backButtonHeight（cpp:5380-5389）
        let tm = if self.show_back() || self.show_close() { if self.minimal() { [C_BACK_BUTTON_WIDTH, 0.0] } else { [0.0, C_BACK_BUTTON_HEIGHT] } } else { [0.0, 0.0] };
        let th = cx.res.v_num(ev(cx, TG, setter(TG, "MinHeight"))).unwrap_or(0.0);
        let tp = cx.res.v_thick(ev(cx, TG, setter(TG, "Padding"))).unwrap_or([0.0; 4]);
        self.toggle.rect = Rect::new(tm[0], hm[1] + tm[1], c, th + tp[1] + tp[3]);
    }

    // ---------- 绘制 ----------
    /// ContentGrid 背景/边框 + Header（位于内容层，随内容 TranslateX 移动）
    pub fn paint_content(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let cr = self.content_rect(cx);
        let bg = res_brush(cx, "NavigationViewContentBackground");
        let bb = res_brush(cx, "NavigationViewContentGridBorderBrush");
        paint_border(cv, &BorderSpec { rect: cr, thickness: self.content_border(cx), corner: self.content_corner(cx), background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let _ = s;
        if !self.crumb.sh.is_empty() { self.paint_crumbs(cv, cx, Rect::new(cr.x, cr.y, cr.w, cr.h)); }
    }
    fn pointer_state(it: &NavItem, sel: bool) -> &'static str {
        let pr = it.pressed && it.over;
        match (sel, pr, it.over) { (true, true, _) => "PressedSelected", (true, false, true) => "PointerOverSelected", (true, _, _) => "Selected", (false, true, _) => "Pressed", (false, false, true) => "PointerOver", _ => "Normal" }
    }
    /// 窗格（裁剪层）+ 按钮栏；窗格位于内容之上（PaneRoot Canvas.ZIndex=1，SplitView_themeresources.xaml:700）
    pub fn paint_pane(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let v = self.pane_vis(cx);
        if v.visible && v.clip > 0.0 {
            let clip = Rect::new(0.0, 0.0, (v.clip + v.pane_dx).max(0.0).min(self.size.0), self.size.1);
            // 窗格浮起时的阴影（ShadowCaster，画在窗格层之下；只要区域与阴影范围相交就画，阴影只写区域内的像素）
            if let Some((sx, sw, sop)) = self.shadow_caster(cx, &v) {
                let caster = Rect::new(sx + v.pane_dx.min(0.0), 0.0, sw, self.size.1);
                if crate::vis::intersects(crate::shadow::bounds(caster, PANE_SHADOW_Z), crate::vis::canvas_region(cv)) {
                    crate::shadow::paint(cv, caster, 0.0, PANE_SHADOW_Z, cx.res.theme, sop, &mut self.pshadow);
                }
            }
            // 离屏层只覆盖窗格与当前画布（局部重绘区域）的交集；像素网格与整窗绘制一致（窗口原点对齐）
            // 离屏层跨帧复用；局部重绘时只清除、重画、合成区域那一块（像素网格与整窗绘制相同 → 结果逐位一致）
            let rg = crate::vis::canvas_region(cv);
            let (lw, lh) = ((self.open_len() * s).ceil().max(1.0) as u32, (self.size.1 * s).ceil().max(1.0) as u32);
            let lim = ((v.clip.max(0.0).min(self.size.0) * s).ceil().max(1.0) as u32, (clip.h * s).ceil().max(1.0) as u32); // 层内（未平移）要合成的宽度
            if clip.w > 0.0 && crate::vis::intersects(clip, rg) {
                let (mut lc, reused) = match self.layer.take() { Some(c) if c.pm.width() == lw && c.pm.height() == lh && c.scale == s => (c, true), _ => (Canvas::new(lw, lh, s), false) };
                // 层内容按视觉指纹缓存：没变就直接合成（窗格开合动画中层内容不变，只有裁剪宽度在变）；变了整层重画
                // 层内容按视觉指纹缓存：布局没变时只重画状态变了的条目那一块（悬停 / 按下 / 图标过渡），否则整层重画；
                // 窗格开合动画中层内容不变，只有裁剪宽度在变
                let (lk, iks) = self.layer_vis(cx, &v);
                let (lwi, lhi) = (lw as i32, lh as i32);
                let same = reused && self.layer_key.as_ref().map(|(k, _)| *k == lk).unwrap_or(false);
                let blocks: Vec<[i32; 4]> = if same {
                    let old = self.layer_key.as_ref().map(|k| k.1.clone()).unwrap_or_default();
                    (0..self.count()).filter(|&i| old.get(i) != iks.get(i)).filter_map(|i| {
                        let r = crate::vis::inflate(self.item(i).rect, 4.0);
                        let p = [((r.x * s).floor() as i32).max(0), ((r.y * s).floor() as i32).max(0), ((r.right() * s).ceil() as i32).min(lwi), ((r.bottom() * s).ceil() as i32).min(lhi)];
                        if p[2] > p[0] && p[3] > p[1] { Some(p) } else { None }
                    }).collect()
                } else { vec![[0, 0, lwi, lhi]] };
                // 块在与层同尺寸、同原点的草稿画布上画（栅格化坐标与整层一次画完相同 → 逐位一致），再只拷这一块
                let mut sc = match self.pscratch.take() { Some(c) if c.pm.width() == lw && c.pm.height() == lh && c.scale == s => c, _ => Canvas::new(lw, lh, s) };
                for b in blocks {
                    self.render_pane(&mut sc, cx, &v, b);
                    lc.copy_from(&sc, b[0], b[1], b[0], b[1], b[2] - b[0], b[3] - b[1]);
                }
                self.pscratch = Some(sc);
                self.layer_key = Some((lk, iks));
                // 层像素 (0, 0) 对齐窗口像素 (pane_dx, 0)，换算到画布像素要减去画布偏移（局部画布 off ≠ 0）
                cv.composite_aligned(&lc, (v.pane_dx * s).round() as i32 - cv.off.0 as i32, -(cv.off.1 as i32), lim);
                self.layer = Some(lc);
                // 菜单滚动条：画在窗格层之上（自有显示 / 展开过渡，不进缓存层），随窗格平移、窗格裁剪到它之前不显示
                if self.mbar.visible {
                    let r0 = self.mbar.rect;
                    self.mbar.rect.x += v.pane_dx;
                    if self.mbar.rect.right() <= clip.w + 0.01 { self.mbar.paint(cv, cx); }
                    self.mbar.rect = r0;
                }
            }
        }
        self.paint_buttons(cv, cx);
    }
    fn paint_item(&mut self, cv: &mut Canvas, cx: &Ctx, i: usize, list_full: bool) {
        let s = cx.scale;
        let sel = i == self.selected;
        let it = self.item(i);
        let r = it.rect;
        let states = [Self::pointer_state(it, sel)];
        let enabled = it.enabled;
        // Disabled：LayoutRoot.Opacity = ListViewItemDisabledThemeOpacity（主题资源 :497-503）→ 整体离屏合成
        let op = if enabled { 1.0 } else { res_num(cx, "ListViewItemDisabledThemeOpacity") };
        let mut layer = if op < 1.0 { Some({ let mut c = Canvas::new(cv.pm.width(), cv.pm.height(), s); c.off = cv.off; c }) } else { None };
        let target: &mut Canvas = match layer.as_mut() { Some(l) => l, None => cv };
        let corner = cx.res.v_corner(ev(cx, NVI, setter(NVI, "CornerRadius"))).unwrap_or([0.0; 4]); // LayoutRoot.CornerRadius ← Presenter ← NavigationViewItem.CornerRadius
        let bg = cx.res.v_brush(st_val(cx, PR, &states, "LayoutRoot", "Background")).or_else(|| cx.res.v_brush(ev(cx, PR, setter(PR, "Background"))));
        paint_border(target, &BorderSpec { rect: r, thickness: [0.0; 4], corner, background: bg.as_ref(), border: None, bg_outer: true });
        let fg = solid(cx.res.v_brush(st_val(cx, PR, &states, "ContentPresenter", "Foreground")).or_else(|| cx.res.v_brush(ev(cx, PR, setter(PR, "Foreground")))));
        let ifg = solid(cx.res.v_brush(st_val(cx, PR, &states, "Icon", "Foreground")).or_else(|| cx.res.v_brush(ev(cx, PR, setter(PR, "Foreground")))));
        // 图标列宽 = SmallerIconWidth = CompactPaneLength − 8（NavigationViewItemPresenter.cpp:296）；IconBox 高 NavigationViewItemOnLeftIconBoxHeight，水平居中
        let icw = self.compact_len(cx) - 8.0;
        let isz = res_num(cx, "NavigationViewItemOnLeftIconBoxHeight");
        let (ix, iy) = (lr(r.x + (icw - isz) * 0.5, s), lr(r.y + (r.h - isz) * 0.5, s));
        let anim_state = icon_state(PR, &states, "Icon");
        let (now, anim) = (cx.now, cx.anim);
        let glyph = it.glyph;
        let av = it.anim_icon;
        if let Some(av) = av {
            let it = self.item_mut(i);
            it.icon.set(av, anim_state, now, anim);
            it.icon.tick(av, now, anim);
            let k = isz / av.size[1];
            av.render(target, target.xf().pre_translate(ix, iy).pre_scale(k, k), it.icon.progress(), ifg);
        } else if let Some(g) = glyph {
            // 条目图标是 SymbolIcon：先按 ConvertSymbolValueToGlyph（icon.cpp:461）换码位
            match cx.fonts.icon(crate::gen::icons::symbol_glyph(g), isz) {
                Some(IconSrc::Glyph(gs, fi)) => { let (asc, desc, _) = cx.fonts.line_of(fi, isz); cx.fonts.draw(target, &gs, ix, lr(iy + (isz - (asc + desc)) * 0.5, s) + asc, ifg, None); }
                Some(IconSrc::Vector(vi)) => cx.fonts.draw_vector_icon(target, vi, ix, iy, isz, ifg),
                None => {}
            }
        }
        // ContentPresenter：第 1 列，Margin=NavigationViewItemContentPresenterMargin；ContentGrid 右边距 14；ClosedCompactAndTopLevelItem 时列宽为 0（主题资源 :584-597）
        if list_full {
            let it = self.item(i);
            if let Some(sh) = &it.sh {
                let m = res_thick(cx, "NavigationViewItemContentPresenterMargin");
                let cg_right = cx.res.v_thick(ev(cx, PR, attr(PR, "ContentGrid", "Margin"))).unwrap_or([0.0; 4])[2];
                let (fs, fw) = self.item_font(cx);
                let (asc, _, lh) = cx.fonts.line(fs, fw);
                let tx = lr(r.x + icw + m[0], s);
                let avail = (r.h - m[1] - m[3]).max(0.0);
                let ty = lr(r.y + m[1] + (avail - lr_ceil(lh, s)) * 0.5, s);
                let clip = Rect::new(tx, r.y, (r.right() - cg_right - m[2] - tx).max(0.0), r.h);
                cx.fonts.draw(target, sh, tx, ty + asc, fg, Some(clip));
            }
        }
        if let Some(l) = layer { cv.composite(&l, cv.off.0, cv.off.1, 1.0, op); }
        // 键盘焦点：UseSystemFocusVisuals，焦点目标 LayoutRoot（Control.IsTemplateFocusTarget，主题资源 :451）
        if self.kbd && self.focus == Some(NavFocus::Item(i)) { paint_focus(cv, cx, r, [0.0; 4], corner); }
    }
    /// 选中指示条：SelectionIndicator（3×16，RadiusX/Y=NavigationViewSelectionIndicatorRadius，Fill=NavigationViewSelectionIndicatorForeground），
    /// 位于 LayoutRoot 左侧、垂直居中（主题资源 :599-603）；切换时按 PlayIndicatorAnimations 播放
    /// menu：画菜单项（裁剪层）还是页脚项的指示条
    fn paint_indicators(&mut self, cv: &mut Canvas, cx: &Ctx, menu: bool) {
        let s = cx.scale;
        let (w, h, rad) = (res_num(cx, "NavigationViewSelectionIndicatorWidth"), res_num(cx, "NavigationViewSelectionIndicatorHeight"), res_num(cx, "NavigationViewSelectionIndicatorRadius"));
        let fill = res_brush(cx, "NavigationViewSelectionIndicatorForeground");
        let Some(fill) = fill else { return };
        let base = |i: usize| { let r = self.item(i).rect; (r.x, lr(r.y + (r.h - h) * 0.5, s)) };
        // 指示条动画作用在指示条自身的 Visual 上，仍受所在 ScrollViewer 视口裁剪：从菜单项切到页脚的设置项时，
        // 旧指示条滑出菜单区即被裁掉，新指示条只在设置项那一行的视口里出现（看起来像直接出现）。
        // 指示条位于条目模板的 LayoutRoot 之内（NavigationView_themeresources.xaml:451、600-602），LayoutRoot 有 CornerRadius 且有子元素，
        // WinUI 会给它加圆角裁剪、连子元素一起裁（framework.cpp:2682-2707 UpdateRequiresCompNodeForRoundedCorners；uielement.cpp:13458-13462）。
        // 所以指示条的拉伸动画只在各自条目之内可见：远距离切换时中间那段路看不到，旧条在本条目内伸到边缘后消失，新条从边缘进入后收缩。
        let corner = cx.res.v_corner(ev(cx, NVI, setter(NVI, "CornerRadius"))).unwrap_or([0.0; 4]);
        let draw = |cv: &mut Canvas, x: f32, y: f32, pos: f32, scale: f32, center: f32, op: f32, clip: Option<Rect>| {
            if op <= 0.0 { return; }
            let m = clip.and_then(|r| {
                let p = rounded_corners_path(r, corner, None, true)?;
                let mut mk = tiny_skia::Mask::new(cv.pm.width(), cv.pm.height())?;
                mk.fill_path(&p, tiny_skia::FillRule::Winding, true, cv.xf());
                Some(mk)
            });
            let rect = Rect::new(0.0, 0.0, w, h);
            let Some(path) = rounded_corners_path(rect, [rad; 4], None, true) else { return };
            let xf = cv.xf().pre_translate(x, y + pos + center).pre_scale(1.0, scale).pre_translate(0.0, -center);
            let col = match &fill { Brush::Solid(c) => mul_alpha(*c, op), _ => 0 };
            if let Some(mut p) = cv.paint(&Brush::Solid(col), rect) { p.anti_alias = true; cv.pm.fill_path(&path, &p, tiny_skia::FillRule::Winding, xf, m.as_ref()); }
        };
        let active = self.ind.as_ref().filter(|a| cx.anim && cx.now - a.t0 < IND_DURATION);
        match active {
            // 静止时不裁剪（菜单滚动尚未实现，条目可能画在视口之外）；裁剪只在切换动画中生效
            None => { if (self.selected < self.items.len()) == menu { let (x, y) = base(self.selected); draw(cv, x, y, 0.0, 1.0, 0.0, 1.0, None); } }
            Some(a) => {
                let (px, py) = base(a.prev);
                let (nx, ny) = base(a.next);
                let d = ny - py; // nextPos − prevPos（TransformToVisual(PaneContentGrid)，cpp:2270-2290）
                let p = ((cx.now - a.t0) / IND_DURATION) as f32;
                let tc = cx.now - a.t0;
                let ind = |from: f32, to: f32, out: bool| -> (f32, f32, f32, f32) {
                    let s1 = (to - from).abs() / h + 1.0;
                    let pos = if p < IND_STEP { from } else { to }; // 0.333 处单步（IsFinalStepSingleFrame）
                    let scale = if p < IND_STEP { 1.0 + (s1 - 1.0) * bezier_ease(IND_FRAME1, p / IND_STEP) } else { s1 + (1.0 - s1) * bezier_ease(IND_FRAME2, (p - IND_STEP) / (1.0 - IND_STEP)) };
                    let center = if (tc < IND_CENTER_DURATION) == (from < to) { 0.0 } else { h };
                    let op = if out && p >= IND_STEP { 1.0 - bezier_ease(IND_FRAME2, (p - IND_STEP) / (1.0 - IND_STEP)) } else { 1.0 };
                    (pos, scale, center, op)
                };
                let (pp, ps, pc, po) = ind(0.0, d, true);
                if (a.prev < self.items.len()) == menu { draw(cv, px, py, pp, ps, pc, po, Some(self.item(a.prev).rect)); }
                let (np, ns, nc, no) = ind(-d, 0.0, false);
                if (a.next < self.items.len()) == menu { draw(cv, nx, ny, np, ns, nc, no, Some(self.item(a.next).rect)); }
            }
        }
    }
    fn btn_state(b: &Btn, enabled: bool) -> &'static str { if !enabled { "Disabled" } else if b.key || (b.pressed && b.over) { "Pressed" } else if b.over { "PointerOver" } else { "Normal" } }
    fn paint_buttons(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let (now, anim) = (cx.now, cx.anim);
        // 返回/关闭按钮（NavigationBackButtonNormalStyle / Minimal：NavigationBackButtonSmallStyle）：RootGrid 背景 + 16×16 AnimatedIcon(AnimatedBackVisualSource)
        if self.show_back() || self.show_close() {
            let enabled = self.show_close() || self.back_enabled; // IsEnabled = IsBackEnabled（xaml:187）；关闭按钮始终可用
            let st = [Self::btn_state(&self.back, enabled)];
            let r = self.back.rect;
            let corner = cx.res.v_corner(ev(cx, BK, setter(BK, "CornerRadius"))).unwrap_or([0.0; 4]);
            let bg = cx.res.v_brush(st_val(cx, BK, &st, "RootGrid", "Background")).or_else(|| cx.res.v_brush(ev(cx, BK, setter(BK, "Background"))));
            paint_border(cv, &BorderSpec { rect: r, thickness: [0.0; 4], corner, background: bg.as_ref(), border: None, bg_outer: true });
            let fg = solid(cx.res.v_brush(st_val(cx, BK, &st, "Content", "Foreground")).or_else(|| cx.res.v_brush(ev(cx, BK, setter(BK, "Foreground")))));
            let isz = cx.res.v_num(ev(cx, BK, attr(BK, "Content", "Width"))).unwrap_or(0.0);
            self.back.icon.set(&BACK, icon_state(BK, &st, "Content"), now, anim);
            self.back.icon.tick(&BACK, now, anim);
            let (ix, iy) = (lr(r.x + (r.w - isz) * 0.5, s), lr(r.y + (r.h - isz) * 0.5, s));
            let k = isz / BACK.size[1];
            BACK.render(cv, cv.xf().pre_translate(ix, iy).pre_scale(k, k), self.back.icon.progress(), fg);
        }
        // 汉堡按钮（PaneToggleButtonStyle）：LayoutRoot 高 MinHeight、Margin=Padding、圆角 ControlCornerRadius；图标 Border 宽 = MinWidth（模板本地值 SmallerPaneToggleButtonWidth）
        let st = [Self::btn_state(&self.toggle, true)];
        let r = self.toggle.rect;
        let tp = cx.res.v_thick(ev(cx, TG, setter(TG, "Padding"))).unwrap_or([0.0; 4]);
        let lrt = r.deflate(tp);
        let corner = cx.res.v_corner(ev(cx, TG, setter(TG, "CornerRadius"))).unwrap_or([0.0; 4]);
        let bg = cx.res.v_brush(st_val(cx, TG, &st, "LayoutRoot", "Background")).or_else(|| cx.res.v_brush(ev(cx, TG, setter(TG, "Background"))));
        paint_border(cv, &BorderSpec { rect: lrt, thickness: [0.0; 4], corner, background: bg.as_ref(), border: None, bg_outer: true });
        let fg = solid(cx.res.v_brush(st_val(cx, TG, &st, "Icon", "Foreground")).or_else(|| cx.res.v_brush(ev(cx, TG, setter(TG, "Foreground")))));
        let isz = cx.res.v_num(ev(cx, TG, attr(TG, "Icon", "Width"))).unwrap_or(0.0);
        let bw = self.compact_len(cx) - 8.0;
        self.toggle.icon.set(&GLOBAL_NAV, icon_state(TG, &st, "Icon"), now, anim);
        self.toggle.icon.tick(&GLOBAL_NAV, now, anim);
        let (ix, iy) = (lr(lrt.x + (bw - isz) * 0.5, s), lr(lrt.y + (lrt.h - isz) * 0.5, s));
        let k = isz / GLOBAL_NAV.size[1];
        GLOBAL_NAV.render(cv, cv.xf().pre_translate(ix, iy).pre_scale(k, k), self.toggle.icon.progress(), fg);
        if self.kbd && self.focus == Some(NavFocus::Toggle) { paint_focus(cv, cx, r, [0.0; 4], corner); } // FocusVisualMargin=0（xaml:197）
    }

    // ---------- 输入 ----------
    /// 指针是否落在 NavigationView 自身的部件上（按钮栏 / 可见窗格 / 浮层轻触关闭层）
    pub fn hit(&self, cx: &Ctx, x: f32, y: f32) -> bool {
        let v = self.pane_vis(cx);
        let in_btn = self.toggle.rect.contains(x, y) || ((self.show_back() || self.show_close()) && self.back.rect.contains(x, y));
        in_btn || (v.visible && x < (v.clip + v.pane_dx).min(self.open_len())) || (v.overlay && self.open) || self.crumb_at(cx, x, y).is_some()
    }
    fn item_at(&self, cx: &Ctx, x: f32, y: f32) -> Option<usize> {
        let v = self.pane_vis(cx);
        if !v.visible || x >= v.clip + v.pane_dx { return None; }
        if self.mbar.hit(cx, x, y) { return None; }
        // 菜单项只在菜单视口内可点（滚出视口的部分不响应）
        (0..self.count()).find(|&i| self.item(i).enabled && self.item(i).rect.contains(x, y) && (i >= self.items.len() || self.menu_view.contains(x, y)))
    }
    /// 返回 Some(新选中项) 表示选择变化（ItemInvoked）
    pub fn input(&mut self, e: &Input, cx: &Ctx) -> Option<usize> {
        let (now, anim) = (cx.now, cx.anim);
        match *e {
            Input::Move(x, y) => {
                let ch = self.crumb_at(cx, x, y);
                if ch != self.crumb.hover { self.crumb.hover = ch; }
                // MouseIndicator：指针在菜单区活动时显示滚动条；拖动滑块时滚动
                let v = self.pane_vis(cx);
                if v.visible && x < v.clip + v.pane_dx && self.menu_view.contains(x, y) { self.mbar.active_at = now; }
                if let Some(o) = self.mbar.input(e, cx) { self.menu_scroll = o; self.msmooth = None; }
                if self.mbar.capturing() { for i in 0..self.count() { self.item_mut(i).over = false; } return None; }
                let hit = self.item_at(cx, x, y);
                for i in 0..self.count() { let it = self.item_mut(i); it.over = hit == Some(i); }
                self.toggle.over = self.toggle.rect.contains(x, y);
                self.back.over = (self.show_back() || self.show_close()) && self.back.rect.contains(x, y);
                None
            }
            Input::Down(x, y, _) => {
                if self.mbar.hit(cx, x, y) { if let Some(o) = self.mbar.input(e, cx) { self.menu_scroll = o; self.msmooth = None; } return None; }
                if let Some(i) = self.crumb_at(cx, x, y) { self.crumb.pressed = Some(i); return None; }
                if self.toggle.rect.contains(x, y) { self.toggle.pressed = true; return None; }
                if (self.show_back() || self.show_close()) && self.back.rect.contains(x, y) { self.back.pressed = true; return None; }
                if let Some(i) = self.item_at(cx, x, y) { self.item_mut(i).pressed = true; return None; }
                // LightDismissLayer：浮层打开时点在窗格外 → 关闭窗格（SplitView 轻触关闭）
                let v = self.pane_vis(cx);
                if v.overlay && self.open && x >= v.clip + v.pane_dx { self.set_open(false, now, anim); }
                None
            }
            Input::Up(x, y) => {
                if self.mbar.capturing() { self.mbar.input(e, cx); return None; }
                if let Some(i) = self.crumb.pressed.take() { if self.crumb_at(cx, x, y) == Some(i) { self.crumb.clicked = Some(i); } return None; }
                let mut out = None;
                if self.toggle.pressed && self.toggle.rect.contains(x, y) { self.toggle_pane(now, anim); }
                if self.back.pressed && self.back.rect.contains(x, y) && self.show_close() { self.set_open(false, now, anim); }
                // 返回按钮：IsBackEnabled 时点击 → BackRequested（NavigationView.cpp OnBackButtonClicked），由宿主按导航历史回退
                else if self.back.pressed && self.back.rect.contains(x, y) && self.show_back() && self.back_enabled { self.back_requested = true; }
                if let Some(i) = (0..self.count()).find(|&i| self.item(i).pressed) {
                    if self.item_at(cx, x, y) == Some(i) { out = self.select(i, now, anim); }
                }
                self.toggle.pressed = false; self.back.pressed = false;
                for i in 0..self.count() { self.item_mut(i).pressed = false; }
                out
            }
            // 指针离开窗口：面包屑的悬停、按下也清掉（LetRecovery 补丁 0003 第 15 项）
            Input::Leave => { self.mbar.input(e, cx); self.toggle.over = false; self.back.over = false; for i in 0..self.count() { self.item_mut(i).over = false; } self.crumb.hover = None; self.crumb.pressed = None; None }
            Input::Blur => { self.toggle.pressed = false; self.toggle.key = false; for i in 0..self.count() { self.item_mut(i).pressed = false; } None }
            _ => None,
        }
    }
    /// 滚轮：指针在菜单视口里且菜单可滚动 → 平滑滚动（每格 3 行 × 16 DIP，0.25 s 缓出；连续滚动在上一次的目标上累加）
    pub fn wheel(&mut self, cx: &Ctx, x: f32, y: f32, delta: f32) {
        let v = self.pane_vis(cx);
        if !v.visible || x >= v.clip + v.pane_dx || !self.menu_view.contains(x, y) || !self.mbar.visible { return; }
        let maxs = (self.menu_ext - self.menu_view.h).max(0.0);
        let base = self.msmooth.map(|m| m.1).unwrap_or(self.menu_scroll);
        let to = (base - delta * crate::scroll::WHEEL_LINES * crate::scroll::LINE).clamp(0.0, maxs);
        self.mbar.active_at = cx.now;
        if cx.anim { self.msmooth = Some((self.menu_scroll, to, cx.now)); } else { self.menu_scroll = to; self.msmooth = None; }
    }
    /// 菜单滚动偏移（DIP；headless / 测试用）
    pub fn menu_scroll(&self) -> f32 { self.menu_scroll }
    pub fn set_menu_scroll(&mut self, v: f32) { self.menu_scroll = v; self.msmooth = None; }
    /// 选择条目：指示条动画（AnimateSelectionChanged，cpp:2239-2361）+ 非 Expanded 时关闭窗格（cpp:5293-5299）
    /// 每帧开头调用：推迟到重活那一帧之后才开始计时的动画（选中指示条、页眉面包屑）在这里定开始时刻
    pub fn begin_frame(&mut self, now: f64) {
        match self.ind_defer {
            2 => { if let Some(a) = &mut self.ind { a.t0 = now; } self.ind_defer = 1; }
            1 => { if let Some(a) = &mut self.ind { a.t0 = now - FRAME; } self.ind_defer = 0; }
            _ => {}
        }
        if self.crumb.defer { self.crumb.t0 = now - FRAME; self.crumb.defer = false; }
    }
    pub fn select(&mut self, i: usize, now: f64, anim: bool) -> Option<usize> {
        if i >= self.count() || !self.item(i).enabled { return None; }
        if self.mode != Mode::Expanded && self.open { self.set_open(false, now, anim); }
        if i == self.selected { return None; }
        let busy_same = self.ind.as_ref().map(|a| now - a.t0 < IND_DURATION && a.next == i).unwrap_or(false);
        if !busy_same { self.ind = if anim { Some(IndAnim { prev: self.selected, next: i, t0: now }) } else { None }; if anim { self.ind_defer = 2; } }
        self.selected = i;
        Some(i)
    }
    /// 键盘（焦点在 NavigationView 内时）：Enter/Space 触发；↑/↓ 在条目间移动焦点
    pub fn key(&mut self, vk: u32, down: bool, now: f64, anim: bool) -> Option<usize> {
        match (self.focus, vk, down) {
            (Some(NavFocus::Toggle), 0x0D, true) => { self.toggle_pane(now, anim); None }
            (Some(NavFocus::Toggle), 0x20, true) => { self.toggle.key = true; None }
            (Some(NavFocus::Toggle), 0x20, false) => { if std::mem::take(&mut self.toggle.key) { self.toggle_pane(now, anim); } None }
            (Some(NavFocus::Item(i)), 0x0D | 0x20, true) => self.select(i, now, anim),
            (Some(NavFocus::Item(i)), 0x26 | 0x28, true) => {
                let n = self.count();
                let mut j = i;
                for _ in 0..n { j = if vk == 0x28 { (j + 1) % n } else { (j + n - 1) % n }; if self.item(j).enabled && !self.item(j).hidden { break; } }
                self.focus = Some(NavFocus::Item(j));
                None
            }
            _ => None,
        }
    }
    /// Tab 顺序中的 NavigationView 焦点停靠点：汉堡按钮 → 选中条目（ItemsRepeater TabNavigation=Once）
    pub fn tab_stops(&self) -> [NavFocus; 2] { [NavFocus::Toggle, NavFocus::Item(self.selected)] }
    /// Expanded 且窗格打开时页面原点（用于计算演示窗口的初始尺寸）
    pub fn expanded_origin(&self, cx: &Ctx) -> (f32, f32) {
        let bt = lr_thick(res_thick(cx, "NavigationViewContentGridBorderThickness"), cx.scale);
        let m = cx.res.v_thick(ev(cx, HD, setter(HD, "Margin"))).unwrap_or([0.0; 4]);
        let (fs, fw) = self.header_font(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        (OPEN_PANE_LENGTH + bt[0], bt[1] + m[1] + res_num(cx, "PaneToggleButtonHeight").max(lr_ceil(lh, cx.scale)))
    }
    /// headless 状态矩阵用：直接设置按钮/条目的交互状态
    pub fn demo_toggle(&mut self, over: bool, pressed: bool) { self.toggle.over = over; self.toggle.pressed = pressed; }
    pub fn demo_back(&mut self, over: bool, pressed: bool) { self.back.over = over; self.back.pressed = pressed; }
    pub fn item_rect(&self, i: usize) -> Rect { self.item(i).rect }
    pub fn toggle_rect(&self) -> Rect { self.toggle.rect }
    pub fn back_rect(&self) -> Rect { self.back.rect }
}

/// 局部重绘用：导航栏的布局指纹、各部件（条目 / 汉堡 / 返回）的指纹与区域、窗格动画信息
pub struct NavDamage { pub size: (f32, f32), pub layout: u64, pub parts: Vec<(u64, Rect)>, pub pane_anim: bool, pub extent: f32, pub content_moves: bool, pub ind_anim: bool, pub ind_strip: Rect }
impl NavView {
    pub fn damage_info(&self, cx: &Ctx) -> NavDamage {
        use crate::vis::{inflate, V};
        let now = cx.now;
        let v = self.pane_vis(cx);
        let mut l = V::default();
        l.u(self.mode as u64).b(self.open).s(&self.header).u(self.selected as u64).b(v.list_full).b(v.overlay).b(v.visible);
        let pane_anim = self.pane.as_ref().map(|a| cx.anim && now - a.t0 < OVERLAY_OPEN.max(0.25)).unwrap_or(false);
        let foc = |f: NavFocus| self.focus == Some(f) && self.kbd;
        let mut parts = Vec::with_capacity(self.count() + 2);
        for i in 0..self.count() {
            let it = self.item(i);
            let mut k = V::default();
            k.r(it.rect).b(it.over).b(it.pressed).b(it.enabled).b(i == self.selected).b(foc(NavFocus::Item(i))).f(it.icon.progress()).anim(it.icon.animating(now), now);
            parts.push((k.key(), inflate(it.rect, 4.0)));
        }
        for (b, f) in [(&self.toggle, Some(NavFocus::Toggle)), (&self.back, None)] {
            let mut k = V::default();
            k.r(b.rect).b(b.over).b(b.pressed).b(b.key).f(b.icon.progress()).anim(b.icon.animating(now), now)
                .b(f.map(|f| foc(f)).unwrap_or(false)).b(self.back_enabled).b(self.show_back()).b(self.show_close());
            parts.push((k.key(), inflate(b.rect, 4.0)));
        }
        { let mut k = V::default(); self.mbar.vis(&mut k, cx); let r = self.mbar.rect; parts.push((k.key(), inflate(Rect::new(r.x + v.pane_dx, r.y, r.w, r.h), 2.0))); }
        // 菜单视口与分隔线：窗口变高 / 变矮时它们移动（菜单项的裁剪边界跟着变），新旧范围都要重画
        {
            let mut k = V::default();
            k.r(self.menu_view).b(self.sep.is_some());
            let mv = self.menu_view;
            parts.push((k.key(), Rect::new(v.pane_dx, mv.y - 4.0, self.open_len(), (self.footer_view.y - mv.y + 8.0).max(0.0))));
        }
        let ind_anim = self.ind.as_ref().map(|a| cx.anim && now - a.t0 < IND_DURATION).unwrap_or(false);
        let c = self.compact_len(cx);
        let extent = if v.visible { (v.clip + v.pane_dx).max(c) } else { c * 2.0 };
        NavDamage { size: self.size, layout: l.key(), parts, pane_anim, extent: extent.min(self.size.0), content_moves: v.content_dx != 0.0, ind_anim, ind_strip: Rect::new(v.pane_dx, 0.0, c, self.size.1) }
    }
}

impl NavView {
    /// 内容区当前的整像素平移量（窗格开合动画的 TranslateX）
    pub fn content_shift_px(&self, cx: &Ctx) -> i32 { (self.pane_vis(cx).content_dx * cx.scale).round() as i32 }
    /// 窗格开合动画是否在进行
    pub fn pane_animating(&self, cx: &Ctx) -> bool { self.pane.as_ref().map(|a| cx.anim && cx.now - a.t0 < OVERLAY_OPEN.max(0.25)).unwrap_or(false) }
    /// 缓存失效（主题、强调色、尺寸变化时由场景调用）
    pub fn invalidate(&mut self) { self.layer_key = None; self.app_keys = None; self.pane_geo = None; }
    /// ShadowCaster 的位置、宽度与不透明度：紧凑 / 最小模式窗格打开时才有阴影（SetDropShadow，NavigationView.cpp:5481-5497）；
    /// 打开过渡 TranslateX 从 −(OpenPaneLength − CompactPaneLength) 到 0（0.35 s，KeySpline 0.1,0.9 0.2,1）、Opacity 线性到 1；
    /// 关闭过渡反向（0.12 s）、Opacity 线性到 0（NavigationView.xaml:93-123）
    fn shadow_caster(&self, cx: &Ctx, v: &PaneVis) -> Option<(f32, f32, f32)> {
        if self.mode == Mode::Expanded { return None; }
        let (o, c) = (self.open_len(), self.compact_len(cx));
        let w = if v.list_full { o } else { c };
        let d = o - c;
        let t = |a: &PaneAnim| (cx.now - a.t0) as f32;
        match &self.pane {
            Some(a) if cx.anim && a.opening && t(a) < OVERLAY_OPEN as f32 => { let p = t(a) / OVERLAY_OPEN as f32; Some((-d * (1.0 - bezier_ease(OVERLAY_SPLINE, p)), w, p)) }
            Some(a) if cx.anim && !a.opening && t(a) < OVERLAY_CLOSE as f32 => { let p = t(a) / OVERLAY_CLOSE as f32; Some((-d * bezier_ease(OVERLAY_SPLINE, p), o, 1.0 - p)) }
            _ if self.open && v.overlay => Some((0.0, w, 1.0)),
            _ => None,
        }
    }
    /// 窗格层的视觉指纹：条目状态与位置、选中项、指示条动画、窗格样式（不含裁剪宽度——它只影响合成范围）
    /// 窗格层的视觉指纹：(布局指纹：窗格样式、尺寸、条目位置、选中项、菜单滚动 / 分隔线、指示条动画；各条目的状态指纹)。
    /// 不含裁剪宽度——它只影响合成范围。布局指纹不变时只重画状态指纹变了的条目。
    fn layer_vis(&self, cx: &Ctx, v: &PaneVis) -> (u64, Vec<u64>) {
        let mut k = crate::vis::V::default();
        k.b(v.overlay).b(v.list_full).f(self.size.0).f(self.size.1).f(cx.scale).u(cx.res.theme as u64).u(self.selected as u64).b(self.kbd).r(self.menu_view).b(self.sep.is_some());
        for i in 0..self.count() { k.r(self.item(i).rect); }
        let ind = self.ind.as_ref().map(|a| cx.anim && cx.now - a.t0 < IND_DURATION).unwrap_or(false);
        k.anim(ind, cx.now);
        let items = (0..self.count()).map(|i| {
            let it = self.item(i);
            let mut q = crate::vis::V::default();
            q.b(it.over).b(it.pressed).b(it.enabled).f(it.icon.progress()).b(it.icon.animating(cx.now)).b(self.focus == Some(NavFocus::Item(i)));
            q.key()
        }).collect();
        (k.key(), items)
    }
    /// 画窗格层的一块（层像素矩形 b；层原点 = 窗口原点，未平移）到草稿画布 c（与层同尺寸、同原点）：清块 → 窗格背景 → 菜单项（裁剪到菜单视口）
    /// → 分隔线 → 页脚项 → 指示条。画到块外的部分落在草稿上、不拷；栅格化坐标与整层一次画完相同，结果逐像素一致。
    fn render_pane(&mut self, c: &mut Canvas, cx: &Ctx, v: &PaneVis, b: [i32; 4]) {
        let s = cx.scale;
        c.off = (0.0, 0.0);
        let br = Rect::new(b[0] as f32 / s, b[1] as f32 / s, (b[2] - b[0]) as f32 / s, (b[3] - b[1]) as f32 / s);
        c.region = Some(br);
        c.clear_region(0);
        // PaneRoot：PaneOverlaying 时背景 NavigationViewDefaultPaneBackground、边框 NavigationViewItemSeparatorForeground；
        // PaneNotOverlaying 时边框 Transparent、背景 NavigationViewExpandedPaneBackground（NavigationView.xaml:146-151）
        let o = self.open_len();
        let pr = Rect::new(0.0, 0.0, o, self.size.1);
        let (bg, bb) = if v.overlay { (res_brush(cx, "NavigationViewDefaultPaneBackground"), res_brush(cx, "NavigationViewItemSeparatorForeground")) }
                       else { (res_brush(cx, "NavigationViewExpandedPaneBackground"), None) };
        let oc = res_corner(cx, "OverlayCornerRadius"); // RootSplitView.CornerRadius = RightCornerRadiusFilter(OverlayCornerRadius)（xaml:289）
        paint_border(c, &BorderSpec { rect: pr, thickness: lr_thick(res_thick(cx, "NavigationViewBorderThickness"), s), corner: [0.0, oc[1], oc[2], 0.0], background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        // 菜单项：裁剪到 MenuItemsScrollViewer 视口（离屏子画布的边界即裁剪），滚出视口的部分不画、不压到页脚上。
        // 子画布原点固定为菜单视口左上角（与整层绘制相同），只需覆盖到块的右下角
        let mv = self.menu_view;
        let m0 = [(mv.x * s).round() as i32, (mv.y * s).round() as i32, ((mv.x + mv.w) * s).round() as i32, ((mv.y + mv.h) * s).round() as i32];
        let mp = [m0[0].max(b[0]), m0[1].max(b[1]), m0[2].min(b[2]), m0[3].min(b[3])];
        if mp[2] > mp[0] && mp[3] > mp[1] {
            // 子画布只覆盖块与菜单视口的交集（原点按整像素平移，栅格化结果不变），尺寸不变时复用
            let (mw, mh) = ((mp[2] - mp[0]) as u32, (mp[3] - mp[1]) as u32);
            let mut mc = match self.mscratch.take() { Some(mut c) if c.pm.width() == mw && c.pm.height() == mh && c.scale == s => { c.clear(0); c } _ => Canvas::new(mw, mh, s) };
            mc.off = (mp[0] as f32, mp[1] as f32);
            let mr = Rect::new(mp[0] as f32 / s, mp[1] as f32 / s, (mp[2] - mp[0]) as f32 / s, (mp[3] - mp[1]) as f32 / s);
            for i in 0..self.items.len() { if !self.items[i].hidden && crate::vis::intersects(crate::vis::inflate(self.items[i].rect, 4.0), mr) { self.paint_item(&mut mc, cx, i, v.list_full); } }
            self.paint_indicators(&mut mc, cx, true);
            c.blend_from(&mc, 0, 0, mp[0], mp[1], mp[2] - mp[0], mp[3] - mp[1]);
            self.mscratch = Some(mc);
        }
        // 分隔线（NavigationViewItemSeparator：Rectangle，Fill = NavigationViewItemSeparatorForeground）
        if let (Some(sr), Some(col)) = (self.sep, res_brush(cx, "NavigationViewItemSeparatorForeground").and_then(|b| b.solid())) { c.fill_rect(sr, col); }
        for i in self.items.len()..self.count() { if !self.item(i).hidden && crate::vis::intersects(crate::vis::inflate(self.item(i).rect, 4.0), br) { self.paint_item(c, cx, i, v.list_full); } }
        self.paint_indicators(c, cx, false);
        c.region = None;
    }
}

// ───────── fluent::app 的分层合成（窗格开合动画不重画、不上传）─────────
/// 新框架的外壳局部重绘信息：内容区底层（ContentGrid 背景 / 边框 + Header）的指纹与顶层部件（汉堡、返回、菜单滚动条）
pub struct ShellDamage { pub size: (f32, f32), pub under: u64, pub head: (u64, Rect), pub parts: Vec<(u64, Rect)> }
impl NavView {
    /// 底层与顶层的指纹。窗格层不在这里（update_pane_layer 自己管）；内容区的 TranslateX（content_dx）在合成时做，不进指纹
    pub fn shell_damage(&self, cx: &Ctx) -> ShellDamage {
        use crate::vis::{inflate, V};
        let now = cx.now;
        // 内容区（ContentGrid）与页眉分开：切页只换页眉文字，只重画页眉那一条
        let mut u = V::default();
        u.r(self.content_rect(cx)).u(self.mode as u64).b(self.minimal()).f(cx.scale).u(cx.res.theme as u64);
        let hr = self.header_rect(cx);
        let mut hk = V::default();
        hk.s(&self.header).r(hr);
        self.crumb_key(cx, &mut hk);
        let mut parts = Vec::with_capacity(3);
        let foc = |f: NavFocus| self.focus == Some(f) && self.kbd;
        for (b, f) in [(&self.toggle, Some(NavFocus::Toggle)), (&self.back, None)] {
            let mut k = V::default();
            k.r(b.rect).b(b.over).b(b.pressed).b(b.key).f(b.icon.progress()).anim(b.icon.animating(now), now)
                .b(f.map(|f| foc(f)).unwrap_or(false)).b(self.back_enabled).b(self.show_back()).b(self.show_close());
            parts.push((k.key(), inflate(b.rect, 4.0)));
        }
        let (r, drawn) = self.mbar_place(cx);
        let mut k = V::default();
        self.mbar.vis(&mut k, cx);
        k.b(drawn).r(r);
        parts.push((k.key(), inflate(r, 2.0)));
        let hw = self.hsh.as_ref().map(|h| h.width).unwrap_or(0.0).max(self.crumb_width(cx));
        ShellDamage { size: self.size, under: u.key(), head: (hk.key(), Rect::new(hr.x - 2.0, hr.y - 2.0, (hw + 8.0).min(hr.w + 4.0).max(0.0), hr.h + 4.0)), parts }
    }
    /// 底层指纹里和窗口宽高无关的部分（内容区左上角、显示模式、缩放、主题）。只有窗口宽高变了、这部分没变时，
    /// 底层只需重画新露出的右边 / 下边（内容区右侧与底部没有边框和圆角，是一整片底色）
    pub fn under_static(&self, cx: &Ctx) -> u64 {
        let cr = self.content_rect(cx);
        let mut u = crate::vis::V::default();
        u.f(cr.x).f(cr.y).u(self.mode as u64).b(self.minimal()).f(cx.scale).u(cx.res.theme as u64);
        u.key()
    }
    /// 菜单滚动条在窗口上的位置（随窗格平移）与是否画出（窗格裁剪到它之前不显示）
    fn mbar_place(&self, cx: &Ctx) -> (Rect, bool) {
        let v = self.pane_vis(cx);
        let r = Rect::new(self.mbar.rect.x + v.pane_dx, self.mbar.rect.y, self.mbar.rect.w, self.mbar.rect.h);
        let clip = (v.clip + v.pane_dx).max(0.0).min(self.size.0);
        (r, self.mbar.visible && v.visible && r.right() <= clip + 0.01)
    }
    /// 顶层内容（汉堡 / 返回按钮、菜单滚动条）最右能画到的位置（窗口 DIP，含 shell_damage 的外扩）：顶层画布只需覆盖到这里
    pub fn overlay_extent(&self) -> f32 {
        let mut x = self.toggle.rect.right().max(self.back.rect.right()) + 4.0;
        if self.mbar.visible { x = x.max(self.mbar.rect.right() + 2.0); }
        x
    }
    /// 顶层：菜单滚动条 + 汉堡 / 返回按钮（窗格之上，与 paint_pane 的先后相同）
    pub fn paint_overlay(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (r, drawn) = self.mbar_place(cx);
        if drawn { let r0 = self.mbar.rect; self.mbar.rect = r; self.mbar.paint(cv, cx); self.mbar.rect = r0; }
        self.paint_buttons(cv, cx);
    }
    /// 窗格阴影：投影体（窗口 DIP）与不透明度（紧凑 / 最小模式窗格浮起时）
    pub fn pane_shadow(&self, cx: &Ctx) -> Option<(Rect, f32)> {
        let v = self.pane_vis(cx);
        if !v.visible { return None; }
        self.shadow_caster(cx, &v).map(|(sx, sw, op)| (Rect::new(sx + v.pane_dx.min(0.0), 0.0, sw, self.size.1), op))
    }
    /// 窗格层（打开宽度 × 窗口高，层原点 = 窗口原点、未平移）
    pub fn pane_layer(&self) -> Option<&Canvas> { self.layer.as_ref() }
    /// 测试用：整层重画窗格，和增量维护的窗格层（层的有效范围内）逐像素比较，返回不同的像素数（窗格不可见时返回 0）
    #[doc(hidden)]
    pub fn debug_pane_diff(&mut self, cx: &Ctx) -> u64 {
        let s = cx.scale;
        let v = self.pane_vis(cx);
        if !v.visible { return 0; }
        let Some(layer) = self.layer.take() else { return 0 };
        let (lw, lh) = ((self.open_len() * s).ceil().max(1.0) as u32, (self.size.1 * s).ceil().max(1.0) as u32);
        let mut fresh = Canvas::new(lw, lh, s);
        self.render_pane(&mut fresh, cx, &v, [0, 0, lw as i32, lh as i32]);
        let mut n = 0u64;
        if layer.pm.width() != lw || layer.pm.height() < lh { n = (lw * lh) as u64; } else {
            let (a, b, cw) = (fresh.pm.data(), layer.pm.data(), layer.pm.width() as usize);
            for y in 0..lh as usize { for x in 0..lw as usize { let (i, j) = ((y * lw as usize + x) * 4, (y * cw + x) * 4); if a[i..i + 4] != b[j..j + 4] { n += 1; } } }
        }
        self.layer = Some(layer);
        n
    }
    /// 诊断：窗格层以外的像素缓存（字节）
    pub fn mem_extra(&self) -> usize { self.pscratch.as_ref().map(|c| (c.pm.width() as usize) * (c.pm.height() as usize) * 4).unwrap_or(0) }
    /// 窗格层合成参数：(层内要显示的宽度像素, 整像素平移, 是否可见)
    pub fn pane_composite(&self, cx: &Ctx) -> (i32, i32, bool) {
        let s = cx.scale;
        let v = self.pane_vis(cx);
        let w = (v.clip.max(0.0).min(self.size.0).min(self.open_len()) * s).ceil() as i32;
        (w, (v.pane_dx * s).round() as i32, v.visible && v.clip > 0.0 && w > 0)
    }
    /// 窗格层指纹：(布局指纹, 选中指示条动画指纹, 各条目状态指纹)。与 layer_vis 的区别：指示条动画单独成一项，
    /// 动画进行时只重画指示条所在的那一竖条（紧凑宽度），不整层重画
    fn layer_keys(&self, cx: &Ctx, v: &PaneVis) -> (u64, u64, Vec<u64>) {
        let mut k = crate::vis::V::default();
        // 窗口宽度不进指纹：窗格内容只取决于打开宽度（层宽）和窗口高度，只改宽度时窗格层不用重画
        k.b(v.overlay).b(v.list_full).f(self.size.1).f(cx.scale).u(cx.res.theme as u64).b(self.kbd).r(self.menu_view).b(self.sep.is_some());
        for i in 0..self.count() { k.r(self.item(i).rect); }
        let ind = self.ind.as_ref().map(|a| cx.anim && cx.now - a.t0 < IND_DURATION).unwrap_or(false);
        let mut ik = crate::vis::V::default();
        ik.anim(ind, cx.now);
        if let Some(a) = &self.ind { ik.u(a.prev as u64).u(a.next as u64); }
        let items = (0..self.count()).map(|i| {
            let it = self.item(i);
            let mut q = crate::vis::V::default();
            q.b(it.over).b(it.pressed).b(it.enabled).f(it.icon.progress()).b(it.icon.animating(cx.now)).b(self.focus == Some(NavFocus::Item(i))).b(i == self.selected);
            q.key()
        }).collect();
        (k.key(), ik.key(), items)
    }
    /// 按需更新窗格层，返回这一帧改动过的层像素块（显卡只上传这些）。窗格开合动画期间层内容不变（只有合成裁剪 / 平移在变），返回空
    pub fn update_pane_layer(&mut self, cx: &Ctx) -> Vec<[i32; 4]> {
        let s = cx.scale;
        let v = self.pane_vis(cx);
        if !v.visible && self.layer.is_some() && !self.pane_animating(cx) {
            // 最小模式窗格关着：层保持原样（再打开时多半不变）
            return Vec::new();
        }
        let (lw, lh) = ((self.open_len() * s).ceil().max(1.0) as u32, (self.size.1 * s).ceil().max(1.0) as u32);
        // 层按高度容量分配（多留至少 256 像素，按 256 取整）：拖动改窗口高度时多半不用重新分配，也不整层重传
        let fits = |c: &Canvas| c.pm.width() == lw && c.pm.height() >= lh && c.pm.height() <= 2 * lh + 512 && c.scale == s;
        let cap_h = (lh + 256).div_ceil(256) * 256;
        let (mut lc, reused) = match self.layer.take() { Some(c) if fits(&c) => (c, true), _ => (Canvas::new(lw, cap_h, s), false) };
        let (lk, ik, iks) = self.layer_keys(cx, &v);
        let geo = {
            let mut k = crate::vis::V::default();
            k.b(v.overlay).b(v.list_full).f(cx.scale).u(cx.res.theme as u64).b(self.kbd).f(self.menu_view.x).f(self.menu_view.y).f(self.menu_view.w).b(self.sep.is_some());
            (k.key(), self.size.1, self.menu_view, (0..self.count()).map(|i| self.item(i).rect).collect::<Vec<Rect>>())
        };
        let pgeo = self.pane_geo.take();
        let (lwi, lhi) = (lw as i32, lh as i32);
        let prev = self.app_keys.take();
        let ind_now: Vec<usize> = match self.ind.as_ref().filter(|a| cx.anim && cx.now - a.t0 < IND_DURATION) { Some(a) => vec![a.prev, a.next], None => vec![self.selected] };
        let ind_was = std::mem::replace(&mut self.ind_shown, ind_now.clone());
        let blocks: Vec<[i32; 4]> = match prev {
            Some((plk, pik, piks)) if reused && plk == lk => {
                let mut b: Vec<[i32; 4]> = (0..self.count()).filter(|&i| piks.get(i) != iks.get(i)).filter_map(|i| {
                    let r = crate::vis::inflate(self.item(i).rect, 4.0);
                    let p = [((r.x * s).floor() as i32).max(0), ((r.y * s).floor() as i32).max(0), ((r.right() * s).ceil() as i32).min(lwi), ((r.bottom() * s).ceil() as i32).min(lhi)];
                    if p[2] > p[0] && p[3] > p[1] { Some(p) } else { None }
                }).collect();
                // 指示条动画：两条指示条都裁剪在各自条目里（见 paint_indicators），只重画这一帧和上一帧画着指示条的条目，不重画整列
                if pik != ik || ind_was != ind_now {
                    let strip = ((self.compact_len(cx) * s).ceil() as i32).min(lwi);
                    let push_item = |i: usize, b: &mut Vec<[i32; 4]>| {
                        let r = crate::vis::inflate(self.item(i).rect, 4.0);
                        let p = [((r.x * s).floor() as i32).max(0), ((r.y * s).floor() as i32).max(0), ((r.right() * s).ceil() as i32).min(strip), ((r.bottom() * s).ceil() as i32).min(lhi)];
                        if p[2] > p[0] && p[3] > p[1] { b.push(p); }
                    };
                    let mut rows: Vec<usize> = ind_was.iter().chain(&ind_now).copied().chain(Some(self.selected)).filter(|i| *i < self.count()).collect();
                    rows.sort_unstable();
                    rows.dedup();
                    for i in rows { push_item(i, &mut b); }
                }
                b
            }
            // 只有窗口高度变了：菜单视口底边（新旧取上面那个）以上的条目都没变时，只重画那以下的一段（底部条目、分隔线、窗格底边）
            Some((_, pik, piks)) if reused && pik == ik && pgeo.as_ref().map(|g| g.0 == geo.0 && g.1 != geo.1 && g.3.len() == geo.3.len()).unwrap_or(false) => {
                let g = pgeo.as_ref().expect("geo");
                let y0 = g.2.bottom().min(geo.2.bottom()) - 4.0;
                let same_top = (0..geo.3.len()).all(|i| { let (ro, rn) = (g.3[i], geo.3[i]); if ro.y < y0 || rn.y < y0 { ro == rn && piks.get(i) == iks.get(i) } else { true } });
                if same_top { vec![[0, ((y0 * s).floor() as i32).clamp(0, lhi), lwi, lhi]] } else { vec![[0, 0, lwi, lhi]] }
            }
            _ => vec![[0, 0, lwi, lhi]],
        };
        self.pane_geo = Some(geo);
        let mut sc = match self.pscratch.take() { Some(c) if fits(&c) => c, _ => Canvas::new(lw, cap_h, s) };
        for b in &blocks {
            self.render_pane(&mut sc, cx, &v, *b);
            lc.copy_from(&sc, b[0], b[1], b[0], b[1], b[2] - b[0], b[3] - b[1]);
        }
        self.pscratch = Some(sc);
        self.app_keys = Some((lk, ik, iks));
        self.layer_key = None;
        self.layer = Some(lc);
        blocks
    }
}

/// 页面内容的左内边距（与 app/root.rs 的页面容器一致；页眉按它与内容左对齐）
pub const PAGE_PAD_LEFT: f32 = 36.0;

/// 页眉面包屑（`ui.page_breadcrumb`，接口来自 LetRecovery 补丁 0003）= WinUI 3 BreadcrumbBar，放在 NavigationView 的页眉里。
/// 结构取自 microsoft-ui-xaml 的 controls/dev/Breadcrumb（条目 Padding 1,3；最后一项是当前页，不可点击；分隔符 E974；放不下时从
/// 最前面收成省略号 E712，点它到收起的最后一级），颜色与分隔符的大小按 Windows 11 设置里的页眉（“系统 › 屏幕”，照截图量的）：
/// - 前几级和分隔符是次要文字色，当前一级是主要文字色；悬停变成主要文字色，按下是第三级文字色，没有底色；
/// - 分隔符 16 号，左右各留 12（控件默认是 12 号、2）。
/// 作为页眉使用，条目的字号和字重与页面标题相同，第一级与标题左对齐（整条左移 1，抵消条目 Padding）。
/// 层级变化的过渡是 LetRecovery 加的（BreadcrumbBar 本身没有）：进入下一级时新的一级从右侧 16 处淡入，返回时最后一级向右淡出；
/// 0.25 s，缓动 cubic-bezier(0,0,0,1)。开始时刻推迟到切页那一帧之后（NavView::begin_frame），新页面构建得再慢也不吃掉动画的开头。
#[derive(Default)]
pub struct Crumbs {
    /// 应用设置的各级（空 = 显示页面标题）
    pub items: Vec<String>,
    /// 正在显示的各级（含只有页面标题这一种）与字形
    shown: Vec<String>, sh: Vec<Shaped>,
    /// 上一次显示的各级（动画起点）与动画开始时刻；defer：开始时刻等下一帧再定
    from: Vec<String>, from_sh: Vec<Shaped>, t0: f64, defer: bool,
    hover: Option<usize>, pressed: Option<usize>,
    /// 用户点了第几级（交给应用）
    pub clicked: Option<usize>,
}
/// 分隔符字号与左右留白（同 Windows 11 设置）
const CRUMB_CHEV_FS: f32 = 16.0;
const CRUMB_CHEV_PAD: f32 = 12.0;
const CRUMB_CHEV_W: f32 = CRUMB_CHEV_FS + CRUMB_CHEV_PAD * 2.0;
/// 分隔符的线条：半宽、半高、粗细，以及比行的中线低多少（与汉字的中线对齐）。设置里它跟着标题用半粗体，图标字体没有半粗体，直接画
const CRUMB_CHEV: [f32; 4] = [2.4, 4.75, 1.6, 1.5];
/// 条目按钮的左右 / 上下 Padding（BreadcrumbBar.xaml:166 Padding="1,3"）
const CRUMB_ITEM_PAD: [f32; 2] = [1.0, 3.0];
/// 省略号的 Padding（PART_EllipsisTextBlock Padding="3"）
const CRUMB_ELL_PAD: f32 = 3.0;
/// 层级变化的过渡（LetRecovery）：时长、缓动、新旧一级的水平位移
const CRUMB_ANIM: f64 = 0.25;
const CRUMB_EASE: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const CRUMB_SHIFT: f32 = 16.0;
impl NavView {
    /// 更新要显示的各级；只多一级 / 少一级时开始过渡动画（开始时刻在下一帧开头定）
    fn crumb_update(&mut self, cx: &Ctx) {
        let want: Vec<String> = if !self.crumb.items.is_empty() { self.crumb.items.clone() } else if self.header.is_empty() { Vec::new() } else { vec![self.header.clone()] };
        if want == self.crumb.shown && self.crumb.sh.len() == want.len() { return; }
        let (fs, fw) = self.header_font(cx);
        self.crumb.from = std::mem::take(&mut self.crumb.shown);
        self.crumb.from_sh = std::mem::take(&mut self.crumb.sh);
        self.crumb.sh = want.iter().map(|t| cx.fonts.shape(t, fs, fw)).collect();
        self.crumb.shown = want;
        self.crumb.t0 = cx.now;
        self.crumb.defer = self.crumb_kind() != 0;
        self.crumb.hover = None; self.crumb.pressed = None;
    }
    /// 变化种类：1 = 多了一级，-1 = 少了一级，0 = 其他（切页，直接换）
    fn crumb_kind(&self) -> i8 {
        let (a, b) = (&self.crumb.from, &self.crumb.shown);
        if !a.is_empty() && b.len() == a.len() + 1 && b.starts_with(a) { 1 } else if !b.is_empty() && a.len() == b.len() + 1 && a.starts_with(b) { -1 } else { 0 }
    }
    /// 动画进度 0..1 与种类（没有动画时 (1, 0)）
    fn crumb_progress(&self, now: f64, anim: bool) -> (f32, i8) {
        let kind = self.crumb_kind();
        if kind == 0 || !anim { return (1.0, 0); }
        let p = if self.crumb.defer { 0.0 } else { (((now - self.crumb.t0) / CRUMB_ANIM) as f32).clamp(0.0, 1.0) };
        if p >= 1.0 { return (1.0, 0); }
        (crate::anim::bezier_ease(CRUMB_EASE, p), kind)
    }
    fn crumb_animating(&self, now: f64) -> bool { self.crumb_kind() != 0 && (self.crumb.defer || now - self.crumb.t0 < CRUMB_ANIM + 0.02) }
    /// 第 i 级（共 n 级）的文字颜色；None = 分隔符。进入下一级、返回上一级时在两种颜色之间过渡
    fn crumb_color(&self, cx: &Ctx, i: Option<usize>, n: usize) -> u32 {
        let col = |k: &str| solid(cx.res.brush(k));
        let (current, parent) = (col("TextFillColorPrimaryBrush"), col("TextFillColorSecondaryBrush"));
        let Some(i) = i else { return parent };
        if i + 1 < n && self.crumb.hover == Some(i) {
            return if self.crumb.pressed == Some(i) { col("TextFillColorTertiaryBrush") } else { current };
        }
        match self.crumb_progress(cx.now, cx.anim) {
            (p, 1) if i + 2 == n => crate::anim::lerp_argb(current, parent, p),
            (p, -1) if i + 1 == n => crate::anim::lerp_argb(parent, current, p),
            _ if i + 1 < n => parent,
            _ => current,
        }
    }
    /// 从第几级开始显示：前面放不下的收进省略号（0 = 都放得下）
    fn crumb_first(&self, cx: &Ctx, list: &[Shaped]) -> usize {
        let n = list.len();
        if n < 2 { return 0; }
        let avail = self.header_rect(cx).w + CRUMB_ITEM_PAD[0];
        let w = |i: usize| list[i].width + CRUMB_ITEM_PAD[0] * 2.0 + if i + 1 < n { CRUMB_CHEV_W } else { 0.0 };
        if (0..n).map(w).sum::<f32>() <= avail { return 0; }
        let mut used = w(n - 1) + self.crumb_ellipsis_w(cx);
        let mut first = n - 1;
        while first > 1 && used + w(first - 1) <= avail { first -= 1; used += w(first); }
        first
    }
    fn crumb_ellipsis_w(&self, cx: &Ctx) -> f32 { self.header_font(cx).0 + CRUMB_ELL_PAD * 2.0 + CRUMB_CHEV_W }
    /// 指针下可点的一级（当前一级不可点；省略号代表收起的最后一级）
    fn crumb_at(&self, cx: &Ctx, x: f32, y: f32) -> Option<usize> {
        let n = self.crumb.sh.len();
        if n < 2 || self.crumb.items.is_empty() { return None; }
        let hr = self.header_rect(cx);
        let (fs, fw) = self.header_font(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        if y < hr.y - CRUMB_ITEM_PAD[1] || y >= hr.y + lh + CRUMB_ITEM_PAD[1] { return None; }
        let mut x0 = hr.x - CRUMB_ITEM_PAD[0];
        let first = self.crumb_first(cx, &self.crumb.sh);
        if first > 0 {
            let w = self.crumb_ellipsis_w(cx);
            if x >= x0 && x < x0 + w - CRUMB_CHEV_W { return Some(first - 1); }
            x0 += w;
        }
        for (i, sh) in self.crumb.sh.iter().enumerate().take(n - 1).skip(first) {
            let w = sh.width + CRUMB_ITEM_PAD[0] * 2.0;
            if x >= x0 && x < x0 + w { return Some(i); }
            x0 += w + CRUMB_CHEV_W;
        }
        None
    }
    /// 测试用：指针悬停在页眉面包屑的第几级
    #[doc(hidden)]
    pub fn crumb_hover(&self) -> Option<usize> { self.crumb.hover }
    /// 第 i 级条目中间的横坐标（测试用；没有这一级时 None）
    pub fn crumb_hit_x(&self, cx: &Ctx, i: usize) -> Option<f32> {
        let sh = self.crumb.sh.get(i)?;
        let mut x = self.header_rect(cx).x - CRUMB_ITEM_PAD[0];
        for s in self.crumb.sh.iter().take(i) { x += s.width + CRUMB_ITEM_PAD[0] * 2.0 + CRUMB_CHEV_W; }
        Some(x + CRUMB_ITEM_PAD[0] + sh.width * 0.5)
    }
    fn crumb_width(&self, _cx: &Ctx) -> f32 {
        let w = |v: &[Shaped]| if v.is_empty() { 0.0 } else { v.iter().map(|s| s.width + CRUMB_ITEM_PAD[0] * 2.0).sum::<f32>() + CRUMB_CHEV_W * (v.len() - 1) as f32 };
        w(&self.crumb.sh).max(w(&self.crumb.from_sh)) + CRUMB_SHIFT
    }
    /// 页眉外观指纹的面包屑部分：各级文字、颜色、从第几级开始显示与动画进度
    fn crumb_key(&self, cx: &Ctx, v: &mut crate::vis::V) {
        let n = self.crumb.shown.len();
        for (i, t) in self.crumb.shown.iter().enumerate() { v.s(t).u(self.crumb_color(cx, Some(i), n) as u64); }
        v.u(self.crumb_first(cx, &self.crumb.sh) as u64);
        let (p, kind) = self.crumb_progress(cx.now, cx.anim);
        v.u(kind as u64).f((p * 240.0).round());
    }
    fn paint_crumbs(&self, cv: &mut Canvas, cx: &Ctx, clip: Rect) {
        let s = cx.scale;
        let hr = self.header_rect(cx);
        let (fs, fw) = self.header_font(cx);
        let (asc, _, lh) = cx.fonts.line(fs, fw);
        let (p, kind) = self.crumb_progress(cx.now, cx.anim);
        let alpha = |c: u32, a: f32| ((((c >> 24) as f32) * a.clamp(0.0, 1.0)).round() as u32) << 24 | (c & 0x00FF_FFFF);
        // 返回时多画一级：原来的最后一级向右淡出
        let list = if kind == -1 { &self.crumb.from_sh } else { &self.crumb.sh };
        let total = list.len();
        let n = self.crumb.sh.len();
        let chev = self.crumb_color(cx, None, n);
        // x：分隔符那一格（不含留白）的左边
        let separator = |cv: &mut Canvas, x: f32, c: u32| {
            let [hw, hh, w, low] = CRUMB_CHEV;
            let (mx, my) = (lr(x + CRUMB_CHEV_FS * 0.5, s), lr(hr.y + lh * 0.5 + low, s));
            let mut pb = tiny_skia::PathBuilder::new();
            pb.move_to(mx - hw, my - hh); pb.line_to(mx + hw, my); pb.line_to(mx - hw, my + hh);
            if let Some(path) = pb.finish() {
                let mut p = tiny_skia::Paint::default();
                p.set_color(crate::canvas::color(c));
                p.anti_alias = true;
                let st = tiny_skia::Stroke { width: w, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..tiny_skia::Stroke::default() };
                let xf = cv.xf();
                cv.pm.stroke_path(&path, &p, &st, xf, None);
            }
        };
        let mut x = hr.x - CRUMB_ITEM_PAD[0];
        let first = self.crumb_first(cx, list);
        if first > 0 {
            crate::app::draw::glyph(cv, cx, '\u{E712}', lr(x + CRUMB_ELL_PAD, s), lr(hr.y + (lh - fs) * 0.5, s), fs, self.crumb_color(cx, Some(first - 1), n));
            x += self.crumb_ellipsis_w(cx);
            separator(cv, x - CRUMB_CHEV_W + CRUMB_CHEV_PAD, chev);
        }
        for (i, sh) in list.iter().enumerate().skip(first) {
            let last = i + 1 == total;
            let (mut a, mut dx) = (1.0f32, 0.0f32);
            if kind == 1 && last { a = p; dx = (1.0 - p) * CRUMB_SHIFT; }
            if kind == -1 && last { a = 1.0 - p; dx = p * CRUMB_SHIFT; }
            // 返回时淡出的那一级仍是当前页的颜色
            let color = if kind == -1 && last { solid(cx.res.brush("TextFillColorPrimaryBrush")) } else { self.crumb_color(cx, Some(i), n) };
            if a > 0.004 { cx.fonts.draw(cv, sh, lr(x + CRUMB_ITEM_PAD[0] + dx, s), lr(hr.y, s) + asc, alpha(color, a), Some(clip)); }
            x += sh.width + CRUMB_ITEM_PAD[0] * 2.0;
            if i + 1 < total {
                // 分隔符跟着后一级淡入 / 淡出
                let ca = if kind != 0 && i + 2 == total { if kind == 1 { p } else { 1.0 - p } } else { 1.0 };
                if ca > 0.004 && x + CRUMB_CHEV_PAD < clip.right() { separator(cv, x + CRUMB_CHEV_PAD, alpha(chev, ca)); }
                x += CRUMB_CHEV_W;
            }
        }
    }
}
