// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面用到、FluentRS 还没有的控件，都经 `Ui::custom` 放进页面：
//! - [`EmojiView`]：内嵌 SVG（emoji、程序图标）按实际像素渲染；
//! - [`Hero`]：主页的大号居中文字（WinUI TitleLarge，40 / SemiBold），放不下自动换行；
//! - [`ActionInfoBar`]：带操作按钮的 InfoBar（WinUI InfoBar.ActionButton）；
//! - [`DodgeArena`]：愚人节会躲开指针的按钮。
use crate::emoji::{render_svg, Emoji, LOGO_SVG};
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::controls::Button;
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::infobar::{InfoBar, Severity as IbSeverity};
use fluent::text::Shaped;
use fluent::ui::{lr, lr_ceil, Ctx, Host, Input};
use fluent::vis::V;
use tiny_skia::{IntRect, Pixmap, PixmapPaint, Transform};

/// 把位图按整像素贴到画布上，只写画布当前的重绘区域（局部重绘与整帧重绘结果逐位一致）
fn blit(cv: &mut Canvas, pm: &Pixmap, x: i32, y: i32) {
    let (rx0, ry0, rx1, ry1) = cv.region_px();
    let x0 = x.max(rx0 as i32);
    let y0 = y.max(ry0 as i32);
    let x1 = (x + pm.width() as i32).min(rx1 as i32);
    let y1 = (y + pm.height() as i32).min(ry1 as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(r) = IntRect::from_xywh(x0 - x, y0 - y, (x1 - x0) as u32, (y1 - y0) as u32) else {
        return;
    };
    let Some(sub) = pm.clone_rect(r) else { return };
    cv.pm.draw_pixmap(
        x0,
        y0,
        sub.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

// ───────────────────────────── EmojiView ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Emoji(Emoji),
    Logo,
}

/// 内嵌 SVG 图片（正方形）。渲染结果按像素尺寸缓存，DPI 或图片变了才重新渲染。
pub struct EmojiView {
    pub picture: Picture,
    pub size: f32,
    rect: Rect,
    cache: Option<(Picture, u32, Option<Pixmap>)>,
}

impl EmojiView {
    pub fn new(picture: Picture, size: f32) -> EmojiView {
        EmojiView {
            picture,
            size,
            rect: Rect::default(),
            cache: None,
        }
    }
    fn key(&self) -> u64 {
        match self.picture {
            Picture::Emoji(e) => e as u64 + 1,
            Picture::Logo => 0,
        }
    }
}

impl Control for EmojiView {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (self.size, self.size)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn interactive(&self) -> bool {
        false
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect).f(self.size).u(self.key());
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let px = (self.size * cx.scale).round().max(1.0) as u32;
        let fresh = !matches!(&self.cache, Some((p, s, _)) if *p == self.picture && *s == px);
        if fresh {
            let pm = match self.picture {
                Picture::Emoji(e) => render_svg(e.svgz(), px),
                Picture::Logo => render_svg(LOGO_SVG, px),
            };
            self.cache = Some((self.picture, px, pm));
        }
        if let Some((_, _, Some(pm))) = &self.cache {
            let x = (self.rect.x * cv.scale - cv.off.0).round() as i32;
            let y = (self.rect.y * cv.scale - cv.off.1).round() as i32;
            blit(cv, pm, x, y);
        }
    }
}

// ───────────────────────────── Hero ─────────────────────────────

/// 大号居中文字（主页问候语）
pub struct Hero {
    pub text: String,
    pub size: f32,
    pub weight: u16,
    pub brush: &'static str,
    rect: Rect,
    lines: Vec<Shaped>,
    lay: (f32, String),
}

impl Hero {
    pub fn new(text: &str, size: f32, weight: u16, brush: &'static str) -> Hero {
        Hero {
            text: text.into(),
            size,
            weight,
            brush,
            rect: Rect::default(),
            lines: Vec::new(),
            lay: (-1.0, String::new()),
        }
    }
    pub fn set(&mut self, text: &str) {
        if self.text != text {
            self.text = text.into();
        }
    }
    fn layout(&mut self, cx: &Ctx, w: f32) {
        if self.lay.0 == w && self.lay.1 == self.text {
            return;
        }
        self.lines = cx
            .fonts
            .wrap(&self.text, self.size, self.weight, w.max(1.0));
        self.lay = (w, self.text.clone());
    }
}

impl Control for Hero {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.measure_w(cx, f32::INFINITY)
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let w = if avail.is_finite() { avail } else { 4096.0 };
        self.layout(cx, w);
        let (_, _, lh) = cx.fonts.line(self.size, self.weight);
        let tw = self.lines.iter().map(|l| l.width).fold(0.0f32, f32::max);
        (
            if avail.is_finite() {
                avail
            } else {
                lr_ceil(tw, cx.scale)
            },
            lr_ceil(lh * self.lines.len().max(1) as f32, cx.scale),
        )
    }
    fn wraps(&self) -> bool {
        true
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn interactive(&self) -> bool {
        false
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect)
            .s(&self.text)
            .f(self.size)
            .u(self.weight as u64)
            .s(self.brush);
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.layout(cx, self.rect.w);
        let (asc, _, lh) = cx.fonts.line(self.size, self.weight);
        let color = draw::col(cx, self.brush, 0xFF1A_1A1A);
        let s = cx.scale;
        for (i, l) in self.lines.iter().enumerate() {
            let x = self.rect.x + (self.rect.w - l.width) * 0.5;
            cx.fonts.draw(
                cv,
                l,
                lr(x, s),
                lr(self.rect.y + asc + lh * i as f32, s),
                color,
                None,
            );
        }
    }
}

