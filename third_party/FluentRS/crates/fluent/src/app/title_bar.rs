//! 自绘标题栏（LetRecovery 补丁 0005）。
//!
//! 系统标题栏由 DWM 画，高度取自系统设置，程序改不了。要更高的标题栏，就把标题栏那一条收进客户区自己画：窗口的阴影、
//! 圆角、云母背景、拖动、双击最大化、贴边和贴靠布局仍由系统处理（平台层在 WM_NCHITTEST 里报告指针落在哪个按钮上）。
//! 按钮与系统标题栏的一样大、贴着右上角：宽 46，高取系统的标题栏高度（100% 缩放时 31），不随这里的高度拉长。
//!
//! 这里只管画和判断指针位置，不碰窗口；消息处理在 win.rs。内容（Root）整体在标题栏下面，坐标照旧从 0 开始，
//! 由平台层在合成时下移、在输入时减去标题栏高度。
use super::compose::{Draw, LayerId};
use super::draw;
use crate::canvas::Canvas;
use crate::geom::Rect;
use crate::res::Theme;
use crate::ui::Ctx;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

/// 按像素边长给出应用图标
pub type IconFn = fn(u32) -> Option<Pixmap>;

const BUTTON_W: f32 = 46.0;
/// 平台层还没给出系统标题栏高度时用的按钮高度（WinUI 的标准标题栏）
const BUTTON_H: f32 = 32.0;
const GLYPH: f32 = 10.0;
/// 左边留给图标与标题的宽度；更长的标题显示省略号
const TITLE_W: f32 = 480.0;
const ICON: f32 = 16.0;
const CLOSE_RED: u32 = 0xFFC4_2B1C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionButton { Minimize, Maximize, Close }
/// 从左到右
const BUTTONS: [CaptionButton; 3] = [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close];

