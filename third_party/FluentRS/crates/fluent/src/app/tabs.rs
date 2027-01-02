//! Tabs = 顶部导航（NavigationView PaneDisplayMode=Top 的条目，只有文字 = ContentOnly）：
//! - 条目：MUX_NavigationViewItemPresenterStyleWhenOnTopPane（NavigationView_themeresources.xaml:723-908）。LayoutRoot 外边距
//!   NavigationViewItemButtonMargin 4,2、圆角 ControlCornerRadius；文字边距 TopNavigationViewItemContentOnlyContentPresenterMargin 12,0、
//!   字号 ControlContentThemeFontSize、常规字重（选中也不加粗）；高 = NavigationViewTopPaneHeight 48。
//! - 状态：底色 / 前景按 PointerStates（Normal / PointerOver / Pressed / Selected / PointerOverSelected / PressedSelected）与 Disabled，
//!   全部是 Setter 直接切换（没有 BrushTransition）。选中项的悬停 / 按下底色是透明的（TopNavigationViewItemBackgroundSelected*）。
//! - 选中指示条：SelectionIndicatorGrid（ContentOnly 时 Margin 12,0,12,4，底部、水平居中）里的 16×3 圆角 2 矩形（:903-904）。
//! - 切换动画：NavigationView::AnimateSelectionChanged / PlayIndicatorAnimations（NavigationView.cpp:2239-2470）顶部版本——与左侧导航同一套：
//!   600 ms，位置在 0.333 处单步跳变；ScaleX 0→0.333 从 1 拉长到 |Δ|/16+1（缓动 0.9,0.1,1.0,0.2），0.333→1 收回 1（缓动 0.1,0.9,0.2,1.0）；
//!   CenterPoint.X 200 ms 处单步换边；旧指示条在 0.333 之后淡出。指示条在各自条目的 LayoutRoot 里，LayoutRoot 有圆角就带圆角裁剪
//!   （与 nav.rs 相同的分析），所以拉伸只在各自条目之内可见：旧条在本条目里伸向新条目、到边缘消失，新条从靠近旧条的一侧进入后收拢。
//! - 键盘：←→ 在条目间移动焦点（系统焦点框画在 LayoutRoot 上），Enter / 空格选中；Home / End 移到首 / 末项。
use super::draw;
use super::ui::{Resp, Ui};
use crate::anim::bezier_ease;
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::{rounded_corners_path, Rect};
use crate::ui::{lr, Ctx, Host, Input};
use crate::vis::V;

/// NavigationView.cpp:2218-2221（c_frame1point1/2、c_frame2point1/2）与 PlayIndicatorAnimations 的时长
const IND_DURATION: f64 = 0.6;
const IND_CENTER_DURATION: f64 = 0.2;
const IND_STEP: f32 = 0.333;
const IND_FRAME1: [f32; 4] = [0.9, 0.1, 1.0, 0.2];
const IND_FRAME2: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// SelectionIndicator（:904）
const IND_W: f32 = 16.0;
const IND_H: f32 = 3.0;
const IND_R: f32 = 2.0;
/// SelectionIndicatorGrid.Margin（ContentOnly，:805）底边 4
const IND_BOTTOM: f32 = 4.0;

