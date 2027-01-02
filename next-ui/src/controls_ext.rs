// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面自己的几个小控件（都按 WinUI 的样子画，颜色取 FluentRS 的主题资源）：
//!
//! - [`feedback_button`]：点了以后短暂显示“对号 + 完成文字”（如“已复制”“已同步”），约 2 秒后变回来；
//! - [`loading_state`]：加载中（居中的加载圈 + 标题 + 可选的一句说明，与空状态同样的组成）；
//! - [`icon`]：卡片左侧的图标（Segoe Fluent Icons 码位）；
//! - [`due`]：定时静默重读（代替“刷新”按钮）；
//! - [`empty_state`]：空状态 / 加载失败（图标 + 标题 + 可选的一句说明）；
//! - [`FitRows`]：表格高度按行数收紧，不留空白；行多时随窗口长高，窗口多大就显示多少行。
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::controls::Button;
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::prelude::*;
use fluent::progress::ProgressRing;
use fluent::ui::{lr, Ctx, Host, Input};
use fluent::vis::V;

/// 表格按行数和窗口定高度
pub trait FitRows {
    /// 窗口有空余就长高，最高到放得下全部行；窗口小时不矮于 `least`（行少时更矮），放不下的在表格里滚动。
    /// 一页只有第一个表格随窗口长高；对话框里的高度固定
    fn fit_rows(self, rows: usize, least: f32) -> Self;
}
impl FitRows for Resp<'_, '_, fluent::app::table::TableW> {
    fn fit_rows(self, rows: usize, least: f32) -> Self {
        self.height(table_h(rows, least))
            .stretch(table_h(rows, f32::INFINITY))
    }
}

/// 表格高度：表头 + 各行，超过 `max` 时在表格里滚动；没有数据时要放得下图标、标题和说明
fn table_h(rows: usize, max: f32) -> f32 {
    if rows == 0 {
        return fluent::app::table::TableW::EMPTY_HEIGHT.min(max);
    }
    (48.0 + rows as f32 * 40.0).min(max)
}

// ───────────────────────────── 完成反馈按钮 ─────────────────────────────

/// 完成状态保持多久（秒）
const HOLD: f64 = 2.0;
/// 内容切换的淡入淡出（ControlFastAnimationDuration）
const FADE: f64 = 0.167;
/// 对号（Segoe Fluent Icons CheckMark，随包矢量也有）
const CHECK: char = '\u{E73E}';
const ICON: f32 = 16.0;
const ICON_GAP: f32 = 8.0;

/// 点了以后短暂显示“对号 + 完成文字”，再变回原来的文字（WinUI Gallery 复制按钮的做法）。
/// 按钮外观与悬停、按下、焦点、禁用各状态由 FluentRS 的 Button 画（普通 / 强调色），内容由这里画：
/// 切换时旧内容淡出并上移，新内容从下方淡入；按钮宽度按两种内容里较宽的一种，切换时不跳动
pub struct FeedbackButton {
    btn: Button,
    accent: bool,
    label: String,
    done: String,
    done_at: Option<f64>,
    /// 完成状态开始淡入的时刻与开始淡出的时刻（连续点击时只延后淡出）
    shown_at: Option<f64>,
    until: f64,
    /// 点了就把这段文字放进剪贴板并显示完成（不经应用）
    copy: Option<String>,
    rect: Rect,
}

impl FeedbackButton {
    pub fn new(accent: bool) -> FeedbackButton {
        FeedbackButton {
            btn: if accent {
                Button::accent("")
            } else {
                Button::new("")
            },
            accent,
            label: String::new(),
            done: String::new(),
            done_at: None,
            shown_at: None,
            until: 0.0,
            copy: None,
            rect: Rect::default(),
        }
    }
    /// 文字与上次完成的时刻（应用保存，None = 没有完成过）
    pub fn set(&mut self, label: &str, done: &str, done_at: Option<f64>) {
        if self.label != label {
            self.label = label.into();
        }
        if self.done != done {
            self.done = done.into();
        }
        if done_at != self.done_at {
            if let Some(t) = done_at {
                self.mark_done(t);
            }
            self.done_at = done_at;
        }
    }
    /// 记一次完成：还在显示完成状态（含淡出途中）时不重新淡入，只把停留时间延长到这次之后
    fn mark_done(&mut self, t: f64) {
        let showing = self
            .shown_at
            .is_some_and(|s0| t >= s0 && t < self.until + FADE);
        if !showing {
            self.shown_at = Some(t);
        }
        self.until = t + HOLD;
    }
    /// 完成状态的进度：0 = 原来的文字，1 = 对号 + 完成文字
    fn phase(&self, now: f64) -> f32 {
        let Some(t0) = self.shown_at else { return 0.0 };
        if now < t0 {
            0.0
        } else if now < self.until {
            ((now - t0) / FADE).min(1.0) as f32
        } else if now < self.until + FADE {
            1.0 - ((now - self.until) / FADE) as f32
        } else {
            0.0
        }
    }
    /// 文字颜色（按钮各状态的 Foreground 资源）
    fn fg(&self, cx: &Ctx) -> u32 {
        let (key, fallback) = match (
            self.accent,
            self.btn.enabled,
            self.btn.pressed,
            self.btn.over,
        ) {
            (true, false, _, _) => ("AccentButtonForegroundDisabled", 0xFFFF_FFFF),
            (true, _, true, _) => ("AccentButtonForegroundPressed", 0xB3FF_FFFF),
            (true, _, _, true) => ("AccentButtonForegroundPointerOver", 0xFFFF_FFFF),
            (true, ..) => ("AccentButtonForeground", 0xFFFF_FFFF),
            (false, false, _, _) => ("ButtonForegroundDisabled", 0x5C00_0000),
            (false, _, true, _) => ("ButtonForegroundPressed", 0x9E00_0000),
            (false, _, _, true) => ("ButtonForegroundPointerOver", 0xE400_0000),
            (false, ..) => ("ButtonForeground", 0xE400_0000),
        };
        draw::col(cx, key, fallback)
    }
    fn content_w(cx: &Ctx, text: &str, icon: bool) -> f32 {
        draw::text_w(cx, text, 14.0, 400) + if icon { ICON + ICON_GAP } else { 0.0 }
    }
    #[allow(clippy::too_many_arguments)]
    fn paint_content(
        &self,
        cv: &mut Canvas,
        cx: &Ctx,
        text: &str,
        icon: bool,
        color: u32,
        alpha: f32,
        dy: f32,
    ) {
        if alpha <= 0.01 || text.is_empty() {
            return;
        }
        let r = self.rect;
        let lh = draw::line_h(cx, 14.0, 400);
        let w = Self::content_w(cx, text, icon);
        let mut x = r.x + (r.w - w) * 0.5;
        let c = draw::alpha(color, alpha);
        if icon {
            draw::glyph(cv, cx, CHECK, x, r.y + (r.h - ICON) * 0.5 + dy, ICON, c);
            x += ICON + ICON_GAP;
        }
        draw::text(cv, cx, text, x, r.y + (r.h - lh) * 0.5 + dy, 14.0, 400, c);
    }
}

