// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 冬天的主页：整页飘雪，窗口底边积着雪；可以用鼠标推雪、滚雪球、堆雪人（怎么动、怎么才算在玩见 [`crate::snow_world`]）。
//!
//! 从小雪节气下到立春（南半球相差半年），越接近大寒积得越厚；纪念日当天也会下。
//!
//! 画法是平涂的纸片：一种雪色、一种阴影色，加一点颗粒和不规则的边，没有渐变光晕。画面全部放在合成层里：雪花和雪球只
//! 移动贴图，雪面只重画变了的那几列，下雪时页面本身不重画。指针在按钮上时照常点按钮，在空白处才是玩雪。
use crate::model::CivilDate;
use crate::snow_world::{sample, stretch, Ball, Relic, RelicKind, World, HIGHEST, MAX_BALLS, STEP};
use crate::solar_terms;
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::ext::{CompLayer, Control};
use fluent::geom::Rect;
use fluent::ui::{Ctx, Host, Input};
use fluent::vis::V;
use std::cell::RefCell;
use std::rc::Rc;
use tiny_skia::{FillRule, Paint, PathBuilder, Stroke};

/// 雪季从哪个节气到哪个节气：北半球小雪到立春，南半球小满到立秋
const NORTH: (usize, usize) = (21, 2);
const SOUTH: (usize, usize) = (9, 14);

/// 季节与北半球相反的国家和地区
pub(crate) fn is_southern(region: &str) -> bool {
    [
        "AU", "NZ", "AR", "CL", "UY", "PY", "ZA", "LS", "SZ", "NA", "BW", "MG", "FJ",
    ]
    .contains(&region)
}

/// 一年里第几天是这个节气；超出节气表的年份用常见的日期
pub(crate) fn term_day(year: i32, index: usize) -> i32 {
    let month = (index / 2 + 1) as u8;
    let start = CivilDate::new(year, month, 1);
    (0..31)
        .find(|day| solar_terms::on(start.add_days(*day)) == Some(index))
        .map_or_else(
            || start.days() + if index.is_multiple_of(2) { 5 } else { 21 },
            |day| start.days() + day,
        )
}

/// 现在是不是下雪的季节；是的话返回积雪的程度（0–1，季节中间最厚）
pub fn season(date: CivilDate, region: &str) -> Option<f32> {
    let today = date.days();
    let (first, last) = if is_southern(region) { SOUTH } else { NORTH };
    // 北半球的雪季跨年：今年开始的，或者去年开始、还没结束的
    [date.year - 1, date.year].into_iter().find_map(|year| {
        let from = term_day(year, first);
        let to = term_day(if last < first { year + 1 } else { year }, last);
        (from..to).contains(&today).then(|| {
            let progress = (today - from) as f32 / (to - from) as f32;
            0.35 + 0.65 * (progress * std::f32::consts::PI).sin()
        })
    })
}

/// 地面层的高度：积雪最高的地方再留一点边
const GROUND: f32 = HIGHEST + 6.0;
/// 层的次序（后面的盖住前面的）：雪球、碎块、掉落的东西、落点提示、地面、雪花与碎雪。碎块在地面后面，底下陷在雪里
const LUMPS: usize = MAX_BALLS;
const RELICS: usize = LUMPS + 1;
const SPOT: usize = RELICS + 1;
const FIELD: usize = SPOT + 1;
const AIR: usize = FIELD + 1;
const LAYERS: usize = AIR + 1;
/// 掉落物每格多大、一行几个、一共几格
const RELIC_CELL: f32 = 68.0;
const RELIC_ROW: usize = 6;
const RELIC_CELLS: usize = 24;
/// 雪花贴图：三种远近，各几种大小、几种形状；碎雪几种大小
const FLAKES: [[f32; 2]; 3] = [[1.0, 1.35], [1.6, 2.05], [2.5, 3.1]];
const SHAPES: usize = 6;
const CLUMPS: [f32; 6] = [2.0, 3.0, 4.5, 7.0, 11.0, 17.0];
/// 碎块贴图：几种大小、几种形状
const CHUNKS: [f32; 8] = [4.0, 6.0, 9.0, 13.0, 19.0, 27.0, 38.0, 52.0];
const CHUNK_SHAPES: usize = 4;

/// 主页上的雪。换到别的页面再回来，雪人还在
#[derive(Clone)]
pub struct Snow(Rc<RefCell<World>>);

impl Snow {
    /// `season`：[`season`] 的返回值；`seed` 决定雪花从哪里落下
    pub fn new(season: f32, seed: u32) -> Snow {
        Snow(Rc::new(RefCell::new(World::new(season, seed))))
    }
    /// 过了零点，积雪的程度可能变了
    pub fn set_season(&self, season: f32) {
        self.0.borrow_mut().set_season(season);
    }
}

// ───────────────────────────── 颜色与颗粒 ─────────────────────────────

type Rgb = [f32; 3];

#[inline(always)]
fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// 固定的颗粒，0..1
#[inline(always)]
fn grain(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 13;
    (n & 0xFFFF) as f32 * (1.0 / 65_535.0)
}
/// 平滑的斑驳，0..1。坐标不能是负数（直接截断取整，比 floor 快得多）
#[inline(always)]
fn mottle(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x as i32, y as i32);
    let tx = smooth(0.0, 1.0, x - ix as f32);
    let ty = smooth(0.0, 1.0, y - iy as f32);
    let top = grain(ix, iy) + (grain(ix + 1, iy) - grain(ix, iy)) * tx;
    let low = grain(ix, iy + 1) + (grain(ix + 1, iy + 1) - grain(ix, iy + 1)) * tx;
    top + (low - top) * ty
}

#[derive(Clone, Copy, PartialEq)]
struct Palette {
    snow: Rgb,
    shade: Rgb,
    /// 飘着的雪花：颜色，与远、中、近的不透明度
    flake: u32,
    fade: [f32; 3],
    /// 树枝
    wood: u32,
}

impl Palette {
    fn of(cx: &Ctx) -> Palette {
        if draw::is_dark(cx) {
            Palette {
                snow: [232.0, 233.0, 231.0],
                shade: [176.0, 181.0, 186.0],
                flake: 0xFFE8_E9E7,
                fade: [0.34, 0.58, 0.86],
                wood: 0xFF8C_7B6E,
            }
        } else {
            // 浅色页面上纯白看不见：用淡淡的灰蓝
            Palette {
                snow: [220.0, 231.0, 241.0],
                shade: [164.0, 185.0, 205.0],
                flake: 0xFFA9_BFD2,
                fade: [0.45, 0.70, 0.95],
                wood: 0xFF5A_4E47,
            }
        }
    }
}

/// 写一个像素：雪色按 `tone` 往阴影色偏，`cover` 是边缘的覆盖率（预乘）
#[inline(always)]
fn dab(pixel: &mut [u8], colors: &Palette, tone: f32, cover: f32) {
    let tone = tone.clamp(0.0, 1.0);
    for (i, c) in pixel[..3].iter_mut().enumerate() {
        let color = colors.snow[i] + (colors.shade[i] - colors.snow[i]) * tone;
        *c = (color * cover + 0.5) as u8;
    }
    pixel[3] = (255.0 * cover + 0.5) as u8;
}

