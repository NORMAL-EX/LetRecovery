//! Select（下拉选择）= WinUI ComboBox。外观、尺寸、状态颜色、动画全部来自 ext_b/combobox.rs 的实现，而它的数值逐项取自
//! controls/dev/ComboBox/ComboBox_themeresources.xaml（DefaultComboBoxStyle :359、DefaultComboBoxItemStyle :602）与
//! dxaml/xcp/dxaml/lib/ComboBox_Partial.cpp（浮层位置 ArrangePopup :5178 / GetNonPannablePopupLayout :4768、键盘 OnKeyDownPrivate、
//! 打字跳转 ProcessSearch :3935）：
//! - 静止态：Background 边框（ControlFillColorDefaultBrush 底 + ControlElevationBorderBrush 渐变描边，底边 1 DIP 加深）、圆角 4、
//!   内边距 12,5,0,7、右侧 38 宽的箭头列里 12×12 的 AnimatedIcon 箭头（AnimatedChevronDownSmallVisualSource，按下时向下压）；
//! - 键盘焦点：HighlightBackground（外扩 4、2 DIP 焦点描边、圆角 7）+ 面板左侧强调色 Pill；
//! - 打开：SplitOpenThemeAnimation（ThemeAnimations.cpp：以面板中线为中心纵向展开 250 ms，cubic-bezier(0,0,0,1)），面板文字淡到 0.5；
//!   浮层为亚克力（ComboBoxDropDownBackground = AcrylicInAppFillColorDefaultBrush）+ ThemeShadow（Z = 32）；
//!   下拉项 LayoutRoot 外边距 5,2、圆角 3、选中项 3×16 强调色 Pill（按下时 167 ms 缩到 0.625）；
//! - 关闭：浮层直接消失（按实机观察；模板 Closed 状态虽写了 SplitCloseThemeAnimation，这里不做）。
//! 展开动画在合成器里做（裁剪 + 不透明度），浮层内容只在变化时光栅一次。
use super::ui::{Resp, Ui};
use super::LayerSpec;
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::ext_b::combobox::ComboBox;
use crate::geom::Rect;
use crate::ui::{Ctx, Host, Input};
use crate::vis::V;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement { Overlay, Below }

pub struct SelectW {
    pub cb: ComboBox,
    pub placement: Placement,
    changed: bool,
    /// 打字跳转（ComboBox::ProcessSearch：同一前缀在 1 秒内继续输入则接着匹配）
    search: String, search_t: f64,
    /// 触屏在浮层里拖动：(起点 y, 是否已经拖动)
    drag: Option<(f32, bool)>,
}
impl SelectW {
    pub fn new(items: Vec<String>, selected: Option<usize>) -> SelectW {
        let refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
        let mut cb = ComboBox::new(None, "", &refs);
        cb.selected = selected.filter(|i| *i < items.len());
        cb.no_close_anim = true;
        SelectW { cb, placement: Placement::Overlay, changed: false, search: String::new(), search_t: -10.0, drag: None }
    }
    pub fn set_items<S: AsRef<str>>(&mut self, items: &[S]) {
        let same = self.cb.items.len() == items.len() && self.cb.items.iter().zip(items).all(|(a, b)| a == b.as_ref());
        if !same {
            self.cb.items = items.iter().map(|s| s.as_ref().to_string()).collect();
            if self.cb.selected.map(|i| i >= self.cb.items.len()).unwrap_or(false) { self.cb.selected = None; }
            if self.cb.is_open() { self.cb.close_now(0.0); }
        }
    }
    pub fn is_open(&self) -> bool { self.cb.is_open() }
    /// 浮层列表的滚动位置（DIP）
    pub fn scroll_pos(&self) -> f32 { self.cb.scroll_offset() }
    pub fn selected(&self) -> Option<usize> { self.cb.selected }
    /// 整个控件（含标题）的矩形
    pub fn rect(&self) -> Rect { self.cb.rect }
    /// 打字跳转：从 from 之后找第一个以输入前缀开头的项（同一字符连按时在这些项之间轮换）
    fn find_prefix(&self, from: Option<usize>) -> Option<usize> {
        let n = self.cb.items.len();
        if self.search.is_empty() || n == 0 { return None; }
        let q = self.search.to_lowercase();
        let first = q.chars().next().unwrap_or(' ');
        let same = q.chars().count() > 1 && q.chars().all(|c| c == first);
        let qq = if same { first.to_string() } else { q };
        let start = match from { Some(i) if same || qq.chars().count() == 1 => i + 1, Some(i) => i, None => 0 };
        (0..n).map(|k| (start + k) % n).find(|&i| self.cb.items[i].to_lowercase().starts_with(&qq))
    }
}

