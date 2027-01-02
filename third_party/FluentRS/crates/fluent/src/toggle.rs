//! ToggleSwitch —— controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml（DefaultToggleSwitchStyle，:190 起）。
//! 结构（:492-530）：Header（第 0 行）；第 1 行 Grid：行 = ToggleSwitchPreContentMargin / Auto / ToggleSwitchPostContentMargin，列 = Auto / 12 / Auto；
//!   SwitchAreaGrid（Margin 0,5，焦点目标）、OuterBorder（40×20，Radius 10，Fill/Stroke Off）、SwitchKnobBounds（同尺寸，Fill/Stroke On，Opacity 0）、
//!   SwitchKnob（20×20，左对齐，TranslateX：On = 20）内含 SwitchKnobOn（Border 12×12，CornerRadius 7，Margin 0,0,1,0，Opacity 0）与 SwitchKnobOff（12×12，Radius 7，Margin -1,0,0,0）、
//!   Off/OnContentPresenter（第 2 列）。
//! CommonStates（:207-370）：PointerOver 圆钮 14×14、Pressed 17×14 并靠边（Margin 3），尺寸动画 ControlFasterAnimationDuration + ControlFastOutSlowInKeySpline；
//!   外框描边 / 填充与 SwitchAreaGrid 背景为线性颜色过渡，圆钮填充为离散切换。
//! ToggleStates（:372-460）：On = TranslateX 20 + 不透明度在 ControlFasterAnimationDuration 内线性交叉淡变；Off 状态无动画（切回 Off 时不透明度立即恢复）；
//!   Off↔On / Dragging→On/Off 由 RepositionThemeAnimation 让圆钮从旧位置滑回——其时长与缓动来自系统主题动画（ThemeGenerator.cpp TAS_REPOSITION），
//!   测试基准 Foundation_Graphics_ThemeAnimationTests_RepositionThemeAnimation.Reposition.master.xml 记录为 3.67（测试放慢 10 倍 → 0.367 s）、CubicBezier(0.1,0.9,0.2,1)。
use crate::anim::{bezier_ease, lerp_argb, parse_duration};
use crate::canvas::Canvas;
use crate::geom::*;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;
use crate::vis::V;

const REPOSITION_DUR: f64 = 0.367;
const REPOSITION_SPLINE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
const TRACK_W: f32 = 40.0;
/// 紧凑写法的高度（Community Toolkit RightAlignedCompactToggleSwitchStyle：Height 36，upstream/ctk/SettingsCard.xaml:488）
const COMPACT_H: f32 = 36.0;
const TRACK_H: f32 = 20.0;
const KNOB_BOX: f32 = 20.0;
const GAP_COL: f32 = 12.0;

fn brush(cx: &Ctx, k: &str) -> u32 { cx.res.brush(k).and_then(|b| b.solid()).unwrap_or(0) }
fn faster(cx: &Ctx) -> f64 { match cx.res.get("ControlFasterAnimationDuration") { Some(R::Str(s)) => parse_duration(s).unwrap_or(0.0), _ => 0.0 } }
fn spline(cx: &Ctx) -> [f32; 4] {
    match cx.res.get("ControlFastOutSlowInKeySpline") { Some(R::Str(s)) => { let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect(); if v.len() == 4 { [v[0], v[1], v[2], v[3]] } else { [0.0, 0.0, 0.0, 1.0] } } _ => [0.0, 0.0, 0.0, 1.0] }
}

pub struct ToggleSwitch {
    pub header: Option<String>, pub on_text: String, pub off_text: String,
    /// 设置卡片里的写法（CTK SettingsCard 的 RightAlignedCompactToggleSwitchStyle）：MinWidth 0，开 / 关文字在开关左边，开关贴右
    pub compact: bool,
    pub on: bool, pub enabled: bool, pub rect: Rect,
    pub over: bool, pub pressed: bool, pub focused: bool, pub kbd: bool,
    /// 状态切换时刻：t_state（CommonStates）、t_toggle（ToggleStates）；from_x：滑回动画的起点偏移（相对目标位置）
    t_state: f64, prev_state: u8, t_toggle: f64, from_x: f32,
    drag: Option<(f32, f32, bool)>, // (按下时指针 x, 按下时圆钮 X, 是否已开始拖动)
    knob_x: f32,
    sh: Option<(Shaped, Shaped, Option<Shaped>)>,
}