// ───────────────────────────── ActionInfoBar ─────────────────────────────

/// 严重程度（与 `fluent::app::Severity` 对应）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

impl Tone {
    fn ib(self) -> IbSeverity {
        match self {
            Tone::Info => IbSeverity::Informational,
            Tone::Success => IbSeverity::Success,
            Tone::Warning => IbSeverity::Warning,
            Tone::Error => IbSeverity::Error,
        }
    }
}

/// WinUI InfoBar + ActionButton：点操作按钮 → `clicked()`；点关闭按钮 → `changed()`
pub struct ActionInfoBar {
    ib: InfoBar,
    act: Button,
    action: String,
    closed: bool,
    /// 点了关闭：淡出开始的时刻（淡出完才报告关闭）
    closing: Option<f64>,
    /// 开始关闭后已经请求过一次重建（让同一页上的内容拿到淡出开始的时刻）
    closing_announced: bool,
}

/// 信息栏关闭时的淡出时长
const CLOSE_FADE: f64 = 0.167;

impl ActionInfoBar {
    pub fn new() -> ActionInfoBar {
        ActionInfoBar {
            ib: InfoBar::new("", "", IbSeverity::Informational, 400.0),
            act: Button::new(""),
            action: String::new(),
            closed: false,
            closing: None,
            closing_announced: false,
        }
    }
    /// 写入内容；action 为空 = 没有操作按钮
    pub fn set(&mut self, title: &str, message: &str, tone: Tone, action: &str, closable: bool) {
        let sev = tone.ib();
        if self.ib.title != title
            || self.ib.message != message
            || self.ib.severity != sev
            || self.ib.closable != closable
        {
            let (w, r, open) = (self.ib.width, self.ib.rect, self.ib.open);
            self.ib = InfoBar::new(title, message, sev, w);
            self.ib.rect = r;
            self.ib.open = open;
            self.ib.closable = closable;
        }
        if self.action != action {
            self.action = action.into();
            self.act.text = action.into();
        }
    }
    fn has_action(&self) -> bool {
        !self.action.is_empty()
    }
    fn paint_inner(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.ib.paint(cv, cx);
        if self.has_action() && self.ib.action_rect.is_some() {
            self.act.paint(cv, cx);
        }
    }
}

impl Default for ActionInfoBar {
    fn default() -> Self {
        Self::new()
    }
}

impl ActionInfoBar {
    /// 开始关闭（淡出）的时刻；没在关闭时为 None
    pub fn closing_since(&self) -> Option<f64> {
        self.closing
    }
}

