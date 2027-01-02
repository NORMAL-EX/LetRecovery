//! ComboBox（下拉选择）—— controls/dev/ComboBox/ComboBox_themeresources.xaml:359 DefaultComboBoxStyle、:602 DefaultComboBoxItemStyle、
//! :349 ComboBoxItemPill；行为：dxaml/xcp/dxaml/lib/ComboBox_Partial.cpp（ArrangePopup :5178、GetNonPannablePopupLayout :4768）。
//! 样式数值全部经清单生成（ext_b/tokens.manifest → STYLE_B_COMBOBOX / STYLE_B_COMBOBOXITEM）。
//! 已实现：标题、占位文字、面板四态 + 焦点态（UseSystemFocusVisuals = IsApplicationFocusVisualKindReveal = False：无系统焦点框，
//! 焦点只改前景色）、下拉浮层（选中项对齐面板中线，再夹到可见区域内）、下拉项九态里的六态与选中指示条、鼠标 / 键盘、轻触关闭。
//! v16 wip6：展开 / 收起动画按框架 ThemeAnimations.cpp 的 SplitOpen / SplitCloseThemeAnimation 实现（不再是推断）；下拉箭头改用 AnimatedIcon（AnimatedChevronDownSmallVisualSource，按下时下移；lottie2rs 支持行内缓动后可转换）；
//! 下拉列表放不下时可滚动（ScrollViewer：滚轮平滑滚动、滚动条、键盘移动焦点项时滚到可见），关闭动画（SplitCloseThemeAnimation）。
//! 未实现：可编辑模式、触屏布局。
use super::common::*;
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::ui::*;
use crate::vis::V;
use crate::gen::anim_chevron_down::CHEVRON_DOWN_SMALL as CHEV;
use crate::lottie::IconState;
use crate::scroll::ScrollBar;
use crate::ext::Request;
use super::numberbox::{caret_x, hit_index, LineEdit};

const CB: &StyleDef = &tokens::STYLE_B_COMBOBOX;
const CBI: &StyleDef = &tokens::STYLE_B_COMBOBOXITEM;
/// 可编辑模式的 EditableText（ComboBoxTextBoxStyle，:770）
const CBT: &StyleDef = &tokens::STYLE_B_COMBOBOX_TEXTBOX;
/// 模板第 1 列宽 38（下拉箭头列，ComboBox_themeresources.xaml:567）；DropDownGlyph Width/Height 12、Margin 0,0,14,0（:582）
const GLYPH_COL: f32 = 38.0;
/// ComboBoxItem 的 LayoutRoot Margin 5,2,5,2（:614，模板字面值）
const ITEM_MARGIN: [f32; 4] = [5.0, 2.0, 5.0, 2.0];
/// 下拉展开 / 收起：模板 DropDownStates（:520、:525）的 SplitOpenThemeAnimation / SplitCloseThemeAnimation，只绑定 OffsetFromCenter（DropDownOffset）
/// 与 OpenedLength（DropDownOpenedHeight），未设 ClosedLength、ContentTargetName。框架实现 dxaml/xcp/dxaml/lib/ThemeAnimations.cpp:596-730 / :733-870：
/// 浮层裁剪以“浮层中心 + OffsetFromCenter”（= 面板中线）为中心纵向缩放，展开 ClipScaleY 0.5（偏移过大时修正）→ (0.5 + |偏移| / 高) × 2，250 ms；
/// 收起反向到 0.15，167 ms，后 83 ms 浮层不透明度 1 → 0；曲线均为 cubic-bezier(0, 0, 0, 1)。面板内容（ClosedTarget = ContentPresenter）
/// 展开时 83 ms 内不透明度 1 → 0.5，收起时先为 0、后 83 ms 回到 1。时长：SplitOpenThemeAnimation_Partial.h:16-17、SplitCloseThemeAnimation_Partial.h:16-18
const OPEN_MS: f64 = 0.250;
const CLOSE_MS: f64 = 0.167;
const FADE_MS: f64 = 0.083;
const SPLIT_EASE: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
/// 下拉列表滚轮平滑滚动（与页面 ScrollViewer 相同的推断值）
const WHEEL_DUR: f64 = 0.25;

#[derive(Clone, Copy, Default)]
struct Met { fs: f32, asc: f32, lh: f32, header_h: f32, face_h: f32, pad: [f32; 4], bt: [f32; 4], item_h: f32, ipad: [f32; 4], pop_bt: [f32; 4], pop_cm: [f32; 4],
    scale: f32, max_h: f32, bar: f32,
    /// EditableText：Padding = ComboBoxEditableTextPadding（:580），边框 TextControlBorderThemeThickness（TextBox 默认样式）
    epad: [f32; 4], ebt: [f32; 4] }
/// 浮层几何（页面局部坐标）：PopupBorder 矩形、ScrollViewer 视口、内容高（含 ItemsPresenter 外边距）、最大滚动量
#[derive(Clone, Copy)]
struct Geom { rect: Rect, view: Rect, content_h: f32, max_scroll: f32,
    /// 看得见的部分：贴着输入框时比 rect 少一截（LIP）
    shown: Rect }

/// 次要文字的字号，以及它与条目文字之间至少留多宽
const NOTE_FS: f32 = 12.0;
const NOTE_GAP: f32 = 24.0;

/// 贴着输入框的列表（`attach`）：照 Windows 资源管理器地址栏的下拉列表实测。每项高 40，最多显示 9 项；
/// 浮层在输入框后面多伸出一截（LIP，裁掉不显示），看起来就是靠输入框的两个角是方的
const ATTACH_ITEM_H: f32 = 40.0;
const ATTACH_ROWS: f32 = 9.0;
const LIP: f32 = 8.0;
/// 列表最下面那一行说明（“正在查找…”）的高度
const FOOT_H: f32 = 40.0;
const FOOT_RING: f32 = 16.0;

pub struct ComboBox {
    pub rect: Rect, pub header: Option<String>, pub placeholder: String, pub items: Vec<String>, pub selected: Option<usize>,
    /// 显式宽度（0 = 自动：MinWidth 与内容取大）
    pub width: f32, pub min_width: f32, pub enabled: bool,
    over: bool, pressed: bool, focused: bool, kbd: bool,
    open: bool, t_open: f64, kbd_open: bool, hl: Option<usize>, pressed_item: Option<usize>,
    /// 可见区域（页面局部坐标，场景给出）：浮层按 ArrangePopup 夹在其中
    vp: Rect, met: Met,
    /// 浮层宽（按条目文字测得，measure 时更新）
    popup_w: f32,
    /// 收起动画开始时刻；下拉列表滚动偏移、滚轮平滑滚动 (起点, 终点, 开始时刻)、滚动条及其过渡结束时刻；下拉箭头 AnimatedIcon 状态
    closing: Option<f64>, dscroll: f32, dsmooth: Option<(f32, f32, f64)>, dbar: ScrollBar, bar_until: f64, glyph: IconState,
    /// 可编辑模式（IsEditable）：EditableText 文本框 + DropDownOverlay 下拉按钮（:580-581）；custom：不在列表里的自定义值（SelectedItem 设为列表外的值）
    pub editable: bool, ed: LineEdit, over_text: bool, over_ov: bool, pressed_ov: bool, pub custom: Option<String>,
    /// TextSubmitted 待页面处理的文字；交给场景的请求（对话框）
    submitted: Option<String>, request: Option<Request>,
    /// 输入时的查找结果（SetSearchResultIndex）：提交时有结果就直接选中该项（不触发 TextSubmitted）；提交前的值（拒绝时恢复）；输入法组字串（显示在插入点处）
    search: Option<usize>, prev_value: (Option<usize>, Option<String>), comp: Option<(String, usize)>,
    /// 下拉浮层的 ThemeShadow（ComboBox_Partial.cpp:1659 ApplyElevationEffect，层级 0 → Translation.Z 32）模糊结果缓存
    shadow: [crate::shadow::ShadowCache; 2],
    /// 新框架（fluent::app 的 select）用的选项：
    /// no_close_anim —— 收起时浮层直接消失（实机上官方 ComboBox 选中后下拉立即消失；模板 Closed 状态虽写了 SplitCloseThemeAnimation（:523-527），按实测不做）；
    /// below —— 浮层放在面板下方（框架扩展，非 ComboBox 原有行为）；max_drop_h —— 覆盖 MaxDropDownHeight；
    /// touch —— 触屏打开：下拉项用 TouchInputMode 的边距 ComboBoxItemThemeTouchPadding（模板 InputModeStates，:742-749）
    pub no_close_anim: bool, pub below: bool, pub max_drop_h: Option<f32>, pub touch: bool,
    /// 下拉项右侧的次要文字（框架扩展）：与 items 一一对应，可以比 items 短
    pub notes: Vec<String>,
    /// 贴着输入框、和输入框一样宽（框架扩展，与 below 一起用）；放不下的文字省略中间一段，不加宽浮层
    pub attach: bool,
    /// 列表最下面一行说明，以及前面要不要转圈（框架扩展）
    pub foot: Option<(String, bool)>,
    ring: crate::progress::ProgressRing,
    /// 省略以后的条目文字，与 items 一一对应；键是条目、次要文字和宽度
    fitted: Vec<String>, fitted_key: u64,
    /// 按下选中项的时刻：SelectedPressed 状态 PillTransform.ScaleY → ComboBoxItemPillMinScale（:725-728）
    press_t: f64,
}

