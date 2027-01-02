// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 值：没有、是非、数、文字、列表、表、函数。都是按值传递，改一份不影响另一份。
use crate::parser::Function;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub enum Value {
    #[default]
    None,
    Bool(bool),
    Number(f64),
    Text(Rc<str>),
    List(Rc<Vec<Value>>),
    /// 按写下的顺序
    Map(Rc<Vec<(String, Value)>>),
    /// 函数，和它定义时看得见的变量
    Function(Rc<Function>, Rc<Vec<(String, Value)>>),
}

impl Value {
    pub fn text(text: impl AsRef<str>) -> Value {
        Value::Text(Rc::from(text.as_ref()))
    }
    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(items))
    }
    pub fn map(items: Vec<(String, Value)>) -> Value {
        Value::Map(Rc::new(items))
    }
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Value::None => "none",
            Value::Bool(_) => "是非",
            Value::Number(_) => "数",
            Value::Text(_) => "文字",
            Value::List(_) => "列表",
            Value::Map(_) => "表",
            Value::Function(..) => "函数",
        }
    }
    /// 当条件用：none、false、0、空的都算“否”
    pub fn truthy(&self) -> bool {
        match self {
            Value::None => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Text(t) => !t.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Map(m) => !m.is_empty(),
            Value::Function(..) => true,
        }
    }
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            Value::Bool(b) => Some(f64::from(u8::from(*b))),
            Value::Text(t) => t.trim().parse().ok().filter(|n: &f64| n.is_finite()),
            _ => None,
        }
    }
    pub fn as_list(&self) -> &[Value] {
        match self {
            Value::List(l) => l,
            _ => &[],
        }
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    /// 大概占多少地方，防止脚本越攒越大
    pub(crate) fn weight(&self) -> usize {
        match self {
            Value::Text(t) => 16 + t.len(),
            Value::List(l) => 16 + l.iter().map(Value::weight).sum::<usize>(),
            Value::Map(m) => 16 + m.iter().map(|(k, v)| k.len() + v.weight()).sum::<usize>(),
            _ => 16,
        }
    }
    /// 写成 JSON（提交、保存用）；函数写成 null
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out);
        out
    }
    /// 从 JSON 读回来（保存过的变量、收集到的结果）；格式不对返回 None
    pub fn from_json(text: &str) -> Option<Value> {
        let mut json = Json {
            rest: text.trim().chars().peekable(),
        };
        let value = json.value(0)?;
        json.blank();
        json.rest.next().is_none().then_some(value)
    }
    fn write_json(&self, out: &mut String) {
        match self {
            Value::None | Value::Function(..) => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Number(n) if n.is_finite() => out.push_str(&number(*n)),
            Value::Number(_) => out.push_str("null"),
            Value::Text(t) => quote(t, out),
            Value::List(l) => {
                out.push('[');
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    v.write_json(out);
                }
                out.push(']');
            }
            Value::Map(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    quote(k, out);
                    out.push(':');
                    v.write_json(out);
                }
                out.push('}');
            }
        }
    }
}

