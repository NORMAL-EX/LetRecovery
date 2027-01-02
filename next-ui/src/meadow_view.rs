// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 春、夏、秋的主页怎么画（怎么动见 [`crate::meadow`]）。
//!
//! 和雪景一样是平涂的纸片，没有渐变和光晕。飘着的东西先按角度画成一张贴图，之后只移动贴图；草和水面只在动的时候重画
//! 窗口底边的一条。页面本身不重画。
use crate::meadow::{Butterfly, Floater, Flower, Hedgehog, Season, World, CELL, TALL};
use crate::snow::{clear, hash};
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::ext::{CompLayer, Control};
use fluent::geom::Rect;
use fluent::ui::{Ctx, Host, Input};
use fluent::vis::V;
use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;
use tiny_skia::{FillRule, LineCap, Paint, Path, PathBuilder, Stroke, Transform};

/// 层的次序，后面的盖住前面的。小鸭子在水面后面，下半身透过水看得见；刺猬在叶子后面
const BACK: usize = 0;
const GROUND: usize = 1;
const AIR: usize = 2;
const FLY: usize = 3;
const LAYERS: usize = 4;
/// 漂着的、探出来的、飞着的，每个占多大一格
const CELL_W: f32 = 76.0;
const CELL_H: f32 = 66.0;
const FLY_CELL: f32 = 34.0;
/// 贴图一行放几格
const ROW: usize = 24;
/// 叶子、花瓣各画几个角度
const TURNS: usize = 16;

/// 主页上的季节。换到别的页面再回来，种的花还在
#[derive(Clone)]
pub struct Meadow(Rc<RefCell<World>>);

impl Meadow {
    pub fn new(season: Season, seed: u32) -> Meadow {
        Meadow(Rc::new(RefCell::new(World::new(season, seed))))
    }
    pub fn season(&self) -> Season {
        self.0.borrow().season
    }
    /// 夏天的夜里飘的是萤火虫
    pub fn set_night(&self, night: bool) {
        let world = &mut *self.0.borrow_mut();
        if world.night != night {
            world.night = night;
            world.motes.clear();
        }
    }
}

// ───────────────────────────── 颜色 ─────────────────────────────

#[derive(Clone, Copy, PartialEq)]
struct Palette {
    grass: [u32; 3],
    stem: u32,
    flowers: [u32; 4],
    heart: u32,
    petal: u32,
    water: u32,
    deep: u32,
    crest: u32,
    seed: u32,
    firefly: u32,
    leaves: [u32; 4],
    vein: u32,
    paper: [u32; 2],
    wings: [u32; 2],
    ink: u32,
}

impl Palette {
    fn of(cx: &Ctx) -> Palette {
        if draw::is_dark(cx) {
            Palette {
                grass: [0xFF5B_8A4E, 0xFF49_7440, 0xFF6F_9F5E],
                stem: 0xFF5F_8F52,
                flowers: [0xFFD9_6A60, 0xFFE3_B455, 0xFFDF_8FA8, 0xFFA8_90D0],
                heart: 0xFFE8_C45A,
                petal: 0xFFE4_A6B8,
                water: 0xB03A_7FA3,
                deep: 0x8027_6384,
                crest: 0xD06F_B4D2,
                seed: 0xFFC9_CDC4,
                firefly: 0xFFF3_E27C,
                leaves: [0xFFD5_8436, 0xFFBE_5638, 0xFFDD_B048, 0xFF94_633A],
                vein: 0x3A2A_1A10,
                paper: [0xFFE9_EAE6, 0xFFC3_C8C9],
                wings: [0xFFE9_A24B, 0xFF8F_B6E8],
                ink: 0xFF33_302E,
            }
        } else {
            Palette {
                grass: [0xFF86_B871, 0xFF6F_A45B, 0xFF9C_CA85],
                stem: 0xFF6E_A25C,
                flowers: [0xFFE2_6A5F, 0xFFF1_BE4E, 0xFFEE_97B1, 0xFFB1_96DA],
                heart: 0xFFF3_CB55,
                petal: 0xFFF1_AFC2,
                water: 0x9A6D_B9DB,
                deep: 0x7348_9CC4,
                crest: 0xE0A6_D8ED,
                seed: 0xFF9A_A394,
                firefly: 0xFFE3_BE3C,
                leaves: [0xFFE0_8B34, 0xFFC9_5836, 0xFFE8_B844, 0xFF9A_6435],
                vein: 0x3350_2A12,
                paper: [0xFFEA_EEF0, 0xFFC3_CDD4],
                wings: [0xFFF0_A33F, 0xFF7F_AEEA],
                ink: 0xFF3A_3633,
            }
        }
    }
}

