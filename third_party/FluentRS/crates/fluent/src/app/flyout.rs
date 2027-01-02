//! 弹出菜单（MenuFlyout）：DropDownButton / SplitButton 的菜单，以及 BreadcrumbBar 开头“…”的下拉（Flyout + 条目）。
//!
//! 外观（microsoft-ui-xaml @1ca29b7d）：
//! - 菜单：controls/dev/CommonStyles/MenuFlyout_themeresources.xaml
//!   - 面板 DefaultMenuFlyoutPresenterStyle（:270-297）：边框 MenuFlyoutPresenterBorderThemeThickness 1（:42）、SurfaceStrokeColorFlyoutBrush（:41）；
//!     内边距 MenuFlyoutPresenterThemePadding 0,2,0,2（:255）；MinWidth FlyoutThemeMinWidth 96（generic.xaml:53）、MinHeight 32（:256）；
//!     圆角 OverlayCornerRadius；背景是亚克力（SystemBackdrop AcrylicBackgroundFillColorDefaultBackdrop，:264）。
//!   - 条目 DefaultMenuFlyoutItemStyle（:298-395）：Margin 4,2,4,2（:259）；鼠标 / 键盘打开时 NarrowPadding 11,4,11,5（:261），
//!     触屏 11,8,11,9（:260）（MenuFlyoutItemBase_Partial.cpp:39-60 GetShouldBeNarrow）；圆角 ControlCornerRadius；字号 ControlContentThemeFontSize；
//!     图标 16×16（IconRoot，:388），有图标的菜单文字左移 28（MenuFlyoutItemPlaceholderThemeThickness，:46）；
//!     快捷键文字 CaptionTextBlockStyle、Margin 24,4,0,0、右对齐（:392），颜色 TextFillColorSecondaryBrush（:31）；
//!     悬停 SubtleFillColorSecondaryBrush、按下 SubtleFillColorTertiaryBrush（:7-8，Setter 直接切换，没有过渡）；禁用 TextFillColorDisabledBrush（:14）。
//!   - 分隔线（:727-737）：高 1（:254），Margin -4,1,-4,1（:258），DividerStrokeColorDefaultBrush（:5）。
//! - “…”下拉：controls/dev/Breadcrumb/BreadcrumbBar.xaml PART_EllipsisFlyout（:113-150）：Padding 0,2、MinHeight 40、MaxWidth 456、
//!   OverlayCornerRadius；条目 EllipsisDropDown 状态（:25-38）：Padding 11,7,11,9、Margin 5,3；颜色 BreadcrumbBar_themeresources.xaml:15-21。
//!
//! 动画：
//! - 菜单打开：MenuPopupThemeTransition（LayoutTransition_partial.cpp:514-600）：250 ms、cubic-bezier(0,0,0,1)；ClosedRatio 0.5
//!  （MenuFlyout_Partial.cpp:259）。内容从 ∓0.5×高度 平移到 0、裁剪框固定在最终位置；面板边框 ScaleY 0.5→1（向下展开时以底边为原点，
//!   :586-593）。合成时等价于：可见高度从一半长到全高，靠近按钮的那一条边（含圆角）不动，内容贴着另一条边滑出。
//! - 菜单关闭：不透明度 1→0，83 ms 线性（:612-614）。
//! - “…”下拉打开：PopupThemeTransition（FlyoutBase_partial.cpp:2050-2085 给出 ∓50 的起始偏移）走系统动画库 TAS_SHOWPOPUP，
//!   数值取 WinJS Animations.js showPopup（同一套 PVL 参数）：位移 367 ms cubic-bezier(0.1,0.9,0.2,1)，不透明度延迟 83 ms 后 83 ms 线性；
//!   关闭 hidePopup：不透明度 83 ms 线性。
//! - 位置：BottomEdgeAlignedLeft（SplitButton.cpp:226），与按钮之间留 FlyoutMargin 4（FlyoutBase_partial.cpp:65、2652-2662）；下方放不下翻到上方。
//!
//! 性能：菜单是独立的小合成层（LayerSpec），开合动画只改裁剪 / 位移 / 透明度，不重画页面；悬停只重画这个小层。
use super::LayerSpec;
use crate::anim::bezier_ease;
use crate::canvas::Canvas;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::text::Shaped;
use crate::ui::{lr, lr_ceil, Ctx, Input};
use crate::vis::V;

