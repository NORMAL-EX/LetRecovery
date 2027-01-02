//! ext_b —— 并行分支（另一个对话）负责的控件与演示页。本目录只属于 ext_b 分支，主线不修改这里的任何文件。
//! 接口见 crate::ext（Control / PageDef）与 crate::scene::PageBuilder；约定见同目录 README.md。
//!
//! 主线只在三处调用本模块（签名保持不变）：
//! - `pages()`：演示页列表，场景按顺序挂到 NavigationView 菜单（主线页面之后、Settings 之前）；
//! - `default_style_for(key)`：显式样式之下的隐式默认样式（gen::default_style_for 主线表查不到时问这里）；
//! - `controls_matrix(out, fonts)`：fluent-headless --controls / --ext-b 时输出本分支控件的状态图。
//!
//! 第一批：Slider（slider.rs）、ProgressBar（progressbar.rs）、RatingControl（rating.rs）、NumberBox（numberbox.rs）；
//! 可复用模块：ToolTip 浮层（tooltip.rs）、公共工具（common.rs）。
//! 第二轮（v16，本对话兼任主线）：RadioButton / RadioButtons（radio.rs）。
//! 演示页文案取自 WinUI-Gallery@6da9e3ab 对应页面（各 build_* 注释标出 文件:行）；Gallery 里的 RadioButtons 选项现在用真正的 RadioButtons。
mod common;
pub mod combobox;
pub mod numberbox;
pub mod progressbar;
pub mod radio;
pub mod rating;
pub mod slider;
pub mod tooltip;

use crate::controls::{CheckBox, Label};
use crate::ext::{Control, PageDef};
use crate::geom::Rect;
use crate::gen::tokens;
use crate::res::StyleDef;
use crate::scene::{find_ext_mut, find_mut, Item, PageBuilder, W, GAP, SEC};
use crate::text::Fonts;
use crate::ui::Ctx;
use numberbox::{NumberBox, NumberFormat, SpinMode};
use progressbar::ProgressBar;
use radio::{OutputBorder, RadioButtons};
use rating::RatingControl;
use slider::{Slider, TickPlacement};

/// 本分支的演示页（按导航菜单顺序）。导航图标为 SymbolIcon 的 Symbol 码位（EnumValueTable.g.h）：
/// Edit 0xE104、Clock 0xE121、List 0xE14C、SolidStar 0xE1CF、Add 0xE109（回退图标见 icons.manifest）
pub fn pages() -> Vec<PageDef> {
    vec![
        PageDef { title: "Slider", glyph: '\u{E104}', build: build_slider, on_change: Some(slider_hook) },
        PageDef { title: "ProgressBar", glyph: '\u{E121}', build: build_progress, on_change: Some(progress_hook) },
        PageDef { title: "RadioButton", glyph: '\u{E14C}', build: build_radio, on_change: Some(radio_hook) },
        PageDef { title: "RatingControl", glyph: '\u{E1CF}', build: build_rating, on_change: Some(rating_hook) },
        PageDef { title: "NumberBox", glyph: '\u{E109}', build: build_numberbox, on_change: Some(numberbox_hook) },
        // 导航图标暂用 Symbol.List（与 Expander、RadioButton 页相同，回退图标已登记）
        PageDef { title: "ComboBox", glyph: '\u{E14C}', build: build_combobox, on_change: Some(combobox_hook) },
    ]
}

/// 隐式默认样式：NumberBoxPopupSpinButtonStyle（NumberBox.xaml:193）没有 BasedOn，其下的默认样式是隐式 RepeatButton 样式
///（RepeatButton_themeresources.xaml:77 BasedOn DefaultRepeatButtonStyle）——Background 等 Setter 从那里来。
pub fn default_style_for(key: &str) -> Option<&'static StyleDef> {
    match key {
        "NumberBoxPopupSpinButtonStyle" => Some(&tokens::STYLE_B_REPEATBUTTON),
        _ => None,
    }
}

