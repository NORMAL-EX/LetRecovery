// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 春、夏、秋的主页怎么动（冬天的雪在 [`crate::snow_world`]，怎么画在 [`crate::meadow_view`]）。
//!
//! - 春天：窗口底边一片草，花瓣慢慢飘下来。鼠标拨过去草会弯；在草里慢慢划一段就长出一朵花。蝴蝶在花之间飞，指针停着
//!   不动时会飞过来停一会儿。
//! - 夏天：底边是一汪水，划过去起波浪，点一下溅起水花。漂着一只小鸭子和一只纸船，可以推，也可以拎起来再放回去。
//! - 秋天：叶子一片片落下来，铺在底边。扫过去会扬起来，慢慢划可以扫成堆；堆得够高，里面会探出一只刺猬。
//!
//! 坐标与雪地相同：x 向右，z 从窗口底边向上，单位是 DIP。路过的指针只会让东西轻轻动一下，不会留下什么。
use crate::model::CivilDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
}

impl Season {
    /// 雪季以外的日子是哪个季节。按节气分：立春、立夏、立秋；南半球相差半年
    pub fn of(date: CivilDate, region: &str) -> Season {
        let turn = |index: usize| crate::snow::term_day(date.year, index);
        let day = date.days();
        // (春天从哪个节气开始, 夏天, 秋天)
        let north = if day < turn(2) {
            Season::Autumn
        } else if day < turn(8) {
            Season::Spring
        } else if day < turn(14) {
            Season::Summer
        } else {
            Season::Autumn
        };
        if !crate::snow::is_southern(region) {
            return north;
        }
        if day < turn(2) || day >= turn(20) {
            Season::Summer
        } else if day < turn(14) {
            Season::Autumn
        } else {
            Season::Spring
        }
    }
}

/// 水面一列、落叶一堆有多宽
pub const CELL: f32 = 8.0;
pub const PILE: f32 = 12.0;
/// 水面平时的高度
const LEVEL: f32 = 38.0;
/// 草和花最高多高，水花和叶堆也不会比地面层画得更高
pub const TALL: f32 = 74.0;
/// 指针离地面这么近才算碰到草、水、叶子
const REACH: f32 = 64.0;

