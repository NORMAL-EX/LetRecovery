//! RadioButton 与 RadioButtons（v16 起本对话兼任主线后加入；未编译、未校验）。数值一律取自生成表：
//! 样式 tokens::STYLE_B_RADIOBUTTON（DefaultRadioButtonStyle，controls/dev/CommonStyles/RadioButton_themeresources.xaml:183-389）
//! 与资源表（RadioButton* / RadioButtons* 键）。
//!
//! - RadioButton：单击 / 空格选中，OnToggle 只把 IsChecked 置 true（RadioButton_Partial.cpp:194-202）；同页同组互斥由场景
//!   完成（ext::Control::group，:379-480）；方向键在同组内移焦点、首尾循环、不改选中（:562-596 → Request::FocusInGroup）。
//!   视觉状态：ChangeVisualState 先公共组（Disabled > Pressed > PointerOver > Normal）后选中组（:695-753）。
//!   两组都写的属性（CheckGlyph.Stroke、PressedCheckGlyph.Opacity）按“后开始的故事板生效”取值——见 RadioVisual::seq。
//! - RadioButtons：DefaultRadioButtonsStyle（controls/dev/RadioButtons/RadioButtons.xaml:4-30）：Header（:21，Margin
//!   RadioButtonsTopHeaderMargin、Foreground RadioButtonsHeaderForeground / Disabled 态 :16）+ ItemsRepeater（:22-26，
//!   ColumnMajorUniformToLargestGridLayout：列优先、每格取最大项尺寸，ColumnSpacing / RowSpacing 资源，MaxColumns）。
//!   RadioButtons.cpp 与该布局的源码不在工具包里：列数算法（列数 = min(MaxColumns, 项数)，行数 = ⌈项数/列数⌉，再按行数收紧列数）、
//!   方向键（上下 = 前后一项，左右 = 前后一列，不循环，选中跟随焦点）、Tab 焦点落在选中项上——均为推断，未验证。
#![allow(dead_code)]
use super::common::*;
use super::Shot;
use crate::canvas::Canvas;
use crate::ext::{Control, Request};
use crate::gen::tokens;
use crate::geom::Rect;
use crate::res::*;
use crate::ui::*;
use crate::vis::V;
use tiny_skia::{FillRule, PathBuilder};

const RB: &StyleDef = &tokens::STYLE_B_RADIOBUTTON;
/// 模板里未命名的元素（生成表没有，手抄）：左列 ColumnDefinition Width="20"（:367）；放圆形的 Grid Height="32"、VerticalAlignment="Top"（:370）
const COL_W: f32 = 20.0;
const ROW_H: f32 = 32.0;
/// Shape.StrokeThickness 的默认值 1（CheckGlyph 未设 StrokeThickness，:374）
const SHAPE_STROKE: f32 = 1.0;

/// 公共状态组（CommonStates，:203）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Common { Normal, PointerOver, Pressed, Disabled }
impl Common {
    pub fn name(self) -> &'static str {
        match self { Common::Normal => "Normal", Common::PointerOver => "PointerOver", Common::Pressed => "Pressed", Common::Disabled => "Disabled" }
    }
}

