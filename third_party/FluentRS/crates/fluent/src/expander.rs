//! Expander —— controls/dev/Expander/Expander.xaml（DefaultExpanderStyle）与 Expander_themeresources.xaml（ExpanderHeaderDownStyle）。
//! 头部是 ToggleButton（展开 = Checked）；箭头为 AnimatedIcon（AnimatedChevronUpDownSmallVisualSource，经 tools/lottie2rs.py 转换），
//! 状态机复用 lottie::IconState（AnimatedIcon.cpp 移植）。展开/折叠动画从模板 ExpandStates 的 Storyboard 读取：
//! ExpandDown：TranslateY −ContentHeight→0（Expander.xaml:72-73）；CollapseUp：0→−ContentHeight，到时 Visibility=Collapsed（:81-86）。
//! 内容裁剪到第 1 行（ExpanderContentClip，Expander.cpp 用合成裁剪实现）。
//! 同一实现也承载 Community Toolkit SettingsExpander（其模板就是换了样式的 Expander，头部放 SettingsCard，内容放条目卡片）。
use crate::anim::{bezier_ease, parse_duration};
use crate::canvas::Canvas;
use crate::controls::weight_of;
use crate::geom::*;
use crate::gen::anim_chevron::CHEVRON_UPDOWN_SMALL as CHEV;
use crate::gen::tokens;
use crate::lottie::IconState;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;

/// WinUI Expander：DefaultExpanderStyle + ExpanderHeaderDownStyle
pub const EX_WINUI: (&StyleDef, &StyleDef) = (&tokens::STYLE_EXPANDER, &tokens::STYLE_EXPANDER_HEADER_DOWN);
/// SettingsExpander 内部 Expander：SettingsExpanderExpanderStyle + SettingsExpanderHeaderDownStyle（Community Toolkit SettingsExpander.xaml:125-582）
pub const EX_SETTINGS: (&StyleDef, &StyleDef) = (&tokens::STYLE_SETTINGS_EXPANDER_EXPANDER, &tokens::STYLE_SETTINGS_EXPANDER_HEADER_DOWN);
/// SettingsExpander 模板中 <muxc:Expander> 元素上的本地值（SettingsExpander.xaml:77-85：TemplateBinding 到 SettingsExpander 自身的 Setter）
/// LetRecovery（补丁 0003 第 16 项）：内容区背景与头部卡片相同。Windows 11 设置里的折叠卡片上下同色；Toolkit 原样式内容区用
/// CardBackgroundFillColorSecondaryBrush，看起来上下两截颜色不同。只影响 SettingsExpander 样式，普通 WinUI Expander 仍按原样
pub const SE_EXPANDER_LOCAL: &[(&str, &str)] = &[("MinHeight", "{ThemeResource SettingsCardMinHeight}"), ("CornerRadius", "{ThemeResource ControlCornerRadius}"), ("Background", "{ThemeResource CardBackgroundFillColorDefaultBrush}")];
/// SettingsExpander 模板中头部 <local:SettingsCard> 的本地值（SettingsExpander.xaml:86-95）
pub const SE_HEADER_CARD_LOCAL: &[(&str, &str)] = &[("Padding", "{StaticResource SettingsExpanderHeaderPadding}"), ("VerticalAlignment", "Center"), ("Background", "Transparent"), ("BorderThickness", "0")];

/// 从模板 Storyboard 读出 TranslateY 关键帧：(时长, KeySpline)
fn translate_anim(ex: &StyleDef, state: &str) -> (f64, [f32; 4]) {
    for g in ex.groups { for s in g.states { if s.name == state {
        for a in s.anims { if a.prop.contains("TranslateY") {
            if let Some(f) = a.frames.iter().find(|f| f.kind.starts_with("Spline")) {
                let mut c = [0.0f32; 4];
                for (i, t) in f.key_spline.split(',').take(4).enumerate() { c[i] = t.trim().parse().unwrap_or(0.0); }
                return (parse_duration(f.key_time).unwrap_or(0.0), c);
            }
        } }
    } } }
    (0.0, [0.0, 0.0, 1.0, 1.0])
}
fn collapse_time(ex: &StyleDef, state: &str) -> f64 {
    for g in ex.groups { for s in g.states { if s.name == state {
        for a in s.anims { if a.target == "ExpanderContent" && a.prop == "Visibility" {
            if let Some(f) = a.frames.iter().find(|f| f.value == "Collapsed") { return parse_duration(f.key_time).unwrap_or(0.0); }
        } }
    } } }
    0.0
}