pub(crate) fn hash(parts: &[u64]) -> u64 {
    parts.iter().fold(0xcbf2_9ce4_8422_2325, |k, v| {
        (k ^ v).wrapping_mul(0x100_0000_01b3).rotate_left(17)
    })
}

/// 重新开一张透明画布（像素大小）
pub(crate) fn clear(layer: &mut CompLayer, w: u32, h: u32, scale: f32) {
    let (w, h) = (w.max(1), h.max(1));
    if layer.cv.pm.width() != w || layer.cv.pm.height() != h || layer.cv.scale != scale {
        layer.cv = Canvas::new(w, h, scale);
    } else {
        layer.cv.pm.data_mut().fill(0);
    }
    layer.dirty.push([0, 0, w as i32, h as i32]);
}

// ───────────────────────────── 雪面 ─────────────────────────────

/// 画一段雪面：`from..to` 是画布里的像素列，画布底边就是窗口底边
fn paint_surface(cv: &mut Canvas, colors: &Palette, heights: &[f32], from: u32, to: u32) {
    let s = cv.scale;
    let (width, rows) = (cv.pm.width(), cv.pm.height());
    let data = cv.pm.data_mut();
    for px in from..to.min(width) {
        for py in 0..rows {
            let at = ((py * width + px) * 4) as usize;
            data[at..at + 4].fill(0);
        }
        let x = (px as f32 + 0.5) / s;
        // 手撕纸一样的边：起伏很小，位置固定
        let torn = (mottle(x * 0.055, 3.0) - 0.5) * 2.4 + (mottle(x * 0.19, 9.0) - 0.5) * 1.1;
        let height = (sample(heights, x) + torn).max(0.0);
        let top = rows as f32 - height * s;
        for py in (top.floor().max(0.0) as u32)..rows {
            let y = py as f32;
            let cover = (y + 1.0 - top).clamp(0.0, 1.0);
            let depth = ((y + 0.5 - top) / s).max(0.0);
            let patch = mottle(x * 0.021, depth * 0.045 + 40.0);
            let mut tone = smooth(0.52, 0.95, patch) * 0.20 + smooth(14.0, 110.0, depth) * 0.22;
            tone += (grain(px as i32, py as i32) - 0.5) * 0.10;
            let at = ((py * width + px) * 4) as usize;
            dab(&mut data[at..at + 4], colors, tone, cover);
        }
    }
}

// ───────────────────────────── 雪球与雪人 ─────────────────────────────

fn paint(color: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(fluent::canvas::color(color));
    p.anti_alias = true;
    p
}

/// 雪球现在的样子
#[derive(Clone, Copy, Default)]
struct Look {
    angle: f32,
    /// 压在上面的球（半径、离得多远），在它底下留一道影子
    over: Option<(f32, f32)>,
    /// 压扁了多少
    squash: f32,
}

/// 一个平涂的雪球，球心 `centre` 和半径都是像素，画在空白画布上。
/// 大雪球滚动时每帧都要重画，所以边缘的计算只在边缘做，表面的深浅按 4 像素一格算好再插值
fn paint_ball(cv: &mut Canvas, colors: &Palette, (cx, cy): (f32, f32), r: f32, look: Look) {
    const CELL: usize = 4;
    let (w, h) = (cv.pm.width() as i32, cv.pm.height() as i32);
    let (sin, cos) = look.angle.sin_cos();
    let (wide, tall) = stretch(look.squash);
    // 球自己的坐标：边的起伏和表面的深浅跟着球转，看得出在滚
    let turned = |dx: f32, dy: f32| (dx * cos + dy * sin, dy * cos - dx * sin);
    let reach = r * 1.02 + 2.0;
    let inner = (r * 0.975 - 1.0).max(0.0);
    let left = ((cx - reach * wide) as i32).max(0);
    let top = ((cy - reach * tall) as i32).max(0);
    let columns = (reach * wide * 2.0) as usize / CELL + 3;
    let lines = (reach * tall * 2.0) as usize / CELL + 3;
    let mut depth = Vec::with_capacity(columns * lines);
    for j in 0..lines {
        for i in 0..columns {
            let x = (left as f32 + (i * CELL) as f32 - cx) / wide;
            let y = (top as f32 + (j * CELL) as f32 - cy) / tall;
            let (u, v) = turned(x, y);
            let patch = mottle(u / r * 2.6 + 20.0, v / r * 2.6 + 20.0);
            depth.push(smooth(0.50, 0.92, patch) * 0.24);
        }
    }
    let data = cv.pm.data_mut();
    for y in top..((cy + reach * tall) as i32 + 1).min(h) {
        let dy = (y as f32 + 0.5 - cy) / tall;
        let half = (reach * reach - dy * dy).max(0.0).sqrt() * wide;
        let from = ((cx - half) as i32).max(left);
        let to = ((cx + half) as i32 + 1).min(w);
        let j = (y - top) as usize;
        let below = (j % CELL) as f32 / CELL as f32;
        let rows = &depth[j / CELL * columns..][..columns * 2];
        for x in from..to {
            let dx = (x as f32 + 0.5 - cx) / wide;
            let far = dx * dx + dy * dy;
            let cover = if far < inner * inner {
                1.0
            } else {
                let (u, v) = turned(dx, dy);
                let turn = v.atan2(u);
                let uneven = 0.007 * (2.0 * turn + 0.7).sin()
                    + 0.006 * (3.0 * turn + 2.1).sin()
                    + 0.004 * (7.0 * turn + 4.0).sin();
                (r * (1.0 + uneven) - far.sqrt() + 0.5).clamp(0.0, 1.0)
            };
            if cover <= 0.0 {
                continue;
            }
            // 右下方有一片影子，边界是颗粒状的
            let noise = grain(x, y) - 0.5;
            let toward = (dx * 0.60 + dy * 0.80) / r + noise * 0.34;
            let mut tone = smooth(0.30, 1.02, toward) * 0.62 + noise * 0.08;
            let i = (x - left) as usize;
            let along = (i % CELL) as f32 / CELL as f32;
            let i = i / CELL;
            let a = rows[i] + (rows[i + 1] - rows[i]) * along;
            let b = rows[columns + i] + (rows[columns + i + 1] - rows[columns + i]) * along;
            tone += a + (b - a) * below;
            if let Some((above, gap)) = look.over {
                let away = (dx * wide).hypot(dy * tall + gap) - above;
                tone += (1.0 - smooth(0.0, r * 0.20, away)) * 0.42;
            }
            let at = ((y * w + x) * 4) as usize;
            dab(&mut data[at..at + 4], colors, tone, cover);
        }
    }
}

