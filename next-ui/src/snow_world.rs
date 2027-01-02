// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 主页雪地的物理：飘雪、推雪、滚雪球、堆雪人、雪人倒塌。只计算，不绘制（绘制在 [`crate::snow`]）。
//!
//! 坐标：x 从页面左边向右，z 从窗口底边向上，单位都是 DIP。
//!
//! 手感优先于真实：
//! - 不按键，鼠标在雪里横着拨，攒够了雪就在前面滚成一个球，推过多长就长多大；
//! - 路过的鼠标什么都不会留下：走得快、竖着穿过、只是停在雪里，都不算在拨雪（见 [`World::gather`]）。没攒够就停手，雪自己会平；
//! - 碰到雪球要慢慢推才推得动；刚放下的球，手离开它之前不会被带跑；雪人推不动；
//! - 按住是拖动：按住雪地拖会团一个新的，按住雪球能提起来，连同压在它上面的一起走，所以整个雪人也搬得动；
//! - 提着球靠近另一个的上方，会显示落点，松手就叠好，不用对准。两三个是雪人，第四个会把雪人压垮：先一点点压扁、裂开，
//!   最下面的先碎，上面的跟着掉下来碎掉，塌成一堆碎块再慢慢化进雪里。用力砸过去，被砸中的那个和它上面的会碎；
//! - 点一下雪人，它会跳一跳、挥挥手，换一顶帽子；
//! - 地面被滚走以后会自己恢复，不会玩到没有雪；没人理的小雪球过一会儿就化掉。
//!
//! 不抖动是硬要求，做法是：贴地的球、拿在手里的球都用指数平滑跟随目标，不靠“下落再弹回”的碰撞；叠起来的球直接由
//! 下面的球算出位置；停下来的球不再参与计算。测试里有一只“不太稳的手”反复试玩并统计来回跳动的次数，还有一只只是路过的手。
//!
//! 官网上的雪（`letrecovery-website` 的 `src/lib/snow/world.ts`）是照这里移植的，规则和常数相同，改手感时两边一起改。

/// 一列雪的宽度
pub const STEP: f32 = 3.0;
/// 积雪最高到这里
pub const HIGHEST: f32 = 150.0;
/// 同时最多有这么多雪球、碎雪
pub const MAX_BALLS: usize = 12;
const MAX_BITS: usize = 220;
/// 雪能堆多陡（相邻两列的高度差是列宽的多少倍）、雪面能弯多急
const SLOPE: f32 = 0.6;
const BEND: f32 = 0.10;
/// 鼠标在雪里划出的沟，半径这么大
const SHOVEL: f32 = 13.0;
/// 在雪里横着拨够这么远，前面才团成一个雪球；刚推过别的球时少拨一些
const GATHERS: f32 = 110.0;
const GATHERS_WARM: f32 = 60.0;
/// 掉一次头顶得上这么远；连着掉两次头就是在玩了，不管多快：路过的鼠标不会在雪里来回走
const TURN_BACK: f32 = 45.0;
const TURNS: u8 = 2;
/// 一趟走够这么远再往回才算掉头，两次之间不能隔太久（秒）
const STROKE: f32 = 16.0;
const TURNS_WITHIN: f32 = 0.7;
/// 每秒走得比这慢，每一下都算在拨雪；比后一个快就是路过，一点也不算，停下来以前（秒）也不算
const CALM: f32 = 800.0;
const RUSH: f32 = 1800.0;
const PASSES: f32 = 0.3;
/// 推着球时忽然走这么快，是要去别的地方了：球留在原地
const DASH: f32 = 2600.0;
/// 停手以后（每秒走不到 `STOPS`），攒下的每秒散掉多少
const FORGETS: f32 = 160.0;
const STOPS: f32 = 60.0;
/// 推过雪以后这么久还算在玩（秒）
const WARM_FOR: f32 = 5.0;
/// 碰到一个停着的雪球，要顶着它走这么远、这么久（秒）才推得动；正在玩时一碰就走
const NUDGE: (f32, f32) = (28.0, 0.12);
const NUDGE_WARM: (f32, f32) = (5.0, 0.0);
/// 刚放下的雪球，手离开它这么远以后才推得动
const LEAVES: f32 = 48.0;
/// 手每走 1，球相对手往前多走多少
const CATCHES_UP: f32 = 1.2;
/// 按下以后拖动超过这么远才算拖：从雪地里团一个、把球提起来
const SCOOPS: f32 = 6.0;
const PICKS: f32 = 4.0;
/// 按住雪球不动，这么久以后也提起来（秒）
const HOLD: f32 = 0.22;
/// 点了雪人以后高兴多久（秒）、跳起来的速度
const CHEERS: f32 = 1.5;
const HOP: f32 = 330.0;
/// 有几种打扮
pub const LOOKS: u8 = 5;
/// 刚推出来的、刚按住团出来的雪球
const SPECK: f32 = 5.0;
const SMALLEST: f32 = 9.0;
/// 滚动时碰到别的雪球，其中一个比这小就粘成一个；都比这大时推着走
const STICKS: f32 = 26.0;
/// 比这还小、又没人理的雪球，过一会儿就化掉（秒）
const TINY: f32 = 14.0;
const TINY_STAYS: f32 = 2.5;
/// 推出来以后没拿起来过的，比这小的过更久也会化掉
const SPARE: f32 = 30.0;
const SPARE_STAYS: f32 = 25.0;
/// 每滚过 1 的距离，沾上的雪有多厚：滚过一屏宽，半径从 9 长到 70 左右
const GATHER: f32 = 26.0;
/// 贴地时球心比雪面高出半径的多少倍（其余陷在雪里）
const SEAT: f32 = 0.84;
/// 停着的球旁边又积了雪：先埋住球脚，埋到半径的这么多倍才把球托起来
const BURIED: f32 = 0.22;
/// 上下两个球压在一起的程度
const PACKED: f32 = 0.80;
/// 雪人最多几个球；再多就塌
pub const TALLEST: usize = 3;
/// 上面的球比下面的大这么多倍，也会塌
const TOP_HEAVY: f32 = 1.7;
/// 松手时比这还快就是扔，不帮着对准
const TOSSED: f32 = 700.0;
/// 压垮：放稳以后先撑住一会儿，再用这么久慢慢压扁（秒）
const HOLDS: f32 = 0.25;
const CRUSH: f32 = 0.55;
/// 压到头时，最下面的球扁了多少；往上每层少一些
const FLATTEN: [f32; 4] = [0.40, 0.24, 0.12, 0.04];
/// 碎块在地上停多久，然后用多久沉进雪里（秒）
const LUMP_STAYS: f32 = 3.2;
const LUMP_SINKS: f32 = 1.6;
const MAX_LUMPS: usize = 90;
/// 撞得比这还快，雪人会被砸坏；整个雪人摔下来要更快才会碎
const SMASH: f32 = 900.0;
const DROPPED: f32 = 1250.0;
const GRAVITY: f32 = 1700.0;
const FASTEST: f32 = 1300.0;
/// 没人碰的话，下这么久（秒）就停；一动鼠标又接着下
const FALLS_FOR: f32 = 240.0;
/// 雪人倒塌后，胡萝卜和树枝在地上留多久（秒）
const RELIC_STAYS: f32 = 8.0;

/// 牵着球的那段“绳子”有多长
const ROPE: f32 = 1.8;
/// 拨雪时跟着鼠标走的那只“手”也牵着一段：停在雪里抖几个像素不算在拨
const SLACK: f32 = 3.0;

/// 指数平滑：每秒接近目标的快慢是 `rate`，与帧率无关
fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

#[derive(Clone, Copy, Debug)]
pub struct Flake {
    pub x: f32,
    pub z: f32,
    /// 远近：0 远、1 中、2 近。近的大、快、清楚
    pub depth: u8,
    pub size: f32,
    /// 用第几种形状
    pub shape: u8,
    speed: f32,
    drift: f32,
    phase: f32,
}

/// 飞溅的碎雪
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub x: f32,
    pub z: f32,
    vx: f32,
    vz: f32,
    pub size: f32,
}

/// 雪球碎成的块：掉到地上就不动了，过一会儿沉进雪里
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub x: f32,
    pub z: f32,
    vx: f32,
    vz: f32,
    pub size: f32,
    /// 用第几种形状
    pub shape: u8,
    /// 落地多久了（秒）；None = 还在往下掉
    rest: Option<f32>,
}

/// 碎掉的雪慢慢堆出来的小丘：x、还要加多少雪、摊多宽
#[derive(Clone, Copy, Debug)]
struct Heap {
    x: f32,
    snow: f32,
    reach: f32,
}

/// 鼠标正推着的雪球
#[derive(Clone, Copy, Debug)]
struct Push {
    ball: u32,
    /// 球心在鼠标右边多远（左边为负）。手往哪边走，它就慢慢变到哪边的前面去
    lead: f32,
}

type Point = (f32, f32);

/// 鼠标最近 0.05 秒左右走得多快、往哪边走。报位置的时刻和出帧的时刻对不齐，手也会抖，所以不看单独一帧
#[derive(Clone, Copy, Debug, Default)]
struct Pace {
    length: f32,
    time: f32,
    /// 横着走了多远（来回都算）、净升降了多少（手上下抖会抵消）
    across: f32,
    rise: f32,
}
impl Pace {
    fn add(&mut self, path: &[(Point, Point)], dt: f32) {
        let keep = (-dt / 0.05).exp();
        for v in [
            &mut self.length,
            &mut self.time,
            &mut self.across,
            &mut self.rise,
        ] {
            *v *= keep;
        }
        self.time += dt;
        for (a, b) in path {
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            self.length += dx.hypot(dz);
            self.across += dx.abs();
            self.rise += dz;
        }
    }
    fn speed(&self) -> f32 {
        self.length / self.time.max(0.001)
    }
    /// 有多横（0–1）：拨雪是横着走的；斜着穿过去的不算，越斜算得越少
    fn level(&self) -> f32 {
        let slope = self.rise.abs() / self.across.max(1.0);
        1.0 - ((slope - 0.20) / 0.25).clamp(0.0, 1.0)
    }
}

/// 还没推着球时，在雪里拨了多少。攒不够就散掉，路过的鼠标不会留下雪球
#[derive(Clone, Copy, Debug, Default)]
struct Scrape {
    amount: f32,
    /// 这一趟往哪边、走了多远
    side: f32,
    stroke: f32,
    /// 连着掉了几次头、上一次过去多久了
    turns: u8,
    since: f32,
    /// 正顶着哪个雪球、顶了多远、多久了
    nudge: Option<(u32, f32, f32)>,
}

/// 按下了，还不知道是点一下还是要拖
#[derive(Clone, Copy, Debug)]
enum Press {
    Snow(Point),
    /// 雪球、按下的位置、按了多久
    Ball(u32, Point, f32),
}

