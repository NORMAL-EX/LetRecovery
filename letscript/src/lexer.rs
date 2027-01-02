// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把源码切成一个个记号。
use crate::Error;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
    Number(f64),
    /// 文字：一段段原文和夹在 `{ }` 里的源码（以及它在第几行）
    Text(Vec<Part>),
    Name(String),
    /// 运算符和标点
    Sign(&'static str),
    Line,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Part {
    Plain(String),
    Code(String, u32),
}

/// 长的在前面：`==` 不能认成两个 `=`
const SIGNS: [&str; 38] = [
    "=>", "==", "!=", "<=", ">=", "&&", "||", "??", "+=", "-=", "*=", "/=", "..", "+", "-", "*",
    "/", "%", "=", "<", ">", "!", "(", ")", "[", "]", "{", "}", ",", ":", ";", ".", "?", "，",
    "：", "（", "）", "；",
];

pub(crate) fn tokens(source: &str, first_line: u32) -> Result<Vec<(Token, u32)>, Error> {
    let chars: Vec<char> = source.chars().collect();
    let mut out: Vec<(Token, u32)> = Vec::new();
    let mut line = first_line;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c == '\n' {
            out.push((Token::Line, line));
            line += 1;
            at += 1;
        } else if c.is_whitespace() {
            at += 1;
        } else if c == '/' && chars.get(at + 1) == Some(&'/') {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
        } else if c.is_ascii_digit() {
            let start = at;
            while chars
                .get(at)
                .is_some_and(|c| c.is_ascii_digit() || *c == '_')
            {
                at += 1;
            }
            // 1..5 是范围，不是小数
            if chars.get(at) == Some(&'.') && chars.get(at + 1).is_some_and(char::is_ascii_digit) {
                at += 1;
                while chars.get(at).is_some_and(char::is_ascii_digit) {
                    at += 1;
                }
            }
            let text: String = chars[start..at].iter().filter(|c| **c != '_').collect();
            let number = text
                .parse()
                .map_err(|_| Error::new(line, format!("看不懂的数 {text}")))?;
            out.push((Token::Number(number), line));
        } else if c == '"' || c == '“' {
            let (parts, next, lines) = text(&chars, at, line)?;
            out.push((Token::Text(parts), line));
            at = next;
            line += lines;
        } else if c.is_alphabetic() || c == '_' {
            let start = at;
            while chars
                .get(at)
                .is_some_and(|c| c.is_alphanumeric() || *c == '_')
            {
                at += 1;
            }
            let name: String = chars[start..at].iter().collect();
            // 写 and、or、not 也行
            let token = match name.as_str() {
                "and" => Token::Sign("&&"),
                "or" => Token::Sign("||"),
                "not" => Token::Sign("!"),
                _ => Token::Name(name),
            };
            out.push((token, line));
        } else {
            let sign = SIGNS.iter().find(|sign| {
                sign.chars()
                    .enumerate()
                    .all(|(i, c)| chars.get(at + i) == Some(&c))
            });
            let Some(sign) = sign else {
                return Err(Error::new(line, format!("看不懂的符号 {c}")));
            };
            at += sign.chars().count();
            // 中文输入法打出来的标点也认
            let sign = match *sign {
                "，" => ",",
                "：" => ":",
                "（" => "(",
                "）" => ")",
                "；" => ";",
                other => other,
            };
            out.push((Token::Sign(sign), line));
        }
    }
    out.push((Token::Line, line));
    out.push((Token::End, line));
    Ok(out)
}

/// 读一段文字：返回各部分、后面从哪里接着读、中间换了几行
fn text(chars: &[char], start: usize, line: u32) -> Result<(Vec<Part>, usize, u32), Error> {
    let close = if chars[start] == '“' { '”' } else { '"' };
    let mut parts = Vec::new();
    let mut plain = String::new();
    let mut at = start + 1;
    let mut lines = 0;
    loop {
        let Some(c) = chars.get(at).copied() else {
            return Err(Error::new(line, "这段文字没有结尾的引号"));
        };
        at += 1;
        match c {
            _ if c == close => break,
            '\\' => {
                let next = chars.get(at).copied().unwrap_or('\\');
                at += 1;
                plain.push(match next {
                    'n' => '\n',
                    't' => '\t',
                    other => other,
                });
            }
            '{' => {
                let from = at;
                let mut depth = 1;
                let mut quoted = false;
                while depth > 0 {
                    match chars.get(at) {
                        Some('"') => quoted = !quoted,
                        Some('{') if !quoted => depth += 1,
                        Some('}') if !quoted => depth -= 1,
                        Some('\n') | None => {
                            return Err(Error::new(line + lines, "文字里的 { 没有对应的 }"));
                        }
                        _ => {}
                    }
                    at += 1;
                }
                if !plain.is_empty() {
                    parts.push(Part::Plain(std::mem::take(&mut plain)));
                }
                let code = chars[from..at - 1].iter().collect();
                parts.push(Part::Code(code, line + lines));
            }
            '\n' => {
                lines += 1;
                plain.push('\n');
            }
            c => plain.push(c),
        }
    }
    if !plain.is_empty() || parts.is_empty() {
        parts.push(Part::Plain(plain));
    }
    Ok((parts, at, lines))
}