impl Control for FeedbackButton {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.btn.text.clear();
        let (bw, bh) = self.btn.measure(cx);
        let content =
            Self::content_w(cx, &self.label, false).max(Self::content_w(cx, &self.done, true));
        (lr(bw + content.ceil(), cx.scale), bh)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
        self.btn.rect = r;
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.btn.text.clear();
        self.btn.rect = self.rect;
        self.btn.paint(cv, cx);
        let p = self.phase(cx.now);
        let fg = self.fg(cx);
        self.paint_content(cv, cx, &self.label, false, fg, 1.0 - p, -4.0 * p);
        self.paint_content(cv, cx, &self.done, true, fg, p, 4.0 * (1.0 - p));
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect)
            .s(&self.label)
            .s(&self.done)
            .f((self.phase(cx.now) * 64.0).round());
        self.btn.vis(v, cx.now);
        v.anim(self.animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool {
        self.btn.animating(now)
            || self
                .shown_at
                .is_some_and(|t| now >= t && now < self.until + FADE + 0.05)
    }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        self.btn.rect = self.rect;
        let clicked = self.btn.input(e);
        if clicked {
            if let Some(text) = &self.copy {
                (host.clip_set)(text);
                self.mark_done(cx.now);
            }
        }
        clicked
    }
    fn focusable(&self) -> bool {
        self.btn.enabled
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, _now: f64) {
        self.btn.focused = focused;
        self.btn.kbd = focused && kbd;
    }
    fn is_enabled(&self) -> bool {
        self.btn.enabled
    }
    fn set_enabled(&mut self, e: bool) {
        self.btn.enabled = e;
        if !e {
            self.btn.over = false;
            self.btn.pressed = false;
        }
    }
}

/// 同 [`feedback_button`]，指定宽度（一组按钮一样宽）
#[track_caller]
pub fn feedback_button_sized(
    ui: &mut Ui,
    label: &str,
    done: &str,
    accent: bool,
    enabled: bool,
    done_at: Option<f64>,
    width: f32,
) -> bool {
    ui.custom(
        move || FeedbackButton::new(accent),
        |w| w.set(label, done, done_at),
    )
    .width(width)
    .enabled(enabled)
    .clicked()
}

/// 复制按钮：点了直接把 `text` 放进剪贴板，并短暂显示“对号 + 已复制”（不需要后端，PE 端也能用）
#[track_caller]
pub fn copy_button(ui: &mut Ui, label: &str, done: &str, text: &str) -> bool {
    ui.custom(
        || FeedbackButton::new(false),
        |w| {
            w.set(label, done, None);
            if w.copy.as_deref() != Some(text) {
                w.copy = Some(text.to_string());
            }
        },
    )
    .clicked()
}

/// 放一个完成反馈按钮，返回这次构建是否被点了。`done_at`：上次完成的时刻（应用自己保存，点完并成功后设成 `ui.now()`）
#[track_caller]
pub fn feedback_button(
    ui: &mut Ui,
    label: &str,
    done: &str,
    accent: bool,
    enabled: bool,
    done_at: Option<f64>,
) -> bool {
    ui.custom(
        move || FeedbackButton::new(accent),
        |w| w.set(label, done, done_at),
    )
    .enabled(enabled)
    .clicked()
}

// ───────────────────────────── 空状态 ─────────────────────────────

const EMPTY_ICON: f32 = 40.0;
/// 没有对应字形时（Win7 / 8.1 / PE 没有图标字体，随包矢量也没有）改用 Info
const FALLBACK_ICON: char = '\u{E946}';

/// 空状态 / 加载失败：居中的图标 + 标题 + 可选的一句说明（与经典界面的 empty_state 相同的组成）
pub struct EmptyState {
    glyph: char,
    title: String,
    subtitle: String,
    rect: Rect,
}

