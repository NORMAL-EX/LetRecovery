//! ProgressBar —— controls/dev/ProgressBar/ProgressBar.xaml（隐式样式 :3；模板 :14-178）、ProgressBar_themeresources.xaml + ProgressBar.cpp。
//! 结构（:155-176）：ProgressBarRoot（Border：BorderBrush / BorderThickness / Padding / CornerRadius）→ 内层 Border（Clip = TemplateSettings.ClipRect）
//!   → Grid（Height = MinHeight）：ProgressBarTrack（高 ProgressBarTrackHeight，竖直居中，圆角 ProgressBarTrackCornerRadius）、
//!   DeterminateProgressBarIndicator、IndeterminateProgressBarIndicator / 2（左对齐，圆角 = CornerRadius，TranslateX 动画）。
//! 状态（UpdateStates，ProgressBar.cpp:76-111）：Determinate / Paused / Error；Indeterminate / IndeterminatePaused / IndeterminateError。
//! 宽度（SetProgressBarIndicatorWidth :116-170）：确定指示条 = 可用宽 × (Value − Minimum) / 范围；不确定时指示条 1 = 40%、
//!   指示条 2 = 60%（暂停 / 错误时 100%）；值变化时先进入 Updating / UpdatingError 再回原状态，触发 VisualTransition 里的
//!   RepositionThemeAnimation（FromHorizontalOffset = IndicatorLengthDelta = −ΔW，:19-27）。
//! TemplateSettings（UpdateWidthBasedTemplateSettings :172-199）：ContainerAnimationStart / End = −1 / 3 × 0.4W，
//!   Container2AnimationStart / End = −1.5 / 1.66 × 0.6W，ContainerAnimationMidPosition = 0。
//! 关键帧数据（Indeterminate 的循环、Paused / Error / IndeterminatePaused / IndeterminateError 的动画与 Setter）一律读生成表；
//! 生成脚本不提取、只能手抄并标出处的部分：Indeterminate 的 Storyboard RepeatBehavior=Forever（:99）、VisualTransition（:19-71）。
//! Indeterminate→Determinate 的 FadeInThemeAnimation（:38-42）时长来自系统主题动画，未实现（直接显示）。
#![allow(dead_code)]
use crate::anim::{bezier_ease, ColorAnim};
use crate::canvas::Canvas;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::ui::*;
use crate::vis::V;
use super::common::*;

const PS: &StyleDef = &tokens::STYLE_B_PROGRESSBAR;
const FILL: &str = "(Shape.Fill).(SolidColorBrush.Color)";
const TX: &str = "(UIElement.RenderTransform).(CompositeTransform.TranslateX)";
const DET: &str = "DeterminateProgressBarIndicator";
const IND1: &str = "IndeterminateProgressBarIndicator";
const IND2: &str = "IndeterminateProgressBarIndicator2";
const TRACK: &str = "ProgressBarTrack";
/// RepositionThemeAnimation 的时长与缓动来自系统主题动画（ThemeGenerator.cpp TAS_REPOSITION，不在工具包内）：
/// 沿用主线 toggle.rs 头注释引用的测试基准（0.367 s、CubicBezier(0.1,0.9,0.2,1)）——推断
const REPOSITION_DUR: f64 = 0.367;
const REPOSITION_SPLINE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// VisualTransition From=Paused / Error To=Determinate 的 ColorAnimation Duration（ProgressBar.xaml:28-37，生成脚本不提取过渡，手抄）
const BACK_TO_DET_DUR: &str = "0:0:0.167";
/// VisualTransition From=IndeterminatePaused / IndeterminateError To=Indeterminate（:43-71）：Indicator2 的 TranslateX 关键帧（手抄）
static BACK_TO_INDET_TX2: [Frame; 1] = [Frame {
    kind: "SplineDoubleKeyFrame",
    key_time: "0:0:0.333",
    value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationEndPosition}",
    key_spline: "1.0, 0.0, 1.0, 1.0",
}];
/// 同一过渡 Storyboard 的时长：ProgressBarTrack 关键帧的末帧 KeyTime（:54-55、:67-68）
const BACK_TO_INDET_DUR: &str = "0:0:0.5";

type MaskKey = (u32, u32, u32, u32, u32, u32, u32, u32, u32);