/// 输出标签（Gallery 的 ControlExample.Output TextBlock）
fn out_label(text: &str) -> W { W::Label(Label::new(text, &tokens::STYLE_TEXT_BODY, "TextFillColorPrimaryBrush")) }
/// double.ToString() 的常见形式（整数不带小数点）
fn fmt_value(v: f64) -> String { format!("{}", v) }

// ───────────────────────────── Slider ─────────────────────────────

fn build_slider(b: &mut PageBuilder) {
    // SliderPage.xaml:24-27：Slider1 Width=200；Output = Value
    let s1 = b.add("b_slider1", true, Box::new(Slider::new(200.0)));
    let o1 = b.add_w("b_slider1_out", false, out_label("0"));
    b.row(0.0, vec![s1, o1]);
    // :117-127：Slider2 Header "Control header"，Minimum / Maximum / StepFrequency / SmallChange 绑定 NumberBox 选项（初值 500 / 1000 / 10 / 10，:56-98），Value 800
    let mut s2 = Slider::new(200.0);
    s2.header = Some("Control header".into());
    s2.set_range(500.0, 1000.0, 800.0);
    s2.step_frequency = 10.0;
    s2.small_change = 10.0;
    let s2 = b.add("b_slider2", true, Box::new(s2));
    let o2 = b.add_w("b_slider2_out", false, out_label("800"));
    b.row(SEC, vec![s2, o2]);
    // :143-150：Slider3 Width=290、TickFrequency=20、TickPlacement=Outside；SnapsTo 选项（:157-165 RadioButtons "Snaps to:" StepValues / Ticks）
    let mut s3 = Slider::new(290.0);
    s3.tick_frequency = 20.0;
    s3.tick_placement = TickPlacement::Outside;
    let s3 = b.add("b_slider3", true, Box::new(s3));
    let o3 = b.add_w("b_slider3_out", false, out_label("0"));
    let sn = b.add("b_slider3_snap", true, Box::new(RadioButtons::new(Some("Snaps to:"), &["StepValues", "Ticks"], Some(0))));
    b.row(SEC, vec![s3, o3, sn]);
    // :175-184：Slider4 Width=100 Height=100 Maximum=50 Minimum=-50 Orientation=Vertical TickFrequency=10 TickPlacement=Outside
    let mut s4 = Slider::new_vertical(100.0, 100.0);
    s4.set_range(-50.0, 50.0, 0.0);
    s4.tick_frequency = 10.0;
    s4.tick_placement = TickPlacement::Outside;
    let s4 = b.add("b_slider4", true, Box::new(s4));
    let o4 = b.add_w("b_slider4_out", false, out_label("0"));
    b.row(SEC, vec![s4, o4]);
    // 禁用态（任务要求；Gallery 页面没有对应示例，无文字）
    let mut s5 = Slider::new(200.0);
    s5.set_value(50.0);
    s5.enabled = false;
    let s5 = b.add("b_slider_disabled", false, Box::new(s5));
    b.row(SEC, vec![s5]);
}
fn slider_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    let id = items[i].id;
    let out = match id { "b_slider1" => "b_slider1_out", "b_slider2" => "b_slider2_out", "b_slider3" => "b_slider3_out", "b_slider4" => "b_slider4_out", _ => "" };
    if !out.is_empty() {
        let v = find_ext_mut::<Slider>(items, id).map(|s| s.value);
        if let (Some(v), Some(W::Label(l))) = (v, find_mut(items, out)) { l.text = fmt_value(v); }
    }
    if id == "b_slider3_snap" {
        // SnapsToRadioButtons_SelectionChanged：0 → StepValues、1 → Ticks
        let ticks = find_ext_mut::<RadioButtons>(items, id).map(|g| g.selected == Some(1)).unwrap_or(false);
        if let Some(s) = find_ext_mut::<Slider>(items, "b_slider3") { s.snaps_to_ticks = ticks; }
    }
}

