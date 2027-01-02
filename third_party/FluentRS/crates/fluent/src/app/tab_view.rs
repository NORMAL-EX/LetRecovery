//! 选择夹 = WinUI 3 TabView。形状、尺寸、颜色和各状态逐项取自 microsoft-ui-xaml 的
//! controls/dev/TabView（TabView.xaml、TabView_themeresources.xaml、TabView.cpp、TabViewItem.cpp）；数量用
//! controls/dev/InfoBadge 的数字徽标。用法：
//!
//! ```ignore
//! ui.tab_view(&mut s.tab, &[TabItem::new("系统镜像").icon('\u{E958}'), TabItem::new("软件").count(36)], |ui, tab| {
//!     // tab 是选中的序号；在这里按序号放内容
//! });
//! ```
//!
//! - 标签条：上内边距 8（TabViewHeaderPadding），标签高 32（TabViewItemMinHeight），整条下沿一条 1 像素的线，在选中的标签下面断开；
//! - 线的颜色与 WinUI 不同：TabViewBorderBrush 是 CardStrokeColorDefault，深色主题里是 10% 的黑，要靠标签条后面更暗的底才看得出
//!   选中的标签。这里标签条直接放在页面上，没有那层底，黑线等于没有，所以用 DividerStrokeColorDefault：浅色主题里两者相同，
//!   深色主题里是 8% 的白，与标签之间的分隔线一致；
//! - 宽度：TabWidthMode 的默认值 Equal——所有标签一样宽，平分可用宽度，夹在 100–240 之间；到了 100 还放不下时
//!   两头出现滚动按钮（TabViewScrollButtonStyle，每次 50）；
//! - 选中的标签：TabViewItem::UpdateTabGeometry 的轮廓（上圆角 8、底部向外 4 的圆弧），底色
//!   SolidBackgroundFillColorTertiary，文字 SemiBold、主要颜色；其余标签透明底、次要颜色；
//! - 悬停 / 按下：LayerOnMicaBaseAltFillColorSecondary / Default，只有上面两个角是圆的；
//! - 分隔线：每个标签右侧一条（上下各缩 8），选中的标签和它左边那个不显示，悬停、按下的标签自己那条不显示
//!   （SetTabSeparatorOpacity 与各状态的 TabSeparator.Opacity）；
//! - 内容区没有自己的底和边框（TabContentPresenter 默认就没有），选中的标签与下面的页面连成一片；
//! - 键盘：←→ 移动焦点、Home / End 到首尾，Enter / 空格选中；Ctrl+Tab / Ctrl+Shift+Tab 直接切换（MoveSelection，首尾循环）。
//! 没做的：关闭、新增、拖动重排和拖出成新窗口——应用里的标签是固定的几类。
use super::core::{Cont, Deco, Lp};
use super::draw;
use super::ui::Ui;
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::Rect;
use crate::ui::{lr, lr_ceil, Ctx, Host, Input};
use crate::vis::V;