impl EmptyState {
    pub fn new() -> EmptyState {
        EmptyState {
            glyph: FALLBACK_ICON,
            title: String::new(),
            subtitle: String::new(),
            rect: Rect::default(),
        }
    }
    pub fn set(&mut self, glyph: char, title: &str, subtitle: &str) {
        self.glyph = glyph;
        if self.title != title {
            self.title = title.into();
        }
        if self.subtitle != subtitle {
            self.subtitle = subtitle.into();
        }
    }
    fn text_w(&self, avail: f32) -> f32 {
        avail.clamp(1.0, 520.0)
    }
    fn height(&self, cx: &Ctx, avail: f32) -> f32 {
        let title_h = draw::line_h(cx, 20.0, 600);
        let sub = if self.subtitle.is_empty() {
            0.0
        } else {
            let lines = cx
                .fonts
                .wrap(&self.subtitle, 14.0, 400, self.text_w(avail))
                .len();
            4.0 + lines as f32 * draw::line_h(cx, 14.0, 400)
        };
        24.0 + EMPTY_ICON + 12.0 + title_h + sub + 16.0
    }
}

impl Default for EmptyState {
    fn default() -> Self {
        EmptyState::new()
    }
}

impl Control for EmptyState {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        (1.0, self.height(cx, 520.0))
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let w = if avail.is_finite() { avail } else { 520.0 };
        (w, self.height(cx, w))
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
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let r = self.rect;
        let s = cx.scale;
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let mut y = r.y + 24.0;
        let ix = r.x + (r.w - EMPTY_ICON) * 0.5;
        if !draw::glyph(cv, cx, self.glyph, ix, y, EMPTY_ICON, secondary) {
            draw::glyph(cv, cx, FALLBACK_ICON, ix, y, EMPTY_ICON, secondary);
        }
        y += EMPTY_ICON + 12.0;
        let tw = draw::text_w(cx, &self.title, 20.0, 600);
        draw::text(
            cv,
            cx,
            &self.title,
            r.x + (r.w - tw) * 0.5,
            y,
            20.0,
            600,
            primary,
        );
        y += draw::line_h(cx, 20.0, 600) + 4.0;
        if !self.subtitle.is_empty() {
            let (asc, _, lh) = cx.fonts.line(14.0, 400);
            for line in cx.fonts.wrap(&self.subtitle, 14.0, 400, self.text_w(r.w)) {
                let x = r.x + (r.w - line.width) * 0.5;
                cx.fonts
                    .draw(cv, &line, lr(x, s), lr(y, s) + asc, secondary, None);
                y += lh;
            }
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect)
            .u(self.glyph as u64)
            .s(&self.title)
            .s(&self.subtitle);
    }
}

/// 放一个空状态（占满宽度、内容居中）
#[track_caller]
pub fn empty_state(ui: &mut Ui, glyph: char, title: &str, subtitle: &str) {
    ui.custom(EmptyState::new, |w| w.set(glyph, title, subtitle))
        .fill();
}

/// 定时静默重读（代替“刷新”按钮）：到点且没在读时返回 true（调用方开始重读，并在读完时把 `next` 设成下一次的时刻），
/// 同时安排在到点时再构建一次
pub fn due(ui: &mut Ui, next: &mut f64, loading: bool, interval: f64) -> bool {
    let now = ui.now();
    if loading {
        // 读完时后台会触发构建；读得久时不必反复构建
        return false;
    }
    if now >= *next {
        *next = now + interval;
        ui.refresh_after(interval);
        return true;
    }
    ui.refresh_after((*next - now).clamp(0.05, interval));
    false
}

// ───────────────────────────── 无边框的图标按钮 ─────────────────────────────

/// 没有底色和边框的小图标按钮（SubtleButtonStyle）：平时只有图标，指针移上去才有底。用在列表的一行里
pub struct QuietButton {
    glyph: char,
    /// 按钮边长与图标大小
    size: f32,
    glyph_size: f32,
    rect: Rect,
    enabled: bool,
    over: bool,
    pressed: bool,
    focused: bool,
    kbd: bool,
}

const QUIET: f32 = 28.0;
/// 标题栏一类窄的地方用的小号
const QUIET_SMALL: f32 = 24.0;

impl QuietButton {
    fn new(glyph: char, size: f32) -> QuietButton {
        QuietButton {
            glyph,
            size,
            glyph_size: if size < QUIET { 12.0 } else { 14.0 },
            rect: Rect::default(),
            enabled: true,
            over: false,
            pressed: false,
            focused: false,
            kbd: false,
        }
    }
}

impl Control for QuietButton {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (self.size, self.size)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn bounds(&self) -> Rect {
        fluent::vis::inflate(self.rect, 3.0)
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let rect = draw::snap(self.rect, cx.scale);
        let fill = match (self.enabled, self.over, self.pressed) {
            (true, true, true) => Some(("SubtleFillColorTertiaryBrush", 0x0600_0000)),
            (true, true, false) => Some(("SubtleFillColorSecondaryBrush", 0x0900_0000)),
            _ => None,
        };
        if let Some((key, color)) = fill {
            draw::fill_rrect(cv, rect, 4.0, draw::col(cx, key, color));
        }
        let ink = if self.enabled {
            draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000)
        } else {
            draw::col(cx, "TextFillColorDisabledBrush", 0x5C00_0000)
        };
        let inset = (self.size - self.glyph_size) * 0.5;
        draw::glyph(
            cv,
            cx,
            self.glyph,
            rect.x + inset,
            rect.y + inset,
            self.glyph_size,
            ink,
        );
        if self.focused && self.kbd {
            fluent::ui::paint_focus(cv, cx, rect, [-2.0; 4], [4.0; 4]);
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect)
            .u(u64::from(self.glyph as u32))
            .b(self.enabled)
            .b(self.over)
            .b(self.pressed)
            .b(self.focused && self.kbd);
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        match *e {
            Input::Move(x, y) => self.over = self.rect.contains(x, y),
            Input::Leave => self.over = false,
            Input::Down(x, y, _) => self.pressed = self.enabled && self.rect.contains(x, y),
            Input::Up(x, y) => {
                return std::mem::take(&mut self.pressed) && self.rect.contains(x, y);
            }
            Input::Key {
                vk: 0x0D | 0x20,
                down: true,
                ..
            } => return self.enabled,
            _ => {}
        }
        false
    }
    fn focusable(&self) -> bool {
        self.enabled
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, _now: f64) {
        self.focused = focused;
        self.kbd = kbd;
        if !focused {
            self.pressed = false;
        }
    }
    fn is_enabled(&self) -> bool {
        self.enabled
    }
    fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.pressed = false;
        }
    }
}

