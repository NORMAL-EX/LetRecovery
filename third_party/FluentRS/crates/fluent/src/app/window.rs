//! 多窗口：同一进程里的子窗口（`ui.window`）。
//!
//! 和对话框一样是即时模式：主窗口每次构建都调用 `ui.window(&mut open, &cfg, |ui| { ... })`，`open` 为假或不再调用时窗口关闭。
//! 子窗口的内容闭包在主窗口构建时一起运行，所以能直接读写应用状态；子窗口里的点击、输入会让主窗口重新构建一次
//! （子窗口的内容随之更新）。每个子窗口有自己的 Root（排版、各层、焦点、提示、对话框、通知都独立），
//! 平台层（win.rs）为它建真正的窗口；无头模式下可以单独出图（`Headless::save_window`）。
//!
//! 单窗口应用不受影响：不调用 `ui.window` 时一切照旧。
use super::core::Id;
use super::root::Root;
use super::ui::{Requests, Ui};
use super::{AppCfg, PageDef, ThemeMode};
use crate::res::{Palette, Theme};

/// 子窗口配置。尺寸是客户区大小（DIP）；标题显示时自动翻译
#[derive(Clone, Debug, PartialEq)]
pub struct WindowCfg {
    pub title: String,
    pub size: (f32, f32),
    /// 能改大小时最小能拖到多小（DIP）
    pub min: (f32, f32),
    /// 能否拖边框改大小 / 最大化（默认能）
    pub resizable: bool,
    /// 无边框：没有标题栏，保留 DWM 阴影，Win11 下是圆角；在没有控件的空白处按住可以拖动窗口；不能改大小。
    /// 适合启动界面
    pub frameless: bool,
    /// 归属主窗口（默认是）：不单独占任务栏按钮，总在主窗口之上，主窗口最小化时一起隐藏。
    /// 主窗口先隐藏、只显示这个窗口（启动界面）时应设为 false，否则任务栏上看不到它
    pub owned: bool,
    /// 总在最前（WS_EX_TOPMOST）
    pub topmost: bool,
    /// Win11 云母背景（默认开；无边框窗口不用）
    pub mica: bool,
    /// 放在屏幕右下角（工作区内，留出这么宽的边），改大小时右下角不动。None = 主窗口中央（LetRecovery 补丁 0007）
    pub corner: Option<f32>,
    /// 工具窗口：不归属主窗口时也不占任务栏按钮（WS_EX_TOOLWINDOW）
    pub tool: bool,
    /// 内容四周留多宽；None = 单页窗口的默认值
    pub pad: Option<f32>,
    /// 高度跟着内容走，最高这么多（内容更高时滚动）；size 里的高度只用在第一次
    pub fit: Option<f32>,
}
impl WindowCfg {
    pub fn new(title: &str) -> WindowCfg { WindowCfg { title: title.to_string(), size: (480.0, 360.0), min: (200.0, 120.0), resizable: true, frameless: false, owned: true, topmost: false, mica: true, corner: None, tool: false, pad: None, fit: None } }
    /// 客户区尺寸（DIP）
    pub fn size(mut self, w: f32, h: f32) -> Self { self.size = (w, h); self }
    pub fn min_size(mut self, w: f32, h: f32) -> Self { self.min = (w, h); self }
    pub fn resizable(mut self, on: bool) -> Self { self.resizable = on; self }
    pub fn frameless(mut self, on: bool) -> Self { self.frameless = on; self }
    pub fn owned(mut self, on: bool) -> Self { self.owned = on; self }
    pub fn topmost(mut self, on: bool) -> Self { self.topmost = on; self }
    pub fn mica(mut self, on: bool) -> Self { self.mica = on; self }
    /// 放在屏幕右下角，离边 margin
    pub fn corner(mut self, margin: f32) -> Self { self.corner = Some(margin); self }
    pub fn tool(mut self, on: bool) -> Self { self.tool = on; self }
    pub fn padding(mut self, pad: f32) -> Self { self.pad = Some(pad); self }
    /// 高度跟着内容走，最高 max
    pub fn fit_height(mut self, max: f32) -> Self { self.fit = Some(max); self }
}