// ───────────────────────────── 画笔 ─────────────────────────────

/// 一支带位置、角度和大小的画笔：图形按“脚下是原点、y 向下”写
struct Pen<'a> {
    cv: &'a mut Canvas,
    at: Transform,
}

impl<'a> Pen<'a> {
    fn new(cv: &'a mut Canvas, x: f32, y: f32, angle: f32, kx: f32, ky: f32) -> Pen<'a> {
        let at = cv
            .xf()
            .pre_translate(x, y)
            .pre_concat(Transform::from_rotate(angle.to_degrees()))
            .pre_scale(kx, ky);
        Pen { cv, at }
    }
    fn fill(&mut self, path: Option<Path>, color: u32) {
        if let Some(path) = path {
            let rule = FillRule::Winding;
            self.cv
                .pm
                .fill_path(&path, &ink(color), rule, self.at, None);
        }
    }
    fn line(&mut self, path: Option<Path>, color: u32, width: f32) {
        if let Some(path) = path {
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            self.cv
                .pm
                .stroke_path(&path, &ink(color), &stroke, self.at, None);
        }
    }
    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: u32) {
        let r = tiny_skia::Rect::from_xywh(x - rx, y - ry, rx * 2.0, ry * 2.0);
        self.fill(r.and_then(PathBuilder::from_oval), color);
    }
}

fn ink(color: u32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(fluent::canvas::color(color));
    p.anti_alias = true;
    p
}

/// 一串点连成的闭合曲线：每个点是 (控制点, 终点)
fn blob(start: (f32, f32), curve: &[[f32; 4]]) -> Option<Path> {
    let mut path = PathBuilder::new();
    path.move_to(start.0, start.1);
    for [cx, cy, x, y] in curve {
        path.quad_to(*cx, *cy, *x, *y);
    }
    path.close();
    path.finish()
}

fn segment(from: (f32, f32), mid: (f32, f32), to: (f32, f32)) -> Option<Path> {
    let mut path = PathBuilder::new();
    path.move_to(from.0, from.1);
    path.quad_to(mid.0, mid.1, to.0, to.1);
    path.finish()
}

// ───────────────────────────── 图形 ─────────────────────────────

/// 落叶，半径约 10：0 枫叶、1 银杏、2 普通的叶子
fn paint_leaf(pen: &mut Pen, kind: u8, color: u32, vein: u32) {
    match kind {
        0 => {
            // 五个尖，尖与尖之间凹进去
            let mut path = PathBuilder::new();
            for i in 0..10 {
                let turn = i as f32 / 10.0 * TAU - TAU * 0.25;
                let r = match i {
                    0 => 10.0,
                    2 | 8 => 9.4,
                    4 | 6 => 7.2,
                    5 => 3.6,
                    _ => 4.4,
                };
                let (x, y) = (turn.cos() * r, turn.sin() * r);
                if i == 0 {
                    path.move_to(x, y);
                } else {
                    path.line_to(x, y);
                }
            }
            path.close();
            pen.fill(path.finish(), color);
            pen.line(segment((0.0, -7.0), (0.0, 0.0), (0.4, 11.0)), vein, 1.0);
            pen.line(segment((-5.6, -2.0), (-2.0, 0.6), (0.0, 2.4)), vein, 0.8);
            pen.line(segment((5.6, -2.0), (2.0, 0.6), (0.0, 2.4)), vein, 0.8);
        }
        1 => {
            // 扇形，边上有个小缺口
            let fan = blob(
                (0.0, 6.0),
                &[
                    [-6.0, 2.0, -10.0, -3.0],
                    [-6.0, -9.0, -1.2, -7.6],
                    [-0.6, -5.4, 0.0, -4.0],
                    [0.6, -5.4, 1.2, -7.6],
                    [6.0, -9.0, 10.0, -3.0],
                    [6.0, 2.0, 0.0, 6.0],
                ],
            );
            pen.fill(fan, color);
            for x in [-5.0, 0.0, 5.0] {
                pen.line(segment((0.0, 5.0), (x * 0.4, 0.0), (x, -4.0)), vein, 0.7);
            }
            pen.line(segment((0.0, 5.6), (0.6, 8.0), (2.0, 11.0)), color, 1.2);
        }
        _ => {
            let body = blob(
                (0.0, -10.0),
                &[[7.6, -3.0, 0.0, 8.0], [-7.6, -3.0, 0.0, -10.0]],
            );
            pen.fill(body, color);
            pen.line(segment((0.0, -7.5), (0.5, 0.0), (0.0, 11.0)), vein, 1.0);
            for y in [-4.0, 0.0] {
                pen.line(segment((0.0, y + 1.8), (1.4, y), (3.2, y - 1.4)), vein, 0.7);
                pen.line(
                    segment((0.0, y + 1.8), (-1.4, y), (-3.2, y - 1.4)),
                    vein,
                    0.7,
                );
            }
        }
    }
}

