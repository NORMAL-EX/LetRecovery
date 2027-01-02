//! 多语言（与 LetRecovery 的用法、语言包格式完全一致，现有语言包可直接复用）。
//!
//! ```ignore
//! use fluent::tr;
//! let a = tr!("系统备份");                 // 当前语言的译文；没有译文 → 原文
//! let b = tr!("已用 {} GB", used);         // 先翻译模板，再把译文里的 {} 依次换成参数
//! fluent::i18n::load_dir("lang");          // 读取 lang/*.json（文件名即语言代码，如 en-US.json）
//! fluent::i18n::set_language("en-US");     // 切换后界面自动刷新（下一次构建即用新文字）
//! ```
//!
//! 语言包 JSON：`{"language": "English (United States)", "author": "...", "data": {"原文": "译文", ...}}`
//! 源语言（代码里写的文字）默认为 zh-CN；`set_language("zh-CN")` 或 `set_language("")` 回到原文。
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

struct Catalog { code: String, name: String, author: String, map: HashMap<String, String> }
struct State { cats: Vec<Catalog>, cur: Option<usize>, source: String }
static STATE: RwLock<State> = RwLock::new(State { cats: Vec::new(), cur: None, source: String::new() });
static GEN: AtomicU64 = AtomicU64::new(1);

/// 语言信息（语言代码、显示名、作者）
#[derive(Clone, Debug, PartialEq)]
pub struct LangInfo { pub code: String, pub name: String, pub author: String }

type Translator = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;
static HOOK: RwLock<Option<Translator>> = RwLock::new(None);
/// 外部翻译函数：设置后 `tr` 先问它，返回 Some 就用它的结果，None 再查本库语言包 / 原文。
/// 应用已有自己的多语言系统时用它把框架内部的文字（右键菜单、对话框默认文字、`tr!` 调用…）也接到同一套翻译上；
/// 应用切换语言后调用 [`refresh`] 让界面重建。传 None 取消。
pub fn set_translator(f: Option<Translator>) { *HOOK.write().unwrap_or_else(|e| e.into_inner()) = f; bump(); }
/// 通知框架文字变了（外部翻译函数切换了语言）：下一帧整页重建、重新排版
pub fn refresh() { bump(); }
/// 当前语言包或外部翻译函数里有这条原文（译文与原文相同时也算有，例如简体中文语言包）
pub fn has_key(text: &str) -> bool {
    if let Some(f) = HOOK.read().unwrap_or_else(|e| e.into_inner()).as_ref() { if f(text).is_some() { return true; } }
    let st = STATE.read().unwrap_or_else(|e| e.into_inner());
    st.cur.map(|i| st.cats[i].map.contains_key(text)).unwrap_or(false)
}
/// 翻译；没有译文时返回原文
pub fn tr(text: &str) -> String {
    if let Some(f) = HOOK.read().unwrap_or_else(|e| e.into_inner()).as_ref() { if let Some(t) = f(text) { return t; } }
    let st = STATE.read().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = st.cur { if let Some(t) = st.cats[i].map.get(text) { return t.clone(); } }
    text.to_string()
}
/// 翻译模板后按顺序把 `{}` 换成参数（参数不足时多余的 `{}` 原样保留）
pub fn tr_args(text: &str, args: &[String]) -> String {
    let t = tr(text);
    let mut out = String::with_capacity(t.len() + 16);
    let mut rest = t.as_str();
    let mut it = args.iter();
    while let Some(p) = rest.find("{}") {
        out.push_str(&rest[..p]);
        match it.next() { Some(a) => out.push_str(a), None => out.push_str("{}") }
        rest = &rest[p + 2..];
    }
    out.push_str(rest);
    out
}
/// 翻译宏：`tr!("原文")`、`tr!("模板 {} {}", a, b)`
#[macro_export]
macro_rules! tr {
    ($text:expr) => { $crate::i18n::tr($text) };
    ($text:expr, $($arg:expr),+ $(,)?) => { $crate::i18n::tr_args($text, &[$(format!("{}", $arg)),+]) };
}

/// 文字版本号：每次切换语言 / 增删语言包加一。框架据此判断是否要刷新界面。
pub fn generation() -> u64 { GEN.load(Ordering::Relaxed) }
fn bump() { GEN.fetch_add(1, Ordering::Relaxed); }

