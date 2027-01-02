//! 资源模型：gen/tokens.rs 的类型定义 + 运行时求值（主题字典、强调色、TemplateBinding、Binding、视觉状态）。
//! 本文件不含任何样式数值。
use crate::gen::{style_by_key, tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acc { Base, Light1, Light2, Light3, Dark1, Dark2, Dark3 }
#[derive(Clone, Copy, Debug)]
pub enum C { Lit(u32), Accent(Acc), Sys(&'static str) }
#[derive(Debug)]
pub struct Grad { pub absolute: bool, pub start: [f32; 2], pub end: [f32; 2], pub opacity: f32, pub rel: Option<[f32; 4]>, pub stops: &'static [(f32, C)] }
#[derive(Debug)]
pub struct Acrylic { pub tint: C, pub tint_opacity: f32, pub luminosity: Option<f32>, pub fallback: C, pub always_fallback: bool }
#[derive(Clone, Copy, Debug)]
pub enum R { Color(C), Solid(C, f32), Grad(&'static Grad), Acrylic(&'static Acrylic), Num(f32), Bool(bool), Str(&'static str), Thick([f32; 4]), Corner([f32; 4]), Ext(&'static str), Unsupported(&'static str) }
pub struct Setter { pub prop: &'static str, pub value: &'static str, pub line: u32 }
pub struct Named { pub name: &'static str, pub tag: &'static str, pub line: u32, pub attrs: &'static [(&'static str, &'static str)] }
pub struct Frame { pub kind: &'static str, pub key_time: &'static str, pub value: &'static str, pub key_spline: &'static str }
pub struct Anim { pub kind: &'static str, pub target: &'static str, pub prop: &'static str, pub line: u32, pub frames: &'static [Frame] }
pub struct State { pub name: &'static str, pub line: u32, pub setters: &'static [(&'static str, &'static str)], pub anims: &'static [Anim] }
pub struct Group { pub name: &'static str, pub states: &'static [State] }
/// 模板元素的局部资源字典别名（<X.Resources> 主题字典里的 <StaticResource x:Key=键 ResourceKey=目标/>），由 tools/extract_tokens.py 生成为 LOCALRES_*。
pub struct LocalRes { pub owner: &'static str, pub theme: &'static str, pub key: &'static str, pub value: &'static str, pub line: u32 }
/// 在局部资源表中按 (所属元素, 主题字典, 键) 查找值表达式。
pub fn local_res(t: &'static [LocalRes], owner: &str, theme: &str, key: &str) -> Option<&'static str> {
    t.iter().find(|r| r.owner == owner && r.theme == theme && r.key == key).map(|r| r.value)
}
pub struct StyleDef { pub key: &'static str, pub file: &'static str, pub line: u32, pub based_on: Option<&'static str>, pub setters: &'static [Setter], pub named: &'static [Named], pub groups: &'static [Group] }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme { Light, Dark }

/// 强调色调色板（SystemAccentColor + Light1..3 + Dark1..3）。WinUI 从系统 IUISettings3 读取，源码中没有推导算法，
/// 因此这里只能"配置"：`--accent=#基色,#L1,#L2,#L3,#D1,#D2,#D3`。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette { pub name: &'static str, pub base: u32, pub light: [u32; 3], pub dark: [u32; 3] }
impl Palette {
    pub fn get(&self, a: Acc) -> u32 {
        match a { Acc::Base => self.base, Acc::Light1 => self.light[0], Acc::Light2 => self.light[1], Acc::Light3 => self.light[2],
                  Acc::Dark1 => self.dark[0], Acc::Dark2 => self.dark[1], Acc::Dark3 => self.dark[2] }
    }
    pub fn parse(s: &str) -> Option<Palette> {
        let v: Vec<u32> = s.split(',').filter_map(|x| parse_color_lit(x.trim())).collect();
        if v.len() != 7 { return None; }
        Some(Palette { name: "custom", base: v[0], light: [v[1], v[2], v[3]], dark: [v[4], v[5], v[6]] })
    }
}
/// 上游源码里能找到的唯一一组强调色（不是 Windows 默认值）：
/// 变体 Light1..3 / Dark1..3：dxaml/xcp/components/theminginterop/SystemThemingInterop.cpp:226-237（覆盖模式硬编码）；
/// 基色：dxaml/test/infra/client/lib/ThemingHelper.h:33（GetTestAccentColorValue）。
pub const PALETTE_UPSTREAM_TEST: Palette = Palette { name: "upstream-test", base: 0xFF5B2EC5,
    light: [0xFF429CE3, 0xFF76B9ED, 0xFFA6D8FF], dark: [0xFF005A9E, 0xFF004275, 0xFF002642] };

/// Windows 11 25H2 默认强调色（Blue）。
/// 基色 SystemAccentColor = #0078D4：用户提供的依据 https://gist.github.com/colettesnow/8ae372989f3ddbbf62f07784db8186d4
///（"Windows 11 25H2 Default Accent Colours"，Blue #0078d4）。该资料只给出基色，未给出 Light1..3 / Dark1..3；
/// 变体沿用上游源码唯一的一组：SystemThemingInterop.cpp:226-237（覆盖模式硬编码变体）。真实系统对 #0078D4 生成的变体可能略有不同，待实机导出核对。
pub const PALETTE_WIN11_DEFAULT: Palette = Palette { name: "Windows 11 Blue #0078D4", base: 0xFF0078D4,
    light: [0xFF429CE3, 0xFF76B9ED, 0xFFA6D8FF], dark: [0xFF005A9E, 0xFF004275, 0xFF002642] };

pub fn parse_color_lit(s: &str) -> Option<u32> {
    let h = s.strip_prefix('#')?;
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() { 6 => Some(0xFF00_0000 | v), 8 => Some(v), _ => None }
}
pub fn mul_alpha(argb: u32, op: f32) -> u32 {
    let a = ((argb >> 24) as f32 * op).round().clamp(0.0, 255.0) as u32;
    (a << 24) | (argb & 0x00FF_FFFF)
}
pub fn parse_floats(s: &str) -> Vec<f32> {
    s.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
}
pub fn parse_thick(s: &str) -> Option<[f32; 4]> {
    let v = parse_floats(s);
    match v.len() { 1 => Some([v[0]; 4]), 2 => Some([v[0], v[1], v[0], v[1]]), 4 => Some([v[0], v[1], v[2], v[3]]), _ => None }
}
pub fn parse_corner(s: &str) -> Option<[f32; 4]> {
    let v = parse_floats(s);
    match v.len() { 1 => Some([v[0]; 4]), 4 => Some([v[0], v[1], v[2], v[3]]), _ => None }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GradBrush { pub absolute: bool, pub start: [f32; 2], pub end: [f32; 2], pub rel: Option<[f32; 4]>, pub stops: Vec<(f32, u32)> }
#[derive(Clone, Debug, PartialEq)]
pub enum Brush { Solid(u32), Grad(GradBrush) }
impl Brush { pub fn solid(&self) -> Option<u32> { if let Brush::Solid(c) = self { Some(*c) } else { None } } }

#[derive(Clone, Copy, Debug)]
pub enum Val { R(R), Lit(&'static str), None }

pub struct Res { pub theme: Theme, pub palette: Palette }
impl Res {
    fn table(&self) -> &'static [(&'static str, R)] { match self.theme { Theme::Light => tokens::RES_LIGHT, Theme::Dark => tokens::RES_DARK } }
    pub fn get(&self, key: &str) -> Option<R> {
        let t = self.table();
        t.binary_search_by(|(k, _)| (*k).cmp(key)).ok().map(|i| t[i].1)
    }
    pub fn color(&self, c: C) -> u32 { match c { C::Lit(v) => v, C::Accent(a) => self.palette.get(a), C::Sys(_) => 0xFF00_0000 } }
    pub fn brush_of(&self, r: R) -> Option<Brush> {
        match r {
            R::Solid(c, op) => Some(Brush::Solid(mul_alpha(self.color(c), op))),
            R::Color(c) => Some(Brush::Solid(self.color(c))),
            R::Grad(g) => Some(Brush::Grad(GradBrush { absolute: g.absolute, start: g.start, end: g.end, rel: g.rel,
                stops: g.stops.iter().map(|(o, c)| (*o, mul_alpha(self.color(*c), g.opacity))).collect() })),
            _ => None,
        }
    }
    pub fn brush(&self, key: &str) -> Option<Brush> { self.get(key).and_then(|r| self.brush_of(r)) }
    pub fn num(&self, key: &str) -> Option<f32> { match self.get(key) { Some(R::Num(n)) => Some(n), _ => None } }
    pub fn eval(&self, expr: &'static str, style: &'static StyleDef, local: &dyn Fn(&str) -> Option<&'static str>) -> Val {
        self.eval_d(expr, style, local, &|_| None, 0)
    }
    /// 同 eval，另带元素作用域的资源覆盖 rl（资源键 → 值表达式）：ThemeResource / StaticResource 先查 rl，再查全局主题字典。
    /// 对应 XAML 资源查找沿元素树向上：元素自身的 Resources 先于应用级字典（如 InfoBar.xaml:128-175 CloseButton 的 Button.Resources）。
    pub fn eval_rl(&self, expr: &'static str, style: &'static StyleDef, local: &dyn Fn(&str) -> Option<&'static str>, rl: &dyn Fn(&str) -> Option<&'static str>) -> Val {
        self.eval_d(expr, style, local, rl, 0)
    }
    /// 局部资源表的主题字典键（WinUI 的 "Default" 主题字典即深色，与 extract_tokens.py 的 THEMES 一致）。
    pub fn theme_dict(&self) -> &'static str { match self.theme { Theme::Light => "Light", Theme::Dark => "Default" } }
    fn eval_d(&self, expr: &'static str, style: &'static StyleDef, local: &dyn Fn(&str) -> Option<&'static str>, rl: &dyn Fn(&str) -> Option<&'static str>, d: u32) -> Val {
        if d > 16 { return Val::None; }
        let e = expr.trim();
        if let Some(inner) = e.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            let (kind, rest) = match inner.find(char::is_whitespace) { Some(i) => (&inner[..i], inner[i..].trim()), None => (inner, "") };
            match kind {
                "ThemeResource" | "StaticResource" => {
                    if let Some(v) = rl(rest) { return self.eval_d(v, style, local, rl, d + 1); }
                    return self.get(rest).map(Val::R).unwrap_or(Val::None);
                }
                "TemplateBinding" => {
                    if let Some(v) = local(rest) { return self.eval_d(v, style, local, rl, d + 1); }
                    return match setter(style, rest) { Some(v) => self.eval_d(v, style, local, rl, d + 1), None => Val::None };
                }
                "Binding" => {
                    let path = rest.split(',').next().unwrap_or("").trim();
                    if let Some(v) = local(path) { return self.eval_d(v, style, local, rl, d + 1); }
                    if let Some(i) = rest.find("TargetNullValue=") {
                        let tail = &rest[i + "TargetNullValue=".len()..];
                        if let Some(end) = tail.find('}') { return self.eval_d(&tail[..=end], style, local, rl, d + 1); }
                    }
                    if let Some(i) = rest.find("Converter={StaticResource ") {
                        let conv = rest[i + "Converter={StaticResource ".len()..].split('}').next().unwrap_or("");
                        let src = match setter(style, path) { Some(v) => self.eval_d(v, style, local, rl, d + 1), None => Val::None };
                        if let Some(c) = self.v_corner(src) {
                            let ix = match conv { "TopLeftCornerRadiusDoubleValueConverter" => Some(0), "TopRightCornerRadiusDoubleValueConverter" => Some(1),
                                "BottomRightCornerRadiusDoubleValueConverter" => Some(2), "BottomLeftCornerRadiusDoubleValueConverter" => Some(3), _ => None };
                            if let Some(ix) = ix { return Val::R(R::Num(c[ix])); }
                        }
                    }
                    return Val::None;
                }
                _ => return Val::None,
            }
        }
        Val::Lit(e)
    }
    pub fn v_brush(&self, v: Val) -> Option<Brush> { match v { Val::R(r) => self.brush_of(r), Val::Lit(s) => parse_color_lit(s).map(Brush::Solid), Val::None => None } }
    pub fn v_num(&self, v: Val) -> Option<f32> { match v { Val::R(R::Num(n)) => Some(n), Val::Lit(s) => s.trim().parse().ok(), _ => None } }
    pub fn v_thick(&self, v: Val) -> Option<[f32; 4]> { match v { Val::R(R::Thick(t)) => Some(t), Val::R(R::Num(n)) => Some([n; 4]), Val::Lit(s) => parse_thick(s), _ => None } }
    pub fn v_corner(&self, v: Val) -> Option<[f32; 4]> { match v { Val::R(R::Corner(c)) => Some(c), Val::R(R::Num(n)) => Some([n; 4]), Val::Lit(s) => parse_corner(s), _ => None } }
    pub fn v_str(&self, v: Val) -> Option<&'static str> { match v { Val::R(R::Str(s)) => Some(s), Val::Lit(s) => Some(s), _ => None } }
    pub fn v_bool(&self, v: Val) -> Option<bool> { match v { Val::R(R::Bool(b)) => Some(b), Val::Lit(s) => Some(s.eq_ignore_ascii_case("true")), _ => None } }
}

/// Style Setter（含 BasedOn 链）。
pub fn setter(style: &'static StyleDef, prop: &str) -> Option<&'static str> {
    let mut s = Some(style);
    while let Some(st) = s {
        if let Some(x) = st.setters.iter().find(|x| x.prop == prop) { return Some(x.value); }
        s = st.based_on.and_then(style_by_key);
    }
    // 显式 Style 之下控件的默认样式（DefaultStyleKey）仍然生效：依赖属性优先级 显式 Style > 默认样式
    crate::gen::default_style_for(style.key).filter(|d| d.key != style.key).and_then(|d| setter(d, prop))
}
/// 模板所在的样式：沿 BasedOn 链找第一个带模板（命名元素或视觉状态组）的样式。
/// 例：InfoBarCloseButtonStyle（InfoBar_themeresources.xaml:88，只有 Width/Height/VerticalAlignment/Margin）→ DefaultButtonStyle 的模板。
pub fn template_style(style: &'static StyleDef) -> &'static StyleDef {
    let mut s = style;
    loop {
        if !s.named.is_empty() || !s.groups.is_empty() { return s; }
        match s.based_on.and_then(style_by_key) { Some(b) => s = b, None => return style }
    }
}
pub fn attr(style: &'static StyleDef, element: &str, key: &str) -> Option<&'static str> {
    style.named.iter().find(|n| n.name == element).and_then(|n| n.attrs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
}
/// 视觉状态中对 (element, prop) 的动画终值（本切片三个控件的状态都是 KeyTime=0 的离散关键帧）。
pub fn state_anim(style: &'static StyleDef, states: &[&str], element: &str, prop: &str) -> Option<&'static str> {
    for g in style.groups { for st in g.states { if states.iter().any(|s| *s == st.name) {
        for a in st.anims { if a.target == element && a.prop == prop { return a.frames.last().map(|f| f.value); } }
    } } }
    None
}
pub fn state_setter(style: &'static StyleDef, states: &[&str], target: &str) -> Option<&'static str> {
    for g in style.groups { for st in g.states { if states.iter().any(|s| *s == st.name) {
        for (t, v) in st.setters { if *t == target { return Some(*v); } }
    } } }
    None
}
/// 模板元素属性生效值：视觉状态动画 > 模板元素属性（再经 TemplateBinding → Style Setter → 资源）。
pub fn element_prop(style: &'static StyleDef, states: &[&str], element: &str, prop: &str) -> Option<&'static str> {
    state_anim(style, states, element, prop).or_else(|| attr(style, element, prop))
}