/// 花瓣，长约 9
fn paint_petal(pen: &mut Pen, shape: u8, color: u32) {
    let body = if shape.is_multiple_of(2) {
        // 樱花瓣：顶上有个小缺口
        blob(
            (0.0, 5.0),
            &[
                [-5.4, 1.0, -2.2, -4.6],
                [-1.0, -4.0, 0.0, -2.8],
                [1.0, -4.0, 2.2, -4.6],
                [5.4, 1.0, 0.0, 5.0],
            ],
        )
    } else {
        blob((0.0, 5.0), &[[-5.0, -0.5, 0.4, -5.0], [4.2, 0.0, 0.0, 5.0]])
    };
    pen.fill(body, color);
}

/// 蒲公英的种子：一把小伞吊着一粒籽
fn paint_seed(pen: &mut Pen, color: u32) {
    pen.line(segment((0.0, -1.0), (0.8, 4.0), (0.0, 8.0)), color, 0.9);
    pen.oval(0.0, 8.6, 0.9, 1.7, color);
    for i in 0..7 {
        let t = (i as f32 / 6.0 - 0.5) * 2.0;
        let (x, y) = (t * 6.4, -6.6 + t * t * 3.4);
        pen.line(segment((0.0, -1.0), (x * 0.4, -3.4), (x, y)), color, 0.7);
        pen.oval(x, y, 0.9, 0.9, color);
    }
}

fn paint_flower(cv: &mut Canvas, colors: &Palette, f: &Flower, floor: f32) {
    let grow = f.grown();
    let (hx, hz) = f.head();
    let (x, y, top) = (f.x, floor, floor - hz);
    let mut pen = Pen::new(cv, 0.0, 0.0, 0.0, 1.0, 1.0);
    let mid = (x + f.bend * 0.25, y - hz * 0.55);
    pen.line(segment((x, y), mid, (hx, top)), colors.stem, 1.7);
    // 半高处的一片叶子
    let (lx, ly) = (x + f.bend * 0.18, y - hz * 0.36);
    let side = if f.color.is_multiple_of(2) { 1.0 } else { -1.0 };
    let leaf = blob(
        (lx, ly),
        &[
            [
                lx + side * 5.0,
                ly - 9.0 * grow,
                lx + side * 10.0 * grow,
                ly - 8.0 * grow,
            ],
            [lx + side * 7.0, ly, lx, ly],
        ],
    );
    pen.fill(leaf, colors.stem);
    let color = colors.flowers[usize::from(f.color) % 4];
    let lean = (f.bend / f.h.max(1.0)).clamp(-0.7, 0.7);
    let mut pen = Pen::new(cv, hx, top, lean, grow, grow);
    match f.kind {
        0 => {
            // 郁金香
            let cup = blob(
                (0.0, 4.0),
                &[
                    [-8.6, 3.4, -6.4, -7.6],
                    [-4.4, -5.6, -3.0, -3.4],
                    [-1.6, -7.4, 0.0, -8.6],
                    [1.6, -7.4, 3.0, -3.4],
                    [4.4, -5.6, 6.4, -7.6],
                    [8.6, 3.4, 0.0, 4.0],
                ],
            );
            pen.fill(cup, color);
            let shade = draw::alpha(colors.ink, 0.12);
            let fold = blob(
                (0.0, 4.0),
                &[[-3.6, -1.0, 0.0, -8.6], [3.6, -1.0, 0.0, 4.0]],
            );
            pen.fill(fold, shade);
        }
        kind => {
            // 1 雏菊、2 五瓣花
            let (count, long, wide) = if kind == 1 {
                (9, 7.6, 2.2)
            } else {
                (5, 7.0, 4.0)
            };
            for i in 0..count {
                let turn = i as f32 / count as f32 * TAU;
                let (s, c) = turn.sin_cos();
                let tip = (c * long, s * long);
                let (px, py) = (-s * wide, c * wide);
                let petal = blob(
                    (0.0, 0.0),
                    &[
                        [tip.0 * 0.7 + px * 1.5, tip.1 * 0.7 + py * 1.5, tip.0, tip.1],
                        [tip.0 * 0.7 - px * 1.5, tip.1 * 0.7 - py * 1.5, 0.0, 0.0],
                    ],
                );
                pen.fill(petal, color);
            }
            pen.oval(0.0, 0.0, 2.7, 2.7, colors.heart);
        }
    }
}

