//! RatingControl —— controls/dev/RatingControl/RatingControl.xaml（隐式样式 :3；模板 :18-79）、RatingControl_themeresources.xaml + RatingControl.cpp。
//! 排版（StampOutRatingItems :170-272、CalculateActualRatingWidth :963-970）：每一项是 DataTemplate 里的 TextBlock（字号
//!   RatingControlFontSizeForRendering，Margin −8,−8,0,0，RatingControl_themeresources.xaml:44、:48），再由组合缩放表达式缩放
//!   （ApplyScaleExpressionAnimation :371-392：max(−0.0005·s·(中心X − 焦点X)² + s, 0.5)，CenterPoint 16,16）。
//!   本提交里焦点 starsScaleFocalPoint 只被设为 c_noPointerOverMagicNumber（−100，:114、:896、:1167），从未设成指针位置，
//!   所以缩放恒为下限 0.5：星形实际大小 = 渲染字号的一半（ActualRatingFontSize :51-54），项间距 RatingControlItemSpacing。
//!   竖直平移 (ActualHeight − 星形大小) / 2（:235-247）；Height = 渲染字号、Width = 星形总宽 + 说明文字（ResetControlSize :542-546、:937-953）。
//! 前景层（填充星，ItemInfo.Glyph）按值逐项裁剪（UpdateRatingItemsAppearance :282-369）：悬停时值 = ceil(指针比例 × MaxRating)；
//!   前景色由视觉状态 Setter 给出（Set / PointerOverSet / Placeholder / PointerOverPlaceholder / PointerOverUnselected / Disabled，:22-53）；
//!   背景层（空心星，UnsetGlyph）恒为 RatingControlUnselectedForeground。
//! 指针（:836-935）：悬停比例 = (x − 首项偏移) / 星形总宽，首项偏移 = TextBlock 的 Margin（−8；TransformToVisual 不含组合缩放）；
//!   松开时比例 = x / 星形总宽（不减首项偏移，源码如此）→ SetRatingTo(ceil(比例 × MaxRating))；按住拖到左侧外松开可清除（IsClearEnabled）。
//! 键盘（OnKeyDown :972-1052）：Left / Down −1、Right / Up +1、Home 清零、End 到最大。
//! 依赖属性默认值（MaxRating 5、InitialSetValue 1、IsClearEnabled True、Value / PlaceholderValue −1）来自 IDL，不在工具包内，按文档。
#![allow(dead_code)]
use crate::canvas::Canvas;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;
use crate::vis::V;
use super::common::*;

const RS: &StyleDef = &tokens::STYLE_B_RATING;
/// RatingControl.cpp:14-23（框架常量）
const CENTER: f32 = 16.0;
const CAPTION_SPACING: f32 = 12.0;
const NO_VALUE: f64 = -1.0;
/// 缩放表达式的下限（:380 的 max(…, 0.5)）
const SCALE_FLOOR: f32 = 0.5;
/// DataTemplate 里 TextBlock 的 Margin −8,−8,0,0（RatingControl_themeresources.xaml:44、:48）：DataTemplate 不在生成表里，手写
const ITEM_MARGIN: f32 = -8.0;
/// MUX_RatingControlDefaultFontInfo（RatingControl_themeresources.xaml:13）：RatingItemFontInfo 对象生成脚本不支持，
/// 字形取模板 TextBlock 的 Text（:44 UnsetGlyph E734、:48 Glyph E735）
const GLYPH_SET: char = '\u{E735}';
const GLYPH_UNSET: char = '\u{E734}';

#[derive(Clone, Copy, Default)]
struct RMet { s: f32, font_r: f32, scaled: f32, actual: f32, spacing: f32, item_w: f32, net: f32, panel_w: f32, cap_fs: f32, cap_x: f32, cap_w: f32, cap_h: f32, fm: [f32; 4] }

pub struct RatingControl {
    pub caption: String,
    pub max_rating: i32,
    pub value: f64,
    pub placeholder: f64,
    pub initial_set_value: f64,
    pub clear_enabled: bool,
    pub read_only: bool,
    pub enabled: bool,
    pub rect: Rect,
    over: bool,
    pct: f64,
    down: bool,
    focused: bool,
    kbd: bool,
    /// SetRatingTo 触发了 ValueChanged（值未变也会触发，:610-611）
    fired: bool,
    cap: Option<Shaped>,
    met: RMet,
}

