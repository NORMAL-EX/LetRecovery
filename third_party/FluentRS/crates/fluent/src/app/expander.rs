//! 折叠卡片：`ui.expander(&mut open, "标题", |ui| { ... })`。
//!
//! 绘制、尺寸与动画数值来自 crate::expander（WinUI Expander：Expander.xaml 的 DefaultExpanderStyle、
//! Expander_themeresources.xaml 的 ExpanderHeaderDownStyle）。链式加了 `.description()` / `.icon()` 时，
//! 头部换成 Community Toolkit SettingsExpander 的样式（SettingsCard 头：图标 + 标题 + 说明，Win11 设置里的折叠卡片），
//! 内容区按 SettingsExpanderItemPadding 缩进，与头部文字对齐。
//!
//! 性能（设计时定下的）：
//! - 折叠时不运行内容闭包：内容不构建、不排版、不绘制；
//! - 排版只在展开开始（内容出现）和折叠结束（内容消失）各变一次，与模板 Visibility 关键帧的时机相同
//!   （ExpandDown 在 0 s 显示，Expander.xaml:68-70；CollapseUp 在 0.167 s 折叠，:81-83）；动画中不重排，下面的控件不动；
//! - 动画期间内容区（背景 + 子控件）画进控件自带的合成层（Control::child_layer），每帧只改贴图偏移（TranslateY）
//!   与裁剪（ExpanderContentClip）；页面不重画，内容在动画中变了才重画这一层；动画结束后释放层画布；
//! - 头部状态变了只重画头部（damage 只报头部），箭头动画也只重画头部。
use super::core::{Cont, Lp};
use super::ui::{Resp, Ui};
use crate::canvas::Canvas;
use crate::card::SettingsCard;
use crate::expander::{Expander, SE_HEADER_CARD_LOCAL};
use crate::ext::{CompLayer, Control};
use crate::geom::Rect;
use crate::res::R;
use crate::ui::{Ctx, Host, Input};
use crate::vis::V;

pub struct ExpanderW {
    pub e: Expander,
    /// SettingsExpander 样式的头部卡片（设了说明或图标时）
    pub card: Option<SettingsCard>,
    layers: Vec<CompLayer>,
    /// 内容节点存在（展开，或折叠动画还没结束）：构建时设置，排版据此留出内容区
    pub content_on: bool,
    /// 内容正在滑动：每帧开头（pre_frame）更新；期间子节点画在合成层里
    anim_on: bool,
    /// 头部高度、头部边框、箭头列宽（构建时算好）；内容区（页面坐标，排版后）
    hh: f32, hbt: [f32; 4], chev_w: f32, area: Rect,
    /// 上次画进页面时的 (动画中, 内容在, 矩形)：没变时只重画头部；头部其余状态也没变（只有箭头动画）时只重画箭头区
    last: Option<(bool, bool, Rect)>, last_head: u64,
    changed: bool,
    /// 头部右侧的开关（SettingsExpander 的 Content，`.header_toggle()`）：放在头部卡片的内容列（SettingsCard 第 2 列，右对齐、竖直居中），
    /// 用 Community Toolkit 的紧凑写法（RightAlignedCompactToggleSwitchStyle：开 / 关文字在左、开关贴右，SettingsCard.xaml:144、:483-）
    pub head_toggle: Option<crate::toggle::ToggleSwitch>,
    /// 头部开关被用户切换了：下一次构建写回应用的值
    head_toggled: bool,
    /// 键盘焦点在控件里的哪一处：0 = 头部（展开 / 折叠），1 = 头部开关（Tab 在两处之间换，见 tab_inner）
    inner: u8,
    /// 控件有焦点（头部或开关）与是否键盘焦点
    has_focus: bool, focus_kbd: bool,
    /// 上次量头部卡片时用的宽度：头部卡片放了内容（开关）时，宽度决定卡片是不是换行布局（内容放到第二行），高度跟着变
    prepared_w: f32,
}