/// 一片草、长在草里的花
fn paint_grass(cv: &mut Canvas, colors: &Palette, world: &World) {
    let floor = TALL;
    // 花茎在草后面，根部被草挡住
    for f in &world.flowers {
        paint_flower(cv, colors, f, floor);
    }
    let mut pen = Pen::new(cv, 0.0, 0.0, 0.0, 1.0, 1.0);
    // 按颜色各拼成一条路径：几百根草只填三次
    for shade in [1_u8, 0, 2] {
        let mut path = PathBuilder::new();
        for b in world.blades.iter().filter(|b| b.shade == shade) {
            let tip = b.lean + b.bend;
            let drop = (b.bend / b.h).abs().min(1.0) * b.h * 0.35;
            let (x, top) = (b.x, floor - b.h + drop);
            let half = 1.9;
            path.move_to(x - half, floor + 1.0);
            path.quad_to(x - half + tip * 0.2, floor - b.h * 0.5, x + tip, top);
            path.quad_to(
                x + half + tip * 0.35,
                floor - b.h * 0.45,
                x + half,
                floor + 1.0,
            );
            path.close();
        }
        pen.fill(path.finish(), colors.grass[usize::from(shade)]);
    }
}

fn paint_water(cv: &mut Canvas, colors: &Palette, world: &World) {
    let floor = TALL;
    let columns = (world.width / CELL * 2.0).ceil() as usize + 1;
    let step = CELL * 0.5;
    let line: Vec<(f32, f32)> = (0..=columns)
        .map(|i| {
            let x = i as f32 * step;
            (x, floor - world.surface(x))
        })
        .collect();
    let mut pen = Pen::new(cv, 0.0, 0.0, 0.0, 1.0, 1.0);
    let shape = |line: &[(f32, f32)], under: Option<f32>| {
        let mut path = PathBuilder::new();
        path.move_to(line[0].0, line[0].1);
        // 以各点为控制点、中点为端点：波浪是圆的，没有折角
        for pair in line.windows(2).skip(1) {
            let mid = ((pair[0].0 + pair[1].0) * 0.5, (pair[0].1 + pair[1].1) * 0.5);
            path.quad_to(pair[0].0, pair[0].1, mid.0, mid.1);
        }
        let last = line[line.len() - 1];
        path.line_to(last.0, last.1);
        match under {
            // 贴着水面的一道亮边
            Some(thick) => {
                for p in line.iter().rev() {
                    path.line_to(p.0, p.1 + thick);
                }
            }
            None => {
                path.line_to(line[line.len() - 1].0, floor + 1.0);
                path.line_to(line[0].0, floor + 1.0);
            }
        }
        path.close();
        path.finish()
    };
    pen.fill(shape(&line, None), colors.water);
    // 底下再压一层深一点的，慢半拍
    let deep: Vec<(f32, f32)> = line
        .iter()
        .map(|(x, y)| {
            let sway = 2.6 * (x * 0.021 - world.time * 0.7).sin();
            (*x, (floor - (floor - y) * 0.52 + sway).min(floor))
        })
        .collect();
    pen.fill(shape(&deep, None), colors.deep);
    pen.fill(shape(&line, Some(2.4)), colors.crest);
}

/// 小鸭子或纸船；原点在水线中间
fn paint_floater(cv: &mut Canvas, colors: &Palette, f: &Floater, blink: bool, at: (f32, f32)) {
    let side = if f.right { 1.0 } else { -1.0 };
    // 画布的 y 向下：水面往右升高时，顺着往左仰
    let mut pen = Pen::new(cv, at.0, at.1, -f.tilt, side, 1.0);
    if f.kind == 0 {
        let (body, wing, beak) = (0xFFF5_C746, 0xFFE6_AF2E, 0xFFEC_8136);
        // 尾巴、身子、头
        let shape = blob(
            (-20.0, -11.0),
            &[
                [-18.0, 5.0, -4.0, 5.0],
                [16.0, 5.0, 16.0, -4.0],
                [15.0, -10.0, 6.0, -9.0],
                [-6.0, -7.0, -12.0, -8.0],
                [-16.0, -9.0, -20.0, -11.0],
            ],
        );
        pen.fill(shape, body);
        pen.oval(8.0, -17.0, 9.4, 9.0, body);
        let fold = blob(
            (-11.0, -5.0),
            &[
                [-6.0, -9.0, 4.0, -5.0],
                [1.0, 2.6, -5.0, 1.6],
                [-9.0, 0.4, -11.0, -5.0],
            ],
        );
        pen.fill(fold, wing);
        let bill = blob(
            (16.0, -18.0),
            &[
                [21.0, -18.6, 23.6, -15.6],
                [20.0, -13.0, 16.0, -14.0],
                [15.0, -16.0, 16.0, -18.0],
            ],
        );
        pen.fill(bill, beak);
        if blink {
            pen.line(
                segment((9.4, -19.0), (11.0, -18.0), (12.6, -19.0)),
                colors.ink,
                1.3,
            );
        } else {
            pen.oval(11.0, -19.2, 1.6, 1.8, colors.ink);
            pen.oval(11.6, -19.9, 0.55, 0.55, 0xFFFF_FFFF);
        }
    } else {
        let [light, shade] = colors.paper;
        let sail = |x: f32| {
            let mut path = PathBuilder::new();
            path.move_to(0.0, -26.0);
            path.line_to(x, -7.0);
            path.line_to(0.0, -7.0);
            path.close();
            path.finish()
        };
        pen.fill(sail(-11.0), light);
        pen.fill(sail(11.0), shade);
        let hull = |x0: f32, x1: f32| {
            let mut path = PathBuilder::new();
            path.move_to(x0 * 24.0, -10.0);
            path.line_to(x1 * 24.0, -10.0);
            path.line_to(x1 * 13.0, 4.0);
            path.line_to(x0 * 13.0, 4.0);
            path.close();
            path.finish()
        };
        pen.fill(hull(-1.0, 1.0), light);
        pen.fill(hull(0.0, 1.0), shade);
        let edge = draw::alpha(colors.ink, 0.30);
        pen.line(sail(-11.0), edge, 0.8);
        pen.line(sail(11.0), edge, 0.8);
        pen.line(hull(-1.0, 1.0), edge, 0.8);
    }
}