/// 某状态下某元素属性的取值：该状态的动画首帧值（DiscreteObjectKeyFrame / DoubleAnimation To）；没有该动画返回 None
fn state_val(state: &str, el: &str, prop: &str) -> Option<&'static str> {
    find_anim(RB, state, el, prop).and_then(|a| a.frames.first()).map(|f| f.value)
}
/// 模板里命名元素的属性值
fn base_val(el: &str, prop: &str) -> Option<&'static str> { attr(RB, el, prop) }
fn brush_of(cx: &Ctx, e: Option<&'static str>) -> Option<Brush> { brush_v(cx, ev(cx, RB, e)) }
fn num_of(cx: &Ctx, e: Option<&'static str>) -> f32 { cx.res.v_num(ev(cx, RB, e)).unwrap_or(0.0) }
fn font_size(cx: &Ctx) -> f32 { cx.res.v_num(sp(cx, RB, "FontSize")).unwrap_or(0.0) }

/// 按状态切换 Width / Height 关键帧（两者动画相同，只算 Width）。该状态没有尺寸动画 → 故事板停止，属性回到模板值（无 VisualTransition，立即）。
/// 起点为切换时刻的当前值（交接）；未初始化（NaN）时先置为模板值。
fn go_state(cx: &Ctx, kf: &mut Kf, base: f32, state: &str, el: &str, now: f64, anim: bool) {
    if kf.at(now).is_nan() { *kf = Kf::fixed(base); }
    match find_anim(RB, state, el, "Width").and_then(|a| a.frames.last()) {
        Some(f) => {
            let to = cx.res.v_num(ev(cx, RB, Some(f.value))).unwrap_or(base);
            kf.go(to, time_of(cx, f.key_time), spline_of(cx, f.key_spline), now, anim);
        }
        None => *kf = Kf::fixed(base),
    }
}

/// Ellipse（Shape，Stretch=Fill）：几何 = 布局矩形内缩 StrokeThickness/2 的内切椭圆；Fill 填几何，Stroke 以几何为中线、宽 StrokeThickness
///（即占据外缘向内 t 的环）。
fn shape_ellipse(cv: &mut Canvas, r: Rect, fill: Option<&Brush>, stroke: Option<&Brush>, t: f32) {
    let h = t * 0.5;
    if let Some(f) = fill { fill_ellipse(cv, Rect::new(r.x + h, r.y + h, r.w - t, r.h - t), f); }
    if let Some(sb) = stroke {
        if t > 0.0 && r.w > 2.0 * t && r.h > 2.0 * t {
            let mut pb = PathBuilder::new();
            if let Some(o) = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h) { pb.push_oval(o); }
            if let Some(i) = tiny_skia::Rect::from_xywh(r.x + t, r.y + t, r.w - 2.0 * t, r.h - 2.0 * t) { pb.push_oval(i); }
            if let Some(p) = pb.finish() { cv.fill_path(&p, sb, r, FillRule::EvenOdd); }
        }
    }
}

// ───────────────────────────── 单项外观 ─────────────────────────────

/// 一个单选按钮的外观与视觉状态（RadioButton 与 RadioButtons 的每一项共用）
pub struct RadioVisual {
    pub text: String,
    checked: bool,
    common: Common,
    /// 两个状态组最近一次切换的先后序号：两组都写的属性以序号大（后开始）的为准。初始 = 先公共组、后选中组（ChangeVisualState 顺序）
    common_seq: u64,
    check_seq: u64,
    seq: u64,
    /// CheckGlyph / PressedCheckGlyph 的 Width = Height（NaN = 模板值）
    glyph: Kf,
    pglyph: Kf,
}
impl RadioVisual {
    pub fn new(text: &str, checked: bool) -> RadioVisual {
        RadioVisual { text: text.to_string(), checked, common: Common::Normal, common_seq: 1, check_seq: 2, seq: 2, glyph: Kf::fixed(f32::NAN), pglyph: Kf::fixed(f32::NAN) }
    }
    /// 切换视觉状态（先公共组、后选中组，RadioButton_Partial.cpp:719-753）
    pub fn set_state(&mut self, cx: &Ctx, common: Common, checked: bool, now: f64, anim: bool) {
        if common != self.common {
            self.common = common;
            self.seq += 1;
            self.common_seq = self.seq;
            // CheckGlyph：PointerOver 14（:255-260）/ Pressed 10（:292-297）/ Disabled 14（:338-343）；Normal 无动画 → RadioButtonCheckGlyphSize
            let gb = num_of(cx, base_val("CheckGlyph", "Width"));
            go_state(cx, &mut self.glyph, gb, common.name(), "CheckGlyph", now, anim);
            // PressedCheckGlyph：Pressed 4 → 10（:301-306）；其它状态回到模板值 4（:376）
            let pb = num_of(cx, base_val("PressedCheckGlyph", "Width"));
            go_state(cx, &mut self.pglyph, pb, common.name(), "PressedCheckGlyph", now, anim);
        }
        if checked != self.checked {
            self.checked = checked;
            self.seq += 1;
            self.check_seq = self.seq;
        }
    }
    pub fn animating(&self, now: f64) -> bool { self.glyph.active(now) || self.pglyph.active(now) }
    fn glyph_size(&self, cx: &Ctx, now: f64) -> f32 { let v = self.glyph.at(now); if v.is_nan() { num_of(cx, base_val("CheckGlyph", "Width")) } else { v } }
    fn pglyph_size(&self, cx: &Ctx, now: f64) -> f32 { let v = self.pglyph.at(now); if v.is_nan() { num_of(cx, base_val("PressedCheckGlyph", "Width")) } else { v } }
    pub fn vis(&self, v: &mut V) {
        v.s(&self.text).b(self.checked).u(self.common as u64).u(self.common_seq).u(self.check_seq);
    }
    /// 期望尺寸：MinWidth（:194）；左列 20 + 内容（Margin = Padding 8,6,0,0，:187）；高 = max(32, Padding 上 + 行高 + Padding 下)
    pub fn measure(&self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let fs = font_size(cx);
        let pad = thick_v(cx, sp(cx, RB, "Padding"));
        let tw = cx.fonts.shape(&self.text, fs, 400).width;
        let (_, _, lh) = cx.fonts.line(fs, 400);
        let min_w = cx.res.v_num(sp(cx, RB, "MinWidth")).unwrap_or(0.0);
        let w = (COL_W + pad[0] + tw + pad[2]).max(min_w);
        let h = (pad[1] + lh + pad[3]).max(ROW_H);
        (lr_ceil(w, s), lr_ceil(h, s))
    }
    /// 按当前视觉状态绘制到 r（控件矩形）
    pub fn paint(&self, cv: &mut Canvas, cx: &Ctx, r: Rect, now: f64) {
        let s = cx.scale;
        let st = self.common.name();
        // RootGrid：Background / BorderBrush 各态都是 ControlFillColorTransparentBrush（BorderThickness 未设 = 0，边框不画）
        if let Some(b) = brush_of(cx, state_val(st, "RootGrid", "Background").or(setter(RB, "Background"))) { fill_rect_b(cv, r, &b); }
        // 圆形：左列 20 宽、32 高的 Grid 顶对齐，椭圆在其中居中（UseLayoutRounding=False：不取整）
        let ow = num_of(cx, base_val("OuterEllipse", "Width"));
        let oh = num_of(cx, base_val("OuterEllipse", "Height"));
        let c = Rect::new(r.x + (COL_W - ow) * 0.5, r.y + (ROW_H - oh) * 0.5, ow, oh);
        let (ccx, ccy) = (c.x + c.w * 0.5, c.y + c.h * 0.5);
        let sw = num_of(cx, base_val("OuterEllipse", "StrokeThickness"));
        if self.checked {
            // Checked：OuterEllipse.Opacity 0、CheckOuterEllipse.Opacity 1、CheckGlyph.Opacity 1（:350-352）
            let fill = brush_of(cx, state_val(st, "CheckOuterEllipse", "Fill").or(base_val("CheckOuterEllipse", "Fill")));
            let stroke = brush_of(cx, state_val(st, "CheckOuterEllipse", "Stroke").or(base_val("CheckOuterEllipse", "Stroke")));
            shape_ellipse(cv, c, fill.as_ref(), stroke.as_ref(), sw);
            let g = self.glyph_size(cx, now);
            let gr = Rect::new(ccx - g * 0.5, ccy - g * 0.5, g, g);
            let fill = brush_of(cx, state_val(st, "CheckGlyph", "Fill").or(base_val("CheckGlyph", "Fill")));
            // Stroke：公共组每个状态都写（:221 等），选中组 Checked 写 RadioButtonCheckGlyphStrokeChecked（:354-356）——后开始的为准
            let se = if self.check_seq > self.common_seq { state_val("Checked", "CheckGlyph", "Stroke") } else { state_val(st, "CheckGlyph", "Stroke") };
            let stroke = brush_of(cx, se.or(base_val("CheckGlyph", "Stroke")));
            shape_ellipse(cv, gr, fill.as_ref(), stroke.as_ref(), SHAPE_STROKE);
        } else {
            let fill = brush_of(cx, state_val(st, "OuterEllipse", "Fill").or(base_val("OuterEllipse", "Fill")));
            let stroke = brush_of(cx, state_val(st, "OuterEllipse", "Stroke").or(base_val("OuterEllipse", "Stroke")));
            shape_ellipse(cv, c, fill.as_ref(), stroke.as_ref(), sw);
        }
        // PressedCheckGlyph：Pressed 置 Opacity 1（:298-300），Checked 置 0（:353）——同样后开始的为准；在 CheckGlyph 之上（:376）
        if self.common == Common::Pressed && (!self.checked || self.common_seq > self.check_seq) {
            let g = self.pglyph_size(cx, now);
            let gr = Rect::new(ccx - g * 0.5, ccy - g * 0.5, g, g);
            // Background：Checked 时为 RadioButtonCheckGlyphFillPressed（:357-359），否则模板值 RadioButtonCheckGlyphFill
            let be = if self.checked { state_val("Checked", "PressedCheckGlyph", "Background") } else { None };
            if let Some(b) = brush_of(cx, be.or(base_val("PressedCheckGlyph", "Background"))) {
                // CornerRadius 6 不小于半边长（尺寸 4 → 10）：即圆；BorderThickness 未设 = 0，BorderBrush 不画
                let cr = num_of(cx, base_val("PressedCheckGlyph", "CornerRadius")).min(g * 0.5);
                fill_rrect(cv, gr, cr, &b);
            }
        }
        // 内容：第 2 列，Margin = Padding，左上对齐（HorizontalContentAlignment Left / VerticalContentAlignment Top，:190-191）
        let fs = font_size(cx);
        let pad = thick_v(cx, sp(cx, RB, "Padding"));
        let fg = color_v(cx, ev(cx, RB, state_val(st, "ContentPresenter", "Foreground").or(setter(RB, "Foreground"))));
        let (asc, _, _) = cx.fonts.line(fs, 400);
        let sh = cx.fonts.shape(&self.text, fs, 400);
        cx.fonts.draw(cv, &sh, lr(r.x + COL_W + pad[0], s), lr(r.y + pad[1], s) + asc, fg, None);
    }
}

/// 系统焦点框（UseSystemFocusVisuals，FocusVisualMargin −7,−3,−7,−3，CornerRadius ControlCornerRadius：:195-197）
fn paint_radio_focus(cv: &mut Canvas, cx: &Ctx, r: Rect) {
    if cx.res.v_bool(sp(cx, RB, "UseSystemFocusVisuals")).unwrap_or(false) {
        paint_focus(cv, cx, r, thick_v(cx, sp(cx, RB, "FocusVisualMargin")), corner_v(cx, sp(cx, RB, "CornerRadius")));
    }
}

// ───────────────────────────── RadioButton ─────────────────────────────

pub struct RadioButton {
    look: RadioVisual,
    /// GroupName（同页同组互斥、方向键移焦点的范围）
    pub group: String,
    pub checked: bool,
    pub enabled: bool,
    rect: Rect,
    over: bool,
    pressed: bool,
    space: bool,
    focused: bool,
    kbd: bool,
    req: Option<Request>,
}
impl RadioButton {
    pub fn new(text: &str, group: &str, checked: bool) -> RadioButton {
        RadioButton { look: RadioVisual::new(text, checked), group: group.to_string(), checked, enabled: true, rect: Rect::default(), over: false, pressed: false, space: false, focused: false, kbd: false, req: None }
    }
    /// 公共状态（ButtonBase：按住且指针在上 / 空格按住 = Pressed）
    fn target(&self) -> Common {
        if !self.enabled { Common::Disabled } else if self.space || (self.pressed && self.over) { Common::Pressed } else if self.over { Common::PointerOver } else { Common::Normal }
    }
    /// 状态图用：直接置于某公共状态（focused = 键盘焦点）
    pub fn force(&mut self, c: Common, focused: bool) {
        match c {
            Common::Normal => {}
            Common::PointerOver => self.over = true,
            Common::Pressed => { self.over = true; self.pressed = true; }
            Common::Disabled => self.enabled = false,
        }
        self.focused = focused;
        self.kbd = focused;
    }
    /// OnClick → OnToggle：只置 IsChecked = true（:194-202）；已选中时不变（不触发 Checked，返回 false）
    fn click(&mut self) -> bool { let changed = !self.checked; self.checked = true; changed }
}
impl Control for RadioButton {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.look.measure(cx) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let c = self.target();
        self.look.set_state(cx, c, self.checked, cx.now, cx.anim);
        self.look.paint(cv, cx, self.rect, cx.now);
        if self.focused && self.kbd { paint_radio_focus(cv, cx, self.rect); }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).b(self.enabled).b(self.checked).b(self.focused).b(self.kbd).u(self.target() as u64).s(&self.group);
        self.look.vis(v);
        v.anim(self.animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool { self.look.animating(now) || self.look.common != self.target() || self.look.checked != self.checked }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        if !self.enabled { return false; }
        match e {
            Input::Move(x, y) => { self.over = self.rect.contains(*x, *y); false }
            Input::Leave => { self.over = false; false }
            Input::Down(x, y, _) => {
                if self.rect.contains(*x, *y) { self.over = true; self.pressed = true; }
                false
            }
            Input::Up(x, y) => {
                let was = self.pressed;
                self.pressed = false;
                self.over = self.rect.contains(*x, *y);
                if was && self.over { self.click() } else { false }
            }
            Input::Key { vk: 0x20, down: true, .. } => { self.space = true; false }
            Input::Key { vk: 0x20, down: false, .. } => { if std::mem::take(&mut self.space) { self.click() } else { false } }
            // 方向键：Down / Right 下一个，Up / Left 上一个（:584-592）
            Input::Key { vk, down: true, .. } if (0x25..=0x28).contains(vk) => {
                self.req = Some(Request::FocusInGroup { forward: *vk == 0x27 || *vk == 0x28 });
                false
            }
            Input::Blur => { self.pressed = false; self.space = false; false }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.focused = f;
        self.kbd = kbd;
        if !f { self.space = false; }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
        if !e { self.over = false; self.pressed = false; self.space = false; }
    }
    /// 焦点框按 FocusVisualMargin 外扩（横 7、竖 3），再留 1 DIP
    fn bounds(&self) -> Rect { inflate_xy(self.rect, 8.0, 4.0) }
    fn group(&self) -> Option<&str> { Some(&self.group) }
    fn checked(&self) -> Option<bool> { Some(self.checked) }
    fn set_checked(&mut self, c: bool, _now: f64) { self.checked = c; }
    fn take_request(&mut self) -> Option<Request> { self.req.take() }
}

// ───────────────────────────── RadioButtons ─────────────────────────────

pub struct RadioButtons {
    pub header: Option<String>,
    pub items: Vec<RadioVisual>,
    pub selected: Option<usize>,
    pub max_columns: usize,
    pub enabled: bool,
    rect: Rect,
    /// 排版结果：每项期望尺寸、统一格子尺寸（取最大项）、行数、行列间距、标题高
    sizes: Vec<(f32, f32)>,
    cell: (f32, f32),
    rows: usize,
    gap: (f32, f32),
    header_h: f32,
    hover: Option<usize>,
    pressed: Option<usize>,
    space: bool,
    focused: bool,
    kbd: bool,
    /// 键盘焦点所在项
    cur: usize,
}
impl RadioButtons {
    pub fn new(header: Option<&str>, items: &[&str], selected: Option<usize>) -> RadioButtons {
        RadioButtons {
            header: header.map(|h| h.to_string()),
            items: items.iter().enumerate().map(|(i, t)| RadioVisual::new(t, selected == Some(i))).collect(),
            selected, max_columns: 1, enabled: true, rect: Rect::default(), sizes: Vec::new(), cell: (0.0, 0.0), rows: 1, gap: (0.0, 0.0),
            header_h: 0.0, hover: None, pressed: None, space: false, focused: false, kbd: false, cur: selected.unwrap_or(0),
        }
    }
    pub fn selected_item(&self) -> Option<&str> { self.selected.and_then(|i| self.items.get(i)).map(|v| v.text.as_str()) }
    /// (列数, 行数)（推断，见文件头）
    fn grid(&self) -> (usize, usize) {
        let n = self.items.len().max(1);
        let c = self.max_columns.clamp(1, n);
        let rows = (n + c - 1) / c;
        ((n + rows - 1) / rows, rows)
    }
    /// 第 i 项的矩形：列优先放进统一格子，格内左对齐、竖直居中（RadioButton 的 HorizontalAlignment Left / VerticalAlignment Center，:188-189）
    fn item_rect(&self, i: usize) -> Rect {
        let rows = self.rows.max(1);
        let (col, row) = (i / rows, i % rows);
        let (w, h) = self.sizes.get(i).copied().unwrap_or(self.cell);
        let x = self.rect.x + col as f32 * (self.cell.0 + self.gap.0);
        let y = self.rect.y + self.header_h + row as f32 * (self.cell.1 + self.gap.1) + (self.cell.1 - h) * 0.5;
        Rect::new(x, y, w, h)
    }
    fn item_at(&self, x: f32, y: f32) -> Option<usize> { (0..self.items.len()).find(|&i| self.item_rect(i).contains(x, y)) }
    fn item_common(&self, i: usize) -> Common {
        if !self.enabled { Common::Disabled }
        else if (self.pressed == Some(i) && self.hover == Some(i)) || (self.space && self.focused && self.cur == i) { Common::Pressed }
        else if self.hover == Some(i) { Common::PointerOver }
        else { Common::Normal }
    }
    fn select(&mut self, i: usize) -> bool {
        if i >= self.items.len() || self.selected == Some(i) { return false; }
        self.selected = Some(i);
        true
    }
    pub fn force_hover(&mut self, i: Option<usize>) { self.hover = i; }
}
impl Control for RadioButtons {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        // 标题：HeaderContentPresenter 未设字号，继承 Control.FontSize（ControlContentThemeFontSize）
        let fs = num_k(cx, "ControlContentThemeFontSize");
        let (_, _, lh) = cx.fonts.line(fs, 400);
        let hm = thick_k(cx, "RadioButtonsTopHeaderMargin");
        let hw = self.header.as_ref().map(|h| hm[0] + cx.fonts.shape(h, fs, 400).width + hm[2]).unwrap_or(0.0);
        self.header_h = if self.header.is_some() { lr_ceil(hm[1] + lh + hm[3], s) } else { 0.0 };
        self.sizes = self.items.iter().map(|it| it.measure(cx)).collect();
        self.cell = self.sizes.iter().fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        self.gap = (num_k(cx, "RadioButtonsColumnSpacing"), num_k(cx, "RadioButtonsRowSpacing"));
        let (cols, rows) = self.grid();
        self.rows = rows;
        let gw = cols as f32 * self.cell.0 + cols.saturating_sub(1) as f32 * self.gap.0;
        let gh = rows as f32 * self.cell.1 + rows.saturating_sub(1) as f32 * self.gap.1;
        (lr_ceil(gw.max(hw), s), lr_ceil(self.header_h + gh, s))
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        for i in 0..self.items.len() {
            let c = self.item_common(i);
            let k = self.selected == Some(i);
            self.items[i].set_state(cx, c, k, cx.now, cx.anim);
        }
        if let Some(h) = &self.header {
            let fs = num_k(cx, "ControlContentThemeFontSize");
            let hm = thick_k(cx, "RadioButtonsTopHeaderMargin");
            let (asc, _, _) = cx.fonts.line(fs, 400);
            let key = if self.enabled { "RadioButtonsHeaderForeground" } else { "RadioButtonsHeaderForegroundDisabled" };
            let sh = cx.fonts.shape(h, fs, 400);
            cx.fonts.draw(cv, &sh, lr(self.rect.x + hm[0], s), lr(self.rect.y + hm[1], s) + asc, color_k(cx, key), None);
        }
        for i in 0..self.items.len() {
            let r = self.item_rect(i);
            self.items[i].paint(cv, cx, r, cx.now);
        }
        if self.focused && self.kbd && !self.items.is_empty() {
            let r = self.item_rect(self.cur.min(self.items.len() - 1));
            paint_radio_focus(cv, cx, r);
        }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        let o = |x: Option<usize>| x.map(|k| k as u64 + 1).unwrap_or(0);
        v.r(self.rect).b(self.enabled).b(self.focused).b(self.kbd).b(self.space).u(self.cur as u64).u(self.max_columns as u64)
            .u(o(self.selected)).u(o(self.hover)).u(o(self.pressed));
        if let Some(h) = &self.header { v.s(h); }
        for it in &self.items { it.vis(v); }
        v.anim(self.animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool {
        (0..self.items.len()).any(|i| {
            let it = &self.items[i];
            it.animating(now) || it.common != self.item_common(i) || it.checked != (self.selected == Some(i))
        })
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        if !self.enabled { return false; }
        match e {
            Input::Move(x, y) => { self.hover = self.item_at(*x, *y); false }
            Input::Leave => { self.hover = None; false }
            Input::Down(x, y, _) => {
                self.hover = self.item_at(*x, *y);
                self.pressed = self.hover;
                if let Some(i) = self.pressed { self.cur = i; }
                false
            }
            Input::Up(x, y) => {
                self.hover = self.item_at(*x, *y);
                match (self.pressed.take(), self.hover) { (Some(a), Some(b)) if a == b => self.select(a), _ => false }
            }
            Input::Key { vk: 0x20, down: true, .. } => { self.space = true; false }
            Input::Key { vk: 0x20, down: false, .. } => { if std::mem::take(&mut self.space) { self.select(self.cur) } else { false } }
            // 方向键（推断）：上下 = 前后一项，左右 = 前后一列；不循环；选中跟随焦点
            Input::Key { vk, down: true, .. } if (0x25..=0x28).contains(vk) && !self.items.is_empty() => {
                let (n, r) = (self.items.len(), self.rows.max(1));
                let next = match *vk {
                    0x26 => self.cur.checked_sub(1),
                    0x28 => Some(self.cur + 1).filter(|&k| k < n),
                    0x25 => self.cur.checked_sub(r),
                    _ => Some(self.cur + r).filter(|&k| k < n),
                };
                match next { Some(k) => { self.cur = k; self.select(k) } None => false }
            }
            Input::Blur => { self.pressed = None; self.space = false; false }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled && !self.items.is_empty() }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.focused = f;
        self.kbd = kbd;
        // Tab 进入（TabNavigation=Once，RadioButtons.xaml:6）：焦点落在选中项上（推断）
        if f && kbd { self.cur = self.selected.unwrap_or(0).min(self.items.len().saturating_sub(1)); }
        if !f { self.space = false; }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
        if !e { self.hover = None; self.pressed = None; self.space = false; }
    }
    fn bounds(&self) -> Rect { inflate_xy(self.rect, 8.0, 4.0) }
}

// ───────────────────────────── 演示页输出 ─────────────────────────────

/// RadioButtonPage.xaml:50-55 的输出 Border：Height 50、BorderThickness 10、Background #FFFFFFFF、BorderBrush #FFFFD700（初值），
/// 颜色由两组 RadioButtons 的选择改变（RadioButtonPage.xaml.cs:16-49，Colors 命名色）。
/// Gallery 里它在 StackPanel 中横向拉伸到示例区宽度；这里没有拉伸布局，宽度取上方两组 RadioButtons 的宽度（近似）。
pub struct OutputBorder { pub background: u32, pub border: u32, rect: Rect }
impl OutputBorder {
    pub fn new() -> OutputBorder { OutputBorder { background: 0xFFFF_FFFF, border: 0xFFFF_D700, rect: Rect::default() } }
}
impl Control for OutputBorder {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let mut g = RadioButtons::new(None, &["Green", "Yellow", "White"], None);
        g.max_columns = 3;
        (g.measure(cx).0, 50.0)
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, _cx: &Ctx) {
        let r = self.rect;
        fill_rect_b(cv, r, &Brush::Solid(self.border));
        let t = 10.0;
        if r.w > 2.0 * t && r.h > 2.0 * t { fill_rect_b(cv, Rect::new(r.x + t, r.y + t, r.w - 2.0 * t, r.h - 2.0 * t), &Brush::Solid(self.background)); }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect).u(self.background as u64).u(self.border as u64); }
    fn interactive(&self) -> bool { false }
}

