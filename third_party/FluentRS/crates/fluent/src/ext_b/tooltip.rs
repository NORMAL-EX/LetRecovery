//! ToolTip（可复用的浮层模块）—— controls/dev/CommonStyles/ToolTip_themeresources.xaml（DefaultToolTipStyle :43-75）：
//! 模板只有一个 ContentPresenter LayoutRoot（Background / BackgroundSizing / BorderBrush / BorderThickness / CornerRadius / Padding / MaxWidth）。
//! 定位按 ToolTip::PerformNonMousePlacementWithPopup（dxaml/xcp/dxaml/lib/ToolTip_Partial.cpp:1066-1300）：目标矩形取整（RECT 为 LONG），
//! 按打开方式外扩 DEFAULT_KEYBOARD_OFFSET / DEFAULT_MOUSE_OFFSET / DEFAULT_TOUCH_OFFSET（ToolTip_Partial.h:10-13），再由
//! ToolTipPositioning::QueryRelativePosition 放到 Placement 指定的一侧。QueryRelativePosition 的源码不在工具包内：这里按
//! “与目标居中对齐；越出可见区就翻到对侧；最后夹进可见区”实现（推断）。
//! 开 / 关动画 FadeIn / FadeOutThemeAnimation（:59-66）的时长来自系统主题动画，工具包源码内没有：直接显示 / 隐藏（已知差异）。
//! 场景接口里 popup() 没有 Ctx，所以测量（measure，要用字体）与放置（place，纯几何）分开：宿主控件分别在自己的 measure / set_rect 里调用。
#![allow(dead_code)]
use crate::canvas::Canvas;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;
use crate::vis::V;
use super::common::*;

const TS: &StyleDef = &tokens::STYLE_B_TOOLTIP;
/// ToolTip_Partial.h:10-13（框架常量）
pub const DEFAULT_KEYBOARD_OFFSET: f32 = 12.0;
pub const DEFAULT_MOUSE_OFFSET: f32 = 20.0;
pub const DEFAULT_TOUCH_OFFSET: f32 = 44.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement { Top, Bottom, Left, Right }
/// AutomaticToolTipInputMode：决定默认外扩距离
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputMode { Keyboard, Mouse, Touch }

/// ToolTip 的 ThemeShadow 高度（ToolTip_Partial.cpp:647 baseElevation 16）
pub const SHADOW_Z: f32 = 16.0;
pub struct ToolTip {
    /// 阴影模糊结果缓存（paint 只借用 &self，用 RefCell）
    pub shadow: std::cell::RefCell<[crate::shadow::ShadowCache; 2]>,
    pub text: String,
    /// 显式 ToolTip.Padding（None = 样式 Setter，ToolTipBorderPadding）
    pub padding: Option<[f32; 4]>,
    /// 内容 TextBlock 的显式字号（None = 样式 Setter，ToolTipContentThemeFontSize）
    pub font_size: Option<f32>,
    /// 内容为字符串时 ContentPresenter 生成的 TextBlock 按 TextWrapping=Wrap 折行；宿主自己给 TextBlock 时不折行
    pub wrap: bool,
    pub placement: Placement,
    /// 浮层矩形（窗口坐标），place 之后有效
    pub rect: Rect,
    lines: Vec<Shaped>,
    fs: f32,
    size: (f32, f32),
}