/// 无边框的图标按钮；返回有没有被点
#[track_caller]
pub fn quiet_button(ui: &mut Ui, glyph: char, tip: &str, enabled: bool) -> bool {
    ui.custom(|| QuietButton::new(glyph, QUIET), |w| w.glyph = glyph)
        .tooltip(tip)
        .enabled(enabled)
        .clicked()
}

/// 同 [`quiet_button`]，小号：小窗口的标题那一行用
#[track_caller]
pub fn quiet_button_small(ui: &mut Ui, glyph: char, tip: &str, enabled: bool) -> bool {
    ui.custom(|| QuietButton::new(glyph, QUIET_SMALL), |w| w.glyph = glyph)
        .tooltip(tip)
        .enabled(enabled)
        .clicked()
}

// ───────────────────────────── 加载中 ─────────────────────────────

/// 加载中：居中的加载圈 + 标题 + 可选的一句说明（与空状态同样的位置与字号）
pub struct LoadingState {
    /// 第一次排版的时刻：0.3 秒内读完就不显示加载中，免得切页时闪一下
    born: Option<f64>,
    ring: ProgressRing,
    title: String,
    subtitle: String,
    rect: Rect,
}

impl Default for LoadingState {
    fn default() -> Self {
        LoadingState::new()
    }
}

impl LoadingState {
    pub fn new() -> LoadingState {
        let mut ring = ProgressRing::new(true);
        ring.size = Some(EMPTY_ICON);
        ring.start(0.0);
        LoadingState {
            born: None,
            ring,
            title: String::new(),
            subtitle: String::new(),
            rect: Rect::default(),
        }
    }
    pub fn set(&mut self, title: &str, subtitle: &str) {
        if self.title != title {
            self.title = title.into();
        }
        if self.subtitle != subtitle {
            self.subtitle = subtitle.into();
        }
    }
    fn height(&self, cx: &Ctx, avail: f32) -> f32 {
        let sub = if self.subtitle.is_empty() {
            0.0
        } else {
            let lines = cx
                .fonts
                .wrap(&self.subtitle, 14.0, 400, avail.clamp(1.0, 520.0))
                .len();
            4.0 + lines as f32 * draw::line_h(cx, 14.0, 400)
        };
        24.0 + EMPTY_ICON + 12.0 + draw::line_h(cx, 20.0, 600) + sub + 16.0
    }
}

impl Control for LoadingState {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        (1.0, self.height(cx, 520.0))
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let born = *self.born.get_or_insert(cx.now);
        let w = if avail.is_finite() { avail } else { 520.0 };
        if cx.now - born < LOADING_DELAY {
            return (w, 0.0);
        }
        (w, self.height(cx, w))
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
    fn animating(&self, _now: f64) -> bool {
        true
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if self.born.is_some_and(|t| cx.now - t < LOADING_DELAY) {
            return;
        }
        let r = self.rect;
        let s = cx.scale;
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let mut y = r.y + 24.0;
        self.ring.rect = Rect::new(r.x + (r.w - EMPTY_ICON) * 0.5, y, EMPTY_ICON, EMPTY_ICON);
        self.ring.paint(cv, cx);
        y += EMPTY_ICON + 12.0;
        let tw = draw::text_w(cx, &self.title, 20.0, 600);
        draw::text(
            cv,
            cx,
            &self.title,
            r.x + (r.w - tw) * 0.5,
            y,
            20.0,
            600,
            primary,
        );
        y += draw::line_h(cx, 20.0, 600) + 4.0;
        if !self.subtitle.is_empty() {
            let (asc, _, lh) = cx.fonts.line(14.0, 400);
            for line in cx
                .fonts
                .wrap(&self.subtitle, 14.0, 400, r.w.clamp(1.0, 520.0))
            {
                let x = r.x + (r.w - line.width) * 0.5;
                cx.fonts
                    .draw(cv, &line, lr(x, s), lr(y, s) + asc, secondary, None);
                y += lh;
            }
        }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect)
            .s(&self.title)
            .s(&self.subtitle)
            .b(self.born.is_some_and(|t| cx.now - t >= LOADING_DELAY))
            .f((cx.now * 60.0).floor() as f32);
    }
}

/// 加载中出现前的等待（秒）
const LOADING_DELAY: f64 = 0.3;

/// 放一个加载中（占满宽度、内容居中）
#[track_caller]
pub fn loading_state(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.custom(LoadingState::new, |w| w.set(title, subtitle))
        .fill();
    // 等待结束时重新排版，让加载中出现（等待期间它不占位置）
    ui.refresh_after(LOADING_DELAY + 0.02);
}

// ───────────────────────────── 图标 ─────────────────────────────

/// 卡片左侧的图标（20 DIP，与 Community Toolkit SettingsCard 的 HeaderIcon 相同大小）
pub struct GlyphIcon {
    glyph: char,
    size: f32,
    rect: Rect,
}

const ICON_SIZE: f32 = 20.0;

impl Default for GlyphIcon {
    fn default() -> Self {
        GlyphIcon {
            glyph: FALLBACK_ICON,
            size: ICON_SIZE,
            rect: Rect::default(),
        }
    }
}

