//! 彩色字形：OpenType COLR / CPAL（v0 图层与 v1 绘制图）。
//! Segoe UI Emoji 等彩色字体的图层由 ttf-parser 解析（colr::Painter 回调），这里用 tiny-skia 在离屏小画布上光栅化，再合成到目标画布。
//! WinUI 的 TextBlock / TextBox 默认 IsColorFontEnabled=True：DirectWrite 用调色板 0 的颜色逐层绘制，调色板索引 0xFFFF 取文字前景色。
//! 本库只用 CPU 光栅，因此 Win8.1–11 与软件回退环境输出一致。
use rustybuzz::ttf_parser::{self, colr, GlyphId, OutlineBuilder, RgbaColor};
use tiny_skia::{BlendMode, Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, SweepGradient, Transform};

/// 光栅化后的彩色字形：pm 左上角相对字形原点（基线左端，设备像素）的偏移为 (left, top)。
pub struct ColorGlyph { pub left: i32, pub top: i32, pub pm: Pixmap }

struct Outline(PathBuilder);
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) { self.0.move_to(x, y) }
    fn line_to(&mut self, x: f32, y: f32) { self.0.line_to(x, y) }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) { self.0.quad_to(x1, y1, x, y) }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) { self.0.cubic_to(x1, y1, x2, y2, x, y) }
    fn close(&mut self) { self.0.close() }
}

fn col(c: RgbaColor) -> Color { Color::from_rgba8(c.red, c.green, c.blue, c.alpha) }
fn spread(e: colr::GradientExtend) -> SpreadMode {
    match e { colr::GradientExtend::Pad => SpreadMode::Pad, colr::GradientExtend::Repeat => SpreadMode::Repeat, colr::GradientExtend::Reflect => SpreadMode::Reflect }
}
/// COLRv1 CompositeMode → tiny-skia 混合模式（两者都按 Porter-Duff / W3C Compositing 定义）
fn blend(m: colr::CompositeMode) -> BlendMode {
    use colr::CompositeMode as M;
    match m {
        M::Clear => BlendMode::Clear, M::Source => BlendMode::Source, M::Destination => BlendMode::Destination,
        M::SourceOver => BlendMode::SourceOver, M::DestinationOver => BlendMode::DestinationOver, M::SourceIn => BlendMode::SourceIn,
        M::DestinationIn => BlendMode::DestinationIn, M::SourceOut => BlendMode::SourceOut, M::DestinationOut => BlendMode::DestinationOut,
        M::SourceAtop => BlendMode::SourceAtop, M::DestinationAtop => BlendMode::DestinationAtop, M::Xor => BlendMode::Xor, M::Plus => BlendMode::Plus,
        M::Screen => BlendMode::Screen, M::Overlay => BlendMode::Overlay, M::Darken => BlendMode::Darken, M::Lighten => BlendMode::Lighten,
        M::ColorDodge => BlendMode::ColorDodge, M::ColorBurn => BlendMode::ColorBurn, M::HardLight => BlendMode::HardLight, M::SoftLight => BlendMode::SoftLight,
        M::Difference => BlendMode::Difference, M::Exclusion => BlendMode::Exclusion, M::Multiply => BlendMode::Multiply, M::Hue => BlendMode::Hue,
        M::Saturation => BlendMode::Saturation, M::Color => BlendMode::Color, M::Luminosity => BlendMode::Luminosity,
    }
}
fn stops<I: Iterator<Item = colr::ColorStop>>(it: I) -> Vec<GradientStop> { it.map(|s| GradientStop::new(s.stop_offset, col(s.color))).collect() }