/// 一道裂缝：六个拐点，都是球半径的倍数
type Crack = [(f32, f32); 6];
const CRACKS: [Crack; 4] = [
    [
        (-0.08, -0.78),
        (-0.20, -0.52),
        (-0.10, -0.30),
        (-0.26, -0.06),
        (-0.21, 0.20),
        (-0.33, 0.40),
    ],
    [
        (0.30, -0.66),
        (0.42, -0.46),
        (0.33, -0.22),
        (0.48, -0.02),
        (0.50, 0.22),
        (0.62, 0.38),
    ],
    [
        (-0.46, -0.50),
        (-0.57, -0.30),
        (-0.48, -0.10),
        (-0.60, 0.12),
        (-0.53, 0.32),
        (-0.58, 0.46),
    ],
    [
        (0.06, -0.22),
        (0.22, -0.12),
        (0.34, 0.06),
        (0.28, 0.26),
        (0.41, 0.42),
        (0.43, 0.60),
    ],
];

/// 被压着时裂开的几道缝，从上面往下爬；`grow` 从 0 到 1。球心与半径是 DIP
fn paint_cracks(
    cv: &mut Canvas,
    colors: &Palette,
    (cx, cy): (f32, f32),
    r: f32,
    squash: f32,
    grow: f32,
) {
    let (wide, tall) = stretch(squash);
    let [red, green, blue] = colors.shade.map(|c| (c * 0.72) as u32);
    let color = 0xFF00_0000 | red << 16 | green << 8 | blue;
    for (k, crack) in CRACKS.iter().enumerate() {
        let at = |(x, y): (f32, f32)| (cx + x * r * wide, cy + y * r * tall);
        // 一道接一道地裂，每道从上往下爬
        let done = ((grow - 0.12 * k as f32) * 1.5).clamp(0.0, 1.0) * (crack.len() - 1) as f32;
        let whole = done as usize;
        let mut points: Vec<(f32, f32)> = crack[..=whole].iter().map(|p| at(*p)).collect();
        if let Some(next) = crack.get(whole + 1).filter(|_| done > whole as f32) {
            let (a, part) = (crack[whole], done - whole as f32);
            points.push(at((
                a.0 + (next.0 - a.0) * part,
                a.1 + (next.1 - a.1) * part,
            )));
        }
        if points.len() > 1 {
            line(cv, &points, (r * 0.026).clamp(0.9, 2.6), color);
        }
    }
}

/// 一块碎雪：有棱有角的一团，平涂加一点阴影。球心与大小是像素
fn paint_chunk(cv: &mut Canvas, colors: &Palette, (cx, cy): (f32, f32), r: f32, shape: usize) {
    let (w, h) = (cv.pm.width() as i32, cv.pm.height() as i32);
    const CORNERS: usize = 7;
    // 各个角的方向和远近，形状固定；边是直的，所以看起来是掰碎的
    let corner = |i: usize| {
        let i = i % CORNERS;
        let shift = grain(shape as i32 * 7 + 3, i as i32) - 0.5;
        let turn = (i as f32 + shift * 0.6) / CORNERS as f32 * std::f32::consts::TAU;
        let far = r * (0.80 + 0.24 * grain(shape as i32 * 7 + 90, i as i32));
        (turn.cos() * far, turn.sin() * far * 0.86)
    };
    let corners: Vec<(f32, f32)> = (0..CORNERS).map(corner).collect();
    let data = cv.pm.data_mut();
    let reach = r * 1.08 + 2.0;
    for y in ((cy - reach) as i32).max(0)..((cy + reach) as i32 + 1).min(h) {
        for x in ((cx - reach) as i32).max(0)..((cx + reach) as i32 + 1).min(w) {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            // 到各条边的距离里最小的那个（凸多边形）
            let mut inside = f32::MAX;
            for i in 0..CORNERS {
                let (a, b) = (corners[i], corners[(i + 1) % CORNERS]);
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let cross = ex * (dy - a.1) - ey * (dx - a.0);
                inside = inside.min(cross / ex.hypot(ey).max(0.001));
            }
            // 角稍微磨圆一点
            let cover = (inside + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let noise = grain(x, y) - 0.5;
            let toward = (dx * 0.45 + dy * 0.90) / r + noise * 0.30;
            let patch = mottle(dx / r * 1.6 + 30.0 + shape as f32, dy / r * 1.6 + 30.0);
            let tone =
                smooth(-0.05, 0.75, toward) * 0.58 + smooth(0.5, 0.95, patch) * 0.18 + noise * 0.08;
            let at = ((y * w + x) * 4) as usize;
            dab(&mut data[at..at + 4], colors, tone, cover);
        }
    }
}

const COAL: u32 = 0xFF3A_3B3E;
const CARROT: u32 = 0xFFE5_7B3A;
const CARROT_DARK: u32 = 0xFFC9_602A;
/// 帽子：毛线、礼帽、水桶
const WOOL: u32 = 0xFFF1_EDE4;
const FELT: u32 = 0xFF44_464C;
const FELT_LIGHT: u32 = 0xFF5C_5F67;
const TIN: u32 = 0xFFD8_9B3C;
const TIN_DARK: u32 = 0xFFB4_7C28;

fn fill(cv: &mut Canvas, path: Option<tiny_skia::Path>, color: u32) {
    if let Some(path) = path {
        let at = cv.xf();
        cv.pm
            .fill_path(&path, &paint(color), FillRule::Winding, at, None);
    }
}
fn dot(cv: &mut Canvas, x: f32, y: f32, r: f32, color: u32) {
    fill(cv, PathBuilder::from_circle(x, y, r.max(0.4)), color);
}
fn line(cv: &mut Canvas, points: &[(f32, f32)], width: f32, color: u32) {
    let mut path = PathBuilder::new();
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            path.move_to(*x, *y);
        } else {
            path.line_to(*x, *y);
        }
    }
    let Some(path) = path.finish() else { return };
    let stroke = Stroke {
        width,
        line_cap: tiny_skia::LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..Stroke::default()
    };
    let at = cv.xf();
    cv.pm.stroke_path(&path, &paint(color), &stroke, at, None);
}

/// 胡萝卜：从 (x, y) 朝 `angle` 方向伸出 `length`，尖端是圆的，下半边暗一点
fn carrot(cv: &mut Canvas, x: f32, y: f32, angle: f32, length: f32, alpha: f32) {
    let (sin, cos) = angle.sin_cos();
    let half = length * 0.15;
    let at = |along: f32, side: f32| {
        (
            x + cos * along * length - sin * side * half,
            y + sin * along * length + cos * side * half,
        )
    };
    let shape = |upper: f32| {
        let mut path = PathBuilder::new();
        let (a, b, tip, root) = (at(0.0, upper), at(0.0, 1.0), at(1.0, 0.12), at(-0.13, 0.1));
        path.move_to(a.0, a.1);
        let bulge = at(0.45, upper * 0.95);
        path.quad_to(bulge.0, bulge.1, tip.0, tip.1);
        let under = at(0.45, 0.85);
        path.quad_to(under.0, under.1, b.0, b.1);
        path.quad_to(root.0, root.1, a.0, a.1);
        path.close();
        path.finish()
    };
    fill(cv, shape(-1.0), draw::alpha(CARROT, alpha));
    fill(cv, shape(0.35), draw::alpha(CARROT_DARK, alpha));
}

