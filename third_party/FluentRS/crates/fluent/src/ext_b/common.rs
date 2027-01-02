//! ext_b 公共工具（本目录私有）：样式表求值、XAML 关键帧动画语义、字形绘制、局部资源查找、形状填充。
//! 本文件不含任何样式数值：数值一律经 gen::tokens 的资源 / 样式表读取。
#![allow(dead_code)]
use crate::anim::{bezier_ease, parse_duration};
use crate::canvas::Canvas;
use crate::geom::{rounded_corners_path, Rect};
use crate::res::*;
use crate::text::IconSrc;
use crate::ui::*;
use tiny_skia::{FillRule, PathBuilder};

// ───────────────────────────── 样式表求值 ─────────────────────────────

/// 表达式求值：{ThemeResource 键} / {StaticResource 键} / {TemplateBinding 属性}（按 st 的 Setter 链）/ 字面量。
pub fn ev(cx: &Ctx, st: &'static StyleDef, e: Option<&'static str>) -> Val {
    match e { Some(e) => cx.res.eval(e, st, &|_| None), None => Val::None }
}
/// 同 ev，另带 TemplateBinding 来源 local（模板外层控件的属性，如 NumberBox 内嵌 TextBox 的属性绑到 NumberBox）与元素作用域资源 rl。
pub fn ev_ext(cx: &Ctx, st: &'static StyleDef, e: Option<&'static str>, local: &dyn Fn(&str) -> Option<&'static str>, rl: &dyn Fn(&str) -> Option<&'static str>) -> Val {
    match e { Some(e) => cx.res.eval_rl(e, st, local, rl), None => Val::None }
}
/// Style Setter（含 BasedOn 链与默认样式）的值
pub fn sp(cx: &Ctx, st: &'static StyleDef, prop: &str) -> Val { ev(cx, st, setter(st, prop)) }

/// 画刷：AcrylicBrush 用其 FallbackColor（应用内亚克力的模糊 / 噪点未实现，与 nav.rs:91-93 相同处理）
pub fn brush_r(cx: &Ctx, r: R) -> Option<Brush> {
    match r { R::Acrylic(a) => Some(Brush::Solid(cx.res.color(a.fallback))), r => cx.res.brush_of(r) }
}
pub fn brush_v(cx: &Ctx, v: Val) -> Option<Brush> {
    match v { Val::R(r) => brush_r(cx, r), other => cx.res.v_brush(other) }
}
pub fn color_v(cx: &Ctx, v: Val) -> u32 { brush_v(cx, v).and_then(|b| b.solid()).unwrap_or(0) }
pub fn brush_k(cx: &Ctx, key: &str) -> Option<Brush> { cx.res.get(key).and_then(|r| brush_r(cx, r)) }
pub fn color_k(cx: &Ctx, key: &str) -> u32 { brush_k(cx, key).and_then(|b| b.solid()).unwrap_or(0) }
pub fn num_k(cx: &Ctx, key: &str) -> f32 { cx.res.num(key).unwrap_or(0.0) }
pub fn thick_v(cx: &Ctx, v: Val) -> [f32; 4] { cx.res.v_thick(v).unwrap_or([0.0; 4]) }
pub fn corner_v(cx: &Ctx, v: Val) -> [f32; 4] { cx.res.v_corner(v).unwrap_or([0.0; 4]) }
pub fn thick_k(cx: &Ctx, key: &str) -> [f32; 4] { cx.res.get(key).and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]) }
pub fn corner_k(cx: &Ctx, key: &str) -> [f32; 4] { cx.res.get(key).and_then(|r| cx.res.v_corner(Val::R(r))).unwrap_or([0.0; 4]) }
/// 乘不透明度（Shape.Opacity 作用在单一纯色填充上，等价于乘颜色的 alpha）
pub fn with_opacity(b: &Brush, op: f32) -> Brush {
    match b {
        Brush::Solid(c) => Brush::Solid(mul_alpha(*c, op)),
        Brush::Grad(g) => { let mut g2 = g.clone(); for s in g2.stops.iter_mut() { s.1 = mul_alpha(s.1, op); } Brush::Grad(g2) }
    }
}

