//! 新控件用的绘制小工具：取色、圆角矩形、矢量小图标（折线描边，任意 DPI 清晰）、单行文字 / 省略号、亚克力、九宫格阴影源。
use crate::canvas::{color, Canvas};
use crate::geom::Rect;
use crate::res::{Theme, R};
use crate::text::{Shaped, G};
use crate::ui::{lr, Ctx};
use tiny_skia::*;

/// 主题画刷的纯色值（渐变取第一个色标；找不到用 fallback）
pub fn col(cx: &Ctx, key: &str, fallback: u32) -> u32 {
    match cx.res.get(key) {
        Some(R::Acrylic(a)) => cx.res.color(a.fallback),
        Some(r) => match cx.res.brush_of(r) { Some(crate::res::Brush::Solid(c)) => c, Some(crate::res::Brush::Grad(g)) => g.stops.first().map(|s| s.1).unwrap_or(fallback), None => fallback },
        None => fallback,
    }
}
pub fn accent(cx: &Ctx) -> u32 { col(cx, "AccentFillColorDefaultBrush", 0xFF005FB8) }
pub fn is_dark(cx: &Ctx) -> bool { cx.res.theme == Theme::Dark }
/// ARGB 乘透明度
pub fn alpha(argb: u32, a: f32) -> u32 { let al = ((argb >> 24) as f32 * a.clamp(0.0, 1.0)).round() as u32; (al << 24) | (argb & 0x00FF_FFFF) }
pub fn lerp(a: u32, b: u32, t: f32) -> u32 { crate::anim::lerp_argb(a, b, t.clamp(0.0, 1.0)) }
/// 布局取整的矩形
pub fn snap(r: Rect, s: f32) -> Rect { Rect::new(lr(r.x, s), lr(r.y, s), lr(r.w, s), lr(r.h, s)) }
/// 1 DIP 的整像素线宽（DIP）
pub fn hair(s: f32) -> f32 { (s.round().max(1.0)) / s }

