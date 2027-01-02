//! ScrollViewer 的滚动条——controls/dev/CommonStyles/ScrollBar_themeresources.xaml（DefaultScrollBarStyle）。
//! 结构（纵向，:694-716）：VerticalRoot 五行 = SmallDecrease（高 ScrollBarSize，箭头 EDDB）/ LargeDecrease（滑块之上的轨道）/ Thumb / LargeIncrease / SmallIncrease（箭头 EDDC）。
//! 状态：
//! - MouseIndicator（指针在滚动区域内活动）：显示滚动条；静止 ScrollBarContractDelay 后淡出。
//! - ConsciousStates：Collapsed——滑块 Width = ScrollBarVerticalThumbMinWidth、TranslateX = ScrollBarThumbOffset，颜色 ScrollBarPanningThumbBackground；
//!   Expanded（指针在滚动条上）——BeginTime ScrollBarExpandBeginTime 后，ScrollBarExpandDuration 内 Width → ScrollBarSize、X → 0（KeySpline 0,0,0,1），
//!   轨道与箭头不透明度 0→1（ScrollBarOpacityChangeDuration），颜色 ScrollBarThumbBackground；离开后 ScrollBarContractBeginTime 起反向收回（:528-620）。
//! - 滑块的 ThumbVisual 是 StrokeThickness = ScrollBarThumbStrokeThickness 的矩形，描边透明，可见部分四周各内缩一半描边宽。
use crate::anim::{bezier_ease, parse_duration};
use crate::canvas::Canvas;
use crate::geom::*;
use crate::res::*;
use crate::text::IconSrc;
use crate::ui::*;
use crate::vis::V;

const SPLINE: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
/// 逐行滚动量（DIP）与滚轮每格行数：ScrollViewer 的这两个数在 DirectManipulation / 系统设置里，不在 muxc 源码中（见剩余差异清单）
pub const LINE: f32 = 16.0;
pub const WHEEL_LINES: f32 = 3.0;

