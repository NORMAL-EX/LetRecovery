//! 视觉指纹：每个控件把影响外观的状态写进哈希。
//! 指纹不变 → 外观不变 → 不重绘；指纹变了 → 只重绘该控件所占区域（场景层 Scene::damage 汇总、平台层按区域绘制并呈现）。
//! 动画进行中把当前时刻写进指纹，于是每帧都算"变了"，动画结束后指纹稳定、不再重绘。
use crate::geom::Rect;
use crate::text::Fx;
use std::hash::Hasher;

#[derive(Default)]
pub struct V(Fx);
impl V {
    pub fn f(&mut self, x: f32) -> &mut Self { self.0.write_u32(x.to_bits()); self }
    pub fn t(&mut self, x: f64) -> &mut Self { self.0.write_u64(x.to_bits()); self }
    pub fn u(&mut self, x: u64) -> &mut Self { self.0.write_u64(x); self }
    pub fn b(&mut self, x: bool) -> &mut Self { self.0.write_u8(x as u8); self }
    pub fn s(&mut self, x: &str) -> &mut Self { self.0.write(x.as_bytes()); self.0.write_u8(0xFF); self }
    pub fn r(&mut self, r: Rect) -> &mut Self { self.f(r.x).f(r.y).f(r.w).f(r.h) }
    /// 动画进行中：写入当前时刻（每帧都变）
    pub fn anim(&mut self, animating: bool, now: f64) -> &mut Self { if animating { self.t(now); } self.b(animating) }
    pub fn key(&self) -> u64 { self.0.finish() }
}

/// 两个矩形是否相交（DIP）
pub fn intersects(a: Rect, b: Rect) -> bool { a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h }
/// 外扩（焦点框在控件外 3 DIP，再留 1 DIP 抗锯齿余量）
pub fn inflate(r: Rect, d: f32) -> Rect { Rect::new(r.x - d, r.y - d, r.w + 2.0 * d, r.h + 2.0 * d) }
pub fn union(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (x1, y1) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}
/// 画布当前覆盖的区域（DIP）：局部重绘时画布只覆盖重绘区域（off 为其左上角像素坐标）
pub fn canvas_region(cv: &crate::canvas::Canvas) -> Rect {
    if let Some(r) = cv.region { return r; }
    let s = cv.scale;
    Rect::new(cv.off.0 / s, cv.off.1 / s, cv.pm.width() as f32 / s, cv.pm.height() as f32 / s)
}
/// 合并重绘矩形：相交或合并后面积增加很少的两块合成一块；块数过多时取外接矩形。
pub fn merge(mut rs: Vec<Rect>) -> Vec<Rect> {
    rs.retain(|r| r.w > 0.0 && r.h > 0.0);
    loop {
        let mut best: Option<(usize, usize)> = None;
        'o: for i in 0..rs.len() {
            for j in i + 1..rs.len() {
                let u = union(rs[i], rs[j]);
                let waste = u.w * u.h - rs[i].w * rs[i].h - rs[j].w * rs[j].h;
                if intersects(rs[i], rs[j]) || waste < 2048.0 { best = Some((i, j)); break 'o; }
            }
        }
        match best { Some((i, j)) => { let u = union(rs[i], rs[j]); rs[i] = u; rs.swap_remove(j); } None => break }
    }
    if rs.len() > 6 { let mut u = rs[0]; for r in &rs[1..] { u = union(u, *r); } rs = vec![u]; }
    rs
}
