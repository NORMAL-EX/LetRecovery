//! 新框架里的基础控件：文字、按钮、复选框、输入框、加载圈、信息栏，以及把已有控件（开关、滑块、单选组、数字框、进度条、评分）
//! 接进来的通用包装（检测值变化 → 通知应用）。
use crate::canvas::Canvas;
use crate::controls::{Button, CheckBox, TextBox};
use crate::ext::Control;
use crate::gen::tokens;
use crate::geom::Rect;
use crate::res::LocalRes;
use crate::ui::{lr_ceil, Ctx, Host, Input};
use crate::vis::V;
use super::draw;

// ── 文字 ──────────────────────────────────────────────
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TextStyle { Title, Subtitle, BodyLarge, BodyStrong, Body, Caption }
impl TextStyle {
    /// (字号, 字重)：WinUI 排版字阶（TitleTextBlockStyle 28 / SubtitleTextBlockStyle 20 / BodyLarge 18 / BodyStrong 14 Semibold / Body 14 / Caption 12）
    pub fn font(self) -> (f32, u16) { match self { TextStyle::Title => (28.0, 600), TextStyle::Subtitle => (20.0, 600), TextStyle::BodyLarge => (18.0, 400), TextStyle::BodyStrong => (14.0, 600), TextStyle::Body => (14.0, 400), TextStyle::Caption => (12.0, 400) } }
}
pub struct TextW { pub text: String, pub style: TextStyle, pub color: Option<u32>, pub brush: &'static str, pub wrap: bool, pub rect: Rect, lines: Vec<crate::text::Shaped>, lay_w: f32, lay_key: u64 }
impl TextW {
    pub fn new(text: &str, style: TextStyle) -> TextW { TextW { text: text.into(), style, color: None, brush: "TextFillColorPrimaryBrush", wrap: true, rect: Rect::default(), lines: Vec::new(), lay_w: -1.0, lay_key: 0 } }
    pub fn set(&mut self, text: &str, style: TextStyle) { if self.text != text || self.style != style { self.text = text.into(); self.style = style; self.lay_w = -1.0; } }
    fn layout(&mut self, cx: &Ctx, w: f32) {
        let (fs, wt) = self.style.font();
        let key = crate::app::core::hash_str(&self.text) ^ (fs.to_bits() as u64) << 7 ^ wt as u64;
        if (self.lay_w - w).abs() < 0.01 && self.lay_key == key { return; }
        self.lines = if self.wrap { cx.fonts.wrap(&self.text, fs, wt, w.max(1.0)) } else { vec![cx.fonts.shape(&self.text, fs, wt)] };
        self.lay_w = w; self.lay_key = key;
    }
}
impl Control for TextW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_w(cx, f32::INFINITY) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let (fs, wt) = self.style.font();
        let w = if avail.is_finite() { avail } else { 1e6 };
        self.layout(cx, w);
        let (_, _, lh) = cx.fonts.line(fs, wt);
        let mw = self.lines.iter().map(|l| l.width).fold(0.0, f32::max);
        (lr_ceil(mw, cx.scale), lr_ceil(lh * self.lines.len().max(1) as f32, cx.scale))
    }
    fn wraps(&self) -> bool { self.wrap }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn bounds(&self) -> Rect { Rect::new(self.rect.x - 2.0, self.rect.y - 2.0, self.rect.w + 4.0, self.rect.h + 4.0) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (fs, wt) = self.style.font();
        self.layout(cx, self.rect.w.max(1.0) + 0.5);
        let c = self.color.unwrap_or_else(|| draw::col(cx, self.brush, 0xE4000000));
        let (asc, _, lh) = cx.fonts.line(fs, wt);
        let s = cx.scale;
        for (i, l) in self.lines.iter().enumerate() { cx.fonts.draw(cv, l, crate::ui::lr(self.rect.x, s), crate::ui::lr(self.rect.y + asc + lh * i as f32, s), c, None); }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.s(&self.text).r(self.rect).u(self.color.unwrap_or(0) as u64).s(self.brush).u(self.style as u64); }
}

// ── 分隔线 / 空白 ──────────────────────────────────────
pub struct Sep { pub rect: Rect, pub vertical: bool }
impl Control for Sep {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { if self.vertical { (1.0, 16.0) } else { (0.0, 1.0) } }
    fn measure_w(&mut self, _cx: &Ctx, avail: f32) -> (f32, f32) { if self.vertical { (1.0, 16.0) } else { (if avail.is_finite() { avail } else { 0.0 }, 1.0) } }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let c = draw::col(cx, "DividerStrokeColorDefaultBrush", 0x0F000000);
        let s = cx.scale; let t = draw::hair(s);
        let r = draw::snap(self.rect, s);
        if self.vertical { draw::fill_rect(cv, Rect::new(r.x, r.y, t, r.h), c); } else { draw::fill_rect(cv, Rect::new(r.x, r.y + ((r.h - t) * 0.5 * s).round() / s, r.w, t), c); }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect).b(self.vertical); }
}
pub struct Space { pub rect: Rect, pub w: f32, pub h: f32 }
impl Control for Space {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { (self.w, self.h) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn bounds(&self) -> Rect { self.rect }
    fn paint(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect); }
}

