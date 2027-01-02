//! 按钮一族与面包屑：ToggleButton、DropDownButton、SplitButton、BreadcrumbBar（microsoft-ui-xaml @1ca29b7d）。
//!
//! - ToggleButton（controls/dev/CommonStyles/ToggleButton_themeresources.xaml:180-357）：模板与 Button 相同（ContentPresenter +
//!   BrushTransition 0.083），未选中 8 个状态画刷与 Button 逐一相同，选中的 Checked* 与 AccentButton 逐一相同（24 项都核对过），
//!   所以未选中用 Button 样式、选中用 AccentButton 样式画，切换时背景照样走 83 ms 过渡。
//! - DropDownButton（controls/dev/DropDownButton/DropDownButton.xaml:3-104）：Button 的画刷与内边距 + 右侧 12×12 的 AnimatedIcon 箭头
//!  （AnimatedChevronDownSmallVisualSource，Margin 8,0,0,0，:93-98）；箭头颜色 DropDownButtonForegroundSecondary（悬停 / 按下变浅，
//!   DropDownButton_themeresources.xaml:4-6）；点击打开菜单。
//! - SplitButton（controls/dev/SplitButton/SplitButton.xaml）：主按钮列（最小 35）+ 1 像素分隔 + 次按钮列 35（:220-222、themeresources :101-102）；
//!   背景 / 边框 / 前景按 CommonStates 的 Setter 直接切换（:69-130，没有过渡），主按钮内边距 SplitButtonPadding 11,6,11,7（:103）；
//!   次按钮里 12×12 箭头右侧留 12（:228-236）。主按钮点击 = clicked；点次按钮或 F4 打开菜单（SplitButton.cpp:221-227、:350-365）。
//! - BreadcrumbBar（controls/dev/Breadcrumb）：条目按钮 Padding 1,3（BreadcrumbBar.xaml:166），最后一项 LineHeight 20、不是按钮（:87-95、:283-292）；
//!   分隔箭头 E974、字号 12、Padding 2,0（themeresources :5、:7、:33）；放不下时开头是“…”（E712，字号同条目、Padding 3，:269-275），
//!   从后往前尽量多放（BreadcrumbLayout.cpp:157-180），被收起的条目按倒序列在“…”的下拉里（BreadcrumbBarItem.cpp:285-298）。
//!   条目颜色：常态 TextFillColorPrimary、悬停 Secondary、按下 Tertiary（themeresources :9-18）。
//!
//! 性能：这几个控件只在自己的状态变了时重画自己那一块；菜单是独立的小合成层（见 flyout.rs）；面包屑只在宽度或条目变了时重新排版。
use super::flyout::{Hit, Kind, MenuFlyout, MenuItem};
use super::ui::{Resp, Ui};
use super::LayerSpec;
use crate::canvas::Canvas;
use crate::controls::Button;
use crate::ext::Control;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::gen::anim_chevron_down::CHEVRON_DOWN_SMALL as CHEV;
use crate::gen::tokens;
use crate::lottie::IconState;
use crate::text::Shaped;
use crate::ui::{lr, lr_ceil, paint_focus, Ctx, Host, Input};
use crate::vis::V;

