//! Slider —— controls/dev/CommonStyles/Slider_themeresources.xaml（DefaultSliderStyle :175；模板 :189-438；
//! 模板内嵌的 Thumb 样式 SliderThumbStyle :192-260）+ dxaml/xcp/dxaml/lib/Slider_Partial.cpp（行为）、
//! TickBar_Partial.cpp（刻度排列）、Thumb_Partial.cpp（滑块拖动）。
//!
//! 结构（模板 :394-436）：Header（第 0 行，SliderTopHeaderMargin）；第 1 行 FocusBorder（焦点框目标，ControlCornerRadius）+ SliderContainer。
//! 横向 HorizontalTemplate（MinHeight = SliderHorizontalHeight）：行 = SliderPreContentMargin / Auto / SliderPostContentMargin，
//!   列 = Auto（已减值部分，宽度由代码设置）/ Auto（滑块）/ *；IsDirectionReversed 时首尾两列互换、已减值部分移到最后一列
//!   （UpdateTrackLayout，Slider_Partial.cpp:1396-1438）。纵向 VerticalTemplate 行列互换（:1484-1526）；两个网格都没有星号列 / 行时
//!   多余空间留在右侧 / 下方（Grid 排版语义）。
//! 已减值部分长度 = LayoutRound(max(0, 比例 × (容器长 − 滑块长)))，比例 = 1 − (Maximum − IntermediateValue) / 范围（:1380-1381、:1426-1427）。
//!   原实现在变化不足一个舍入步长时不更新（:1429-1437）；新旧值都是取整后的值，这一判据只防浮点抖动，这里不保存旧值。
//! 视觉状态：CommonStates Disabled > Pressed > PointerOver > Normal（ChangeVisualState :749-797）——轨道 / 已减值部分 / 滑块背景 / 刻度离散切换；
//!   滑块自身（SliderThumbStyle 的 CommonStates）：内圆 ScaleX/ScaleY 为 SplineDoubleKeyFrame，从切换那一刻的当前值起算。
//! 交互：按下滑块 → 拖动：Thumb 通知 Slider 打开值提示并 SetIsPressed(TRUE)（Thumb_Partial.cpp:339-372），
//!   DragDelta → OnThumbDragDelta（Slider_Partial.cpp:1147-1236）；按下轨道 → MoveThumbToPoint（:1946-2030），之后随指针移动（:545-574）。
//!   拖动 / 按下期间滑块跟随 IntermediateValue（不吸附），Value 吸附到 StepFrequency（SnapsTo=Ticks 时为 TickFrequency）的最近倍数
//!   （GetClosestStep :1787-1820）；松开后 IntermediateValue = Value（:1238-1258、:645-658）。
//!   松开时的 PointerCaptureLost 把 m_IsPointerOver 清零（:661-688）：指针离开再进入之前保持 Normal 外观。
//!   键盘：方向键 SmallChange、PageUp / PageDown LargeChange、Home / End 到最小 / 最大（Slider::Step :1713-1785）；
//!   按键与增减方向的对应在 KeyPress::Slider（KeyPress.h，不在工具包内）——按 WinUI 文档推断：Left / Down 减小、Right / Up 增大，
//!   IsDirectionReversed 时反向。按键被处理且焦点不是键盘焦点时转为键盘焦点并打开值提示（:298-309）。
//! 值提示（Disambiguation UI，SetDefaultThumbToolTip :2036-2110）：TextBlock 字号 SLIDER_TOOLTIP_DEFAULT_FONT_SIZE、ToolTip.Padding
//!   SLIDER_TOOLTIP_PADDING_*（Slider_Partial.h:16-20），横向放在滑块上方、纵向放在左侧（右手用户）；文字按 StepFrequency 的小数位数
//!   格式化（DefaultDisambiguationUIConverter :1840-1935）。用浮层（ext::Control::popup）实现，见 tooltip.rs。
//!   键盘获得焦点时也打开（OnGotFocus :224-255），失去焦点时关闭（:257-268）。
//! 滚轮：Slider 不处理（Slider_Partial.cpp 无 PointerWheelChanged 处理）。
#![allow(dead_code)]
use crate::canvas::Canvas;
use crate::controls::weight_of;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;
use crate::vis::V;
use super::common::*;
use super::tooltip::{InputMode, Placement, ToolTip};

