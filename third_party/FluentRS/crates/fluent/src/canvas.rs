//! 画布：tiny-skia CPU 光栅（唯一光栅器，GPU 永不参与光栅化 → GPU/软件环境逐像素一致）。坐标单位 DIP，xf() 映射到物理像素。
use crate::geom::Rect;
use crate::res::Brush;
use tiny_skia::*;

/// region：局部重绘时只更新的区域（DIP，窗口坐标）；画布本身仍是整窗大小，路径在与整帧绘制完全相同的坐标下光栅化，结果逐位一致。
pub struct Canvas { pub pm: Pixmap, pub scale: f32, pub off: (f32, f32), pub region: Option<Rect> }
pub fn color(argb: u32) -> Color { Color::from_rgba8((argb >> 16) as u8, (argb >> 8) as u8, argb as u8, (argb >> 24) as u8) }
impl Canvas {
    pub fn new(w: u32, h: u32, scale: f32) -> Canvas { Canvas { pm: Pixmap::new(w.max(1), h.max(1)).expect("pixmap"), scale, off: (0.0, 0.0), region: None } }
    /// 区域的像素范围（画布坐标）：x0, y0, x1, y1
    pub fn region_px(&self) -> (u32, u32, u32, u32) {
        let (w, h) = (self.pm.width(), self.pm.height());
        match self.region {
            None => (0, 0, w, h),
            Some(r) => {
                let s = self.scale;
                let f = |v: f32, lim: u32| (v.round().max(0.0) as u32).min(lim);
                (f(r.x * s - self.off.0, w), f(r.y * s - self.off.1, h), f((r.x + r.w) * s - self.off.0, w), f((r.y + r.h) * s - self.off.1, h))
            }
        }
    }
    /// 合成离屏层：src 的像素 (0,0) 对齐本画布像素 (x, y)（整数）；只合成 src 左上 limit 范围内、且落在本画布区域（region）里的部分。
    /// 逐像素 SourceOver，与合成整层后再看该区域的结果相同。
    pub fn composite_aligned(&mut self, src: &Canvas, x: i32, y: i32, limit: (u32, u32)) { self.composite_aligned_in(src, x, y, limit, None) }
    /// 同上，另把目标限制在 dclip（画布像素：x0, y0, x1, y1）之内（如 Expander 内容区）
    pub fn composite_aligned_in(&mut self, src: &Canvas, x: i32, y: i32, limit: (u32, u32), dclip: Option<(i32, i32, i32, i32)>) {
        let (mut rx0, mut ry0, mut rx1, mut ry1) = self.region_px();
        if let Some((cx0, cy0, cx1, cy1)) = dclip {
            rx0 = rx0.max(cx0.max(0) as u32); ry0 = ry0.max(cy0.max(0) as u32);
            rx1 = rx1.min(cx1.max(0) as u32); ry1 = ry1.min(cy1.max(0) as u32);
            if rx1 <= rx0 || ry1 <= ry0 { return; }
        }
        let sx0 = (rx0 as i32 - x).max(0) as u32;
        let sy0 = (ry0 as i32 - y).max(0) as u32;
        let sx1 = ((rx1 as i32 - x).max(0) as u32).min(limit.0).min(src.pm.width());
        let sy1 = ((ry1 as i32 - y).max(0) as u32).min(limit.1).min(src.pm.height());
        if sx1 <= sx0 || sy1 <= sy0 { return; }
        let Some(r) = IntRect::from_ltrb(sx0 as i32, sy0 as i32, sx1 as i32, sy1 as i32) else { return };
        let Some(sub) = src.pm.clone_rect(r) else { return };
        let paint = PixmapPaint { opacity: 1.0, blend_mode: BlendMode::SourceOver, quality: FilterQuality::Nearest };
        self.pm.draw_pixmap(x + sx0 as i32, y + sy0 as i32, sub.as_ref(), &paint, Transform::identity(), None);
    }
    /// 非预乘 ARGB → 画布像素（预乘 RGBA 字节）
    pub fn px_of(argb: u32) -> [u8; 4] { let c = color(argb).premultiply().to_color_u8(); [c.red(), c.green(), c.blue(), c.alpha()] }
    /// 把区域内像素直接写成某颜色（Source 语义，透明也能清）；颜色为非预乘 ARGB
    pub fn clear_region(&mut self, argb: u32) {
        let (x0, y0, x1, y1) = self.region_px();
        let c = color(argb).premultiply().to_color_u8();
        let px = [c.red(), c.green(), c.blue(), c.alpha()];
        let w = self.pm.width();
        let data = self.pm.data_mut();
        for y in y0..y1 { for x in x0..x1 { let i = ((y * w + x) * 4) as usize; data[i..i + 4].copy_from_slice(&px); } }
    }
    pub fn xf(&self) -> Transform { Transform::from_row(self.scale, 0.0, 0.0, self.scale, -self.off.0, -self.off.1) }
    pub fn clear(&mut self, argb: u32) { self.pm.fill(color(argb)); }
    /// 合成一个离屏层：以层中心为原点缩放（RenderTransformOrigin 0.5,0.5），带整体不透明度。x/y 为层左上角像素坐标。
    pub fn composite(&mut self, src: &Canvas, x: f32, y: f32, scale: f32, opacity: f32) {
        let (w, h) = (src.pm.width() as f32, src.pm.height() as f32);
        let t = Transform::from_translate(x + w * 0.5 - self.off.0, y + h * 0.5 - self.off.1).pre_scale(scale, scale).pre_translate(-w * 0.5, -h * 0.5);
        let q = if (scale - 1.0).abs() < 1e-6 { tiny_skia::FilterQuality::Nearest } else { tiny_skia::FilterQuality::Bilinear };
        let paint = tiny_skia::PixmapPaint { opacity: opacity.clamp(0.0, 1.0), blend_mode: tiny_skia::BlendMode::SourceOver, quality: q };
        self.pm.draw_pixmap(0, 0, src.pm.as_ref(), &paint, t, None);
    }
    /// XAML 画刷 → tiny-skia Paint。渐变：MappingMode Absolute/Relative + RelativeTransform（单位框坐标内的 ScaleTransform）。
    pub fn paint(&self, b: &Brush, bounds: Rect) -> Option<Paint<'static>> {
        let mut p = Paint::default();
        p.anti_alias = true;
        match b {
            Brush::Solid(c) => { if c >> 24 == 0 { return None; } p.set_color(color(*c)); }
            Brush::Grad(g) => {
                let map = |q: [f32; 2]| if g.absolute { (bounds.x + q[0], bounds.y + q[1]) } else { (bounds.x + q[0] * bounds.w, bounds.y + q[1] * bounds.h) };
                let (mut s, mut e) = (map(g.start), map(g.end));
                if let Some([sx, sy, cx, cy]) = g.rel {
                    let f = |q: (f32, f32)| {
                        let u = if bounds.w != 0.0 { (q.0 - bounds.x) / bounds.w } else { 0.0 };
                        let v = if bounds.h != 0.0 { (q.1 - bounds.y) / bounds.h } else { 0.0 };
                        (bounds.x + (cx + (u - cx) * sx) * bounds.w, bounds.y + (cy + (v - cy) * sy) * bounds.h)
                    };
                    s = f(s); e = f(e);
                }
                let stops: Vec<GradientStop> = g.stops.iter().map(|(o, c)| GradientStop::new(*o, color(*c))).collect();
                p.shader = LinearGradient::new(Point::from_xy(s.0, s.1), Point::from_xy(e.0, e.1), stops, SpreadMode::Pad, Transform::identity())?;
            }
        }
        Some(p)
    }
    pub fn fill_path(&mut self, path: &Path, b: &Brush, bounds: Rect, rule: FillRule) {
        if let Some(paint) = self.paint(b, bounds) { let t = self.xf(); self.pm.fill_path(path, &paint, rule, t, None); }
    }
    pub fn stroke_path(&mut self, path: &Path, b: &Brush, bounds: Rect, width: f32) {
        if let Some(paint) = self.paint(b, bounds) {
            let st = Stroke { width, ..Stroke::default() };
            let t = self.xf();
            self.pm.stroke_path(path, &paint, &st, t, None);
        }
    }
    pub fn fill_rect(&mut self, r: Rect, argb: u32) {
        if let Some(rr) = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h) { let p = PathBuilder::from_rect(rr); self.fill_path(&p, &Brush::Solid(argb), r, FillRule::Winding); }
    }
    /// 逐像素 SourceOver（预乘 RGBA）：src 的像素矩形 (sx, sy, w, h) 合成到本画布像素 (dx, dy)，两边按画布边界裁剪。
    /// 透明像素跳过、不透明像素直接拷贝；半透明 d = s + round(d·(255 − sa) / 255)。页面缓存、菜单层的合成都用它（整帧与局部结果一致）。
    pub fn blend_from(&mut self, src: &Canvas, sx: i32, sy: i32, dx: i32, dy: i32, w: i32, h: i32) { xfer(&src.pm, sx, sy, &mut self.pm, dx, dy, w, h, true) }
    /// 同上，但直接覆盖（Source）
    pub fn copy_from(&mut self, src: &Canvas, sx: i32, sy: i32, dx: i32, dy: i32, w: i32, h: i32) { xfer(&src.pm, sx, sy, &mut self.pm, dx, dy, w, h, false) }
    pub fn clip_mask(&self, r: Rect) -> Option<Mask> {
        let mut m = Mask::new(self.pm.width(), self.pm.height())?;
        let rr = tiny_skia::Rect::from_xywh(r.x, r.y, r.w, r.h)?;
        m.fill_path(&PathBuilder::from_rect(rr), FillRule::Winding, true, self.xf());
        Some(m)
    }
}

