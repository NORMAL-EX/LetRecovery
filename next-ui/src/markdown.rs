// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 公告正文的 Markdown：解析（[`parse`]）与显示（[`show`]）。
//!
//! 支持常用语法：标题、段落与换行、粗体、斜体、删除线、行内代码、代码块、链接（含自动识别的网址）、图片（显示为
//! 链接）、有序 / 无序 / 任务列表（可嵌套）、引用、提示（`> [!NOTE]` 等）、表格、分隔线、反斜杠转义。不执行 HTML：`<br>` 当作换行，
//! 注释忽略，其余标签按原文显示。
//!
//! 内容来自网络，所以：链接只认 http、https 和 mailto；嵌套层数有上限；解析不会失败，写错的语法按普通文字显示。
use fluent::app::draw;
use fluent::canvas::Canvas;
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::prelude::*;
use fluent::text::Shaped;
use fluent::ui::{lr, paint_focus, Ctx, Host, Input};
use fluent::vis::V;
use std::collections::HashMap;

/// 列表、引用最多嵌套几层；更深的按段落显示
const MAX_DEPTH: usize = 8;
/// 行内格式（粗体里套斜体、链接……）最多嵌套几层
const MAX_INLINE: usize = 16;
/// 链接的地址加标题最长多少个字；更长的按普通文字显示
const MAX_TARGET: usize = 2048;
/// 地址里的括号最多套多少层（CommonMark 允许设上限）
const MAX_PARENS: usize = 32;

// ───────────────────────────── 文档 ─────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    /// [`Document::links`] 里的序号
    pub link: Option<usize>,
}

/// 一段样式相同的文字；`\n` 是强制换行
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// 任务列表：是否完成
    pub checked: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(u8, Vec<Span>),
    Paragraph(Vec<Span>),
    Code(String),
    Quote(Vec<Block>),
    /// `> [!NOTE]`、`[!TIP]`、`[!IMPORTANT]`、`[!WARNING]`、`[!CAUTION]`：显示成信息栏
    Callout(Severity, Vec<Block>),
    List {
        /// 有序列表的起始编号；None = 无序
        start: Option<u64>,
        items: Vec<Item>,
    },
    Rule,
    Table {
        align: Vec<Align>,
        header: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
    pub links: Vec<String>,
}

// ───────────────────────────── 块 ─────────────────────────────

pub fn parse(source: &str) -> Document {
    let lines: Vec<String> = source
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(expand_tabs)
        .collect();
    let mut parser = Parser { links: Vec::new() };
    let blocks = parser.blocks(&lines, 0);
    Document {
        blocks,
        links: parser.links,
    }
}

