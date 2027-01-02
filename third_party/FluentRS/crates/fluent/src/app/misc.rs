//! 小组件：状态色、标签（Tag）、徽标（Badge）、分页（Pagination）。
use super::draw;
use super::ui::{Resp, Ui};
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::ui::{lr, Ctx, Host, Input};
use crate::vis::V;

/// 严重程度（信息栏、通知、标签共用）
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Severity { Info, Success, Warning, Error }
impl Severity {
    pub fn legacy(self) -> crate::infobar::Severity {
        match self { Severity::Info => crate::infobar::Severity::Informational, Severity::Success => crate::infobar::Severity::Success, Severity::Warning => crate::infobar::Severity::Warning, Severity::Error => crate::infobar::Severity::Error }
    }
    /// (图标圆底色, 图标前景色)
    pub fn colors(self, cx: &Ctx) -> (u32, u32) {
        let dark = draw::is_dark(cx);
        let fg = draw::col(cx, "TextFillColorInverseBrush", if dark { 0xE4000000 } else { 0xFFFFFFFF });
        let c = match self {
            Severity::Info => draw::col(cx, "SystemFillColorAttentionBrush", draw::accent(cx)),
            Severity::Success => draw::col(cx, "SystemFillColorSuccessBrush", if dark { 0xFF6CCB5F } else { 0xFF0F7B0F }),
            Severity::Warning => draw::col(cx, "SystemFillColorCautionBrush", if dark { 0xFFFCE100 } else { 0xFF9D5D00 }),
            Severity::Error => draw::col(cx, "SystemFillColorCriticalBrush", if dark { 0xFFFF99A4 } else { 0xFFC42B1C }),
        };
        (c, fg)
    }
    /// 浅色底（标签、行高亮）
    pub fn background(self, cx: &Ctx) -> u32 {
        let dark = draw::is_dark(cx);
        match self {
            Severity::Info => draw::col(cx, "SystemFillColorAttentionBackgroundBrush", if dark { 0x08FFFFFF } else { 0x80F6F6F6 }),
            Severity::Success => draw::col(cx, "SystemFillColorSuccessBackgroundBrush", if dark { 0xFF393D1B } else { 0xFFDFF6DD }),
            Severity::Warning => draw::col(cx, "SystemFillColorCautionBackgroundBrush", if dark { 0xFF433519 } else { 0xFFFFF4CE }),
            Severity::Error => draw::col(cx, "SystemFillColorCriticalBackgroundBrush", if dark { 0xFF442726 } else { 0xFFFDE7E9 }),
        }
    }
}
/// 在圆心 (x, y) 画状态符号（i / ✓ / ! / ✕），半径约 8
pub fn sev_glyph(cv: &mut Canvas, sev: Severity, x: f32, y: f32, c: u32) {
    match sev {
        Severity::Info => { draw::fill_circle(cv, x, y - 3.2, 1.0, c); draw::poly(cv, &[(x, y - 0.8), (x, y + 3.6)], 1.6, c); }
        Severity::Success => draw::check(cv, x, y + 0.4, 8.0, 1.5, c),
        Severity::Warning => { draw::poly(cv, &[(x, y - 4.0), (x, y + 1.0)], 1.6, c); draw::fill_circle(cv, x, y + 3.6, 1.0, c); }
        Severity::Error => draw::cross(cv, x, y, 6.0, 1.5, c),
    }
}