impl ToggleSwitch {
    pub fn new(header: Option<&str>, on: bool) -> ToggleSwitch {
        ToggleSwitch { header: header.map(|s| s.into()), on_text: "On".into(), off_text: "Off".into(), compact: false, on, enabled: true, rect: Rect::default(),
            over: false, pressed: false, focused: false, kbd: false, t_state: -10.0, prev_state: 0, t_toggle: -10.0, from_x: 0.0, drag: None, knob_x: if on { 20.0 } else { 0.0 }, sh: None }
    }
    fn state(&self) -> u8 { if !self.enabled { 3 } else if self.pressed { 2 } else if self.over { 1 } else { 0 } }
    fn set_state(&mut self, now: f64) { let s = self.state(); if s != self.prev_state { self.prev_state = s; self.t_state = now; } }
    fn font(&self, cx: &Ctx) -> (f32, u16) { (cx.res.num("ControlContentThemeFontSize").unwrap_or(14.0), 400) }
    fn metrics(&self, cx: &Ctx) -> (f32, f32, f32, [f32; 4]) {
        let pre = cx.res.num("ToggleSwitchPreContentMargin").unwrap_or(0.0);
        let post = cx.res.num("ToggleSwitchPostContentMargin").unwrap_or(0.0);
        let hm = cx.res.get("ToggleSwitchTopHeaderMargin").and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]);
        let min_w = cx.res.num("ToggleSwitchThemeMinWidth").unwrap_or(0.0);
        (pre, post, min_w, hm)
    }
    pub fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let (fs, fw) = self.font(cx);
        let (pre, post, min_w, hm) = self.metrics(cx);
        let on = cx.fonts.shape(&self.on_text, fs, fw);
        let off = cx.fonts.shape(&self.off_text, fs, fw);
        let hd = self.header.as_ref().map(|h| cx.fonts.shape(h, fs, fw));
        let (_, _, lh) = cx.fonts.line(fs, fw);
        let tw = on.width.max(off.width);
        let hh = if hd.is_some() { lr_ceil(lh, s) + hm[1] + hm[3] } else { 0.0 };
        let min_w = if self.compact { 0.0 } else { min_w };
        let w = (TRACK_W + GAP_COL + lr_ceil(tw, s)).max(min_w).max(hd.as_ref().map(|h| lr_ceil(h.width, s)).unwrap_or(0.0));
        // 紧凑写法 Height 36、开关与文字在其中竖直居中（upstream/ctk/SettingsCard.xaml:488、:503-505）
        let h = if self.compact { (hh + TRACK_H.max(lr_ceil(lh, s))).max(COMPACT_H) } else { hh + pre + TRACK_H.max(lr_ceil(lh, s)) + post };
        self.sh = Some((on, off, hd));
        (lr(w, s), lr(h, s))
    }
    fn header_h(&self, cx: &Ctx) -> f32 {
        let (fs, fw) = self.font(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        let (_, _, _, hm) = self.metrics(cx);
        if self.header.is_some() { lr_ceil(lh, cx.scale) + hm[1] + hm[3] } else { 0.0 }
    }
    /// 开关轨道（OuterBorder）的矩形
    fn track(&self, cx: &Ctx) -> Rect {
        let (pre, _, _, _) = self.metrics(cx);
        if self.compact {
            // 紧凑写法：开关贴右（列 Auto | 12 | Auto，整组 HorizontalAlignment=Right），在标题下方的区域里竖直居中
            let hh = self.header_h(cx);
            return Rect::new(lr(self.rect.right() - TRACK_W, cx.scale), lr(self.rect.y + hh + ((self.rect.h - hh) - TRACK_H).max(0.0) * 0.5, cx.scale), TRACK_W, TRACK_H);
        }
        Rect::new(self.rect.x, lr(self.rect.y + self.header_h(cx) + pre, cx.scale), TRACK_W, TRACK_H)
    }
    pub fn animating(&self, now: f64) -> bool { now - self.t_state < 0.2 || now - self.t_toggle < REPOSITION_DUR }
    pub fn vis(&self, v: &mut V, now: f64) {
        v.r(self.rect).b(self.on).b(self.enabled).b(self.over).b(self.pressed).b(self.focused).b(self.kbd).f(self.knob_x).b(self.drag.map(|d| d.2).unwrap_or(false));
        v.anim(self.animating(now), now);
    }
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let now = cx.now;
        let st = self.state();
        let fd = faster(cx);
        let sp = spline(cx);
        let tr = self.track(cx);
        // 颜色（按 CommonStates 的资源键）；描边 / 填充为 ControlFasterAnimationDuration 线性过渡（从上一状态）
        let keys = |st: u8| -> (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str) {
            match st {
                1 => ("ToggleSwitchFillOffPointerOver", "ToggleSwitchStrokeOffPointerOver", "ToggleSwitchFillOnPointerOver", "ToggleSwitchStrokeOnPointerOver", "ToggleSwitchKnobFillOffPointerOver", "ToggleSwitchKnobFillOnPointerOver"),
                2 => ("ToggleSwitchFillOffPressed", "ToggleSwitchStrokeOffPressed", "ToggleSwitchFillOnPressed", "ToggleSwitchStrokeOnPressed", "ToggleSwitchKnobFillOffPressed", "ToggleSwitchKnobFillOnPressed"),
                3 => ("ToggleSwitchFillOffDisabled", "ToggleSwitchStrokeOffDisabled", "ToggleSwitchFillOnDisabled", "ToggleSwitchStrokeOnDisabled", "ToggleSwitchKnobFillOffDisabled", "ToggleSwitchKnobFillOnDisabled"),
                _ => ("ToggleSwitchFillOff", "ToggleSwitchStrokeOff", "ToggleSwitchFillOn", "ToggleSwitchStrokeOn", "ToggleSwitchKnobFillOff", "ToggleSwitchKnobFillOn"),
            }
        };
        let k = keys(st);
        let pk = keys(if now - self.t_state < fd { 0 } else { st }); // 过渡起点（简化：从 Normal）
        let tc = if cx.anim && fd > 0.0 { ((now - self.t_state) / fd).clamp(0.0, 1.0) as f32 } else { 1.0 };
        let mixc = |a: &str, b: &str| if tc >= 1.0 { brush(cx, b) } else { lerp_argb(brush(cx, a), brush(cx, b), tc) };
        let fill_off = mixc(pk.0, k.0);
        let stroke_off = mixc(pk.1, k.1);
        let (fill_on, stroke_on, knob_off, knob_on) = (brush(cx, k.2), brush(cx, k.3), brush(cx, k.4), brush(cx, k.5));
        // 不透明度：On 状态 / Off→On、Dragging→On 过渡在 ControlFasterAnimationDuration 内线性淡变；切回 Off 立即恢复
        let dragging = self.drag.map(|d| d.2).unwrap_or(false);
        let po = if self.on || dragging { if cx.anim && fd > 0.0 && !dragging { ((now - self.t_toggle) / fd).clamp(0.0, 1.0) as f32 } else { 1.0 } } else { 0.0 };
        let (op_outer, op_bounds, op_kon, op_koff) = (1.0 - po, po, po, 1.0 - po);
        let a = |c: u32, o: f32| (((c >> 24) as f32 * o).round() as u32) << 24 | (c & 0x00FF_FFFF);
        let ost = cx.res.num("ToggleSwitchOuterBorderStrokeThickness").unwrap_or(0.0);
        let nst = cx.res.num("ToggleSwitchOnStrokeThickness").unwrap_or(0.0);
        let r10 = [TRACK_H * 0.5; 4];
        if op_outer > 0.0 { paint_border(cv, &BorderSpec { rect: tr, thickness: [ost; 4], corner: r10, background: Some(&Brush::Solid(a(fill_off, op_outer))), border: Some(&Brush::Solid(a(stroke_off, op_outer))), bg_outer: false }); }
        if op_bounds > 0.0 { paint_border(cv, &BorderSpec { rect: tr, thickness: [nst; 4], corner: r10, background: Some(&Brush::Solid(a(fill_on, op_bounds))), border: Some(&Brush::Solid(a(stroke_on, op_bounds))), bg_outer: false }); }
        // 圆钮：尺寸 12 / 14 / 17×14（ControlFastOutSlowInKeySpline），位置 = TranslateX（On 20）＋滑回动画
        let size = |st: u8| -> (f32, f32) { match st { 1 => (14.0, 14.0), 2 => (17.0, 14.0), _ => (12.0, 12.0) } };
        let (w1, h1) = size(st);
        let (w0, h0) = size(if now - self.t_state < fd { self.prev_from() } else { st });
        let e = if cx.anim && fd > 0.0 { bezier_ease(sp, ((now - self.t_state) / fd).clamp(0.0, 1.0) as f32) } else { 1.0 };
        let (kw, kh) = (w0 + (w1 - w0) * e, h0 + (h1 - h0) * e);
        let target = if self.on { 20.0 } else { 0.0 };
        let x = if dragging { self.knob_x } else {
            let p = if cx.anim { bezier_ease(REPOSITION_SPLINE, ((now - self.t_toggle) / REPOSITION_DUR).clamp(0.0, 1.0) as f32) } else { 1.0 };
            target + self.from_x * (1.0 - p)
        };
        let kb = Rect::new(tr.x + x, tr.y + (TRACK_H - KNOB_BOX) * 0.5, KNOB_BOX, KNOB_BOX);
        let pressed = st == 2;
        // 水平位置：Normal / PointerOver 居中（On 圆钮 Margin 0,0,1,0；Off 圆钮 Margin -1,0,0,0）；Pressed 时 On 靠右、Off 靠左，边距 3
        let kx_on = if pressed { kb.right() - 3.0 - kw } else { kb.x + (KNOB_BOX - 1.0 - kw) * 0.5 };
        let kx_off = if pressed { kb.x + 3.0 } else { kb.x - 1.0 + (KNOB_BOX + 1.0 - kw) * 0.5 };
        let ky = kb.y + (KNOB_BOX - kh) * 0.5;
        let rad = [7.0f32.min(kw * 0.5).min(kh * 0.5); 4];
        if op_koff > 0.0 { paint_border(cv, &BorderSpec { rect: Rect::new(kx_off, ky, kw, kh), thickness: [0.0; 4], corner: rad, background: Some(&Brush::Solid(a(knob_off, op_koff))), border: None, bg_outer: true }); }
        if op_kon > 0.0 { paint_border(cv, &BorderSpec { rect: Rect::new(kx_on, ky, kw, kh), thickness: [0.0; 4], corner: rad, background: Some(&Brush::Solid(a(knob_on, op_kon))), border: None, bg_outer: true }); }
        // 文字
        let (fs, fw) = self.font(cx);
        let (asc, _, lh) = cx.fonts.line(fs, fw);
        if let Some((on, off, hd)) = &self.sh {
            let fg = brush(cx, if st == 3 { "ToggleSwitchContentForegroundDisabled" } else { "ToggleSwitchContentForeground" });
            let t = if self.on { on } else { off };
            let ty = lr(tr.y + (TRACK_H - lr_ceil(lh, s)) * 0.5, s);
            let tx = if self.compact { tr.x - GAP_COL - t.width } else { tr.right() + GAP_COL };
            cx.fonts.draw(cv, t, lr(tx, s), ty + asc, fg, None);
            if let Some(h) = hd {
                let hc = brush(cx, if st == 3 { "ToggleSwitchHeaderForegroundDisabled" } else { "ToggleSwitchHeaderForeground" });
                let (_, _, _, hm) = self.metrics(cx);
                cx.fonts.draw(cv, h, self.rect.x + hm[0], self.rect.y + hm[1] + asc, hc, None);
            }
        }
        // 键盘焦点框：SwitchAreaGrid（Control.IsTemplateFocusTarget，Margin 0,5）
        if self.focused && self.kbd {
            let (pre, post, _, _) = self.metrics(cx);
            let w = self.rect.w;
            let area = Rect::new(self.rect.x, self.rect.y + self.header_h(cx) + 5.0, w, pre + TRACK_H + post - 10.0);
            paint_focus(cv, cx, area, [-3.0; 4], [4.0; 4]);
        }
    }
    fn prev_from(&self) -> u8 { 0 }
    fn toggle_to(&mut self, on: bool, from_x: f32, now: f64) {
        let target = if on { 20.0 } else { 0.0 };
        self.from_x = from_x - target;
        self.on = on;
        self.t_toggle = now;
        self.knob_x = target;
    }
    /// 返回 true 表示 IsOn 改变
    pub fn input(&mut self, e: &Input, cx: &Ctx) -> bool {
        if !self.enabled { return false; }
        let mut changed = false;
        match *e {
            Input::Move(x, y) => {
                self.over = self.rect.contains(x, y);
                if let Some((x0, k0, started)) = self.drag {
                    let dx = x - x0;
                    if started || dx.abs() > 2.0 { self.drag = Some((x0, k0, true)); self.knob_x = (k0 + dx).clamp(0.0, 20.0); }
                }
            }
            Input::Down(x, y, _) => {
                if self.rect.contains(x, y) { self.pressed = true; self.drag = Some((x, if self.on { 20.0 } else { 0.0 }, false)); }
            }
            Input::Up(x, y) => {
                if let Some((_, _, started)) = self.drag.take() {
                    if started {
                        // 拖动结束：按圆钮位置决定（过半为 On），从当前位置滑回（DraggingToOn/OffTransition）
                        let on = self.knob_x >= 10.0;
                        let from = self.knob_x;
                        if on != self.on { changed = true; }
                        self.toggle_to(on, from, cx.now);
                    } else if self.rect.contains(x, y) {
                        let from = if self.on { 20.0 } else { 0.0 };
                        self.toggle_to(!self.on, from, cx.now);
                        changed = true;
                    }
                }
                self.pressed = false;
                self.over = self.rect.contains(x, y);
            }
            Input::Leave => { self.over = false; if self.drag.is_none() { self.pressed = false; } }
            Input::Key { vk: 0x20, down: false, .. } if self.focused => { let from = if self.on { 20.0 } else { 0.0 }; self.toggle_to(!self.on, from, cx.now); changed = true; }
            _ => {}
        }
        self.set_state(cx.now);
        changed
    }
}

/// 经由通用控件接口（ext::Control）接入场景：场景里的 ToggleSwitch 演示页用 W::Ext 承载，作为接口的参考实现与回归校验
///（行为与改造前的 W::Toggle 逐项相同：可交互、可获得焦点 = 可用、Disable samples 控制 enabled）。
impl crate::ext::Control for ToggleSwitch {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { ToggleSwitch::measure(self, cx) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { ToggleSwitch::paint(self, cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { ToggleSwitch::vis(self, v, cx.now) }
    fn animating(&self, now: f64) -> bool { ToggleSwitch::animating(self, now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool { ToggleSwitch::input(self, e, cx) }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.focused = f; self.kbd = kbd; }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
}
