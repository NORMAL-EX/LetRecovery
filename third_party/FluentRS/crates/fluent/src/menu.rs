//! TextBox 右键菜单 = TextCommandBarFlyout（controls/dev/CommandBarFlyout/TextCommandBarFlyout.cpp）。
//! 鼠标右键时 InputDevicePrefersPrimaryCommands()=false → 剪切/复制/粘贴、撤消/恢复/全选全部进入 SecondaryCommands（:296-319），
//! 即只显示溢出菜单；按钮集合与顺序按 GetTextBoxButtonsToAdd（:357-393）与添加顺序（:302-319）。
//! 视觉：CommandBarFlyoutAppBarButtonStyle(Base) 的 OverflowWithMenuIcons + KeyboardAcceleratorTextVisible + Overflow{Normal,PointerOver,Pressed}；
//! 容器：CommandBarFlyoutCommandBarOverflowPresenterStyle（ItemsPresenter Margin、MinWidth/MaxWidth）+ CommandBarFlyoutBorderBrush/Thickness + OverlayCornerRadius；
//! 背景：WinUI 用 DesktopAcrylicBackdrop（系统亚克力，CommandBarFlyoutBackground 为透明）；无系统背景时用 AcrylicBackgroundFillColorDefaultBrush 的 FallbackColor。
use crate::canvas::Canvas;
use crate::controls::weight_of;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::{IconSrc, Shaped};
use crate::ui::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd { Cut, Copy, Paste, Undo, Redo, SelectAll }
pub struct Item { pub cmd: Cmd, pub label: String, pub accel: String, pub glyph: Option<char>, pub rect: Rect, sh: Option<(Shaped, Shaped)> }
pub struct Menu { pub bg: Vec<crate::anim::BrushTrans>, pub items: Vec<Item>, pub hover: Option<usize>, pub pressed: Option<usize>, pub size: (f32, f32) }

const AB: &StyleDef = &tokens::STYLE_CBF_APPBARBUTTON_BASE;
const OP: &StyleDef = &tokens::STYLE_CBF_OVERFLOW_PRESENTER;

/// 标签：CommandBarFlyout/Strings/{en-us,zh-CN}/Resources.resw（TextCommandLabel*、TextCommandKeyboardAcceleratorKey*）；
/// 图标码位：Symbol 枚举（dxaml/xcp/components/metadata/inc/EnumValueTable.g.h：Cut 57707、Copy 57711、Paste 57709、Undo 57614、Redo 57613、SelectAll 57678）。
/// Select All 无图标：TextCommandBarFlyout.cpp:914-915（StandardUICommand(SelectAll) 后 command.IconSource(nullptr)）。
fn spec(c: Cmd, zh: bool) -> (&'static str, Option<char>, char) {
    match c {
        Cmd::Cut => (if zh { "剪切" } else { "Cut" }, Some('\u{E16B}'), 'X'),
        Cmd::Copy => (if zh { "复制" } else { "Copy" }, Some('\u{E16F}'), 'C'),
        Cmd::Paste => (if zh { "粘贴" } else { "Paste" }, Some('\u{E16D}'), 'V'),
        Cmd::Undo => (if zh { "撤消" } else { "Undo" }, Some('\u{E10E}'), 'Z'),
        Cmd::Redo => (if zh { "恢复" } else { "Redo" }, Some('\u{E10D}'), 'Y'),
        Cmd::SelectAll => (if zh { "全选" } else { "Select All" }, None, 'A'),
    }
}
fn ev(cx: &Ctx, st: &'static StyleDef, e: Option<&'static str>) -> Val { match e { Some(e) => cx.res.eval(e, st, &|_| None), None => Val::None } }
fn text_style(cx: &Ctx, st: &'static StyleDef) -> (f32, u16) {
    let fs = cx.res.v_num(ev(cx, st, setter(st, "FontSize"))).or_else(|| cx.res.num("ControlContentThemeFontSize")).unwrap_or(0.0);
    (fs, weight_of(cx.res.v_str(ev(cx, st, setter(st, "FontWeight")))))
}