impl RatingControl {
    pub fn new() -> RatingControl {
        RatingControl {
            caption: String::new(), max_rating: 5, value: NO_VALUE, placeholder: NO_VALUE, initial_set_value: 1.0,
            clear_enabled: true, read_only: false, enabled: true, rect: Rect::default(),
            over: false, pct: 0.0, down: false, focused: false, kbd: false, fired: false, cap: None, met: RMet::default(),
        }
    }
    /// Value：CoerceValueBetweenMinAndMax（:121-137）
    pub fn set_value(&mut self, v: f64) {
        let mx = self.max_rating as f64;
        self.value = if v < 0.0 { NO_VALUE } else if v <= 1.0 { 1.0 } else if v > mx { mx } else { v };
    }
    /// PlaceholderValue：CoercePlaceholderValueBetweenMinAndMax（:139-160）
    pub fn set_placeholder(&mut self, v: f64) {
        let mx = self.max_rating.max(1) as f64;
        self.placeholder = if v < 0.0 { NO_VALUE } else if v > mx { mx } else { v };
    }
    fn actual_w(&self) -> f32 {
        let m = self.met;
        let n = self.max_rating.max(0) as f32;
        n * m.actual + (n - 1.0).max(0.0) * m.spacing
    }
    /// 背景 StackPanel 的命中区（Background=Transparent，TranslateY 后；CaptionStackPanel 的 −20 边距与内层 20 边距相抵，:55-56）
    fn panel(&self) -> Rect {
        let m = self.met;
        let yt = (self.rect.h - m.actual) * 0.5;
        Rect::new(self.rect.x, self.rect.y + yt, m.panel_w, self.rect.h)
    }
    /// 第 i 项缩放后的左上角：槽位 x + Margin，再绕 CenterPoint 缩放
    fn star_origin(&self, i: i32) -> (f32, f32) {
        let m = self.met;
        let k = SCALE_FLOOR;
        let x_slot = self.rect.x + i as f32 * (m.item_w + m.net);
        let yt = (self.rect.h - m.actual) * 0.5;
        (x_slot + ITEM_MARGIN + CENTER * (1.0 - k), self.rect.y + yt + ITEM_MARGIN + CENTER * (1.0 - k))
    }
    /// UpdateRatingItemsAppearance（:282-342）：(视觉状态, 显示值)
    fn appearance(&self) -> (&'static str, f64) {
        let mut st = "";
        let mut v = 0.0;
        if self.over {
            v = (self.pct * self.max_rating as f64).ceil();
            st = if self.value == NO_VALUE {
                if self.placeholder == NO_VALUE { "PointerOverPlaceholder" } else { "PointerOverUnselected" }
            } else { "PointerOverSet" };
        } else if self.value > NO_VALUE {
            v = self.value;
            st = "Set";
        } else if self.placeholder > NO_VALUE {
            v = self.placeholder;
            st = "Placeholder";
        }
        if !self.enabled { st = "Disabled"; }
        (st, v)
    }
    /// ChangeRatingBy（:548-581）
    fn change_rating_by(&mut self, change: f64, mouse: bool) {
        if change == 0.0 { return; }
        let rv = if self.value != NO_VALUE {
            if self.value.trunc() != self.value {
                if change == -1.0 { self.value.trunc() } else { self.value.trunc() + change }
            } else {
                self.value + change
            }
        } else {
            self.initial_set_value
        };
        self.set_rating_to(rv, mouse);
    }
    /// SetRatingTo（:583-617）
    fn set_rating_to(&mut self, new_rating: f64, mouse: bool) {
        let old = self.value;
        let mx = self.max_rating as f64;
        let rv = new_rating.min(mx).max(0.0);
        if old > NO_VALUE || rv != 0.0 {
            if !self.clear_enabled && rv <= 0.0 {
                self.set_value(1.0);
            } else if rv == old && self.clear_enabled && (rv != mx || mouse) {
                self.set_value(NO_VALUE);
            } else if rv > 0.0 {
                self.set_value(rv);
            } else {
                self.set_value(NO_VALUE);
            }
            self.fired = true;
        }
    }
    fn measure_impl(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let font_r = num_k(cx, "RatingControlFontSizeForRendering");
        let spacing = num_k(cx, "RatingControlItemSpacing");
        // m_scaledFontSizeForRendering = 以渲染字号测量 Set 字形 TextBlock 的期望宽（:189-198）
        let scaled = glyph_size(cx, GLYPH_SET, font_r).0;
        let actual = scaled / 2.0;
        let n = self.max_rating.max(0) as f32;
        let item_w = scaled + ITEM_MARGIN;
        let default_spacing = item_w - actual;
        let net = spacing - default_spacing;
        let panel_w = if n > 0.0 { n * item_w + (n - 1.0).max(0.0) * net } else { 0.0 };
        let cap_fs = cx.res.v_num(ev(cx, RS, attr(RS, "Caption", "FontSize"))).unwrap_or(0.0);
        let has_cap = !self.caption.is_empty();
        let sh = cx.fonts.shape(&self.caption, cap_fs, 400);
        let cap_w = if has_cap { lr_ceil(sh.width, s) } else { 0.0 };
        // Caption.Margin.Left = c_captionSpacing − defaultItemSpacing（:255-262）
        let cap_x = panel_w + (CAPTION_SPACING - default_spacing);
        // TextLineBounds=Tight（:61）：行框 = 大写字母高度（OS/2 sCapHeight）
        let fi = cx.fonts.primary(400);
        let ff = &cx.fonts.faces[fi];
        let cap_h = ff.face.capital_height().map(|v| v as f32 * cap_fs / ff.upem).unwrap_or(0.0);
        self.cap = if has_cap { Some(sh) } else { None };
        let fm = thick_v(cx, sp(cx, RS, "FocusVisualMargin"));
        self.met = RMet { s, font_r, scaled, actual, spacing, item_w, net, panel_w, cap_fs, cap_x, cap_w, cap_h, fm };
        let total = self.actual_w() + if has_cap { CAPTION_SPACING + cap_w } else { 0.0 };
        let min_h = cx.res.v_num(sp(cx, RS, "MinHeight")).unwrap_or(0.0);
        (lr(total, s), lr(font_r.max(min_h), s))
    }
    fn paint_impl(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let m = self.met;
        let k = SCALE_FLOOR;
        let gs = m.scaled * k;
        let (st, v) = self.appearance();
        // 背景层：BackgroundGlyphDefaultTemplate 的 Foreground（RatingControl_themeresources.xaml:44）
        let unset = color_k(cx, "RatingControlUnselectedForeground");
        // 前景层：ForegroundContentPresenter.Foreground（状态 Setter）；无状态时继承控件 Foreground
        let fg = match find_state_setter(RS, st, "ForegroundContentPresenter.Foreground") {
            Some(e) => color_v(cx, ev(cx, RS, Some(e))),
            None => color_v(cx, sp(cx, RS, "Foreground")),
        };
        let n = self.max_rating.max(0);
        for i in 0..n {
            let (ox, oy) = self.star_origin(i);
            glyph_at(cv, cx, GLYPH_UNSET, ox, oy, gs, unset, None);
        }
        for i in 0..n {
            let fi = i as f64;
            let frac = if fi + 1.0 > v { if fi < v { v - v.floor() } else { 0.0 } } else { 1.0 };
            if frac <= 0.0 { continue; }
            let (ox, oy) = self.star_origin(i);
            // UIElement.Clip（本地坐标 0,0,宽,渲染字号）随组合缩放变换
            let clip = Rect::new(ox, oy, m.scaled * frac as f32 * k, m.scaled * k);
            glyph_at(cv, cx, GLYPH_SET, ox, oy, gs, fg, Some(clip));
        }
        if let Some(sh) = &self.cap {
            // Caption：Foreground = TemplateBinding Foreground；在 CaptionStackPanel 里竖直居中（:61）
            let cc = color_v(cx, ev(cx, RS, attr(RS, "Caption", "Foreground")));
            let x = lr(self.rect.x + m.cap_x, s);
            let h_t = lr_ceil(m.cap_h, s);
            let top = lr(self.rect.y + self.rect.h * 0.5 - h_t * 0.5, s);
            cx.fonts.draw(cv, sh, x, top + m.cap_h, cc, None);
        }
        if self.focused && self.kbd && cx.res.v_bool(sp(cx, RS, "UseSystemFocusVisuals")).unwrap_or(false) {
            paint_focus(cv, cx, self.rect, m.fm, [0.0; 4]);
        }
    }
    fn input_impl(&mut self, e: &Input) -> bool {
        if !self.enabled { return false; }
        self.fired = false;
        let old = self.value;
        let panel = self.panel();
        let aw = self.actual_w() as f64;
        match e {
            Input::Move(x, y) => {
                let (x, y) = (*x, *y);
                if self.read_only { return false; }
                self.over = panel.contains(x, y);
                if (self.over || self.down) && aw > 0.0 { self.pct = (x - self.rect.x - ITEM_MARGIN) as f64 / aw; }
            }
            Input::Down(x, y, _) => {
                let (x, y) = (*x, *y);
                if !self.read_only && panel.contains(x, y) { self.down = true; }
            }
            Input::Up(x, _) => {
                let x = *x;
                if self.down && !self.read_only && aw > 0.0 {
                    let p = (x - self.rect.x) as f64 / aw;
                    self.set_rating_to((p * self.max_rating as f64).ceil(), true);
                }
                self.down = false;
            }
            Input::Leave => { self.over = false; }
            Input::Blur => { self.down = false; self.over = false; }
            Input::Key { vk, down: true, .. } => {
                if self.read_only || !self.focused { return false; }
                match *vk {
                    0x25 | 0x28 => self.change_rating_by(-1.0, false),
                    0x27 | 0x26 => self.change_rating_by(1.0, false),
                    0x24 => self.set_rating_to(0.0, false),
                    0x23 => { let mx = self.max_rating as f64; self.set_rating_to(mx, false) }
                    _ => {}
                }
            }
            _ => {}
        }
        self.fired || self.value != old
    }
}