// ── 按钮 ──────────────────────────────────────────────
/// `Danger`：红底白字，给会删掉东西的主要操作（卸载、删除）用
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BtnKind { Standard, Primary, Link, Danger }
/// 红按钮：WinUI 没有现成的样式，按它建议的办法只换强调按钮的几个颜色资源（悬停 0.9、按下 0.8，和强调按钮一样）。
/// 两种主题都用标题栏关闭按钮的红，不用 SystemFillColorCritical：那个在深色主题里是浅粉色，看不出是红按钮
macro_rules! danger { ($($theme:literal)*) => { &[$(
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonBackground", value: "#C42B1C", line: 0 },
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonBackgroundPointerOver", value: "#E6C42B1C", line: 0 },
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonBackgroundPressed", value: "#CCC42B1C", line: 0 },
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonForeground", value: "#FFFFFF", line: 0 },
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonForegroundPointerOver", value: "#FFFFFF", line: 0 },
    LocalRes { owner: "Danger", theme: $theme, key: "AccentButtonForegroundPressed", value: "#B3FFFFFF", line: 0 },
)*] } }
static DANGER: &[LocalRes] = danger!("Light" "Default");
pub struct ButtonW { pub b: Button, pub kind: BtnKind }
impl ButtonW {
    pub fn new(text: &str) -> ButtonW { ButtonW { b: Button::new(text), kind: BtnKind::Standard } }
    pub fn set_kind(&mut self, k: BtnKind) {
        if self.kind == k { return; }
        self.kind = k;
        self.b.style = match k { BtnKind::Standard => &tokens::STYLE_BUTTON_DEFAULT, BtnKind::Primary | BtnKind::Danger => &tokens::STYLE_BUTTON_ACCENT, BtnKind::Link => &tokens::STYLE_HYPERLINK_BUTTON };
        self.b.lres = (k == BtnKind::Danger).then_some((DANGER, "Danger"));
    }
    pub fn set_text(&mut self, t: &str) { if self.b.text != t { self.b.text = t.into(); } }
}
impl Control for ButtonW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.b.measure(cx) }
    fn rect(&self) -> Rect { self.b.rect }
    fn set_rect(&mut self, r: Rect) { self.b.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.b.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.b.vis(v, cx.now); v.u(self.kind as u64); }
    fn animating(&self, now: f64) -> bool { self.b.animating(now) }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool { self.b.input(e) }
    fn focusable(&self) -> bool { self.b.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.b.focused = f; self.b.kbd = kbd; if !f { self.b.input(&Input::Blur); } }
    fn is_enabled(&self) -> bool { self.b.enabled }
    fn set_enabled(&mut self, e: bool) { self.b.enabled = e; }
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { if self.kind == BtnKind::Link && self.b.enabled { 2 } else { 0 } }
}

