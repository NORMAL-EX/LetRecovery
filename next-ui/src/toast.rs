// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 屏幕右下角的小弹窗：装好系统第一次进桌面时，提示正在下载、安装软件或恢复文件。
//!
//! 只有一件事时：左边是加载圈，完成后圈合拢、填满，再画出一个对勾；失败时换成感叹号。上面一行小字说明正在做什么，
//! 下面是名称。要装好几个软件时：一张单子，和软件里的任务列表同一个样子，每行一个软件和它的状态。
//! 画法（[`ToastPainter`]）与平台无关，可以无头出图；窗口是分层窗口，鼠标可以穿过去，不挡操作。
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::geom::Rect;
use fluent::res::{Res, Theme};
use fluent::text::Fonts;
use fluent::ui::Ctx;

/// 卡片的宽度，和只有一件事时的高度
const WIDTH: f32 = 328.0;
const SINGLE: f32 = 84.0;
/// 单子：标题、每一行、最下面各多高，最多同时显示几行
const HEAD: f32 = 46.0;
const ROW: f32 = 34.0;
const FOOT: f32 = 10.0;
const ROWS: usize = 6;
/// 卡片四周留给阴影的宽度
const MARGIN: f32 = 24.0;
/// 离屏幕（工作区）边缘的距离
#[cfg_attr(not(windows), allow(dead_code))]
const EDGE: f32 = 14.0;
/// 加载圈半径与粗细
const RADIUS: f32 = 16.0;
const STROKE: f32 = 3.0;

/// 左边的图形
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// 还没轮到
    Waiting,
    #[default]
    Busy,
    Done,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastView {
    /// 上面的小字：“下载中”“安装中”“文件恢复中”
    pub caption: String,
    pub title: String,
    /// 右上角：“2/5”
    pub count: String,
    /// 0–1；None = 说不准，圈一直转
    pub progress: Option<f32>,
    pub mark: Mark,
    /// 要做好几件时的单子；空的时候只显示上面那几项
    pub rows: Vec<ToastRow>,
    /// 单子的标题
    pub heading: String,
}

/// 单子里的一行
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastRow {
    pub name: String,
    /// “下载中 · 43%”“已安装”
    pub detail: String,
    pub progress: Option<f32>,
    pub mark: Mark,
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// 稍微冲过头再回来，用在图形弹出时
fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * t * t * t + 1.2 * t * t
}

/// `now` 在 `start` 之后的 `length` 秒里走了几成
fn part(elapsed: f64, start: f64, length: f64) -> f32 {
    ((elapsed - start) / length).clamp(0.0, 1.0) as f32
}

/// 圆弧上的点；角度从正上方开始顺时针，单位是圈（1 = 一整圈）
fn arc(center: (f32, f32), radius: f32, from: f32, sweep: f32) -> Vec<(f32, f32)> {
    let steps = (sweep.abs() * 72.0).ceil().max(2.0) as usize;
    (0..=steps)
        .map(|step| {
            let turn = from + sweep * step as f32 / steps as f32 - 0.25;
            let angle = turn * std::f32::consts::TAU;
            (
                center.0 + angle.cos() * radius,
                center.1 + angle.sin() * radius,
            )
        })
        .collect()
}

/// 折线从头画到 `t`（0–1）为止的部分
fn partial(points: &[(f32, f32)], t: f32) -> Vec<(f32, f32)> {
    let length = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = points.windows(2).map(|pair| length(pair[0], pair[1])).sum();
    let mut left = total * t.clamp(0.0, 1.0);
    let mut out = vec![points[0]];
    for pair in points.windows(2) {
        let size = length(pair[0], pair[1]);
        if left <= 0.0 {
            break;
        }
        let k = (left / size.max(0.001)).min(1.0);
        out.push((
            pair[0].0 + (pair[1].0 - pair[0].0) * k,
            pair[0].1 + (pair[1].1 - pair[0].1) * k,
        ));
        left -= size;
    }
    out
}

pub struct ToastPainter {
    fonts: Fonts,
    res: Res,
    view: ToastView,
    /// 换掉的文字，用来淡出
    old_text: (String, String),
    text_at: f64,
    /// 换成现在这个图形的时刻，以及换之前圈停在哪里（起点、长度）
    mark_at: f64,
    old_mark: Mark,
    arc_from: (f32, f32),
    /// 显示的进度，慢慢追上真实进度
    shown: f32,
    last: f64,
    shadow: Option<(f32, f32, Canvas)>,
    /// 单子里每一行换成现在这个图形的时刻
    row_at: Vec<f64>,
}