// ───────────────────────────── ProgressBar ─────────────────────────────

fn build_progress(b: &mut PageBuilder) {
    // ProgressBarPage.xaml:21-27：Width=130、IsIndeterminate=True；ShowPaused / ShowError 绑定选项（:29-36 RadioButtons "Progress state"：Running / Paused / Error）
    let p1 = b.add("b_pb_indet", true, Box::new(ProgressBar::new(130.0, true)));
    let o1 = b.add("b_pb_state", true, Box::new(RadioButtons::new(Some("Progress state"), &["Running", "Paused", "Error"], Some(0))));
    b.row(0.0, vec![p1, o1]);
    // :45-63：Width=130 的确定进度条 + "Progress" 标签 + NumberBox（Maximum 100、Minimum 0、SpinButtonPlacementMode=Inline、Value 0）
    let p2 = b.add("b_pb_det", true, Box::new(ProgressBar::new(130.0, false)));
    let lb = b.add_w("b_pb_label", false, out_label("Progress"));
    let mut nb = NumberBox::new();
    nb.minimum = 0.0;
    nb.maximum = 100.0;
    nb.spin = SpinMode::Inline;
    nb.set_value(0.0);
    let nb = b.add("b_pb_nb", true, Box::new(nb));
    b.row(SEC, vec![p2, lb, nb]);
}
fn progress_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    let id = items[i].id;
    if id == "b_pb_state" {
        // ShowPaused / ShowError 绑定 PausedRB / ErrorRB 的 IsChecked（ProgressBarPage.xaml:21-27）
        let sel = find_ext_mut::<RadioButtons>(items, id).and_then(|g| g.selected).unwrap_or(0);
        if let Some(p) = find_ext_mut::<ProgressBar>(items, "b_pb_indet") { p.show_paused = sel == 1; p.show_error = sel == 2; }
    }
    if id == "b_pb_nb" {
        // ProgressValue_ValueChanged（ProgressBarPage.xaml.cs:15-26）：NaN 时把 NumberBox 设回 0
        let v = find_ext_mut::<NumberBox>(items, id).map(|n| n.value).unwrap_or(0.0);
        if v.is_nan() {
            if let Some(n) = find_ext_mut::<NumberBox>(items, id) { n.set_value(0.0); }
        }
        let v = if v.is_nan() { 0.0 } else { v };
        if let Some(p) = find_ext_mut::<ProgressBar>(items, "b_pb_det") { p.set_value(v); }
    }
}

// ───────────────────────────── RadioButton ─────────────────────────────

