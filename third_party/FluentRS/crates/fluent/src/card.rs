//! SettingsCard —— Windows Community Toolkit（MIT，© .NET Foundation and Contributors），
//! CommunityToolkit/Windows@656fd357 components/SettingsControls/src/SettingsCard/{SettingsCard.xaml, SettingsCard.cs}。
//! 样式、视觉状态、尺寸全部来自 upstream/ctk/SettingsCard.xaml（tools/extract_tokens.py → STYLE_SETTINGS_CARD）；
//! 行为来自 SettingsCard.cs：可点击时才响应指针/键盘（:115-140，IsTabStop=true），ActionIcon 仅在 IsClickEnabled 时可见（:258-266），
//! 无 HeaderIcon/Header/Description 时对应元素折叠（:268-298），内容换行且有内容时进入 ContentSpacing（:301-317）。
use crate::anim::{parse_duration, BrushTrans};
use crate::canvas::Canvas;
use crate::controls::weight_of;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::{IconSrc, Shaped};
use crate::ui::*;

/// 模板（命名元素与视觉状态）始终来自 DefaultSettingsCardStyle；Setter 来自卡片自己的样式（如 DefaultSettingsExpanderItemStyle，BasedOn 链回到 DefaultSettingsCardStyle）。
const SC: &StyleDef = &tokens::STYLE_SETTINGS_CARD;

pub struct SettingsCard {
    pub header: String, pub description: String, pub icon: Option<char>, pub action_glyph: char,
    pub clickable: bool, pub enabled: bool, pub over: bool, pub pressed: bool, pub focused: bool, pub kbd: bool,
    key_down: bool, pub rect: Rect, pub width: f32, pub child: Option<usize>, pub child_size: Option<(f32, f32)>,
    bg: BrushTrans, hs: Option<Shaped>, ds: Option<Shaped>,
    /// 样式（Setter 来源）与本地值（元素上直接设置的属性，优先于样式），如 SettingsExpander 模板里头部卡片的 Padding/Background/BorderThickness
    pub style: &'static StyleDef, pub local: &'static [(&'static str, &'static str)],
}
pub struct Arr { pub icon: Option<Rect>, pub header: Option<(f32, f32)>, pub desc: Option<(f32, f32)>, pub content: Rect, pub action: Option<Rect>, pub h: f32 }