impl ToastPainter {
    pub fn new(fonts: Fonts, dark: bool) -> Self {
        Self {
            fonts,
            res: Res {
                theme: if dark { Theme::Dark } else { Theme::Light },
                palette: crate::splash::PALETTE,
            },
            view: ToastView::default(),
            old_text: Default::default(),
            text_at: -10.0,
            mark_at: -10.0,
            old_mark: Mark::Busy,
            arc_from: (0.0, 0.0),
            shown: 0.0,
            last: 0.0,
            shadow: None,
            row_at: Vec::new(),
        }
    }

    /// 卡片的高度
    fn tall(&self) -> f32 {
        match self.view.rows.len() {
            0 => SINGLE,
            n => HEAD + ROW * n.min(ROWS) as f32 + FOOT,
        }
    }

    /// 整个弹窗（含阴影）的大小
    pub fn size(&self) -> (f32, f32) {
        (WIDTH + MARGIN * 2.0, self.tall() + MARGIN * 2.0)
    }

    /// 换成新的内容；文字淡入淡出，图形按变化过渡
    pub fn set(&mut self, view: ToastView, now: f64) {
        if (&view.caption, &view.title) != (&self.view.caption, &self.view.title) {
            self.old_text = (self.view.caption.clone(), self.view.title.clone());
            self.text_at = now;
        }
        if view.mark != self.view.mark {
            self.arc_from = self.spinner(now);
            self.old_mark = self.view.mark;
            self.mark_at = now;
        }
        if view.progress.is_none() || view.progress < self.view.progress {
            self.shown = view.progress.unwrap_or(0.0);
        }
        // 刚出现时已经装好的不用再演一遍
        self.row_at.resize(view.rows.len(), now - 10.0);
        for (i, row) in view.rows.iter().enumerate() {
            let before = self.view.rows.get(i).map(|old| old.mark);
            if before.is_some_and(|mark| mark != row.mark) {
                self.row_at[i] = now;
            }
        }
        self.view = view;
    }

    /// 加载圈此刻的 (起点, 长度)
    fn spinner(&self, now: f64) -> (f32, f32) {
        match self.view.progress {
            Some(_) => (0.0, self.shown.max(0.02)),
            None => {
                let breath = (now * std::f64::consts::TAU / 1.7).sin() as f32;
                ((now * 1.15).fract() as f32, 0.42 + 0.30 * breath)
            }
        }
    }