fn build_radio(b: &mut PageBuilder) {
    // RadioButtonPage.xaml:14-34：RadioButtons Header "Options:"，三个 RadioButton（Option 1 / 2 / 3，初始都未选中）；输出 "Select an option."
    let g1 = b.add("b_rb_options", true, Box::new(RadioButtons::new(Some("Options:"), &["Option 1", "Option 2", "Option 3"], None)));
    let o1 = b.add_w("b_rb_options_out", false, out_label("Select an option."));
    b.row(0.0, vec![g1, o1]);
    // :35-56：Background（MaxColumns 3、SelectedIndex 0）与 Border（MaxColumns 3、SelectedIndex 1）两组，选项 Green / Yellow / White；
    // 下面的输出 Border（Margin 0,10,0,10）。初始颜色取 XAML 值（白底金边）：SelectionChanged 在 ControlOutput 创建之前触发、被 null 检查跳过（推断）
    let mut bg = RadioButtons::new(Some("Background"), &["Green", "Yellow", "White"], Some(0));
    bg.max_columns = 3;
    let bg = b.add("b_rb_bg", true, Box::new(bg));
    b.row(SEC, vec![bg]);
    let mut bd = RadioButtons::new(Some("Border"), &["Green", "Yellow", "White"], Some(1));
    bd.max_columns = 3;
    let bd = b.add("b_rb_border", true, Box::new(bd));
    b.row(0.0, vec![bd]);
    let ob = b.add("b_rb_out", false, Box::new(OutputBorder::new()));
    b.row(10.0, vec![ob]);
}
fn radio_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    let id = items[i].id;
    let sel = find_ext_mut::<RadioButtons>(items, id).and_then(|g| g.selected_item().map(|t| t.to_string()));
    match id {
        // RadioButton_Checked（RadioButtonPage.xaml.cs:12-15）
        "b_rb_options" => { if let (Some(t), Some(W::Label(l))) = (sel, find_mut(items, "b_rb_options_out")) { l.text = format!("You selected {}", t); } }
        // BackgroundColor_SelectionChanged（:16-32）：Colors.Yellow / Green / White
        "b_rb_bg" => {
            let c = match sel.as_deref() { Some("Yellow") => Some(0xFFFF_FF00), Some("Green") => Some(0xFF00_8000), Some("White") => Some(0xFFFF_FFFF), _ => None };
            if let (Some(c), Some(o)) = (c, find_ext_mut::<OutputBorder>(items, "b_rb_out")) { o.background = c; }
        }
        // BorderBrush_SelectionChanged（:33-49）：Colors.Gold / DarkGreen / White
        "b_rb_border" => {
            let c = match sel.as_deref() { Some("Yellow") => Some(0xFFFF_D700), Some("Green") => Some(0xFF00_6400), Some("White") => Some(0xFFFF_FFFF), _ => None };
            if let (Some(c), Some(o)) = (c, find_ext_mut::<OutputBorder>(items, "b_rb_out")) { o.border = c; }
        }
        _ => {}
    }
}

// ───────────────────────────── RatingControl ─────────────────────────────

fn build_rating(b: &mut PageBuilder) {
    // RatingControlPage.xaml:13-20：Caption "312 ratings"；IsClearEnabled / IsReadOnly 绑定两个复选框（:27-33，初始未勾选）
    let mut r1 = RatingControl::new();
    r1.caption = "312 ratings".into();
    r1.clear_enabled = false;
    let r1 = b.add("b_rating1", true, Box::new(r1));
    let o1 = b.add_w("b_rating1_out", false, out_label("-1"));
    b.row(0.0, vec![r1, o1]);
    let c1 = b.add_w("b_rating_clear", true, W::Check(CheckBox::new("IsClearEnabled", false)));
    let t1 = b.add_w("b_rating_hint", false, out_label("Swipe left or click again to clear your rating."));
    let c2 = b.add_w("b_rating_readonly", true, W::Check(CheckBox::new("IsReadOnly", false)));
    b.row(GAP, vec![c1, t1, c2]);
    // :38-55：PlaceholderValue 双向绑定 Slider（Header "PlaceholderValue"、Maximum 5、Minimum 0、SmallChange 0.5、StepFrequency 0.5，StackPanel Width 220）
    let r2 = b.add("b_rating2", true, Box::new(RatingControl::new()));
    let mut sl = Slider::new(220.0);
    sl.header = Some("PlaceholderValue".into());
    sl.set_range(0.0, 5.0, 0.0);
    sl.small_change = 0.5;
    sl.step_frequency = 0.5;
    let sl = b.add("b_rating_slider", true, Box::new(sl));
    b.row(SEC, vec![r2, sl]);
}
fn rating_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    let id = items[i].id;
    match id {
        "b_rating1" => {
            // RatingControl1_ValueChanged（RatingControlPage.xaml.cs:15-18）：Caption = "Your rating"
            let v = find_ext_mut::<RatingControl>(items, id).map(|r| { r.caption = "Your rating".into(); r.value });
            if let (Some(v), Some(W::Label(l))) = (v, find_mut(items, "b_rating1_out")) { l.text = fmt_value(v); }
        }
        "b_rating_clear" | "b_rating_readonly" => {
            let on = matches!(find_mut(items, id), Some(W::Check(c)) if c.checked == Some(true));
            if let Some(r) = find_ext_mut::<RatingControl>(items, "b_rating1") {
                if id == "b_rating_clear" { r.clear_enabled = on; } else { r.read_only = on; }
            }
        }
        "b_rating_slider" => {
            let v = find_ext_mut::<Slider>(items, id).map(|s| s.value);
            if let (Some(v), Some(r)) = (v, find_ext_mut::<RatingControl>(items, "b_rating2")) { r.set_placeholder(v); }
        }
        _ => {}
    }
}

