//! Steps（步骤条）：横向 / 纵向；完成（强调色 + 对勾）、进行中（强调色 + 序号）、等待（描边 + 序号）、出错（红色 + ✕）；
//! 当前步变化时连线的强调色“流过去”（300 ms）、圆点颜色渐变（200 ms）。可设为可点击（点已完成的步骤回退）。
use super::draw;
use super::ui::{Resp, Ui};
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::Rect;
use crate::ui::{lr, Ctx, Host, Input};
use crate::vis::V;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum StepStatus { Wait, Process, Finish, Error }

const DOT: f32 = 28.0;
const ANIM: f64 = 0.3;
/// 两步之间至少这么宽：连线两头各空 12，线长 12
const LEAST_GAP: f32 = 36.0;

pub struct StepsW {
    pub titles: Vec<String>,
    pub descs: Vec<String>,
    pub current: usize,
    pub error: bool,
    pub vertical: bool,
    pub clickable: bool,
    pub rect: Rect,
    prev: usize,
    t_change: f64,
    over: Option<usize>,
    pressed: Option<usize>,
    changed: bool,
    enabled: bool,
    widths: Vec<f32>,
    /// 淡出开始的时刻（LetRecovery 补丁 0003 第 18 项，`fade_out`）；之后 FADE_OUT 秒内整条淡出，淡完不再显示
    fade_out: Option<f64>,
    /// 淡出期间整条步骤条画在这一层里（只画一次），每帧只改合成透明度，页面不重画
    layers: Vec<crate::ext::CompLayer>,
}
/// 步骤条淡出时长（与信息栏关闭的淡出相同：FadeOutThemeAnimation 167 ms 线性）
const FADE_OUT: f64 = 0.167;
impl StepsW {
    pub fn new(titles: Vec<String>, current: usize) -> StepsW {
        StepsW { titles, descs: Vec::new(), current, error: false, vertical: false, clickable: false, rect: Rect::default(), prev: current, t_change: -10.0, over: None, pressed: None, changed: false, enabled: true, widths: Vec::new(), fade_out: None, layers: Vec::new() }
    }
    pub fn set_current(&mut self, c: usize, now: f64) { if c != self.current { self.prev = self.current; self.current = c; self.t_change = now; } }
    /// 淡出已经开始（含已淡完）：页面上不再画这条
    fn faded(&self, now: f64) -> bool { self.fade_out.map(|t0| now >= t0).unwrap_or(false) }
    /// 正在淡出
    fn fading(&self, now: f64) -> bool { self.fade_out.map(|t0| now >= t0 && now - t0 < FADE_OUT).unwrap_or(false) }
    fn status(&self, i: usize) -> StepStatus { if i < self.current { StepStatus::Finish } else if i == self.current { if self.error { StepStatus::Error } else { StepStatus::Process } } else { StepStatus::Wait } }
    fn p(&self, now: f64) -> f32 { crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], (((now - self.t_change) / ANIM) as f32).clamp(0.0, 1.0)) }
    /// 每步占哪一块（也是命中区域）。横着排时平分；平分以后有一步的文字放不下，就按文字长短分，中间的连线一样长，最后一步的文字正好到右边。
    /// 全加起来也放不下时还是平分，文字末尾省略（LetRecovery 补丁 0009）
    fn cells(&self) -> Vec<Rect> {
        let n = self.titles.len().max(1);
        let r = self.rect;
        if self.vertical {
            let h = r.h / n as f32;
            return (0..n).map(|i| Rect::new(r.x, r.y + i as f32 * h, r.w, h)).collect();
        }
        let w = r.w / n as f32;
        let need: Vec<f32> = self.widths.iter().map(|title| DOT + 8.0 + title).collect();
        let gap = (r.w - need.iter().sum::<f32>()) / (n.max(2) - 1) as f32;
        if need.len() != n || gap < LEAST_GAP || need.iter().all(|x| x + 12.0 <= w) {
            return (0..n).map(|i| Rect::new(r.x + i as f32 * w, r.y, w, r.h)).collect();
        }
        let mut x = r.x;
        need.iter().map(|own| { let c = Rect::new(x, r.y, own + gap, r.h); x += own + gap; c }).collect()
    }
    fn dot_colors(&self, cx: &Ctx, st: StepStatus) -> (u32, u32, u32) {
        let acc = draw::accent(cx);
        let on = draw::col(cx, "TextOnAccentFillColorPrimaryBrush", 0xFFFFFFFF);
        match st {
            StepStatus::Finish | StepStatus::Process => (acc, 0, on),
            StepStatus::Error => { let (c, f) = super::misc::Severity::Error.colors(cx); (c, 0, f) }
            StepStatus::Wait => (draw::col(cx, "ControlAltFillColorSecondaryBrush", 0x06000000), draw::col(cx, "ControlStrongStrokeColorDefaultBrush", 0x72000000), draw::col(cx, "TextFillColorSecondaryBrush", 0x9E000000)),
        }
    }
    fn paint_dot(&self, cv: &mut Canvas, cx: &Ctx, x: f32, y: f32, i: usize, now: f64) {
        let st = self.status(i);
        let p = self.p(now);
        // 状态切换的渐变：从旧状态颜色过渡
        let old = if i < self.prev { StepStatus::Finish } else if i == self.prev { StepStatus::Process } else { StepStatus::Wait };
        let (bg, br, fg) = self.dot_colors(cx, st);
        let (bg0, br0, _) = self.dot_colors(cx, old);
        let k = ((p - 0.3) / 0.7).clamp(0.0, 1.0);
        let (bg, br) = if old != st && p < 1.0 { (draw::lerp(bg0, bg, k), draw::lerp(br0, br, k)) } else { (bg, br) };
        let c = (x + DOT * 0.5, y + DOT * 0.5);
        if self.over == Some(i) && self.clickable && i < self.current { draw::fill_circle(cv, c.0, c.1, DOT * 0.5 + 4.0, draw::col(cx, "SubtleFillColorSecondaryBrush", 0x09000000)); }
        draw::fill_circle(cv, c.0, c.1, DOT * 0.5, bg);
        if br >> 24 != 0 { draw::stroke_circle(cv, c.0, c.1, DOT * 0.5, draw::hair(cx.scale), br); }
        match st {
            StepStatus::Finish => draw::check(cv, c.0, c.1 + 0.5, 12.0, 1.6, fg),
            StepStatus::Error => draw::cross(cv, c.0, c.1, 8.0, 1.6, fg),
            // 序号按数字字形的实际上下边界居中（按行盒居中会偏下）
            _ => { let t = (i + 1).to_string(); draw::text_center_ink(cv, cx, &t, c.0, c.1, 14.0, 600, fg); }
        }
    }
}
impl StepsW { fn at(&self, x: f32, y: f32) -> Option<usize> { self.cells().iter().position(|c| c.contains(x, y)) } }
impl StepsW {
    fn paint_body(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let now = cx.now;
        let s = cx.scale;
        let n = self.titles.len();
        if n == 0 { return; }
        let acc = draw::accent(cx);
        let line = draw::col(cx, "ControlStrongStrokeColorDisabledBrush", 0x37000000);
        let fg = draw::col(cx, "TextFillColorPrimaryBrush", 0xE4000000);
        let fg2 = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E000000);
        let crit = super::misc::Severity::Error.colors(cx).0;
        let p = self.p(now);
        // 连线进度：从旧的当前步流到新的当前步
        let (a, b) = (self.prev.min(n) as f32, self.current.min(n) as f32);
        let fill_to = a + (b - a) * p;
        let t = lr(1.5, s).max(1.0 / s);
        let cells = self.cells();
        for i in 0..n {
            let c = cells[i];
            let st = self.status(i);
            let tc = match st { StepStatus::Process => fg, StepStatus::Finish => fg, StepStatus::Error => crit, StepStatus::Wait => fg2 };
            let tw = if st == StepStatus::Process { 600 } else { 400 };
            if self.vertical {
                let (x, y) = (c.x, c.y);
                self.paint_dot(cv, cx, x, y, i, now);
                draw::text_vc(cv, cx, &self.titles[i], x + DOT + 12.0, y, DOT, 14.0, tw, tc);
                if let Some(d) = self.descs.get(i) { if !d.is_empty() { draw::text(cv, cx, d, x + DOT + 12.0, y + DOT, 12.0, 400, fg2); } }
                if i + 1 < n {
                    let (lx, y0, y1) = (x + DOT * 0.5 - t * 0.5, y + DOT + 4.0, c.bottom() - 4.0);
                    draw::fill_rrect(cv, Rect::new(lx, y0, t, (y1 - y0).max(0.0)), t * 0.5, line);
                    let f = (fill_to - i as f32).clamp(0.0, 1.0);
                    if f > 0.0 { draw::fill_rrect(cv, Rect::new(lx, y0, t, (y1 - y0).max(0.0) * f), t * 0.5, acc); }
                }
            } else {
                let x = c.x;
                let y = c.y;
                self.paint_dot(cv, cx, x, y, i, now);
                let tx = x + DOT + 8.0;
                let maxw = (c.w - DOT - 8.0 - 12.0).max(0.0);
                draw::text_ellipsis(cv, cx, &self.titles[i], tx, y, DOT, maxw, 14.0, tw, tc);
                if let Some(d) = self.descs.get(i) { if !d.is_empty() { draw::text_ellipsis(cv, cx, d, tx, y + DOT - 2.0, 20.0, maxw, 12.0, 400, fg2); } }
                if i + 1 < n {
                    let titw = self.widths.get(i).copied().unwrap_or(0.0).min(maxw);
                    let x0 = tx + titw + 12.0;
                    let x1 = cells[i + 1].x - 12.0;
                    if x1 > x0 {
                        let ly = lr(y + DOT * 0.5, s) - t * 0.5;
                        draw::fill_rrect(cv, Rect::new(x0, ly, x1 - x0, t), t * 0.5, line);
                        let f = (fill_to - i as f32).clamp(0.0, 1.0);
                        if f > 0.0 { draw::fill_rrect(cv, Rect::new(x0, ly, (x1 - x0) * f, t), t * 0.5, acc); }
                    }
                }
            }
        }
    }
}
impl Control for StepsW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.widths = self.titles.iter().map(|t| draw::text_w(cx, t, 14.0, 600)).collect();
        let has_desc = self.descs.iter().any(|d| !d.is_empty());
        if self.vertical {
            let per = if has_desc { 64.0 } else { 48.0 };
            (240.0, per * self.titles.len() as f32)
        } else {
            let w: f32 = self.widths.iter().sum::<f32>() + self.titles.len() as f32 * (DOT + 8.0 + 48.0);
            (w, DOT + if has_desc { 22.0 } else { 0.0 })
        }
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) { let (w, h) = self.measure(cx); (if self.vertical { w } else if avail.is_finite() { avail.max(w.min(avail)) } else { w }, h) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { self.clickable && self.fade_out.is_none() }
    fn bounds(&self) -> Rect { crate::vis::inflate(self.rect, 6.0) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        // 淡出开始后页面上这块是空的：淡出期间整条在合成层里（update_layers），淡完就不显示了
        if self.faded(cx.now) { return; }
        self.paint_body(cv, cx);
    }
    fn update_layers(&mut self, cx: &Ctx) {
        if !self.fading(cx.now) { if !self.layers.is_empty() { self.layers.clear(); } return; }
        if !self.layers.is_empty() { return; }
        let s = cx.scale;
        let r = self.bounds();
        let (x0, y0) = ((r.x * s).floor(), (r.y * s).floor());
        let (w, h) = (((r.right() * s).ceil() - x0).max(1.0) as u32, ((r.bottom() * s).ceil() - y0).max(1.0) as u32);
        let mut cv = Canvas::new(w, h, s);
        cv.off = (x0, y0);
        self.paint_body(&mut cv, cx);
        let mut l = crate::ext::CompLayer::new();
        l.cv = cv;
        l.parts = vec![([0, 0, w as i32, h as i32], (0, 0))];
        l.anchor = (x0 / s, y0 / s);
        l.clip = Rect::new(x0 / s, y0 / s, w as f32 / s, h as f32 / s);
        l.dirty = vec![[0, 0, w as i32, h as i32]];
        self.layers = vec![l];
    }
    fn comp_layers(&self) -> &[crate::ext::CompLayer] { &self.layers }
    fn comp_layers_mut(&mut self) -> &mut [crate::ext::CompLayer] { &mut self.layers }
    fn layer_opacity(&self, _k: usize, now: f64) -> f32 { self.fade_out.map(|t0| (1.0 - ((now - t0) / FADE_OUT) as f32).clamp(0.0, 1.0)).unwrap_or(1.0) }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).u(self.current as u64).u(self.prev as u64).b(self.error).b(self.vertical).b(self.clickable).u(self.over.map(|x| x as u64 + 1).unwrap_or(0)).b(self.enabled);
        for t in &self.titles { v.s(t); }
        for d in &self.descs { v.s(d); }
        // 淡出：只在开始的那一帧变（页面这块擦掉一次），之后透明度变化只在合成里，不让页面每帧重画
        v.b(self.faded(cx.now));
        v.anim(cx.now - self.t_change < ANIM + 0.02, cx.now);
    }
    fn animating(&self, now: f64) -> bool { now - self.t_change < ANIM + 0.02 || self.fade_out.map(|t0| now - t0 < FADE_OUT + 0.02).unwrap_or(false) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if !self.clickable || !self.enabled || self.fade_out.is_some() { return false; }
                match *e {
            Input::Move(x, y) => { self.over = self.at(x, y); false }
            Input::Down(x, y, _) => { self.pressed = self.at(x, y); false }
            Input::Up(x, y) => {
                let p = self.pressed.take();
                if let Some(i) = p { if self.at(x, y) == Some(i) && i != self.current && i <= self.current { self.set_current(i, cx.now); self.changed = true; return true; } }
                false
            }
            Input::Leave => { self.over = None; self.pressed = None; false }
            _ => false,
        }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn cursor(&self, _cx: &Ctx, x: f32, y: f32) -> u8 { if self.clickable && self.cells().iter().enumerate().any(|(i, c)| i < self.current && c.contains(x, y)) { 2 } else { 0 } }
}