/// 只要文字：提示条只有一行，不显示格式
pub fn plain(source: &str) -> String {
    fn spans(list: &[Span], out: &mut Vec<String>) {
        let text: String = list.iter().map(|s| s.text.as_str()).collect();
        out.push(text.replace('\n', " "));
    }
    fn walk(blocks: &[Block], out: &mut Vec<String>) {
        for block in blocks {
            match block {
                Block::Heading(_, list) | Block::Paragraph(list) => spans(list, out),
                Block::Code(text) => out.push(text.replace('\n', " ")),
                Block::Quote(inner) | Block::Callout(_, inner) => walk(inner, out),
                Block::List { items, .. } => {
                    for item in items {
                        walk(&item.blocks, out);
                    }
                }
                Block::Rule => {}
                Block::Table { header, rows, .. } => {
                    for cell in header.iter().chain(rows.iter().flatten()) {
                        spans(cell, out);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&parse(source).blocks, &mut out);
    out.retain(|line| !line.trim().is_empty());
    out.join(" ")
}

fn expand_tabs(line: &str) -> String {
    if line.contains('\t') {
        line.replace('\t', "    ")
    } else {
        line.to_owned()
    }
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// 去掉最多 `count` 个前导空格
fn strip_indent(line: &str, count: usize) -> String {
    line[indent_of(line).min(count)..].to_owned()
}

/// 代码块的围栏：(字符, 个数)
fn fence(line: &str) -> Option<(char, usize)> {
    if indent_of(line) > 3 {
        return None;
    }
    let text = line.trim_start();
    let mark = text.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = text.chars().take_while(|c| *c == mark).count();
    // 反引号围栏的说明里不能再有反引号，否则是行内代码
    (count >= 3 && (mark == '~' || !text[count..].contains('`'))).then_some((mark, count))
}

fn heading(line: &str) -> Option<(u8, &str)> {
    if indent_of(line) > 3 {
        return None;
    }
    let text = line.trim();
    let level = text.chars().take_while(|c| *c == '#').count();
    let rest = &text[level..];
    if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let rest = rest.trim();
    // 结尾的 # 只是装饰
    let closed = rest.trim_end_matches('#');
    let rest = if closed.is_empty() || closed.ends_with(' ') {
        closed.trim_end()
    } else {
        rest
    };
    Some((level as u8, rest))
}

fn rule(line: &str) -> bool {
    if indent_of(line) > 3 {
        return false;
    }
    let marks: Vec<char> = line.chars().filter(|c| *c != ' ').collect();
    marks.len() >= 3 && matches!(marks[0], '-' | '*' | '_') && marks.iter().all(|c| *c == marks[0])
}

/// 列表项的标记
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Marker {
    /// 有序列表的编号
    number: Option<u64>,
    /// 标记字符：- + * . )
    kind: char,
    /// 标记前的缩进
    indent: usize,
    /// 正文开始的位置
    content: usize,
}

fn marker(line: &str) -> Option<Marker> {
    let indent = indent_of(line);
    let text = &line[indent..];
    let first = text.chars().next()?;
    let (number, kind, width) = if matches!(first, '-' | '+' | '*') {
        (None, first, 1)
    } else {
        let digits = text.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let kind = text[digits..]
            .chars()
            .next()
            .filter(|c| matches!(c, '.' | ')'))?;
        (text[..digits].parse().ok(), kind, digits + 1)
    };
    let rest = &text[width..];
    if !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let spaces = indent_of(rest);
    // 标记后面空得太多时，多出来的属于正文（缩进代码）
    let gap = if rest.trim().is_empty() || spaces > 4 {
        1
    } else {
        spaces
    };
    Some(Marker {
        number,
        kind,
        indent,
        content: indent + width + gap,
    })
}

fn cells(line: &str) -> Vec<String> {
    let text = line.trim();
    let text = text.strip_prefix('|').unwrap_or(text);
    let mut out = vec![String::new()];
    let mut chars = text.chars().peekable();
    let mut code = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                out.last_mut().expect("cell").push('|');
            }
            '`' => {
                code = !code;
                out.last_mut().expect("cell").push(c);
            }
            '|' if !code => out.push(String::new()),
            _ => out.last_mut().expect("cell").push(c),
        }
    }
    // 行尾的 | 后面没有内容
    if out.len() > 1 && out.last().is_some_and(|cell| cell.trim().is_empty()) {
        out.pop();
    }
    out.iter().map(|cell| cell.trim().to_owned()).collect()
}

/// 表头下面的分隔行：各列的对齐方式
fn delimiter(line: &str) -> Option<Vec<Align>> {
    if !line.contains('-') || !line.contains(['|', ':']) {
        return None;
    }
    cells(line)
        .iter()
        .map(|cell| {
            let inner = cell.trim_start_matches(':').trim_end_matches(':');
            if inner.is_empty() || !inner.chars().all(|c| c == '-') {
                return None;
            }
            Some(match (cell.starts_with(':'), cell.ends_with(':')) {
                (true, true) => Align::Center,
                (false, true) => Align::Right,
                _ => Align::Left,
            })
        })
        .collect()
}

/// 引用的第一行是 `[!NOTE]` 这样的标记
fn callout(line: &str) -> Option<Severity> {
    let name = line.trim().strip_prefix("[!")?.strip_suffix(']')?;
    Some(match name.to_ascii_uppercase().as_str() {
        "NOTE" | "INFO" | "IMPORTANT" => Severity::Info,
        "TIP" | "SUCCESS" => Severity::Success,
        "WARNING" => Severity::Warning,
        "CAUTION" | "ERROR" => Severity::Error,
        _ => return None,
    })
}

struct Parser {
    links: Vec<String>,
}

impl Parser {
    fn blocks(&mut self, lines: &[String], depth: usize) -> Vec<Block> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].as_str();
            if blank(line) {
                i += 1;
            } else if let Some((mark, count)) = fence(line) {
                let indent = indent_of(line);
                let mut code = Vec::new();
                i += 1;
                while i < lines.len() {
                    let closing = lines[i].trim();
                    let closed = indent_of(&lines[i]) <= 3
                        && closing.chars().count() >= count
                        && closing.chars().all(|c| c == mark);
                    i += 1;
                    if closed {
                        break;
                    }
                    code.push(strip_indent(&lines[i - 1], indent));
                }
                out.push(Block::Code(code.join("\n")));
            } else if let Some((level, text)) = heading(line) {
                let spans = self.inline(text);
                out.push(Block::Heading(level, spans));
                i += 1;
            } else if rule(line) {
                out.push(Block::Rule);
                i += 1;
            } else if indent_of(line) >= 4 {
                let mut code = Vec::new();
                while i < lines.len() && (blank(&lines[i]) || indent_of(&lines[i]) >= 4) {
                    code.push(strip_indent(&lines[i], 4));
                    i += 1;
                }
                while code.last().is_some_and(|line| blank(line)) {
                    code.pop();
                }
                out.push(Block::Code(code.join("\n")));
            } else if line.trim_start().starts_with('>') && depth < MAX_DEPTH {
                let mut inner = Vec::new();
                while i < lines.len() && !blank(&lines[i]) {
                    let text = lines[i].trim_start();
                    match text.strip_prefix('>') {
                        Some(rest) => inner.push(rest.strip_prefix(' ').unwrap_or(rest).to_owned()),
                        // 没写 > 的续行仍然属于引用里的段落
                        None if self.starts_block(&lines[i]) => break,
                        None => inner.push(text.to_owned()),
                    }
                    i += 1;
                }
                let callout = inner.first().and_then(|line| callout(line));
                if callout.is_some() {
                    inner.remove(0);
                }
                let blocks = self.blocks(&inner, depth + 1);
                out.push(match callout {
                    Some(level) => Block::Callout(level, blocks),
                    None => Block::Quote(blocks),
                });
            } else if let (Some(first), true) = (marker(line), depth < MAX_DEPTH) {
                let (block, next) = self.list(lines, i, first, depth);
                out.push(block);
                i = next;
            } else if let Some((block, next)) = self.table(lines, i) {
                out.push(block);
                i = next;
            } else {
                let (block, next) = self.paragraph(lines, i);
                out.push(block);
                i = next;
            }
        }
        out
    }

    /// 这一行会打断正在进行的段落
    fn starts_block(&self, line: &str) -> bool {
        fence(line).is_some()
            || heading(line).is_some()
            || rule(line)
            || line.trim_start().starts_with('>')
            // 正文里的“2024. ”不当作列表，只有从 1 开始才打断段落
            || marker(line).is_some_and(|m| m.indent < 4 && m.number.is_none_or(|n| n == 1))
    }

    fn list(
        &mut self,
        lines: &[String],
        from: usize,
        first: Marker,
        depth: usize,
    ) -> (Block, usize) {
        let mut items = Vec::new();
        let mut i = from;
        while i < lines.len() {
            let Some(m) = marker(&lines[i]) else { break };
            let same = m.kind == first.kind && m.number.is_some() == first.number.is_some();
            if !same || m.indent >= first.content || (i > from && rule(&lines[i])) {
                break;
            }
            let line = &lines[i];
            let mut content = vec![line.get(m.content..).unwrap_or("").to_owned()];
            i += 1;
            while i < lines.len() {
                let line = &lines[i];
                if blank(line) {
                    // 空行后面还缩进着的才属于这一项
                    let skip = lines[i..].iter().position(|line| !blank(line));
                    let Some(skip) = skip.filter(|skip| indent_of(&lines[i + skip]) >= m.content)
                    else {
                        break;
                    };
                    content.extend(std::iter::repeat_n(String::new(), skip));
                    i += skip;
                    continue;
                }
                if indent_of(line) >= m.content {
                    content.push(strip_indent(line, m.content));
                } else if marker(line).is_some()
                    || self.starts_block(line)
                    || content.last().is_some_and(|line| blank(line))
                {
                    break;
                } else {
                    content.push(line.trim_start().to_owned());
                }
                i += 1;
            }
            let mut checked = None;
            for (mark, state) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
                if let Some(rest) = content[0].strip_prefix(mark) {
                    if rest.starts_with(' ') || rest.is_empty() {
                        checked = Some(state);
                        content[0] = rest.trim_start().to_owned();
                        break;
                    }
                }
            }
            let blocks = self.blocks(&content, depth + 1);
            items.push(Item { checked, blocks });
            // 两项之间可以有空行
            let mut next = i;
            while next < lines.len() && blank(&lines[next]) {
                next += 1;
            }
            if next < lines.len()
                && marker(&lines[next]).is_some_and(|m| {
                    m.kind == first.kind && m.indent < first.content && !rule(&lines[next])
                })
            {
                i = next;
            } else {
                break;
            }
        }
        (
            Block::List {
                start: first.number,
                items,
            },
            i,
        )
    }

    fn table(&mut self, lines: &[String], from: usize) -> Option<(Block, usize)> {
        let header = cells(&lines[from]);
        let align = delimiter(lines.get(from + 1)?)?;
        if !lines[from].contains('|') || header.len() != align.len() {
            return None;
        }
        let mut rows = Vec::new();
        let mut i = from + 2;
        while i < lines.len() && !blank(&lines[i]) && lines[i].contains('|') {
            let mut row = cells(&lines[i]);
            row.resize(align.len(), String::new());
            rows.push(row.iter().map(|cell| self.inline(cell)).collect());
            i += 1;
        }
        let header = header.iter().map(|cell| self.inline(cell)).collect();
        Some((
            Block::Table {
                align,
                header,
                rows,
            },
            i,
        ))
    }

    fn paragraph(&mut self, lines: &[String], from: usize) -> (Block, usize) {
        let mut text = String::new();
        let mut i = from;
        while i < lines.len() && !blank(&lines[i]) {
            let line = &lines[i];
            if i > from {
                // 下一行全是 = 或 -：上面的文字是标题
                let mark = line.trim();
                let level = match mark.chars().next() {
                    Some('=') if mark.chars().all(|c| c == '=') => 1,
                    Some('-') if mark.chars().all(|c| c == '-') => 2,
                    _ => 0,
                };
                if level > 0 && indent_of(line) <= 3 {
                    let spans = self.inline(text.trim());
                    return (Block::Heading(level, spans), i + 1);
                }
                if self.starts_block(line) {
                    break;
                }
            }
            let hard = line.ends_with("  ") || line.ends_with('\\');
            let body = line.trim();
            let body = if hard {
                body.trim_end_matches('\\').trim_end()
            } else {
                body
            };
            join_line(&mut text, body);
            if hard {
                text.push('\n');
            }
            i += 1;
        }
        (Block::Paragraph(self.inline(text.trim_end())), i)
    }

    // ───────────────────────────── 行内 ─────────────────────────────

    fn inline(&mut self, text: &str) -> Vec<Span> {
        let chars: Vec<char> = text.chars().collect();
        let mut out = Vec::new();
        self.spans(&chars, Style::default(), &mut out, 0);
        out
    }

    fn spans(&mut self, text: &[char], style: Style, out: &mut Vec<Span>, depth: usize) {
        let mut scan = Scan::new(text);
        let mut i = 0;
        while i < text.len() {
            let c = text[i];
            let next = text.get(i + 1).copied();
            match c {
                '\\' if next.is_some_and(|n| n.is_ascii_punctuation()) => {
                    push(out, &text[i + 1..i + 2], style);
                    i += 2;
                    continue;
                }
                '`' => {
                    let run = run_length(text, i);
                    if let Some(end) = scan.code_end(i + run, run) {
                        let mut inner: Vec<char> = text[i + run..end]
                            .iter()
                            .map(|c| if *c == '\n' { ' ' } else { *c })
                            .collect();
                        // `` `a` ``：两端各去掉一个空格
                        if inner.len() > 2
                            && inner[0] == ' '
                            && inner[inner.len() - 1] == ' '
                            && inner.iter().any(|c| *c != ' ')
                        {
                            inner = inner[1..inner.len() - 1].to_vec();
                        }
                        push(
                            out,
                            &inner,
                            Style {
                                code: true,
                                ..style
                            },
                        );
                        i = end + run;
                    } else {
                        push(out, &text[i..i + run], style);
                        i += run;
                    }
                    continue;
                }
                '!' if next == Some('[') && depth < MAX_INLINE => {
                    if let Some((label, url, end)) = link_at(&mut scan, i + 1) {
                        let alt: Vec<char> = if label.is_empty() {
                            url.chars().collect()
                        } else {
                            label.to_vec()
                        };
                        let style = self.linked(style, &url);
                        self.spans(&alt, style, out, depth + 1);
                        i = end;
                        continue;
                    }
                }
                '[' if style.link.is_none() && depth < MAX_INLINE => {
                    if let Some((label, url, end)) = link_at(&mut scan, i) {
                        let label = label.to_vec();
                        let style = self.linked(style, &url);
                        self.spans(&label, style, out, depth + 1);
                        i = end;
                        continue;
                    }
                }
                '<' => {
                    if let Some((kind, end)) = angle(&scan, i) {
                        match kind {
                            Angle::Break => push(out, &['\n'], style),
                            Angle::Comment => {}
                            Angle::Link(url) => {
                                let label: Vec<char> =
                                    url.trim_start_matches("mailto:").chars().collect();
                                let style = self.linked(style, &url);
                                push(out, &label, style);
                            }
                        }
                        i = end;
                        continue;
                    }
                }
                'h' if style.link.is_none() && !prev_alphanumeric(text, i) => {
                    if let Some(end) = bare_url(text, i) {
                        let url: String = text[i..end].iter().collect();
                        let style = self.linked(style, &url);
                        push(out, &text[i..end], style);
                        i = end;
                        continue;
                    }
                }
                '*' | '_' | '~' if depth < MAX_INLINE => {
                    let run = run_length(text, i);
                    if let Some((end, inner)) = emphasis(&mut scan, i, run, style) {
                        self.spans(&text[i + run..end], inner, out, depth + 1);
                        i = end + run;
                    } else {
                        push(out, &text[i..i + run], style);
                        i += run;
                    }
                    continue;
                }
                '&' => {
                    if let Some((c, end)) = entity(text, i) {
                        push(out, &[c], style);
                        i = end;
                        continue;
                    }
                }
                _ => {}
            }
            push(out, &text[i..i + 1], style);
            i += 1;
        }
    }

    /// 记下链接；不认识的协议只显示文字
    fn linked(&mut self, style: Style, url: &str) -> Style {
        if !allowed(url) {
            return style;
        }
        let index = match self.links.iter().position(|known| known == url) {
            Some(index) => index,
            None => {
                self.links.push(url.to_owned());
                self.links.len() - 1
            }
        };
        Style {
            link: Some(index),
            ..style
        }
    }
}