pub struct TitleBar {
    /// 高度（DIP）
    pub height: f32,
    /// 按钮高度（DIP）：系统标题栏的高度，由平台层按窗口所在显示器的缩放给出
    pub button_h: f32,
    pub title: String,
    /// 窗口是不是活动窗口：不活动时文字和按钮变淡
    pub active: bool,
    pub zoomed: bool,
    /// 关闭按钮能不能点（ui.set_closable）
    pub closable: bool,
    pub hover: Option<CaptionButton>,
    pub pressed: Option<CaptionButton>,
    icon: Option<IconFn>,
    icon_pm: Option<(u32, Option<Pixmap>)>,
    cv: Option<Canvas>,
    key: Option<([u32; 2], Theme, String, [bool; 3], Option<CaptionButton>, Option<CaptionButton>)>,
}
impl TitleBar {
    pub fn new(height: f32, title: &str, icon: Option<IconFn>) -> TitleBar {
        TitleBar { height, button_h: BUTTON_H.min(height), title: title.to_string(), active: true, zoomed: false, closable: true, hover: None, pressed: None, icon, icon_pm: None, cv: None, key: None }
    }
    pub fn height_px(&self, s: f32) -> u32 { (self.height * s).round() as u32 }
    /// 主题、缩放变了：下一帧重画
    pub fn invalidate(&mut self) { self.key = None; }
    /// 指针（窗口 DIP 坐标）在哪个按钮上；`width` 是窗口宽度
    pub fn button_at(&self, x: f32, y: f32, width: f32) -> Option<CaptionButton> {
        if y < 0.0 || y >= self.button_h || x >= width { return None; }
        let from_right = ((width - x) / BUTTON_W) as usize;
        BUTTONS.iter().rev().nth(from_right).copied()
    }
    pub fn layer(&self) -> Option<&Canvas> { self.cv.as_ref() }
    /// 图层里左右两块的像素宽度：左边是图标和标题，右边是按钮。窗口改宽度时只挪位置，不重画
    fn widths(s: f32) -> (i32, i32) { ((TITLE_W * s).round() as i32, (BUTTON_W * BUTTONS.len() as f32 * s).round() as i32) }
    /// 有变化才重画；返回重画过没有
    pub fn update(&mut self, cx: &Ctx) -> bool {
        let key = ([cx.scale.to_bits(), self.button_h.to_bits()], cx.res.theme, self.title.clone(), [self.active, self.zoomed, self.closable], self.hover, self.pressed);
        if self.cv.is_some() && self.key.as_ref() == Some(&key) { return false; }
        let s = cx.scale;
        let (left, right) = Self::widths(s);
        let h = self.height_px(s).max(1);
        let mut cv = Canvas::new((left + right) as u32, h, s);
        self.paint_title(&mut cv, cx);
        for (i, b) in BUTTONS.iter().enumerate() {
            // 按像素对齐：相邻按钮之间不留缝、不重叠
            let (x0, x1) = (left as f32 / s + i as f32 * BUTTON_W, left as f32 / s + (i + 1) as f32 * BUTTON_W);
            self.paint_button(&mut cv, cx, *b, Rect::new(x0, 0.0, x1 - x0, self.button_h));
        }
        self.cv = Some(cv);
        self.key = Some(key);
        true
    }
    fn text_color(&self, cx: &Ctx) -> u32 {
        if self.active { draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000) } else { draw::col(cx, "TextFillColorDisabledBrush", 0x5C00_0000) }
    }
    fn paint_title(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let mut x = 16.0;
        // 没给图标：左边留空，和 Windows 的“应用安装程序”一样。任务栏上仍是窗口标题
        let Some(icon) = self.icon else { return };
        let px = (ICON * s).round().max(1.0) as u32;
        if self.icon_pm.as_ref().map(|(p, _)| *p) != Some(px) { self.icon_pm = Some((px, icon(px))); }
        if let Some((_, Some(pm))) = &self.icon_pm {
            let y = ((cv.pm.height() as i32) - px as i32) / 2;
            cv.pm.draw_pixmap((x * s).round() as i32, y, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            x += ICON + 12.0;
        }
        draw::text_ellipsis(cv, cx, &self.title, x, 0.0, self.height, TITLE_W - x - 8.0, 12.0, 400, self.text_color(cx));
    }
    fn paint_button(&self, cv: &mut Canvas, cx: &Ctx, b: CaptionButton, r: Rect) {
        let close = b == CaptionButton::Close;
        let enabled = !close || self.closable;
        let (hover, pressed) = (enabled && self.hover == Some(b), enabled && self.pressed == Some(b));
        // 按住后移出按钮：不算按下，也不再高亮（松开时不会执行）
        let down = pressed && hover;
        let bg = match (close, down, hover) {
            (true, true, _) => Some(draw::alpha(CLOSE_RED, 0.9)),
            (true, false, true) => Some(CLOSE_RED),
            (false, true, _) => Some(draw::col(cx, "SubtleFillColorTertiaryBrush", 0x0600_0000)),
            (false, false, true) => Some(draw::col(cx, "SubtleFillColorSecondaryBrush", 0x0900_0000)),
            _ => None,
        };
        if let Some(c) = bg { draw::fill_rect(cv, r, c); }
        let fg = if !enabled { draw::col(cx, "TextFillColorDisabledBrush", 0x5C00_0000) }
            else if close && down { 0xB3FF_FFFF }
            else if close && hover { 0xFFFF_FFFF }
            else if down { draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000) }
            else if hover { draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000) }
            else { self.text_color(cx) };
        // 系统标题栏的高度可能是奇数：字形对齐到整像素，不发虚
        let (x, y) = (crate::ui::lr(r.x + (r.w - GLYPH) * 0.5, cx.scale), crate::ui::lr(r.y + (r.h - GLYPH) * 0.5, cx.scale));
        let ch = match b {
            CaptionButton::Minimize => '\u{E921}',
            CaptionButton::Maximize if self.zoomed => '\u{E923}',
            CaptionButton::Maximize => '\u{E922}',
            CaptionButton::Close => '\u{E8BB}',
        };
        if draw::glyph(cv, cx, ch, x, y, GLYPH, fg) { return; }
        // 系统没有图标字体时用线条画
        let w = draw::hair(cx.scale);
        match b {
            CaptionButton::Minimize => draw::fill_rect(cv, draw::snap(Rect::new(x, y + GLYPH * 0.5, GLYPH, w), cx.scale), fg),
            CaptionButton::Maximize if self.zoomed => {
                draw::stroke_rrect(cv, draw::snap(Rect::new(x, y + 2.0, GLYPH - 2.0, GLYPH - 2.0), cx.scale), 1.5, w, fg);
                draw::poly(cv, &[(x + 2.5, y + 0.5), (x + GLYPH - 0.5, y + 0.5), (x + GLYPH - 0.5, y + GLYPH - 2.5)], w, fg);
            }
            CaptionButton::Maximize => draw::stroke_rrect(cv, draw::snap(Rect::new(x, y, GLYPH, GLYPH), cx.scale), 1.5, w, fg),
            CaptionButton::Close => draw::cross(cv, x + GLYPH * 0.5, y + GLYPH * 0.5, GLYPH, w, fg),
        }
    }
    /// 贴到窗口上的位置；`width` 是窗口的像素宽度
    pub fn draws(&self, width: u32, s: f32) -> Vec<Draw> {
        let (left, right) = Self::widths(s);
        let (w, h) = (width as i32, self.height_px(s) as i32);
        let piece = |src: [i32; 4], x: i32| Draw { layer: LayerId::Title, src, dst: [x as f32, 0.0, (x + src[2] - src[0]) as f32, h as f32], opacity: 1.0, clip: None, fill: None };
        // 窗口很窄时标题让位给按钮
        let shown = left.min((w - right).max(0));
        let mut out = Vec::with_capacity(2);
        if shown > 0 { out.push(piece([0, 0, shown, h], 0)); }
        out.push(piece([left, 0, left + right, h], w - right));
        out
    }
}