/// TabViewHeaderPadding 0,8,0,0（TabView_themeresources.xaml:239）
const PAD_TOP: f32 = 8.0;
/// TabViewItemMinHeight / MinWidth / MaxWidth（:242-244）
const ITEM_H: f32 = 32.0;
const MIN_W: f32 = 100.0;
const MAX_W: f32 = 240.0;
/// 第一个标签左边：LeftContentColumn 至少 2 + ScrollViewer 第 0 列至少 2 + ScrollContentPresenter 左内边距 1 + ItemsPresenter.Header 4
const LEAD_COL: f32 = 2.0;
const LEAD: f32 = LEAD_COL + 2.0 + 1.0 + EDGE;
/// ItemsPresenter 的 Header / Footer 宽度
const EDGE: f32 = 4.0;
/// TabViewItemHeaderPaddingWithoutCloseButton 8,3,8,3，加上 TabContainer 的边框 1；选中时外边距 -1、内边距
/// TabViewSelectedItemHeaderPadding 9，文字位置不变
const PAD_X: f32 = 9.0;
/// TabViewItemHeaderFontSize、IconSize、IconMargin 0,0,10,0
const FONT: f32 = 12.0;
const ICON: f32 = 16.0;
const ICON_GAP: f32 = 10.0;
/// 底部向外的小圆弧（TabViewItem.cpp UpdateTabGeometry 里固定的 4）
const FOOT: f32 = 4.0;
/// TabViewItemSeparatorMargin 0,8,0,8
const SEP_MARGIN: f32 = 8.0;
/// 滚动按钮：TabViewItemScrollButtonWidth / Height、字号，容器内边距 8,0,3,3 与 3,0,8,3
const BTN_W: f32 = 32.0;
const BTN_H: f32 = 24.0;
const BTN_GLYPH: f32 = 8.0;
const BTN_PAD: [f32; 3] = [8.0, 3.0, 3.0];
const BTN_COL: f32 = BTN_PAD[0] + BTN_W + BTN_PAD[1];
/// c_scrollAmount；按住时先等 50 毫秒、之后每 100 毫秒一次（RepeatButton Delay / Interval）
const SCROLL_STEP: f32 = 50.0;
const REPEAT: (f64, f64) = (0.05, 0.1);
/// InfoBadge：ValueFontSize 11、ValueInfoBadgeTextMargin 4,0,4,2、MaxHeight 16；徽标与文字之间留 8
const BADGE_FONT: f32 = 11.0;
const BADGE_H: f32 = 16.0;
const BADGE_PAD: f32 = 4.0;
const BADGE_GAP: f32 = 8.0;

/// 一个标签：文字（自动翻译）、图标、数量
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabItem {
    pub text: String,
    pub icon: Option<char>,
    pub count: Option<usize>,
}
impl TabItem {
    pub fn new(text: &str) -> TabItem { TabItem { text: crate::i18n::tr(text), icon: None, count: None } }
    /// 图标（Segoe Fluent Icons 码位）
    pub fn icon(mut self, glyph: char) -> Self { self.icon = Some(glyph); self }
    /// 文字右边的数字徽标（InfoBadge）
    pub fn count(mut self, n: usize) -> Self { self.count = Some(n); self }
}