/// 可以打开的链接
pub fn allowed(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| lower.len() > scheme.len() && lower.starts_with(scheme))
        && !lower.contains(|c: char| c.is_whitespace() || c.is_control())
}

/// 换行只是为了源文件好读：中文之间直接接上，西文之间补一个空格
fn join_line(text: &mut String, line: &str) {
    let glue = match (text.chars().last(), line.chars().next()) {
        (None, _) | (_, None) | (Some('\n'), _) => false,
        (Some(a), Some(b)) => !(ideographic(a) || ideographic(b)),
    };
    if glue {
        text.push(' ');
    }
    text.push_str(line);
}

fn push(out: &mut Vec<Span>, text: &[char], style: Style) {
    match out.last_mut() {
        Some(last) if last.style == style => last.text.extend(text),
        _ if text.is_empty() => {}
        _ => out.push(Span {
            text: text.iter().collect(),
            style,
        }),
    }
}

fn run_length(text: &[char], at: usize) -> usize {
    text[at..].iter().take_while(|c| **c == text[at]).count()
}

fn prev_alphanumeric(text: &[char], at: usize) -> bool {
    at > 0 && text[at - 1].is_ascii_alphanumeric()
}

/// 一段行内文字里查过的位置。没有它，每个 `[`、`*` 都要重新扫到结尾；公告正文最长两万字，写坏了会让界面停住好几秒
struct Scan<'a> {
    text: &'a [char],
    /// 反引号：连续个数 → 每一段的起点，从前到后
    ticks: HashMap<usize, Vec<usize>>,
    /// `[` 的位置 → 与它配对的 `]`
    brackets: HashMap<usize, Option<usize>>,
    /// (标记, 连续个数) → 从这里往后已经找不到结束标记
    unclosed: HashMap<(char, usize), usize>,
    /// 最后一个 `-->` 的位置
    last_comment_end: Option<usize>,
}

impl<'a> Scan<'a> {
    fn new(text: &'a [char]) -> Scan<'a> {
        let mut ticks: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut last_comment_end = None;
        let mut i = 0;
        while i < text.len() {
            if text[i] == '`' {
                let run = run_length(text, i);
                ticks.entry(run).or_default().push(i);
                i += run;
                continue;
            }
            if text[i..].starts_with(&['-', '-', '>']) {
                last_comment_end = Some(i);
            }
            i += 1;
        }
        Scan {
            text,
            ticks,
            brackets: HashMap::new(),
            unclosed: HashMap::new(),
            last_comment_end,
        }
    }

    /// 行内代码的结尾：`from` 之后第一段同样个数的反引号
    fn code_end(&self, from: usize, run: usize) -> Option<usize> {
        let starts = self.ticks.get(&run)?;
        let next = starts.partition_point(|start| *start < from);
        starts.get(next).copied()
    }

    /// 从 `from` 起跳过一个转义或一段行内代码；都不是时返回 None
    fn skip_literal(&self, from: usize) -> Option<usize> {
        match self.text[from] {
            '\\' => Some(from + 2),
            '`' => {
                let run = run_length(self.text, from);
                let end = self.code_end(from + run, run);
                Some(end.map_or(from + run, |end| end + run))
            }
            _ => None,
        }
    }

    /// 与 `at` 处的 `[` 配对的 `]`。扫一遍到结尾，路上的都记下来，后面的 `[` 不用再扫
    fn closing(&mut self, at: usize) -> Option<usize> {
        if let Some(known) = self.brackets.get(&at) {
            return *known;
        }
        let mut open: Vec<usize> = Vec::new();
        let mut i = at;
        while i < self.text.len() {
            if let Some(next) = self.skip_literal(i) {
                i = next;
                continue;
            }
            match self.text[i] {
                '[' => {
                    self.brackets.insert(i, None);
                    open.push(i);
                }
                ']' => {
                    if let Some(start) = open.pop() {
                        self.brackets.insert(start, Some(i));
                    }
                }
                _ => {}
            }
            i += 1;
        }
        self.brackets.get(&at).copied().flatten()
    }
}

/// `[文字](地址 "标题")`：返回 (文字, 地址, 结束位置)
fn link_at<'a>(scan: &mut Scan<'a>, at: usize) -> Option<(&'a [char], String, usize)> {
    let whole = scan.text;
    let close = scan.closing(at)?;
    // 地址和标题只在后面一小段里找：没有右括号时不用每次都扫到结尾
    let text = &whole[..whole.len().min(close + MAX_TARGET)];
    if text.get(close + 1) != Some(&'(') {
        return None;
    }
    let mut i = close + 2;
    while text.get(i) == Some(&' ') {
        i += 1;
    }
    let mut url = String::new();
    if text.get(i) == Some(&'<') {
        i += 1;
        loop {
            match *text.get(i)? {
                '>' => break,
                // 尖括号里不能再有 <，也不能换行
                '<' | '\n' => return None,
                c => url.push(c),
            }
            i += 1;
        }
        i += 1;
    } else {
        let mut nested = 0;
        loop {
            match *text.get(i)? {
                '(' if nested == MAX_PARENS => return None,
                '(' => nested += 1,
                ')' if nested == 0 => break,
                ')' => nested -= 1,
                ' ' | '\n' => break,
                _ => {}
            }
            url.push(text[i]);
            i += 1;
        }
    }
    // 标题不显示，跳到右括号
    let mut quote = None;
    loop {
        let c = *text.get(i)?;
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'') => quote = Some(c),
            None if c == ')' => break,
            // 地址后面只能有标题：又开始一个链接，说明这个没写完
            None if c == '[' => return None,
            None => {}
        }
        i += 1;
    }
    Some((&text[at + 1..close], url, i + 1))
}