fn num(cx: &Ctx, k: &str) -> f32 { cx.res.num(k).unwrap_or(0.0) }
fn dur(cx: &Ctx, k: &str) -> f64 { match cx.res.get(k) { Some(R::Str(s)) => parse_duration(s).unwrap_or(0.0), _ => 0.0 } }
/// 纯色画刷取其颜色；亚克力画刷（如 ScrollBarTrackFillPointerOver）取 FallbackColor——本库不做亚克力模糊，WinUI 在亚克力不可用时同样用后备色
fn brush(cx: &Ctx, k: &str) -> u32 {
    if let Some(c) = cx.res.brush(k).and_then(|b| b.solid()) { return c; }
    match cx.res.get(k) { Some(R::Acrylic(a)) => cx.res.color(a.fallback), _ => 0 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part { None, Dec, TrackDec, Thumb, TrackInc, Inc }

pub struct ScrollBar {
    pub vertical: bool, pub rect: Rect, pub visible: bool,
    pub viewport: f32, pub extent: f32, pub offset: f32,
    over: Part, pressed: Part, drag: Option<(f32, f32)>,
    /// Conscious 状态：expanded 与切换时刻
    pub expanded: bool, t_state: f64,
    /// MouseIndicator：最近一次活动时刻
    pub active_at: f64,
}

impl ScrollBar {
    pub fn new(vertical: bool) -> ScrollBar {
        ScrollBar { vertical, rect: Rect::default(), visible: false, viewport: 0.0, extent: 0.0, offset: 0.0, over: Part::None, pressed: Part::None, drag: None, expanded: false, t_state: -10.0, active_at: -10.0 }
    }
    fn max_offset(&self) -> f32 { (self.extent - self.viewport).max(0.0) }
    /// 显示进度（MouseIndicator 淡出）：活动后 ScrollBarContractDelay 内为 1，之后 ScrollBarOpacityChangeDuration 内淡出
    fn shown(&self, cx: &Ctx) -> f32 {
        if self.expanded || self.drag.is_some() { return 1.0; }
        let (delay, fade) = (dur(cx, "ScrollBarContractDelay"), dur(cx, "ScrollBarOpacityChangeDuration").max(1e-3));
        let t = cx.now - self.active_at - delay;
        if t <= 0.0 { 1.0 } else { (1.0 - t / fade).clamp(0.0, 1.0) as f32 }
    }
    /// Expanded 进度（0 = Collapsed，1 = Expanded），按 BeginTime 与时长、KeySpline 0,0,0,1 求值
    fn expand(&self, cx: &Ctx) -> (f32, f32) {
        let (b, d, o) = if self.expanded { (dur(cx, "ScrollBarExpandBeginTime"), dur(cx, "ScrollBarExpandDuration"), dur(cx, "ScrollBarOpacityChangeDuration")) }
                        else { (dur(cx, "ScrollBarContractBeginTime"), dur(cx, "ScrollBarContractDuration"), dur(cx, "ScrollBarOpacityChangeDuration")) };
        let t = cx.now - self.t_state - b;
        let pw = if !cx.anim { 1.0 } else if t <= 0.0 { 0.0 } else { bezier_ease(SPLINE, (t / d.max(1e-3)).min(1.0) as f32) };
        let po = if !cx.anim { 1.0 } else if t <= 0.0 { 0.0 } else { (t / o.max(1e-3)).min(1.0) as f32 };
        if self.expanded { (pw, po) } else { (1.0 - pw, 1.0 - po) }
    }
    pub fn animating(&self, cx: &Ctx) -> bool {
        if !self.visible { return false; }
        let end = dur(cx, "ScrollBarContractDelay") + dur(cx, "ScrollBarOpacityChangeDuration");
        let exp_end = dur(cx, "ScrollBarContractBeginTime").max(dur(cx, "ScrollBarExpandBeginTime")) + dur(cx, "ScrollBarContractDuration").max(dur(cx, "ScrollBarExpandDuration"));
        cx.anim && (cx.now - self.active_at < end || cx.now - self.t_state < exp_end)
    }
    pub fn vis(&self, v: &mut V, cx: &Ctx) {
        v.b(self.visible).r(self.rect).f(self.viewport).f(self.extent).f(self.offset).u(self.over as u64).u(self.pressed as u64).b(self.expanded);
        let (pw, po) = self.expand(cx);
        v.f(pw).f(po).f(self.shown(cx));
    }
    /// 轨道（两箭头之间）与滑块的位置、长度（DIP，沿滚动方向）
    fn track(&self, cx: &Ctx) -> (f32, f32, f32, f32) {
        let size = num(cx, "ScrollBarSize");
        let (start, len) = if self.vertical { (self.rect.y + size, self.rect.h - 2.0 * size) } else { (self.rect.x + size, self.rect.w - 2.0 * size) };
        let len = len.max(0.0);
        let min_t = num(cx, if self.vertical { "ScrollBarVerticalThumbMinHeight" } else { "ScrollBarHorizontalThumbMinWidth" });
        let tl = if self.extent > 0.0 { (len * self.viewport / self.extent).max(min_t).min(len) } else { len };
        let mo = self.max_offset();
        let tp = start + if mo > 0.0 { (len - tl) * (self.offset / mo) } else { 0.0 };
        (start, len, tp, tl)
    }
    fn part_at(&self, cx: &Ctx, x: f32, y: f32) -> Part {
        if !self.visible || !self.rect.contains(x, y) { return Part::None; }
        let size = num(cx, "ScrollBarSize");
        let p = if self.vertical { y } else { x };
        let (start, len, tp, tl) = self.track(cx);
        if p < start { Part::Dec } else if p >= start + len { let _ = size; Part::Inc } else if p < tp { Part::TrackDec } else if p < tp + tl { Part::Thumb } else { Part::TrackInc }
    }
    pub fn paint(&self, cv: &mut Canvas, cx: &Ctx) {
        if !self.visible { return; }
        let shown = self.shown(cx);
        if shown <= 0.0 { return; }
        let s = cx.scale;
        let size = num(cx, "ScrollBarSize");
        let (pw, po) = self.expand(cx);
        let r = self.rect;
        let a = |c: u32, k: f32| { let al = ((c >> 24) as f32 * k).round() as u32; (al << 24) | (c & 0x00FF_FFFF) };
        // 轨道：Expanded 时 Fill = ScrollBarTrackFillPointerOver、Stroke = ScrollBarTrackStrokePointerOver，不透明度随 po
        if po > 0.0 {
            let cr = cx.res.get("ScrollBarCornerRadius").and_then(|v| cx.res.v_corner(Val::R(v))).unwrap_or([0.0; 4]);
            let rad = (cr[0] * 2.0).min(size * 0.5); // RadiusX = TopLeftCornerRadiusDoubleValueConverter2x(CornerRadius)
            let fill = a(brush(cx, "ScrollBarTrackFillPointerOver"), po * shown);
            let stroke = a(brush(cx, "ScrollBarTrackStrokePointerOver"), po * shown);
            let bt = num(cx, "ScrollBarTrackBorderThemeThickness");
            paint_border(cv, &BorderSpec { rect: r, thickness: [bt; 4], corner: [rad; 4], background: Some(&Brush::Solid(fill)), border: Some(&Brush::Solid(stroke)), bg_outer: true });
            // 两端箭头（FontIcon，SymbolThemeFontFamily，字号 ScrollBarButtonArrowIconFontSize；Padding = 4 偏向轨道外侧）
            let fs = num(cx, "ScrollBarButtonArrowIconFontSize");
            for (part, glyph, x, y) in if self.vertical {
                [(Part::Dec, '\u{EDDB}', r.x + (size - fs) * 0.5, r.y + 4.0), (Part::Inc, '\u{EDDC}', r.x + (size - fs) * 0.5, r.bottom() - 4.0 - fs)]
            } else {
                [(Part::Dec, '\u{EDD9}', r.x + 4.0, r.y + (size - fs) * 0.5), (Part::Inc, '\u{EDDA}', r.right() - 4.0 - fs, r.y + (size - fs) * 0.5)]
            } {
                let key = if self.pressed == part { "ScrollBarButtonArrowForegroundPressed" } else if self.over == part { "ScrollBarButtonArrowForegroundPointerOver" } else { "ScrollBarButtonArrowForeground" };
                let c = a(brush(cx, key), po * shown);
                let k = if self.pressed == part { num(cx, "ScrollBarButtonArrowScalePressed") } else { 1.0 };
                let f2 = fs * k;
                let (x2, y2) = (x + (fs - f2) * 0.5, y + (fs - f2) * 0.5);
                match cx.fonts.icon(glyph, f2) {
                    Some(IconSrc::Glyph(gs, fi)) => { let (asc, desc, _) = cx.fonts.line_of(fi, f2); cx.fonts.draw(cv, &gs, lr(x2, s), lr(y2 + (f2 - (asc + desc)) * 0.5, s) + asc, c, None); }
                    Some(IconSrc::Vector(vi)) => cx.fonts.draw_vector_icon(cv, vi, x2, y2, f2, c),
                    None => {}
                }
            }
        }
        // 滑块：宽 MinWidth → ScrollBarSize、平移 ThumbOffset → 0；可见部分四周内缩 StrokeThickness / 2
        let (_, _, tp, tl) = self.track(cx);
        let w0 = num(cx, if self.vertical { "ScrollBarVerticalThumbMinWidth" } else { "ScrollBarHorizontalThumbMinHeight" });
        let w = w0 + (size - w0) * pw;
        let off = num(cx, "ScrollBarThumbOffset") * (1.0 - pw);
        let inset = num(cx, "ScrollBarThumbStrokeThickness") * 0.5;
        let cross = (size - w) * 0.5 + off;
        let tb = if self.vertical { Rect::new(r.x + cross, tp, w, tl) } else { Rect::new(tp, r.y + cross, tl, w) };
        let vis_r = tb.deflate([inset; 4]);
        if vis_r.w > 0.0 && vis_r.h > 0.0 {
            let key = if pw < 0.5 { "ScrollBarPanningThumbBackground" } else if self.pressed == Part::Thumb { "ScrollBarThumbBackgroundPressed" } else if self.over == Part::Thumb { "ScrollBarThumbBackgroundPointerOver" } else { "ScrollBarThumbBackground" };
            let c = cx.res.brush(key).or_else(|| cx.res.brush("ScrollBarThumbBackground")).and_then(|b| b.solid()).unwrap_or(0);
            let rad = (if self.vertical { vis_r.w } else { vis_r.h }) * 0.5;
            paint_border(cv, &BorderSpec { rect: vis_r, thickness: [0.0; 4], corner: [rad; 4], background: Some(&Brush::Solid(a(c, shown))), border: None, bg_outer: true });
        }
    }
    /// 指针事件。返回 Some(新偏移) 表示要滚动；activity=true 时刷新 MouseIndicator。
    pub fn input(&mut self, e: &Input, cx: &Ctx) -> Option<f32> {
        if !self.visible { return None; }
        match *e {
            Input::Move(x, y) => {
                let p = self.part_at(cx, x, y);
                let inside = p != Part::None;
                if inside != self.expanded && self.drag.is_none() { self.expanded = inside; self.t_state = cx.now; }
                self.over = p;
                if let Some((p0, o0)) = self.drag {
                    let (_, len, _, tl) = self.track(cx);
                    let pos = if self.vertical { y } else { x };
                    let span = (len - tl).max(1.0);
                    return Some((o0 + (pos - p0) / span * self.max_offset()).clamp(0.0, self.max_offset()));
                }
                None
            }
            Input::Down(x, y, _) => {
                let p = self.part_at(cx, x, y);
                if p == Part::None { return None; }
                self.pressed = p;
                let pos = if self.vertical { y } else { x };
                let o = self.offset;
                let r = match p {
                    Part::Dec => o - LINE, Part::Inc => o + LINE,
                    Part::TrackDec => o - self.viewport, Part::TrackInc => o + self.viewport,
                    Part::Thumb => { self.drag = Some((pos, o)); return None; }
                    Part::None => return None,
                };
                Some(r.clamp(0.0, self.max_offset()))
            }
            Input::Up(..) => { let had = self.pressed != Part::None; self.pressed = Part::None; self.drag = None; if had { None } else { None } }
            Input::Leave => { if self.drag.is_none() { self.over = Part::None; if self.expanded { self.expanded = false; self.t_state = cx.now; } } None }
            _ => None,
        }
    }
    /// 显示 / 展开过渡何时结束（场景据此判断是否还在动画）
    pub fn busy_until(&self, cx: &Ctx) -> f64 {
        if !self.visible || !cx.anim { return 0.0; }
        let a = self.active_at + dur(cx, "ScrollBarContractDelay") + dur(cx, "ScrollBarOpacityChangeDuration");
        let b = self.t_state + dur(cx, "ScrollBarContractBeginTime").max(dur(cx, "ScrollBarExpandBeginTime")) + dur(cx, "ScrollBarContractDuration").max(dur(cx, "ScrollBarExpandDuration"));
        a.max(b)
    }
    pub fn capturing(&self) -> bool { self.drag.is_some() || self.pressed != Part::None }
    pub fn hit(&self, cx: &Ctx, x: f32, y: f32) -> bool { self.part_at(cx, x, y) != Part::None && self.shown(cx) > 0.0 }
}
