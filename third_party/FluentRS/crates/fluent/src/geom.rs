//! 几何：圆角矩形逐行移植 CGeometryBuilder::CalculateRoundedCornersRectangle（dxaml/xcp/core/core/elements/geometry.cpp:895 起）；
//! Border/ContentPresenter/Grid 绘制语义（Border.cpp:325-350,553-569,664-724：外框 fOuter=true，内框为按 BorderThickness
//! 收缩后的矩形且 fOuter=false；BackgroundSizing=OuterBorderEdge 时背景填外框，否则填内框）。
use crate::canvas::Canvas;
use crate::res::Brush;
use tiny_skia::{FillRule, Path, PathBuilder};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
    /// HelperDeflateRect：t = [left, top, right, bottom]；负值即外扩。
    pub fn deflate(&self, t: [f32; 4]) -> Rect { Rect { x: self.x + t[0], y: self.y + t[1], w: (self.w - t[0] - t[2]).max(0.0), h: (self.h - t[1] - t[3]).max(0.0) } }
    pub fn contains(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
}
/// 四分之一椭圆的三次贝塞尔近似系数（几何常数；D2D AddArc 为精确弧，误差 < 0.03%）。
const KAPPA: f32 = 0.552_284_75;

/// cr = [topLeft, topRight, bottomRight, bottomLeft]；borders = [left, top, right, bottom]。
pub fn rounded_corners_path(rc: Rect, cr: [f32; 4], borders: Option<[f32; 4]>, outer: bool) -> Option<Path> {
    if rc.w <= 0.0 || rc.h <= 0.0 { return None; }
    let (l, t, r, b) = match borders { Some(v) => (0.5 * v[0], 0.5 * v[1], 0.5 * v[2], 0.5 * v[3]), None => (0.0, 0.0, 0.0, 0.0) };
    let z = |v: f32| v.abs() < 1e-6; // IsCloseReal(x, 0)
    let (f_lt, f_tl, f_tr, f_rt, f_rb, f_br, f_bl, f_lb);
    if outer {
        if z(cr[0]) { f_lt = 0.0; f_tl = 0.0 } else { f_lt = cr[0] + l; f_tl = cr[0] + t }
        if z(cr[1]) { f_tr = 0.0; f_rt = 0.0 } else { f_tr = cr[1] + t; f_rt = cr[1] + r }
        if z(cr[2]) { f_rb = 0.0; f_br = 0.0 } else { f_rb = cr[2] + r; f_br = cr[2] + b }
        if z(cr[3]) { f_bl = 0.0; f_lb = 0.0 } else { f_bl = cr[3] + b; f_lb = cr[3] + l }
    } else {
        f_lt = (cr[0] - l).max(0.0); f_tl = (cr[0] - t).max(0.0);
        f_tr = (cr[1] - t).max(0.0); f_rt = (cr[1] - r).max(0.0);
        f_rb = (cr[2] - r).max(0.0); f_br = (cr[2] - b).max(0.0);
        f_bl = (cr[3] - b).max(0.0); f_lb = (cr[3] - l).max(0.0);
    }
    let (w, h) = (rc.w, rc.h);
    let (mut top_l, mut top_r) = (f_lt, w - f_rt);
    let (mut right_t, mut right_b) = (f_tr, h - f_br);
    let (mut bottom_r, mut bottom_l) = (w - f_rb, f_lb);
    let (mut left_b, mut left_t) = (h - f_bl, f_tl);
    if top_l > top_r { let v = f_lt / (f_lt + f_rt) * w; top_l = v; top_r = v; }
    if right_t > right_b { let v = f_tr / (f_tr + f_br) * h; right_t = v; right_b = v; }
    if bottom_r < bottom_l { let v = f_lb / (f_lb + f_rb) * w; bottom_r = v; bottom_l = v; }
    if left_b < left_t { let v = f_tl / (f_tl + f_bl) * h; left_t = v; left_b = v; }
    let (ox, oy) = (rc.x, rc.y);
    let mut pb = PathBuilder::new();
    pb.move_to(ox + top_l, oy);
    pb.line_to(ox + top_r, oy);
    let (rx, ry) = (w - top_r, right_t);
    pb.cubic_to(ox + top_r + KAPPA * rx, oy, ox + w, oy + right_t - KAPPA * ry, ox + w, oy + right_t);
    pb.line_to(ox + w, oy + right_b);
    let (rx, ry) = (w - bottom_r, h - right_b);
    pb.cubic_to(ox + w, oy + right_b + KAPPA * ry, ox + bottom_r + KAPPA * rx, oy + h, ox + bottom_r, oy + h);
    pb.line_to(ox + bottom_l, oy + h);
    let (rx, ry) = (bottom_l, h - left_b);
    pb.cubic_to(ox + bottom_l - KAPPA * rx, oy + h, ox, oy + left_b + KAPPA * ry, ox, oy + left_b);
    pb.line_to(ox, oy + left_t);
    let (rx, ry) = (top_l, left_t);
    pb.cubic_to(ox, oy + left_t - KAPPA * ry, ox + top_l - KAPPA * rx, oy, ox + top_l, oy);
    pb.close();
    pb.finish()
}