/// 从叶堆里探出来的刺猬；原点在叶堆顶上
fn paint_hedgehog(cv: &mut Canvas, colors: &Palette, h: &Hedgehog, at: (f32, f32)) {
    let side = if h.right { 1.0 } else { -1.0 };
    let mut pen = Pen::new(cv, at.0, at.1 + (1.0 - h.out) * 30.0, 0.0, side, 1.0);
    let (spikes, face, belly) = (0xFF6E_5240, 0xFFDD_BB94, 0xFFC9_A27A);
    // 背上的刺：一圈锯齿
    let mut path = PathBuilder::new();
    path.move_to(-22.0, 10.0);
    let teeth = 13;
    for i in 0..=teeth {
        let turn = std::f32::consts::PI * (1.0 + i as f32 / teeth as f32 * 0.80);
        let (s, c) = turn.sin_cos();
        let r = if i % 2 == 0 { 24.0 } else { 19.5 };
        path.line_to(c * r - 1.0, s * r * 0.92 + 2.0);
    }
    path.line_to(12.0, 10.0);
    path.close();
    pen.fill(path.finish(), spikes);
    // 脸、鼻子
    let shape = blob(
        (2.0, -9.0),
        &[
            [12.0, -11.0, 17.0, -4.0],
            [21.0, -1.0, 25.0, 0.6],
            [23.0, 6.0, 14.0, 8.0],
            [4.0, 10.0, 0.0, 6.0],
            [-3.0, -3.0, 2.0, -9.0],
        ],
    );
    pen.fill(shape, face);
    pen.oval(4.0, -8.0, 3.4, 3.6, belly);
    pen.oval(25.0, 0.6, 2.1, 1.9, colors.ink);
    if h.blinking() {
        pen.line(
            segment((12.4, -2.6), (14.0, -1.6), (15.6, -2.6)),
            colors.ink,
            1.3,
        );
    } else {
        pen.oval(14.0, -3.0, 1.7, 1.9, colors.ink);
        pen.oval(14.6, -3.7, 0.55, 0.55, 0xFFFF_FFFF);
    }
}

fn paint_butterfly(cv: &mut Canvas, colors: &Palette, b: &Butterfly, at: (f32, f32)) {
    let side = if b.right { 1.0 } else { -1.0 };
    let color = colors.wings[usize::from(b.color) % 2];
    let far = draw::alpha(color, 0.72);
    // 翅膀合上时变窄；远的那一片先画
    let open = 0.22 + 0.78 * b.open;
    for (wing, tint, k) in [(-0.55_f32, far, 0.86), (0.35, color, 1.0)] {
        let mut pen = Pen::new(cv, at.0, at.1, wing * side * open, side * open, 1.0);
        let upper = blob(
            (0.0, 0.0),
            &[
                [-3.0, -12.0 * k, 7.0, -12.5 * k],
                [13.0, -11.0 * k, 9.0, -4.0],
                [5.0, 0.0, 0.0, 0.0],
            ],
        );
        pen.fill(upper, tint);
        let lower = blob(
            (0.0, 0.0),
            &[
                [6.0, -1.0, 8.4, 3.6],
                [7.0, 8.4 * k, 2.6, 7.0],
                [0.0, 4.0, 0.0, 0.0],
            ],
        );
        pen.fill(lower, tint);
        pen.oval(6.6, -8.6 * k, 1.4, 1.4, draw::alpha(colors.ink, 0.35));
    }
    let mut pen = Pen::new(cv, at.0, at.1, 0.25 * side, side, 1.0);
    pen.line(
        segment((-1.0, 5.0), (0.0, 0.0), (0.6, -4.6)),
        colors.ink,
        1.7,
    );
    pen.line(
        segment((0.6, -4.6), (1.0, -7.4), (3.4, -9.0)),
        colors.ink,
        0.7,
    );
    pen.line(
        segment((0.6, -4.6), (0.0, -8.0), (0.8, -9.8)),
        colors.ink,
        0.7,
    );
}