impl crate::ext::Control for RatingControl {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_impl(cx) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.paint_impl(cv, cx) }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        let (st, val) = self.appearance();
        v.r(self.rect).s(&self.caption).u(self.max_rating as u64).t(self.value).t(self.placeholder).b(self.enabled).b(self.read_only)
            .s(st).t(val).b(self.focused).b(self.kbd);
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool { self.input_impl(e) }
    /// 只有背景 StackPanel 可命中（LayoutRoot Background 为空，Caption IsHitTestVisible=False）
    fn hit(&self, x: f32, y: f32) -> bool { self.panel().contains(x, y) }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.focused = f;
        self.kbd = f && kbd;
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
        if !e { self.over = false; self.down = false; }
    }
    /// 焦点框按 FocusVisualMargin（−8,−7,−8,0）外扩，再留 1 DIP
    fn bounds(&self) -> Rect {
        let m = self.met;
        let dx = (-m.fm[0]).max(-m.fm[2]).max(3.0) + 1.0;
        let dy = (-m.fm[1]).max(-m.fm[3]).max(3.0) + 1.0;
        inflate_xy(self.rect, dx, dy)
    }
}

/// 状态图（ext_b::controls_matrix）；说明文字取自 RatingControlPage.xaml:17（Caption "312 ratings"）
pub fn matrix(_cx: &Ctx, shots: &mut Vec<super::Shot>) {
    for st in ["unset", "set", "placeholder", "pointerover", "disabled", "focused"] {
        let mut r = RatingControl::new();
        r.caption = "312 ratings".into();
        match st {
            "set" => r.set_value(3.0),
            "placeholder" => r.set_placeholder(2.5),
            "pointerover" => { r.set_value(2.0); r.over = true; r.pct = 0.7; }
            "disabled" => { r.set_value(3.0); r.enabled = false; }
            "focused" => { r.set_value(3.0); r.focused = true; r.kbd = true; }
            _ => {}
        }
        shots.push(super::Shot { name: format!("ratingcontrol_{st}"), ctl: Box::new(r) });
    }
}