fn col(cx: &Ctx, key: &str, d: u32) -> u32 { crate::app::draw::col(cx, key, d) }
fn ccr(cx: &Ctx) -> f32 { cx.res.get("ControlCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).map(|c| c[0]).unwrap_or(4.0) }
/// 12×12 的 AnimatedIcon 箭头（AnimatedChevronDownSmallVisualSource）
fn chevron(cv: &mut Canvas, cx: &Ctx, icon: &mut IconState, state: &str, x: f32, y: f32, argb: u32) {
    icon.set(&CHEV, state, cx.now, cx.anim);
    icon.tick(&CHEV, cx.now, cx.anim);
    let k = 12.0 / CHEV.size[1];
    CHEV.render(cv, cv.xf().pre_translate(x, y).pre_scale(k, k), icon.progress(), argb);
}

// ── ToggleButton ─────────────────────────────────────
pub struct ToggleBtnW { pub b: Button, changed: bool }
impl ToggleBtnW {
    pub fn new(text: &str, on: bool) -> ToggleBtnW { let mut w = ToggleBtnW { b: Button::new(text), changed: false }; w.set_checked(on); w }
    pub fn checked(&self) -> bool { std::ptr::eq(self.b.style, &tokens::STYLE_BUTTON_ACCENT) }
    pub fn set_checked(&mut self, on: bool) { self.b.style = if on { &tokens::STYLE_BUTTON_ACCENT } else { &tokens::STYLE_BUTTON_DEFAULT }; }
}
impl Control for ToggleBtnW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.b.measure(cx) }
    fn rect(&self) -> Rect { self.b.rect }
    fn set_rect(&mut self, r: Rect) { self.b.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.b.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.b.vis(v, cx.now); v.b(self.checked()); }
    fn animating(&self, now: f64) -> bool { self.b.animating(now) }
    fn input(&mut self, e: &Input, _cx: &Ctx, _h: &Host) -> bool {
        let c = self.b.input(e);
        if c { let on = !self.checked(); self.set_checked(on); self.changed = true; }
        c
    }
    fn focusable(&self) -> bool { self.b.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.b.focused = f; self.b.kbd = kbd; if !f { self.b.input(&Input::Blur); } }
    fn is_enabled(&self) -> bool { self.b.enabled }
    fn set_enabled(&mut self, e: bool) { self.b.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
}

// ── DropDownButton ───────────────────────────────────
pub struct DropDownW { pub b: Button, menu: MenuFlyout, icon: IconState, vp: Rect, changed: bool, chosen: Option<usize>, pub chosen_now: Option<usize>, last_btn: u64 }
impl DropDownW {
    pub fn new(text: &str) -> DropDownW { let mut b = Button::new(text); b.trail = 20.0; DropDownW { b, menu: MenuFlyout::new(Kind::Menu), icon: IconState::new(), vp: Rect::new(0.0, 0.0, 1e6, 1e6), changed: false, chosen: None, chosen_now: None, last_btn: 0 } }
    pub fn is_open(&self) -> bool { self.menu.open }
    /// 按钮本身（除箭头动画外）的外观指纹
    fn btn_key(&self, now: f64) -> u64 { let mut v = V::default(); self.b.vis(&mut v, now); v.key() }
    /// 箭头所在的小块（多留 2：箭头的抗锯齿与像素对齐）
    fn chev_rect(&self) -> Rect { let r = self.b.rect; Rect::new(r.right() - 1.0 - 11.0 - 12.0 - 2.0, r.y + 1.0 + 5.0 + ((r.h - 13.0) - 12.0) * 0.5 - 2.0, 16.0, 16.0) }
}
impl Control for DropDownW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.b.measure(cx) }
    fn rect(&self) -> Rect { self.b.rect }
    fn set_rect(&mut self, r: Rect) { self.b.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.b.paint(cv, cx);
        let s = cx.scale;
        let r = self.b.rect;
        // 箭头在内容区右端（边框 1 + ButtonPadding 11,5,11,6 以内），在内容区里竖直居中（DropDownButton.xaml:88-93）
        let (x, y) = (lr(r.right() - 1.0 - 11.0 - 12.0, s), lr(r.y + 1.0 + 5.0 + ((r.h - 13.0) - 12.0) * 0.5, s));
        let (key, st) = if !self.b.enabled { ("TextFillColorDisabledBrush", "Normal") }
            else if self.b.pressed { ("TextFillColorTertiaryBrush", "Pressed") }
            else if self.b.over { ("TextFillColorTertiaryBrush", "PointerOver") }
            else { ("TextFillColorSecondaryBrush", "Normal") };
        let c = col(cx, key, 0x9E000000);
        chevron(cv, cx, &mut self.icon, st, x, y, c);
        self.last_btn = self.btn_key(cx.now);
    }
    /// 只有箭头在动（AnimatedIcon 播放状态切换）时只重画箭头那一小块
    fn damage(&self, cx: &Ctx) -> Option<Vec<Rect>> { if self.btn_key(cx.now) == self.last_btn { Some(vec![self.chev_rect()]) } else { None } }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.b.vis(v, cx.now); if self.icon.animating(cx.now) { v.anim(true, cx.now); } }
    fn animating(&self, now: f64) -> bool { self.b.animating(now) || self.icon.animating(now) || self.menu.animating(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if self.menu.open {
            if let Input::Key { vk, down: true, .. } = *e {
                if let Hit::Invoked(i) = self.menu.key(vk, cx.now) { self.chosen = Some(i); self.changed = true; }
                return false;
            }
            if matches!(e, Input::Key { .. }) { return false; }
            if let Input::Move(..) | Input::Leave = e { self.b.input(e); }
            if let Hit::Invoked(i) = self.menu.input(e, cx.now) { self.chosen = Some(i); self.changed = true; }
            return false;
        }
        let kbd = matches!(e, Input::Key { .. });
        if self.b.input(e) { let r = self.b.rect; let vp = self.vp; self.menu.open_at(r, vp, cx.now, kbd, cx); }
        false
    }
    fn focusable(&self) -> bool { self.b.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.b.focused = f; self.b.kbd = kbd; if !f { self.b.input(&Input::Blur); self.menu.close(now); } }
    fn is_enabled(&self) -> bool { self.b.enabled }
    fn set_enabled(&mut self, e: bool) { self.b.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn set_viewport(&mut self, vp: Rect) { self.vp = vp; }
    fn escape(&mut self, now: f64) -> bool { if self.menu.open { self.menu.close(now); true } else { false } }
    fn popup(&self) -> Option<Rect> { if self.menu.open { Some(self.menu.panel) } else { None } }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { self.menu.layer(cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.menu.paint(cv, cx) }
    fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> { self.menu.layer_cap(cx) }
}

// ── SplitButton ──────────────────────────────────────
pub struct SplitW {
    pub text: String, sh: Option<Shaped>, pub rect: Rect, pub enabled: bool,
    /// 部位：0 无、1 主按钮、2 次按钮
    over: u8, pressed: u8, captured: u8, space: bool, pub focused: bool, pub kbd: bool, prim_w: f32,
    menu: MenuFlyout, icon: IconState, vp: Rect, changed: bool, chosen: Option<usize>, pub chosen_now: Option<usize>, last_btn: u64,
}
impl SplitW {
    pub fn new(text: &str) -> SplitW {
        SplitW { text: text.into(), sh: None, rect: Rect::default(), enabled: true, over: 0, pressed: 0, captured: 0, space: false, focused: false, kbd: false, prim_w: 35.0,
            menu: MenuFlyout::new(Kind::Menu), icon: IconState::new(), vp: Rect::new(0.0, 0.0, 1e6, 1e6), changed: false, chosen: None, chosen_now: None, last_btn: 0 }
    }
    pub fn is_open(&self) -> bool { self.menu.open }
    fn btn_key(&self) -> u64 { let mut v = V::default(); v.s(&self.text).r(self.rect).b(self.enabled).u(self.over as u64).u(self.pressed as u64).b(self.focused).b(self.kbd).b(self.menu.open); v.key() }
    fn chev_rect(&self) -> Rect { let r = self.rect; Rect::new(r.right() - 12.0 - 12.0 - 2.0, r.y + (r.h - 12.0) * 0.5 - 2.0, 16.0, 16.0) }
    fn part(&self, x: f32, y: f32) -> u8 { let r = self.rect; if !r.contains(x, y) { 0 } else if x < r.x + self.prim_w + 1.0 { 1 } else { 2 } }
    fn open_menu(&mut self, kbd: bool, cx: &Ctx) { let (r, vp) = (self.rect, self.vp); self.menu.open_at(r, vp, cx.now, kbd, cx); }
    /// CommonStates（SplitButton.xaml:69-130）→ (主背景, 次背景, 主边框, 次边框, 主前景, 次前景)
    fn brushes(&self) -> [&'static str; 6] {
        if !self.enabled { return ["ControlFillColorDisabledBrush", "ControlFillColorDisabledBrush", "ControlStrokeColorDefaultBrush", "ControlStrokeColorDefaultBrush", "TextFillColorDisabledBrush", "TextFillColorDisabledBrush"]; }
        let (n, h, p) = ("ControlFillColorDefaultBrush", "ControlFillColorSecondaryBrush", "ControlFillColorTertiaryBrush");
        let (bn, bp) = ("ControlElevationBorderBrush", "ControlStrokeColorDefaultBrush");
        if self.menu.open { return [p, p, bp, bp, "TextFillColorSecondaryBrush", "TextFillColorTertiaryBrush"]; }
        match (self.pressed, self.over) {
            (1, _) => [p, n, bp, bn, "TextFillColorSecondaryBrush", "TextFillColorSecondaryBrush"],
            (2, _) => [n, p, bn, bp, "TextFillColorPrimaryBrush", "TextFillColorTertiaryBrush"],
            (_, 1) => [h, n, bn, bn, "TextFillColorPrimaryBrush", "TextFillColorSecondaryBrush"],
            (_, 2) => [n, h, bn, bn, "TextFillColorPrimaryBrush", "TextFillColorPrimaryBrush"],
            _ => [n, n, bn, bn, "TextFillColorPrimaryBrush", "TextFillColorSecondaryBrush"],
        }
    }
}
impl Control for SplitW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let sh = cx.fonts.shape(&self.text, 14.0, 400);
        let (_, _, lh) = cx.fonts.line(14.0, 400);
        self.prim_w = lr((11.0 + lr_ceil(sh.width, s) + 11.0).max(35.0), s);
        self.sh = Some(sh);
        (self.prim_w + 1.0 + 35.0, lr(6.0 + lr_ceil(lh, s) + 7.0, s))
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let r = self.rect;
        let cr = ccr(cx);
        let [pb, sb, pbr, sbr, pf, sf] = self.brushes();
        let prim = Rect::new(r.x, r.y, self.prim_w, r.h);
        let sec = Rect::new(r.x + self.prim_w + 1.0, r.y, (r.w - self.prim_w - 1.0).max(0.0), r.h);
        let one = lr(1.0, s).max(1.0 / s);
        // PrimaryBackgroundGrid 跨主按钮与分隔两列；外侧圆角来自 RootGrid 的 CornerRadius
        let (bp, bs) = (cx.res.brush(pb), cx.res.brush(sb));
        paint_border(cv, &BorderSpec { rect: Rect::new(r.x, r.y, self.prim_w + 1.0, r.h), thickness: [0.0; 4], corner: [cr, 0.0, 0.0, cr], background: bp.as_ref(), border: None, bg_outer: false });
        paint_border(cv, &BorderSpec { rect: sec, thickness: [0.0; 4], corner: [0.0, cr, cr, 0.0], background: bs.as_ref(), border: None, bg_outer: false });
        // DividerBackgroundGrid（SplitButtonBorderBrushDivider）
        cv.fill_rect(Rect::new(r.x + self.prim_w, r.y, 1.0, r.h), col(cx, if self.enabled { "ControlStrokeColorDefaultBrush" } else { "ControlStrokeColorDefaultBrush" }, 0x0F000000));
        let (bbp, bbs) = (cx.res.brush(pbr), cx.res.brush(sbr));
        paint_border(cv, &BorderSpec { rect: prim, thickness: [one, one, 0.0, one], corner: [cr, 0.0, 0.0, cr], background: None, border: bbp.as_ref(), bg_outer: false });
        paint_border(cv, &BorderSpec { rect: sec, thickness: [0.0, one, one, one], corner: [0.0, cr, cr, 0.0], background: None, border: bbs.as_ref(), bg_outer: false });
        if let Some(sh) = &self.sh {
            let (asc, _, lh) = cx.fonts.line(14.0, 400);
            let (tw, th) = (lr_ceil(sh.width, s), lr_ceil(lh, s));
            let x = lr(prim.x + 11.0 + ((prim.w - 22.0) - tw).max(0.0) * 0.5, s);
            let y = lr(prim.y + 6.0 + ((prim.h - 13.0) - th) * 0.5, s);
            cx.fonts.draw(cv, sh, x, y + asc, col(cx, pf, 0xE4000000), None);
        }
        let st = if !self.enabled { "Normal" } else if self.pressed == 2 { "Pressed" } else if self.over == 2 { "PointerOver" } else { "Normal" };
        let (x, y) = (lr(sec.right() - 12.0 - 12.0, s), lr(sec.y + (sec.h - 12.0) * 0.5, s));
        chevron(cv, cx, &mut self.icon, st, x, y, col(cx, sf, 0x9E000000));
        // 焦点框：整个 SplitButton（FocusVisualMargin -1，SplitButton.xaml:14）
        if self.focused && self.kbd { paint_focus(cv, cx, r, [-1.0; 4], [cr; 4]); }
        self.last_btn = self.btn_key();
    }
    fn damage(&self, _cx: &Ctx) -> Option<Vec<Rect>> { if self.btn_key() == self.last_btn { Some(vec![self.chev_rect()]) } else { None } }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.s(&self.text).r(self.rect).b(self.enabled).u(self.over as u64).u(self.pressed as u64).b(self.focused).b(self.kbd).b(self.menu.open);
        if self.icon.animating(cx.now) { v.anim(true, cx.now); }
    }
    fn bounds(&self) -> Rect { crate::vis::inflate(self.rect, 4.0) }
    fn animating(&self, now: f64) -> bool { self.icon.animating(now) || self.menu.animating(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if !self.enabled { self.over = 0; self.pressed = 0; return false; }
        if self.menu.open {
            if let Input::Key { vk, down: true, .. } = *e {
                if let Hit::Invoked(i) = self.menu.key(vk, cx.now) { self.chosen = Some(i); self.changed = true; }
                return false;
            }
            if matches!(e, Input::Key { .. }) { return false; }
            match *e { Input::Move(x, y) => { self.over = self.part(x, y); } Input::Leave => { self.over = 0; } _ => {} }
            if let Hit::Invoked(i) = self.menu.input(e, cx.now) { self.chosen = Some(i); self.changed = true; }
            self.pressed = 0; self.captured = 0;
            return false;
        }
        match *e {
            Input::Move(x, y) => { self.over = self.part(x, y); if self.captured != 0 { self.pressed = if self.over == self.captured { self.captured } else { 0 }; } false }
            Input::Down(x, y, _) => { let p = self.part(x, y); if p != 0 { self.captured = p; self.pressed = p; self.over = p; } false }
            Input::Up(x, y) => {
                let (c, p) = (self.captured, self.part(x, y));
                self.captured = 0; self.pressed = 0;
                if c == 1 && p == 1 { return true; }
                if c == 2 && p == 2 { self.open_menu(false, cx); }
                false
            }
            Input::Leave => { self.over = 0; if self.captured != 0 { self.pressed = 0; } false }
            Input::Key { vk: 0x20, down: true, .. } => { if !self.space { self.space = true; self.pressed = 1; } false }
            Input::Key { vk: 0x20, down: false, .. } => { let c = self.space; self.space = false; self.pressed = 0; c }
            Input::Key { vk: 0x0D, down: true, .. } => true,
            // F4 打开菜单（SplitButton.cpp OnKeyDown；Alt+↓ 同样打开，这里的键盘事件不带 Alt 状态）
            Input::Key { vk: 0x73, down: true, .. } => { self.open_menu(true, cx); false }
            Input::Blur => { self.pressed = 0; self.space = false; self.captured = 0; false }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.focused = f; self.kbd = kbd; if !f { self.pressed = 0; self.space = false; self.menu.close(now); } }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn set_viewport(&mut self, vp: Rect) { self.vp = vp; }
    fn escape(&mut self, now: f64) -> bool { if self.menu.open { self.menu.close(now); true } else { false } }
    fn popup(&self) -> Option<Rect> { if self.menu.open { Some(self.menu.panel) } else { None } }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { self.menu.layer(cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.menu.paint(cv, cx) }
    fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> { self.menu.layer_cap(cx) }
}

// ── BreadcrumbBar ────────────────────────────────────
/// 一个可见位置：条目序号（usize::MAX = 开头的“…”）、按钮矩形、其后的分隔箭头矩形
#[derive(Clone, Copy, Debug)]
struct Slot { item: usize, r: Rect, chev: Option<Rect> }
const ELLIPSIS: usize = usize::MAX;
pub struct BreadcrumbW {
    pub items: Vec<String>, sh: Vec<Shaped>, sh_key: u64, pub rect: Rect, pub enabled: bool,
    widths: Vec<f32>, lh: f32, first: usize, slots: Vec<Slot>,
    hover: Option<usize>, pressed: Option<usize>, focus: Option<usize>, pub focused: bool, pub kbd: bool,
    menu: MenuFlyout, hidden: Vec<usize>, vp: Rect, changed: bool, chosen: Option<usize>, pub chosen_now: Option<usize>,
    /// 上次画出时的排版指纹与 (悬停, 按下, 焦点框) 所在的位置：只有这三样变了时只重画涉及的条目
    last: Option<(u64, [Option<usize>; 3])>,
}
impl BreadcrumbW {
    pub fn new() -> BreadcrumbW {
        BreadcrumbW { items: Vec::new(), sh: Vec::new(), sh_key: 0, rect: Rect::default(), enabled: true, widths: Vec::new(), lh: 20.0, first: 0, slots: Vec::new(),
            hover: None, pressed: None, focus: None, focused: false, kbd: false, menu: MenuFlyout::new(Kind::Crumb), hidden: Vec::new(), vp: Rect::new(0.0, 0.0, 1e6, 1e6),
            changed: false, chosen: None, chosen_now: None, last: None }
    }
    fn layout_key(&self) -> u64 { let mut v = V::default(); for t in &self.items { v.s(t); } v.r(self.rect).b(self.enabled).u(self.first as u64).key() }
    fn marks(&self) -> [Option<usize>; 3] { [self.hover, self.pressed, if self.focused && self.kbd { self.focus } else { None }] }
    pub fn set_items<S: AsRef<str>>(&mut self, items: &[S]) {
        if self.items.len() != items.len() || self.items.iter().zip(items).any(|(a, b)| a != b.as_ref()) { self.items = items.iter().map(|s| s.as_ref().to_string()).collect(); self.sh_key = 0; }
    }
    fn shape(&mut self, cx: &Ctx) {
        let key = { let mut v = V::default(); for t in &self.items { v.s(t); } v.f(cx.scale).key() };
        if key == self.sh_key && self.sh.len() == self.items.len() { return; }
        let s = cx.scale;
        self.sh = self.items.iter().map(|t| cx.fonts.shape(t, 14.0, 400)).collect();
        // 条目按钮宽 = 文字 + Padding 左右各 1
        self.widths = self.sh.iter().map(|t| lr_ceil(t.width, s) + 2.0).collect();
        let (_, _, lh) = cx.fonts.line(14.0, 400);
        self.lh = lr_ceil(lh, s).max(20.0);
        self.sh_key = key;
    }
    /// 分隔箭头宽（字号 12 + Padding 2,0）与“…”宽（字号 14 + Padding 3）
    const CHEV_W: f32 = 16.0;
    const ELL_W: f32 = 20.0;
    /// 从后往前尽量多放（BreadcrumbLayout.cpp:157-180）：返回第一个可见条目；0 = 全部放得下、没有“…”
    fn first_visible(&self, avail: f32) -> usize {
        let n = self.widths.len();
        if n == 0 { return 0; }
        let total: f32 = self.widths.iter().sum::<f32>() + Self::CHEV_W * (n - 1) as f32;
        if total <= avail || n == 1 { return 0; }
        let mut acc = self.widths[n - 1] + Self::ELL_W + Self::CHEV_W;
        for i in (0..n - 1).rev() {
            let w = self.widths[i] + Self::CHEV_W;
            if acc + w > avail { return i + 1; }
            acc += w;
        }
        1
    }
    fn arrange(&mut self, r: Rect) {
        let n = self.items.len();
        self.first = self.first_visible(r.w);
        self.slots.clear();
        let h = 3.0 + self.lh + 3.0;
        let y = r.y + ((r.h - h) * 0.5).max(0.0);
        let mut x = r.x;
        if self.first > 0 {
            self.slots.push(Slot { item: ELLIPSIS, r: Rect::new(x, y, Self::ELL_W, h), chev: Some(Rect::new(x + Self::ELL_W, y, Self::CHEV_W, h)) });
            x += Self::ELL_W + Self::CHEV_W;
        }
        for i in self.first..n {
            let last = i + 1 == n;
            let w = if last { self.widths[i].min((r.right() - x).max(0.0)) } else { self.widths[i] };
            self.slots.push(Slot { item: i, r: Rect::new(x, y, w, h), chev: (!last).then(|| Rect::new(x + w, y, Self::CHEV_W, h)) });
            x += w + if last { 0.0 } else { Self::CHEV_W };
        }
        self.hidden = (0..self.first).rev().collect();
    }
    /// 可点击的位置（最后一项不是按钮）
    fn clickable(&self, item: usize) -> bool { self.enabled && (item == ELLIPSIS || item + 1 < self.items.len()) }
    fn slot_at(&self, x: f32, y: f32) -> Option<usize> { self.slots.iter().find(|s| s.r.contains(x, y) && self.clickable(s.item)).map(|s| s.item) }
    fn invoke(&mut self, item: usize, kbd: bool, cx: &Ctx) {
        if item == ELLIPSIS {
            let items: Vec<MenuItem> = self.hidden.iter().map(|&i| MenuItem { text: self.items[i].clone(), enabled: true, ..MenuItem::default() }).collect();
            self.menu.set_items(&items);
            let r = self.slots.first().map(|s| s.r).unwrap_or(self.rect);
            let vp = self.vp;
            self.menu.open_at(r, vp, cx.now, kbd, cx);
        } else { self.chosen = Some(item); self.changed = true; }
    }
}
impl Default for BreadcrumbW { fn default() -> Self { Self::new() } }
impl Control for BreadcrumbW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_w(cx, f32::INFINITY) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        self.shape(cx);
        let n = self.widths.len();
        let total: f32 = self.widths.iter().sum::<f32>() + Self::CHEV_W * n.saturating_sub(1) as f32;
        (if avail.is_finite() { total.min(avail) } else { total }, 3.0 + self.lh + 3.0)
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; self.arrange(r); }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let cr = ccr(cx);
        let n = self.items.len();
        let (asc, _, flh) = cx.fonts.line(14.0, 400);
        // 分隔符前景固定是 BreadcrumbBarNormalForegroundBrush（BreadcrumbBar.xaml:320，没有随状态变化的 Setter）
        let chev_c = col(cx, "TextFillColorPrimaryBrush", 0xE4000000);
        for k in 0..self.slots.len() {
            let sl = self.slots[k];
            // 最后一项是 PART_LastItemContentPresenter：前景固定 BreadcrumbBarCurrentNormalForegroundBrush（BreadcrumbBar.xaml:297）
            let key = if sl.item != ELLIPSIS && sl.item + 1 == n { "TextFillColorPrimaryBrush" }
                else if !self.enabled { "TextFillColorDisabledBrush" }
                else if self.clickable(sl.item) && self.pressed == Some(sl.item) { "TextFillColorTertiaryBrush" }
                else if self.clickable(sl.item) && self.hover == Some(sl.item) { "TextFillColorSecondaryBrush" }
                else { "TextFillColorPrimaryBrush" };
            let c = col(cx, key, 0xE4000000);
            if sl.item == ELLIPSIS {
                crate::app::draw::glyph(cv, cx, '\u{E712}', lr(sl.r.x + 3.0, s), lr(sl.r.y + (sl.r.h - 14.0) * 0.5, s), 14.0, c);
            } else if let Some(sh) = self.sh.get(sl.item) {
                let ty = lr(sl.r.y + 3.0 + (self.lh - lr_ceil(flh, s)) * 0.5, s);
                // 最后一项可能被截短：裁到它的矩形里
                let clip = (sl.item + 1 == n && sl.r.w + 0.5 < self.widths[sl.item]).then_some(sl.r);
                cx.fonts.draw(cv, sh, lr(sl.r.x + 1.0, s), ty + asc, c, clip);
            }
            if let Some(ch) = sl.chev { crate::app::draw::glyph(cv, cx, '\u{E974}', lr(ch.x + 2.0, s), lr(ch.y + (ch.h - 12.0) * 0.5, s), 12.0, chev_c); }
            if self.focused && self.kbd && self.focus == Some(sl.item) { paint_focus(cv, cx, sl.r, [-3.0; 4], [cr; 4]); }
        }
        self.last = Some((self.layout_key(), self.marks()));
    }
    /// 悬停 / 按下 / 焦点框换了条目：只重画旧的和新的那几个条目（含焦点框的 3 像素外沿）
    fn damage(&self, _cx: &Ctx) -> Option<Vec<Rect>> {
        let (k, old) = self.last?;
        if k != self.layout_key() { return None; }
        let new = self.marks();
        let mut out = Vec::new();
        for (a, b) in old.iter().zip(new.iter()) {
            if a == b { continue; }
            for it in [a, b].into_iter().flatten() {
                if let Some(sl) = self.slots.iter().find(|s| s.item == *it) { out.push(crate::vis::inflate(sl.r, 4.0)); }
            }
        }
        Some(out)
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        for t in &self.items { v.s(t); }
        v.r(self.rect).b(self.enabled).u(self.hover.map(|i| i as u64).unwrap_or(7)).u(self.pressed.map(|i| i as u64).unwrap_or(7)).u(self.focus.map(|i| i as u64).unwrap_or(7)).b(self.focused).b(self.kbd).u(self.first as u64);
    }
    fn animating(&self, now: f64) -> bool { self.menu.animating(now) }
    fn hit(&self, x: f32, y: f32) -> bool { self.slots.iter().any(|s| s.r.contains(x, y)) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if self.menu.open {
            // 下拉里按 →：关掉下拉，焦点移到“…”右边的那一级（Breadcrumb.md Keyboard 一节）
            if let Input::Key { vk: 0x27, down: true, .. } = *e {
                self.menu.close(cx.now);
                self.focus = self.slots.get(1).map(|s| s.item);
                self.kbd = true;
                return false;
            }
            if let Input::Key { vk, down: true, .. } = *e {
                if let Hit::Invoked(k) = self.menu.key(vk, cx.now) { if let Some(&i) = self.hidden.get(k) { self.chosen = Some(i); self.changed = true; } }
                return false;
            }
            if matches!(e, Input::Key { .. }) { return false; }
            if let Hit::Invoked(k) = self.menu.input(e, cx.now) { if let Some(&i) = self.hidden.get(k) { self.chosen = Some(i); self.changed = true; } }
            self.pressed = None;
            return false;
        }
        match *e {
            Input::Move(x, y) => { self.hover = self.slot_at(x, y); false }
            Input::Down(x, y, _) => { self.pressed = self.slot_at(x, y); if let Some(p) = self.pressed { self.focus = Some(p); } false }
            Input::Up(x, y) => { let p = self.pressed.take(); if let (Some(a), Some(b)) = (p, self.slot_at(x, y)) { if a == b { self.invoke(a, false, cx); } } false }
            Input::Leave => { self.hover = None; self.pressed = None; false }
            // ← / →：在条目之间移动焦点（BreadcrumbBar 的方向键导航）；Enter / 空格：点击
            Input::Key { vk: 0x25 | 0x27, down: true, .. } => {
                let order: Vec<usize> = self.slots.iter().map(|s| s.item).collect();
                if order.is_empty() { return false; }
                let cur = self.focus.and_then(|f| order.iter().position(|&i| i == f)).unwrap_or(0);
                let nxt = if matches!(e, Input::Key { vk: 0x27, .. }) { (cur + 1).min(order.len() - 1) } else { cur.saturating_sub(1) };
                self.focus = Some(order[nxt]);
                false
            }
            Input::Key { vk: 0x0D | 0x20, down: true, .. } => { if let Some(f) = self.focus.filter(|&f| self.clickable(f)) { self.invoke(f, true, cx); } false }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled && !self.items.is_empty() }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) {
        self.focused = f; self.kbd = kbd;
        if f && self.focus.is_none() { self.focus = self.slots.first().map(|s| s.item); }
        if !f { self.menu.close(now); }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn set_viewport(&mut self, vp: Rect) { self.vp = vp; }
    fn escape(&mut self, now: f64) -> bool { if self.menu.open { self.menu.close(now); true } else { false } }
    fn popup(&self) -> Option<Rect> { if self.menu.open { Some(self.menu.panel) } else { None } }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { self.menu.layer(cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.menu.paint(cv, cx) }
    fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> { self.menu.layer_cap(cx) }
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { 0 }
}

// ── 带完成动画的按钮（WinUI Gallery 的 CopyButton）──────────
/// 样式与动画取自 WinUI Gallery 的 CopyButton（github.com/microsoft/WinUI-Gallery WinUIGallery/Controls/CopyButton.xaml）：
/// - 底色 / 边框 / 文字颜色与 Button 相同（ButtonBackground*、ButtonBorderBrush*、ButtonForeground*；底色 BrushTransition 0.083）；
///   只有图标时 Padding 6、图标字号 16（:33-34），方形 30×30；
/// - 点击后播 CopyToClipboardSuccessAnimation（:52-125）：
///   内容 0.133 s 内缩到 0.273 并淡出（KeySpline 0.13,0 0,1 / 0.33,0 0.67,1），1.167 s 起 0.033 s 线性恢复大小，1.3 s 起 0.133 s 淡入；
///   对勾 E73E 0.133 s 时从 0.385 放大到 1.146（0.39,0 0.63,1，到 0.267 s）再回到 1（0.55,0 0.02,1，到 0.333 s），
///   同时 0.133 → 0.267 s 淡入，1.167 s 起 0.133 s 淡出（1,0 0.98,1）；以内容区中心缩放（RenderTransformOrigin .5,.5）。
/// 有文字时（Gallery 里没有这种）按普通 Button 的 ButtonPadding 11,5,11,6，图标与文字间隔 8，整块内容一起缩放。
/// 性能：只在动画的 1.433 s 里每帧重画这个按钮；内容在动画开始时画进一张小离屏图，之后每帧只缩放贴图。
pub struct FeedbackW {
    pub b: Button, pub glyph: char, pub text: String,
    sh: Option<Shaped>, t0: Option<f64>, manual: bool,
    content: Option<(Canvas, u64)>,
}
const FB_DUR: f64 = 1.433;
impl FeedbackW {
    pub fn new(glyph: char, text: &str) -> FeedbackW { FeedbackW { b: Button::new(""), glyph, text: text.into(), sh: None, t0: None, manual: false, content: None } }
    pub fn playing(&self, now: f64) -> bool { self.t0.map(|t| now - t < FB_DUR).unwrap_or(false) }
    fn pad(&self) -> [f32; 4] { if self.text.is_empty() { [6.0; 4] } else { [11.0, 5.0, 11.0, 6.0] } }
    fn fg(&self, cx: &Ctx) -> u32 {
        let k = if !self.b.enabled { "ButtonForegroundDisabled" } else if self.b.pressed { "ButtonForegroundPressed" } else if self.b.over { "ButtonForegroundPointerOver" } else { "ButtonForeground" };
        col(cx, k, 0xE4000000)
    }
    fn inner(&self) -> Rect { let r = self.b.rect; let p = self.pad(); Rect::new(r.x + 1.0 + p[0], r.y + 1.0 + p[1], (r.w - 2.0 - p[0] - p[2]).max(0.0), (r.h - 2.0 - p[1] - p[3]).max(0.0)) }
    /// 画内容（图标 + 文字），以 inner 为准居中
    fn paint_content(&self, cv: &mut Canvas, cx: &Ctx, inner: Rect, fg: u32) {
        let s = cx.scale;
        let tw = self.sh.as_ref().map(|t| lr_ceil(t.width, s)).unwrap_or(0.0);
        let cw = 16.0 + if self.text.is_empty() { 0.0 } else { 8.0 + tw };
        let x = lr(inner.x + (inner.w - cw) * 0.5, s);
        crate::app::draw::glyph(cv, cx, self.glyph, x, lr(inner.y + (inner.h - 16.0) * 0.5, s), 16.0, fg);
        if let Some(t) = &self.sh {
            let (asc, _, lh) = cx.fonts.line(14.0, 400);
            let ty = lr(inner.y + (inner.h - lr_ceil(lh, s)) * 0.5, s);
            cx.fonts.draw(cv, t, x + 16.0 + 8.0, ty + asc, fg, None);
        }
    }
}
/// 关键帧曲线：在 [t0, t1] 内按 KeySpline 从 a 到 b
fn kf(t: f64, t0: f64, t1: f64, a: f32, b: f32, spline: [f32; 4]) -> f32 {
    let p = (((t - t0) / (t1 - t0)) as f32).clamp(0.0, 1.0);
    a + (b - a) * crate::anim::bezier_ease(spline, p)
}
impl Control for FeedbackW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let p = self.pad();
        if self.text.is_empty() { self.sh = None; return (lr(1.0 + p[0] + 16.0 + p[2] + 1.0, s), lr(1.0 + p[1] + 16.0 + p[3] + 1.0, s)); }
        let sh = cx.fonts.shape(&self.text, 14.0, 400);
        let (_, _, lh) = cx.fonts.line(14.0, 400);
        let cw = 16.0 + 8.0 + lr_ceil(sh.width, s);
        let ch = lr_ceil(lh, s).max(16.0);
        self.sh = Some(sh);
        (lr(1.0 + p[0] + cw + p[2] + 1.0, s), lr(1.0 + p[1] + ch + p[3] + 1.0, s))
    }
    fn rect(&self) -> Rect { self.b.rect }
    fn set_rect(&mut self, r: Rect) { self.b.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        // 底色 / 边框 / 焦点框交给 Button（文字为空，不画内容）
        self.b.paint(cv, cx);
        let s = cx.scale;
        let inner = self.inner();
        let fg = self.fg(cx);
        let now = cx.now;
        let t = match self.t0 { Some(t0) if cx.anim && now - t0 < FB_DUR => now - t0, _ => { self.content = None; self.paint_content(cv, cx, inner, fg); return; } };
        // 内容：缩小、淡出，1.167 s 起恢复（CopyToClipboardTextScaleTransform / ContentPresenter.Opacity）
        let scale = if t < 0.133 { kf(t, 0.0, 0.133, 1.0, 0.273, [0.13, 0.0, 0.0, 1.0]) } else if t < 1.167 { 0.273 } else { kf(t, 1.167, 1.2, 0.273, 1.0, [0.0, 0.0, 1.0, 1.0]) };
        let op = if t < 0.133 { kf(t, 0.0, 0.133, 1.0, 0.0, [0.33, 0.0, 0.67, 1.0]) } else if t < 1.3 { 0.0 } else { kf(t, 1.3, 1.433, 0.0, 1.0, [1.0, 0.0, 1.0, 1.0]) };
        if op > 0.004 {
            let (x0, y0) = ((inner.x * s).floor(), (inner.y * s).floor());
            let (w, h) = (((inner.right() * s).ceil() - x0).max(1.0) as u32, ((inner.bottom() * s).ceil() - y0).max(1.0) as u32);
            let key = { let mut v = V::default(); v.u(fg as u64).f(x0).f(y0).u(w as u64).u(h as u64).s(&self.text).u(self.glyph as u64); v.key() };
            if self.content.as_ref().map(|c| c.1 != key).unwrap_or(true) {
                let mut c = Canvas::new(w, h, s);
                c.off = (x0, y0);
                self.paint_content(&mut c, cx, inner, fg);
                self.content = Some((c, key));
            }
            if let Some((c, _)) = &self.content { cv.composite(c, x0, y0, scale, op); }
        }
        // 对勾（CopySuccessGlyph，E73E）：淡入放大、停留、淡出
        let cop = if t < 0.133 { 0.0 } else if t < 0.267 { kf(t, 0.133, 0.267, 0.0, 1.0, [0.33, 0.0, 0.67, 1.0]) } else if t < 1.167 { 1.0 } else { kf(t, 1.167, 1.3, 1.0, 0.0, [1.0, 0.0, 0.98, 1.0]) };
        if cop > 0.004 {
            let cs = if t < 0.267 { kf(t, 0.133, 0.267, 0.385, 1.146, [0.39, 0.0, 0.63, 1.0]) } else if t < 0.333 { kf(t, 0.267, 0.333, 1.146, 1.0, [0.55, 0.0, 0.02, 1.0]) } else { 1.0 };
            let sz = 16.0 * cs;
            let a = ((((fg >> 24) as f32) * cop).round() as u32) << 24 | (fg & 0x00FF_FFFF);
            crate::app::draw::glyph(cv, cx, '\u{E73E}', inner.x + (inner.w - sz) * 0.5, inner.y + (inner.h - sz) * 0.5, sz, a);
        }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.b.vis(v, cx.now); v.s(&self.text).u(self.glyph as u64); if cx.anim && self.playing(cx.now) { v.anim(true, cx.now); } }
    fn animating(&self, now: f64) -> bool { self.b.animating(now) || self.playing(now) }
    fn pre_frame(&mut self, now: f64) -> bool { if self.t0.map(|t| now - t >= FB_DUR).unwrap_or(false) { self.t0 = None; } false }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        let c = self.b.input(e);
        if c && !self.manual { self.t0 = Some(cx.now); }
        c
    }
    fn focusable(&self) -> bool { self.b.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.b.focused = f; self.b.kbd = kbd; if !f { self.b.input(&Input::Blur); } }
    fn is_enabled(&self) -> bool { self.b.enabled }
    fn set_enabled(&mut self, e: bool) { self.b.enabled = e; }
}