/// 树枝：一根主干，末端两个小叉
fn stick(cv: &mut Canvas, from: (f32, f32), to: (f32, f32), thick: f32, color: u32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let bend = (from.0 + dx * 0.5 - dy * 0.10, from.1 + dy * 0.5 + dx * 0.10);
    line(cv, &[from, bend, to], thick, color);
    let root = (from.0 + dx * 0.72, from.1 + dy * 0.72);
    for out in [0.34, -0.30] {
        let tip = (root.0 + dx * 0.26 - dy * out, root.1 + dy * 0.26 + dx * out);
        line(cv, &[root, tip], thick * 0.85, color);
    }
}

/// 雪人这一刻的神态
#[derive(Clone, Copy, Default)]
struct Pose {
    /// 长出来多少（0–1，中间会稍微过头）
    grow: f32,
    /// 眼睛往哪边看（向右、向下，各 -1..1）
    gaze: (f32, f32),
    blink: bool,
    /// 高兴：眯着眼笑
    happy: bool,
    /// 右手抬起来多少（0–1）、挥到哪里（-1..1）
    wave: (f32, f32),
    look: u8,
    /// 帽子戴上了多少（0–1，中间会稍微过头）
    hat: f32,
}
impl Pose {
    /// 取整到看得出差别的程度：没变化时贴图不用重画
    fn key(&self) -> u64 {
        let step = |v: f32, n: f32| (v * n).round() as i64 as u64 & 0xFF;
        [
            step(self.grow, 24.0),
            step(self.gaze.0, 5.0),
            step(self.gaze.1, 5.0),
            u64::from(self.blink) | u64::from(self.happy) << 1,
            step(self.wave.0, 12.0),
            step(self.wave.1 * self.wave.0, 8.0),
            u64::from(self.look),
            step(self.hat, 20.0),
        ]
        .into_iter()
        .fold(0, |k, v| k << 8 | v)
    }
}

/// 雪人身上的东西。(cx, cy) 是球心；球压扁时跟着变形
fn dress(
    cv: &mut Canvas,
    (cx, cy): (f32, f32),
    r: f32,
    ball: &Ball,
    pose: &Pose,
    inks: (u32, u32),
) {
    let (scarf, wood) = inks;
    let (place, count) = ball.place;
    let grow = pose.grow;
    let (wide, tall) = stretch(ball.squash);
    let at = |x: f32, y: f32| (cx + r * x * wide, cy + r * y * tall);
    if place + 1 == count {
        let (gx, gy) = (pose.gaze.0 * 0.075, pose.gaze.1 * 0.06);
        for x in [-0.30, 0.20] {
            if pose.happy {
                let arch: Vec<(f32, f32)> =
                    [(-0.11, 0.05), (-0.05, -0.05), (0.05, -0.05), (0.11, 0.05)]
                        .iter()
                        .map(|(dx, dy)| at(x + dx, -0.20 + dy))
                        .collect();
                line(cv, &arch, (r * 0.07 * grow).max(0.8), COAL);
            } else if pose.blink {
                let lid = [at(x - 0.08 + gx, -0.18 + gy), at(x + 0.08 + gx, -0.18 + gy)];
                line(cv, &lid, (r * 0.05 * grow).max(0.8), COAL);
            } else {
                let (x, y) = at(x + gx, -0.20 + gy);
                dot(cv, x, y, r * 0.085 * grow, COAL);
            }
        }
        for (x, y) in [(-0.30, 0.34), (-0.12, 0.44), (0.08, 0.46), (0.27, 0.40)] {
            let (x, y) = at(x, y);
            dot(cv, x, y, r * 0.042 * grow, COAL);
        }
        let nose = at(-0.04 + gx * 0.5, 0.07 + gy * 0.5);
        carrot(cv, nose.0, nose.1, 0.10, r * 0.86 * grow, 1.0);
        // 围巾：绕一圈，垂下来一截
        let dark = fluent::anim::lerp_argb(scarf, 0xFF00_0000, 0.20);
        let tail = [at(-0.46, 0.86), at(-0.56, 0.92 + 0.62 * grow)];
        line(cv, &tail, r * 0.27 * grow, dark);
        let band: Vec<(f32, f32)> = (0..=14)
            .map(|i| {
                let t = i as f32 / 7.0 - 1.0;
                at(t * 0.70, 0.95 - 0.13 * t * t)
            })
            .collect();
        line(cv, &band, r * 0.28 * grow, scarf);
        let size = grow * pose.hat;
        if size > 0.02 {
            hat(cv, &at, r, pose.look, size, (scarf, dark));
        }
    } else if place + 2 == count {
        for side in [-1.0_f32, 1.0] {
            let from = at(side * 0.88, -0.10);
            let out = r * 0.84 * grow;
            // 被压着时手臂往下耷拉；高兴时举起来，右手挥一挥
            let rest = (0.60 - ball.squash * 3.0).atan();
            let (lift, swing) = pose.wave;
            let up = if side > 0.0 {
                0.65 + 0.32 * swing
            } else {
                0.30
            };
            let (sin, cos) = (rest + lift * up).sin_cos();
            let to = (from.0 + side * out * cos, from.1 - out * sin);
            stick(cv, from, to, (r * 0.085).max(1.3), wood);
        }
        for y in [-0.24, 0.08, 0.40] {
            let (x, y) = at(0.02, y);
            dot(cv, x, y, r * 0.062 * grow, COAL);
        }
    }
}

type Point = (f32, f32);

/// 一片平涂的颜色，边是曲线：每条边是 (控制点, 终点)，控制点和终点重合时就是直线
fn patch(cv: &mut Canvas, start: Point, edges: &[(Point, Point)], color: u32) {
    let mut path = PathBuilder::new();
    path.move_to(start.0, start.1);
    for (bend, to) in edges {
        path.quad_to(bend.0, bend.1, to.0, to.1);
    }
    path.close();
    fill(cv, path.finish(), color);
}

