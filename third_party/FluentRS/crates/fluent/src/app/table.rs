//! Table（数据表格）：表头可排序、拖动分隔线调列宽；行单选 / 多选（Ctrl、Shift、勾选列）；双击或回车“确认”；
//! 只画可见行（十万行也不卡）；滚轮平滑滚动、拖动滚动条、触屏拖动 + 惯性；方向键 / PageUp / PageDown / Home / End / Ctrl+A。
//!
//! WinUI 3 没有官方数据表格，所以本控件由官方部件拼成，每一块都按官方源码：
//! - 数据行 = ListView 的行：DefaultListViewItemStyle（ListViewItem_themeresources.xaml:234-258）+ ListViewItemPresenter 的圆角外观
//!   （dxaml/xcp/core/core/elements/ListViewBaseItemChrome.cpp）：
//!   · 行高 MinHeight = ListViewItemMinHeight、内容边距 Padding 16,0,12,0、字号 ControlContentThemeFontSize（:241、:245、:236）；
//!   · 底板（backplate）外边距 4,2,4,2（s_backplateMargin :79）、圆角 ListViewItemCornerRadius；画刷按 SetBackplateBackground（:4268）选
//!     PointerOver / Pressed / Selected / SelectedPointerOver / SelectedPressed / SelectedDisabled，与官方一样直接切换（圆角外观没有 BrushTransition）；
//!   · 选中指示条（单选 / 扩展选择模式，IsInSelectionIndicatorMode :1619）：3×16（:52）、左距 4（s_selectionIndicatorMargin :58）、
//!     高 = max(16, 行高 − 40)（:1750），按下时短 6（:55），竖直居中；内联模式内容右移 4+3（:2551-2567）；
//!     动画按 ListViewBaseItemPresenter_Partial.cpp:936-996：选中时不透明度 83 ms 线性 0→1、纵向缩放 167 ms 0→1（缓动 0.167,0.167,0,1，中心为原点）；
//!     取消选中 83 ms 淡出；已选中的行按下 / 松开时从原高度缩放到新高度（fromScale = 旧高 / 新高，缓动 0,0,0,1，触发条件见 Chrome.cpp:2819-2888），
//!     没有进行中的动画时不透明度同样从 0 开始（:961-966 原样照做）；
//!   · 勾选列（多选模式）：圆角外观的多选方块（EnsureMultiSelectCheckBox :3838）：20×20、左距 14、内容右移 28（:61、:73、:91），
//!     圆角 ListViewItemCheckBoxCornerRadius，底色 / 边框按 SetMultiSelectCheckBoxBackground / Border（:4643、:4705；选中时无边框），
//!     勾为 Segoe 字形 E73E、16 DIP（:103、:105），前景按 SetMultiSelectCheckBoxForeground（:4785），选中即显示、不做动画（:2739-2777）；
//!   · 键盘焦点：系统焦点框，FocusVisualMargin 1、圆角同 ListViewItemCornerRadius；
//! - 表头 = CommunityToolkit（WinUI 3）DataTable 的 DataColumn（components/DataTable/src/DataTable/DataColumn.xaml）：字号 ControlContentThemeFontSize、
//!   常规字重、前景 TextFillColorSecondary；列之间是 DataColumn 模板里的 ContentSizer（宽 8，柄 2×16 圆角，Fill ControlStrokeColorSecondary），
//!   悬停 / 拖动时整条底色 SizerBaseBackgroundPointerOver / Pressed = ControlAltFillColorTertiary / Quarternary，BrushTransition 83 ms
//!   （components/Sizers/src/SizerBase.xaml:6-47、:84-103）；
//!   列头文字与该列单元格同样对齐（数值列靠右、居中列居中）——DataColumn 的内容是拉伸的，对齐由内容决定，这里按列的对齐方式放；
//!   排序（本库的扩展）：点列头排序，图标 E74A / E74B 字号 12，挨着文字放在外侧（间距 4）；可排序列悬停 / 按下底色用 SubtleFillColorSecondary / Tertiary，
//!   做成与行底板同样的圆角内缩块，过渡 83 ms（按钮的 BrushTransition，Button_themeresources.xaml:174）；
//!   全选框是 WinUI CheckBox（与“复选框”同一实现，三态、勾选动画）；
//! - 滚动条 = 与页面同一个 ScrollViewer 滚动条（scroll.rs）：指针在表格里活动时显示细条，悬停展开，静止后淡出；
//! - 滚轮步长与页面相同（scroll::LINE × WHEEL_LINES），0.25 s 缓动。
//! 合成：表体与滚动条放在表格自带的两个合成层里（Control::comp_layers）。表体层是环形缓冲（表体高 + 2 行），滚动时只补画新进入的条带、
//! 合成器按滚动位置移动贴图——与页面滚动一样不重画页面、不整块上传；行状态变了只重画那一行。页面层里只有卡片底、表头与空表提示。
//!
//! 单元格文字由闭包提供：`ui.table(&mut st, &cols, rows.len(), |r, c| rows[r][c].clone())`。
//! 表格只缓存可见区域附近的行；滚到缓存边缘时自动再取（应用无需关心）。排序在表格内部完成（按文字自然顺序比较，数字按数值），
//! 选中、确认返回的都是数据里的原始行号。数据变了（增删改）请把 `st.version` 加一。
use super::draw;
use super::flyout::{ContextMenu, MenuItem};
use super::ui::{Resp, Ui};
use super::LayerSpec;
use crate::anim::{bezier_ease, BrushTrans};
use crate::canvas::Canvas;
use crate::controls::{paint_symbol, CheckBox};
use crate::ext::{CompLayer, Control};
use crate::gen::tokens::STYLE_B_LISTVIEWITEM as LVI;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::res::{setter, Brush, Val};
use crate::scroll::ScrollBar;
use crate::ui::{lr, lr_thick, Ctx, Host, Input};
use crate::vis::V;
use std::collections::HashMap;

// ── ListViewBaseItemChrome.cpp 的常量（圆角外观） ──
const BACKPLATE_MARGIN: [f32; 4] = [4.0, 2.0, 4.0, 2.0]; // s_backplateMargin :79
const IND_W: f32 = 3.0; // s_selectionIndicatorSize :52
const IND_H: f32 = 16.0;
const IND_SHRINK: f32 = 6.0; // s_selectionIndicatorHeightShrinkage :55
const IND_MARGIN: [f32; 4] = [4.0, 20.0, 0.0, 20.0]; // s_selectionIndicatorMargin :58
const CHECK_SIZE: f32 = 20.0; // s_multiSelectSquareSize :61
const CHECK_THICK: f32 = 1.0; // s_multiSelectRoundedSquareThickness :67
const CHECK_INLINE_X: f32 = 14.0; // s_multiSelectRoundedSquareInlineMargin :73
const CHECK_CONTENT_OFFSET: f32 = 28.0; // s_multiSelectRoundedContentOffset :91
const CHECK_GLYPH: char = '\u{E73E}'; // c_strCheckMarkGlyphStorage :105
const CHECK_GLYPH_SIZE: f32 = 16.0; // s_checkMarkGlyphFontSize :103
/// ListViewBaseItemPresenter_Partial.cpp:958 / :971：不透明度 83 ms、缩放 167 ms
const IND_FADE: f64 = 0.083;
const IND_SCALE: f64 = 0.167;
// ── 表头（CommunityToolkit DataTable 的 DataColumn） ──
const HEAD_H: f32 = 36.0;
/// 单元格左右内边距 12（列头文字与单元格文字对齐）
const PAD: f32 = 12.0;
/// 排序图标字号与它和文字的间距
const HEAD_FONT: f32 = 12.0;
const SORT_GAP: f32 = 4.0;
/// ContentSizer：宽 8、柄 2×16（DataColumn.xaml PART_ColumnSizer）
const SIZER_W: f32 = 8.0;
const SIZER_THUMB: (f32, f32) = (2.0, 16.0);
/// 表头底色过渡：按钮的 BrushTransition（Button_themeresources.xaml:174）
const HEAD_FADE: f64 = 0.083;

/// DefaultListViewItemStyle 的 Setter 生效值
fn lvi(cx: &Ctx, prop: &str) -> Val { match setter(&LVI, prop) { Some(e) => cx.res.eval(e, &LVI, &|_| None), None => Val::None } }
fn corner_of(cx: &Ctx, key: &str, fallback: f32) -> [f32; 4] { cx.res.get(key).and_then(|r| cx.res.v_corner(Val::R(r))).unwrap_or([fallback; 4]) }
fn solid(cx: &Ctx, key: &str) -> u32 { cx.res.brush(key).and_then(|b| b.solid()).unwrap_or(0) }

