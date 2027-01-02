//! ContentDialog —— controls/dev/CommonStyles/ContentDialog_themeresources.xaml（DefaultContentDialogStyle）。
//! 显示/隐藏动画取自模板 DialogShowingStates 的 VisualTransition（同文件 :18-58，相对样式起始行）：
//!   显示：LayoutRoot.Opacity 0→1（Linear，ControlFasterAnimationDuration）；ScaleTransform 1.05→1.0（ControlNormalAnimationDuration，ControlFastOutSlowInKeySpline）。
//!   隐藏：LayoutRoot.Opacity 1→0（Linear，ControlFasterAnimationDuration）；ScaleTransform 1.0→1.05（ControlFastAnimationDuration，同 KeySpline）；隐藏期间 IsHitTestVisible=False。
//!   BackgroundElement RenderTransformOrigin="0.5,0.5"。
use crate::anim::{bezier_ease, parse_duration};
use crate::canvas::Canvas;
use crate::controls::{weight_of, Button};
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;

const CD: &StyleDef = &tokens::STYLE_CONTENT_DIALOG;
fn ev(cx: &Ctx, e: Option<&'static str>) -> Val { match e { Some(e) => cx.res.eval(e, CD, &|_| None), None => Val::None } }
fn dur(cx: &Ctx, key: &str) -> f64 { match cx.res.get(key) { Some(R::Str(v)) => parse_duration(v).unwrap_or(0.0), _ => 0.0 } }
fn spline(cx: &Ctx, key: &str) -> [f32; 4] {
    let mut c = [0.0f32; 4];
    if let Some(R::Str(v)) = cx.res.get(key) { for (i, t) in v.split(',').take(4).enumerate() { c[i] = t.trim().parse().unwrap_or(0.0); } }
    c
}
fn thick(cx: &Ctx, key: &str) -> [f32; 4] { cx.res.get(key).and_then(|r| cx.res.v_thick(Val::R(r))).unwrap_or([0.0; 4]) }
fn is_cjk(c: char) -> bool { ('\u{2E80}'..='\u{9FFF}').contains(&c) || ('\u{F900}'..='\u{FAFF}').contains(&c) || ('\u{FF00}'..='\u{FFEF}').contains(&c) }
/// TextWrapping=Wrap：按空格分词贪心换行，CJK 字符之间可断。
fn wrap(cx: &Ctx, text: &str, fs: f32, fw: u16, max_w: f32, max_lines: usize) -> Vec<Shaped> {
    let mut toks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        // 换行符：强制换行（长文字对话框常按段落写）
        if ch == '\r' { continue; }
        if ch == '\n' { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } toks.push("\n".into()); continue; }
        if is_cjk(ch) { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } toks.push(ch.to_string()); continue; }
        cur.push(ch);
        if ch == ' ' { toks.push(std::mem::take(&mut cur)); }
    }
    if !cur.is_empty() { toks.push(cur); }
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for t in toks {
        if t == "\n" { lines.push(line.trim_end().to_string()); line.clear(); continue; }
        let cand = format!("{line}{t}");
        if !line.is_empty() && cx.fonts.shape(cand.trim_end(), fs, fw).width > max_w { lines.push(line.trim_end().to_string()); line = t.trim_start().to_string(); } else { line = cand; }
    }
    if !line.trim().is_empty() { lines.push(line.trim_end().to_string()); }
    lines.truncate(max_lines);
    lines.iter().map(|l| cx.fonts.shape(l, fs, fw)).collect()
}