/// 帽子。`at` 把头的坐标（半径的倍数，向下为正）换成画布坐标；`size` 从 0 到 1 长出来；`inks` 是围巾的颜色和暗一档的
fn hat(
    cv: &mut Canvas,
    at: &dyn Fn(f32, f32) -> (f32, f32),
    r: f32,
    look: u8,
    size: f32,
    (scarf, dark): (u32, u32),
) {
    // 从头顶长出来，稍微歪一点戴着
    let (sin, cos) = 0.09_f32.sin_cos();
    let on = |x: f32, y: f32| {
        let (x, y) = (x * size, (y + 0.62) * size);
        at(x * cos - y * sin, x * sin + y * cos - 0.62)
    };
    let to = |x: f32, y: f32| (on(x, y), on(x, y));
    let curve = |b: (f32, f32), e: (f32, f32)| (on(b.0, b.1), on(e.0, e.1));
    match look {
        // 毛线帽：围巾色的帽身，翻边和绒球是白的
        1 => {
            let edges = [
                curve((-0.72, -1.50), (0.0, -1.52)),
                curve((0.72, -1.50), (0.80, -0.62)),
                curve((0.0, -0.86), (-0.80, -0.62)),
            ];
            patch(cv, on(-0.80, -0.62), &edges, scarf);
            for x in [-0.36, 0.0, 0.36] {
                let rib = [on(x * 1.25, -0.80), on(x * 0.72, -1.36)];
                line(cv, &rib, r * 0.05 * size, dark);
            }
            let fold: Vec<(f32, f32)> = (0..=8)
                .map(|i| {
                    let t = i as f32 / 4.0 - 1.0;
                    on(t * 0.76, -0.76 + 0.16 * t * t)
                })
                .collect();
            line(cv, &fold, r * 0.24 * size, WOOL);
            let top = on(0.0, -1.60);
            dot(cv, top.0, top.1, r * 0.19 * size, WOOL);
        }
        // 礼帽：深灰呢子，系一条围巾色的带子
        2 => {
            let edges = [
                to(-0.56, -1.72),
                curve((0.0, -1.80), (0.56, -1.72)),
                to(0.50, -0.80),
            ];
            patch(cv, on(-0.50, -0.80), &edges, FELT);
            let shine = [on(-0.36, -1.58), on(-0.32, -1.16)];
            line(cv, &shine, r * 0.07 * size, FELT_LIGHT);
            let ribbon = [on(-0.45, -0.98), on(0.45, -0.98)];
            line(cv, &ribbon, r * 0.16 * size, scarf);
            let brim = [on(-0.86, -0.76), on(0.0, -0.82), on(0.86, -0.76)];
            line(cv, &brim, r * 0.13 * size, FELT);
        }
        // 耳罩
        3 => {
            let band: Vec<(f32, f32)> = (0..=12)
                .map(|i| {
                    let (sin, cos) = (i as f32 / 12.0 * std::f32::consts::PI).sin_cos();
                    at(-cos * 1.02, -0.05 - sin * 1.12 * size)
                })
                .collect();
            line(cv, &band, (r * 0.09 * size).max(0.8), FELT);
            for side in [-1.0, 1.0] {
                let (x, y) = at(side * 0.98, -0.02);
                dot(cv, x, y, r * 0.29 * size, dark);
                dot(
                    cv,
                    x - side * r * 0.04,
                    y - r * 0.02,
                    r * 0.23 * size,
                    scarf,
                );
            }
        }
        // 小铁桶，扣着戴
        4 => {
            let edges = [
                to(-0.44, -1.54),
                curve((0.0, -1.62), (0.44, -1.54)),
                to(0.62, -0.74),
                curve((0.0, -0.60), (-0.62, -0.74)),
            ];
            patch(cv, on(-0.62, -0.74), &edges, TIN);
            let shade = [
                to(0.44, -1.54),
                to(0.62, -0.74),
                curve((0.42, -0.68), (0.24, -0.67)),
            ];
            patch(cv, on(0.18, -1.58), &shade, TIN_DARK);
            let rim: Vec<(f32, f32)> = (0..=8)
                .map(|i| {
                    let t = i as f32 / 4.0 - 1.0;
                    on(t * 0.66, -0.67 - 0.07 * t * t)
                })
                .collect();
            line(cv, &rim, r * 0.10 * size, TIN_DARK);
        }
        _ => {}
    }
}

fn paint_relic(cv: &mut Canvas, relic: &Relic, cx: f32, cy: f32, wood: u32) {
    let alpha = relic.opacity();
    let (sin, cos) = relic.angle.sin_cos();
    match relic.kind {
        RelicKind::Carrot => {
            let length = relic.size * 0.86;
            let (x, y) = (cx - cos * length * 0.45, cy - sin * length * 0.45);
            carrot(cv, x, y, relic.angle, length, alpha);
        }
        RelicKind::Stick => {
            let half = (relic.size * 0.42).min(RELIC_CELL * 0.36);
            let (from, to) = (
                (cx - cos * half, cy - sin * half),
                (cx + cos * half, cy + sin * half),
            );
            let thick = (relic.size * 0.085).max(1.3);
            stick(cv, from, to, thick, draw::alpha(wood, alpha));
        }
        RelicKind::Coal => dot(cv, cx, cy, relic.size * 0.085, draw::alpha(COAL, alpha)),
    }
}

// ───────────────────────────── 雪花贴图 ─────────────────────────────

/// 一片雪花：不规则的小碎片
fn paint_flake(cv: &mut Canvas, x: f32, y: f32, r: f32, shape: usize, color: u32) {
    let corners = 6;
    let at = |i: usize| {
        let turn = (i as f32 + grain(shape as i32, i as i32) * 0.7) / corners as f32;
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        let far = r * (0.62 + 0.52 * grain(shape as i32 + 50, i as i32));
        (x + cos * far, y + sin * far)
    };
    let mut path = PathBuilder::new();
    let first = at(0);
    path.move_to(first.0, first.1);
    for i in 1..corners {
        let p = at(i);
        path.line_to(p.0, p.1);
    }
    path.close();
    fill(cv, path.finish(), color);
}

/// 所有雪花与碎雪的贴图排成一行：每个贴图的 (像素起点, 边长)
#[derive(Default)]
struct Sheet {
    flakes: Vec<(i32, i32)>,
    clumps: Vec<(i32, i32)>,
}
impl Sheet {
    fn flake(&self, depth: u8, size: f32, shape: u8) -> &(i32, i32) {
        let depth = usize::from(depth.min(2));
        let sizes = &FLAKES[depth];
        let size = usize::from((size - sizes[0]).abs() > (size - sizes[1]).abs());
        &self.flakes[(depth * 2 + size) * SHAPES + usize::from(shape) % SHAPES]
    }
    fn clump(&self, size: f32) -> &(i32, i32) {
        let far = |i: &usize| ((CLUMPS[*i] - size).abs() * 1000.0) as i32;
        &self.clumps[(0..CLUMPS.len()).min_by_key(far).unwrap_or(0)]
    }
}

fn paint_sheet(layer: &mut CompLayer, colors: &Palette, scale: f32) -> Sheet {
    let mut sheet = Sheet::default();
    let mut x = 0;
    let mut place = |r: f32| {
        // 边长取奇数：正中间落在一个像素上
        let side = ((r * 1.2 + 1.0) * scale).ceil() as i32 * 2 + 1;
        let at = (x, side);
        x += side + 1;
        at
    };
    for size in FLAKES.iter().flatten() {
        sheet.flakes.extend((0..SHAPES).map(|_| place(*size)));
    }
    sheet.clumps = CLUMPS.iter().map(|r| place(*r)).collect();
    let tall = sheet.clumps.iter().map(|c| c.1).max().unwrap_or(1);
    clear(layer, x.max(1) as u32, tall as u32, scale);
    let cv = &mut layer.cv;
    let centre = |at: &(i32, i32)| {
        let half = at.1 as f32 * 0.5;
        (at.0 as f32 + half, half)
    };
    for (i, at) in sheet.flakes.iter().enumerate() {
        let (kind, shape) = (i / SHAPES, i % SHAPES);
        let (x, y) = centre(at);
        let color = draw::alpha(colors.flake, colors.fade[kind / 2]);
        let size = FLAKES[kind / 2][kind % 2];
        paint_flake(cv, x / scale, y / scale, size, shape, color);
    }
    for (i, (r, at)) in CLUMPS.iter().zip(&sheet.clumps).enumerate() {
        let look = Look {
            angle: i as f32 * 1.3,
            ..Look::default()
        };
        paint_ball(cv, colors, centre(at), *r * scale, look);
    }
    sheet
}