impl ExpanderW {
    pub fn new(header: &str, expanded: bool) -> ExpanderW {
        ExpanderW { e: Expander::new(header, "", 0.0, expanded), card: None, layers: vec![CompLayer::new()], content_on: expanded, anim_on: false,
            hh: 0.0, hbt: [0.0; 4], chev_w: 0.0, area: Rect::default(), last: None, last_head: 0, changed: false, head_toggle: None, head_toggled: false, inner: 0, has_focus: false, focus_kbd: false, prepared_w: 0.0 }
    }
    fn header_rect(&self) -> Rect { let r = self.e.rect; Rect::new(r.x, r.y, r.w, self.hh) }
    /// 头部除箭头动画外的外观（悬停、按下、焦点、展开、文字、卡片）
    fn head_key(&self, now: f64) -> u64 {
        let e = &self.e;
        let mut v = V::default();
        v.s(&e.header).r(e.rect).b(e.expanded).b(e.enabled).b(e.over).b(e.pressed).b(e.focused).b(e.kbd).f(self.hh);
        if let Some(c) = &self.card { c.vis(&mut v, now); }
        if let Some(t) = &self.head_toggle { t.vis(&mut v, now); }
        v.key()
    }
    /// 标题（WinUI 样式时画在头部；SettingsExpander 样式时在头部卡片里）
    fn set_header(&mut self, t: &str) {
        match self.card.as_mut() {
            Some(c) => { if c.header != t { c.header = t.into(); } }
            None => { if self.e.header != t { self.e.header = t.into(); } }
        }
    }
    /// 换成 SettingsExpander 样式并设置说明 / 图标（None = 不改）
    fn set_card(&mut self, desc: Option<String>, icon: Option<char>) {
        if self.card.is_none() {
            let mut c = SettingsCard::new(&self.e.header, "", None, 0.0);
            c.local = SE_HEADER_CARD_LOCAL;
            self.card = Some(c);
            self.e.header.clear();
            self.e.use_settings_style();
        }
        if let Some(c) = self.card.as_mut() {
            if let Some(d) = desc { if c.description != d { c.description = d; } }
            if let Some(i) = icon { if c.icon != Some(i) { c.icon = Some(i); } }
        }
    }
    /// 构建时：排头部文字、量头部卡片，定头部高度（宽度用上次排版的结果）
    fn prepare(&mut self, cx: &Ctx) {
        self.hbt = self.e.header_border(cx);
        self.chev_w = self.e.chevron_col_w(cx);
        self.e.shape(cx);
        // 还没排过版（宽度未知）时按宽卡片量（内容在右侧，不换行）；排版后宽度不同由 pre_frame 再要一次构建重新量
        let w_eff = if self.e.width > 0.0 { self.e.width } else { 10000.0 };
        self.prepared_w = w_eff;
        let cw = (w_eff - self.hbt[0] - self.hbt[2] - self.chev_w).max(0.0);
        // 头部开关：量好尺寸交给头部卡片的内容列
        let tsz = self.head_toggle.as_mut().map(|t| t.measure(cx));
        self.e.hdr_h = match self.card.as_mut() {
            Some(c) => {
                c.width = cw;
                c.child = tsz.map(|_| 0); c.child_size = tsz;
                let (_, h) = c.measure(cx);
                Some(h + self.hbt[1] + self.hbt[3])
            }
            None => None,
        };
        self.hh = self.e.header_h(cx);
    }
    fn content_pad(&self, cx: &Ctx) -> [f32; 4] {
        if self.card.is_some() { if let Some(R::Thick(t)) = cx.res.get("SettingsExpanderItemPadding") { return t; } }
        self.e.content_padding(cx)
    }
}