/// 选中指示条的不透明度动画（线性 83 ms）
#[derive(Clone, Copy)]
struct Fade { t0: f64, from: f32, to: f32 }
impl Fade {
    fn at(&self, now: f64) -> f32 { let p = ((now - self.t0) / IND_FADE).clamp(0.0, 1.0) as f32; self.from + (self.to - self.from) * p }
}
/// 选中指示条的纵向缩放动画（167 ms，终值 1）
#[derive(Clone, Copy)]
struct Scale { t0: f64, from: f32, ease: [f32; 4] }
impl Scale {
    fn at(&self, now: f64) -> f32 { let p = ((now - self.t0) / IND_SCALE).clamp(0.0, 1.0) as f32; self.from + (1.0 - self.from) * bezier_ease(self.ease, p) }
}
/// 一行的选中指示条状态（按数据行号）。busy = 故事板结束时刻（ListViewBaseItemPresenter 的 isAnimating）
struct RowFx { sel: bool, pressed: bool, op: Fade, sc: Option<Scale>, busy: f64 }
impl RowFx {
    fn steady(sel: bool, pressed: bool) -> RowFx { RowFx { sel, pressed, op: Fade { t0: -10.0, from: 0.0, to: if sel { 1.0 } else { 0.0 } }, sc: None, busy: -10.0 } }
    fn animating(&self, now: f64) -> bool { now < self.busy }
    fn opacity(&self, now: f64) -> f32 { self.op.at(now) }
    fn scale(&self, now: f64) -> f32 { self.sc.map(|s| s.at(now)).unwrap_or(1.0) }
}
/// 表体环形缓冲（合成层 0）：宽 = 表体宽、高 h = 表体高 + 2 行（物理像素）。内容像素 y（从内容顶算）存在环的第 y mod h 行；
/// 缓存窗口 [top, top + h) 总包含可见区 [sp, sp + vh)。lk = 表体布局指纹（变了整块重画），rows = 窗口里各行（视图行号）的状态指纹。
struct Band { lk: u64, top: i32, h: i32, w: i32, rows: HashMap<usize, u64> }
/// 上一次画出时页面层里各部分的指纹（局部重绘用）
struct Painted { global: u64, head: Vec<u64>, hcheck: u64 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ColW { Px(f32), Auto, Fill(f32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellAlign { Left, Center, Right }
/// 列定义
#[derive(Clone, Debug)]
pub struct Column { pub title: String, pub width: ColW, pub align: CellAlign, pub sortable: bool, pub min_w: f32 }
impl Column {
    /// 标题自动翻译
    pub fn new(title: &str) -> Column { Column { title: crate::i18n::tr(title), width: ColW::Auto, align: CellAlign::Left, sortable: true, min_w: 48.0 } }
    pub fn width(mut self, w: f32) -> Self { self.width = ColW::Px(w); self }
    /// 分剩余宽度（权重）
    pub fn fill(mut self, weight: f32) -> Self { self.width = ColW::Fill(weight); self }
    pub fn right(mut self) -> Self { self.align = CellAlign::Right; self }
    pub fn center(mut self) -> Self { self.align = CellAlign::Center; self }
    pub fn no_sort(mut self) -> Self { self.sortable = false; self }
}
/// 表格状态（放在应用自己的状态里）
#[derive(Clone, Debug, Default)]
pub struct TableState {
    /// 选中的行（数据原始行号）
    pub selected: Vec<usize>,
    /// 排序：(列, 升序)
    pub sort: Option<(usize, bool)>,
    /// 被双击 / 回车确认的行（读后用 take_activated 清掉）
    pub activated: Option<usize>,
    /// 数据版本：数据增删改后加一（触发重新取数与排序）
    pub version: u64,
    /// 按了 Ctrl+C 的行（读后用 take_copied 清掉）
    pub copied: Option<usize>,
}
impl TableState {
    pub fn take_copied(&mut self) -> Option<usize> { self.copied.take() }
    pub fn take_activated(&mut self) -> Option<usize> { self.activated.take() }
    pub fn first(&self) -> Option<usize> { self.selected.first().copied() }
}

pub struct TableW {
    pub cols: Vec<Column>,
    pub rows: usize,
    pub rect: Rect,
    pub multi: bool,
    pub checks: bool,
    pub striped: bool,
    pub empty: String,
    /// 空状态的图标（'\0' = 只有一行字）和标题下面的一句说明（LetRecovery 补丁 0008）
    pub empty_icon: char, pub empty_sub: String,
    enabled: bool, focused: bool, kbd: bool, touch: bool,
    /// 视图顺序 → 数据行号（排序后）；None = 原顺序
    perm: Option<Vec<usize>>,
    sort: Option<(usize, bool)>,
    version: u64,
    sorted_for: Option<(usize, bool, usize, u64)>,
    pub selected: Vec<usize>,
    anchor: Option<usize>,
    cursor_row: Option<usize>,
    cache: HashMap<usize, Vec<String>>,
    cache_range: (usize, usize),
    want: (usize, usize),
    widths: Vec<f32>,
    user_w: Vec<Option<f32>>,
    scroll: f32,
    smooth: Option<(f32, f32, f64)>,
    over_row: Option<usize>,
    over_head: Option<usize>,
    over_sep: Option<usize>,
    over_hcheck: bool,
    pressed_head: Option<usize>,
    pressed_hcheck: bool,
    resizing: Option<(usize, f32, f32)>,
    pressed_row: Option<usize>,
    last_click: (f64, Option<usize>),
    changed: bool,
    activated: Option<usize>,
    sort_changed: bool,
    need_rows: bool,
    auto_w: Vec<f32>,
    px_scale: f32,
    /// DefaultListViewItemStyle 的 MinHeight 与 Padding 左 / 右（排版时从样式取；默认值与样式相同）
    item_h: f32, pad_l: f32, pad_r: f32,
    band: Option<Band>,
    /// 合成层：0 = 表体（环形缓冲），1 = 滚动条
    layers: Vec<CompLayer>,
    bar_drawn: Option<u64>,
    fx: HashMap<usize, RowFx>,
    head_bg: Vec<BrushTrans>,
    /// 列宽拖动柄（ContentSizer）的底色过渡
    sep_bg: Vec<BrushTrans>,
    head_check: CheckBox, head_check_fresh: bool,
    bar: ScrollBar, bar_until: f64,
    painted: Option<Painted>,
    /// 右键菜单（`Resp::context_menu`，LetRecovery 补丁 0007）。菜单里有什么由应用按行决定：右键时先选中那一行、记下 `ask`，
    /// 紧接着的那次构建问到内容再打开
    menu: ContextMenu, has_menu: bool, menu_row: usize,
    ask: Option<(usize, (f32, f32), bool)>,
    picked: Option<(usize, usize)>,
    copied: Option<usize>,
}

/// 自然顺序比较（数字按数值）
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (pa, pb) = (a.trim().replace(',', ""), b.trim().replace(',', ""));
    let num = |s: &str| -> Option<f64> { let t = s.trim_end_matches(|c: char| c.is_alphabetic() || c == '%' || c.is_whitespace()); t.parse::<f64>().ok() };
    if let (Some(x), Some(y)) = (num(&pa), num(&pb)) {
        // 带单位的容量：KB / MB / GB / TB 统一换算
        let unit = |s: &str| { let u = s.trim().to_ascii_uppercase(); if u.ends_with("TB") { 1e12 } else if u.ends_with("GB") { 1e9 } else if u.ends_with("MB") { 1e6 } else if u.ends_with("KB") { 1e3 } else { 1.0 } };
        return (x * unit(&pa)).partial_cmp(&(y * unit(&pb))).unwrap_or(std::cmp::Ordering::Equal);
    }
    a.to_lowercase().cmp(&b.to_lowercase())
}

impl TableW {
    /// 当前滚动位置（DIP）
    pub fn scroll_pos(&self) -> f32 { self.scroll }
    /// 各列的 (左缘 x, 宽)（页面坐标 DIP）
    pub fn col_bounds(&self) -> Vec<(f32, f32)> { self.col_x() }
    pub fn new(cols: Vec<Column>) -> TableW {
        let n = cols.len();
        TableW { cols, rows: 0, rect: Rect::default(), multi: false, checks: false, striped: false, empty: String::new(), empty_icon: '\0', empty_sub: String::new(), enabled: true, focused: false, kbd: false, touch: false,
            perm: None, sort: None, version: 0, sorted_for: None, selected: Vec::new(), anchor: None, cursor_row: None, cache: HashMap::new(), cache_range: (0, 0), want: (0, 0),
            widths: vec![0.0; n], user_w: vec![None; n], scroll: 0.0, smooth: None, over_row: None, over_head: None, over_sep: None, over_hcheck: false, pressed_head: None, pressed_hcheck: false,
            resizing: None, pressed_row: None, last_click: (-10.0, None), changed: false, activated: None, sort_changed: false, need_rows: true, auto_w: vec![0.0; n], px_scale: 0.0,
            item_h: 40.0, pad_l: 16.0, pad_r: 12.0, band: None, layers: vec![CompLayer::new(), CompLayer::new()], bar_drawn: None, fx: HashMap::new(), head_bg: Vec::new(), sep_bg: Vec::new(), head_check: CheckBox::new("", true), head_check_fresh: true,
            bar: ScrollBar::new(true), bar_until: 0.0, painted: None, menu: ContextMenu::new(), has_menu: false, menu_row: 0, ask: None, picked: None, copied: None }
    }
    /// 行高：ListViewItemMinHeight；触屏加大到 44（本库的触屏适配）
    fn row_h(&self) -> f32 { if self.touch { self.item_h.max(44.0) } else { self.item_h } }
    fn body(&self) -> Rect { Rect::new(self.rect.x + 1.0, self.rect.y + HEAD_H, (self.rect.w - 2.0).max(0.0), (self.rect.h - HEAD_H - 1.0).max(0.0)) }
    fn content_h(&self) -> f32 { self.rows as f32 * self.row_h() + 8.0 }
    fn max_scroll(&self) -> f32 { (self.content_h() - self.body().h).max(0.0) }
    fn data_row(&self, view: usize) -> usize { match &self.perm { Some(p) => p.get(view).copied().unwrap_or(view), None => view } }
    fn view_of(&self, data: usize) -> Option<usize> { match &self.perm { Some(p) => p.iter().position(|&d| d == data), None => if data < self.rows { Some(data) } else { None } } }
    fn visible(&self) -> (usize, usize) {
        let rh = self.row_h();
        let b = self.body();
        let a = ((self.scroll - 4.0) / rh).floor().max(0.0) as usize;
        let z = (((self.scroll + b.h) / rh).ceil() as usize + 1).min(self.rows);
        (a.min(z), z)
    }
    fn row_y(&self, v: usize, s: f32) -> f32 { lr(self.body().y + 4.0 + v as f32 * self.row_h() - self.scroll, s) }
    fn tick(&mut self, now: f64) {
        if let Some((a, b, t0)) = self.smooth {
            let p = (((now - t0) / 0.25) as f32).clamp(0.0, 1.0);
            self.scroll = a + (b - a) * bezier_ease([0.0, 0.0, 0.0, 1.0], p);
            if p >= 1.0 { self.smooth = None; }
        }
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
        if self.px_scale > 0.0 { self.scroll = (self.scroll * self.px_scale).round() / self.px_scale; }
        let (a, z) = self.visible();
        let (c0, c1) = self.cache_range;
        if self.rows > 0 && (a < c0 || z > c1) { self.need_rows = true; }
    }
    /// 第一列左缘到行左缘的距离：内容边距 16 + 前缀（多选方块 28 / 内联选中指示条 4+3）− 单元格内边距 12
    fn lead(&self) -> f32 { self.pad_l + if self.checks { CHECK_CONTENT_OFFSET } else { IND_MARGIN[0] + IND_W + IND_MARGIN[2] } - PAD }
    fn col_x(&self) -> Vec<(f32, f32)> {
        let mut x = self.body().x + self.lead();
        self.widths.iter().map(|w| { let r = (x, *w); x += w; r }).collect()
    }
    fn layout_cols(&mut self, w_total: f32) {
        let avail = w_total - 2.0 - self.lead() - (self.pad_r - PAD).max(0.0);
        let n = self.cols.len();
        let mut w = vec![0.0f32; n];
        let mut fixed = 0.0;
        let mut weights = 0.0;
        for i in 0..n {
            if let Some(u) = self.user_w[i] { w[i] = u; fixed += u; continue; }
            match self.cols[i].width { ColW::Px(p) => { w[i] = p; fixed += p; } ColW::Auto => { w[i] = self.auto_w[i].max(self.cols[i].min_w); fixed += w[i]; } ColW::Fill(k) => weights += k }
        }
        let rest = (avail - fixed).max(0.0);
        for i in 0..n { if self.user_w[i].is_none() { if let ColW::Fill(k) = self.cols[i].width { w[i] = (rest * k / weights.max(1e-3)).floor().max(self.cols[i].min_w); } } }
        // 没有可伸展列：最后一列吃掉剩余宽度（表头分隔线才能到头）
        let total: f32 = w.iter().sum();
        if weights == 0.0 && total < avail && n > 0 { w[n - 1] += avail - total; }
        self.widths = w;
    }
    fn sep_at(&self, x: f32, y: f32) -> Option<usize> {
        if y < self.rect.y || y > self.rect.y + HEAD_H { return None; }
        let cx = self.col_x();
        for (i, (cx0, w)) in cx.iter().enumerate() { if i + 1 < cx.len() && (x - (cx0 + w)).abs() <= 4.0 { return Some(i); } }
        None
    }
    fn head_at(&self, x: f32, y: f32) -> Option<usize> {
        if y < self.rect.y || y > self.rect.y + HEAD_H { return None; }
        self.col_x().iter().position(|(cx0, w)| x >= *cx0 && x < cx0 + w)
    }
    fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        let b = self.body();
        if !b.contains(x, y) { return None; }
        let i = ((y - b.y + self.scroll - 4.0) / self.row_h()).floor();
        if i < 0.0 { return None; }
        let i = i as usize;
        if i < self.rows { Some(i) } else { None }
    }
    /// 全选框（表头最左）：方块位置与行里的多选方块对齐
    fn hcheck_rect(&self) -> Rect { Rect::new(self.body().x + CHECK_INLINE_X, self.rect.y + 1.0, CHECK_SIZE, HEAD_H - 1.0) }
    /// 全选框的点击范围：第一列左边的整块
    fn hcheck_hit(&self) -> Rect { let b = self.body(); Rect::new(b.x, self.rect.y, (self.body().x + self.lead() - b.x).max(0.0), HEAD_H) }
    /// 竖向滚动条（与页面同一个 ScrollViewer 滚动条）：贴表体右边，底端让开卡片圆角
    fn sync_bar(&mut self, cx: &Ctx) {
        let b = self.body();
        let size = cx.res.num("ScrollBarSize").unwrap_or(12.0);
        self.bar.visible = self.max_scroll() > 0.5;
        self.bar.viewport = b.h; self.bar.extent = self.content_h(); self.bar.offset = self.scroll;
        self.bar.rect = Rect::new(b.right() - size, b.y, size, (b.h - 4.0).max(0.0));
    }
    fn reveal(&mut self, v: usize, now: f64) {
        let rh = self.row_h();
        let b = self.body();
        let (a, z) = (4.0 + v as f32 * rh, 4.0 + (v + 1) as f32 * rh);
        let to = if a < self.scroll { a - 4.0 } else if z > self.scroll + b.h { z - b.h + 4.0 } else { return };
        self.scroll = to.clamp(0.0, self.max_scroll());
        self.smooth = None;
        self.bar.active_at = now;
    }
    fn click_row(&mut self, v: usize, ctrl: bool, shift: bool, now: f64) {
        let d = self.data_row(v);
        let before = self.selected.clone();
        if self.multi && shift {
            let a = self.anchor.unwrap_or(v);
            let (lo, hi) = (a.min(v), a.max(v));
            if !ctrl { self.selected.clear(); }
            for k in lo..=hi { let dk = self.data_row(k); if !self.selected.contains(&dk) { self.selected.push(dk); } }
        } else if self.multi && (ctrl || self.checks) {
            if let Some(p) = self.selected.iter().position(|&x| x == d) { self.selected.remove(p); } else { self.selected.push(d); }
            self.anchor = Some(v);
        } else {
            self.selected = vec![d];
            self.anchor = Some(v);
        }
        self.cursor_row = Some(v);
        if self.selected != before { self.changed = true; }
        // 双击确认
        if self.last_click.1 == Some(v) && now - self.last_click.0 < 0.45 { self.activated = Some(d); self.changed = true; self.last_click = (-10.0, None); } else { self.last_click = (now, Some(v)); }
    }
    fn all_checked(&self) -> Option<bool> { if self.rows == 0 || self.selected.is_empty() { Some(false) } else if self.selected.len() >= self.rows { Some(true) } else { None } }
    /// 指针在行上（触屏没有悬停；拖动滚动条时不算）
    fn row_over(&self, v: usize) -> bool { self.over_row == Some(v) && !self.touch && !self.bar.capturing() }
    fn head_over(&self, i: usize) -> bool { self.enabled && self.cols.get(i).map(|c| c.sortable).unwrap_or(false) && self.over_head == Some(i) && self.resizing.is_none() }
    fn head_pressed(&self, i: usize) -> bool { self.head_over(i) && self.pressed_head == Some(i) }
    /// 从 DefaultListViewItemStyle 取行高与内容边距；变了就重排列宽
    fn read_style(&mut self, cx: &Ctx) {
        let mh = cx.res.v_num(lvi(cx, "MinHeight")).unwrap_or(40.0);
        let pad = cx.res.v_thick(lvi(cx, "Padding")).unwrap_or([16.0, 0.0, 12.0, 0.0]);
        if mh != self.item_h || pad[0] != self.pad_l || pad[2] != self.pad_r {
            self.item_h = mh; self.pad_l = pad[0]; self.pad_r = pad[2];
            let w = self.rect.w;
            if w > 0.0 { self.layout_cols(w); }
        }
    }
}

// ── 指纹（局部重绘） ──
impl TableW {
    /// 整体指纹：变了就整块重画
    fn global_key(&self, cx: &Ctx) -> u64 {
        let mut v = V::default();
        v.r(self.rect).b(self.enabled).u(cx.res.theme as u64).f(cx.scale).b(self.checks).b(self.striped).b(self.multi).s(&self.empty).s(&self.empty_sub).u(self.empty_icon as u64).b(self.rows == 0).f(self.item_h).f(self.pad_l).f(self.pad_r);
        for c in &self.cols { v.s(&c.title).u(c.align as u64).b(c.sortable); }
        for w in &self.widths { v.f(*w); }
        v.key()
    }
    /// 表体布局指纹（变了就整块重画表体层；不含滚动位置、各行状态与行缓存范围）
    fn band_key(&self, cx: &Ctx) -> u64 {
        let s = cx.scale;
        let b = self.body();
        let mut v = V::default();
        v.u(self.rows as u64).u(self.version).b(self.enabled).b(self.touch).b(self.striped).b(self.checks).f(s).u(cx.res.theme as u64).u(draw::accent(cx) as u64).f(self.item_h).f(self.pad_l).f(self.pad_r)
            .u(self.sort.map(|s| s.0 as u64 * 2 + s.1 as u64 + 1).unwrap_or(0)).f(b.w).f(b.h).f((b.x * s).fract()).f((b.y * s).fract());
        for w in &self.widths { v.f(*w); }
        for c in &self.cols { v.u(c.align as u64); }
        v.key()
    }
    /// 一行（视图行号 v）的状态指纹：选中、悬停、按下、键盘焦点、指示条动画
    fn row_key(&self, v: usize, now: f64) -> u64 {
        let d = self.data_row(v);
        let mut k = V::default();
        k.u(d as u64).b(self.selected.contains(&d)).b(self.row_over(v)).b(self.pressed_row == Some(v)).b(self.focused && self.kbd && self.cursor_row == Some(v));
        if let Some(f) = self.fx.get(&d) { k.b(f.sel).b(f.pressed).anim(f.animating(now), now); }
        // 行文字取到了没有（缓存窗口外的行先只画底板，取到文字后重画）
        k.b(self.cache.contains_key(&d));
        k.key()
    }
    /// 表头第 i 格的指纹
    fn head_key(&self, i: usize, now: f64) -> u64 {
        let mut k = V::default();
        k.u(i as u64).b(self.head_over(i)).b(self.head_pressed(i)).b(self.over_sep == Some(i) || self.resizing.map(|r| r.0) == Some(i))
            .u(self.sort.filter(|s| s.0 == i).map(|s| s.1 as u64 + 1).unwrap_or(0));
        if let Some(b) = self.head_bg.get(i) { k.anim(b.animating(now), now); }
        if let Some(b) = self.sep_bg.get(i) { k.anim(b.animating(now), now); }
        k.key()
    }
    fn hcheck_key(&self, now: f64) -> u64 {
        let mut k = V::default();
        if self.checks {
            k.u(match self.all_checked() { Some(true) => 2, Some(false) => 1, None => 3 }).b(self.over_hcheck).b(self.pressed_hcheck && self.over_hcheck).f(self.head_check.icon.progress()).anim(self.head_check.animating(now), now);
        }
        k.key()
    }
    fn bar_key(&self, cx: &Ctx) -> u64 { let mut v = V::default(); self.bar.vis(&mut v, cx); v.key() }
    /// 表头第 i 格的重绘范围（底块、文字、图标、两侧分隔线）
    fn head_damage(&self, i: usize) -> Rect {
        let cols = self.col_x();
        let Some(&(x0, w)) = cols.get(i) else { return Rect::default() };
        let b = self.body();
        // 两侧各含半个拖动柄（宽 8）
        let l = if i == 0 { b.x } else { x0 - SIZER_W * 0.5 - 1.0 };
        let r = if i + 1 == cols.len() { b.right() } else { x0 + w + SIZER_W * 0.5 + 1.0 };
        Rect::new(l, self.rect.y, r - l, HEAD_H + 1.0)
    }
    /// 表头第 i 格的悬停 / 按下底块：与行底板同样左右各缩 4（第一列从行底板左缘起，最后一列到行底板右缘）
    fn head_plate(&self, i: usize, x0: f32, w: f32, last: bool) -> Rect {
        let b = self.body();
        let l = if i == 0 && !self.checks { b.x + BACKPLATE_MARGIN[0] } else { x0 + 2.0 };
        let r = if last { b.right() - BACKPLATE_MARGIN[2] } else { x0 + w - 2.0 };
        Rect::new(l, self.rect.y + 4.0, (r - l).max(0.0), HEAD_H - 8.0)
    }
}

// ── 状态同步与绘制 ──
impl TableW {
    /// 行底板画刷（ListViewBaseItemChrome::SetBackplateBackground :4268 的选法；Normal 时为 ListViewItem.Background）
    fn backplate_brush(cx: &Ctx, enabled: bool, sel: bool, over: bool, pressed: bool) -> Option<Brush> {
        let k = if !enabled { if sel { "ListViewItemBackgroundSelectedDisabled" } else { return None } }
                else if pressed { if sel { "ListViewItemBackgroundSelectedPressed" } else { "ListViewItemBackgroundPressed" } }
                else if over { if sel { "ListViewItemBackgroundSelectedPointerOver" } else { "ListViewItemBackgroundPointerOver" } }
                else if sel { "ListViewItemBackgroundSelected" } else { "ListViewItemBackground" };
        cx.res.brush(k).filter(|b| b.solid().map(|c| c >> 24 != 0).unwrap_or(true))
    }
    /// 同步各可见行的选中指示条动画（选中 / 按下变化时开始，规则见文件头）；不可见且不在动画中的行丢掉
    fn sync_fx(&mut self, cx: &Ctx) {
        let now = cx.now;
        // 多选模式没有选中指示条（IsInSelectionIndicatorMode 只认 Single / Extended）
        let anim = cx.anim && !self.checks;
        let (a, z) = self.visible();
        let mut keep: Vec<usize> = Vec::with_capacity(z - a);
        for v in a..z {
            let d = self.data_row(v);
            keep.push(d);
            let sel = self.selected.contains(&d);
            let pressed = self.pressed_row == Some(v);
            let f = self.fx.entry(d).or_insert_with(|| RowFx::steady(sel, pressed));
            if f.sel != sel {
                if !anim { *f = RowFx::steady(sel, pressed); continue; }
                let busy = f.animating(now);
                if sel {
                    // 选中：不透明度（没有进行中的动画时从 0 起）→ 1；缩放从 0（进行中则从当前值）→ 1，缓动 0.167,0.167,0,1
                    let (op0, sc0) = if busy { (f.opacity(now), f.scale(now)) } else { (0.0, 0.0) };
                    f.op = Fade { t0: now, from: op0, to: 1.0 };
                    f.sc = Some(Scale { t0: now, from: sc0, ease: [0.167, 0.167, 0.0, 1.0] });
                    f.busy = now + IND_SCALE;
                } else {
                    // 取消选中：只淡出（缩放故事板被替换，回到 1）
                    let op0 = if busy { f.opacity(now) } else { 1.0 };
                    f.op = Fade { t0: now, from: op0, to: 0.0 };
                    f.sc = None;
                    f.busy = now + IND_FADE;
                }
                f.sel = sel; f.pressed = pressed;
            } else if sel && f.pressed != pressed {
                if !anim { *f = RowFx::steady(sel, pressed); continue; }
                // 已选中的行按下 / 松开：排列高度变 16 ∓ 6，视觉上从原高度缩放过去（fromScale = 旧高 / 新高，缓动 0,0,0,1）
                let busy = f.animating(now);
                let h0 = IND_H - if f.pressed { IND_SHRINK } else { 0.0 };
                let h1 = IND_H - if pressed { IND_SHRINK } else { 0.0 };
                let from = h0 * f.scale(now) / h1;
                let op0 = if busy { f.opacity(now) } else { 0.0 };
                f.op = Fade { t0: now, from: op0, to: 1.0 };
                f.sc = Some(Scale { t0: now, from, ease: [0.0, 0.0, 0.0, 1.0] });
                f.busy = now + IND_SCALE;
                f.pressed = pressed;
            } else {
                f.pressed = pressed;
            }
        }
        self.fx.retain(|d, f| keep.contains(d) || f.animating(now));
    }
    /// 表头底色过渡与全选框状态
    fn sync_head(&mut self, cx: &Ctx) {
        let n = self.cols.len();
        if self.head_bg.len() != n { self.head_bg.resize_with(n, BrushTrans::default); }
        for i in 0..n {
            let k = if self.head_pressed(i) { "SubtleFillColorTertiaryBrush" } else if self.head_over(i) { "SubtleFillColorSecondaryBrush" } else { "SubtleFillColorTransparentBrush" };
            let target = cx.res.brush(k);
            self.head_bg[i].update(target, HEAD_FADE, cx.now, cx.anim);
        }
        if self.sep_bg.len() != n { self.sep_bg.resize_with(n, BrushTrans::default); }
        for i in 0..n {
            let k = if !self.enabled { "ControlAltFillColorDisabledBrush" } else if self.resizing.map(|r| r.0) == Some(i) { "ControlAltFillColorQuarternaryBrush" } else if self.over_sep == Some(i) { "ControlAltFillColorTertiaryBrush" } else { "ControlAltFillColorTransparentBrush" };
            let target = cx.res.brush(k);
            self.sep_bg[i].update(target, HEAD_FADE, cx.now, cx.anim);
        }
        self.head_check.checked = self.all_checked();
        self.head_check.over = self.over_hcheck;
        self.head_check.pressed = self.pressed_hcheck && self.over_hcheck;
        self.head_check.enabled = self.enabled;
        self.head_check.rect = self.hcheck_rect();
    }
    fn paint_head(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let now = cx.now;
        let r = draw::snap(self.rect, s);
        let fg = if self.enabled { solid(cx, "TextFillColorSecondaryBrush") } else { solid(cx, "TextFillColorDisabledBrush") };
        let fs = cx.res.num("ControlContentThemeFontSize").unwrap_or(14.0);
        let div = solid(cx, "DividerStrokeColorDefaultBrush");
        let thumb = draw::alpha(solid(cx, "ControlStrokeColorSecondaryBrush"), if self.enabled { 1.0 } else { 0.45 });
        let corner = corner_of(cx, "ControlCornerRadius", 4.0);
        let t = draw::hair(s);
        let cols = self.col_x();
        let n = cols.len();
        let (hy, hh) = (r.y + 1.0, HEAD_H - 1.0);
        for (i, &(x0, w)) in cols.iter().enumerate() {
            if let Some(bg) = self.head_bg.get(i).and_then(|b| b.current(now)) {
                if bg.solid().map(|c| c >> 24 != 0).unwrap_or(true) {
                    let pl = self.head_plate(i, x0, w, i + 1 == n);
                    paint_border(cv, &BorderSpec { rect: pl, thickness: [0.0; 4], corner, background: Some(&bg), border: None, bg_outer: true });
                }
            }
            let c = &self.cols[i];
            let sorted = self.sort.filter(|so| so.0 == i).map(|so| so.1);
            let gw = if sorted.is_some() { SORT_GAP + HEAD_FONT } else { 0.0 };
            let avail = (w - 2.0 * PAD - gw).max(0.0);
            let tw = draw::text_w(cx, &c.title, fs, 400).min(avail);
            // 文字与单元格同样对齐；排序图标挨着文字放在外侧
            let (tx, gx) = match c.align {
                CellAlign::Left => (x0 + PAD, x0 + PAD + tw + SORT_GAP),
                CellAlign::Center => { let x = x0 + (w - tw - gw) * 0.5; (x, x + tw + SORT_GAP) }
                CellAlign::Right => { let x = x0 + w - PAD - tw; (x, x - SORT_GAP - HEAD_FONT) }
            };
            draw::text_ellipsis(cv, cx, &c.title, lr(tx, s), hy, hh, avail, fs, 400, fg);
            if let Some(asc) = sorted {
                paint_symbol(cv, cx, if asc { '\u{E74A}' } else { '\u{E74B}' }, lr(gx, s), lr(hy + (hh - HEAD_FONT) * 0.5, s), HEAD_FONT, fg, None);
            }
            // 列宽拖动柄（ContentSizer）：悬停 / 拖动时整条底色，中间 2×16 的柄
            if i + 1 < n {
                let bx = x0 + w;
                if let Some(bg) = self.sep_bg.get(i).and_then(|b| b.current(now)) {
                    if bg.solid().map(|c| c >> 24 != 0).unwrap_or(true) {
                        paint_border(cv, &BorderSpec { rect: Rect::new(lr(bx - SIZER_W * 0.5, s), hy, SIZER_W, lr(hh, s)), thickness: [0.0; 4], corner: [0.0; 4], background: Some(&bg), border: None, bg_outer: true });
                    }
                }
                draw::fill_rrect(cv, Rect::new(lr(bx - SIZER_THUMB.0 * 0.5, s), lr(hy + (hh - SIZER_THUMB.1) * 0.5, s), SIZER_THUMB.0, SIZER_THUMB.1), SIZER_THUMB.0 * 0.5, thumb);
            }
        }
        draw::fill_rect(cv, Rect::new(r.x + 1.0, lr(r.y + HEAD_H, s) - t, r.w - 2.0, t), div);
        if self.checks {
            if std::mem::take(&mut self.head_check_fresh) {
                let cx2 = Ctx { res: cx.res, fonts: cx.fonts, scale: cx.scale, now: cx.now, anim: false, blink_ms: cx.blink_ms };
                self.head_check.paint(cv, &cx2);
            } else {
                self.head_check.paint(cv, cx);
            }
        }
    }
    /// 画表体里与像素行 [py0, py1)（相对表体顶边）相交的行；画布 c 的原点为表体左上角
    fn paint_rows(&self, c: &mut Canvas, cx: &Ctx, py0: i32, py1: i32) {
        let s = cx.scale;
        let now = cx.now;
        let b = self.body();
        let rh = self.row_h();
        let fs = cx.res.v_num(lvi(cx, "FontSize")).unwrap_or(14.0);
        let fg = solid(cx, "ListViewItemForeground");
        let dis_op = cx.res.num("ListViewItemDisabledThemeOpacity").unwrap_or(0.3);
        let fgc = if self.enabled { fg } else { draw::alpha(fg, dis_op) };
        let corner = corner_of(cx, "ListViewItemCornerRadius", 4.0);
        let ind_corner = corner_of(cx, "ListViewItemSelectionIndicatorCornerRadius", 1.5)[0];
        let chk_corner = corner_of(cx, "ListViewItemCheckBoxCornerRadius", 3.0);
        let fvm = cx.res.v_thick(lvi(cx, "FocusVisualMargin")).unwrap_or([1.0; 4]);
        let stripe = cx.res.brush("SubtleFillColorTertiaryBrush");
        let cols = self.col_x();
        let bw = c.pm.width();
        let strip_h = (py1 - py0).max(0) as u32;
        if strip_h == 0 { return; }
        let mut st = Canvas::new(bw, strip_h, s);
        st.off = (c.off.0, c.off.1 + py0 as f32);
        // 条带的页面范围（DIP）→ 与之相交的行（视图行号）：行 v 的顶 = 表体顶 + 4 + v·行高 − 滚动
        let top = (c.off.1 + py0 as f32) / s;
        let bot = (c.off.1 + py1 as f32) / s;
        let base = b.y + 4.0 - self.scroll;
        let a = (((top - base) / rh).floor() - 1.0).max(0.0) as usize;
        let z = ((((bot - base) / rh).ceil() + 1.0).max(0.0) as usize).min(self.rows);
        for v in a.min(z)..z {
            let y = self.row_y(v, s);
            if y + rh < top || y > bot { continue; }
            let d = self.data_row(v);
            let row = Rect::new(b.x, y, b.w, rh);
            let plate = row.deflate(BACKPLATE_MARGIN);
            let sel = self.selected.contains(&d);
            let over = self.row_over(v);
            let pressed = self.pressed_row == Some(v);
            if self.striped && v % 2 == 1 {
                if let Some(bg) = stripe.as_ref() { paint_border(&mut st, &BorderSpec { rect: plate, thickness: [0.0; 4], corner, background: Some(bg), border: None, bg_outer: true }); }
            }
            if let Some(bg) = Self::backplate_brush(cx, self.enabled, sel, over, pressed) {
                paint_border(&mut st, &BorderSpec { rect: plate, thickness: [0.0; 4], corner, background: Some(&bg), border: None, bg_outer: true });
            }
            if !self.checks {
                // 选中指示条：排列高度 = max(16, 行高 − 40)，按下时 − 6；视觉高度再乘动画缩放（以中心为原点）
                if let Some(f) = self.fx.get(&d) {
                    let op = f.opacity(now);
                    if op > 0.0 {
                        let avail_h = if rh <= IND_H { rh } else { IND_H.max(rh - IND_MARGIN[1] - IND_MARGIN[3]) };
                        let lay_h = avail_h - if f.pressed { IND_SHRINK } else { 0.0 };
                        let y0 = lr(row.y + (row.h - lay_h) * 0.5, s);
                        let h = lay_h * f.scale(now);
                        let key = if !self.enabled { "ListViewItemSelectionIndicatorDisabledBrush" } else if pressed && sel { "ListViewItemSelectionIndicatorPressedBrush" } else if over && sel { "ListViewItemSelectionIndicatorPointerOverBrush" } else { "ListViewItemSelectionIndicatorBrush" };
                        let col = solid(cx, key);
                        let ir = Rect::new(lr(row.x + IND_MARGIN[0], s), y0 + lay_h * 0.5 - h * 0.5, IND_W, h);
                        if ir.h > 0.0 { draw::fill_rrect(&mut st, ir, ind_corner.min(ir.h * 0.5), draw::alpha(col, op)); }
                    }
                }
            } else {
                // 多选方块（Chrome.cpp:4643 / :4705 / :4785）
                let (bg_k, bd_k) = if !self.enabled { (if sel { "ListViewItemCheckBoxSelectedDisabledBrush" } else { "ListViewItemCheckBoxDisabledBrush" }, "ListViewItemCheckBoxDisabledBorderBrush") }
                    else if pressed { (if sel { "ListViewItemCheckBoxSelectedPressedBrush" } else { "ListViewItemCheckBoxPressedBrush" }, "ListViewItemCheckBoxPressedBorderBrush") }
                    else if over { (if sel { "ListViewItemCheckBoxSelectedPointerOverBrush" } else { "ListViewItemCheckBoxPointerOverBrush" }, "ListViewItemCheckBoxPointerOverBorderBrush") }
                    else { (if sel { "ListViewItemCheckBoxSelectedBrush" } else { "ListViewItemCheckBoxBrush" }, "ListViewItemCheckBoxBorderBrush") };
                let cb = Rect::new(lr(row.x + CHECK_INLINE_X, s), lr(row.y + (row.h - CHECK_SIZE) * 0.5, s), CHECK_SIZE, CHECK_SIZE);
                let bg = cx.res.brush(bg_k);
                let bd = if sel { None } else { cx.res.brush(bd_k) };
                let th = if sel { [0.0; 4] } else { lr_thick([CHECK_THICK; 4], s) };
                paint_border(&mut st, &BorderSpec { rect: cb, thickness: th, corner: chk_corner, background: bg.as_ref(), border: bd.as_ref(), bg_outer: false });
                if sel {
                    let gk = if !self.enabled { "ListViewItemCheckDisabledBrush" } else if pressed { "ListViewItemCheckPressedBrush" } else { "ListViewItemCheckBrush" };
                    paint_symbol(&mut st, cx, CHECK_GLYPH, cb.x + (CHECK_SIZE - CHECK_GLYPH_SIZE) * 0.5, cb.y + (CHECK_SIZE - CHECK_GLYPH_SIZE) * 0.5, CHECK_GLYPH_SIZE, solid(cx, gk), None);
                }
            }
            if let Some(cells) = self.cache.get(&d) {
                for (i, (x0, w)) in cols.iter().enumerate() {
                    let Some(txt) = cells.get(i) else { continue };
                    let avail = (w - 2.0 * PAD).max(0.0);
                    let tw = draw::text_w(cx, txt, fs, 400).min(avail);
                    let tx = match self.cols[i].align { CellAlign::Left => x0 + PAD, CellAlign::Center => x0 + (w - tw) * 0.5, CellAlign::Right => x0 + w - PAD - tw };
                    draw::text_ellipsis(&mut st, cx, txt, tx, y, rh, avail, fs, 400, fgc);
                }
            }
            // 键盘焦点：系统焦点框（ListViewItem FocusVisualMargin 1，圆角同底板）
            if self.focused && self.kbd && self.cursor_row == Some(v) { crate::ui::paint_focus(&mut st, cx, row, fvm, corner); }
        }
        crate::canvas::xfer(&st.pm, 0, 0, &mut c.pm, 0, py0, bw as i32, strip_h as i32, false);
    }
    /// 把内容像素 [c0, c1)（从内容顶算）画进环形缓冲（跨环尾分两段），记下改过的块（层坐标）。
    /// org = 表体左上角的页面物理像素，sp = 当前滚动像素：内容像素 y 在页面上的位置 = org.1 + y − sp。
    fn paint_band(&self, ring: &mut Canvas, cx: &Ctx, c0: i32, c1: i32, h: i32, org: (f32, f32), sp: i32, dirty: &mut Vec<[i32; 4]>) {
        let bw = ring.pm.width() as i32;
        let mut a = c0;
        while a < c1 {
            let r = a.rem_euclid(h);
            let len = (c1 - a).min(h - r);
            // 让环的第 r 行对上页面物理像素 org.1 + a − sp，再按页面坐标画行
            ring.off = (org.0, org.1 + (a - sp) as f32 - r as f32);
            self.paint_rows(ring, cx, r, r + len);
            dirty.push([0, r, bw, r + len]);
            a += len;
        }
    }
    /// 行 v 的内容像素范围 [p0, p1)
    fn row_px(&self, v: usize, s: f32, y0: f32, sp: i32) -> (i32, i32) {
        let y = self.row_y(v, s);
        (((y * s).round() - y0) as i32 + sp, (((y + self.row_h()) * s).round() - y0) as i32 + sp)
    }
    /// 表体层（环形缓冲）：布局变了整块重画；滚动时窗口跟着可见区移动，只补画新进入的条带；窗口里状态变了的行单独重画。
    /// 贴图 = 可见区在环里的那一段（跨环尾时两段），锚点 = 表体左上角，裁剪 = 表体。
    fn update_band(&mut self, cx: &Ctx) {
        let s = cx.scale;
        let now = cx.now;
        let b = self.body();
        let (x0, y0) = ((b.x * s).round(), (b.y * s).round());
        let bw = (b.w * s).round().max(1.0) as i32;
        let vh = (b.h * s).round().max(1.0) as i32;
        let rh = self.row_h();
        let h = vh + (2.0 * rh * s).ceil() as i32;
        let sp = (self.scroll * s).round() as i32;
        let lk = self.band_key(cx);
        if self.layers.len() < 2 { self.layers = vec![CompLayer::new(), CompLayer::new()]; }
        let fresh = !matches!(&self.band, Some(bd) if bd.lk == lk && bd.h == h && bd.w == bw);
        let mut bd = match self.band.take() { Some(bd) if !fresh => bd, _ => Band { lk, top: 0, h, w: bw, rows: HashMap::new() } };
        let mut ring = std::mem::replace(&mut self.layers[0].cv, Canvas::new(1, 1, s));
        let mut dirty = Vec::new();
        // 本帧已按当前状态画好的内容范围（窗口移动时补画的条带）
        let mut done: Vec<(i32, i32)> = Vec::new();
        if fresh {
            ring = Canvas::new(bw as u32, h as u32, s);
            bd.top = (sp - (h - vh) / 2).max(0);
            self.paint_band(&mut ring, cx, bd.top, bd.top + h, h, (x0, y0), sp, &mut dirty);
            done.push((bd.top, bd.top + h));
        } else {
            let top = if sp < bd.top { sp } else if sp + vh > bd.top + h { sp + vh - h } else { bd.top };
            if top != bd.top {
                let (c0, c1) = if (top - bd.top).abs() >= h { (top, top + h) } else if top > bd.top { (bd.top + h, top + h) } else { (top, bd.top) };
                self.paint_band(&mut ring, cx, c0, c1, h, (x0, y0), sp, &mut dirty);
                done.push((c0, c1));
                bd.top = top;
            }
        }
        // 窗口里的行：状态指纹变了的单独重画
        let (w0, w1) = (bd.top, bd.top + h);
        let fa = (((w0 as f32 / s - 4.0) / rh).floor() - 1.0).max(0.0) as usize;
        let fz = ((((w1 as f32 / s - 4.0) / rh).ceil() + 1.0).max(0.0) as usize).min(self.rows);
        let mut keys = HashMap::with_capacity(fz.saturating_sub(fa));
        for v in fa.min(fz)..fz {
            let (p0, p1) = self.row_px(v, s, y0, sp);
            let (p0, p1) = (p0.max(w0), p1.min(w1));
            if p1 <= p0 { continue; }
            let k = self.row_key(v, now);
            let painted = done.iter().any(|&(a, z)| a <= p0 && p1 <= z);
            if !painted && bd.rows.get(&v) != Some(&k) { self.paint_band(&mut ring, cx, p0, p1, h, (x0, y0), sp, &mut dirty); }
            keys.insert(v, k);
        }
        bd.rows = keys;
        // 可见区 [sp, sp + vh) 在环里的位置
        let r0 = sp.rem_euclid(h);
        let parts = if self.rows == 0 { Vec::new() } else if r0 + vh <= h { vec![([0, r0, bw, r0 + vh], (0, 0))] } else { vec![([0, r0, bw, h], (0, 0)), ([0, 0, bw, r0 + vh - h], (0, h - r0))] };
        let l = &mut self.layers[0];
        l.cv = ring;
        l.parts = parts;
        l.anchor = (x0 / s, y0 / s);
        l.clip = b;
        if fresh { l.dirty = vec![[0, 0, bw, h]]; } else { l.dirty.extend(dirty); }
        self.band = Some(bd);
    }
    /// 滚动条层：滚动条的视觉指纹变了才重画（只有滚动条那一窄条）
    fn update_bar_layer(&mut self, cx: &Ctx) {
        let s = cx.scale;
        if self.layers.len() < 2 { self.layers = vec![CompLayer::new(), CompLayer::new()]; }
        if !self.bar.visible { self.layers[1].parts.clear(); self.bar_drawn = None; self.bar_until = self.bar.busy_until(cx); return; }
        let r = self.bar.rect;
        let (x0, y0) = ((r.x * s).round(), (r.y * s).round());
        let (w, h) = (((r.right() * s).round() - x0).max(1.0) as u32, ((r.bottom() * s).round() - y0).max(1.0) as u32);
        let mut v = V::default();
        v.u(self.bar_key(cx)).f(x0).f(y0).u(w as u64).u(h as u64).u(cx.res.theme as u64).f(s);
        let key = v.key();
        let l = &mut self.layers[1];
        if self.bar_drawn != Some(key) || l.cv.pm.width() != w || l.cv.pm.height() != h {
            let mut cv = Canvas::new(w, h, s);
            cv.off = (x0, y0);
            self.bar.paint(&mut cv, cx);
            l.cv = cv;
            l.dirty = vec![[0, 0, w as i32, h as i32]];
            self.bar_drawn = Some(key);
        }
        l.parts = vec![([0, 0, w as i32, h as i32], (0, 0))];
        l.anchor = (x0 / s, y0 / s);
        l.clip = r;
        self.bar_until = self.bar.busy_until(cx);
    }
}

impl Control for TableW {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.read_style(cx); (480.0, HEAD_H + (self.rows.min(8).max(3)) as f32 * self.row_h() + 9.0) }
    fn measure_w(&mut self, cx: &Ctx, avail: f32) -> (f32, f32) { let m = self.measure(cx); (if avail.is_finite() { avail } else { m.0 }, m.1) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { if (r.w - self.rect.w).abs() > 0.01 { self.rect = r; let w = r.w; self.layout_cols(w); } else { self.rect = r; } }
    fn bounds(&self) -> Rect { crate::vis::inflate(self.rect, 4.0) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let now = cx.now;
        self.px_scale = cx.scale;
        self.read_style(cx);
        self.tick(now);
        if self.widths.iter().all(|w| *w == 0.0) { let w = self.rect.w; self.layout_cols(w); }
        self.sync_bar(cx);
        self.sync_fx(cx);
        self.sync_head(cx);
        let s = cx.scale;
        let _ = s;
        // 外框与 ui.card 相同：ControlCornerRadius 圆角、CardStrokeColorDefaultBrush 1 像素描边、CardBackgroundFillColorDefaultBrush 底
        crate::app::core::paint_card(cv, cx, self.rect);
        self.paint_head(cv, cx);
        // 表体与滚动条在自带的合成层里（update_layers），这里只画卡片底、表头与空表提示
        let b = self.body();
        if self.rows == 0 { self.paint_empty(cv, cx, b); }
        let n = self.cols.len();
        self.painted = Some(Painted { global: self.global_key(cx), head: (0..n).map(|i| self.head_key(i, now)).collect(), hcheck: self.hcheck_key(now) });
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        // 页面层里只有卡片底、表头与空表提示；表体与滚动条的变化走合成层，不触发页面重画
        let now = cx.now;
        v.u(self.global_key(cx));
        for i in 0..self.cols.len() { v.u(self.head_key(i, now)); }
        v.u(self.hcheck_key(now));
    }
    fn damage(&self, cx: &Ctx) -> Option<Vec<Rect>> {
        let p = self.painted.as_ref()?;
        if p.global != self.global_key(cx) || p.head.len() != self.cols.len() { return None; }
        let now = cx.now;
        let mut out = Vec::new();
        for i in 0..self.cols.len() { if p.head[i] != self.head_key(i, now) { out.push(self.head_damage(i)); } }
        if p.hcheck != self.hcheck_key(now) { out.push(crate::vis::inflate(self.hcheck_rect(), 2.0)); }
        Some(out)
    }
    fn update_layers(&mut self, cx: &Ctx) {
        let now = cx.now;
        self.px_scale = cx.scale;
        self.read_style(cx);
        self.tick(now);
        if self.widths.iter().all(|w| *w == 0.0) { let w = self.rect.w; if w > 0.0 { self.layout_cols(w); } }
        self.sync_bar(cx);
        self.sync_fx(cx);
        self.update_band(cx);
        self.update_bar_layer(cx);
    }
    fn comp_layers(&self) -> &[CompLayer] { &self.layers }
    fn comp_layers_mut(&mut self) -> &mut [CompLayer] { &mut self.layers }
    fn animating(&self, now: f64) -> bool {
        self.menu.animating(now) || self.smooth.is_some() || now < self.bar_until || self.fx.values().any(|f| f.animating(now)) || self.head_bg.iter().any(|b| b.animating(now)) || self.sep_bg.iter().any(|b| b.animating(now)) || (self.checks && self.head_check.animating(now))
    }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        let now = cx.now;
        self.tick(now);
        self.sync_bar(cx);
        if !self.enabled { return false; }
        if self.menu.is_open() {
            let hit = self.menu.input(e, cx);
            if let Some(i) = hit { self.picked = Some((self.menu_row, i)); }
            return hit.is_some();
        }
        self.touch = crate::app::touch_input() || self.touch && matches!(e, Input::Move(..) | Input::Up(..));
        let r = self.handle(e, cx);
        self.sync_bar(cx);
        self.bar_until = self.bar.busy_until(cx);
        r
    }
    fn wheel(&mut self, _x: f32, _y: f32, d: f32, _h: bool, cx: &Ctx) -> bool {
        self.sync_bar(cx);
        let ms = self.max_scroll();
        if ms <= 0.0 { return false; }
        let base = self.smooth.map(|s| s.1).unwrap_or(self.scroll);
        let to = (base - d * crate::scroll::WHEEL_LINES * crate::scroll::LINE).clamp(0.0, ms);
        // 已经到头：交给页面滚动
        if (to - base).abs() < 0.01 { return false; }
        self.smooth = Some((self.scroll, to, cx.now));
        self.bar.active_at = cx.now;
        self.bar_until = self.bar.busy_until(cx);
        true
    }
    fn pan(&mut self, _dx: f32, dy: f32, x: f32, y: f32, cx: &Ctx) -> (f32, f32) {
        if !self.rect.contains(x, y) && x > -1e5 { return (0.0, 0.0); }
        let before = self.scroll;
        self.scroll = (self.scroll + dy).clamp(0.0, self.max_scroll());
        self.smooth = None;
        if (self.scroll - before).abs() > 0.0 { self.bar.active_at = cx.now; self.sync_bar(cx); self.bar_until = self.bar.busy_until(cx); }
        (0.0, self.scroll - before)
    }
    fn wants_drag(&self, x: f32, y: f32) -> bool { self.sep_at(x, y).is_some() || (self.bar.visible && self.bar.rect.contains(x, y)) }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, _now: f64) { self.focused = f; self.kbd = kbd; if f && self.cursor_row.is_none() && self.rows > 0 { self.cursor_row = self.selected.first().and_then(|&d| self.view_of(d)).or(Some(0)); } }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) { self.enabled = e; }
    fn take_changed(&mut self) -> bool { std::mem::take(&mut self.changed) }
    fn cursor(&self, _cx: &Ctx, x: f32, y: f32) -> u8 { if self.resizing.is_some() || self.sep_at(x, y).is_some() { 3 } else { 0 } }
    fn pre_frame(&mut self, now: f64) -> bool { self.tick(now); self.need_rows }
    fn context_open(&mut self, at: Option<(f32, f32)>, _cx: &Ctx) -> bool {
        if !self.has_menu || !self.enabled { return false; }
        let (view, at, kbd) = match at {
            Some((x, y)) => match self.row_at(x, y) { Some(v) => (v, (x, y), false), None => return false },
            None => {
                // 菜单键、Shift+F10：在当前行的左下方打开
                let Some(v) = self.selected.first().and_then(|&d| self.view_of(d)).or(self.cursor_row).filter(|v| *v < self.rows) else { return false };
                let b = self.body();
                let y = b.y + 4.0 + (v as f32 + 0.75) * self.row_h() - self.scroll;
                (v, (b.x + self.pad_l + 8.0, y.clamp(b.y, b.bottom())), true)
            }
        };
        let row = self.data_row(view);
        if !self.selected.contains(&row) { self.selected = vec![row]; self.anchor = Some(view); self.changed = true; }
        self.cursor_row = Some(view);
        self.ask = Some((row, at, kbd));
        true
    }
    fn set_viewport(&mut self, vp: Rect) { self.menu.set_viewport(vp) }
    fn escape(&mut self, now: f64) -> bool { self.menu.escape(now) }
    fn popup(&self) -> Option<Rect> { self.menu.popup() }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> { self.menu.layer(cx) }
    fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> { self.menu.layer_cap(cx) }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) { self.menu.paint_layer(cv, cx) }
}