// ───────────────────────────── 控件 ─────────────────────────────

/// 铺满整个主页的雪。放在页面最前面：别的控件都先于它响应指针；不占位置
pub struct SnowField {
    snow: Snow,
    rect: Rect,
    /// 窗口在页面坐标里的范围
    view: Rect,
    layers: Vec<CompLayer>,
    sheet: Sheet,
    /// 碎块贴图的位置，按大小、形状排
    chunks: Vec<(i32, i32)>,
    look: Option<(Palette, u32)>,
    last: Option<f64>,
}

impl SnowField {
    pub fn new(snow: Snow) -> SnowField {
        snow.0.borrow_mut().pointer_gone();
        SnowField {
            snow,
            rect: Rect::default(),
            view: Rect::default(),
            layers: (0..LAYERS).map(|_| CompLayer::new()).collect(),
            sheet: Sheet::default(),
            chunks: Vec::new(),
            look: None,
            last: None,
        }
    }
    /// 页面坐标 → 雪地坐标（z 从窗口底边向上）
    fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        (x, self.view.bottom() - y)
    }

    fn draw_balls(&mut self, world: &World, colors: &Palette, cx: &Ctx, redraw: bool) {
        let floor = self.view.bottom();
        let s = cx.scale;
        let mut order: Vec<&Ball> = world.balls.iter().collect();
        // 低的先画：上面的头盖住下面的身子。同一摞里按层数排，免得一样高时来回换
        order.sort_by(|a, b| {
            let level = |x: &Ball| (x.place.0, x.id);
            level(a).cmp(&level(b))
        });
        let scarf = draw::accent(cx);
        for k in 0..MAX_BALLS {
            let layer = &mut self.layers[k];
            let Some(ball) = order.get(k) else {
                layer.parts.clear();
                layer.key = 0;
                continue;
            };
            // 大小按半个像素、转动按边上一个像素取整：贴图不变时只移动
            let r = (ball.r * s * 2.0).round() / (s * 2.0);
            let turn = 1.0 / (r * s);
            let angle = (ball.angle / turn).round() * turn;
            let pose = Self::pose(world, ball);
            let grow = pose.grow;
            let above = world
                .balls
                .iter()
                .find(|b| ball.alive.is_some() && b.place.0 == ball.place.0 + 1 && near(b, ball));
            let over = above.map(|b| (b.r * stretch(b.squash).1, b.z - ball.z));
            let squash = (ball.squash * 120.0).round() / 120.0;
            // 最上面的不裂：压在它身上的东西才会把它压裂
            let crack = if ball.place.0 + 1 < ball.place.1 || ball.cracked {
                (ball.squash / 0.18).min(1.0)
            } else {
                0.0
            };
            let reach = if grow > 0.0 { r * 1.95 } else { r * 1.05 } * stretch(squash).0;
            // 边长是奇数、球心在正中间那个像素：半径变化时球心不会左右跳
            let half = (reach * s).ceil() as i32 + 2;
            let side = half * 2 + 1;
            let bits = |v: f32| u64::from(v.to_bits());
            let key = hash(&[
                u64::from(ball.id),
                bits(r),
                bits(angle),
                pose.key(),
                u64::from(ball.place.0) << 8 | u64::from(ball.place.1),
                over.map_or(0, |o| bits(o.0.round()) ^ bits(o.1.round()).rotate_left(7)),
                bits(squash),
                bits((crack * 30.0).round()),
                u64::from(scarf),
            ]);
            if redraw || layer.key != key {
                layer.key = key;
                clear(layer, side as u32, side as u32, s);
                let centre = (half as f32 + 0.5, half as f32 + 0.5);
                let look = Look {
                    angle,
                    over: over.map(|(r, gap)| (r * s, gap * s)),
                    squash,
                };
                paint_ball(&mut layer.cv, colors, centre, r * s, look);
                let centre = (centre.0 / s, centre.1 / s);
                if crack > 0.0 {
                    paint_cracks(&mut layer.cv, colors, centre, r, squash, crack);
                }
                if grow > 0.0 {
                    dress(&mut layer.cv, centre, r, ball, &pose, (scarf, colors.wood));
                }
            }
            layer.anchor = (0.0, floor);
            let off = (
                (ball.x * s).round() as i32 - half,
                -(ball.z * s).round() as i32 - half,
            );
            layer.parts = vec![([0, 0, side, side], off)];
        }
    }

    /// 不是雪人时什么都不长
    fn pose(world: &World, ball: &Ball) -> Pose {
        let Some(age) = ball.alive else {
            return Pose::default();
        };
        let grow = ease_out_back(age / 0.4);
        if ball.place.0 + 1 < ball.place.1 {
            return Pose {
                grow,
                wave: world.wave(ball),
                ..Pose::default()
            };
        }
        let (gx, gz) = world.gaze(ball);
        Pose {
            grow,
            gaze: (gx, -gz),
            blink: world.blinking(ball),
            happy: ball.cheer > 0.0,
            look: ball.look,
            hat: ease_out_back(world.dressing(ball)),
            ..Pose::default()
        }
    }

    /// 提着球到另一个上方时，画一圈虚线：松手就叠在这里
    fn draw_spot(&mut self, world: &World, color: u32, scale: f32, redraw: bool) {
        let layer = &mut self.layers[SPOT];
        layer.parts.clear();
        let Some(spot) = world.landing() else {
            return;
        };
        let r = (spot.r * scale * 2.0).round() / (scale * 2.0);
        let half = ((r + 3.0) * scale).ceil() as i32;
        let side = half * 2 + 1;
        let key = hash(&[u64::from(r.to_bits()), u64::from(color), 1]);
        if redraw || layer.key != key {
            layer.key = key;
            clear(layer, side as u32, side as u32, scale);
            let centre = (half as f32 + 0.5) / scale;
            if let Some(path) = PathBuilder::from_circle(centre, centre, r) {
                let stroke = Stroke {
                    width: 1.6,
                    line_cap: tiny_skia::LineCap::Round,
                    dash: tiny_skia::StrokeDash::new(vec![5.0, 6.0], 0.0),
                    ..Stroke::default()
                };
                let at = layer.cv.xf();
                let ink = paint(draw::alpha(color, 0.85));
                layer.cv.pm.stroke_path(&path, &ink, &stroke, at, None);
            }
        }
        layer.anchor = (0.0, self.view.bottom());
        let off = (
            (spot.x * scale).round() as i32 - half,
            -(spot.z * scale).round() as i32 - half,
        );
        layer.parts.push(([0, 0, side, side], off));
    }

    fn draw_lumps(&mut self, world: &World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[LUMPS];
        layer.parts.clear();
        // 要用时才画这张贴图；雪人刚开始撑不住就先画好，塌的那一下不会顿
        if world.lumps.is_empty() && !world.crushing() {
            if redraw {
                self.chunks.clear();
            }
            return;
        }
        if redraw || self.chunks.is_empty() {
            self.chunks.clear();
            let mut x = 0;
            for r in CHUNKS {
                let side = ((r * 1.08 + 1.0) * scale).ceil() as i32 * 2 + 1;
                for _ in 0..CHUNK_SHAPES {
                    self.chunks.push((x, side));
                    x += side + 1;
                }
            }
            let tall = self.chunks.iter().map(|c| c.1).max().unwrap_or(1);
            clear(layer, x as u32, tall as u32, scale);
            for (i, (x, side)) in self.chunks.iter().enumerate() {
                let half = *side as f32 * 0.5;
                let r = CHUNKS[i / CHUNK_SHAPES] * scale;
                let centre = (*x as f32 + half, half);
                paint_chunk(&mut layer.cv, colors, centre, r, i % CHUNK_SHAPES);
            }
        }
        layer.anchor = (0.0, self.view.bottom());
        for l in &world.lumps {
            let far = |i: &usize| ((CHUNKS[*i] - l.size).abs() * 1000.0) as i32;
            let size = (0..CHUNKS.len()).min_by_key(far).unwrap_or(0);
            let (x, side) = self.chunks[size * CHUNK_SHAPES + usize::from(l.shape) % CHUNK_SHAPES];
            let off = (
                (l.x * scale).round() as i32 - side / 2,
                -(l.z * scale).round() as i32 - side / 2,
            );
            layer.parts.push(([x, 0, x + side, side], off));
        }
    }

    fn draw_relics(&mut self, world: &World, wood: u32, scale: f32) {
        let layer = &mut self.layers[RELICS];
        layer.parts.clear();
        if world.relics.is_empty() {
            layer.key = 0;
            return;
        }
        let side = (RELIC_CELL * scale).floor() as i32;
        let rows = RELIC_CELLS.div_ceil(RELIC_ROW) as i32;
        clear(
            layer,
            (side * RELIC_ROW as i32) as u32,
            (side * rows) as u32,
            scale,
        );
        layer.anchor = (0.0, self.view.bottom());
        for (i, relic) in world.relics.iter().take(RELIC_CELLS).enumerate() {
            let (col, row) = ((i % RELIC_ROW) as i32, (i / RELIC_ROW) as i32);
            let (x, y) = (col * side, row * side);
            let half = side as f32 / scale * 0.5;
            let centre = (x as f32 / scale + half, y as f32 / scale + half);
            paint_relic(&mut layer.cv, relic, centre.0, centre.1, wood);
            let off = (
                (relic.x * scale).round() as i32 - side / 2,
                -(relic.z * scale).round() as i32 - side / 2,
            );
            layer.parts.push(([x, y, x + side, y + side], off));
        }
    }

    fn draw_ground(&mut self, world: &mut World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[FIELD];
        let changed = world.take_changed();
        let wide = (world.width * scale).ceil().max(1.0) as u32;
        let tall = (GROUND * scale).ceil() as u32;
        let fresh = redraw || layer.cv.pm.width() != wide || layer.cv.pm.height() != tall;
        let (from, to) = if fresh {
            clear(layer, wide, tall, scale);
            (0, wide)
        } else if let Some((a, b)) = changed {
            // 曲线经过左右各两列，两边多画一点
            let left = (a as f32 - 2.0) * STEP * scale;
            let right = (b as f32 + 2.0) * STEP * scale;
            (
                left.floor().max(0.0) as u32,
                (right.ceil() as u32).min(wide),
            )
        } else {
            return;
        };
        if from >= to {
            return;
        }
        let heights: Vec<f32> = (0..world.columns()).map(|i| world.column(i)).collect();
        paint_surface(&mut layer.cv, colors, &heights, from, to);
        layer.dirty.push([from as i32, 0, to as i32, tall as i32]);
        layer.parts = vec![([0, 0, wide as i32, tall as i32], (0, -(tall as i32)))];
    }

    fn draw_air(&mut self, world: &World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[AIR];
        if redraw {
            self.sheet = paint_sheet(layer, colors, scale);
        }
        layer.anchor = (0.0, self.view.bottom());
        layer.parts.clear();
        let mut put = |at: &(i32, i32), x: f32, z: f32| {
            let half = at.1 / 2;
            let off = (
                (x * scale).round() as i32 - half,
                -(z * scale).round() as i32 - half,
            );
            layer.parts.push(([at.0, 0, at.0 + at.1, at.1], off));
        };
        for f in &world.flakes {
            put(self.sheet.flake(f.depth, f.size, f.shape), f.x, f.z);
        }
        for b in &world.bits {
            put(self.sheet.clump(b.size), b.x, b.z);
        }
    }
}

