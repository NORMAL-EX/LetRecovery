//! NumberBox —— controls/dev/NumberBox/NumberBox.xaml（隐式样式 :3；模板 :14-180；NumberBoxSpinButtonStyle :182、NumberBoxPopupSpinButtonStyle :193、
//! NumberBoxTextBoxStyle :206-370）、NumberBox_themeresources.xaml + NumberBox.cpp / NumberBoxParser.cpp。
//! 结构：Header（第 0 行，TextBoxTopHeaderMargin）；第 1 行 InputBox（TextBox，Style = NumberBoxTextBoxStyle，Background / BorderBrush /
//!   BorderThickness / Padding / Foreground / CornerRadius 绑到 NumberBox）跨 3 列；其上叠放 UpSpinButton（第 1 列，Margin 4）/
//!   DownSpinButton（第 2 列，Margin 0,4,4,4）、InputEater（第 1–2 列，吃掉旋钮之间的点击）、UpDownPopup（第 1 列）。
//!   内嵌 TextBox 的列：* / 删除按钮（Auto，MinWidth 40）/ SpinButtonsColumn（内联时 72，紧凑时放 PopupIndicator）。
//! 旋钮模式（UpdateSpinButtonPlacement :658-678）：Inline → SpinButtonsVisible（InputBox.MinWidth = NumberBoxMinWidth）；
//!   Compact → SpinButtonsPopup：获得焦点打开 UpDownPopup（:414-429），失去焦点 ValidateInput 并关闭（:431-439）。
//! 旋钮按钮 = RepeatButton（DefaultRepeatButtonStyle 模板 + NumberBox 模板里 Grid / PopupContentRoot 的局部资源把 RepeatButton* 换成
//!   TextControlButton*，:62-105、:121-162）；ClickMode=Press（RepeatButton_Partial.cpp:23），按住后 Delay 起按 Interval 重复（:493-578）。
//!   Delay / Interval 的默认值在依赖属性元数据里（不在工具包内），按文档取 250 / 250 ms（推断）。
//! 取值（NumberBox.cpp）：ValidateInput（:478-521，AcceptsExpression 时按 NumberBoxParser 求值）、StepValue（:599-631，IsWrapEnabled 回绕）、
//!   CoerceValue（:459-476，InvalidInputOverwritten 夹到范围）、UpdateTextToValue（:633-656：先按 10 位有效数字取整，再交给格式器）、
//!   UpdateSpinButtonEnabled（:680-709）；Up / Down / PageUp / PageDown（KeyDown :533-558）、Enter / Esc（KeyUp :560-576）、
//!   有焦点时滚轮步进（:578-597）。
//! 默认格式器 DecimalFormatter（IntegerDigits 1、FractionDigits 0，:81-115）按用户区域设置；这里按 en-US 解析与格式化（推断）。
//! 内嵌 TextBox 的编辑行为与主线 TextBox（controls.rs）相同（插入点按字形簇移动、Ctrl+左右按词、Ctrl+A/C/X/V/Z/Y）；
//!   输入法内联组字与主线 TextBox 相同（组字串画在插入点处，按 IMM32 组字属性画虚线 / 实线下划线）；单击、失焦、切页时丢掉残留的组字显示。
//! 浮层阴影（ThemeShadow，NumberBoxPopupShadowDepth）未实现（主线没有阴影绘制，已知差异）。
#![allow(dead_code)]
use crate::anim::{parse_duration, BrushTrans};
use crate::canvas::Canvas;
use crate::geom::*;
use crate::gen::tokens;
use crate::res::*;
use crate::text::Shaped;
use crate::ui::*;
use crate::vis::V;
use super::common::*;

const NB: &StyleDef = &tokens::STYLE_B_NUMBERBOX;
const NT: &StyleDef = &tokens::STYLE_B_NUMBERBOX_TEXTBOX;
const TBS: &StyleDef = &tokens::STYLE_TEXTBOX_DEFAULT;
/// 删除按钮：NumberBoxTextBoxStyle 内嵌的 DeleteButtonStyle（:209-252）与 TextBox 的同名样式只差 ButtonLayoutGrid 的 BackgroundSizing，复用主线样式表
const DS: &StyleDef = &tokens::STYLE_TEXTBOX_DELETE_BUTTON;
const SPIN: &StyleDef = &tokens::STYLE_B_NUMBERBOX_SPIN;
const PSPIN: &StyleDef = &tokens::STYLE_B_NUMBERBOX_POPUP_SPIN;
const RB: &StyleDef = &tokens::STYLE_B_REPEATBUTTON;
/// RepeatButton.Delay / Interval（秒）——推断，见文件头
const REPEAT_DELAY: f64 = 0.250;
const REPEAT_INTERVAL: f64 = 0.250;
/// m_displayRounder.SignificantDigits(10)（NumberBox.cpp:216）
const DISPLAY_SIGNIFICANT_DIGITS: i32 = 10;

/// NumberBox.SpinButtonPlacementMode
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpinMode { Hidden, Inline, Compact }

/// 格式器（DecimalFormatter）：FractionDigits 与可选的 IncrementNumberRounder（RoundHalfUp）
#[derive(Clone, Copy, Debug)]
pub struct NumberFormat { pub fraction_digits: u32, pub increment: Option<f64> }
impl Default for NumberFormat { fn default() -> Self { NumberFormat { fraction_digits: 0, increment: None } } }

// ───────────────────────────── 文本编辑（内嵌 TextBox） ─────────────────────────────

fn is_word(c: char) -> bool { c.is_alphanumeric() || c == '_' }
fn word_left(t: &str, i: usize) -> usize {
    let v: Vec<(usize, char)> = t[..i].char_indices().collect();
    let mut k = v.len();
    while k > 0 && v[k - 1].1.is_whitespace() { k -= 1; }
    if k > 0 { let w = is_word(v[k - 1].1); while k > 0 && is_word(v[k - 1].1) == w && !v[k - 1].1.is_whitespace() { k -= 1; } }
    if k < v.len() { v[k].0 } else { i }
}
fn word_right(t: &str, i: usize) -> usize {
    let v: Vec<(usize, char)> = t[i..].char_indices().collect();
    let mut k = 0;
    if k < v.len() && !v[k].1.is_whitespace() { let w = is_word(v[k].1); while k < v.len() && is_word(v[k].1) == w && !v[k].1.is_whitespace() { k += 1; } }
    while k < v.len() && v[k].1.is_whitespace() { k += 1; }
    if k < v.len() { i + v[k].0 } else { t.len() }
}
fn word_at(t: &str, i: usize) -> (usize, usize) {
    let v: Vec<(usize, char)> = t.char_indices().collect();
    let k = v.iter().position(|(j, _)| *j >= i).unwrap_or(v.len());
    if k >= v.len() { return (t.len(), t.len()); }
    let w = is_word(v[k].1);
    let (mut a, mut b) = (k, k);
    while a > 0 && is_word(v[a - 1].1) == w { a -= 1; }
    while b < v.len() && is_word(v[b].1) == w { b += 1; }
    (v[a].0, if b < v.len() { v[b].0 } else { t.len() })
}
pub(crate) fn caret_x(sh: &Shaped, i: usize) -> f32 { for g in &sh.glyphs { if g.cluster >= i { return g.x; } } sh.width }
pub(crate) fn hit_index(sh: &Shaped, x: f32, len: usize) -> usize { for g in &sh.glyphs { if x < g.x + g.adv * 0.5 { return g.cluster; } } len }