    fn cx(&self, scale: f32, now: f64) -> Ctx<'_> {
        Ctx {
            res: &self.res,
            fonts: &self.fonts,
            scale,
            now,
            anim: true,
            blink_ms: 530,
        }
    }

    fn shadow(&mut self, scale: f32) -> &Canvas {
        let tall = self.tall();
        let fits = |(at, high, _): &(f32, f32, Canvas)| *at == scale && *high == tall;
        if !self.shadow.as_ref().is_some_and(fits) {
            let size = |v: f32| (v * scale).ceil() as u32;
            let (w, h) = self.size();
            let mut cv = Canvas::new(size(w), size(h), scale);
            let card = Rect::new(MARGIN, MARGIN + 5.0, WIDTH, tall);
            draw::fill_rrect(&mut cv, card, 9.0, 0x5000_0000);
            draw::blur(&mut cv.pm, 8.0 * scale);
            self.shadow = Some((scale, tall, cv));
        }
        &self.shadow.as_ref().expect("shadow was just painted").2
    }

    /// 画 `now` 时刻的样子
    pub fn paint(&mut self, scale: f32, now: f64) -> Canvas {
        // 进度平滑地追上去
        let step = (now - self.last).clamp(0.0, 0.1) as f32;
        self.last = now;
        if let Some(progress) = self.view.progress {
            self.shown += (progress.clamp(0.0, 1.0) - self.shown) * (step * 7.0).min(1.0);
        }
        let shadow = self.shadow(scale);
        let (w, h) = (shadow.pm.width(), shadow.pm.height());
        let mut cv = Canvas::new(w, h, scale);
        cv.copy_from(shadow, 0, 0, 0, 0, w as i32, h as i32);
        let cx = self.cx(scale, now);
        let dark = draw::is_dark(&cx);
        let (background, border) = if dark {
            (0xFF2C_2C2C, 0x40FF_FFFF)
        } else {
            (0xFFFB_FBFB, 0x2200_0000)
        };
        draw::panel(
            &mut cv,
            Rect::new(MARGIN, MARGIN, WIDTH, self.tall()),
            8.0,
            background,
            border,
        );
        if self.view.rows.is_empty() {
            self.paint_mark(&mut cv, &cx, now);
            self.paint_text(&mut cv, &cx, now);
        } else {
            self.paint_list(&mut cv, &cx, now);
        }
        cv
    }

    /// 要显示的那几行：正在做的那一行总在里面
    fn window(&self) -> std::ops::Range<usize> {
        let count = self.view.rows.len();
        let busy = self.view.rows.iter().position(|r| r.mark == Mark::Busy);
        let last = (0..count).rev().find(|i| {
            let mark = self.view.rows[*i].mark;
            mark == Mark::Done || mark == Mark::Failed
        });
        let at = busy.or(last).unwrap_or(0);
        let from = at.saturating_sub(ROWS / 2).min(count.saturating_sub(ROWS));
        from..(from + ROWS).min(count)
    }

    fn paint_list(&self, cv: &mut Canvas, cx: &Ctx, now: f64) {
        let (left, right) = (MARGIN + 18.0, MARGIN + WIDTH - 18.0);
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xFF1A_1A1A);
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let rows = &self.view.rows;
        let done = rows
            .iter()
            .filter(|r| !matches!(r.mark, Mark::Waiting | Mark::Busy))
            .count();
        let count = format!("{done}/{}", rows.len());
        let wide = draw::text_w(cx, &count, 12.0, 400);
        let y = MARGIN + 14.0;
        draw::text_ellipsis(
            cv,
            cx,
            &self.view.heading,
            left,
            y,
            22.0,
            right - left - wide - 12.0,
            14.0,
            600,
            primary,
        );
        draw::text_vc(cv, cx, &count, right - wide, y, 22.0, 12.0, 400, secondary);
        for (line, i) in self.window().enumerate() {
            let row = &rows[i];
            let y = MARGIN + HEAD + ROW * line as f32;
            self.paint_dot(
                cv,
                cx,
                (left + 8.0, y + ROW * 0.5),
                row,
                now - self.row_at[i],
                now,
            );
            let detail = draw::text_w(cx, &row.detail, 12.0, 400).min(150.0);
            let ink = match row.mark {
                Mark::Failed => mark_color(Mark::Failed, cx),
                _ => secondary,
            };
            draw::text_ellipsis(
                cv,
                cx,
                &row.detail,
                right - detail,
                y,
                ROW,
                detail + 1.0,
                12.0,
                400,
                ink,
            );
            let faint = if row.mark == Mark::Waiting { 0.62 } else { 1.0 };
            draw::text_ellipsis(
                cv,
                cx,
                &row.name,
                left + 28.0,
                y,
                ROW,
                right - left - 28.0 - detail - 12.0,
                14.0,
                400,
                draw::alpha(primary, faint),
            );
        }
    }

    /// 单子里每行左边的图形：空圈、进度圈、对勾、感叹号
    fn paint_dot(
        &self,
        cv: &mut Canvas,
        cx: &Ctx,
        center: (f32, f32),
        row: &ToastRow,
        since: f64,
        now: f64,
    ) {
        let (r, stroke) = (7.0, 2.0);
        let track = if draw::is_dark(cx) {
            0x30FF_FFFF
        } else {
            0x2400_0000
        };
        if matches!(row.mark, Mark::Waiting | Mark::Busy) {
            draw::stroke_circle(cv, center.0, center.1, r + stroke * 0.5, stroke, track);
        }
        match row.mark {
            Mark::Waiting => {}
            Mark::Busy => {
                let (from, sweep) = match row.progress {
                    Some(progress) => (0.0, progress.clamp(0.03, 1.0)),
                    None => {
                        let breath = (now * std::f64::consts::TAU / 1.7).sin() as f32;
                        ((now * 1.15).fract() as f32, 0.42 + 0.30 * breath)
                    }
                };
                draw::poly(cv, &arc(center, r, from, sweep), stroke, draw::accent(cx));
            }
            mark => {
                let size = ease_back(part(since, 0.0, 0.30));
                let drawn = ease_out(part(since, 0.14, 0.28));
                self.paint_badge(cv, center, 8.0, mark_color(mark, cx), mark, size, drawn);
            }
        }
    }

    fn paint_text(&self, cv: &mut Canvas, cx: &Ctx, now: f64) {
        let x = MARGIN + 68.0;
        let right = MARGIN + WIDTH - 18.0;
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xFF1A_1A1A);
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let count_w = if self.view.count.is_empty() {
            0.0
        } else {
            draw::text_w(cx, &self.view.count, 12.0, 400) + 10.0
        };
        if count_w > 0.0 {
            draw::text_vc(
                cv,
                cx,
                &self.view.count,
                right - count_w + 10.0,
                MARGIN + 17.0,
                18.0,
                12.0,
                400,
                secondary,
            );
        }
        // 旧文字往上淡出，新文字从下面淡入
        let t = part(now - self.text_at, 0.0, 0.24);
        let mut line = |caption: &str, title: &str, alpha: f32, shift: f32| {
            if alpha <= 0.0 {
                return;
            }
            let y = MARGIN + shift;
            draw::text_ellipsis(
                cv,
                cx,
                caption,
                x,
                y + 17.0,
                18.0,
                right - x - count_w,
                12.0,
                400,
                draw::alpha(secondary, alpha),
            );
            draw::text_ellipsis(
                cv,
                cx,
                title,
                x,
                y + 37.0,
                26.0,
                right - x,
                16.0,
                600,
                draw::alpha(primary, alpha),
            );
        };
        if t < 1.0 {
            line(
                &self.old_text.0,
                &self.old_text.1,
                1.0 - ease_out(t * 2.0),
                -6.0 * t,
            );
        }
        line(
            &self.view.caption,
            &self.view.title,
            ease_out(t),
            6.0 * (1.0 - ease_out(t)),
        );
    }

    fn paint_mark(&self, cv: &mut Canvas, cx: &Ctx, now: f64) {
        let center = (MARGIN + 36.0, MARGIN + SINGLE * 0.5);
        let dark = draw::is_dark(cx);
        let accent = draw::accent(cx);
        let track = if dark { 0x24FF_FFFF } else { 0x1A00_0000 };
        let color_of = |mark: Mark| mark_color(mark, cx);
        let full = RADIUS + STROKE * 0.5;
        let elapsed = now - self.mark_at;
        let ring = |cv: &mut Canvas, from: f32, sweep: f32, color: u32| {
            if sweep >= 0.999 {
                draw::stroke_circle(cv, center.0, center.1, RADIUS + STROKE * 0.5, STROKE, color);
            } else if sweep > 0.0 {
                draw::poly(cv, &arc(center, RADIUS, from, sweep), STROKE, color);
            }
        };
        if self.view.mark == Mark::Busy {
            // 上一项的对勾先收起来，圈再出现
            let gone = part(elapsed, 0.0, 0.18);
            if self.old_mark != Mark::Busy && gone < 1.0 {
                let size = 1.0 - ease_out(gone);
                self.paint_badge(
                    cv,
                    center,
                    full,
                    color_of(self.old_mark),
                    self.old_mark,
                    size,
                    1.0,
                );
                return;
            }
            let shown = if self.old_mark == Mark::Busy {
                1.0
            } else {
                ease_out(part(elapsed, 0.18, 0.22))
            };
            ring(cv, 0.0, 1.0, draw::alpha(track, shown));
            let (from, sweep) = self.spinner(now);
            ring(cv, from, sweep * shown, draw::alpha(accent, shown));
            return;
        }
        // 圈合拢 → 从中间填满 → 画出对勾
        let color = color_of(self.view.mark);
        let closing = ease_out(part(elapsed, 0.0, 0.26));
        let fill = part(elapsed, 0.18, 0.30);
        let (from, sweep) = self.arc_from;
        ring(cv, 0.0, 1.0, track);
        ring(
            cv,
            from,
            sweep + (1.0 - sweep) * closing,
            draw::lerp(accent, color, closing),
        );
        if fill > 0.0 {
            let drawn = ease_out(part(elapsed, 0.34, 0.32));
            self.paint_badge(
                cv,
                center,
                full,
                color,
                self.view.mark,
                ease_back(fill),
                drawn,
            );
        }
    }

    /// 实心圆和里面的对勾或感叹号；`full` 是半径，`size` 是现在长到几成，`drawn` 是笔画画了几成
    #[allow(clippy::too_many_arguments)]
    fn paint_badge(
        &self,
        cv: &mut Canvas,
        center: (f32, f32),
        full: f32,
        color: u32,
        mark: Mark,
        size: f32,
        drawn: f32,
    ) {
        let radius = full * size;
        // 笔画按大圈（半径 17.5）写，小的跟着缩
        let size = size * full / (RADIUS + STROKE * 0.5);
        if radius <= 0.2 {
            return;
        }
        draw::fill_circle(cv, center.0, center.1, radius, color);
        let ink = if self.res.theme == Theme::Dark {
            0xFF1C_1C1C
        } else {
            0xFFFF_FFFF
        };
        let at = |x: f32, y: f32| (center.0 + x * size, center.1 + y * size);
        if drawn <= 0.0 {
            return;
        }
        match mark {
            Mark::Failed => {
                let line = partial(&[at(0.0, -8.0), at(0.0, 2.0)], drawn);
                draw::poly(cv, &line, 2.8 * size, ink);
                if drawn > 0.75 {
                    let dot = at(0.0, 7.2);
                    draw::fill_circle(cv, dot.0, dot.1, 1.8 * size, ink);
                }
            }
            _ => {
                let line = partial(&[at(-7.0, 0.6), at(-2.2, 5.4), at(7.2, -5.0)], drawn);
                draw::poly(cv, &line, 2.6 * size, ink);
            }
        }
    }
}