impl Control for ActionInfoBar {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.ib.action_size = if self.has_action() {
            Some(self.act.measure(cx))
        } else {
            None
        };
        self.ib.measure(cx)
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        if avail.is_finite() && (self.ib.width - avail).abs() > 0.5 {
            self.ib.width = avail;
        }
        self.measure(cx)
    }
    fn wraps(&self) -> bool {
        true
    }
    fn rect(&self) -> Rect {
        self.ib.rect
    }
    fn set_rect(&mut self, r: Rect) {
        if (self.ib.width - r.w).abs() > 0.5 {
            self.ib.width = r.w;
        }
        self.ib.place(r);
        if let Some(a) = self.ib.action_rect {
            self.act.rect = a;
        }
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if !self.ib.open {
            return;
        }
        let alpha = self
            .closing
            .map(|t0| 1.0 - ((cx.now - t0) / CLOSE_FADE).clamp(0.0, 1.0) as f32)
            .unwrap_or(1.0);
        if alpha >= 0.999 {
            self.paint_inner(cv, cx);
            return;
        }
        if alpha <= 0.001 {
            return;
        }
        // 淡出：先画到离屏画布，再按透明度贴回来
        let r = self.ib.rect;
        let s = cx.scale;
        let (pw, ph) = ((r.w * s).ceil() as u32 + 2, (r.h * s).ceil() as u32 + 2);
        let mut tmp = Canvas::new(pw, ph, s);
        let (saved, saved_act) = (self.ib.rect, self.act.rect);
        self.ib.place(Rect::new(0.0, 0.0, r.w, r.h));
        if let Some(a) = self.ib.action_rect {
            self.act.rect = a;
        }
        self.paint_inner(&mut tmp, cx);
        self.ib.place(saved);
        self.act.rect = saved_act;
        cv.draw_premul(
            tmp.pm.data(),
            pw,
            ph,
            Rect::new(r.x, r.y, pw as f32 / s, ph as f32 / s),
            alpha,
        );
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        self.ib.vis(v, cx.now);
        self.act.vis(v, cx.now);
        v.s(&self.action).f(self
            .closing
            .map(|t0| (((cx.now - t0) / CLOSE_FADE).clamp(0.0, 1.0) * 60.0).round() as f32)
            .unwrap_or(-1.0));
    }
    fn animating(&self, now: f64) -> bool {
        self.ib.close.animating(now) || self.act.animating(now) || self.closing.is_some()
    }
    fn pre_frame(&mut self, now: f64) -> bool {
        // 刚开始关闭：重建一次，让步骤条等一起淡出
        if self.closing.is_some() && !self.closing_announced {
            self.closing_announced = true;
            return true;
        }
        // 淡出播完：报告关闭（应用随后去掉它）
        if self.closing.is_some_and(|t0| now - t0 >= CLOSE_FADE) {
            self.closing = None;
            self.closed = true;
            self.ib.open = false;
            return true;
        }
        false
    }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        if !self.ib.open || self.closing.is_some() {
            return false;
        }
        let mut clicked = false;
        if self.has_action() && self.act.input(e) {
            clicked = true;
        }
        if self.ib.input(e) && self.closing.is_none() {
            // InfoBar 点关闭会立刻把自己设成隐藏：淡出期间保持显示，播完再隐藏并报告关闭
            self.ib.open = true;
            self.closing = Some(cx.now);
        }
        clicked
    }
    fn hit(&self, x: f32, y: f32) -> bool {
        self.ib.hit(x, y) || (self.has_action() && self.act.rect.contains(x, y))
    }
    fn interactive(&self) -> bool {
        self.ib.open
    }
    fn focusable(&self) -> bool {
        self.ib.open && self.has_action()
    }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.act.focused = f;
        self.act.kbd = kbd;
        if !f {
            self.act.input(&Input::Blur);
        }
    }
    fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.closed)
    }
}

// ───────────────────────────── DodgeArena ─────────────────────────────

/// 指针进入这个距离（DIP）后按钮开始躲
const NEAR: f32 = 44.0;
/// 发现指针靠近到真正跑开之间的反应时间：手够快就能在这之前按下并松开
const REACT_MOUSE: f64 = 0.13;
const REACT_TOUCH: f64 = 0.11;
/// 跑开的动画时长（减速）
const FLEE: f64 = 0.18;
/// 触屏时按钮主动换位置的间隔
const HOP: (f64, f64) = (0.55, 0.95);