pub struct ProgressBar {
    /// 显式 Width（Gallery：ProgressBarPage.xaml:22、:48 Width=130）
    pub width: f32,
    pub minimum: f64,
    pub maximum: f64,
    pub value: f64,
    pub indeterminate: bool,
    pub show_paused: bool,
    pub show_error: bool,
    pub rect: Rect,
    st: &'static str,
    from_st: &'static str,
    t_st: f64,
    shown: f64,
    rep_from: f32,
    t_rep: f64,
    fill: Option<ColorAnim>,
    fill2: Option<ColorAnim>,
    tx2_base: f32,
    anim_until: f64,
    /// 裁剪层（按画布尺寸 / 偏移 / 缩放 / 裁剪矩形缓存，动画中逐帧复用）
    mask: Option<(MaskKey, tiny_skia::Mask)>,
}

fn fg(cx: &Ctx) -> u32 { color_v(cx, sp(cx, PS, "Foreground")) }
/// 状态里 ColorAnimation 的终值与时长
fn to_color(cx: &Ctx, st: &str, el: &str) -> Option<(u32, f64)> {
    let a = find_anim(PS, st, el, FILL)?;
    let f = a.frames.last()?;
    Some((color_v(cx, ev(cx, PS, Some(f.value))), time_of(cx, f.key_time)))
}
/// 元素不透明度：状态 Setter（"元素.Opacity"）> 模板属性 > 1
fn opacity(st: &str, el: &str) -> f32 {
    let key = format!("{el}.Opacity");
    find_state_setter(PS, st, &key).or_else(|| attr(PS, el, "Opacity")).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(1.0)
}
/// TemplateSettings（ProgressBar.cpp:181-189）；w = LayoutRoot.ActualWidth
fn tset(w: f32, name: &str) -> Option<f32> {
    let (i1, i2) = (w * 0.4, w * 0.6);
    match name {
        "ContainerAnimationStartPosition" => Some(-i1),
        "ContainerAnimationEndPosition" => Some(i1 * 3.0),
        "Container2AnimationStartPosition" => Some(i2 * -1.5),
        "Container2AnimationEndPosition" => Some(i2 * 1.66),
        "ContainerAnimationMidPosition" => Some(0.0),
        _ => None,
    }
}
/// 关键帧 Value：{Binding … Path=TemplateSettings.X} 或数字字面量
fn resolve_ts(w: f32, e: &str) -> Option<f32> {
    let tag = "Path=TemplateSettings.";
    if let Some(i) = e.find(tag) {
        let rest = &e[i + tag.len()..];
        let name = rest.split(|c: char| c == '}' || c == ',' || c.is_whitespace()).next().unwrap_or("");
        return tset(w, name);
    }
    e.trim().parse::<f32>().ok()
}