impl Menu {
    pub fn new(cmds: &[Cmd], zh: bool) -> Menu {
        // 标签：语言包 / 外部翻译函数里有中文原文（zh-CN resw 文字）的译文就用译文，否则按中 / 英文 resw
        let items = cmds.iter().map(|&c| {
            let (l, g, k) = spec(c, zh);
            let src = spec(c, true).0;
            let t = crate::i18n::tr(src);
            Item { cmd: c, label: if t != src || crate::i18n::has_key(src) { t } else { l.into() }, accel: format!("Ctrl+{k}"), glyph: g, rect: Rect::default(), sh: None }
        }).collect();
        Menu { bg: (0..cmds.len()).map(|_| crate::anim::BrushTrans::default()).collect(), items, hover: None, pressed: None, size: (0.0, 0.0) }
    }
    fn states(&self, i: usize) -> [&'static str; 3] {
        ["OverflowWithMenuIcons", "KeyboardAcceleratorTextVisible", if self.pressed == Some(i) { "OverflowPressed" } else if self.hover == Some(i) { "OverflowPointerOver" } else { "OverflowNormal" }]
    }
    /// 元素属性：VisualState.Setters（"元素.属性"）> 模板属性 > Style Setter。
    fn prop(&self, cx: &Ctx, i: usize, el: &str, p: &str) -> Val {
        let st = self.states(i);
        let e = state_setter(AB, &st, &format!("{el}.{p}")).or_else(|| attr(AB, el, p));
        ev(cx, AB, e)
    }
    fn frame(cx: &Ctx) -> ([f32; 4], [f32; 4], [f32; 4]) {
        let bt = lr_thick(cx.res.get("CommandBarFlyoutBorderThemeThickness").and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]), cx.scale);
        let cr = cx.res.get("OverlayCornerRadius").and_then(|r| cx.res.v_corner(Val::R(r))).unwrap_or([0.0; 4]);
        let ip = cx.res.v_thick(ev(cx, OP, attr(OP, "ItemsPresenter", "Margin"))).unwrap_or([0.0; 4]);
        (bt, cr, ip)
    }
    pub fn layout(&mut self, cx: &Ctx) {
        let s = cx.scale;
        let (bt, _, ip) = Self::frame(cx);
        let (bfs, bw) = text_style(cx, &tokens::STYLE_TEXT_BODY);
        let (cfs, cw) = text_style(cx, &tokens::STYLE_TEXT_CAPTION);
        let lm = cx.res.v_thick(self.prop(cx, 0, "OverflowTextLabel", "Margin")).unwrap_or([0.0; 4]);
        let lp = cx.res.v_thick(self.prop(cx, 0, "OverflowTextLabel", "Padding")).unwrap_or([0.0; 4]);
        let km = cx.res.v_thick(self.prop(cx, 0, "KeyboardAcceleratorTextLabel", "Margin")).unwrap_or([0.0; 4]);
        let (_, _, lh) = cx.fonts.line(bfs, bw);
        let ih = lr(lp[1] + lr_ceil(lh, s) + lp[3], s);
        let mut kw: f32 = 0.0;
        let mut lw: f32 = 0.0;
        for it in self.items.iter_mut() {
            let l = cx.fonts.shape(&it.label, bfs, bw);
            let k = cx.fonts.shape(&it.accel, cfs, cw);
            lw = lw.max(lr_ceil(l.width, s));
            kw = kw.max(lr_ceil(k.width, s)); // KeyboardAcceleratorTextMinWidth：同一菜单内取最大，使快捷键列对齐
            it.sh = Some((l, k));
        }
        let content = lm[0] + lw + lm[2] + km[0] + kw + km[2];
        let min_w = cx.res.v_num(ev(cx, OP, setter(OP, "MinWidth"))).unwrap_or(0.0);
        let max_w = cx.res.v_num(ev(cx, OP, setter(OP, "MaxWidth"))).unwrap_or(f32::MAX);
        let inner_w = (content + ip[0] + ip[2]).clamp(min_w, max_w);
        let w = lr(inner_w + bt[0] + bt[2], s);
        let mut y = bt[1] + ip[1];
        for it in self.items.iter_mut() { it.rect = Rect::new(bt[0] + ip[0], lr(y, s), w - bt[0] - bt[2] - ip[0] - ip[2], ih); y += ih; }
        self.size = (w, lr(y + ip[3] + bt[3], s));
    }
    /// backdrop=true：背景交给系统亚克力（透明，只画边框与条目）；false：回退色（AcrylicBackgroundFillColorDefaultBrush.FallbackColor）。
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx, backdrop: bool) {
        // 条目背景过渡：AppBarButtonInnerBorder.BackgroundTransition = BrushTransition 0:0:0.083（CommandBarFlyout_themeresources.xaml:280）
        let dur = attr(AB, "AppBarButtonInnerBorder", "BackgroundTransition").and_then(|v| v.split("Duration=").nth(1)).and_then(|d| crate::anim::parse_duration(d.split(';').next().unwrap_or(d))).unwrap_or(0.0);
        for i in 0..self.items.len() { let t = cx.res.v_brush(self.prop(cx, i, "AppBarButtonInnerBorder", "Background")); self.bg[i].update(t, dur, cx.now, cx.anim); }
        let s = cx.scale;
        let (bt, cr, _) = Self::frame(cx);
        let bg = if backdrop { cx.res.brush("CommandBarFlyoutBackground") } else {
            match cx.res.get("AcrylicBackgroundFillColorDefaultBrush") { Some(R::Acrylic(a)) => Some(Brush::Solid(cx.res.color(a.fallback))), _ => None }
        };
        let bb = cx.res.brush("CommandBarFlyoutBorderBrush");
        paint_border(cv, &BorderSpec { rect: Rect::new(0.0, 0.0, self.size.0, self.size.1), thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let (bfs, bw) = text_style(cx, &tokens::STYLE_TEXT_BODY);
        let (cfs, cw) = text_style(cx, &tokens::STYLE_TEXT_CAPTION);
        for (i, it) in self.items.iter().enumerate() {
            let m = cx.res.v_thick(self.prop(cx, i, "AppBarButtonInnerBorder", "Margin")).unwrap_or([0.0; 4]);
            let ib = it.rect.deflate(m);
            let ibg = self.bg[i].current(cx.now);
            let icr = cx.res.v_corner(ev(cx, AB, setter(&tokens::STYLE_CBF_APPBARBUTTON, "CornerRadius"))).unwrap_or([0.0; 4]);
            paint_border(cv, &BorderSpec { rect: ib, thickness: [0.0; 4], corner: icr, background: ibg.as_ref(), border: None, bg_outer: false });
            let fg = cx.res.v_brush(self.prop(cx, i, "OverflowTextLabel", "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
            let ifg = cx.res.v_brush(self.prop(cx, i, "Content", "Foreground")).and_then(|b| b.solid()).unwrap_or(fg);
            let kfg = cx.res.v_brush(self.prop(cx, i, "KeyboardAcceleratorTextLabel", "Foreground")).and_then(|b| b.solid()).unwrap_or(fg);
            // 图标：ContentViewbox 16×16，Margin 12,0,12,0，左对齐、垂直居中
            let vm = cx.res.v_thick(self.prop(cx, i, "ContentViewbox", "Margin")).unwrap_or([0.0; 4]);
            let vs = cx.res.v_num(self.prop(cx, i, "ContentViewbox", "Width")).unwrap_or(0.0);
            let (ix, iy) = (lr(it.rect.x + vm[0], s), lr(it.rect.y + (it.rect.h - vs) * 0.5, s));
            // StandardUICommand 的图标是 SymbolIconSource：先按 ConvertSymbolValueToGlyph（icon.cpp:461）换码位
            match it.glyph.and_then(|g| cx.fonts.icon(crate::gen::icons::symbol_glyph(g), vs)) {
                Some(IconSrc::Glyph(g, fi)) => { let (asc, desc, _) = cx.fonts.line_of(fi, vs); cx.fonts.draw(cv, &g, ix, lr(iy + (vs - (asc + desc)) * 0.5, s) + asc, ifg, None); }
                Some(IconSrc::Vector(v)) => cx.fonts.draw_vector_icon(cv, v, ix, iy, vs, ifg),
                None => {}
            }
            if let Some((l, k)) = &it.sh {
                let lm = cx.res.v_thick(self.prop(cx, i, "OverflowTextLabel", "Margin")).unwrap_or([0.0; 4]);
                let lp = cx.res.v_thick(self.prop(cx, i, "OverflowTextLabel", "Padding")).unwrap_or([0.0; 4]);
                let km = cx.res.v_thick(self.prop(cx, i, "KeyboardAcceleratorTextLabel", "Margin")).unwrap_or([0.0; 4]);
                let (basc, _, _) = cx.fonts.line(bfs, bw);
                cx.fonts.draw(cv, l, lr(it.rect.x + lm[0], s), lr(it.rect.y + lp[1], s) + basc, fg, None);
                // 快捷键文字：Caption 样式，右对齐，垂直居中
                let (casc, _, clh) = cx.fonts.line(cfs, cw);
                let kx = lr(it.rect.right() - km[2] - lr_ceil(k.width, s), s);
                let ky = lr(it.rect.y + (it.rect.h - lr_ceil(clh, s)) * 0.5, s);
                cx.fonts.draw(cv, k, kx, ky + casc, kfg, None);
            }
        }
    }
    pub fn animating(&self, now: f64) -> bool { self.bg.iter().any(|b| b.animating(now)) }
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> { self.items.iter().position(|it| it.rect.contains(x, y)) }
}