/// 把内容的绘制列表整体下移 `top` 像素（内容画在标题栏下面）
pub fn shift(draws: &mut [Draw], top: f32) {
    for d in draws {
        d.dst[1] += top;
        d.dst[3] += top;
        if let Some(c) = &mut d.clip { c[1] += top; c[3] += top; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_sit_at_the_right_edge() {
        let bar = TitleBar::new(48.0, "LetRecovery", None);
        let at = |x: f32, y: f32| bar.button_at(x, y, 1000.0);
        assert_eq!(at(999.0, 10.0), Some(CaptionButton::Close));
        assert_eq!(at(1000.0 - 46.5, 31.0), Some(CaptionButton::Maximize));
        assert_eq!(at(1000.0 - 100.0, 0.0), Some(CaptionButton::Minimize));
        assert_eq!(at(1000.0 - 139.0, 10.0), None);
        assert_eq!(at(1000.0, 10.0), None);
    }

    #[test]
    fn buttons_keep_the_system_height_in_a_taller_bar() {
        let mut bar = TitleBar::new(48.0, "LetRecovery", None);
        // 按钮下面的一条仍是标题栏：可以拖动，不是按钮
        assert_eq!(bar.button_at(999.0, 32.0, 1000.0), None);
        bar.button_h = 31.0;
        assert_eq!(bar.button_at(999.0, 30.9, 1000.0), Some(CaptionButton::Close));
        assert_eq!(bar.button_at(999.0, 31.0, 1000.0), None);
        // 比标准还矮的标题栏里按钮不会超出去
        assert_eq!(TitleBar::new(28.0, "", None).button_h, 28.0);
    }

    /// 云母窗口里没有导航的单页：有自绘标题栏时内容区不再另铺一层底色，和标题栏连成一片
    #[test]
    fn the_page_continues_the_title_bar() {
        use crate::app::headless::Headless;
        use crate::app::{AppCfg, PageDef, ThemeMode, TitleBarCfg};
        let corner = |title_bar: TitleBarCfg| {
            let page = PageDef { title: "t".into(), icon: None };
            let cfg = AppCfg { title: "t".into(), size: (200.0, 100.0), min: None, fit: None, theme: ThemeMode::Dark, mica: true, title_bar, pages: vec![page], footer: Vec::new(), nav: false };
            let mut h = Headless::new(cfg, Box::new(|_, _| {}), 200.0, 100.0, 1.0, Theme::Dark, crate::text::Fonts::load(None));
            h.root.transparent = true;
            h.root.invalidate_all();
            h.settle(0.1);
            h.root.under_pixel(5, 5)
        };
        assert_eq!(corner(Some((32.0, None))), 0);
        assert_ne!(corner(None), 0);
    }

    #[test]
    fn a_message_makes_room_for_itself_and_leaves() {
        use crate::app::headless::Headless;
        use crate::app::{App, Severity};
        use std::cell::Cell;
        use std::rc::Rc;
        let say = Rc::new(Cell::new(0));
        let s = say.clone();
        let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
            match s.replace(0) {
                1 => ui.toast("无法打开", "文件不存在。", Severity::Error),
                2 => ui.toast("已复制", "", Severity::Success),
                _ => {}
            }
            for k in 0..40 { ui.keyed(k, |ui| { ui.label("行"); }); }
        });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 500.0, 300.0, 1.0, Theme::Dark, crate::text::Fonts::load(None));
        h.settle(0.1);
        let top = h.root.viewport.y;
        say.set(1);
        h.root.invalidate_all();
        h.settle(0.5);
        // 内容让出了位置，滚动以后也还在
        let taken = h.root.viewport.y - top;
        assert!(taken > 30.0, "{taken}");
        h.wheel(250.0, 200.0, -200.0);
        h.settle(0.3);
        assert_eq!(h.root.toast_count(), 1);
        assert_eq!(h.root.viewport.y - top, taken);
        // 新的一条代替旧的，过几秒自己收走
        say.set(2);
        h.root.invalidate_all();
        h.settle(0.3);
        assert_eq!(h.root.toast_count(), 1);
        for _ in 0..12 { h.step(0.5); }
        assert_eq!(h.root.toast_count(), 0);
        assert_eq!(h.root.viewport.y, top);
    }

    #[test]
    fn closing_can_hide_the_window_while_work_goes_on() {
        use crate::app::headless::Headless;
        use crate::app::{App, WindowCfg};
        use std::cell::Cell;
        use std::rc::Rc;
        let working = Rc::new(Cell::new(false));
        let seen = Rc::new(Cell::new(true));
        let (w, v) = (working.clone(), seen.clone());
        let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
            ui.set_close_hides(w.get());
            v.set(ui.window_visible());
            let cfg = WindowCfg::new("任务").size(320.0, 100.0).frameless(true).owned(false).tool(true).corner(12.0);
            ui.window(&mut w.get().then_some(true).unwrap_or(false), &cfg, |ui| { ui.label("1"); });
        });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 400.0, 300.0, 1.0, Theme::Dark, crate::text::Fonts::load(None));
        h.settle(0.1);
        assert!(h.root.close_request() && h.main_visible());
        working.set(true);
        h.root.invalidate_all();
        h.settle(0.1);
        assert!(!h.root.close_request());
        h.settle(0.1);
        // 主窗口没了，任务窗口还在
        assert!(!h.main_visible() && !seen.get());
        assert_eq!(h.windows().len(), 1);
    }

    #[test]
    fn a_narrow_window_keeps_its_buttons() {
        let bar = TitleBar::new(48.0, "LetRecovery", None);
        let wide = bar.draws(2000, 1.0);
        assert_eq!((wide.len(), wide[1].dst), (2, [1862.0, 0.0, 2000.0, 48.0]));
        let narrow = bar.draws(200, 1.0);
        assert_eq!((narrow[0].dst[2], narrow[1].dst[0]), (62.0, 62.0));
        assert_eq!(bar.draws(100, 1.0).len(), 1);
    }

    #[test]
    fn content_moves_below_the_bar_with_its_clip() {
        let mut list = [Draw { layer: LayerId::Page, src: [0, 0, 10, 10], dst: [0.0, 5.0, 10.0, 15.0], opacity: 1.0, clip: Some([0.0, 0.0, 10.0, 12.0]), fill: None }];
        shift(&mut list, 48.0);
        assert_eq!(list[0].dst, [0.0, 53.0, 10.0, 63.0]);
        assert_eq!(list[0].clip, Some([0.0, 48.0, 10.0, 60.0]));
    }
}