impl ToolTip {
    pub fn new(text: &str) -> ToolTip {
        ToolTip { shadow: Default::default(), text: text.into(), padding: None, font_size: None, wrap: true, placement: Placement::Top, rect: Rect::default(), lines: Vec::new(), fs: 0.0, size: (0.0, 0.0) }
    }
    fn pad(&self, cx: &Ctx) -> [f32; 4] { match self.padding { Some(p) => p, None => thick_v(cx, sp(cx, TS, "Padding")) } }
    /// 测量（期望尺寸，布局取整）；结果留给 place 使用
    pub fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let fs = match self.font_size { Some(f) => f, None => cx.res.v_num(sp(cx, TS, "FontSize")).unwrap_or(0.0) };
        let pad = self.pad(cx);
        let bt = lr_thick(thick_v(cx, sp(cx, TS, "BorderThickness")), s);
        let maxw = cx.res.v_num(sp(cx, TS, "MaxWidth")).unwrap_or(f32::INFINITY);
        let avail = (maxw - pad[0] - pad[2] - bt[0] - bt[2]).max(0.0);
        self.lines = if self.wrap { cx.fonts.wrap(&self.text, fs, 400, avail) } else { vec![cx.fonts.shape(&self.text, fs, 400)] };
        let (_, _, lh) = cx.fonts.line(fs, 400);
        let tw = self.lines.iter().map(|l| l.width).fold(0.0f32, f32::max);
        let n = self.lines.len().max(1) as f32;
        self.fs = fs;
        let w = (lr_ceil(tw, s) + pad[0] + pad[2] + bt[0] + bt[2]).min(maxw);
        let h = lr_ceil(lh * n, s) + pad[1] + pad[3] + bt[1] + bt[3];
        self.size = (lr(w, s), lr(h, s));
        self.size
    }
    /// 放置：dock = 目标矩形（窗口坐标），bounds = 可见区（None = 不限制）
    pub fn place(&mut self, dock: Rect, mode: InputMode, bounds: Option<Rect>) {
        let (w, h) = self.size;
        let off = match mode { InputMode::Keyboard => DEFAULT_KEYBOARD_OFFSET, InputMode::Mouse => DEFAULT_MOUSE_OFFSET, InputMode::Touch => DEFAULT_TOUCH_OFFSET };
        // RECT 为整数（static_cast<LONG> 向零截断），InflateRect 按偏移外扩（ToolTip_Partial.cpp:1275）
        let (l, t, r, b) = (dock.x.trunc() - off, dock.y.trunc() - off, dock.right().trunc() + off, dock.bottom().trunc() + off);
        let (wi, hi) = (w.trunc(), h.trunc());
        let (mut x, mut y) = match self.placement {
            Placement::Top => (((l + r - wi) * 0.5).floor(), t - hi),
            Placement::Bottom => (((l + r - wi) * 0.5).floor(), b),
            Placement::Left => (l - wi, ((t + b - hi) * 0.5).floor()),
            Placement::Right => (r, ((t + b - hi) * 0.5).floor()),
        };
        if let Some(c) = bounds {
            match self.placement {
                Placement::Top if y < c.y => y = b,
                Placement::Bottom if y + h > c.bottom() => y = t - hi,
                Placement::Left if x < c.x => x = r,
                Placement::Right if x + w > c.right() => x = l - wi,
                _ => {}
            }
            x = x.min(c.right() - w).max(c.x);
            y = y.min(c.bottom() - h).max(c.y);
        }
        self.rect = Rect::new(x, y, w, h);
    }
    pub fn paint(&self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let bt = lr_thick(thick_v(cx, sp(cx, TS, "BorderThickness")), s);
        let cr = corner_v(cx, sp(cx, TS, "CornerRadius"));
        let bg = brush_v(cx, sp(cx, TS, "Background"));
        let bb = brush_v(cx, sp(cx, TS, "BorderBrush"));
        let outer = cx.res.v_str(sp(cx, TS, "BackgroundSizing")) == Some("OuterBorderEdge");
        // ThemeShadow：ToolTip_Partial.cpp:644-647 对内容调用 ApplyElevationEffect(depth 0, baseElevation 16) → Translation.Z 16
        crate::shadow::paint(cv, self.rect, cr[0], SHADOW_Z, cx.res.theme, 1.0, &mut self.shadow.borrow_mut());
        paint_border(cv, &BorderSpec { rect: self.rect, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: outer });
        let fg = color_v(cx, sp(cx, TS, "Foreground"));
        let pad = self.pad(cx);
        let (asc, _, lh) = cx.fonts.line(self.fs, 400);
        let x0 = lr(self.rect.x + bt[0] + pad[0], s);
        let mut y = self.rect.y + bt[1] + pad[1];
        for l in &self.lines {
            cx.fonts.draw(cv, l, x0, lr(y, s) + asc, fg, None);
            y += lh;
        }
    }
    /// 边框粗细（布局取整）与圆角：宿主自己画背景（亚克力）时用
    pub fn frame(&self, cx: &Ctx) -> ([f32; 4], [f32; 4]) { (lr_thick(thick_v(cx, sp(cx, TS, "BorderThickness")), cx.scale), corner_v(cx, sp(cx, TS, "CornerRadius"))) }
    /// 只画边框与文字（不画阴影与背景）：背景是 AcrylicInAppFillColorDefaultBrush（ToolTipBackgroundBrush），由宿主按亚克力取样后先画
    pub fn paint_content(&self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let (bt, cr) = self.frame(cx);
        let bb = brush_v(cx, sp(cx, TS, "BorderBrush"));
        paint_border(cv, &BorderSpec { rect: self.rect, thickness: bt, corner: cr, background: None, border: bb.as_ref(), bg_outer: false });
        let fg = color_v(cx, sp(cx, TS, "Foreground"));
        let pad = self.pad(cx);
        let (asc, _, lh) = cx.fonts.line(self.fs, 400);
        let x0 = lr(self.rect.x + bt[0] + pad[0], s);
        let mut y = self.rect.y + bt[1] + pad[1];
        for l in &self.lines {
            cx.fonts.draw(cv, l, x0, lr(y, s) + asc, fg, None);
            y += lh;
        }
    }
    pub fn vis(&self, v: &mut V) { v.s(&self.text).r(self.rect).u(self.placement as u64); }
}