impl Control for GlyphIcon {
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
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let c = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let r = self.rect;
        draw::glyph(
            cv,
            cx,
            self.glyph,
            r.x,
            r.y + (r.h - self.size) * 0.5,
            self.size,
            c,
        );
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect).u(self.glyph as u64).f(self.size);
    }
}

/// 放一个图标（卡片左侧）
#[track_caller]
pub fn icon(ui: &mut Ui, glyph: char) {
    ui.custom(GlyphIcon::default, |w| w.glyph = glyph);
}

/// 放一个图标，大小自己定（和一行文字并排时用 16）
#[track_caller]
pub fn icon_sized(ui: &mut Ui, glyph: char, size: f32) {
    ui.custom(GlyphIcon::default, |w| {
        w.glyph = glyph;
        w.size = size;
    });
}

/// 表格列宽：放得下表头（含排序箭头的位置）和这一列最长的内容，不小于 `min`、不大于 `max`。
/// 换成英文等较长的语言时，表头和“未加密”“系统所在分区”这类文字不再被截断
pub fn fit_col<'v>(
    ui: &Ui,
    header: &str,
    values: impl Iterator<Item = &'v str>,
    min: f32,
    max: f32,
) -> f32 {
    let fonts = &ui.cx.fonts;
    let mut w = fonts.shape(header, 14.0, 400).width + 44.0;
    for v in values {
        w = w.max(fonts.shape(v, 14.0, 400).width + 28.0);
    }
    w.clamp(min, max.max(min)).ceil()
}

/// 下拉框的宽度：放得下最长的一项，不小于 `min`。文字左边 12，右边的箭头 38，再加边框
pub fn fit_select(ui: &Ui, labels: &[&str], min: f32) -> f32 {
    let width = |label: &&str| ui.cx.fonts.shape(label, 14.0, 400).width;
    let widest = labels.iter().map(width).fold(0.0, f32::max);
    (widest + 54.0).max(min).ceil()
}

/// 表单分成几段网格时，每一段的名称列都用它：宽度是这些名称里最长的，各段的输入框左边才对得齐
pub fn label_col(ui: &Ui, labels: &[&str]) -> Col {
    let width = |label: &&str| ui.cx.fonts.shape(label, 14.0, 400).width;
    Col::Px(labels.iter().map(width).fold(0.0, f32::max).ceil())
}

/// 正文里的链接，返回有没有点。链接的文字左边有 4 的留白（鼠标移上去时的底色要用），放在一行的开头时会比上下的
/// 文字缩进一点，这里抵消掉
#[track_caller]
pub fn text_link(ui: &mut Ui, text: &str) -> bool {
    ui.link(text).margin([-4.0, 0.0, 0.0, 0.0]).clicked()
}

// ───────────────────────────── 分类按钮 ─────────────────────────────

/// 一排按钮里选一个，放不下就换行：选中的是强调色，其余是普通按钮。用来切换同一页里的分类
/// （高级选项的分组、在线下载的软件分类）。返回这次有没有换
#[track_caller]
pub fn choices<L: AsRef<str>>(ui: &mut Ui, selected: &mut usize, labels: &[L]) -> bool {
    let before = *selected;
    ui.wrap(|ui| {
        for (i, label) in labels.iter().enumerate() {
            let clicked = ui.keyed(i, |ui| {
                // 同一个控件换样式，不是换控件：键盘焦点留在原处
                let button = ui.button(label.as_ref());
                let button = if i == before {
                    button.primary()
                } else {
                    button
                };
                button.clicked()
            });
            if clicked {
                *selected = i;
            }
        }
    });
    *selected != before
}

// ───────────────────────────── 侧向导航 ─────────────────────────────

const SIDE_ITEM_H: f32 = 36.0;
const SIDE_GAP: f32 = 4.0;
/// 选中指示条 3×16（与 NavigationView 的 SelectionIndicator 相同）
const PILL: (f32, f32) = (3.0, 16.0);
/// 选中指示条的动画：与导航栏完全相同（NavigationView.cpp PlayIndicatorAnimations：0.6 秒，在三分之一处换到新条目，
/// 先拉长、后收缩；拉伸的起点在 0.2 秒时换边）
const PILL_TIME: f64 = 0.6;
const PILL_STEP: f32 = 0.333;
const PILL_CENTER: f64 = 0.2;
const PILL_STRETCH: [f32; 4] = [0.9, 0.1, 1.0, 0.2];
const PILL_SETTLE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// 悬停、按下、选中底色的过渡（BrushTransition 0.083 秒）
const FILL_TIME: f64 = 0.083;

/// 正在播放的指示条动画
#[derive(Clone, Copy)]
struct PillMove {
    from: usize,
    to: usize,
    t0: f64,
    /// 右边的内容要先排版，那一帧会比较慢：再等一帧才开始计时，不吃掉动画的开头
    wait: u8,
}

/// 页面或对话框里的侧向分类列表：样子、选中条动画与导航栏的条目相同。↑↓、Home、End 切换
pub struct SideNav {
    labels: Vec<String>,
    selected: usize,
    hover: Option<usize>,
    pressed: Option<usize>,
    focused: bool,
    kbd: bool,
    changed: bool,
    /// 用户点中的分类（构建时取走；不受 take_changed 影响）
    pick: Option<usize>,
    moving: Option<PillMove>,
    fills: Vec<fluent::anim::BrushTrans>,
    rect: Rect,
}