impl ComboBox {
    pub fn new(header: Option<&str>, placeholder: &str, items: &[&str]) -> ComboBox {
        ComboBox { rect: Rect::default(), header: header.map(|s| s.to_string()), placeholder: placeholder.into(), items: items.iter().map(|s| s.to_string()).collect(), selected: None,
            width: 0.0, min_width: 0.0, enabled: true, over: false, pressed: false, focused: false, kbd: false, open: false, t_open: 0.0, kbd_open: false, hl: None, pressed_item: None,
            vp: Rect::new(-1e5, -1e5, 2e5, 2e5), met: Met::default(), popup_w: 0.0,
            closing: None, dscroll: 0.0, dsmooth: None, dbar: ScrollBar::new(true), bar_until: 0.0, glyph: IconState::new(),
            editable: false, ed: LineEdit::new(), over_text: false, over_ov: false, pressed_ov: false, custom: None, submitted: None, request: None, shadow: Default::default(), search: None, prev_value: (None, None), comp: None,
            no_close_anim: false, below: false, max_drop_h: None, touch: false, notes: Vec::new(), press_t: -10.0,
            attach: false, foot: None, ring: crate::progress::ProgressRing::new(true), fitted: Vec::new(), fitted_key: 0 }
    }
    pub fn is_open(&self) -> bool { self.open }
    /// 当前值的文字：选中项，或可编辑模式下的自定义值
    pub fn value_text(&self) -> String { self.selected_text().map(|s| s.to_string()).or(self.custom.clone()).unwrap_or_default() }
    /// SelectedIndex 赋值（可编辑模式下文本框同步为该项文字）
    pub fn select_index(&mut self, i: usize) { if i < self.items.len() { self.selected = Some(i); self.custom = None; self.sync_text(); } }
    fn sync_text(&mut self) { if self.editable { let t = self.value_text(); self.ed.set_text(&t); self.ed.caret_to_end(); } }
    /// TextSubmitted：页面取走提交的文字后，调用 accept（选中同名项或作为自定义值）或 reject（文字恢复为当前值），并可请求对话框
    pub fn take_submitted(&mut self) -> Option<String> { self.submitted.take() }
    pub fn accept(&mut self, t: &str) {
        match self.items.iter().position(|x| x == t) { Some(i) => { self.selected = Some(i); self.custom = None; } None => { self.selected = None; self.custom = Some(t.to_string()); } }
        self.sync_text();
    }
    /// 拒绝提交的文字：值恢复为提交前，文字同步
    pub fn reject(&mut self) { self.selected = self.prev_value.0; self.custom = self.prev_value.1.clone(); self.sync_text(); }
    pub fn request_dialog(&mut self, content: &'static str, close: &'static str) { self.request = Some(Request::Dialog { content, close }); }
    /// headless：把文字放进文本框（模拟输入）
    pub fn set_edit_text(&mut self, t: &str) { self.ed.set_text(t); self.ed.caret_to_end(); }
    /// DropDownOverlay（Width 30、Margin 4、HorizontalAlignment Right，第 1 列，:581）
    fn ov_rect(&self) -> Rect { let f = self.face(); Rect::new(f.right() - 4.0 - 30.0, f.y + 4.0, 30.0, (f.h - 8.0).max(0.0)) }
    /// EditableText 的文字区（ContentElement：Margin = 边框、Padding = ComboBoxEditableTextPadding）
    fn text_area(&self) -> Rect {
        let (f, m) = (self.face(), self.met);
        Rect::new(f.x + m.ebt[0] + m.epad[0], f.y + m.ebt[1] + m.epad[1], (f.w - m.ebt[0] - m.ebt[2] - m.epad[0] - m.epad[2]).max(0.0), m.lh)
    }
    /// EditableText 的 CommonStates（ComboBoxTextBoxStyle：Disabled > Focused > PointerOver > Normal）
    fn tstate(&self) -> &'static str { if !self.enabled { "Disabled" } else if self.focused { "Focused" } else if self.over_text { "PointerOver" } else { "Normal" } }
    /// EditableModeStates（:529-557）：文本框焦点 × 下拉按钮悬停 / 按下
    fn estate(&self) -> &'static str {
        let (ov, pr) = (self.over_ov, self.pressed_ov && self.over_ov);
        match (self.focused, pr, ov) { (true, true, _) => "TextBoxFocusedOverlayPressed", (true, false, true) => "TextBoxFocusedOverlayPointerOver", (true, _, _) => "TextBoxFocused",
            (false, true, _) => "TextBoxOverlayPressed", (false, false, true) => "TextBoxOverlayPointerOver", _ => "TextBoxUnfocused" }
    }
    /// EditableText 元素属性：状态 Setter（ComboBoxTextBoxStyle）> 模板值（TemplateBinding → TextBox 默认样式；BorderBrush 本地值 Transparent，:580）
    fn tprop(&self, cx: &Ctx, el: &str, p: &str) -> Val {
        if let Some(v) = state_setter(CBT, &[self.tstate()], &format!("{el}.{p}")) { return self.eval_tb(cx, v); }
        let key = match (el, p) {
            ("BorderElement", "Background") => "TextControlBackground", ("BorderElement", "BorderBrush") => return Val::None,
            ("BorderElement", "BorderThickness") => "TextControlBorderThemeThickness", ("ContentElement", "Foreground") => "TextControlForeground",
            _ => "TextControlPlaceholderForeground",
        };
        cx.res.get(key).map(Val::R).unwrap_or(Val::None)
    }
    fn eval_tb(&self, cx: &Ctx, v: &'static str) -> Val {
        if v.starts_with("{Binding") { if let Some(i) = v.find("TargetNullValue={ThemeResource ") { let k = &v[i + 31..]; let k = &k[..k.find('}').unwrap_or(k.len())]; return cx.res.get(k).map(Val::R).unwrap_or(Val::None); } return Val::None; }
        ev(cx, CBT, Some(v))
    }
    fn blink_on(&self, cx: &Ctx) -> bool {
        if cx.blink_ms == 0 || cx.blink_ms == u32::MAX { return true; }
        (((cx.now - self.ed.blink0).max(0.0) * 1000.0 / cx.blink_ms as f64) as u64) % 2 == 0
    }
    /// 输入时查找（ComboBox::ProcessSearch，ComboBox_Partial.cpp:3940-4010；SearchItemSourceIndex :4012-4125）：文字非空时从第 0 项起找
    /// 去掉前导空格后以该文字开头（忽略大小写）的第一项；退格只找完全相同的项。找到且是输入字符时自动补全：文字换成该项，补出的部分选中。
    /// 下拉打开时焦点项跟随并滚到可见。
    fn process_search(&mut self, exact: bool) {
        let t = self.ed.text.clone();
        if t.is_empty() { self.search = None; return; }
        let tl = t.to_lowercase();
        let found = self.items.iter().position(|it| { let s = it.trim_start().to_lowercase(); if exact { s == tl } else { s.starts_with(&tl) } });
        self.search = found;
        if let Some(i) = found {
            if !exact && self.items[i].trim_start().len() >= t.len() {
                let item = self.items[i].trim_start().to_string();
                self.ed.set_text(&item);
                self.ed.anchor = t.len().min(item.len());
                self.ed.caret = item.len();
            }
            if self.open { self.hl = Some(i); self.reveal(i); }
        }
    }
    /// 提交（CommitRevertEditableSearch(false)，:2442-2560）：有查找结果 → 选中该项；否则文字有效（非空白）且与当前自定义值不同 → TextSubmitted，
    /// 并先按“未处理”的默认结果生效（完全相同的项则选中，否则作为自定义值）；页面处理时可 accept / reject（恢复提交前的值）。返回值是否变化。
    fn commit(&mut self) -> bool {
        if self.search.is_none() { self.process_search(true); }
        self.prev_value = (self.selected, self.custom.clone());
        if let Some(i) = self.search.take() {
            let ch = self.selected != Some(i) || self.custom.is_some();
            self.selected = Some(i); self.custom = None; self.sync_text();
            return ch;
        }
        let t = self.ed.text.clone();
        if t.trim().is_empty() || self.custom.as_deref() == Some(t.as_str()) { self.sync_text(); return false; }
        self.submitted = Some(t.clone());
        match self.items.iter().position(|x| *x == t) { Some(i) => { self.selected = Some(i); self.custom = None; } None => { self.selected = None; self.custom = Some(t); } }
        self.sync_text();
        true
    }
    /// 状态图用：直接设置交互状态
    pub fn demo(&mut self, over: bool, pressed: bool, focused: bool, kbd: bool) { self.over = over; self.pressed = pressed; self.focused = focused; self.kbd = kbd; }
    pub fn demo_open(&mut self, now: f64, kbd: bool) { self.focused = true; self.kbd = kbd; self.open_dd(now, kbd); }
    pub fn selected_text(&self) -> Option<&str> { self.selected.and_then(|i| self.items.get(i)).map(|s| s.as_str()) }
    fn face(&self) -> Rect { Rect::new(self.rect.x, self.rect.y + self.met.header_h, self.rect.w, self.met.face_h) }
    /// ComboBox::ChangeVisualState：CommonStates（Disabled > Pressed > PointerOver > Normal）与 FocusStates
    fn states(&self) -> (&'static str, &'static str) {
        let c = if !self.enabled { "Disabled" } else if self.pressed && self.over { "Pressed" } else if self.over { "PointerOver" } else { "Normal" };
        let f = if !self.focused || !self.enabled { "Unfocused" } else if self.open { "FocusedDropDown" } else if !self.kbd { "PointerFocused" } else if self.pressed { "FocusedPressed" } else { "Focused" };
        (c, f)
    }
    /// 元素属性：焦点组的动画（后开始的故事板）> 公共组的动画 > 模板值
    fn prop(&self, cx: &Ctx, el: &str, p: &str) -> Val {
        let (c, f) = self.states();
        if let Some(v) = state_anim(CB, &[f], el, p) { return self.eval_binding(cx, v); }
        match element_prop(CB, &[c], el, p) { Some(v) => self.eval_binding(cx, v), None => Val::None }
    }
    /// {Binding PlaceholderForeground, …, TargetNullValue={ThemeResource X}}：未设 PlaceholderForeground → 取 X
    fn eval_binding(&self, cx: &Ctx, v: &'static str) -> Val {
        if v.starts_with("{Binding") {
            if let Some(i) = v.find("TargetNullValue={ThemeResource ") { let k = &v[i + 31..]; let k = &k[..k.find('}').unwrap_or(k.len())]; return cx.res.get(k).map(Val::R).unwrap_or(Val::None); }
            return Val::None;
        }
        ev(cx, CB, Some(v))
    }
    fn item_state(&self, i: usize) -> &'static str {
        let sel = self.selected == Some(i);
        let (pr, ov) = (self.pressed_item == Some(i), self.hl == Some(i));
        match (sel, pr, ov) { (true, true, _) => "SelectedPressed", (true, false, true) => "SelectedPointerOver", (true, _, _) => "Selected", (false, true, _) => "Pressed", (false, false, true) => "PointerOver", _ => "Normal" }
    }
    fn iprop(cx: &Ctx, st: &'static str, el: &str, p: &str) -> Val { ev(cx, CBI, element_prop(CBI, &[st], el, p)) }
    /// 浮层几何：ArrangePopup + GetNonPannablePopupLayout（ComboBox_Partial.cpp:5178、:4768）的非触屏、项高相同时的结果——
    /// 放得下：选中项（无则第 0 项）中线对齐面板中线；放不下（内容高于 MaxDropDownHeight 或窗口）：浮层以面板为中心，
    /// 打开时滚动列表使选中项对齐面板；最后都夹到可见区域内。宽度不小于面板（DropDownContentMinWidth）、左对齐、右侧放不下时左移。
    fn geom(&self) -> Geom {
        let m = self.met;
        let s = m.scale.max(0.01);
        let face = self.face();
        let n = self.items.len() as f32;
        let content_h = m.pop_cm[1] + n * m.item_h + m.pop_cm[3];
        let max_h = self.max_drop_h.unwrap_or(m.max_h);
        if self.below {
            // 框架扩展：浮层在面板下方 4 DIP（下方放不下且上方更宽裕时放到上方），宽度与左对齐规则同下。attach：紧贴面板、宽度相同
            let (gap, lip) = if self.attach { (0.0, LIP) } else { (4.0, 0.0) };
            let foot = if self.foot.is_some() { FOOT_H } else { 0.0 };
            let edge = m.pop_bt[1] + m.pop_bt[3] + foot;
            let (below, above) = (self.vp.bottom() - face.bottom() - gap, face.y - gap - self.vp.y);
            let up = below < content_h.min(max_h - edge) + edge && above > below;
            let room = if up { above } else { below };
            let view_h = content_h.min((max_h.min(room) - edge).max(0.0));
            let h = view_h + edge + lip;
            let w = if self.attach { face.w } else { face.w.max(self.popup_w) };
            let mut x = face.x;
            if x + w > self.vp.right() { x = (self.vp.right() - w).max(self.vp.x); }
            let top = if up { face.y - gap - h + lip } else { face.bottom() + gap - lip };
            let rect = Rect::new(lr(x, s), lr(top, s), lr(w, s), lr(h, s));
            let shown = if up { Rect::new(rect.x, rect.y, rect.w, rect.h - lip) } else { Rect::new(rect.x, rect.y + lip, rect.w, rect.h - lip) };
            let view = Rect::new(rect.x + m.pop_bt[0], shown.y + m.pop_bt[1], (rect.w - m.pop_bt[0] - m.pop_bt[2]).max(0.0), view_h);
            return Geom { rect, view, content_h, max_scroll: (content_h - view_h).max(0.0), shown };
        }
        let inner_max = (max_h.min(self.vp.h) - m.pop_bt[1] - m.pop_bt[3]).max(0.0);
        let view_h = content_h.min(inner_max);
        let h = view_h + m.pop_bt[1] + m.pop_bt[3];
        let w = face.w.max(self.popup_w);
        let sel = self.selected.unwrap_or(0) as f32;
        let fc = face.y + face.h * 0.5;
        let top = if content_h <= view_h + 0.01 { fc - (m.pop_cm[1] + sel * m.item_h + m.item_h * 0.5) - m.pop_bt[1] } else { fc - h * 0.5 };
        let top = top.min(self.vp.bottom() - h).max(self.vp.y);
        let mut x = face.x;
        if x + w > self.vp.right() { x = (self.vp.right() - w).max(self.vp.x); }
        let rect = Rect::new(lr(x, s), lr(top, s), lr(w, s), lr(h, s));
        let view = Rect::new(rect.x + m.pop_bt[0], rect.y + m.pop_bt[1], (rect.w - m.pop_bt[0] - m.pop_bt[2]).max(0.0), view_h);
        Geom { rect, view, content_h, max_scroll: (content_h - view_h).max(0.0), shown: rect }
    }
    fn item_rect(&self, g: &Geom, i: usize) -> Rect {
        let m = self.met;
        Rect::new(g.view.x, lr(g.view.y - self.dscroll + m.pop_cm[1] + i as f32 * m.item_h, m.scale.max(0.01)), g.view.w, m.item_h)
    }
    fn item_at(&self, x: f32, y: f32) -> Option<usize> {
        let g = self.geom();
        if !g.view.contains(x, y) || (self.dbar.visible && self.dbar.rect.contains(x, y)) { return None; }
        (0..self.items.len()).find(|&i| self.item_rect(&g, i).contains(x, y))
    }
    fn open_dd(&mut self, now: f64, kbd: bool) {
        if self.items.is_empty() && self.foot.is_none() { return; }
        self.open = true; self.closing = None; self.t_open = now; self.kbd_open = kbd; self.pressed = false;
        self.hl = if kbd { Some(self.selected.unwrap_or(0)) } else { None };
        // 放不下时：滚动列表，使选中项的中线落在面板中线上（夹到可滚动范围内）
        self.dsmooth = None;
        self.dscroll = 0.0;
        let g = self.geom();
        if self.below { if let Some(i) = self.selected { self.reveal(i); } }
        else if g.max_scroll > 0.0 {
            let m = self.met;
            let face = self.face();
            let c = m.pop_cm[1] + self.selected.unwrap_or(0) as f32 * m.item_h + m.item_h * 0.5;
            self.dscroll = (c - (face.y + face.h * 0.5 - g.view.y)).clamp(0.0, g.max_scroll);
        }
        self.dbar.active_at = now;
    }
    fn close(&mut self, now: f64) {
        if self.open { self.closing = if self.no_close_anim { None } else { Some(now) }; }
        self.open = false; self.hl = None; self.pressed_item = None; self.dsmooth = None;
    }
    /// 展开 / 收起的可见带（页面局部 y 范围）与浮层不透明度（见 OPEN_MS 处的说明）
    fn band(&self, g: &Geom, now: f64, anim: bool) -> (f32, f32, f32) {
        let r = g.shown;
        let h = r.h.max(1e-3);
        let face = self.face();
        // 下方弹出：以靠近面板的那条边为展开中心（OffsetFromCenter = ±高 / 2）
        let fc = if self.below { if r.y >= face.bottom() { r.y } else { r.bottom() } } else { face.y + face.h * 0.5 };
        let off = (fc - (r.y + h * 0.5)).abs();
        let ease = |t: f64| crate::anim::bezier_ease(SPLIT_EASE, (t as f32).clamp(0.0, 1.0));
        // ClosedLength 未设：closedRatio 下的初始 / 最终缩放（偏移超过 maxOffset 时把裁剪推回元素内）
        let ratio_scale = |ratio: f32| { let max_off = h * (1.0 - ratio) * 0.5; if off > max_off { (h * ratio * 0.5 - (h * 0.5 - off)) / h * 2.0 + ratio } else { ratio } };
        let full = (0.5 + off / h) * 2.0;
        let (sc, op) = match (self.open, self.closing) {
            (true, _) if anim => { let e = ease((now - self.t_open) / OPEN_MS); let s0 = ratio_scale(0.5); (s0 + (full - s0) * e, 1.0) }
            (false, Some(t)) if anim => {
                let e = ease((now - t) / CLOSE_MS);
                let s1 = ratio_scale(0.15);
                let fade = (now - t - (CLOSE_MS - FADE_MS)) / FADE_MS;
                (full + (s1 - full) * e, (1.0 - fade.clamp(0.0, 1.0)) as f32)
            }
            (true, _) => (full, 1.0),
            _ => (0.0, 0.0),
        };
        let half = h * sc * 0.5;
        ((fc - half).max(r.y), (fc + half).min(r.bottom()), op)
    }
    /// 面板内容（ContentPresenter）的不透明度：展开时 83 ms 内 1 → 0.5 并保持；收起时先为 0，后 83 ms 回到 1
    fn face_opacity(&self, now: f64, anim: bool) -> f32 {
        if !anim { return if self.open { 0.5 } else { 1.0 }; }
        if self.open { return (1.0 - 0.5 * ((now - self.t_open) / FADE_MS).clamp(0.0, 1.0)) as f32; }
        if let Some(t) = self.closing { return ((now - t - (CLOSE_MS - FADE_MS)) / FADE_MS).clamp(0.0, 1.0) as f32; }
        1.0
    }
    /// 滚轮平滑滚动推进
    fn tick_scroll(&mut self, now: f64) {
        if let Some((a, b, t0)) = self.dsmooth {
            let p = (((now - t0) / WHEEL_DUR) as f32).clamp(0.0, 1.0);
            self.dscroll = a + (b - a) * crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], p);
            if p >= 1.0 { self.dsmooth = None; }
        }
        let ms = self.geom().max_scroll;
        self.dscroll = self.dscroll.clamp(0.0, ms);
    }
    fn select(&mut self, i: usize) -> bool { let ch = self.selected != Some(i) || self.custom.is_some(); self.selected = Some(i); self.custom = None; self.sync_text(); ch }
    /// 焦点项滚到可见
    fn reveal(&mut self, i: usize) {
        let m = self.met;
        let g = self.geom();
        let (a, b) = (m.pop_cm[1] + i as f32 * m.item_h, m.pop_cm[1] + (i + 1) as f32 * m.item_h);
        if a < self.dscroll { self.dscroll = a; } else if b > self.dscroll + g.view.h { self.dscroll = b - g.view.h; }
        self.dscroll = self.dscroll.clamp(0.0, g.max_scroll);
        self.dsmooth = None;
    }
    /// 下拉列表滚动条（ScrollViewer 的竖向滚动条，VerticalScrollBarVisibility=Auto）
    fn sync_bar(&mut self) {
        let g = self.geom();
        self.dbar.visible = g.max_scroll > 0.5;
        self.dbar.viewport = g.view.h; self.dbar.extent = g.content_h; self.dbar.offset = self.dscroll;
        self.dbar.rect = Rect::new(g.view.right() - self.met.bar, g.view.y, self.met.bar, g.view.h);
    }
}