/// 空状态：图标大小、图标与标题的间距、标题与说明的间距、说明最宽多少
const EMPTY_ICON: f32 = 32.0;
const EMPTY_GAP: f32 = 12.0;
const EMPTY_SUB_GAP: f32 = 4.0;
const EMPTY_WIDTH: f32 = 440.0;
impl TableW {
    /// 没有数据时放得下图标、标题和两行说明的表格高度（含表头）
    pub const EMPTY_HEIGHT: f32 = HEAD_H + 156.0;
    /// 没有数据：图标 + 标题 + 可选的一句说明，在表体里上下左右居中；没给图标时只有一行字（LetRecovery 补丁 0008）
    fn paint_empty(&self, cv: &mut Canvas, cx: &Ctx, b: Rect) {
        let title = if self.empty.is_empty() { crate::i18n::tr("暂无数据") } else { self.empty.clone() };
        let (fg, fg2) = (solid(cx, "TextFillColorPrimaryBrush"), solid(cx, "TextFillColorSecondaryBrush"));
        if self.empty_icon == '\0' {
            let w = draw::text_w(cx, &title, 14.0, 400);
            draw::text_vc(cv, cx, &title, b.x + (b.w - w) * 0.5, b.y, b.h.min(120.0), 14.0, 400, fg2);
            return;
        }
        let (title_h, sub_h) = (draw::line_h(cx, 14.0, 600), draw::line_h(cx, 12.0, 400));
        let sub = if self.empty_sub.is_empty() { Vec::new() } else { cx.fonts.wrap(&self.empty_sub, 12.0, 400, (b.w - 32.0).clamp(1.0, EMPTY_WIDTH)) };
        let under = if sub.is_empty() { 0.0 } else { EMPTY_SUB_GAP + sub_h * sub.len() as f32 };
        let mut y = b.y + ((b.h - EMPTY_ICON - EMPTY_GAP - title_h - under) * 0.5).max(8.0);
        let x = b.x + (b.w - EMPTY_ICON) * 0.5;
        // 没有这个字形时（Win7、PE 没有图标字体）用随包都有的 Info
        if !draw::glyph(cv, cx, self.empty_icon, x, y, EMPTY_ICON, fg2) { draw::glyph(cv, cx, '\u{E946}', x, y, EMPTY_ICON, fg2); }
        y += EMPTY_ICON + EMPTY_GAP;
        let w = draw::text_w(cx, &title, 14.0, 600);
        draw::text(cv, cx, &title, b.x + (b.w - w) * 0.5, y, 14.0, 600, fg);
        y += title_h + EMPTY_SUB_GAP;
        let asc = cx.fonts.line(12.0, 400).0;
        for line in &sub {
            cx.fonts.draw(cv, line, lr(b.x + (b.w - line.width) * 0.5, cx.scale), lr(y + asc, cx.scale), fg2, None);
            y += sub_h;
        }
    }
    fn handle(&mut self, e: &Input, cx: &Ctx) -> bool {
        let now = cx.now;
        match *e {
            Input::Move(x, y) => {
                if let Some((i, x0, w0)) = self.resizing { let nw = (w0 + x - x0).max(self.cols[i].min_w); self.user_w[i] = Some(nw); let w = self.rect.w; self.layout_cols(w); return false; }
                if self.bar.capturing() {
                    if let Some(o) = self.bar.input(e, cx) { self.scroll = o; self.smooth = None; }
                    self.bar.active_at = now;
                    return false;
                }
                self.bar.input(e, cx);
                if self.body().contains(x, y) { self.bar.active_at = now; }
                let on_bar = self.bar.visible && self.bar.hit(cx, x, y);
                self.over_sep = self.sep_at(x, y);
                self.over_head = if self.over_sep.is_some() { None } else { self.head_at(x, y) };
                self.over_hcheck = self.checks && self.hcheck_hit().contains(x, y);
                self.over_row = if on_bar { None } else { self.row_at(x, y) };
                if self.pressed_row.is_some() && self.over_row != self.pressed_row { self.pressed_row = None; }
                false
            }
            Input::Down(x, y, _clicks) => {
                if let Some(i) = self.sep_at(x, y) { self.resizing = Some((i, x, self.widths[i])); return false; }
                if self.bar.visible && self.bar.hit(cx, x, y) {
                    if let Some(o) = self.bar.input(e, cx) { self.scroll = o; self.smooth = None; }
                    self.bar.active_at = now;
                    return false;
                }
                if self.checks && self.hcheck_hit().contains(x, y) { self.pressed_hcheck = true; self.over_hcheck = true; return false; }
                if let Some(i) = self.head_at(x, y) { if self.cols[i].sortable { self.pressed_head = Some(i); self.over_head = Some(i); } return false; }
                if let Some(v) = self.row_at(x, y) { self.pressed_row = Some(v); }
                false
            }
            Input::Up(x, y) => {
                if self.resizing.take().is_some() { return false; }
                if self.bar.capturing() { if let Some(o) = self.bar.input(e, cx) { self.scroll = o; } return false; }
                if std::mem::take(&mut self.pressed_hcheck) {
                    if self.hcheck_hit().contains(x, y) {
                        let before = self.selected.len();
                        if self.all_checked() == Some(true) { self.selected.clear(); } else { self.selected = (0..self.rows).map(|v| self.data_row(v)).collect(); }
                        if self.selected.len() != before { self.changed = true; return true; }
                    }
                    return false;
                }
                if let Some(i) = self.pressed_head.take() {
                    if self.head_at(x, y) == Some(i) {
                        self.sort = match self.sort { Some((c, true)) if c == i => Some((i, false)), Some((c, false)) if c == i => None, _ => Some((i, true)) };
                        self.sort_changed = true; self.changed = true; self.need_rows = true;
                        return true;
                    }
                    return false;
                }
                if let Some(v) = self.pressed_row.take() {
                    if self.row_at(x, y) == Some(v) {
                        let (ctrl, shift) = crate::app::win_mods();
                        self.click_row(v, ctrl, shift, now);
                        return self.changed;
                    }
                }
                false
            }
            Input::Leave => {
                self.over_row = None; self.over_head = None; self.over_sep = None; self.over_hcheck = false;
                self.bar.input(e, cx);
                if self.resizing.is_none() { self.pressed_head = None; }
                false
            }
            Input::Key { vk, down: true, ctrl, shift } => {
                if self.rows == 0 { return false; }
                let rh = self.row_h();
                let page = ((self.body().h / rh).floor() as usize).max(1);
                let cur = self.cursor_row.unwrap_or(0);
                let nv = match vk {
                    0x26 => Some(cur.saturating_sub(1)), 0x28 => Some(if self.cursor_row.is_none() { 0 } else { (cur + 1).min(self.rows - 1) }),
                    0x21 => Some(cur.saturating_sub(page)), 0x22 => Some((cur + page).min(self.rows - 1)),
                    0x24 => Some(0), 0x23 => Some(self.rows - 1),
                    0x41 if ctrl && self.multi => { self.selected = (0..self.rows).map(|v| self.data_row(v)).collect(); self.changed = true; return true; }
                    0x20 if self.multi => { let d = self.data_row(cur); if let Some(p) = self.selected.iter().position(|&x| x == d) { self.selected.remove(p); } else { self.selected.push(d); } self.changed = true; return true; }
                    0x43 if ctrl => { self.copied = self.cursor_row.map(|v| self.data_row(v)).or(self.selected.first().copied()); return self.copied.is_some(); }
                    0x0D => { if let Some(v) = self.cursor_row { self.activated = Some(self.data_row(v)); self.changed = true; return true; } None }
                    _ => None,
                };
                if let Some(v) = nv {
                    self.cursor_row = Some(v);
                    if !(self.multi && ctrl) {
                        let before = self.selected.clone();
                        if self.multi && shift { let a = self.anchor.unwrap_or(cur); self.selected = (a.min(v)..=a.max(v)).map(|k| self.data_row(k)).collect(); } else { self.selected = vec![self.data_row(v)]; self.anchor = Some(v); }
                        if before != self.selected { self.changed = true; }
                    }
                    self.reveal(v, now);
                    return self.changed;
                }
                false
            }
            _ => false,
        }
    }
}