/// 源语言代码（代码里写的文字是哪种语言），默认 zh-CN
pub fn set_source_language(code: &str) { STATE.write().unwrap_or_else(|e| e.into_inner()).source = code.to_string(); }
fn source_code(st: &State) -> String { if st.source.is_empty() { "zh-CN".into() } else { st.source.clone() } }

/// 添加 / 替换一个语言包（JSON 文本）。返回 Err(原因) 表示格式不对。
pub fn add(code: &str, json: &str) -> Result<(), String> {
    let v = Json::parse(json)?;
    let obj = v.as_obj().ok_or("语言包顶层不是对象")?;
    let get = |k: &str| obj.iter().find(|(n, _)| n == k).map(|(_, v)| v);
    let name = get("language").and_then(|v| v.as_str()).unwrap_or(code).to_string();
    let author = get("author").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mut map = HashMap::new();
    if let Some(Json::Obj(d)) = get("data") { for (k, v) in d { if let Some(s) = v.as_str() { map.insert(k.clone(), s.to_string()); } } }
    let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
    let cat = Catalog { code: code.to_string(), name, author, map };
    match st.cats.iter().position(|c| c.code.eq_ignore_ascii_case(code)) { Some(i) => st.cats[i] = cat, None => st.cats.push(cat) }
    drop(st);
    bump();
    Ok(())
}
/// 读取目录下全部 `*.json` 语言包（文件名即语言代码）。返回成功加载的数量。
pub fn load_dir(dir: impl AsRef<std::path::Path>) -> usize {
    let mut n = 0;
    let Ok(rd) = std::fs::read_dir(dir.as_ref()) else { return 0 };
    let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false)).collect();
    files.sort();
    for p in files {
        let Some(code) = p.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string()) else { continue };
        if let Ok(t) = std::fs::read_to_string(&p) { if add(&code, t.trim_start_matches('\u{feff}')).is_ok() { n += 1; } }
    }
    n
}
/// 切换语言。"" 或源语言代码 = 显示原文。找不到该语言包返回 false（保持原样）。
pub fn set_language(code: &str) -> bool {
    let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
    let src = source_code(&st);
    let new = if code.is_empty() || code.eq_ignore_ascii_case(&src) { None } else {
        match st.cats.iter().position(|c| c.code.eq_ignore_ascii_case(code)) { Some(i) => Some(i), None => return false }
    };
    if st.cur != new { st.cur = new; drop(st); bump(); }
    true
}
/// 当前语言代码
pub fn current() -> String {
    let st = STATE.read().unwrap_or_else(|e| e.into_inner());
    match st.cur { Some(i) => st.cats[i].code.clone(), None => source_code(&st) }
}
/// 可用语言（源语言在最前）
pub fn languages() -> Vec<LangInfo> {
    let st = STATE.read().unwrap_or_else(|e| e.into_inner());
    let src = source_code(&st);
    let mut v = vec![LangInfo { code: src.clone(), name: if src == "zh-CN" { "简体中文".into() } else { src.clone() }, author: String::new() }];
    for c in &st.cats { if !c.code.eq_ignore_ascii_case(&src) { v.push(LangInfo { code: c.code.clone(), name: c.name.clone(), author: c.author.clone() }); } }
    v
}
/// 按系统界面语言选择（有对应语言包才切换）；返回最终语言代码
pub fn use_system_language() -> String {
    if let Some(code) = system_language() {
        if !set_language(&code) {
            // 只匹配主语言（如 en-GB → en-US）
            let pre = code.split('-').next().unwrap_or("").to_ascii_lowercase();
            let pick = { let st = STATE.read().unwrap_or_else(|e| e.into_inner()); st.cats.iter().find(|c| c.code.to_ascii_lowercase().starts_with(&pre)).map(|c| c.code.clone()) };
            if let Some(p) = pick { set_language(&p); }
        }
    }
    current()
}
fn system_language() -> Option<String> {
    #[cfg(windows)]
    {
        let lang = unsafe { crate::sys::GetUserDefaultUILanguage() };
        let s = match lang & 0x3ff { 0x04 => if lang == 0x0404 || lang == 0x0c04 || lang == 0x1404 { "zh-TW" } else { "zh-CN" }, 0x09 => "en-US", 0x07 => "de-DE", 0x0c => "fr-FR", 0x11 => "ja-JP", 0x12 => "ko-KR", 0x19 => "ru-RU", 0x0a => "es-ES", 0x16 => "pt-BR", 0x10 => "it-IT", _ => return None };
        Some(s.to_string())
    }
    #[cfg(not(windows))]
    { std::env::var("LANG").ok().map(|l| l.split('.').next().unwrap_or("").replace('_', "-")).filter(|s| !s.is_empty()) }
}