/// 只读 JSON 的一小段程序：为它引入一个库不值得
struct Json<'a> {
    rest: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Json<'_> {
    fn blank(&mut self) {
        while self.rest.next_if(|c| c.is_ascii_whitespace()).is_some() {}
    }
    fn word(&mut self, word: &str, value: Value) -> Option<Value> {
        word.chars()
            .all(|c| self.rest.next() == Some(c))
            .then_some(value)
    }
    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > 32 {
            return None;
        }
        self.blank();
        match self.rest.peek()? {
            'n' => self.word("null", Value::None),
            't' => self.word("true", Value::Bool(true)),
            'f' => self.word("false", Value::Bool(false)),
            '"' => self.text().map(Value::text),
            '[' => {
                self.rest.next();
                let mut items = Vec::new();
                loop {
                    self.blank();
                    if items.is_empty() && self.rest.next_if_eq(&']').is_some() {
                        return Some(Value::list(items));
                    }
                    items.push(self.value(depth + 1)?);
                    self.blank();
                    match self.rest.next()? {
                        ',' => {}
                        ']' => return Some(Value::list(items)),
                        _ => return None,
                    }
                }
            }
            '{' => {
                self.rest.next();
                let mut items: Vec<(String, Value)> = Vec::new();
                loop {
                    self.blank();
                    if items.is_empty() && self.rest.next_if_eq(&'}').is_some() {
                        return Some(Value::map(items));
                    }
                    let key = self.text()?;
                    self.blank();
                    if self.rest.next()? != ':' {
                        return None;
                    }
                    let value = self.value(depth + 1)?;
                    items.push((key, value));
                    self.blank();
                    match self.rest.next()? {
                        ',' => {}
                        '}' => return Some(Value::map(items)),
                        _ => return None,
                    }
                }
            }
            _ => {
                let mut digits = String::new();
                while let Some(c) = self
                    .rest
                    .next_if(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
                {
                    digits.push(c);
                }
                digits
                    .parse()
                    .ok()
                    .filter(|n: &f64| n.is_finite())
                    .map(Value::Number)
            }
        }
    }
    fn hex(&mut self) -> Option<u32> {
        (0..4).try_fold(0, |sum, _| Some(sum * 16 + self.rest.next()?.to_digit(16)?))
    }
    fn text(&mut self) -> Option<String> {
        self.rest.next_if_eq(&'"')?;
        let mut out = String::new();
        loop {
            match self.rest.next()? {
                '"' => return Some(out),
                '\\' => out.push(match self.rest.next()? {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let mut code = self.hex()?;
                        // 一个字拆成两半写的
                        if (0xD800..0xDC00).contains(&code) {
                            if self.rest.next()? != '\\' || self.rest.next()? != 'u' {
                                return None;
                            }
                            let low = self.hex()?.checked_sub(0xDC00)?;
                            code = 0x10000 + ((code - 0xD800) << 10) + low;
                        }
                        char::from_u32(code)?
                    }
                    c @ ('"' | '\\' | '/') => c,
                    _ => return None,
                }),
                c => out.push(c),
            }
        }
    }
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// 整数不带小数点，小数最多六位、去掉末尾的 0
pub(crate) fn number(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    let text = format!("{n:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::None, Value::None) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Map(a), Value::Map(b)) => {
                a.len() == b.len() && a.iter().all(|(k, v)| other.get(k) == Some(v))
            }
            (Value::Function(a, _), Value::Function(b, _)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl std::fmt::Display for Value {
    /// 显示给人看的样子
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::None => Ok(()),
            Value::Bool(b) => f.write_str(if *b { "true" } else { "false" }),
            Value::Number(n) => f.write_str(&number(*n)),
            Value::Text(t) => f.write_str(t),
            Value::List(l) => {
                for (i, v) in l.iter().enumerate() {
                    if i > 0 {
                        f.write_str("、")?;
                    }
                    write!(f, "{v}")?;
                }
                Ok(())
            }
            Value::Map(_) => f.write_str(&self.to_json()),
            Value::Function(..) => f.write_str("函数"),
        }
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}
impl From<f64> for Value {
    fn from(n: f64) -> Value {
        Value::Number(n)
    }
}
impl From<&str> for Value {
    fn from(t: &str) -> Value {
        Value::text(t)
    }
}

/// 脚本调用界面或动作时交给 [`crate::Host`] 的一份单子
pub struct Call<'a> {
    pub name: &'a str,
    pub args: Vec<Value>,
    /// 写了名字的参数，如 `lines: 3`
    pub named: Vec<(&'a str, Value)>,
    /// 这个控件的编号：同一处写法、循环的同一轮，每次刷新都一样
    pub key: u64,
    pub line: u32,
    /// 控件改过的值，写回第一个参数那个变量
    pub(crate) changed: Option<Value>,
}

impl Call<'_> {
    /// 第几个参数，或者写了名字的
    pub fn arg(&self, at: usize, name: &str) -> Option<&Value> {
        self.named
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v)
            .or_else(|| self.args.get(at))
            .filter(|v| !matches!(v, Value::None))
    }
    pub fn text(&self, at: usize, name: &str) -> String {
        self.arg(at, name).map(Value::to_string).unwrap_or_default()
    }
    pub fn number(&self, at: usize, name: &str) -> Option<f64> {
        self.arg(at, name).and_then(Value::as_number)
    }
    /// 只能写名字的开关参数
    pub fn flag(&self, name: &str, default: bool) -> bool {
        self.arg(usize::MAX, name).map_or(default, Value::truthy)
    }
    /// 选项：变量后面的第一个列表或对象。返回 (存进变量的, 显示的)；列表里两者相同，对象是 `{存的: 显示的}`
    pub fn options(&self) -> Vec<(String, String)> {
        let given = |v: &Value| matches!(v, Value::List(_) | Value::Map(_));
        match self
            .arg(usize::MAX, "options")
            .or_else(|| self.args.iter().skip(1).find(|v| given(v)))
        {
            Some(Value::Map(map)) => map
                .iter()
                .map(|(key, shown)| (key.clone(), shown.to_string()))
                .collect(),
            Some(list) => list
                .as_list()
                .iter()
                .map(|v| (v.to_string(), v.to_string()))
                .collect(),
            None => Vec::new(),
        }
    }
    /// 控件上面的说明，可以没有
    pub fn label(&self) -> String {
        match self.arg(1, "label") {
            Some(Value::List(_) | Value::Map(_)) | None => String::new(),
            Some(text) => text.to_string(),
        }
    }
    /// 控件的值变了
    pub fn set(&mut self, value: Value) {
        self.changed = Some(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_comes_back_the_way_it_was_written() {
        let text =
            r#"{"评分":5,"意见":"换行\n引号\"","选项":["A",true,null,-1.5],"空":[],"图":{}}"#;
        let value = Value::from_json(text).unwrap();
        assert_eq!(value.to_json(), text);
        assert_eq!(value.get("评分"), Some(&Value::Number(5.0)));
        assert_eq!(
            Value::from_json(r#" "\u4f60\ud83d\ude00" "#),
            Some(Value::text("你😀"))
        );
        for bad in [
            "",
            "{",
            "[1,]",
            "{\"a\":1,}",
            "tru",
            "\"a",
            "1 2",
            "\"\\ud83d\"",
        ] {
            assert_eq!(Value::from_json(bad), None, "{bad}");
        }
        assert_eq!(Value::from_json(&"[".repeat(100)), None);
    }
}