// ───────────────────────────── NumberBox ─────────────────────────────

/// WinUI-Gallery@6da9e3ab Samples/ComboBox/ComboBoxPage.xaml:25-40：Width 200、Header "Colors"、PlaceholderText "Pick a color"、
/// 条目 Blue / Green / Red / Yellow；下方 Rectangle 100×30（Margin 0,8,0,0），Fill 随选中颜色（ComboBoxPage.xaml.cs ColorComboBox_SelectionChanged）。
fn build_combobox(b: &mut PageBuilder) {
    let mut c = combobox::ComboBox::new(Some("Colors"), "Pick a color", &["Blue", "Green", "Red", "Yellow"]);
    c.width = 200.0;
    let c = b.add("b_cb_colors", true, Box::new(c));
    b.row(0.0, vec![c]);
    let r = b.add("b_cb_colors_out", false, Box::new(combobox::ColorRect { rect: Rect::default(), fill: None }));
    b.row(8.0, vec![r]);
    // 示例 2（:45-67）：MinWidth 200、Header "Font"、SelectedIndex 2、条目 = FontHelper.Fonts（WinUIGallery/Helpers/FontHelper.cs:12-16）；
    // 下方 TextBlock 的 FontFamily 绑定选中项
    let fonts = ["Arial", "Comic Sans MS", "Courier New", "Segoe UI", "Times New Roman"];
    let mut c2 = combobox::ComboBox::new(Some("Font"), "", &fonts);
    c2.min_width = 200.0;
    c2.selected = Some(2);
    let c2 = b.add("b_cb_fonts", true, Box::new(c2));
    b.row(SEC, vec![c2]);
    let t = b.add("b_cb_fonts_out", false, Box::new(combobox::FontSample { rect: Rect::default(), text: "You can set the font used for this text.", family: Some(fonts[2].to_string()), size: None }));
    b.row(0.0, vec![t]);
    // 示例 3（:69-86）：可编辑、Width 200、Header "Font Size"、ItemsSource = FontSizes（ComboBoxPage.xaml.cs:16-31）、Loaded 时 SelectedIndex = 2（:62-65）；
    // 下方 TextBlock：FontFamily "Segoe UI"、FontSize = SelectedValue、OutputTextBlockStyle
    let mut c3 = combobox::ComboBox::new(Some("Font Size"), "", &FONT_SIZES.map(|v| fmt_size(v)).iter().map(|s| s.as_str()).collect::<Vec<_>>());
    c3.width = 200.0;
    c3.editable = true;
    c3.select_index(2);
    let c3 = b.add("b_cb_sizes", true, Box::new(c3));
    b.row(SEC, vec![c3]);
    let t3 = b.add("b_cb_sizes_out", false, Box::new(combobox::FontSample { rect: Rect::default(), text: "You can set the font size used for this text.", family: Some("Segoe UI".into()), size: Some(FONT_SIZES[2] as f32) }));
    b.row(0.0, vec![t3]);
}
/// ComboBoxPage.xaml.cs:16-31 FontSizes
const FONT_SIZES: [f64; 14] = [8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0, 48.0, 72.0];
/// double.ToString()（整数不带小数点）
fn fmt_size(v: f64) -> String { if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") } }
/// Colors.Blue / Green / Red / Yellow（Windows.UI.Colors）
fn combobox_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    if items[i].id == "b_cb_sizes" {
        // Combo3_TextSubmitted（ComboBoxPage.xaml.cs:70-92）：能解析成数，且在 FontSizes 里或 8 < 值 < 100 → SelectedItem = 该值；
        // 否则文字恢复为 SelectedValue，并弹出 ContentDialog（Content “The font size must be a number between 8 and 100.”、CloseButtonText “Close”）
        if let Some(c) = find_ext_mut::<combobox::ComboBox>(items, "b_cb_sizes") {
            if let Some(t) = c.take_submitted() {
                match t.trim().parse::<f64>().ok().filter(|v| FONT_SIZES.contains(v) || (*v < 100.0 && *v > 8.0)) {
                    Some(v) => c.accept(&fmt_size(v)),
                    None => { c.reject(); c.request_dialog("The font size must be a number between 8 and 100.", "Close"); }
                }
            }
        }
        let v = find_ext_mut::<combobox::ComboBox>(items, "b_cb_sizes").and_then(|c| c.value_text().parse::<f32>().ok());
        if let Some(t) = find_ext_mut::<combobox::FontSample>(items, "b_cb_sizes_out") { if v.is_some() { t.size = v; } }
        return;
    }
    if items[i].id == "b_cb_fonts" {
        let f = find_ext_mut::<combobox::ComboBox>(items, "b_cb_fonts").and_then(|c| c.selected_text().map(|s| s.to_string()));
        if let Some(t) = find_ext_mut::<combobox::FontSample>(items, "b_cb_fonts_out") { t.family = f; }
        return;
    }
    if items[i].id != "b_cb_colors" { return; }
    let sel = find_ext_mut::<combobox::ComboBox>(items, "b_cb_colors").and_then(|c| c.selected_text().map(|s| s.to_string()));
    let col = match sel.as_deref() { Some("Yellow") => Some(0xFFFF_FF00), Some("Green") => Some(0xFF00_8000), Some("Blue") => Some(0xFF00_00FF), Some("Red") => Some(0xFFFF_0000), _ => None };
    if let Some(r) = find_ext_mut::<combobox::ColorRect>(items, "b_cb_colors_out") { r.fill = col; }
}
fn build_numberbox(b: &mut PageBuilder) {
    // NumberBoxPage.xaml:22-27：AcceptsExpression、Header "Enter an expression:"、PlaceholderText "1 + 2^2"、Value NaN
    let mut n1 = NumberBox::new();
    n1.accepts_expression = true;
    n1.header = Some("Enter an expression:".into());
    n1.placeholder = "1 + 2^2".into();
    let n1 = b.add("b_nb_expr", true, Box::new(n1));
    b.row(0.0, vec![n1]);
    // :30-38：Header "Enter an integer:"、LargeChange 100、SmallChange 10、Value 10；SpinButton placement 选项（:40-47 RadioButtons，SelectedIndex=0 → Inline）
    let mut n2 = NumberBox::new();
    n2.header = Some("Enter an integer:".into());
    n2.large_change = 100.0;
    n2.small_change = 10.0;
    n2.spin = SpinMode::Inline;
    n2.set_value(10.0);
    let n2 = b.add("b_nb_spin", true, Box::new(n2));
    let bt = b.add("b_nb_mode", true, Box::new(RadioButtons::new(Some("SpinButton placement"), &["Inline", "Compact"], Some(0))));
    b.row(SEC, vec![n2, bt]);
    // :53-57 + NumberBoxPage.xaml.cs:16-31：Header "Enter a dollar amount:"、PlaceholderText "0.00"；DecimalFormatter FractionDigits 2 + IncrementNumberRounder 0.25（RoundHalfUp）
    let mut n3 = NumberBox::new();
    n3.header = Some("Enter a dollar amount:".into());
    n3.placeholder = "0.00".into();
    n3.format = NumberFormat { fraction_digits: 2, increment: Some(0.25) };
    let n3 = b.add("b_nb_dollar", true, Box::new(n3));
    b.row(SEC, vec![n3]);
}
fn numberbox_hook(items: &mut [Item], i: usize, _cx: &Ctx) {
    let id = items[i].id;
    if id == "b_nb_mode" {
        // SpinButtonPlacementGroup_SelectionChanged：Inline / Compact
        let compact = find_ext_mut::<RadioButtons>(items, id).map(|g| g.selected == Some(1)).unwrap_or(false);
        if let Some(n) = find_ext_mut::<NumberBox>(items, "b_nb_spin") { n.spin = if compact { SpinMode::Compact } else { SpinMode::Inline }; }
    }
}