enum Angle {
    Break,
    Comment,
    Link(String),
}

/// `<br>`、`<!-- -->`、`<https://…>`；其他标签返回 None，按原文显示
fn angle(scan: &Scan<'_>, at: usize) -> Option<(Angle, usize)> {
    let text = scan.text;
    let rest: String = text[at..].iter().take(4).collect();
    if rest == "<!--" {
        // 后面已经没有 --> 了：不用找
        scan.last_comment_end.filter(|last| *last >= at + 4)?;
        let end = (at + 4..text.len()).find(|i| text[*i..].starts_with(&['-', '-', '>']))?;
        return Some((Angle::Comment, end + 3));
    }
    // 网址、邮箱和 <br> 里都不会再有 <：遇到就停
    let end = (at + 1..text.len()).find(|i| matches!(text[*i], '<' | '>'))?;
    if text[end] == '<' {
        return None;
    }
    let inner: String = text[at + 1..end].iter().collect();
    let name = inner
        .trim()
        .trim_end_matches('/')
        .trim()
        .to_ascii_lowercase();
    if name == "br" {
        return Some((Angle::Break, end + 1));
    }
    if allowed(&inner) {
        return Some((Angle::Link(inner), end + 1));
    }
    let mail = inner.contains('@')
        && !inner.contains([' ', '<', ':', '/'])
        && !inner.starts_with('@')
        && !inner.ends_with('@');
    mail.then(|| (Angle::Link(format!("mailto:{inner}")), end + 1))
}

/// 直接写在正文里的网址：到空白、中文或引号为止，末尾的标点不算
fn bare_url(text: &[char], at: usize) -> Option<usize> {
    let start: String = text[at..]
        .iter()
        .take(8)
        .collect::<String>()
        .to_ascii_lowercase();
    let scheme = if start.starts_with("https://") {
        8
    } else if start.starts_with("http://") {
        7
    } else {
        return None;
    };
    let mut end = at + scheme;
    while end < text.len()
        && !text[end].is_whitespace()
        && !matches!(text[end], '<' | '>' | '"' | '`' | '|' | '*')
        && text[end].is_ascii()
    {
        end += 1;
    }
    while end > at + scheme {
        let last = text[end - 1];
        // 括号成对时右括号属于网址
        let unbalanced = last == ')'
            && text[at..end].iter().filter(|c| **c == ')').count()
                > text[at..end].iter().filter(|c| **c == '(').count();
        if matches!(last, '.' | ',' | ';' | ':' | '!' | '?' | '\'' | ']') || unbalanced {
            end -= 1;
        } else {
            break;
        }
    }
    (end > at + scheme).then_some(end)
}

/// `*`、`_`、`~~` 包起来的一段：返回 (结束标记的位置, 里面的样式)
fn emphasis(scan: &mut Scan<'_>, at: usize, run: usize, style: Style) -> Option<(usize, Style)> {
    let text = scan.text;
    let mark = text[at];
    let inner = match (mark, run) {
        ('~', 2) => Style {
            strike: true,
            ..style
        },
        ('~', _) => return None,
        (_, 1) => Style {
            italic: true,
            ..style
        },
        (_, 2) => Style {
            bold: true,
            ..style
        },
        (_, 3) => Style {
            bold: true,
            italic: true,
            ..style
        },
        _ => return None,
    };
    // 开始标记后面要紧跟文字；snake_case 里的下划线不是标记
    let after = text.get(at + run)?;
    if after.is_whitespace() || (mark == '_' && prev_alphanumeric(text, at)) {
        return None;
    }
    // 从更前面找过，一直到结尾都没有：不用再找
    if scan
        .unclosed
        .get(&(mark, run))
        .is_some_and(|from| at >= *from)
    {
        return None;
    }
    let mut i = at + run;
    while i < text.len() {
        if let Some(next) = scan.skip_literal(i) {
            i = next;
            continue;
        }
        if text[i] == mark {
            let count = run_length(text, i);
            let word_goes_on = mark == '_'
                && text
                    .get(i + count)
                    .is_some_and(|c| c.is_ascii_alphanumeric());
            if count == run && !text[i - 1].is_whitespace() && !word_goes_on {
                return Some((i, inner));
            }
            i += count;
        } else {
            i += 1;
        }
    }
    scan.unclosed.insert((mark, run), at);
    None
}

fn entity(text: &[char], at: usize) -> Option<(char, usize)> {
    let rest: String = text[at..].iter().take(8).collect();
    [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&#39;", '\''),
        ("&nbsp;", '\u{A0}'),
    ]
    .iter()
    .find(|(name, _)| rest.starts_with(name))
    .map(|(name, c)| (*c, at + name.len()))
}

// ───────────────────────────── 排版 ─────────────────────────────

/// 中日韩文字与全角标点：前后都可以换行
fn ideographic(c: char) -> bool {
    matches!(c as u32,
        0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}
/// 可以换行、行首行尾不显示的空白；不换行空格（代码块的缩进、`&nbsp;`）要原样留着
fn gap(c: char) -> bool {
    c.is_whitespace() && c != '\u{A0}'
}
/// 不放在行首的标点
fn no_break_before(c: char) -> bool {
    "，。、；：？！）」』】》〉…—～·,.;:?!)]}%".contains(c)
}
/// 不放在行尾的标点
fn no_break_after(c: char) -> bool {
    "（「『【《〈([{".contains(c)
}
fn can_break(before: char, after: char) -> bool {
    (ideographic(before) || ideographic(after))
        && !no_break_before(after)
        && !no_break_after(before)
}

/// 颜色在绘制时按主题取
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Text,
    Secondary,
    Link,
    CodeFill,
    Head,
    Line,
    Bar,
}

impl Tone {
    fn color(self, cx: &Ctx) -> u32 {
        match self {
            Tone::Text => draw::col(cx, "TextFillColorPrimaryBrush", 0xE4000000),
            Tone::Secondary => draw::col(cx, "TextFillColorSecondaryBrush", 0x9E000000),
            Tone::Link => draw::col(cx, "AccentTextFillColorPrimaryBrush", 0xFF003E92),
            Tone::CodeFill => draw::col(cx, "SubtleFillColorSecondaryBrush", 0x09000000),
            Tone::Head => draw::col(cx, "LayerFillColorDefaultBrush", 0x80FFFFFF),
            Tone::Line => draw::col(cx, "DividerStrokeColorDefaultBrush", 0x0F000000),
            Tone::Bar => draw::col(cx, "ControlStrongStrokeColorDefaultBrush", 0x72000000),
        }
    }
}