// ── 超链接按钮（HyperlinkButton）──
/// 悬停 / 按下底色的范围：文字左右各 4、上下各 2，没有最小高度——按作者实测的 Windows 11 系统超链接（LetRecovery 补丁 0003 第 11 项）。
/// muxc 的 DefaultHyperlinkButtonStyle 是 ButtonPadding 11,5,11,6（HyperlinkButton_themeresources.xaml:57），底色和按钮一样大，这里不用它。
/// 颜色、过渡、圆角仍按官方模板：底色 透明 → HyperlinkButtonBackgroundPointerOver / Pressed（:9-12），BrushTransition 0.083（:69-71）；
/// 文字 HyperlinkButtonForeground / PointerOver / Pressed / Disabled（:5-8）；圆角 ControlCornerRadius（:64）；FocusVisualMargin -3（:63）；指针是手形
const LINK_PAD: [f32; 2] = [4.0, 2.0];
pub struct LinkW { pub text: String, pub rect: Rect, enabled: bool, over: bool, pressed: bool, captured: bool, focused: bool, kbd: bool, space: bool, bg: crate::anim::BrushTrans }
impl LinkW {
    pub fn new(t: &str) -> LinkW { LinkW { text: t.into(), rect: Rect::default(), enabled: true, over: false, pressed: false, captured: false, focused: false, kbd: false, space: false, bg: Default::default() } }
    fn corner(cx: &Ctx) -> f32 { cx.res.get("ControlCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).map(|c| c[0]).unwrap_or(4.0) }
}
impl Control for LinkW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { let w = draw::text_w(cx, &self.text, 14.0, 400); (lr_ceil(w + LINK_PAD[0] * 2.0, cx.scale), lr_ceil(draw::line_h(cx, 14.0, 400) + LINK_PAD[1] * 2.0, cx.scale)) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let st = if !self.enabled { 3 } else if self.pressed { 2 } else if self.over { 1 } else { 0 };
        // 常态 / 禁用的底色是透明（HyperlinkButtonBackground / Disabled）
        let bgk = match st { 1 => Some("HyperlinkButtonBackgroundPointerOver"), 2 => Some("HyperlinkButtonBackgroundPressed"), _ => None };
        let target = bgk.and_then(|k| cx.res.brush(k));
        self.bg.update(target.clone(), 0.083, cx.now, cx.anim);
        let c = self.bg.current(cx.now).or(target).and_then(|b| b.solid()).unwrap_or(0);
        let r = draw::snap(self.rect, cx.scale);
        let rad = Self::corner(cx);
        draw::fill_rrect(cv, r, rad, c);
        let fg = draw::col(cx, match st { 1 => "HyperlinkButtonForegroundPointerOver", 2 => "HyperlinkButtonForegroundPressed", 3 => "HyperlinkButtonForegroundDisabled", _ => "HyperlinkButtonForeground" }, draw::accent(cx));
        draw::text_vc(cv, cx, &self.text, r.x + LINK_PAD[0], r.y + LINK_PAD[1], r.h - LINK_PAD[1] * 2.0, 14.0, 400, fg);
        if self.focused && self.kbd { crate::ui::paint_focus(cv, cx, r, [-3.0; 4], [rad; 4]); }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) { v.s(&self.text).r(self.rect).b(self.enabled).b(self.over).b(self.pressed).b(self.focused && self.kbd).anim(self.bg.animating(cx.now), cx.now); }
    fn animating(&self, now: f64) -> bool { self.bg.animating(now) }
    fn input(&mut self, e: &Input, _cx: &Ctx, _h: &Host) -> bool {
        match *e {
            Input::Move(x, y) => { self.over = self.rect.contains(x, y); if self.captured { self.pressed = self.over; } false }
            Input::Down(x, y, _) => { if self.enabled && self.rect.contains(x, y) { self.captured = true; self.pressed = true; } false }
            Input::Up(x, y) => { let c = self.captured && self.enabled && self.rect.contains(x, y); self.captured = false; self.pressed = false; c }
            Input::Leave => { self.over = false; if self.captured { self.pressed = false; } false }
            Input::Key { vk: 0x20, down: true, .. } => { if self.enabled { self.space = true; self.pressed = true; } false }
            Input::Key { vk: 0x20, down: false, .. } => { let c = self.space && self.enabled; self.space = false; self.pressed = false; c }
            Input::Key { vk: 0x0D, down: true, .. } => self.enabled,
            Input::Blur => { self.pressed = false; self.space = false; self.captured = false; false }
            _ => false,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.focused = f; self.kbd = kbd; }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { if self.enabled { 2 } else { 0 } }
}

// ── 复选框 ────────────────────────────────────────────
pub struct CheckW { pub c: CheckBox, changed: bool }
impl CheckW {
    pub fn new(text: &str, v: Option<bool>, three: bool) -> CheckW { let mut c = CheckBox::new(text, three); c.checked = v; CheckW { c, changed: false } }
    pub fn set_text(&mut self, t: &str) { if self.c.text != t { self.c.text = t.into(); } }
}
impl Control for CheckW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.c.measure(cx) }
    fn rect(&self) -> Rect { self.c.rect }
    fn set_rect(&mut self, r: Rect) { self.c.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.c.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.c.vis(v, cx.now) }
    fn animating(&self, now: f64) -> bool { self.c.animating(now) }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool { let r = self.c.input(e); if r { self.changed = true; } r }
    fn focusable(&self) -> bool { self.c.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.c.focused = f; self.c.kbd = kbd; if !f { self.c.input(&Input::Blur); } }
    fn is_enabled(&self) -> bool { self.c.enabled }
    fn set_enabled(&mut self, e: bool) { self.c.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn bounds(&self) -> Rect { let r = self.c.rect; Rect::new(r.x - 8.0, r.y - 4.0, r.w + 16.0, r.h + 8.0) }
}

// ── 单行输入框 ────────────────────────────────────────
pub struct InputW { pub t: TextBox, changed: bool, pub submitted: bool }
impl InputW {
    pub fn new(text: &str) -> InputW { InputW { t: TextBox::new("", None, text, 0.0), changed: false, submitted: false } }
    pub fn set_text(&mut self, s: &str) {
        if self.t.text != s && self.t.comp.is_none() {
            self.t.text = s.into();
            let n = self.t.text.len();
            self.t.caret = self.t.caret.min(n); self.t.anchor = self.t.anchor.min(n);
            while !self.t.text.is_char_boundary(self.t.caret) { self.t.caret -= 1; }
            while !self.t.text.is_char_boundary(self.t.anchor) { self.t.anchor -= 1; }
        }
    }
}
impl InputW {
    /// 执行右键菜单命令（剪切 / 复制 / 粘贴 / 撤消 / 恢复 / 全选）；文字变了记为改动
    pub fn exec(&mut self, cmd: crate::menu::Cmd, host: &Host) {
        let before = crate::app::core::hash_str(&self.t.text);
        self.t.exec(cmd, host);
        if crate::app::core::hash_str(&self.t.text) != before { self.changed = true; }
    }
}
impl Control for InputW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { if self.t.width <= 0.0 { self.t.width = 200.0; } self.t.measure(cx) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) { if self.t.width <= 0.0 { self.t.width = 200.0f32.min(if avail.is_finite() { avail } else { 200.0 }); } self.t.measure(cx) }
    fn rect(&self) -> Rect { self.t.rect }
    fn set_rect(&mut self, r: Rect) { self.t.rect = r; self.t.width = r.w; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.t.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.t.vis(v, cx) }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let before = self.t.text.len() as u64 ^ crate::app::core::hash_str(&self.t.text);
        if let Input::Key { vk: 0x0D, down: true, .. } = e { self.submitted = self.t.rows == 0; }
        let r = self.t.input(e, cx, host);
        let after = self.t.text.len() as u64 ^ crate::app::core::hash_str(&self.t.text);
        if before != after { self.changed = true; }
        r || before != after
    }
    fn focusable(&self) -> bool { self.t.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.t.set_focus(f, kbd, now) }
    fn is_enabled(&self) -> bool { self.t.enabled }
    fn set_enabled(&mut self, e: bool) { self.t.enabled = e; }
    fn caret_rect(&self, cx: &Ctx) -> Option<Rect> { if self.t.focused { Some(self.t.caret_rect(cx)) } else { None } }
    fn wants_blink(&self) -> bool { self.t.focused }
    fn ibeam(&self, cx: &Ctx, x: f32, y: f32) -> bool { self.t.ibeam(cx, x, y) }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn wants_drag(&self, _x: f32, _y: f32) -> bool { self.t.focused }
    fn wheel(&mut self, _x: f32, _y: f32, d: f32, _h: bool, cx: &Ctx) -> bool { self.t.rows > 0 && self.t.wheel_lines(cx, d) }
}