pub struct LineEdit {
    pub text: String,
    pub caret: usize,
    pub anchor: usize,
    pub(crate) scroll: f32,
    pub(crate) drag: bool,
    pub(crate) blink0: f64,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}
impl LineEdit {
    pub(crate) fn new() -> LineEdit { LineEdit { text: String::new(), caret: 0, anchor: 0, scroll: 0.0, drag: false, blink0: 0.0, undo: Vec::new(), redo: Vec::new() } }
    /// TextBox.Text 赋值：插入点回到开头（NumberBox 因此在步进后调用 MoveCaretToTextEnd，NumberBox.cpp:625-627）
    pub(crate) fn set_text(&mut self, t: &str) { self.text = t.to_string(); self.caret = 0; self.anchor = 0; }
    pub(crate) fn caret_to_end(&mut self) { self.caret = self.text.len(); self.anchor = self.caret; }
    pub(crate) fn sel(&self) -> (usize, usize) { (self.caret.min(self.anchor), self.caret.max(self.anchor)) }
    fn push_undo(&mut self) { self.undo.push((self.text.clone(), self.caret)); if self.undo.len() > 100 { self.undo.remove(0); } self.redo.clear(); }
    pub(crate) fn insert(&mut self, t: &str) {
        let t: String = t.chars().filter(|c| !c.is_control()).collect();
        if t.is_empty() { return; }
        self.push_undo();
        let (a, b) = self.sel();
        self.text.replace_range(a..b, &t);
        self.caret = a + t.len();
        self.anchor = self.caret;
    }
    pub(crate) fn mv(&mut self, to: usize, shift: bool) { self.caret = to; if !shift { self.anchor = to; } }
    fn redo_once(&mut self) { if let Some((t, c)) = self.redo.pop() { self.undo.push((self.text.clone(), self.caret)); self.text = t; self.caret = c.min(self.text.len()); self.anchor = self.caret; } }
    /// 编辑键（与 controls.rs TextBox::key 相同的键位）
    pub(crate) fn key(&mut self, vk: u32, shift: bool, ctrl: bool, host: &Host) {
        let len = self.text.len();
        match vk {
            0x25 => { let t = if !shift && self.caret != self.anchor { self.sel().0 } else if ctrl { word_left(&self.text, self.caret) } else { crate::text::prev_cluster(&self.text, self.caret) }; self.mv(t, shift); }
            0x27 => { let t = if !shift && self.caret != self.anchor { self.sel().1 } else if ctrl { word_right(&self.text, self.caret) } else { crate::text::next_cluster(&self.text, self.caret) }; self.mv(t, shift); }
            0x24 => self.mv(0, shift),
            0x23 => self.mv(len, shift),
            0x08 => {
                let (a, b) = self.sel();
                if a != b { self.push_undo(); self.text.replace_range(a..b, ""); self.caret = a; }
                else if a > 0 { self.push_undo(); let p = if ctrl { word_left(&self.text, a) } else { crate::text::prev_cluster(&self.text, a) }; self.text.replace_range(p..a, ""); self.caret = p; }
                self.anchor = self.caret;
            }
            0x2E => {
                let (a, b) = self.sel();
                if a != b { self.push_undo(); self.text.replace_range(a..b, ""); self.caret = a; }
                else if a < len { self.push_undo(); let n = if ctrl { word_right(&self.text, a) } else { crate::text::next_cluster(&self.text, a) }; self.text.replace_range(a..n, ""); }
                self.anchor = self.caret;
            }
            0x41 if ctrl => { self.anchor = 0; self.caret = len; }
            0x43 if ctrl => { let (a, b) = self.sel(); if a != b { (host.clip_set)(&self.text[a..b]); } }
            0x58 if ctrl => { let (a, b) = self.sel(); if a != b { (host.clip_set)(&self.text[a..b]); self.push_undo(); self.text.replace_range(a..b, ""); self.caret = a; self.anchor = a; } }
            0x56 if ctrl => { if let Some(t) = (host.clip_get)() { let t: String = t.chars().filter(|c| *c != '\r' && *c != '\n').collect(); self.insert(&t); } }
            0x5A if ctrl => { if let Some((t, c)) = self.undo.pop() { self.redo.push((self.text.clone(), self.caret)); self.text = t; self.caret = c.min(self.text.len()); self.anchor = self.caret; } }
            0x59 if ctrl => self.redo_once(),
            _ => {}
        }
    }
}

// ───────────────────────────── 解析 / 格式化 ─────────────────────────────

/// DecimalFormatter.ParseDouble（en-US：可选正负号、数字、千位逗号、一个小数点）——推断
pub fn parse_number(t: &str) -> Option<f64> {
    let t = t.trim();
    let body = t.strip_prefix('-').or_else(|| t.strip_prefix('+')).unwrap_or(t);
    if body.is_empty() || !body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') { return None; }
    if body.matches('.').count() > 1 || !body.chars().any(|c| c.is_ascii_digit()) { return None; }
    let clean: String = t.chars().filter(|c| *c != ',' && *c != '+').collect();
    clean.parse::<f64>().ok()
}
/// 按有效数字取整（SignificantDigitsNumberRounder）
fn round_sig(v: f64, n: i32) -> f64 {
    if v == 0.0 || !v.is_finite() { return v; }
    let d = n - 1 - v.abs().log10().floor() as i32;
    if d >= 0 { let p = 10f64.powi(d); (v * p).round() / p } else { let p = 10f64.powi(-d); (v / p).round() * p }
}
/// UpdateTextToValue 的显示文字：先 10 位有效数字，再按格式器（IncrementNumberRounder RoundHalfUp、FractionDigits 补零）
pub fn format_value(v: f64, f: &NumberFormat) -> String {
    let mut r = round_sig(v, DISPLAY_SIGNIFICANT_DIGITS);
    if let Some(inc) = f.increment { if inc > 0.0 { r = (r / inc + 0.5).floor() * inc; } }
    let mut s = format!("{}", r);
    if s == "-0" { s = "0".to_string(); }
    if f.fraction_digits > 0 {
        let cur = match s.find('.') { Some(i) => s.len() - i - 1, None => { s.push('.'); 0 } };
        for _ in cur..f.fraction_digits as usize { s.push('0'); }
    }
    s
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tok { Num(f64), Op(char), Paren(char) }
/// NumberBoxParser::GetTokens / GetNextNumber（NumberBoxParser.cpp:12-80）：数字按正则 ^-?([^-+/*\(\)\^\s]+) 截取后 ParseDouble
fn tokens_of(input: &str) -> Vec<Tok> {
    let chars: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut expect_number = true;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c != ' ' {
            if expect_number {
                if c == '(' {
                    out.push(Tok::Paren(c));
                } else {
                    let mut j = i;
                    if chars[j] == '-' { j += 1; }
                    let body = j;
                    while j < chars.len() && !matches!(chars[j], '-' | '+' | '/' | '*' | '(' | ')' | '^') && !chars[j].is_whitespace() { j += 1; }
                    if j == body { return Vec::new(); }
                    let s: String = chars[i..j].iter().collect();
                    match parse_number(&s) {
                        Some(v) => { out.push(Tok::Num(v)); i = j - 1; expect_number = false; }
                        None => return Vec::new(),
                    }
                }
            } else if "+-*/^".contains(c) {
                out.push(Tok::Op(c));
                expect_number = true;
            } else if c == ')' {
                out.push(Tok::Paren(c));
            } else {
                return Vec::new();
            }
        }
        i += 1;
    }
    out
}
fn prec(c: char) -> i32 { match c { '*' | '/' => 1, '^' => 2, _ => 0 } }
/// ConvertInfixToPostfix（:98-155）
fn to_postfix(inf: &[Tok]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut ops: Vec<Tok> = Vec::new();
    for &t in inf {
        match t {
            Tok::Num(_) => out.push(t),
            Tok::Op(c) => {
                while let Some(&top) = ops.last() {
                    match top { Tok::Op(tc) if prec(tc) >= prec(c) => { out.push(top); ops.pop(); } _ => break }
                }
                ops.push(t);
            }
            Tok::Paren('(') => ops.push(t),
            Tok::Paren(_) => {
                loop {
                    match ops.pop() { None => return Vec::new(), Some(Tok::Paren('(')) => break, Some(x) => out.push(x) }
                }
            }
        }
    }
    while let Some(t) = ops.pop() {
        if matches!(t, Tok::Paren(_)) { return Vec::new(); }
        out.push(t);
    }
    out
}
/// ComputePostfixExpression（:157-230）：除以 0 返回 NaN
fn eval_postfix(p: &[Tok]) -> Option<f64> {
    let mut st: Vec<f64> = Vec::new();
    for &t in p {
        match t {
            Tok::Op(c) => {
                if st.len() < 2 { return None; }
                let op1 = st.pop()?;
                let op2 = st.pop()?;
                let r = match c {
                    '-' => op2 - op1,
                    '+' => op1 + op2,
                    '*' => op1 * op2,
                    '/' => { if op1 == 0.0 { return Some(f64::NAN); } op2 / op1 }
                    '^' => op2.powf(op1),
                    _ => return None,
                };
                st.push(r);
            }
            Tok::Num(v) => st.push(v),
            Tok::Paren(_) => {}
        }
    }
    if st.len() != 1 { return None; }
    st.pop()
}
/// NumberBoxParser::Compute（:232-245）
pub fn compute_expr(e: &str) -> Option<f64> {
    let t = tokens_of(e);
    if t.is_empty() { return None; }
    let p = to_postfix(&t);
    if p.is_empty() { return None; }
    eval_postfix(&p)
}