/// 是不是同一摞里紧挨着的上一个
fn near(upper: &Ball, lower: &Ball) -> bool {
    (upper.x - lower.x).abs() < lower.r * 0.3 && upper.z > lower.z
}

/// 长出来时稍微过头一点再回来
fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * t * t * t + 1.4 * t * t
}

impl Control for SnowField {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (0.0, 0.0)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn set_viewport(&mut self, view: Rect) {
        self.view = view;
    }
    fn hit(&self, x: f32, y: f32) -> bool {
        x >= 0.0 && self.view.contains(x, y)
    }
    fn paint(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect);
    }
    fn bounds(&self) -> Rect {
        self.rect
    }
    fn animating(&self, _now: f64) -> bool {
        self.snow.0.borrow().lively()
    }
    fn pre_frame(&mut self, now: f64) -> bool {
        let dt = self.last.map_or(0.0, |last| now - last) as f32;
        self.last = Some(now);
        self.snow.0.borrow_mut().step(dt);
        false
    }
    fn update_layers(&mut self, cx: &Ctx) {
        let snow = self.snow.clone();
        let world = &mut *snow.0.borrow_mut();
        let floor = self.view.bottom();
        let first = world.width <= 0.0;
        world.still = !cx.anim;
        world.resize(
            self.view.right().max(1.0),
            (floor - self.view.y.max(0.0)).max(1.0),
        );
        if first {
            world.step(0.0);
        }
        let colors = Palette::of(cx);
        let look = Some((colors, cx.scale.to_bits()));
        let redraw = self.look != look;
        self.look = look;
        self.draw_balls(world, &colors, cx, redraw);
        self.draw_lumps(world, &colors, cx.scale, redraw);
        self.draw_relics(world, colors.wood, cx.scale);
        self.draw_spot(world, draw::accent(cx), cx.scale, redraw);
        self.draw_ground(world, &colors, cx.scale, redraw);
        self.draw_air(world, &colors, cx.scale, redraw);
        self.layers[FIELD].anchor = (0.0, floor);
        let clip = Rect::new(0.0, self.view.y, self.view.right().max(0.0), self.view.h);
        for layer in &mut self.layers {
            layer.clip = clip;
        }
    }
    fn comp_layers(&self) -> &[CompLayer] {
        &self.layers
    }
    fn comp_layers_mut(&mut self) -> &mut [CompLayer] {
        &mut self.layers
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        let snow = self.snow.clone();
        let world = &mut *snow.0.borrow_mut();
        match *e {
            Input::Move(x, y) => {
                let (x, z) = self.to_world(x, y);
                world.pointer_to(x, z);
            }
            Input::Down(x, y, _) => {
                let (x, z) = self.to_world(x, y);
                world.grab(x, z);
            }
            Input::Up(..) => world.let_go(),
            Input::Leave | Input::Blur => world.pointer_gone(),
            _ => {}
        }
        false
    }
    /// 触屏：在雪上拖动是玩雪，在别处照常滚动页面
    fn wants_drag(&self, x: f32, y: f32) -> bool {
        let (x, z) = self.to_world(x, y);
        self.snow.0.borrow().playable(x, z)
    }
    fn cursor(&self, _cx: &Ctx, x: f32, y: f32) -> u8 {
        let (x, z) = self.to_world(x, y);
        let world = self.snow.0.borrow();
        if world.holding() || world.ball_at(x, z).is_some() {
            2
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Palette = Palette {
        snow: [230.0; 3],
        shade: [170.0; 3],
        flake: 0xFFFF_FFFF,
        fade: [0.4, 0.6, 0.9],
        wood: 0xFF00_0000,
    };

    #[test]
    fn it_snows_from_minor_snow_until_spring_begins() {
        let on = |month, day, region: &str| season(CivilDate::new(2026, month, day), region);
        // 2026 年小雪是 11 月 22 日，立春是 2 月 4 日
        assert!(on(11, 21, "CN").is_none() && on(11, 22, "CN").is_some());
        assert!(on(2, 3, "CN").is_some() && on(2, 4, "CN").is_none());
        assert!(on(7, 1, "CN").is_none() && on(7, 1, "AU").is_some());
        assert!(on(12, 25, "AU").is_none());
        // 隆冬积得比刚入冬厚
        assert!(on(12, 28, "CN") > on(11, 23, "CN"));
        // 节气表以外的年份也有雪季
        assert!(season(CivilDate::new(2130, 1, 10), "CN").is_some());
    }

    #[test]
    fn the_surface_is_opaque_snow_with_nothing_above_it() {
        for scale in [1.0_f32, 1.25, 2.0] {
            let side = |v: f32| (v * scale) as u32;
            let mut cv = Canvas::new(side(60.0), side(100.0), scale);
            let all = cv.pm.width();
            paint_surface(&mut cv, &PLAIN, &[30.0; 21], 0, all);
            let alpha = |y: f32| cv.pm.pixel(all / 2, side(y)).unwrap().alpha();
            assert_eq!((alpha(99.0), alpha(74.0)), (255, 255), "{scale}");
            assert_eq!(
                (alpha(64.0), alpha(20.0)),
                (0, 0),
                "{scale}：雪面上方没有光晕"
            );
        }
    }

    #[test]
    fn every_flake_and_clump_has_a_picture() {
        let mut layer = CompLayer::new();
        let sheet = paint_sheet(&mut layer, &PLAIN, 1.5);
        assert_eq!(sheet.flakes.len(), FLAKES.len() * 2 * SHAPES);
        for (x, side) in sheet.flakes.iter().chain(&sheet.clumps) {
            assert!(x + side <= layer.cv.pm.width() as i32);
            let middle = layer.cv.pm.pixel((x + side / 2) as u32, (side / 2) as u32);
            assert!(middle.unwrap().alpha() > 0);
        }
        // 越界的大小和形状也取得到
        sheet.flake(9, 99.0, 200);
        sheet.clump(500.0);
    }

    #[test]
    fn squashed_balls_and_chunks_stay_inside_their_pictures() {
        for squash in [0.0, 0.2, 0.4] {
            let mut cv = Canvas::new(201, 201, 1.0);
            let look = Look {
                squash,
                ..Look::default()
            };
            paint_ball(&mut cv, &PLAIN, (100.5, 100.5), 60.0, look);
            paint_cracks(&mut cv, &PLAIN, (100.5, 100.5), 60.0, squash, 1.0);
            let (wide, tall) = stretch(squash);
            let alpha = |x: f32, y: f32| cv.pm.pixel(x as u32, y as u32).unwrap().alpha();
            assert_eq!(alpha(100.0 + 57.0 * wide, 100.0), 255, "{squash}：变宽");
            assert_eq!(alpha(100.0, 100.0 - 64.0 * tall), 0, "{squash}：变矮");
        }
        for shape in 0..CHUNK_SHAPES {
            let mut cv = Canvas::new(91, 91, 1.0);
            paint_chunk(&mut cv, &PLAIN, (45.5, 45.5), 40.0, shape);
            let alpha = |x: u32, y: u32| cv.pm.pixel(x, y).unwrap().alpha();
            assert_eq!(alpha(45, 45), 255);
            let edge = (0..91).flat_map(|i| [alpha(i, 0), alpha(i, 90), alpha(0, i), alpha(90, i)]);
            assert_eq!(edge.max(), Some(0), "{shape}：碎块不能被贴图边缘切掉");
        }
    }

    /// 球一边长大一边匀速移动时，画出来的球心不能来回跳
    #[test]
    fn a_growing_ball_never_jumps_on_screen() {
        for s in [1.0_f32, 1.25, 1.5, 1.75] {
            let mut last = f32::MIN;
            for i in 0..900 {
                let (x, r) = (100.0 + i as f32 * 0.13, 9.0 + i as f32 * 0.09);
                let r = (r * s * 2.0).round() / (s * 2.0);
                let half = (r * 1.05 * s).ceil() as i32 + 2;
                let left = (x * s).round() as i32 - half;
                let centre = left as f32 + half as f32 + 0.5;
                assert!(centre >= last, "{s}：第 {i} 帧往回跳");
                last = centre;
            }
        }
    }

    #[test]
    fn the_snowman_waits_while_the_user_is_on_another_page() {
        let snow = Snow::new(1.0, 5);
        {
            let mut w = snow.0.borrow_mut();
            w.resize(700.0, 500.0);
            w.grab(100.0, 8.0);
            w.pointer_to(140.0, 8.0);
            assert!(w.holding());
        }
        // 回到主页时控件是新建的：雪球和雪人都还在，但雪球不再粘在鼠标上
        let _again = SnowField::new(snow.clone());
        let w = snow.0.borrow();
        assert!(!w.holding() && w.balls.len() == 3);
    }
}