impl ExpanderW {
    /// 焦点画在哪一处：头部（展开 / 折叠）或头部开关
    fn apply_focus(&mut self) {
        let (f, k, i) = (self.has_focus, self.focus_kbd, self.inner);
        self.e.focused = f && (i == 0 || self.head_toggle.is_none()); self.e.kbd = k;
        if let Some(t) = self.head_toggle.as_mut() { let on = f && i == 1; if t.focused != on { t.focused = on; if !on { t.pressed = false; } } t.kbd = k; }
    }
}
impl Control for ExpanderW {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { (0.0, 0.0) }
    fn rect(&self) -> Rect { self.e.rect }
    fn set_rect(&mut self, r: Rect) {
        self.e.rect = r;
        self.e.width = r.w;
        self.area = Rect::new(r.x, r.y + self.hh, r.w, (r.h - self.hh).max(0.0));
        if self.content_on { self.e.cnt_h = Some(self.area.h); }
        let (hbt, cw, hh) = (self.hbt, (r.w - self.hbt[0] - self.hbt[2] - self.chev_w).max(0.0), self.hh);
        if let Some(c) = self.card.as_mut() {
            c.width = cw;
            let ch = (hh - hbt[1] - hbt[3]).max(0.0);
            // 头部卡片放在 ToggleButtonGrid 边框内的第 0 列，竖直居中（第 1 列为箭头区）
            c.rect = Rect::new(r.x + hbt[0], r.y + hbt[1], cw, ch);
        }
    }
    fn inset(&self, cx: &Ctx) -> [f32; 4] {
        let hh = self.e.header_h(cx);
        if !self.content_on { return [0.0, hh, 0.0, 0.0]; }
        let bt = self.e.content_border(cx);
        let p = self.content_pad(cx);
        [bt[0] + p[0], hh + bt[1] + p[1], bt[2] + p[2], bt[3] + p[3]]
    }
    fn min_h(&self, cx: &Ctx) -> f32 {
        // ExpanderContent.MinHeight = TemplateBinding MinHeight（ExpanderMinHeight / SettingsCardMinHeight）
        let hh = self.e.header_h(cx);
        if self.content_on { hh + self.e.content_h_min(cx) } else { hh }
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.e.paint_header(cv, cx);
        if let Some(c) = self.card.as_mut() { c.paint(cv, cx); }
        if let (Some(t), Some(c)) = (self.head_toggle.as_mut(), self.card.as_ref()) { t.rect = c.child_rect(cx); t.paint(cv, cx); }
        self.e.paint_chevron(cv, cx);
        // 内容区底：动画期间画在合成层里（paint_layer_bg）
        if self.content_on && !self.anim_on { let a = self.area; self.e.paint_content_bg(cv, cx, a); }
        self.last = Some((self.anim_on, self.content_on, self.e.rect));
        self.last_head = self.head_key(cx.now);
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        let e = &self.e;
        v.s(&e.header).r(e.rect).b(e.expanded).b(e.enabled).b(e.over).b(e.pressed).b(e.focused).b(e.kbd).f(self.hh).b(self.anim_on).b(self.content_on);
        if let Some(c) = &self.card { c.vis(v, cx.now); }
        if let Some(t) = &self.head_toggle { t.vis(v, cx.now); }
        if e.icon_animating(cx.now) { v.anim(true, cx.now); }
    }
    /// 内容区没变（同一种绘制方式、同一矩形）时只重画头部：悬停、按下、焦点都只影响头部；只有箭头动画在变时只重画箭头区
    fn damage(&self, cx: &Ctx) -> Option<Vec<Rect>> {
        if self.last != Some((self.anim_on, self.content_on, self.e.rect)) { return None; }
        if self.head_key(cx.now) == self.last_head { return Some(vec![crate::vis::inflate(self.e.chevron_rect(cx), 1.0)]); }
        Some(vec![crate::vis::inflate(self.header_rect(), 4.0)])
    }
    fn animating(&self, now: f64) -> bool { self.e.animating(now) || self.card.as_ref().map(|c| c.animating(now)).unwrap_or(false) || self.head_toggle.as_ref().map(|t| t.animating(now)).unwrap_or(false) }
    fn input(&mut self, ev: &Input, cx: &Ctx, _host: &Host) -> bool {
        // 头部开关：按下 / 抬起落在开关上（或开关正被按住 / 拖动）时只交给开关，不切换展开；移动 / 离开两边都收
        if let (Some(t), Some(c)) = (self.head_toggle.as_mut(), self.card.as_ref()) {
            t.rect = c.child_rect(cx);
            let inside = match *ev { Input::Move(x, y) | Input::Down(x, y, _) | Input::Up(x, y) => t.rect.contains(x, y), _ => false };
            match ev {
                Input::Down(..) | Input::Up(..) if inside || t.pressed => {
                    // 点开关：键盘焦点的位置也跟到开关上（之后按空格切换开关）
                    if matches!(ev, Input::Down(..)) && self.inner != 1 { self.inner = 1; }
                    if t.input(ev, cx) { self.head_toggled = true; }
                    self.e.pressed = false;
                    self.apply_focus();
                    return false;
                }
                Input::Move(..) | Input::Leave => { t.input(ev, cx); }
                // 焦点在开关上：按键只交给开关（空格切换），不展开 / 折叠
                Input::Key { .. } if self.inner == 1 => { if t.input(ev, cx) { self.head_toggled = true; } return false; }
                _ => {}
            }
            if matches!(ev, Input::Down(..)) && self.inner != 0 { self.inner = 0; self.apply_focus(); }
        }
        let c = self.e.input(ev, cx); if c { self.changed = true; } c
    }
    fn tab_inner(&mut self, fwd: bool, entering: bool) -> bool {
        if self.head_toggle.is_none() { return false; }
        let next = if entering { Some(if fwd { 0 } else { 1 }) } else if fwd && self.inner == 0 { Some(1) } else if !fwd && self.inner == 1 { Some(0) } else { None };
        match next {
            // 用 Tab 换停靠点就是键盘焦点（显示焦点框），即使之前是点出来的焦点
            Some(i) => { self.inner = i; self.focus_kbd = true; self.apply_focus(); true }
            None => { self.inner = 0; false }
        }
    }
    fn hit(&self, x: f32, y: f32) -> bool { self.header_rect().contains(x, y) }
    fn focusable(&self) -> bool { self.e.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) {
        self.has_focus = f; self.focus_kbd = kbd;
        if !f { self.inner = 0; self.e.over = self.e.over && !kbd; self.e.pressed = false; }
        self.apply_focus();
    }
    fn is_enabled(&self) -> bool { self.e.enabled }
    fn set_enabled(&mut self, on: bool) { self.e.enabled = on; if let Some(c) = self.card.as_mut() { c.enabled = on; } }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn pre_frame(&mut self, now: f64) -> bool {
        self.anim_on = self.content_on && self.e.sliding(now);
        // 头部开关被切换：要一次构建把新值交给应用
        if self.head_toggled { return true; }
        // 头部卡片带内容时，实际宽度与量卡片时用的宽度不同（第一次排版、窗口改了大小）：重新构建，按新宽度量头部高度
        if self.head_toggle.is_some() && self.e.width > 0.0 && (self.e.width - self.prepared_w).abs() > 0.5 { return true; }
        // 折叠动画到了 Visibility=Collapsed 的时刻：要应用重新构建一次（不再运行内容闭包），内容节点删除、重新排版
        self.content_on && !self.e.expanded && !self.e.content_visible(now)
    }
    fn child_layer(&self) -> Option<Rect> { if self.anim_on && self.content_on { Some(self.area) } else { None } }
    fn paint_layer_bg(&mut self, cv: &mut Canvas, cx: &Ctx) { let a = self.area; self.e.paint_content_bg(cv, cx, a); }
    fn update_layers(&mut self, cx: &Ctx) {
        let s = cx.scale;
        let on = self.anim_on && self.content_on;
        let a = self.area;
        let ty = if on { self.e.content_anim(cx) } else { None };
        let l = &mut self.layers[0];
        let Some(ty) = ty else {
            l.parts.clear();
            // 动画结束：释放层画布
            if l.cv.pm.width() > 1 || l.cv.pm.height() > 1 { l.cv = Canvas::new(1, 1, s); l.key = 0; }
            return;
        };
        let (pw, ph) = (((a.w * s).round() as i32).max(1), ((a.h * s).round() as i32).max(1));
        l.anchor = (a.x, a.y);
        l.clip = a;
        l.parts.clear();
        l.parts.push(([0, 0, pw, ph], (0, (ty * s).round() as i32)));
    }
    fn comp_layers(&self) -> &[CompLayer] { &self.layers }
    fn comp_layers_mut(&mut self) -> &mut [CompLayer] { &mut self.layers }
}