/// 1=Primary 2=Secondary 3=Close；0=无（Esc）
/// ContentDialog 的 ThemeShadow 高度（ContentDialog_Partial.cpp:1176 baseElevation）
pub const SHADOW_Z: f32 = 128.0;
/// 内容很长时，对话框离窗口上下边至少这么远（LetRecovery 补丁 0009）
const EDGE: f32 = 24.0;
/// 内容高度变化后移到新居中位置的时长
const DLG_MOVE: f64 = 0.25;
pub struct Dialog {
    /// 显示后的上边缘与当时的窗口大小（内容高度变化时保持上边缘不动）
    pub anchor: Option<(f32, (f32, f32))>,
    /// 居中位置变了（内容变高 / 变矮）：从哪儿、什么时候开始平滑移过去；目标位置（LetRecovery 补丁 0003 第 19 项）
    move_from: Option<(f32, f64)>,
    target_y: f32,
    shadow: [crate::shadow::ShadowCache; 2],
    pub title: String, pub content: String, pub buttons: Vec<(Button, u8)>, pub default_btn: u8,
    t_show: f64, t_hide: Option<f64>, until: f64, focus: Option<usize>, capture: Option<usize>,
    pub panel: Rect, top_h: f32, title_lines: Vec<Shaped>, content_lines: Vec<Shaped>,
    /// 面板离屏层与其视觉指纹（弹出 / 关闭动画中面板内容不变，只做缩放与透明度合成）
    pc: Option<Canvas>, pc_key: Option<u64>,
    /// 自定义内容（ui.dialog_with）的期望尺寸（DIP）：有值时内容区按它留空间，不排 content 文字
    pub body: Option<(f32, f32)>,
    /// 自定义内容在面板里的位置（面板坐标，layout 算出；Content 的 ContentPresenter 区域）。内容可滚动时已减去滚动量
    pub body_rect: Rect,
    /// DialogSpace 第 0 行（ContentScrollViewer 的范围，面板坐标）：内容超出这一行的部分被裁掉，不盖住按钮区
    pub row: Rect,
    /// 自定义内容放不下时的滚动（内容区相当于包了一层 ScrollViewer；标题与按钮固定）：当前量、最大量、平滑滚动 (起, 止, 开始时刻)
    pub scroll: f32, pub scroll_max: f32, smooth: Option<(f32, f32, f64)>,
    /// 内容区的可见部分（面板坐标）；不滚动时与 body_rect 相同
    pub body_view: Rect,
    /// 内容区的滚动条（面板坐标；放在内容右侧的内边距里）
    pub sbar: crate::scroll::ScrollBar,
}
impl Dialog {
    pub fn new(cx: &Ctx, title: &str, content: &str, primary: &str, secondary: &str, close: &str, default_btn: u8) -> Dialog {         let mut buttons = Vec::new();
        for (t, id) in [(primary, 1u8), (secondary, 2), (close, 3)] {
            if t.is_empty() { continue; }
            // DefaultButtonStates：默认按钮用 AccentButtonStyle，其余用 PrimaryButtonStyle 等 Setter 的 DefaultButtonStyle
            buttons.push((if id == default_btn { Button::accent(t) } else { Button::new(t) }, id));
        }
        let focus = buttons.iter().position(|(_, id)| *id == default_btn).or(if buttons.is_empty() { None } else { Some(0) });
        let mut d = Dialog { anchor: None, move_from: None, target_y: 0.0, shadow: Default::default(), pc: None, pc_key: None, title: title.into(), content: content.into(), buttons, default_btn, t_show: cx.now, t_hide: None, until: 0.0, focus, capture: None,
            panel: Rect::default(), top_h: 0.0, title_lines: Vec::new(), content_lines: Vec::new(), body: None, body_rect: Rect::default(), row: Rect::default(),
            scroll: 0.0, scroll_max: 0.0, smooth: None, body_view: Rect::default(), sbar: crate::scroll::ScrollBar::new(true) };
        if let Some(i) = d.focus { d.buttons[i].0.focused = true; }
        d.until = cx.now + dur(cx, "ControlFasterAnimationDuration").max(dur(cx, "ControlNormalAnimationDuration"));
        d
    }
    /// 从这一刻开始播放弹出动画（LetRecovery 补丁 0005）：第一帧要排版、画面板和阴影，比后面的帧慢得多，画完之后再计时；
    /// 否则下一帧一算，淡入和缩放已经过去大半，看起来就是卡一下直接出现
    pub fn begin_show(&mut self, cx: &Ctx) {
        if self.t_hide.is_some() { return; }
        self.t_show = cx.now;
        self.until = cx.now + dur(cx, "ControlFasterAnimationDuration").max(dur(cx, "ControlNormalAnimationDuration"));
    }
    pub fn hide(&mut self, cx: &Ctx) {
        if self.t_hide.is_none() { self.t_hide = Some(cx.now); self.until = cx.now + dur(cx, "ControlFasterAnimationDuration").max(dur(cx, "ControlFastAnimationDuration")); }
    }
    pub fn hiding(&self) -> bool { self.t_hide.is_some() }
    pub fn done(&self, now: f64, anim: bool) -> bool { self.t_hide.is_some() && (!anim || now >= self.until) }
    pub fn animating(&self, now: f64) -> bool { now < self.until || self.smooth.is_some() || self.move_from.is_some() || self.buttons.iter().any(|(b, _)| b.animating(now)) }
    /// 平滑移到新居中位置途中的纵坐标（0.25 s，缓动 0,0,0,1）
    fn current_y(&self, now: f64, s: f32) -> f32 {
        match self.move_from {
            Some((from, t0)) => {
                let t = (((now - t0) / DLG_MOVE) as f32).clamp(0.0, 1.0);
                let e = crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], t);
                lr(from + (self.target_y - from) * e, s)
            }
            None => self.target_y,
        }
    }
    pub fn anim(&self, cx: &Ctx) -> (f32, f32) {
        let faster = dur(cx, "ControlFasterAnimationDuration") as f32;
        let ks = spline(cx, "ControlFastOutSlowInKeySpline");
        let f = |t: f32, d: f32| if d <= 0.0 { 1.0 } else { (t / d).clamp(0.0, 1.0) };
        if !cx.anim { return if self.t_hide.is_some() { (0.0, 1.05) } else { (1.0, 1.0) }; }
        match self.t_hide {
            None => { let t = (cx.now - self.t_show) as f32; (f(t, faster), 1.05 + (1.0 - 1.05) * bezier_ease(ks, f(t, dur(cx, "ControlNormalAnimationDuration") as f32))) }
            Some(t0) => { let t = (cx.now - t0) as f32; (1.0 - f(t, faster), 1.0 + (1.05 - 1.0) * bezier_ease(ks, f(t, dur(cx, "ControlFastAnimationDuration") as f32))) }
        }
    }
    pub fn layout(&mut self, cx: &Ctx, win: (f32, f32)) {
        let s = cx.scale;
        let bt = lr_thick(cx.res.v_thick(ev(cx, setter(CD, "BorderThickness"))).unwrap_or([0.0; 4]), s);
        let pad = thick(cx, "ContentDialogPadding");
        let tm = thick(cx, "ContentDialogTitleMargin");
        let sep = lr_thick(thick(cx, "ContentDialogSeparatorThickness"), s);
        let num = |a: &str| cx.res.v_num(ev(cx, attr(CD, "BackgroundElement", a))).unwrap_or(0.0);
        let (minw, maxw, minh, maxh) = (num("MinWidth"), num("MaxWidth"), num("MinHeight"), num("MaxHeight"));
        let tfs = cx.res.v_num(ev(cx, attr(CD, "Title", "FontSize"))).unwrap_or(0.0);
        let tfw = weight_of(cx.res.v_str(ev(cx, attr(CD, "Title", "FontWeight"))));
        let cfs = cx.res.v_num(ev(cx, attr(CD, "Content", "FontSize"))).unwrap_or(0.0);
        let natural = cx.fonts.shape(&self.title, tfs, tfw).width.max(cx.fonts.shape(&self.content, cfs, 400).width).max(self.body.map(|b| b.0).unwrap_or(0.0));
        // 按钮平分一行（两个和一个时分两份，三个时分三份），所以按最宽的那个算，不然长短差得多时长的会被截断（LetRecovery 补丁 0009）。
        // WinUI 是各按钮期望宽之和（Grid.cpp:792-803 GetDesiredInnerSize）
        let spacing = cx.res.num("ContentDialogButtonSpacing").unwrap_or(0.0);
        let n = self.buttons.len();
        let gaps = match n { 3 => 2.0 * spacing, 0 => 0.0, _ => spacing };
        let widest = self.buttons.iter_mut().map(|(b, _)| b.measure(cx).0).fold(0.0, f32::max);
        let cmd_w = widest * if n == 3 { 3.0 } else { 2.0 } + gaps;
        let natural = natural.max(cmd_w);
        let chrome_w = bt[0] + bt[2] + pad[0] + pad[2];
        let w = lr_ceil((lr_ceil(natural, s) + chrome_w).clamp(minw, maxw), s);
        let avail = w - chrome_w;
        self.title_lines = wrap(cx, &self.title, tfs, tfw, avail, 2); // Title 模板 ContentPresenter MaxLines="2"
        self.content_lines = wrap(cx, &self.content, cfs, 400, avail, usize::MAX);
        let (_, _, tlh) = cx.fonts.line(tfs, tfw);
        let (_, _, clh) = cx.fonts.line(cfs, 400);
        let th = self.title_lines.len() as f32 * lr_ceil(tlh, s);
        let ch = match self.body { Some((_, bh)) => bh, None => self.content_lines.len() as f32 * lr_ceil(clh, s) };
        let y0 = bt[1] + pad[1] + th + if th > 0.0 { tm[3] } else { 0.0 };
        let top = pad[1] + th + if th > 0.0 { tm[3] } else { 0.0 } + ch + pad[3] + sep[1] + sep[3];
        let mut bh: f32 = 0.0;
        for (b, _) in self.buttons.iter_mut() { bh = bh.max(b.measure(cx).1); }
        let cmd = if self.buttons.is_empty() { 0.0 } else { pad[1] + bh + pad[3] };
        // 高度不超过 MaxHeight，也不超过窗口（BackgroundElement 在铺满窗口的 LayoutRoot 里居中，可用高度就是窗口高度）。
        // WinUI 里长内容会顶满整个窗口，连自绘的标题栏一起盖住；这里上下留边，很矮的窗口除外（LetRecovery 补丁 0009）；
        // 可用高度不够时 DialogSpace 的 * 行收缩，按钮行照常显示
        // 向上取整：四舍五入可能比内容矮一点点，内容区就会多出一根几乎滚不动的滚动条（LetRecovery 补丁 0008）
        let h = lr_ceil((bt[1] + top + cmd + bt[3]).clamp(minh, maxh), s).min((win.1 - 2.0 * EDGE).max(win.1.min(320.0)).max(1.0));
        self.top_h = h - bt[1] - bt[3] - cmd; // DialogSpace 第 0 行为 *，多余高度归内容区
        self.row = Rect::new(bt[0], bt[1], w - bt[0] - bt[2], self.top_h.max(0.0));
        // 自定义内容放不下：内容区可见高度 = 第 0 行里标题以下剩的高度，其余靠滚动（标题固定）。模板的 ContentScrollViewer 本身不滚动
        // （VerticalScrollBarVisibility="Disabled"，ContentDialog_themeresources.xaml:232），长内容的标准写法是在 Content 里放 ScrollViewer——
        // 这里等于替应用包了这一层（LetRecovery 补丁）。纯文字内容（ui.dialog）不滚动，超出部分裁掉
        let view_h = (self.top_h - (y0 - bt[1]) - pad[3] - sep[1] - sep[3]).max(0.0);
        self.scroll_max = if ch - view_h < 1.0 { 0.0 } else { ch - view_h };
        if self.scroll_max <= 0.0 { self.scroll = 0.0; self.smooth = None; } else { self.scroll = self.scroll.clamp(0.0, self.scroll_max); }
        self.body_rect = Rect::new(bt[0] + pad[0], y0 - self.scroll, avail, ch);
        self.body_view = if self.scroll_max > 0.0 { Rect::new(bt[0] + pad[0], y0, avail, view_h) } else { self.body_rect };
        let bar = cx.res.num("ScrollBarSize").unwrap_or(12.0);
        self.sbar.visible = self.scroll_max > 0.0;
        self.sbar.viewport = view_h; self.sbar.extent = ch; self.sbar.offset = self.scroll;
        self.sbar.rect = Rect::new(self.body_view.right() + ((pad[2] - bar) * 0.5).max(0.0), y0, bar, view_h);
        // 总是上下左右居中（与 WinUI ContentDialog 相同；LetRecovery 补丁 0003 第 19 项）。内容变高 / 变矮后在 0.25 秒内平滑移到新的居中位置，
        // 面板画布按面板坐标画，移动只改合成位置（Root 不重画对话框、不重画页面）；窗口大小变了直接居中
        let centered = lr((win.1 - h) * 0.5, s).max(0.0);
        let y = match self.anchor {
            Some((_, w0)) if w0 == win => {
                if (centered - self.target_y).abs() > 0.5 {
                    self.move_from = Some((self.panel.y, cx.now));
                    self.target_y = centered;
                }
                if let Some((_, t0)) = self.move_from { if cx.now - t0 >= DLG_MOVE { self.move_from = None; } }
                self.current_y(cx.now, s)
            }
            _ => { self.move_from = None; self.target_y = centered; centered }
        };
        self.anchor = Some((centered, win));
        self.panel = Rect::new(lr((win.0 - w) * 0.5, s), y, w, h);
        // CommandSpace 列：Primary(*) FirstSpacer SecondaryColumn SecondSpacer(ButtonSpacing) Close(*)；ButtonsVisibilityStates 决定列宽与按钮所在列
        let (cy, cw) = (bt[1] + self.top_h + pad[1], w - chrome_w);
        let cols: Vec<usize> = match n { 3 => vec![0, 2, 4], 2 => vec![0, 4], _ => vec![4] };
        let stars = if n == 3 { 3.0 } else { 2.0 };
        let colw = (cw - gaps) / stars;
        for (k, (b, _)) in self.buttons.iter_mut().enumerate() {
            let slot = match cols[k] { 0 => 0.0, 2 => colw + spacing, _ => cw - colw };
            b.rect = Rect::new(lr(bt[0] + pad[0] + slot, s), lr(cy, s), lr(colw, s), bh);
        }
    }
    pub fn paint_panel(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let (w, h) = (self.panel.w, self.panel.h);
        let bt = lr_thick(cx.res.v_thick(ev(cx, setter(CD, "BorderThickness"))).unwrap_or([0.0; 4]), s);
        let cr = cx.res.v_corner(ev(cx, setter(CD, "CornerRadius"))).unwrap_or([0.0; 4]);
        let bg = cx.res.v_brush(ev(cx, setter(CD, "Background")));
        let bb = cx.res.v_brush(ev(cx, setter(CD, "BorderBrush")));
        paint_border(cv, &BorderSpec { rect: Rect::new(0.0, 0.0, w, h), thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        // 内容区 Grid：ContentDialogTopOverlay 背景 + 底部分隔线（ContentDialogSeparatorThickness / SeparatorBorderBrush）；
        // 上角按外框内半径（geometry.cpp CalculateRoundedCornersRectangle：max(0, r − 半边框)）收进圆角
        let ir = |r: f32| (r - bt[1] * 0.5).max(0.0);
        let top = cx.res.brush("ContentDialogTopOverlay");
        let sepb = cx.res.brush("ContentDialogSeparatorBorderBrush");
        let sep = lr_thick(thick(cx, "ContentDialogSeparatorThickness"), s);
        paint_border(cv, &BorderSpec { rect: Rect::new(bt[0], bt[1], w - bt[0] - bt[2], self.top_h), thickness: sep, corner: [ir(cr[0]), ir(cr[1]), 0.0, 0.0], background: top.as_ref(), border: sepb.as_ref(), bg_outer: true });
        let pad = thick(cx, "ContentDialogPadding");
        let tm = thick(cx, "ContentDialogTitleMargin");
        let fg = cx.res.v_brush(ev(cx, setter(CD, "Foreground"))).and_then(|b| b.solid()).unwrap_or(0);
        let tfs = cx.res.v_num(ev(cx, attr(CD, "Title", "FontSize"))).unwrap_or(0.0);
        let tfw = weight_of(cx.res.v_str(ev(cx, attr(CD, "Title", "FontWeight"))));
        let cfs = cx.res.v_num(ev(cx, attr(CD, "Content", "FontSize"))).unwrap_or(0.0);
        let (ta, _, tlh) = cx.fonts.line(tfs, tfw);
        let (ca, _, clh) = cx.fonts.line(cfs, 400);
        let x = bt[0] + pad[0];
        let mut y = bt[1] + pad[1];
        for l in &self.title_lines { cx.fonts.draw(cv, l, x, lr(y, s) + ta, fg, None); y += lr_ceil(tlh, s); }
        if !self.title_lines.is_empty() { y += tm[3]; }
        // 纯文字内容放不下时：按滚动量上移，裁到内容区（与 dialog_with 的自定义内容相同）
        let clip = if self.scroll_max > 0.0 { Some(self.body_view) } else { None };
        y -= self.scroll;
        for l in &self.content_lines {
            let lh = lr_ceil(clh, s);
            if clip.map(|c| y + lh >= c.y && y <= c.bottom()).unwrap_or(true) { cx.fonts.draw(cv, l, x, lr(y, s) + ca, fg, clip); }
            y += lh;
        }
        for (b, _) in self.buttons.iter_mut() { b.paint(cv, cx); }
    }
    pub fn paint(&mut self, cv: &mut Canvas, cx: &Ctx, win: (f32, f32)) {
        let s = cx.scale;
        let (op, sc) = self.anim(cx);
        if op <= 0.0 { return; }
        let smoke = cx.res.v_brush(ev(cx, attr(CD, "SmokeLayerBackground", "Fill"))).and_then(|b| b.solid()).unwrap_or(0);
        let a = (((smoke >> 24) as f32) * op).round() as u32;
        cv.fill_rect(Rect::new(0.0, 0.0, win.0, win.1), (a << 24) | (smoke & 0x00FF_FFFF));
        let (pw, ph) = ((self.panel.w * s).round() as u32, (self.panel.h * s).round() as u32);
        let key = {
            let mut v = crate::vis::V::default();
            for (b, _) in &self.buttons { b.vis(&mut v, cx.now); }
            v.f(self.panel.w).f(self.panel.h).f(s).u(cx.res.theme as u64).s(&self.title).s(&self.content);
            v.key()
        };
        let fits = self.pc.as_ref().map(|c| c.pm.width() == pw && c.pm.height() == ph && c.scale == s).unwrap_or(false);
        if !(fits && self.pc_key == Some(key)) {
            let mut pc = match self.pc.take() { Some(mut c) if fits => { c.clear(0); c } _ => Canvas::new(pw, ph, s) };
            self.paint_panel(&mut pc, cx);
            self.pc = Some(pc);
            self.pc_key = Some(key);
        }
        // ThemeShadow：ContentDialog_Partial.cpp:1173-1180 对 BackgroundElement 调用 ApplyElevationEffect(depth 0, baseElevation 128) → Translation.Z 128，
        // 随面板一起缩放、淡入淡出（圆角 OverlayCornerRadius）
        let corner = cx.res.get("OverlayCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).unwrap_or([0.0; 4])[0];
        crate::shadow::paint_scaled(cv, self.panel, corner, SHADOW_Z, cx.res.theme, op, sc, &mut self.shadow);
        if let Some(pc) = self.pc.as_ref() { cv.composite(pc, self.panel.x * s, self.panel.y * s, sc, op); }
    }
    fn local(&self, e: &Input) -> Input {
        let (dx, dy) = (self.panel.x, self.panel.y);
        match *e { Input::Move(x, y) => Input::Move(x - dx, y - dy), Input::Down(x, y, n) => Input::Down(x - dx, y - dy, n), Input::Up(x, y) => Input::Up(x - dx, y - dy), ref o => o.clone() }
    }
    /// 显示中改标题、内容与按钮文字（ContentDialog 打开后改 Title / Content / *ButtonText / DefaultButton）。
    /// 按钮文字或默认按钮变了才重建按钮（保留各自的可用状态）；标题变了（换了一步）内容滚回顶部
    pub fn update(&mut self, title: &str, content: &str, primary: &str, secondary: &str, close: &str, default_btn: u8) {
        if self.title != title { self.title = title.into(); self.scroll = 0.0; self.smooth = None; }
        if self.content != content { self.content = content.into(); }
        let want: Vec<(&str, u8)> = [(primary, 1u8), (secondary, 2), (close, 3)].into_iter().filter(|(t, _)| !t.is_empty()).collect();
        let same = self.default_btn == default_btn && want.len() == self.buttons.len() && want.iter().zip(&self.buttons).all(|((t, id), (b, bid))| b.text == *t && bid == id);
        if same { return; }
        let had_focus = self.focus.is_some();
        let mut buttons = Vec::new();
        for (t, id) in want {
            let mut b = if id == default_btn { Button::accent(t) } else { Button::new(t) };
            if let Some((old, _)) = self.buttons.iter().find(|(_, oid)| *oid == id) { b.enabled = old.enabled; }
            buttons.push((b, id));
        }
        self.buttons = buttons; self.default_btn = default_btn; self.capture = None; self.focus = None;
        if had_focus { let i = self.buttons.iter().position(|(_, id)| *id == default_btn).or(if self.buttons.is_empty() { None } else { Some(0) }); self.set_focus(i, false); }
    }
    /// 滚到指定位置（滚动条拖动 / 点击，立即生效）
    pub fn scroll_to(&mut self, to: f32) { self.smooth = None; self.scroll = to.clamp(0.0, self.scroll_max); }
    /// 平滑滚动 dy（滚轮；与页面相同：0.25 s，缓动 0,0,0,1）
    pub fn scroll_by(&mut self, dy: f32, now: f64) { let base = self.smooth.map(|s| s.1).unwrap_or(self.scroll); self.scroll_smooth(base + dy, now); }
    fn scroll_smooth(&mut self, to: f32, now: f64) {
        let to = to.clamp(0.0, self.scroll_max);
        if (to - self.scroll).abs() < 0.01 { self.smooth = None; return; }
        self.smooth = Some((self.scroll, to, now));
    }
    /// 推进平滑滚动（每帧排版前调用）
    pub fn step_scroll(&mut self, now: f64) {
        if let Some((from, to, t0)) = self.smooth {
            let p = (((now - t0) / 0.25) as f32).clamp(0.0, 1.0);
            self.scroll = from + (to - from) * bezier_ease([0.0, 0.0, 0.0, 1.0], p);
            if p >= 1.0 { self.smooth = None; }
        }
    }
    /// 把内容里的矩形（面板坐标，按当前滚动量排列）滚进可见区，上下各留 12
    pub fn reveal(&mut self, r: Rect, now: f64) {
        if self.scroll_max <= 0.0 { return; }
        let (v, m) = (self.body_view, 12.0);
        let to = if r.y - m < v.y { self.scroll - (v.y - (r.y - m)) } else if r.bottom() + m > v.bottom() { self.scroll + (r.bottom() + m - v.bottom()) } else { return };
        self.scroll_smooth(to, now);
    }
    /// 自定义内容可用的最大宽度（BackgroundElement MaxWidth − 边框 − ContentDialogPadding）：内容按它测量
    pub fn max_content_w(&self, cx: &Ctx) -> f32 {
        let s = cx.scale;
        let bt = lr_thick(cx.res.v_thick(ev(cx, setter(CD, "BorderThickness"))).unwrap_or([0.0; 4]), s);
        let pad = thick(cx, "ContentDialogPadding");
        let maxw = cx.res.v_num(ev(cx, attr(CD, "BackgroundElement", "MaxWidth"))).unwrap_or(0.0);
        (maxw - bt[0] - bt[2] - pad[0] - pad[2]).max(0.0)
    }
    /// 底部按钮的焦点（下标；None = 焦点不在按钮上）
    pub fn btn_focus(&self) -> Option<usize> { self.focus }
    pub fn set_btn_focus(&mut self, i: Option<usize>, kbd: bool) { self.set_focus(i, kbd) }
    /// 按钮是否可用（1=Primary 2=Secondary 3=Close；没有这个按钮返回 None）
    pub fn btn_enabled(&self, code: u8) -> Option<bool> { self.buttons.iter().find(|(_, id)| *id == code).map(|(b, _)| b.enabled) }
    /// 设置三个按钮是否可用（IsPrimaryButtonEnabled / IsSecondaryButtonEnabled；Close 为本库扩展）。禁用的按钮丢掉悬停 / 按下 / 焦点
    pub fn set_btn_enabled(&mut self, en: [bool; 3]) {
        let mut lost = false;
        for (k, (b, id)) in self.buttons.iter_mut().enumerate() {
            let e = en[(*id as usize).saturating_sub(1).min(2)];
            if b.enabled != e { b.enabled = e; if !e { b.over = false; b.pressed = false; if self.focus == Some(k) { lost = true; } if self.capture == Some(k) { self.capture = None; } } }
        }
        if lost { self.set_focus(None, false); }
    }
    fn set_focus(&mut self, i: Option<usize>, kbd: bool) {
        for (k, (b, _)) in self.buttons.iter_mut().enumerate() { b.focused = Some(k) == i; b.kbd = kbd && Some(k) == i; }
        self.focus = i;
    }
    /// 返回被触发的按钮（1/2/3），Esc 返回 0。
    pub fn input(&mut self, e: &Input) -> Option<u8> {
        if self.t_hide.is_some() { return None; }
        let le = self.local(e);
        match le {
            Input::Move(..) | Input::Leave => { for (b, _) in self.buttons.iter_mut() { b.input(&le); } None }
            Input::Down(x, y, _) => {
                let hit = self.buttons.iter().position(|(b, _)| b.enabled && b.rect.contains(x, y));
                if let Some(i) = hit { self.capture = Some(i); self.set_focus(Some(i), false); self.buttons[i].0.input(&le); }
                None
            }
            Input::Up(x, y) => {
                let mut r = None;
                if let Some(i) = self.capture.take() { if self.buttons[i].0.input(&le) { r = Some(self.buttons[i].1); } }
                let mv = Input::Move(x, y);
                for (b, _) in self.buttons.iter_mut() { b.input(&mv); }
                r
            }
            Input::Key { vk: 0x09, down: true, shift, .. } => {
                let n = self.buttons.len();
                if n > 0 { let i = match self.focus { None => 0, Some(i) => if shift { (i + n - 1) % n } else { (i + 1) % n } }; self.set_focus(Some(i), true); }
                None
            }
            Input::Key { vk: 0x1B, down: true, .. } => Some(0),
            Input::Key { vk: 0x0D, down: true, .. } if self.focus.is_none() && self.default_btn < 3 => Some(self.default_btn),
            Input::Key { .. } => { if let Some(i) = self.focus { if self.buttons[i].0.input(&le) { return Some(self.buttons[i].1); } } None }
            _ => None,
        }
    }
}

impl Dialog {
    pub fn vis(&self, v: &mut crate::vis::V, now: f64) {
        for (b, _) in &self.buttons { b.vis(v, now); }
        v.anim(self.animating(now), now).t(self.t_show).t(self.t_hide.unwrap_or(-1.0));
    }
}

#[cfg(test)]
mod tests {
    use crate::app::headless::Headless;
    use crate::app::{App, Ui};
    use crate::res::Theme;

    /// 两个按钮长短差得多、内容又很窄：对话框按长的那个定宽，文字不截断
    #[test]
    fn uneven_buttons_fit() {
        let long = "一个很长很长很长很长的按钮";
        let app = App::new("t").page("t", '\0', move |ui: &mut Ui, open: &mut bool| { let _ = ui.dialog(open, "标题", "内容", long, "", "好"); });
        let (cfg, build) = app.into_parts(true);
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(1.0);
        let mut need = 0.0;
        h.with_ctx(|_, cx| need = cx.fonts.shape(long, 14.0, 400).width + 24.0);
        let buttons = h.root.dialog_buttons();
        assert_eq!(buttons.len(), 2);
        assert!(buttons.iter().all(|(_, r, ..)| r.w + 0.5 >= need), "{need}");
    }

    /// 内容比窗口还长：上下留边，按钮照常看得到；很矮的窗口能用多少用多少
    #[test]
    fn a_long_dialog_keeps_clear_of_the_edges() {
        let text = "很长的一段文字。\n".repeat(200);
        for (height, least) in [(600.0, super::EDGE), (300.0, 0.0)] {
            let text = text.clone();
            let app = App::new("t").page("t", '\0', move |ui: &mut Ui, open: &mut bool| { let _ = ui.dialog(open, "标题", &text, "好", "", ""); });
            let (cfg, build) = app.into_parts(true);
            let mut h = Headless::new(cfg, build, 900.0, height, 1.0, Theme::Light, crate::text::Fonts::load(None));
            h.settle(1.0);
            let buttons = h.root.dialog_buttons();
            assert!(!buttons.is_empty());
            let bottom = buttons.iter().map(|(_, r, ..)| r.y + r.h).fold(0.0, f32::max);
            assert!(bottom <= height - least - 20.0, "{height}: {bottom}");
        }
    }
}
