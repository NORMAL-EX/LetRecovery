//! 动画语义：KeySpline / CubicBezier 缓动、XAML 时间解析、BrushTransition。
use crate::res::Brush;

pub fn parse_duration(s: &str) -> Option<f64> {
    let p: Vec<&str> = s.trim().split(':').collect();
    match p.len() {
        3 => Some(p[0].parse::<f64>().ok()? * 3600.0 + p[1].parse::<f64>().ok()? * 60.0 + p[2].parse::<f64>().ok()?),
        1 => p[0].parse().ok(),
        _ => None,
    }
}
/// 三次贝塞尔缓动（端点 (0,0)/(1,1)，控制点 (x1,y1),(x2,y2)）：二分求 x(t)=x，返回 y(t)。XAML KeySpline 与 Composition CubicBezier 同义。
pub fn bezier_ease(c: [f32; 4], x: f32) -> f32 {
    if x <= 0.0 { return 0.0; }
    if x >= 1.0 { return 1.0; }
    let (x1, y1, x2, y2) = (c[0] as f64, c[1] as f64, c[2] as f64, c[3] as f64);
    let bx = |t: f64| 3.0 * (1.0 - t) * (1.0 - t) * t * x1 + 3.0 * (1.0 - t) * t * t * x2 + t * t * t;
    let by = |t: f64| 3.0 * (1.0 - t) * (1.0 - t) * t * y1 + 3.0 * (1.0 - t) * t * t * y2 + t * t * t;
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..64 { let m = 0.5 * (lo + hi); if bx(m) < x as f64 { lo = m } else { hi = m } }
    by(0.5 * (lo + hi)) as f32
}
/// ARGB 各通道（含 A，非预乘）在 sRGB 编码空间线性插值 —— CompositionColorSpace_Rgb（SharedTransitionAnimations.cpp:111）。
pub fn lerp_argb(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0u32;
    for s in [24u32, 16, 8, 0] {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        out |= ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << s;
    }
    out
}
#[derive(Clone, Copy, Debug)]
pub struct ColorAnim { pub from: u32, pub to: u32, pub start: f64, pub dur: f64 }
impl ColorAnim {
    pub fn at(&self, now: f64) -> u32 {
        if self.dur <= 0.0 { return self.to; }
        lerp_argb(self.from, self.to, ((now - self.start) / self.dur).clamp(0.0, 1.0) as f32)
    }
    pub fn active(&self, now: f64) -> bool { now < self.start + self.dur }
}
/// BrushTransition：仅 SolidColorBrush→SolidColorBrush 过渡；线性缓动（SharedTransitionAnimations.cpp:14-16,139）；
/// 中断时从当前动画值继续（WUCBrushManager.cpp:588-590 清空起始值）。
#[derive(Default, Clone, Debug)]
pub struct BrushTrans { target: Option<Brush>, anim: Option<ColorAnim> }
impl BrushTrans {
    pub fn update(&mut self, target: Option<Brush>, dur: f64, now: f64, enabled: bool) {
        if self.target == target { return; }
        let from = match &self.anim { Some(a) if a.active(now) => Some(a.at(now)), _ => self.target.as_ref().and_then(|b| b.solid()) };
        let to = target.as_ref().and_then(|b| b.solid());
        self.anim = match (from, to) {
            (Some(f), Some(t)) if self.target.is_some() && dur > 0.0 && enabled => Some(ColorAnim { from: f, to: t, start: now, dur }),
            _ => None,
        };
        self.target = target;
    }
    pub fn current(&self, now: f64) -> Option<Brush> {
        match &self.anim { Some(a) if a.active(now) => Some(Brush::Solid(a.at(now))), _ => self.target.clone() }
    }
    pub fn animating(&self, now: f64) -> bool { self.anim.map(|a| a.active(now)).unwrap_or(false) }
}