/// InfoBadge（数字）：以 (x, cy) 为左边缘中点画出来，返回宽度；cv 为 None 时只量宽度。
/// 宽度不小于高度（InfoBadge::MeasureOverride），圆角是高度的一半（OnSizeChanged）
pub fn info_badge(cv: Option<&mut Canvas>, cx: &Ctx, value: usize, x: f32, cy: f32) -> f32 {
    let text = value.to_string();
    let w = lr_ceil((draw::text_w(cx, &text, BADGE_FONT, 400) + BADGE_PAD * 2.0).max(BADGE_H), cx.scale);
    if let Some(cv) = cv {
        let r = draw::snap(Rect::new(x, cy - BADGE_H * 0.5, w, BADGE_H), cx.scale);
        draw::fill_rrect(cv, r, r.h * 0.5, draw::col(cx, "AccentFillColorDefaultBrush", 0xFF00_5FB8));
        draw::text_center_ink(cv, cx, &text, r.x + r.w * 0.5, r.y + r.h * 0.5, BADGE_FONT, 400, draw::col(cx, "TextOnAccentFillColorPrimaryBrush", 0xFFFF_FFFF));
    }
    w
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part { Tab(usize), Back, Forward }

/// 标签条
pub struct TabStripW {
    items: Vec<TabItem>,
    selected: usize,
    rect: Rect,
    over: Option<Part>,
    pressed: Option<Part>,
    /// 按住滚动按钮：下一次滚动的时刻
    repeat: f64,
    /// 横向滚动量；要把选中的标签滚到看得见
    scroll: f32,
    reveal: bool,
    focused: bool,
    kbd: bool,
    focus_i: usize,
    enabled: bool,
    changed: bool,
}
impl TabStripW {
    fn new(items: Vec<TabItem>, selected: usize) -> TabStripW {
        TabStripW { items, selected, rect: Rect::default(), over: None, pressed: None, repeat: 0.0, scroll: 0.0, reveal: true, focused: false, kbd: false, focus_i: selected, enabled: true, changed: false }
    }
    /// 每个标签的宽度（TabView::UpdateTabWidths，Equal）与放不放得下
    fn tab_w(&self) -> (f32, bool) {
        let n = self.items.len().max(1) as f32;
        let avail = (self.rect.w - LEAD_COL).max(1.0);
        let w = ((avail - EDGE * 2.0) / n).clamp(MIN_W, MAX_W);
        (w, w * n + EDGE * 2.0 > avail + 0.01)
    }
    /// 标签能显示的范围（放不下时让出两个滚动按钮）与最大滚动量
    fn view(&self) -> (Rect, f32) {
        let (w, over) = self.tab_w();
        let (y, h) = (self.rect.y, PAD_TOP + ITEM_H);
        if !over { return (Rect::new(self.rect.x, y, self.rect.w, h), 0.0); }
        let x = self.rect.x + LEAD_COL + BTN_COL;
        let v = Rect::new(x, y, (self.rect.right() - BTN_COL - x).max(1.0), h);
        (v, (w * self.items.len() as f32 + EDGE * 2.0 + 1.0 - v.w).max(0.0))
    }
    fn cells(&self) -> Vec<Rect> {
        let (w, over) = self.tab_w();
        let (v, max) = self.view();
        let x0 = if over { v.x + 1.0 + EDGE - self.scroll.clamp(0.0, max) } else { self.rect.x + LEAD };
        (0..self.items.len()).map(|i| Rect::new(x0 + i as f32 * w, self.rect.y + PAD_TOP, w, ITEM_H)).collect()
    }
    /// 滚动按钮（左、右）；都放得下时没有
    fn buttons(&self) -> Option<[Rect; 2]> {
        if !self.tab_w().1 { return None; }
        let y = self.rect.y + PAD_TOP + ITEM_H - BTN_PAD[2] - BTN_H;
        Some([Rect::new(self.rect.x + LEAD_COL + BTN_PAD[0], y, BTN_W, BTN_H), Rect::new(self.rect.right() - BTN_PAD[0] - BTN_W, y, BTN_W, BTN_H)])
    }
    fn at(&self, x: f32, y: f32) -> Option<Part> {
        if let Some([a, b]) = self.buttons() {
            if a.contains(x, y) { return Some(Part::Back); }
            if b.contains(x, y) { return Some(Part::Forward); }
        }
        if !self.view().0.contains(x, y) { return None; }
        self.cells().iter().position(|c| c.contains(x, y)).map(Part::Tab)
    }
    fn select(&mut self, i: usize) -> bool {
        if i == self.selected || i >= self.items.len() { return false; }
        self.selected = i; self.focus_i = i; self.reveal = true; self.changed = true; true
    }
    fn scroll_by(&mut self, d: f32) -> bool {
        let max = self.view().1;
        let to = (self.scroll + d).clamp(0.0, max);
        let moved = (to - self.scroll).abs() > 0.01;
        self.scroll = to;
        moved
    }
    /// 滚到能看见第 i 个标签
    fn bring_into_view(&mut self, i: usize) {
        let (v, max) = self.view();
        let Some(c) = self.cells().get(i).copied() else { return };
        if c.x < v.x + EDGE { self.scroll -= v.x + EDGE - c.x; } else if c.right() > v.right() - EDGE { self.scroll += c.right() + EDGE - v.right(); }
        self.scroll = self.scroll.clamp(0.0, max);
    }
    fn can(&self, p: Part) -> bool {
        let max = self.view().1;
        match p { Part::Back => self.scroll > 0.1, Part::Forward => self.scroll < max - 0.1, Part::Tab(_) => true }
    }
}

fn fill_path(cv: &mut Canvas, path: &tiny_skia::Path, argb: u32, mask: Option<&tiny_skia::Mask>) {
    let mut p = tiny_skia::Paint::default();
    p.set_color(crate::canvas::color(argb));
    p.anti_alias = true;
    let xf = cv.xf();
    cv.pm.fill_path(path, &p, tiny_skia::FillRule::Winding, xf, mask);
}

/// 圆弧用三次贝塞尔近似时控制点离端点的距离（半径为 1）
const K: f32 = 0.552_284_8;

/// 选中标签的轮廓（TabViewItem::UpdateTabGeometry）：从左下角向外 4 的圆弧起，沿左边、上面两个圆角到右下角。
/// `d`：整条轮廓向里缩多少（描边画线的中心时用半个线宽）；`bottom`：轮廓下沿
fn outline(c: Rect, rad: f32, d: f32, bottom: f32, close: bool) -> Option<tiny_skia::Path> {
    let (l, r, t) = (c.x + d, c.right() - d, c.y + d);
    let (rt, f) = ((rad - d).max(0.1), FOOT + d);
    let mut p = tiny_skia::PathBuilder::new();
    p.move_to(l - f, bottom);
    p.cubic_to(l - f + f * K, bottom, l, bottom - f + f * K, l, bottom - f);
    p.line_to(l, t + rt);
    p.cubic_to(l, t + rt - rt * K, l + rt - rt * K, t, l + rt, t);
    p.line_to(r - rt, t);
    p.cubic_to(r - rt + rt * K, t, r, t + rt - rt * K, r, t + rt);
    p.line_to(r, bottom - f);
    p.cubic_to(r, bottom - f + f * K, r + f - f * K, bottom, r + f, bottom);
    if close { p.close(); }
    p.finish()
}

impl Control for TabStripW {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { (LEAD + EDGE + MAX_W * self.items.len() as f32, PAD_TOP + ITEM_H) }
    fn measure_w(&mut self, cx: &Ctx, avail_w: f32) -> (f32, f32) { let (w, h) = self.measure(cx); (w.min(avail_w.max(1.0)), h) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
        let max = self.view().1;
        self.scroll = self.scroll.clamp(0.0, max);
        if std::mem::take(&mut self.reveal) { let i = self.selected; self.bring_into_view(i); }
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let hair = draw::hair(s);
        let line = draw::col(cx, "DividerStrokeColorDefaultBrush", 0x0F00_0000);
        let rad = cx.res.get("OverlayCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).map(|c| c[0]).unwrap_or(8.0);
        let strip = draw::snap(self.rect, s);
        let bottom = lr(self.rect.y + PAD_TOP + ITEM_H, s);
        let (view, _) = self.view();
        let over = self.buttons();
        // 标签按物理像素对齐：竖边不发虚
        let cells: Vec<Rect> = self.cells().iter().map(|c| { let (x0, x1) = (lr(c.x, s), lr(c.right(), s)); Rect::new(x0, lr(c.y, s), x1 - x0, bottom - lr(c.y, s)) }).collect();
        let sel = cells.get(self.selected).copied();
        // 下沿的线：在选中的标签（连同两边的圆弧）下面断开
        let (vx0, vx1) = if over.is_some() { (lr(view.x, s), lr(view.right(), s)) } else { (strip.x, strip.right()) };
        let hole = sel.map(|c| (c.x - FOOT, c.right() + FOOT)).filter(|h| h.1 > vx0 && h.0 < vx1);
        let mut run = |a: f32, b: f32| if b > a { draw::fill_rect(cv, Rect::new(a, bottom - hair, b - a, hair), line); };
        match hole {
            Some((a, b)) => { run(strip.x, a.max(vx0)); run(b.min(vx1), strip.right()); }
            None => run(strip.x, strip.right()),
        }
        // 放不下时标签裁剪在滚动区里
        let mask = over.as_ref().and_then(|_| cv.clip_mask(Rect::new(vx0, strip.y, vx1 - vx0, strip.h)));
        if let Some(c) = sel {
            // 不填底色：WinUI 填的是 SolidBackgroundFillColorTertiary（不透明），窗口用云母时会盖出一块灰。选中的标签和下面的页面本来
            // 就是同一片，直接透出页面即可，形状由边线表示
            // 边线在标签外侧一像素（TabContainer 外边距 -1），与两边的圆弧、下沿的线连成一条
            let o = Rect::new(c.x - hair, c.y, c.w + hair * 2.0, c.h);
            if let Some(p) = outline(o, rad, hair * 0.5, bottom - hair * 0.5, false) {
                let mut paint = tiny_skia::Paint::default();
                paint.set_color(crate::canvas::color(line));
                paint.anti_alias = true;
                let st = tiny_skia::Stroke { width: hair, ..tiny_skia::Stroke::default() };
                let xf = cv.xf();
                cv.pm.stroke_path(&p, &paint, &st, xf, mask.as_ref());
            }
        }
        for (i, c) in cells.iter().enumerate() {
            if c.right() < vx0 || c.x > vx1 { continue; }
            let it = &self.items[i];
            let on = i == self.selected;
            let hover = self.enabled && self.over == Some(Part::Tab(i));
            let down = hover && self.pressed == Some(Part::Tab(i));
            if !on && hover {
                // 背景画在边框以内（BackgroundSizing=InnerBorderEdge），只有上面两个角是圆的
                let key = if down { "LayerOnMicaBaseAltFillColorDefaultBrush" } else { "LayerOnMicaBaseAltFillColorSecondaryBrush" };
                let r = Rect::new(c.x + hair, c.y + hair, c.w - hair * 2.0, c.h - hair * 2.0);
                if let Some(p) = crate::geom::rounded_corners_path(r, [rad - hair, rad - hair, 0.0, 0.0], None, true) { fill_path(cv, &p, draw::col(cx, key, 0x0A00_0000), mask.as_ref()); }
            }
            // 分隔线（DividerStrokeColorDefault）
            // （最后一个标签后面没有“新建”按钮，不画）
            if !on && i + 1 != self.selected && !hover && i + 1 < self.items.len() {
                let x = c.right() - hair;
                if x >= vx0 && x < vx1 { draw::fill_rect(cv, Rect::new(x, lr(c.y + SEP_MARGIN, s), hair, lr(ITEM_H - SEP_MARGIN * 2.0, s)), draw::col(cx, "DividerStrokeColorDefaultBrush", 0x0F00_0000)); }
            }
            let fg = if !self.enabled { draw::col(cx, "TextFillColorDisabledBrush", 0x5C00_0000) }
                else if on { draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000) }
                else if down { draw::col(cx, "TextFillColorTertiaryBrush", 0x7200_0000) }
                else { draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000) };
            // 滚动到一半的标签：内容画进只有可见部分的画布再贴回来
            let clipped = c.x < vx0 || c.right() > vx1;
            let mut part = if clipped { let (a, b) = (c.x.max(vx0), c.right().min(vx1)); let mut t = Canvas::new((((b - a) * s).round() as u32).max(1), ((c.h * s).round() as u32).max(1), s); t.off = ((a * s).round(), (c.y * s).round()); Some(t) } else { None };
            {
                let cv: &mut Canvas = match part.as_mut() { Some(t) => t, None => &mut *cv };
                let mut x = c.x + PAD_X;
                if let Some(g) = it.icon {
                    draw::glyph(cv, cx, g, lr(x, s), lr(c.y + (ITEM_H - ICON) * 0.5, s), ICON, fg);
                    x += ICON + ICON_GAP;
                }
                let weight = if on { 600 } else { 400 };
                let badge = it.count.map(|n| info_badge(None, cx, n, 0.0, 0.0) + BADGE_GAP).unwrap_or(0.0);
                let room = (c.right() - PAD_X - badge - x).max(0.0);
                draw::text_ellipsis(cv, cx, &it.text, lr(x, s), c.y, ITEM_H, room, FONT, weight, fg);
                if let Some(n) = it.count {
                    let tw = draw::text_w(cx, &it.text, FONT, weight).min(room);
                    info_badge(Some(cv), cx, n, x + tw + BADGE_GAP, c.y + ITEM_H * 0.5);
                }
                if self.focused && self.kbd && self.focus_i == i { crate::ui::paint_focus(cv, cx, Rect::new(c.x, c.y, c.w, c.h), [0.0; 4], [rad, rad, 0.0, 0.0]); }
            }
            if let Some(t) = part { cv.composite(&t, t.off.0, t.off.1, 1.0, 1.0); }
        }
        if let Some(btns) = over {
            for (r, p, g) in [(btns[0], Part::Back, '\u{EDD9}'), (btns[1], Part::Forward, '\u{EDDA}')] {
                let can = self.enabled && self.can(p);
                let hover = can && self.over == Some(p);
                let bg = if hover && self.pressed == Some(p) { Some("SubtleFillColorTertiaryBrush") } else if hover { Some("SubtleFillColorSecondaryBrush") } else { None };
                let r = draw::snap(r, s);
                if let Some(k) = bg { draw::fill_rrect(cv, r, 4.0, draw::col(cx, k, 0x0900_0000)); }
                let fg = draw::col(cx, if can { "TextFillColorSecondaryBrush" } else { "TextFillColorDisabledBrush" }, 0x9E00_0000);
                let (gx, gy) = (lr(r.x + (r.w - BTN_GLYPH) * 0.5, s), lr(r.y + (r.h - BTN_GLYPH) * 0.5, s));
                if !draw::glyph(cv, cx, g, gx, gy, BTN_GLYPH, fg) { draw::chevron(cv, r.x + r.w * 0.5, r.y + r.h * 0.5, BTN_GLYPH, if p == Part::Back { 2 } else { 3 }, 1.0, fg); }
            }
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        let code = |p: Option<Part>| match p { None => 0, Some(Part::Back) => 1, Some(Part::Forward) => 2, Some(Part::Tab(i)) => i as u64 + 3 };
        v.r(self.rect).u(self.selected as u64).u(code(self.over)).u(code(self.pressed)).f(self.scroll).b(self.focused && self.kbd).u(self.focus_i as u64).b(self.enabled);
        for it in &self.items { v.s(&it.text).u(it.count.map(|n| n as u64 + 1).unwrap_or(0)).u(it.icon.map(|c| c as u64).unwrap_or(0)); }
    }
    /// 按住滚动按钮时连续滚动
    fn pre_frame(&mut self, now: f64) -> bool {
        if let Some(p @ (Part::Back | Part::Forward)) = self.pressed {
            if self.over == Some(p) && now >= self.repeat {
                self.repeat = now + REPEAT.1;
                self.scroll_by(if p == Part::Back { -SCROLL_STEP } else { SCROLL_STEP });
            }
        }
        false
    }
    fn animating(&self, _now: f64) -> bool { matches!(self.pressed, Some(p @ (Part::Back | Part::Forward)) if self.over == Some(p) && self.can(p)) }
    fn wheel(&mut self, _x: f32, _y: f32, delta: f32, _horiz: bool, _cx: &Ctx) -> bool { self.tab_w().1 && self.scroll_by(-delta * SCROLL_STEP) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if !self.enabled { return false; }
        match *e {
            Input::Move(x, y) => { self.over = self.at(x, y); false }
            Input::Down(x, y, _) => {
                self.pressed = self.at(x, y);
                self.over = self.pressed;
                if matches!(self.pressed, Some(Part::Back | Part::Forward)) {
                    self.scroll_by(if self.pressed == Some(Part::Back) { -SCROLL_STEP } else { SCROLL_STEP });
                    self.repeat = cx.now + REPEAT.0 + REPEAT.1;
                }
                false
            }
            Input::Up(x, y) => match self.pressed.take() { Some(Part::Tab(i)) if self.at(x, y) == Some(Part::Tab(i)) => self.select(i), _ => false },
            Input::Leave => { self.over = None; self.pressed = None; false }
            Input::Key { vk, down: true, ctrl, shift } => {
                let n = self.items.len();
                if n == 0 { return false; }
                match vk {
                    // Ctrl+Tab / Ctrl+Shift+Tab：首尾循环
                    0x09 if ctrl => { let i = self.selected; self.select(if shift { (i + n - 1) % n } else { (i + 1) % n }) }
                    0x0D | 0x20 => { let i = self.focus_i; self.select(i) }
                    0x25 | 0x27 | 0x24 | 0x23 => {
                        self.focus_i = match vk { 0x25 => self.focus_i.saturating_sub(1), 0x27 => (self.focus_i + 1).min(n - 1), 0x24 => 0, _ => n - 1 };
                        let i = self.focus_i;
                        self.bring_into_view(i);
                        false
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.focused = f; self.kbd = kbd; if f { self.focus_i = self.selected; } }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
}

impl<'a> Ui<'a> {
    /// 选择夹：一排标签，下面是选中那一类的内容。`selected` 是选中的序号，内容由 `f(ui, 选中序号)` 放进去。
    /// 标签文字自动翻译；返回 `f` 的返回值
    #[track_caller]
    pub fn tab_view<R>(&mut self, selected: &mut usize, items: &[TabItem], f: impl FnOnce(&mut Ui<'a>, usize) -> R) -> R {
        if *selected >= items.len() { *selected = items.len().saturating_sub(1); }
        let fill = Lp { fill: true, ..Lp::default() };
        self.container(Cont::column(16.0), Deco::None, Some(fill), |ui| {
            let id = ui.next_id();
            let (w, ev, _) = ui.widget(id, || TabStripW::new(items.to_vec(), *selected));
            if w.items.as_slice() != items { w.items = items.to_vec(); w.reveal = true; }
            if ev.changed { *selected = w.selected.min(items.len().saturating_sub(1)); }
            else if w.selected != *selected { w.selected = *selected; w.focus_i = *selected; w.reveal = true; }
            if let Some(n) = ui.core.get_mut(id) { n.lp.fill = true; }
            let tab = *selected;
            ui.container(Cont::column(12.0), Deco::None, Some(fill), |ui| ui.keyed(tab, |ui| f(ui, tab)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(n: usize, width: f32) -> TabStripW {
        let mut w = TabStripW::new((0..n).map(|i| TabItem::new(&format!("{i}"))).collect(), 0);
        w.set_rect(Rect::new(0.0, 0.0, width, PAD_TOP + ITEM_H));
        w
    }

    #[test]
    fn tabs_share_the_width_between_the_official_limits() {
        // 放得下：每个最宽 240，第一个从 9 开始
        let two = strip(2, 900.0);
        assert_eq!(two.cells()[0], Rect::new(9.0, 8.0, 240.0, 32.0));
        assert!(two.buttons().is_none());
        // 平分可用宽度
        let five = strip(5, 900.0);
        assert!((five.cells()[4].w - (900.0 - 2.0 - 8.0) / 5.0).abs() < 0.01);
        // 到了 100 还放不下：出现滚动按钮
        let many = strip(12, 900.0);
        assert_eq!(many.cells()[3].w, 100.0);
        assert!(many.buttons().is_some());
    }

    #[test]
    fn hidden_tabs_can_be_scrolled_into_view() {
        let mut w = strip(12, 600.0);
        assert!(!w.can(Part::Back) && w.can(Part::Forward));
        assert!(w.select(11));
        w.set_rect(w.rect);
        let (v, max) = w.view();
        assert!((w.scroll - max).abs() < 0.01 && !w.can(Part::Forward));
        assert!(w.cells()[11].right() <= v.right() + 0.01);
        // 按钮下面不会点到标签
        let [back, _] = w.buttons().unwrap();
        assert_eq!(w.at(back.x + 4.0, back.y + 4.0), Some(Part::Back));
    }
}