fn paint_of(argb: u32) -> Paint<'static> { let mut p = Paint::default(); p.set_color(color(argb)); p.anti_alias = true; p }
fn push_rrect(pb: &mut PathBuilder, r: Rect, rad: f32) {
    let rad = rad.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    if rad <= 0.01 { pb.move_to(x0, y0); pb.line_to(x1, y0); pb.line_to(x1, y1); pb.line_to(x0, y1); pb.close(); return; }
    let k = 0.552_284_8 * rad;
    pb.move_to(x0 + rad, y0);
    pb.line_to(x1 - rad, y0);
    pb.cubic_to(x1 - rad + k, y0, x1, y0 + rad - k, x1, y0 + rad);
    pb.line_to(x1, y1 - rad);
    pb.cubic_to(x1, y1 - rad + k, x1 - rad + k, y1, x1 - rad, y1);
    pb.line_to(x0 + rad, y1);
    pb.cubic_to(x0 + rad - k, y1, x0, y1 - rad + k, x0, y1 - rad);
    pb.line_to(x0, y0 + rad);
    pb.cubic_to(x0, y0 + rad - k, x0 + rad - k, y0, x0 + rad, y0);
    pb.close();
}
pub fn rrect_path(r: Rect, rad: f32) -> Option<Path> {
    if r.w <= 0.0 || r.h <= 0.0 { return None; }
    let mut pb = PathBuilder::new();
    push_rrect(&mut pb, r, rad);
    pb.finish()
}
pub fn fill_rect(cv: &mut Canvas, r: Rect, argb: u32) {
    if argb >> 24 == 0 || r.w <= 0.0 || r.h <= 0.0 { return; }
    if let Some(rr) = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h) { let mut p = paint_of(argb); p.anti_alias = false; let t = cv.xf(); cv.pm.fill_rect(rr, &p, t, None); }
}
pub fn fill_rrect(cv: &mut Canvas, r: Rect, rad: f32, argb: u32) {
    if argb >> 24 == 0 || r.w <= 0.0 || r.h <= 0.0 { return; }
    if let Some(p) = rrect_path(r, rad) { let t = cv.xf(); cv.pm.fill_path(&p, &paint_of(argb), FillRule::Winding, t, None); }
}
/// 圆角矩形描边（线完全在矩形内侧）
pub fn stroke_rrect(cv: &mut Canvas, r: Rect, rad: f32, w: f32, argb: u32) {
    if argb >> 24 == 0 || r.w <= 0.0 || r.h <= 0.0 { return; }
    let h = w * 0.5;
    let inner = Rect::new(r.x + h, r.y + h, (r.w - w).max(0.0), (r.h - w).max(0.0));
    if let Some(p) = rrect_path(inner, (rad - h).max(0.0)) { let t = cv.xf(); let st = Stroke { width: w, ..Stroke::default() }; cv.pm.stroke_path(&p, &paint_of(argb), &st, t, None); }
}
/// 背景 + 1 像素描边（整像素对齐；背景铺满外框，描边环叠在上面，没有接缝）
pub fn panel(cv: &mut Canvas, r: Rect, rad: f32, bg: u32, border: u32) {
    let s = cv.scale;
    let r = snap(r, s);
    fill_rrect(cv, r, rad, bg);
    if border >> 24 != 0 { ring(cv, r, rad, hair(s), border); }
}
/// 圆角矩形环（外框 r，向内 t）
pub fn ring(cv: &mut Canvas, r: Rect, rad: f32, t: f32, argb: u32) {
    if argb >> 24 == 0 || r.w <= 0.0 || r.h <= 0.0 { return; }
    let mut pb = PathBuilder::new();
    push_rrect(&mut pb, r, rad);
    push_rrect(&mut pb, Rect::new(r.x + t, r.y + t, (r.w - 2.0 * t).max(0.0), (r.h - 2.0 * t).max(0.0)), (rad - t).max(0.0));
    if let Some(p) = pb.finish() { let tf = cv.xf(); cv.pm.fill_path(&p, &paint_of(argb), FillRule::EvenOdd, tf, None); }
}
/// 底边加深的控件描边（WinUI ControlElevationBorder：底部 1 像素用深一些的颜色）
pub fn elevation_ring(cv: &mut Canvas, r: Rect, rad: f32, top: u32, bottom: u32) {
    let s = cv.scale;
    let r = snap(r, s);
    let t = hair(s);
    ring(cv, r, rad, t, top);
    // 底边：裁出最下面 1 像素的环，用深色再画一次
    if bottom >> 24 != 0 {
        let clip = Rect::new(r.x, r.y + r.h - t - rad.min(t * 2.0), r.w, t + rad.min(t * 2.0));
        if let Some(mask) = cv.clip_mask(clip) {
            let mut pb = PathBuilder::new();
            push_rrect(&mut pb, r, rad);
            push_rrect(&mut pb, Rect::new(r.x + t, r.y + t, (r.w - 2.0 * t).max(0.0), (r.h - 2.0 * t).max(0.0)), (rad - t).max(0.0));
            if let Some(p) = pb.finish() { let tf = cv.xf(); cv.pm.fill_path(&p, &paint_of(bottom), FillRule::EvenOdd, tf, Some(&mask)); }
        }
    }
}
pub fn fill_circle(cv: &mut Canvas, cx_: f32, cy: f32, r: f32, argb: u32) {
    if argb >> 24 == 0 { return; }
    if let Some(p) = PathBuilder::from_circle(cx_, cy, r.max(0.01)) { let t = cv.xf(); cv.pm.fill_path(&p, &paint_of(argb), FillRule::Winding, t, None); }
}
pub fn stroke_circle(cv: &mut Canvas, cx_: f32, cy: f32, r: f32, w: f32, argb: u32) {
    if argb >> 24 == 0 { return; }
    if let Some(p) = PathBuilder::from_circle(cx_, cy, (r - w * 0.5).max(0.01)) { let t = cv.xf(); let st = Stroke { width: w, ..Stroke::default() }; cv.pm.stroke_path(&p, &paint_of(argb), &st, t, None); }
}
/// 折线（圆头圆角）
pub fn poly(cv: &mut Canvas, pts: &[(f32, f32)], w: f32, argb: u32) {
    if pts.len() < 2 || argb >> 24 == 0 { return; }
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    for p in &pts[1..] { pb.line_to(p.0, p.1); }
    if let Some(p) = pb.finish() { let t = cv.xf(); let st = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() }; cv.pm.stroke_path(&p, &paint_of(argb), &st, t, None); }
}
/// 折叠箭头：dir 0 下、1 上、2 左、3 右；size 为箭头宽度（DIP）
pub fn chevron(cv: &mut Canvas, x: f32, y: f32, size: f32, dir: u8, w: f32, argb: u32) {
    let h = size * 0.5;
    let q = size * 0.25;
    let pts = match dir {
        0 => [(x - h, y - q), (x, y + q), (x + h, y - q)],
        1 => [(x - h, y + q), (x, y - q), (x + h, y + q)],
        2 => [(x + q, y - h), (x - q, y), (x + q, y + h)],
        _ => [(x - q, y - h), (x + q, y), (x - q, y + h)],
    };
    poly(cv, &pts, w, argb);
}
/// 对勾（以 (x, y) 为中心，size 为宽）
pub fn check(cv: &mut Canvas, x: f32, y: f32, size: f32, w: f32, argb: u32) {
    let s = size;
    poly(cv, &[(x - s * 0.42, y + s * 0.02), (x - s * 0.12, y + s * 0.32), (x + s * 0.45, y - s * 0.30)], w, argb);
}
pub fn cross(cv: &mut Canvas, x: f32, y: f32, size: f32, w: f32, argb: u32) {
    let h = size * 0.5;
    poly(cv, &[(x - h, y - h), (x + h, y + h)], w, argb);
    poly(cv, &[(x + h, y - h), (x - h, y + h)], w, argb);
}
/// 放大镜
pub fn search(cv: &mut Canvas, x: f32, y: f32, size: f32, w: f32, argb: u32) {
    let r = size * 0.32;
    let (cx_, cy) = (x - size * 0.1, y - size * 0.1);
    stroke_circle(cv, cx_, cy, r + w * 0.5, w, argb);
    let d = r * 0.7071 + w * 0.3;
    poly(cv, &[(cx_ + d, cy + d), (x + size * 0.42, y + size * 0.42)], w, argb);
}
/// Segoe Fluent Icons 码位图标：系统字体优先，否则随包矢量（只覆盖部分码位）；都没有返回 false
pub fn glyph(cv: &mut Canvas, cx: &Ctx, ch: char, x: f32, y: f32, size: f32, argb: u32) -> bool {
    match cx.fonts.icon(ch, size) {
        Some(_) => { crate::controls::paint_symbol(cv, cx, ch, x, y, size, argb, None); true }
        None => false,
    }
}