// ---------------------------------------------------------------------------------------------
// 极简 JSON 解析（只为语言包；不引入额外依赖）
#[derive(Debug, Clone)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
impl Json {
    pub fn as_str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    pub fn as_obj(&self) -> Option<&Vec<(String, Json)>> { if let Json::Obj(o) = self { Some(o) } else { None } }
    pub fn parse(s: &str) -> Result<Json, String> {
        let mut p = P { b: s.as_bytes(), i: 0 };
        let v = p.value(0)?;
        p.ws();
        if p.i != p.b.len() { return Err(format!("第 {} 字节后有多余内容", p.i)); }
        Ok(v)
    }
}
struct P<'a> { b: &'a [u8], i: usize }
impl P<'_> {
    fn ws(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') { self.i += 1; } }
    fn err<T>(&self, m: &str) -> Result<T, String> { Err(format!("{m}（第 {} 字节）", self.i)) }
    fn value(&mut self, depth: u32) -> Result<Json, String> {
        if depth > 64 { return self.err("嵌套过深"); }
        self.ws();
        match self.b.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut o = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Ok(Json::Obj(o)); }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') { return self.err("缺少冒号"); }
                    self.i += 1;
                    let v = self.value(depth + 1)?;
                    o.push((k, v));
                    self.ws();
                    match self.b.get(self.i) { Some(b',') => { self.i += 1; } Some(b'}') => { self.i += 1; return Ok(Json::Obj(o)); } _ => return self.err("对象未闭合") }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') { self.i += 1; return Ok(Json::Arr(a)); }
                loop {
                    a.push(self.value(depth + 1)?);
                    self.ws();
                    match self.b.get(self.i) { Some(b',') => { self.i += 1; } Some(b']') => { self.i += 1; return Ok(Json::Arr(a)); } _ => return self.err("数组未闭合") }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.b[self.i..].starts_with(b"true") => { self.i += 4; Ok(Json::Bool(true)) }
            Some(b'f') if self.b[self.i..].starts_with(b"false") => { self.i += 5; Ok(Json::Bool(false)) }
            Some(b'n') if self.b[self.i..].starts_with(b"null") => { self.i += 4; Ok(Json::Null) }
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let st = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') { self.i += 1; }
                std::str::from_utf8(&self.b[st..self.i]).ok().and_then(|t| t.parse().ok()).map(Json::Num).ok_or_else(|| "数字格式错误".to_string())
            }
            _ => self.err("无法识别的值"),
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.b.len() { return self.err("\\u 转义不完整"); }
        let t = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "转义错误".to_string())?;
        let v = u32::from_str_radix(t, 16).map_err(|_| "转义错误".to_string())?;
        self.i += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') { return self.err("应为字符串"); }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.i) else { return self.err("字符串未闭合") };
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let Some(&e) = self.b.get(self.i) else { return self.err("转义不完整") };
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'), b'\\' => out.push(b'\\'), b'/' => out.push(b'/'), b'b' => out.push(8), b'f' => out.push(12),
                        b'n' => out.push(b'\n'), b'r' => out.push(b'\r'), b't' => out.push(b'\t'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) && self.b[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) { cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00); }
                            }
                            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return self.err("未知转义"),
                    }
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "字符串不是有效的 UTF-8".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_and_tr() {
        let j = r#"{"language":"English","author":"t","data":{"系统备份":"System backup","已用 {} GB":"{} GB used","转义\"测试\"":"esc 中\n"}}"#;
        add("en-US", j).unwrap();
        assert!(set_language("en-US"));
        assert_eq!(tr("系统备份"), "System backup");
        assert_eq!(crate::tr!("已用 {} GB", 12), "12 GB used");
        assert_eq!(tr("转义\"测试\""), "esc 中\n");
        assert_eq!(tr("未收录"), "未收录");
        set_language("");
        assert_eq!(tr("系统备份"), "系统备份");
        assert_eq!(crate::tr!("已用 {} GB", 3), "已用 3 GB");
    }
}