// ───────────────────────────── 贴图 ─────────────────────────────

/// 飘着的东西按种类、大小、角度画好的贴图；每格一样大
#[derive(Default)]
struct Sheet {
    side: i32,
}

impl Sheet {
    fn cell(&self, index: usize) -> [i32; 4] {
        let (x, y) = ((index % ROW) as i32, (index / ROW) as i32);
        let s = self.side;
        [x * s, y * s, x * s + s, y * s + s]
    }
}

fn turn_of(angle: f32, turns: usize) -> usize {
    ((angle.rem_euclid(TAU) / TAU * turns as f32).round() as usize) % turns
}

/// 叶子在贴图里的位置
fn leaf_index(kind: u8, color: u8, big: bool, angle: f32) -> usize {
    ((usize::from(kind) * 4 + usize::from(color)) * 2 + usize::from(big)) * TURNS
        + turn_of(angle, TURNS)
}
/// 春天：花瓣两种形状、三种远近。夏天：前面是蒲公英（三种远近、八个角度），接着萤火虫（三种远近、六档明暗），最后是水珠
const SEED_TURNS: usize = 8;
const GLOWS: usize = 6;
const FIREFLIES: usize = 3 * SEED_TURNS;
const DROPS: usize = FIREFLIES + 3 * GLOWS;
const DROP_SIZES: usize = 4;

fn paint_sheet(layer: &mut CompLayer, colors: &Palette, season: Season, scale: f32) -> Sheet {
    let reach = if season == Season::Autumn { 13.0 } else { 11.0 };
    let side = (reach * scale).ceil() as i32 * 2 + 1;
    let count = match season {
        Season::Spring => 2 * 3 * TURNS,
        Season::Summer => DROPS + DROP_SIZES,
        Season::Autumn => 3 * 4 * 2 * TURNS,
    };
    let rows = count.div_ceil(ROW) as i32;
    clear(
        layer,
        (side * ROW as i32) as u32,
        (side * rows) as u32,
        scale,
    );
    let sheet = Sheet { side };
    for index in 0..count {
        let [x, y, ..] = sheet.cell(index);
        let half = side as f32 * 0.5;
        let (cx, cy) = ((x as f32 + half) / scale, (y as f32 + half) / scale);
        let turned = |turns: usize| (index % turns) as f32 / turns as f32 * TAU;
        let cv = &mut layer.cv;
        match season {
            Season::Spring => {
                let kind = index / TURNS;
                let (shape, depth) = (kind % 2, kind / 2);
                let k = [0.62, 0.84, 1.08][depth];
                let color = draw::alpha(colors.petal, [0.55, 0.78, 0.95][depth]);
                let mut pen = Pen::new(cv, cx, cy, turned(TURNS), k, k);
                paint_petal(&mut pen, shape as u8, color);
            }
            Season::Summer if index < FIREFLIES => {
                let depth = index / SEED_TURNS;
                let k = [0.62, 0.80, 1.0][depth];
                let color = draw::alpha(colors.seed, [0.5, 0.7, 0.9][depth]);
                // 只左右晃，不会倒过来
                let lean = turned(SEED_TURNS).sin() * 0.45;
                let mut pen = Pen::new(cv, cx, cy, lean, k, k);
                paint_seed(&mut pen, color);
            }
            Season::Summer if index < DROPS => {
                let at = index - FIREFLIES;
                let (depth, glow) = (at / GLOWS, (at % GLOWS) as f32 / (GLOWS - 1) as f32);
                let k = [0.6, 0.8, 1.0][depth];
                let mut pen = Pen::new(cv, cx, cy, 0.0, k, k);
                let body = draw::alpha(colors.firefly, 0.35 + 0.65 * glow);
                pen.oval(0.0, 0.0, 6.4, 6.4, draw::alpha(colors.firefly, 0.20 * glow));
                pen.oval(0.0, 0.0, 2.2, 2.2, body);
            }
            Season::Summer => {
                let r = 1.4 + (index - DROPS) as f32 * 0.95;
                let mut pen = Pen::new(cv, cx, cy, 0.0, 1.0, 1.0);
                pen.oval(0.0, 0.0, r, r, colors.crest);
            }
            Season::Autumn => {
                let kind = index / TURNS;
                let k = if kind.is_multiple_of(2) { 0.74 } else { 1.0 };
                let color = colors.leaves[kind / 2 % 4];
                let mut pen = Pen::new(cv, cx, cy, turned(TURNS), k, k);
                paint_leaf(&mut pen, (kind / 8) as u8, color, colors.vein);
            }
        }
    }
    sheet
}