// ── 文字 ──────────────────────────────────────────────
pub fn shape(cx: &Ctx, s: &str, size: f32, weight: u16) -> Shaped { cx.fonts.shape(s, size, weight) }
pub fn text_w(cx: &Ctx, s: &str, size: f32, weight: u16) -> f32 { cx.fonts.shape(s, size, weight).width }
/// 行高（DIP）
pub fn line_h(cx: &Ctx, size: f32, weight: u16) -> f32 { cx.fonts.line(size, weight).2 }
/// 在 (x, 行顶 y) 画一行字，返回宽度
pub fn text(cv: &mut Canvas, cx: &Ctx, s: &str, x: f32, y: f32, size: f32, weight: u16, argb: u32) -> f32 {
    let sh = cx.fonts.shape(s, size, weight);
    let asc = cx.fonts.line(size, weight).0;
    let sc = cx.scale;
    cx.fonts.draw(cv, &sh, lr(x, sc), lr(y + asc, sc), argb, None);
    sh.width
}
/// 竖直居中于 [y, y+h) 的一行字
pub fn text_vc(cv: &mut Canvas, cx: &Ctx, s: &str, x: f32, y: f32, h: f32, size: f32, weight: u16, argb: u32) -> f32 {
    let (asc, desc, _) = cx.fonts.line(size, weight);
    let top = y + (h - (asc + desc)) * 0.5;
    text(cv, cx, s, x, top, size, weight, argb)
}
/// 一段短文字（数字等）按字形墨迹的中心对准 (cx_, cy)：水平按前进宽度居中，竖直按实际字形上下边界居中，基线对齐物理像素
pub fn text_center_ink(cv: &mut Canvas, cx: &Ctx, s: &str, cx_: f32, cy: f32, size: f32, weight: u16, argb: u32) {
    let sh = cx.fonts.shape(s, size, weight);
    let sc = cx.scale;
    let base = match cx.fonts.ink_y(&sh) {
        Some((top, bot)) => cy + (top + bot) * 0.5,
        None => { let (asc, desc, _) = cx.fonts.line(size, weight); cy - (asc + desc) * 0.5 + asc }
    };
    cx.fonts.draw(cv, &sh, lr(cx_ - sh.width * 0.5, sc), lr(base, sc), argb, None);
}
/// 超出 max_w 时截断并加省略号；返回是否截断
pub fn text_ellipsis(cv: &mut Canvas, cx: &Ctx, s: &str, x: f32, y: f32, h: f32, max_w: f32, size: f32, weight: u16, argb: u32) -> bool {
    let sh = cx.fonts.shape(s, size, weight);
    let (asc, desc, _) = cx.fonts.line(size, weight);
    let top = y + (h - (asc + desc)) * 0.5;
    let sc = cx.scale;
    if sh.width <= max_w + 0.01 { cx.fonts.draw(cv, &sh, lr(x, sc), lr(top + asc, sc), argb, None); return false; }
    let ell = cx.fonts.shape("…", size, weight);
    let lim = (max_w - ell.width).max(0.0);
    let glyphs: Vec<G> = sh.glyphs.iter().filter(|g| g.x + g.adv <= lim + 0.01).cloned().collect();
    let w = glyphs.last().map(|g| g.x + g.adv).unwrap_or(0.0);
    let cut = Shaped { glyphs, width: w, size: sh.size };
    cx.fonts.draw(cv, &cut, lr(x, sc), lr(top + asc, sc), argb, None);
    cx.fonts.draw(cv, &ell, lr(x, sc) + w, lr(top + asc, sc), argb, None);
    true
}
/// 放不下时省略中间一段：路径从中间去掉几级文件夹，盘符和文件名都留着（`E:\\…\\pe\\boot.wim`）；还放不下就再省略文件名中间几个字，
/// 前面仍尽量留着位置（`E:\\系统\\zh-cn_wi…_x64.iso`）；不是路径的，去掉中间几个字。`fits` 判断一段文字放不放得下
pub fn middle_ellipsis(text: &str, fits: &dyn Fn(&str) -> bool) -> String {
    if fits(text) { return text.to_string(); }
    let parts: Vec<&str> = text.split('\\').collect();
    let last = parts.len() - 1;
    let mut leads: Vec<String> = Vec::new();
    if last > 1 {
        let inner = last - 1;
        for cut in 1..=inner {
            // 去掉的几级尽量居中
            let from = 1 + (inner - cut) / 2;
            let t = format!("{}\\…\\{}", parts[..from].join("\\"), parts[from + cut..].join("\\"));
            if fits(&t) { return t; }
        }
        // 文件名自己就放不下：从留得最多的位置说明开始试
        leads.push(format!("{}\\", parts[..last].join("\\")));
        if inner > 1 { leads.push(format!("{}\\…\\{}\\", parts[0], parts[last - 1])); }
        leads.push(format!("{}\\…\\", parts[0]));
        leads.push("…\\".into());
    } else if last == 1 {
        leads.push(format!("{}\\", parts[0]));
        leads.push("…\\".into());
    } else { leads.push(String::new()); }
    let name: Vec<char> = parts[last].chars().collect();
    // 在 lead 后面最多能留下文件名的几个字
    let trim = |lead: &str| -> (usize, String) {
        let make = |keep: usize| -> String {
            // 后半多留一点，扩展名和版本号都在后面
            let tail = keep.div_ceil(2);
            let head: String = name[..keep - tail].iter().collect();
            let end: String = name[name.len() - tail..].iter().collect();
            format!("{lead}{head}…{end}")
        };
        let (mut low, mut high) = (0, name.len().saturating_sub(1));
        while low < high { let mid = (low + high).div_ceil(2); if fits(&make(mid)) { low = mid; } else { high = mid - 1; } }
        (low, make(low))
    };
    let mut out = String::new();
    for lead in &leads {
        let (kept, shown) = trim(lead);
        out = shown;
        // 位置说明不能把文件名挤得认不出来
        if kept >= NAME_KEPT.min(name.len().saturating_sub(1)) { break; }
    }
    out
}
/// 省略以后文件名至少留几个字，不够就少写一点位置
const NAME_KEPT: usize = 24;
/// 多行折行文字：返回 (宽, 高)；cv = None 时只测量
pub fn wrapped(cv: Option<&mut Canvas>, cx: &Ctx, s: &str, x: f32, y: f32, max_w: f32, size: f32, weight: u16, argb: u32) -> (f32, f32) {
    let lines = cx.fonts.wrap(s, size, weight, max_w.max(1.0));
    let (asc, _, lh) = cx.fonts.line(size, weight);
    let w = lines.iter().map(|l| l.width).fold(0.0, f32::max);
    let h = lh * lines.len().max(1) as f32;
    if let Some(cv) = cv {
        let sc = cx.scale;
        for (i, l) in lines.iter().enumerate() { cx.fonts.draw(cv, l, lr(x, sc), lr(y + asc + lh * i as f32, sc), argb, None); }
    }
    (w, h)
}

