//! 带下拉列表的输入框（`Ui::combo`）：平时就是一个普通的输入框——外观、内边距、右键菜单、输入法都是 TextBox 的；有焦点时右侧
//! 原来放清除按钮（×）的地方是展开按钮（˅），点它开合列表，不动文字。点一下输入框，下面弹出列表，默认选中当前这一项（没有就选第一项）。列表是 ComboBox 的浮层（选中指示条、
//! 展开动画、亚克力底、滚动都相同），右侧可以带次要文字。大小和位置照 Windows 资源管理器地址栏的下拉列表：紧贴输入框、和它一样宽，
//! 放不下的文字省略中间一段，多了就滚动。条目还在陆续找出来时，最下面可以有一行带转圈的说明（`footer`）。
//!
//! 值只在这几个时候更新（`changed()` 为真）：从列表里选了一项、按回车、离开输入框。规则：
//! - 点输入框：放好插入点并打开列表；开始打字就收起列表，按 ↓、↑ 或 F4 重新打开；
//! - 打开着按回车：选中列表里高亮的一项。框里已经有文字、列表里没有它、又没用方向键选过时，回车只收起列表，不会替换掉已有的文字；
//! - 打过字再按回车：以打的字为准；
//! - 用 Tab 进来时全选文字，不自动打开列表。
use super::ui::{Resp, Ui};
use super::widgets::InputW;
use super::LayerSpec;
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::ext_b::combobox::ComboBox;
use crate::geom::Rect;
use crate::ui::{Ctx, Host, Input};
use crate::vis::V;