/// 模板局部资源（<X.Resources> 的主题字典别名，tokens::LOCALRES_*）：先按当前主题字典键（浅色 "Light"、深色 "Default"）查，
/// 深色再查 "Dark"（XAML 主题字典里 "Dark" 与 "Default" 同义；NumberBox.xaml:65-104 用的是 "Dark"）。
pub fn local_res_th(t: &'static [LocalRes], owner: &str, cx: &Ctx, key: &str) -> Option<&'static str> {
    local_res(t, owner, cx.res.theme_dict(), key).or_else(|| if cx.res.theme == Theme::Dark { local_res(t, owner, "Dark", key) } else { None })
}

/// 视觉状态里对 (target, prop) 的完整动画（state_anim 只给终值；这里要关键帧序列）
pub fn find_anim(st: &'static StyleDef, state: &str, target: &str, prop: &str) -> Option<&'static Anim> {
    for g in st.groups {
        for s in g.states {
            if s.name == state {
                for a in s.anims { if a.target == target && a.prop == prop { return Some(a); } }
            }
        }
    }
    None
}
/// 视觉状态 Setter（"元素.属性"）
pub fn find_state_setter(st: &'static StyleDef, state: &str, target: &str) -> Option<&'static str> {
    state_setter(st, &[state], target)
}

// ───────────────────────────── XAML 时间 / 缓动 / 关键帧 ─────────────────────────────

/// "{StaticResource 键}" / "{ThemeResource 键}" 中的键
pub fn ref_key(s: &str) -> Option<&str> {
    let inner = s.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut it = inner.split_whitespace();
    match it.next()? { "ThemeResource" | "StaticResource" => it.next(), _ => None }
}
/// KeyTime / Duration：字面量（"0"、"0:0:0.333"）或资源引用（{StaticResource ControlFastAnimationDuration}）；秒
pub fn time_of(cx: &Ctx, s: &str) -> f64 {
    match ref_key(s) {
        Some(k) => match cx.res.get(k) { Some(R::Str(t)) => parse_duration(t).unwrap_or(0.0), Some(R::Num(n)) => n as f64, _ => 0.0 },
        None => parse_duration(s).unwrap_or(0.0),
    }
}
/// KeySpline：字面量（"0.4, 0.0, 0.6, 1.0"）或资源引用（{StaticResource ControlFastOutSlowInKeySpline}）；缺省为线性
pub fn spline_of(cx: &Ctx, s: &str) -> [f32; 4] {
    let t: &str = match ref_key(s) { Some(k) => match cx.res.get(k) { Some(R::Str(t)) => t, _ => "" }, None => s };
    let v = parse_floats(t);
    if v.len() == 4 { [v[0], v[1], v[2], v[3]] } else { [0.0, 0.0, 1.0, 1.0] }
}
/// DoubleAnimationUsingKeyFrames 求值。base = 动画开始时的当前值（关键帧动画从切换那一刻的当前值起算），t = 动画内时间（秒）。
/// 帧类型：Discrete（到达关键时间才跳变）/ Spline（KeySpline）/ 其它按线性；最后一帧之后保持终值（FillBehavior=HoldEnd）。
/// resolve：把帧的 Value 表达式（Binding TemplateSettings.* / 资源 / 字面量）换成数值，由调用方提供。
pub fn kf_eval(cx: &Ctx, frames: &[Frame], base: f32, t: f64, resolve: &dyn Fn(&str) -> Option<f32>) -> f32 {
    let mut prev_t = 0.0f64;
    let mut prev_v = base;
    for f in frames {
        let kt = time_of(cx, f.key_time);
        let v = resolve(f.value).unwrap_or(prev_v);
        if t < kt {
            let span = kt - prev_t;
            if f.kind.starts_with("Discrete") || span <= 0.0 { return prev_v; }
            let p = ((t - prev_t) / span).clamp(0.0, 1.0) as f32;
            let e = if f.kind.starts_with("Spline") { bezier_ease(spline_of(cx, f.key_spline), p) } else { p };
            return prev_v + (v - prev_v) * e;
        }
        prev_t = kt;
        prev_v = v;
    }
    prev_v
}
/// 关键帧序列的总时长（最后一个 KeyTime）
pub fn kf_end(cx: &Ctx, frames: &[Frame]) -> f64 { frames.iter().map(|f| time_of(cx, f.key_time)).fold(0.0, f64::max) }

/// 单关键帧标量动画（SplineDoubleKeyFrame）：从切换那一刻的当前值起算，到 KeyTime 时到达终值。
#[derive(Clone, Copy, Debug)]
pub struct Kf { pub from: f32, pub to: f32, pub start: f64, pub dur: f64, pub spline: [f32; 4] }
impl Kf {
    pub fn fixed(v: f32) -> Kf { Kf { from: v, to: v, start: 0.0, dur: 0.0, spline: [0.0, 0.0, 1.0, 1.0] } }
    pub fn at(&self, now: f64) -> f32 {
        if self.dur <= 0.0 || now >= self.start + self.dur { return self.to; }
        if now <= self.start { return self.from; }
        let p = ((now - self.start) / self.dur) as f32;
        self.from + (self.to - self.from) * bezier_ease(self.spline, p)
    }
    pub fn active(&self, now: f64) -> bool { self.dur > 0.0 && now < self.start + self.dur }
    /// 切换到新状态的关键帧：起点 = 此刻的当前值；anim = false（关闭动画 / 刚切到本页）时直接到终值
    pub fn go(&mut self, to: f32, dur: f64, spline: [f32; 4], now: f64, anim: bool) {
        let cur = self.at(now);
        *self = if anim && dur > 0.0 { Kf { from: cur, to, start: now, dur, spline } } else { Kf::fixed(to) };
    }
}

/// DoubleUtil::AreClose（相对误差，与 WPF / WinUI DoubleUtil 相同的判据）
pub fn are_close(a: f64, b: f64) -> bool {
    if a == b { return true; }
    let eps = (a.abs() + b.abs() + 10.0) * f64::EPSILON;
    let d = a - b;
    -eps < d && eps > d
}
/// DoubleUtil::LessThan
pub fn less_than(a: f64, b: f64) -> bool { a < b && !are_close(a, b) }

// ───────────────────────────── 形状与字形 ─────────────────────────────

/// 轴对齐矩形填充（任意画刷）
pub fn fill_rect_b(cv: &mut Canvas, r: Rect, b: &Brush) {
    if let Some(rr) = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h) { cv.fill_path(&PathBuilder::from_rect(rr), b, r, FillRule::Winding); }
}
/// Rectangle（Shape，无描边）：几何 = 布局矩形，RadiusX = RadiusY = rx
pub fn fill_rrect(cv: &mut Canvas, r: Rect, rx: f32, b: &Brush) {
    if let Some(p) = rounded_corners_path(r, [rx; 4], None, true) { cv.fill_path(&p, b, r, FillRule::Winding); }
}
/// 同上，另按 mask（裁剪层）裁剪
pub fn fill_rrect_masked(cv: &mut Canvas, r: Rect, rx: f32, b: &Brush, mask: Option<&tiny_skia::Mask>) {
    let Some(p) = rounded_corners_path(r, [rx; 4], None, true) else { return };
    if let Some(paint) = cv.paint(b, r) {
        let t = cv.xf();
        cv.pm.fill_path(&p, &paint, FillRule::Winding, t, mask);
    }
}
/// Ellipse（Shape，无描边）
pub fn fill_ellipse(cv: &mut Canvas, r: Rect, b: &Brush) {
    if let Some(rr) = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h) {
        if let Some(p) = PathBuilder::from_oval(rr) { cv.fill_path(&p, b, r, FillRule::Winding); }
    }
}

/// 字形（Segoe Fluent Icons 码位，TextBlock / FontIcon）在矩形 r 内居中绘制：与 controls.rs TextBox 删除按钮的字形画法相同
///（系统字形按 ascent+descent 竖直居中、按前进宽水平居中；回退矢量图标按 em 方框居中）。
pub fn glyph_in(cv: &mut Canvas, cx: &Ctx, g: char, r: Rect, size: f32, argb: u32, clip: Option<Rect>) {
    let s = cx.scale;
    match cx.fonts.icon(g, size) {
        Some(IconSrc::Glyph(sh, fi)) => {
            let (asc, desc, _) = cx.fonts.line_of(fi, size);
            let x = r.x + (r.w - sh.width) * 0.5;
            let y = r.y + (r.h - (asc + desc)) * 0.5;
            cx.fonts.draw(cv, &sh, lr(x, s), lr(y, s) + asc, argb, clip);
        }
        Some(IconSrc::Vector(ic)) => {
            let x = lr(r.x + (r.w - size) * 0.5, s);
            let y = lr(r.y + (r.h - size) * 0.5, s);
            cx.fonts.draw_vector_icon_clip(cv, ic, x, y, size, argb, clip);
        }
        None => {}
    }
}
/// 字形放在 (x, y)（TextBlock 左上角；系统字形基线 = y + ascent，回退矢量图标的 em 方框左上角 = (x, y)）
pub fn glyph_at(cv: &mut Canvas, cx: &Ctx, g: char, x: f32, y: f32, size: f32, argb: u32, clip: Option<Rect>) {
    match cx.fonts.icon(g, size) {
        Some(IconSrc::Glyph(sh, fi)) => { let (asc, _, _) = cx.fonts.line_of(fi, size); cx.fonts.draw(cv, &sh, x, y + asc, argb, clip); }
        Some(IconSrc::Vector(ic)) => cx.fonts.draw_vector_icon_clip(cv, ic, x, y, size, argb, clip),
        None => {}
    }
}
/// 字形的布局尺寸（TextBlock 期望尺寸）：系统字形 = (前进宽, ascent+descent)，回退矢量 = em 方框
pub fn glyph_size(cx: &Ctx, g: char, size: f32) -> (f32, f32) {
    match cx.fonts.icon(g, size) {
        Some(IconSrc::Glyph(sh, fi)) => { let (asc, desc, _) = cx.fonts.line_of(fi, size); (sh.width, asc + desc) }
        Some(IconSrc::Vector(_)) => (size, size),
        None => (0.0, 0.0),
    }
}
/// 文本模板元素 Text 属性里的单个字形（如 "&#xE70E;" 解析后的 "\u{E70E}"）
pub fn first_char(s: Option<&str>) -> Option<char> { s.and_then(|t| t.chars().next()) }

/// 矩形外扩（左右 dx、上下 dy）
pub fn inflate_xy(r: Rect, dx: f32, dy: f32) -> Rect { Rect::new(r.x - dx, r.y - dy, r.w + 2.0 * dx, r.h + 2.0 * dy) }