// ── 标签 ──────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum TagKind { Neutral, Accent, Success, Warning, Error }
pub struct TagW { pub text: String, pub kind: TagKind, pub rect: Rect, pub closable: bool, over_x: bool, pressed_x: bool, closed: bool }
impl TagW {
    fn colors(&self, cx: &Ctx) -> (u32, u32) {
        let dark = draw::is_dark(cx);
        match self.kind {
            TagKind::Neutral => (draw::col(cx, "ControlFillColorSecondaryBrush", if dark { 0x15FFFFFF } else { 0x80F9F9F9 }), draw::col(cx, "TextFillColorPrimaryBrush", 0xE4000000)),
            TagKind::Accent => (draw::alpha(draw::accent(cx), if dark { 0.22 } else { 0.12 }), draw::col(cx, "AccentTextFillColorPrimaryBrush", draw::accent(cx))),
            TagKind::Success => (Severity::Success.background(cx), Severity::Success.colors(cx).0),
            TagKind::Warning => (Severity::Warning.background(cx), if dark { Severity::Warning.colors(cx).0 } else { 0xFF8A5100 }),
            TagKind::Error => (Severity::Error.background(cx), Severity::Error.colors(cx).0),
        }
    }
    fn xbox(&self) -> Rect { Rect::new(self.rect.right() - 22.0, self.rect.y + (self.rect.h - 16.0) * 0.5, 16.0, 16.0) }
}
impl Control for TagW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { let w = draw::text_w(cx, &self.text, 12.0, 400); (lr((w + 16.0 + if self.closable { 18.0 } else { 0.0 }).ceil(), cx.scale), 24.0) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { self.closable }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (bg, fg) = self.colors(cx);
        let border = if self.kind == TagKind::Neutral { draw::col(cx, "ControlStrokeColorDefaultBrush", 0x0F000000) } else { 0 };
        draw::panel(cv, self.rect, 4.0, bg, border);
        draw::text_vc(cv, cx, &self.text, self.rect.x + 8.0, self.rect.y, self.rect.h, 12.0, 400, fg);
        if self.closable {
            let x = self.xbox();
            if self.over_x { draw::fill_rrect(cv, x, 3.0, draw::alpha(fg, if self.pressed_x { 0.18 } else { 0.10 })); }
            draw::cross(cv, x.x + 8.0, x.y + 8.0, 6.0, 1.0, fg);
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.s(&self.text).u(self.kind as u64).r(self.rect).b(self.closable).b(self.over_x).b(self.pressed_x); }
    fn input(&mut self, e: &Input, _cx: &Ctx, _h: &Host) -> bool {
        match *e {
            Input::Move(x, y) => { self.over_x = self.closable && self.xbox().contains(x, y); false }
            Input::Down(x, y, _) => { self.pressed_x = self.closable && self.xbox().contains(x, y); false }
            Input::Up(x, y) => { let c = self.pressed_x && self.xbox().contains(x, y); self.pressed_x = false; if c { self.closed = true; } c }
            Input::Leave => { self.over_x = false; self.pressed_x = false; false }
            _ => false,
        }
    }
    fn hit(&self, x: f32, y: f32) -> bool { self.closable && self.xbox().contains(x, y) }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.closed) }
}

// ── 徽标 ──────────────────────────────────────────────
pub struct BadgeW { pub value: Option<u32>, pub sev: Option<Severity>, pub rect: Rect }
impl Control for BadgeW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        match self.value { None => (8.0, 8.0), Some(v) => { let t = if v > 99 { "99+".to_string() } else { v.to_string() }; let w = draw::text_w(cx, &t, 11.0, 600); ((w + 8.0).ceil().max(16.0), 16.0) } }
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (bg, fg) = match self.sev { Some(s) => s.colors(cx), None => (draw::accent(cx), draw::col(cx, "TextOnAccentFillColorPrimaryBrush", 0xFFFFFFFF)) };
        let r = self.rect;
        draw::fill_rrect(cv, r, r.h * 0.5, bg);
        if let Some(v) = self.value {
            let t = if v > 99 { "99+".to_string() } else { v.to_string() };
            // 数字按字形墨迹居中（与步骤条序号相同）
            draw::text_center_ink(cv, cx, &t, r.x + r.w * 0.5, r.y + r.h * 0.5, 11.0, 600, fg);
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.u(self.value.map(|x| x as u64 + 1).unwrap_or(0)).r(self.rect).u(self.sev.map(|s| s as u64 + 1).unwrap_or(0)); }
}

