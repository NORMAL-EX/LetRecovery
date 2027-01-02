//! 合成：一帧 = 若干“层”（CPU 光栅好的像素图）按顺序贴到窗口上，每次贴图可带位移、缩放、裁剪与不透明度。
//! GPU 路径（Direct2D）与 CPU 路径（这里）用同一份绘制列表；动画只改列表里的参数，不重画层内容——
//! 这就是“动画不掉帧”的关键：下拉展开、提示淡入、对话框缩放、Toast 滑入，每帧只做合成。
use tiny_skia::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum LayerId {
    /// 窗口背景、内容区背景、页眉
    Under,
    /// 页面缓存（按滚动偏移贴到视口）
    Page,
    /// 导航窗格之上的按钮（汉堡 / 返回）与滚动条
    Over,
    /// 导航窗格（独立一层：开合动画只改合成裁剪与平移，不重画、不上传）
    Pane,
    /// 浮层内容（下拉、提示、对话框、Toast）
    Pop(u32),
    /// 浮层阴影（九宫格源图）
    Shadow(u32),
    /// 自绘标题栏（平台层画，见 title_bar.rs）
    Title,
}
/// 一次贴图：把层 layer 的像素矩形 src 贴到窗口像素矩形 dst（大小不同即缩放），只在 clip（窗口像素）内可见。
/// fill = Some(颜色)：不取层，直接用颜色（乘 opacity）填 dst（对话框遮罩）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draw { pub layer: LayerId, pub src: [i32; 4], pub dst: [f32; 4], pub opacity: f32, pub clip: Option<[f32; 4]>, pub fill: Option<u32> }
impl Draw {
    pub fn bounds(&self) -> [f32; 4] {
        match self.clip { Some(c) => [self.dst[0].max(c[0]), self.dst[1].max(c[1]), self.dst[2].min(c[2]), self.dst[3].min(c[3])], None => self.dst }
    }
    pub fn key(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut f = |v: u64| { h = (h ^ v).wrapping_mul(0x100_0000_01b3); };
        f(match self.layer { LayerId::Under => 1, LayerId::Page => 2, LayerId::Over => 3, LayerId::Pane => 6, LayerId::Pop(i) => 4 + ((i as u64) << 8), LayerId::Shadow(i) => 5 + ((i as u64) << 8), LayerId::Title => 7 });
        for v in self.src { f(v as u64); }
        for v in self.dst { f(v.to_bits() as u64); }
        f(self.opacity.to_bits() as u64);
        if let Some(c) = self.clip { for v in c { f(v.to_bits() as u64); } }
        f(self.fill.unwrap_or(0) as u64);
        h
    }
}
/// 一帧的输出：绘制列表 + 各层这一帧改动过的像素块（GPU 只上传这些）+ 窗口上需要重新合成的区域（CPU / 局部呈现用）
#[derive(Default)]
pub struct FrameOut {
    pub draws: Vec<Draw>,
    pub dirty: Vec<(LayerId, [i32; 4])>,
    /// 窗口像素区域；full = true 表示整窗
    pub damage: Vec<[i32; 4]>,
    pub full: bool,
    /// 这一帧有任何变化（需要呈现）
    pub present: bool,
}
pub fn isect(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    if r[2] > r[0] && r[3] > r[1] { Some(r) } else { None }
}
/// CPU 合成：dst 的像素 (0, 0) 对应窗口像素 origin；只重新合成窗口像素区域 region（先清成 bg）
pub fn compose_cpu<'p>(dst: &mut Pixmap, origin: (i32, i32), region: [i32; 4], bg: u32, draws: &[Draw], get: &dyn Fn(LayerId) -> Option<&'p Pixmap>) {
    let (w, h) = (dst.width() as i32, dst.height() as i32);
    let (ox, oy) = origin;
    // region → dst 像素
    let reg = [(region[0] - ox).max(0), (region[1] - oy).max(0), (region[2] - ox).min(w), (region[3] - oy).min(h)];
    if reg[2] <= reg[0] || reg[3] <= reg[1] { return; }
    let regf = [reg[0] as f32, reg[1] as f32, reg[2] as f32, reg[3] as f32];
    {
        let c = crate::canvas::color(bg).premultiply().to_color_u8();
        let px = [c.red(), c.green(), c.blue(), c.alpha()];
        let data = dst.data_mut();
        for y in reg[1]..reg[3] {
            let row = &mut data[((y * w + reg[0]) * 4) as usize..((y * w + reg[2]) * 4) as usize];
            for p in row.chunks_exact_mut(4) { p.copy_from_slice(&px); }
        }
    }
    let (fx, fy) = (ox as f32, oy as f32);
    for d in draws {
        let b = d.bounds();
        let Some(vis) = isect([b[0] - fx, b[1] - fy, b[2] - fx, b[3] - fy], regf) else { continue };
        if d.opacity <= 0.0 { continue; }
        let rect = match tiny_skia::Rect::from_ltrb(vis[0], vis[1], vis[2], vis[3]) { Some(r) => r, None => continue };
        if let Some(c) = d.fill {
            let mut p = Paint::default();
            p.set_color(crate::canvas::color(crate::app::draw::alpha(c, d.opacity)));
            p.anti_alias = false;
            dst.fill_rect(rect, &p, Transform::identity(), None);
            continue;
        }
        let Some(src) = get(d.layer) else { continue };
        let (sw, sh) = ((d.src[2] - d.src[0]) as f32, (d.src[3] - d.src[1]) as f32);
        if sw <= 0.0 || sh <= 0.0 { continue; }
        let kx = (d.dst[2] - d.dst[0]) / sw;
        let ky = (d.dst[3] - d.dst[1]) / sh;
        let tx = d.dst[0] - fx - d.src[0] as f32 * kx;
        let ty = d.dst[1] - fy - d.src[1] as f32 * ky;
        let exact = (kx - 1.0).abs() < 1e-4 && (ky - 1.0).abs() < 1e-4 && (tx - tx.round()).abs() < 1e-3 && (ty - ty.round()).abs() < 1e-3;
        if exact && d.opacity >= 0.999 {
            let (x0, y0, x1, y1) = (vis[0].round() as i32, vis[1].round() as i32, vis[2].round() as i32, vis[3].round() as i32);
            blend_rows(src, dst, x0 - tx.round() as i32, y0 - ty.round() as i32, x0, y0, x1 - x0, y1 - y0);
            continue;
        }
        let q = if exact { FilterQuality::Nearest } else { FilterQuality::Bilinear };
        let pat = Pattern::new(src.as_ref(), SpreadMode::Pad, q, d.opacity.min(1.0), Transform::from_row(kx, 0.0, 0.0, ky, tx, ty));
        let p = Paint { shader: pat, anti_alias: false, ..Paint::default() };
        dst.fill_rect(rect, &p, Transform::identity(), None);
    }
}
/// 预乘像素 SourceOver（整像素对齐）
fn blend_rows(src: &Pixmap, dst: &mut Pixmap, mut sx: i32, mut sy: i32, mut dx: i32, mut dy: i32, mut w: i32, mut h: i32) {
    let (sw, sh, dw, dh) = (src.width() as i32, src.height() as i32, dst.width() as i32, dst.height() as i32);
    if sx < 0 { dx -= sx; w += sx; sx = 0; }
    if sy < 0 { dy -= sy; h += sy; sy = 0; }
    if dx < 0 { sx -= dx; w += dx; dx = 0; }
    if dy < 0 { sy -= dy; h += dy; dy = 0; }
    w = w.min(sw - sx).min(dw - dx);
    h = h.min(sh - sy).min(dh - dy);
    if w <= 0 || h <= 0 { return; }
    let s = src.data();
    let d = dst.data_mut();
    for y in 0..h {
        let so = (((sy + y) * sw + sx) * 4) as usize;
        let doff = (((dy + y) * dw + dx) * 4) as usize;
        let sr = &s[so..so + (w * 4) as usize];
        let dr = &mut d[doff..doff + (w * 4) as usize];
        for (sp, dp) in sr.chunks_exact(4).zip(dr.chunks_exact_mut(4)) {
            let a = sp[3] as u32;
            if a == 0 { continue; }
            if a == 255 { dp.copy_from_slice(sp); continue; }
            let ia = 255 - a;
            for c in 0..4 { dp[c] = (sp[c] as u32 + (dp[c] as u32 * ia + 127) / 255) as u8; }
        }
    }
}