/// 控件里的文字输入框（`input` 本身，或 `combo` 的输入部分）：右键菜单、输入法和密码显示按它处理
pub(crate) fn text_input(w: &dyn Control) -> Option<&InputW> {
    let any = w.as_any();
    any.downcast_ref::<InputW>().or_else(|| any.downcast_ref::<super::combo::ComboW>().map(|c| &c.input))
}
pub(crate) fn text_input_mut(w: &mut dyn Control) -> Option<&mut InputW> {
    if w.as_any().is::<InputW>() { return w.as_any_mut().downcast_mut::<InputW>(); }
    w.as_any_mut().downcast_mut::<super::combo::ComboW>().map(|c| &mut c.input)
}

// ── 加载圈 ────────────────────────────────────────────
pub struct RingW { pub r: crate::progress::ProgressRing, pub size: f32 }
impl Control for RingW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { let m = self.r.measure(cx); if self.size > 0.0 { (self.size, self.size) } else { m } }
    fn rect(&self) -> Rect { self.r.rect }
    fn set_rect(&mut self, r: Rect) { self.r.rect = r; }
    fn interactive(&self) -> bool { false }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.r.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.r.vis(v, cx.now) }
    fn animating(&self, now: f64) -> bool { self.r.animating(now) }
}

// ── 信息栏 ────────────────────────────────────────────
/// 信息栏。ActionButton（`.action(文字)`）放在消息之后（InfoBar.xaml:115 ActionButton 的 ContentPresenter，
/// InfoBarPanel 横排 / 竖排边距 InfoBarActionHorizontalOrientationMargin / InfoBarActionVerticalOrientationMargin），按钮为 DefaultButtonStyle
/// InfoBar 关闭：先淡出再收起。InfoBar 模板的 InfoBarCollapsed 只把 ContentRoot 设为 Collapsed、没有动画（InfoBar.xaml:67-74）；
/// 这里加上系统动画库的淡出（FadeOutThemeAnimation：WinJS Animations.js fadeOut，167 ms 线性），播完再收起（收起本身仍和 WinUI 一样是一步到位）。
/// 淡出期间信息栏画在控件自带的合成层里，每帧只改这一层的不透明度：页面只在开始时重画一次那块区域，不重排版。
const INFOBAR_FADE: f64 = 0.167;
pub struct InfoW { pub b: crate::infobar::InfoBar, closed: bool, act: Option<crate::controls::Button>, acted: bool, fade: Option<f64>, layers: Vec<crate::ext::CompLayer> }
impl InfoW {
    pub fn new(title: &str, msg: &str, sev: crate::infobar::Severity) -> InfoW { InfoW { b: crate::infobar::InfoBar::new(title, msg, sev, 400.0), closed: false, act: None, acted: false, fade: None, layers: Vec::new() } }
    /// 正在淡出
    pub fn fading(&self) -> bool { self.fade.is_some() }
    /// 设置 / 去掉 ActionButton（文字不变时什么都不做）
    pub fn set_action(&mut self, text: Option<&str>) {
        match (text, self.act.as_mut()) {
            (None, _) => { self.act = None; self.b.action_size = None; }
            (Some(t), Some(a)) => { if a.text != t { *a = crate::controls::Button::new(t); } }
            (Some(t), None) => self.act = Some(crate::controls::Button::new(t)),
        }
    }
    fn sync_action(&mut self, cx: &Ctx) { self.b.action_size = self.act.as_mut().map(|a| a.measure(cx)); }
}
impl Control for InfoW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.sync_action(cx); self.b.measure(cx) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) { if avail.is_finite() && (self.b.width - avail).abs() > 0.5 { self.b.width = avail; } self.sync_action(cx); self.b.measure(cx) }
    fn wraps(&self) -> bool { true }
    fn rect(&self) -> Rect { self.b.rect }
    fn set_rect(&mut self, r: Rect) {
        if (self.b.width - r.w).abs() > 0.5 { self.b.width = r.w; }
        self.b.place(r);
        if let (Some(a), Some(ar)) = (self.act.as_mut(), self.b.action_rect) { a.rect = ar; }
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        // 淡出期间画在合成层里（update_layers），页面上这块是空的
        if !self.b.open || self.fade.is_some() { return; }
        self.b.paint(cv, cx);
        if let (Some(a), Some(_)) = (self.act.as_mut(), self.b.action_rect) { a.paint(cv, cx); }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.b(self.fade.is_some());
        if self.fade.is_some() { v.r(self.b.rect); return; }
        self.b.vis(v, cx.now); if let Some(a) = &self.act { a.vis(v, cx.now); }
    }
    fn animating(&self, now: f64) -> bool { self.fade.is_some() || self.b.close.animating(now) || self.act.as_ref().map(|a| a.animating(now)).unwrap_or(false) }
    /// 淡出播完：收起（measure 变 0、触发重排），并把“已关闭”交给这次构建
    fn pre_frame(&mut self, now: f64) -> bool {
        match self.fade {
            Some(t0) if now - t0 >= INFOBAR_FADE => { self.fade = None; self.layers.clear(); self.b.open = false; self.closed = true; true }
            _ => false,
        }
    }
    /// 淡出开始时把信息栏画进自己的合成层一次（像素对齐到页面），之后只改不透明度
    fn update_layers(&mut self, cx: &Ctx) {
        if self.fade.is_none() { if !self.layers.is_empty() { self.layers.clear(); } return; }
        if !self.layers.is_empty() { return; }
        let s = cx.scale;
        let r = crate::vis::inflate(self.b.rect, 4.0);
        let (x0, y0) = ((r.x * s).floor(), (r.y * s).floor());
        let (w, h) = (((r.right() * s).ceil() - x0).max(1.0) as u32, ((r.bottom() * s).ceil() - y0).max(1.0) as u32);
        let mut cv = Canvas::new(w, h, s);
        cv.off = (x0, y0);
        self.b.paint(&mut cv, cx);
        if let (Some(a), Some(_)) = (self.act.as_mut(), self.b.action_rect) { a.paint(&mut cv, cx); }
        let mut l = crate::ext::CompLayer::new();
        l.cv = cv;
        l.parts = vec![([0, 0, w as i32, h as i32], (0, 0))];
        l.anchor = (x0 / s, y0 / s);
        l.clip = Rect::new(x0 / s, y0 / s, w as f32 / s, h as f32 / s);
        l.dirty = vec![[0, 0, w as i32, h as i32]];
        self.layers = vec![l];
    }
    fn comp_layers(&self) -> &[crate::ext::CompLayer] { &self.layers }
    fn comp_layers_mut(&mut self) -> &mut [crate::ext::CompLayer] { &mut self.layers }
    fn layer_opacity(&self, _k: usize, now: f64) -> f32 { self.fade.map(|t0| (1.0 - ((now - t0) / INFOBAR_FADE) as f32).clamp(0.0, 1.0)).unwrap_or(1.0) }
    /// 指针事件交给两个按钮（各自按自己的矩形判断）；键盘只给有焦点的那个。关闭按钮点击 → clicked / changed；
    /// ActionButton 点击 → `action_clicked()`
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        if !self.b.open || self.fade.is_some() { return false; }
        let has_act = self.b.action_rect.is_some();
        let key = matches!(e, Input::Key { .. });
        let act_focus = self.act.as_ref().map(|a| a.focused).unwrap_or(false);
        if let Some(a) = self.act.as_mut() { if has_act && (!key || act_focus) && a.input(e) { self.acted = true; } }
        if key && act_focus { return false; }
        // 点了关闭：先淡出（cx.anim 关时直接收起），播完才算关闭（pre_frame）
        if self.b.input(e) {
            if cx.anim { self.b.open = true; self.fade = Some(cx.now); } else { self.closed = true; return true; }
        }
        false
    }
    fn hit(&self, x: f32, y: f32) -> bool { self.fade.is_none() && (self.b.hit(x, y) || (self.b.open && self.act.as_ref().map(|a| a.enabled && a.rect.contains(x, y)).unwrap_or(false) && self.b.action_rect.is_some())) }
    fn interactive(&self) -> bool { self.fade.is_none() && self.b.open && (self.b.closable || self.act.is_some()) }
    fn focusable(&self) -> bool { self.fade.is_none() && self.b.open && (self.b.closable || self.act.is_some()) }
    /// 焦点：有 ActionButton 时落在它上面，否则在关闭按钮上
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        match self.act.as_mut() {
            Some(a) => { a.focused = f; a.kbd = kbd; self.b.close.focused = false; self.b.close.kbd = false; }
            None => { self.b.close.focused = f; self.b.close.kbd = kbd; }
        }
    }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.closed) }
    fn take_request(&mut self) -> Option<crate::ext::Request> { if std::mem::take(&mut self.acted) { Some(crate::ext::Request::Activate) } else { None } }
}

