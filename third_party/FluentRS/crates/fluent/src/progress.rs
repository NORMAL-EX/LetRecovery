//! ProgressRing —— controls/dev/ProgressRing（ProgressRing.xaml / ProgressRing_themeresources.xaml / ProgressRing.cpp）。
//! 模板只有 AnimatedVisualPlayer（Stretch=Fill）；视觉由 tools/lottie2rs.py 从 AnimatedVisuals/ProgressRing{Indeterminate,Determinate}.cpp 转换。
//! 不确定模式：PlayAsync(0, 1, loop=true)（ProgressRing.cpp:338-341）；确定模式：值增大时 PlayAsync(from, to)，减小时 SetProgress(to)
//! （ProgressRing.cpp:305-325）；IsActive=false → Inactive 状态 LayoutRoot.Opacity=0（ProgressRing.xaml:20-24）。
//! 主题色经 _theme 属性集传入 Foreground / Background（ProgressRing.cpp:259-300）。
use crate::canvas::Canvas;
use crate::geom::Rect;
use crate::gen::anim_ring_determinate::PROGRESS_RING_DETERMINATE as DET;
use crate::gen::anim_ring_indeterminate::PROGRESS_RING_INDETERMINATE as IND;
use crate::gen::tokens;
use crate::lottie::AnimatedVisual;
use crate::res::*;
use crate::ui::*;

const PRS: &StyleDef = &tokens::STYLE_PROGRESS_RING;

pub struct ProgressRing {
    pub rect: Rect, pub active: bool, pub indeterminate: bool, pub value: f32, pub min: f32, pub max: f32,
    /// 外部指定的尺寸（Width=Height）；None 时用样式 Setter（32）
    pub size: Option<f32>,
    t0: f64, seg: Option<(f32, f32, f64)>, prog: f32, old: f32,
}
impl ProgressRing {
    pub fn new(indeterminate: bool) -> ProgressRing {
        ProgressRing { rect: Rect::default(), active: true, indeterminate, value: 0.0, min: 0.0, max: 100.0, size: None, t0: 0.0, seg: None, prog: 0.0, old: 0.0 }
    }
    fn av(&self) -> &'static AnimatedVisual { if self.indeterminate { &IND } else { &DET } }
    fn num(cx: &Ctx, prop: &str) -> f32 { cx.res.v_num(cx.res.eval(setter(PRS, prop).unwrap_or(""), PRS, &|_| None)).unwrap_or(0.0) }
    pub fn measure(&self, cx: &Ctx) -> (f32, f32) {
        let (w, h) = match self.size { Some(s) => (s, s), None => (Self::num(cx, "Width"), Self::num(cx, "Height")) };
        (w.max(Self::num(cx, "MinWidth")), h.max(Self::num(cx, "MinHeight")))
    }
    /// 设置 Value（确定模式）：UpdateLottieProgress（ProgressRing.cpp:305-325）
    pub fn set_value(&mut self, v: f32, now: f64, anim: bool) {
        let v = v.clamp(self.min, self.max);
        let range = self.max - self.min;
        if range <= 0.0 { return; }
        let from = (self.old - self.min) / range;
        let to = (v - self.min) / range;
        self.seg = if from < to && anim { Some((from, to, now)) } else { None };
        if self.seg.is_none() { self.prog = to; }
        self.value = v;
        self.old = v;
    }
    pub fn start(&mut self, now: f64) { self.t0 = now; }
    /// 当前播放进度（0..1）
    pub fn progress(&self, now: f64) -> f32 {
        let dur = self.av().duration().max(1e-6);
        if self.indeterminate { return (((now - self.t0) / dur).rem_euclid(1.0)) as f32; }
        match self.seg {
            // PlayAsync(from, to)：AnimatedVisualPlayer 以 PlaybackRate 1 线性播放，用时 = Duration × (to − from)
            Some((a, b, t0)) => { let len = (b - a).max(1e-6) as f64 * dur; a + (b - a) * (((now - t0) / len).clamp(0.0, 1.0) as f32) }
            None => self.prog,
        }
    }
    pub fn animating(&self, now: f64) -> bool {
        self.active && (self.indeterminate || self.seg.map(|(a, b, t0)| now < t0 + (b - a) as f64 * self.av().duration()).unwrap_or(false))
    }
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if !self.active { return; } // Inactive：LayoutRoot.Opacity = 0
        let fg = cx.res.v_brush(cx.res.eval(setter(PRS, "Foreground").unwrap_or(""), PRS, &|_| None)).and_then(|b| b.solid()).unwrap_or(0);
        let bg = cx.res.v_brush(cx.res.eval(setter(PRS, "Background").unwrap_or(""), PRS, &|_| None)).and_then(|b| b.solid()).unwrap_or(0);
        let av = self.av();
        let r = self.rect;
        // Stretch=Fill：横纵分别缩放到控件尺寸
        let xf = cv.xf().pre_translate(r.x, r.y).pre_scale(r.w / av.size[0], r.h / av.size[1]);
        av.render_ex(cv, xf, self.progress(cx.now), fg, bg);
    }
}

impl ProgressRing {
    pub fn vis(&self, v: &mut crate::vis::V, now: f64) {
        v.r(self.rect).b(self.active).b(self.indeterminate).f(if self.active { self.progress(now) } else { 0.0 }).b(self.animating(now));
    }
}