// ── 亚克力 ─────────────────────────────────────────────
/// 三次盒式模糊（近似高斯 σ），就地处理预乘 RGBA；边缘按夹取
pub fn blur(pm: &mut Pixmap, sigma: f32) {
    if sigma < 0.5 { return; }
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    // 三次盒式：每次盒宽 ≈ sqrt(12σ²/3 + 1)
    let bw = ((12.0 * sigma * sigma / 3.0 + 1.0).sqrt().round() as usize).max(1);
    let r = bw / 2;
    let data = pm.data_mut();
    let mut tmp = vec![0u8; data.len()];
    for _ in 0..3 {
        box_pass(data, &mut tmp, w, h, r, true);
        box_pass(&tmp, data, w, h, r, false);
    }
}
fn box_pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize, horiz: bool) {
    let (n, lines) = if horiz { (w, h) } else { (h, w) };
    let idx = |line: usize, i: usize| if horiz { (line * w + i) * 4 } else { (i * w + line) * 4 };
    let div = (2 * r + 1) as u32;
    for line in 0..lines {
        let mut acc = [0u32; 4];
        for k in 0..(2 * r + 1) { let i = (k as isize - r as isize).clamp(0, n as isize - 1) as usize; let o = idx(line, i); for c in 0..4 { acc[c] += src[o + c] as u32; } }
        for i in 0..n {
            let o = idx(line, i);
            for c in 0..4 { dst[o + c] = ((acc[c] + div / 2) / div) as u8; }
            let add = (i + r + 1).min(n - 1);
            let sub = (i as isize - r as isize).max(0) as usize;
            let (oa, os) = (idx(line, add), idx(line, sub));
            for c in 0..4 { acc[c] = acc[c] + src[oa + c] as u32 - src[os + c] as u32; }
        }
    }
}
/// 亚克力配方（WinUI AcrylicBrush 的近似）：模糊背景 → 亮度层（luminosity 不透明度）→ 色调层（tint 不透明度）→ 2% 噪点。
/// bd：已模糊的面板背后内容（面板像素尺寸）；返回处理好的不透明像素图（None = 该画刷不是亚克力）。org：面板左上角的像素坐标（噪点按它取样，位置稳定）
pub fn acrylic_bake(cx: &Ctx, key: &str, mut bd: Pixmap, org: (i32, i32)) -> Option<Pixmap> {
    let (tint, tint_op, lum) = match cx.res.get(key) { Some(R::Acrylic(a)) => (cx.res.color(a.tint), a.tint_opacity, a.luminosity.unwrap_or(0.8)), _ => return None };
    let (tr, tg, tb) = (((tint >> 16) & 255) as f32, ((tint >> 8) & 255) as f32, (tint & 255) as f32);
    let (pw, ph) = (bd.width(), bd.height());
    let d = bd.data_mut();
    for y in 0..ph {
        for x in 0..pw {
            let o = ((y * pw + x) * 4) as usize;
            let a = d[o + 3] as f32 / 255.0;
            let (mut r, mut g, mut b) = if a > 0.0 { (d[o] as f32 / a, d[o + 1] as f32 / a, d[o + 2] as f32 / a) } else { (tr, tg, tb) };
            r = r * (1.0 - lum) + tr * lum; g = g * (1.0 - lum) + tg * lum; b = b * (1.0 - lum) + tb * lum;
            r = r * (1.0 - tint_op) + tr * tint_op; g = g * (1.0 - tint_op) + tg * tint_op; b = b * (1.0 - tint_op) + tb * tint_op;
            let n = noise((x as i32 + org.0) as u32, (y as i32 + org.1) as u32);
            d[o] = (r + n).round().clamp(0.0, 255.0) as u8; d[o + 1] = (g + n).round().clamp(0.0, 255.0) as u8; d[o + 2] = (b + n).round().clamp(0.0, 255.0) as u8; d[o + 3] = 255;
        }
    }
    Some(bd)
}
/// 把处理好的亚克力像素图填进圆角面板（没有就用 FallbackColor）
pub fn acrylic_fill(cv: &mut Canvas, cx: &Ctx, key: &str, panel: Rect, rad: f32, baked: Option<&Pixmap>) {
    acrylic_fill_in(cv, cx, key, panel, panel, rad, baked)
}
/// 同上，但只填 inner（BackgroundSizing=InnerBorderEdge：背景在边框以内）；像素图按 outer（取样时的面板）对齐
pub fn acrylic_fill_in(cv: &mut Canvas, cx: &Ctx, key: &str, outer: Rect, inner: Rect, rad: f32, baked: Option<&Pixmap>) {
    let s = cv.scale;
    let Some(bd) = baked else {
        let fb = match cx.res.get(key) { Some(R::Acrylic(a)) => cx.res.color(a.fallback), _ => col(cx, key, 0xFFF9F9F9) };
        fill_rrect(cv, inner, rad, fb);
        return;
    };
    // 在设备像素空间里画：路径与图案都按画布像素定位（图案的变换不能再叠加画布的 DIP→像素变换，
    // 否则在 100% 等缩放下图案会被移出自身范围，SpreadMode::Pad 把边缘一行拉满整个面板 → 竖条纹）
    let o = Rect::new(outer.x * s - cv.off.0, outer.y * s - cv.off.1, outer.w * s, outer.h * s);
    let dev = Rect::new(inner.x * s - cv.off.0, inner.y * s - cv.off.1, inner.w * s, inner.h * s);
    if let Some(path) = rrect_path(dev, rad * s) {
        let pat = Pattern::new(bd.as_ref(), SpreadMode::Pad, FilterQuality::Nearest, 1.0, Transform::from_translate(o.x.round(), o.y.round()));
        let p = Paint { shader: pat, anti_alias: true, ..Paint::default() };
        cv.pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
    }
}
fn noise(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6b343) ^ y.wrapping_mul(0xd8163841) ^ 0x2545F491;
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15;
    ((h & 0xFF) as f32 / 255.0 - 0.5) * 4.0
}