impl Control for ComboBox {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let fs = cx.res.v_num(sp(cx, CB, "FontSize")).unwrap_or(14.0);
        let (asc, _, lh0) = cx.fonts.line(fs, 400);
        let lh = lr_ceil(lh0, s);
        let hm = thick_k(cx, "ComboBoxTopHeaderMargin");
        // HeaderContentPresenter LineHeight=20（:569）
        let header_h = if self.header.is_some() { lr(hm[1] + 20.0 + hm[3], s) } else { 0.0 };
        let pad = thick_v(cx, sp(cx, CB, "Padding"));
        let bt = lr_thick(thick_v(cx, sp(cx, CB, "BorderThickness")), s);
        let face_h = lr((pad[1] + lh + pad[3]).max(num_k(cx, "ComboBoxMinHeight")), s);
        let ipad = if self.touch { thick_k(cx, "ComboBoxItemThemeTouchPadding") } else { thick_v(cx, sp(cx, CBI, "Padding")) };
        let item_h = lr(if self.attach { ATTACH_ITEM_H } else { ITEM_MARGIN[1] + ipad[1] + lh + ipad[3] + ITEM_MARGIN[3] }, s);
        let pop_bt = lr_thick(thick_k(cx, "ComboBoxDropdownBorderThickness"), s);
        let pop_cm = thick_k(cx, "ComboBoxDropdownContentMargin");
        let max_h = if self.attach { ATTACH_ROWS * item_h + pop_cm[1] + pop_cm[3] + pop_bt[1] + pop_bt[3] + if self.foot.is_some() { FOOT_H } else { 0.0 } }
            else { cx.res.v_num(sp(cx, CB, "MaxDropDownHeight")).unwrap_or(504.0) };
        let epad = thick_k(cx, "ComboBoxEditableTextPadding");
        let ebt = lr_thick(thick_k(cx, "TextControlBorderThemeThickness"), s);
        self.met = Met { fs, asc, lh, header_h, face_h, pad, bt, item_h, ipad, pop_bt, pop_cm, scale: s, max_h, bar: num_k(cx, "ScrollBarSize"), epad, ebt };
        let w = if self.width > 0.0 { self.width } else {
            let tw = self.items.iter().map(|t| cx.fonts.shape(t, fs, 400).width).chain(std::iter::once(cx.fonts.shape(&self.placeholder, fs, 400).width)).fold(0.0f32, f32::max);
            (lr_ceil(tw, s) + pad[0] + pad[2] + GLYPH_COL).max(num_k(cx, "ComboBoxThemeMinWidth")).max(self.min_width)
        };
        let hw = self.header.as_ref().map(|h| lr_ceil(cx.fonts.shape(h, fs, 400).width, s) + hm[0] + hm[2]).unwrap_or(0.0);
        let iw = self.items.iter().enumerate().map(|(i, t)| cx.fonts.shape(t, fs, 400).width + self.notes.get(i).filter(|n| !n.is_empty()).map(|n| NOTE_GAP + cx.fonts.shape(n, NOTE_FS, 400).width).unwrap_or(0.0)).fold(0.0f32, f32::max);
        if self.attach { self.fit(cx); }
        self.popup_w = lr_ceil(iw, s) + ipad[0] + ipad[2] + ITEM_MARGIN[0] + ITEM_MARGIN[2] + pop_bt[0] + pop_bt[2];
        (lr(w.max(if self.width > 0.0 { 0.0 } else { hw }), s), header_h + face_h)
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn set_viewport(&mut self, vp: Rect) { self.vp = vp; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let m = self.met;
        let r = self.rect;
        // 标题（ComboBoxHeaderForeground；Disabled：ComboBoxHeaderForegroundDisabled），按控件裁剪
        if let Some(h) = &self.header {
            let hc = color_v(cx, self.prop(cx, "HeaderContentPresenter", "Foreground"));
            let hm = thick_k(cx, "ComboBoxTopHeaderMargin");
            let sh = cx.fonts.shape(h, m.fs, 400);
            let (a, _, l0) = cx.fonts.line(m.fs, 400);
            cx.fonts.draw(cv, &sh, r.x + hm[0], lr(r.y + hm[1] + (20.0 - l0) * 0.5, s) + a, hc, Some(r));
        }
        let face = self.face();
        let bg = brush_v(cx, self.prop(cx, "Background", "Background"));
        let bb = brush_v(cx, self.prop(cx, "Background", "BorderBrush"));
        let corner = corner_v(cx, sp(cx, CB, "CornerRadius"));
        // 键盘焦点（FocusStates Focused / FocusedPressed，:473-500）：HighlightBackground（Margin −4、2 DIP 焦点描边、圆角 7，:570）不透明，
        // 面板左侧的 Pill（ComboBoxItemPill 样式，Margin 1,0,0,0，:572）不透明
        let (_, fst) = self.states();
        let kfocus = !self.editable && (fst == "Focused" || fst == "FocusedPressed");
        if kfocus {
            let hb = brush_k(cx, "ComboBoxBackgroundFocused");
            let hbb = brush_k(cx, "ComboBoxBackgroundBorderBrushFocused");
            let hr = Rect::new(face.x - 4.0, face.y - 4.0, face.w + 8.0, face.h + 8.0);
            paint_border(cv, &BorderSpec { rect: hr, thickness: lr_thick(thick_k(cx, "ComboBoxBackgroundBorderThicknessFocused"), s), corner: corner_k(cx, "ComboBoxHiglightBorderCornerRadius"), background: hb.as_ref(), border: hbb.as_ref(), bg_outer: false });
        }
        paint_border(cv, &BorderSpec { rect: face, thickness: m.bt, corner, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        if kfocus {
            if let Some(pill) = brush_k(cx, "ComboBoxItemPillFillBrush") {
                let (pw, ph, pr) = (num_k(cx, "ComboBoxItemPillWidth"), num_k(cx, "ComboBoxItemPillHeight"), corner_k(cx, "ComboBoxItemPillCornerRadius")[0]);
                fill_rrect(cv, Rect::new(face.x + 1.0, lr(face.y + (face.h - ph) * 0.5, s), pw, ph), pr, &pill);
            }
        }
        if self.editable { self.paint_editable(cv, cx); return; }
        // 内容：选中项文字（ContentPresenter，Margin = Padding，竖直居中）或占位文字（PlaceholderTextBlock）
        let (txt, col) = match self.selected_text() {
            Some(t) => (t.to_string(), color_v(cx, self.prop(cx, "ContentPresenter", "Foreground"))),
            None => (self.placeholder.clone(), color_v(cx, self.prop(cx, "PlaceholderTextBlock", "Foreground"))),
        };
        let fo = self.face_opacity(cx.now, cx.anim);
        let col = if fo < 1.0 { (((col >> 24) as f32 * fo).round() as u32) << 24 | (col & 0x00FF_FFFF) } else { col };
        if !txt.is_empty() && col >> 24 != 0 {
            let sh = cx.fonts.shape(&txt, m.fs, 400);
            let area = Rect::new(face.x + m.pad[0], face.y, (face.w - GLYPH_COL - m.pad[0]).max(0.0), face.h);
            let ty = lr(face.y + m.pad[1] + (face.h - m.pad[1] - m.pad[3] - m.lh) * 0.5, s);
            cx.fonts.draw(cv, &sh, lr(area.x, s), ty + m.asc, col, Some(area));
        }
        self.paint_glyph(cv, cx);
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect).b(self.enabled).b(self.over).b(self.pressed).b(self.focused).b(self.kbd).b(self.open).b(self.closing.is_some()).u(self.selected.map(|i| i as u64 + 1).unwrap_or(0))
            .u(self.hl.map(|i| i as u64 + 1).unwrap_or(0)).u(self.pressed_item.map(|i| i as u64 + 1).unwrap_or(0)).f(self.dscroll).f(self.glyph.progress());
        // 可见区域只影响浮层位置：打开时才写进指纹（否则滚动时每帧都算“变了”）
        if self.open { v.r(self.vp); self.dbar.vis(v, cx); }
        if self.editable {
            if let Some((c, k)) = &self.comp { v.s(c).u(*k as u64); }
            v.b(true).s(&self.ed.text).u(self.ed.caret as u64).u(self.ed.anchor as u64).f(self.ed.scroll).b(self.over_text).b(self.over_ov).b(self.pressed_ov);
            if self.focused && cx.blink_ms != 0 && cx.blink_ms != u32::MAX { v.u((((cx.now - self.ed.blink0).max(0.0) * 1000.0 / cx.blink_ms as f64) as u64) % 2); }
        }
        if let Some(h) = &self.header { v.s(h); }
        v.s(&self.placeholder);
        for t in &self.items { v.s(t); }
        v.anim(self.animating(cx.now), cx.now);
    }
    fn animating(&self, now: f64) -> bool {
        (self.open && now - self.t_open < OPEN_MS + 0.02) || self.closing.is_some() || self.dsmooth.is_some() || self.glyph.animating(now) || (self.open && now < self.bar_until)
    }
    fn interactive(&self) -> bool { true }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) {
        // 可编辑：Tab 进来时全选文字（TextBox 获得键盘焦点）；失焦时取消选区与拖选
        if self.editable && f && !self.focused { if kbd { self.ed.anchor = 0; self.ed.caret = self.ed.text.len(); } self.ed.blink0 = now; }
        if !f { self.ed.drag = false; self.ed.anchor = self.ed.caret; self.comp = None; }
        // 可编辑：失焦时提交（ComboBox::OnLostFocus → CommitRevertEditableSearch(false)，:2378-2392），值变了就请场景执行激活（页面钩子）
        if !f && self.focused && self.editable && self.enabled && self.ed.text != self.value_text() && self.commit() { self.request = Some(Request::Activate); }
        self.focused = f; self.kbd = kbd; if !f { self.close(now); }
    }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; if !e { self.open = false; self.closing = None; self.hl = None; } }
    fn hit(&self, x: f32, y: f32) -> bool { self.face().contains(x, y) }
    fn take_request(&mut self) -> Option<Request> { self.request.take() }
    fn caret_rect(&self, cx: &Ctx) -> Option<Rect> {
        if !self.editable || !self.focused { return None; }
        let a = self.text_area();
        let (t, k) = match &self.comp { Some((c, cur)) => { let p = self.ed.caret.min(self.ed.text.len()); (format!("{}{}{}", &self.ed.text[..p], c, &self.ed.text[p..]), p + c.char_indices().nth(*cur).map(|(i, _)| i).unwrap_or(c.len())) } None => (self.ed.text.clone(), self.ed.caret) };
        let sh = cx.fonts.shape(&t, self.met.fs, 400);
        Some(Rect::new(a.x - self.ed.scroll + caret_x(&sh, k), a.y, 1.0, self.met.lh))
    }
    fn wants_blink(&self) -> bool { self.editable && self.focused }
    fn ibeam(&self, _cx: &Ctx, x: f32, y: f32) -> bool { self.editable && self.face().contains(x, y) && !self.ov_rect().contains(x, y) }
    fn bounds(&self) -> Rect { crate::vis::inflate(self.rect, 4.0) }
    /// 浮层矩形含 ThemeShadow 伸出的范围（DropShadowRecipe Insets）
    fn popup(&self) -> Option<Rect> {
        if !(self.open || self.closing.is_some()) { return None; }
        let r = self.geom().shown;
        let i = crate::shadow::recipe(crate::shadow::elevation_z(0), crate::res::Theme::Dark).insets;
        Some(Rect::new(r.x - i[0] - 1.0, r.y - i[1] - 1.0, r.w + i[0] + i[2] + 2.0, r.h + i[1] + i[3] + 2.0))
    }
    /// 收起动画期间不再拦截输入（点别处照常生效）
    fn popup_modal(&self) -> bool { self.open }
    fn paint_popup(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if let Some(t) = self.closing { if !cx.anim || cx.now - t >= CLOSE_MS { self.closing = None; } }
        if !self.open && self.closing.is_none() { return; }
        self.tick_scroll(cx.now);
        let s = cx.scale;
        let m = self.met;
        let g = self.geom();
        let p = g.rect;
        // 展开 / 收起：以面板中线为中心纵向裁剪（SplitOpen / SplitCloseThemeAnimation，见 OPEN_MS 处）
        let (v0, v1, pop_op) = self.band(&g, cx.now, cx.anim);
        if pop_op <= 0.0 { return; }
        let clip = [(p.x * s).floor() as i32, (v0 * s).floor() as i32, (p.right() * s).ceil() as i32, (v1 * s).ceil() as i32];
        if clip[2] <= clip[0] || clip[3] <= clip[1] { return; }
        // 先画进以可见带为边界的离屏画布（边界即裁剪），再合成；画布像素 = 局部坐标 × s − off
        let mut c = Canvas::new((clip[2] - clip[0]) as u32, (clip[3] - clip[1]) as u32, s);
        c.off = (clip[0] as f32, clip[1] as f32);
        let bg = brush_k(cx, "ComboBoxDropDownBackground");
        let bb = brush_k(cx, "ComboBoxDropDownBorderBrush");
        paint_border(&mut c, &BorderSpec { rect: p, thickness: m.pop_bt, corner: corner_k(cx, "OverlayCornerRadius"), background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        self.paint_items(&mut c, cx, &g, clip);
        // ThemeShadow：画在浮层之下，形状随展开 / 收起的可见带变化，淡出时一起淡出
        let band = Rect::new(p.x, v0, p.w, (v1 - v0).max(0.0));
        let corner = corner_k(cx, "OverlayCornerRadius")[0];
        crate::shadow::paint(cv, band, corner, crate::shadow::elevation_z(0), cx.res.theme, pop_op, &mut self.shadow);
        if pop_op < 1.0 { cv.composite(&c, clip[0] as f32, clip[1] as f32, 1.0, pop_op); }
        else { cv.blend_from(&c, 0, 0, clip[0] - cv.off.0 as i32, clip[1] - cv.off.1 as i32, clip[2] - clip[0], clip[3] - clip[1]); }
    }
    fn wheel(&mut self, x: f32, y: f32, delta: f32, _horiz: bool, cx: &Ctx) -> bool {
        if !self.open { return false; }
        let g = self.geom();
        if !g.shown.contains(x, y) { return true; }
        if g.max_scroll <= 0.0 { return true; }
        let base = self.dsmooth.map(|d| d.1).unwrap_or(self.dscroll);
        let to = (base - delta * crate::scroll::WHEEL_LINES * crate::scroll::LINE).clamp(0.0, g.max_scroll);
        self.dbar.active_at = cx.now;
        if cx.anim { self.dsmooth = Some((self.dscroll, to, cx.now)); } else { self.dscroll = to; self.dsmooth = None; }
        true
    }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        if !self.enabled { return false; }
        if self.open { self.tick_scroll(cx.now); self.sync_bar(); }
        match *e {
            Input::Move(x, y) => {
                self.over = self.face().contains(x, y);
                if self.editable {
                    self.over_ov = self.ov_rect().contains(x, y);
                    self.over_text = self.over && !self.over_ov;
                    if self.ed.drag {
                        let a = self.text_area();
                        let sh = cx.fonts.shape(&self.ed.text, self.met.fs, 400);
                        self.ed.caret = hit_index(&sh, x - (a.x - self.ed.scroll), self.ed.text.len());
                        self.ed.blink0 = cx.now;
                    }
                }
                if self.open {
                    if self.geom().shown.contains(x, y) { self.dbar.active_at = cx.now; }
                    if let Some(o) = self.dbar.input(e, cx) { self.dscroll = o; self.dsmooth = None; }
                    if self.dbar.capturing() { return false; }
                    let h = self.item_at(x, y);
                    if h.is_some() || !self.kbd_open { self.hl = h; }
                }
                false
            }
            Input::Down(x, y, _) => {
                if self.open {
                    if self.dbar.hit(cx, x, y) { if let Some(o) = self.dbar.input(e, cx) { self.dscroll = o; self.dsmooth = None; } return false; }
                    match self.item_at(x, y) { Some(i) => { self.pressed_item = Some(i); self.press_t = cx.now; } None => { if !self.geom().shown.contains(x, y) { self.close(cx.now); } } }
                    return false;
                }
                if self.editable {
                    // 下拉按钮（DropDownOverlay）开合下拉；文字区放置插入点、开始拖选（TextBox）
                    if self.ov_rect().contains(x, y) { self.pressed_ov = true; self.over_ov = true; return false; }
                    if self.face().contains(x, y) {
                        let a = self.text_area();
                        let sh = cx.fonts.shape(&self.ed.text, self.met.fs, 400);
                        let i = hit_index(&sh, x - (a.x - self.ed.scroll), self.ed.text.len());
                        self.ed.caret = i; self.ed.anchor = i; self.ed.drag = true; self.ed.blink0 = cx.now; self.kbd = false;
                    }
                    return false;
                }
                if self.face().contains(x, y) { self.pressed = true; self.kbd = false; }
                false
            }
            Input::Up(x, y) => {
                if self.dbar.capturing() { self.dbar.input(e, cx); return false; }
                if self.editable {
                    self.ed.drag = false;
                    if std::mem::take(&mut self.pressed_ov) && self.ov_rect().contains(x, y) && !self.open { self.open_dd(cx.now, false); return false; }
                }
                if self.open {
                    let r = match (self.pressed_item, self.item_at(x, y)) { (Some(a), Some(b)) if a == b => { let ch = self.select(a); self.close(cx.now); ch } _ => false };
                    self.pressed_item = None;
                    return r;
                }
                if self.pressed && self.face().contains(x, y) { self.open_dd(cx.now, false); }
                self.pressed = false;
                false
            }
            Input::Leave => { self.over = false; self.over_text = false; self.over_ov = false; self.dbar.input(e, cx); if !self.kbd_open { self.hl = None; } false }
            Input::Blur => { self.close(cx.now); self.pressed = false; false }
            // 键盘（ComboBox::OnKeyDownPrivate）：关闭时 ↑↓ 直接改选中，Enter / 空格 / F4 打开；打开时 ↑↓ 移动焦点项（滚到可见），Enter / 空格选中并关闭，Esc / F4 关闭
            Input::Key { vk, down: true, shift, ctrl } => {
                let n = self.items.len();
                // 可编辑、未打开：Enter 提交（TextSubmitted）、Esc 恢复文字、F4 打开、↑↓ 照常改选中，其余是文本编辑键
                if self.editable && !self.open {
                    match vk {
                        0x0D => return self.commit(),
                        0x1B => { self.search = None; self.sync_text(); return false; }
                        0x73 => { self.open_dd(cx.now, true); return false; }
                        0x26 | 0x28 => {}
                        _ => {
                            if self.focused && self.comp.is_none() {
                                let before = self.ed.text.clone();
                                self.ed.key(vk, shift, ctrl, host);
                                self.ed.blink0 = cx.now;
                                // 文字变了（退格、删除、粘贴…）：只找完全相同的项，不自动补全
                                if self.ed.text != before { self.process_search(true); }
                            }
                            return false;
                        }
                    }
                }
                if n == 0 { return false; }
                if self.open {
                    if self.editable && vk == 0x20 { return false; }
                    if self.editable && vk == 0x0D && self.hl.is_none() { self.close(cx.now); return self.commit(); }
                    match vk {
                        0x26 | 0x28 => {
                            let c = self.hl.unwrap_or(self.selected.unwrap_or(0));
                            let nx = if vk == 0x28 { (c + 1).min(n - 1) } else { c.saturating_sub(1) };
                            self.hl = Some(nx); self.kbd_open = true; self.reveal(nx);
                            false
                        }
                        0x0D | 0x20 => { let ch = self.hl.map(|i| self.select(i)).unwrap_or(false); self.close(cx.now); ch }
                        0x1B | 0x73 => { self.close(cx.now); false }
                        _ => false,
                    }
                } else {
                    match vk {
                        0x26 => { let c = self.selected.unwrap_or(0); self.select(c.saturating_sub(1)) }
                        0x28 => { let c = self.selected.map(|i| (i + 1).min(n - 1)).unwrap_or(0); self.select(c) }
                        0x0D | 0x20 | 0x73 => { self.open_dd(cx.now, true); false }
                        _ => false,
                    }
                }
            }
            Input::Char(c) => { if self.editable && self.focused && !c.is_control() && self.comp.is_none() { self.ed.insert(&c.to_string()); self.ed.blink0 = cx.now; self.process_search(false); } false }
            Input::Ime(ref t) => { if self.editable && self.focused { self.comp = None; self.ed.insert(t); self.ed.blink0 = cx.now; self.process_search(false); } false }
            // 输入法组字：组字串显示在插入点处（加下划线），上屏后才进文字
            Input::ImeComp(ref t, _, cur) => { if self.editable && self.focused { self.comp = if t.is_empty() { None } else { Some((t.clone(), cur)) }; self.ed.blink0 = cx.now; } false }
            _ => false,
        }
    }
}