// ── 分页 ──────────────────────────────────────────────
/// 分页 = PagerControl，DisplayMode = ButtonPanel（数字按钮面板）。逐项对照 microsoft-ui-xaml：
/// - 模板（PagerControl.xaml:12-176）：一行三列 [*][Auto][*]。左列 StackPanel 放首页（E892）、上一页（E76B）（:145-148），
///   中列是页码 ItemsRepeater（StackLayout Horizontal Spacing 5，:158-162）与当前页指示条（:163-169），右列放下一页（E76C）、末页（E893）（:170-173）。
/// - 首 / 上 / 下 / 末：PagerControlPageNavigationButtonStyle（PagerControl_themeresources.xaml:33-85）40×40、Background Transparent、
///   CornerRadius ControlCornerRadius，模板只有带底色的 Grid + FontIcon（没有描边）；FontIcon 字号取 Button 内置样式的 ControlContentThemeFontSize。
///   悬停 SubtleFillColorSecondary、按下 SubtleFillColorTertiary、禁用 SubtleFillColorDisabled + TextFillColorDisabled（:5-11），全是 DiscreteObjectKeyFrame（瞬时）。
///   第一页时首页 / 上一页禁用，最后一页时下一页 / 末页禁用（PagerControl.cpp UpdateOnEdgeButtonVisualStates :440-470）。
/// - 页码按钮：PagerControlNumberPanelButtonStyle（:86-133）只设 MinWidth 32（PagerControlNumberPanelButtonWidth :32）、MinHeight 20、Background Transparent
///   和一个 ContentPresenter 模板。其余属性来自 Button 的内置样式——显式 Style 不会顶掉它（Control.cpp:343-369 EnsureBuiltInStyleApplied，
///   值来源 BaseValueSourceBuiltInStyle，framework.cpp:779）。内置样式是框架自己的 themes/generic.xaml:5984-5997（不是 CommonStyles 里的
///   DefaultButtonStyle）：BorderBrush = ButtonBorderBrush = SystemControlForegroundTransparentBrush（透明，:360）、BorderThickness 2（:122）、
///   Padding 8,4,8,5（:5923）、BackgroundSizing OuterBorderEdge、没有 CornerRadius（= 0）、VerticalAlignment Center、FontSize 14、FocusVisualMargin -3。
///   所以页码按钮平时就是一个数字，悬停 / 按下才出方形底色；32 高，竖直居中在 40 高的行里
///   （StackLayout 把元素的交叉方向撑到容器高度 FlowLayoutAlgorithm.cpp:860-863，按钮再按 VerticalAlignment Center 居中）。
/// - 页码序列（UpdateNumberPanel :524-559，ButtonPanelAlwaysShowFirstLastPageIndex 默认 true，PagerControl.idl:70-71）：
///   页数 < 8 全部列出（最多 7 个，:586-598）；否则选中下标 < 4 → 1 2 3 4 5 … n（:600-619）；≥ n−4 → 1 … n−4 n−3 n−2 n−1 n（:621-654）；
///   其余 → 1 … x x+1 x+2 … n（x = 选中下标，即“前一页、本页、后一页”，:656-690）。省略号是 SymbolIcon Symbol.More（:734-739），20×20（icon.cpp:13、:318）。
/// - 指示条：Rectangle Height 2、RadiusX/Y 1、Fill AccentFillColorDefault（PagerControlSelectionIndicatorForeground :5）、底部对齐；MoveIdentifierToElement（:692-712）
///   把 Margin.Left 设为选中元素的 X、Width 设为它的宽。RepositionThemeTransition 只给位置做动画（宽度直接变）：PVL Reposition，367 ms、cubic-bezier(0.1, 0.9, 0.2, 1)
///   （WinJS Animations.js 的 createRepositionAnimation 用的同一组 PVL 数值）。居中样式下指示条一直在第 4 个元素上，所以翻页只换数字、指示条不动——与原版一致。
/// - 键盘：←→ 在按钮间移动焦点（OnRootGridKeyDown :742-756 TryMoveFocus Left / Right），Enter / 空格按下焦点所在按钮。
pub struct PagerW {
    pub page: usize,
    pub total: usize,
    pub rect: Rect,
    over: Option<PagerEl>,
    pressed: Option<PagerEl>,
    changed: bool,
    focused: bool,
    kbd: bool,
    focus_el: Option<PagerEl>,
    enabled: bool,
    /// 布局（相对控件左上）：元素、槽位矩形、可见按钮矩形
    lay: Vec<(PagerEl, Rect, Rect)>,
    lay_key: (usize, usize, u32),
    /// 指示条：目标 (x, w)、动画起点 x、开始时间
    ind: Option<(f32, f32)>,
    ind_from: f32,
    ind_t0: f64,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum PagerEl { First, Prev, Num(usize), More, Next, Last }
/// PagerControlPageNavigationButtonStyle Width / Height（PagerControl_themeresources.xaml:36-37）
const PG_NAV: f32 = 40.0;
/// StackLayout Spacing（PagerControl.xaml:160）
const PG_SPACING: f32 = 5.0;
/// PagerControlNumberPanelButtonWidth（PagerControl_themeresources.xaml:32）
const PG_NUM_MIN_W: f32 = 32.0;
/// SymbolIcon 字号（icon.cpp:13 g_ClientCoreFontSize）
const PG_MORE: f32 = 20.0;
/// 页码按钮的内置 Button 样式值（themes/generic.xaml：ButtonPadding :5923、ButtonBorderThemeThickness :122；边框画刷透明 :360）
const PG_NUM_PAD: [f32; 4] = [8.0, 4.0, 8.0, 5.0];
const PG_NUM_BT: f32 = 2.0;
/// PVL Reposition（WinJS Animations.js createRepositionAnimation：367 ms、cubic-bezier(0.1, 0.9, 0.2, 1)）
const PG_REPOS_DUR: f64 = 0.367;
const PG_REPOS_EASE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
impl PagerW {
    pub fn new(page: usize, total: usize) -> PagerW {
        PagerW { page, total, rect: Rect::default(), over: None, pressed: None, changed: false, focused: false, kbd: false, focus_el: None, enabled: true,
            lay: Vec::new(), lay_key: (usize::MAX, 0, 0), ind: None, ind_from: 0.0, ind_t0: -10.0 }
    }
    /// 页码面板的元素序列与要标出的元素序号（UpdateNumberPanel 的三种样式 + 全部列出）
    fn numbers(total: usize, sel: usize) -> (Vec<PagerEl>, usize) {
        use PagerEl::*;
        let (n, x) = (total, sel.min(total.saturating_sub(1)));
        if n < 8 { return ((0..n.min(7)).map(Num).collect(), x); }
        if x < 4 {
            let mut v: Vec<PagerEl> = (0..5).map(Num).collect();
            v.push(More); v.push(Num(n - 1));
            (v, x)
        } else if x >= n - 4 {
            let mut v = vec![Num(0), More];
            v.extend((n - 5..n).map(Num));
            (v, x + 7 - n)
        } else {
            (vec![Num(0), More, Num(x - 1), Num(x), Num(x + 1), More, Num(n - 1)], 3)
        }
    }
    fn usable(&self, e: PagerEl) -> bool {
        if !self.enabled { return false; }
        match e { PagerEl::First | PagerEl::Prev => self.page > 0, PagerEl::Next | PagerEl::Last => self.page + 1 < self.total, PagerEl::Num(_) => true, PagerEl::More => false }
    }
    /// 量布局；页码 / 页数 / 缩放变了才重算。指示条目标变化时从当前可见位置起播 Reposition 动画
    fn layout(&mut self, cx: &Ctx) {
        let key = (self.page, self.total, cx.scale.to_bits() ^ (cx.res.theme as u32));
        if key == self.lay_key && !self.lay.is_empty() { return; }
        self.lay_key = key;
        let s = cx.scale;
        let fs = cx.res.num("ControlContentThemeFontSize").unwrap_or(14.0);
        let (pad, bt) = (PG_NUM_PAD, [PG_NUM_BT; 4]);
        let lh = crate::ui::lr_ceil(draw::line_h(cx, fs, 400), s);
        let bh = lh + pad[1] + pad[3] + bt[1] + bt[3];
        let (nums, ind_i) = Self::numbers(self.total, self.page);
        let mut lay = Vec::new();
        lay.push((PagerEl::First, Rect::new(0.0, 0.0, PG_NAV, PG_NAV), Rect::new(0.0, 0.0, PG_NAV, PG_NAV)));
        lay.push((PagerEl::Prev, Rect::new(PG_NAV, 0.0, PG_NAV, PG_NAV), Rect::new(PG_NAV, 0.0, PG_NAV, PG_NAV)));
        let mut x = PG_NAV * 2.0;
        let mut ind = None;
        for (i, e) in nums.iter().enumerate() {
            if i > 0 { x += PG_SPACING; }
            let (w, vis) = match e {
                PagerEl::Num(p) => {
                    let tw = crate::ui::lr_ceil(draw::text_w(cx, &(p + 1).to_string(), fs, 400), s);
                    let w = (tw + pad[0] + pad[2] + bt[0] + bt[2]).max(PG_NUM_MIN_W);
                    (w, Rect::new(x, lr((PG_NAV - bh) * 0.5, s), w, bh))
                }
                _ => (PG_MORE, Rect::new(x, (PG_NAV - PG_MORE) * 0.5, PG_MORE, PG_MORE)),
            };
            lay.push((*e, Rect::new(x, 0.0, w, PG_NAV), vis));
            if i == ind_i { ind = Some((x, w)); }
            x += w;
        }
        lay.push((PagerEl::Next, Rect::new(x, 0.0, PG_NAV, PG_NAV), Rect::new(x, 0.0, PG_NAV, PG_NAV)));
        lay.push((PagerEl::Last, Rect::new(x + PG_NAV, 0.0, PG_NAV, PG_NAV), Rect::new(x + PG_NAV, 0.0, PG_NAV, PG_NAV)));
        self.lay = lay;
        // RepositionThemeTransition：位置变了才动画（从当前看到的位置出发），宽度直接用新值
        if let (Some((ox, _)), Some((nx, _))) = (self.ind, ind) {
            if (ox - nx).abs() > 0.01 {
                self.ind_from = self.ind_x(cx.now);
                self.ind_t0 = if cx.anim { cx.now } else { -10.0 };
            }
        }
        self.ind = ind;
        // 焦点所在元素不见了或变成禁用：落到当前页的页码上
        if let Some(f) = self.focus_el { if !self.lay.iter().any(|(e, _, _)| *e == f) || !self.usable(f) { self.focus_el = Some(PagerEl::Num(self.page)); } }
    }
    fn ind_x(&self, now: f64) -> f32 {
        let Some((to, _)) = self.ind else { return 0.0 };
        let t = ((now - self.ind_t0) / PG_REPOS_DUR) as f32;
        if t >= 1.0 || t < 0.0 { to } else { self.ind_from + (to - self.ind_from) * crate::anim::bezier_ease(PG_REPOS_EASE, t) }
    }
    fn ind_animating(&self, now: f64) -> bool { now - self.ind_t0 < PG_REPOS_DUR && self.ind.map(|(to, _)| (to - self.ind_from).abs() > 0.01).unwrap_or(false) }
    /// 命中：按钮的可见矩形（页码按钮 32 高，导航按钮 40×40）
    fn at(&self, x: f32, y: f32) -> Option<PagerEl> {
        let (lx, ly) = (x - self.rect.x, y - self.rect.y);
        self.lay.iter().find(|(e, _, v)| *e != PagerEl::More && v.contains(lx, ly)).map(|(e, _, _)| *e)
    }
    fn activate(&mut self, e: PagerEl) -> bool {
        if !self.usable(e) { return false; }
        let last = self.total.saturating_sub(1);
        let np = match e { PagerEl::First => 0, PagerEl::Prev => self.page.saturating_sub(1), PagerEl::Next => (self.page + 1).min(last), PagerEl::Last => last, PagerEl::Num(p) => p, PagerEl::More => self.page };
        if np != self.page { self.page = np; self.changed = true; return true; }
        false
    }
    fn focusables(&self) -> Vec<PagerEl> { self.lay.iter().map(|(e, _, _)| *e).filter(|e| self.usable(*e)).collect() }
}
/// 图标：系统 Segoe Fluent Icons / MDL2 字形或随包矢量；都没有返回 false
fn pager_icon(cv: &mut Canvas, cx: &Ctx, g: char, x: f32, y: f32, size: f32, argb: u32) -> bool {
    if cx.fonts.icon(g, size).is_none() { return false; }
    crate::controls::paint_symbol(cv, cx, g, x, y, size, argb, None);
    true
}
impl Control for PagerW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.layout(cx);
        let w = self.lay.last().map(|(_, r, _)| r.right()).unwrap_or(PG_NAV * 4.0);
        (w, PG_NAV)
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.layout(cx);
        let s = cx.scale;
        let (ox, oy) = (self.rect.x, self.rect.y);
        let corner = cx.res.get("ControlCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).unwrap_or([4.0; 4]);
        let fs = cx.res.num("ControlContentThemeFontSize").unwrap_or(14.0);
        let fg = draw::col(cx, "TextFillColorPrimaryBrush", 0xE4000000);
        let fg_dis = draw::col(cx, "TextFillColorDisabledBrush", 0x5C000000);
        for (e, slot, vis) in self.lay.clone() {
            let usable = self.usable(e);
            let over = usable && self.over == Some(e);
            let pressed = over && self.pressed == Some(e);
            // PagerControlPageNavigationButtonBackground*（PagerControl_themeresources.xaml:5-11）
            let bg_key = if !usable && e != PagerEl::More { "SubtleFillColorDisabledBrush" } else if pressed { "SubtleFillColorTertiaryBrush" } else if over { "SubtleFillColorSecondaryBrush" } else { "" };
            let bg = if bg_key.is_empty() { None } else { cx.res.brush(bg_key) };
            let c = if usable || e == PagerEl::More { fg } else { fg_dis };
            let r = Rect::new(ox + vis.x, oy + vis.y, vis.w, vis.h);
            match e {
                PagerEl::First | PagerEl::Prev | PagerEl::Next | PagerEl::Last => {
                    if let Some(b) = bg.as_ref() { paint_border(cv, &BorderSpec { rect: r, thickness: [0.0; 4], corner, background: Some(b), border: None, bg_outer: true }); }
                    let g = match e { PagerEl::First => '\u{E892}', PagerEl::Prev => '\u{E76B}', PagerEl::Next => '\u{E76C}', _ => '\u{E893}' };
                    let (gx, gy) = (lr(r.x + (r.w - fs) * 0.5, s), lr(r.y + (r.h - fs) * 0.5, s));
                    if !pager_icon(cv, cx, g, gx, gy, fs, c) {
                        let (mx, my) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
                        let left = matches!(e, PagerEl::First | PagerEl::Prev);
                        draw::chevron(cv, if matches!(e, PagerEl::First | PagerEl::Last) { mx + if left { 2.0 } else { -2.0 } } else { mx }, my, 8.0, if left { 2 } else { 3 }, 1.2, c);
                        if matches!(e, PagerEl::First | PagerEl::Last) { let bx = if left { mx - 4.0 } else { mx + 4.0 }; draw::poly(cv, &[(bx, my - 4.5), (bx, my + 4.5)], 1.2, c); }
                    }
                    if self.focused && self.kbd && self.focus_el == Some(e) { crate::ui::paint_focus(cv, cx, r, [-3.0; 4], corner); }
                }
                PagerEl::Num(p) => {
                    // 透明边框、无圆角、BackgroundSizing OuterBorderEdge：底色铺满整个按钮
                    if let Some(b) = bg.as_ref() { paint_border(cv, &BorderSpec { rect: r, thickness: [0.0; 4], corner: [0.0; 4], background: Some(b), border: None, bg_outer: true }); }
                    let t = (p + 1).to_string();
                    let tw = draw::text_w(cx, &t, fs, 400);
                    let inner = r.deflate([PG_NUM_BT; 4]).deflate(PG_NUM_PAD);
                    draw::text_vc(cv, cx, &t, lr(r.x + (r.w - tw) * 0.5, s), inner.y, inner.h, fs, 400, c);
                    if self.focused && self.kbd && self.focus_el == Some(e) { crate::ui::paint_focus(cv, cx, r, [-3.0; 4], [0.0; 4]); }
                }
                PagerEl::More => {
                    // SymbolIcon Symbol.More（0xE10C → 字形 0xE712，icon.cpp ConvertSymbolValueToGlyph）
                    let g = crate::gen::icons::symbol_glyph('\u{E10C}');
                    if !pager_icon(cv, cx, g, lr(r.x, s), lr(r.y, s), PG_MORE, c) {
                        let (mx, my) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
                        for k in -1..=1 { draw::fill_circle(cv, mx + k as f32 * 5.0, my, 1.0, c); }
                    }
                    let _ = slot;
                }
            }
        }
        // 当前页指示条（PagerControl.xaml:163：Height 2、RadiusX/Y 1、底部对齐）
        if let Some((_, w)) = self.ind {
            let x = self.ind_x(cx.now);
            let acc = draw::col(cx, "AccentFillColorDefaultBrush", draw::accent(cx));
            draw::fill_rrect(cv, Rect::new(lr(ox + x, s), lr(oy + PG_NAV - 2.0, s), lr(w, s), 2.0), 1.0, acc);
        }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        let h = |e: Option<PagerEl>| -> u64 { match e { None => 0, Some(PagerEl::First) => 1, Some(PagerEl::Prev) => 2, Some(PagerEl::More) => 3, Some(PagerEl::Next) => 4, Some(PagerEl::Last) => 5, Some(PagerEl::Num(p)) => 10 + p as u64 } };
        v.u(self.page as u64).u(self.total as u64).r(self.rect).u(h(self.over)).u(h(self.pressed)).b(self.focused && self.kbd).u(h(self.focus_el)).b(self.enabled);
        v.anim(cx.anim && self.ind_animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool { self.ind_animating(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, _h: &Host) -> bool {
        match *e {
            Input::Move(x, y) => { self.over = self.at(x, y); false }
            Input::Down(x, y, _) => { self.pressed = self.at(x, y).filter(|k| self.usable(*k)); false }
            Input::Up(x, y) => {
                let k = self.pressed.take();
                if let Some(k) = k { if self.at(x, y) == Some(k) { let r = self.activate(k); self.layout(cx); return r; } }
                false
            }
            Input::Leave => { self.over = None; self.pressed = None; false }
            Input::Key { vk, down: true, .. } => {
                let f = self.focusables();
                if f.is_empty() { return false; }
                let cur = self.focus_el.and_then(|e| f.iter().position(|x| *x == e));
                match vk {
                    0x25 => { self.focus_el = Some(f[cur.map(|i| i.saturating_sub(1)).unwrap_or(0)]); false }
                    0x27 => { self.focus_el = Some(f[cur.map(|i| (i + 1).min(f.len() - 1)).unwrap_or(0)]); false }
                    0x0D | 0x20 => { if let Some(e) = self.focus_el { let r = self.activate(e); self.layout(cx); r } else { false } }
                    _ => false,
                }
            }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled && self.total > 0 }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.focused = f; self.kbd = kbd;
        // Tab 进入时落在第一个可用按钮上（首页按钮在第一页是禁用的，于是落在“上一页”之后的第一个页码上）
        if f && self.focus_el.is_none() { self.focus_el = self.focusables().first().copied(); }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { 0 }
}

impl<'a> Ui<'a> {
    /// 标签（小色块文字）
    #[track_caller]
    pub fn tag(&mut self, text: &str, kind: TagKind) -> Resp<'_, 'a, TagW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || TagW { text: text.into(), kind, rect: Rect::default(), closable: false, over_x: false, pressed_x: false, closed: false });
        if w.text != text { w.text = text.into(); }
        w.kind = kind;
        Resp::new(self, id, ev)
    }
    /// 可关闭的标签：点 ✕ 后 `changed()` 为 true
    #[track_caller]
    pub fn tag_closable(&mut self, text: &str, kind: TagKind) -> Resp<'_, 'a, TagW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || TagW { text: text.into(), kind, rect: Rect::default(), closable: true, over_x: false, pressed_x: false, closed: false });
        if w.text != text { w.text = text.into(); }
        w.kind = kind; w.closable = true;
        Resp::new(self, id, ev)
    }
    /// 数字徽标（None = 小圆点）
    #[track_caller]
    pub fn badge(&mut self, value: Option<u32>) -> Resp<'_, 'a, BadgeW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || BadgeW { value, sev: None, rect: Rect::default() });
        w.value = value;
        Resp::new(self, id, ev)
    }
    /// 分页：page 从 0 开始；total 为总页数
    #[track_caller]
    pub fn pagination(&mut self, page: &mut usize, total: usize) -> Resp<'_, 'a, PagerW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || PagerW::new(*page, total));
        w.total = total.max(1);
        if ev.changed { *page = w.page; } else { w.page = (*page).min(w.total - 1); }
        Resp::new(self, id, ev)
    }
}
impl<'u, 'a> Resp<'u, 'a, BadgeW> {
    pub fn severity(mut self, s: Severity) -> Self { if let Some(w) = self.w() { w.sev = Some(s); } self }
}