impl SideNav {
    pub fn new() -> Self {
        Self {
            labels: Vec::new(),
            selected: 0,
            hover: None,
            pressed: None,
            focused: false,
            kbd: false,
            changed: false,
            pick: None,
            moving: None,
            fills: Vec::new(),
            rect: Rect::default(),
        }
    }
    fn set(&mut self, labels: &[String], selected: usize) {
        if self.labels != labels {
            self.labels = labels.to_vec();
            self.fills.clear();
        }
        let selected = selected.min(self.labels.len().saturating_sub(1));
        if selected != self.selected {
            // 应用自己换了选中项（例如数据变了）：直接到位
            self.selected = selected;
            self.moving = None;
        }
    }
    fn choose(&mut self, index: usize) -> bool {
        if index == self.selected || index >= self.labels.len() {
            return false;
        }
        self.moving = Some(PillMove {
            from: self.selected,
            to: index,
            t0: 0.0,
            wait: 2,
        });
        self.selected = index;
        self.pick = Some(index);
        self.changed = true;
        true
    }
    fn item_rect(&self, i: usize) -> Rect {
        Rect::new(
            self.rect.x,
            self.rect.y + i as f32 * (SIDE_ITEM_H + SIDE_GAP),
            self.rect.w,
            SIDE_ITEM_H,
        )
    }
    fn at(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.labels.len()).find(|&i| self.item_rect(i).contains(x, y))
    }
    /// 一条指示条：`offset`、`stretch`、`pivot` 是它相对条目的位移、纵向拉伸与拉伸中心；动画中只在自己的条目里可见
    #[allow(clippy::too_many_arguments)]
    fn paint_pill(
        &self,
        cv: &mut Canvas,
        cx: &Ctx,
        index: usize,
        offset: f32,
        stretch: f32,
        pivot: f32,
        opacity: f32,
        clip: bool,
    ) {
        if opacity <= 0.0 || index >= self.labels.len() {
            return;
        }
        let item = self.item_rect(index);
        let y = lr(item.y + (item.h - PILL.1) * 0.5, cx.scale) + offset + pivot * (1.0 - stretch);
        let bar = Rect::new(lr(item.x, cx.scale), y, PILL.0, PILL.1 * stretch);
        let bar = if clip {
            let (top, bottom) = (bar.y.max(item.y), bar.bottom().min(item.bottom()));
            Rect::new(bar.x, top, bar.w, bottom - top)
        } else {
            bar
        };
        let color = draw::alpha(draw::accent(cx), opacity);
        draw::fill_rrect(cv, bar, PILL.0 * 0.5, color);
    }
    fn paint_indicator(&self, cv: &mut Canvas, cx: &Ctx) {
        let active = self
            .moving
            .filter(|m| cx.anim && (m.wait > 0 || cx.now - m.t0 < PILL_TIME));
        let Some(m) = active else {
            self.paint_pill(cv, cx, self.selected, 0.0, 1.0, 0.0, 1.0, false);
            return;
        };
        let elapsed = if m.wait > 0 { 0.0 } else { cx.now - m.t0 };
        let p = (elapsed / PILL_TIME) as f32;
        let distance = self.item_rect(m.to).y - self.item_rect(m.from).y;
        let ease = fluent::anim::bezier_ease;
        // (位移, 拉伸, 拉伸中心, 不透明度)
        let shape = |from: f32, to: f32, leaving: bool| {
            let longest = (to - from).abs() / PILL.1 + 1.0;
            let first = p < PILL_STEP;
            let stretch = if first {
                1.0 + (longest - 1.0) * ease(PILL_STRETCH, p / PILL_STEP)
            } else {
                longest + (1.0 - longest) * ease(PILL_SETTLE, (p - PILL_STEP) / (1.0 - PILL_STEP))
            };
            let pivot = if (elapsed < PILL_CENTER) == (from < to) {
                0.0
            } else {
                PILL.1
            };
            let opacity = if leaving && !first {
                1.0 - ease(PILL_SETTLE, (p - PILL_STEP) / (1.0 - PILL_STEP))
            } else {
                1.0
            };
            (if first { from } else { to }, stretch, pivot, opacity)
        };
        let (o, s, c, a) = shape(0.0, distance, true);
        self.paint_pill(cv, cx, m.from, o, s, c, a, true);
        let (o, s, c, a) = shape(-distance, 0.0, false);
        self.paint_pill(cv, cx, m.to, o, s, c, a, true);
    }
}

impl Default for SideNav {
    fn default() -> Self {
        Self::new()
    }
}