const SS: &StyleDef = &tokens::STYLE_B_SLIDER;
const TH: &StyleDef = &tokens::STYLE_B_SLIDER_THUMB;
const SCALE_X: &str = "(UIElement.RenderTransform).(CompositeTransform.ScaleX)";
/// 框架默认值与常量（C++ 源码里的 #define，不属于样式数值）：Slider_Partial.h:13-20、TickBar_Partial.h:8
const DEFAULT_MAXIMUM: f64 = 100.0;
const DEFAULT_SMALL_CHANGE: f64 = 1.0;
const DEFAULT_LARGE_CHANGE: f64 = 10.0;
const TOOLTIP_FONT_SIZE: f32 = 15.0;
const TOOLTIP_PADDING: [f32; 4] = [8.0, 3.0, 8.0, 5.0];
const MIN_TICKMARK_GAP: f64 = 20.0;
/// 滑块模板根 Border 的 Margin="-2"（Slider_themeresources.xaml:198）：无名元素，生成表未收录，手写并登记到核心改动请求
const THUMB_BORDER_MARGIN: f32 = -2.0;

/// Slider.TickPlacement（TickPlacement 枚举）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TickPlacement { None, TopLeft, BottomRight, Outside, Inline }

/// 排版时读出的模板尺寸（popup / set_rect 没有 Ctx，所以在 measure 里读好）
#[derive(Clone, Copy, Default)]
struct Met {
    s: f32, fs: f32, fw: u16, hm: [f32; 4], lh: f32, header_h: f32,
    pre: f32, post: f32, track: f32, thumb_w: f32, thumb_h: f32, min_cross: f32, tick: f32,
    tm_a: [f32; 4], tm_b: [f32; 4], fm: [f32; 4],
}

#[derive(Clone, Copy)]
struct Lay { cont: Rect, track: Rect, dec: Rect, thumb: Rect, tick_a: Rect, tick_in: Rect, tick_b: Rect }

pub struct Slider {
    pub header: Option<String>,
    pub minimum: f64,
    pub maximum: f64,
    pub value: f64,
    /// Slider.StepFrequency 默认 1、TickFrequency 默认 0（依赖属性元数据不在工具包内，按文档）
    pub step_frequency: f64,
    pub small_change: f64,
    pub large_change: f64,
    pub tick_frequency: f64,
    pub tick_placement: TickPlacement,
    /// SnapsTo=Ticks
    pub snaps_to_ticks: bool,
    pub vertical: bool,
    pub reversed: bool,
    pub thumb_tooltip: bool,
    /// 显式 Width / Height（DIP，0 = 未设置；Gallery 的示例都给了尺寸）
    pub width: f32,
    pub height: f32,
    pub enabled: bool,
    pub rect: Rect,
    inter: f64,
    over: bool,
    /// PointerCaptureLost 清零 m_IsPointerOver 后，要等指针离开再进入才恢复
    over_blocked: bool,
    over_thumb: bool,
    focused: bool,
    kbd: bool,
    /// 滑块拖动中：(m_DragValue, 上次指针 x, y)
    drag: Option<(f64, f32, f32)>,
    track_down: bool,
    tip: Option<InputMode>,
    tooltip: ToolTip,
    scale: Kf,
    thumb_st: &'static str,
    met: Met,
    header_lines: Vec<Shaped>,
}