/// 位图（预乘 RGBA，像素顺序 R,G,B,A，每像素 4 字节）。克隆只增加引用计数；`key` 标识内容
///（局部重绘按它判断图是否换了：内容变了要换一个 key，`from_*` 按内容算）
#[derive(Clone)]
pub struct Image { pub w: u32, pub h: u32, pub data: std::sync::Arc<[u8]>, pub key: u64 }
impl Image {
    fn hash(w: u32, h: u32, d: &[u8]) -> u64 {
        let mut k = 0xcbf2_9ce4_8422_2325u64 ^ ((w as u64) << 32 | h as u64);
        for c in d.chunks(8) { let mut b = [0u8; 8]; b[..c.len()].copy_from_slice(c); k = (k ^ u64::from_le_bytes(b)).wrapping_mul(0x100_0000_01b3).rotate_left(5); }
        k
    }
    /// 预乘 RGBA（长度必须是 w × h × 4）
    pub fn from_premul(w: u32, h: u32, data: Vec<u8>) -> Option<Image> {
        if w == 0 || h == 0 || data.len() != w as usize * h as usize * 4 { return None; }
        Some(Image { w, h, key: Image::hash(w, h, &data), data: data.into() })
    }
    /// 非预乘 RGBA（PNG 解码结果等）：先乘上 alpha
    pub fn from_rgba(w: u32, h: u32, mut data: Vec<u8>) -> Option<Image> {
        for p in data.chunks_exact_mut(4) { let a = p[3] as u32; if a != 255 { for c in &mut p[..3] { *c = ((*c as u32 * a + 127) / 255) as u8; } } }
        Image::from_premul(w, h, data)
    }
    /// 预乘 BGRA（Win32 DIB、GetDIBits、图标位图的常见顺序）：交换 R、B
    pub fn from_bgra_premul(w: u32, h: u32, mut data: Vec<u8>) -> Option<Image> {
        for p in data.chunks_exact_mut(4) { p.swap(0, 2); }
        Image::from_premul(w, h, data)
    }
}
impl Canvas {
    /// 画一张位图，缩放到 dst（DIP，画布坐标），整体不透明度 opacity。只光栅化 dst 与局部重绘区（region）的交集，
    /// 大图局部重绘不必整张重画；放大 / 缩小用双线性过滤，1:1 时逐像素对齐（不糊）
    pub fn draw_image(&mut self, img: &Image, dst: Rect, opacity: f32) { self.draw_premul(&img.data, img.w, img.h, dst, opacity) }
    /// 同 draw_image，直接给预乘 RGBA 数据（长度 w × h × 4）
    pub fn draw_premul(&mut self, rgba: &[u8], w: u32, h: u32, dst: Rect, opacity: f32) {
        let Some(src) = tiny_skia::PixmapRef::from_bytes(rgba, w, h) else { return };
        let s = self.scale;
        // dst 的设备像素矩形（整像素边界，边缘不出现半透明缝）
        let (x0, y0) = ((dst.x * s - self.off.0).round(), (dst.y * s - self.off.1).round());
        let (x1, y1) = (((dst.x + dst.w) * s - self.off.0).round(), ((dst.y + dst.h) * s - self.off.1).round());
        if x1 <= x0 || y1 <= y0 { return; }
        let (rx0, ry0, rx1, ry1) = self.region_px();
        let (cx0, cy0, cx1, cy1) = (x0.max(rx0 as f32), y0.max(ry0 as f32), x1.min(rx1 as f32), y1.min(ry1 as f32));
        if cx1 <= cx0 || cy1 <= cy0 { return; }
        let (kx, ky) = ((x1 - x0) / w as f32, (y1 - y0) / h as f32);
        let q = if (kx - 1.0).abs() < 1e-4 && (ky - 1.0).abs() < 1e-4 { tiny_skia::FilterQuality::Nearest } else { tiny_skia::FilterQuality::Bilinear };
        let t = Transform::from_row(kx, 0.0, 0.0, ky, x0, y0);
        let paint = Paint { shader: tiny_skia::Pattern::new(src, tiny_skia::SpreadMode::Pad, q, opacity.clamp(0.0, 1.0), t), anti_alias: false, ..Paint::default() };
        if let Some(r) = tiny_skia::Rect::from_ltrb(cx0, cy0, cx1, cy1) { self.pm.fill_rect(r, &paint, Transform::identity(), None); }
    }
}