/// 模板 Storyboard 读出的动画数值（样式不变，算一次缓存起来，不在每帧里查样式表）：
/// 展开 ExpandDown 的 (时长, KeySpline)、折叠 CollapseUp 的 (时长, KeySpline)、折叠时 Visibility=Collapsed 的时刻
#[derive(Clone, Copy)]
struct Timing { exp: (f64, [f32; 4]), col: (f64, [f32; 4]), hide: f64 }
fn timing(ex: &StyleDef) -> Timing { Timing { exp: translate_anim(ex, "ExpandDown"), col: translate_anim(ex, "CollapseUp"), hide: collapse_time(ex, "CollapseUp") } }

pub struct Expander {
    pub header: String, pub content: String, pub expanded: bool, pub enabled: bool,
    pub over: bool, pub pressed: bool, pub focused: bool, pub kbd: bool, key_down: bool,
    pub rect: Rect, pub width: f32, t_change: f64, icon: IconState, hs: Option<Shaped>, cs: Option<Shaped>,
    pub ex: &'static StyleDef, pub hd: &'static StyleDef, pub local: &'static [(&'static str, &'static str)],
    /// 由场景提供的头部内容（SettingsCard 场景项）与内容区子项；有它们时头/内容高度由场景布局后回填
    pub header_card: Option<usize>, pub items: Vec<usize>, pub hdr_h: Option<f32>, pub cnt_h: Option<f32>,
    tm: Timing,
}
impl Expander {
    pub fn new(header: &str, content: &str, width: f32, expanded: bool) -> Expander {
        Expander { header: header.into(), content: content.into(), expanded, enabled: true, over: false, pressed: false, focused: false, kbd: false, key_down: false,
            rect: Rect::default(), width, t_change: -1.0e9, icon: IconState::new(), hs: None, cs: None,
            ex: EX_WINUI.0, hd: EX_WINUI.1, local: &[], header_card: None, items: Vec::new(), hdr_h: None, cnt_h: None, tm: timing(EX_WINUI.0) }
    }
    /// Community Toolkit SettingsExpander：头部为 SettingsCard、内容为一列条目卡片
    pub fn settings(width: f32, expanded: bool) -> Expander {
        Expander { ex: EX_SETTINGS.0, hd: EX_SETTINGS.1, local: SE_EXPANDER_LOCAL, tm: timing(EX_SETTINGS.0), ..Expander::new("", "", width, expanded) }
    }
    /// 换成 SettingsExpander 的样式（头部由调用方放 SettingsCard）
    pub fn use_settings_style(&mut self) {
        if std::ptr::eq(self.ex, EX_SETTINGS.0) { return; }
        self.ex = EX_SETTINGS.0; self.hd = EX_SETTINGS.1; self.local = SE_EXPANDER_LOCAL; self.tm = timing(self.ex);
    }
    /// 排好头部文字（构建时调用；文字或主题字号变了才需要）
    pub fn shape(&mut self, cx: &Ctx) {
        let (fs, fw) = self.fonts(cx);
        self.hs = (!self.header.is_empty()).then(|| cx.fonts.shape(&self.header, fs, fw));
        if self.content.is_empty() { self.cs = None; }
    }
    /// 内容区内边距（Expander.Padding = ExpanderContentPadding）
    pub fn content_padding(&self, cx: &Ctx) -> [f32; 4] { cx.res.v_thick(self.xv(cx, "Padding")).unwrap_or([0.0; 4]) }
    /// 内容是否可见：展开，或折叠动画还没到模板 Visibility=Collapsed 的时刻（CollapseUp，Expander.xaml:81-83）
    pub fn content_visible(&self, now: f64) -> bool { self.expanded || now - self.t_change < self.tm.hide }
    /// 内容正在滑动（ExpandDown 0.333 s / CollapseUp 0.167 s）
    pub fn sliding(&self, now: f64) -> bool { let t = now - self.t_change; if self.expanded { t < self.tm.exp.0 } else { t < self.tm.hide.max(self.tm.col.0) } }
    /// 箭头（AnimatedIcon）动画中
    pub fn icon_animating(&self, now: f64) -> bool { self.icon.animating(now) }
    pub fn owns_children(&self) -> bool { self.header_card.is_some() || !self.items.is_empty() }
    fn ev(&self, cx: &Ctx, st: &'static StyleDef, e: Option<&'static str>) -> Val {
        let local = self.local;
        match e { Some(e) => cx.res.eval(e, st, &|p| local.iter().find(|(k, _)| *k == p).map(|(_, v)| *v)), None => Val::None }
    }
    /// Expander 自身属性：本地值优先，其次样式 Setter
    fn xv(&self, cx: &Ctx, prop: &str) -> Val { self.ev(cx, self.ex, self.local.iter().find(|(k, _)| *k == prop).map(|(_, v)| *v).or_else(|| setter(self.ex, prop))) }
    fn hstate(&self) -> &'static str {
        let c = self.expanded;
        if !self.enabled { return if c { "CheckedDisabled" } else { "Disabled" }; }
        if self.key_down || (self.pressed && self.over) { return if c { "CheckedPressed" } else { "Pressed" }; }
        if self.over { return if c { "CheckedPointerOver" } else { "PointerOver" }; }
        if c { "Checked" } else { "Normal" }
    }
    /// 头部 ToggleButton 模板元素属性：视觉状态 > 模板属性；"{TemplateBinding P}" 依次解析到 Expander 模板中 ExpanderHeader 元素的本地值、
    /// 头部样式 Setter、ToggleButton 默认样式（DefaultToggleButtonStyle）。
    fn hp(&self, cx: &Ctx, el: &str, prop: &str) -> Val {
        let Some(e) = element_prop(self.hd, &[self.hstate()], el, prop) else { return Val::None };
        if let Some(p) = e.strip_prefix("{TemplateBinding ").and_then(|r| r.strip_suffix('}')) {
            if let Some(v) = attr(self.ex, "ExpanderHeader", p) { return self.ev(cx, self.ex, Some(v)); }
            return self.ev(cx, self.hd, setter(self.hd, p));
        }
        self.ev(cx, self.hd, Some(e))
    }
    fn hattr(&self, cx: &Ctx, prop: &str) -> Val { self.ev(cx, self.ex, attr(self.ex, "ExpanderHeader", prop)) }
    fn icon_state(&self) -> &'static str {
        state_setter(self.hd, &[self.hstate()], "ExpandCollapseChevron.(controls:AnimatedIcon.State)")
            .or_else(|| state_setter(self.hd, &[self.hstate()], "ExpandCollapseChevron.(muxc:AnimatedIcon.State)"))
            .or_else(|| self.hd.named.iter().find(|n| n.name == "ExpandCollapseChevron").and_then(|n| n.attrs.iter().find(|(k, _)| k.ends_with("AnimatedIcon.State")).map(|(_, v)| *v)))
            .unwrap_or("NormalOff")
    }
    fn fonts(&self, cx: &Ctx) -> (f32, u16) {
        (cx.res.v_num(self.ev(cx, self.hd, setter(self.hd, "FontSize"))).unwrap_or(0.0), weight_of(cx.res.v_str(self.ev(cx, self.hd, setter(self.hd, "FontWeight")))))
    }
    pub fn header_border(&self, cx: &Ctx) -> [f32; 4] { lr_thick(cx.res.v_thick(self.hattr(cx, "BorderThickness")).unwrap_or([0.0; 4]), cx.scale) }
    pub fn content_border(&self, cx: &Ctx) -> [f32; 4] { lr_thick(cx.res.v_thick(self.ev(cx, self.ex, attr(self.ex, "ExpanderContent", "BorderThickness"))).unwrap_or([0.0; 4]), cx.scale) }
    fn chev_box(&self, cx: &Ctx) -> (f32, [f32; 4]) {
        let w = cx.res.v_num(self.ev(cx, self.hd, attr(self.hd, "ExpandCollapseChevronBorder", "Width"))).unwrap_or(0.0);
        (w, cx.res.v_thick(self.ev(cx, self.hd, attr(self.hd, "ExpandCollapseChevronBorder", "Margin"))).unwrap_or([0.0; 4]))
    }
    /// 头部第 1 列（箭头区）宽度
    pub fn chevron_col_w(&self, cx: &Ctx) -> f32 { let (w, m) = self.chev_box(cx); m[0] + w + m[2] }
    pub fn header_h(&self, cx: &Ctx) -> f32 {
        let s = cx.scale;
        let min_h = cx.res.v_num(self.xv(cx, "MinHeight")).unwrap_or(0.0);
        if let Some(h) = self.hdr_h { return lr(min_h.max(h), s); }
        let bt = self.header_border(cx);
        let pad = cx.res.v_thick(self.hattr(cx, "Padding")).unwrap_or([0.0; 4]);
        let (fs, fw) = self.fonts(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        let (cb, _) = self.chev_box(cx);
        lr(min_h.max(bt[1] + bt[3] + pad[1] + pad[3] + lr_ceil(lh, s).max(cb)), s)
    }
    /// 内容区最小高度（ExpanderContent.MinHeight = TemplateBinding MinHeight）
    pub fn content_h_min(&self, cx: &Ctx) -> f32 { lr(cx.res.v_num(self.ev(cx, self.ex, attr(self.ex, "ExpanderContent", "MinHeight"))).unwrap_or(0.0), cx.scale) }
    pub fn content_h(&self, cx: &Ctx) -> f32 {
        let s = cx.scale;
        let min_h = cx.res.v_num(self.ev(cx, self.ex, attr(self.ex, "ExpanderContent", "MinHeight"))).unwrap_or(0.0);
        if let Some(h) = self.cnt_h { return lr(min_h.max(h), s); }
        let bt = self.content_border(cx);
        let pad = cx.res.v_thick(self.xv(cx, "Padding")).unwrap_or([0.0; 4]);
        let (fs, fw) = self.fonts(cx);
        let (_, _, lh) = cx.fonts.line(fs, fw);
        lr(min_h.max(bt[1] + bt[3] + pad[1] + pad[3] + lr_ceil(lh, s)), s)
    }
    /// 内容可见时返回 TranslateY（展开 ExpandDown / 折叠 CollapseUp 的模板 Storyboard）
    pub fn content_anim(&self, cx: &Ctx) -> Option<f32> {
        let h = self.content_h(cx);
        let t = (cx.now - self.t_change) as f32;
        if self.expanded {
            let (d, ks) = self.tm.exp;
            if !cx.anim || d <= 0.0 || t >= d as f32 { return Some(0.0); }
            Some(-h + h * bezier_ease(ks, (t / d as f32).clamp(0.0, 1.0)))
        } else {
            let (d, ks) = self.tm.col;
            let hide = self.tm.hide;
            if !cx.anim || t >= hide as f32 { return None; }
            Some(-h * bezier_ease(ks, if d > 0.0 { (t / d as f32).clamp(0.0, 1.0) } else { 1.0 }))
        }
    }
    pub fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let (fs, fw) = self.fonts(cx);
        if !self.header.is_empty() { self.hs = Some(cx.fonts.shape(&self.header, fs, fw)); }
        if !self.content.is_empty() { self.cs = Some(cx.fonts.shape(&self.content, fs, fw)); }
        let ch = if self.content_anim(cx).is_some() { self.content_h(cx) } else { 0.0 };
        (self.width, self.header_h(cx) + ch)
    }
    pub fn animating(&self, now: f64) -> bool {
        let d = if self.expanded { self.tm.exp.0 } else { self.tm.col.0 }.max(self.tm.hide);
        now < self.t_change + d || self.icon.animating(now)
    }
    pub fn header_rect(&self, cx: &Ctx) -> Rect { Rect::new(self.rect.x, self.rect.y, self.width, self.header_h(cx)) }
    fn corner(&self, cx: &Ctx) -> [f32; 4] { cx.res.v_corner(self.xv(cx, "CornerRadius")).unwrap_or([0.0; 4]) }
    /// 内容层：(裁剪区 = 第 1 行, TranslateY)
    pub fn content_layer(&self, cx: &Ctx) -> Option<(Rect, f32)> {
        let ty = self.content_anim(cx)?;
        let hr = self.header_rect(cx);
        Some((Rect::new(hr.x, hr.bottom(), self.width, self.content_h(cx)), ty))
    }
    /// 内容区边框与背景（按未平移的布局位置绘制；调用方用层偏移实现 TranslateY）
    pub fn paint_content_bg(&self, lc: &mut Canvas, cx: &Ctx, clip: Rect) {
        let s = cx.scale;
        let r = self.corner(cx);
        let bt = self.content_border(cx);
        let bg = cx.res.v_brush(self.xv(cx, "Background"));
        let bb = cx.res.v_brush(self.xv(cx, "BorderBrush"));
        // ExpanderContent.CornerRadius = BottomCornerRadiusFilterConverter(CornerRadius)
        paint_border(lc, &BorderSpec { rect: clip, thickness: bt, corner: [0.0, 0.0, r[2], r[3]], background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        if let Some(sh) = &self.cs {
            let pad = cx.res.v_thick(self.xv(cx, "Padding")).unwrap_or([0.0; 4]);
            let (fs, fw) = self.fonts(cx);
            let (asc, _, lh) = cx.fonts.line(fs, fw);
            let fg = cx.res.brush("TextFillColorPrimaryBrush").and_then(|b| b.solid()).unwrap_or(0);
            let inner = clip.deflate([bt[0] + pad[0], bt[1] + pad[1], bt[2] + pad[2], bt[3] + pad[3]]);
            cx.fonts.draw(lc, sh, inner.x, lr(inner.y + (inner.h - lr_ceil(lh, s)) * 0.5, s) + asc, fg, None);
        }
    }
    /// 头部：ToggleButtonGrid 背景/边框 + 文字头（无头部卡片时）
    pub fn paint_header(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let hr = self.header_rect(cx);
        let r = self.corner(cx);
        let hcr = if self.expanded { [r[0], r[1], 0.0, 0.0] } else { r }; // ExpandDown：TopCornerRadiusFilterConverter
        let bt = self.header_border(cx);
        let bg = cx.res.v_brush(self.hp(cx, "ToggleButtonGrid", "Background"));
        let bb = cx.res.v_brush(self.hp(cx, "ToggleButtonGrid", "BorderBrush"));
        paint_border(cv, &BorderSpec { rect: hr, thickness: bt, corner: hcr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        if let Some(sh) = &self.hs {
            let pad = cx.res.v_thick(self.hattr(cx, "Padding")).unwrap_or([0.0; 4]);
            let (fs, fw) = self.fonts(cx);
            let (asc, _, lh) = cx.fonts.line(fs, fw);
            let fg = cx.res.v_brush(self.hp(cx, "ContentPresenter", "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
            cx.fonts.draw(cv, sh, lr(hr.x + bt[0] + pad[0], s), lr(hr.y + (hr.h - lr_ceil(lh, s)) * 0.5, s) + asc, fg, None);
        }
    }
    /// 箭头区（ExpandCollapseChevronBorder）的矩形：只有箭头动画在变时，局部重绘只画这一块
    pub fn chevron_rect(&self, cx: &Ctx) -> Rect {
        let s = cx.scale;
        let hr = self.header_rect(cx);
        let bt = self.header_border(cx);
        let (cbs, cm) = self.chev_box(cx);
        Rect::new(lr(hr.right() - bt[2] - cm[2] - cbs, s), lr(hr.y + (hr.h - cbs) * 0.5, s), cbs, cbs)
    }
    /// 箭头区（ExpandCollapseChevronBorder + AnimatedIcon）与焦点框
    pub fn paint_chevron(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let hr = self.header_rect(cx);
        let bt = self.header_border(cx);
        let (cbs, cm) = self.chev_box(cx);
        let cbr = Rect::new(lr(hr.right() - bt[2] - cm[2] - cbs, s), lr(hr.y + (hr.h - cbs) * 0.5, s), cbs, cbs);
        let cbt = lr_thick(cx.res.v_thick(self.ev(cx, self.hd, attr(self.hd, "ExpandCollapseChevronBorder", "BorderThickness"))).unwrap_or([0.0; 4]), s);
        let ccr = cx.res.v_corner(self.ev(cx, self.hd, attr(self.hd, "ExpandCollapseChevronBorder", "CornerRadius"))).unwrap_or([0.0; 4]);
        let cbg = cx.res.v_brush(self.hp(cx, "ExpandCollapseChevronBorder", "Background"));
        let cbb = cx.res.v_brush(self.hp(cx, "ExpandCollapseChevronBorder", "BorderBrush"));
        paint_border(cv, &BorderSpec { rect: cbr, thickness: cbt, corner: ccr, background: cbg.as_ref(), border: cbb.as_ref(), bg_outer: false });
        let gs = cx.res.v_num(self.ev(cx, self.hd, attr(self.hd, "ExpandCollapseChevron", "Width"))).unwrap_or(0.0);
        let ir = Rect::new(cbr.x + (cbs - gs) * 0.5, cbr.y + (cbs - gs) * 0.5, gs, gs);
        self.icon.set(&CHEV, self.icon_state(), cx.now, cx.anim);
        self.icon.tick(&CHEV, cx.now, cx.anim);
        let gc = cx.res.v_brush(self.hp(cx, "ExpandCollapseChevron", "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
        let k = (ir.w / CHEV.size[0]).min(ir.h / CHEV.size[1]);
        CHEV.render(cv, cv.xf().pre_translate(ir.x, ir.y).pre_scale(k, k), self.icon.progress(), gc);
        if self.focused && self.kbd && cx.res.v_bool(self.ev(cx, self.hd, setter(self.hd, "UseSystemFocusVisuals"))).unwrap_or(false) {
            let r = self.corner(cx);
            let hcr = if self.expanded { [r[0], r[1], 0.0, 0.0] } else { r };
            let m = cx.res.v_thick(self.ev(cx, self.hd, setter(self.hd, "FocusVisualMargin"))).unwrap_or([0.0; 4]);
            paint_focus(cv, cx, hr, m, hcr);
        }
    }
    /// 纯文字 Expander 的完整绘制（自带内容层）
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        if let Some((clip, ty)) = self.content_layer(cx) {
            let mut lc = Canvas::new((clip.w * s).round() as u32, (clip.h * s).round() as u32, s);
            lc.off = (clip.x * s, (clip.y - ty) * s);
            self.paint_content_bg(&mut lc, cx, clip);
            cv.composite(&lc, clip.x * s, clip.y * s, 1.0, 1.0);
        }
        self.paint_header(cv, cx);
        self.paint_chevron(cv, cx);
    }
    fn toggle(&mut self, now: f64) { self.expanded = !self.expanded; self.t_change = now; }
    pub fn set_expanded(&mut self, v: bool, now: f64) { if self.expanded != v { self.toggle(now); } }
    /// 指针/键盘：ToggleButton 语义（指针在头部内松开切换；Enter 按下切换；Space 松开切换）
    pub fn input(&mut self, e: &Input, cx: &Ctx) -> bool {
        if !self.enabled { self.over = false; self.pressed = false; return false; }
        let hr = self.header_rect(cx);
        match *e {
            Input::Move(x, y) => { self.over = hr.contains(x, y); false }
            Input::Down(x, y, _) => { if hr.contains(x, y) { self.pressed = true; } false }
            Input::Up(x, y) => { let c = self.pressed && hr.contains(x, y); self.pressed = false; self.over = hr.contains(x, y); if c { self.toggle(cx.now); } c }
            Input::Leave => { self.over = false; false }
            Input::Blur => { self.pressed = false; self.key_down = false; false }
            Input::Key { vk: 0x0D, down: true, .. } => { self.toggle(cx.now); true }
            Input::Key { vk: 0x20, down: true, .. } => { self.key_down = true; false }
            Input::Key { vk: 0x20, down: false, .. } => { let c = self.key_down; self.key_down = false; if c { self.toggle(cx.now); } c }
            _ => false,
        }
    }
}

impl Expander {
    pub fn vis(&self, v: &mut crate::vis::V, now: f64) {
        v.s(&self.header).s(&self.content).r(self.rect).b(self.expanded).b(self.enabled).b(self.over).b(self.pressed).b(self.focused).b(self.kbd)
            .f(self.hdr_h.unwrap_or(-1.0)).f(self.cnt_h.unwrap_or(-1.0)).anim(self.animating(now), now);
    }
}