// ── 九宫格阴影源 ─────────────────────────────────────
/// 一份阴影图：投影元素在图中的像素矩形 caster，k = 角块向元素内部延伸的像素数（圆角 + 模糊）
pub struct ShadowSrc { pub cv: Canvas, pub caster: [i32; 4], pub k: i32 }
pub fn shadow_src(z: f32, radius: f32, theme: Theme, scale: f32) -> ShadowSrc {
    let rc = crate::shadow::recipe(z, theme);
    let blur = rc.ambient_blur.max(rc.dir_blur);
    let k_dip = radius + blur * 0.5 + 2.0;
    let c = (2.0 * k_dip + 4.0).ceil();
    let caster = Rect::new(0.0, 0.0, c, c);
    let b = crate::shadow::bounds(caster, z);
    let (w, h) = ((b.w * scale).ceil() as u32 + 2, (b.h * scale).ceil() as u32 + 2);
    let mut cv = Canvas::new(w, h, scale);
    cv.off = ((b.x * scale).floor(), (b.y * scale).floor());
    let mut caches: [crate::shadow::ShadowCache; 2] = Default::default();
    crate::shadow::paint(&mut cv, caster, radius, z, theme, 1.0, &mut caches);
    let x0 = (-cv.off.0) as i32; let y0 = (-cv.off.1) as i32;
    let cp = (c * scale).round() as i32;
    ShadowSrc { cv, caster: [x0, y0, x0 + cp, y0 + cp], k: (k_dip * scale).ceil() as i32 }
}
/// 九宫格切片：把阴影图贴到目标面板 t（窗口像素）周围；返回 (源矩形, 目标矩形) 列表（中间格是空心，不画）
pub fn nine(src: &ShadowSrc, t: [f32; 4]) -> Vec<([i32; 4], [f32; 4])> {
    let (sw, sh) = (src.cv.pm.width() as i32, src.cv.pm.height() as i32);
    let c = src.caster;
    let (tw, th) = (t[2] - t[0], t[3] - t[1]);
    if tw <= 0.5 || th <= 0.5 { return Vec::new(); }
    // 目标太小时角块按比例缩小
    let kx = (src.k as f32).min(tw * 0.5);
    let ky = (src.k as f32).min(th * 0.5);
    let sx = [0, c[0] + src.k, c[2] - src.k, sw];
    let sy = [0, c[1] + src.k, c[3] - src.k, sh];
    let dx = [t[0] - c[0] as f32, t[0] + kx, t[2] - kx, t[2] + (sw - c[2]) as f32];
    let dy = [t[1] - c[1] as f32, t[1] + ky, t[3] - ky, t[3] + (sh - c[3]) as f32];
    // 角块源宽按缩小比例取（保持贴图不变形太多）
    let kxs = (kx.round() as i32).max(1);
    let kys = (ky.round() as i32).max(1);
    let sx = [sx[0], c[0] + kxs.min(src.k), c[2] - kxs.min(src.k), sx[3]];
    let sy = [sy[0], c[1] + kys.min(src.k), c[3] - kys.min(src.k), sy[3]];
    let mut out = Vec::with_capacity(8);
    for j in 0..3 { for i in 0..3 {
        if i == 1 && j == 1 { continue; }
        let s = [sx[i], sy[j], sx[i + 1], sy[j + 1]];
        let d = [dx[i], dy[j], dx[i + 1], dy[j + 1]];
        if s[2] > s[0] && s[3] > s[1] && d[2] > d[0] && d[3] > d[1] { out.push((s, d)); }
    } }
    out
}