// ───────────────────────────── 控件 ─────────────────────────────

/// 铺满整个主页的春、夏、秋。放在页面最前面：别的控件都先于它响应指针；不占位置
pub struct MeadowField {
    meadow: Meadow,
    rect: Rect,
    /// 窗口在页面坐标里的范围
    view: Rect,
    layers: Vec<CompLayer>,
    sheet: Sheet,
    look: Option<(Palette, u32, Season)>,
    last: Option<f64>,
}

impl MeadowField {
    pub fn new(meadow: Meadow) -> MeadowField {
        meadow.0.borrow_mut().pointer_gone();
        MeadowField {
            meadow,
            rect: Rect::default(),
            view: Rect::default(),
            layers: (0..LAYERS).map(|_| CompLayer::new()).collect(),
            sheet: Sheet::default(),
            look: None,
            last: None,
        }
    }
    /// 换了季节（零点刚过）
    pub fn set(&mut self, meadow: Meadow) {
        if !Rc::ptr_eq(&self.meadow.0, &meadow.0) {
            *self = MeadowField::new(meadow);
        }
    }
    fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        (x, self.view.bottom() - y)
    }

    fn draw_back(&mut self, world: &World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[BACK];
        layer.parts.clear();
        let bits = |v: f32| u64::from((v * 40.0).round().to_bits());
        let (w, h) = (
            (CELL_W * scale).ceil() as i32,
            (CELL_H * scale).ceil() as i32,
        );
        // 每个占一格；倾斜和眨眼变了才重画
        let mut key = 7;
        for f in &world.floaters {
            let state = u64::from(f.right) | u64::from(world.blinking(f)) << 1;
            key = hash(&[key, bits(f.tilt), state]);
        }
        if let Some(hog) = &world.hedgehog {
            let state = u64::from(hog.right) | u64::from(hog.blinking()) << 1;
            key = hash(&[key, bits(hog.out), state]);
        }
        let count = world.floaters.len() + usize::from(world.hedgehog.is_some());
        if count == 0 {
            layer.key = 0;
            return;
        }
        let fresh = redraw || layer.key != key;
        if fresh {
            layer.key = key;
            clear(layer, (w * count as i32) as u32, h as u32, scale);
        }
        let mut put = |i: usize, x: f32, z: f32, foot: f32| {
            let at = i as i32 * w;
            let off = (
                (x * scale).round() as i32 - w / 2,
                -(z * scale).round() as i32 - (foot * scale).round() as i32,
            );
            layer.parts.push(([at, 0, at + w, h], off));
        };
        // 画布里脚下的位置：水线离上沿多远
        let foot = CELL_H - 20.0;
        for (i, f) in world.floaters.iter().enumerate() {
            put(i, f.x, f.z, foot);
        }
        if let Some(hog) = &world.hedgehog {
            put(world.floaters.len(), hog.x, hog.base(), foot);
        }
        if fresh {
            let centre = |i: usize| ((i as f32 + 0.5) * w as f32 / scale, foot);
            for (i, f) in world.floaters.iter().enumerate() {
                paint_floater(&mut layer.cv, colors, f, world.blinking(f), centre(i));
            }
            if let Some(hog) = &world.hedgehog {
                let at = centre(world.floaters.len());
                paint_hedgehog(&mut layer.cv, colors, hog, at);
            }
        }
    }

    fn draw_ground(&mut self, world: &mut World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[GROUND];
        let changed = world.take_changed();
        if world.season == Season::Autumn {
            layer.parts.clear();
            return;
        }
        let wide = (world.width * scale).ceil().max(1.0) as u32;
        let tall = (TALL * scale).ceil() as u32;
        if redraw || changed || layer.cv.pm.width() != wide || layer.cv.pm.height() != tall {
            clear(layer, wide, tall, scale);
            if world.season == Season::Spring {
                paint_grass(&mut layer.cv, colors, world);
            } else {
                paint_water(&mut layer.cv, colors, world);
            }
        }
        layer.parts = vec![([0, 0, wide as i32, tall as i32], (0, -(tall as i32)))];
    }

    fn draw_air(&mut self, world: &World, colors: &Palette, scale: f32, redraw: bool) {
        let layer = &mut self.layers[AIR];
        if redraw {
            self.sheet = paint_sheet(layer, colors, world.season, scale);
        }
        layer.parts.clear();
        let half = self.sheet.side / 2;
        let sheet = &self.sheet;
        let mut put = |index: usize, x: f32, z: f32| {
            let off = (
                (x * scale).round() as i32 - half,
                -(z * scale).round() as i32 - half,
            );
            layer.parts.push((sheet.cell(index), off));
        };
        match world.season {
            Season::Spring => {
                for m in &world.motes {
                    let kind = usize::from(m.depth) * 2 + usize::from(m.shape) % 2;
                    put(kind * TURNS + turn_of(m.angle, TURNS), m.x, m.z);
                }
            }
            Season::Summer => {
                for m in &world.motes {
                    let depth = usize::from(m.depth);
                    let index = if world.night {
                        let glow = (m.glow * (GLOWS - 1) as f32).round() as usize;
                        FIREFLIES + depth * GLOWS + glow.min(GLOWS - 1)
                    } else {
                        depth * SEED_TURNS + turn_of(m.angle, SEED_TURNS)
                    };
                    put(index, m.x, m.z);
                }
                for d in &world.drops {
                    let size = ((d.size - 1.4) / 0.95).round().clamp(0.0, 3.0) as usize;
                    put(DROPS + size, d.x, d.z);
                }
            }
            Season::Autumn => {
                // 低的先画，叠在上面的盖住下面的
                let mut order: Vec<_> = world.leaves.iter().collect();
                order.sort_by(|a, b| a.z.total_cmp(&b.z));
                for l in order {
                    put(leaf_index(l.kind, l.color, l.big, l.angle), l.x, l.z + 5.0);
                }
            }
        }
    }

    fn draw_butterflies(&mut self, world: &World, colors: &Palette, scale: f32) {
        let layer = &mut self.layers[FLY];
        layer.parts.clear();
        if world.butterflies.is_empty() {
            return;
        }
        let side = (FLY_CELL * scale).ceil() as i32;
        clear(
            layer,
            (side * world.butterflies.len() as i32) as u32,
            side as u32,
            scale,
        );
        for (i, b) in world.butterflies.iter().enumerate() {
            let x = i as i32 * side;
            let centre = ((x as f32 + side as f32 * 0.5) / scale, FLY_CELL * 0.56);
            paint_butterfly(&mut layer.cv, colors, b, centre);
            let off = (
                (b.x * scale).round() as i32 - side / 2,
                -(b.z * scale).round() as i32 - side / 2,
            );
            layer.parts.push(([x, 0, x + side, side], off));
        }
    }
}

