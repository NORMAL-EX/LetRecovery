//! ThemeShadow 的投影（WinUI 3 弹出层的阴影）：
//! - 高度：ElevationHelper.cpp:38-66 ApplyElevationEffect —— Translation.Z = 32（s_elevationBaseDepth，:19）+ 层级 × 8（s_elevationIterativeDepth，:21）；
//! - 配方：dxaml/xcp/components/graphics/inc/DropShadowRecipe.h GetDropShadowRecipe —— Elevation = min(64, Z / 2)；
//!   2 ≤ Elevation ≤ 16：只有方向光阴影（浅色 Opacity = min(Elevation / 100 + 0.06, 0.14)，深色 0.26）；Elevation > 16：另有环境光阴影
//!  （BlurRadius = Elevation / 3、Y 偏移 2，浅色 0.15 / 0.19，深色 0.37 / 0.37）；方向光 BlurRadius = Elevation、Y 偏移 = Elevation / 2（向下）；
//!   阴影颜色为黑色 × 不透明度，形状是投影元素的圆角矩形；阴影是“空心”的——投影元素自身范围内不画（同文件 :52-86 的示意：hollow element，
//!   九宫格中间格为空），半透明的元素下面看不到自己的阴影。
//! - 模糊核：配方给的是合成层 DropShadow 的 BlurRadius；它到高斯标准差的换算在系统合成器里、不在这份源码中——这里**推断**取 σ = BlurRadius / 3
//!  （与配方的 Insets = BlurRadius 一致：阴影在 BlurRadius 之外基本为 0），用三次盒式模糊近似高斯。
use crate::canvas::Canvas;
use crate::geom::{rounded_corners_path, Rect};
use crate::res::Theme;

#[derive(Clone, Copy, Debug)]
pub struct Recipe { pub ambient_blur: f32, pub ambient_y: f32, pub ambient_op: f32, pub dir_blur: f32, pub dir_y: f32, pub dir_op: f32,
    /// 阴影伸出投影元素的范围：左、上、右、下（DIP）
    pub insets: [f32; 4] }

/// GetDropShadowRecipe(translationZ, theme)
pub fn recipe(translation_z: f32, theme: Theme) -> Recipe {
    let e = (translation_z / 2.0).min(64.0);
    let (mut ab, mut ay, mut aop, mut dop) = (2.0f32, 0.0f32, 0.0f32, 0.0f32);
    if e < 2.0 {
    } else if e <= 16.0 {
        dop = if theme == Theme::Light { (e / 100.0 + 0.06).min(0.14) } else { 0.26 };
    } else {
        ab = e / 3.0; ay = 2.0;
        if theme == Theme::Light { aop = 0.15; dop = 0.19; } else { aop = 0.37; dop = 0.37; }
    }
    let (db, dy) = (e, e * 0.5);
    let m = ab.max(db).ceil();
    let top = (ab - ay).max(db - dy).ceil();
    let bottom = (ab + ay).max(db + dy).ceil();
    Recipe { ambient_blur: ab, ambient_y: ay, ambient_op: aop, dir_blur: db, dir_y: dy, dir_op: dop, insets: [m, top, m, bottom] }
}
/// ApplyElevationEffect 的 Translation.Z（depth 为层级，弹出层默认 0）
pub fn elevation_z(depth: u32) -> f32 { 32.0 + depth as f32 * 8.0 }

/// 一层阴影的模糊结果缓存：(宽, 高, 圆角, 模糊半径, 缩放) → 覆盖率（0..255）
#[derive(Default)]
pub struct ShadowCache { key: Option<(u32, u32, u32, u32, u32, i32)>, w: u32, h: u32, m: i32, a: Vec<u8> }

