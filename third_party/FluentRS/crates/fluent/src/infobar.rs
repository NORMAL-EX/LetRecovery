//! InfoBar —— controls/dev/InfoBar（InfoBar.xaml、InfoBar_themeresources.xaml、InfoBar.cpp、InfoBarPanel.cpp）。
//! 视觉状态（InfoBar.cpp:223-286）：SeverityLevels、IconStates（StandardIconVisible / NoIconVisible；自定义 IconSource 未支持）、
//! CloseButtonVisible / CloseButtonCollapsed、InfoBarVisible / InfoBarCollapsed、BannerContent / NoBannerContent。
//! 结构：ContentRoot（Border）→ 无名 Grid（InfoBar.xaml:94：列 Auto / * / Auto，行 Auto / Auto，MinHeight、Padding）
//!       → 图标区（两个叠放的 TextBlock）/ InfoBarPanel（标题、消息、ActionButton）/ CloseButton。
//! 本文件不含样式数值：全部取自 gen::tokens（STYLE_INFOBAR、STYLE_INFOBAR_CLOSE_BUTTON、LOCALRES_INFOBAR 与主题资源）。
use crate::canvas::Canvas;
use crate::controls::{weight_of, Button};
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::{IconSrc, Shaped};
use crate::ui::*;

const IB: &StyleDef = &tokens::STYLE_INFOBAR;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity { Informational, Success, Warning, Error }
impl Severity {
    /// InfoBar::UpdateSeverity 的视觉状态名（InfoBar.cpp:223-246）
    pub fn state(self) -> &'static str {
        match self { Severity::Informational => "Informational", Severity::Success => "Success", Severity::Warning => "Warning", Severity::Error => "Error" }
    }
}

/// Symbol 枚举名 → 枚举值（dxaml/xcp/components/metadata/inc/EnumValueTable.g.h 的 satSymbol；只登记用到的）。
/// InfoBarCloseButtonSymbol = Cancel（InfoBar_themeresources.xaml:87）→ 57610。
fn symbol_value(name: &str) -> Option<char> { match name { "Cancel" => char::from_u32(57610), _ => None } }

/// 一个 TextBlock（TextWrapping=WrapWholeWords）的排版结果
#[derive(Default)]
struct Para { lines: Vec<Shaped>, fs: f32, weight: u16, w: f32, h: f32 }

pub struct InfoBar {
    pub title: String, pub message: String, pub severity: Severity,
    /// IsOpen（演示中创建即打开）；IsClosable / IsIconVisible 默认 true（InfoBar.idl）
    pub open: bool, pub closable: bool, pub icon_visible: bool,
    /// 控件宽度（演示排版给定，相当于 HorizontalAlignment=Stretch 时容器给的宽度）
    pub width: f32,
    pub rect: Rect,
    /// 模板中的 CloseButton：Style = {TemplateBinding CloseButtonStyle} = InfoBarCloseButtonStyle（InfoBar.xaml:5、127），
    /// 资源覆盖 = Button.Resources（InfoBar.xaml:128-175，LOCALRES_INFOBAR）
    pub close: Button,
    /// ActionButton：宿主测得的期望尺寸（None = 未设置）与排版后的位置（绝对坐标）
    pub action_size: Option<(f32, f32)>, pub action_rect: Option<Rect>,
    /// 演示外壳：ActionButton 对应的场景条目
    pub action: Option<usize>,
    /// InfoBarPanel 当前是否竖排（InfoBarPanel.cpp:69）
    pub vertical: bool,
    title_p: Para, msg_p: Para,
    // 相对 rect 左上角的排版结果
    title_r: Rect, msg_r: Rect, icon_r: Rect, close_r: Rect, action_r: Option<Rect>,
}

fn ev(cx: &Ctx, e: Option<&'static str>) -> Val { match e { Some(e) => cx.res.eval(e, IB, &|_| None), None => Val::None } }
/// 无名模板元素上 {StaticResource/ThemeResource 键} 的取值（Thickness）
fn res_thick(cx: &Ctx, key: &str) -> [f32; 4] { cx.res.get(key).and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]) }
fn first_char(s: Option<&str>) -> Option<char> { s.and_then(|t| t.chars().next()) }
fn shift(r: Rect, x: f32, y: f32) -> Rect { Rect::new(r.x + x, r.y + y, r.w, r.h) }