/// 松手就会叠上去的位置
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    onto: u32,
    pub x: f32,
    pub z: f32,
    pub r: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// 在空中
    Falling,
    /// 在地上（滚动或停着）
    Ground,
    /// 压在另一个球上；`f32` 是左右偏多少
    On(u32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    vx: f32,
    vz: f32,
    pub r: f32,
    pub angle: f32,
    state: State,
    /// 成为雪人多久了（秒）；不是雪人时为 None
    pub alive: Option<f32>,
    /// 在雪人里从下往上第几个，雪人一共几个
    pub place: (u8, u8),
    /// 正在被压垮：从放稳算起过了多少秒
    crush: Option<f32>,
    /// 扁了多少（0 = 圆的），画的时候用
    pub squash: f32,
    /// 裂了：掉到地上就碎
    pub cracked: bool,
    /// 停下来多久了（秒）
    idle: f32,
    /// 做雪人的头时怎么打扮（`0..LOOKS`）
    pub look: u8,
    /// 被点了一下，还要高兴多久（秒）
    pub cheer: f32,
    /// 拿起来过
    handled: bool,
    /// 刚放下，手还没离开它
    shy: bool,
    /// 松手时对准了哪个球：从高处放下也不会把它砸坏
    aimed: Option<u32>,
    /// 刚团出来，还要长大多少（半径的平方）
    swell: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelicKind {
    Carrot,
    Stick,
    Coal,
}

/// 雪人倒塌后掉在地上的东西
#[derive(Clone, Copy, Debug)]
pub struct Relic {
    pub kind: RelicKind,
    pub x: f32,
    pub z: f32,
    vx: f32,
    vz: f32,
    pub angle: f32,
    spin: f32,
    pub size: f32,
    age: f32,
}
impl Relic {
    /// 最后一秒淡出
    pub fn opacity(&self) -> f32 {
        (RELIC_STAYS - self.age).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug)]
struct Held {
    ball: u32,
    /// 按下的位置与球心的偏差
    dx: f32,
    dz: f32,
    /// 球要去的地方：像用一小段绳子牵着，手抖一两个像素传不过来
    aim: (f32, f32),
}

pub struct World {
    pub width: f32,
    /// 看得见的高度（窗口底边到页面上沿）
    pub height: f32,
    ground: Vec<f32>,
    /// 这个季节地上平均该有多厚
    depth: f32,
    changed: Option<(usize, usize)>,
    pub flakes: Vec<Flake>,
    pub bits: Vec<Bit>,
    pub lumps: Vec<Lump>,
    heaps: Vec<Heap>,
    pub balls: Vec<Ball>,
    pub relics: Vec<Relic>,
    pointer: Option<(f32, f32)>,
    /// 上一帧以来鼠标经过的位置，和处理到了哪里：要知道走得多快，所以攒到下一帧一起算
    trail: Vec<Point>,
    at: Option<Point>,
    pace: Pace,
    press: Option<Press>,
    held: Option<Held>,
    landing: Option<Landing>,
    push: Option<Push>,
    scrape: Scrape,
    /// 刚甩过去，还算路过的时间（秒）
    passing: f32,
    /// 还算在玩的时间（秒）
    warm: f32,
    /// 雪人的眼睛看着哪里，和有多专心（0–1）
    gaze: (f32, f32, f32),
    next_id: u32,
    rng: u32,
    time: f32,
    /// 距离上一次有人动鼠标、上一次有人动雪多久
    idle: f32,
    rested: f32,
    /// 雪面恢复每隔一小段时间算一次，不用每帧重画
    mend: f32,
    moving: bool,
    mending: bool,
    /// 系统关掉了动画：不下雪，其余照常
    pub still: bool,
}

impl World {
    /// `season`：积雪的程度（0–1）
    pub fn new(season: f32, seed: u32) -> World {
        World {
            width: 0.0,
            height: 0.0,
            ground: Vec::new(),
            depth: 0.0,
            changed: None,
            flakes: Vec::new(),
            bits: Vec::new(),
            lumps: Vec::new(),
            heaps: Vec::new(),
            balls: Vec::new(),
            relics: Vec::new(),
            pointer: None,
            trail: Vec::new(),
            at: None,
            pace: Pace::default(),
            press: None,
            held: None,
            landing: None,
            push: None,
            scrape: Scrape::default(),
            passing: 0.0,
            warm: 0.0,
            gaze: (0.0, 0.0, 0.0),
            next_id: 1,
            rng: seed | 1,
            time: 0.0,
            idle: 0.0,
            rested: 100.0,
            mend: 0.0,
            moving: false,
            mending: false,
            still: false,
        }
        .with_season(season)
    }
    fn with_season(mut self, season: f32) -> World {
        self.set_season(season);
        self
    }
    pub fn set_season(&mut self, season: f32) {
        self.depth = 22.0 + 20.0 * season.clamp(0.0, 1.0);
    }
    /// 雪球最大能滚到多大：大约占窗口高度的三分之一
    pub fn largest(&self) -> f32 {
        (self.height * 0.17).clamp(60.0, 125.0)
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

    /// 没人动过时雪面的高度：几道平缓的起伏
    fn natural(&self, x: f32) -> f32 {
        let wave = 1.0
            + 0.24 * (x * 0.0090 + 1.7).sin()
            + 0.12 * (x * 0.0215 + 0.4).sin()
            + 0.04 * (x * 0.0530 + 2.9).sin();
        self.depth * wave
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.height = height.max(1.0);
        let columns = (width / STEP).ceil().max(2.0) as usize + 1;
        let first = self.ground.is_empty();
        if columns != self.ground.len() {
            let from = self.ground.len().min(columns);
            self.ground.truncate(columns);
            for i in from..columns {
                self.ground.push(self.natural(i as f32 * STEP));
            }
            self.touch(0, columns - 1);
        }
        let narrower = width < self.width - 0.5;
        self.width = width;
        if narrower {
            self.move_in();
        }
        if first && width > 260.0 {
            self.welcome();
        }
    }
    /// 窗口变窄了：右边的球整个挪进来，雪人连手臂也要看得见。叠在上面的跟着下面的走，雪人不会散
    fn move_in(&mut self) {
        let width = self.width.max(1.0);
        for i in 0..self.balls.len() {
            let b = self.balls[i];
            if matches!(b.state, State::On(..)) {
                continue;
            }
            let reach = if b.alive.is_some() { 1.9 } else { 1.0 };
            let edge = (b.r * reach).min(width * 0.5);
            let x = b.x.min(width - edge).max(0.0);
            if x < b.x {
                self.balls[i].x = x;
                if b.state == State::Ground {
                    self.balls[i].z = self.support(x, b.r) + b.r * SEAT;
                }
            }
        }
        self.settle_towers();
    }
    /// 一打开就有一个小雪人站在右边，先挥挥手：看见它就知道这里能玩
    fn welcome(&mut self) {
        let x = self.width * 0.86;
        let base = self.put(x, 27.0);
        let head = self.put(x, 18.5);
        for b in &mut self.balls {
            if b.id == head {
                b.state = State::On(base, 1.5);
                b.look = 1;
            }
        }
        self.settle_towers();
        self.count_towers();
        for b in &mut self.balls {
            b.alive = Some(10.0);
            b.cheer = CHEERS;
        }
    }
    /// 在 x 处放一个停着的球
    fn put(&mut self, x: f32, r: f32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let look = (self.rand() * f32::from(LOOKS)) as u8 % LOOKS;
        let z = self.support(x, r) + r * SEAT;
        self.balls.push(Ball {
            id,
            x,
            z,
            vx: 0.0,
            vz: 0.0,
            r,
            angle: 0.0,
            state: State::Ground,
            alive: None,
            place: (0, 1),
            crush: None,
            squash: 0.0,
            cracked: false,
            idle: 0.0,
            look,
            cheer: 0.0,
            handled: false,
            shy: false,
            aimed: None,
            swell: 0.0,
        });
        id
    }

    // ── 雪面 ──────────────────────────────────────────

    pub fn columns(&self) -> usize {
        self.ground.len()
    }
    pub fn column(&self, i: usize) -> f32 {
        self.ground[i.min(self.ground.len() - 1)]
    }
    /// x 处雪面的高度
    pub fn surface(&self, x: f32) -> f32 {
        sample(&self.ground, x)
    }
    /// 半径 r 的球在 x 处压着的雪面：取球底下一段的平均，单独一列的起伏传不到球上
    fn support(&self, x: f32, r: f32) -> f32 {
        let (a, b) = self.span(x, r * 0.7);
        self.ground[a..=b].iter().sum::<f32>() / (b - a + 1) as f32
    }
    fn touch(&mut self, from: usize, to: usize) {
        let last = self.ground.len().saturating_sub(1);
        let (a, b) = (from.min(last), to.min(last));
        self.changed = Some(match self.changed {
            Some((x, y)) => (x.min(a), y.max(b)),
            None => (a, b),
        });
    }
    /// 取走要重画的列（含两端）
    pub fn take_changed(&mut self) -> Option<(usize, usize)> {
        self.changed.take()
    }
    fn span(&self, x: f32, reach: f32) -> (usize, usize) {
        let last = self.ground.len().saturating_sub(1);
        let index = |v: f32| ((v / STEP).round().max(0.0) as usize).min(last);
        (index(x - reach), index(x + reach))
    }
    /// 在 x 附近堆上 `snow` 这么多雪（面积），摊开到左右各 `reach`
    fn pile(&mut self, x: f32, snow: f32, reach: f32) {
        if snow <= 0.0 || self.ground.is_empty() {
            return;
        }
        let x = x.clamp(0.0, self.width);
        let (a, b) = self.span(x, reach);
        let weight = |i: usize| {
            let d = (i as f32 * STEP - x) / (reach + STEP);
            (1.0 - d * d).max(0.0).powi(2)
        };
        let total: f32 = (a..=b).map(weight).sum();
        if total <= 0.0 {
            return;
        }
        for i in a..=b {
            let h = self.ground[i] + snow / STEP * weight(i) / total;
            self.ground[i] = h.min(HIGHEST);
        }
        self.touch(a, b);
        self.rested = 0.0;
    }
    /// 雪太陡就往下滑、弯得太急就抹圆。只在有人动过之后的一小会儿算，次数与经过的时间成正比
    fn slump(&mut self, dt: f32) {
        if self.rested > 1.6 {
            return;
        }
        // 越往后越不计较，很快就停稳
        let slack = 1.05 + self.rested * 0.8;
        let limit = SLOPE * STEP;
        let pairs = self.ground.len().saturating_sub(1);
        let rounds = (dt / 0.003).ceil().clamp(1.0, 14.0) as usize;
        let (mut from, mut to) = (usize::MAX, 0);
        for round in 0..rounds {
            for k in 0..pairs {
                let i = if round % 2 == 0 { k } else { pairs - 1 - k };
                let d = self.ground[i] - self.ground[i + 1];
                if d.abs() > limit * slack {
                    let slide = (d.abs() - limit) * 0.45 * d.signum();
                    self.ground[i] -= slide;
                    self.ground[i + 1] += slide;
                    (from, to) = (from.min(i), to.max(i + 1));
                }
            }
            for i in 1..pairs {
                let bend = self.ground[i - 1] - 2.0 * self.ground[i] + self.ground[i + 1];
                if bend.abs() > BEND * slack {
                    let fill = (bend.abs() - BEND) * 0.25 * bend.signum();
                    self.ground[i] = (self.ground[i] + fill).max(0.0);
                    self.ground[i - 1] = (self.ground[i - 1] - fill * 0.5).max(0.0);
                    self.ground[i + 1] = (self.ground[i + 1] - fill * 0.5).max(0.0);
                    (from, to) = (from.min(i - 1), to.max(i + 1));
                }
            }
        }
        if from <= to {
            for h in &mut self.ground[from..=to] {
                *h = h.min(HIGHEST);
            }
            self.touch(from, to);
        }
    }
    /// 新雪补上坑、高出来的慢慢沉下去：过一会儿雪地就恢复原样
    fn mend(&mut self, dt: f32) {
        self.mend += dt;
        if self.mend < 0.05 {
            return;
        }
        let dt = std::mem::take(&mut self.mend);
        self.mending = false;
        let fills = self.rested > 0.8;
        let sinks = self.rested > 3.0;
        for i in 0..self.ground.len() {
            let lack = self.natural(i as f32 * STEP) - self.ground[i];
            if lack.abs() < 0.15 {
                continue;
            }
            self.mending = true;
            let change = if lack > 0.0 && fills {
                (lack * ease(0.45, dt)).max(1.5 * dt).min(lack)
            } else if lack < 0.0 && sinks {
                (lack * ease(0.16, dt)).min(-1.2 * dt).max(lack)
            } else {
                continue;
            };
            self.ground[i] += change;
            self.touch(i, i);
        }
    }

    // ── 鼠标 ──────────────────────────────────────────

    /// 鼠标下的雪球（上面的优先）
    pub fn ball_at(&self, x: f32, z: f32) -> Option<u32> {
        let hit = |b: &&Ball| (b.x - x).powi(2) + (b.z - z).powi(2) <= (b.r + 3.0).powi(2);
        let top = |b: &&Ball| (b.z * 16.0) as i32;
        self.balls.iter().filter(hit).max_by_key(top).map(|b| b.id)
    }
    /// 鼠标是不是在雪里。滚走了雪的地方很快会补上，按没人动过时的高度算
    fn in_snow(&self, x: f32, z: f32) -> bool {
        z <= self.surface(x).max(self.natural(x)) + 2.0
    }
    /// 这里按下可以玩雪（触屏据此决定是玩雪还是滚动页面）
    pub fn playable(&self, x: f32, z: f32) -> bool {
        self.ball_at(x, z).is_some() || self.in_snow(x, z)
    }
    /// 有雪人正在被压垮
    pub fn crushing(&self) -> bool {
        self.balls.iter().any(|b| b.crush.is_some())
    }
    /// 按着雪球，或者正提着
    pub fn holding(&self) -> bool {
        self.held.is_some() || matches!(self.press, Some(Press::Ball(..)))
    }
    /// 现在松手，提着的球会叠在哪里
    pub fn landing(&self) -> Option<Landing> {
        self.landing
    }

    pub fn pointer_to(&mut self, x: f32, z: f32) {
        self.idle = 0.0;
        self.pointer = Some((x, z));
        if self.held.is_some() {
            return;
        }
        match self.press {
            Some(Press::Snow((px, pz))) => {
                // 往下拖是要拖别的东西，不是团雪球
                if (x - px).abs() > SCOOPS || z - pz > SCOOPS {
                    self.press = None;
                    self.scoop(px);
                }
            }
            Some(Press::Ball(id, from, _)) => {
                if (x - from.0).hypot(z - from.1) > PICKS {
                    self.pick(id, from);
                }
            }
            // 太久没出帧（窗口被挡住）时只留最近的
            None if self.trail.len() < 512 => self.trail.push((x, z)),
            None => {}
        }
    }
    pub fn pointer_gone(&mut self) {
        self.pointer = None;
        self.press = None;
        self.stop_pushing();
        self.let_go();
        self.trail.clear();
        self.at = None;
        self.pace = Pace::default();
        self.scrape = Scrape::default();
        for b in &mut self.balls {
            b.shy = false;
        }
    }
    /// 按下：可能是点一下雪球，可能是要提起来，也可能是要从地上团一个
    pub fn grab(&mut self, x: f32, z: f32) {
        self.idle = 0.0;
        // 正推着一个球、而且就在手边时按下，抓住的就是它
        let pushed = self.push.and_then(|p| self.ball(p.ball).copied());
        let pushed = pushed.filter(|b| (b.x - x).abs() < Self::reach(b.r) * 1.4 + 8.0);
        self.stop_pushing();
        self.pointer = Some((x, z));
        self.trail.clear();
        self.at = self.pointer;
        self.scrape = Scrape::default();
        self.press = if let Some(id) = self.ball_at(x, z).or(pushed.map(|b| b.id)) {
            Some(Press::Ball(id, (x, z), 0.0))
        } else if self.in_snow(x, z) {
            Some(Press::Snow((x, z)))
        } else {
            None
        };
    }
    /// 把球提起来，压在它上面的一起走。`from`：按下的位置
    fn pick(&mut self, id: u32, from: (f32, f32)) {
        self.press = None;
        self.warm = 0.0;
        for other in self.tower(id) {
            if let Some(b) = self.find(other) {
                b.crush = None;
            }
        }
        let Some(b) = self.find(id) else { return };
        (b.state, b.vx, b.vz, b.handled) = (State::Falling, 0.0, 0.0, true);
        b.aimed = None;
        self.held = Some(Held {
            ball: id,
            dx: b.x - from.0,
            dz: b.z - from.1,
            aim: from,
        });
        self.count_towers();
    }
    pub fn let_go(&mut self) {
        if let Some(Press::Ball(id, ..)) = self.press.take() {
            self.poke(id);
        }
        let landing = self.landing.take();
        let Some(h) = self.held.take() else { return };
        self.moving = true;
        // 松开的地方在球旁边：接着走不算在推它
        (self.at, self.scrape) = (self.pointer, Scrape::default());
        if let Some(b) = self.find(h.ball) {
            b.shy = true;
            b.state = State::Falling;
            b.vx = b.vx.clamp(-FASTEST, FASTEST);
            b.vz = b.vz.clamp(-FASTEST, FASTEST * 0.7);
            if let Some(spot) = landing.filter(|_| b.vx.hypot(b.vz) < TOSSED) {
                let drop = b.z - spot.z;
                if drop < 24.0 {
                    (b.state, b.vx) = (State::On(spot.onto, 0.0), 0.0);
                } else {
                    // 照样落下去，只是替他对准了
                    b.vx = (spot.x - b.x) / (2.0 * drop / GRAVITY).sqrt();
                    b.aimed = Some(spot.onto);
                }
                b.vz = 0.0;
            }
        }
        self.count_towers();
    }
    /// 点了一下：雪人跳一跳、挥挥手，换一顶帽子；单独的雪球只跳一下
    fn poke(&mut self, id: u32) {
        let bottom = self.bottom_of(id);
        let tower = self.tower(bottom);
        self.moving = true;
        if tower.len() > 1 {
            if let Some(b) = self.find(tower[tower.len() - 1]) {
                b.look = (b.look + 1) % LOOKS;
            }
            for id in &tower {
                if let Some(b) = self.find(*id) {
                    b.cheer = CHEERS;
                }
            }
        }
        let hop = if self.still { 0.0 } else { HOP };
        if let Some(b) = self
            .find(bottom)
            .filter(|b| b.state == State::Ground && b.crush.is_none() && hop > 0.0)
        {
            (b.state, b.vx, b.vz, b.shy) = (State::Falling, 0.0, hop, true);
        }
    }
    fn release(&mut self, id: u32) {
        if let Some(b) = self.find(id) {
            (b.state, b.crush, b.vx, b.vz) = (State::Falling, None, 0.0, 0.0);
        }
        self.moving = true;
    }
    /// 从 x 处的地上团出一个小雪球并拿在手里
    fn scoop(&mut self, x: f32) {
        self.warm = 0.0;
        let Some(ball) = self.fresh_ball(x, SMALLEST) else {
            return;
        };
        if let Some(b) = self.find(ball) {
            b.handled = true;
        }
        self.held = Some(Held {
            ball,
            dx: 0.0,
            dz: 0.0,
            aim: self.pointer.unwrap_or((x, 0.0)),
        });
    }
    /// 新团一个球；太多时最小的、没人理的那个先化掉
    fn fresh_ball(&mut self, x: f32, r: f32) -> Option<u32> {
        if self.balls.len() >= MAX_BALLS {
            let loose = |b: &&Ball| b.state == State::Ground && b.alive.is_none();
            let size = |b: &&Ball| (b.r * 100.0) as i32;
            let id = self.balls.iter().filter(loose).min_by_key(size)?.id;
            self.balls.retain(|b| b.id != id);
        }
        Some(self.put(x, r))
    }

    /// 处理上一帧以来鼠标走过的路。`dt`：真的过了多少秒
    fn follow(&mut self, dt: f32) {
        self.warm = (self.warm - dt).max(0.0);
        if let Some(Press::Ball(id, from, time)) = &mut self.press {
            *time += dt;
            if *time > HOLD {
                let (id, from) = (*id, *from);
                self.pick(id, from);
            }
        }
        if dt <= 0.0 {
            // 刚醒来的第一帧：不知道走了多快，留到下一帧
            return;
        }
        let mut trail = std::mem::take(&mut self.trail);
        if self.held.is_some() || self.press.is_some() {
            return;
        }
        if dt > 0.25 {
            // 很久没出帧，中间走了什么路不知道
            self.at = trail.pop().or(self.at);
            self.pace = Pace::default();
            return;
        }
        let mut path: Vec<(Point, Point)> = Vec::with_capacity(trail.len());
        for (x, z) in trail {
            let (hx, hz) = *self.at.get_or_insert((x, z));
            let far = (x - hx).hypot(z - hz);
            if far > SLACK {
                let pull = 1.0 - SLACK / far;
                let to = (hx + (x - hx) * pull, hz + (z - hz) * pull);
                path.push(((hx, hz), to));
                self.at = Some(to);
            }
        }
        let length: f32 = path.iter().map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1)).sum();
        self.pace.add(&path, dt);
        let speed = self.pace.speed().max(length / dt * 0.6);
        self.passing = (self.passing - dt).max(0.0);
        if speed > RUSH {
            (self.passing, self.scrape.amount) = (PASSES, 0.0);
        }
        let calm = if self.passing > 0.0 {
            0.0
        } else {
            (1.0 - (speed - CALM) / (RUSH - CALM)).clamp(0.0, 1.0) * self.pace.level()
        };
        if speed > DASH {
            self.stop_pushing();
        }
        self.scrape.since += dt;
        if self.scrape.since > TURNS_WITHIN {
            self.scrape.turns = 0;
        }
        if let Some((_, _, time)) = &mut self.scrape.nudge {
            *time += dt;
        }
        let inside = self.at.is_some_and(|(x, z)| self.in_snow(x, z));
        if !inside {
            // 出来过，掉头就重新数
            self.scrape = Scrape {
                amount: self.scrape.amount,
                ..Scrape::default()
            };
        }
        if !inside || speed < STOPS {
            // 离开了，或者停在雪里不动：攒下的慢慢散掉
            self.scrape.amount = (self.scrape.amount - FORGETS * dt).max(0.0);
        }
        for (a, b) in path {
            self.sweep(a, b, calm);
        }
        if let Some((x, z)) = self.at {
            for b in self.balls.iter_mut().filter(|b| b.shy) {
                b.shy = (b.x - x).hypot(b.z - z) < b.r + LEAVES;
            }
        }
    }
    /// 鼠标从 a 划到 b：带动飘着的雪花，在雪里就拨雪、推球
    fn sweep(&mut self, a: (f32, f32), b: (f32, f32), calm: f32) {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dz);
        if !(0.01..=2500.0).contains(&length) || self.ground.is_empty() {
            return;
        }
        for f in &mut self.flakes {
            let near = 1.0 - (f.x - b.0).hypot(f.z - b.1) / 80.0;
            if near > 0.0 {
                f.x += dx.clamp(-40.0, 40.0) * 0.25 * near;
                f.z += dz.clamp(-40.0, 40.0) * 0.18 * near;
            }
        }
        let steps = (length / 3.0).ceil().min(500.0) as usize;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let at = (a.0 + dx * t, a.1 + dz * t);
            self.furrow(at);
            self.gather(at, dx / steps as f32, calm);
        }
    }
    /// 鼠标划过的地方压出一道浅沟，地面总留一层。拨得越多沟越深，路过的几乎看不出来
    fn furrow(&mut self, at: (f32, f32)) {
        let depth = if self.push.is_some() {
            1.0
        } else {
            (self.scrape.amount / GATHERS).min(1.0)
        };
        if depth < 0.05 || at.1 - SHOVEL >= self.surface(at.0) || self.ball_at(at.0, at.1).is_some()
        {
            return;
        }
        let (a, b) = self.span(at.0, SHOVEL);
        for i in a..=b {
            let d = i as f32 * STEP - at.0;
            let floor = self.natural(i as f32 * STEP) * (1.0 - 0.5 * depth);
            let low = (at.1 - (SHOVEL * SHOVEL - d * d).max(0.0).sqrt()).max(floor);
            self.ground[i] = self.ground[i].min(low);
        }
        self.touch(a, b);
        self.rested = 0.0;
    }
    /// 单独待在地上、能推的球
    fn loose(&self, id: u32) -> Option<&Ball> {
        self.ball(id)
            .filter(|b| b.state == State::Ground && b.alive.is_none())
    }
    /// 推着多大的球，鼠标就该在球心后面多远
    fn reach(r: f32) -> f32 {
        r * 0.74 + 5.0
    }
    /// 鼠标在雪里横着走了 `dx`：推着球走；没推着就攒雪，或者顶一顶身边的球。
    ///
    /// `calm`（0–1）：这一下有多像在拨雪。路过的鼠标走得快、斜着穿过去、不会来回走，攒不够 [`GATHERS`] 就离开了
    fn gather(&mut self, at: (f32, f32), dx: f32, calm: f32) {
        if let Some(push) = self.push {
            let snow = self.surface(at.0).max(self.natural(at.0));
            // 推着的时候手抬高一些也算，不会一颠一颠地断掉
            match self.loose(push.ball).map(|b| b.r) {
                Some(r) if at.1 <= snow + 26.0 + r * 0.6 => {
                    self.warm = WARM_FOR;
                    if dx != 0.0 {
                        // 掉头时球从手边滚过去，走到另一边的前面：手走多少它多走一点，不会一下跳过去
                        let step = dx.abs() * CATCHES_UP;
                        let goal = dx.signum() * Self::reach(r);
                        let lead = push.lead + (goal - push.lead).clamp(-step, step);
                        self.push = Some(Push { lead, ..push });
                    }
                }
                _ => self.stop_pushing(),
            }
            return;
        }
        if dx == 0.0 || !self.in_snow(at.0, at.1) {
            return;
        }
        let ahead = dx.signum();
        if ahead != self.scrape.side {
            if self.scrape.stroke >= STROKE {
                (self.scrape.turns, self.scrape.since) = (self.scrape.turns + 1, 0.0);
                if calm > 0.0 {
                    self.scrape.amount += TURN_BACK;
                }
            }
            (self.scrape.side, self.scrape.stroke) = (ahead, 0.0);
        }
        self.scrape.stroke += dx.abs();
        let eager = self.scrape.turns >= TURNS;
        let calm = if eager { 1.0 } else { calm };
        if calm <= 0.0 {
            return;
        }
        let walked = dx.abs() * calm;
        let warm = eager || self.warm > 0.0;
        if let Some(ball) = self.beside(at, dx) {
            let (done, time) = match self.scrape.nudge {
                Some((id, done, time)) if id == ball.id => (done + walked, time),
                _ => (walked, 0.0),
            };
            self.scrape.nudge = Some((ball.id, done, time));
            let need = if warm { NUDGE_WARM } else { NUDGE };
            if done >= need.0 && time >= need.1 {
                self.start_pushing(ball.id, ball.x - at.0);
            }
            return;
        }
        self.scrape.nudge = None;
        self.scrape.amount += walked;
        if self.scrape.amount < if warm { GATHERS_WARM } else { GATHERS } {
            return;
        }
        let spot = at.0 + ahead * Self::reach(SPECK);
        // 已经有东西挡着（比如推到了雪人跟前）时不团
        let blocks = |b: &Ball| (b.x - spot).abs() < b.r * 0.9 + SPECK && b.z - b.r < at.1 + SHOVEL;
        if self.balls.iter().any(blocks) {
            return;
        }
        let gathered = self.scrape.amount;
        if let Some(id) = self.fresh_ball(spot, SPECK) {
            // 攒下的雪一下子团起来
            if let Some(b) = self.find(id) {
                b.swell = GATHER * gathered / std::f32::consts::PI * 0.6;
            }
            self.puff(spot, self.surface(spot), SPECK, 520.0);
            self.start_pushing(id, spot - at.0);
        }
    }
    /// 手正往它那边走、已经挨着的球
    fn beside(&self, at: (f32, f32), dx: f32) -> Option<Ball> {
        let near = |b: &&Ball| {
            let d = b.x - at.0;
            let close = d.abs() < Self::reach(b.r) + 10.0;
            close && (d * dx > 0.0 || d.abs() < b.r * 0.5) && !b.shy
        };
        let gap = |b: &&Ball| ((b.x - at.0).abs() * 100.0) as i32;
        let loose = self.balls.iter().filter(|b| self.loose(b.id).is_some());
        loose.filter(near).min_by_key(gap).copied()
    }
    fn start_pushing(&mut self, ball: u32, lead: f32) {
        self.push = Some(Push { ball, lead });
        self.scrape = Scrape::default();
        self.warm = WARM_FOR;
    }
    /// 不推了：球顺势再滚一点
    fn stop_pushing(&mut self) {
        if let Some(push) = self.push.take() {
            if let Some(b) = self.find(push.ball) {
                b.vx = (b.vx * 0.7).clamp(-500.0, 500.0);
            }
            self.moving = true;
        }
    }

    // ── 雪球 ──────────────────────────────────────────

    fn ball(&self, id: u32) -> Option<&Ball> {
        self.balls.iter().find(|b| b.id == id)
    }
    fn find(&mut self, id: u32) -> Option<&mut Ball> {
        self.balls.iter_mut().find(|b| b.id == id)
    }
    fn above(&self, id: u32) -> Option<u32> {
        let on = |b: &&Ball| matches!(b.state, State::On(under, _) if under == id);
        self.balls.iter().find(on).map(|b| b.id)
    }
    /// 从 `bottom` 起往上数一整摞
    fn tower(&self, bottom: u32) -> Vec<u32> {
        let mut list = vec![bottom];
        while let Some(next) = self.above(list[list.len() - 1]) {
            if list.contains(&next) {
                break;
            }
            list.push(next);
        }
        list
    }
    fn bottom_of(&self, id: u32) -> u32 {
        let mut at = id;
        for _ in 0..MAX_BALLS {
            match self.ball(at).map(|b| b.state) {
                Some(State::On(below, _)) => at = below,
                _ => break,
            }
        }
        at
    }
    /// 重新数一遍哪些球叠成了雪人，哪些该塌
    fn count_towers(&mut self) {
        let held = self.held.map(|h| h.ball);
        let bottoms: Vec<u32> = self
            .balls
            .iter()
            .filter(|b| !matches!(b.state, State::On(..)))
            .map(|b| b.id)
            .collect();
        for bottom in bottoms {
            let tower = self.tower(bottom);
            let whole = tower.len() >= 2;
            let r = |id: u32| self.ball(id).map_or(0.0, |b| b.r);
            let top_heavy = tower.windows(2).any(|p| r(p[1]) > r(p[0]) * TOP_HEAVY);
            // 提在手里的先不算账，放稳了再说
            let falls = whole && Some(bottom) != held && (tower.len() > TALLEST || top_heavy);
            for (i, id) in tower.iter().enumerate() {
                if let Some(b) = self.find(*id) {
                    b.place = (i as u8, tower.len() as u8);
                    b.alive = whole.then(|| b.alive.unwrap_or(0.0));
                    b.crush = falls.then(|| b.crush.unwrap_or(-HOLDS));
                }
            }
        }
    }
    /// 叠着的球直接放到该在的位置
    fn settle_towers(&mut self) {
        for i in 0..self.balls.len() {
            let b = self.balls[i];
            if let State::On(below, lean) = b.state {
                if let Some(under) = self.ball(below).copied() {
                    self.balls[i].x = under.x + lean;
                    self.balls[i].z = under.z + stacked(&under, &b);
                }
            }
        }
    }
    /// 球不能滚出窗口
    fn fence(&self, r: f32) -> (f32, f32) {
        let edge = (r * 0.55).min(self.width * 0.5);
        (edge, self.width - edge)
    }
    /// 贴着地走了 `rolled`：转动、长大、压低走过的雪
    fn roll(&mut self, b: &mut Ball, rolled: f32) {
        let distance = rolled.abs();
        b.angle += rolled / b.r;
        let largest = self.largest();
        if b.r < largest {
            let area = b.r * b.r + GATHER * distance / std::f32::consts::PI;
            b.r = area.sqrt().min(largest);
        }
        self.tread(b, distance);
    }
    /// 压低走过的雪
    fn tread(&mut self, b: &Ball, distance: f32) {
        let (from, to) = self.span(b.x, b.r * 0.55);
        let press = (distance / (b.r * 0.8)).min(1.0);
        for i in from..=to {
            let floor = self.natural(i as f32 * STEP) * 0.5;
            if self.ground[i] > floor {
                self.ground[i] -= (self.ground[i] - floor) * press;
            }
        }
        self.touch(from, to);
        self.rested = 0.0;
    }

    /// 拿在手里的球：跟着鼠标走；靠近地面就贴着地滚。上面还压着别的球时是搬雪人，只平移
    fn carry(&mut self, dt: f32) {
        let (Some(mut h), Some(pointer)) = (self.held, self.pointer) else {
            return;
        };
        let (ax, az) = (pointer.0 - h.aim.0, pointer.1 - h.aim.1);
        let pull = 1.0 - (ROPE / ax.hypot(az).max(0.001)).min(1.0);
        h.aim = (h.aim.0 + ax * pull, h.aim.1 + az * pull);
        self.held = Some(h);
        let (px, pz) = h.aim;
        let Some(i) = self.balls.iter().position(|b| b.id == h.ball) else {
            self.held = None;
            return;
        };
        let mut b = self.balls[i];
        let own = self.tower(b.id);
        let before = (b.x, b.z);
        let (left, right) = self.fence(b.r);
        let tz = (pz + h.dz).min(self.height - b.r * 0.4);
        // 手抬高一点点也算贴着地，不用一直盯着高度
        let near = |rest: f32| tz < rest + (b.r * 0.4).max(12.0);
        let mut tx = (px + h.dx).clamp(left, right.max(left));
        if near(self.support(b.x, b.r) + b.r * SEAT) && b.vx.abs() < SMASH {
            tx = self.short_of_snowmen(&b, &own, tx);
        }
        b.x += (tx - b.x) * ease(24.0, dt);
        let rest = self.support(b.x, b.r) + b.r * SEAT;
        let grounded = near(rest);
        if grounded {
            b.z += (rest - b.z) * ease(20.0, dt);
            let rolled = b.x - before.0;
            if own.len() > 1 {
                self.tread(&b, rolled.abs());
            } else {
                self.roll(&mut b, rolled);
            }
        } else {
            b.z += (tz.max(rest) - b.z) * ease(24.0, dt);
        }
        // 松手时的速度：最近一小段移动的平均
        let k = ease(20.0, dt);
        b.vx += ((b.x - before.0) / dt - b.vx) * k;
        b.vz += (if grounded { 0.0 } else { (b.z - before.1) / dt } - b.vz) * k;
        self.balls[i] = b;
        self.shove(b.id, &own, grounded, dt);
    }
    /// 提着的球现在松手会叠到谁上面：差不多在它正上方、叠上去不会塌
    fn find_landing(&self) -> Option<Landing> {
        let me = self.ball(self.held?.ball)?;
        let lifted = me.z - self.support(me.x, me.r) - me.r * SEAT;
        if lifted < me.r * 0.5 {
            return None;
        }
        let own = self.tower(me.id);
        let spot = |b: &Ball| {
            let z = b.z + stacked(b, me);
            let steady = b.state != State::Falling && b.crush.is_none() && !b.cracked;
            let fits = usize::from(b.place.0) + 1 + own.len() <= TALLEST;
            let above = me.z > b.z + b.r * 0.3;
            let over = (me.x - b.x).abs() < b.r * 0.8 + me.r * 0.4;
            let ok = steady && fits && above && over && me.r <= b.r * TOP_HEAVY;
            (ok && !own.contains(&b.id) && self.above(b.id).is_none()).then_some(Landing {
                onto: b.id,
                x: b.x,
                z,
                r: me.r,
            })
        };
        let gap = |l: &Landing| ((l.x - me.x).abs() * 100.0) as i32;
        self.balls.iter().filter_map(spot).min_by_key(gap)
    }
    /// 贴着地滚的球 `me` 想去 `aim`，中间有雪人挡着就停在它跟前。`own`：它自己和压在它上面的
    fn short_of_snowmen(&self, me: &Ball, own: &[u32], aim: f32) -> f32 {
        let mut aim = aim;
        for other in self.balls.iter().filter(|b| b.alive.is_some()) {
            let near = ((me.r + other.r) * 0.95).powi(2) - (me.z - other.z).powi(2);
            if own.contains(&other.id) || near <= 0.0 {
                continue;
            }
            let clear = near.sqrt();
            if me.x <= other.x && aim > other.x - clear {
                aim = (other.x - clear).max(me.x.min(aim));
            } else if me.x > other.x && aim < other.x + clear {
                aim = (other.x + clear).min(me.x.max(aim));
            }
        }
        aim
    }
    /// 鼠标推着的球：跟着手滚，越滚越大
    fn drive(&mut self, dt: f32) {
        let (Some(push), Some((px, _))) = (self.push, self.pointer) else {
            return;
        };
        let Some(i) = self.balls.iter().position(|b| b.id == push.ball) else {
            self.push = None;
            return;
        };
        let mut b = self.balls[i];
        let before = b.x;
        let (left, right) = self.fence(b.r);
        let aim = (px + push.lead).clamp(left, right.max(left));
        let aim = self.short_of_snowmen(&b, &[b.id], aim);
        b.x += (aim - b.x) * ease(26.0, dt);
        let rolled = b.x - before;
        if rolled != 0.0 {
            self.roll(&mut b, rolled);
        }
        let rest = self.support(b.x, b.r) + b.r * SEAT;
        b.z += (rest - b.z) * ease(20.0, dt);
        b.vx += (rolled / dt - b.vx) * ease(20.0, dt);
        b.idle = 0.0;
        self.balls[i] = b;
        self.shove(b.id, &[b.id], true, dt);
    }
    /// 手里的球碰到别的球：贴着地滚时推着单个的球走，雪人推不动；太猛就把雪人砸坏
    fn shove(&mut self, id: u32, own: &[u32], grounded: bool, dt: f32) {
        let Some(me) = self.ball(id).copied() else {
            return;
        };
        for other in self.balls.clone() {
            if own.contains(&other.id) {
                continue;
            }
            let (dx, dz) = (other.x - me.x, other.z - me.z);
            let near = (me.r + other.r) * 0.95;
            if dx.hypot(dz) >= near {
                continue;
            }
            if other.alive.is_some() {
                if me.vx.hypot(me.vz) > SMASH {
                    self.knock(other.id, me.vx);
                    return;
                }
                continue;
            }
            // 提着的球是要往上放，不推
            if other.state != State::Ground || !grounded {
                continue;
            }
            if me.r.min(other.r) < STICKS && own.len() == 1 {
                self.stick(id, other.id);
                return;
            }
            let side = if dx < 0.0 { -1.0 } else { 1.0 };
            let (left, right) = self.fence(other.r);
            let clear = (near * near - dz * dz).max(0.0).sqrt();
            let to = (me.x + side * clear).clamp(left, right.max(left));
            if let Some(o) = self.balls.iter_mut().find(|b| b.id == other.id) {
                let step = (to - o.x) * ease(30.0, dt);
                o.x += step;
                o.angle += step / o.r;
            }
        }
    }

    /// 两个球粘成一个：并进大的那个里，正推着、拿着的也换成它
    fn stick(&mut self, one: u32, two: u32) {
        let (Some(a), Some(b)) = (self.ball(one).copied(), self.ball(two).copied()) else {
            return;
        };
        let (keep, gone) = if a.r >= b.r { (a, b) } else { (b, a) };
        let largest = self.largest();
        self.balls.retain(|x| x.id != gone.id);
        if let Some(k) = self.balls.iter_mut().find(|x| x.id == keep.id) {
            k.r = keep.r.hypot(gone.r).min(largest).max(keep.r);
            (k.vx, k.idle) = (a.vx, 0.0);
            k.swell += gone.swell;
            k.handled |= gone.handled;
        }
        if let Some(h) = self.held.as_mut().filter(|h| h.ball == gone.id) {
            // 换了球，鼠标和新球心的偏差也跟着换，免得一下跳过去
            h.dx += keep.x - gone.x;
            h.dz += keep.z - gone.z;
            h.ball = keep.id;
        }
        if let Some(p) = self.push.as_mut().filter(|p| p.ball == gone.id) {
            p.lead += keep.x - gone.x;
            p.ball = keep.id;
        }
        self.moving = true;
    }

    /// 没人拿着的球
    fn move_balls(&mut self, dt: f32) {
        let held = self.held.map(|h| h.ball);
        for i in 0..self.balls.len() {
            let mut b = self.balls[i];
            if Some(b.id) == held || self.push.is_some_and(|p| p.ball == b.id) {
                self.moving = true;
                continue;
            }
            match b.state {
                State::Falling => {
                    self.moving = true;
                    b.vz -= GRAVITY * dt;
                    b.x += b.vx * dt;
                    b.z += b.vz * dt;
                    let (left, right) = self.fence(b.r);
                    if b.x < left || b.x > right {
                        b.x = b.x.clamp(left, right.max(left));
                        b.vx = 0.0;
                    }
                    let rest = self.support(b.x, b.r) + b.r * SEAT * (1.0 - b.squash);
                    // 刚往上跳的时候脚还埋在雪里，不算落地
                    let down = b.z <= rest && b.vz <= 0.0;
                    if down && b.cracked {
                        self.balls[i] = b;
                        self.crumble(b.id, 0.0);
                        return;
                    }
                    if down {
                        let hit = -b.vz;
                        (b.state, b.vz, b.aimed) = (State::Ground, 0.0, None);
                        b.vx *= 0.6;
                        if hit > 420.0 {
                            self.puff(b.x, b.z - b.r * 0.7, b.r, hit);
                        }
                        if b.alive.is_some() {
                            // 雪人落地就站住；摔得太重会碎
                            let speed = std::mem::take(&mut b.vx);
                            self.balls[i] = b;
                            if hit > DROPPED {
                                self.knock(b.id, speed);
                                return;
                            }
                        }
                    }
                    self.balls[i] = b;
                    if self.balls[i].state == State::Falling && self.land_on(i) {
                        return;
                    }
                }
                State::Ground => {
                    let rest = self.support(b.x, b.r) + b.r * SEAT * (1.0 - b.squash);
                    let still = b.vx == 0.0 && b.z < rest && b.squash == 0.0;
                    let goal = if still {
                        b.z.max(rest - b.r * BURIED)
                    } else {
                        rest
                    };
                    let gap = goal - b.z;
                    if gap.abs() > 0.05 {
                        b.z += gap * ease(16.0, dt);
                        self.moving |= gap.abs() > 0.3;
                    }
                    if b.vx != 0.0 {
                        let (left, right) = self.fence(b.r);
                        let from = b.x;
                        b.x = (b.x + b.vx * dt).clamp(left, right.max(left));
                        let rolled = b.x - from;
                        self.roll(&mut b, rolled);
                        // 滚着滚着停下来，停了就不再动
                        b.vx *= (-dt * 3.2).exp();
                        if b.vx.abs() < 14.0 || rolled == 0.0 {
                            b.vx = 0.0;
                        }
                        self.moving = true;
                    }
                    self.balls[i] = b;
                    self.part(i, dt);
                }
                State::On(below, lean) => {
                    let Some(under) = self.ball(below).copied() else {
                        self.balls[i].state = State::Falling;
                        self.moving = true;
                        continue;
                    };
                    let (tx, tz) = (under.x + lean, under.z + stacked(&under, &b));
                    let bottom = self.bottom_of(b.id);
                    let carried = self.ball(bottom).is_some_and(|b| b.state != State::Ground);
                    // 刚放上去时滑到位，之后跟着下面的球，没有自己的运动
                    if b.crush.is_none() && (tx - b.x).hypot(tz - b.z) > 0.3 {
                        let k = ease(if carried { 45.0 } else { 18.0 }, dt);
                        b.x += (tx - b.x) * k;
                        b.z += (tz - b.z) * k;
                        if carried && b.alive.is_some_and(|age| age > 0.3) {
                            // 搬着走时稍微晃一点，但不会散开
                            b.x = b.x.clamp(tx - b.r * 0.22, tx + b.r * 0.22);
                            b.z = b.z.clamp(tz - b.r * 0.10, tz + b.r * 0.10);
                        }
                        self.moving = true;
                    } else {
                        (b.x, b.z) = (tx, tz);
                    }
                    self.balls[i] = b;
                }
            }
        }
    }
    /// 正在下落的球碰到别的球：叠上去，砸坏雪人，或者从旁边滑下去。返回 true = 球的次序变了
    fn land_on(&mut self, i: usize) -> bool {
        let me = self.balls[i];
        let own = self.tower(me.id);
        let held = self.held.map(|h| h.ball);
        for other in self.balls.clone() {
            let mine = own.contains(&other.id) || Some(other.id) == held;
            if mine || other.state == State::Falling {
                continue;
            }
            let (dx, dz) = (me.x - other.x, me.z - other.z);
            if dx.hypot(dz) >= (me.r + other.r) * 0.96 {
                continue;
            }
            let speed = me.vx.hypot(me.vz);
            if other.alive.is_some() && speed > SMASH && me.aimed != Some(other.id) {
                self.knock(other.id, me.vx);
                self.crumble(me.id, me.vx * 0.3);
                return true;
            }
            if me.cracked {
                continue;
            }
            // 落在上面：对得不太准也叠得住，会自己滑到中间附近
            let top = self.above(other.id).is_none();
            if top && dz > other.r * 0.25 && dx.abs() < other.r * 1.05 {
                let lean = (dx * 0.25).clamp(-other.r * 0.1, other.r * 0.1);
                let b = &mut self.balls[i];
                (b.state, b.vx, b.vz) = (State::On(other.id, lean), 0.0, 0.0);
                b.aimed = None;
                self.count_towers();
                return true;
            }
            // 从旁边碰到：顺着滑下去
            let side = if dx < 0.0 { -1.0 } else { 1.0 };
            let b = &mut self.balls[i];
            b.vx = side * b.vx.abs().max(140.0);
        }
        false
    }
    /// 挨得太近的球慢慢分开，不弹。把挡着的球各占的一段连起来，从近的那头出去；夹在两个中间也只往一头走，不会来回让
    fn part(&mut self, i: usize, dt: f32) {
        let me = self.balls[i];
        if me.alive.is_some() {
            return;
        }
        let held = self.held.map(|h| h.ball);
        let mut blocked: Vec<(f32, f32)> = Vec::new();
        for other in &self.balls {
            let alone = other.state == State::Ground && Some(other.id) != held;
            // 雪人不让；都单独时小的让
            let first = other.alive.is_some() || (other.r, me.id) > (me.r, other.id);
            if other.id == me.id || !alone || !first {
                continue;
            }
            let near = ((me.r + other.r) * 0.95).powi(2) - (me.z - other.z).powi(2);
            if near > 0.0 {
                blocked.push((other.x - near.sqrt(), other.x + near.sqrt()));
            }
        }
        blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut wall: Option<(f32, f32)> = None;
        let mut around = None;
        for (a, b) in blocked {
            wall = match wall {
                Some((from, to)) if a <= to => Some((from, to.max(b))),
                _ => Some((a, b)),
            };
            around = wall
                .filter(|(from, to)| (*from..=*to).contains(&me.x))
                .or(around);
        }
        // 连起来的一段可能在后面又变长：以最后包含自己的为准
        let Some((from, to)) = around else { return };
        let (left, right) = self.fence(me.r);
        let exits = [from, to]
            .into_iter()
            .filter(|x| (left..=right).contains(x));
        let far = |x: &f32| ((x - me.x).abs() * 100.0) as i32;
        let Some(goal) = exits.min_by_key(far) else {
            return;
        };
        if (goal - me.x).abs() <= 0.5 {
            return;
        }
        let step = (goal - me.x) * ease(9.0, dt);
        let b = &mut self.balls[i];
        b.x += step;
        b.angle += step / b.r;
        self.moving = true;
    }
    /// 重重落地时扬起一圈碎雪
    fn puff(&mut self, x: f32, z: f32, r: f32, speed: f32) {
        let count = (speed / 130.0).clamp(4.0, 12.0) as usize;
        for k in 0..count {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (vx, vz) = (side * self.between(50.0, 210.0), self.between(80.0, 260.0));
            let size = self.between(1.6, 3.4);
            self.throw(Bit {
                x: x + side * r * 0.6,
                z,
                vx,
                vz,
                size,
            });
        }
    }
    fn throw(&mut self, bit: Bit) {
        if self.bits.len() < MAX_BITS {
            self.bits.push(bit);
        }
    }
    /// 压到头了：最下面的先碎，上面的裂开、往下掉，掉到地上再碎；压在最顶上的那个还是好的
    fn collapse(&mut self, bottom: u32) {
        let tower = self.tower(bottom);
        self.drop_dress(&tower);
        let last = tower.len().saturating_sub(1);
        for (level, id) in tower.iter().enumerate().skip(1) {
            self.release(*id);
            if let Some(b) = self.balls.iter_mut().find(|b| b.id == *id) {
                b.cracked = level < last;
            }
        }
        self.crumble(bottom, 0.0);
    }
    /// 被砸中：砸中的那个碎掉，上面的没了支撑，掉下来也碎；下面的还在
    fn knock(&mut self, hit: u32, speed: f32) {
        let tower = self.tower(hit);
        let below = self.tower(self.bottom_of(hit));
        self.drop_dress(&below);
        for id in tower.iter().skip(1) {
            self.release(*id);
            if let Some(b) = self.balls.iter_mut().find(|b| b.id == *id) {
                (b.cracked, b.vx) = (true, speed * 0.12);
            }
        }
        self.crumble(hit, speed * 0.22);
    }
    /// 一个球碎成大大小小的块，就地塌下去：没有往外炸的速度，只有一点点往两边滑。`drift`：被砸时顺着来的方向
    fn crumble(&mut self, id: u32, drift: f32) {
        let Some(i) = self.balls.iter().position(|b| b.id == id) else {
            return;
        };
        if self.held.is_some_and(|h| h.ball == id) {
            self.held = None;
        }
        let b = self.balls.remove(i);
        let (wide, tall) = stretch(b.squash);
        // 先摆大块，再用小块填空
        let pieces = (b.r * 0.26).clamp(5.0, 22.0) as usize;
        for k in 0..pieces {
            let share = k as f32 / pieces as f32;
            let turn = self.between(0.0, std::f32::consts::TAU);
            let far = self.rand().sqrt() * (0.35 + 0.5 * share);
            let (dx, dz) = (turn.cos() * far * wide, turn.sin() * far * tall);
            let size = b.r * (0.40 - 0.24 * share) * self.between(0.85, 1.1);
            if self.lumps.len() >= MAX_LUMPS {
                self.lumps.remove(0);
            }
            let lump = Lump {
                x: b.x + dx * b.r,
                z: b.z + dz * b.r,
                vx: b.vx * 0.3 + drift * self.between(0.6, 1.2) + dx * self.between(10.0, 70.0),
                vz: b.vz.min(0.0) * 0.4,
                size: size.max(2.5),
                shape: (self.rand() * 4.0) as u8,
                rest: None,
            };
            self.lumps.push(lump);
        }
        for _ in 0..(b.r * 0.22).clamp(4.0, 16.0) as usize {
            let (dx, dz) = (self.between(-1.0, 1.0), self.between(-0.8, 0.6));
            let (vx, vz) = (
                drift + dx * self.between(20.0, 90.0),
                self.between(-40.0, 50.0),
            );
            let size = self.between(1.4, 3.4);
            self.throw(Bit {
                x: b.x + dx * b.r * wide,
                z: b.z + dz * b.r * tall,
                vx,
                vz,
                size,
            });
        }
        // 剩下的雪在脚下慢慢堆成小丘，碎块就落在上面
        self.heaps.push(Heap {
            x: b.x + drift * 0.08,
            snow: b.r * b.r * 0.55,
            reach: b.r * 1.35 * wide,
        });
        self.count_towers();
        self.moving = true;
    }
    /// 雪人散架时，胡萝卜、煤球和树枝顺着往下掉
    fn drop_dress(&mut self, tower: &[u32]) {
        for (level, id) in tower.iter().enumerate() {
            let Some(b) = self.ball(*id).copied().filter(|b| b.alive.is_some()) else {
                continue;
            };
            let kinds: &[RelicKind] = if level + 1 == tower.len() {
                &[RelicKind::Carrot, RelicKind::Coal, RelicKind::Coal]
            } else if level + 2 == tower.len() {
                &[RelicKind::Stick, RelicKind::Stick]
            } else {
                &[]
            };
            for (k, kind) in kinds.iter().enumerate() {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let (vx, spin) = (
                    side * self.between(15.0, 60.0),
                    side * self.between(1.0, 4.0),
                );
                let angle = self.between(-0.4, 0.4);
                self.relics.push(Relic {
                    kind: *kind,
                    x: b.x + side * b.r * if *kind == RelicKind::Stick { 1.1 } else { 0.4 },
                    z: b.z,
                    vx,
                    vz: 0.0,
                    angle,
                    spin,
                    size: b.r.min(60.0),
                    age: 0.0,
                });
            }
        }
        if self.relics.len() > 24 {
            let extra = self.relics.len() - 24;
            self.relics.drain(..extra);
        }
    }

    // ── 时间 ──────────────────────────────────────────

    fn new_flake(&mut self, anywhere: bool) -> Flake {
        let depth = match (self.rand() * 10.0) as u8 {
            0..=4 => 0,
            5..=7 => 1,
            _ => 2,
        };
        let (size, speed) = match depth {
            0 => (self.between(0.9, 1.4), self.between(16.0, 24.0)),
            1 => (self.between(1.5, 2.1), self.between(26.0, 36.0)),
            _ => (self.between(2.3, 3.2), self.between(38.0, 52.0)),
        };
        let z = if anywhere {
            self.between(0.0, self.height + 20.0)
        } else {
            self.height + self.between(8.0, 60.0)
        };
        Flake {
            x: self.between(-30.0, self.width + 30.0),
            z,
            depth,
            size,
            shape: (self.rand() * 6.0) as u8,
            speed,
            drift: self.between(4.0, 12.0),
            phase: self.between(0.0, std::f32::consts::TAU),
        }
    }
    fn wanted_flakes(&self) -> usize {
        if self.still || self.idle > FALLS_FOR {
            return 0;
        }
        ((self.width * self.height / 11_000.0) as usize).clamp(16, 110)
    }
    fn move_flakes(&mut self, dt: f32) {
        let wind = (self.time * 0.13).sin() * 6.0 + (self.time * 0.047).sin() * 5.0;
        let mut i = 0;
        while i < self.flakes.len() {
            let f = &mut self.flakes[i];
            let sway = (self.time * (0.6 + f.drift * 0.03) + f.phase).sin() * f.drift;
            f.x += (wind * (0.4 + 0.3 * f32::from(f.depth)) + sway) * dt;
            f.z -= f.speed * dt;
            let f = *f;
            // 落进雪里就看不见了
            if f.z < -8.0 || (f.x > 0.0 && f.x < self.width && f.z <= self.surface(f.x)) {
                self.flakes.swap_remove(i);
            } else {
                i += 1;
            }
        }
        while self.flakes.len() < self.wanted_flakes() {
            let f = self.new_flake(false);
            self.flakes.push(f);
        }
    }
    fn move_bits(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.bits.len() {
            let b = &mut self.bits[i];
            b.vz -= GRAVITY * 0.55 * dt;
            b.vx *= (-dt * 1.3).exp();
            b.x = (b.x + b.vx * dt).clamp(0.0, self.width);
            b.z += b.vz * dt;
            let b = *b;
            if b.z <= self.surface(b.x) - b.size {
                self.pile(b.x, b.size * b.size * 4.0, 14.0 + b.size * 2.0);
                self.bits.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
    /// 碎块往下掉，落到地上就停住，过一会儿沉进雪里；脚下的小丘同时堆起来
    fn move_lumps(&mut self, dt: f32) {
        for i in 0..self.heaps.len() {
            let h = self.heaps[i];
            let add = h.snow * ease(14.0, dt);
            self.pile(h.x, add, h.reach);
            self.heaps[i].snow -= add;
        }
        self.heaps.retain(|h| h.snow > 6.0);
        for i in 0..self.lumps.len() {
            let mut l = self.lumps[i];
            let floor = self.surface(l.x) + l.size * 0.42;
            match &mut l.rest {
                None => {
                    l.vz -= GRAVITY * dt;
                    l.x = (l.x + l.vx * dt).clamp(0.0, self.width);
                    l.z += l.vz * dt;
                    if l.z <= floor {
                        // 雪块不弹，落地滑一小段就停
                        (l.z, l.vz) = (floor, 0.0);
                        l.rest = Some(0.0);
                    }
                }
                Some(age) => {
                    *age += dt;
                    l.vx *= (-dt * 9.0).exp();
                    l.x = (l.x + l.vx * dt).clamp(0.0, self.width);
                    let sunk = ((*age - LUMP_STAYS) / LUMP_SINKS).clamp(0.0, 1.0);
                    let floor = self.surface(l.x) + l.size * (0.42 - 1.7 * sunk * sunk);
                    // 小丘在脚下长高时跟着抬，不跳
                    l.z += (floor - l.z) * ease(14.0, dt);
                }
            }
            self.lumps[i] = l;
        }
        let gone = LUMP_STAYS + LUMP_SINKS;
        self.lumps.retain(|l| l.rest.is_none_or(|age| age < gone));
    }
    fn move_relics(&mut self, dt: f32) {
        for i in 0..self.relics.len() {
            let mut r = self.relics[i];
            r.age += dt;
            r.vz -= GRAVITY * 0.7 * dt;
            r.x = (r.x + r.vx * dt).clamp(4.0, (self.width - 4.0).max(4.0));
            r.z += r.vz * dt;
            r.angle += r.spin * dt;
            let rest = self.surface(r.x) + 2.0;
            if r.z <= rest {
                (r.z, r.vz) = (rest, 0.0);
                r.vx *= (-dt * 12.0).exp();
                r.spin *= (-dt * 14.0).exp();
            }
            self.relics[i] = r;
        }
        self.relics.retain(|r| r.age < RELIC_STAYS);
    }

    /// 往前走 `dt` 秒（窗口很久没出帧时也只走一小步）
    pub fn step(&mut self, dt: f32) {
        if self.ground.is_empty() || self.width <= 0.0 {
            return;
        }
        self.follow(dt);
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        self.idle += dt;
        self.rested += dt;
        if self.flakes.is_empty() && self.time < 0.2 {
            // 一打开就已经在下，不是从头落下来
            for _ in 0..self.wanted_flakes() {
                let f = self.new_flake(true);
                self.flakes.push(f);
            }
        }
        if dt <= 0.0 {
            return;
        }
        self.move_flakes(dt);
        self.moving = false;
        let parts = (dt / 0.006).ceil().max(1.0);
        for _ in 0..parts as usize {
            self.carry(dt / parts);
            self.drive(dt / parts);
            self.move_balls(dt / parts);
        }
        self.landing = self.find_landing();
        self.move_bits(dt);
        self.move_lumps(dt);
        self.move_relics(dt);
        self.age(dt);
        self.slump(dt);
        self.mend(dt);
    }
    /// 雪人的年龄（长出五官的动画用）、压扁的过程，和没人理的小雪球
    fn age(&mut self, dt: f32) {
        // 眼睛跟着鼠标，慢半拍；鼠标走了就回到正中
        let (x, z) = self.pointer.unwrap_or((self.gaze.0, self.gaze.1));
        let there = if self.pointer.is_some() { 1.0 } else { 0.0 };
        let k = if self.gaze.2 < 0.02 {
            1.0
        } else {
            ease(12.0, dt)
        };
        self.gaze.0 += (x - self.gaze.0) * k;
        self.gaze.1 += (z - self.gaze.1) * k;
        self.gaze.2 += (there - self.gaze.2) * ease(8.0, dt);
        let busy = [self.held.map(|h| h.ball), self.push.map(|p| p.ball)];
        let largest = self.largest();
        let mut falling = Vec::new();
        for b in &mut self.balls {
            if b.swell > 0.0 {
                let more = (b.swell * ease(14.0, dt)).max(4.0 * dt).min(b.swell);
                b.swell -= more;
                b.r = (b.r * b.r + more).sqrt().min(largest).max(b.r);
                self.moving = true;
            }
            if b.cheer > 0.0 {
                b.cheer = (b.cheer - dt).max(0.0);
                self.moving = true;
            }
            if let Some(age) = &mut b.alive {
                if *age < 2.0 {
                    *age += dt;
                    self.moving = true;
                }
            }
            let level = usize::from(b.place.0).min(FLATTEN.len() - 1);
            match &mut b.crush {
                Some(time) => {
                    *time += dt;
                    // 开始很慢，越压越快：像撑不住了
                    let t = (*time / CRUSH).clamp(0.0, 1.0);
                    b.squash = FLATTEN[level] * t * t;
                    self.moving = true;
                    if *time >= CRUSH && !matches!(b.state, State::On(..)) {
                        falling.push(b.id);
                    }
                }
                // 没碎的那个弹回圆的
                None if b.squash > 0.0 && !b.cracked => {
                    b.squash = (b.squash - dt * 0.6).max(0.0);
                    self.moving = true;
                }
                None => {}
            }
            let alone = b.state == State::Ground && b.alive.is_none() && b.vx == 0.0;
            b.idle = if alone && !busy.contains(&Some(b.id)) {
                (b.idle + dt).min(SPARE_STAYS + 1.0)
            } else {
                0.0
            };
            let spare = b.r < SPARE && !b.handled;
            if (b.r < TINY || spare) && b.idle > 0.0 {
                self.moving = true;
                if b.idle > if b.r < TINY { TINY_STAYS } else { SPARE_STAYS } {
                    b.r -= dt * 9.0;
                }
            }
        }
        self.balls.retain(|b| b.r > 2.5);
        for id in falling {
            self.collapse(id);
        }
    }
    /// 雪人的眼睛往哪边看（向右、向上，各 -1..1）：鼠标在附近时跟着它
    pub fn gaze(&self, b: &Ball) -> (f32, f32) {
        let (dx, dz) = (self.gaze.0 - b.x, self.gaze.1 - b.z);
        let far = dx.hypot(dz).max(1.0);
        let near = 1.0 - ((far - 280.0) / 160.0).clamp(0.0, 1.0);
        let pull = self.gaze.2 * near * (far / (b.r * 2.0)).min(1.0) / far;
        (dx * pull, dz * pull)
    }
    /// 刚被点过的雪人在挥手：从 0 到 1 抬起来，再放下；第二个数是挥到哪里（-1..1）
    pub fn wave(&self, b: &Ball) -> (f32, f32) {
        if b.cheer <= 0.0 || self.still {
            return (0.0, 0.0);
        }
        let lift = (b.cheer / 0.25).min(1.0) * ((CHEERS - b.cheer) / 0.15).clamp(0.0, 1.0);
        (lift, (self.time * 15.0).sin())
    }
    /// 换帽子的过程（0–1）
    pub fn dressing(&self, b: &Ball) -> f32 {
        if b.cheer <= 0.0 {
            1.0
        } else {
            ((CHEERS - b.cheer) / 0.35).clamp(0.0, 1.0)
        }
    }
    /// 隔几秒眨一下眼
    pub fn blinking(&self, b: &Ball) -> bool {
        !self.still && (self.time + b.id as f32 * 1.7).rem_euclid(4.6) < 0.12
    }
    /// 还有东西在动，要继续出帧
    pub fn lively(&self) -> bool {
        self.moving
            || self.mending
            || self.rested < 1.6
            || self.held.is_some()
            || self.press.is_some()
            || !self.trail.is_empty()
            || self.scrape.amount > 0.0
            || !self.flakes.is_empty()
            || self.wanted_flakes() > 0
            || !self.bits.is_empty()
            || !self.lumps.is_empty()
            || !self.heaps.is_empty()
            || !self.relics.is_empty()
            || self.changed.is_some()
    }
}

/// 扁了 `squash` 的球：宽、高各是原来的多少倍
pub fn stretch(squash: f32) -> (f32, f32) {
    (1.0 + squash * 0.55, 1.0 - squash)
}
/// 上面的球心比下面的高多少；压扁了就低一些
fn stacked(under: &Ball, over: &Ball) -> f32 {
    (under.r * stretch(under.squash).1 + over.r * stretch(over.squash).1) * PACKED
}

/// 一列雪的高度表在 x 处的值（相邻两列之间平滑过渡）
pub fn sample(heights: &[f32], x: f32) -> f32 {
    let Some(last) = heights.len().checked_sub(1) else {
        return 0.0;
    };
    let at = (x / STEP).clamp(0.0, last as f32);
    let i = (at as usize).min(last.saturating_sub(1));
    let t = at - i as f32;
    let get = |k: isize| heights[(i as isize + k).clamp(0, last as isize) as usize];
    // Catmull–Rom：经过每一列的高度，看起来是圆的
    let (a, b, c, d) = (get(-1), get(0), get(1), get(2));
    let v =
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
    v.max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 不下雪、没有开场雪人的一片雪地
    fn world() -> World {
        let mut w = World::new(1.0, 7);
        w.still = true;
        w.resize(780.0, 690.0);
        w.balls.clear();
        w
    }

    /// 窗口变窄：站在右边的雪人整个挪进来，还是一个雪人；大小没变时谁都不动
    #[test]
    fn a_snowman_stays_in_sight_when_the_window_shrinks() {
        let mut w = World::new(1.0, 7);
        w.still = true;
        w.resize(1050.0, 740.0);
        let before = w.balls.clone();
        w.resize(1050.0, 560.0);
        assert!(w.balls.iter().zip(&before).all(|(a, b)| a.x == b.x));
        w.resize(750.0, 512.0);
        assert!(w.balls.len() == 2 && w.balls.iter().all(|b| b.alive.is_some()));
        for b in &w.balls {
            assert!(b.x + w.balls[0].r * 1.8 <= 750.0, "{b:?}");
        }
        assert!((w.balls[0].x - w.balls[1].x).abs() < 2.0);
        for _ in 0..120 {
            w.step(1.0 / 60.0);
        }
        assert!(w.balls.len() == 2 && w.balls.iter().all(|b| b.alive.is_some()));
    }

    /// 窗口忽大忽小（最小化时是 0）、指针乱跑、卡顿很久：不能出错，也不能冒出不是数字的坐标
    #[test]
    fn rough_handling_never_breaks_it() {
        for seed in 1..=12 {
            let mut state = seed * 7919_u32;
            let mut roll = move || {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state >> 8) as f32 / 16_777_216.0
            };
            let mut w = World::new((seed % 4) as f32 / 3.0, seed);
            for _ in 0..1500 {
                if roll() < 0.04 {
                    const SIZES: [f32; 9] =
                        [0.0, 0.4, 3.0, 19.0, 39.0, 41.0, 300.0, 1100.0, 3840.0];
                    let (width, height) = (
                        SIZES[(roll() * 9.0) as usize],
                        SIZES[(roll() * 9.0) as usize],
                    );
                    w.resize(width, height);
                }
                if roll() < 0.01 {
                    w.set_season(roll() * 1.4 - 0.2);
                }
                let (x, z) = (roll() * 4050.0 - 50.0, roll() * 900.0 - 50.0);
                match (roll() * 10.0) as u32 {
                    0 => w.pointer_gone(),
                    1 => w.grab(x, z),
                    2 => w.let_go(),
                    _ => w.pointer_to(x, z),
                }
                w.step(if roll() < 0.02 { 30.0 } else { 1.0 / 60.0 });
                w.take_changed();
            }
            assert!(w.balls.iter().all(|b| b.x.is_finite() && b.z.is_finite()));
        }
    }

    /// 一只不太稳的手：快慢不匀，有细小的抖动，坐标是整数像素
    struct Hand {
        at: (f32, f32),
        noise: u32,
        hz: f32,
    }
    impl Hand {
        fn new(hz: f32) -> Hand {
            Hand {
                at: (400.0, 320.0),
                noise: 9,
                hz,
            }
        }
        fn shake(&mut self) -> f32 {
            self.noise = self.noise.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            ((self.noise >> 16) & 0x7fff) as f32 / 16_384.0 - 1.0
        }
        /// 用 `seconds` 秒移到 `to`；每一帧之后回调一次
        fn go(
            &mut self,
            w: &mut World,
            to: (f32, f32),
            seconds: f32,
            mut each: impl FnMut(&World),
        ) {
            let from = self.at;
            let frames = (seconds * self.hz).max(1.0) as usize;
            for i in 1..=frames {
                let t = i as f32 / frames as f32;
                let s = t * t * (3.0 - 2.0 * t);
                let (jx, jz) = (self.shake() * 0.9, self.shake() * 0.9);
                let x = from.0 + (to.0 - from.0) * s + jx;
                let z = from.1 + (to.1 - from.1) * s + jz;
                w.pointer_to(x.round(), z.round());
                self.frame(w);
                each(w);
            }
            self.at = to;
        }
        fn frame(&self, w: &mut World) {
            w.step(1.0 / self.hz);
            w.take_changed();
        }
        fn wait(&self, w: &mut World, seconds: f32, mut each: impl FnMut(&World)) {
            for _ in 0..(seconds * self.hz) as usize {
                self.frame(w);
                each(w);
            }
        }
        /// 从正上方落下去再按：路上不碰到雪
        fn press(&mut self, w: &mut World, at: (f32, f32)) {
            self.go(w, (at.0, at.1.max(260.0)), 0.3, |_| {});
            self.go(w, at, 0.2, |_| {});
            w.grab(at.0, at.1);
        }
        /// 人随手挪鼠标的样子：起步和停下都慢，中间快，越远用时越久。走到窗口外面就算离开
        fn wander(&mut self, w: &mut World, to: (f32, f32)) {
            let far = (to.0 - self.at.0).hypot(to.1 - self.at.1);
            self.sweep(w, to, 0.10 + 0.15 * (far / 40.0 + 1.0).log2());
        }
        fn sweep(&mut self, w: &mut World, to: (f32, f32), seconds: f32) {
            let from = self.at;
            let frames = (seconds * self.hz).ceil().max(1.0) as usize;
            for i in 1..=frames {
                let t = i as f32 / frames as f32;
                let s = t * t * t * (10.0 - 15.0 * t + 6.0 * t * t);
                let at = (from.0 + (to.0 - from.0) * s, from.1 + (to.1 - from.1) * s);
                let inside = (0.0..w.width).contains(&at.0) && (0.0..w.height).contains(&at.1);
                if inside {
                    w.pointer_to(at.0.round(), at.1.round());
                } else {
                    w.pointer_gone();
                }
                self.frame(w);
            }
            self.at = to;
        }
        /// 滚一个半径至少 `r` 的雪球，返回它的编号；最后停在 `park`
        fn make(&mut self, w: &mut World, from: f32, park: f32, r: f32) -> u32 {
            self.press(w, (from, 16.0));
            self.go(w, (from + 10.0, 16.0), 0.1, |_| {});
            assert!(w.holding(), "按住雪地拖动应当团出雪球");
            let id = w.balls.last().unwrap().id;
            let far = if from < 390.0 { 660.0 } else { 120.0 };
            for x in [far, from, far, from].into_iter().cycle().take(12) {
                if w.ball(id).unwrap().r >= r {
                    break;
                }
                let mut done = false;
                let start = self.at.0;
                for k in 1..=40 {
                    if !done {
                        let x = start + (x - start) * k as f32 / 40.0;
                        self.go(w, (x, 16.0), 0.02, |_| {});
                        done = w.ball(id).unwrap().r >= r;
                    }
                }
            }
            // 提起来走，到地方再放下
            self.go(w, (self.at.0, 420.0), 0.3, |_| {});
            self.go(w, (park, 420.0), 0.5, |_| {});
            self.go(w, (park, 120.0), 0.4, |_| {});
            self.wait(w, 0.3, |_| {});
            w.let_go();
            self.wait(w, 1.2, |_| {});
            id
        }
        /// 把 `id` 放到 `onto` 上面
        fn stack(&mut self, w: &mut World, id: u32, onto: u32) {
            let b = *w.ball(id).unwrap();
            self.press(w, (b.x, b.z));
            let t = *w.ball(onto).unwrap();
            let high = t.z + t.r + b.r + 26.0;
            self.go(w, (b.x, high), 0.4, |_| {});
            self.go(w, (t.x + 7.0, high), 0.5, |_| {});
            self.wait(w, 0.2, |_| {});
            w.let_go();
            self.go(w, (390.0, 600.0), 0.4, |_| {});
        }
    }
    /// 看得出来的抖：连着三帧“来、回、来”，每一下都超过 0.35（只掉一次头是真的在转向）
    fn twitches(path: &[f32]) -> usize {
        let step: Vec<f32> = path.windows(2).map(|p| p[1] - p[0]).collect();
        let big = |v: f32| v.abs() > 0.35;
        step.windows(3)
            .filter(|s| s[0] * s[1] < 0.0 && s[1] * s[2] < 0.0)
            .filter(|s| s.iter().all(|v| big(*v)))
            .count()
    }
    fn spread(path: &[f32]) -> f32 {
        let (lo, hi) = path
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        hi - lo
    }

    #[test]
    fn a_ball_rolled_back_and_forth_gets_really_big_at_any_frame_rate() {
        let mut one_pass = Vec::new();
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            h.press(&mut w, (90.0, 16.0));
            let mut sizes = Vec::new();
            for x in [690.0, 90.0, 690.0, 90.0, 690.0] {
                h.go(&mut w, (x, 16.0), 1.2, |_| {});
                sizes.push(w.balls[0].r);
            }
            assert!(sizes[0] > 60.0, "{hz}：滚一趟 {sizes:?}");
            assert!(sizes[2] > 100.0, "{hz}：滚三趟 {sizes:?}");
            assert!((sizes[4] - w.largest()).abs() < 0.01, "{hz}：{sizes:?}");
            one_pass.push(sizes[0]);
        }
        assert!(spread(&one_pass) < 4.0, "帧率不同手感要一样：{one_pass:?}");
    }

    #[test]
    fn rolling_holding_and_letting_go_never_twitch() {
        for hz in [30.0, 60.0, 75.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            h.press(&mut w, (120.0, 18.0));
            h.go(&mut w, (130.0, 18.0), 0.2, |_| {});
            assert!(w.holding());
            let (mut x, mut z) = (Vec::new(), Vec::new());
            for to in [600.0, 200.0, 640.0, 300.0] {
                // 手的高度一直在变，仍然算贴着地滚
                h.go(&mut w, (to, 30.0), 0.9, |w| {
                    x.push(w.balls[0].x);
                    z.push(w.balls[0].z);
                });
            }
            assert_eq!((twitches(&x), twitches(&z)), (0, 0), "{hz}：滚动时");
            let (mut x, mut z) = (Vec::new(), Vec::new());
            h.wait(&mut w, 1.5, |w| {
                x.push(w.balls[0].x);
                z.push(w.balls[0].z);
            });
            let late = x.len() / 2;
            assert!(spread(&x[late..]) < 0.05, "{hz}：按住不动");
            assert_eq!(twitches(&z), 0);
            w.let_go();
            let (mut x, mut z) = (Vec::new(), Vec::new());
            h.wait(&mut w, 6.0, |w| {
                x.push(w.balls[0].x);
                z.push(w.balls[0].z);
            });
            assert_eq!((twitches(&x), twitches(&z)), (0, 0), "{hz}：松手后");
            assert_eq!(spread(&x[x.len() / 3..]), 0.0, "{hz}：停下就不再动");
            // 新雪埋住球脚，不把球顶起来
            assert!(spread(&z[z.len() / 3..]) < 0.5, "{hz}：停下以后浮起来了");
        }
    }

    #[test]
    fn crowded_balls_settle_quietly() {
        for hz in [60.0, 144.0] {
            let mut w = world();
            let h = Hand::new(hz);
            // 挤在一起，还有贴着墙的
            for (x, r) in [
                (30.0, 40.0),
                (60.0, 30.0),
                (300.0, 50.0),
                (310.0, 50.0),
                (330.0, 20.0),
                (760.0, 60.0),
                (770.0, 35.0),
            ] {
                w.put(x, r);
            }
            let mut paths = vec![Vec::new(); w.balls.len()];
            h.wait(&mut w, 5.0, |w| {
                for (p, b) in paths.iter_mut().zip(&w.balls) {
                    p.push(b.x);
                }
            });
            for p in &paths {
                assert_eq!(twitches(p), 0, "{hz}");
                assert!(spread(&p[p.len() * 4 / 5..]) < 0.6, "{hz}：五秒后还在动");
            }
        }
    }

    #[test]
    fn a_snowman_is_built_by_hand_and_a_fourth_ball_crushes_it() {
        for hz in [60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            let base = h.make(&mut w, 100.0, 420.0, 70.0);
            let body = h.make(&mut w, 700.0, 640.0, 46.0);
            let head = h.make(&mut w, 60.0, 90.0, 30.0);
            h.stack(&mut w, body, base);
            h.wait(&mut w, 1.0, |_| {});
            assert_eq!(w.tower(base), [base, body]);
            h.stack(&mut w, head, body);
            h.wait(&mut w, 1.0, |_| {});
            assert_eq!(w.tower(base), [base, body, head]);
            assert!(w.balls.iter().all(|b| b.alive.is_some()));
            // 站着的雪人纹丝不动
            let mut tops = Vec::new();
            h.wait(&mut w, 12.0, |w| tops.push(w.ball(head).unwrap().z));
            assert_eq!(twitches(&tops), 0);
            assert!(spread(&tops[tops.len() / 2..]) < 1.0);
            let extra = h.make(&mut w, 60.0, 90.0, 24.0);
            assert!(w.ball(head).is_some(), "滚别的雪球不会碰坏雪人");
            h.stack(&mut w, extra, head);
            h.wait(&mut w, 1.5, |_| {});
            assert!(w.ball(base).is_none() && w.ball(body).is_none() && w.ball(head).is_none());
            let top = *w.ball(extra).expect("压在最上面的那个还是好的");
            assert_eq!((top.alive, top.cracked), (None, false));
            assert!(w.relics.iter().any(|r| r.kind == RelicKind::Carrot));
            h.wait(&mut w, 60.0, |_| {});
            assert!(w.bits.is_empty() && w.relics.is_empty() && !w.lively());
        }
    }

    /// 压垮要像压垮：整摞先慢慢变矮，然后往下塌；没有东西往上飞，也不会炸得到处都是
    #[test]
    fn a_crushed_snowman_sags_and_slumps_instead_of_exploding() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let sizes = [80.0, 54.0, 36.0, 28.0];
            let ids: Vec<u32> = sizes.iter().map(|r| w.put(400.0, *r)).collect();
            for i in 1..4 {
                w.balls[i].state = State::On(ids[i - 1], 0.0);
            }
            w.settle_towers();
            w.count_towers();
            let start = w.balls[3].z;
            let h = Hand::new(hz);
            let (mut tops, mut highest) = (Vec::new(), 0.0_f32);
            let mut widest = 0.0_f32;
            h.wait(&mut w, 2.5, |w| {
                if let Some(b) = w.ball(ids[3]) {
                    tops.push(b.z);
                }
                for l in &w.lumps {
                    highest = highest.max(l.z);
                    widest = widest.max((l.x - 400.0).abs());
                }
            });
            // 先撑一会儿再慢慢变矮，最后才掉下来
            let at = |seconds: f32| tops[(seconds * hz) as usize];
            assert!((at(0.15) - start).abs() < 2.0, "{hz}：先撑住");
            let sag = start - at(HOLDS + CRUSH * 0.85);
            assert!((12.0..90.0).contains(&sag), "{hz}：压扁了 {sag}");
            let low = tops.iter().copied().fold(f32::MAX, f32::min);
            let landed = tops.iter().position(|z| *z == low).unwrap();
            let rises = tops[..landed]
                .windows(2)
                .filter(|p| p[1] > p[0] + 0.3)
                .count();
            assert_eq!(rises, 0, "{hz}：一路往下，不往上弹");
            let float = spread(&tops[landed..]);
            assert!(float < 9.0, "{hz}：落稳以后不再浮起来 {float}");
            assert!(
                highest < start * 0.75,
                "{hz}：碎块不往上飞 {highest} / {start}"
            );
            assert!(widest < 80.0 * 2.4, "{hz}：碎块留在原地附近 {widest}");
            // 三个碎了，雪堆高了，最上面的落在雪堆上
            assert_eq!(w.balls.iter().filter(|b| ids.contains(&b.id)).count(), 1);
            assert!(
                w.surface(400.0) > w.natural(400.0) + 15.0,
                "{hz}：留下一堆雪"
            );
            assert!(w.lumps.len() > 20);
            h.wait(&mut w, 45.0, |_| {});
            assert!(
                w.lumps.is_empty() && w.heaps.is_empty() && !w.lively(),
                "{hz}"
            );
        }
    }

    #[test]
    fn a_hard_throw_breaks_what_it_hits_and_a_bump_does_not() {
        for (speed, broken) in [(260.0, false), (1250.0, true)] {
            let mut w = world();
            let (a, b) = (w.put(500.0, 46.0), w.put(300.0, 30.0));
            w.balls[1].state = State::On(a, 0.0);
            w.settle_towers();
            w.count_towers();
            let c = w.put(330.0, 24.0);
            let ball = w.balls.iter_mut().find(|x| x.id == c).unwrap();
            (ball.state, ball.z, ball.vx) = (State::Falling, ball.z + 12.0, speed);
            Hand::new(60.0).wait(&mut w, 1.5, |_| {});
            assert_eq!(
                (w.ball(a).is_none(), w.ball(b).is_none()),
                (broken, broken),
                "{speed}"
            );
        }
        // 只砸中头：头碎了，身子还在
        let mut w = world();
        let (a, b) = (w.put(500.0, 46.0), w.put(300.0, 30.0));
        w.balls[1].state = State::On(a, 0.0);
        w.settle_towers();
        w.count_towers();
        w.knock(b, 1100.0);
        Hand::new(60.0).wait(&mut w, 1.0, |_| {});
        assert!(w.ball(a).is_some_and(|b| b.alive.is_none()) && w.ball(b).is_none());
    }

    /// 提起下面的球，上面的一起走；只提头就只有头；摔得重才会碎
    #[test]
    fn a_snowman_can_be_carried_around_in_one_piece() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            let (a, b) = (w.put(300.0, 40.0), w.put(500.0, 26.0));
            h.stack(&mut w, b, a);
            h.wait(&mut w, 0.6, |_| {});
            assert_eq!(w.tower(a), [a, b]);
            let base = *w.ball(a).unwrap();
            h.press(&mut w, (base.x, base.z - 12.0));
            let mut apart = 0.0_f32;
            let mut path = Vec::new();
            for to in [(600.0, 60.0), (420.0, 240.0), (560.0, 90.0)] {
                h.go(&mut w, to, 0.7, |w| {
                    let (a, b) = (w.ball(a).unwrap(), w.ball(b).unwrap());
                    apart = apart.max((a.x - b.x).abs() / b.r);
                    path.push(b.x);
                    assert!(b.alive.is_some(), "{hz}：搬着走时还是雪人");
                });
            }
            assert!(apart < 0.5, "{hz}：没有散开 {apart}");
            assert_eq!(twitches(&path), 0, "{hz}");
            w.let_go();
            h.wait(&mut w, 1.0, |_| {});
            assert_eq!(w.tower(a), [a, b], "{hz}：放下还是雪人");
            let r = w.ball(a).unwrap().r;
            assert!((r - 40.0).abs() < 0.01, "{hz}：平移不会长大 {r}");
            // 只提头
            let head = *w.ball(b).unwrap();
            h.press(&mut w, (head.x, head.z));
            h.go(&mut w, (180.0, 300.0), 0.6, |_| {});
            w.let_go();
            h.wait(&mut w, 1.2, |_| {});
            assert_eq!(w.tower(a), [a], "{hz}：身子留在原地");
            assert_eq!(w.ball(b).unwrap().state, State::Ground);
        }
        for (speed, broken) in [(0.0, false), (-1300.0, true)] {
            let mut w = world();
            let (a, b) = (w.put(300.0, 40.0), w.put(300.0, 26.0));
            w.balls[1].state = State::On(a, 0.0);
            w.settle_towers();
            w.count_towers();
            let base = w.find(a).unwrap();
            (base.state, base.z, base.vz) = (State::Falling, base.z + 200.0, speed);
            Hand::new(60.0).wait(&mut w, 2.0, |_| {});
            assert_eq!(w.ball(b).is_none(), broken, "{speed}");
        }
    }

    /// 点一下不会把雪人拆了：它跳一跳、换顶帽子，还站在原地
    #[test]
    fn clicking_a_snowman_makes_it_cheer() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            w.still = false;
            let mut h = Hand::new(hz);
            let (a, b) = (w.put(300.0, 40.0), w.put(500.0, 26.0));
            h.stack(&mut w, b, a);
            h.wait(&mut w, 1.0, |_| {});
            for target in [a, b] {
                let (at, look) = (*w.ball(target).unwrap(), w.ball(b).unwrap().look);
                h.press(&mut w, (at.x, at.z));
                // 手指按下去时抖了一下
                w.pointer_to(at.x + 2.0, at.z - 1.0);
                h.wait(&mut w, 0.08, |_| {});
                w.let_go();
                assert_eq!(w.ball(b).unwrap().look, (look + 1) % LOOKS);
                let mut top = 0.0_f32;
                h.wait(&mut w, 0.6, |w| top = top.max(w.ball(b).unwrap().z));
                assert!(w.ball(b).unwrap().cheer > 0.0);
                h.wait(&mut w, 2.0, |_| {});
                let now = *w.ball(target).unwrap();
                assert_eq!(w.tower(a), [a, b], "{hz}");
                assert!(
                    (now.x - at.x).abs() < 1.0 && (now.z - at.z).abs() < 3.0,
                    "{hz}"
                );
                assert!(top > w.ball(b).unwrap().z + 12.0, "{hz}：跳起来了");
                assert_eq!(now.cheer, 0.0);
            }
        }
    }

    /// 不用对准：差不多在上面松手就叠好；叠上去会塌的不帮忙
    #[test]
    fn letting_go_roughly_above_is_enough_to_stack() {
        for hz in [30.0, 144.0] {
            for off in [-38.0, -20.0, 0.0, 25.0, 38.0] {
                let mut w = world();
                let mut h = Hand::new(hz);
                let (a, b) = (w.put(420.0, 44.0), w.put(150.0, 28.0));
                let ball = *w.ball(b).unwrap();
                h.press(&mut w, (ball.x, ball.z));
                h.go(&mut w, (150.0, 230.0), 0.4, |_| {});
                assert_eq!(w.landing(), None);
                h.go(&mut w, (420.0 + off, 190.0), 0.5, |_| {});
                h.wait(&mut w, 0.2, |_| {});
                assert_eq!(w.landing().map(|l| l.x), Some(420.0), "{hz} {off}");
                w.let_go();
                let mut path = Vec::new();
                h.wait(&mut w, 1.0, |w| path.push(w.ball(b).unwrap().z));
                assert_eq!(w.tower(a), [a, b], "{hz} {off}");
                assert_eq!(twitches(&path), 0);
            }
        }
        // 提得很高再松手也对得准，不会把下面的雪人砸坏
        let mut w = world();
        let mut h = Hand::new(60.0);
        let (a, b, c) = (w.put(420.0, 44.0), w.put(420.0, 32.0), w.put(150.0, 24.0));
        w.find(b).unwrap().state = State::On(a, 0.0);
        w.settle_towers();
        w.count_towers();
        let ball = *w.ball(c).unwrap();
        h.press(&mut w, (ball.x, ball.z));
        h.go(&mut w, (150.0, 640.0), 0.6, |_| {});
        h.go(&mut w, (440.0, 640.0), 0.6, |_| {});
        h.wait(&mut w, 0.2, |_| {});
        assert!(w.landing().is_some());
        w.let_go();
        h.wait(&mut w, 1.5, |_| {});
        assert_eq!(w.tower(a), [a, b, c]);
        // 太大的放不稳，不显示落点
        let mut w = world();
        let mut h = Hand::new(60.0);
        let (_, big) = (w.put(420.0, 30.0), w.put(150.0, 60.0));
        let ball = *w.ball(big).unwrap();
        h.press(&mut w, (ball.x, ball.z));
        h.go(&mut w, (150.0, 230.0), 0.4, |_| {});
        h.go(&mut w, (420.0, 190.0), 0.5, |_| {});
        h.wait(&mut w, 0.2, |_| {});
        assert_eq!(w.landing(), None);
    }

    /// 一只只是路过的手：去任务栏、从任务栏回来、横着扫过底边、停在雪里歇一会儿。什么都不会留下，摆好的东西也不会动
    #[test]
    fn a_passing_pointer_leaves_everything_alone() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            // 一个雪人，两个放好的雪球
            let (a, b) = (w.put(600.0, 40.0), w.put(600.0, 26.0));
            w.balls[1].state = State::On(a, 0.0);
            w.settle_towers();
            w.count_towers();
            let (c, d) = (w.put(180.0, 34.0), w.put(380.0, 20.0));
            for id in [c, d] {
                w.find(id).unwrap().handled = true;
            }
            h.wait(&mut w, 1.0, |_| {});
            let before: Vec<(u32, f32)> = w.balls.iter().map(|b| (b.id, b.x)).collect();
            let mut dice = World::new(0.0, 99);
            for i in 0..600 {
                let x = dice.between(10.0, 770.0);
                let to = match i % 6 {
                    // 去任务栏，再回到窗口里
                    0 | 2 => (x, dice.between(-60.0, -10.0)),
                    1 | 3 => (x, dice.between(120.0, 650.0)),
                    // 贴着底边甩过去
                    4 => (if h.at.0 < 390.0 { 760.0 } else { 20.0 }, 14.0),
                    // 停在雪里
                    _ => (x, dice.between(4.0, 24.0)),
                };
                if i % 6 == 4 {
                    let from = (h.at.0, 14.0);
                    h.wander(&mut w, from);
                    h.sweep(&mut w, to, (to.0 - from.0).abs() / 1700.0);
                    h.wander(&mut w, (x, 300.0));
                    continue;
                }
                h.wander(&mut w, to);
                if i % 6 == 5 {
                    for _ in 0..(hz * 0.6) as usize {
                        let (jx, jz) = (h.shake() * 1.5, h.shake() * 1.5);
                        w.pointer_to((to.0 + jx).round(), (to.1 + jz).round());
                        h.frame(&mut w);
                    }
                    h.wander(&mut w, (x, 300.0));
                }
                let ids: Vec<u32> = w.balls.iter().map(|b| b.id).collect();
                assert_eq!(ids, [a, b, c, d], "{hz}：第 {i} 次路过留下了雪球");
            }
            h.wait(&mut w, 2.0, |_| {});
            for (id, x) in before {
                let now = w.ball(id).unwrap().x;
                assert!((now - x).abs() < 0.5, "{hz}：{id} 被带跑了 {x} → {now}");
            }
            assert!((0..w.columns()).all(|i| w.column(i) > w.natural(i as f32 * STEP) * 0.8));
        }
    }

    /// 真的想玩时不费劲：慢慢推一段，或者来回拨两下
    #[test]
    fn pushing_on_purpose_always_works() {
        for hz in [30.0, 60.0, 144.0] {
            for speed in [150.0, 300.0, 500.0, 700.0, 900.0] {
                for way in [1.0, -1.0] {
                    let mut w = world();
                    let mut h = Hand::new(hz);
                    h.go(&mut w, (390.0, 200.0), 0.2, |_| {});
                    h.go(&mut w, (390.0, 14.0), 0.3, |_| {});
                    h.go(&mut w, (390.0 + way * 200.0, 14.0), 200.0 / speed, |_| {});
                    assert_eq!(w.balls.len(), 1, "{hz}：每秒 {speed} 推 200");
                    assert!((w.balls[0].x - 390.0) * way > 0.0);
                }
            }
            let mut w = world();
            let mut h = Hand::new(hz);
            h.go(&mut w, (390.0, 200.0), 0.2, |_| {});
            h.go(&mut w, (390.0, 14.0), 0.3, |_| {});
            for x in [420.0, 385.0, 425.0] {
                h.go(&mut w, (x, 14.0), 0.12, |_| {});
            }
            assert_eq!(w.balls.len(), 1, "{hz}：来回拨");
            // 拨得飞快也算
            let mut w = world();
            let mut h = Hand::new(hz);
            h.go(&mut w, (300.0, 200.0), 0.2, |_| {});
            h.go(&mut w, (300.0, 14.0), 0.3, |_| {});
            for x in [520.0, 280.0, 540.0, 260.0] {
                h.go(&mut w, (x, 14.0), 0.14, |_| {});
            }
            assert_eq!(w.balls.len(), 1, "{hz}：飞快地来回拨");
        }
    }

    /// 不按键，在雪里往前推：先拨一段，前面滚出一个球，越推越大，不堆成尖峰
    #[test]
    fn pushing_snow_rolls_a_ball_that_keeps_growing() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            h.go(&mut w, (90.0, 300.0), 0.3, |_| {});
            h.go(&mut w, (90.0, 16.0), 0.3, |_| {});
            assert!(w.balls.is_empty());
            let (mut x, mut z, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
            let mut peak = 0.0_f32;
            let mut first = 0.0;
            h.go(&mut w, (600.0, 16.0), 1.8, |w| {
                for i in 0..w.columns() {
                    peak = peak.max(w.column(i) - w.natural(i as f32 * STEP));
                }
                let hand = w.pointer.unwrap().0;
                if let Some(b) = w.balls.last() {
                    assert!(b.x > hand, "{hz}：球在鼠标前面");
                    x.push(b.x);
                    z.push(b.z);
                    sizes.push(b.r);
                } else {
                    first = hand - 90.0;
                }
            });
            assert_eq!(w.balls.len(), 1, "{hz}：一路推只有一个球");
            assert!(
                (90.0..135.0).contains(&first),
                "{hz}：走了 {first} 才团出来"
            );
            assert!(peak < 3.0, "{hz}：雪面不堆出尖峰 {peak}");
            assert!(
                sizes[0] < 20.0 && sizes[sizes.len() - 1] > 58.0,
                "{hz}：{sizes:?}"
            );
            assert!(sizes.windows(2).all(|p| p[1] >= p[0]), "{hz}：只会越来越大");
            assert_eq!((twitches(&x), twitches(&z)), (0, 0), "{hz}");
            // 离开以后从另一边靠上去接着推，还是它
            let (id, r) = (w.balls[0].id, w.balls[0].r);
            h.go(&mut w, (600.0, 330.0), 0.3, |_| {});
            h.go(&mut w, (775.0, 330.0), 0.3, |_| {});
            h.go(&mut w, (775.0, 16.0), 0.3, |_| {});
            h.go(&mut w, (200.0, 16.0), 1.8, |_| {});
            assert_eq!(w.balls.len(), 1, "{hz}");
            assert!(w.ball(id).unwrap().r > r + 12.0, "{hz}：推回来又长大了");
            h.go(&mut w, (200.0, 400.0), 0.3, |_| {});
            h.wait(&mut w, 40.0, |_| {});
            for i in 0..w.columns() {
                let (now, natural) = (w.column(i), w.natural(i as f32 * STEP));
                assert!(
                    (now - natural).abs() < 1.0,
                    "第 {i} 列还没恢复：{now} / {natural}"
                );
            }
            assert!(!w.lively(), "{hz}：恢复以后不再出帧");
        }
    }

    /// 来回推：始终是同一个球，一直变大，不瞬移、不抖
    #[test]
    fn sweeping_back_and_forth_keeps_growing_one_single_ball() {
        for hz in [30.0, 60.0, 144.0] {
            let mut w = world();
            let mut h = Hand::new(hz);
            h.go(&mut w, (150.0, 300.0), 0.3, |_| {});
            h.go(&mut w, (150.0, 16.0), 0.2, |_| {});
            let (mut x, mut sizes) = (Vec::new(), Vec::new());
            let mut most = 0;
            let ends = [
                420.0, 180.0, 520.0, 240.0, 610.0, 130.0, 560.0, 300.0, 640.0, 200.0, 600.0, 240.0,
            ];
            for to in ends {
                h.go(&mut w, (to, 16.0), 0.55, |w| {
                    most = most.max(w.balls.len());
                    if let Some(b) = w.balls.last() {
                        x.push(b.x);
                        sizes.push(b.r);
                    }
                });
            }
            assert_eq!(most, 1, "{hz}：只有一个球");
            assert!(sizes.windows(2).all(|p| p[1] >= p[0]), "{hz}：只会越来越大");
            let last = sizes[sizes.len() - 1];
            assert!(last > 100.0, "{hz}：{last}");
            assert_eq!(twitches(&x), 0, "{hz}");
            // 手最快每秒走一千多：球跟得上，但不会瞬移
            let jump = x
                .windows(2)
                .map(|p| (p[1] - p[0]).abs())
                .fold(0.0, f32::max);
            assert!(jump * hz < 5200.0, "{hz}：一帧走了 {jump}");
        }
    }

    /// 推着时按下就能提起来；放好的球，手从雪里走开时不会带着它跑；换个地方推会团出新的
    #[test]
    fn a_ball_that_was_put_down_stays_and_pushing_elsewhere_makes_another() {
        let mut w = world();
        let mut h = Hand::new(60.0);
        h.go(&mut w, (100.0, 300.0), 0.3, |_| {});
        h.go(&mut w, (100.0, 16.0), 0.2, |_| {});
        h.go(&mut w, (420.0, 16.0), 0.9, |_| {});
        assert_eq!(w.balls.len(), 1);
        let first = w.balls[0].id;
        w.grab(420.0, 16.0);
        assert!(w.holding(), "推着时按下就抓住它");
        h.go(&mut w, (430.0, 200.0), 0.3, |_| {});
        h.go(&mut w, (430.0, 20.0), 0.4, |_| {});
        h.wait(&mut w, 0.3, |_| {});
        w.let_go();
        h.wait(&mut w, 0.6, |_| {});
        let stays = w.ball(first).unwrap().x;
        // 贴着雪面慢慢走开：放好的不动，也不会马上又冒出一个
        h.go(&mut w, (350.0, 14.0), 0.4, |_| {});
        let now = w.ball(first).unwrap().x;
        assert!((now - stays).abs() < 1.0, "放好的没有动：{stays} → {now}");
        assert_eq!(w.balls.len(), 1);
        // 一直推下去才是要团第二个
        h.go(&mut w, (180.0, 14.0), 0.5, |_| {});
        assert_eq!(w.balls.len(), 2);
        // 按住别处的雪拖动，随时可以另外团一个
        h.go(&mut w, (690.0, 300.0), 0.4, |_| {});
        h.press(&mut w, (690.0, 16.0));
        h.go(&mut w, (720.0, 16.0), 0.2, |_| {});
        assert!(w.holding() && w.balls.len() == 3);
    }

    #[test]
    fn small_balls_stick_together_and_a_pushed_ball_can_be_picked_up() {
        let mut w = world();
        let mut h = Hand::new(60.0);
        let big = w.put(430.0, 50.0);
        h.go(&mut w, (270.0, 330.0), 0.3, |_| {});
        h.go(&mut w, (270.0, 16.0), 0.2, |_| {});
        // 刚团出来的还小，碰到大的：粘上去，接着推大的
        let mut path = Vec::new();
        h.go(&mut w, (480.0, 16.0), 1.0, |w| {
            path.push(w.ball(big).unwrap().x)
        });
        assert_eq!(w.balls.len(), 1, "粘成了一个");
        let b = *w.ball(big).unwrap();
        assert!(b.r > 52.0 && b.x > 490.0, "{b:?}");
        assert_eq!(twitches(&path), 0);
        // 推着的时候按下去，拿起来的就是它
        w.grab(480.0, 16.0);
        h.go(&mut w, (480.0, 380.0), 0.5, |_| {});
        h.wait(&mut w, 0.3, |_| {});
        assert!(w.holding() && w.ball(big).unwrap().z > 300.0);
    }

    /// 从上面移到球上是要去抓它，不能把它推跑；随手推出来又不要的小球会自己化掉
    #[test]
    fn reaching_for_a_ball_does_not_push_it_and_spare_ones_melt() {
        let mut w = world();
        let mut h = Hand::new(60.0);
        let id = w.put(400.0, 30.0);
        let b = *w.ball(id).unwrap();
        h.go(&mut w, (330.0, b.z + 6.0), 0.4, |_| {});
        h.go(&mut w, (b.x, b.z + 6.0), 0.4, |_| {});
        assert_eq!(w.ball(id).unwrap().x, b.x, "没有被推走");
        w.grab(b.x, b.z + 6.0);
        assert!(w.holding());
        w.let_go();
        w.balls.clear();
        h.go(&mut w, (300.0, 300.0), 0.3, |_| {});
        h.go(&mut w, (300.0, 14.0), 0.3, |_| {});
        for i in 0..14 {
            let to = if i % 2 == 0 { 330.0 } else { 300.0 };
            h.go(&mut w, (to, 14.0), 0.12, |_| {});
        }
        assert_eq!(w.balls.len(), 1);
        h.go(&mut w, (300.0, 400.0), 0.2, |_| {});
        if w.balls[0].r < SPARE {
            h.wait(&mut w, SPARE_STAYS + 6.0, |_| {});
            assert!(w.balls.is_empty(), "化掉了");
        }
    }

    #[test]
    fn a_pushed_ball_stops_at_a_snowman() {
        let mut w = world();
        let mut h = Hand::new(60.0);
        let (a, b) = (w.put(500.0, 40.0), w.put(300.0, 26.0));
        w.balls[1].state = State::On(a, 0.0);
        w.settle_towers();
        w.count_towers();
        h.go(&mut w, (120.0, 300.0), 0.3, |_| {});
        h.go(&mut w, (120.0, 18.0), 0.2, |_| {});
        let mut path = Vec::new();
        h.go(&mut w, (470.0, 16.0), 1.6, |w| {
            path.extend(w.balls.iter().filter(|x| x.id > b).map(|x| x.x));
        });
        assert_eq!(w.balls.len(), 3, "只推出来一个球");
        let ball = *w.balls.iter().find(|x| x.id > b).unwrap();
        assert!(ball.x + ball.r * 0.6 < 500.0, "停在雪人旁边：{}", ball.x);
        assert_eq!(twitches(&path), 0);
        assert_eq!(w.tower(a), [a, b], "雪人还站着");
        assert_eq!(w.ball(a).unwrap().x, 500.0, "推不动它");
    }

    #[test]
    fn a_ball_pushes_loose_balls_but_not_a_snowman() {
        let mut w = world();
        let mut h = Hand::new(60.0);
        let loose = w.put(300.0, 32.0);
        let mover = w.put(120.0, 40.0);
        let b = *w.ball(mover).unwrap();
        h.press(&mut w, (b.x, b.z));
        let mut path = Vec::new();
        h.go(&mut w, (420.0, b.z), 1.2, |w| {
            path.push(w.ball(loose).unwrap().x)
        });
        assert!(w.ball(loose).unwrap().x > 440.0, "被推着走");
        assert_eq!(twitches(&path), 0);
    }

    #[test]
    fn it_snows_until_nobody_has_moved_for_a_while() {
        let mut w = World::new(0.6, 3);
        w.resize(720.0, 600.0);
        w.step(1.0 / 60.0);
        assert!(w.flakes.len() >= 16);
        assert!(w.balls.iter().all(|b| b.alive.is_some()) && w.balls.len() == 2);
        for _ in 0..((FALLS_FOR + 60.0) * 20.0) as usize {
            w.step(0.05);
            w.take_changed();
        }
        assert!(w.flakes.is_empty() && !w.lively());
        w.pointer_to(300.0, 400.0);
        w.step(0.05);
        assert!(!w.flakes.is_empty());
    }

    #[test]
    fn wild_play_in_any_window_stays_sane_and_calms_down() {
        for seed in [11, 77, 4242] {
            let mut w = World::new(0.5, seed);
            w.resize(40.0, 30.0);
            for i in 0..1500 {
                let x = w.between(-200.0, 900.0);
                let z = w.between(-100.0, 500.0);
                match i % 9 {
                    0 => w.grab(x, z.min(20.0)),
                    4 => w.let_go(),
                    7 => w.pointer_gone(),
                    _ => w.pointer_to(x, z),
                }
                if i % 100 == 0 {
                    w.resize(40.0 + i as f32 * 0.6, 30.0 + i as f32 * 0.5);
                }
                w.step(0.02);
                let bad = w
                    .ground
                    .iter()
                    .find(|h| !(0.0..=HIGHEST + 1.0).contains(*h));
                assert!(bad.is_none(), "第 {i} 步：雪面高度 {bad:?}");
                assert!(w.balls.iter().all(|b| b.x.is_finite() && b.z.is_finite()));
                assert!(w.balls.iter().all(|b| b.r > 2.0 && b.r <= 125.0));
                assert!(w.balls.len() <= MAX_BALLS && w.bits.len() <= MAX_BITS);
                assert!(w.lumps.len() <= MAX_LUMPS && w.lumps.iter().all(|l| l.z.is_finite()));
            }
            w.pointer_gone();
            w.still = true;
            let h = Hand::new(60.0);
            h.wait(&mut w, 50.0, |_| {});
            let before: Vec<Ball> = w.balls.clone();
            h.wait(&mut w, 3.0, |_| {});
            assert_eq!(before, w.balls, "没人碰以后完全静止");
        }
    }
}