impl ComboBox {
    /// 浮层里的条目与滚动条（ScrollViewer 视口内），画到画布 c（像素裁剪 clip）
    fn paint_items(&mut self, c: &mut Canvas, cx: &Ctx, g: &Geom, clip: [i32; 4]) {
        // 第一次排版时还不知道输入框最后有多宽（按默认的 200 量的）；照那个宽度省略，打开就只剩“…\…”，
        // 要等下一次构建才好（LetRecovery 补丁 0008）。宽度没变时 fit 直接返回
        if self.attach { self.fit(cx); }
        let s = cx.scale;
        let m = self.met;
        // ScrollViewer 视口：条目与滚动条再裁剪到视口
        let vv = [((g.view.x * s).round() as i32).max(clip[0]), ((g.view.y * s).round() as i32).max(clip[1]), ((g.view.right() * s).round() as i32).min(clip[2]), ((g.view.bottom() * s).round() as i32).min(clip[3])];
        if vv[2] > vv[0] && vv[3] > vv[1] {
            let mut vc = Canvas::new((vv[2] - vv[0]) as u32, (vv[3] - vv[1]) as u32, s);
            vc.off = (vv[0] as f32, vv[1] as f32);
            let icorner = corner_v(cx, sp(cx, CBI, "CornerRadius"));
            let (pw, ph, pr) = (num_k(cx, "ComboBoxItemPillWidth"), num_k(cx, "ComboBoxItemPillHeight"), corner_k(cx, "ComboBoxItemPillCornerRadius")[0]);
            let ibt = lr_thick(thick_v(cx, sp(cx, CBI, "BorderThickness")), s);
            for i in 0..self.items.len() {
                let ir = self.item_rect(&g, i);
                if ir.bottom() < g.view.y || ir.y > g.view.bottom() { continue; }
                let st = self.item_state(i);
                let lr_ = Rect::new(ir.x + ITEM_MARGIN[0], ir.y + ITEM_MARGIN[1], (ir.w - ITEM_MARGIN[0] - ITEM_MARGIN[2]).max(0.0), (ir.h - ITEM_MARGIN[1] - ITEM_MARGIN[3]).max(0.0));
                let ibg = brush_v(cx, Self::iprop(cx, st, "LayoutRoot", "Background"));
                let ibb = brush_v(cx, Self::iprop(cx, st, "LayoutRoot", "BorderBrush"));
                paint_border(&mut vc, &BorderSpec { rect: lr_, thickness: ibt, corner: icorner, background: ibg.as_ref(), border: ibb.as_ref(), bg_outer: true });
                // 选中指示条 Pill（Selected* 状态 Opacity 1；左对齐、竖直居中，ComboBoxItemPill :349；资源管理器的列表没有）；
                // SelectedPressed：PillTransform.ScaleY 在 ComboBoxItemScaleAnimationDuration 内按 KeySpline 0,0,0,1 缩到 ComboBoxItemPillMinScale（:725-728），中心不动
                if st.starts_with("Selected") && !self.attach {
                    let k = if st == "SelectedPressed" { self.pill_scale(cx) } else { 1.0 };
                    let h = ph * k;
                    if let Some(pill) = brush_k(cx, "ComboBoxItemPillFillBrush") { fill_rrect(&mut vc, Rect::new(lr_.x, lr_.y + (lr_.h - h) * 0.5, pw, h), pr, &pill); }
                }
                let fg = color_v(cx, Self::iprop(cx, st, "ContentPresenter", "Foreground"));
                let sh = cx.fonts.shape(self.fitted.get(i).filter(|_| self.attach).unwrap_or(&self.items[i]), m.fs, 400);
                let ty = lr(lr_.y + m.ipad[1] + (lr_.h - m.ipad[1] - m.ipad[3] - m.lh) * 0.5, s);
                // 次要文字靠右，用次要文字颜色；两者放不下时条目文字在它左边截断
                let mut tclip = lr_;
                if let Some(note) = self.notes.get(i).filter(|n| !n.is_empty()) {
                    let ns = cx.fonts.shape(note, NOTE_FS, 400);
                    let nx = lr_.right() - m.ipad[2] - ns.width;
                    let (na, _, nl) = cx.fonts.line(NOTE_FS, 400);
                    let nc = crate::app::draw::col(cx, "TextFillColorSecondaryBrush", 0x9E000000);
                    cx.fonts.draw(&mut vc, &ns, lr(nx, s), lr(lr_.y + (lr_.h - nl) * 0.5, s) + na, nc, Some(lr_));
                    tclip = Rect::new(lr_.x, lr_.y, (nx - NOTE_GAP * 0.5 - lr_.x).max(0.0), lr_.h);
                }
                cx.fonts.draw(&mut vc, &sh, lr(lr_.x + m.ipad[0], s), ty + m.asc, fg, Some(tclip));
                // 键盘打开时焦点项显示系统焦点框（ComboBoxItem：UseSystemFocusVisuals=True，FocusVisualMargin=-3，:608-609）
                if self.kbd_open && self.hl == Some(i) { paint_focus(&mut vc, cx, lr_, [-3.0; 4], icorner); }
            }
            self.sync_bar();
            self.bar_until = self.dbar.busy_until(cx);
            self.dbar.paint(&mut vc, cx);
            c.blend_from(&vc, 0, 0, vv[0] - clip[0], vv[1] - clip[1], vv[2] - vv[0], vv[3] - vv[1]);
        }
        self.paint_foot(c, cx, g);
    }
    /// 最下面一行说明：转圈和次要文字
    fn paint_foot(&mut self, c: &mut Canvas, cx: &Ctx, g: &Geom) {
        let Some((text, busy)) = &self.foot else { return };
        let s = cx.scale;
        let r = Rect::new(g.view.x, g.view.bottom(), g.view.w, FOOT_H);
        if !self.items.is_empty() { c.fill_rect(Rect::new(r.x, r.y, r.w, 1.0 / s), crate::app::draw::col(cx, "DividerStrokeColorDefaultBrush", 0x0F000000)); }
        let mut x = r.x + ITEM_MARGIN[0] + self.met.ipad[0];
        if *busy {
            self.ring.size = Some(FOOT_RING);
            self.ring.rect = Rect::new(lr(x, s), lr(r.y + (r.h - FOOT_RING) * 0.5, s), FOOT_RING, FOOT_RING);
            self.ring.paint(c, cx);
            x += FOOT_RING + 10.0;
        }
        let color = crate::app::draw::col(cx, "TextFillColorSecondaryBrush", 0x9E000000);
        crate::app::draw::text_ellipsis(c, cx, text, x, r.y, r.h, (r.right() - 16.0 - x).max(0.0), NOTE_FS, 400, color);
    }
    /// 贴着输入框时先算好每一项显示什么：放不下就省略中间一段
    fn fit(&mut self, cx: &Ctx) {
        let mut v = V::default();
        v.f(self.width).f(cx.scale);
        for t in self.items.iter().chain(&self.notes) { v.s(t); }
        if v.key() == self.fitted_key && self.fitted.len() == self.items.len() { return; }
        self.fitted_key = v.key();
        let m = self.met;
        let room = self.width - m.pop_bt[0] - m.pop_bt[2] - ITEM_MARGIN[0] - ITEM_MARGIN[2] - m.ipad[0] - m.ipad[2];
        self.fitted = self.items.iter().enumerate().map(|(i, t)| {
            let note = self.notes.get(i).filter(|n| !n.is_empty()).map_or(0.0, |n| NOTE_GAP + cx.fonts.shape(n, NOTE_FS, 400).width);
            crate::app::draw::middle_ellipsis(t, &|t| cx.fonts.shape(t, m.fs, 400).width <= room - note)
        }).collect();
    }
    /// SelectedPressed 时 Pill 的 ScaleY（1 → ComboBoxItemPillMinScale）
    fn pill_scale(&self, cx: &Ctx) -> f32 {
        let min = num_k(cx, "ComboBoxItemPillMinScale");
        let dur = match cx.res.get("ComboBoxItemScaleAnimationDuration") { Some(R::Str(d)) => crate::anim::parse_duration(d).unwrap_or(0.0), _ => 0.0 };
        if !cx.anim || dur <= 0.0 { return min; }
        let p = (((cx.now - self.press_t) / dur) as f32).clamp(0.0, 1.0);
        1.0 + (min - 1.0) * crate::anim::bezier_ease([0.0, 0.0, 0.0, 1.0], p)
    }
    // ── 给 fluent::app 的 select 用：浮层作为独立的合成层（展开动画只改合成裁剪 / 不透明度，不重画） ──
    /// 浮层是否可见
    pub fn popup_live(&self) -> bool { self.open || self.closing.is_some() }
    /// 收起动画结束后清掉 closing（每帧由宿主调用）
    pub fn tick_close(&mut self, now: f64, anim: bool) { if let Some(t) = self.closing { if !anim || now - t >= CLOSE_MS { self.closing = None; } } }
    /// (浮层矩形, 当前可见带 y0..y1, 不透明度, 圆角)，页面局部坐标
    pub fn popup_layer(&self, cx: &Ctx) -> Option<(Rect, f32, f32, f32, f32)> {
        let live = self.open || self.closing.map(|t| cx.anim && cx.now - t < CLOSE_MS).unwrap_or(false);
        if !live { return None; }
        let g = self.geom();
        let (v0, v1, op) = self.band(&g, cx.now, cx.anim);
        Some((g.rect, v0, v1, op, corner_k(cx, "OverlayCornerRadius")[0]))
    }
    /// 浮层内容的指纹（条目状态、滚动、滚动条、Pill 动画）
    pub fn popup_vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.geom().rect).u(self.selected.map(|i| i as u64 + 1).unwrap_or(0)).u(self.hl.map(|i| i as u64 + 1).unwrap_or(0)).u(self.pressed_item.map(|i| i as u64 + 1).unwrap_or(0))
            .b(self.kbd_open).f(self.dscroll).b(self.touch);
        self.dbar.vis(v, cx);
        for t in self.items.iter().chain(&self.notes) { v.s(t); }
        if let Some((text, busy)) = &self.foot { v.s(text); if *busy { v.t(cx.now); } }
        if (self.pressed_item.is_some() && self.pressed_item == self.selected && cx.now - self.press_t < 0.2) || self.dsmooth.is_some() || (self.open && cx.now < self.bar_until) { v.t(cx.now); }
    }
    pub fn popup_animating(&self, now: f64) -> bool {
        (self.open && self.foot.as_ref().is_some_and(|f| f.1)) || (self.open && now - self.t_open < OPEN_MS + 0.02) || self.closing.is_some() || self.dsmooth.is_some() || (self.open && now < self.bar_until)
            || (self.pressed_item.is_some() && self.pressed_item == self.selected && now - self.press_t < 0.2)
    }
    /// 把整个浮层（不含背景与阴影：亚克力底与 ThemeShadow 由合成器给）画到 cv（cv 的坐标系 = 页面局部坐标）
    pub fn paint_popup_layer(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let m = self.met;
        self.tick_scroll(cx.now);
        let g = self.geom();
        let p = g.rect;
        let bb = brush_k(cx, "ComboBoxDropDownBorderBrush");
        paint_border(cv, &BorderSpec { rect: p, thickness: m.pop_bt, corner: corner_k(cx, "OverlayCornerRadius"), background: None, border: bb.as_ref(), bg_outer: false });
        let clip = [(p.x * s).floor() as i32, (p.y * s).floor() as i32, (p.right() * s).ceil() as i32, (p.bottom() * s).ceil() as i32];
        let mut c = Canvas::new((clip[2] - clip[0]).max(1) as u32, (clip[3] - clip[1]).max(1) as u32, s);
        c.off = (clip[0] as f32, clip[1] as f32);
        self.paint_items(&mut c, cx, &g, clip);
        cv.blend_from(&c, 0, 0, clip[0] - cv.off.0 as i32, clip[1] - cv.off.1 as i32, clip[2] - clip[0], clip[3] - clip[1]);
    }
    /// 触屏在浮层里拖动：滚动列表，返回实际滚动量
    pub fn pan_popup(&mut self, dy: f32) -> f32 {
        if !self.open { return 0.0; }
        let ms = self.geom().max_scroll;
        let b = self.dscroll;
        self.dscroll = (self.dscroll + dy).clamp(0.0, ms);
        self.dsmooth = None;
        self.dscroll - b
    }
    /// 打开时焦点项（键盘移动 / 打字跳转用）
    pub fn set_highlight(&mut self, i: Option<usize>, kbd: bool) { self.hl = i; if kbd { self.kbd_open = true; } if let Some(i) = i { self.reveal(i); } }
    pub fn highlight(&self) -> Option<usize> { self.hl }
    pub fn open_now(&mut self, now: f64, kbd: bool) { self.open_dd(now, kbd); }
    pub fn close_now(&mut self, now: f64) { self.close(now); }
    pub fn set_index(&mut self, i: usize) -> bool { self.select(i) }
    pub fn face_rect(&self) -> Rect { self.face() }
    pub fn scroll_offset(&self) -> f32 { self.dscroll }
    /// 第 i 项现在显示成什么（测试用）
    #[cfg(test)]
    pub(crate) fn fitted_text(&self, i: usize) -> String { self.fitted.get(i).cloned().unwrap_or_default() }
    /// 浮层看得见的部分（测试用）
    #[cfg(test)]
    pub(crate) fn popup_shown(&self) -> Rect { self.geom().shown }
    /// 贴着输入框打开时，在它的哪一边
    pub fn joined(&self) -> Option<crate::controls::Joined> {
        use crate::controls::Joined;
        if !self.attach || !self.open { return None; }
        Some(if self.geom().shown.y >= self.face().bottom() - 1.0 { Joined::Below } else { Joined::Above })
    }
    /// 下拉箭头：AnimatedIcon（AnimatedChevronDownSmallVisualSource，12×12，Margin 0,0,14,0，竖直居中，:582）；
    /// 状态来自视觉状态 Setter DropDownGlyph.(controls:AnimatedIcon.State)（PointerOver / Pressed，:427 等），前景 ComboBoxDropDownGlyphForeground
    ///（可编辑模式的焦点态改用 EditableModeStates 的 Setter，:530-546）
    fn paint_glyph(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let face = self.face();
        let mut gc = color_v(cx, self.prop(cx, "DropDownGlyph", "Foreground"));
        if self.editable { if let Some(v) = state_setter(CB, &[self.estate()], "DropDownGlyph.Foreground") { gc = color_v(cx, ev(cx, CB, Some(v))); } }
        let gr = Rect::new(lr(face.right() - 14.0 - 12.0, s), lr(face.y + (face.h - 12.0) * 0.5, s), 12.0, 12.0);
        let (c, _) = self.states();
        let st = state_setter(CB, &[c], "DropDownGlyph.(controls:AnimatedIcon.State)").unwrap_or("Normal");
        self.glyph.set(&CHEV, st, cx.now, cx.anim);
        self.glyph.tick(&CHEV, cx.now, cx.anim);
        let k = 12.0 / CHEV.size[1];
        CHEV.render(cv, cv.xf().pre_translate(gr.x, gr.y).pre_scale(k, k), self.glyph.progress(), gc);
    }
    /// 可编辑模式：EditableText（ColumnSpan 2、Margin 0、BorderBrush 本地 Transparent，:580）画在面板之上，再画 DropDownOverlay 与箭头
    fn paint_editable(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let m = self.met;
        let face = self.face();
        let tbg = brush_v(cx, self.tprop(cx, "BorderElement", "Background"));
        let tbb = brush_v(cx, self.tprop(cx, "BorderElement", "BorderBrush"));
        let tbt = lr_thick(thick_v(cx, self.tprop(cx, "BorderElement", "BorderThickness")), s);
        let corner = corner_v(cx, sp(cx, CB, "CornerRadius"));
        paint_border(cv, &BorderSpec { rect: face, thickness: tbt, corner, background: tbg.as_ref(), border: tbb.as_ref(), bg_outer: false });
        // 文字、选区与插入点（与 NumberBox / TextBox 相同：横向滚动让插入点可见；插入点宽 1 物理像素）
        let area = self.text_area();
        let fg = color_v(cx, self.tprop(cx, "ContentElement", "Foreground"));
        // 组字中：组字串插在插入点处显示，插入点放在组字串内的光标位置
        let (dtext, dcaret, crange) = match &self.comp {
            Some((c, cur)) => {
                let k = self.ed.caret.min(self.ed.text.len());
                let d = format!("{}{}{}", &self.ed.text[..k], c, &self.ed.text[k..]);
                let cb = c.char_indices().nth(*cur).map(|(i, _)| i).unwrap_or(c.len());
                (d, k + cb, Some((k, k + c.len())))
            }
            None => (self.ed.text.clone(), self.ed.caret, None),
        };
        let sh = cx.fonts.shape(&dtext, m.fs, 400);
        let cxp = caret_x(&sh, dcaret);
        let aw = area.w;
        if cxp - self.ed.scroll > aw { self.ed.scroll = cxp - aw; }
        if cxp - self.ed.scroll < 0.0 { self.ed.scroll = cxp; }
        if sh.width - self.ed.scroll < aw { self.ed.scroll = (sh.width - aw).max(0.0).min(self.ed.scroll); }
        let tx = area.x - self.ed.scroll;
        let base = area.y + m.asc;
        let view = Rect::new(area.x, face.y, area.w, face.h);
        let (a, b) = if crange.is_some() { (dcaret, dcaret) } else { self.ed.sel() };
        if dtext.is_empty() {
            if !self.placeholder.is_empty() { let pc = color_v(cx, self.tprop(cx, "PlaceholderTextContentPresenter", "Foreground")); let ps = cx.fonts.shape(&self.placeholder, m.fs, 400); cx.fonts.draw(cv, &ps, area.x, base, pc, Some(view)); }
        } else {
            if self.focused && a != b {
                let hc = color_k(cx, "TextControlSelectionHighlightColor");
                let (x0, x1) = ((tx + caret_x(&sh, a)).max(view.x), (tx + caret_x(&sh, b)).min(view.right()));
                if x1 > x0 { cv.fill_rect(Rect::new(x0, area.y, x1 - x0, m.lh), hc); }
            }
            let sel_fg = color_k(cx, "TextOnAccentFillColorSelectedTextBrush");
            let sel = if self.focused { (a, b) } else { (0, 0) };
            cx.fonts.draw_sel(cv, &sh, tx, base, fg, sel_fg, sel, Some(view));
            // 组字串下划线（1 物理像素实线）
            if let Some((c0, c1)) = crange {
                let (x0, x1) = ((tx + caret_x(&sh, c0)).max(view.x), (tx + caret_x(&sh, c1)).min(view.right()));
                let uy = lr(base + ((m.lh - m.asc) * 0.3).max(1.0), s);
                if x1 > x0 { cv.fill_rect(Rect::new(x0, uy, x1 - x0, 1.0 / s), fg); }
            }
        }
        if self.focused && self.enabled && a == b && self.blink_on(cx) {
            let x = lr(tx + cxp, s);
            if x >= view.x - 0.5 && x <= view.right() + 0.5 { cv.fill_rect(Rect::new(x, area.y, 1.0 / s, m.lh), fg); }
        }
        // DropDownOverlay 背景（EditableModeStates 的 Setter；默认 Transparent）
        if let Some(v) = state_setter(CB, &[self.estate()], "DropDownOverlay.Background") {
            if let Some(bb) = brush_v(cx, ev(cx, CB, Some(v))) { paint_border(cv, &BorderSpec { rect: self.ov_rect(), thickness: [0.0; 4], corner: corner_k(cx, "ComboBoxDropDownButtonBackgroundCornerRadius"), background: Some(&bb), border: None, bg_outer: true }); }
        }
        self.paint_glyph(cv, cx);
    }
}