impl ProgressBar {
    pub fn new(width: f32, indeterminate: bool) -> ProgressBar {
        // Maximum：样式 Setter（ProgressBar.xaml:9）
        let maximum = setter(PS, "Maximum").and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(1.0);
        ProgressBar {
            width, minimum: 0.0, maximum, value: 0.0, indeterminate, show_paused: false, show_error: false, rect: Rect::default(),
            st: "", from_st: "", t_st: 0.0, shown: 0.0, rep_from: 0.0, t_rep: -1000.0, fill: None, fill2: None, tx2_base: 0.0, anim_until: 0.0, mask: None,
        }
    }
    /// RangeBase.Value：夹到 [Minimum, Maximum]
    pub fn set_value(&mut self, v: f64) { self.value = v.max(self.minimum).min(self.maximum); }
    /// 直接处于当前属性对应的状态，并已在该状态里停留 phase 秒（不播放之前的过渡；headless 出图用）
    pub fn settle(&mut self, now: f64, phase: f64) {
        self.st = self.target();
        self.from_st = self.st;
        self.t_st = now - phase;
        self.shown = self.value;
        self.fill = None;
        self.fill2 = None;
        self.tx2_base = 0.0;
        self.anim_until = 0.0;
        self.t_rep = -1000.0;
    }
    fn target(&self) -> &'static str {
        if self.indeterminate {
            if self.show_error { "IndeterminateError" } else if self.show_paused { "IndeterminatePaused" } else { "Indeterminate" }
        } else if self.show_error { "Error" } else if self.show_paused { "Paused" } else { "Determinate" }
    }
    /// 确定指示条宽（未取整）；w = 可用宽（控件宽 − Padding − 取整后的左右边框）
    fn det_width(&self, v: f64, w: f32) -> f32 {
        let span = self.maximum - self.minimum;
        if span.abs() > f64::EPSILON { (w as f64 / span * (v - self.minimum)) as f32 } else { 0.0 }
    }
    fn inner_w(&self, cx: &Ctx) -> f32 {
        let s = cx.scale;
        let bt = lr_thick(thick_v(cx, ev(cx, PS, attr(PS, "ProgressBarRoot", "BorderThickness"))), s);
        let pad = thick_v(cx, ev(cx, PS, attr(PS, "ProgressBarRoot", "Padding")));
        (self.rect.w - (pad[0] + pad[2]) - (bt[0] + bt[2])).max(0.0)
    }
    fn det_color(&self, cx: &Ctx, now: f64) -> u32 {
        if let Some(a) = &self.fill { if a.active(now) { return a.at(now); } }
        match self.st { "Paused" | "Error" => to_color(cx, self.st, DET).map(|c| c.0).unwrap_or_else(|| fg(cx)), _ => fg(cx) }
    }
    fn ind2_color(&self, cx: &Ctx, now: f64) -> u32 {
        if let Some(a) = &self.fill2 { if a.active(now) { return a.at(now); } }
        match self.st { "IndeterminatePaused" | "IndeterminateError" => to_color(cx, self.st, IND2).map(|c| c.0).unwrap_or_else(|| fg(cx)), _ => fg(cx) }
    }
    /// 不确定指示条的 (TranslateX1, TranslateX2, Opacity1, Opacity2)
    fn indet_pose(&self, cx: &Ctx, now: f64) -> (f32, f32, f32, f32) {
        let w = self.rect.w;
        let t = (now - self.t_st).max(0.0);
        let o1 = opacity(self.st, IND1);
        let o2 = opacity(self.st, IND2);
        match self.st {
            "Indeterminate" => {
                let back = self.from_st == "IndeterminatePaused" || self.from_st == "IndeterminateError";
                let tdur = if back { time_of(cx, BACK_TO_INDET_DUR) } else { 0.0 };
                if back && t < tdur {
                    // 过渡期间：Indicator1 Opacity 离散为 0（:44-46）、Indicator2 从当前位置滑到 ContainerAnimationEndPosition
                    let tx2 = kf_eval(cx, &BACK_TO_INDET_TX2, self.tx2_base, t, &|e: &str| resolve_ts(w, e));
                    return (0.0, tx2, 0.0, o2);
                }
                // 过渡结束后 Indeterminate 的 Storyboard 开始循环（RepeatBehavior=Forever，:99）
                let a1 = find_anim(PS, "Indeterminate", IND1, TX);
                let a2 = find_anim(PS, "Indeterminate", IND2, TX);
                let p1 = a1.map(|a| kf_end(cx, a.frames)).unwrap_or(0.0);
                let p2 = a2.map(|a| kf_end(cx, a.frames)).unwrap_or(0.0);
                let period = p1.max(p2);
                let tl = if period > 0.0 { (t - tdur).rem_euclid(period) } else { 0.0 };
                let tx1 = a1.map(|a| kf_eval(cx, a.frames, 0.0, tl, &|e: &str| resolve_ts(w, e))).unwrap_or(0.0);
                let tx2 = a2.map(|a| kf_eval(cx, a.frames, 0.0, tl, &|e: &str| resolve_ts(w, e))).unwrap_or(0.0);
                (tx1, tx2, o1, o2)
            }
            "IndeterminatePaused" | "IndeterminateError" => {
                let a2 = find_anim(PS, self.st, IND2, TX);
                let tx2 = a2.map(|a| kf_eval(cx, a.frames, self.tx2_base, t, &|e: &str| resolve_ts(w, e))).unwrap_or(self.tx2_base);
                (0.0, tx2, o1, o2)
            }
            _ => (0.0, 0.0, o1, o2),
        }
    }
    fn rep_offset(&self, now: f64) -> f32 {
        let t = now - self.t_rep;
        if t < 0.0 || t >= REPOSITION_DUR { return 0.0; }
        self.rep_from * (1.0 - bezier_ease(REPOSITION_SPLINE, (t / REPOSITION_DUR) as f32))
    }
    /// 属性变化 → 视觉状态与过渡（在绘制时按 cx.now 执行，见交付说明）
    fn sync(&mut self, cx: &Ctx) {
        let now = cx.now;
        if self.st.is_empty() {
            self.settle(now, if self.indeterminate { 0.0 } else { 1000.0 });
            return;
        }
        let to = self.target();
        if to != self.st {
            // 起点 = 切换那一刻的当前值（ColorAnimation 无 From；关键帧从当前值起算）
            let cur = self.det_color(cx, now);
            let cur2 = self.ind2_color(cx, now);
            let tx2 = self.indet_pose(cx, now).1;
            let from = self.st;
            self.from_st = from;
            self.st = to;
            self.t_st = now;
            self.tx2_base = tx2;
            self.anim_until = now;
            self.fill = None;
            self.fill2 = None;
            if cx.anim {
                match to {
                    "Paused" | "Error" => {
                        if let Some((c, d)) = to_color(cx, to, DET) { self.fill = Some(ColorAnim { from: cur, to: c, start: now, dur: d }); }
                    }
                    "Determinate" if from == "Paused" || from == "Error" => {
                        let d = time_of(cx, BACK_TO_DET_DUR);
                        self.fill = Some(ColorAnim { from: cur, to: fg(cx), start: now, dur: d });
                    }
                    "IndeterminatePaused" | "IndeterminateError" => {
                        if let Some((c, d)) = to_color(cx, to, IND2) { self.fill2 = Some(ColorAnim { from: cur2, to: c, start: now, dur: d }); }
                        if let Some(a) = find_anim(PS, to, IND2, TX) { self.anim_until = now + kf_end(cx, a.frames); }
                    }
                    _ => {}
                }
            } else {
                // 关闭动画 / 刚切到本页：直接处于终态
                self.t_st = now - 1000.0;
            }
            for c in [self.fill, self.fill2].iter().flatten() { self.anim_until = self.anim_until.max(c.start + c.dur); }
        }
        if self.value != self.shown {
            let w = self.inner_w(cx);
            if !self.indeterminate && w > 0.0 && cx.anim {
                let dw = self.det_width(self.value, w) - self.det_width(self.shown, w);
                match self.st {
                    // Updating→Determinate / UpdatingError→Error 的 RepositionThemeAnimation（:19-27）
                    "Determinate" | "Error" => { self.rep_from = -dw; self.t_rep = now; }
                    // Paused→Updating 停掉 Paused 的颜色动画，回到 Paused 时从基础前景色重新起算（按 VisualStateManager 语义推导）
                    "Paused" => {
                        if let Some((c, d)) = to_color(cx, "Paused", DET) {
                            self.fill = Some(ColorAnim { from: fg(cx), to: c, start: now, dur: d });
                            self.anim_until = self.anim_until.max(now + d);
                        }
                    }
                    _ => {}
                }
            }
            self.shown = self.value;
        }
    }
    fn animating_impl(&self, now: f64) -> bool {
        self.st == "Indeterminate" || now < self.anim_until || (now - self.t_rep) < REPOSITION_DUR
    }
    /// 圆角矩形；越出 ClipRect 时按裁剪层绘制
    fn fill_clipped(&mut self, cv: &mut Canvas, r: Rect, rx: f32, b: &Brush, clip: Rect) {
        if r.x >= clip.x - 1e-3 && r.right() <= clip.right() + 1e-3 {
            fill_rrect(cv, r, rx, b);
            return;
        }
        let key: MaskKey = (cv.pm.width(), cv.pm.height(), cv.off.0.to_bits(), cv.off.1.to_bits(), cv.scale.to_bits(), clip.x.to_bits(), clip.y.to_bits(), clip.w.to_bits(), clip.h.to_bits());
        let hit = matches!(&self.mask, Some((k, _)) if *k == key);
        if !hit { self.mask = cv.clip_mask(clip).map(|m| (key, m)); }
        let m = self.mask.as_ref().map(|(_, m)| m);
        fill_rrect_masked(cv, r, rx, b, m);
    }
    fn paint_impl(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.sync(cx);
        let s = cx.scale;
        let now = cx.now;
        let r = self.rect;
        let rp = |el: &str, prop: &str| -> Val { ev(cx, PS, attr(PS, el, prop)) };
        let bt = lr_thick(thick_v(cx, rp("ProgressBarRoot", "BorderThickness")), s);
        let pad = thick_v(cx, rp("ProgressBarRoot", "Padding"));
        let cr = corner_v(cx, rp("ProgressBarRoot", "CornerRadius"));
        let bb = brush_v(cx, rp("ProgressBarRoot", "BorderBrush"));
        paint_border(cv, &BorderSpec { rect: r, thickness: bt, corner: cr, background: None, border: bb.as_ref(), bg_outer: false });
        let inner = r.deflate(bt).deflate(pad);
        // 内层 Border.Clip = ClipRect（ProgressBar.cpp:200-212：LayoutRoot 尺寸减 Padding，坐标在内层 Border 里）
        let clip = Rect::new(inner.x + pad[0], inner.y + pad[1], (r.w - pad[0] - pad[2]).max(0.0), (r.h - pad[1] - pad[3]).max(0.0));
        // Grid Height = MinHeight（:157），在内层 Border 里竖直居中
        let gh = cx.res.v_num(sp(cx, PS, "MinHeight")).unwrap_or(0.0);
        let grid = Rect::new(inner.x, lr(inner.y + (inner.h - gh) * 0.5, s), inner.w, gh);
        let st = self.st;
        // 轨道：Height = ProgressBarTrackHeight，竖直居中；RadiusX/Y 绑定 Source={StaticResource ProgressBarTrackCornerRadius}（:158，
        // res::eval 不支持 Binding Source，按其引用的资源键读取）
        let th = cx.res.v_num(rp(TRACK, "Height")).unwrap_or(0.0);
        let trk = Rect::new(grid.x, lr(grid.y + (grid.h - th) * 0.5, s), grid.w, th);
        let trx = corner_k(cx, "ProgressBarTrackCornerRadius")[0];
        let top = opacity(st, TRACK);
        if top > 0.0 {
            if let Some(b) = brush_v(cx, rp(TRACK, "Fill")) { fill_rrect(cv, trk, trx, &with_opacity(&b, top)); }
        }
        // 指示条 RadiusX/Y 绑定到控件自己的 CornerRadius（ProgressBar.xaml:163-169：{Binding CornerRadius, RelativeSource=TemplatedParent,
        // Converter=TopLeft/BottomRightCornerRadiusDoubleValueConverter}），即样式 Setter 的 ProgressBarCornerRadius 1.5（:12）——两端是圆头。
        // res::eval 不支持 RelativeSource 绑定，这里按绑定目标直接取控件的 CornerRadius（TopLeft）。
        let rx = cx.res.v_corner(ev(cx, PS, setter(PS, "CornerRadius"))).map(|c| c[0]).unwrap_or(cr[0]);
        let maxw = (r.w - (pad[0] + pad[2]) - (bt[0] + bt[2])).max(0.0);
        let dop = opacity(st, DET);
        if !self.indeterminate && dop > 0.0 {
            let w = lr(self.det_width(self.value, maxw), s);
            let det = Rect::new(grid.x + self.rep_offset(now), grid.y, w, grid.h);
            let c = mul_alpha(self.det_color(cx, now), dop);
            if det.w > 0.0 { self.fill_clipped(cv, det, rx, &Brush::Solid(c), clip); }
        }
        if self.indeterminate {
            let (t1, t2, o1, o2) = self.indet_pose(cx, now);
            let w1 = lr(maxw * 0.4, s);
            let w2 = lr(if self.show_paused || self.show_error { maxw } else { maxw * 0.6 }, s);
            let base = fg(cx);
            if o1 > 0.0 { self.fill_clipped(cv, Rect::new(grid.x + t1, grid.y, w1, grid.h), rx, &Brush::Solid(mul_alpha(base, o1)), clip); }
            if o2 > 0.0 {
                let c2 = self.ind2_color(cx, now);
                self.fill_clipped(cv, Rect::new(grid.x + t2, grid.y, w2, grid.h), rx, &Brush::Solid(mul_alpha(c2, o2)), clip);
            }
        }
    }
}