impl<'a> Ui<'a> {
    /// 开关按钮（ToggleButton）：按下保持选中，再按一次取消。选中时是强调色。文字自动翻译
    #[track_caller]
    pub fn toggle_button(&mut self, value: &mut bool, text: &str) -> Resp<'_, 'a, ToggleBtnW> {
        let id = self.next_id();
        let text = crate::i18n::tr(text);
        let (w, ev, _) = self.widget(id, || ToggleBtnW::new(&text, *value));
        if w.b.text != text { w.b.text = text; }
        if ev.changed { *value = w.checked(); } else if w.checked() != *value { w.set_checked(*value); }
        Resp::new(self, id, ev)
    }
    /// 下拉按钮（DropDownButton）：点击打开菜单，`.chosen()` 返回这次构建里选中的菜单项序号。文字与菜单项自动翻译
    /// ```ignore
    /// let items = [MenuItem::new("发送").icon('\u{E724}'), MenuItem::new("回复").accel("Ctrl+R"), MenuItem::separator(), MenuItem::new("删除")];
    /// if let Some(i) = ui.dropdown_button("邮件", &items).chosen() { ... }
    /// ```
    #[track_caller]
    pub fn dropdown_button(&mut self, text: &str, items: &[MenuItem]) -> Resp<'_, 'a, DropDownW> {
        let id = self.next_id();
        let text = crate::i18n::tr(text);
        let (w, ev, _) = self.widget(id, || DropDownW::new(&text));
        if w.b.text != text { w.b.text = text; }
        w.menu.set_items(items);
        w.chosen_now = if ev.changed { w.chosen.take() } else { None };
        Resp::new(self, id, ev)
    }
    /// 拆分按钮（SplitButton）：左边是主按钮（`.clicked()`），右边箭头打开菜单（`.chosen()`）。文字与菜单项自动翻译
    #[track_caller]
    pub fn split_button(&mut self, text: &str, items: &[MenuItem]) -> Resp<'_, 'a, SplitW> {
        let id = self.next_id();
        let text = crate::i18n::tr(text);
        let (w, ev, _) = self.widget(id, || SplitW::new(&text));
        if w.text != text { w.text = text; }
        w.menu.set_items(items);
        w.chosen_now = if ev.changed { w.chosen.take() } else { None };
        Resp::new(self, id, ev)
    }
    /// 带完成动画的按钮（WinUI Gallery 的 CopyButton）：点击后图标缩小淡出、对勾弹出，约 1.4 s 后复原。
    /// `text` 为空时是只有图标的方形按钮（30×30）；有文字时图标在左、文字在右。文字自动翻译。
    /// ```ignore
    /// if ui.feedback_button('\u{E8C8}', "").tooltip("复制").clicked() { copy_to_clipboard(); }
    /// // 操作完成后才播：.manual() 关掉点击时自动播放，完成时再调用 .play()
    /// let r = ui.feedback_button('\u{E896}', "导出").manual(); if s.export_done { r.play(); }
    /// ```
    #[track_caller]
    pub fn feedback_button(&mut self, glyph: char, text: &str) -> Resp<'_, 'a, FeedbackW> {
        let id = self.next_id();
        let text = crate::i18n::tr(text);
        let (w, ev, _) = self.widget(id, || FeedbackW::new(glyph, &text));
        if w.text != text { w.text = text; }
        if w.glyph != glyph { w.glyph = glyph; }
        w.manual = false;
        Resp::new(self, id, ev)
    }
    /// 面包屑（BreadcrumbBar）：各段从左到右，最后一段是当前位置（不可点击）。放不下时前面的段收进开头的“…”下拉。
    /// 宽度默认是内容宽度、最多到可用宽度（`.width()` / `.max_width()` 可限制）。
    /// `.chosen()` 返回这次构建里点击的段序号（含从“…”里选的）。段的文字原样显示（不翻译，适合路径）
    #[track_caller]
    pub fn breadcrumb<S: AsRef<str>>(&mut self, items: &[S]) -> Resp<'_, 'a, BreadcrumbW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, BreadcrumbW::new);
        w.set_items(items);
        w.chosen_now = if ev.changed { w.chosen.take() } else { None };
        Resp::new(self, id, ev)
    }
}
impl<'u, 'a> Resp<'u, 'a, DropDownW> {
    /// 这次构建里选中的菜单项
    pub fn chosen(mut self) -> Option<usize> { self.w().and_then(|w| w.chosen_now) }
}
impl<'u, 'a> Resp<'u, 'a, SplitW> {
    /// 这次构建里从菜单选中的项（主按钮点击用 `.clicked()`）
    pub fn chosen(&mut self) -> Option<usize> { self.w().and_then(|w| w.chosen_now) }
}
impl<'u, 'a> Resp<'u, 'a, FeedbackW> {
    /// 点击时不自动播放（操作完成后用 `.play()` 播）
    pub fn manual(mut self) -> Self { if let Some(w) = self.w() { w.manual = true; } self }
    /// 现在播放完成动画（正在播时不重新开始）。调用一次播一次：不要在每次构建里都调用
    pub fn play(mut self) -> Self { let now = self.ui.cx.now; if let Some(w) = self.w() { if !w.playing(now) { w.t0 = Some(now); } } self }
}
impl<'u, 'a> Resp<'u, 'a, BreadcrumbW> {
    /// 这次构建里点击的段
    pub fn chosen(mut self) -> Option<usize> { self.w().and_then(|w| w.chosen_now) }
}