/// 图标 TextBlock 的期望尺寸：系统 Segoe Fluent Icons → 字形前进宽 × 行高；随包矢量 → em 方框。
fn glyph_box(cx: &Ctx, g: char, size: f32) -> (f32, f32) {
    match cx.fonts.icon(g, size) {
        Some(IconSrc::Glyph(gs, fi)) => { let (_, _, lh) = cx.fonts.line_of(fi, size); (lr_ceil(gs.width, cx.scale), lr_ceil(lh, cx.scale)) }
        _ => (size, size),
    }
}
/// 图标 TextBlock 绘制：基线 = 顶边 + ascent（与普通 TextBlock 相同）；随包矢量画在 em 方框内。
fn paint_glyph(cv: &mut Canvas, cx: &Ctx, g: char, x: f32, y: f32, size: f32, argb: u32) {
    match cx.fonts.icon(g, size) {
        Some(IconSrc::Glyph(gs, fi)) => { let (asc, _, _) = cx.fonts.line_of(fi, size); cx.fonts.draw(cv, &gs, x, y + asc, argb, None); }
        Some(IconSrc::Vector(vi)) => cx.fonts.draw_vector_icon(cv, vi, x, y, size, argb),
        None => {}
    }
}

impl InfoBar {
    pub fn new(title: &str, message: &str, severity: Severity, width: f32) -> InfoBar {
        let mut close = Button::new("");
        close.style = &tokens::STYLE_INFOBAR_CLOSE_BUTTON;
        close.lres = Some((tokens::LOCALRES_INFOBAR, "CloseButton"));
        InfoBar { title: title.into(), message: message.into(), severity, open: true, closable: true, icon_visible: true, width, rect: Rect::default(), close,
            action_size: None, action_rect: None, action: None, vertical: false, title_p: Para::default(), msg_p: Para::default(),
            title_r: Rect::default(), msg_r: Rect::default(), icon_r: Rect::default(), close_r: Rect::default(), action_r: None }
    }
    fn states(&self) -> [&'static str; 4] {
        [self.severity.state(),
         // UpdateIconVisibility（InfoBar.cpp:261-264）：未设 IconSource → StandardIconVisible / NoIconVisible
         if self.icon_visible { "StandardIconVisible" } else { "NoIconVisible" },
         // UpdateCloseButton（InfoBar.cpp:266-269）
         if self.closable { "CloseButtonVisible" } else { "CloseButtonCollapsed" },
         // UpdateContentPosition（InfoBar.cpp:282-286）
         if self.title.is_empty() && self.message.is_empty() && self.action_size.is_none() { "NoBannerContent" } else { "BannerContent" }]
    }
    /// 模板元素属性：视觉状态 Setter（"元素.属性"）优先，其次模板里的属性值
    fn val(&self, cx: &Ctx, el: &str, prop: &str) -> Val {
        let st = self.states();
        ev(cx, state_setter(IB, &st, &format!("{el}.{prop}")).or_else(|| attr(IB, el, prop)))
    }
    fn para(cx: &Ctx, text: &str, fs: f32, weight: u16, avail: f32) -> Para {
        // 空 TextBlock 期望宽为 0 → InfoBarPanel 不计入（InfoBarPanel.cpp:29）
        if text.is_empty() { return Para { fs, weight, ..Default::default() }; }
        let lines = cx.fonts.wrap(text, fs, weight, avail);
        let (_, _, lh) = cx.fonts.line(fs, weight);
        let w = lines.iter().map(|l| l.width).fold(0.0f32, f32::max);
        Para { w: lr_ceil(w, cx.scale), h: lr_ceil(lh * lines.len() as f32, cx.scale), lines, fs, weight }
    }
    pub fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        // InfoBarCollapsed：ContentRoot.Visibility = Collapsed（InfoBar.xaml:69-73；UpdateVisibility，InfoBar.cpp:175-221）
        if !self.open { return (0.0, 0.0); }
        let s = cx.scale;
        let th = |v: Val| cx.res.v_thick(v).unwrap_or([0.0; 4]);
        let num = |v: Val| cx.res.v_num(v).unwrap_or(0.0);
        let bt = lr_thick(th(self.val(cx, "ContentRoot", "BorderThickness")), s);
        // 无名 Grid（InfoBar.xaml:94）：MinHeight={ThemeResource InfoBarMinHeight}、Padding={StaticResource InfoBarContentRootPadding}
        let minh = cx.res.num("InfoBarMinHeight").unwrap_or(0.0);
        let gp = res_thick(cx, "InfoBarContentRootPadding");
        // 第 0 列：StandardIconArea（InfoBar.xaml:107-110），两个 TextBlock 叠放，字号 / 边距相同
        let im = th(self.val(cx, "StandardIcon", "Margin"));
        let ifs = num(self.val(cx, "StandardIcon", "FontSize"));
        let mut ib = (0.0f32, 0.0f32);
        for el in ["IconBackground", "StandardIcon"] {
            if let Some(g) = first_char(cx.res.v_str(self.val(cx, el, "Text"))) { let b = glyph_box(cx, g, ifs); ib = (ib.0.max(b.0), ib.1.max(b.1)); }
        }
        let icol = if self.icon_visible { im[0] + ib.0 + im[2] } else { 0.0 };
        let irow = if self.icon_visible { im[1] + ib.1 + im[3] } else { 0.0 };
        // 第 2 列：CloseButton（Width/Height/Margin 来自 InfoBarCloseButtonStyle，InfoBar_themeresources.xaml:88-95）
        let sym = cx.res.get("InfoBarCloseButtonSymbol").and_then(|r| cx.res.v_str(Val::R(r))).and_then(symbol_value);
        self.close.symbol = sym.map(|c| (c, "InfoBarCloseButtonGlyphSize"));
        let (cw, ch) = self.close.measure(cx);
        let cm = cx.res.v_thick(cx.res.eval(setter(self.close.style, "Margin").unwrap_or(""), self.close.style, &|_| None)).unwrap_or([0.0; 4]);
        let ccol = if self.closable { cm[0] + cw + cm[2] } else { 0.0 };
        let crow = if self.closable { cm[1] + ch + cm[3] } else { 0.0 };
        // 第 1 列（*）：InfoBarPanel（InfoBar.xaml:112），Margin / 两种排列的 Padding 为无名元素上的资源引用
        let star = (self.width - bt[0] - bt[2] - gp[0] - gp[2] - icol - ccol).max(0.0);
        let pm = res_thick(cx, "InfoBarPanelMargin");
        let hp = res_thick(cx, "InfoBarPanelHorizontalOrientationPadding");
        let vp = res_thick(cx, "InfoBarPanelVerticalOrientationPadding");
        let avail = (star - pm[0] - pm[2]).max(0.0);
        let tfs = num(self.val(cx, "Title", "FontSize"));
        let tw = weight_of(cx.res.v_str(self.val(cx, "Title", "FontWeight")));
        let mfs = num(self.val(cx, "Message", "FontSize"));
        let mw = weight_of(cx.res.v_str(self.val(cx, "Message", "FontWeight")));
        self.title_p = Self::para(cx, &self.title, tfs, tw, avail);
        self.msg_p = Self::para(cx, &self.message, mfs, mw, avail);
        const HM: &str = "primitives:InfoBarPanel.HorizontalOrientationMargin";
        const VM: &str = "primitives:InfoBarPanel.VerticalOrientationMargin";
        let (aw, ah) = self.action_size.unwrap_or((0.0, 0.0));
        // 子元素：Title、Message、ActionButton 的 ContentPresenter（InfoBar.xaml:113-124；后者无名，边距为资源引用）
        let kids: [(f32, f32, [f32; 4], [f32; 4]); 3] = [
            (self.title_p.w, self.title_p.h, th(self.val(cx, "Title", HM)), th(self.val(cx, "Title", VM))),
            (self.msg_p.w, self.msg_p.h, th(self.val(cx, "Message", HM)), th(self.val(cx, "Message", VM))),
            (aw, ah, res_thick(cx, "InfoBarActionHorizontalOrientationMargin"), res_thick(cx, "InfoBarActionVerticalOrientationMargin")),
        ];
        // InfoBarPanel::MeasureOverride（InfoBarPanel.cpp:8-87）
        let count = kids.len();
        let (mut total_w, mut total_h, mut widest, mut tallest, mut tallest_h) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut n = 0usize;
        for (w, h, hm, vm) in kids.iter() {
            if *w != 0.0 && *h != 0.0 {
                total_w += w + if n > 0 { hm[0] } else { 0.0 } + if n < count - 1 { hm[2] } else { 0.0 };
                total_h += h + if n > 0 { vm[1] } else { 0.0 } + if n < count - 1 { vm[3] } else { 0.0 };
                widest = widest.max(*w);
                tallest = tallest.max(*h);
                tallest_h = tallest_h.max(h + hm[1] + hm[3]);
                n += 1;
            }
        }
        let min_h = minh - (pm[1] + pm[3]); // parent.MinHeight − (Margin.Top + Margin.Bottom)（InfoBarPanel.cpp:20）
        self.vertical = n == 1 || total_w > avail || (min_h > 0.0 && tallest_h > min_h);
        let ph = if self.vertical { total_h + vp[1] + vp[3] } else { tallest + hp[1] + hp[3] };
        // Grid：第 0 行 Auto = 各单元格期望高度（含边距）的最大值；第 1 行 ContentArea 未设 Content → 0
        let row0 = irow.max(ph + pm[1] + pm[3]).max(crow);
        let gh = (row0 + gp[1] + gp[3]).max(minh);
        let h = lr(gh + bt[1] + bt[3], s);
        // ——— 排版（相对坐标）———
        let (ox, oy) = (bt[0] + gp[0], bt[1] + gp[1]);
        self.icon_r = Rect::new(lr(ox + im[0], s), lr(oy + im[1], s), ib.0, ib.1);
        let (px, py) = (ox + icol + pm[0], oy + pm[1]);
        let mut rects: [Option<Rect>; 3] = [None; 3];
        if self.vertical {
            // InfoBarPanel::ArrangeOverride 竖排（InfoBarPanel.cpp:93-117）
            let mut yo = vp[1];
            let mut prev = false;
            for (k, (w, h, _, vm)) in kids.iter().enumerate() {
                if *w != 0.0 && *h != 0.0 {
                    yo += if prev { vm[1] } else { 0.0 };
                    rects[k] = Some(Rect::new(lr(px + vp[0] + vm[0], s), lr(py + yo, s), *w, *h));
                    yo += h + vm[3];
                    prev = true;
                }
            }
        } else {
            // 横排（InfoBarPanel.cpp:118-155）：最后一个子元素拿到剩余宽度
            let mut xo = hp[0];
            let mut prev = false;
            for (k, (w, h, hm, _)) in kids.iter().enumerate() {
                if *w != 0.0 && *h != 0.0 {
                    xo += if prev { hm[0] } else { 0.0 };
                    let aw = if k < count - 1 { *w } else { w.max(avail - xo) };
                    rects[k] = Some(Rect::new(lr(px + xo, s), lr(py + hp[1] + hm[1], s), aw, *h));
                    xo += w + hm[2];
                    prev = true;
                }
            }
        }
        self.title_r = rects[0].unwrap_or_default();
        self.msg_r = rects[1].unwrap_or_default();
        // ActionButton 的 ContentPresenter VerticalAlignment=Top；按钮自身保持期望尺寸（左对齐）
        self.action_r = rects[2].map(|r| Rect::new(r.x, r.y, aw, ah));
        // CloseButton：第 2 列，VerticalAlignment=Top（InfoBarCloseButtonStyle），Margin 5
        self.close_r = Rect::new(lr(ox + icol + star + cm[0], s), lr(oy + cm[1], s), cw, ch);
        (self.width, h)
    }
    /// 排版后放到绝对位置（同步 CloseButton 与 ActionButton 的位置）
    pub fn place(&mut self, r: Rect) {
        self.rect = r;
        self.close.rect = shift(self.close_r, r.x, r.y);
        self.action_rect = self.action_r.map(|a| shift(a, r.x, r.y));
    }
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if !self.open { return; }
        let s = cx.scale;
        let r = self.rect;
        let bt = lr_thick(cx.res.v_thick(self.val(cx, "ContentRoot", "BorderThickness")).unwrap_or([0.0; 4]), s);
        let corner = cx.res.v_corner(self.val(cx, "ContentRoot", "CornerRadius")).unwrap_or([0.0; 4]);
        let bg = cx.res.v_brush(self.val(cx, "ContentRoot", "Background"));
        let bb = cx.res.v_brush(self.val(cx, "ContentRoot", "BorderBrush"));
        // Border 默认 BackgroundSizing = InnerBorderEdge
        paint_border(cv, &BorderSpec { rect: r, thickness: bt, corner, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        // 无名 Grid 的 Background = {TemplateBinding Background}（Style Setter = Transparent，InfoBar.xaml:6、94）
        let gbg = cx.res.v_brush(ev(cx, setter(IB, "Background")));
        if let Some(b) = gbg.as_ref() { paint_border(cv, &BorderSpec { rect: r.deflate(bt), thickness: [0.0; 4], corner, background: Some(b), border: None, bg_outer: true }); }
        if self.icon_visible {
            let ifs = cx.res.v_num(self.val(cx, "StandardIcon", "FontSize")).unwrap_or(0.0);
            let ir = shift(self.icon_r, r.x, r.y);
            // 先 IconBackground（底圆，严重性颜色），再 StandardIcon（符号，反色）——模板中的先后顺序（InfoBar.xaml:108-109）
            for el in ["IconBackground", "StandardIcon"] {
                let g = first_char(cx.res.v_str(self.val(cx, el, "Text")));
                let c = cx.res.v_brush(self.val(cx, el, "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
                if let Some(g) = g { paint_glyph(cv, cx, g, ir.x, ir.y, ifs, c); }
            }
        }
        for (k, el) in [(0usize, "Title"), (1, "Message")] {
            let (p, pr) = if k == 0 { (&self.title_p, self.title_r) } else { (&self.msg_p, self.msg_r) };
            if p.lines.is_empty() { continue; }
            let c = cx.res.v_brush(self.val(cx, el, "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
            let (asc, _, lh) = cx.fonts.line(p.fs, p.weight);
            for (i, l) in p.lines.iter().enumerate() { cx.fonts.draw(cv, l, r.x + pr.x, r.y + pr.y + asc + lh * i as f32, c, None); }
        }
        if self.closable { self.close.paint(cv, cx); }
    }
    /// 只画内容（图标、标题、消息、关闭按钮），不画 ContentRoot 的严重性底色与边框：给浮动通知用（底面由宿主画成弹出面）
    pub fn paint_content(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if !self.open { return; }
        let r = self.rect;
        if self.icon_visible {
            let ifs = cx.res.v_num(self.val(cx, "StandardIcon", "FontSize")).unwrap_or(0.0);
            let ir = shift(self.icon_r, r.x, r.y);
            for el in ["IconBackground", "StandardIcon"] {
                let g = first_char(cx.res.v_str(self.val(cx, el, "Text")));
                let c = cx.res.v_brush(self.val(cx, el, "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
                if let Some(g) = g { paint_glyph(cv, cx, g, ir.x, ir.y, ifs, c); }
            }
        }
        for (k, el) in [(0usize, "Title"), (1, "Message")] {
            let (p, pr) = if k == 0 { (&self.title_p, self.title_r) } else { (&self.msg_p, self.msg_r) };
            if p.lines.is_empty() { continue; }
            let c = cx.res.v_brush(self.val(cx, el, "Foreground")).and_then(|b| b.solid()).unwrap_or(0);
            let (asc, _, lh) = cx.fonts.line(p.fs, p.weight);
            for (i, l) in p.lines.iter().enumerate() { cx.fonts.draw(cv, l, r.x + pr.x, r.y + pr.y + asc + lh * i as f32, c, None); }
        }
        if self.closable { self.close.paint(cv, cx); }
    }
    /// ContentRoot 的圆角（= InfoBar.CornerRadius，样式 Setter ControlCornerRadius）
    pub fn corner(&self, cx: &Ctx) -> [f32; 4] { cx.res.v_corner(self.val(cx, "ContentRoot", "CornerRadius")).unwrap_or([0.0; 4]) }
    /// 命中测试：只有 CloseButton 可交互（InfoBar 自身 IsTabStop=False，InfoBar.xaml:4）
    pub fn hit(&self, x: f32, y: f32) -> bool { self.open && self.closable && self.close.rect.contains(x, y) }
    /// 返回 true 表示关闭按钮被点击：OnCloseButtonClick → IsOpen(false)（InfoBar.cpp:81-86）
    pub fn input(&mut self, e: &Input) -> bool {
        if !self.open || !self.closable { return false; }
        if self.close.input(e) { self.open = false; self.close.over = false; self.close.pressed = false; return true; }
        false
    }
}

impl InfoBar {
    pub fn vis(&self, v: &mut crate::vis::V, now: f64) {
        v.s(&self.title).s(&self.message).r(self.rect).b(self.open).b(self.closable).b(self.icon_visible).u(self.severity as u64);
        if self.open && self.closable { self.close.vis(v, now); }
    }
}
