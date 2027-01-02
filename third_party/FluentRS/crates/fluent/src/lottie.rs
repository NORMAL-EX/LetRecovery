//! AnimatedVisual 运行时：对 tools/lottie2rs.py 逐项转换的 LottieGen 合成树求值并渲染；
//! IconState 移植 AnimatedIcon 状态机（controls/dev/AnimatedIcon/AnimatedIcon.cpp:236-470，AnimatedIcon.h:81-95）。
#![allow(dead_code)]
use crate::anim::bezier_ease;
use crate::canvas::{color, Canvas};
use std::collections::VecDeque;
use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Point, Stroke, Transform};

pub enum Easing { Linear, Step, HoldThenStep, StepThenHold, Bezier([f32; 4]) }
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum AK { Scalar, Boolean, Vector2, Vector3, Color }
/// 关键帧：x = Some(i) 表示表达式关键帧（值为 exprs[i] 在当前进度下的求值结果）。
pub struct K { pub p: f32, pub v: [f32; 3], pub e: Option<usize>, pub x: Option<usize> }
/// LottieGen 空间贝塞尔表达式：Pow(1-t,3)·P0 + 3·(1-t)²·t·P1 + 3·(1-t)·t²·P2 + t³·P3，t = 根属性集变量（anims[var] 的进度绑定值）。
pub struct Expr { pub var: usize, pub pts: [f32; 8] }
pub struct Anim { pub kind: AK, pub keys: &'static [K] }
pub enum Seg { Line([f32; 2]), Cubic([f32; 6]) }
pub struct Fig { pub start: [f32; 2], pub closed: bool, pub segs: &'static [Seg] }
pub enum P { S(f32), A(usize) }
pub struct Geom { pub path: usize, pub trim_start: P, pub trim_end: P, pub trim_offset: P }
#[derive(Clone, Copy)]
pub enum Cap { Flat, Round, Square, Triangle }
#[derive(Clone, Copy)]
pub enum Join { Miter, Bevel, Round, MiterOrBevel }
pub struct Sprite { pub geom: usize, pub matrix: [f32; 6], pub stroke: bool, pub fill: bool, pub thickness: f32, pub start_cap: Cap, pub end_cap: Cap, pub join: Join, pub miter: f32, pub xf: Option<SpriteXf>, pub parent: Option<usize>, pub bg: bool, pub opacity: P }
/// CompositionContainerShape：其变换作用于子形状；parent 为外层容器。
pub struct Cont { pub matrix: [f32; 6], pub xf: Option<SpriteXf>, pub parent: Option<usize> }
/// CompositionShape 的 CenterPoint/Scale/RotationAngleInDegrees/Offset（可为进度绑定动画）；TransformMatrix 在其后应用。
/// scale_anim = [Scale.X, Scale.Y] 分量动画。
pub struct SpriteXf { pub scale: [f32; 2], pub scale_anim: [Option<usize>; 2], pub scale_vec: Option<usize>, pub rot: P, pub offset: [f32; 2], pub offset_anim: Option<usize>, pub center: [f32; 2] }
pub struct Vis { pub shape: bool, pub size: [f32; 2], pub clip: bool, pub matrix: [f32; 6], pub visible: bool, pub visible_anim: Option<usize>, pub opacity: f32, pub opacity_anim: Option<usize>, pub children: &'static [usize], pub sprites: &'static [usize] }
pub struct AnimatedVisual { pub size: [f32; 2], pub duration_ticks: i64, pub root: &'static [usize], pub markers: &'static [(&'static str, f32)], pub easings: &'static [Easing], pub anims: &'static [Anim], pub exprs: &'static [Expr], pub paths: &'static [&'static [Fig]], pub geoms: &'static [Geom], pub conts: &'static [Cont], pub sprites: &'static [Sprite], pub visuals: &'static [Vis] }

fn mat(m: [f32; 6]) -> Transform { Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5]) }

/// 图形（矢量图标、Lottie 路径）→ tiny-skia Path；k 缩放，(ox, oy) 平移。
pub fn build_path(figs: &[Fig], k: f32, ox: f32, oy: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for f in figs {
        pb.move_to(ox + f.start[0] * k, oy + f.start[1] * k);
        for s in f.segs {
            match s {
                Seg::Line(p) => pb.line_to(ox + p[0] * k, oy + p[1] * k),
                Seg::Cubic(c) => pb.cubic_to(ox + c[0] * k, oy + c[1] * k, ox + c[2] * k, oy + c[3] * k, ox + c[4] * k, oy + c[5] * k),
            }
        }
        if f.closed { pb.close(); }
    }
    pb.finish()
}

impl AnimatedVisual {
    pub fn duration(&self) -> f64 { self.duration_ticks as f64 / 1.0e7 }
    pub fn marker(&self, n: &str) -> Option<f32> { self.markers.iter().find(|m| m.0 == n).map(|m| m.1) }
    fn ease(&self, e: Option<usize>, t: f32) -> f32 {
        match e.map(|i| &self.easings[i]) {
            None | Some(Easing::Linear) => t,
            Some(Easing::Bezier(c)) => bezier_ease(*c, t),
            Some(Easing::HoldThenStep) | Some(Easing::Step) => if t >= 1.0 { 1.0 } else { 0.0 },
            Some(Easing::StepThenHold) => if t > 0.0 { 1.0 } else { 0.0 },
        }
    }
    /// 关键帧求值：区间 (k[i-1], k[i]) 使用 k[i] 的缓动；布尔型为离散保持；首帧之前布尔型取属性初值。
    pub fn eval(&self, ai: usize, p: f32) -> Option<[f32; 3]> {
        let a = &self.anims[ai];
        let ks = a.keys;
        if ks.is_empty() { return None; }
        if p < ks[0].p { return if a.kind == AK::Boolean { None } else { Some(ks[0].v) }; }
        for i in 1..ks.len() {
            if p < ks[i].p {
                if a.kind == AK::Boolean { return Some(ks[i - 1].v); }
                let t = (p - ks[i - 1].p) / (ks[i].p - ks[i - 1].p);
                let e = self.ease(ks[i].e, t);
                let (x, y) = (self.key_val(&ks[i - 1], p), self.key_val(&ks[i], p));
                return Some([x[0] + (y[0] - x[0]) * e, x[1] + (y[1] - x[1]) * e, x[2] + (y[2] - x[2]) * e]);
            }
        }
        Some(self.key_val(&ks[ks.len() - 1], p))
    }
    /// 同 eval，但首个关键帧之前按 Composition 的语义求值：隐含的 0 处关键帧取属性动画开始前的值 base，
    /// 区间 (0, k[0]) 用 k[0] 的缓动（LottieGen 用 HoldThenStep 首帧实现“图层入点之前保持初值”，如 ProgressRingDeterminate.cpp
    /// ShapeVisibilityAnimation：Scale 初值 (0,0)，进度 1/120 之前不可见）。只用于初值已知的属性（缩放、平移、视觉不透明度）。
    pub fn eval_from(&self, ai: usize, p: f32, base: [f32; 3]) -> Option<[f32; 3]> {
        let a = &self.anims[ai];
        let ks = a.keys;
        if a.kind != AK::Boolean && !ks.is_empty() && p < ks[0].p && ks[0].p > 0.0 {
            let e = self.ease(ks[0].e, (p / ks[0].p).clamp(0.0, 1.0));
            let y = self.key_val(&ks[0], p);
            return Some([base[0] + (y[0] - base[0]) * e, base[1] + (y[1] - base[1]) * e, base[2] + (y[2] - base[2]) * e]);
        }
        self.eval(ai, p)
    }
    fn key_val(&self, k: &K, p: f32) -> [f32; 3] {
        let Some(xi) = k.x else { return k.v };
        let x = &self.exprs[xi];
        let t = self.eval(x.var, p).map(|v| v[0]).unwrap_or(0.0);
        let (m, q) = (1.0 - t, &x.pts);
        let (b0, b1, b2, b3) = (m * m * m, 3.0 * m * m * t, 3.0 * m * t * t, t * t * t);
        [b0 * q[0] + b1 * q[2] + b2 * q[4] + b3 * q[6], b0 * q[1] + b1 * q[3] + b2 * q[5] + b3 * q[7], 0.0]
    }
    fn prop(&self, p: &P, prog: f32) -> f32 { match p { P::S(v) => *v, P::A(i) => self.eval(*i, prog).map(|v| v[0]).unwrap_or(0.0) } }
    /// xf：视觉根坐标（size 单位）→ 画布像素；c：AnimatedIcon.Foreground（主题属性 Foreground）。
    pub fn render(&self, cv: &mut Canvas, xf: Transform, prog: f32, c: u32) { self.render_ex(cv, xf, prog, c, 0); }
    /// fg/bg：主题属性 Foreground / Background（AnimatedVisual 的 _theme 属性集，如 ProgressRing）
    pub fn render_ex(&self, cv: &mut Canvas, xf: Transform, prog: f32, fg: u32, bg: u32) {
        for &r in self.root { self.render_vis(cv, r, xf, prog, (fg, bg), None); }
    }
    fn render_vis(&self, cv: &mut Canvas, vi: usize, parent: Transform, prog: f32, cc: (u32, u32), clip: Option<[f32; 4]>) {
        let v = &self.visuals[vi];
        let visible = v.visible_anim.and_then(|a| self.eval(a, prog)).map(|x| x[0] > 0.5).unwrap_or(v.visible);
        if !visible { return; }
        // Visual.Opacity（可为进度绑定动画）：以 Alpha 乘到前景色上（子树内图形互不重叠时与合成层不透明度等价）
        let op = v.opacity_anim.and_then(|a| self.eval_from(a, prog, [v.opacity, 0.0, 0.0])).map(|x| x[0]).unwrap_or(v.opacity).clamp(0.0, 1.0);
        if op <= 0.0 { return; }
        let fade = |c: u32| if op < 1.0 { (((((c >> 24) as f32) * op).round() as u32) << 24) | (c & 0x00FF_FFFF) } else { c };
        let c = (fade(cc.0), fade(cc.1));
        let xf = parent.pre_concat(mat(v.matrix));
        let mut clip = clip;
        if v.clip {
            let r = dev_rect(xf, v.size);
            clip = Some(match clip { Some(a) => [a[0].max(r[0]), a[1].max(r[1]), a[2].min(r[2]), a[3].min(r[3])], None => r });
        }
        if v.shape { for &si in v.sprites { self.render_sprite(cv, si, xf, prog, c, clip); } }
        for &ch in v.children { self.render_vis(cv, ch, xf, prog, c, clip); }
    }
    /// 形状变换：父变换 · TransformMatrix · [T(Offset+Center)·R·S·T(−Center)]（转换器保证二者不同时出现）。
    fn shape_xf(&self, parent: Transform, matrix: [f32; 6], t: Option<&SpriteXf>, prog: f32) -> Transform {
        let mut xf = parent.pre_concat(mat(matrix));
        if let Some(t) = t {
            let rot = self.prop(&t.rot, prog);
            let off = t.offset_anim.and_then(|a| self.eval_from(a, prog, [t.offset[0], t.offset[1], 0.0])).map(|v| [v[0], v[1]]).unwrap_or(t.offset);
            let sv = t.scale_vec.and_then(|a| self.eval_from(a, prog, [t.scale[0], t.scale[1], 0.0]));
            let sx = t.scale_anim[0].and_then(|a| self.eval_from(a, prog, [t.scale[0], 0.0, 0.0])).map(|v| v[0]).or(sv.map(|v| v[0])).unwrap_or(t.scale[0]);
            let sy = t.scale_anim[1].and_then(|a| self.eval_from(a, prog, [t.scale[1], 0.0, 0.0])).map(|v| v[0]).or(sv.map(|v| v[1])).unwrap_or(t.scale[1]);
            let m = Transform::from_translate(off[0] + t.center[0], off[1] + t.center[1])
                .pre_concat(Transform::from_rotate(rot))
                .pre_scale(sx, sy)
                .pre_translate(-t.center[0], -t.center[1]);
            xf = xf.pre_concat(m);
        }
        xf
    }
    /// 外层容器链（由外到内）合成到视觉变换上。
    fn cont_chain(&self, vis: Transform, c: Option<usize>, prog: f32) -> Transform {
        match c {
            None => vis,
            Some(ci) => { let k = &self.conts[ci]; self.shape_xf(self.cont_chain(vis, k.parent, prog), k.matrix, k.xf.as_ref(), prog) }
        }
    }
    fn render_sprite(&self, cv: &mut Canvas, si: usize, xf: Transform, prog: f32, cc: (u32, u32), clip: Option<[f32; 4]>) {
        let s = &self.sprites[si];
        let base = if s.bg { cc.1 } else { cc.0 };
        let sop = self.prop(&s.opacity, prog).clamp(0.0, 1.0);
        let c = if sop < 1.0 { (((((base >> 24) as f32) * sop).round() as u32) << 24) | (base & 0x00FF_FFFF) } else { base };
        if c >> 24 == 0 { return; }
        let g = &self.geoms[s.geom];
        let (ts, te, to) = (self.prop(&g.trim_start, prog), self.prop(&g.trim_end, prog), self.prop(&g.trim_offset, prog));
        let Some(path) = trimmed(self.paths[g.path], ts, te, to) else { return };
        let xf2 = self.shape_xf(self.cont_chain(xf, s.parent, prog), s.matrix, s.xf.as_ref(), prog);
        let mut paint = Paint::default();
        paint.set_color(color(c));
        paint.anti_alias = true;
        let mask = clip.and_then(|r| clip_mask(cv, r, &path, xf2, s.thickness));
        if s.fill { cv.pm.fill_path(&path, &paint, FillRule::Winding, xf2, mask.as_ref()); }
        if s.stroke {
            let st = Stroke { width: s.thickness, miter_limit: s.miter, line_cap: cap(s.start_cap), line_join: join(s.join), ..Stroke::default() };
            cv.pm.stroke_path(&path, &paint, &st, xf2, mask.as_ref());
        }
    }
}
fn cap(c: Cap) -> LineCap { match c { Cap::Round => LineCap::Round, Cap::Square => LineCap::Square, _ => LineCap::Butt } }
fn join(j: Join) -> LineJoin { match j { Join::Round => LineJoin::Round, Join::Bevel => LineJoin::Bevel, _ => LineJoin::Miter } }
fn dev_rect(xf: Transform, size: [f32; 2]) -> [f32; 4] {
    let mut pts = [Point::from_xy(0.0, 0.0), Point::from_xy(size[0], size[1])];
    xf.map_points(&mut pts);
    [pts[0].x.min(pts[1].x), pts[0].y.min(pts[1].y), pts[0].x.max(pts[1].x), pts[0].y.max(pts[1].y)]
}
fn clip_mask(cv: &Canvas, r: [f32; 4], path: &Path, xf: Transform, th: f32) -> Option<Mask> {
    let b = path.bounds();
    let mut pts = [Point::from_xy(b.left(), b.top()), Point::from_xy(b.right(), b.bottom())];
    xf.map_points(&mut pts);
    let pad = th * xf.sx.abs().max(xf.sy.abs());
    if pts[0].x.min(pts[1].x) - pad >= r[0] && pts[0].y.min(pts[1].y) - pad >= r[1] && pts[0].x.max(pts[1].x) + pad <= r[2] && pts[0].y.max(pts[1].y) + pad <= r[3] { return None; }
    let mut m = Mask::new(cv.pm.width(), cv.pm.height())?;
    let rr = tiny_skia::Rect::from_ltrb(r[0], r[1], r[2], r[3])?;
    m.fill_path(&PathBuilder::from_rect(rr), FillRule::Winding, true, Transform::identity());
    Some(m)
}
/// Composition 路径裁剪（TrimStart/TrimEnd/TrimOffset，按整条几何的弧长比例）。
fn trimmed(figs: &[Fig], ts: f32, te: f32, to: f32) -> Option<Path> {
    let (mut s, mut e) = (ts.min(te), ts.max(te));
    if e - s <= 1e-6 { return None; }
    if s <= 0.0 && e >= 1.0 && to.abs() < 1e-6 { return build_path(figs, 1.0, 0.0, 0.0); }
    let mut polys: Vec<Vec<(f32, f32)>> = Vec::new();
    for f in figs {
        let mut pts = vec![(f.start[0], f.start[1])];
        let mut cur = (f.start[0], f.start[1]);
        for sg in f.segs {
            match sg {
                Seg::Line(p) => { cur = (p[0], p[1]); pts.push(cur); }
                Seg::Cubic(c) => {
                    let p0 = cur;
                    for k in 1..=32 {
                        let t = k as f32 / 32.0; let m = 1.0 - t;
                        pts.push((m * m * m * p0.0 + 3.0 * m * m * t * c[0] + 3.0 * m * t * t * c[2] + t * t * t * c[4],
                                  m * m * m * p0.1 + 3.0 * m * m * t * c[1] + 3.0 * m * t * t * c[3] + t * t * t * c[5]));
                    }
                    cur = (c[4], c[5]);
                }
            }
        }
        if f.closed { pts.push((f.start[0], f.start[1])); }
        polys.push(pts);
    }
    let len = |p: &[(f32, f32)]| p.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum::<f32>();
    let total: f32 = polys.iter().map(|p| len(p)).sum();
    if total <= 0.0 { return None; }
    s += to; e += to;
    let sh = s.floor(); s -= sh; e -= sh;
    let ranges = if e <= 1.0 { vec![(s, e)] } else { vec![(s, 1.0), (0.0, e - 1.0)] };
    let mut pb = PathBuilder::new();
    for (a, b) in ranges {
        let (a, b) = (a * total, b * total);
        let mut acc = 0.0f32;
        for poly in &polys {
            let mut started = false;
            for w in poly.windows(2) {
                let l = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
                let (s0, s1) = (acc, acc + l);
                acc = s1;
                if l <= 0.0 || s1 < a || s0 > b { continue; }
                let t0 = ((a - s0) / l).clamp(0.0, 1.0);
                let t1 = ((b - s0) / l).clamp(0.0, 1.0);
                let p0 = (w[0].0 + (w[1].0 - w[0].0) * t0, w[0].1 + (w[1].1 - w[0].1) * t0);
                let p1 = (w[0].0 + (w[1].0 - w[0].0) * t1, w[0].1 + (w[1].1 - w[0].1) * t1);
                if !started { pb.move_to(p0.0, p0.1); started = true; }
                pb.line_to(p1.0, p1.1);
            }
        }
    }
    pb.finish()
}

/// AnimatedIcon 状态机。默认 QueueOne（AnimatedIcon.h:95）；PlaySegment 线性、时长 = Duration×段长、<20ms 直接到终点
/// （AnimatedIcon.cpp:420-450）；标记回退链与 std::map 键序遍历（AnimatedIcon.cpp:315-410）。
pub struct IconState { last: String, current: String, previous: String, queue: VecDeque<String>, playing: Option<(f32, f32, f64, f64)>, progress: f32, prev_len: f32, done: bool }
impl Default for IconState { fn default() -> Self { Self::new() } }
impl IconState {
    pub fn new() -> IconState { IconState { last: String::new(), current: String::new(), previous: String::new(), queue: VecDeque::new(), playing: None, progress: 0.0, prev_len: 1.0, done: false } }
    pub fn progress(&self) -> f32 { self.progress }
    fn is_playing(&self, now: f64) -> bool { self.playing.map(|(_, _, s, d)| now < s + d).unwrap_or(false) }
    pub fn animating(&self, now: f64) -> bool { self.is_playing(now) || self.playing.is_some() }
    pub fn tick(&mut self, av: &AnimatedVisual, now: f64, anim: bool) {
        if let Some((a, b, s, d)) = self.playing {
            if now >= s + d { self.progress = b; self.playing = None; self.on_completed(av, now, anim); } else { self.progress = a + (b - a) * ((now - s) / d) as f32; }
        }
    }
    /// AnimatedIcon.State 变化（模板 VisualState.Setters 设置 "CheckGlyph.(controls:AnimatedIcon.State)"）。
    pub fn set(&mut self, av: &AnimatedVisual, state: &str, now: f64, anim: bool) {
        self.tick(av, now, anim);
        if self.last == state { return; }
        let first = self.last.is_empty();
        self.last = state.to_string();
        if first {
            self.current = state.to_string();
            let c = self.current.clone();
            self.transition_states(av, &c, &c, now, false);
            return;
        }
        if self.is_playing(now) {
            if !self.queue.is_empty() {
                let (c, f) = (self.current.clone(), self.queue.front().cloned().unwrap_or_default());
                self.transition_and_update(av, &c, &f, now, anim);
            }
            self.queue.push_back(state.to_string());
        } else {
            let c = self.current.clone();
            self.transition_and_update(av, &c, state, now, anim);
        }
    }
    fn transition_and_update(&mut self, av: &AnimatedVisual, from: &str, to: &str, now: f64, anim: bool) {
        self.done = false;
        self.transition_states(av, from, to, now, anim);
        self.previous = from.to_string();
        self.current = to.to_string();
        self.queue.pop_front();
        if std::mem::take(&mut self.done) { self.on_completed(av, now, anim); }
    }
    fn on_completed(&mut self, av: &AnimatedVisual, now: f64, anim: bool) {
        if let Some(f) = self.queue.front().cloned() { let c = self.current.clone(); self.transition_and_update(av, &c, &f, now, anim); }
    }
    fn jump(&mut self, p: f32) { self.progress = p; self.playing = None; }
    fn transition_states(&mut self, av: &AnimatedVisual, from: &str, to: &str, now: f64, anim: bool) {
        let name = format!("{from}To{to}");
        match (av.marker(&format!("{name}_Start")), av.marker(&format!("{name}_End"))) {
            (Some(a), Some(b)) => self.play(av, Some(a), b, now, anim),
            (None, Some(b)) => self.jump(b),
            (Some(a), None) => self.jump(a),
            _ => {
                if let Some(m) = av.marker(&name) { self.jump(m); }
                else if let Some(m) = av.marker(to) { self.jump(m); }
                else {
                    let frag = format!("To{to}_End");
                    let mut keys: Vec<&(&str, f32)> = av.markers.iter().collect();
                    keys.sort_by(|a, b| a.0.cmp(b.0));
                    if let Some(m) = keys.iter().find(|m| m.0.contains(&frag)) { self.jump(m.1); }
                    else if let Ok(v) = to.parse::<f32>() { self.play(av, None, v, now, anim); }
                    else { self.jump(0.0); }
                }
            }
        }
    }
    fn play(&mut self, av: &AnimatedVisual, from: Option<f32>, to: f32, now: f64, anim: bool) {
        let len = match from { Some(f) => (to - f).abs(), None => self.prev_len };
        self.prev_len = len;
        let dur = av.duration() * len as f64;
        if dur < 0.020 || !anim { self.progress = to; self.playing = None; self.done = true; return; }
        let a = from.unwrap_or(self.progress);
        self.progress = a;
        self.playing = Some((a, to, now, dur));
    }
}