/// 图片：预乘 RGBA 位图，等比缩放放进排版给的矩形并居中（XAML Image 默认 Stretch=Uniform），双线性过滤
pub struct ImageW { pub img: Option<crate::canvas::Image>, pub size: Option<(f32, f32)>, rect: Rect }
impl ImageW { pub fn new() -> ImageW { ImageW { img: None, size: None, rect: Rect::default() } } }
impl Default for ImageW { fn default() -> Self { ImageW::new() } }
impl Control for ImageW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_w(cx, f32::INFINITY) }
    /// 期望尺寸：`.size()` 给的，否则位图像素数按 DIP；可用宽度不够时等比缩小
    fn measure_w(&mut self, _cx: &Ctx, avail: f32) -> (f32, f32) {
        if let Some(s) = self.size { return s; }
        let (w, h) = self.img.as_ref().map(|i| (i.w as f32, i.h as f32)).unwrap_or((0.0, 0.0));
        if avail.is_finite() && avail > 0.0 && w > avail { (avail, h * avail / w) } else { (w, h) }
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn paint(&mut self, cv: &mut Canvas, _cx: &Ctx) {
        let Some(img) = &self.img else { return };
        if img.w == 0 || img.h == 0 || self.rect.w <= 0.0 || self.rect.h <= 0.0 { return; }
        let k = (self.rect.w / img.w as f32).min(self.rect.h / img.h as f32);
        let (w, h) = (img.w as f32 * k, img.h as f32 * k);
        let dst = Rect::new(self.rect.x + (self.rect.w - w) * 0.5, self.rect.y + (self.rect.h - h) * 0.5, w, h);
        cv.draw_image(img, dst, 1.0);
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect).u(self.img.as_ref().map(|i| i.key).unwrap_or(0)); }
}