enum Op {
    Text {
        x: f32,
        baseline: f32,
        shaped: Shaped,
        tone: Tone,
        italic: bool,
        strike: bool,
        link: Option<usize>,
    },
    Fill {
        rect: Rect,
        radius: f32,
        tone: Tone,
    },
    /// 任务列表的方框，和 CheckBox 一样
    Check {
        x: f32,
        y: f32,
        done: bool,
    },
    /// 信息栏的底、边和图标
    Notice {
        rect: Rect,
        level: Severity,
    },
    /// 卡片：表格和代码块的底和边
    Card {
        rect: Rect,
    },
}

#[derive(Default)]
struct Layout {
    ops: Vec<Op>,
    height: f32,
    /// 链接在画面上的位置（一个链接换行后有几段）
    links: Vec<(Rect, usize)>,
}

/// 文字的字号与颜色
#[derive(Clone, Copy)]
struct Face {
    size: f32,
    weight: u16,
    tone: Tone,
}

const BODY: Face = Face {
    size: 14.0,
    weight: 400,
    tone: Tone::Text,
};
/// 行与行之间多留一点，长段落好读
const LEADING: f32 = 3.0;
const BLOCK_GAP: f32 = 10.0;
const CODE_PAD: f32 = 4.0;
/// CheckBoxSize
const CHECK: f32 = 20.0;

/// 不能再拆开的一小段
struct Piece {
    text: String,
    style: Style,
    shaped: Shaped,
    /// 行内代码两端的留白
    lead: f32,
    trail: f32,
    space: bool,
    newline: bool,
    /// 前面可以换行
    breakable: bool,
}

impl Piece {
    fn width(&self) -> f32 {
        self.lead + self.shaped.width + self.trail
    }
}

struct Typesetter<'c, 'r> {
    cx: &'c Ctx<'r>,
    out: Layout,
}

impl Typesetter<'_, '_> {
    fn face_of(&self, face: Face, style: Style) -> (f32, u16) {
        (
            if style.code {
                face.size - 1.0
            } else {
                face.size
            },
            if style.bold {
                face.weight.max(600)
            } else {
                face.weight
            },
        )
    }

    fn piece(&self, text: String, style: Style, face: Face, breakable: bool) -> Piece {
        let (size, weight) = self.face_of(face, style);
        let space = !style.code && !text.is_empty() && text.chars().all(gap);
        Piece {
            shaped: self.cx.fonts.shape(&text, size, weight),
            text,
            style,
            lead: 0.0,
            trail: 0.0,
            space,
            newline: false,
            breakable,
        }
    }

    /// 拆成可以换行的小段
    fn pieces(&self, spans: &[Span], face: Face) -> Vec<Piece> {
        let mut out: Vec<Piece> = Vec::new();
        let mut before: Option<char> = None;
        for span in spans {
            let first = out.len();
            let mut current = String::new();
            let mut breakable = false;
            for c in span.text.chars() {
                if c == '\n' {
                    if !current.is_empty() {
                        let text = std::mem::take(&mut current);
                        out.push(self.piece(text, span.style, face, breakable));
                    }
                    let mut end = self.piece(String::new(), span.style, face, true);
                    end.newline = true;
                    out.push(end);
                    before = None;
                    breakable = false;
                    continue;
                }
                let split = before.is_some_and(|b| gap(c) != gap(b) || can_break(b, c));
                if split {
                    if !current.is_empty() {
                        let text = std::mem::take(&mut current);
                        out.push(self.piece(text, span.style, face, breakable));
                    }
                    breakable = true;
                } else if current.is_empty() {
                    breakable = false;
                }
                current.push(c);
                before = Some(c);
            }
            if !current.is_empty() {
                out.push(self.piece(current, span.style, face, breakable));
            }
            if span.style.code && out.len() > first {
                out[first].lead = CODE_PAD;
                if let Some(last) = out.last_mut() {
                    last.trail = CODE_PAD;
                }
            }
        }
        out
    }

    /// 排一段文字，返回占用的高度
    fn flow(&mut self, spans: &[Span], area: (f32, f32, f32), face: Face, align: Align) -> f32 {
        let (x, y, width) = area;
        let width = width.max(1.0);
        let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
        let mut used = 0.0;
        let mut pending = self.pieces(spans, face).into_iter().peekable();
        while let Some(piece) = pending.next() {
            if piece.newline {
                lines.push(Vec::new());
                used = 0.0;
                continue;
            }
            // 中间没有换行机会的几段算一个整体
            let mut group = vec![piece];
            while let Some(next) = pending.next_if(|p| !p.breakable && !p.newline) {
                group.push(next);
            }
            let total: f32 = group.iter().map(Piece::width).sum();
            let space = group.iter().all(|p| p.space);
            if used + total > width + 0.01 && !space && used > 0.0 {
                lines.push(Vec::new());
                used = 0.0;
            }
            if space && used == 0.0 {
                // 行首的空格不显示
                continue;
            }
            if total <= width + 0.01 || space {
                used += total;
                lines.last_mut().expect("line").extend(group);
                continue;
            }
            // 比一整行还长（长网址）：按字符拆开
            for piece in group {
                for c in piece.text.chars() {
                    let mut one = self.piece(c.to_string(), piece.style, face, false);
                    one.space = false;
                    if used + one.width() > width + 0.01 && used > 0.0 {
                        lines.push(Vec::new());
                        used = 0.0;
                    }
                    used += one.width();
                    lines.last_mut().expect("line").push(one);
                }
            }
        }
        let (ascent, descent, natural) = self.cx.fonts.line(face.size, face.weight);
        let height = natural.ceil() + LEADING;
        let bottom = height * lines.len() as f32;
        for (index, mut line) in lines.into_iter().enumerate() {
            while line.last().is_some_and(|p| p.space) {
                line.pop();
            }
            let total: f32 = line.iter().map(Piece::width).sum();
            let top = y + height * index as f32;
            let baseline = top + (height - ascent - descent) * 0.5 + ascent;
            let mut left = x + match align {
                Align::Left => 0.0,
                Align::Center => ((width - total) * 0.5).max(0.0),
                Align::Right => (width - total).max(0.0),
            };
            for piece in line {
                let w = piece.width();
                if piece.style.code {
                    self.out.ops.push(Op::Fill {
                        rect: Rect::new(left, top + 1.0, w, height - 2.0),
                        radius: if piece.lead > 0.0 && piece.trail > 0.0 {
                            4.0
                        } else {
                            0.0
                        },
                        tone: Tone::CodeFill,
                    });
                }
                if let Some(link) = piece.style.link {
                    self.out.links.push((Rect::new(left, top, w, height), link));
                }
                self.out.ops.push(Op::Text {
                    x: left + piece.lead,
                    baseline,
                    shaped: piece.shaped,
                    tone: if piece.style.link.is_some() {
                        Tone::Link
                    } else {
                        face.tone
                    },
                    italic: piece.style.italic,
                    strike: piece.style.strike,
                    link: piece.style.link,
                });
                left += w;
            }
        }
        bottom
    }

    /// 排一组块，返回下一个可用的 y
    fn blocks(
        &mut self,
        blocks: &[Block],
        x: f32,
        mut y: f32,
        width: f32,
        level: usize,
        tone: Tone,
    ) -> f32 {
        for (index, block) in blocks.iter().enumerate() {
            if index > 0 {
                y += match block {
                    Block::Heading(..) => BLOCK_GAP + 6.0,
                    // 列表项里的子列表挨得近一些
                    Block::List { .. } if level > 0 => 4.0,
                    _ => BLOCK_GAP,
                };
            }
            y = self.block(block, x, y, width, level, tone);
        }
        y
    }