#[derive(Clone, Copy, Debug)]
struct Flee {
    from: (f32, f32),
    to: (f32, f32),
    t0: f64,
}

/// 愚人节彩蛋：一块透明区域，主按钮在里面躲开鼠标和手指。
/// - 鼠标靠近后约 0.13 秒才跑开，手够快仍能点中；
/// - 触屏：手指落在按钮附近它立刻跑开，落在按钮上 0.11 秒后跑开，此后每隔约 0.75 秒自己换位置；
/// - 键盘（Tab 选中后按 Enter 或空格）照常可用。
pub struct DodgeArena {
    btn: Button,
    rect: Rect,
    height: f32,
    size: (f32, f32),
    pos: Option<(f32, f32)>,
    flee: Option<Flee>,
    pending: Option<f64>,
    next_hop: Option<f64>,
    rng: u32,
    now: f64,
}

impl DodgeArena {
    pub fn new(text: &str, height: f32, seed: u32) -> DodgeArena {
        DodgeArena {
            btn: Button::accent(text),
            rect: Rect::default(),
            height,
            size: (120.0, 32.0),
            pos: None,
            flee: None,
            pending: None,
            next_hop: None,
            rng: seed | 1,
            now: 0.0,
        }
    }
    pub fn set_text(&mut self, t: &str) {
        if self.btn.text != t {
            self.btn.text = t.into();
        }
    }
    /// 触屏模式下下一次自动换位置的时刻（页面据此安排下一次构建）
    pub fn next_hop(&self) -> Option<f64> {
        self.next_hop
    }
    /// 每次构建时调用：触屏模式到点就换位置
    pub fn tick(&mut self, now: f64) {
        self.now = self.now.max(now);
        if let Some(t) = self.next_hop {
            if now >= t && self.flee.is_none() {
                self.start_flee(now, None);
            }
        }
    }
    fn rand(&mut self) -> u32 {
        let mut v = self.rng;
        v ^= v << 13;
        v ^= v >> 17;
        v ^= v << 5;
        self.rng = v;
        v
    }
    fn home(&self) -> (f32, f32) {
        (((self.rect.w - self.size.0) * 0.5).max(0.0), 8.0)
    }
    fn offset_at(&self, now: f64) -> (f32, f32) {
        match self.flee {
            Some(f) => {
                let t = (((now - f.t0) / FLEE).clamp(0.0, 1.0)) as f32;
                let e = 1.0 - (1.0 - t).powi(3);
                (
                    f.from.0 + (f.to.0 - f.from.0) * e,
                    f.from.1 + (f.to.1 - f.from.1) * e,
                )
            }
            None => self.pos.unwrap_or_else(|| self.home()),
        }
    }
    fn button_rect(&self, now: f64) -> Rect {
        let (x, y) = self.offset_at(now);
        Rect::new(
            (self.rect.x + x).round(),
            (self.rect.y + y).round(),
            self.size.0,
            self.size.1,
        )
    }
    fn near(r: Rect, x: f32, y: f32, d: f32) -> bool {
        x >= r.x - d && x < r.right() + d && y >= r.y - d && y < r.bottom() + d
    }
    /// 跑到一个离指针（若有）足够远的随机位置
    fn start_flee(&mut self, now: f64, pointer: Option<(f32, f32)>) {
        let from = self.offset_at(now);
        let span = (
            (self.rect.w - self.size.0).max(0.0),
            (self.height - self.size.1).max(0.0),
        );
        let mut best = from;
        let mut best_d = -1.0f32;
        for _ in 0..24 {
            let x = (self.rand() % 10_000) as f32 / 10_000.0 * span.0;
            let y = (self.rand() % 10_000) as f32 / 10_000.0 * span.1;
            let r = Rect::new(self.rect.x + x, self.rect.y + y, self.size.0, self.size.1);
            let (cx, cy) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
            let d = match pointer {
                Some((px, py)) if Self::near(r, px, py, NEAR * 1.5) => -1.0,
                Some((px, py)) => ((cx - px).powi(2) + (cy - py).powi(2)).sqrt(),
                None => ((x - from.0).powi(2) + (y - from.1).powi(2)).sqrt(),
            };
            if d > best_d {
                best_d = d;
                best = (x, y);
            }
        }
        self.flee = Some(Flee {
            from,
            to: best,
            t0: now,
        });
        self.pending = None;
        // 跑开时取消按下：松开时已不在按钮上，不会触发点击
        self.btn.pressed = false;
        self.btn.over = false;
        if self.next_hop.is_some() {
            let gap = HOP.0 + (self.rand() % 1000) as f64 / 1000.0 * (HOP.1 - HOP.0);
            self.next_hop = Some(now + FLEE + gap);
        }
    }
    fn advance(&mut self, now: f64) {
        self.now = self.now.max(now);
        if let Some(t) = self.pending {
            if now >= t {
                self.start_flee(now, None);
            }
        }
        if let Some(f) = self.flee {
            if now >= f.t0 + FLEE {
                self.pos = Some(f.to);
                self.flee = None;
            }
        }
    }
}