/// Gallery 示例 1 的输出：Rectangle 100×30（ComboBoxPage.xaml:36-40），Fill = 选中的颜色（ComboBoxPage.xaml.cs ColorComboBox_SelectionChanged）
pub struct ColorRect { pub rect: Rect, pub fill: Option<u32> }
impl Control for ColorRect {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { (100.0, 30.0) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, _cx: &Ctx) { if let Some(c) = self.fill { cv.fill_rect(self.rect, c); } }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect).u(self.fill.map(|c| c as u64 + 1).unwrap_or(0)); }
    fn interactive(&self) -> bool { false }
}

/// Gallery 示例 2 的输出：TextBlock “You can set the font used for this text.”（ComboBoxPage.xaml:60-64），Style = OutputTextBlockStyle
///（BodyTextBlockStyle + Margin 8,8,0,0，WinUIGallery/Styles/TextBlock.xaml:4-8），FontFamily = 选中项的字体（系统里没有该字体文件时用界面字体）
pub struct FontSample { pub rect: Rect, pub text: &'static str, pub family: Option<String>, pub size: Option<f32> }
impl FontSample {
    fn shaped(&self, cx: &Ctx) -> (crate::text::Shaped, Option<usize>, f32) {
        let st = &tokens::STYLE_TEXT_BODY;
        let fs = self.size.unwrap_or_else(|| cx.res.v_num(ev(cx, st, setter(st, "FontSize"))).unwrap_or(14.0));
        let text = self.text;
        match self.family.as_deref().and_then(|f| cx.fonts.family(f)) {
            Some(fi) => (cx.fonts.shape_in(text, fs, fi), Some(fi), fs),
            None => (cx.fonts.shape(text, fs, 400), None, fs),
        }
    }
}
impl Control for FontSample {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        let (sh, fi, fs) = self.shaped(cx);
        let lh = match fi { Some(f) => cx.fonts.line_of(f, fs).2, None => cx.fonts.line(fs, 400).2 };
        (8.0 + lr_ceil(sh.width, cx.scale), 8.0 + lr_ceil(lh, cx.scale))
    }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let (sh, fi, fs) = self.shaped(cx);
        let asc = match fi { Some(f) => cx.fonts.line_of(f, fs).0, None => cx.fonts.line(fs, 400).0 };
        let fg = color_k(cx, "TextFillColorPrimaryBrush");
        cx.fonts.draw(cv, &sh, self.rect.x + 8.0, lr(self.rect.y + 8.0, cx.scale) + asc, fg, Some(self.rect));
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) { v.r(self.rect).s(self.text).s(self.family.as_deref().unwrap_or("")).f(self.size.unwrap_or(0.0)); }
    fn interactive(&self) -> bool { false }
}