impl crate::ext::Control for ProgressBar {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let h = cx.res.v_num(sp(cx, PS, "MinHeight")).unwrap_or(0.0);
        (lr(self.width, cx.scale), lr(h, cx.scale))
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.paint_impl(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).t(self.value).t(self.minimum).t(self.maximum).b(self.indeterminate).b(self.show_paused).b(self.show_error)
            .s(self.st).t(self.t_st).t(self.t_rep);
        v.anim(self.animating_impl(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool { self.animating_impl(now) }
    /// IsTabStop=False（:10），纯展示
    fn interactive(&self) -> bool { false }
}

/// 状态图（ext_b::controls_matrix）
pub fn matrix(cx: &Ctx, shots: &mut Vec<super::Shot>) {
    let now = cx.now;
    for (tag, paused, error) in [("determinate", false, false), ("paused", true, false), ("error", false, true)] {
        let mut p = ProgressBar::new(130.0, false);
        p.set_value(50.0);
        p.show_paused = paused;
        p.show_error = error;
        p.settle(now, 1000.0);
        shots.push(super::Shot { name: format!("progressbar_{tag}"), ctl: Box::new(p) });
    }
    for (tag, phase) in [("t0250", 0.25), ("t0750", 0.75), ("t1250", 1.25), ("t1750", 1.75)] {
        let mut p = ProgressBar::new(130.0, true);
        p.settle(now, phase);
        shots.push(super::Shot { name: format!("progressbar_indeterminate_{tag}"), ctl: Box::new(p) });
    }
    for (tag, paused, error) in [("paused", true, false), ("error", false, true)] {
        let mut p = ProgressBar::new(130.0, true);
        p.show_paused = paused;
        p.show_error = error;
        p.settle(now, 1000.0);
        shots.push(super::Shot { name: format!("progressbar_indeterminate_{tag}"), ctl: Box::new(p) });
    }
}