impl Control for DodgeArena {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.size = self.btn.measure(cx);
        (self.size.0, self.height)
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        self.size = self.btn.measure(cx);
        (
            if avail.is_finite() {
                avail
            } else {
                self.size.0 * 4.0
            },
            self.height,
        )
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
        if let Some((x, y)) = self.pos {
            // 窗口变小时把按钮收回区域内
            self.pos = Some((
                x.min((r.w - self.size.0).max(0.0)),
                y.min((self.height - self.size.1).max(0.0)),
            ));
        }
        self.btn.rect = self.button_rect(self.now);
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.btn.rect = self.button_rect(cx.now);
        self.btn.paint(cv, cx);
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).r(self.button_rect(cx.now));
        self.btn.vis(v, cx.now);
        v.anim(self.flee.is_some(), cx.now);
    }
    fn animating(&self, now: f64) -> bool {
        self.flee.is_some() || self.pending.is_some() || self.btn.animating(now)
    }
    fn pre_frame(&mut self, now: f64) -> bool {
        self.advance(now);
        false
    }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        let now = cx.now;
        self.advance(now);
        self.btn.rect = self.button_rect(now);
        let br = self.btn.rect;
        let touch = fluent::app::touch_input();
        match *e {
            Input::Move(x, y) => {
                self.btn.input(e);
                if !touch
                    && self.flee.is_none()
                    && self.pending.is_none()
                    && Self::near(br, x, y, NEAR)
                {
                    self.pending = Some(now + REACT_MOUSE);
                }
                false
            }
            Input::Down(x, y, _) => {
                if touch && self.next_hop.is_none() {
                    // 进入触屏模式：之后按钮自己定时换位置
                    self.next_hop = Some(now + HOP.1);
                }
                if self.flee.is_none() && br.contains(x, y) {
                    self.btn.input(e);
                    if self.pending.is_none() {
                        self.pending = Some(now + if touch { REACT_TOUCH } else { REACT_MOUSE });
                    }
                } else if Self::near(br, x, y, NEAR * 2.0) {
                    self.start_flee(now, Some((x, y)));
                }
                false
            }
            Input::Up(..) => self.flee.is_none() && self.btn.input(e),
            Input::Leave | Input::Blur => {
                self.btn.input(e);
                false
            }
            Input::Key { .. } => self.btn.input(e),
            _ => false,
        }
    }
    fn focusable(&self) -> bool {
        true
    }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.btn.focused = f;
        self.btn.kbd = kbd;
        if !f {
            self.btn.input(&Input::Blur);
        }
    }
}

// ───────────────────────────── SettingsExpander ─────────────────────────────

/// WinUI / Community Toolkit SettingsExpander 样式的可折叠卡片：
/// 头部（标题、说明、右侧箭头）整行可点；展开后在同一张卡片里按行显示“名称 — 内容”，行间有分隔线。
/// 点击头部或按 Enter / 空格时 `clicked()` 为真，由应用切换 `open`。
pub struct SettingsExpander {
    title: String,
    description: String,
    rows: Vec<(String, String)>,
    open: bool,
    rect: Rect,
    hover: bool,
    pressed: bool,
    focus: bool,
    kbd: bool,
    lay: Option<ExpLayout>,
}