impl SettingsCard {
    fn ev(&self, cx: &Ctx, e: Option<&'static str>) -> Val {
        let local = self.local;
        match e { Some(e) => cx.res.eval(e, self.style, &|p| local.iter().find(|(k, _)| *k == p).map(|(_, v)| *v)), None => Val::None }
    }
    fn sp(&self, cx: &Ctx, prop: &str) -> Val { self.ev(cx, self.local.iter().find(|(k, _)| *k == prop).map(|(_, v)| *v).or_else(|| setter(self.style, prop))) }
    pub fn new(header: &str, description: &str, icon: Option<char>, width: f32) -> SettingsCard {
        SettingsCard { header: header.into(), description: description.into(), icon, action_glyph: '\u{E974}', // SettingsCard.cs:71
            clickable: false, enabled: true, over: false, pressed: false, focused: false, kbd: false, key_down: false,
            rect: Rect::default(), width, child: None, child_size: None, bg: BrushTrans::default(), hs: None, ds: None, style: SC, local: &[] }
    }
    fn common(&self) -> &'static str {
        if !self.enabled { "Disabled" } else if !self.clickable { "Normal" }
        else if self.key_down || (self.pressed && self.over) { "Pressed" } else if self.over { "PointerOver" } else { "Normal" }
    }
    /// ContentAlignmentStates：tk:ControlSizeTrigger（SettingsCard.xaml:313-343）按控件宽度切换
    fn align(&self, cx: &Ctx) -> &'static str {
        let wrap = cx.res.num("SettingsCardWrapThreshold").unwrap_or(0.0);
        let noicon = cx.res.num("SettingsCardWrapNoIconThreshold").unwrap_or(0.0);
        if self.width < noicon { "RightWrappedNoIcon" } else if self.width < wrap { "RightWrapped" } else { "Right" }
    }
    fn states(&self, cx: &Ctx) -> [&'static str; 3] {
        let a = self.align(cx);
        [self.common(), a, if a != "Right" && self.child.is_some() { "ContentSpacing" } else { "NoContentSpacing" }]
    }
    fn p(&self, cx: &Ctx, el: &str, prop: &str) -> Val { let st = self.states(cx); self.ev(cx, element_prop(SC, &st, el, prop)) }
    fn collapsed(&self, cx: &Ctx, el: &str) -> bool { cx.res.v_str(self.p(cx, el, "Visibility")) == Some("Collapsed") }
    fn font(&self, cx: &Ctx) -> (f32, u16, f32) {
        let fs = cx.res.v_num(self.sp(cx, "FontSize")).unwrap_or(0.0);
        let fw = weight_of(cx.res.v_str(self.sp(cx, "FontWeight")));
        let dfs = cx.res.v_num(self.p(cx, "PART_DescriptionPresenter", "FontSize")).unwrap_or(fs);
        (fs, fw, dfs)
    }
    pub fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let (fs, fw, dfs) = self.font(cx);
        self.hs = (!self.header.is_empty()).then(|| cx.fonts.shape(&self.header, fs, fw));
        self.ds = (!self.description.is_empty()).then(|| cx.fonts.shape(&self.description, dfs, fw));
        let a = self.arrange(cx, 0.0, 0.0);
        (self.width, a.h)
    }
    /// 4 列网格（Auto | * | Auto | Auto）× 2 行（* | Auto），SettingsCard.xaml:194-206。
    pub fn arrange(&self, cx: &Ctx, x0: f32, y0: f32) -> Arr {
        let s = cx.scale;
        let bt = lr_thick(cx.res.v_thick(self.sp(cx, "BorderThickness")).unwrap_or([0.0; 4]), s);
        let pad = cx.res.v_thick(self.sp(cx, "Padding")).unwrap_or([0.0; 4]);
        let min_h = cx.res.v_num(self.sp(cx, "MinHeight")).unwrap_or(0.0);
        let wrapped = self.states(cx)[1] != "Right";
        let icon_vis = self.icon.is_some() && !self.collapsed(cx, "PART_HeaderIconPresenterHolder");
        let isz = cx.res.v_num(self.p(cx, "PART_HeaderIconPresenterHolder", "MaxWidth")).unwrap_or(0.0);
        let im = cx.res.v_thick(self.p(cx, "PART_HeaderIconPresenterHolder", "Margin")).unwrap_or([0.0; 4]);
        let col0 = (if icon_vis { im[0] + isz + im[2] } else { 0.0 }).max(cx.res.num("SettingsCardLeftIndention").unwrap_or(0.0));
        let asz = cx.res.v_num(self.p(cx, "PART_ActionIconPresenterHolder", "MaxWidth")).unwrap_or(0.0);
        let am = cx.res.v_thick(self.p(cx, "PART_ActionIconPresenterHolder", "Margin")).unwrap_or([0.0; 4]);
        let col3 = if self.clickable { am[0] + asz + am[2] } else { 0.0 };
        let hm = cx.res.v_thick(self.p(cx, "HeaderPanel", "Margin")).unwrap_or([0.0; 4]);
        let (fs, fw, dfs) = self.font(cx);
        let (_, _, hlh) = cx.fonts.line(fs, fw);
        let (_, _, dlh) = cx.fonts.line(dfs, fw);
        let hh = if self.hs.is_some() { lr_ceil(hlh, s) } else { 0.0 };
        let dh = if self.ds.is_some() { lr_ceil(dlh, s) } else { 0.0 };
        let panel_h = hh + dh + hm[1] + hm[3];
        let cs = self.child_size.unwrap_or((0.0, 0.0));
        let row_sp = cx.res.v_num(self.p(cx, "PART_RootGrid", "RowSpacing")).unwrap_or(0.0);
        let (ix, iy) = (x0 + bt[0] + pad[0], y0 + bt[1] + pad[1]);
        let iw = self.width - bt[0] - bt[2] - pad[0] - pad[2];
        let chrome_v = bt[1] + bt[3] + pad[1] + pad[3];
        let (row0, inner_h, content);
        if !wrapped {
            let r0 = (if icon_vis { isz } else { 0.0 }).max(panel_h).max(cs.1).max(if self.clickable { asz } else { 0.0 });
            let ih = (min_h - chrome_v).max(r0);
            row0 = ih; inner_h = ih;
            content = Rect::new(lr(ix + iw - col3 - cs.0, s), lr(iy + (ih - cs.1) * 0.5, s), cs.0, cs.1);
        } else {
            let r0 = (if icon_vis { isz } else { 0.0 }).max(panel_h);
            let r1 = if self.child.is_some() { cs.1 } else { 0.0 };
            let sp = if self.child.is_some() { row_sp } else { 0.0 };
            let ih = (min_h - chrome_v).max(r0 + sp + r1);
            row0 = ih - sp - r1; inner_h = ih;
            content = Rect::new(lr(ix + col0, s), lr(iy + row0 + sp, s), cs.0, cs.1);
        }
        let icon = icon_vis.then(|| Rect::new(lr(ix + im[0], s), lr(iy + (row0 - isz) * 0.5, s), isz, isz));
        let ty = iy + (row0 - panel_h) * 0.5 + hm[1];
        let header = self.hs.as_ref().map(|_| (lr(ix + col0 + hm[0], s), lr(ty, s)));
        let desc = self.ds.as_ref().map(|_| (lr(ix + col0 + hm[0], s), lr(ty + hh, s)));
        let action = self.clickable.then(|| Rect::new(lr(ix + iw - asz - am[2], s), lr(iy + (inner_h - asz) * 0.5, s), asz, asz));
        Arr { icon, header, desc, content, action, h: lr(inner_h + chrome_v, s) }
    }
    pub fn child_rect(&self, cx: &Ctx) -> Rect { self.arrange(cx, self.rect.x, self.rect.y).content }
    pub fn animating(&self, now: f64) -> bool { self.bg.animating(now) }
    fn brush_argb(&self, cx: &Ctx, el: &str, prop: &str, def: u32) -> u32 { cx.res.v_brush(self.p(cx, el, prop)).and_then(|b| b.solid()).unwrap_or(def) }
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let a = self.arrange(cx, self.rect.x, self.rect.y);
        let dur = SC.named.iter().find(|n| n.name == "PART_RootGrid")
            .and_then(|n| n.attrs.iter().find(|(k, _)| *k == "BackgroundTransition"))
            .and_then(|(_, v)| v.split("Duration=").nth(1)).and_then(parse_duration).unwrap_or(0.0);
        let target = cx.res.v_brush(self.p(cx, "PART_RootGrid", "Background"));
        self.bg.update(target, dur, cx.now, cx.anim);
        let bg = self.bg.current(cx.now);
        let bb = cx.res.v_brush(self.p(cx, "PART_RootGrid", "BorderBrush"));
        let bt = lr_thick(cx.res.v_thick(self.sp(cx, "BorderThickness")).unwrap_or([0.0; 4]), s);
        let cr = cx.res.v_corner(self.sp(cx, "CornerRadius")).unwrap_or([0.0; 4]);
        paint_border(cv, &BorderSpec { rect: self.rect, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let fg = cx.res.v_brush(self.sp(cx, "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
        let (fs, fw, dfs) = self.font(cx);
        let draw_icon = |cv: &mut Canvas, ch: char, r: Rect, argb: u32| match cx.fonts.icon(ch, r.w) {
            Some(IconSrc::Glyph(g, fi)) => { let (asc, desc, _) = cx.fonts.line_of(fi, r.w); cx.fonts.draw(cv, &g, r.x, lr(r.y + (r.h - (asc + desc)) * 0.5, s) + asc, argb, None); }
            Some(IconSrc::Vector(v)) => cx.fonts.draw_vector_icon(cv, v, r.x, r.y, r.w, argb),
            None => {}
        };
        if let (Some(ch), Some(r)) = (self.icon, a.icon) { draw_icon(cv, ch, r, self.brush_argb(cx, "PART_HeaderIconPresenter", "Foreground", fg)); }
        if let (Some(sh), Some((x, y))) = (&self.hs, a.header) {
            let (asc, _, _) = cx.fonts.line(fs, fw);
            cx.fonts.draw(cv, sh, x, y + asc, self.brush_argb(cx, "PART_HeaderPresenter", "Foreground", fg), None);
        }
        if let (Some(sh), Some((x, y))) = (&self.ds, a.desc) {
            let (asc, _, _) = cx.fonts.line(dfs, fw);
            cx.fonts.draw(cv, sh, x, y + asc, self.brush_argb(cx, "PART_DescriptionPresenter", "Foreground", fg), None);
        }
        if let Some(r) = a.action { draw_icon(cv, self.action_glyph, r, self.brush_argb(cx, "PART_ActionIconPresenter", "Foreground", fg)); }
        if self.focused && self.kbd && cx.res.v_bool(self.sp(cx, "UseSystemFocusVisuals")).unwrap_or(false) {
            let m = cx.res.v_thick(self.sp(cx, "FocusVisualMargin")).unwrap_or([0.0; 4]);
            paint_focus(cv, cx, self.rect, m, cr);
        }
    }
    /// 返回 true 表示 Click（ButtonBase 语义：指针在控件内松开；Enter 按下即触发；Space 松开触发）。
    pub fn input(&mut self, e: &Input) -> bool {
        if !self.clickable || !self.enabled { self.over = false; self.pressed = false; return false; }
        match *e {
            Input::Move(x, y) => { self.over = self.rect.contains(x, y); false }
            Input::Down(x, y, _) => { if self.rect.contains(x, y) { self.pressed = true; } false }
            Input::Up(x, y) => { let c = self.pressed && self.rect.contains(x, y); self.pressed = false; self.over = self.rect.contains(x, y); c }
            Input::Leave => { self.over = false; false }
            Input::Blur => { self.pressed = false; self.key_down = false; false }
            Input::Key { vk: 0x0D, down: true, .. } => { self.key_down = true; true }
            Input::Key { vk: 0x20, down: true, .. } => { self.key_down = true; false }
            Input::Key { vk: 0x0D, down: false, .. } => { self.key_down = false; false }
            Input::Key { vk: 0x20, down: false, .. } => { let c = self.key_down; self.key_down = false; c }
            _ => false,
        }
    }
}

impl SettingsCard {
    pub fn vis(&self, v: &mut crate::vis::V, now: f64) {
        v.s(&self.header).s(&self.description).r(self.rect).b(self.enabled).b(self.over).b(self.pressed).b(self.focused).b(self.kbd).b(self.clickable).anim(self.animating(now), now);
    }
}