    fn block(
        &mut self,
        block: &Block,
        x: f32,
        y: f32,
        width: f32,
        level: usize,
        tone: Tone,
    ) -> f32 {
        let body = Face { tone, ..BODY };
        match block {
            Block::Heading(size, spans) => {
                let face = Face {
                    size: match size {
                        1 => 20.0,
                        2 => 18.0,
                        3 => 16.0,
                        _ => 14.0,
                    },
                    weight: 600,
                    tone,
                };
                y + self.flow(spans, (x, y, width), face, Align::Left)
            }
            Block::Paragraph(spans) => y + self.flow(spans, (x, y, width), body, Align::Left),
            Block::Code(text) => {
                let fill = self.out.ops.len();
                let mut bottom = y + 8.0;
                for line in text.split('\n') {
                    let span = Span {
                        // 空格不能被当成换行机会丢掉
                        text: line.replace(' ', "\u{A0}"),
                        style: Style::default(),
                    };
                    let face = Face { size: 13.0, ..body };
                    bottom +=
                        self.flow(&[span], (x + 12.0, bottom, width - 24.0), face, Align::Left);
                }
                bottom += 8.0;
                let rect = Rect::new(x, y, width, bottom - y);
                self.out.ops.insert(fill, Op::Card { rect });
                bottom
            }
            Block::Callout(level, inner) => {
                // 尺寸照 InfoBar：图标列 48、右边 16、上下 13
                let back = self.out.ops.len();
                let area = (x + 44.0, y + 13.0, width - 44.0 - 16.0);
                let bottom = self.blocks(inner, area.0, area.1, area.2, 0, Tone::Text);
                let bottom = (bottom + 13.0).max(y + 48.0);
                let rect = Rect::new(x, y, width, bottom - y);
                self.out.ops.insert(
                    back,
                    Op::Notice {
                        rect,
                        level: *level,
                    },
                );
                bottom
            }
            Block::Quote(inner) => {
                let bottom = self.blocks(inner, x + 14.0, y, width - 14.0, level, Tone::Secondary);
                self.out.ops.push(Op::Fill {
                    rect: Rect::new(x, y, 3.0, (bottom - y).max(1.0)),
                    radius: 1.5,
                    tone: Tone::Bar,
                });
                bottom
            }
            Block::List { start, items } => self.list(*start, items, x, y, width, level, tone),
            Block::Rule => {
                self.out.ops.push(Op::Fill {
                    rect: Rect::new(x, y + 4.0, width, 1.0),
                    radius: 0.0,
                    tone: Tone::Line,
                });
                y + 9.0
            }
            Block::Table {
                align,
                header,
                rows,
            } => self.table(align, header, rows, (x, y, width), body),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn list(
        &mut self,
        start: Option<u64>,
        items: &[Item],
        x: f32,
        mut y: f32,
        width: f32,
        level: usize,
        tone: Tone,
    ) -> f32 {
        let face = Face { tone, ..BODY };
        let last = start.unwrap_or(0) + items.len() as u64;
        let indent = match start {
            Some(_) => (self
                .cx
                .fonts
                .shape(&format!("{last}."), face.size, 400)
                .width
                + 8.0)
                .max(24.0),
            // 方框 20，和文字之间 8（CheckBox 的内边距）
            None if items.iter().any(|item| item.checked.is_some()) => CHECK + 8.0,
            None => 22.0,
        };
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                y += if item.checked.is_some() { 8.0 } else { 4.0 };
            }
            let label = match (item.checked, start) {
                (Some(_), _) => String::new(),
                (None, Some(start)) => format!("{}.", start + index as u64),
                (None, None) => ["•", "◦", "▪"][level.min(2)].to_owned(),
            };
            let row = self.cx.fonts.line(face.size, face.weight).2.ceil() + LEADING;
            if let Some(done) = item.checked {
                self.out.ops.push(Op::Check {
                    x,
                    y: y + (row - CHECK) * 0.5,
                    done,
                });
            } else {
                let span = Span {
                    text: label,
                    style: Style::default(),
                };
                let area = if start.is_some() {
                    (x, y, indent - 8.0)
                } else {
                    (x, y, indent - 10.0)
                };
                self.flow(&[span], area, face, Align::Right);
            }
            let bottom = self.blocks(&item.blocks, x + indent, y, width - indent, level + 1, tone);
            y = bottom.max(y + row);
        }
        y
    }

    fn table(
        &mut self,
        align: &[Align],
        header: &[Vec<Span>],
        rows: &[Vec<Vec<Span>>],
        area: (f32, f32, f32),
        face: Face,
    ) -> f32 {
        const PAD_X: f32 = 12.0;
        const PAD_Y: f32 = 8.0;
        let (x, y, width) = area;
        let columns = align.len().max(1);
        let bold = Face {
            weight: 600,
            ..face
        };
        // 各列的理想宽度；放不下时按比例收窄
        let mut wanted = vec![0.0_f32; columns];
        for (index, cell) in header.iter().enumerate() {
            wanted[index] = self.natural(cell, bold);
        }
        for row in rows {
            for (index, cell) in row.iter().enumerate().take(columns) {
                wanted[index] = wanted[index].max(self.natural(cell, face));
            }
        }
        for w in &mut wanted {
            *w += PAD_X * 2.0 + 1.0;
        }
        let total: f32 = wanted.iter().sum();
        if total > width {
            let equal = width / columns as f32;
            // 本来就窄的列保持原样，超出的由宽的列分担
            let narrow: f32 = wanted.iter().filter(|w| **w <= equal).sum();
            let wide: f32 = total - narrow;
            for w in &mut wanted {
                if *w > equal {
                    *w *= (width - narrow) / wide;
                }
            }
        }
        // 和表格控件一样铺满宽度，多出来的地方按比例分给各列
        let total: f32 = wanted.iter().sum();
        for w in &mut wanted {
            *w *= width / total.max(1.0);
        }
        let last = rows.len();
        let back = self.out.ops.len();
        let mut top = y;
        for (number, row) in std::iter::once(header)
            .chain(rows.iter().map(Vec::as_slice))
            .enumerate()
        {
            let face = if number == 0 { bold } else { face };
            let mut left = x;
            let mut height = 0.0_f32;
            for (index, cell) in row.iter().enumerate().take(columns) {
                let inner = (left + PAD_X, top + PAD_Y, wanted[index] - PAD_X * 2.0);
                height = height.max(self.flow(cell, inner, face, align[index]));
                left += wanted[index];
            }
            top += height + PAD_Y * 2.0;
            if number == 0 {
                self.out.ops.insert(
                    back,
                    Op::Fill {
                        rect: Rect::new(x + 1.0, y + 1.0, width - 2.0, top - y - 1.0),
                        radius: 0.0,
                        tone: Tone::Head,
                    },
                );
            }
            if number < last {
                self.out.ops.push(Op::Fill {
                    rect: Rect::new(x + 1.0, top, width - 2.0, 1.0),
                    radius: 0.0,
                    tone: Tone::Line,
                });
                top += 1.0;
            }
        }
        let rect = Rect::new(x, y, width, top - y);
        self.out.ops.insert(back, Op::Card { rect });
        top
    }

    /// 不换行时的宽度
    fn natural(&self, spans: &[Span], face: Face) -> f32 {
        let mut widest = 0.0_f32;
        let mut line = 0.0;
        for piece in self.pieces(spans, face) {
            if piece.newline {
                line = 0.0;
            } else {
                line += piece.width();
            }
            widest = widest.max(line);
        }
        widest
    }
}

// ───────────────────────────── 控件 ─────────────────────────────

/// 只读的 Markdown 内容；链接可以点，也可以用 Tab 选中后按 Enter
#[derive(Default)]
pub struct MarkdownView {
    source: String,
    document: Document,
    /// (宽度, 缩放, 排版结果)
    layout: Option<(f32, f32, Layout)>,
    rect: Rect,
    over: Option<usize>,
    pressed: Option<usize>,
    focused: bool,
    kbd: bool,
    current: usize,
    picked: Option<String>,
}

impl MarkdownView {
    pub fn new() -> MarkdownView {
        MarkdownView::default()
    }

    pub fn set(&mut self, source: &str) {
        if self.source != source {
            self.source = source.to_owned();
            self.document = parse(source);
            self.layout = None;
            self.over = None;
            self.pressed = None;
            self.current = 0;
        }
    }

    /// 用户点开的链接（取一次）
    pub fn take_link(&mut self) -> Option<String> {
        self.picked.take()
    }

