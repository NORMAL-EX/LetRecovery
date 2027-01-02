// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! LetScript：写在公告里的小脚本语言，用来做评分、投票、收集意见这类能操作的公告。写法见 `docs/LETSCRIPT.md`。
//!
//! 脚本每次刷新界面都从头跑一遍，写到哪个控件就显示哪个控件（和 FluentRS 一样）；`state` 定义的变量在两次之间保留。
//! 内容来自网络，所以脚本只能算数、画界面和做几件固定的事（打开网址、提交表单等，由 [`Host`] 提供），读不到文件，
//! 也不能运行程序；步数、嵌套层数和数据大小都有上限，写错了只会停下来并说明哪一行有问题。
//!
//! 这个库不依赖界面：发布公告的流水线用它检查脚本（`letscript check 文件.md`）。
pub mod check;
mod lexer;
mod machine;
mod parser;
mod value;

pub use machine::{Host, Machine};
pub use parser::Program;
pub use value::{Call, Value};

/// 语言的版本。公告里写了更高的 `script`，这个版本的软件就不显示它
pub const VERSION: u32 = 1;

/// 后面跟着 `{ … }`、把里面的控件排在一起的
pub const CONTAINERS: [&str; 7] = [
    "row", "column", "center", "right", "card", "grid", "expander",
];

/// 界面和动作：名称、第一个参数是不是要写回去的变量。由 [`Host`] 实现；写错名称在检查时就能发现
pub const HOST_CALLS: [(&str, bool); 43] = [
    ("title", false),
    ("text", false),
    ("strong", false),
    ("hint", false),
    ("caption", false),
    ("markdown", false),
    ("divider", false),
    ("space", false),
    ("button", false),
    ("link", false),
    ("checkbox", true),
    ("toggle", true),
    ("radio", true),
    ("select", true),
    ("chips", true),
    ("checks", true),
    ("tabs", true),
    ("slider", true),
    ("number", true),
    ("textbox", true),
    ("rating", true),
    ("progress", false),
    ("spinner", false),
    ("info", false),
    ("success", false),
    ("warning", false),
    ("error", false),
    ("tag", false),
    ("table", false),
    ("bars", false),
    ("steps", false),
    ("submit", false),
    ("send", false),
    ("status", false),
    ("results", false),
    ("open", false),
    ("copy", false),
    ("message", false),
    ("close", false),
    ("later", false),
    ("go", false),
    ("every", false),
    ("elapsed", false),
];

/// 每个控件和动作有哪些参数：(至少要几个, 最多几个可以不写名字, 全部的名字按顺序)
fn signature(name: &str) -> Option<(usize, usize, &'static [&'static str])> {
    Some(match name {
        "title" | "text" | "strong" | "hint" | "caption" | "markdown" | "copy" => (1, 1, &["text"]),
        "divider" | "status" | "results" | "close" | "elapsed" => (0, 0, &[]),
        "space" => (0, 1, &["size"]),
        "button" => (1, 1, &["text", "primary", "enabled"]),
        "link" => (1, 2, &["text", "url"]),
        "checkbox" | "toggle" => (2, 2, &["value", "label", "enabled"]),
        // 说明可以不写：radio(a, ["甲", "乙"])、radio(a, "选一个", ["甲", "乙"])
        "radio" | "chips" | "checks" => (2, 3, &["value", "label", "options", "enabled"]),
        "select" => (2, 3, &["value", "label", "options", "hint", "enabled"]),
        "tabs" => (2, 2, &["value", "options"]),
        "slider" => (3, 3, &["value", "min", "max", "step", "label", "enabled"]),
        "number" => (3, 3, &["value", "min", "max", "label", "enabled"]),
        "textbox" => (1, 1, &["value", "label", "hint", "lines", "max", "enabled"]),
        "rating" => (1, 2, &["value", "label", "enabled"]),
        "progress" => (0, 1, &["value"]),
        "spinner" => (0, 1, &["text"]),
        "info" | "success" | "warning" | "error" => (1, 2, &["title", "text"]),
        "tag" => (1, 2, &["text", "kind"]),
        "message" => (1, 2, &["text", "kind"]),
        "table" => (1, 1, &["rows", "header"]),
        "bars" => (1, 1, &["data", "highlight"]),
        "steps" => (2, 2, &["items", "at"]),
        "submit" => (2, 2, &["text", "data", "enabled", "done"]),
        "send" => (1, 1, &["data"]),
        "open" => (1, 1, &["url"]),
        "later" => (1, 1, &["days"]),
        "go" => (1, 1, &["page"]),
        "every" => (1, 1, &["seconds"]),
        "row" | "column" | "center" | "right" | "card" => (0, 0, &["gap"]),
        "grid" => (1, 1, &["columns", "gap"]),
        "expander" => (1, 1, &["title", "open"]),
        _ => return None,
    })
}