impl Slider {
    pub fn new(width: f32) -> Slider {
        Slider {
            header: None, minimum: 0.0, maximum: DEFAULT_MAXIMUM, value: 0.0, step_frequency: 1.0,
            small_change: DEFAULT_SMALL_CHANGE, large_change: DEFAULT_LARGE_CHANGE, tick_frequency: 0.0,
            tick_placement: TickPlacement::None, snaps_to_ticks: false, vertical: false, reversed: false, thumb_tooltip: true,
            width, height: 0.0, enabled: true, rect: Rect::default(), inter: 0.0, over: false, over_blocked: false, over_thumb: false,
            focused: false, kbd: false, drag: None, track_down: false, tip: None, tooltip: ToolTip::new(""), scale: Kf::fixed(1.0),
            thumb_st: "", met: Met::default(), header_lines: Vec::new(),
        }
    }
    pub fn new_vertical(width: f32, height: f32) -> Slider {
        let mut s = Slider::new(width);
        s.vertical = true;
        s.height = height;
        s
    }
    /// RangeBase：Maximum 不小于 Minimum，Value 夹到范围内
    pub fn set_range(&mut self, min: f64, max: f64, value: f64) {
        self.minimum = min;
        self.maximum = max.max(min);
        self.set_value(value);
    }
    /// Value：夹到 [Minimum, Maximum]；不在输入处理中 → IntermediateValue 跟随（OnValueChanged，Slider_Partial.cpp:1085-1099）
    pub fn set_value(&mut self, v: f64) {
        self.value = v.max(self.minimum).min(self.maximum);
        self.inter = self.value;
    }
    fn state(&self) -> &'static str {
        if !self.enabled { "Disabled" } else if self.drag.is_some() || self.track_down { "Pressed" } else if self.over { "PointerOver" } else { "Normal" }
    }
    /// 滑块（Thumb）自身的 CommonStates：拖动 = Pressed；轨道按下期间容器持有指针捕获，滑块收不到进入 / 离开（保持 Normal，推断）
    fn thumb_state(&self) -> &'static str {
        if !self.enabled { "Disabled" } else if self.drag.is_some() { "Pressed" } else if self.track_down { "Normal" } else if self.over_thumb { "PointerOver" } else { "Normal" }
    }
    /// DefaultDisambiguationUIConverter::Convert（Slider_Partial.cpp:1858-1935）：小数位数 = StepFrequency 的小数位（最多 4 位）
    fn tip_text(&self) -> String {
        let mut sf = self.step_frequency;
        let mut n = 0usize;
        let eps = 0.00001;
        while (sf - sf.floor()) > eps || (sf - sf.floor()) < -eps {
            n += 1;
            if n == 4 { break; }
            sf *= 10.0;
        }
        let p = 10f64.powi(n as i32);
        let r = (self.value * p).round() / p;
        format!("{:.*}", n, r)
    }
    fn snap_delta(&self) -> f64 { if self.snaps_to_ticks { self.tick_frequency } else { self.step_frequency } }
    /// GetClosestStep（Slider_Partial.cpp:1787-1820）
    fn closest_step(&self, step: f64, from: f64) -> f64 {
        if !(step > 0.0) { return from.max(self.minimum).min(self.maximum); }
        let n = from / step;
        let next = (n.ceil() * step).min(self.maximum);
        let prev = (n.floor() * step).max(self.minimum);
        if less_than(next - from, from - prev) { next } else { prev }
    }
    /// Slider::Step（Slider_Partial.cpp:1713-1785）
    fn step(&mut self, small: bool, forward: bool) {
        let delta = if self.snaps_to_ticks {
            if small { self.tick_frequency } else { (self.large_change / self.tick_frequency + 0.5).floor() * self.tick_frequency }
        } else if small { self.small_change } else { self.large_change };
        if !(delta > 0.0) || !delta.is_finite() { return; }
        let v = self.value;
        let q = v / delta;
        let cs = if !forward && are_close(v, self.maximum) && !are_close(q - q.floor(), 0.0) {
            q.floor() * delta
        } else {
            let nv = if forward { v + delta } else { v - delta };
            self.closest_step(delta, nv)
        };
        self.value = cs.max(self.minimum).min(self.maximum);
    }
    fn lay(&self) -> Lay {
        let m = self.met;
        let s = if m.s > 0.0 { m.s } else { 1.0 };
        let cont = Rect::new(self.rect.x, self.rect.y + m.header_h, self.rect.w, (self.rect.h - m.header_h).max(0.0));
        let range = self.maximum - self.minimum;
        let mult = if range <= 0.0 { 0.0 } else { 1.0 - (self.maximum - self.inter) / range };
        let span = m.pre + m.track + m.post;
        if !self.vertical {
            let len = lr(((mult * (cont.w - m.thumb_w) as f64).max(0.0)) as f32, s);
            let ty = cont.y + m.pre;
            let track = Rect::new(cont.x, ty, cont.w, m.track);
            let (dec, thumb_x) = if self.reversed {
                (Rect::new(cont.right() - len, ty, len, m.track), cont.right() - len - m.thumb_w)
            } else {
                (Rect::new(cont.x, ty, len, m.track), cont.x + len)
            };
            let thumb = Rect::new(thumb_x, lr(cont.y + (span - m.thumb_h) * 0.5, s), m.thumb_w, m.thumb_h);
            // TopTickBar：第 0 行底对齐 + 下边距；BottomTickBar：第 2 行顶对齐 + 上边距；内联：第 1 行（:413-415）
            let tick_a = Rect::new(cont.x, cont.y + m.pre - m.tm_a[3] - m.tick, cont.w, m.tick);
            let tick_in = Rect::new(cont.x, ty, cont.w, m.track);
            let tick_b = Rect::new(cont.x, ty + m.track + m.tm_b[1], cont.w, m.tick);
            Lay { cont, track, dec, thumb, tick_a, tick_in, tick_b }
        } else {
            let len = lr(((mult * (cont.h - m.thumb_h) as f64).max(0.0)) as f32, s);
            let tx = cont.x + m.pre;
            let track = Rect::new(tx, cont.y, m.track, cont.h);
            let (dec, thumb_y) = if self.reversed {
                (Rect::new(tx, cont.y, m.track, len), cont.y + len)
            } else {
                (Rect::new(tx, cont.bottom() - len, m.track, len), cont.bottom() - len - m.thumb_h)
            };
            let thumb = Rect::new(lr(cont.x + (span - m.thumb_w) * 0.5, s), thumb_y, m.thumb_w, m.thumb_h);
            // LeftTickBar：第 0 列右对齐 + 右边距；RightTickBar：第 2 列左对齐 + 左边距；内联：第 1 列（:431-433）
            let tick_a = Rect::new(cont.x + m.pre - m.tm_a[2] - m.tick, cont.y, m.tick, cont.h);
            let tick_in = Rect::new(tx, cont.y, m.track, cont.h);
            let tick_b = Rect::new(tx + m.track + m.tm_b[0], cont.y, m.tick, cont.h);
            Lay { cont, track, dec, thumb, tick_a, tick_in, tick_b }
        }
    }
    /// 滑块命中区：模板根 Border（Margin −2）的范围
    fn thumb_hit(&self, l: &Lay) -> Rect { inflate_xy(l.thumb, -THUMB_BORDER_MARGIN, -THUMB_BORDER_MARGIN) }
    /// MoveThumbToPoint（Slider_Partial.cpp:1946-2030）
    fn move_thumb_to(&mut self, x: f32, y: f32) {
        let l = self.lay();
        let (len, thumb) = if self.vertical { (l.cont.h, self.met.thumb_h) } else { (l.cont.w, self.met.thumb_w) };
        let region = ((len - thumb) as f64).max(1.0);
        let delta = if self.vertical { (len - (y - l.cont.y)) as f64 } else { (x - l.cont.x) as f64 };
        let mut pct = ((delta - thumb as f64 / 2.0) / region).max(0.0).min(1.0);
        if self.reversed { pct = 1.0 - pct; }
        let iv = self.minimum + pct * (self.maximum - self.minimum);
        self.inter = iv;
        let cs = self.closest_step(self.snap_delta(), iv);
        if !are_close(self.value, cs) { self.value = cs.max(self.minimum).min(self.maximum); }
    }
    /// OnPointerCaptureLost（Slider_Partial.cpp:661-688）：m_isPressed / m_IsPointerOver 清零、关闭值提示
    fn capture_lost(&mut self) {
        self.over = false;
        self.over_blocked = true;
        self.tip = None;
    }
    fn place_tip(&mut self) {
        let l = self.lay();
        self.tooltip.placement = if self.vertical { Placement::Left } else { Placement::Top };
        let mode = self.tip.unwrap_or(InputMode::Mouse);
        // 可见区只知道窗口左上角（Ctx 里没有窗口尺寸，见核心改动请求）
        self.tooltip.place(l.thumb, mode, Some(Rect::new(0.0, 0.0, f32::INFINITY, f32::INFINITY)));
    }
    fn measure_impl(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let fs = cx.res.v_num(sp(cx, SS, "FontSize")).unwrap_or(0.0);
        let fw = weight_of(cx.res.v_str(ev(cx, SS, attr(SS, "HeaderContentPresenter", "FontWeight"))));
        let hm = thick_v(cx, ev(cx, SS, attr(SS, "HeaderContentPresenter", "Margin")));
        let (_, _, lh) = cx.fonts.line(fs, fw);
        // HeaderContentPresenter：TextWrapping=Wrap（:396）
        let wrap_w = if self.width > 0.0 { (self.width - hm[0] - hm[2]).max(0.0) } else { f32::INFINITY };
        self.header_lines = match &self.header { Some(h) => cx.fonts.wrap(h, fs, fw, wrap_w), None => Vec::new() };
        let header_h = if self.header.is_some() { lr_ceil(lh * self.header_lines.len().max(1) as f32, s) + hm[1] + hm[3] } else { 0.0 };
        let g = |el: &str, p: &str| -> f32 { cx.res.v_num(ev(cx, SS, attr(SS, el, p))).unwrap_or(0.0) };
        let gm = |el: &str| -> [f32; 4] { thick_v(cx, ev(cx, SS, attr(SS, el, "Margin"))) };
        let (thumb_w, thumb_h, min_cross, tick, tm_a, tm_b, track) = if self.vertical {
            (g("VerticalThumb", "Width"), g("VerticalThumb", "Height"), g("VerticalTemplate", "MinWidth"), g("LeftTickBar", "Width"), gm("LeftTickBar"), gm("RightTickBar"), g("VerticalTrackRect", "Width"))
        } else {
            (g("HorizontalThumb", "Width"), g("HorizontalThumb", "Height"), g("HorizontalTemplate", "MinHeight"), g("TopTickBar", "Height"), gm("TopTickBar"), gm("BottomTickBar"), g("HorizontalTrackRect", "Height"))
        };
        // 行 / 列定义（:405-409、:423-427）是无名元素，按其引用的资源键读取
        let pre = num_k(cx, "SliderPreContentMargin");
        let post = num_k(cx, "SliderPostContentMargin");
        let fm = thick_v(cx, sp(cx, SS, "FocusVisualMargin"));
        self.met = Met { s, fs, fw, hm, lh, header_h, pre, post, track, thumb_w, thumb_h, min_cross, tick, tm_a, tm_b, fm };
        let span = pre + track + post;
        let (w, h) = if self.vertical {
            let w = if self.width > 0.0 { self.width } else { min_cross.max(span) };
            let h = if self.height > 0.0 { self.height } else { header_h + thumb_h };
            (w, h)
        } else {
            let w = if self.width > 0.0 { self.width } else { thumb_w };
            let h = if self.height > 0.0 { self.height } else { header_h + min_cross.max(span).max(thumb_h) };
            (w, h)
        };
        // 值提示：文字随 Value 变化，在排版时测量（popup() 没有 Ctx）
        self.tooltip.text = self.tip_text();
        self.tooltip.font_size = Some(TOOLTIP_FONT_SIZE);
        self.tooltip.padding = Some(TOOLTIP_PADDING);
        self.tooltip.wrap = false;
        self.tooltip.measure(cx);
        (lr(w, s), lr(h, s))
    }
    /// 滑块状态变化 → SliderThumbStyle 对应状态的关键帧（ScaleX 与 ScaleY 相同，只读 ScaleX）
    fn sync_thumb(&mut self, cx: &Ctx) {
        let st = self.thumb_state();
        if st == self.thumb_st { return; }
        let first = self.thumb_st.is_empty();
        self.thumb_st = st;
        let Some(a) = find_anim(TH, st, "SliderInnerThumb", SCALE_X) else { return };
        let Some(f) = a.frames.last() else { return };
        let to = f.value.trim().parse::<f32>().unwrap_or(1.0);
        if first {
            self.scale = Kf::fixed(to);
        } else {
            let dur = time_of(cx, f.key_time);
            let sp_ = spline_of(cx, f.key_spline);
            self.scale.go(to, dur, sp_, cx.now, cx.anim);
        }
    }
    /// TickBar::ArrangeOverride（TickBar_Partial.cpp:31-236）：刻度为宽 1 物理像素的矩形，位置按布局取整
    fn paint_ticks(&self, cv: &mut Canvas, bar: Rect, b: &Brush, s: f32) {
        let tf = self.tick_frequency;
        if tf <= 0.0 || are_close(tf, 0.0) { return; }
        let px = 1.0 / s;
        let m = self.met;
        let (final_len, thumb_len) = if self.vertical { (bar.h, m.thumb_h) } else { (bar.w, m.thumb_w) };
        let visual = (final_len - thumb_len) as f64;
        let n_int = ((self.maximum - self.minimum) / tf).max(1.0);
        let mut n = n_int.floor() as u64;
        let mut interval = (visual / n_int).max(1.0);
        if less_than(interval, MIN_TICKMARK_GAP) {
            let ratio = ((MIN_TICKMARK_GAP / interval).ceil() as u64).max(1);
            interval *= ratio as f64;
            n /= ratio;
        }
        n += 1;
        let off0 = ((thumb_len - px) / 2.0).max(0.0) as f64;
        for j in 0..n {
            let o = if self.vertical == self.reversed { off0 + j as f64 * interval } else { final_len as f64 - (off0 + px as f64) - j as f64 * interval };
            if o < -1.0 || o > final_len as f64 + 1.0 { break; }
            let r = if self.vertical { Rect::new(bar.x, lr(bar.y + o as f32, s), bar.w, px) } else { Rect::new(lr(bar.x + o as f32, s), bar.y, px, bar.h) };
            fill_rect_b(cv, r, b);
        }
    }
    /// 滑块：模板根 Border（Margin −2，Background SliderOuterThumbBackground，BorderBrush SliderThumbBorderBrush，
    /// BorderThickness = Thumb.BorderThickness，CornerRadius SliderThumbCornerRadius，:198）+ 内圆 SliderInnerThumb（:199）
    fn paint_thumb(&self, cv: &mut Canvas, cx: &Ctx, r: Rect, el: &str, st: &str) {
        let s = cx.scale;
        let d = -THUMB_BORDER_MARGIN;
        let outer = inflate_xy(r, d, d);
        let bt = lr_thick(thick_v(cx, sp(cx, TH, "BorderThickness")), s);
        let cr = corner_k(cx, "SliderThumbCornerRadius");
        let bg = brush_k(cx, "SliderOuterThumbBackground");
        let bb = brush_k(cx, "SliderThumbBorderBrush");
        paint_border(cv, &BorderSpec { rect: outer, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        // 内圆填充 = Thumb.Background：Slider 的 CommonStates 动画（HorizontalThumb / VerticalThumb.Background），否则 SliderThumbStyle Setter
        let fill = brush_v(cx, ev(cx, SS, state_anim(SS, &[st], el, "Background").or_else(|| setter(TH, "Background"))));
        let w = cx.res.v_num(ev(cx, TH, attr(TH, "SliderInnerThumb", "Width"))).unwrap_or(0.0);
        let h = cx.res.v_num(ev(cx, TH, attr(TH, "SliderInnerThumb", "Height"))).unwrap_or(0.0);
        // RenderTransformOrigin 0.5,0.5：绕内圆中心缩放（内圆在 Border 内居中 = 滑块中心）
        let k = self.scale.at(cx.now);
        let (ccx, ccy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
        if let Some(f) = &fill {
            fill_ellipse(cv, Rect::new(ccx - w * k * 0.5, ccy - h * k * 0.5, w * k, h * k), f);
        }
    }
    fn paint_impl(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.sync_thumb(cx);
        let s = cx.scale;
        let m = self.met;
        let st = self.state();
        let l = self.lay();
        if self.header.is_some() {
            let hc = color_v(cx, ev(cx, SS, element_prop(SS, &[st], "HeaderContentPresenter", "Foreground")));
            let (asc, _, lh) = cx.fonts.line(m.fs, m.fw);
            let x = lr(self.rect.x + m.hm[0], s);
            let mut y = self.rect.y + m.hm[1];
            for sh in &self.header_lines {
                cx.fonts.draw(cv, sh, x, lr(y, s) + asc, hc, None);
                y += lh;
            }
        }
        let p = |el: &str, prop: &str| -> Val { ev(cx, SS, element_prop(SS, &[st], el, prop)) };
        if let Some(b) = brush_v(cx, p("SliderContainer", "Background")) { fill_rect_b(cv, l.cont, &b); }
        let (tr, dr, th, ta, ti, tb) = if self.vertical {
            ("VerticalTrackRect", "VerticalDecreaseRect", "VerticalThumb", "LeftTickBar", "VerticalInlineTickBar", "RightTickBar")
        } else {
            ("HorizontalTrackRect", "HorizontalDecreaseRect", "HorizontalThumb", "TopTickBar", "HorizontalInlineTickBar", "BottomTickBar")
        };
        // 轨道 / 已减值部分：Rectangle，RadiusX = CornerRadius.TopLeft（Binding + 转换器，:411-412）
        let rx = cx.res.v_num(p(tr, "RadiusX")).unwrap_or(0.0);
        if let Some(b) = brush_v(cx, p(tr, "Fill")) { fill_rrect(cv, l.track, rx, &b); }
        let rxd = cx.res.v_num(p(dr, "RadiusX")).unwrap_or(0.0);
        if let Some(b) = brush_v(cx, p(dr, "Fill")) { fill_rrect(cv, l.dec, rxd, &b); }
        // TickPlacement → 三条 TickBar 的可见性（OnTickPlacementChanged :2250-2303）
        let (va, vi, vb) = match self.tick_placement {
            TickPlacement::TopLeft => (true, false, false),
            TickPlacement::BottomRight => (false, false, true),
            TickPlacement::Outside => (true, false, true),
            TickPlacement::Inline => (false, true, false),
            TickPlacement::None => (false, false, false),
        };
        if va { if let Some(b) = brush_v(cx, p(ta, "Fill")) { self.paint_ticks(cv, l.tick_a, &b, s); } }
        if vi { if let Some(b) = brush_v(cx, p(ti, "Fill")) { self.paint_ticks(cv, l.tick_in, &b, s); } }
        if vb { if let Some(b) = brush_v(cx, p(tb, "Fill")) { self.paint_ticks(cv, l.tick_b, &b, s); } }
        self.paint_thumb(cv, cx, l.thumb, th, st);
        // 系统焦点框：FocusBorder（第 1 行，Control.IsTemplateFocusTarget，:398），只在键盘焦点时画
        if self.focused && self.kbd && cx.res.v_bool(sp(cx, SS, "UseSystemFocusVisuals")).unwrap_or(false) {
            let cr = corner_v(cx, ev(cx, SS, attr(SS, "FocusBorder", "CornerRadius")));
            paint_focus(cv, cx, l.cont, m.fm, cr);
        }
    }
    fn input_impl(&mut self, e: &Input, _cx: &Ctx) -> bool {
        if !self.enabled { return false; }
        let old = self.value;
        match e {
            Input::Move(x, y) => {
                let (x, y) = (*x, *y);
                let inside = self.rect.contains(x, y);
                if !inside { self.over_blocked = false; }
                self.over = inside && !self.over_blocked;
                let l = self.lay();
                if self.drag.is_none() && !self.track_down { self.over_thumb = self.thumb_hit(&l).contains(x, y); }
                if let Some((dv, lx, ly)) = self.drag {
                    // Thumb::OnPointerMoved → RaiseDragDelta(Δx, Δy)（Thumb_Partial.cpp:265-289）→ OnThumbDragDelta（Slider_Partial.cpp:1147-1236）
                    let (change, actual, thumb) = if self.vertical { (-((y - ly) as f64), l.cont.h, self.met.thumb_h) } else { ((x - lx) as f64, l.cont.w, self.met.thumb_w) };
                    let off = change * (self.maximum - self.minimum) / ((actual - thumb) as f64).max(1.0);
                    let mut nd = dv;
                    if off.is_finite() {
                        nd += if self.reversed { -off } else { off };
                        let nv = nd.max(self.minimum).min(self.maximum);
                        self.inter = nv;
                        let cs = self.closest_step(self.snap_delta(), nv);
                        if !are_close(self.value, cs) { self.value = cs.max(self.minimum).min(self.maximum); }
                    }
                    self.drag = Some((nd, x, y));
                } else if self.track_down {
                    // OnPointerMoved：m_isPressed 且未拖动滑块 → MoveThumbToPoint（:545-574）
                    self.move_thumb_to(x, y);
                }
            }
            Input::Down(x, y, _) => {
                let (x, y) = (*x, *y);
                if !self.rect.contains(x, y) {
                    // 只有点在值提示（非模态浮层）上才会收到控件外的按下：关闭提示
                    self.tip = None;
                    return false;
                }
                let l = self.lay();
                if self.thumb_hit(&l).contains(x, y) {
                    // Thumb::OnPointerPressed（Thumb_Partial.cpp:339-422）+ OnThumbDragStarted：m_DragValue = Value（Slider_Partial.cpp:1130-1145）
                    if self.thumb_tooltip { self.tip = Some(InputMode::Mouse); }
                    self.drag = Some((self.value, x, y));
                } else if l.cont.contains(x, y) {
                    // OnPointerPressed（:479-541）：打开值提示、把滑块移到指针处、SetIsPressed(TRUE)
                    if self.thumb_tooltip { self.tip = Some(InputMode::Mouse); }
                    self.track_down = true;
                    self.move_thumb_to(x, y);
                }
            }
            Input::Up(x, y) => {
                let (x, y) = (*x, *y);
                if self.drag.take().is_some() || self.track_down {
                    // 拖动结束（OnThumbDragCompleted :1238-1258）/ 轨道松开（OnPointerReleased → PerformPointerUpAction :585-658）：IntermediateValue = Value
                    self.track_down = false;
                    self.inter = self.value;
                    self.capture_lost();
                }
                let l = self.lay();
                self.over_thumb = self.thumb_hit(&l).contains(x, y);
            }
            Input::Leave => {
                self.over = false;
                self.over_blocked = false;
                if self.drag.is_none() && !self.track_down { self.over_thumb = false; }
            }
            Input::Blur => {
                self.drag = None;
                self.track_down = false;
                self.tip = None;
                self.over = false;
                self.over_thumb = false;
                self.inter = self.value;
            }
            Input::Key { vk, down: true, .. } => {
                if !self.focused { return false; }
                let rev = self.reversed;
                let handled = match *vk {
                    0x25 | 0x28 => { self.step(true, rev); true }
                    0x27 | 0x26 => { self.step(true, !rev); true }
                    0x21 => { self.step(false, !rev); true }
                    0x22 => { self.step(false, rev); true }
                    0x24 => { self.value = self.minimum; true }
                    0x23 => { self.value = self.maximum; true }
                    _ => false,
                };
                if handled {
                    self.inter = self.value;
                    if !self.kbd {
                        self.kbd = true;
                        if self.thumb_tooltip { self.tip = Some(InputMode::Keyboard); }
                    }
                }
            }
            _ => {}
        }
        self.value != old
    }
    fn vis_impl(&self, v: &mut V, now: f64) {
        v.r(self.rect).t(self.value).t(self.inter).t(self.minimum).t(self.maximum).t(self.step_frequency)
            .b(self.enabled).b(self.over).b(self.over_thumb).b(self.focused).b(self.kbd).b(self.drag.is_some()).b(self.track_down)
            .u(match self.tip { None => 0, Some(InputMode::Keyboard) => 1, Some(InputMode::Mouse) => 2, Some(InputMode::Touch) => 3 })
            .t(self.tick_frequency).u(self.tick_placement as u64).b(self.vertical).b(self.reversed).s(self.thumb_st).f(self.scale.to);
        if let Some(h) = &self.header { v.s(h); }
        self.tooltip.vis(v);
        v.anim(self.scale.active(now), now);
    }
}

impl crate::ext::Control for Slider {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_impl(cx) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
        self.place_tip();
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.paint_impl(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.vis_impl(v, cx.now) }
    fn animating(&self, now: f64) -> bool { self.scale.active(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool { self.input_impl(e, cx) }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.focused = f;
        self.kbd = f && kbd;
        if f && kbd && self.thumb_tooltip && self.enabled { self.tip = Some(InputMode::Keyboard); }
        if !f { self.tip = None; }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
        if !e {
            // OnIsEnabledChanged（:183-201）：m_IsPointerOver / m_isPressed 清零
            self.over = false;
            self.over_thumb = false;
            self.drag = None;
            self.track_down = false;
            self.tip = None;
            self.inter = self.value;
        }
    }
    /// 绘制范围：焦点框按 FocusVisualMargin 外扩（横向 7）、滑块边框外扩 2，再留 1 DIP 抗锯齿
    fn bounds(&self) -> Rect {
        let m = self.met;
        let dx = (-m.fm[0]).max(-m.fm[2]).max(-THUMB_BORDER_MARGIN) + 1.0;
        let dy = (-m.fm[1]).max(-m.fm[3]).max(-THUMB_BORDER_MARGIN).max(3.0) + 1.0;
        inflate_xy(self.rect, dx, dy)
    }
    fn popup(&self) -> Option<Rect> {
        // 含 ThemeShadow 伸出的范围
        if self.tip.is_some() && self.thumb_tooltip && self.enabled { Some(crate::shadow::bounds(self.tooltip.rect, super::tooltip::SHADOW_Z)) } else { None }
    }
    fn paint_popup(&mut self, cv: &mut Canvas, cx: &Ctx) { self.tooltip.paint(cv, cx) }
    /// ToolTip 不是轻触关闭的浮层：只拦截落在提示上的输入，点别处照常移动焦点（失去焦点时 OnLostFocus 关闭提示）
    fn popup_modal(&self) -> bool { false }
}

/// 状态图（ext_b::controls_matrix）
pub fn matrix(_cx: &Ctx, shots: &mut Vec<super::Shot>) {
    for (orient, vertical) in [("horizontal", false), ("vertical", true)] {
        for st in ["normal", "pointerover", "pressed", "dragging", "disabled", "focused"] {
            // 尺寸：SliderPage.xaml:24-27（横向 Width=200）、:175-184（纵向 100×100）
            let mut sl = if vertical { Slider::new_vertical(100.0, 100.0) } else { Slider::new(200.0) };
            sl.set_value(50.0);
            match st {
                "pointerover" => { sl.over = true; sl.over_thumb = true; }
                "pressed" => { sl.over = true; sl.track_down = true; sl.tip = Some(InputMode::Mouse); }
                "dragging" => { sl.over = true; sl.drag = Some((50.0, 0.0, 0.0)); sl.tip = Some(InputMode::Mouse); }
                "disabled" => { sl.enabled = false; }
                "focused" => { sl.focused = true; sl.kbd = true; }
                _ => {}
            }
            shots.push(super::Shot { name: format!("slider_{orient}_{st}"), ctl: Box::new(sl) });
        }
    }
    // 刻度：SliderPage.xaml:143-150（Width=290、TickFrequency=20、TickPlacement=Outside），另加 Inline
    for (tag, tp) in [("outside", TickPlacement::Outside), ("inline", TickPlacement::Inline)] {
        let mut sl = Slider::new(290.0);
        sl.tick_frequency = 20.0;
        sl.tick_placement = tp;
        sl.set_value(40.0);
        shots.push(super::Shot { name: format!("slider_ticks_{tag}_normal"), ctl: Box::new(sl) });
    }
    let mut sl = Slider::new_vertical(100.0, 100.0);
    sl.set_range(-50.0, 50.0, 0.0);
    sl.tick_frequency = 10.0;
    sl.tick_placement = TickPlacement::Outside;
    shots.push(super::Shot { name: "slider_ticks_vertical_normal".into(), ctl: Box::new(sl) });
    // 标题：SliderPage.xaml:117-127（Header "Control header"，范围 500–1000，StepFrequency 10，Value 800）
    let mut sl = Slider::new(200.0);
    sl.header = Some("Control header".into());
    sl.set_range(500.0, 1000.0, 800.0);
    sl.step_frequency = 10.0;
    sl.small_change = 10.0;
    shots.push(super::Shot { name: "slider_header_normal".into(), ctl: Box::new(sl) });
}