struct Painter<'f> {
    face: &'f ttf_parser::Face<'static>,
    w: u32, h: u32,
    /// 变换栈：字体单位 → 离屏画布像素（第 0 项为基准变换，含 y 轴翻转）
    xf: Vec<Transform>,
    /// 裁剪栈（每层是与上一层求交后的完整遮罩）
    clips: Vec<Mask>,
    /// 图层栈：第 0 层为输出；push_layer 新建透明层，pop_layer 按该层的混合模式合成到下一层
    layers: Vec<(Pixmap, BlendMode)>,
    /// outline_glyph 记下的轮廓（字体单位），供随后的 push_clip 使用
    outline: Option<Path>,
}
impl<'f> Painter<'f> {
    fn cur(&self) -> Transform { *self.xf.last().unwrap_or(&Transform::identity()) }
    fn clip_with(&mut self, path: Option<&Path>) {
        let t = self.cur();
        let mut m = match self.clips.last() { Some(top) => top.clone(), None => { let mut m = Mask::new(self.w, self.h).expect("mask"); m.data_mut().fill(255); m } };
        match path { Some(p) => m.intersect_path(p, FillRule::Winding, true, t), None => m.data_mut().fill(0) }
        self.clips.push(m);
    }
}
impl<'f> colr::Painter<'static> for Painter<'f> {
    fn outline_glyph(&mut self, g: GlyphId) {
        let mut b = Outline(PathBuilder::new());
        self.outline = self.face.outline_glyph(g, &mut b).and_then(|_| b.0.finish());
    }
    fn paint(&mut self, p: colr::Paint<'static>) {
        let t = self.cur();
        let shader = match p {
            colr::Paint::Solid(c) => Some(Shader::SolidColor(col(c))),
            colr::Paint::LinearGradient(g) => {
                // COLR 规范 "Linear gradients"：p1 沿与 p0→p2 垂直的方向投影，渐变线为 p0 → 投影点
                let (vx, vy) = (g.x2 - g.x0, g.y2 - g.y0);
                let (px, py) = (vy, -vx);
                let pp = px * px + py * py;
                let (ex, ey) = if pp > 0.0 { let d = ((g.x1 - g.x0) * px + (g.y1 - g.y0) * py) / pp; (g.x0 + px * d, g.y0 + py * d) } else { (g.x1, g.y1) };
                LinearGradient::new(Point::from_xy(g.x0, g.y0), Point::from_xy(ex, ey), stops(g.stops(0, &[])), spread(g.extend), t)
            }
            colr::Paint::RadialGradient(g) => RadialGradient::new(Point::from_xy(g.x0, g.y0), g.r0, Point::from_xy(g.x1, g.y1), g.r1, stops(g.stops(0, &[])), spread(g.extend), t),
            colr::Paint::SweepGradient(g) => SweepGradient::new(Point::from_xy(g.center_x, g.center_y), g.start_angle, g.end_angle, stops(g.stops(0, &[])), spread(g.extend), t),
        };
        let Some(shader) = shader else { return };
        let mut paint = Paint::default();
        paint.shader = shader;
        paint.anti_alias = false;
        let Some(r) = Rect::from_xywh(0.0, 0.0, self.w as f32, self.h as f32) else { return };
        let mask = self.clips.last();
        if let Some((pm, _)) = self.layers.last_mut() { pm.fill_rect(r, &paint, Transform::identity(), mask); }
    }
    fn push_clip(&mut self) { let p = self.outline.take(); self.clip_with(p.as_ref()); }
    fn push_clip_box(&mut self, b: colr::ClipBox) {
        let p = Rect::from_ltrb(b.x_min, b.y_min, b.x_max, b.y_max).map(PathBuilder::from_rect);
        self.clip_with(p.as_ref());
    }
    fn pop_clip(&mut self) { self.clips.pop(); }
    fn push_layer(&mut self, mode: colr::CompositeMode) {
        if let Some(pm) = Pixmap::new(self.w, self.h) { self.layers.push((pm, blend(mode))); }
    }
    fn pop_layer(&mut self) {
        if self.layers.len() < 2 { return; }
        let (top, mode) = self.layers.pop().unwrap();
        let pp = PixmapPaint { opacity: 1.0, blend_mode: mode, quality: FilterQuality::Nearest };
        if let Some((pm, _)) = self.layers.last_mut() { pm.draw_pixmap(0, 0, top.as_ref(), &pp, Transform::identity(), None); }
    }
    fn push_transform(&mut self, t: ttf_parser::Transform) {
        let c = self.cur();
        self.xf.push(c.pre_concat(Transform::from_row(t.a, t.b, t.c, t.d, t.e, t.f)));
    }
    fn pop_transform(&mut self) { if self.xf.len() > 1 { self.xf.pop(); } }
}

/// 字形是否带彩色图层（COLR 表中有该字形）
pub fn is_color(face: &ttf_parser::Face<'static>, gid: u16) -> bool { face.is_color_glyph(GlyphId(gid)) }

/// 光栅化一个彩色字形。px：字号（设备像素）；asc / desc：字体纵向度量（字体单位，正值），决定离屏画布高度；fg：文字前景色（ARGB）。
/// 离屏画布 = 前进宽 × (asc + desc)，四周各留 0.25 em，超出部分被裁掉。
pub fn render(face: &ttf_parser::Face<'static>, gid: u16, px: f32, asc: f32, desc: f32, fg: u32) -> Option<ColorGlyph> {
    let g = GlyphId(gid);
    if !face.is_color_glyph(g) { return None; }
    let upem = face.units_per_em() as f32;
    let k = px / upem;
    let adv = face.glyph_hor_advance(g).map(|a| a as f32).unwrap_or(upem) * k;
    let m = (px * 0.25).ceil();
    let left = -m;
    let top = -(asc * k + m).ceil();
    let w = (adv + 2.0 * m).ceil().max(1.0) as u32;
    let h = ((asc + desc) * k + 2.0 * m).ceil().max(1.0) as u32;
    let pm = Pixmap::new(w, h)?;
    let base = Transform::from_row(k, 0.0, 0.0, -k, -left, -top);
    let mut p = Painter { face, w, h, xf: vec![base], clips: Vec::new(), layers: vec![(pm, BlendMode::SourceOver)], outline: None };
    let fgc = RgbaColor::new((fg >> 16) as u8, (fg >> 8) as u8, fg as u8, (fg >> 24) as u8);
    face.paint_color_glyph(g, 0, fgc, &mut p)?;
    let (pm, _) = p.layers.into_iter().next()?;
    Some(ColorGlyph { left: left as i32, top: top as i32, pm })
}