/// 参数的个数、名字对不对；`names` 是写了名字的那些
pub(crate) fn check_arguments(name: &str, plain: usize, names: &[&str]) -> Result<(), String> {
    let Some((least, most, known)) = signature(name) else {
        return Ok(());
    };
    if plain > most {
        return Err(if known.len() > most {
            let rest = known[most..].join("、");
            format!(
                "{name} 的参数太多了；{rest} 要写上名字，如 {}: …",
                known[most]
            )
        } else {
            format!("{name} 的参数太多了，最多 {most} 个")
        });
    }
    for (at, given) in names.iter().enumerate() {
        let Some(place) = known.iter().position(|k| k == given) else {
            return Err(if known.is_empty() {
                format!("{name} 没有参数")
            } else {
                format!("{name} 没有叫 {given} 的参数，有 {}", known.join("、"))
            });
        };
        if place < plain || names[..at].contains(given) {
            return Err(format!("{name} 的 {given} 写了两次"));
        }
    }
    match known[..least]
        .iter()
        .skip(plain)
        .find(|k| !names.contains(k))
    {
        Some(missing) => Err(format!("{name} 少了参数 {missing}")),
        None => Ok(()),
    }
}

/// 哪一行、出了什么问题
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub line: u32,
    pub message: String,
}

impl Error {
    pub(crate) fn new(line: u32, message: impl Into<String>) -> Error {
        Error {
            line,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "第 {} 行：{}", self.line, self.message)
    }
}

impl std::error::Error for Error {}

/// 公告正文的一段
#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Markdown(String),
    /// 第几段脚本
    Script(usize),
}

/// 把公告正文拆成 Markdown 和脚本：脚本写在 ```` ```letscript ```` 代码块里，可以有好几段，变量和函数共用。
/// 返回各段的顺序和编译好的脚本；行号从正文第一行算起
pub fn split(body: &str) -> Result<(Vec<Segment>, Program), Error> {
    let mut segments = Vec::new();
    let mut sources: Vec<(u32, String)> = Vec::new();
    let mut text = String::new();
    let mut lines = body.lines().enumerate();
    while let Some((at, line)) = lines.next() {
        let trimmed = line.trim_start();
        let ticks = trimmed.chars().take_while(|c| *c == '`').count();
        let script = ticks >= 3 && trimmed[ticks..].trim().eq_ignore_ascii_case("letscript");
        if !script {
            text.push_str(line);
            text.push('\n');
            // 别的代码块原样留着，里面写了 ```letscript 也不当成脚本
            if ticks >= 3 && !trimmed[ticks..].contains('`') {
                for (_, line) in lines.by_ref() {
                    text.push_str(line);
                    text.push('\n');
                    if closes(line, ticks) {
                        break;
                    }
                }
            }
            continue;
        }
        if !text.trim().is_empty() {
            segments.push(Segment::Markdown(std::mem::take(&mut text)));
        }
        text.clear();
        let mut source = String::new();
        let mut closed = false;
        for (_, line) in lines.by_ref() {
            if closes(line, ticks) {
                closed = true;
                break;
            }
            source.push_str(line);
            source.push('\n');
        }
        if !closed {
            return Err(Error::new(at as u32 + 1, "这段脚本没有结尾的 ```"));
        }
        segments.push(Segment::Script(sources.len()));
        sources.push((at as u32 + 2, source));
    }
    if !text.trim().is_empty() {
        segments.push(Segment::Markdown(text));
    }
    Ok((segments, Program::parse(&sources)?))
}

fn closes(line: &str, ticks: usize) -> bool {
    let line = line.trim();
    line.len() >= ticks && line.chars().all(|c| c == '`')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_are_taken_out_of_the_text() {
        let body =
            "# 标题\n\n```letscript\nstate n = 1\n```\n中间\n\n```LetScript\ntext(\"{n}\")\n```\n";
        let (segments, _) = split(body).unwrap();
        assert_eq!(
            segments,
            [
                Segment::Markdown("# 标题\n\n".into()),
                Segment::Script(0),
                Segment::Markdown("中间\n\n".into()),
                Segment::Script(1),
            ]
        );
    }

    #[test]
    fn other_code_blocks_stay_in_the_text() {
        let body = "````\n```letscript\nboom(\n```\n````\n```json\n{}\n```\n";
        let (segments, _) = split(body).unwrap();
        assert_eq!(segments, [Segment::Markdown(body.into())]);
    }

    #[test]
    fn errors_point_at_the_line_in_the_announcement() {
        let error = split("一\n二\n```letscript\nlet a = 1\nlet = 2\n```\n").unwrap_err();
        assert_eq!(error.line, 5);
        assert_eq!(split("```letscript\nlet a = 1").unwrap_err().line, 1);
    }
}