    fn prepare(&mut self, cx: &Ctx, width: f32) -> &Layout {
        let fresh = self
            .layout
            .as_ref()
            .is_some_and(|(w, s, _)| (*w - width).abs() < 0.5 && *s == cx.scale);
        if !fresh {
            let mut setter = Typesetter {
                cx,
                out: Layout::default(),
            };
            let bottom = setter.blocks(&self.document.blocks, 0.0, 0.0, width, 0, Tone::Text);
            setter.out.height = bottom;
            self.layout = Some((width, cx.scale, setter.out));
        }
        &self.layout.as_ref().expect("layout").2
    }

    fn link_at(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = (x - self.rect.x, y - self.rect.y);
        let (_, _, layout) = self.layout.as_ref()?;
        layout
            .links
            .iter()
            .find(|(rect, _)| rect.contains(x, y))
            .map(|(_, link)| *link)
    }

    fn open(&mut self, link: usize) -> bool {
        self.picked = self.document.links.get(link).cloned();
        self.picked.is_some()
    }
}

impl Control for MarkdownView {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.measure_w(cx, 480.0)
    }
    fn measure_w(&mut self, cx: &Ctx, avail_w: f32) -> (f32, f32) {
        let height = self.prepare(cx, avail_w.max(1.0)).height;
        (avail_w, height.ceil())
    }
    fn wraps(&self) -> bool {
        true
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let width = self.rect.w.max(1.0);
        self.prepare(cx, width);
        let origin = self.rect;
        let s = cx.scale;
        let hair = draw::hair(s);
        let Some((_, _, layout)) = &self.layout else {
            return;
        };
        for op in &layout.ops {
            match op {
                Op::Fill { rect, radius, tone } => {
                    let rect = Rect::new(origin.x + rect.x, origin.y + rect.y, rect.w, rect.h);
                    let rect = draw::snap(rect, s);
                    if *radius > 0.0 {
                        draw::fill_rrect(cv, rect, *radius, tone.color(cx));
                    } else {
                        draw::fill_rect(cv, rect, tone.color(cx));
                    }
                }
                Op::Check { x, y, done } => {
                    let rect = Rect::new(origin.x + x, origin.y + y, CHECK, CHECK);
                    let rect = draw::snap(rect, s);
                    if *done {
                        let fill = draw::col(cx, "AccentFillColorDefaultBrush", 0xFF005FB8);
                        let ink = draw::col(cx, "TextOnAccentFillColorPrimaryBrush", 0xFFFFFFFF);
                        draw::fill_rrect(cv, rect, 4.0, fill);
                        let (mx, my) = (rect.x + CHECK * 0.5, rect.y + CHECK * 0.5);
                        draw::check(cv, mx, my, 9.0, 1.4, ink);
                    } else {
                        let fill = draw::col(cx, "ControlAltFillColorSecondaryBrush", 0x06000000);
                        let edge =
                            draw::col(cx, "ControlStrongStrokeColorDefaultBrush", 0x9C000000);
                        draw::fill_rrect(cv, rect, 4.0, fill);
                        draw::ring(cv, rect, 4.0, hair, edge);
                    }
                }
                Op::Card { rect } => {
                    let rect = Rect::new(origin.x + rect.x, origin.y + rect.y, rect.w, rect.h);
                    let rect = draw::snap(rect, s);
                    let fill = draw::col(cx, "CardBackgroundFillColorDefaultBrush", 0xB3FFFFFF);
                    let edge = draw::col(cx, "CardStrokeColorDefaultBrush", 0x0F000000);
                    draw::fill_rrect(cv, rect, 4.0, fill);
                    draw::ring(cv, rect, 4.0, hair, edge);
                }
                Op::Notice { rect, level } => {
                    let rect = Rect::new(origin.x + rect.x, origin.y + rect.y, rect.w, rect.h);
                    let rect = draw::snap(rect, s);
                    let edge = draw::col(cx, "CardStrokeColorDefaultBrush", 0x0F000000);
                    draw::fill_rrect(cv, rect, 4.0, level.background(cx));
                    draw::ring(cv, rect, 4.0, hair, edge);
                    let (disc, ink) = level.colors(cx);
                    let (mx, my) = (rect.x + 23.0, rect.y + 24.0);
                    draw::fill_circle(cv, mx, my, 8.0, disc);
                    fluent::app::misc::sev_glyph(cv, *level, mx, my, ink);
                }
                Op::Text {
                    x,
                    baseline,
                    shaped,
                    tone,
                    italic,
                    strike,
                    link,
                } => {
                    let (x, y) = (lr(origin.x + x, s), lr(origin.y + baseline, s));
                    let color = tone.color(cx);
                    if *italic {
                        cx.fonts.draw_oblique(cv, shaped, x, y, color);
                    } else {
                        cx.fonts.draw(cv, shaped, x, y, color, None);
                    }
                    let mut line = |offset: f32| {
                        let rect = Rect::new(x, lr(y + offset, s), shaped.width, hair);
                        draw::fill_rect(cv, rect, color);
                    };
                    if *strike {
                        line(-shaped.size * 0.3);
                    }
                    if link.is_some() && *link == self.over {
                        line(2.0);
                    }
                }
            }
        }
        // 键盘焦点画在当前链接的每一段上
        if self.focused && self.kbd {
            for (rect, link) in &layout.links {
                if *link == self.current {
                    let rect = Rect::new(origin.x + rect.x, origin.y + rect.y, rect.w, rect.h);
                    paint_focus(cv, cx, rect, [0.0; 4], [2.0; 4]);
                }
            }
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        let index = |i: Option<usize>| i.map(|i| i as u64 + 1).unwrap_or(0);
        v.r(self.rect)
            .s(&self.source)
            .u(index(self.over))
            .b(self.focused && self.kbd)
            .u(self.current as u64);
    }
    fn interactive(&self) -> bool {
        !self.document.links.is_empty()
    }
    fn input(&mut self, e: &Input, _cx: &Ctx, _host: &Host) -> bool {
        match *e {
            Input::Move(x, y) => {
                self.over = self.link_at(x, y);
                false
            }
            Input::Leave => {
                self.over = None;
                self.pressed = None;
                false
            }
            Input::Down(x, y, _) => {
                self.pressed = self.link_at(x, y);
                false
            }
            Input::Up(x, y) => match self.pressed.take() {
                Some(link) if self.link_at(x, y) == Some(link) => self.open(link),
                _ => false,
            },
            Input::Key {
                vk: 0x0D | 0x20,
                down: true,
                ..
            } => {
                let link = self.current;
                self.open(link)
            }
            _ => false,
        }
    }
    fn focusable(&self) -> bool {
        !self.document.links.is_empty()
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, _now: f64) {
        self.focused = focused;
        self.kbd = kbd;
    }
    fn tab_inner(&mut self, forward: bool, entering: bool) -> bool {
        let last = self.document.links.len().saturating_sub(1);
        if entering {
            self.current = if forward { 0 } else { last };
            return true;
        }
        match (forward, self.current) {
            (true, current) if current < last => self.current += 1,
            (false, current) if current > 0 => self.current -= 1,
            _ => return false,
        }
        true
    }
    fn cursor(&self, _cx: &Ctx, x: f32, y: f32) -> u8 {
        if self.link_at(x, y).is_some() {
            2
        } else {
            0
        }
    }
}