/// 一个子窗口：配置 + 它的 Root。root 平时在这里；平台层处理这个窗口的消息、出帧时临时借走（换进窗口结构里），用完放回
pub struct Kid {
    pub id: Id,
    pub cfg: WindowCfg,
    pub root: Option<Box<Root>>,
    /// 用户关掉了窗口（标题栏 ×、Alt+F4）：下一次构建把应用的 open 置为 false
    pub closed_by_user: bool,
    seen: bool,
}
/// 主窗口的子窗口表
#[derive(Default)]
pub struct Kids { pub list: Vec<Kid> }
impl Kids {
    pub(crate) fn begin(&mut self) { for k in &mut self.list { k.seen = false; } }
    /// 构建结束：这次没声明的子窗口关闭（平台层随后销毁真正的窗口）
    pub(crate) fn end(&mut self) { self.list.retain(|k| k.seen); }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Kid> { self.list.iter_mut().find(|k| k.id == id) }
    /// 平台层：用户关掉了这个子窗口
    pub fn mark_closed(&mut self, id: Id) { if let Some(k) = self.get_mut(id) { k.closed_by_user = true; } }
    /// 有没有子窗口要求重新构建（其中的点击、输入、动画结束等）
    pub fn want_build(&self) -> bool { self.list.iter().any(|k| k.closed_by_user || k.root.as_ref().map(|r| r.wants_build()).unwrap_or(false)) }
}

impl Root {
    /// 子窗口的 Root：没有导航，单页，内容由主窗口构建时提供
    pub(crate) fn new_kid(cfg: &WindowCfg, theme_mode: ThemeMode, system_theme: Theme, palette: Palette) -> Root {
        let app = AppCfg { title: cfg.title.clone(), size: cfg.size, min: None, fit: None, theme: theme_mode, mica: cfg.mica && !cfg.frameless, title_bar: None, pages: vec![PageDef { title: cfg.title.clone(), icon: None }], footer: Vec::new(), nav: false };
        let mut r = Root::new(app, Box::new(|_, _| {}), system_theme, palette, false);
        r.is_kid = true;
        // 大小跟着内容走的小窗口（提示、密码）：打开就能输入、按回车。无边框的浮窗不抢焦点
        r.first_focus = cfg.fit.is_some() && !cfg.frameless;
        r
    }
    /// 跟随主窗口的主题与强调色
    pub(crate) fn follow_theme(&mut self, mode: ThemeMode, system: Theme, palette: Palette) {
        let before = (self.theme(), self.palette);
        self.theme_mode = mode;
        self.system_theme = system;
        self.palette = palette;
        if (self.theme(), self.palette) != before { self.invalidate_all(); }
    }
}