impl Control for SideNav {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let w = self
            .labels
            .iter()
            .map(|l| draw::text_w(cx, l, 14.0, 400))
            .fold(0.0, f32::max)
            + 32.0;
        let n = self.labels.len() as f32;
        (
            w.max(120.0),
            (n * SIDE_ITEM_H + (n - 1.0).max(0.0) * SIDE_GAP).max(SIDE_ITEM_H),
        )
    }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let (w, h) = self.measure(cx);
        (if avail.is_finite() { avail } else { w }, h)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn interactive(&self) -> bool {
        true
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let fg = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let hover_bg = draw::col(cx, "SubtleFillColorSecondaryBrush", 0x0900_0000);
        let press_bg = draw::col(cx, "SubtleFillColorTertiaryBrush", 0x0600_0000);
        self.fills.resize_with(self.labels.len(), Default::default);
        for i in 0..self.labels.len() {
            let r = self.item_rect(i);
            let bg = if self.pressed == Some(i) {
                press_bg
            } else if self.hover == Some(i) || self.selected == i {
                hover_bg
            } else {
                hover_bg & 0x00FF_FFFF
            };
            let brush = fluent::res::Brush::Solid(bg);
            self.fills[i].update(Some(brush), FILL_TIME, cx.now, cx.anim);
            let bg = self.fills[i]
                .current(cx.now)
                .and_then(|b| b.solid())
                .unwrap_or(bg);
            draw::fill_rrect(cv, draw::snap(r, s), 4.0, bg);
            draw::text_ellipsis(
                cv,
                cx,
                &self.labels[i],
                r.x + 16.0,
                r.y,
                r.h,
                r.w - 24.0,
                14.0,
                400,
                fg,
            );
            if self.focused && self.kbd && self.selected == i {
                fluent::ui::paint_focus(cv, cx, r, [0.0; 4], [4.0; 4]);
            }
        }
        self.paint_indicator(cv, cx);
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).u(self.selected as u64);
        v.u(self.hover.map(|h| h as u64 + 1).unwrap_or(0));
        v.u(self.pressed.map(|h| h as u64 + 1).unwrap_or(0));
        v.b(self.focused && self.kbd);
        v.anim(self.animating(cx.now), cx.now);
        for l in &self.labels {
            v.s(l);
        }
    }
    fn animating(&self, now: f64) -> bool {
        self.moving
            .is_some_and(|m| m.wait > 0 || now - m.t0 < PILL_TIME)
            || self.fills.iter().any(|f| f.animating(now))
    }
    fn pre_frame(&mut self, now: f64) -> bool {
        if let Some(m) = &mut self.moving {
            if m.wait > 0 {
                m.wait -= 1;
                m.t0 = now;
            } else if now - m.t0 >= PILL_TIME {
                self.moving = None;
            }
        }
        false
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        match *e {
            Input::Move(x, y) => {
                self.hover = self.at(x, y);
                false
            }
            Input::Down(x, y, _) => {
                self.pressed = self.at(x, y);
                false
            }
            Input::Up(x, y) => match self.pressed.take() {
                Some(i) if self.at(x, y) == Some(i) => self.choose(i),
                _ => false,
            },
            Input::Leave => {
                self.hover = None;
                self.pressed = None;
                false
            }
            Input::Key { vk, down: true, .. } => {
                let last = self.labels.len().saturating_sub(1);
                match vk {
                    0x26 => self.choose(self.selected.saturating_sub(1)),
                    0x28 => self.choose((self.selected + 1).min(last)),
                    0x24 => self.choose(0),
                    0x23 => self.choose(last),
                    _ => false,
                }
            }
            _ => false,
        }
    }
    fn focusable(&self) -> bool {
        true
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, _now: f64) {
        self.focused = focused;
        self.kbd = kbd;
    }
    fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }
}