impl Control for MeadowField {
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
        self.meadow.0.borrow().lively()
    }
    fn pre_frame(&mut self, now: f64) -> bool {
        let dt = self.last.map_or(0.0, |last| now - last) as f32;
        self.last = Some(now);
        self.meadow.0.borrow_mut().step(dt);
        false
    }
    fn update_layers(&mut self, cx: &Ctx) {
        let meadow = self.meadow.clone();
        let world = &mut *meadow.0.borrow_mut();
        let floor = self.view.bottom();
        world.still = !cx.anim;
        world.resize(
            self.view.right().max(1.0),
            (floor - self.view.y.max(0.0)).max(1.0),
        );
        let colors = Palette::of(cx);
        let look = Some((colors, cx.scale.to_bits(), world.season));
        let redraw = self.look != look;
        self.look = look;
        self.draw_back(world, &colors, cx.scale, redraw);
        self.draw_ground(world, &colors, cx.scale, redraw);
        self.draw_air(world, &colors, cx.scale, redraw);
        self.draw_butterflies(world, &colors, cx.scale);
        let clip = Rect::new(0.0, self.view.y, self.view.right().max(0.0), self.view.h);
        for layer in &mut self.layers {
            layer.anchor = (0.0, floor);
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
        let meadow = self.meadow.clone();
        let world = &mut *meadow.0.borrow_mut();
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
    /// 触屏：在草、水、落叶上拖动是在玩，在别处照常滚动页面
    fn wants_drag(&self, x: f32, y: f32) -> bool {
        let (x, z) = self.to_world(x, y);
        self.meadow.0.borrow().playable(x, z)
    }
    fn cursor(&self, _cx: &Ctx, x: f32, y: f32) -> u8 {
        let (x, z) = self.to_world(x, y);
        if self.meadow.0.borrow().touchable(x, z) {
            2
        } else {
            0
        }
    }
}