impl<'a> Ui<'a> {
    /// 折叠卡片（WinUI Expander）。`open` 双向绑定：点头部（或 Enter / 空格）切换并写回 `open`，应用改 `open` 也会带动画切换。
    /// ```ignore
    /// ui.expander(&mut s.adv_open, "高级选项", |ui| {
    ///     ui.checkbox(&mut s.verify, "备份后校验");
    ///     ui.checkbox(&mut s.shutdown, "完成后关机");
    /// });
    /// // Win11 设置那种卡片头：图标 + 标题 + 说明
    /// ui.expander(&mut s.net_open, "网络", |ui| { ... }).description("代理、DNS 与连接超时").icon('\u{E968}');
    /// ```
    /// 折叠时内容闭包不运行（内容不构建、不排版、不绘制）。默认占满整行，`.width()` 可改。标题与说明自动翻译
    #[track_caller]
    pub fn expander(&mut self, open: &mut bool, header: &str, content: impl FnOnce(&mut Ui<'a>)) -> Resp<'_, 'a, ExpanderW> {
        let id = self.next_id();
        let header = crate::i18n::tr(header);
        let now = self.cx.now;
        let cx = self.cx;
        let init = *open;
        let mut mk = Some(move || ExpanderW::new("", init));
        let mut fm = || -> Box<dyn Control> { Box::new((mk.take().expect("once"))()) };
        let (n, _) = self.core.ensure(id, self.cont, &mut fm, &|c| c.as_any().is::<ExpanderW>());
        let mut ev = std::mem::take(&mut n.ev);
        if n.w.take_changed() { ev.changed = true; }
        if ev.changed { self.reqs.again = true; }
        n.enabled = self.enabled;
        if n.w.is_enabled() != self.enabled { n.w.set_enabled(self.enabled); }
        let c = Cont::column(12.0);
        if n.cont.as_ref() != Some(&c) { n.cont = Some(c); }
        n.lp = Lp { fill: true, ..Lp::default() };
        let w = n.w.as_any_mut().downcast_mut::<ExpanderW>().expect("expander");
        if ev.changed { *open = w.e.expanded; } else if w.e.expanded != *open { w.e.set_expanded(*open, now); }
        w.set_header(&header);
        w.prepare(cx);
        let show = *open || w.e.content_visible(now);
        w.content_on = show;
        // 切换的这一次构建就进入“内容在合成层里”的状态：这一帧的页面重画已经按动画状态画，不必下一帧再整块重画一次
        w.anim_on = show && w.e.sliding(now);
        if show {
            let saved = (self.cont, self.seed);
            self.cont = id; self.seed = id.0;
            content(self);
            self.cont = saved.0; self.seed = saved.1;
        }
        Resp::new(self, id, ev)
    }
}

impl<'u, 'a> Resp<'u, 'a, ExpanderW> {
    /// 标题下面的说明（自动翻译）：头部换成 SettingsExpander 的卡片头
    pub fn description(mut self, d: &str) -> Self {
        let d = crate::i18n::tr(d);
        let cx = self.ui.cx;
        if let Some(w) = self.w() { w.set_card(Some(d), None); w.prepare(cx); }
        self
    }
    /// 头部图标（Segoe Fluent Icons 字形）：头部换成 SettingsExpander 的卡片头
    pub fn icon(mut self, glyph: char) -> Self {
        let cx = self.ui.cx;
        if let Some(w) = self.w() { w.set_card(None, Some(glyph)); w.prepare(cx); }
        self
    }
    /// 头部右侧放一个开关（SettingsExpander 的 Content，Win11 设置里“标题 + 说明 + 开关”的折叠卡片）。`value` 双向绑定：
    /// 用户点开关只切换开关、不展开；头部其余地方照常展开 / 折叠。头部换成 SettingsExpander 的卡片头
    /// ```ignore
    /// ui.expander(&mut s.auto_open, "自动备份", |ui| { ... }).description("每天凌晨备份系统盘").icon('\u{E823}').header_toggle(&mut s.auto_on);
    /// ```
    pub fn header_toggle(mut self, value: &mut bool) -> Self {
        let cx = self.ui.cx;
        let (on_t, off_t) = (crate::i18n::tr("开"), crate::i18n::tr("关"));
        if let Some(w) = self.w() {
            if w.card.is_none() { w.set_card(None, None); }
            let t = w.head_toggle.get_or_insert_with(|| { let mut t = crate::toggle::ToggleSwitch::new(None, *value); t.compact = true; t });
            if t.on_text != on_t { t.on_text = on_t; t.off_text = off_t; }
            if std::mem::take(&mut w.head_toggled) { *value = t.on; } else if t.on != *value { t.on = *value; }
            let en = w.e.enabled;
            if t.enabled != en { t.enabled = en; }
            w.prepare(cx);
        }
        self
    }
    /// 展开状态切换了（用户点了头部）
    pub fn toggled(&self) -> bool { self.ev.changed }
}