struct ExpLayout {
    width: f32,
    key: u64,
    title: Shaped,
    desc: Vec<Shaped>,
    header_h: f32,
    rows: Vec<(Vec<Shaped>, Vec<Shaped>, f32)>,
}

const EXP_PAD: f32 = 16.0;
const EXP_LABEL_W: f32 = 240.0;
const EXP_CHEVRON: f32 = 12.0;

impl SettingsExpander {
    pub fn new() -> SettingsExpander {
        SettingsExpander {
            title: String::new(),
            description: String::new(),
            rows: Vec::new(),
            open: false,
            rect: Rect::default(),
            hover: false,
            pressed: false,
            focus: false,
            kbd: false,
            lay: None,
        }
    }
    pub fn set(&mut self, title: &str, description: &str, rows: &[(String, String)], open: bool) {
        if self.title != title {
            self.title = title.into();
        }
        if self.description != description {
            self.description = description.into();
        }
        if self.rows.as_slice() != rows {
            self.rows = rows.to_vec();
        }
        self.open = open;
    }
    fn content_key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.title.hash(&mut h);
        self.description.hash(&mut h);
        self.rows.hash(&mut h);
        h.finish()
    }
    fn layout(&mut self, cx: &Ctx, w: f32) -> &ExpLayout {
        let key = self.content_key();
        let stale = self
            .lay
            .as_ref()
            .is_none_or(|l| l.width != w || l.key != key);
        if stale {
            let text_w = (w - EXP_PAD * 3.0 - EXP_CHEVRON).max(40.0);
            let title = cx.fonts.shape(&self.title, 14.0, 400);
            let desc = if self.description.is_empty() {
                Vec::new()
            } else {
                cx.fonts.wrap(&self.description, 12.0, 400, text_w)
            };
            let (_, _, lh14) = cx.fonts.line(14.0, 400);
            let (_, _, lh12) = cx.fonts.line(12.0, 400);
            let text_h = lh14 + lh12 * desc.len() as f32;
            let header_h = (text_h + 26.0).max(if desc.is_empty() { 48.0 } else { 62.0 });
            let label_w = EXP_LABEL_W.min((w - EXP_PAD * 2.0) * 0.4);
            let value_w = (w - EXP_PAD * 3.0 - label_w).max(40.0);
            let rows = self
                .rows
                .iter()
                .map(|(k, v)| {
                    let kl = cx.fonts.wrap(k, 14.0, 400, label_w);
                    let vl = cx.fonts.wrap(v, 14.0, 400, value_w);
                    let lines = kl.len().max(vl.len()).max(1) as f32;
                    let h = (lh14 * lines + 20.0).max(40.0);
                    (kl, vl, h)
                })
                .collect();
            self.lay = Some(ExpLayout {
                width: w,
                key,
                title,
                desc,
                header_h,
                rows,
            });
        }
        self.lay.as_ref().expect("layout")
    }
    fn header_rect(&self) -> Rect {
        let h = self.lay.as_ref().map_or(48.0, |l| l.header_h);
        Rect::new(self.rect.x, self.rect.y, self.rect.w, h)
    }
}

impl Default for SettingsExpander {
    fn default() -> Self {
        SettingsExpander::new()
    }
}