fn mark_color(mark: Mark, cx: &Ctx) -> u32 {
    match (mark, draw::is_dark(cx)) {
        (Mark::Done, false) => 0xFF0F_7B0F,
        (Mark::Done, true) => 0xFF3F_B950,
        (Mark::Failed, false) => 0xFFC4_6A00,
        (Mark::Failed, true) => 0xFFF0_A030,
        (Mark::Busy | Mark::Waiting, _) => draw::accent(cx),
    }
}

/// 在屏幕右下角显示，直到 `next` 返回 None。`backdrop`：桌面还没有启动时，先铺一层壁纸，不留黑屏。
/// 窗口建不起来时返回 false（要做的事不受影响）
#[cfg(windows)]
pub fn show(dark: bool, backdrop: bool, next: impl FnMut() -> Option<ToastView>) -> bool {
    win::show(dark, backdrop, next)
}

#[cfg(not(windows))]
pub fn show(_dark: bool, _backdrop: bool, _next: impl FnMut() -> Option<ToastView>) -> bool {
    false
}

#[cfg(windows)]
#[path = "toast_window.rs"]
mod win;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strokes_are_drawn_from_start_to_end() {
        let line = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(partial(&line, 0.0), [(0.0, 0.0)]);
        assert_eq!(partial(&line, 0.25), [(0.0, 0.0), (5.0, 0.0)]);
        assert_eq!(partial(&line, 0.75), [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]);
        assert_eq!(partial(&line, 1.0), line);
    }

    #[test]
    fn easing_starts_and_ends_exactly() {
        for ease in [ease_out, ease_back] {
            assert!(ease(0.0).abs() < 0.001 && (ease(1.0) - 1.0).abs() < 0.001);
        }
        // 弹出时会稍微大一点再回来
        assert!((1..100).any(|t| ease_back(t as f32 / 100.0) > 1.0));
        assert_eq!(part(5.0, 1.0, 2.0), 1.0);
        assert_eq!(part(0.5, 1.0, 2.0), 0.0);
    }

    #[test]
    fn a_long_list_keeps_the_current_line_in_view() {
        let mut painter = ToastPainter::new(Fonts::load(None), false);
        assert_eq!(painter.size().1, SINGLE + MARGIN * 2.0);
        for busy in 0..9 {
            let row = |i: usize| ToastRow {
                name: i.to_string(),
                mark: match i.cmp(&busy) {
                    std::cmp::Ordering::Less => Mark::Done,
                    std::cmp::Ordering::Equal => Mark::Busy,
                    std::cmp::Ordering::Greater => Mark::Waiting,
                },
                ..ToastRow::default()
            };
            painter.set(
                ToastView {
                    rows: (0..9).map(row).collect(),
                    ..ToastView::default()
                },
                busy as f64,
            );
            let shown = painter.window();
            assert!(shown.contains(&busy) && shown.len() == ROWS, "{shown:?}");
        }
        // 高度封顶，不会伸出屏幕
        let most = HEAD + ROW * ROWS as f32 + FOOT + MARGIN * 2.0;
        assert_eq!(painter.size().1, most);
    }

    #[test]
    fn an_arc_stays_on_its_circle() {
        for (x, y) in arc((50.0, 50.0), 16.0, 0.3, 0.6) {
            assert!(((x - 50.0).hypot(y - 50.0) - 16.0).abs() < 0.01);
        }
        let top = arc((0.0, 0.0), 10.0, 0.0, 0.5)[0];
        assert!(top.0.abs() < 0.001 && (top.1 + 10.0).abs() < 0.001);
    }
}