// ───────────────────────────── 状态图 ─────────────────────────────

/// 一张状态图：文件名前缀（控件名开头）+ 已置于目标状态的控件
pub struct Shot { pub name: String, pub ctl: Box<dyn Control> }

/// 逐控件 × 状态 × 主题 × DPI 出图（文件名：<控件>_<状态…>_<light|dark>_<100|125|150|200>.png），写到 out 目录。
/// 与 fluent-headless.rs controls_matrix 相同：四周留 8 DIP、背景 ApplicationPageBackgroundThemeBrush、now = 100、不播放动画；
/// 有浮层（值提示 / NumberBox 弹出按钮）的状态把浮层一起画进图里（画布扩到浮层外 8 DIP）。
pub fn controls_matrix(out: &std::path::Path, fonts: &Fonts) {
    use crate::canvas::Canvas;
    use crate::res::{Res, Theme, PALETTE_WIN11_DEFAULT};
    const PAD: f32 = 8.0;
    // 先放在远离原点的位置测出浮层范围，再平移到画布内（浮层放置会在越出可见区顶 / 左边时翻转）
    const OFF: f32 = 400.0;
    for theme in [Theme::Light, Theme::Dark] {
        for scale in [1.0f32, 1.25, 1.5, 2.0] {
            let res = Res { theme, palette: PALETTE_WIN11_DEFAULT };
            let cx = Ctx { res: &res, fonts, scale, now: 100.0, anim: false, blink_ms: 0 };
            let tn = if theme == Theme::Light { "light" } else { "dark" };
            let sn = (scale * 100.0).round() as u32;
            let mut shots: Vec<Shot> = Vec::new();
            slider::matrix(&cx, &mut shots);
            progressbar::matrix(&cx, &mut shots);
            radio::matrix(&cx, &mut shots);
            rating::matrix(&cx, &mut shots);
            numberbox::matrix(&cx, &mut shots);
            combobox::matrix(&cx, &mut shots);
            for mut sh in shots {
                // 两次排版：NumberBox 删除按钮等依赖上一次的宽度
                let (w0, h0) = sh.ctl.measure(&cx);
                sh.ctl.set_rect(Rect::new(OFF, OFF, w0, h0));
                let (w, h) = sh.ctl.measure(&cx);
                sh.ctl.set_rect(Rect::new(OFF, OFF, w, h));
                let mut area = Rect::new(OFF - PAD, OFF - PAD, w + 2.0 * PAD, h + 2.0 * PAD);
                if let Some(p) = sh.ctl.popup() { area = crate::vis::union(area, crate::vis::inflate(p, PAD)); }
                sh.ctl.set_rect(Rect::new(OFF - area.x, OFF - area.y, w, h));
                let mut cv = Canvas::new((area.w * scale).ceil() as u32, (area.h * scale).ceil() as u32, scale);
                cv.clear(res.brush("ApplicationPageBackgroundThemeBrush").and_then(|x| x.solid()).unwrap_or(0));
                sh.ctl.paint(&mut cv, &cx);
                if sh.ctl.popup().is_some() { sh.ctl.paint_popup(&mut cv, &cx); }
                crate::png::save(&cv, &out.join(format!("{}_{tn}_{sn}.png", sh.name)));
            }
        }
    }
}