/// 飘在空中的小东西：花瓣、蒲公英或萤火虫
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub x: f32,
    pub z: f32,
    /// 远近：0 远、1 中、2 近
    pub depth: u8,
    pub shape: u8,
    pub angle: f32,
    /// 不透明度（萤火虫一明一暗）
    pub glow: f32,
    vx: f32,
    vz: f32,
    spin: f32,
    phase: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Blade {
    pub x: f32,
    pub h: f32,
    /// 天生往哪边歪
    pub lean: f32,
    /// 草尖被拨开多远
    pub bend: f32,
    pub shade: u8,
    v: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Flower {
    pub x: f32,
    pub h: f32,
    pub kind: u8,
    pub color: u8,
    pub bend: f32,
    /// 长出来多久了（秒）
    pub age: f32,
    v: f32,
}

impl Flower {
    /// 长到几成：稍微过头一点再回来
    pub fn grown(&self) -> f32 {
        let t = (self.age / 0.55).clamp(0.0, 1.0) - 1.0;
        1.0 + 2.2 * t * t * t + 1.2 * t * t
    }
    /// 花心的位置
    pub fn head(&self) -> (f32, f32) {
        (self.x + self.bend, self.h * self.grown())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Butterfly {
    pub x: f32,
    pub z: f32,
    pub right: bool,
    /// 翅膀张开多少，0–1
    pub open: f32,
    pub color: u8,
    vx: f32,
    vz: f32,
    phase: f32,
    /// 停了多久；None = 在飞
    rest: Option<f32>,
    goal: (f32, f32),
    /// 正往指针上飞
    to_pointer: bool,
}

/// 漂在水上的：0 小鸭子，1 纸船
#[derive(Clone, Copy, Debug)]
pub struct Floater {
    pub kind: u8,
    pub x: f32,
    pub z: f32,
    pub tilt: f32,
    pub right: bool,
    vx: f32,
    vz: f32,
    /// 在水里还是在半空
    wet: bool,
    /// 眨眼：到这个时刻闭一下
    blink: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: f32,
    pub z: f32,
    pub size: f32,
    vx: f32,
    vz: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub x: f32,
    pub z: f32,
    pub angle: f32,
    pub kind: u8,
    pub color: u8,
    pub big: bool,
    vx: f32,
    vz: f32,
    spin: f32,
    phase: f32,
    /// 落在地上了
    down: bool,
    id: u32,
}

/// 探出头的刺猬
#[derive(Clone, Copy, Debug)]
pub struct Hedgehog {
    pub x: f32,
    /// 露出来几成，0–1
    pub out: f32,
    pub right: bool,
    base: f32,
    time: f32,
    leaving: bool,
}

impl Hedgehog {
    pub fn base(&self) -> f32 {
        self.base
    }
    pub fn blinking(&self) -> bool {
        (self.time * 0.6).fract() > 0.93
    }
}

pub struct World {
    pub season: Season,
    pub width: f32,
    pub height: f32,
    pub motes: Vec<Mote>,
    pub blades: Vec<Blade>,
    pub flowers: Vec<Flower>,
    pub butterflies: Vec<Butterfly>,
    water: Vec<f32>,
    speed: Vec<f32>,
    pub floaters: Vec<Floater>,
    pub drops: Vec<Drop>,
    pub leaves: Vec<Leaf>,
    pub hedgehog: Option<Hedgehog>,
    /// 夜里：空中飘的是萤火虫，白天是蒲公英
    pub night: bool,
    pointer: Option<(f32, f32)>,
    before: Option<(f32, f32)>,
    /// 指针的速度（平滑过）
    pace: (f32, f32),
    /// 指针停了多久
    quiet: f32,
    held: Option<usize>,
    pressed: Option<(f32, f32)>,
    /// 在草里慢慢划了多远，够了就长一朵花
    stroked: f32,
    gust: f32,
    heaped: f32,
    shy: f32,
    next: u32,
    rng: u32,
    pub time: f32,
    /// 地面要不要重画
    changed: bool,
    pub still: bool,
}

fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

/// 离两边至少 `edge`。窗口很窄（最小化、刚打开）时两边的界限会反过来，`f32::clamp` 遇到就会让程序退出
fn inside(x: f32, edge: f32, width: f32) -> f32 {
    x.min(width - edge).max(edge)
}

impl World {
    pub fn new(season: Season, seed: u32) -> World {
        World {
            season,
            width: 0.0,
            height: 0.0,
            motes: Vec::new(),
            blades: Vec::new(),
            flowers: Vec::new(),
            butterflies: Vec::new(),
            water: Vec::new(),
            speed: Vec::new(),
            floaters: Vec::new(),
            drops: Vec::new(),
            leaves: Vec::new(),
            hedgehog: None,
            night: false,
            pointer: None,
            before: None,
            pace: (0.0, 0.0),
            quiet: 0.0,
            held: None,
            pressed: None,
            stroked: 0.0,
            gust: 6.0,
            heaped: 0.0,
            shy: 0.0,
            next: 1,
            rng: seed | 1,
            time: 0.0,
            changed: true,
            still: false,
        }
    }

    /// 0..1
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 16_777_216.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }
    fn pick(&mut self, n: u8) -> u8 {
        ((self.rand() * f32::from(n)) as u8).min(n - 1)
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        let first = self.width <= 0.0;
        let before = self.width;
        self.height = height.max(1.0);
        if !first && (width - before).abs() < 0.5 {
            return;
        }
        self.width = width.max(1.0);
        self.changed = true;
        match self.season {
            Season::Spring => {
                self.blades.retain(|b| b.x < width);
                let mut x = self.blades.last().map_or(0.0, |b| b.x);
                while x < width {
                    x += self.between(3.0, 6.5);
                    // 高矮成片，不是一条直线
                    let wave = 0.75 + 0.25 * (x * 0.013 + 0.8).sin() + 0.15 * (x * 0.041).sin();
                    let blade = Blade {
                        x,
                        h: self.between(13.0, 27.0) * wave,
                        lean: self.between(-5.0, 5.0),
                        bend: 0.0,
                        shade: self.pick(3),
                        v: 0.0,
                    };
                    self.blades.push(blade);
                }
                if first {
                    for at in [0.08, 0.13, 0.31, 0.62, 0.70, 0.88, 0.93] {
                        let x = width * at + self.between(-10.0, 10.0);
                        self.sprout(x, 10.0);
                    }
                    let (x, z) = self.flowers.last().map_or((60.0, 40.0), Flower::head);
                    self.butterflies.push(Butterfly {
                        x,
                        z: z + 90.0,
                        right: false,
                        open: 1.0,
                        color: 0,
                        vx: 0.0,
                        vz: 0.0,
                        phase: 0.0,
                        rest: None,
                        goal: (x, z),
                        to_pointer: false,
                    });
                }
            }
            Season::Summer => {
                let columns = (width / CELL).ceil() as usize + 2;
                self.water.resize(columns, 0.0);
                self.speed.resize(columns, 0.0);
                if first {
                    for (kind, at) in [(0, 0.86), (1, 0.12)] {
                        self.floaters.push(Floater {
                            kind,
                            x: width * at,
                            z: LEVEL,
                            tilt: 0.0,
                            right: kind == 1,
                            vx: 0.0,
                            vz: 0.0,
                            wet: true,
                            blink: 2.0,
                        });
                    }
                }
                for f in &mut self.floaters {
                    f.x = inside(f.x, 20.0, width);
                }
            }
            Season::Autumn => {
                self.leaves.retain(|l| l.x < width);
                let from = if first { 0.0 } else { before };
                let count = ((width - from).max(0.0) / 4.6) as usize;
                for _ in 0..count {
                    let x = self.between(from, width);
                    // 右边多一些，像是风吹过去的
                    let leaf = self.leaf(x, 0.0, true);
                    self.leaves.push(leaf);
                    if x > width * 0.72 {
                        let leaf = self.leaf(x, 1.0, true);
                        self.leaves.push(leaf);
                    }
                }
                self.pile(1.0);
            }
        }
        if first && !self.still {
            for _ in 0..self.crowd() {
                let z = self.between(0.0, self.height);
                self.float(z);
            }
        }
    }

    /// 空中同时飘着多少
    fn crowd(&self) -> usize {
        let area = self.width * self.height;
        match self.season {
            Season::Spring => (area / 26_000.0).clamp(12.0, 46.0) as usize,
            Season::Summer if self.night => (area / 45_000.0).clamp(8.0, 26.0) as usize,
            Season::Summer => (area / 70_000.0).clamp(5.0, 16.0) as usize,
            // 落叶本身就是飘着的
            Season::Autumn => 0,
        }
    }

    fn float(&mut self, z: f32) {
        let depth = self.pick(3);
        let near = f32::from(depth);
        let mote = Mote {
            x: self.between(-20.0, self.width + 20.0),
            z,
            depth,
            shape: self.pick(4),
            angle: self.between(0.0, std::f32::consts::TAU),
            glow: 1.0,
            vx: 0.0,
            vz: 0.0,
            spin: self.between(-1.4, 1.4) * (0.6 + near * 0.3),
            phase: self.between(0.0, std::f32::consts::TAU),
        };
        self.motes.push(mote);
    }

    fn sprout(&mut self, x: f32, age: f32) {
        if self.flowers.len() >= 36 {
            self.flowers.remove(0);
        }
        let flower = Flower {
            x,
            h: self.between(26.0, 50.0),
            kind: self.pick(3),
            color: self.pick(4),
            bend: 0.0,
            age,
            v: 0.0,
        };
        self.flowers.push(flower);
        self.changed = true;
    }

    fn leaf(&mut self, x: f32, z: f32, down: bool) -> Leaf {
        self.next += 1;
        Leaf {
            x,
            z,
            angle: self.between(0.0, std::f32::consts::TAU),
            kind: self.pick(3),
            color: self.pick(4),
            big: self.rand() > 0.45,
            vx: 0.0,
            vz: 0.0,
            spin: self.between(-2.0, 2.0),
            phase: self.between(0.0, std::f32::consts::TAU),
            down,
            id: self.next,
        }
    }

    // ── 指针 ──────────────────────────────────────────

    pub fn pointer_to(&mut self, x: f32, z: f32) {
        self.pointer = Some((x, z));
    }
    pub fn pointer_gone(&mut self) {
        self.pointer = None;
        self.before = None;
        self.pace = (0.0, 0.0);
        self.let_go();
    }
    pub fn grab(&mut self, x: f32, z: f32) {
        self.pointer = Some((x, z));
        self.pressed = Some((x, z));
        self.held = self.floater_at(x, z);
        if self.held.is_some() {
            return;
        }
        match self.season {
            Season::Summer if z < self.surface(x) + 10.0 => self.splash(x, 170.0, 9),
            Season::Spring => {
                if let Some(at) = self.flower_at(x, z) {
                    // 碰一下花：点点头，掉几片花瓣
                    let (hx, hz) = self.flowers[at].head();
                    self.flowers[at].v += if x < hx { 120.0 } else { -120.0 };
                    for _ in 0..4 {
                        let (vx, vz) = (self.between(-50.0, 50.0), self.between(20.0, 80.0));
                        self.float(hz);
                        if let Some(mote) = self.motes.last_mut() {
                            (mote.x, mote.vx, mote.vz, mote.depth) = (hx, vx, vz, 2);
                        }
                    }
                }
            }
            Season::Autumn if z < REACH => {
                for i in 0..self.leaves.len() {
                    let (dx, dz) = (self.leaves[i].x - x, self.leaves[i].z - z);
                    let near = 1.0 - (dx * dx + dz * dz).sqrt() / 60.0;
                    if near > 0.0 {
                        let up = self.between(140.0, 330.0) * near;
                        let leaf = &mut self.leaves[i];
                        leaf.down = false;
                        leaf.vz += up;
                        leaf.vx += dx * 3.0;
                    }
                }
            }
            _ => {}
        }
    }
    pub fn let_go(&mut self) {
        self.pressed = None;
        if let Some(at) = self.held.take() {
            let pace = self.pace;
            let f = &mut self.floaters[at];
            f.vx = pace.0.clamp(-600.0, 600.0) * 0.6;
            f.vz = pace.1.clamp(-600.0, 600.0) * 0.6;
            f.wet = false;
        }
    }
    #[cfg(test)]
    fn holding(&self) -> bool {
        self.held.is_some()
    }
    pub fn floater_at(&self, x: f32, z: f32) -> Option<usize> {
        self.floaters.iter().position(|f| {
            let (dx, dz) = (x - f.x, z - f.z - 8.0);
            dx * dx + dz * dz < 24.0 * 24.0
        })
    }
    fn flower_at(&self, x: f32, z: f32) -> Option<usize> {
        self.flowers.iter().position(|f| {
            let (hx, hz) = f.head();
            (x - hx).abs() < 13.0 && (z - hz).abs() < 13.0
        })
    }
    /// 这里拖动算在玩（触屏上不滚动页面）
    pub fn playable(&self, x: f32, z: f32) -> bool {
        self.held.is_some() || self.floater_at(x, z).is_some() || z < LEVEL + 12.0
    }
    /// 指针变成手形
    pub fn touchable(&self, x: f32, z: f32) -> bool {
        self.held.is_some() || self.floater_at(x, z).is_some() || self.flower_at(x, z).is_some()
    }

    // ── 每一帧 ────────────────────────────────────────

    pub fn lively(&self) -> bool {
        !self.still
    }
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    pub fn step(&mut self, dt: f32) {
        if self.width <= 0.0 || self.still {
            return;
        }
        // 窗口被挡住一阵再回来：不补那么久
        let dt = dt.clamp(0.0, 0.1);
        self.time += dt;
        self.follow(dt);
        let mut left = dt;
        while left > 0.0 {
            let part = left.min(1.0 / 120.0);
            match self.season {
                Season::Spring => self.spring(part),
                Season::Summer => self.summer(part),
                Season::Autumn => self.autumn(part),
            }
            left -= part;
        }
        self.drift(dt);
    }

    fn follow(&mut self, dt: f32) {
        let (Some(now), true) = (self.pointer, dt > 0.0) else {
            return;
        };
        let moved = self
            .before
            .map_or((0.0, 0.0), |b| (now.0 - b.0, now.1 - b.1));
        let k = ease(22.0, dt);
        self.pace.0 += (moved.0 / dt - self.pace.0) * k;
        self.pace.1 += (moved.1 / dt - self.pace.1) * k;
        self.quiet = if moved.0.abs() + moved.1.abs() > 1.5 {
            0.0
        } else {
            self.quiet + dt
        };
        self.before = Some(now);
        let speed = self.pace.0.hypot(self.pace.1);
        // 在草里慢慢划：快甩过去、只是路过的不算
        if self.season == Season::Spring {
            if now.1 < 46.0 && (30.0..900.0).contains(&speed) {
                self.stroked += moved.0.abs();
                if self.stroked > 130.0 {
                    let x = now.0;
                    if self.flowers.iter().all(|f| (f.x - x).abs() > 15.0) {
                        self.stroked = 0.0;
                        self.sprout(x, 0.0);
                    }
                }
            } else {
                self.stroked = (self.stroked - 60.0 * dt).max(0.0);
            }
        }
    }

    /// 一阵一阵的风从左吹到右
    fn wind(&self, x: f32) -> f32 {
        let t = (self.gust.min(0.0).abs() - x / 700.0) / 1.8;
        if (0.0..1.0).contains(&t) {
            (t * std::f32::consts::PI).sin()
        } else {
            0.0
        }
    }

    fn spring(&mut self, dt: f32) {
        self.gust -= dt;
        if self.gust < -4.5 {
            self.gust = self.between(7.0, 14.0);
        }
        let push = self.pointer.filter(|p| p.1 < REACH);
        let pace = self.pace.0.clamp(-900.0, 900.0);
        let nudge = |x: f32, h: f32| {
            push.map_or(0.0, |(px, pz)| {
                let near = (1.0 - (x - px).abs() / 34.0).max(0.0);
                let low = (1.0 - (pz - h).max(0.0) / 26.0).clamp(0.0, 1.0);
                near * low * pace * 9.0
            })
        };
        let gust = self.gust;
        let mut moving = false;
        for i in 0..self.blades.len() {
            let blade = self.blades[i];
            let wind = if gust < 0.0 {
                self.wind(blade.x) * 9.0
            } else {
                0.0
            };
            let force = nudge(blade.x, blade.h) - 190.0 * (blade.bend - wind) - 13.0 * blade.v;
            let b = &mut self.blades[i];
            b.v += force * dt;
            b.bend = (b.bend + b.v * dt).clamp(-b.h * 1.1, b.h * 1.1);
            moving |= b.v.abs() > 0.4 || b.bend.abs() > 0.15;
        }
        for i in 0..self.flowers.len() {
            let flower = self.flowers[i];
            let wind = if gust < 0.0 {
                self.wind(flower.x) * 8.0
            } else {
                0.0
            };
            let force =
                nudge(flower.x, flower.h) * 0.7 - 90.0 * (flower.bend - wind) - 7.0 * flower.v;
            let f = &mut self.flowers[i];
            f.v += force * dt;
            f.bend = (f.bend + f.v * dt).clamp(-f.h * 0.7, f.h * 0.7);
            moving |= f.v.abs() > 0.4 || f.age < 0.6;
            f.age += dt;
        }
        self.changed |= moving;
        for i in 0..self.butterflies.len() {
            self.flutter(i, dt);
        }
        if self.butterflies.len() < 2 && self.flowers.len() > 13 {
            let mut other = self.butterflies[0];
            (other.x, other.z, other.color, other.rest) = (-20.0, self.height * 0.6, 1, None);
            self.butterflies.push(other);
        }
    }

    fn flutter(&mut self, i: usize, dt: f32) {
        let mut b = self.butterflies[i];
        let speed = self.pace.0.hypot(self.pace.1);
        b.phase += dt;
        // 指针停了一会儿：飞过来停在上面；一动就飞走
        let inviting = i == 0 && self.quiet > 2.2 && self.quiet < 14.0;
        let pointer = self.pointer.filter(|p| p.1 > 70.0);
        if let (true, Some(p)) = (inviting, pointer) {
            if !b.to_pointer {
                b.to_pointer = true;
                b.rest = None;
            }
            b.goal = (p.0 + 5.0, p.1 + 7.0);
        } else if b.to_pointer {
            b.to_pointer = false;
            b.rest = None;
            b.goal = self.visit(i);
        }
        let startled = self
            .pointer
            .is_some_and(|p| speed > 260.0 && (p.0 - b.x).hypot(p.1 - b.z) < 80.0);
        if startled && !b.to_pointer {
            b.rest = None;
            let away = if b.x > self.pointer.map_or(0.0, |p| p.0) {
                1.0
            } else {
                -1.0
            };
            b.goal = (
                inside(b.x + away * 170.0, 20.0, self.width),
                (b.z + 120.0).min(self.height * 0.8),
            );
            b.vz += 120.0 * dt * 8.0;
        }
        match b.rest {
            Some(t) => {
                // 停着时翅膀慢慢开合，跟着花一起晃
                b.open = 0.55 + 0.45 * (b.phase * 2.2).sin();
                b.x += (b.goal.0 - b.x) * ease(14.0, dt);
                b.z += (b.goal.1 - b.z) * ease(14.0, dt);
                b.rest = Some(t + dt);
                if t > 5.0 && !b.to_pointer {
                    b.rest = None;
                    b.goal = self.visit(i);
                }
            }
            None => {
                b.open = (b.phase * 21.0).sin() * 0.5 + 0.5;
                let (dx, dz) = (b.goal.0 - b.x, b.goal.1 - b.z);
                let far = dx.hypot(dz).max(1.0);
                // 飞得歪歪扭扭
                let sway = ((b.phase * 3.1).sin() * 70.0, (b.phase * 4.7).cos() * 95.0);
                let fade = (far / 60.0).min(1.0);
                b.vx += ((dx / far) * 105.0 * fade + sway.0 * fade - b.vx) * ease(4.0, dt);
                b.vz += ((dz / far) * 90.0 * fade + sway.1 * fade - b.vz) * ease(4.0, dt);
                b.x += b.vx * dt;
                b.z = (b.z + b.vz * dt).max(18.0);
                if b.vx.abs() > 12.0 {
                    b.right = b.vx > 0.0;
                }
                if far < 7.0 {
                    b.rest = Some(0.0);
                }
            }
        }
        self.butterflies[i] = b;
    }
    /// 下一朵要去的花
    fn visit(&mut self, i: usize) -> (f32, f32) {
        if self.flowers.is_empty() {
            return (self.between(30.0, self.width), self.between(60.0, 200.0));
        }
        let at = (self.rand() * self.flowers.len() as f32) as usize + i;
        let (x, z) = self.flowers[at % self.flowers.len()].head();
        (x, z + 7.0)
    }

    // ── 夏天 ──────────────────────────────────────────

    /// 水面在 x 处的高度
    pub fn surface(&self, x: f32) -> f32 {
        let at = (x / CELL).clamp(0.0, self.water.len().saturating_sub(2) as f32);
        let i = at as usize;
        let t = at - i as f32;
        let wave = match (self.water.get(i), self.water.get(i + 1)) {
            (Some(a), Some(b)) => a + (b - a) * t,
            _ => 0.0,
        };
        let calm = if self.still { 0.0 } else { self.time };
        LEVEL + wave + 1.7 * (x * 0.016 + calm * 0.9).sin() + 1.1 * (x * 0.037 - calm * 1.3).sin()
    }

    fn splash(&mut self, x: f32, power: f32, drops: usize) {
        let middle = (x / CELL) as isize;
        for k in -3_isize..=3 {
            if let Some(v) = usize::try_from(middle + k)
                .ok()
                .and_then(|i| self.speed.get_mut(i))
            {
                *v -= power * (1.0 - k.unsigned_abs() as f32 / 4.0);
            }
        }
        let z = self.surface(x);
        for _ in 0..drops {
            if self.drops.len() > 70 {
                break;
            }
            let drop = Drop {
                x: x + self.between(-10.0, 10.0),
                z,
                size: self.between(1.6, 4.2),
                vx: self.between(-95.0, 95.0),
                vz: self.between(0.6, 1.5) * (power * 0.9).min(330.0),
            };
            self.drops.push(drop);
        }
    }

    fn summer(&mut self, dt: f32) {
        let n = self.water.len();
        // 指针在水里划：前面推高、后面压低
        if let Some((px, pz)) = self.pointer {
            let depth = self.surface(px) - pz;
            if self.held.is_none() && depth > 0.0 {
                let push = self.pace.0.clamp(-1200.0, 1200.0);
                let i = (px / CELL) as usize;
                let side = if push > 0.0 { 1 } else { -1 };
                let strength = push.abs() * 11.0 * dt;
                for (k, share) in [(1, 1.0), (2, 0.7), (3, 0.3), (-1, -0.7), (-2, -0.4)] {
                    if let Some(v) = i
                        .checked_add_signed(k * side)
                        .and_then(|i| self.speed.get_mut(i))
                    {
                        *v = (*v + strength * share).clamp(-300.0, 300.0);
                    }
                }
            }
        }
        for i in 0..n {
            let left = self.water[i.saturating_sub(1)];
            let right = self.water[(i + 1).min(n - 1)];
            let force = 760.0 * (left + right - 2.0 * self.water[i])
                - 11.0 * self.water[i]
                - 1.5 * self.speed[i];
            self.speed[i] += force * dt;
        }
        for i in 0..n {
            self.water[i] = (self.water[i] + self.speed[i] * dt).clamp(-26.0, 30.0);
        }
        for i in 0..self.floaters.len() {
            self.bob(i, dt);
        }
        let mut landed: Vec<(f32, f32)> = Vec::new();
        for d in &mut self.drops {
            d.vz -= 900.0 * dt;
            d.x += d.vx * dt;
            d.z += d.vz * dt;
        }
        let level = LEVEL - 4.0;
        self.drops.retain(|d| {
            let gone = d.vz < 0.0 && d.z < level;
            if gone {
                landed.push((d.x, d.size));
            }
            !gone
        });
        for (x, size) in landed {
            if let Some(v) = self.speed.get_mut((x.max(0.0) / CELL) as usize) {
                *v -= size * 5.0;
            }
        }
        self.changed = true;
    }

    fn bob(&mut self, i: usize, dt: f32) {
        let mut f = self.floaters[i];
        let level = self.surface(f.x);
        let slope = (self.surface(f.x + 9.0) - self.surface(f.x - 9.0)) / 18.0;
        if self.held == Some(i) {
            if let Some((x, z)) = self.pointer {
                f.x += (x - f.x) * ease(26.0, dt);
                f.z += (z - 8.0 - f.z) * ease(26.0, dt);
                let swing = (self.pace.0 * 0.0011).clamp(-0.55, 0.55);
                f.tilt += (swing - f.tilt) * ease(10.0, dt);
                if self.pace.0.abs() > 60.0 {
                    f.right = self.pace.0 > 0.0;
                }
            }
            f.wet = f.z < level;
            self.floaters[i] = f;
            return;
        }
        if f.z > level + 3.0 {
            f.vz -= 1500.0 * dt;
            f.wet = false;
        } else {
            if !f.wet {
                // 从高处落进水里
                f.wet = true;
                let power = (-f.vz).clamp(0.0, 620.0);
                if power > 60.0 {
                    self.splash(f.x, power * 0.55, (power / 45.0) as usize);
                }
            }
            f.vz += ((level - f.z) * 95.0 - f.vz * 7.0) * dt;
            // 顺着水面往低处漂，慢慢停下来
            f.vx += (-slope * 260.0 - f.vx * 0.9) * dt;
        }
        // 被指针推着走
        if let Some((px, pz)) = self.pointer {
            let (dx, dz) = (f.x - px, f.z + 8.0 - pz);
            let far = dx.hypot(dz);
            if far < 26.0 && self.pace.0.abs() > 40.0 {
                let toward = self.pace.0.signum();
                f.vx += toward * (26.0 - far) * 60.0 * dt;
                f.vx = f.vx.clamp(-320.0, 320.0);
            }
        }
        f.x += f.vx * dt;
        f.z += f.vz * dt;
        let (a, b) = (24.0, (self.width - 24.0).max(24.0));
        if f.x < a || f.x > b {
            f.x = f.x.clamp(a, b);
            f.vx = -f.vx * 0.5;
        }
        if f.vx.abs() > 14.0 {
            f.right = f.vx > 0.0;
        }
        f.tilt += ((slope * 1.1).clamp(-0.5, 0.5) - f.tilt) * ease(7.0, dt);
        if self.time > f.blink + 0.14 {
            f.blink = self.time + self.between(2.0, 5.5);
        }
        self.floaters[i] = f;
    }
    pub fn blinking(&self, f: &Floater) -> bool {
        self.time > f.blink
    }

    // ── 秋天 ──────────────────────────────────────────

    /// 一片叶子有多厚
    const THICK: f32 = 2.3;

    fn autumn(&mut self, dt: f32) {
        // 新的叶子
        let falling = self.leaves.iter().filter(|l| !l.down).count();
        if falling < 9 && self.rand() < dt * 0.7 {
            let x = self.between(0.0, self.width);
            let leaf = self.leaf(x, self.height + 16.0, false);
            self.leaves.push(leaf);
        }
        let most = (self.width / 2.9).clamp(120.0, 420.0) as usize;
        if self.leaves.len() > most {
            // 最早落下的先不见
            if let Some(at) = self.leaves.iter().position(|l| l.down) {
                self.leaves.remove(at);
            }
        }
        // 扫：指针走过的地方，叶子跟着动
        let speed = self.pace.0.hypot(self.pace.1);
        if let Some((px, pz)) = self.pointer.filter(|_| speed > 70.0) {
            let pace = (
                self.pace.0.clamp(-1500.0, 1500.0),
                self.pace.1.clamp(-1100.0, 1100.0),
            );
            for i in 0..self.leaves.len() {
                let leaf = self.leaves[i];
                let near = 1.0 - (leaf.x - px).hypot(leaf.z - pz) / 30.0;
                if near <= 0.0 {
                    continue;
                }
                let lift = self.between(0.10, 0.34) * speed.min(1200.0);
                let leaf = &mut self.leaves[i];
                let k = (near * 13.0 * dt).min(0.6);
                leaf.vx += (pace.0 * 0.85 - leaf.vx) * k;
                leaf.vz += (pace.1.max(0.0) * 0.5 + lift - leaf.vz) * k;
                if leaf.down {
                    leaf.down = false;
                    leaf.spin = pace.0.signum() * 5.0;
                }
            }
        }
        let tops = self.tops();
        for i in 0..self.leaves.len() {
            let mut l = self.leaves[i];
            if l.down {
                continue;
            }
            l.phase += dt * 2.6;
            // 空气阻力大：扬起来很快就慢下来，晃着往下落
            let drag = ease(2.3, dt);
            l.vx += (l.phase.sin() * 46.0 - l.vx) * drag;
            l.vz += (-62.0 - 16.0 * (l.phase * 2.0).cos() - l.vz) * drag;
            l.spin += (l.phase.cos() * 1.5 - l.spin) * ease(1.2, dt);
            l.x += l.vx * dt;
            l.z += l.vz * dt;
            l.angle += l.spin * dt;
            if l.x < 2.0 || l.x > self.width - 2.0 {
                l.x = inside(l.x, 2.0, self.width);
                l.vx = -l.vx * 0.4;
            }
            let top = tops.get((l.x / PILE) as usize).copied().unwrap_or(0);
            if l.vz < 0.0 && l.z <= top as f32 * Self::THICK {
                l.down = true;
                (l.vx, l.vz) = (0.0, 0.0);
            }
            self.leaves[i] = l;
        }
        self.pile(dt);
        self.peek(dt);
    }

    /// 每一堆落了几片
    fn tops(&self) -> Vec<usize> {
        let mut tops = vec![0; (self.width / PILE) as usize + 1];
        for leaf in self.leaves.iter().filter(|l| l.down) {
            if let Some(top) = tops.get_mut((leaf.x / PILE) as usize) {
                *top += 1;
            }
        }
        tops
    }

    /// 地上的叶子一片压一片；堆得太陡就往旁边滑
    fn pile(&mut self, dt: f32) {
        let columns = (self.width / PILE) as usize + 1;
        let mut heaps: Vec<Vec<usize>> = vec![Vec::new(); columns];
        for (i, leaf) in self.leaves.iter().enumerate().filter(|(_, l)| l.down) {
            if let Some(heap) = heaps.get_mut((leaf.x / PILE) as usize) {
                heap.push(i);
            }
        }
        for heap in &mut heaps {
            heap.sort_by(|a, b| {
                let key = |i: &usize| (self.leaves[*i].z, self.leaves[*i].id);
                key(a)
                    .partial_cmp(&key(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for (rank, i) in heap.iter().enumerate() {
                let to = rank as f32 * Self::THICK;
                let leaf = &mut self.leaves[*i];
                leaf.z += (to - leaf.z) * ease(16.0, dt);
            }
        }
        for at in 0..columns {
            let here = heaps[at].len();
            for other in [at.wrapping_sub(1), at + 1] {
                let Some(there) = heaps.get(other).map(Vec::len) else {
                    continue;
                };
                if here > there + 7 {
                    if let Some(i) = heaps[at].last() {
                        let toward = if other > at { 1.0 } else { -1.0 };
                        let leaf = &mut self.leaves[*i];
                        leaf.x = inside(leaf.x + toward * PILE, 1.0, self.width);
                        leaf.angle += toward * 0.5;
                    }
                    break;
                }
            }
        }
    }

    fn peek(&mut self, dt: f32) {
        self.shy = (self.shy - dt).max(0.0);
        let speed = self.pace.0.hypot(self.pace.1);
        if let Some(mut h) = self.hedgehog {
            h.time += dt;
            let scared = self
                .pointer
                .is_some_and(|p| speed > 420.0 && (p.0 - h.x).hypot(p.1 - h.base) < 90.0);
            if h.time > 6.0 || scared {
                h.leaving = true;
            }
            let to = if h.leaving { 0.0 } else { 1.0 };
            h.out += (to - h.out) * ease(if h.leaving { 11.0 } else { 6.0 }, dt);
            if let Some((px, _)) = self.pointer {
                h.right = px > h.x;
            }
            self.hedgehog = (!h.leaving || h.out > 0.03).then_some(h);
            if self.hedgehog.is_none() {
                self.shy = 18.0;
            }
            return;
        }
        let tops = self.tops();
        // 三堆连着都高，才藏得下一只刺猬
        let tall = |i: usize| tops[i - 1].min(tops[i]).min(tops[i + 1]);
        let best = (1..tops.len().saturating_sub(1)).max_by_key(|i| tall(*i));
        match best.filter(|i| tall(*i) >= 11 && self.shy <= 0.0) {
            Some(i) => {
                self.heaped += dt;
                if self.heaped > 1.0 {
                    self.heaped = 0.0;
                    let x = (i as f32 + 0.5) * PILE;
                    self.hedgehog = Some(Hedgehog {
                        x,
                        out: 0.0,
                        right: self.pointer.is_some_and(|p| p.0 > x),
                        base: tops[i] as f32 * Self::THICK,
                        time: 0.0,
                        leaving: false,
                    });
                }
            }
            None => self.heaped = 0.0,
        }
    }

    // ── 空中 ──────────────────────────────────────────

    fn drift(&mut self, dt: f32) {
        let crowd = self.crowd();
        while self.motes.len() < crowd {
            let z = match self.season {
                Season::Summer => self.between(LEVEL + 20.0, self.height * 0.9),
                _ => self.height + 14.0,
            };
            self.float(z);
        }
        let (time, season, night) = (self.time, self.season, self.night);
        let stir = self.pointer.map(|p| (p, self.pace));
        for m in &mut self.motes {
            m.phase += dt;
            let near = 0.7 + f32::from(m.depth) * 0.3;
            let (tx, tz) = match (season, night) {
                (Season::Summer, true) => (
                    (m.phase * 0.7).sin() * 16.0 + (m.phase * 0.31).cos() * 9.0,
                    (m.phase * 0.53).cos() * 12.0,
                ),
                (Season::Summer, false) => (
                    14.0 * near + (m.phase * 0.8).sin() * 9.0,
                    5.0 + (m.phase * 0.6).cos() * 7.0,
                ),
                _ => (
                    (15.0 + (m.phase * 1.3).sin() * 22.0) * near,
                    -(24.0 + (m.phase * 2.1).cos() * 8.0) * near,
                ),
            };
            m.vx += (tx - m.vx) * ease(1.5, dt);
            m.vz += (tz - m.vz) * ease(1.5, dt);
            if let Some(((px, pz), pace)) = stir {
                // 指针带起一点风
                let k = (1.0 - (m.x - px).hypot(m.z - pz) / 70.0).max(0.0);
                m.vx += pace.0.clamp(-900.0, 900.0) * k * dt * 2.4;
                m.vz += pace.1.clamp(-900.0, 900.0) * k * dt * 2.4;
            }
            m.x += m.vx * dt;
            m.z += m.vz * dt;
            m.angle += m.spin * dt;
            m.glow = if night && season == Season::Summer {
                (0.5 + 0.5 * (time * 1.5 + f32::from(m.shape) * 1.7 + m.phase * 0.2).sin()).powi(2)
            } else {
                1.0
            };
        }
        let (w, h) = (self.width, self.height);
        let floor = if season == Season::Summer {
            LEVEL
        } else {
            -8.0
        };
        self.motes
            .retain(|m| m.z > floor && m.z < h + 40.0 && m.x > -40.0 && m.x < w + 40.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn world(season: Season) -> World {
        let mut w = World::new(season, 7);
        w.resize(1000.0, 640.0);
        for _ in 0..60 {
            w.step(FRAME);
        }
        w
    }
    /// 指针从一处走到另一处，用 `seconds` 秒
    fn sweep(w: &mut World, from: (f32, f32), to: (f32, f32), seconds: f32) {
        let frames = (seconds / FRAME) as usize;
        for i in 0..=frames {
            let t = i as f32 / frames as f32;
            w.pointer_to(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            w.step(FRAME);
        }
    }
    fn rest(w: &mut World, seconds: f32) {
        for _ in 0..(seconds / FRAME) as usize {
            w.step(FRAME);
        }
    }

    /// 窗口忽大忽小（最小化时是 0）、指针乱跑、卡顿很久：不能出错，也不能冒出不是数字的坐标
    #[test]
    fn rough_handling_never_breaks_it() {
        for season in [Season::Spring, Season::Summer, Season::Autumn] {
            for seed in 1..=12 {
                let mut w = World::new(season, seed);
                let mut dice = World::new(season, seed * 7919);
                for _ in 0..1500 {
                    if dice.rand() < 0.04 {
                        const SIZES: [f32; 9] =
                            [0.0, 0.4, 3.0, 19.0, 39.0, 41.0, 300.0, 1100.0, 3840.0];
                        let size = |dice: &mut World| SIZES[(dice.rand() * 9.0) as usize];
                        let (width, height) = (size(&mut dice), size(&mut dice));
                        w.resize(width, height);
                        w.night = dice.rand() < 0.5;
                    }
                    let (x, z) = (dice.between(-50.0, 4000.0), dice.between(-50.0, 2200.0));
                    match (dice.rand() * 10.0) as u32 {
                        0 => w.pointer_gone(),
                        1 => w.grab(x, z),
                        2 => w.let_go(),
                        _ => w.pointer_to(x, z),
                    }
                    w.step(if dice.rand() < 0.02 { 30.0 } else { FRAME });
                    w.take_changed();
                }
                let sane = |x: f32| x.is_finite();
                assert!(w.motes.iter().all(|m| sane(m.x) && sane(m.z)));
                assert!(w.leaves.iter().all(|l| sane(l.x) && sane(l.z)));
                assert!(w.floaters.iter().all(|f| sane(f.x) && sane(f.z)));
                assert!(w.butterflies.iter().all(|b| sane(b.x) && sane(b.z)));
            }
        }
    }

    #[test]
    fn the_year_is_divided_by_the_solar_terms() {
        let at = |month, day, region| Season::of(CivilDate::new(2026, month, day), region);
        assert_eq!(at(3, 1, "CN"), Season::Spring);
        assert_eq!(at(5, 1, "CN"), Season::Spring);
        assert_eq!(at(7, 15, "CN"), Season::Summer);
        assert_eq!(at(10, 1, "CN"), Season::Autumn);
        // 立冬以后、小雪以前还没下雪
        assert_eq!(at(11, 12, "CN"), Season::Autumn);
        assert_eq!(at(10, 1, "AU"), Season::Spring);
        assert_eq!(at(1, 10, "AU"), Season::Summer);
        assert_eq!(at(4, 10, "AU"), Season::Autumn);
    }

    #[test]
    fn a_slow_stroke_through_the_grass_grows_a_flower() {
        let mut w = world(Season::Spring);
        let before = w.flowers.len();
        sweep(&mut w, (400.0, 20.0), (560.0, 20.0), 0.8);
        assert!(w.flowers.len() > before);
        assert!(w.blades.iter().any(|b| b.bend.abs() > 1.0));
        // 草自己弹回来
        w.pointer_gone();
        rest(&mut w, 1.5);
        assert!(w.wind(500.0) > 0.0 || w.blades.iter().all(|b| b.bend.abs() < 10.0));
    }

    #[test]
    fn passing_by_leaves_no_trace() {
        let mut w = world(Season::Spring);
        let before = w.flowers.len();
        // 去任务栏、贴着底边甩过去
        sweep(&mut w, (300.0, 500.0), (380.0, 2.0), 0.15);
        sweep(&mut w, (100.0, 10.0), (900.0, 10.0), 0.25);
        assert_eq!(w.flowers.len(), before);
    }

    #[test]
    fn the_butterfly_lands_on_a_pointer_that_waits() {
        let mut w = world(Season::Spring);
        w.pointer_to(500.0, 300.0);
        rest(&mut w, 11.0);
        let b = w.butterflies[0];
        assert!((b.x - 505.0).hypot(b.z - 307.0) < 6.0, "{} {}", b.x, b.z);
        assert!(b.rest.is_some());
        sweep(&mut w, (500.0, 300.0), (640.0, 330.0), 0.2);
        assert!(w.butterflies[0].rest.is_none());
    }

    #[test]
    fn water_waves_and_calms_down() {
        let mut w = world(Season::Summer);
        let flat = |w: &World| w.water.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
        assert!(flat(&w) < 0.5);
        sweep(&mut w, (300.0, 20.0), (600.0, 20.0), 0.4);
        assert!(flat(&w) > 3.0, "{}", flat(&w));
        w.grab(500.0, 20.0);
        w.let_go();
        assert!(!w.drops.is_empty());
        w.pointer_gone();
        rest(&mut w, 9.0);
        assert!(flat(&w) < 1.5 && w.drops.is_empty(), "{}", flat(&w));
        // 再怎么搅也不会失控
        for _ in 0..20 {
            sweep(&mut w, (100.0, 10.0), (900.0, 30.0), 0.1);
            sweep(&mut w, (900.0, 30.0), (100.0, 10.0), 0.1);
        }
        assert!(w.water.iter().all(|v| v.is_finite() && v.abs() <= 30.0));
    }

    #[test]
    fn the_duck_can_be_lifted_and_splashes_back() {
        let mut w = world(Season::Summer);
        let duck = w.floaters[0];
        w.grab(duck.x, duck.z + 8.0);
        assert!(w.holding());
        sweep(&mut w, (duck.x, duck.z + 8.0), (500.0, 300.0), 0.6);
        assert!((w.floaters[0].x - 500.0).abs() < 25.0 && w.floaters[0].z > 240.0);
        w.pointer_to(500.0, 300.0);
        rest(&mut w, 0.3);
        w.let_go();
        w.pointer_gone();
        rest(&mut w, 0.7);
        assert!(!w.drops.is_empty() || w.water.iter().any(|v| v.abs() > 2.0));
        rest(&mut w, 6.0);
        let duck = w.floaters[0];
        assert!((duck.z - w.surface(duck.x)).abs() < 6.0);
    }

    #[test]
    fn leaves_can_be_swept_into_a_heap_and_someone_lives_there() {
        let mut w = world(Season::Autumn);
        let tallest = |w: &World| w.tops().into_iter().max().unwrap_or(0);
        let before = tallest(&w);
        for _ in 0..12 {
            sweep(&mut w, (150.0, 14.0), (500.0, 14.0), 0.9);
            w.pointer_gone();
            sweep(&mut w, (850.0, 14.0), (510.0, 14.0), 0.9);
            w.pointer_gone();
            rest(&mut w, 1.2);
        }
        assert!(tallest(&w) > before, "{before} -> {}", tallest(&w));
        assert!(w.leaves.iter().all(|l| l.x.is_finite() && l.z >= -1.0));
        // 直接堆一座够高的
        for k in 0..60 {
            let leaf = w.leaf(300.0 + (k % 3) as f32 * PILE, 0.0, true);
            w.leaves.push(leaf);
        }
        rest(&mut w, 2.0);
        assert!(w.hedgehog.is_some() || w.shy > 0.0);
        rest(&mut w, 8.0);
        assert!(w.hedgehog.is_none());
    }

    #[test]
    fn narrow_windows_and_long_pauses_are_harmless() {
        for season in [Season::Spring, Season::Summer, Season::Autumn] {
            let mut w = world(season);
            for width in [40.0, 1.0, 1600.0, 300.0] {
                w.resize(width, 200.0);
                w.step(30.0);
                w.pointer_to(width * 0.5, 5.0);
                w.grab(width * 0.5, 5.0);
                w.step(FRAME);
                w.pointer_gone();
            }
            assert!(w.leaves.len() < 400 && w.motes.len() < 60 && w.blades.len() < 600);
        }
    }
}