// ───────────────────────────── 状态图 ─────────────────────────────

pub fn matrix(_cx: &Ctx, out: &mut Vec<Shot>) {
    for checked in [false, true] {
        for c in [Common::Normal, Common::PointerOver, Common::Pressed, Common::Disabled] {
            let mut r = RadioButton::new("Option 1", "m", checked);
            r.force(c, false);
            let name = format!("RadioButton_{}_{}", if checked { "checked" } else { "unchecked" }, c.name().to_lowercase());
            out.push(Shot { name, ctl: Box::new(r) });
        }
    }
    let mut f = RadioButton::new("Option 1", "m", true);
    f.force(Common::Normal, true);
    out.push(Shot { name: "RadioButton_checked_focused".into(), ctl: Box::new(f) });
    out.push(Shot { name: "RadioButtons_header".into(), ctl: Box::new(RadioButtons::new(Some("Options:"), &["Option 1", "Option 2", "Option 3"], None)) });
    let mut g = RadioButtons::new(Some("Background"), &["Green", "Yellow", "White"], Some(0));
    g.max_columns = 3;
    out.push(Shot { name: "RadioButtons_maxcolumns3".into(), ctl: Box::new(g) });
    let mut d = RadioButtons::new(Some("Progress state"), &["Running", "Paused", "Error"], Some(0));
    d.enabled = false;
    out.push(Shot { name: "RadioButtons_disabled".into(), ctl: Box::new(d) });
}