/// 三次盒式模糊（近似高斯 σ）：按 W3C / Kovesi 的盒宽公式
fn boxes(sigma: f32) -> [usize; 3] {
    let n = 3.0f32;
    let wi = ((12.0 * sigma * sigma / n) + 1.0).sqrt().floor();
    let wl = if (wi as i32) % 2 == 0 { wi - 1.0 } else { wi };
    let wu = wl + 2.0;
    let mi = ((12.0 * sigma * sigma - n * wl * wl - 4.0 * n * wl - 3.0 * n) / (-4.0 * wl - 4.0)).round();
    let r = |k: f32| (((if k < mi { wl } else { wu }) - 1.0) / 2.0).max(0.0) as usize;
    [r(0.0), r(1.0), r(2.0)]
}
fn box_pass(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize, horiz: bool) {
    if r == 0 { dst.copy_from_slice(src); return; }
    let (len, lines) = if horiz { (w, h) } else { (h, w) };
    let at = |l: usize, i: usize| if horiz { l * w + i } else { i * w + l };
    let k = 1.0 / (2 * r + 1) as f32;
    for l in 0..lines {
        let mut acc = 0.0f32;
        // 窗口 [i - r, i + r]，越界按 0
        for i in 0..=r.min(len - 1) { acc += src[at(l, i)]; }
        for i in 0..len {
            dst[at(l, i)] = acc * k;
            if i + r + 1 < len { acc += src[at(l, i + r + 1)]; }
            if i >= r { acc -= src[at(l, i - r)]; }
        }
    }
}
/// 模糊后的阴影覆盖率；hole_dy：投影元素相对这层阴影的竖直偏移（像素），元素范围内挖空
fn blurred_shape(w: u32, h: u32, radius: f32, blur_px: f32, hole_dy: i32) -> (u32, u32, i32, Vec<u8>) {
    let sigma = blur_px / 3.0;
    let m = (blur_px.ceil() as i32 + 2).max(2);
    let (bw, bh) = (w + 2 * m as u32, h + 2 * m as u32);
    let mut pm = tiny_skia::Pixmap::new(bw.max(1), bh.max(1)).unwrap();
    if let Some(p) = rounded_corners_path(Rect::new(m as f32, m as f32, w as f32, h as f32), [radius; 4], None, true) {
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(0, 0, 0, 255);
        paint.anti_alias = true;
        pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
    let (wu, hu) = (bw as usize, bh as usize);
    let mut a: Vec<f32> = pm.data().chunks_exact(4).map(|p| p[3] as f32).collect();
    let mut t = vec![0f32; a.len()];
    if sigma > 0.3 {
        for r in boxes(sigma) { box_pass(&a, &mut t, wu, hu, r, true); box_pass(&t, &mut a, wu, hu, r, false); }
    }
    // 挖空：投影元素自身的圆角矩形（抗锯齿边缘按覆盖率部分挖空）
    let mut hole = tiny_skia::Pixmap::new(bw.max(1), bh.max(1)).unwrap();
    if let Some(p) = rounded_corners_path(Rect::new(m as f32, (m - hole_dy) as f32, w as f32, h as f32), [radius; 4], None, true) {
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(0, 0, 0, 255);
        paint.anti_alias = true;
        hole.fill_path(&p, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
    (bw, bh, m, a.iter().zip(hole.data().chunks_exact(4)).map(|(v, hp)| (v * (255 - hp[3]) as f32 / 255.0).round().clamp(0.0, 255.0) as u8).collect())
}
/// 把一层阴影（形状 = 像素矩形 (x, y, w, h)、圆角 radius_px、模糊半径 blur_px、不透明度 op）以黑色 SourceOver 合成到画布（只写区域内）
fn composite_layer(cv: &mut Canvas, x: i32, y: i32, cache: &mut ShadowCache, key: (u32, u32, u32, u32, u32, i32), w: u32, h: u32, radius: f32, blur_px: f32, hole_dy: i32, op: f32) {
    if op <= 0.0 { return; }
    if cache.key != Some(key) { let (bw, bh, m, a) = blurred_shape(w, h, radius, blur_px, hole_dy); *cache = ShadowCache { key: Some(key), w: bw, h: bh, m, a }; }
    let (rx0, ry0, rx1, ry1) = cv.region_px();
    let (ox, oy) = (cv.off.0 as i32, cv.off.1 as i32);
    let (x0, y0) = (x - cache.m - ox, y - cache.m - oy);
    let cw = cv.pm.width() as i32;
    let data = cv.pm.data_mut();
    for j in 0..cache.h as i32 {
        let py = y0 + j;
        if py < ry0 as i32 || py >= ry1 as i32 { continue; }
        for i in 0..cache.w as i32 {
            let px = x0 + i;
            if px < rx0 as i32 || px >= rx1 as i32 { continue; }
            let cov = cache.a[(j as u32 * cache.w + i as u32) as usize] as f32 * op;
            let sa = cov.round() as u32;
            if sa == 0 { continue; }
            let inv = 255 - sa.min(255);
            let k = ((py * cw + px) * 4) as usize;
            for c in 0..3 { let v = data[k + c] as u32 * inv + 128; data[k + c] = ((v + (v >> 8)) >> 8) as u8; }
            let v = data[k + 3] as u32 * inv + 128;
            data[k + 3] = (sa.min(255) + ((v + (v >> 8)) >> 8)) as u8;
        }
    }
}
/// 画投影元素 caster（DIP，圆角 radius）在 Translation.Z = z 时的主题阴影，整体再乘 opacity（元素淡出时阴影一起淡出）。
/// caches：方向光、环境光各一份模糊结果缓存（尺寸不变时复用）。
pub fn paint(cv: &mut Canvas, caster: Rect, radius: f32, z: f32, theme: Theme, opacity: f32, caches: &mut [ShadowCache; 2]) {
    paint_scaled(cv, caster, radius, z, theme, opacity, 1.0, caches)
}
/// 同 paint，另外以 caster 中心为原点整体缩放 scale（投影元素自身在做缩放动画时，阴影随之缩放，如 ContentDialog 弹出）
pub fn paint_scaled(cv: &mut Canvas, caster: Rect, radius: f32, z: f32, theme: Theme, opacity: f32, scale: f32, caches: &mut [ShadowCache; 2]) {
    if opacity <= 0.0 { return; }
    let s = cv.scale;
    let rc = recipe(z, theme);
    let (x, y) = ((caster.x * s).round() as i32, (caster.y * s).round() as i32);
    let (w, h) = ((caster.w * s).round().max(1.0) as u32, (caster.h * s).round().max(1.0) as u32);
    let rpx = radius * s;
    for (k, (blur, dy, op)) in [(rc.ambient_blur, rc.ambient_y, rc.ambient_op), (rc.dir_blur, rc.dir_y, rc.dir_op)].into_iter().enumerate() {
        if op <= 0.0 { continue; }
        let bpx = blur * s;
        let dyp = (dy * s).round() as i32;
        let key = (w, h, rpx.to_bits(), bpx.to_bits(), s.to_bits(), dyp);
        let ly = y + dyp;
        if (scale - 1.0).abs() < 1e-4 { composite_layer(cv, x, ly, &mut caches[k], key, w, h, rpx, bpx, dyp, op * opacity); continue; }
        let c = &mut caches[k];
        if c.key != Some(key) { let (bw, bh, m, a) = blurred_shape(w, h, rpx, bpx, dyp); *c = ShadowCache { key: Some(key), w: bw, h: bh, m, a }; }
        // 缩放时：覆盖率做成黑色预乘像素图，按 caster 中心缩放、双线性采样合成
        let Some(mut pm) = tiny_skia::Pixmap::new(c.w.max(1), c.h.max(1)) else { continue };
        for (d, &a) in pm.data_mut().chunks_exact_mut(4).zip(c.a.iter()) { d[3] = (a as f32 * op).round().min(255.0) as u8; }
        let (cxp, cyp) = ((caster.x + caster.w * 0.5) * s - cv.off.0, (caster.y + caster.h * 0.5) * s - cv.off.1);
        let (px0, py0) = ((x - c.m) as f32 - cv.off.0, (ly - c.m) as f32 - cv.off.1);
        let t = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, cxp + scale * (px0 - cxp), cyp + scale * (py0 - cyp));
        let paint = tiny_skia::PixmapPaint { opacity: opacity.clamp(0.0, 1.0), blend_mode: tiny_skia::BlendMode::SourceOver, quality: tiny_skia::FilterQuality::Bilinear };
        cv.pm.draw_pixmap(0, 0, pm.as_ref(), &paint, t, None);
    }
}
/// 阴影伸出投影元素的范围（DIP）：caster 外扩 Insets，再多 1 DIP 抗锯齿余量
pub fn bounds(caster: Rect, z: f32) -> Rect {
    let i = recipe(z, Theme::Dark).insets;
    Rect::new(caster.x - i[0] - 1.0, caster.y - i[1] - 1.0, caster.w + i[0] + i[2] + 2.0, caster.h + i[1] + i[3] + 2.0)
}