/// 状态图（ext_b::controls_matrix）：面板 占位 / 选中 × Normal / PointerOver / Pressed / Disabled / 键盘焦点，下拉打开（鼠标 / 键盘）
pub fn matrix(cx: &Ctx, shots: &mut Vec<super::Shot>) {
    let items = ["Blue", "Green", "Red", "Yellow"];
    let mk = |sel: Option<usize>| { let mut c = ComboBox::new(Some("Colors"), "Pick a color", &items); c.width = 200.0; c.selected = sel; c };
    for (sn, sel) in [("placeholder", None), ("selected", Some(1))] {
        for st in ["normal", "pointerover", "pressed", "disabled", "focused"] {
            let mut c = mk(sel);
            match st { "pointerover" => c.demo(true, false, false, false), "pressed" => c.demo(true, true, true, false), "disabled" => c.enabled = false, "focused" => c.demo(false, false, true, true), _ => {} }
            shots.push(super::Shot { name: format!("combobox_{sn}_{st}"), ctl: Box::new(c) });
        }
    }
    // 可编辑（Gallery 示例 3 的字号列表，选中 10）：未聚焦 / 键盘聚焦（插入点在末尾）
    let sizes = ["8", "9", "10", "11", "12", "14", "16", "18", "20", "24", "28", "36", "48", "72"];
    for (n, foc) in [("editable_normal", false), ("editable_focused", true)] {
        let mut c = ComboBox::new(Some("Font Size"), "", &sizes);
        c.width = 200.0;
        c.editable = true;
        c.select_index(2);
        if foc { c.demo(false, false, true, true); }
        shots.push(super::Shot { name: format!("combobox_{n}"), ctl: Box::new(c) });
    }
    for (n, kbd) in [("open", false), ("open_keyboard", true)] {
        let mut c = mk(Some(1));
        c.demo_open(cx.now, kbd);
        shots.push(super::Shot { name: format!("combobox_{n}"), ctl: Box::new(c) });
    }
}