impl<'a> Ui<'a> {
    /// 步骤条：current 为当前步（从 0 开始；等于步数表示全部完成）。标题自动翻译。
    #[track_caller]
    pub fn steps(&mut self, current: &mut usize, titles: &[&str]) -> Resp<'_, 'a, StepsW> {
        let id = self.next_id();
        let now = self.cx.now;
        let ts: Vec<String> = titles.iter().map(|t| crate::i18n::tr(t)).collect();
        let (w, ev, fresh) = self.widget(id, || StepsW::new(ts.clone(), *current));
        if w.titles != ts { w.titles = ts; }
        if ev.changed { *current = w.current; } else if w.current != *current { if fresh { w.current = *current; w.prev = *current; } else { w.set_current(*current, now); } }
        Resp::new(self, id, ev)
    }
}
impl<'u, 'a> Resp<'u, 'a, StepsW> {
    /// 每步的说明文字（自动翻译）
    pub fn descriptions(mut self, d: &[&str]) -> Self { let v: Vec<String> = d.iter().map(|t| crate::i18n::tr(t)).collect(); if let Some(w) = self.w() { if w.descs != v { w.descs = v; } } self }
    /// 竖排
    pub fn vertical(mut self) -> Self { if let Some(w) = self.w() { w.vertical = true; } self }
    /// 当前步显示为出错
    pub fn error(mut self, on: bool) -> Self { if let Some(w) = self.w() { w.error = on; } self }
    /// 允许点已完成的步骤回退
    pub fn clickable(mut self) -> Self { if let Some(w) = self.w() { w.clickable = true; } self }
    /// 淡出（LetRecovery）：从 `start` 时刻起整条在 0.167 秒内淡出，淡完不再显示（仍占位置）；None = 正常显示。
    /// 淡出期间整条只画一次到合成层，每帧只改透明度，页面不重画
    pub fn fade_out(mut self, start: Option<f64>) -> Self {
        if let Some(w) = self.w() { if w.fade_out != start { w.fade_out = start; w.layers.clear(); w.over = None; w.pressed = None; } }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 文字宽度已经量好的步骤条，横着放进 `w` 宽的地方
    fn laid(widths: &[f32], w: f32) -> Vec<Rect> {
        let mut steps = StepsW::new(vec![String::new(); widths.len()], 0);
        steps.widths = widths.to_vec();
        steps.rect = Rect::new(0.0, 0.0, w, DOT);
        steps.cells()
    }

    #[test]
    fn long_titles_get_more_room() {
        // 放得下：平分
        assert!(laid(&[28.0, 56.0, 56.0, 70.0], 676.0).iter().all(|c| (c.w - 169.0).abs() < 0.01));
        // 有一步太长：谁都不截断，连线一样长，最后一步到右边
        let widths = [48.0, 60.0, 120.0, 112.0];
        let cells = laid(&widths, 648.0);
        let ends: Vec<f32> = cells.iter().zip(widths).map(|(c, title)| c.x + DOT + 8.0 + title).collect();
        let gaps: Vec<f32> = cells[1..].iter().zip(&ends).map(|(next, end)| next.x - end).collect();
        assert!(gaps.iter().all(|gap| *gap >= LEAST_GAP && (gap - gaps[0]).abs() < 0.01), "{gaps:?}");
        assert!((ends[3] - 648.0).abs() < 0.01);
        // 怎么都放不下：还是平分
        assert!(laid(&[200.0; 4], 648.0).iter().all(|c| (c.w - 162.0).abs() < 0.01));
    }
}