impl<'a> Ui<'a> {
    /// 子窗口。即时模式：每次构建都调用；`*open` 为假或不再调用时窗口关闭；用户点 × 关掉时 `*open` 被置为 false。
    /// ```ignore
    /// let cfg = WindowCfg::new("关于").size(420.0, 300.0).resizable(false);
    /// ui.window(&mut s.about_open, &cfg, |ui| {
    ///     ui.subtitle("LetRecovery");
    ///     ui.input(&mut s.note);                              // 直接读写应用状态
    ///     if ui.button("关闭").clicked() { ui.close_window(); }  // s.about_open 随之变为 false
    /// });
    /// ```
    /// 内容闭包在主窗口构建时运行，直接读写应用状态；子窗口里的点击会让主窗口重新构建一次。
    /// 子窗口里调用 `ui.quit()` 退出整个应用；`set_theme` / `navigate` 作用于主窗口；`set_title` / `set_closable` /
    /// `toast` / `dialog` 作用于子窗口自己。只能在主窗口的构建里打开子窗口（子窗口里再开窗口会被忽略）。返回窗口是否开着
    #[track_caller]
    pub fn window(&mut self, open: &mut bool, cfg: &WindowCfg, content: impl FnOnce(&mut Ui)) -> bool {
        let id = self.next_id();
        let (mode, theme, palette) = (self.snap.theme_mode, self.cx.res.theme, self.cx.res.palette);
        let proxy = self.snap.proxy.clone();
        let cx = self.cx;
        let Some(kids) = self.kids.as_deref_mut() else { return false };
        if let Some(k) = kids.get_mut(id) { if std::mem::take(&mut k.closed_by_user) { *open = false; } }
        if !*open { return false; }
        if kids.get_mut(id).is_none() {
            let system = theme;
            kids.list.push(Kid { id, cfg: cfg.clone(), root: Some(Box::new(Root::new_kid(cfg, mode, system, palette))), closed_by_user: false, seen: true });
        }
        let Some(k) = kids.get_mut(id) else { return false };
        k.seen = true;
        if k.cfg != *cfg { k.cfg = cfg.clone(); }
        // 窗口正被平台层借用（不会发生在主窗口构建期间；保险起见跳过这次内容构建）
        let Some(r) = k.root.as_mut() else { return true };
        // ThemeMode::System 时 theme 就是系统主题
        r.follow_theme(mode, theme, palette);
        r.title = cfg.title.clone();
        r.proxy = proxy;
        r.pad = cfg.pad;
        r.fits = cfg.fit.is_some();
        if let Some(max) = cfg.fit { if r.fit_h > 0.0 { k.cfg.size.1 = r.fit_h.ceil().clamp(24.0, max); } }
        let mut content = Some(content);
        let fwd = r.build_kid(cx, &mut |ui: &mut Ui| { if let Some(c) = content.take() { c(ui); } });
        let close = fwd.close_window;
        self.forward(fwd);
        if close {
            // 内容里调用了 ui.close_window()：open 置为 false，这次构建结束时窗口从表里删掉（平台层随后销毁窗口）
            *open = false;
            if let Some(k) = self.kids.as_deref_mut().and_then(|ks| ks.get_mut(id)) { k.seen = false; }
            self.reqs.again = true;
            return false;
        }
        true
    }
    /// 子窗口内容里发出的、作用于整个应用的请求转给主窗口
    fn forward(&mut self, f: Requests) {
        if f.quit { self.reqs.quit = true; }
        if let Some(t) = f.theme { self.reqs.theme = Some(t); }
        if let Some(p) = f.page { self.reqs.page = Some(p); }
        if let Some(t) = f.refresh_after { self.reqs.refresh_after = Some(self.reqs.refresh_after.map(|o: f64| o.min(t)).unwrap_or(t)); }
        if f.again { self.reqs.again = true; }
    }
    /// 关闭当前子窗口：只在 `ui.window` 的内容闭包里有效（在主窗口的构建里调用不起作用）。
    /// 这次构建结束时窗口关闭，`ui.window` 的 `open` 置为 false
    pub fn close_window(&mut self) { self.reqs.close_window = true; }
    /// 显示 / 隐藏主窗口（默认显示）。在第一次构建里调用 `set_window_visible(false)`，主窗口从头到尾不露面，
    /// 可以先只显示一个子窗口（启动界面），准备好后再 `set_window_visible(true)`。状态一直保持到下次调用。
    /// 只对主窗口有效；主窗口隐藏期间关掉了所有子窗口，应用仍在运行，需要应用自己 `quit()` 或重新显示主窗口
    pub fn set_window_visible(&mut self, on: bool) { self.reqs.window_visible = Some(on); }
    /// 主窗口现在有没有显示
    pub fn window_visible(&self) -> bool { self.snap.visible }
    /// 用户关主窗口时只是把它藏起来，应用继续运行（还有后台任务时用）。藏起来以后 `window_visible()` 为假，
    /// 什么时候 `quit()`、什么时候再显示由应用决定。每次构建都要按当前情况调用（LetRecovery 补丁 0007）
    pub fn set_close_hides(&mut self, on: bool) { self.reqs.close_hides = Some(on); }
}