pub struct ComboW {
    pub input: InputW,
    /// 只用它的浮层：条目、位置、动画与绘制
    pub cb: ComboBox,
    /// 应用知道的值；打字时框里的文字和它不同
    value: String,
    /// 打开列表后用方向键选过
    moved: bool,
    /// 在框里按下（抬起时打开列表）
    pressed: bool,
    changed: bool,
}
impl ComboW {
    pub fn new(text: &str) -> ComboW {
        let mut cb = ComboBox::new(None, "", &[]);
        cb.no_close_anim = true;
        cb.below = true;
        cb.attach = true;
        let mut input = InputW::new(text);
        input.t.drop_button = true;
        ComboW { input, cb, value: text.to_string(), moved: false, pressed: false, changed: false }
    }
    fn set_items<S: AsRef<str>>(&mut self, items: &[S], notes: &[String]) {
        let same = self.cb.items.len() == items.len() && self.cb.items.iter().zip(items).all(|(a, b)| a == b.as_ref());
        if !same {
            // 条目常常是边找边加的：打开着也直接换，选中项按文字重新对上
            let keep = self.cb.selected_text().map(|t| t.to_string());
            self.cb.items = items.iter().map(|s| s.as_ref().to_string()).collect();
            self.cb.selected = keep.and_then(|t| self.cb.items.iter().position(|x| *x == t)).or(if self.cb.items.is_empty() { None } else { Some(0) });
            if self.cb.items.is_empty() && self.cb.foot.is_none() { self.cb.close_now(0.0); }
        }
        if self.cb.notes.as_slice() != notes { self.cb.notes = notes.to_vec(); }
    }
    fn text(&self) -> &str { &self.input.t.text }
    fn find(&self) -> Option<usize> { let t = self.text().trim(); self.cb.items.iter().position(|x| x.eq_ignore_ascii_case(t)) }
    pub fn is_open(&self) -> bool { self.cb.is_open() }
    /// 列表里现在选中的一项
    pub fn highlighted(&self) -> Option<usize> { self.cb.highlight().or(self.cb.selected) }
    fn open(&mut self, now: f64) {
        if self.cb.is_open() { return; }
        self.cb.selected = self.find().or(if self.cb.items.is_empty() { None } else { Some(0) });
        self.moved = false;
        self.cb.open_now(now, false);
    }
    fn commit(&mut self) -> bool {
        if self.value == self.input.t.text { return false; }
        self.value.clone_from(&self.input.t.text);
        self.changed = true;
        true
    }
    fn choose(&mut self, i: usize, now: f64) -> bool {
        self.cb.close_now(now);
        let Some(t) = self.cb.items.get(i).cloned() else { return false };
        self.input.set_text(&t);
        self.input.t.caret = t.len();
        self.input.t.anchor = t.len();
        self.commit()
    }
    /// 打开时的回车
    fn accept(&mut self, now: f64) -> bool {
        match self.highlighted() {
            Some(i) if self.moved || self.text().trim().is_empty() || self.find() == Some(i) => self.choose(i, now),
            _ => { self.cb.close_now(now); self.commit() }
        }
    }
    /// 交给输入框；返回文字变了没有
    fn edit(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let before = self.input.t.text.clone();
        self.input.input(e, cx, host);
        self.input.take_changed();
        self.input.submitted = false;
        before != self.input.t.text
    }
}
impl Control for ComboW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_w(cx, f32::INFINITY) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) {
        let (w, h) = self.input.measure_w(cx, avail);
        self.cb.width = w;
        self.cb.measure(cx);
        (w, h)
    }
    fn rect(&self) -> Rect { self.input.rect() }
    fn set_rect(&mut self, r: Rect) { self.input.set_rect(r); self.cb.rect = r; self.cb.width = r.w; }
    fn bounds(&self) -> Rect { self.input.bounds() }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.input.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.input.vis(v, cx); }
    fn update_layers(&mut self, _cx: &Ctx) { self.input.t.joined = self.cb.joined(); }
    fn animating(&self, now: f64) -> bool { self.input.animating(now) || self.cb.popup_animating(now) }
    fn pre_frame(&mut self, now: f64) -> bool { self.cb.tick_close(now, true); false }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let now = cx.now;
        if !self.is_enabled() { return false; }
        let in_box = |x: f32, y: f32, r: Rect| r.contains(x, y);
        let r = self.input.rect();
        if self.cb.is_open() {
            match *e {
                // 指针在输入框里（或在框里拖选）归输入框，其余归列表；点别处时列表自己收起
                Input::Down(x, y, _) if in_box(x, y, r) => { if self.edit(e, cx, host) { self.cb.close_now(now); } self.pressed = false; return false; }
                Input::Move(x, y) => { self.input.input(e, cx, host); if !in_box(x, y, r) { self.cb.input(e, cx, host); } return false; }
                Input::Up(x, y) => {
                    self.edit(e, cx, host);
                    if std::mem::take(&mut self.input.t.drop_clicked) { self.cb.close_now(now); return false; }
                    if in_box(x, y, r) { return false; }
                    self.cb.input(e, cx, host);
                    if self.cb.is_open() { return false; }
                    return match self.cb.selected { Some(i) => self.choose(i, now), None => false };
                }
                Input::Down(..) | Input::Leave => { self.cb.input(e, cx, host); return false; }
                Input::Key { vk, down: true, .. } => match vk {
                    0x26 | 0x28 => {
                        // 方向键直接移动选中项（和 AutoSuggestBox 的列表一样，不显示焦点框）
                        let last = self.cb.items.len().saturating_sub(1);
                        let i = self.highlighted().unwrap_or(0);
                        let i = if vk == 0x28 { (i + 1).min(last) } else { i.saturating_sub(1) };
                        self.moved = true;
                        self.cb.selected = Some(i);
                        self.cb.set_highlight(Some(i), false);
                        return false;
                    }
                    0x0D => return self.accept(now),
                    0x1B | 0x73 => { self.cb.close_now(now); return false; }
                    _ => {}
                },
                Input::Blur => { self.cb.close_now(now); }
                _ => {}
            }
            if self.edit(e, cx, host) { self.cb.close_now(now); }
            return false;
        }
        match *e {
            Input::Down(x, y, _) => { self.pressed = in_box(x, y, r); self.edit(e, cx, host); }
            Input::Up(x, y) => {
                let was = std::mem::take(&mut self.pressed);
                self.edit(e, cx, host);
                if std::mem::take(&mut self.input.t.drop_clicked) { self.open(now); return false; }
                // 拖选了一段文字时不弹列表，免得挡住
                if was && in_box(x, y, r) && self.input.t.sel_len() == 0 { self.open(now); }
            }
            Input::Key { vk: 0x0D, down: true, .. } => return self.commit(),
            Input::Key { vk: 0x26 | 0x28 | 0x73, down: true, .. } => self.open(now),
            // Esc：放弃还没生效的文字
            Input::Key { vk: 0x1B, down: true, .. } => { let v = self.value.clone(); self.input.set_text(&v); }
            _ => { self.edit(e, cx, host); }
        }
        false
    }
    fn wheel(&mut self, x: f32, y: f32, d: f32, h: bool, cx: &Ctx) -> bool { self.cb.wheel(x, y, d, h, cx) }
    fn pan(&mut self, _dx: f32, dy: f32, _x: f32, _y: f32, _cx: &Ctx) -> (f32, f32) { (0.0, self.cb.pan_popup(dy)) }
    fn focusable(&self) -> bool { self.input.focusable() }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) {
        if f && kbd && !self.input.t.focused { self.input.t.anchor = 0; self.input.t.caret = self.input.t.text.len(); }
        self.input.set_focus(f, kbd, now);
        if !f { self.cb.close_now(now); self.pressed = false; self.commit(); }
    }
    fn is_enabled(&self) -> bool { self.input.is_enabled() }
    fn set_enabled(&mut self, e: bool) { self.input.set_enabled(e); if !e { self.cb.close_now(0.0); } }
    fn caret_rect(&self, cx: &Ctx) -> Option<Rect> { self.input.caret_rect(cx) }
    fn wants_blink(&self) -> bool { self.input.wants_blink() }
    fn ibeam(&self, cx: &Ctx, x: f32, y: f32) -> bool { self.input.ibeam(cx, x, y) }
    fn wants_drag(&self, x: f32, y: f32) -> bool { self.input.wants_drag(x, y) }
    fn set_viewport(&mut self, vp: Rect) { self.cb.set_viewport(vp) }
    fn set_touch(&mut self, on: bool) { self.cb.touch = on; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn escape(&mut self, now: f64) -> bool { if self.cb.is_open() { self.cb.close_now(now); true } else { false } }
    fn popup(&self) -> Option<Rect> { if self.cb.is_open() { self.cb.popup() } else { None } }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { super::select::popup_spec(&self.cb, cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.cb.paint_popup_layer(cv, cx) }
}

impl<'a> Ui<'a> {
    /// 带下拉列表的输入框：`text` 是值，`items` 是下拉项，`notes` 是各项右侧的次要文字（可以比 items 短）。
    /// 选了一项、按回车、清除或离开输入框时 `text` 才更新，并且 `changed()` 为 true；正在输入时不变。下拉项可以随时增减
    #[track_caller]
    pub fn combo<S: AsRef<str>>(&mut self, text: &mut String, items: &[S], notes: &[String]) -> Resp<'_, 'a, ComboW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || ComboW::new(text));
        w.set_items(items, notes);
        if ev.changed { text.clone_from(&w.value); } else if w.value != *text { w.value.clone_from(text); w.input.set_text(text); }
        Resp::new(self, id, ev)
    }
}
impl<'u, 'a> Resp<'u, 'a, ComboW> {
    /// 列表最下面的一行说明（文字已经翻译好）；`busy` 时前面有个转圈，例如还在陆续找条目。None 不显示
    pub fn footer(mut self, note: Option<(&str, bool)>) -> Self {
        if let Some(w) = self.w() {
            let same = match (&w.cb.foot, note) { (Some((a, x)), Some((b, y))) => a == b && *x == y, (None, None) => true, _ => false };
            if !same { w.cb.foot = note.map(|(t, busy)| (t.to_string(), busy)); }
            if w.cb.foot.is_none() && w.cb.items.is_empty() { w.cb.close_now(0.0); }
        }
        self
    }
    /// 没有文字时的提示（自动翻译）
    pub fn placeholder(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { if w.input.t.placeholder != t { w.input.t.placeholder = t; } } self }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::headless::Headless;
    use crate::app::App;
    use crate::res::Theme;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Demo { text: String, commits: Rc<RefCell<Vec<String>>> }
    fn harness(text: &str) -> (Headless, Rc<RefCell<Vec<String>>>) {
        let commits = Rc::new(RefCell::new(Vec::new()));
        let app = App::new("t").page("t", '\0', |ui, s: &mut Demo| {
            if ui.combo(&mut s.text, &["D:\\a.iso", "E:\\b.wim", "E:\\c.esd"], &[]).width(400.0).changed() { s.commits.borrow_mut().push(s.text.clone()); }
        });
        let (cfg, build) = app.into_parts(Demo { text: text.into(), commits: commits.clone() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.2);
        (h, commits)
    }
    fn combo(h: &mut Headless) -> &mut ComboW {
        h.root.core.nodes.values_mut().find_map(|n| n.w.as_any_mut().downcast_mut::<ComboW>()).expect("combo")
    }
    /// 点输入框正中间（窗口坐标）
    fn click_box(h: &mut Headless) {
        let r = combo(h).rect();
        let o = h.root.page_org;
        h.click(o.0 + r.x + 200.0, o.1 + r.y + 16.0);
        h.settle(0.4);
    }

    #[test]
    fn a_click_opens_the_list_with_the_current_item_selected() {
        let (mut h, commits) = harness("E:\\b.wim");
        assert!(!combo(&mut h).is_open());
        click_box(&mut h);
        assert!(combo(&mut h).is_open());
        assert_eq!(combo(&mut h).highlighted(), Some(1));
        // ↓ 再回车：选下一项
        h.key(0x28);
        h.key(0x0D);
        assert_eq!(commits.borrow().as_slice(), ["E:\\c.esd"]);
        assert!(!combo(&mut h).is_open());
    }

    #[test]
    fn an_empty_box_defaults_to_the_first_item() {
        let (mut h, commits) = harness("");
        click_box(&mut h);
        assert_eq!(combo(&mut h).highlighted(), Some(0));
        h.key(0x0D);
        assert_eq!(commits.borrow().as_slice(), ["D:\\a.iso"]);
    }

    #[test]
    fn typed_or_existing_text_is_never_replaced_by_the_default() {
        // 已有的路径不在列表里：打开后直接回车，路径不变
        let (mut h, commits) = harness("X:\\mine.iso");
        click_box(&mut h);
        assert_eq!(combo(&mut h).highlighted(), Some(0));
        h.key(0x0D);
        assert!(commits.borrow().is_empty() && !combo(&mut h).is_open());
        // 打字收起列表，回车以打的字为准
        click_box(&mut h);
        h.type_text("2");
        assert!(!combo(&mut h).is_open());
        h.key(0x0D);
        assert_eq!(commits.borrow().len(), 1);
        assert!(commits.borrow()[0].contains('2') && commits.borrow()[0].starts_with("X:"));
    }

    #[test]
    fn the_button_on_the_right_opens_and_closes_the_list_and_keeps_the_text() {
        let (mut h, commits) = harness("X:\\mine.iso");
        click_box(&mut h);
        assert!(combo(&mut h).is_open());
        let r = combo(&mut h).rect();
        let o = h.root.page_org;
        for open in [false, true, false] {
            h.click(o.0 + r.right() - 16.0, o.1 + r.y + 16.0);
            h.settle(0.4);
            assert_eq!(combo(&mut h).is_open(), open);
        }
        assert_eq!(combo(&mut h).text(), "X:\\mine.iso");
        assert!(commits.borrow().is_empty());
    }

    /// 照资源管理器地址栏：列表紧贴输入框、和它一样宽，长路径不会把它撑宽
    #[test]
    fn the_list_is_as_wide_as_the_box_however_long_the_items_are() {
        let long = format!("E:\\{}\\install.wim", "很长的文件夹\\".repeat(20));
        let busy = Rc::new(RefCell::new(true));
        let flag = busy.clone();
        let app = App::new("t").page("t", '\0', move |ui, s: &mut Demo| {
            let items: Vec<&str> = if *flag.borrow() { vec![] } else { vec![&long, "D:\\a.iso"] };
            let _ = ui.combo(&mut s.text, &items, &["Windows 11 · 5 GB".to_string()]).footer(flag.borrow().then_some(("正在查找", true))).width(400.0);
        });
        let (cfg, build) = app.into_parts(Demo { text: String::new(), commits: Default::default() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.2);
        // 一个都没有时也能点开，看到正在查找
        click_box(&mut h);
        let r = combo(&mut h).rect();
        let p = combo(&mut h).cb.popup_shown();
        assert!(combo(&mut h).is_open() && p.h > 30.0 && p.h < 60.0, "{p:?}");
        assert_eq!((p.x, p.w, p.y), (r.x, r.w, r.bottom()));
        *busy.borrow_mut() = false;
        h.root.invalidate_all();
        h.settle(0.2);
        click_box(&mut h);
        let p = combo(&mut h).cb.popup_shown();
        assert_eq!((p.x, p.w, p.y), (r.x, r.w, r.bottom()));
    }

    /// 第一次打开就按输入框的真实宽度省略，不用等下一次构建
    #[test]
    fn the_first_opening_already_knows_how_wide_the_box_is() {
        let path = r"E:\系统镜像\Windows 11\24H2\zh-cn_windows_11_consumer_editions_version_24h2_x64_dvd.iso";
        let app = App::new("t").page("t", '\0', move |ui, s: &mut Demo| {
            let _ = ui.grid(&[super::super::core::Col::Auto, super::super::core::Col::Star(1.0)], |ui| {
                ui.label("镜像");
                ui.combo(&mut s.text, &[path], &[]).fill().changed()
            });
        });
        let (cfg, build) = app.into_parts(Demo { text: String::new(), commits: Default::default() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.2);
        click_box(&mut h);
        let shown = combo(&mut h).cb.fitted_text(0);
        assert!(shown.starts_with(r"E:\") && shown.ends_with("x64_dvd.iso") && shown.chars().count() > 40, "{shown}");
    }

    #[test]
    fn long_paths_lose_their_middle_first() {
        use crate::app::draw::middle_ellipsis;
        let fit = |text: &str, most: usize| middle_ellipsis(text, &|t| t.chars().count() <= most);
        let path = r"E:\main\work\artifacts\pkg\bin\install.wim";
        assert_eq!(fit(path, 100), path);
        assert_eq!(fit(path, 36), r"E:\main\work\…\pkg\bin\install.wim");
        assert_eq!(fit(path, 20), r"E:\…\bin\install.wim");
        assert_eq!(fit(path, 16), r"E:\…\install.wim");
        // 文件名自己就放不下：两头都留，扩展名还在
        let name = fit(r"E:\镜像\zh-cn_windows_10_business_editions_x64.iso", 20);
        assert!(name.starts_with(r"…\zh-cn") && name.ends_with("x64.iso") && name.chars().count() <= 20, "{name}");
        // 宽一些时，位置和文件名都看得出来
        let both = fit(r"E:\镜像\zh-cn_windows_10_business_editions_x64.iso", 36);
        assert!(both.starts_with(r"E:\镜像\zh-cn") && both.ends_with("x64.iso"), "{both}");
        let deep = fit(r"E:\软件\系统\镜像\旧版\zh-cn_windows_10_business_editions_x64.iso", 36);
        assert!(deep.starts_with(r"E:\…\旧版\zh-cn") && deep.ends_with("x64.iso"), "{deep}");
        assert_eq!(fit("abcdefghij", 5), "ab…ij");
        assert_eq!(fit("ab", 0), "…");
    }

    #[test]
    fn clicking_an_item_picks_it_and_clicking_elsewhere_only_closes() {
        let (mut h, commits) = harness("");
        click_box(&mut h);
        h.click(880.0, 590.0);
        h.settle(0.3);
        assert!(!combo(&mut h).is_open() && commits.borrow().is_empty());
        click_box(&mut h);
        let r = combo(&mut h).rect();
        let o = h.root.page_org;
        // 第三项：列表在框下方 4，每项 40 左右
        h.click(o.0 + r.x + 60.0, o.1 + r.bottom() + 4.0 + 2.0 + 100.0);
        assert_eq!(commits.borrow().as_slice(), ["E:\\c.esd"]);
    }
}