/// 显示一段 Markdown；返回用户点开的链接
pub fn show(ui: &mut Ui, source: &str) -> Option<String> {
    let mut link = None;
    ui.custom(MarkdownView::new, |w| {
        link = w.take_link();
        w.set(source);
    })
    .fill();
    link
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(spans: &[Span]) -> String {
        spans.iter().map(|s| s.text.as_str()).collect()
    }
    fn paragraph(source: &str) -> (Vec<Span>, Vec<String>) {
        let doc = parse(source);
        match doc.blocks.as_slice() {
            [Block::Paragraph(spans)] => (spans.clone(), doc.links.clone()),
            other => panic!("{other:?}"),
        }
    }
    fn styled(source: &str, wanted: &str) -> Style {
        let (spans, _) = paragraph(source);
        spans
            .iter()
            .find(|s| s.text == wanted)
            .unwrap_or_else(|| panic!("{wanted:?} not in {spans:?}"))
            .style
    }

    #[test]
    fn headings_rules_and_paragraphs() {
        let doc = parse("# 标题 #\n第一行\n第二行\n\n副标题\n---\n\n***\nC# 很好");
        assert!(matches!(&doc.blocks[0], Block::Heading(1, s) if text(s) == "标题"));
        // 中文换行直接接上
        assert!(matches!(&doc.blocks[1], Block::Paragraph(s) if text(s) == "第一行第二行"));
        assert!(matches!(&doc.blocks[2], Block::Heading(2, s) if text(s) == "副标题"));
        assert_eq!(doc.blocks[3], Block::Rule);
        assert_eq!(doc.blocks.len(), 5);
        assert!(matches!(&parse("#没有空格").blocks[0], Block::Paragraph(_)));
        assert!(matches!(&parse("## C#").blocks[0], Block::Heading(2, s) if text(s) == "C#"));
    }

    #[test]
    fn line_breaks_follow_the_source_only_when_asked() {
        assert_eq!(text(&paragraph("one\ntwo").0), "one two");
        assert_eq!(text(&paragraph("one  \ntwo").0), "one\ntwo");
        assert_eq!(text(&paragraph("one\\\ntwo").0), "one\ntwo");
        assert_eq!(text(&paragraph("one<br>two").0), "one\ntwo");
    }

    #[test]
    fn emphasis_works_next_to_chinese_text() {
        assert!(styled("请**注意：**不要", "注意：").bold);
        assert!(styled("a *b* c", "b").italic);
        let both = styled("***x***", "x");
        assert!(both.bold && both.italic);
        assert!(styled("~~旧~~新", "旧").strike);
        // 粗体里套斜体
        let nested = styled("**a *b* c**", "b");
        assert!(nested.bold && nested.italic);
        for plain in ["2 * 3 * 4", "snake_case_name", "**没有结尾", "~一个~"] {
            assert_eq!(text(&paragraph(plain).0), plain);
            assert_eq!(paragraph(plain).0.len(), 1, "{plain}");
        }
        assert_eq!(text(&paragraph(r"\*不是斜体\*").0), "*不是斜体*");
    }

    #[test]
    fn code_keeps_its_content() {
        assert!(styled("用 `**x**` 表示", "**x**").code);
        assert!(styled("`` `a` ``", "`a`").code);
        let doc = parse("```toml\n[a]\n  b = 1\n```\n后面");
        assert_eq!(doc.blocks[0], Block::Code("[a]\n  b = 1".into()));
        assert_eq!(doc.blocks.len(), 2);
        // 没写结尾的代码块到文末为止
        assert_eq!(parse("```\nx").blocks, [Block::Code("x".into())]);
    }

    #[test]
    fn links_are_collected_and_unsafe_ones_are_only_text() {
        let (spans, links) =
            paragraph("[官网](https://letrecovery.net \"标题\") 或 https://example.com/a(b)。");
        assert_eq!(
            links,
            ["https://letrecovery.net", "https://example.com/a(b)"]
        );
        assert_eq!(spans[0].style.link, Some(0));
        assert_eq!(text(&spans), "官网 或 https://example.com/a(b)。");
        for source in [
            "[x](javascript:alert(1))",
            "[x](file:///C:/a.exe)",
            "[x](ms-settings:about)",
        ] {
            let (spans, links) = paragraph(source);
            assert!(links.is_empty(), "{source}");
            assert_eq!(text(&spans), "x");
        }
        assert_eq!(paragraph("<me@example.com>").1, ["mailto:me@example.com"]);
        assert_eq!(
            paragraph("![截图](https://a.b/c.png)").1,
            ["https://a.b/c.png"]
        );
    }

    #[test]
    fn html_is_never_interpreted() {
        assert_eq!(text(&paragraph("<b>粗</b> &lt;ok&gt;").0), "<b>粗</b> <ok>");
        assert_eq!(text(&paragraph("前<!-- 看不见 -->后").0), "前后");
    }

    #[test]
    fn lists_nest_and_keep_their_numbers() {
        let doc = parse("- 一\n  - 子项\n- [x] 完成\n- [ ] 未完成\n\n3. 三\n4. 四");
        let [Block::List { start: None, items }, Block::List {
            start: Some(3),
            items: ordered,
        }] = doc.blocks.as_slice()
        else {
            panic!("{doc:?}");
        };
        assert_eq!(items.len(), 3);
        assert!(matches!(&items[0].blocks[1], Block::List { items, .. } if items.len() == 1));
        assert_eq!(items[1].checked, Some(true));
        assert_eq!(items[2].checked, Some(false));
        assert_eq!(ordered.len(), 2);
        // 正文里的年份不是列表
        assert_eq!(parse("成立于\n2024. 之后").blocks.len(), 1);
    }

    #[test]
    fn quotes_and_tables() {
        let doc = parse("> 引用\n续行\n\n| 列 | 数 |\n|:--|--:|\n| a\\|b | 1 |\n| 只有一格 |");
        assert!(matches!(&doc.blocks[0], Block::Quote(b) if b.len() == 1));
        let Block::Table {
            align,
            header,
            rows,
        } = &doc.blocks[1]
        else {
            panic!("{doc:?}");
        };
        assert_eq!(align, &[Align::Left, Align::Right]);
        assert_eq!(header.len(), 2);
        assert_eq!(text(&rows[0][0]), "a|b");
        assert_eq!(rows[1].len(), 2);
    }

    #[test]
    fn marked_quotes_become_info_bars() {
        let doc = parse("> [!WARNING]\n> 只在**官网**下载\n\n> [!NOTE\n> 普通引用");
        let [Block::Callout(Severity::Warning, inner), Block::Quote(_)] = doc.blocks.as_slice()
        else {
            panic!("{:?}", doc.blocks);
        };
        assert!(matches!(inner.as_slice(), [Block::Paragraph(_)]));
        assert_eq!(plain("> [!TIP]\n> 小技巧"), "小技巧");
    }

    #[test]
    fn deep_or_broken_input_never_hangs() {
        let deep = "> ".repeat(500) + "x";
        assert!(!parse(&deep).blocks.is_empty());
        let list: String = (0..200)
            .map(|i| format!("{}- x\n", " ".repeat(i * 2)))
            .collect();
        assert!(!parse(&list).blocks.is_empty());
        for source in [
            "[", "[x](", "![", "`", "***", "<", "<!--", "|", "|-", "&", "\\",
        ] {
            parse(source);
        }
        parse(&"*".repeat(5000));
        parse(&"[".repeat(5000));
    }

    /// 公告正文最长两万字。这些写法以前每个标记都要重新扫到结尾，最坏要好几秒；现在只扫一遍
    #[test]
    fn the_longest_announcement_is_parsed_in_one_pass() {
        const LONGEST: usize = 20_000;
        for part in [
            "[", "![", "[<", "[`", "[x](", "[[x]", "*a ", "_a ", "~~a ", "**a *b ", "<", "<!--",
        ] {
            let source: String = part.chars().cycle().take(LONGEST).collect();
            assert!(!parse(&source).blocks.is_empty(), "{part}");
        }
        // 长度各不相同的反引号：每段都没有结尾
        let ticks: Vec<String> = (1..140).map(|count| "`".repeat(count)).collect();
        let source = format!("{}{}", "[".repeat(LONGEST / 2), ticks.join(" "));
        assert!(!parse(&source).blocks.is_empty());
        let blank = format!("- x\n{}  y", "\n".repeat(LONGEST));
        assert_eq!(parse(&blank).blocks.len(), 1);
    }

    #[test]
    fn plain_text_drops_the_formatting() {
        assert_eq!(
            plain("## 标题\n\n**粗** [链接](https://a.b)\n\n- 一\n- 二"),
            "标题 粗 链接 一 二"
        );
    }
}