pub struct TabsW {
    pub items: Vec<String>,
    pub selected: usize,
    pub rect: Rect,
    prev: usize,
    t_change: f64,
    over: Option<usize>,
    pressed: Option<usize>,
    focused: bool,
    kbd: bool,
    /// 键盘焦点所在条目（←→ 移动，Enter / 空格选中）
    focus_i: usize,
    enabled: bool,
    changed: bool,
    widths: Vec<f32>,
    /// 外边距 / 文字边距 / 高度 / 字号（从主题资源取，measure 时更新）
    m: [f32; 4],
    cm: [f32; 4],
    h: f32,
    fs: f32,
}
impl TabsW {
    pub fn new(items: Vec<String>, sel: usize) -> TabsW {
        TabsW { items, selected: sel, rect: Rect::default(), prev: sel, t_change: -10.0, over: None, pressed: None, focused: false, kbd: false, focus_i: sel, enabled: true, changed: false, widths: Vec::new(),
            m: [4.0, 2.0, 4.0, 2.0], cm: [12.0, 0.0, 12.0, 0.0], h: 48.0, fs: 14.0 }
    }
    /// 各条目（整个 NavigationViewItem）的矩形
    fn cells(&self) -> Vec<Rect> {
        let mut x = self.rect.x;
        self.widths.iter().map(|w| { let cw = self.m[0] + self.cm[0] + w + self.cm[2] + self.m[2]; let r = Rect::new(x, self.rect.y, cw, self.h); x += cw; r }).collect()
    }
    /// LayoutRoot（底色、圆角裁剪、焦点框都在它上面）
    fn root_of(&self, c: Rect) -> Rect { c.deflate(self.m) }
    fn select(&mut self, i: usize, now: f64) -> bool {
        if i == self.selected || i >= self.items.len() { return false; }
        self.prev = self.selected; self.selected = i; self.focus_i = i; self.t_change = now; self.changed = true; true
    }
    fn at(&self, x: f32, y: f32) -> Option<usize> { self.cells().iter().position(|c| c.contains(x, y)) }
    fn ind_animating(&self, now: f64) -> bool { now - self.t_change < IND_DURATION && self.prev != self.selected }
}
impl Control for TabsW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let th = |k: &str, d: [f32; 4]| cx.res.get(k).and_then(|r| cx.res.v_thick(crate::res::Val::R(r))).unwrap_or(d);
        self.m = th("NavigationViewItemButtonMargin", [4.0, 2.0, 4.0, 2.0]);
        self.cm = th("TopNavigationViewItemContentOnlyContentPresenterMargin", [12.0, 0.0, 12.0, 0.0]);
        self.h = cx.res.num("NavigationViewTopPaneHeight").unwrap_or(48.0);
        self.fs = cx.res.num("ControlContentThemeFontSize").unwrap_or(14.0);
        self.widths = self.items.iter().map(|t| draw::text_w(cx, t, self.fs, 400).ceil()).collect();
        let w: f32 = self.cells().iter().map(|c| c.w).sum();
        (w.max(1.0), self.h)
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if self.widths.len() != self.items.len() { self.measure(cx); }
        let s = cx.scale;
        let now = cx.now;
        let corner = cx.res.get("ControlCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).unwrap_or([4.0; 4]);
        let cells = self.cells();
        for (i, c) in cells.iter().enumerate() {
            let sel = i == self.selected;
            let over = self.enabled && self.over == Some(i);
            let pressed = over && self.pressed == Some(i);
            // PointerStates（:735-778）
            let (bk, fk) = match (sel, pressed, over) {
                (false, true, _) => ("TopNavigationViewItemBackgroundPressed", "TopNavigationViewItemForegroundPressed"),
                (false, false, true) => ("TopNavigationViewItemBackgroundPointerOver", "TopNavigationViewItemForegroundPointerOver"),
                (false, false, false) => ("NavigationViewItemBackground", "TopNavigationViewItemForeground"),
                (true, true, _) => ("TopNavigationViewItemBackgroundSelectedPressed", "TopNavigationViewItemForegroundSelectedPressed"),
                (true, false, true) => ("TopNavigationViewItemBackgroundSelectedPointerOver", "TopNavigationViewItemForegroundSelectedPointerOver"),
                (true, false, false) => ("TopNavigationViewItemBackgroundSelected", "TopNavigationViewItemForegroundSelected"),
            };
            let root = self.root_of(*c);
            let bg = draw::col(cx, bk, 0);
            if bg >> 24 != 0 { draw::fill_rrect(cv, root, corner[0], bg); }
            let fg = if self.enabled { draw::col(cx, fk, 0xE4000000) } else { draw::col(cx, "TopNavigationViewItemForegroundDisabled", 0x5C000000) };
            draw::text_vc(cv, cx, &self.items[i], lr(root.x + self.cm[0], s), root.y, root.h, self.fs, 400, fg);
            if self.focused && self.kbd && self.focus_i == i { crate::ui::paint_focus(cv, cx, root, [0.0; 4], corner); }
        }
        // 选中指示条
        let fill = if self.enabled { draw::col(cx, "NavigationViewSelectionIndicatorForeground", draw::accent(cx)) } else { draw::col(cx, "TopNavigationViewItemForegroundDisabled", 0x5C000000) };
        let base = |c: Rect| -> (f32, f32) { let root = self.root_of(c); (lr(root.x + (root.w - IND_W) * 0.5, s), lr(root.bottom() - IND_BOTTOM - IND_H, s)) };
        let draw_ind = |cv: &mut Canvas, x: f32, y: f32, pos: f32, scale: f32, center: f32, op: f32, clip: Option<Rect>| {
            if op <= 0.0 { return; }
            let mask = clip.and_then(|r| {
                let p = rounded_corners_path(r, corner, None, true)?;
                let mut mk = tiny_skia::Mask::new(cv.pm.width(), cv.pm.height())?;
                mk.fill_path(&p, tiny_skia::FillRule::Winding, true, cv.xf());
                Some(mk)
            });
            let rect = Rect::new(0.0, 0.0, IND_W, IND_H);
            let Some(path) = rounded_corners_path(rect, [IND_R; 4], None, true) else { return };
            let xf = cv.xf().pre_translate(x + pos + center, y).pre_scale(scale, 1.0).pre_translate(-center, 0.0);
            let mut p = tiny_skia::Paint::default();
            p.set_color(crate::canvas::color(draw::alpha(fill, op)));
            p.anti_alias = true;
            cv.pm.fill_path(&path, &p, tiny_skia::FillRule::Winding, xf, mask.as_ref());
        };
        if cx.anim && self.ind_animating(now) {
            if let (Some(&a), Some(&b)) = (cells.get(self.prev), cells.get(self.selected)) {
                let (px, py) = base(a);
                let (nx, ny) = base(b);
                let d = nx - px; // nextPos − prevPos（TransformToVisual(PaneContentGrid).X，cpp:2293-2297）
                let p = ((now - self.t_change) / IND_DURATION) as f32;
                let tc = now - self.t_change;
                let ind = |from: f32, to: f32, out: bool| -> (f32, f32, f32, f32) {
                    let s1 = (to - from).abs() / IND_W + 1.0;
                    let pos = if p < IND_STEP { from } else { to };
                    let scale = if p < IND_STEP { 1.0 + (s1 - 1.0) * bezier_ease(IND_FRAME1, p / IND_STEP) } else { s1 + (1.0 - s1) * bezier_ease(IND_FRAME2, (p - IND_STEP) / (1.0 - IND_STEP)) };
                    let center = if (tc < IND_CENTER_DURATION) == (from < to) { 0.0 } else { IND_W };
                    let op = if out && p >= IND_STEP { 1.0 - bezier_ease(IND_FRAME2, (p - IND_STEP) / (1.0 - IND_STEP)) } else { 1.0 };
                    (pos, scale, center, op)
                };
                let (pp, ps, pc, po) = ind(0.0, d, true);
                draw_ind(cv, px, py, pp, ps, pc, po, Some(self.root_of(a)));
                let (np, ns, nc, no) = ind(-d, 0.0, false);
                draw_ind(cv, nx, ny, np, ns, nc, no, Some(self.root_of(b)));
                return;
            }
        }
        if let Some(&c) = cells.get(self.selected) { let (x, y) = base(c); draw_ind(cv, x, y, 0.0, 1.0, 0.0, 1.0, None); }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).u(self.selected as u64).u(self.prev as u64).u(self.over.map(|x| x as u64 + 1).unwrap_or(0)).u(self.pressed.map(|x| x as u64 + 1).unwrap_or(0))
            .b(self.focused && self.kbd).u(self.focus_i as u64).b(self.enabled);
        for t in &self.items { v.s(t); }
        v.anim(cx.anim && self.ind_animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool { self.ind_animating(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        if !self.enabled { return false; }
        match *e {
            Input::Move(x, y) => { self.over = self.at(x, y); false }
            Input::Down(x, y, _) => { self.pressed = self.at(x, y); false }
            Input::Up(x, y) => { let p = self.pressed.take(); if let Some(i) = p { if self.at(x, y) == Some(i) { return self.select(i, cx.now); } } false }
            Input::Leave => { self.over = None; self.pressed = None; false }
            Input::Key { vk, down: true, .. } => {
                let n = self.items.len();
                if n == 0 { return false; }
                match vk {
                    0x25 => { self.focus_i = self.focus_i.saturating_sub(1); false }
                    0x27 => { self.focus_i = (self.focus_i + 1).min(n - 1); false }
                    0x24 => { self.focus_i = 0; false }
                    0x23 => { self.focus_i = n - 1; false }
                    0x0D | 0x20 => { let i = self.focus_i; self.select(i, cx.now) }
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
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { 0 }
}

impl<'a> Ui<'a> {
    /// 顶部导航式选项卡：selected 为选中序号；标题自动翻译。内容请在下面按 selected 自己分支显示。
    #[track_caller]
    pub fn tabs(&mut self, selected: &mut usize, items: &[&str]) -> Resp<'_, 'a, TabsW> {
        let id = self.next_id();
        let now = self.cx.now;
        let ts: Vec<String> = items.iter().map(|t| crate::i18n::tr(t)).collect();
        let (w, ev, _) = self.widget(id, || TabsW::new(ts.clone(), *selected));
        if w.items != ts { w.items = ts; w.widths.clear(); }
        if ev.changed { *selected = w.selected; } else if w.selected != *selected && *selected < w.items.len() { w.prev = w.selected; w.selected = *selected; w.focus_i = *selected; w.t_change = now; }
        Resp::new(self, id, ev)
    }
}