/// 像素块传送（预乘 RGBA），blend = SourceOver，否则 Source。
#[allow(clippy::too_many_arguments)]
pub fn xfer(src: &Pixmap, mut sx: i32, mut sy: i32, dst: &mut Pixmap, mut dx: i32, mut dy: i32, mut w: i32, mut h: i32, blend: bool) {
    if sx < 0 { dx -= sx; w += sx; sx = 0; }
    if sy < 0 { dy -= sy; h += sy; sy = 0; }
    if dx < 0 { sx -= dx; w += dx; dx = 0; }
    if dy < 0 { sy -= dy; h += dy; dy = 0; }
    w = w.min(src.width() as i32 - sx).min(dst.width() as i32 - dx);
    h = h.min(src.height() as i32 - sy).min(dst.height() as i32 - dy);
    if w <= 0 || h <= 0 { return; }
    let (sw, dw, n) = (src.width() as usize, dst.width() as usize, w as usize * 4);
    let s = src.data();
    let d = dst.data_mut();
    for y in 0..h as usize {
        let so = ((sy as usize + y) * sw + sx as usize) * 4;
        let doff = ((dy as usize + y) * dw + dx as usize) * 4;
        let (srow, drow) = (&s[so..so + n], &mut d[doff..doff + n]);
        if !blend { drow.copy_from_slice(srow); continue; }
        for (sp, dp) in srow.chunks_exact(4).zip(drow.chunks_exact_mut(4)) {
            let sa = sp[3];
            if sa == 0 { continue; }
            if sa == 255 { dp.copy_from_slice(sp); continue; }
            let inv = 255 - sa as u32;
            for c in 0..4 { let v = dp[c] as u32 * inv + 128; dp[c] = (sp[c] as u32 + ((v + (v >> 8)) >> 8)) as u8; }
        }
    }
}
/// 预乘 RGBA 字节 → BGRA（GDI 32 位 DIB、D2D B8G8R8A8）：按 32 位整数交换 R、B
pub fn rgba_to_bgra(src: &[u8], dst: &mut [u8]) {
    for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        let p = u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
        let q = (p & 0xFF00_FF00) | ((p >> 16) & 0xFF) | ((p & 0xFF) << 16);
        d.copy_from_slice(&q.to_le_bytes());
    }
}