// ───────────────────────────── NumberBox ─────────────────────────────

#[derive(Clone, Copy, Default)]
struct BtnState { over: bool, pressed: bool }
struct Rep { btn: usize, t0: f64, fired: u32, paused: bool }

#[derive(Clone, Copy, Default)]
struct NMet {
    fs: f32, lh: f32, asc: f32, hm: [f32; 4], header_h: f32, bt: [f32; 4], pad: [f32; 4], box_h: f32,
    spin_col: f32, ind_col: f32, del_w: f32, up_m: [f32; 4], down_m: [f32; 4], spin_w: f32, eater_m: [f32; 4],
    pop_off: (f32, f32), pop_bt: [f32; 4], pop_pad: [f32; 4], pbtn: (f32, f32), pup_m: [f32; 4],
}
#[derive(Clone, Copy)]
struct NLay { boxr: Rect, area: Rect, clip: Rect, del: Option<Rect>, up: Rect, down: Rect, eater: Rect, ind: Rect, popup: Rect, pup: Rect, pdown: Rect }

pub struct NumberBox {
    /// UpDownPopup 的 ThemeShadow 模糊结果缓存
    shadow: [crate::shadow::ShadowCache; 2],
    pub header: Option<String>,
    pub placeholder: String,
    pub value: f64,
    /// Minimum / Maximum 默认 ±double.MaxValue、SmallChange 1、LargeChange 10（IDL 不在工具包内，按文档）
    pub minimum: f64,
    pub maximum: f64,
    pub small_change: f64,
    pub large_change: f64,
    pub wrap: bool,
    pub accepts_expression: bool,
    /// ValidationMode = InvalidInputOverwritten（默认）
    pub validation_overwrite: bool,
    pub spin: SpinMode,
    pub format: NumberFormat,
    /// 显式 Width（0 = 按内容，即 TextBox 的期望宽与 MinWidth）
    pub width: f32,
    pub enabled: bool,
    pub rect: Rect,
    ed: LineEdit,
    over_text: bool,
    focused: bool,
    kbd: bool,
    popup_open: bool,
    del_over: bool,
    del_pressed: bool,
    /// 0 = 内联上、1 = 内联下、2 = 浮层上、3 = 浮层下
    btn: [BtnState; 4],
    bg: [BrushTrans; 4],
    rep: Option<Rep>,
    reported: f64,
    met: NMet,
    /// 输入法组字：(组字串, 每字 IMM32 组字属性, 组字内光标字符序号)，与 controls.rs TextBox.comp 相同
    comp: Option<(String, Vec<u8>, usize)>,
}