impl Control for SettingsExpander {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.measure_w(cx, f32::INFINITY)
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let w = if avail.is_finite() { avail } else { 600.0 };
        let open = self.open;
        let l = self.layout(cx, w);
        let mut h = l.header_h;
        if open {
            h += 1.0 + l.rows.iter().map(|r| r.2).sum::<f32>();
        }
        (w, lr_ceil(h, cx.scale))
    }
    fn wraps(&self) -> bool {
        true
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn focusable(&self) -> bool {
        true
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, _now: f64) {
        self.focus = focused;
        self.kbd = kbd;
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect)
            .s(&self.title)
            .s(&self.description)
            .u(self.content_key())
            .b(self.open)
            .b(self.hover)
            .b(self.pressed)
            .b(self.focus && self.kbd)
            .b(draw::is_dark(cx));
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        let hr = self.header_rect();
        match *e {
            Input::Move(x, y) => {
                self.hover = hr.contains(x, y);
                false
            }
            Input::Down(x, y, _) => {
                self.pressed = hr.contains(x, y);
                false
            }
            Input::Up(x, y) => {
                let hit = self.pressed && hr.contains(x, y);
                self.pressed = false;
                hit
            }
            Input::Leave | Input::Blur => {
                self.hover = false;
                self.pressed = false;
                false
            }
            // Enter / 空格
            Input::Key { vk, down: true, .. } if vk == 0x0D || vk == 0x20 => true,
            _ => false,
        }
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let r = self.rect;
        let open = self.open;
        let (hover, pressed, focus) = (self.hover, self.pressed, self.focus && self.kbd);
        self.layout(cx, r.w);
        let l = self.lay.as_ref().expect("layout");
        let bg = draw::col(cx, "CardBackgroundFillColorDefaultBrush", 0xB3FF_FFFF);
        let border = draw::col(cx, "CardStrokeColorDefaultBrush", 0x0F00_0000);
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let rad = 4.0;
        draw::panel(cv, r, rad, bg, border);
        // 头部：悬停 / 按下底色
        let hr = Rect::new(r.x, r.y, r.w, l.header_h);
        let state = if pressed {
            Some(draw::col(cx, "ControlFillColorTertiaryBrush", 0x4DF9_F9F9))
        } else if hover {
            Some(draw::col(cx, "ControlFillColorSecondaryBrush", 0x80F9_F9F9))
        } else {
            None
        };
        if let Some(c) = state {
            let inner = Rect::new(
                hr.x + 1.0,
                hr.y + 1.0,
                hr.w - 2.0,
                hr.h - if open { 1.0 } else { 2.0 },
            );
            draw::fill_rrect(cv, inner, rad - 1.0, c);
            if open {
                // 展开时头部下沿是直角
                draw::fill_rect(
                    cv,
                    Rect::new(inner.x, inner.bottom() - rad, inner.w, rad),
                    c,
                );
            }
        }
        // 标题与说明
        let (asc14, _, lh14) = cx.fonts.line(14.0, 400);
        let (asc12, _, lh12) = cx.fonts.line(12.0, 400);
        let text_h = lh14 + lh12 * l.desc.len() as f32;
        let mut y = hr.y + (hr.h - text_h) * 0.5;
        let x = hr.x + EXP_PAD;
        cx.fonts
            .draw(cv, &l.title, lr(x, s), lr(y + asc14, s), primary, None);
        y += lh14;
        for d in &l.desc {
            cx.fonts
                .draw(cv, d, lr(x, s), lr(y + asc12, s), secondary, None);
            y += lh12;
        }
        // 箭头：折叠向下，展开向上
        draw::chevron(
            cv,
            hr.right() - EXP_PAD - EXP_CHEVRON * 0.5,
            hr.y + hr.h * 0.5,
            EXP_CHEVRON,
            if open { 1 } else { 0 },
            1.0,
            primary,
        );
        if open {
            let hair = draw::hair(s);
            let mut ry = hr.bottom();
            draw::fill_rect(cv, Rect::new(r.x + 1.0, ry, r.w - 2.0, hair), border);
            ry += 1.0;
            let label_w = EXP_LABEL_W.min((r.w - EXP_PAD * 2.0) * 0.4);
            for (i, (kl, vl, h)) in l.rows.iter().enumerate() {
                if i > 0 {
                    draw::fill_rect(
                        cv,
                        Rect::new(r.x + EXP_PAD, ry, r.w - EXP_PAD * 2.0, hair),
                        border,
                    );
                }
                let ty = ry + 10.0;
                for (j, line) in kl.iter().enumerate() {
                    cx.fonts.draw(
                        cv,
                        line,
                        lr(r.x + EXP_PAD, s),
                        lr(ty + asc14 + lh14 * j as f32, s),
                        secondary,
                        None,
                    );
                }
                for (j, line) in vl.iter().enumerate() {
                    cx.fonts.draw(
                        cv,
                        line,
                        lr(r.x + EXP_PAD * 2.0 + label_w, s),
                        lr(ty + asc14 + lh14 * j as f32, s),
                        primary,
                        None,
                    );
                }
                ry += h;
            }
        }
        if focus {
            fluent::ui::paint_focus(cv, cx, hr, [0.0; 4], [rad; 4]);
        }
    }
}