// ── 已有 Control 的通用包装：比较输入前后的值，变了就通知应用 ──
pub struct Track<T: Control> { pub c: T, get: fn(&T) -> u64, changed: bool, drag: bool }
impl<T: Control> Track<T> {
    pub fn new(c: T, get: fn(&T) -> u64, drag: bool) -> Track<T> { Track { c, get, changed: false, drag } }
}
impl<T: Control + 'static> Control for Track<T> {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.c.measure(cx) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) { self.c.measure_w(cx, avail) }
    fn rect(&self) -> Rect { self.c.rect() }
    fn set_rect(&mut self, r: Rect) { self.c.set_rect(r) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.c.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.c.vis(v, cx) }
    fn animating(&self, now: f64) -> bool { self.c.animating(now) }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let b = (self.get)(&self.c);
        let r = self.c.input(e, cx, host);
        if (self.get)(&self.c) != b { self.changed = true; }
        r
    }
    fn wheel(&mut self, x: f32, y: f32, d: f32, h: bool, cx: &Ctx) -> bool {
        let b = (self.get)(&self.c);
        let r = self.c.wheel(x, y, d, h, cx);
        if (self.get)(&self.c) != b { self.changed = true; }
        r
    }
    fn interactive(&self) -> bool { self.c.interactive() }
    fn focusable(&self) -> bool { self.c.focusable() }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.c.set_focus(f, kbd, now) }
    fn is_enabled(&self) -> bool { self.c.is_enabled() }
    fn set_enabled(&mut self, e: bool) { self.c.set_enabled(e) }
    fn hit(&self, x: f32, y: f32) -> bool { self.c.hit(x, y) }
    fn bounds(&self) -> Rect { self.c.bounds() }
    fn popup(&self) -> Option<Rect> { self.c.popup() }
    fn paint_popup(&mut self, cv: &mut Canvas, cx: &Ctx) { self.c.paint_popup(cv, cx) }
    fn popup_modal(&self) -> bool { self.c.popup_modal() }
    fn take_request(&mut self) -> Option<crate::ext::Request> { self.c.take_request() }
    fn caret_rect(&self, cx: &Ctx) -> Option<Rect> { self.c.caret_rect(cx) }
    fn wants_blink(&self) -> bool { self.c.wants_blink() }
    fn ibeam(&self, cx: &Ctx, x: f32, y: f32) -> bool { self.c.ibeam(cx, x, y) }
    fn set_viewport(&mut self, vp: Rect) { self.c.set_viewport(vp) }
    fn wants_drag(&self, x: f32, y: f32) -> bool { self.drag && self.c.rect().contains(x, y) || self.c.wants_drag(x, y) }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn escape(&mut self, now: f64) -> bool { self.c.escape(now) }
}