impl NumberBox {
    pub fn new() -> NumberBox {
        NumberBox {
            header: None, placeholder: String::new(), value: f64::NAN, minimum: f64::MIN, maximum: f64::MAX, small_change: 1.0, large_change: 10.0,
            wrap: false, accepts_expression: false, validation_overwrite: true, spin: SpinMode::Hidden, format: NumberFormat::default(), width: 0.0,
            enabled: true, rect: Rect::default(), ed: LineEdit::new(), over_text: false, focused: false, kbd: false, popup_open: false,
            del_over: false, del_pressed: false, btn: [BtnState::default(); 4], bg: Default::default(), rep: None, reported: f64::NAN, met: NMet::default(), comp: None, shadow: Default::default(),
        }
    }
    /// 程序设置 Value（OnValuePropertyChanged：CoerceValue → UpdateTextToValue → UpdateSpinButtonEnabled）
    pub fn set_value(&mut self, v: f64) {
        self.set_value_internal(v);
        self.reported = self.value;
    }
    pub fn text(&self) -> &str { &self.ed.text }
    fn set_value_internal(&mut self, v: f64) {
        let mut v = v;
        if !v.is_nan() && self.validation_overwrite && !(v >= self.minimum && v <= self.maximum) {
            v = if v > self.maximum { self.maximum } else { self.minimum };
        }
        self.value = v;
        self.update_text_to_value();
    }
    /// UpdateTextToValue（:633-656）
    fn update_text_to_value(&mut self) {
        let t = if self.value.is_nan() { String::new() } else { format_value(self.value, &self.format) };
        self.ed.set_text(&t);
    }
    /// ValidateInput（:478-521）
    fn validate_input(&mut self) {
        let text = self.ed.text.trim().to_string();
        if text.is_empty() {
            if !self.value.is_nan() { self.set_value_internal(f64::NAN); }
            return;
        }
        let parsed = if self.accepts_expression { compute_expr(&text) } else { parse_number(&text) };
        match parsed {
            None => { if self.validation_overwrite { self.update_text_to_value(); } }
            Some(v) => { if v == self.value { self.update_text_to_value(); } else { self.set_value_internal(v); } }
        }
    }
    /// StepValue（:599-631）
    fn step_value(&mut self, change: f64) {
        self.validate_input();
        let mut nv = self.value;
        if !nv.is_nan() {
            nv += change;
            if self.wrap {
                if nv > self.maximum { nv = self.minimum; } else if nv < self.minimum { nv = self.maximum; }
            }
            self.set_value_internal(nv);
            self.ed.caret_to_end();
        }
    }
    /// UpdateSpinButtonEnabled（:680-709）
    fn spin_enabled(&self) -> (bool, bool) {
        let v = self.value;
        if v.is_nan() { return (false, false); }
        if self.wrap || !self.validation_overwrite { return (true, true); }
        (v < self.maximum, v > self.minimum)
    }
    fn popup_visible(&self) -> bool { self.enabled && self.focused && self.popup_open && self.spin == SpinMode::Compact }
    /// 删除按钮可见：可用、有焦点、有文字，且宽度大于 5 个字号（与 controls.rs TextBox 相同，TextBox.cpp:286-298、:852-862）；用上一次的宽度
    fn del_visible(&self) -> bool { self.enabled && self.focused && !self.ed.text.is_empty() && self.rect.w > self.met.fs * 5.0 }
    /// 内嵌 TextBox 的 CommonStates：Disabled > Focused > PointerOver > Normal
    fn tstate(&self) -> &'static str { if !self.enabled { "Disabled" } else if self.focused { "Focused" } else if self.over_text { "PointerOver" } else { "Normal" } }
    fn nstate(&self) -> &'static str { if self.enabled { "Normal" } else { "Disabled" } }
    fn blink_on(&self, cx: &Ctx) -> bool {
        if cx.blink_ms == 0 || cx.blink_ms == u32::MAX { return true; }
        (((cx.now - self.ed.blink0).max(0.0) * 1000.0 / cx.blink_ms as f64) as u64) % 2 == 0
    }
    fn report(&mut self) -> bool {
        let same = self.value == self.reported || (self.value.is_nan() && self.reported.is_nan());
        self.reported = self.value;
        !same
    }
    fn rep_due(&self, now: f64) -> u32 {
        match &self.rep {
            Some(r) if !r.paused => {
                let t = now - r.t0;
                if t < REPEAT_DELAY { 0 } else { 1 + ((t - REPEAT_DELAY) / REPEAT_INTERVAL).floor() as u32 }
            }
            _ => 0,
        }
    }
    /// 按住旋钮期间补上到期的重复单击（Ctx 没有定时回调：在输入与绘制时按时间补齐，见交付说明）
    fn catch_up(&mut self, now: f64) {
        let due = self.rep_due(now);
        let up = match self.rep.as_mut() {
            Some(r) if due > r.fired => { let n = due - r.fired; r.fired = due; Some((r.btn == 0 || r.btn == 2, n)) }
            _ => None,
        };
        if let Some((up, n)) = up {
            for _ in 0..n {
                let (ue, de) = self.spin_enabled();
                // 按钮变为不可用 → IsPressed 清除、计时停止
                if (up && !ue) || (!up && !de) { break; }
                self.step_value(if up { self.small_change } else { -self.small_change });
            }
        }
    }
    fn press_button(&mut self, i: usize, now: f64) {
        let (ue, de) = self.spin_enabled();
        let up = i == 0 || i == 2;
        if !(if up { ue } else { de }) { return; }
        self.btn[i].pressed = true;
        self.btn[i].over = true;
        // ClickMode=Press：按下即单击，随后开始计时
        self.step_value(if up { self.small_change } else { -self.small_change });
        self.rep = Some(Rep { btn: i, t0: now, fired: 0, paused: false });
    }
    fn release_buttons(&mut self, now: f64) {
        self.catch_up(now);
        self.rep = None;
        for b in self.btn.iter_mut() { b.pressed = false; }
    }
    fn lay(&self) -> NLay {
        let m = self.met;
        let r = self.rect;
        let boxr = Rect::new(r.x, r.y + m.header_h, r.w, m.box_h);
        let col2 = match self.spin { SpinMode::Inline => m.spin_col, SpinMode::Compact => m.ind_col, SpinMode::Hidden => 0.0 };
        let dw = if self.del_visible() { m.del_w } else { 0.0 };
        let col0 = Rect::new(boxr.x, boxr.y, (boxr.w - col2 - dw).max(0.0), boxr.h);
        let clip = col0.deflate(m.bt);
        let area = clip.deflate(m.pad);
        let del = if dw > 0.0 { Some(Rect::new(col0.right(), boxr.y, dw, boxr.h)) } else { None };
        // 内联旋钮：NumberBox 网格第 1、2 列（Auto），竖直拉伸（NumberBoxSpinButtonStyle VerticalAlignment=Stretch，:187）
        let dcol = m.down_m[0] + m.spin_w + m.down_m[2];
        let ucol = m.up_m[0] + m.spin_w + m.up_m[2];
        let down = Rect::new(boxr.right() - dcol + m.down_m[0], boxr.y + m.down_m[1], m.spin_w, (boxr.h - m.down_m[1] - m.down_m[3]).max(0.0));
        let up = Rect::new(boxr.right() - dcol - ucol + m.up_m[0], boxr.y + m.up_m[1], m.spin_w, (boxr.h - m.up_m[1] - m.up_m[3]).max(0.0));
        let eater = Rect::new(boxr.right() - dcol - ucol + m.eater_m[0], boxr.y, (dcol + ucol - m.eater_m[0]).max(0.0), boxr.h);
        let ind = Rect::new(boxr.right() - m.ind_col, boxr.y, m.ind_col, boxr.h);
        // 浮层：Popup 在第 1 行第 1 列（紧凑模式下第 1、2 列宽为 0 → 列左边 = 右边缘），加 HorizontalOffset / VerticalOffset（:115）
        let pw = m.pop_bt[0] + m.pop_pad[0] + m.pbtn.0 + m.pop_pad[2] + m.pop_bt[2];
        // PopupContentRoot 两行 *：按内容（上按钮 + 下边距 / 下按钮）分配（Grid 源码不在工具包内，推断见交付说明）
        let row0 = m.pup_m[1] + m.pbtn.1 + m.pup_m[3];
        let row1 = m.pbtn.1;
        let ph = m.pop_bt[1] + m.pop_pad[1] + row0 + row1 + m.pop_pad[3] + m.pop_bt[3];
        let popup = Rect::new(boxr.right() + m.pop_off.0, boxr.y + m.pop_off.1, pw, ph);
        let inner = popup.deflate(m.pop_bt).deflate(m.pop_pad);
        let pup = Rect::new(inner.x + m.pup_m[0], inner.y + m.pup_m[1], m.pbtn.0, m.pbtn.1);
        let pdown = Rect::new(inner.x, inner.y + row0, m.pbtn.0, m.pbtn.1);
        NLay { boxr, area, clip, del, up, down, eater, ind, popup, pup, pdown }
    }
    fn measure_impl(&mut self, cx: &Ctx) -> (f32, f32) {
        let s = cx.scale;
        let fs = cx.res.v_num(sp(cx, TBS, "FontSize")).unwrap_or(0.0);
        let (asc, _, lh0) = cx.fonts.line(fs, 400);
        let lh = lr_ceil(lh0, s);
        let hm = thick_v(cx, ev(cx, NB, attr(NB, "HeaderContentPresenter", "Margin")));
        let header_h = if self.header.is_some() { lr(hm[1] + lh + hm[3], s) } else { 0.0 };
        let bt = lr_thick(thick_v(cx, sp(cx, NB, "BorderThickness")), s);
        let pad = thick_v(cx, sp(cx, NB, "Padding"));
        let min_h = cx.res.v_num(sp(cx, TBS, "MinHeight")).unwrap_or(0.0);
        let box_h = lr((bt[1] + pad[1] + lh + pad[3] + bt[3]).max(min_h), s);
        let spin_col = find_state_setter(NT, "SpinButtonsVisible", "SpinButtonsColumn.Width").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
        let ind_fs = cx.res.v_num(ev(cx, NT, attr(NT, "PopupIndicator", "FontSize"))).unwrap_or(0.0);
        let ind_m = thick_v(cx, ev(cx, NT, attr(NT, "PopupIndicator", "Margin")));
        let ind_g = first_char(attr(NT, "PopupIndicator", "Text")).unwrap_or(' ');
        let ind_col = glyph_size(cx, ind_g, ind_fs).0 + ind_m[0] + ind_m[2];
        let del_w = cx.res.v_num(ev(cx, NT, attr(NT, "DeleteButton", "MinWidth"))).unwrap_or(0.0);
        let up_m = thick_v(cx, ev(cx, NB, attr(NB, "UpSpinButton", "Margin")));
        let down_m = thick_v(cx, ev(cx, NB, attr(NB, "DownSpinButton", "Margin")));
        let spin_w = cx.res.v_num(sp(cx, SPIN, "MinWidth")).unwrap_or(0.0);
        let eater_m = thick_v(cx, ev(cx, NB, attr(NB, "InputEater", "Margin")));
        let pop_off = (cx.res.v_num(ev(cx, NB, attr(NB, "UpDownPopup", "HorizontalOffset"))).unwrap_or(0.0), cx.res.v_num(ev(cx, NB, attr(NB, "UpDownPopup", "VerticalOffset"))).unwrap_or(0.0));
        let pop_bt = lr_thick(thick_v(cx, ev(cx, NB, attr(NB, "PopupContentRoot", "BorderThickness"))), s);
        let pop_pad = thick_v(cx, ev(cx, NB, attr(NB, "PopupContentRoot", "Padding")));
        let pbtn = (cx.res.v_num(sp(cx, PSPIN, "Width")).unwrap_or(0.0), cx.res.v_num(sp(cx, PSPIN, "Height")).unwrap_or(0.0));
        let pup_m = thick_v(cx, ev(cx, NB, attr(NB, "PopupUpSpinButton", "Margin")));
        self.met = NMet { fs, lh, asc, hm, header_h, bt, pad, box_h, spin_col, ind_col, del_w, up_m, down_m, spin_w, eater_m, pop_off, pop_bt, pop_pad, pbtn, pup_m };
        let w = if self.width > 0.0 {
            self.width
        } else {
            // TextBox 的期望宽：文字 / 占位文字 + Padding + 边框 + 第 1、2 列；MinWidth（内联时 InputBox.MinWidth = NumberBoxMinWidth，:32）
            let tw = cx.fonts.shape(&self.display().0, fs, 400).width.max(cx.fonts.shape(&self.placeholder, fs, 400).width);
            let col2 = match self.spin { SpinMode::Inline => spin_col, SpinMode::Compact => ind_col, SpinMode::Hidden => 0.0 };
            let cols = col2 + if self.del_visible() { del_w } else { 0.0 };
            let min_w = match self.spin {
                SpinMode::Inline => find_state_setter(NB, "SpinButtonsVisible", "InputBox.MinWidth").and_then(|e| cx.res.v_num(ev(cx, NB, Some(e)))).unwrap_or(0.0),
                _ => cx.res.v_num(sp(cx, TBS, "MinWidth")).unwrap_or(0.0),
            };
            // 期望宽 = max(标题, 输入框)：HeaderContentPresenter 在模板网格第 0 行、横跨各列，网格的期望宽取各行最大，输入框（第 0 列 *）
            // 随后拉伸到整个宽度。只按输入框算时，紧凑模式（框更窄）下标题会伸出控件、压到右边的控件上。
            let hw = self.header.as_ref().map(|h| hm[0] + lr_ceil(cx.fonts.shape(h, fs, 400).width, s) + hm[2]).unwrap_or(0.0);
            (lr_ceil(tw, s) + pad[0] + pad[2] + bt[0] + bt[2] + cols).max(min_w).max(hw)
        };
        (lr(w, s), header_h + box_h)
    }
    /// 旋钮按钮（RepeatButton，DefaultRepeatButtonStyle 模板的 ContentPresenter）
    fn paint_spin(&mut self, cv: &mut Canvas, cx: &Ctx, i: usize, r: Rect, st: &'static StyleDef, g: char, fs: f32, en: bool, rl: &dyn Fn(&str) -> Option<&'static str>) {
        let s = cx.scale;
        let b = self.btn[i];
        // RepeatButton::ChangeVisualState（RepeatButton_Partial.cpp:30-77）：Disabled > Pressed > PointerOver > Normal
        let state = if !en || !self.enabled { "Disabled" } else if b.pressed && b.over { "Pressed" } else if b.over { "PointerOver" } else { "Normal" };
        let p = |prop: &str| -> Val { ev_ext(cx, st, element_prop(RB, &[state], "ContentPresenter", prop), &|_| None, rl) };
        let target = brush_v(cx, p("Background"));
        // ContentPresenter.BackgroundTransition = BrushTransition（RepeatButton_themeresources.xaml:97-99）
        let dur = attr(RB, "ContentPresenter", "BackgroundTransition").and_then(|v| v.split("Duration=").nth(1)).and_then(|d| parse_duration(d.split(';').next().unwrap_or(d))).unwrap_or(0.0);
        self.bg[i].update(target, dur, cx.now, cx.anim);
        let bg = self.bg[i].current(cx.now);
        let bb = brush_v(cx, p("BorderBrush"));
        let bt = lr_thick(thick_v(cx, p("BorderThickness")), s);
        let cr = corner_v(cx, p("CornerRadius"));
        let outer = cx.res.v_str(p("BackgroundSizing")) == Some("OuterBorderEdge");
        paint_border(cv, &BorderSpec { rect: r, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: outer });
        let fg = color_v(cx, p("Foreground"));
        let pad = thick_v(cx, p("Padding"));
        glyph_in(cv, cx, g, r.deflate(bt).deflate(pad), fs, fg, None);
    }
    /// 删除按钮（与 controls.rs TextBox::paint_delete 相同的画法）
    fn paint_delete(&self, cv: &mut Canvas, cx: &Ctx, dr: Rect) {
        let s = cx.scale;
        let ds = [if !self.enabled { "Disabled" } else if self.del_pressed { "Pressed" } else if self.del_over { "PointerOver" } else { "Normal" }];
        let dp = |el: &str, prop: &str| -> Val { ev(cx, DS, element_prop(DS, &ds, el, prop)) };
        let mg = thick_v(cx, dp("ButtonLayoutGrid", "Margin"));
        let inner = dr.deflate(mg);
        let bt = lr_thick(thick_v(cx, sp(cx, NB, "BorderThickness")), s);
        let cr = corner_v(cx, sp(cx, NB, "CornerRadius"));
        let bg = brush_v(cx, dp("ButtonLayoutGrid", "Background"));
        let bb = brush_v(cx, dp("ButtonLayoutGrid", "BorderBrush"));
        paint_border(cv, &BorderSpec { rect: inner, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let size = cx.res.v_num(dp("GlyphElement", "FontSize")).unwrap_or(0.0);
        let gc = color_v(cx, dp("GlyphElement", "Foreground"));
        if let Some(g) = first_char(cx.res.v_str(dp("GlyphElement", "Text"))) { glyph_in(cv, cx, g, inner, size, gc, None); }
    }
    fn paint_impl(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.catch_up(cx.now);
        let s = cx.scale;
        let m = self.met;
        let l = self.lay();
        let st = self.tstate();
        // 内嵌 TextBox 模板的 TemplateBinding：Background / BorderBrush / BorderThickness / Padding / Foreground / CornerRadius 绑到 NumberBox（:114）
        let local = |p: &str| -> Option<&'static str> { setter(NB, p) };
        let tp = |el: &str, prop: &str| -> Val { ev_ext(cx, NT, element_prop(NT, &[st], el, prop), &local, &|_| None) };
        if let Some(h) = &self.header {
            let he = state_setter(NB, &[self.nstate()], "HeaderContentPresenter.Foreground").or_else(|| attr(NB, "HeaderContentPresenter", "Foreground"));
            let hc = color_v(cx, ev(cx, NB, he));
            let sh = cx.fonts.shape(h, m.fs, 400);
            cx.fonts.draw(cv, &sh, self.rect.x + m.hm[0], self.rect.y + m.hm[1] + m.asc, hc, Some(self.rect)); // 布局裁剪：标题不画出控件
        }
        let bg = brush_v(cx, tp("BorderElement", "Background"));
        let bb = brush_v(cx, tp("BorderElement", "BorderBrush"));
        let bt = lr_thick(thick_v(cx, tp("BorderElement", "BorderThickness")), s);
        let cr = corner_v(cx, tp("BorderElement", "CornerRadius"));
        paint_border(cv, &BorderSpec { rect: l.boxr, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let fg = color_v(cx, tp("ContentElement", "Foreground"));
        // 组字期间显示的文字（正文 + 组字串）与其中的插入点
        let (text, dcaret, comp) = self.display();
        let sh = cx.fonts.shape(&text, m.fs, 400);
        let cxp = caret_x(&sh, dcaret);
        // 横向滚动让插入点可见（与 controls.rs TextBox 相同）
        let aw = l.area.w;
        if cxp - self.ed.scroll > aw { self.ed.scroll = cxp - aw; }
        if cxp - self.ed.scroll < 0.0 { self.ed.scroll = cxp; }
        if sh.width - self.ed.scroll < aw { self.ed.scroll = (sh.width - aw).max(0.0).min(self.ed.scroll); }
        let tx = l.area.x - self.ed.scroll;
        let base = l.area.y + m.asc;
        let view = Rect::new(l.area.x, l.clip.y, l.area.w, l.clip.h);
        let clip = if sh.width > aw || self.ed.scroll > 0.0 { Some(view) } else { None };
        if text.is_empty() {
            let pc = color_v(cx, tp("PlaceholderTextContentPresenter", "Foreground"));
            let ps = cx.fonts.shape(&self.placeholder, m.fs, 400);
            cx.fonts.draw(cv, &ps, l.area.x, base, pc, Some(view));
        } else {
            let (a, b) = self.ed.sel();
            if self.focused && a != b && comp.is_none() {
                let hc = color_v(cx, sp(cx, NB, "SelectionHighlightColor"));
                let (x0, x1) = ((tx + caret_x(&sh, a)).max(view.x), (tx + caret_x(&sh, b)).min(view.right()));
                if x1 > x0 { cv.fill_rect(Rect::new(x0, l.area.y, x1 - x0, m.lh), hc); }
            }
            // 选中文字前景：TextOnAccentFillColorSelectedTextBrush（与 controls.rs TextBox 相同）
            let sel_fg = color_k(cx, "TextOnAccentFillColorSelectedTextBrush");
            let sel = if self.focused && comp.is_none() { (a, b) } else { (0, 0) };
            cx.fonts.draw_sel(cv, &sh, tx, base, fg, sel_fg, sel, clip);
            // 组字下划线（与 controls.rs TextBox 相同）：IMM32 组字属性 ATTR_INPUT 0 / ATTR_TARGET_NOTCONVERTED 3 虚线，
            // ATTR_CONVERTED 2 / ATTR_TARGET_CONVERTED 1 实线，目标段（1 / 3）加粗
            if let (Some((c0, _)), Some((cs, attrs, _))) = (comp, self.comp.as_ref()) {
                let px = 1.0 / s;
                let uy = (((base + ((m.lh - m.asc) * 0.3).max(1.0)) * s).round()) / s;
                let mut off = c0;
                for (k, ch) in cs.chars().enumerate() {
                    let at = attrs.get(k).copied().unwrap_or(0);
                    let (x0, x1) = ((tx + caret_x(&sh, off)).max(view.x), (tx + caret_x(&sh, off + ch.len_utf8())).min(view.right()));
                    off += ch.len_utf8();
                    if x1 <= x0 { continue; }
                    let th = if at == 1 || at == 3 { 2.0 * px } else { px };
                    if at == 1 || at == 2 {
                        cv.fill_rect(Rect::new(x0, uy, x1 - x0, th), fg);
                    } else {
                        let dash = s.round().max(1.0) / s;
                        let mut x = ((x0 * s).round() / s).max(x0);
                        while x < x1 { cv.fill_rect(Rect::new(x, uy, dash.min(x1 - x), th), fg); x += dash * 2.0; }
                    }
                }
            }
        }
        if self.focused && (self.ed.caret == self.ed.anchor || comp.is_some()) && self.blink_on(cx) {
            let x = ((tx + cxp) * s).round() / s;
            cv.fill_rect(Rect::new(x, l.area.y, 1.0 / s, m.lh), fg);
        }
        if let Some(dr) = l.del { self.paint_delete(cv, cx, dr); }
        let (ue, de) = self.spin_enabled();
        match self.spin {
            SpinMode::Inline => {
                let rl = |k: &str| -> Option<&'static str> { local_res_th(tokens::LOCALRES_B_NUMBERBOX, "Grid", cx, k) };
                let g_up = first_char(attr(NB, "UpSpinButton", "Content")).unwrap_or(' ');
                let g_dn = first_char(attr(NB, "DownSpinButton", "Content")).unwrap_or(' ');
                // 旋钮的 FontSize 绑到 NumberBox.FontSize（:174-175 的元素属性优先于样式 Setter 的 12）
                self.paint_spin(cv, cx, 0, l.up, SPIN, g_up, m.fs, ue, &rl);
                self.paint_spin(cv, cx, 1, l.down, SPIN, g_dn, m.fs, de, &rl);
            }
            SpinMode::Compact => {
                // PopupIndicator（NumberBoxTextBoxStyle :365，SpinButtonsPopup 状态可见）
                let ifs = cx.res.v_num(ev(cx, NT, attr(NT, "PopupIndicator", "FontSize"))).unwrap_or(0.0);
                let ic = color_v(cx, ev(cx, NT, attr(NT, "PopupIndicator", "Foreground")));
                let im = thick_v(cx, ev(cx, NT, attr(NT, "PopupIndicator", "Margin")));
                if let Some(g) = first_char(attr(NT, "PopupIndicator", "Text")) { glyph_in(cv, cx, g, l.ind.deflate(im), ifs, ic, None); }
            }
            SpinMode::Hidden => {}
        }
    }
    fn paint_popup_impl(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.catch_up(cx.now);
        let s = cx.scale;
        let l = self.lay();
        // PopupContentRoot（:116）：Padding 6、NumberBoxPopupBackground（亚克力 → 回退色）、边框、OverlayCornerRadius
        let pp = |prop: &str| -> Val { ev(cx, NB, attr(NB, "PopupContentRoot", prop)) };
        let bg = brush_v(cx, pp("Background"));
        let bb = brush_v(cx, pp("BorderBrush"));
        let bt = lr_thick(thick_v(cx, pp("BorderThickness")), s);
        let cr = corner_v(cx, pp("CornerRadius"));
        // ThemeShadow：NumberBox.cpp:193-200 PopupContentRoot.Shadow = ThemeShadow，Translation.Z = NumberBoxPopupShadowDepth（默认 16，:23）
        crate::shadow::paint(cv, l.popup, cr[0], 16.0, cx.res.theme, 1.0, &mut self.shadow);
        paint_border(cv, &BorderSpec { rect: l.popup, thickness: bt, corner: cr, background: bg.as_ref(), border: bb.as_ref(), bg_outer: false });
        let (ue, de) = self.spin_enabled();
        let rl = |k: &str| -> Option<&'static str> { local_res_th(tokens::LOCALRES_B_NUMBERBOX, "PopupContentRoot", cx, k) };
        let pfs = cx.res.v_num(sp(cx, PSPIN, "FontSize")).unwrap_or(0.0);
        let g_up = first_char(attr(NB, "PopupUpSpinButton", "Content")).unwrap_or(' ');
        let g_dn = first_char(attr(NB, "PopupDownSpinButton", "Content")).unwrap_or(' ');
        self.paint_spin(cv, cx, 2, l.pup, PSPIN, g_up, pfs, ue, &rl);
        self.paint_spin(cv, cx, 3, l.pdown, PSPIN, g_dn, pfs, de, &rl);
    }
    fn shape_text(&self, cx: &Ctx) -> Shaped { cx.fonts.shape(&self.ed.text, self.met.fs, 400) }
    /// 组字期间显示的文字 = 正文在插入点处插入组字串；插入点移到组字内光标处（与 controls.rs TextBox::display 相同）
    fn display(&self) -> (String, usize, Option<(usize, usize)>) {
        match &self.comp {
            Some((c, _, cur)) if !c.is_empty() => {
                let caret = self.ed.caret.min(self.ed.text.len());
                let mut d = String::with_capacity(self.ed.text.len() + c.len());
                d.push_str(&self.ed.text[..caret]);
                d.push_str(c);
                d.push_str(&self.ed.text[caret..]);
                let cb = c.char_indices().nth(*cur).map(|(i, _)| i).unwrap_or(c.len());
                (d, caret + cb, Some((caret, caret + c.len())))
            }
            _ => (self.ed.text.clone(), self.ed.caret, None),
        }
    }
    fn on_move(&mut self, l: &NLay, x: f32, y: f32, cx: &Ctx) {
        let popup = self.popup_visible();
        let in_popup = popup && l.popup.contains(x, y);
        let in_eater = self.spin == SpinMode::Inline && l.eater.contains(x, y);
        self.over_text = l.boxr.contains(x, y) && !in_eater && !in_popup;
        self.del_over = l.del.map(|d| d.contains(x, y)).unwrap_or(false) && !in_popup;
        let rects = [l.up, l.down, l.pup, l.pdown];
        for i in 0..4 {
            let shown = if i < 2 { self.spin == SpinMode::Inline } else { popup };
            let over = shown && rects[i].contains(x, y) && (i >= 2 || !in_popup);
            let was = self.btn[i].over;
            self.btn[i].over = over;
            if self.btn[i].pressed {
                // RepeatButton::UpdateRepeatState：指针离开按钮停止计时，回到按钮上重新从 Delay 开始（RepeatButton_Partial.cpp:530-547）
                if was && !over {
                    self.catch_up(cx.now);
                    if let Some(r) = self.rep.as_mut() { if r.btn == i { r.paused = true; } }
                }
                if !was && over {
                    if let Some(r) = self.rep.as_mut() { if r.btn == i { r.paused = false; r.t0 = cx.now; r.fired = 0; } }
                }
            }
        }
        if self.ed.drag {
            let sh = self.shape_text(cx);
            self.ed.caret = hit_index(&sh, x - (l.area.x - self.ed.scroll), self.ed.text.len());
            self.ed.blink0 = cx.now;
        }
    }
    fn on_down(&mut self, l: &NLay, x: f32, y: f32, clicks: u32, cx: &Ctx) {
        let now = cx.now;
        // 组字中单击：输入法已由平台层结束组字（见 patches/0001）；残留的组字显示一并清掉
        self.comp = None;
        let popup = self.popup_visible();
        if popup && l.popup.contains(x, y) {
            if l.pup.contains(x, y) { self.press_button(2, now); } else if l.pdown.contains(x, y) { self.press_button(3, now); }
            return;
        }
        if self.spin == SpinMode::Inline && l.eater.contains(x, y) {
            if l.up.contains(x, y) { self.press_button(0, now); } else if l.down.contains(x, y) { self.press_button(1, now); }
            return;
        }
        if let Some(d) = l.del { if d.contains(x, y) { self.del_pressed = true; return; } }
        if l.boxr.contains(x, y) {
            let sh = self.shape_text(cx);
            let i = hit_index(&sh, x - (l.area.x - self.ed.scroll), self.ed.text.len());
            if clicks >= 2 {
                let (a, b) = word_at(&self.ed.text, i);
                self.ed.anchor = a;
                self.ed.caret = b;
            } else {
                self.ed.caret = i;
                self.ed.anchor = i;
                self.ed.drag = true;
            }
            self.ed.blink0 = now;
            return;
        }
    }
    fn on_up(&mut self, l: &NLay, x: f32, y: f32, now: f64) {
        self.ed.drag = false;
        if self.del_pressed {
            self.del_pressed = false;
            if l.del.map(|d| d.contains(x, y)).unwrap_or(false) {
                self.ed.push_undo();
                self.ed.text.clear();
                self.ed.caret = 0;
                self.ed.anchor = 0;
            }
        }
        self.release_buttons(now);
    }
    fn on_key(&mut self, vk: u32, down: bool, shift: bool, ctrl: bool, host: &Host, now: f64) {
        // 组字期间按键归输入法（WM_KEYDOWN 为 VK_PROCESSKEY）：方向键、Enter / Esc 不当作 NumberBox 的按键
        if self.comp.is_some() { return; }
        if down {
            match vk {
                0x26 => { self.step_value(self.small_change); return; }
                0x28 => { self.step_value(-self.small_change); return; }
                0x21 => { self.step_value(self.large_change); return; }
                0x22 => { self.step_value(-self.large_change); return; }
                _ => {}
            }
            self.ed.key(vk, shift, ctrl, host);
            self.ed.blink0 = now;
        } else {
            match vk {
                0x0D => self.validate_input(),
                0x1B => self.update_text_to_value(),
                _ => {}
            }
        }
    }
    fn input_impl(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool {
        let now = cx.now;
        self.catch_up(now);
        if !self.enabled { return self.report(); }
        let l = self.lay();
        match e {
            Input::Move(x, y) => { let (x, y) = (*x, *y); self.on_move(&l, x, y, cx); }
            Input::Down(x, y, c) => { let (x, y, c) = (*x, *y, *c); self.on_down(&l, x, y, c, cx); }
            Input::Up(x, y) => { let (x, y) = (*x, *y); self.on_up(&l, x, y, now); }
            Input::Leave => {
                self.over_text = false;
                self.del_over = false;
                for b in self.btn.iter_mut() { b.over = false; }
                if let Some(r) = self.rep.as_mut() { r.paused = true; }
            }
            Input::Blur => {
                self.ed.drag = false;
                self.del_pressed = false;
                self.comp = None;
                self.release_buttons(now);
            }
            Input::Char(c) => { if self.focused { let t = c.to_string(); self.ed.insert(&t); self.ed.blink0 = now; } }
            Input::Ime(t) => { if self.focused { self.comp = None; self.ed.insert(t); self.ed.blink0 = now; } }
            Input::ImeComp(t, attrs, cur) => {
                if self.focused {
                    // 组字开始时若有选区先删除（组字结果替换选中文字，与 controls.rs TextBox 相同）
                    if self.comp.is_none() && !t.is_empty() {
                        let (a, b) = self.ed.sel();
                        if a != b { self.ed.push_undo(); self.ed.text.replace_range(a..b, ""); self.ed.caret = a; self.ed.anchor = a; }
                    }
                    self.comp = if t.is_empty() { None } else { Some((t.clone(), attrs.clone(), *cur)) };
                    self.ed.blink0 = now;
                }
            }
            Input::Key { vk, down, shift, ctrl } => {
                let (vk, down, shift, ctrl) = (*vk, *down, *shift, *ctrl);
                if self.focused { self.on_key(vk, down, shift, ctrl, host, now); }
            }
            _ => {}
        }
        self.report()
    }
    fn set_focus_impl(&mut self, f: bool, kbd: bool, now: f64) {
        if f && !self.focused {
            // OnNumberBoxGotFocus（:414-429）：全选；紧凑模式打开浮层
            self.ed.anchor = 0;
            self.ed.caret = self.ed.text.len();
            if self.spin == SpinMode::Compact { self.popup_open = true; }
        }
        if !f && self.focused {
            // OnNumberBoxLostFocus（:431-439）：ValidateInput、关闭浮层；丢掉残留的组字显示（切页也走这里）
            self.comp = None;
            self.validate_input();
            self.popup_open = false;
            self.ed.drag = false;
            self.release_buttons(now);
        }
        self.focused = f;
        self.kbd = f && kbd;
        self.ed.blink0 = now;
    }
    fn vis_impl(&self, v: &mut V, cx: &Ctx) {
        let now = cx.now;
        v.r(self.rect).s(&self.ed.text).s(&self.placeholder).u(self.ed.caret as u64).u(self.ed.anchor as u64).f(self.ed.scroll)
            .b(self.enabled).b(self.focused).b(self.kbd).b(self.over_text).b(self.del_over).b(self.del_pressed).b(self.popup_open)
            .t(self.value).u(self.spin as u64).b(self.focused && self.blink_on(cx)).u(self.rep_due(now) as u64);
        for b in &self.btn { v.b(b.over).b(b.pressed); }
        if let Some((c, at, k)) = &self.comp { v.s(c).u(*k as u64); for x in at { v.u(*x as u64); } }
        if let Some(h) = &self.header { v.s(h); }
        let a = self.bg.iter().any(|t| t.animating(now));
        v.anim(a, now);
    }
}

impl crate::ext::Control for NumberBox {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) { self.measure_impl(cx) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) { self.paint_impl(cv, cx) }
    fn vis(&self, v: &mut V, cx: &Ctx) { self.vis_impl(v, cx) }
    fn animating(&self, now: f64) -> bool {
        self.rep.as_ref().map(|r| !r.paused).unwrap_or(false) || self.bg.iter().any(|t| t.animating(now))
    }
    fn input(&mut self, e: &Input, cx: &Ctx, host: &Host) -> bool { self.input_impl(e, cx, host) }
    /// 有焦点时滚轮步进（OnNumberBoxScroll :578-597）
    fn wheel(&mut self, _x: f32, _y: f32, delta: f32, _horiz: bool, _cx: &Ctx) -> bool {
        if !self.enabled || !self.focused { return false; }
        if delta > 0.0 { self.step_value(self.small_change); } else if delta < 0.0 { self.step_value(-self.small_change); }
        true
    }
    fn focusable(&self) -> bool { self.enabled }
    fn set_focus(&mut self, f: bool, kbd: bool, now: f64) { self.set_focus_impl(f, kbd, now) }
    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
        if !e {
            self.popup_open = false;
            self.rep = None;
            self.btn = [BtnState::default(); 4];
            self.del_pressed = false;
            self.del_over = false;
            self.over_text = false;
            self.ed.drag = false;
            self.comp = None;
        }
    }
    fn popup(&self) -> Option<Rect> { if self.popup_visible() { Some(crate::shadow::bounds(self.lay().popup, 16.0)) } else { None } }
    fn paint_popup(&mut self, cv: &mut Canvas, cx: &Ctx) { self.paint_popup_impl(cv, cx) }
    /// UpDownPopup 没有 IsLightDismissEnabled（NumberBox.xaml:115）：只拦截落在浮层上的输入；点别处照常移动焦点，失焦时关闭（:431-439）
    fn popup_modal(&self) -> bool { false }
    fn caret_rect(&self, cx: &Ctx) -> Option<Rect> {
        if !self.focused { return None; }
        let l = self.lay();
        // 候选窗跟随组字内光标（与 controls.rs TextBox::caret_rect 相同）
        let (text, dcaret, _) = self.display();
        let sh = cx.fonts.shape(&text, self.met.fs, 400);
        Some(Rect::new(l.area.x - self.ed.scroll + caret_x(&sh, dcaret), l.area.y, 1.0, self.met.lh))
    }
    fn wants_blink(&self) -> bool { self.focused }
    fn ibeam(&self, _cx: &Ctx, x: f32, y: f32) -> bool {
        if !self.enabled { return false; }
        let l = self.lay();
        if !l.boxr.contains(x, y) { return false; }
        if self.spin == SpinMode::Inline && l.eater.contains(x, y) { return false; }
        if l.del.map(|d| d.contains(x, y)).unwrap_or(false) { return false; }
        !(self.popup_visible() && l.popup.contains(x, y))
    }
}

/// 状态图（ext_b::controls_matrix）；文案取自 NumberBoxPage.xaml:24-25、:34（Header / PlaceholderText）
pub fn matrix(cx: &Ctx, shots: &mut Vec<super::Shot>) {
    for (mode, sm) in [("inline", SpinMode::Inline), ("compact", SpinMode::Compact)] {
        for st in ["normal", "pointerover", "focused", "disabled"] {
            let mut n = NumberBox::new();
            n.spin = sm;
            n.small_change = 10.0;
            n.large_change = 100.0;
            n.header = Some("Enter an integer:".into());
            n.set_value(10.0);
            match st {
                "pointerover" => { n.over_text = true; }
                "focused" => { n.set_focus_impl(true, true, cx.now); n.ed.caret_to_end(); }
                "disabled" => { n.enabled = false; }
                _ => {}
            }
            shots.push(super::Shot { name: format!("numberbox_{mode}_{st}"), ctl: Box::new(n) });
        }
    }
    let mut n = NumberBox::new();
    n.header = Some("Enter an expression:".into());
    n.placeholder = "1 + 2^2".into();
    n.accepts_expression = true;
    shots.push(super::Shot { name: "numberbox_placeholder_normal".into(), ctl: Box::new(n) });
}