impl<'a> Ui<'a> {
    /// 表格：rows 为数据行数，cell(行, 列) 返回单元格文字
    #[track_caller]
    pub fn table<F: FnMut(usize, usize) -> String>(&mut self, st: &mut TableState, cols: &[Column], rows: usize, mut cell: F) -> Resp<'_, 'a, TableW> {
        let id = self.next_id();
        let fonts: &Ctx = self.cx;
        let now = self.cx.now;
        let fs = fonts.res.v_num(lvi(fonts, "FontSize")).unwrap_or(14.0);
        let (w, ev, _) = self.widget(id, || TableW::new(cols.to_vec()));
        // 列定义变化（标题翻译、列数）
        let same = w.cols.len() == cols.len() && w.cols.iter().zip(cols).all(|(a, b)| a.title == b.title && a.width == b.width && a.align == b.align);
        if !same { let n = cols.len(); w.cols = cols.to_vec(); if w.widths.len() != n { w.widths = vec![0.0; n]; w.user_w = vec![None; n]; w.auto_w = vec![0.0; n]; } let rw = w.rect.w; if rw > 0.0 { w.layout_cols(rw); } }
        let data_changed = w.rows != rows || w.version != st.version;
        if data_changed { w.rows = rows; w.version = st.version; w.cache.clear(); w.cache_range = (0, 0); w.need_rows = true; w.selected.retain(|&d| d < rows); }
        // 选择 / 排序 / 确认：用户改的写回应用；应用改的同步给表格
        let mut ev = ev;
        if let Some(c) = w.copied.take() { st.copied = Some(c); }
        // 右键点中另一行时也换了选中的行
        if ev.changed || w.ask.is_some() {
            st.selected = w.selected.clone();
            if w.sort_changed { st.sort = w.sort; w.sort_changed = false; }
            if let Some(a) = w.activated.take() { st.activated = Some(a); ev.activated = true; }
        } else {
            if st.selected != w.selected { w.selected = st.selected.iter().copied().filter(|&d| d < rows).collect(); }
            if st.sort != w.sort { w.sort = st.sort; }
        }
        // 排序（内部按文字自然顺序）
        let key = w.sort.map(|(c, a)| (c, a, rows, w.version));
        if key != w.sorted_for {
            w.sorted_for = key;
            match w.sort {
                Some((c, asc)) if c < cols.len() => {
                    let keys: Vec<String> = (0..rows).map(|r| cell(r, c)).collect();
                    let mut p: Vec<usize> = (0..rows).collect();
                    p.sort_by(|&a, &b| { let o = natural_cmp(&keys[a], &keys[b]); if asc { o } else { o.reverse() } });
                    w.perm = Some(p);
                }
                _ => w.perm = None,
            }
            w.cache.clear(); w.cache_range = (0, 0); w.need_rows = true;
        }
        // 取可见区域附近的行（前后各多取 120 行）
        w.tick(now);
        if w.need_rows {
            let (a, z) = w.visible();
            let (a, z) = (a.saturating_sub(120), (z + 120).min(rows));
            let mut fresh: HashMap<usize, Vec<String>> = HashMap::with_capacity(z - a);
            for v in a..z { let d = w.data_row(v); let row = match w.cache.remove(&d) { Some(r) => r, None => (0..cols.len()).map(|c| cell(d, c)).collect() }; fresh.insert(d, row); }
            w.cache = fresh; w.cache_range = (a, z); w.want = (a, z); w.need_rows = false;
        }
        // 自动列宽：列头（内边距 12 + 文字 + 排序图标格 32）与已取的行里最宽的文字（左右各 12）
        let auto: Vec<f32> = cols.iter().enumerate().map(|(i, c)| {
            if c.width != ColW::Auto { return 0.0; }
            let mut m = 2.0 * PAD + draw::text_w(fonts, &c.title, fonts.res.num("ControlContentThemeFontSize").unwrap_or(14.0), 400) + SORT_GAP + HEAD_FONT;
            for row in w.cache.values().take(200) { if let Some(t) = row.get(i) { m = m.max(draw::text_w(fonts, t, fs, 400) + 2.0 * PAD); } }
            m.ceil()
        }).collect();
        if auto != w.auto_w { w.auto_w = auto; let rw = w.rect.w; if rw > 0.0 { w.layout_cols(rw); } }
        Resp::new(self, id, ev).fill()
    }
}
impl<'u, 'a> Resp<'u, 'a, TableW> {
    /// 右键菜单（菜单键、Shift+F10 也能打开）：右键点哪一行就选中哪一行，`items` 按这一行给出菜单。
    /// 选了菜单里的一项时返回 (数据行, 第几项)。写在一串设置的最后
    pub fn context_menu(mut self, items: impl FnOnce(usize) -> Vec<MenuItem>) -> Option<(usize, usize)> {
        let cx = self.ui.cx;
        let w = self.w()?;
        w.has_menu = true;
        if let Some((row, at, kbd)) = w.ask.take().filter(|a| a.0 < w.rows) {
            w.menu_row = row;
            w.menu.open(&items(row), at, kbd, cx);
        }
        w.picked.take().filter(|p| p.0 < w.rows)
    }
    /// 允许多选（Ctrl / Shift）
    pub fn multi(mut self) -> Self { if let Some(w) = self.w() { w.multi = true; } self }
    /// 多选 + 左侧勾选列
    pub fn checkboxes(mut self) -> Self { if let Some(w) = self.w() { w.multi = true; w.checks = true; } self }
    /// 斑马纹
    pub fn striped(mut self) -> Self { if let Some(w) = self.w() { w.striped = true; } self }
    /// 没有数据时显示的文字（自动翻译）
    pub fn empty_text(mut self, t: &str) -> Self { let t = crate::i18n::tr(t); if let Some(w) = self.w() { w.empty = t; } self }
    /// 没有数据时显示图标、标题和一句说明（不要说明就传空串；文字自动翻译）。高度至少给 [`TableW::EMPTY_HEIGHT`]
    pub fn empty(mut self, icon: char, title: &str, subtitle: &str) -> Self {
        let (title, subtitle) = (crate::i18n::tr(title), crate::i18n::tr(subtitle));
        if let Some(w) = self.w() { w.empty = title; w.empty_icon = icon; w.empty_sub = subtitle; }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::headless::Headless;
    use crate::app::App;
    use crate::res::Theme;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Demo { table: TableState, log: Rc<RefCell<Vec<String>>> }
    fn harness(with_menu: bool) -> (Headless, Rc<RefCell<Vec<String>>>) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let app = App::new("t").page("t", '\0', move |ui, s: &mut Demo| {
            let table = ui.table(&mut s.table, &[Column::new("名称")], 5, |r, _| format!("第 {r} 行")).height(300.0);
            // 每一行的菜单可以不同
            let items = |row: usize| if row == 3 { vec!["打开".into(), "安装".into()] } else { vec![MenuItem::new("打开")] };
            if let Some((row, item)) = if with_menu { table.context_menu(items) } else { None } { s.log.borrow_mut().push(format!("{row}:{item}")); }
            if let Some(row) = s.table.take_copied() { s.log.borrow_mut().push(format!("copy {row}")); }
            if let Some(row) = s.table.first() { let t = format!("sel {row}"); if !s.log.borrow().contains(&t) { s.log.borrow_mut().push(t); } }
        });
        let (cfg, build) = app.into_parts(Demo { table: TableState::default(), log: log.clone() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.2);
        (h, log)
    }
    fn table(h: &mut Headless) -> &mut TableW { h.root.core.nodes.values_mut().find_map(|n| n.w.as_any_mut().downcast_mut::<TableW>()).expect("table") }
    /// 第 row 行中间（窗口坐标）
    fn at(h: &mut Headless, row: usize) -> (f32, f32) {
        let (b, rh) = (table(h).body(), table(h).row_h());
        let o = h.root.page_org;
        (o.0 + b.x + 60.0, o.1 + b.y + 4.0 + (row as f32 + 0.5) * rh)
    }

    /// 标了 stretch 的表格：窗口有空余就长高，正好用满，不出滚动条；窗口变小再缩回来，不矮于原来、不高于给的上限
    #[test]
    fn a_stretchy_table_fills_the_window() {
        let app = App::new("t").page("t", '\0', |ui, s: &mut Demo| {
            ui.text("上面的文字");
            ui.table(&mut s.table, &[Column::new("名称")], 90, |r, _| format!("第 {r} 行")).height(200.0).stretch(700.0);
            let _ = ui.button("下面的按钮").clicked();
        });
        let (cfg, build) = app.into_parts(Demo::default());
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        let mut tall = |w: u32, height: u32| {
            h.root.set_size(w, height, 1.0);
            h.settle(0.3);
            (table(&mut h).rect().h, h.root.extent.1, h.root.viewport.h)
        };
        let (first, page, view) = tall(900, 600);
        assert!(first > 250.0 && (page - view).abs() <= 1.0, "{first} {page} {view}");
        let (taller, page, view) = tall(900, 800);
        assert!((taller - first - 200.0).abs() <= 1.0 && (page - view).abs() <= 1.0, "{taller} {page} {view}");
        assert_eq!(tall(900, 2000).0, 700.0);
        assert_eq!(tall(900, 260).0, 200.0);
        assert_eq!(tall(900, 600).0, first);
    }

    /// 信息栏弹出来占了地方：表格跟着让出高度，页面仍然正好放下；收起来再长回去
    #[test]
    fn a_stretchy_table_makes_room_for_the_info_bar() {
        let app = App::new("t").page("t", '\0', |ui, s: &mut Demo| {
            if s.log.borrow_mut().pop().is_some() { ui.toast("标题", "说明", crate::app::Severity::Error); }
            ui.table(&mut s.table, &[Column::new("名称")], 90, |r, _| format!("第 {r} 行")).height(200.0).stretch(2000.0);
        });
        let log: Rc<RefCell<Vec<String>>> = Rc::default();
        let (cfg, build) = app.into_parts(Demo { table: TableState::default(), log: log.clone() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.5);
        let full = table(&mut h).rect().h;
        log.borrow_mut().push("开".into());
        h.root.refresh();
        for _ in 0..60 { h.step(1.0 / 60.0); }
        assert!(table(&mut h).rect().h < full - 20.0, "信息栏没有占地方？");
        assert!((h.root.extent.1 - h.root.viewport.h).abs() <= 1.0);
    }

    /// 对话框里的表格不按页面的空余长高
    #[test]
    fn a_table_in_a_dialog_keeps_its_height() {
        let app = App::new("t").page("t", '\0', |ui, s: &mut Demo| {
            ui.text("页面上只有一行字");
            let mut open = true;
            ui.dialog_with(&mut open, "对话框", |ui| {
                ui.table(&mut s.table, &[Column::new("名称")], 90, |r, _| format!("第 {r} 行")).height(200.0).stretch(2000.0);
            }, "确定", "", "关闭");
        });
        let (cfg, build) = app.into_parts(Demo::default());
        let mut h = Headless::new(cfg, build, 900.0, 700.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(1.0);
        assert_eq!(table(&mut h).rect().h, 200.0);
    }

    #[test]
    fn a_right_click_selects_the_row_and_offers_what_fits_it() {
        let (mut h, log) = harness(true);
        let (x, y) = at(&mut h, 3);
        h.right_click(x, y);
        h.settle(0.5);
        assert!(table(&mut h).menu.is_open());
        assert_eq!(log.borrow().as_slice(), ["sel 3"]);
        let p = table(&mut h).menu.popup().unwrap();
        let o = h.root.page_org;
        // 第二项
        h.click(o.0 + p.x + 30.0, o.1 + p.bottom() - 16.0);
        h.settle(0.3);
        assert_eq!(log.borrow().as_slice(), ["sel 3", "3:1"]);
        assert!(!table(&mut h).menu.is_open());
        // 点别处只关闭菜单
        let (x, y) = at(&mut h, 1);
        h.right_click(x, y);
        h.settle(0.5);
        h.click(880.0, 590.0);
        h.settle(0.3);
        assert!(!table(&mut h).menu.is_open());
        assert_eq!(log.borrow().as_slice(), ["sel 3", "3:1", "sel 1"]);
    }

    #[test]
    fn the_keyboard_opens_the_menu_and_copies() {
        let (mut h, log) = harness(true);
        let (x, y) = at(&mut h, 2);
        h.click(x, y);
        h.with_ctx(|r, cx| r.context_menu(None, cx));
        h.settle(0.5);
        assert!(table(&mut h).menu.is_open());
        h.key(0x0D);
        h.settle(0.3);
        h.input(Input::Key { vk: 0x43, down: true, shift: false, ctrl: true });
        h.settle(0.1);
        assert_eq!(log.borrow().as_slice(), ["sel 2", "2:0", "copy 2"]);
    }

    /// 空表格：说明文字参与指纹（换了要重画），没有数据时键盘和鼠标都不出错
    #[test]
    fn an_empty_table_shows_an_icon_a_title_and_a_hint() {
        let hint = Rc::new(RefCell::new(String::new()));
        let text = hint.clone();
        let app = App::new("t").page("t", '\0', move |ui, s: &mut Demo| {
            let hint = text.borrow().clone();
            ui.table(&mut s.table, &[Column::new("名称")], 0, |_, _| String::new()).empty('\u{E946}', "没有内容", &hint).height(TableW::EMPTY_HEIGHT);
        });
        let (cfg, build) = app.into_parts(Demo { table: TableState::default(), log: Default::default() });
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, Theme::Light, crate::text::Fonts::load(None));
        h.settle(0.2);
        let before = h.with_ctx(|r, cx| r.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<TableW>()).map(|t| t.global_key(cx)));
        *hint.borrow_mut() = "一句说明".into();
        h.root.invalidate_all();
        h.settle(0.2);
        let after = h.with_ctx(|r, cx| r.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<TableW>()).map(|t| t.global_key(cx)));
        assert!(before.is_some() && before != after);
        let (x, y) = at(&mut h, 0);
        h.click(x, y);
        h.key(0x28);
        assert!(table(&mut h).selected.is_empty());
    }

    #[test]
    fn there_is_no_menu_on_empty_space_or_without_items() {
        let (mut h, _) = harness(true);
        let (x, y) = at(&mut h, 6);
        h.right_click(x, y);
        assert!(!table(&mut h).menu.is_open());
        let (mut h, _) = harness(false);
        let (x, y) = at(&mut h, 1);
        h.right_click(x, y);
        h.settle(0.2);
        assert!(!table(&mut h).menu.is_open());
    }
}