pub struct BorderSpec<'a> { pub rect: Rect, pub thickness: [f32; 4], pub corner: [f32; 4], pub background: Option<&'a Brush>, pub border: Option<&'a Brush>, pub bg_outer: bool }

/// 背景填充。大块（窗口内容区、卡片、面板）时把它拆成两部分：离开圆角与描边的内部按像素对齐的矩形、不抗锯齿地填
///（这些像素在抗锯齿填充里本来就是全覆盖，结果逐位相同），只有外圈一圈走抗锯齿路径——整窗大小的面板从约 7 ms 降到 1 ms 左右
fn fill_big(cv: &mut Canvas, p: &tiny_skia::Path, bg: &Brush, bounds: Rect, s: &BorderSpec) {
    let sc = cv.scale;
    let (ox, oy) = cv.off;
    let k = s.thickness.iter().cloned().fold(0.0f32, f32::max) + s.corner.iter().cloned().fold(0.0f32, f32::max) + 2.0;
    let fr = bounds;
    let (ix0, iy0) = (((fr.x + k) * sc - ox).ceil(), ((fr.y + k) * sc - oy).ceil());
    let (ix1, iy1) = (((fr.x + fr.w - k) * sc - ox).floor(), ((fr.y + fr.h - k) * sc - oy).floor());
    // 只在内部足够大时拆（小控件直接整块填）；内部再裁到画布范围内
    let (cw, ch) = (cv.pm.width() as f32, cv.pm.height() as f32);
    let (cx0, cy0, cx1, cy1) = (ix0.max(0.0), iy0.max(0.0), ix1.min(cw), iy1.min(ch));
    if ix1 - ix0 < 48.0 || iy1 - iy0 < 48.0 || cx1 <= cx0 || cy1 <= cy0 { cv.fill_path(p, bg, bounds, FillRule::Winding); return; }
    let Some(mut paint) = cv.paint(bg, bounds) else { return };
    let xf = cv.xf();
    paint.shader.transform(xf);
    // 外圈：原路径（变到设备坐标）+ 内部矩形作洞（EvenOdd）。洞的边在整像素上，不产生部分覆盖
    if let Some(dev) = p.clone().transform(xf) {
        let mut pb = PathBuilder::new();
        pb.push_path(&dev);
        if let Some(h) = tiny_skia::Rect::from_ltrb(ix0, iy0, ix1, iy1) { pb.push_rect(h); }
        if let Some(frame) = pb.finish() { cv.pm.fill_path(&frame, &paint, FillRule::EvenOdd, tiny_skia::Transform::identity(), None); }
    }
    if let Some(r) = tiny_skia::Rect::from_ltrb(cx0, cy0, cx1, cy1) { paint.anti_alias = false; cv.pm.fill_rect(r, &paint, tiny_skia::Transform::identity(), None); }
}
pub fn paint_border(cv: &mut Canvas, s: &BorderSpec) {
    // 局部重绘快速路径：区域完全落在边框内侧、离开边框与圆角至少 2 DIP 的纯背景部分时，区域内每个像素在整块填充里都是全覆盖：
    // 只按像素对齐填充区域那一块（同一画刷、同一 bounds，着色器同样按 xf 变换），结果与画整块逐位一致，开销只与区域大小有关。
    if let Some(reg) = cv.region {
        let r = s.rect;
        if !(reg.x < r.x + r.w && r.x < reg.x + reg.w && reg.y < r.y + r.h && r.y < reg.y + reg.h) { return; } // 不相交：区域内没有它的像素
        let inset = s.thickness.iter().cloned().fold(0.0f32, f32::max) + s.corner.iter().cloned().fold(0.0f32, f32::max) + 2.0;
        if reg.x >= r.x + inset && reg.y >= r.y + inset && reg.x + reg.w <= r.x + r.w - inset && reg.y + reg.h <= r.y + r.h - inset {
            if let Some(bg) = s.background {
                let bounds = if s.bg_outer { s.rect } else { s.rect.deflate(s.thickness) };
                let (x0, y0, x1, y1) = cv.region_px();
                if let (Some(mut p), Some(px)) = (cv.paint(bg, bounds), tiny_skia::Rect::from_ltrb(x0 as f32, y0 as f32, x1 as f32, y1 as f32)) {
                    p.shader.transform(cv.xf());
                    cv.pm.fill_rect(px, &p, tiny_skia::Transform::identity(), None);
                }
            }
            return;
        }
        // 区域（外扩 2 DIP 后为 R）不碰任何圆角：R 内的背景与边框都是轴对齐矩形，按「与 R 相交的矩形」来画；
        // 原有的边沿用原坐标，新增的边都在区域外至少 2 DIP → 区域内像素与画整块逐位一致，填充量只与区域大小有关。
        let rr = Rect::new(reg.x - 2.0, reg.y - 2.0, reg.w + 4.0, reg.h + 4.0);
        let k = s.thickness.iter().cloned().fold(0.0f32, f32::max) + s.corner.iter().cloned().fold(0.0f32, f32::max) + 2.0;
        let corners = [Rect::new(r.x, r.y, k, k), Rect::new(r.x + r.w - k, r.y, k, k), Rect::new(r.x, r.y + r.h - k, k, k), Rect::new(r.x + r.w - k, r.y + r.h - k, k, k)];
        let hit = |a: &Rect, b: &Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
        if r.w > 2.0 * k && r.h > 2.0 * k && !corners.iter().any(|c| hit(c, &rr)) {
            let clip = |q: Rect| -> Option<tiny_skia::Rect> {
                let (x0, y0) = (q.x.max(rr.x), q.y.max(rr.y));
                let (x1, y1) = ((q.x + q.w).min(rr.x + rr.w), (q.y + q.h).min(rr.y + rr.h));
                tiny_skia::Rect::from_ltrb(x0, y0, x1, y1)
            };
            let inner_rect = s.rect.deflate(s.thickness);
            if let Some(bg) = s.background {
                let (q, bounds) = if s.bg_outer { (s.rect, s.rect) } else { (inner_rect, inner_rect) };
                if let Some(c) = clip(q) { cv.fill_path(&PathBuilder::from_rect(c), bg, bounds, FillRule::Winding); }
            }
            if let Some(bb) = s.border {
                if s.thickness.iter().any(|t| *t > 0.0) {
                    let mut pb = PathBuilder::new();
                    if let Some(o) = clip(s.rect) { pb.push_rect(o); }
                    if let Some(i) = clip(inner_rect) { pb.push_rect(i); }
                    if let Some(ring) = pb.finish() { cv.fill_path(&ring, bb, s.rect, FillRule::EvenOdd); }
                }
            }
            return;
        }
    }
    let outer = rounded_corners_path(s.rect, s.corner, Some(s.thickness), true);
    let inner_rect = s.rect.deflate(s.thickness);
    let inner = rounded_corners_path(inner_rect, s.corner, Some(s.thickness), false);
    if let Some(bg) = s.background {
        let (p, bounds) = if s.bg_outer { (outer.as_ref(), s.rect) } else { (inner.as_ref(), inner_rect) };
        if let Some(p) = p { fill_big(cv, p, bg, bounds, s); }
    }
    if let (Some(bb), Some(o)) = (s.border, outer.as_ref()) {
        if s.thickness.iter().any(|t| *t > 0.0) {
            let mut pb = PathBuilder::new();
            pb.push_path(o);
            if let Some(i) = inner.as_ref() { pb.push_path(i); }
            if let Some(ring) = pb.finish() { cv.fill_path(&ring, bb, s.rect, FillRule::EvenOdd); }
        }
    }
}