impl Control for SelectW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.cb.below = self.placement == Placement::Below; self.cb.measure(cx) }
    fn rect(&self) -> Rect { self.cb.rect }
    fn set_rect(&mut self, r: Rect) { self.cb.rect = r; self.cb.width = r.w; }
    fn bounds(&self) -> Rect { self.cb.bounds() }
    fn hit(&self, x: f32, y: f32) -> bool { self.cb.face_rect().contains(x, y) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.cb.paint(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.cb.vis(v, cx); v.u(self.placement as u64); }
    fn animating(&self, now: f64) -> bool { self.cb.animating(now) }
    fn pre_frame(&mut self, now: f64) -> bool { self.cb.tick_close(now, true); false }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let now = cx.now;
        if !self.cb.is_enabled() { return false; }
        let before = self.cb.selected;
        let was_open = self.cb.is_open();
        // 触屏：浮层里拖动 = 滚动列表（不触发选择）
        if was_open && crate::app::touch_input() {
            match *e {
                Input::Down(_, y, _) => { self.drag = Some((y, false)); }
                Input::Move(_, y) => {
                    if let Some((y0, moved)) = self.drag {
                        if moved || (y - y0).abs() > 6.0 { self.cb.pan_popup(y0 - y); self.drag = Some((y, true)); return false; }
                    }
                }
                Input::Up(..) => { if let Some((_, true)) = self.drag.take() { return false; } }
                _ => {}
            }
        }
        // 打开时：Home / End / PageUp / PageDown 移动焦点项（ComboBox_Partial.cpp:2894-2897 交给 ItemsControl 的键盘导航）
        if was_open {
            if let Input::Key { vk, down: true, .. } = *e {
                let n = self.cb.items.len();
                if n > 0 && matches!(vk, 0x21 | 0x22 | 0x23 | 0x24) {
                    let cur = self.cb.highlight().or(self.cb.selected).unwrap_or(0);
                    let page = 8usize;
                    let nx = match vk { 0x24 => 0, 0x23 => n - 1, 0x21 => cur.saturating_sub(page), _ => (cur + page).min(n - 1) };
                    self.cb.set_highlight(Some(nx), true);
                    return false;
                }
            }
        }
        // 打字跳转（非可编辑 ComboBox 的 ProcessSearch）：关闭时直接改选中，打开时移动焦点项
        if let Input::Char(c) = *e {
            if !c.is_control() {
                if now - self.search_t > 1.0 { self.search.clear(); }
                self.search.push(c); self.search_t = now;
                if was_open {
                    if let Some(i) = self.find_prefix(self.cb.highlight().or(self.cb.selected)) { self.cb.set_highlight(Some(i), true); }
                } else if let Some(i) = self.find_prefix(self.cb.selected) {
                    if self.cb.set_index(i) { self.changed = true; return true; }
                }
                return false;
            }
        }
        // 触屏打开：下拉项用触屏边距（需要重新量一次）
        if !was_open { if let Input::Down(..) = e { let t = crate::app::touch_input(); if self.cb.touch != t { self.cb.touch = t; self.cb.measure(cx); } } }
        let r = self.cb.input(e, cx, host);
        if self.cb.selected != before { self.changed = true; }
        r || self.cb.selected != before
    }
    fn wheel(&mut self, x: f32, y: f32, d: f32, h: bool, cx: &Ctx) -> bool { self.cb.wheel(x, y, d, h, cx) }
    fn pan(&mut self, _dx: f32, dy: f32, _x: f32, _y: f32, _cx: &Ctx) -> (f32, f32) { (0.0, self.cb.pan_popup(dy)) }
    fn focusable(&self) -> bool { self.cb.focusable() }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.cb.set_focus(f, kbd, now) }
    fn is_enabled(&self) -> bool { self.cb.is_enabled() }
    fn set_enabled(&mut self, e: bool) { self.cb.set_enabled(e) }
    fn set_viewport(&mut self, vp: Rect) { self.cb.set_viewport(vp) }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn escape(&mut self, now: f64) -> bool { if self.cb.is_open() { self.cb.close_now(now); true } else { false } }
    fn popup(&self) -> Option<Rect> { if self.cb.is_open() { self.cb.popup() } else { None } }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { popup_spec(&self.cb, cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.cb.paint_popup_layer(cv, cx) }
    fn cursor(&self, _cx: &Ctx, _x: f32, _y: f32) -> u8 { 0 }
    fn set_touch(&mut self, on: bool) { self.cb.touch = on; }
}