#[cfg(test)]
mod tests {
    use crate::app::headless::Headless;
    use crate::app::App;
    use crate::res::Theme;
    use crate::ui::Input;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn harness(max: usize) -> (Headless, Rc<RefCell<String>>) {
        let out = Rc::new(RefCell::new(String::new()));
        let seen = out.clone();
        let app = App::new("t").page("t", '\0', move |ui, text: &mut String| {
            ui.text_area(text, 3).max_length(max).width(200.0);
            seen.borrow_mut().clone_from(text);
        });
        let (cfg, build) = app.into_parts(String::new());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.1);
        let o = h.root.page_org;
        let r = h.root.core.nodes.values().find_map(|n| super::text_input(n.w.as_ref()).map(|w| w.t.rect)).unwrap();
        assert!(r.h > 60.0 && r.h < 90.0, "{r:?}");
        h.click(o.0 + r.x + 20.0, o.1 + r.y + 12.0);
        (h, out)
    }
    /// 主窗口藏起来的时候界面还在变（后台任务一个个做完），而且只在有变化时才出一帧。再显示出来时要是最新的样子，
    /// 不能停在颜色过渡的半路上，应用也要知道自己又看得见了
    #[test]
    fn a_window_that_comes_back_is_up_to_date() {
        use std::cell::Cell;
        let (done, shown) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(true)));
        let make = |done: Rc<Cell<i32>>, shown: Rc<Cell<bool>>| {
            let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
                ui.set_close_hides(true);
                shown.set(ui.window_visible());
                ui.primary(if done.get() > 0 { "安装" } else { "正在安装" }).enabled(done.get() > 0);
                ui.primary(if done.get() > 1 { "安装" } else { "等待中" }).enabled(done.get() > 1);
                if !ui.window_visible() && done.get() > 2 { ui.set_window_visible(true); }
            });
            let (cfg, build) = app.into_parts(());
            Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None))
        };
        let mut h = make(done.clone(), shown.clone());
        h.settle(0.5);
        assert!(!h.root.close_request());
        h.step(0.02);
        assert!(!shown.get());
        for n in 1..=3 {
            // 几秒以后又做完一个：只出这一帧
            done.set(n);
            h.root.refresh();
            h.step(4.0);
        }
        // 显示出来以后没人动鼠标：不需要出帧时就不出
        for _ in 0..60 {
            let wants = h.root.wants_build() || h.with_ctx(|r, cx| r.animating(cx));
            if wants { h.step(0.016); }
        }
        assert!(shown.get(), "应用不知道自己又显示了");
        let fresh_shown = Rc::new(Cell::new(true));
        let mut fresh = make(Rc::new(Cell::new(2)), fresh_shown);
        fresh.settle(0.5);
        assert!(h.back.data() == fresh.back.data(), "画面不是最新的");
    }
    /// 并排的卡片内容多少不同：一样高，按钮都在底边；单独一张时不受影响
    #[test]
    fn cards_side_by_side_line_up() {
        use crate::app::core::Panel;
        let app = App::new("t").page("t", '\0', |ui, _: &mut ()| {
            ui.tiles(300.0, 2, |ui| {
                for lines in [1, 4, 2] {
                    ui.keyed(lines, |ui| ui.card_bottom(|ui| {
                        for n in 0..lines { ui.keyed(n, |ui| { ui.text("说明"); }); }
                        ui.button("按钮").clicked()
                    }));
                }
            });
        });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.1);
        let of = |h: &Headless, button: bool| {
            let mut found: Vec<(u32, crate::geom::Rect)> = h.root.core.nodes.values().filter_map(|n| {
                let any = n.w.as_any();
                let r = if button { any.downcast_ref::<super::ButtonW>().map(|b| b.b.rect) } else { any.downcast_ref::<Panel>().filter(|p| p.deco == crate::app::core::Deco::Card).map(|p| p.rect) };
                r.map(|r| (n.order, r))
            }).collect();
            found.sort_by_key(|f| f.0);
            found.into_iter().map(|f| f.1).collect::<Vec<_>>()
        };
        let (cards, buttons) = (of(&h, false), of(&h, true));
        assert_eq!((cards.len(), buttons.len()), (3, 3));
        assert!(cards[0].h == cards[1].h && cards[2].h < cards[1].h, "{cards:?}");
        for (c, b) in cards.iter().zip(&buttons) { assert!((c.bottom() - b.bottom() - 16.0).abs() < 1.0, "{c:?} {b:?}"); }
        // 窗口窄得放不下两张时一行一张，都占满；再宽也不超过说好的张数
        h.root.set_size(520, 600, 1.0);
        h.settle(0.1);
        let narrow = of(&h, false);
        assert!(narrow[0].x == narrow[1].x && narrow[0].bottom() < narrow[1].y && narrow[0].w > 300.0, "{narrow:?}");
        h.root.set_size(1900, 600, 1.0);
        h.settle(0.1);
        let wide = of(&h, false);
        assert!(wide[0].y == wide[1].y && wide[2].y > wide[1].y, "{wide:?}");
    }
    /// 放不下的长路径断在反斜杠后面，不把文件名拆开；没有分隔符的（哈希值）照旧断在行宽处
    #[test]
    fn long_paths_break_after_a_separator() {
        let fonts = crate::text::Fonts::load(None);
        let path = r"D:\LetRecovery\downloads\setup.exe";
        let full = fonts.shape(path, 12.0, 400).width;
        let lines = |text: &str, w: f32| -> Vec<f32> { fonts.wrap(text, 12.0, 400, w).iter().map(|l| l.width).collect() };
        let head = fonts.shape(r"D:\LetRecovery\downloads\", 12.0, 400).width;
        let got = lines(path, full - 6.0);
        assert!(got.len() == 2 && (got[0] - head).abs() < 1.0, "{got:?} {head}");
        let hash = "0123456789abcdef".repeat(4);
        let got = lines(&hash, 150.0);
        assert!(got[0] > 130.0, "{got:?}");
    }
    /// `card_middle`：并排的两张一样高，矮的那张内容在正中；没有文字的复选框只有方框那么宽
    #[test]
    fn a_short_card_next_to_a_tall_one_is_centred() {
        use crate::app::core::{Col, Deco, Panel};
        let app = App::new("t").page("t", '\0', |ui, _: &mut ()| {
            ui.tiles(300.0, 2, |ui| {
                for lines in [1, 4] {
                    ui.keyed(lines, |ui| ui.card_middle(|ui| {
                        ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                            ui.checkbox(&mut false, "");
                            ui.column(|ui| for n in 0..lines { ui.keyed(n, |ui| { ui.text("说明"); }); });
                        });
                    }));
                }
            });
        });
        let (cfg, build) = app.into_parts(());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.1);
        let (mut cards, mut boxes) = (Vec::new(), Vec::new());
        for n in h.root.core.nodes.values() {
            if let Some(p) = n.w.as_any().downcast_ref::<Panel>().filter(|p| p.deco == Deco::Card) { cards.push((n.order, p.rect)); }
            if let Some(c) = n.w.as_any().downcast_ref::<super::CheckW>() { boxes.push((n.order, c.c.rect)); }
        }
        cards.sort_by_key(|c| c.0); boxes.sort_by_key(|c| c.0);
        assert_eq!((cards.len(), boxes.len()), (2, 2));
        assert_eq!(cards[0].1.h, cards[1].1.h);
        for (c, b) in cards.iter().zip(&boxes) {
            assert!((c.1.y + c.1.h / 2.0 - b.1.y - b.1.h / 2.0).abs() <= 1.0, "{c:?} {b:?}");
            assert!(b.1.w < 24.0, "{b:?}");
        }
    }
    /// 红按钮两种主题都是红的；不可用时和别的按钮一样是灰的；同一个按钮换回普通样子以后不留红色
    #[test]
    fn a_danger_button_is_red_only_while_it_can_be_pressed() {
        use std::cell::Cell;
        for theme in [Theme::Light, Theme::Dark] {
            let how = Rc::new(Cell::new(0));
            let now = how.clone();
            let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
                let b = ui.danger("卸载").width(120.0);
                match now.get() { 0 => { b.clicked(); } 1 => { b.enabled(false); } _ => { b.primary(); } }
            });
            let (cfg, build) = app.into_parts(());
            let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, theme, crate::text::Fonts::load(None));
            let red = |h: &mut Headless| {
                h.root.refresh();
                h.settle(0.5);
                let o = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<super::ButtonW>()).unwrap().b.rect;
                let p = h.back.pixel((o.0 + r.x + 10.0) as u32, (o.1 + r.y + r.h * 0.5) as u32).unwrap().demultiply();
                i32::from(p.red()) > i32::from(p.green()).max(p.blue().into()) + 80
            };
            assert!(red(&mut h), "{theme:?}");
            how.set(1);
            assert!(!red(&mut h), "{theme:?}");
            how.set(2);
            assert!(!red(&mut h), "{theme:?}");
        }
    }
    /// 刚变成可用就卡了一下：对话框里的、页面上的按钮都不能停在灰色上
    #[test]
    fn a_slow_frame_does_not_leave_the_old_colour() {
        use std::cell::Cell;
        for dialog in [false, true] {
            let make = |on: Rc<Cell<bool>>| {
                let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
                    if dialog {
                        let mut open = true;
                        ui.dialog_with(&mut open, "t", |ui| { ui.primary("b").enabled(on.get()); }, ("a", on.get()), "", "c");
                    } else {
                        ui.primary("b").enabled(on.get());
                    }
                });
                let (cfg, build) = app.into_parts(());
                Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None))
            };
            let on = Rc::new(Cell::new(false));
            let mut h = make(on.clone());
            h.settle(1.0);
            on.set(true);
            h.root.refresh();
            h.step(0.016);
            // 半秒以后才轮到下一帧
            h.step(0.5);
            h.settle(0.3);
            let mut fresh = make(Rc::new(Cell::new(true)));
            fresh.settle(1.0);
            assert!(h.back.data() == fresh.back.data(), "停在旧颜色上（对话框 {dialog}）");
        }
    }
    fn caret(h: &Headless) -> usize { h.root.core.nodes.values().find_map(|n| super::text_input(n.w.as_ref()).map(|w| w.t.caret)).unwrap() }

    #[test]
    fn enter_starts_a_new_line_and_the_arrows_move_between_lines() {
        let (mut h, out) = harness(0);
        h.type_text("abcd");
        h.key(0x0D);
        h.type_text("ef");
        h.step(0.1);
        assert_eq!(out.borrow().as_str(), "abcd\nef");
        // ↑ 到上一行差不多的位置，Home 只到这一行开头，↓ 回来
        h.key(0x26);
        assert!((1..=3).contains(&caret(&h)), "{}", caret(&h));
        h.key(0x24);
        assert_eq!(caret(&h), 0);
        h.key(0x28);
        assert_eq!(caret(&h), 5);
        h.key(0x23);
        assert_eq!(caret(&h), 7);
        // 选中跨行的文字删掉
        h.input(Input::Key { vk: 0x41, down: true, shift: false, ctrl: true });
        h.key(0x08);
        h.step(0.1);
        assert_eq!(out.borrow().as_str(), "");
    }

    #[test]
    fn long_text_wraps_and_scrolls() {
        let (mut h, out) = harness(0);
        for _ in 0..8 { h.type_text("一二三四五六七八九十，"); }
        h.settle(0.1);
        assert_eq!(out.borrow().chars().count(), 88);
        // 折成了好几行：从最后往上走，一次一行，走到头才到开头
        let mut stops = vec![caret(&h)];
        while caret(&h) > 0 && stops.len() < 40 { h.key(0x26); stops.push(caret(&h)); }
        assert!(stops.len() > 4 && stops.windows(2).all(|p| p[1] < p[0]), "{stops:?}");
    }

    #[test]
    fn the_length_is_limited_in_characters() {
        let (mut h, out) = harness(5);
        h.type_text("一二三四五六七");
        h.key(0x0D);
        h.step(0.1);
        assert_eq!(out.borrow().as_str(), "一二三四五");
    }
}