/// 放一个侧向分类列表；点了别的分类时更新 `selected` 并返回 true
#[track_caller]
pub fn side_nav(ui: &mut Ui, selected: &mut usize, labels: &[String]) -> bool {
    let mut now = *selected;
    ui.custom(SideNav::new, |w| {
        if let Some(p) = w.pick.take() {
            now = p;
        }
        w.set(labels, now);
    });
    if now != *selected {
        *selected = now;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{table_h, FeedbackButton, SideNav, FADE, HOLD, PILL_TIME};
    use fluent::ext::Control;

    #[test]
    fn table_height_fits_rows_and_caps() {
        // 没有数据时留出图标、标题和说明的位置
        assert!(table_h(0, 400.0) >= 180.0);
        assert_eq!(table_h(0, 120.0), 120.0);
        assert_eq!(table_h(2, 400.0), 128.0);
        assert_eq!(table_h(50, 360.0), 360.0);
    }

    #[test]
    fn feedback_shows_done_then_reverts() {
        let mut b = FeedbackButton::new(false);
        b.set("复制", "已复制", Some(10.0));
        assert_eq!(b.phase(9.0), 0.0);
        assert!(b.phase(10.0 + FADE * 0.5) > 0.0 && b.phase(10.0 + FADE * 0.5) < 1.0);
        assert_eq!(b.phase(11.0), 1.0);
        assert_eq!(b.phase(10.0 + HOLD + FADE + 0.01), 0.0);
    }

    #[test]
    fn clicking_again_while_done_keeps_done() {
        let mut b = FeedbackButton::new(false);
        b.set("复制", "已复制", Some(10.0));
        // 显示“已复制”期间再点：不重新淡入，停留时间顺延
        b.set("复制", "已复制", Some(11.5));
        for t in [11.5, 11.6, 12.0, 13.0, 13.4] {
            assert_eq!(b.phase(t), 1.0, "t = {t}");
        }
        assert!(b.phase(11.5 + HOLD + FADE * 0.5) < 1.0);
        assert_eq!(b.phase(11.5 + HOLD + FADE + 0.01), 0.0);
        // 已经变回去以后再点：重新淡入
        b.set("复制", "已复制", Some(20.0));
        assert!(b.phase(20.0 + FADE * 0.5) < 1.0);
    }

    #[test]
    fn the_category_marker_travels_when_the_user_switches() {
        let labels: Vec<String> = ["甲", "乙", "丙"].map(String::from).into();
        let mut nav = SideNav::new();
        nav.set(&labels, 0);
        assert!(!nav.animating(1.0));
        assert!(nav.choose(2));
        // 排版那一帧不计时，之后播 0.6 秒
        nav.pre_frame(1.0);
        nav.pre_frame(1.2);
        assert!(nav.animating(1.2 + PILL_TIME * 0.9));
        nav.pre_frame(1.21 + PILL_TIME);
        assert!(!nav.animating(1.21 + PILL_TIME));
        // 应用把同一个选中项写回来不打断动画，换成别的则直接到位
        assert!(nav.choose(1));
        nav.set(&labels, 1);
        assert!(nav.animating(2.0));
        nav.set(&labels, 0);
        assert!(!nav.animating(2.0));
        assert!(!nav.choose(0));
    }

    /// Win7 / 8.1 和 PE 没有系统图标字体：用到的每个图标都要有随包矢量，否则那里是空白
    #[test]
    fn every_icon_also_works_without_the_system_icon_font() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut missing = std::collections::BTreeSet::new();
        let mut seen = 0;
        let mut files = crate::i18n::crate_sources();
        // 子目录也要看：图标多半写在 desktop/src/core 里
        let mut folders = ["../desktop/src", "../pe/src", "../setup/src"]
            .map(|folder| root.join(folder))
            .to_vec();
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    files.push(path);
                }
            }
        }
        files.retain(|path| path.extension().is_some_and(|e| e == "rs"));
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            for part in text.split("'\\u{").skip(1) {
                let hex = part.split('}').next().unwrap_or_default();
                // 只看图标字体用的私有区
                let code = u32::from_str_radix(hex, 16)
                    .ok()
                    .filter(|c| (0xE700..0xF900).contains(c));
                let Some(glyph) = code.and_then(char::from_u32) else {
                    continue;
                };
                seen += 1;
                if fluent::gen::icons::find(glyph, 16.0).is_none() {
                    missing.insert(format!("U+{hex}"));
                }
            }
        }
        assert!(seen > 100, "没有扫到图标，检查一下匹配的写法");
        assert!(
            missing.is_empty(),
            "这些图标没有矢量，在 next-ui/tools/gen_icons.py 里补上：{missing:?}"
        );
    }

    /// 画面里 x < `width`（DIP）的部分：现在的，和整个重画一遍之后的。两者不同就是有旧东西没擦掉
    fn leftovers(h: &mut fluent::app::headless::Headless, width: f32, name: &str) -> usize {
        let dir = std::env::temp_dir();
        let shot = |h: &fluent::app::headless::Headless, tag: &str| {
            let path = dir.join(format!("lr-{name}-{tag}-{}.png", std::process::id()));
            h.save(&path);
            let picture = tiny_skia::Pixmap::load_png(&path).unwrap();
            let _ = std::fs::remove_file(&path);
            picture
        };
        let now = shot(h, "now");
        h.root.invalidate_all();
        h.settle(0.5);
        let clean = shot(h, "clean");
        let columns = now.width() as usize;
        let edge = (width * h.scale) as usize;
        let pairs = now.data().chunks_exact(4).zip(clean.data().chunks_exact(4));
        pairs
            .enumerate()
            .filter(|(i, (a, b))| i % columns < edge && a != b)
            .count()
    }

    /// 快速切换页面、连点返回：左边导航栏只能有一条选中标记
    #[test]
    fn quick_page_switching_leaves_no_old_markers_in_the_navigation_pane() {
        use fluent::app::{headless::Headless, App};
        for seed in 0..12_u32 {
            let mut app = App::new("nav");
            for (title, icon) in [
                ("a", '\u{E80F}'),
                ("b", '\u{E7F8}'),
                ("c", '\u{E7B8}'),
                ("d", '\u{E896}'),
                ("e", '\u{E90F}'),
                ("f", '\u{E950}'),
            ] {
                app = app.page(title, icon, |ui, _: &mut ()| {
                    ui.space(1.0);
                });
            }
            let (cfg, build) = app.into_parts(());
            let fonts = fluent::text::Fonts::load(None);
            let theme = fluent::res::Theme::Light;
            let mut h = Headless::new(cfg, build, 1100.0, 700.0, 1.25, theme, fonts);
            h.settle(0.3);
            let mut n = seed.wrapping_mul(2_654_435_761).wrapping_add(77);
            let mut pick = |m: u32| {
                n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (n >> 16) % m
            };
            for step in 0..18 {
                // 前面点各个页面，后面连点返回；间隔从 0 到十几帧，动画多半没播完
                let y = if step < 11 {
                    104.0 + 40.0 * pick(6) as f32
                } else {
                    24.0
                };
                h.click(if step < 11 { 60.0 } else { 24.0 }, y);
                for _ in 0..pick(14) {
                    h.step(1.0 / 60.0);
                }
            }
            h.move_to(900.0, 650.0);
            h.settle(1.5);
            let left = leftovers(&mut h, 300.0, &format!("nav{seed}"));
            assert_eq!(left, 0, "第 {seed} 组：导航栏里留下了旧的标记");
        }
    }

    /// 软件分类的导航也一样
    #[test]
    fn quick_category_switching_leaves_no_old_markers() {
        use fluent::app::{headless::Headless, App};
        let items: Vec<String> = (0..7).map(|i| format!("分类 {i}")).collect();
        let app = App::new("side").page("a", '\u{E80F}', move |ui, s: &mut usize| {
            super::side_nav(ui, s, &items);
        });
        let (cfg, build) = app.into_parts(0_usize);
        let fonts = fluent::text::Fonts::load(None);
        let theme = fluent::res::Theme::Light;
        let mut h = Headless::new(cfg, build, 1100.0, 700.0, 1.25, theme, fonts);
        h.settle(0.3);
        let area = h.root.core.nodes.values().find_map(|n| {
            let nav = n.w.as_any().downcast_ref::<super::SideNav>()?;
            Some(fluent::ext::Control::rect(nav))
        });
        let area = area.expect("找到分类导航");
        let org = h.root.page_org;
        let mut n = 5_u32;
        for _ in 0..40 {
            n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let (row, frames) = ((n >> 16) % 7, (n >> 20) % 16);
            let y = org.1 + area.y + area.h * (row as f32 + 0.5) / 7.0;
            h.click(org.0 + area.x + 30.0, y);
            for _ in 0..frames {
                h.step(1.0 / 60.0);
            }
        }
        h.move_to(1000.0, 680.0);
        h.settle(1.5);
        assert_eq!(leftovers(&mut h, 1100.0, "side"), 0);
    }
}