/// 下拉列表浮层的描述（`select` 与 `combo` 共用）
pub(super) fn popup_spec(cb: &ComboBox, cx: &Ctx) -> Option<LayerSpec> {
    if !cb.popup_live() { return None; }
    let (p, y0, y1, op, radius) = cb.popup_layer(cx)?;
    let mut v = V::default();
    cb.popup_vis(&mut v, cx);
    Some(LayerSpec { rect: p, panel: p, radius, key: v.key(), clip: Rect::new(p.x, y0, p.w, (y1 - y0).max(0.0)), opacity: op, dx: 0.0, dy: 0.0,
        shadow: crate::shadow::elevation_z(0), acrylic: true, modal: cb.is_open(), animating: cb.popup_animating(cx.now) })
}

impl<'a> Ui<'a> {
    /// 下拉选择：value 为选中项序号
    #[track_caller]
    pub fn select<S: AsRef<str>>(&mut self, value: &mut usize, items: &[S]) -> Resp<'_, 'a, SelectW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || SelectW::new(items.iter().map(|s| s.as_ref().to_string()).collect(), Some(*value)));
        w.set_items(items);
        if ev.changed { if let Some(i) = w.cb.selected { *value = i; } } else if w.cb.selected != Some(*value) && *value < w.cb.items.len() { w.cb.selected = Some(*value); }
        Resp::new(self, id, ev)
    }
    /// 可以“未选择”的下拉：None 显示占位文字
    #[track_caller]
    pub fn select_opt<S: AsRef<str>>(&mut self, value: &mut Option<usize>, items: &[S]) -> Resp<'_, 'a, SelectW> {
        let id = self.next_id();
        let (w, ev, _) = self.widget(id, || SelectW::new(items.iter().map(|s| s.as_ref().to_string()).collect(), *value));
        w.set_items(items);
        if ev.changed { *value = w.cb.selected; } else if w.cb.selected != *value { w.cb.selected = value.filter(|i| *i < w.cb.items.len()); }
        Resp::new(self, id, ev)
    }
}
impl<'u, 'a> Resp<'u, 'a, SelectW> {
    /// 未选择时显示的文字（PlaceholderText，自动翻译）
    pub fn placeholder(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { if w.cb.placeholder != t { w.cb.placeholder = t; } } self }
    /// 框上方的标题（Header，自动翻译）
    pub fn header(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { let h = if t.is_empty() { None } else { Some(t) }; if w.cb.header != h { w.cb.header = h; } } self }
    /// 浮层在框下方弹出（框架扩展；默认为 ComboBox 原有的覆盖式）
    pub fn below(mut self) -> Self { if let Some(w) = self.w() { w.placement = Placement::Below; w.cb.below = true; } self }
    /// 浮层最大高度（MaxDropDownHeight，DIP）
    pub fn max_height(mut self, h: f32) -> Self { if let Some(w) = self.w() { w.cb.max_drop_h = Some(h); } self }
}