/// 菜单项（`ui.dropdown_button` / `ui.split_button` 的菜单）
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MenuItem { pub text: String, pub icon: Option<char>, pub accel: String, pub enabled: bool, pub separator: bool }
impl MenuItem {
    /// 文字自动翻译
    pub fn new(text: &str) -> MenuItem { MenuItem { text: crate::i18n::tr(text), icon: None, accel: String::new(), enabled: true, separator: false } }
    /// 分隔线（MenuFlyoutSeparator）
    pub fn separator() -> MenuItem { MenuItem { separator: true, enabled: false, ..MenuItem::default() } }
    /// 左侧图标（Segoe Fluent Icons 字形）
    pub fn icon(mut self, g: char) -> Self { self.icon = Some(g); self }
    /// 右侧快捷键文字（只显示，不注册快捷键），如 "Ctrl+S"
    pub fn accel(mut self, a: &str) -> Self { self.accel = a.to_string(); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}
impl From<&str> for MenuItem { fn from(t: &str) -> Self { MenuItem::new(t) } }
impl From<&String> for MenuItem { fn from(t: &String) -> Self { MenuItem::new(t) } }
impl From<String> for MenuItem { fn from(t: String) -> Self { MenuItem::new(&t) } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind { Menu, Crumb }

/// 一次指针输入在菜单上的结果
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hit { None, Inside, Dismissed, Invoked(usize) }

pub(crate) struct MenuFlyout {
    pub items: Vec<MenuItem>,
    kind: Kind,
    pub open: bool,
    t_open: f64,
    t_close: Option<f64>,
    up: bool,
    narrow: bool,
    /// 面板（页面坐标，最终位置）与各条目的背景矩形（页面坐标）
    pub panel: Rect,
    rows: Vec<Rect>,
    hover: Option<usize>, pressed: Option<usize>, pub focus: Option<usize>, kbd: bool,
    sh: Vec<Option<(Shaped, Option<Shaped>)>>,
    sh_key: u64,
    has_icon: bool, accel_w: f32,
}

fn corner(cx: &Ctx, key: &str, d: f32) -> f32 { cx.res.get(key).and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).map(|c| c[0]).unwrap_or(d) }
fn col(cx: &Ctx, key: &str, d: u32) -> u32 { crate::app::draw::col(cx, key, d) }

impl MenuFlyout {
    pub fn new(kind: Kind) -> MenuFlyout {
        MenuFlyout { items: Vec::new(), kind, open: false, t_open: -1e9, t_close: None, up: false, narrow: true, panel: Rect::default(), rows: Vec::new(),
            hover: None, pressed: None, focus: None, kbd: false, sh: Vec::new(), sh_key: 0, has_icon: false, accel_w: 0.0 }
    }
    pub fn set_items(&mut self, items: &[MenuItem]) { if self.items.as_slice() != items { self.items = items.to_vec(); self.sh_key = 0; if self.open { self.focus = None; self.hover = None; } } }
    /// 打开中或关闭动画中
    pub fn live(&self, now: f64) -> bool { self.open || self.t_close.map(|t| now - t < 0.083).unwrap_or(false) }
    pub fn animating(&self, now: f64) -> bool {
        if self.open { now - self.t_open < if self.kind == Kind::Menu { 0.25 } else { 0.367 } } else { self.t_close.map(|t| now - t < 0.083).unwrap_or(false) }
    }
    fn pad(&self) -> [f32; 4] {
        match self.kind { Kind::Menu => if self.narrow { [11.0, 4.0, 11.0, 5.0] } else { [11.0, 8.0, 11.0, 9.0] }, Kind::Crumb => [11.0, 7.0, 11.0, 9.0] }
    }
    fn margin(&self) -> [f32; 4] { match self.kind { Kind::Menu => [4.0, 2.0, 4.0, 2.0], Kind::Crumb => [5.0, 3.0, 5.0, 3.0] } }
    fn shape(&mut self, cx: &Ctx) {
        let key = { let mut v = V::default(); for it in &self.items { v.s(&it.text).s(&it.accel).b(it.icon.is_some()).b(it.separator); } v.f(cx.scale).key() };
        if key == self.sh_key && self.sh.len() == self.items.len() { return; }
        self.sh = self.items.iter().map(|it| if it.separator { None } else { Some((cx.fonts.shape(&it.text, 14.0, 400), (!it.accel.is_empty()).then(|| cx.fonts.shape(&it.accel, 12.0, 400)))) }).collect();
        self.has_icon = self.kind == Kind::Menu && self.items.iter().any(|i| i.icon.is_some() && !i.separator);
        self.accel_w = self.sh.iter().flatten().filter_map(|(_, a)| a.as_ref().map(|a| a.width)).fold(0.0, f32::max);
        self.sh_key = key;
    }
    /// 量出面板尺寸（DIP）并排好各条目（相对面板左上角）
    fn measure(&mut self, cx: &Ctx) -> (f32, f32, Vec<Rect>) {
        self.shape(cx);
        let s = cx.scale;
        let (pad, m) = (self.pad(), self.margin());
        let (_, _, lh) = cx.fonts.line(14.0, 400);
        let lh = lr_ceil(lh, s);
        let lead = if self.has_icon { 28.0 } else { 0.0 };
        let acc = if self.accel_w > 0.0 { 24.0 + lr_ceil(self.accel_w, s) } else { 0.0 };
        let text_w = self.sh.iter().flatten().map(|(t, _)| lr_ceil(t.width, s)).fold(0.0, f32::max);
        let inner_w = pad[0] + lead + text_w + acc + pad[2];
        let (min_w, max_w, min_h) = match self.kind { Kind::Menu => (96.0, f32::INFINITY, 32.0), Kind::Crumb => (0.0, 456.0, 40.0) };
        let w = lr((1.0 + m[0] + inner_w + m[2] + 1.0).max(min_w).min(max_w), s);
        let mut y = 1.0 + 2.0;
        let mut rows = Vec::with_capacity(self.items.len());
        for it in &self.items {
            if it.separator { rows.push(Rect::new(1.0, y + 1.0, w - 2.0, 1.0)); y += 3.0; continue; }
            let h = pad[1] + lh + pad[3];
            rows.push(Rect::new(1.0 + m[0], y + m[1], w - 2.0 - m[0] - m[2], h));
            y += m[1] + h + m[3];
        }
        let h = lr((y + 2.0 + 1.0).max(min_h), s);
        (w, h, rows)
    }
    /// 在 target（页面坐标）下方左对齐打开；放不下翻到上方。vp：窗口可见范围（页面坐标）。kbd：键盘打开（焦点放到第一项）
    pub fn open_at(&mut self, target: Rect, vp: Rect, now: f64, kbd: bool, cx: &Ctx) {
        self.narrow = !crate::app::touch_input();
        let (w, h, rows) = self.measure(cx);
        let below = target.bottom() + 4.0;
        let above = target.y - 4.0 - h;
        self.up = below + h > vp.bottom() && above >= vp.y;
        let y = if self.up { above } else { below };
        let x = target.x.min(vp.right() - w).max(vp.x);
        let s = cx.scale;
        self.panel = Rect::new(lr(x, s), lr(y, s), w, h);
        self.rows = rows.into_iter().map(|r| Rect::new(r.x + self.panel.x, r.y + self.panel.y, r.w, r.h)).collect();
        self.open = true; self.t_open = now; self.t_close = None;
        self.hover = None; self.pressed = None; self.kbd = kbd;
        self.focus = if kbd { self.first_enabled(true) } else { None };
    }
    pub fn close(&mut self, now: f64) { if self.open { self.open = false; self.t_close = Some(now); self.pressed = None; } }
    fn enabled(&self, i: usize) -> bool { self.items.get(i).map(|it| it.enabled && !it.separator).unwrap_or(false) }
    fn first_enabled(&self, fwd: bool) -> Option<usize> { let n = self.items.len(); (0..n).map(|k| if fwd { k } else { n - 1 - k }).find(|&i| self.enabled(i)) }
    fn item_at(&self, x: f32, y: f32) -> Option<usize> { self.rows.iter().position(|r| r.contains(x, y)).filter(|&i| self.enabled(i)) }
    /// 指针输入（页面坐标）。打开期间由所在控件把所有指针输入转过来
    pub fn input(&mut self, e: &Input, now: f64) -> Hit {
        if !self.open { return Hit::None; }
        match *e {
            // 条目之间的 Margin 不属于任何条目的可点击部分：指针经过时悬停也跟着消失（与 PointerExited 相同）
            Input::Move(x, y) => { let h = self.item_at(x, y); self.hover = h; if h.is_some() { self.kbd = false; } Hit::Inside }
            Input::Down(x, y, _) => {
                if self.panel.contains(x, y) { self.pressed = self.item_at(x, y); Hit::Inside }
                else { self.close(now); Hit::Dismissed }
            }
            Input::Up(x, y) => {
                let p = self.pressed.take();
                match (p, self.item_at(x, y)) { (Some(a), Some(b)) if a == b => { self.close(now); Hit::Invoked(a) } _ => Hit::Inside }
            }
            Input::Leave => { self.hover = None; Hit::Inside }
            _ => Hit::None,
        }
    }
    /// 键盘（打开时）：↑ / ↓ / Home / End 移动焦点（首尾循环，MenuFlyoutPresenter_Partial.cpp:112 shouldWrap），Enter / 空格 执行，Esc / Tab 关闭
    pub fn key(&mut self, vk: u32, now: f64) -> Hit {
        if !self.open { return Hit::None; }
        let n = self.items.len();
        let step = |cur: Option<usize>, fwd: bool| -> Option<usize> {
            if n == 0 { return None; }
            let start = cur.unwrap_or(if fwd { n - 1 } else { 0 });
            (1..=n).map(|k| if fwd { (start + k) % n } else { (start + n - k) % n }).find(|&i| self.enabled(i))
        };
        match vk {
            0x28 => { self.focus = step(self.focus.or(self.hover), true); self.kbd = true; Hit::Inside }
            0x26 => { self.focus = step(self.focus.or(self.hover), false); self.kbd = true; Hit::Inside }
            0x24 => { self.focus = self.first_enabled(true); self.kbd = true; Hit::Inside }
            0x23 => { self.focus = self.first_enabled(false); self.kbd = true; Hit::Inside }
            0x0D | 0x20 => match self.focus.or(self.hover).filter(|&i| self.enabled(i)) { Some(i) => { self.close(now); Hit::Invoked(i) } None => Hit::Inside },
            0x1B | 0x09 => { self.close(now); Hit::Dismissed }
            _ => Hit::Inside,
        }
    }
    pub fn layer(&self, cx: &Ctx) -> Option<LayerSpec> {
        let now = cx.now;
        if !self.live(now) { return None; }
        let p = self.panel;
        let radius = corner(cx, "OverlayCornerRadius", 8.0);
        let mut v = V::default();
        for it in &self.items { v.s(&it.text).s(&it.accel).b(it.enabled).b(it.separator).u(it.icon.map(|c| c as u64).unwrap_or(0)); }
        v.u(self.hover.map(|i| i as u64 + 1).unwrap_or(0)).u(self.pressed.map(|i| i as u64 + 1).unwrap_or(0)).u(self.focus.map(|i| i as u64 + 1).unwrap_or(0)).b(self.kbd).r(p);
        let (mut clip, mut dy, mut op) = (p, 0.0f32, 1.0f32);
        if self.open {
            let t = (now - self.t_open) as f32;
            match self.kind {
                Kind::Menu => {
                    // 可见高度 h·(1+e)/2，靠近按钮的边不动（layer_cap）、内容贴着另一条边滑出
                    let off = self.open_off(cx);
                    if self.up { clip = Rect::new(p.x, p.y, p.w, p.h - off); dy = off; } else { clip = Rect::new(p.x, p.y + off, p.w, p.h - off); dy = -off; }
                }
                Kind::Crumb => {
                    let e = if cx.anim { bezier_ease([0.1, 0.9, 0.2, 1.0], (t / 0.367).clamp(0.0, 1.0)) } else { 1.0 };
                    dy = if self.up { 50.0 } else { -50.0 } * (1.0 - e);
                    op = if cx.anim { ((t - 0.083) / 0.083).clamp(0.0, 1.0) } else { 1.0 };
                }
            }
        } else if let Some(tc) = self.t_close {
            op = if cx.anim { (1.0 - (now - tc) as f32 / 0.083).clamp(0.0, 1.0) } else { 0.0 };
        }
        Some(LayerSpec { rect: p, panel: p, radius, key: v.key(), clip, opacity: op, dx: 0.0, dy, shadow: crate::shadow::elevation_z(0), acrylic: true,
            modal: self.open, animating: self.animating(now) })
    }
    /// 菜单打开动画里还没展开的高度（MenuPopupThemeTransition：250 ms、cubic-bezier(0,0,0,1)、ClosedRatio 0.5）
    fn open_off(&self, cx: &Ctx) -> f32 {
        if !self.open || self.kind != Kind::Menu { return 0.0; }
        let t = (cx.now - self.t_open) as f32;
        let e = if cx.anim { bezier_ease([0.0, 0.0, 0.0, 1.0], (t / 0.25).clamp(0.0, 1.0)) } else { 1.0 };
        self.panel.h * 0.5 * (1.0 - e)
    }
    /// 打开动画期间靠近按钮的那一条边（圆角 + 边框）留在原处（见 Control::layer_cap）
    pub fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> {
        (self.open_off(cx) > 0.0).then(|| (corner(cx, "OverlayCornerRadius", 8.0) + 1.0, self.up))
    }
    /// 画进层画布（页面坐标；亚克力底由合成器先画好）
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let p = self.panel;
        let radius = corner(cx, "OverlayCornerRadius", 8.0);
        let ir = corner(cx, "ControlCornerRadius", 4.0);
        let bb = cx.res.brush(if self.kind == Kind::Menu { "SurfaceStrokeColorFlyoutBrush" } else { "SurfaceStrokeColorFlyoutBrush" });
        let (asc, _, lh) = cx.fonts.line(14.0, 400);
        let lh = lr_ceil(lh, s);
        let pad = self.pad();
        for (i, it) in self.items.iter().enumerate() {
            let r = self.rows[i];
            if it.separator { cv.fill_rect(r, col(cx, "DividerStrokeColorDefaultBrush", 0x0F000000)); continue; }
            // 键盘焦点只画焦点框：模板里没有 FocusStates 组（MenuFlyout_themeresources.xaml:315-395；MenuFlyoutItem_Partial.cpp:728-740 的 Focused 状态在模板中不存在）
            let bg = if !it.enabled { None } else if self.pressed == Some(i) { Some("SubtleFillColorTertiaryBrush") } else if self.hover == Some(i) { Some("SubtleFillColorSecondaryBrush") } else { None };
            if let Some(k) = bg { let b = cx.res.brush(k); paint_border(cv, &BorderSpec { rect: r, thickness: [0.0; 4], corner: [ir; 4], background: b.as_ref(), border: None, bg_outer: false }); }
            let fg = col(cx, if it.enabled { "TextFillColorPrimaryBrush" } else { "TextFillColorDisabledBrush" }, 0xE4000000);
            let mut x = r.x + pad[0];
            let ty = lr(r.y + pad[1], s);
            if let Some(g) = it.icon.filter(|_| self.kind == Kind::Menu) { crate::app::draw::glyph(cv, cx, g, lr(x, s), lr(r.y + (r.h - 16.0) * 0.5, s), 16.0, fg); }
            if self.has_icon { x += 28.0; }
            if let Some(Some((t, a))) = self.sh.get(i) {
                cx.fonts.draw(cv, t, lr(x, s), ty + asc, fg, None);
                if let Some(a) = a {
                    let (aasc, _, alh) = cx.fonts.line(12.0, 400);
                    let ac = col(cx, if it.enabled { "TextFillColorSecondaryBrush" } else { "TextFillColorDisabledBrush" }, 0x9E000000);
                    let ax = lr(r.right() - pad[2] - lr_ceil(a.width, s), s);
                    // Margin 24,4,0,0、VerticalAlignment=Center：在“4 以下”的区域里竖直居中
                    let ay = lr(r.y + pad[1] + 4.0 + ((lh - 4.0) - lr_ceil(alh, s)) * 0.5, s);
                    cx.fonts.draw(cv, a, ax, ay + aasc, ac, None);
                }
            }
            if self.kbd && self.focus == Some(i) {
                // 焦点框：菜单项是整个控件（含模板根 Grid 的 Margin 4,2,4,2，FocusVisualMargin 0）；“…”下拉项是 PART_LayoutRoot（FocusVisualMargin -3，BreadcrumbBar.xaml:33-35）
                let fm = match self.kind { Kind::Menu => { let m = self.margin(); [-m[0], -m[1], -m[2], -m[3]] } Kind::Crumb => [-3.0; 4] };
                crate::ui::paint_focus(cv, cx, r, fm, [ir; 4]);
            }
        }
        paint_border(cv, &BorderSpec { rect: p, thickness: [1.0; 4].map(|t| lr(t, s).max(1.0 / s)), corner: [radius; 4], background: None, border: bb.as_ref(), bg_outer: false });
    }
}

/// 给自定义控件用的右键菜单：外观、动画与键盘操作和下拉按钮的菜单完全相同。
///
/// 控件持有一个 `ContextMenu`，在 [`crate::ext::Control::context_open`] 里调用 [`ContextMenu::open`]，并把
/// `input` / `popup` / `layer` / `paint_layer` / `layer_cap` / `escape` / `animating` / `set_viewport` 转给它。
pub struct ContextMenu { menu: MenuFlyout, vp: Rect }
impl Default for ContextMenu { fn default() -> Self { ContextMenu::new() } }
impl ContextMenu {
    pub fn new() -> ContextMenu { ContextMenu { menu: MenuFlyout::new(Kind::Menu), vp: Rect::new(0.0, 0.0, 1e6, 1e6) } }
    pub fn is_open(&self) -> bool { self.menu.open }
    pub fn set_viewport(&mut self, vp: Rect) { self.vp = vp; }
    /// 在 at（控件所在页的坐标）打开。没有可点的项目时不打开，返回 false。kbd：键盘打开，焦点放在第一项
    pub fn open(&mut self, items: &[MenuItem], at: (f32, f32), kbd: bool, cx: &Ctx) -> bool {
        if !items.iter().any(|i| i.enabled && !i.separator) { return false; }
        self.menu.set_items(items);
        // 菜单默认在目标下方 4 DIP 处打开；右键菜单左上角就在指针处
        self.menu.open_at(Rect::new(at.0, at.1 - 4.0, 0.0, 0.0), self.vp, cx.now, kbd, cx);
        true
    }
    pub fn close(&mut self, now: f64) { self.menu.close(now); }
    /// 打开期间把所有输入转过来；返回选中的项目序号
    pub fn input(&mut self, e: &Input, cx: &Ctx) -> Option<usize> {
        let hit = match *e {
            Input::Key { vk, down: true, .. } => self.menu.key(vk, cx.now),
            Input::Key { .. } => Hit::None,
            _ => self.menu.input(e, cx.now),
        };
        match hit { Hit::Invoked(i) => Some(i), _ => None }
    }
    pub fn escape(&mut self, now: f64) -> bool { if self.menu.open { self.menu.close(now); true } else { false } }
    pub fn popup(&self) -> Option<Rect> { if self.menu.open { Some(self.menu.panel) } else { None } }
    pub fn animating(&self, now: f64) -> bool { self.menu.animating(now) }
    pub fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { self.menu.layer(cx) }
    pub fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> { self.menu.layer_cap(cx) }
    pub fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.menu.paint(cv, cx) }
}
