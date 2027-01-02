// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 看一个 PE 镜像是怎么启动 LetRecovery 的，从而知道镜像里的 LetRecovery 放在哪里。
//!
//! PE 启动后先运行注册表里的 `HKLM\SYSTEM\Setup\CmdLine`，多半是 `pecmd.exe main xxx.ini`，也可能是批处理，或者
//! `winpeshl.exe`（再读 `winpeshl.ini` 或 `startnet.cmd`）。这里顺着它一层层跟进脚本，直到找到运行
//! `LetRecoveryPE.exe` 的那一条。只读懂和“启动程序”有关的命令，其余的跳过；读不懂的脚本如实报告，不猜。
//!
//! 只分析文字，不运行任何东西，也不碰镜像。读文件由调用方通过 [`ImageFiles`] 提供。
use std::collections::{HashMap, HashSet};

use crate::branding::PE_EXE_NAME;

/// 脚本套脚本最多跟进这么多层
const MAX_DEPTH: usize = 8;
const SYSTEM32: &str = "Windows/System32";
/// 代码块的括号、“否则”和“预先解释”符号，会出现在命令前面
const BLOCK: [char; 6] = ['{', '}', '!', '^', ' ', '\t'];

/// PECMD 的命令词（PECMD2012 说明书）。用来判断一个脚本是不是真的读懂了
const PECMD_WORDS: [&str; 120] = [
    "ADSL", "BASE", "BROW", "CALC", "CALL", "CHEK", "CMPS", "CODE", "COME", "DATE", "DEVI", "DFMT",
    "DIR", "DISK", "DISP", "DLL", "DTIM", "EDIT", "EJEC", "ENVI", "EXEC", "EXIT", "FBWF", "FDIR",
    "FDRV", "FEXT", "FILE", "FIND", "FLNK", "FNAM", "FONT", "FORM", "FORX", "GETF", "GROU", "HASH",
    "HELP", "HIDE", "HIVE", "HKEY", "HOME", "HOTK", "ICOLIST", "IFEX", "IMAG", "IMPORT", "INIT",
    "IPAD", "ITEM", "KILL", "LABE", "LAMBDA", "LINK", "LIST", "LOAD", "LOCK", "LOGO", "LOGS",
    "LOOP", "LPOS", "LSTR", "MAIN", "MDIR", "MEMO", "MENU", "MESS", "MOUN", "MSTR", "NAME", "NOTE",
    "NTPC", "NUMK", "PAGE", "PART", "PATH", "PBAR", "PCIP", "PINT", "POS", "PUTF", "RADI", "RAMD",
    "RAND", "READ", "RECY", "REGI", "RPOS", "RSTR", "RUNS", "SCRN", "SED", "SEND", "SERV", "SET",
    "SHEL", "SHOW", "SHUT", "SITE", "SIZE", "SLID", "SOCK", "SPIN", "SSTR", "STRL", "SUBJ", "SWIN",
    "TABL", "TABS", "TEAM", "TEMP", "TEXT", "THRD", "THREAD", "TIME", "TIPS", "UPNP", "USER",
    "WAIT", "WALL", "WRIT",
];

/// 镜像里的文件。路径从镜像根目录开始，用 `/` 分隔，不分大小写
pub trait ImageFiles {
    /// 有这个文件时返回它在镜像里的写法
    fn find(&self, path: &str) -> Option<String>;
    fn read(&self, path: &str) -> Option<Vec<u8>>;
}

/// 启动 LetRecovery 的命令写在哪种地方
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// PECMD 脚本
    Pecmd,
    /// 批处理
    Batch,
    /// `winpeshl.ini`
    Winpeshl,
    /// 直接写在注册表的启动命令里
    Command,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub kind: Kind,
    /// 写着启动命令的脚本在镜像里的路径；直接写在注册表里时为空
    pub script: String,
    /// LetRecovery 在镜像里的路径，如 `Program Files/LetRecoveryPE/LetRecoveryPE.exe`
    pub program: String,
}

impl Launch {
    /// 程序所在的文件夹；直接放在镜像根目录时为空
    pub fn directory(&self) -> &str {
        self.program
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory)
    }
}

/// 没有找到的原因
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// 注册表里没有启动命令
    NoCommand,
    /// 不支持的启动方式：VBS、PowerShell 或不认识的程序
    Unsupported(String),
    /// 脚本不在镜像里，或者加密、压缩过，读不懂
    Unreadable(String),
    /// 脚本都读懂了，里面没有启动 LetRecovery
    NotStarted,
    /// 有启动命令，但那个位置没有 LetRecovery（例如放在别的盘上）
    ProgramMissing(String),
}

/// 从启动命令开始找。`command` 是注册表里 `CmdLine` 的内容
pub fn find(command: &str, files: &dyn ImageFiles) -> Result<Launch, Problem> {
    if command.trim().is_empty() {
        return Err(Problem::NoCommand);
    }
    let mut search = Search::new(files);
    match search.command(command) {
        Some(launch) => Ok(launch),
        None => Err(search.problem.unwrap_or(Problem::NotStarted)),
    }
}

struct Search<'a> {
    files: &'a dyn ImageFiles,
    /// 名称一律大写；PECMD 的 `&变量` 和环境变量放在一起
    variables: HashMap<String, String>,
    /// 已经看过的脚本：互相加载时不会没完没了
    visited: HashSet<String>,
    depth: usize,
    /// 正在看的命令写在哪里
    kind: Kind,
    script: String,
    /// 当前目录（镜像里的路径）
    directory: String,
    problem: Option<Problem>,
}

impl<'a> Search<'a> {
    fn new(files: &'a dyn ImageFiles) -> Self {
        let variables = [
            ("SYSTEMDRIVE", "X:"),
            ("SYSTEMROOT", r"X:\Windows"),
            ("WINDIR", r"X:\Windows"),
            ("WINDOWS", r"X:\Windows"),
            ("PROGRAMFILES", r"X:\Program Files"),
            ("PROGRAMDATA", r"X:\ProgramData"),
            ("PUBLIC", r"X:\Users\Public"),
            ("TEMP", r"X:\Windows\Temp"),
            ("CURDRV", "X:"),
            ("COMSPEC", r"X:\Windows\System32\cmd.exe"),
            // 只用来认出“放进启动文件夹”，不需要真实位置
            ("STARTUP", r"X:\Startup"),
            ("COMMONSTARTUP", r"X:\Startup"),
        ];
        Search {
            files,
            variables: variables
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
            visited: HashSet::new(),
            depth: 0,
            kind: Kind::Command,
            script: String::new(),
            directory: SYSTEM32.to_owned(),
            problem: None,
        }
    }

    /// 只留下最能说明问题的一个原因
    fn fail(&mut self, problem: Problem) {
        let rank = |problem: &Problem| match problem {
            Problem::ProgramMissing(_) => 3,
            Problem::Unreadable(_) => 2,
            Problem::Unsupported(_) => 1,
            Problem::NoCommand | Problem::NotStarted => 0,
        };
        if self
            .problem
            .as_ref()
            .is_none_or(|known| rank(&problem) > rank(known))
        {
            self.problem = Some(problem);
        }
    }

    // ───────────────────────── 变量与路径 ─────────────────────────

    fn directory_text(&self) -> String {
        format!("X:\\{}", self.directory.replace('/', "\\"))
    }

    fn variable(&self, name: &str) -> Option<String> {
        let name = name.trim_start_matches(['&', '^']).to_uppercase();
        match name.as_str() {
            "CURDIR" | "CD" => Some(self.directory_text()),
            _ => self.variables.get(&name).cloned(),
        }
    }

    fn expand(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find('%') {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            // 批处理自己所在的文件夹
            if rest
                .get(..5)
                .is_some_and(|start| start.eq_ignore_ascii_case("%~dp0"))
            {
                out.push_str(&self.directory_text());
                out.push('\\');
                rest = &rest[5..];
                continue;
            }
            let Some(end) = rest[1..].find('%') else {
                break;
            };
            let name = &rest[1..1 + end];
            if name.is_empty() {
                out.push('%');
                rest = &rest[2..];
            } else if let Some(value) = self.variable(name) {
                out.push_str(&value);
                rest = &rest[end + 2..];
            } else {
                // 不认识的变量原样留下；后一个 % 可能是下一个变量的开头
                out.push('%');
                out.push_str(name);
                rest = &rest[end + 1..];
            }
        }
        out.push_str(rest);
        out
    }

    /// PE 里的路径换成镜像里的路径；不在 PE 的系统盘上时返回 None。相对路径要找得到文件才算
    fn resolve(&self, path: &str) -> Option<String> {
        let path = path.trim().trim_matches('"');
        if path.is_empty() {
            return None;
        }
        let mut chars = path.chars();
        let (first, second) = (chars.next(), chars.next());
        if second == Some(':') {
            return matches!(first, Some('x' | 'X')).then(|| normalized(&path[2..]));
        }
        if path.starts_with(['\\', '/']) {
            return Some(normalized(path));
        }
        [self.directory.as_str(), SYSTEM32, "Windows", ""]
            .iter()
            .find_map(|base| self.with_extension(&format!("{base}/{path}")))
    }

    /// 没写扩展名时，和 Windows 一样补上再找
    fn with_extension(&self, path: &str) -> Option<String> {
        ["", ".exe", ".cmd", ".bat"]
            .iter()
            .find_map(|extension| self.files.find(&normalized(&format!("{path}{extension}"))))
    }

    fn existing(&self, path: &str) -> Option<String> {
        self.with_extension(&self.resolve(path)?)
    }

    /// (程序, 参数)。路径里有空格又没加引号时，和 Windows 一样一段段试，哪一段是文件就是哪一段
    fn split_program<'t>(&self, text: &'t str) -> (&'t str, &'t str) {
        let text = text.trim();
        if let Some(inner) = text.strip_prefix('"') {
            return match inner.split_once('"') {
                Some((program, rest)) => (program, rest.trim()),
                None => (inner, ""),
            };
        }
        let mut first = text.len();
        let spaces = scan(text)
            .filter(|(_, c, quoted)| c.is_whitespace() && !quoted)
            .map(|(index, _, _)| index);
        for end in spaces.chain(Some(text.len())) {
            first = first.min(end);
            if self.existing(&text[..end]).is_some() {
                return (&text[..end], text[end..].trim());
            }
        }
        // 文件不存在时也要认出写的是 LetRecovery，才能说清楚原因
        let end = match find_ignoring_case(text, PE_EXE_NAME) {
            Some(at) if !text[..at].contains('"') => at + PE_EXE_NAME.len(),
            _ => first,
        };
        (&text[..end], text[end..].trim())
    }

    // ───────────────────────── 一条命令 ─────────────────────────

    /// 一条启动程序的命令行
    fn command(&mut self, text: &str) -> Option<Launch> {
        let text = self.expand(text);
        if text.trim().is_empty() || self.depth >= MAX_DEPTH {
            return None;
        }
        let (program, rest) = self.split_program(&text);
        let name = program
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_lowercase();
        let stem = name.strip_suffix(".exe").unwrap_or(&name);
        let ours = PE_EXE_NAME.to_lowercase();
        if name == ours || Some(stem) == ours.strip_suffix(".exe") {
            return match self.existing(program) {
                Some(found) => Some(Launch {
                    kind: self.kind,
                    script: self.script.clone(),
                    program: found,
                }),
                None => {
                    self.fail(Problem::ProgramMissing(program.to_owned()));
                    None
                }
            };
        }
        if stem.starts_with("pecmd") && !stem.contains('.') {
            let kind = std::mem::replace(&mut self.kind, Kind::Pecmd);
            let found = self.pecmd(rest);
            self.kind = kind;
            return found;
        }
        match stem {
            "cmd" => return self.cmd_arguments(rest),
            "winpeshl" => return self.winpeshl(),
            "powershell" | "pwsh" | "wscript" | "cscript" | "mshta" => {
                self.fail(Problem::Unsupported(name));
                return None;
            }
            _ => {}
        }
        match name.rsplit_once('.').map_or("", |(_, extension)| extension) {
            "cmd" | "bat" => return self.follow(program, Kind::Batch),
            "ini" | "wcs" | "wce" | "wci" | "wcx" | "wcz" | "wcm" | "wzm" => {
                return self.follow(program, Kind::Pecmd)
            }
            "vbs" | "js" | "ps1" | "hta" | "wsf" => {
                self.fail(Problem::Unsupported(name));
                return None;
            }
            _ => {}
        }
        // 由别的程序代为启动（nircmd、hidec 之类）：参数里写着完整路径
        if let Some(at) = find_ignoring_case(rest, PE_EXE_NAME) {
            let head = &rest[..at];
            let start = head
                .rfind('"')
                .map(|quote| quote + 1)
                .or_else(|| drive_position(head))
                .unwrap_or_else(|| head.rfind(' ').map_or(0, |space| space + 1));
            let path = format!("\"{}\"", &rest[start..at + PE_EXE_NAME.len()]);
            return self.command(&path);
        }
        if self.script.is_empty() && self.kind == Kind::Command {
            self.fail(Problem::Unsupported(name));
        }
        None
    }

    /// 接着看另一个脚本
    fn follow(&mut self, path: &str, kind: Kind) -> Option<Launch> {
        let Some(found) = self.existing(path) else {
            self.fail(Problem::Unreadable(path.to_owned()));
            return None;
        };
        if !self.visited.insert(found.to_lowercase()) {
            return None;
        }
        let Some(text) = self.files.read(&found).and_then(|bytes| decode(&bytes)) else {
            self.fail(Problem::Unreadable(found));
            return None;
        };
        let directory = found
            .rsplit_once('/')
            .map_or(String::new(), |(directory, _)| directory.to_owned());
        let saved = (
            std::mem::replace(&mut self.kind, kind),
            std::mem::replace(&mut self.script, found),
            std::mem::replace(&mut self.directory, directory),
        );
        self.depth += 1;
        let launch = if kind == Kind::Pecmd {
            self.pecmd_script(&text)
        } else {
            self.batch_script(&text)
        };
        self.depth -= 1;
        (self.kind, self.script, self.directory) = saved;
        launch
    }

    // ───────────────────────── PECMD ─────────────────────────

    fn pecmd_script(&mut self, text: &str) -> Option<Launch> {
        let lines: Vec<&str> = text
            .lines()
            .map(strip_comment)
            .filter(|line| !line.is_empty())
            .collect();
        let functions: HashSet<String> = lines
            .iter()
            .filter_map(|line| {
                let (word, _, arguments) = split_word(line);
                (word == "_SUB").then(|| function_name(arguments))
            })
            .collect();
        let understood = lines
            .iter()
            .filter(|line| self.understood(line, &functions))
            .count();
        if understood * 2 < lines.len() {
            let script = self.script.clone();
            self.fail(Problem::Unreadable(script));
            return None;
        }
        // 子过程要有人调用才会执行；CALL 可以省略，所以出现过名字就算
        let called: HashSet<String> = lines
            .iter()
            .filter(|line| split_word(line).0 != "_SUB")
            .flat_map(|line| line.split([' ', '\t', ',', '|', '!', '@', '*']))
            .map(str::to_uppercase)
            .collect();
        let mut inside: Option<String> = None;
        for line in lines {
            let (word, _, arguments) = split_word(line);
            match word.as_str() {
                "_SUB" => inside = Some(function_name(arguments)),
                "_END" => inside = None,
                _ => {
                    let found = self.pecmd(line);
                    if found.is_some() && inside.as_ref().is_none_or(|name| called.contains(name)) {
                        return found;
                    }
                }
            }
        }
        None
    }

    /// 这一行是不是 PECMD 能执行的：命令、子过程，或者直接写的程序
    fn understood(&self, line: &str, functions: &HashSet<String>) -> bool {
        let line = line.trim_start_matches(BLOCK);
        let (word, _, _) = split_word(line);
        line.is_empty()
            || word.starts_with('_')
            || PECMD_WORDS.contains(&word.as_str())
            || functions.contains(&function_name(line))
            || line.starts_with(['"', '%'])
            || drive_position(line) == Some(0)
            || self.existing(&first_token(line).0).is_some()
    }

    /// 一条 PECMD 命令；命令行参数和脚本里的一行写法相同
    fn pecmd(&mut self, line: &str) -> Option<Launch> {
        let line = line.trim().trim_start_matches(BLOCK);
        let (word, suffix, arguments) = split_word(line);
        let after_word = &line[word.len()..];
        match word.as_str() {
            // 带 * 或 | 的是取程序的输出，不会用来启动界面
            "EXEC" | "SHEL" | "RUNS" if suffix.starts_with(['*', '|']) => None,
            "EXEC" => self.pecmd_exec(after_word),
            "RUNS" => self.pecmd_exec(
                after_word
                    .rsplit_once(',')
                    .map_or(after_word, |(command, _)| command),
            ),
            "SHEL" => {
                if starts_command(after_word) {
                    self.pecmd(after_word)
                } else {
                    // 后面可以跟锁屏密码
                    self.pecmd_exec(split_outside(after_word, ',')[0])
                }
            }
            "LOAD" => self.pecmd_load(skip_switches(arguments)),
            "MAIN" => {
                let target = skip_switches(arguments);
                if starts_command(target) {
                    self.pecmd(target)
                } else {
                    self.pecmd_load(target)
                }
            }
            "TEAM" => {
                let delimiter = suffix
                    .chars()
                    .next()
                    .filter(|c| "^#~+-@$%*?/\\;,.\"'".contains(*c))
                    .unwrap_or('|');
                split_team(arguments, delimiter)
                    .iter()
                    .find_map(|part| self.pecmd(part))
            }
            "IFEX" | "FIND" | "LOOP" => {
                let condition = split_outside(arguments, ',')[0].len();
                let body = arguments.get(condition + 1..)?;
                else_parts(body)
                    .into_iter()
                    .find_map(|part| self.pecmd(part))
            }
            // 逗号的个数不固定，从每个逗号后面都试一次，开头是命令的才算
            "FORX" => {
                let mut start = 0;
                for part in split_outside(arguments, ',') {
                    start += part.len() + 1;
                    let Some(body) = arguments.get(start..) else {
                        break;
                    };
                    for part in else_parts(body) {
                        let word = split_word(part.trim_start().trim_start_matches(BLOCK)).0;
                        if !PECMD_WORDS.contains(&word.as_str()) {
                            continue;
                        }
                        let found = self.pecmd(part);
                        if found.is_some() {
                            return found;
                        }
                    }
                }
                None
            }
            "THREAD" | "THRD" => self.pecmd(arguments),
            // 快捷方式放进启动文件夹，桌面出来后会自动运行
            "LINK" => {
                let fields = split_outside(arguments, ',');
                let place = self.expand(fields[0]).to_lowercase();
                match fields.get(1) {
                    Some(target) if place.contains("\\startup") => self.command(target),
                    _ => None,
                }
            }
            "SET" | "ENVI" => {
                if suffix.is_empty() || suffix.eq_ignore_ascii_case("-def") {
                    self.assign(arguments);
                }
                None
            }
            known if known.starts_with('_') || PECMD_WORDS.contains(&known) => None,
            // 不写 EXEC 也可以直接运行程序
            _ => self.command(line),
        }
    }

    /// `名称=值`。`@` 开头的是窗口控件，不是变量
    fn assign(&mut self, arguments: &str) {
        if let Some((name, value)) = arguments.split_once('=') {
            let name = name
                .trim()
                .trim_start_matches(['&', '$', '#', '^', '*', ' ']);
            if !name.is_empty() && !name.starts_with('@') {
                let value = self.expand(value).trim_end().to_owned();
                self.variables.insert(name.to_uppercase(), value);
            }
        }
    }

    /// EXEC 的参数：开关、表示窗口状态的符号、程序
    fn pecmd_exec(&mut self, arguments: &str) -> Option<Launch> {
        let text = skip_switches(arguments)
            .trim_start_matches(['=', '!', '*', '@', '$', '&', '^', '_', ' ', '\t']);
        self.command(text)
    }

    /// `文件路径[|偏移][*函数名][,起始盘符] [参数]`
    fn pecmd_load(&mut self, arguments: &str) -> Option<Launch> {
        let text = self.expand(arguments);
        let path = match text.strip_prefix('"') {
            Some(inner) => inner.split('"').next(),
            None => self
                .split_program(&text)
                .0
                .split(['|', '*', '#', ','])
                .next(),
        }
        .unwrap_or("")
        .to_owned();
        if path.is_empty() {
            // `#102` 这样的内置脚本，不在单独的文件里
            self.fail(Problem::Unreadable(text));
            return None;
        }
        self.follow(&path, Kind::Pecmd)
    }

    // ───────────────────────── 批处理 ─────────────────────────

    /// `cmd /c 命令`、`cmd /k 命令`
    fn cmd_arguments(&mut self, rest: &str) -> Option<Launch> {
        let mut text = rest.trim();
        loop {
            let switch = text.get(..2).unwrap_or("").to_ascii_lowercase();
            if switch == "/c" || switch == "/k" {
                break;
            }
            if !text.starts_with('/') {
                return None;
            }
            text = first_token(text).1;
        }
        let mut text = text[2..].trim();
        // 整条命令外面还有一层引号
        if text.matches('"').count() > 2 && text.starts_with('"') && text.ends_with('"') {
            text = &text[1..text.len() - 1];
        }
        let kind = std::mem::replace(&mut self.kind, Kind::Batch);
        let found = self.batch_line(text);
        self.kind = kind;
        found
    }

    fn batch_script(&mut self, text: &str) -> Option<Launch> {
        // 行末的 ^ 表示下一行接着写
        text.replace("^\r\n", "")
            .replace("^\n", "")
            .lines()
            .find_map(|line| self.batch_line(line))
    }

    fn batch_line(&mut self, line: &str) -> Option<Launch> {
        let line = line.trim().trim_start_matches(['@', '(', ' ', '\t']);
        if line.is_empty()
            || line.starts_with(':')
            || first_token(line).0.eq_ignore_ascii_case("rem")
        {
            return None;
        }
        split_commands(line)
            .iter()
            .find_map(|command| self.batch_command(command))
    }

    fn batch_command(&mut self, text: &str) -> Option<Launch> {
        let mut text = text.trim().trim_start_matches(['@', '(', ' ', '\t']);
        // 括号块的右括号；路径里成对的括号（Program Files (x86)）不能去掉
        while text.ends_with(')') && text.matches(')').count() > text.matches('(').count() {
            text = text[..text.len() - 1].trim_end();
        }
        let (word, rest) = first_token(text);
        match word.to_lowercase().as_str() {
            "if" => self.batch_command(after_if(rest)),
            "else" => self.batch_command(rest),
            "for" => {
                let at = find_ignoring_case(rest, " do ")?;
                self.batch_command(&rest[at + 4..])
            }
            "start" => self.batch_start(rest),
            // 同一个文件里的标签：每一行都会看到，不用跳过去
            "call" if rest.starts_with(':') => None,
            "call" => self.command(rest),
            "set" => {
                let assignment = rest.trim().trim_matches('"');
                if let Some((name, value)) = assignment.split_once('=') {
                    if !assignment.starts_with('/') {
                        let value = self.expand(value);
                        self.variables.insert(name.trim().to_uppercase(), value);
                    }
                }
                None
            }
            "cd" | "chdir" | "pushd" => {
                let place = match rest.get(..3) {
                    Some(switch) if switch.eq_ignore_ascii_case("/d ") => &rest[3..],
                    _ => rest,
                };
                let place = self.expand(place);
                let place = place.trim().trim_matches('"');
                if drive_position(place) == Some(0) || place.starts_with('\\') {
                    if let Some(directory) = self.resolve(place) {
                        self.directory = directory;
                    }
                }
                None
            }
            // 会把路径当文字写出来或当参数用的内部命令
            "echo" | "title" | "color" | "goto" | "exit" | "ping" | "timeout" | "rem"
            | "setlocal" | "endlocal" | "copy" | "del" | "md" | "mkdir" | "reg" | "cls" | "ver" => {
                None
            }
            _ => self.command(text),
        }
    }

    /// `start ["标题"] [/开关] 程序 参数`
    fn batch_start(&mut self, rest: &str) -> Option<Launch> {
        let mut text = rest.trim();
        // 第一段带引号的是窗口标题
        if let Some(inner) = text.strip_prefix('"') {
            text = inner.split_once('"')?.1.trim();
        }
        while text.starts_with('/') {
            let (switch, next) = first_token(text);
            text = if switch.eq_ignore_ascii_case("/d") {
                first_token(next).1
            } else {
                next
            };
        }
        self.command(text)
    }

    /// 微软自带的外壳：有 `winpeshl.ini` 就按它启动，没有就运行 `startnet.cmd`
    fn winpeshl(&mut self) -> Option<Launch> {
        let ini = format!("{SYSTEM32}/winpeshl.ini");
        let Some(found) = self.files.find(&ini) else {
            return self.follow(r"X:\Windows\System32\startnet.cmd", Kind::Batch);
        };
        let Some(text) = self.files.read(&found).and_then(|bytes| decode(&bytes)) else {
            self.fail(Problem::Unreadable(found));
            return None;
        };
        let saved = (
            std::mem::replace(&mut self.kind, Kind::Winpeshl),
            std::mem::replace(&mut self.script, found),
        );
        let mut section = String::new();
        let mut launch = None;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                section = line.to_lowercase();
                continue;
            }
            let command = match section.as_str() {
                _ if line.is_empty() || line.starts_with(';') => continue,
                "[launchapp]" => match line.split_once('=') {
                    Some((name, path)) if name.trim().eq_ignore_ascii_case("AppPath") => {
                        format!("\"{}\"", path.trim().trim_matches('"'))
                    }
                    _ => continue,
                },
                // `程序, 参数`
                "[launchapps]" => {
                    let fields = split_outside(line, ',');
                    let arguments: Vec<&str> = fields[1..].iter().map(|part| part.trim()).collect();
                    format!(
                        "\"{}\" {}",
                        fields[0].trim().trim_matches('"'),
                        arguments.join(" ")
                    )
                }
                _ => continue,
            };
            launch = self.command(&command);
            if launch.is_some() {
                break;
            }
        }
        (self.kind, self.script) = saved;
        launch
    }
}

// ───────────────────────────── 文字处理 ─────────────────────────────

/// 逐个字符看：(位置, 字符, 是不是在引号里)
fn scan(text: &str) -> impl Iterator<Item = (usize, char, bool)> + '_ {
    let mut quoted = false;
    text.char_indices().map(move |(index, c)| {
        if c == '"' {
            quoted = !quoted;
        }
        (index, c, quoted)
    })
}

/// (第一段, 后面的)；引号里的空格不分断，引号本身去掉
fn first_token(text: &str) -> (String, &str) {
    let text = text.trim_start();
    let end = scan(text)
        .find(|(_, c, quoted)| c.is_whitespace() && !quoted)
        .map_or(text.len(), |(index, _, _)| index);
    (text[..end].replace('"', ""), text[end..].trim_start())
}

/// 统一成 `Windows/System32/a.exe` 的样子
fn normalized(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn find_ignoring_case(text: &str, wanted: &str) -> Option<usize> {
    // ASCII 小写不改变长度，位置可以直接用在原文上
    text.to_ascii_lowercase().find(&wanted.to_ascii_lowercase())
}

/// 第一个 `X:\` 的位置
fn drive_position(text: &str) -> Option<usize> {
    text.as_bytes()
        .windows(3)
        .position(|part| part[0].is_ascii_alphabetic() && part[1] == b':' && part[2] == b'\\')
}

/// 去掉注释。整行：`//`、`;`、反引号；行后：` //`、`;`、反引号
fn strip_comment(line: &str) -> &str {
    let text = line.trim();
    if text.starts_with("//") || text.starts_with([';', '`']) {
        return "";
    }
    let mut previous = ' ';
    for (index, c, quoted) in scan(text) {
        let comment = matches!(c, ';' | '`')
            || (c == '/' && text[index..].starts_with("//") && previous.is_whitespace());
        if comment && !quoted {
            return text[..index].trim_end();
        }
        previous = c;
    }
    text
}

/// 按 BOM、UTF-8、GBK 的顺序识别编码。压缩或加密过的脚本（PECMD 的 CMPS）返回 None
fn decode(bytes: &[u8]) -> Option<String> {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| read([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    let text = match bytes {
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => crate::encoding::decode_windows_console_output(bytes),
    };
    (!text.chars().any(|c| c < '\t')).then_some(text)
}

/// (大写的命令词, 紧跟着的符号, 参数)，如 `EXEC* &V=…` 是 (`EXEC`, `*`, `&V=…`)
fn split_word(line: &str) -> (String, &str, &str) {
    let line = line.trim();
    let end = line
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(line.len());
    let (word, rest) = line.split_at(end);
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    (word.to_ascii_uppercase(), &rest[..end], rest[end..].trim())
}

/// `TEAM …` 或 `EXEC …`：MAIN 和 SHEL 后面可以直接写命令
fn starts_command(text: &str) -> bool {
    matches!(split_word(text).0.as_str(), "TEAM" | "EXEC")
}

fn function_name(arguments: &str) -> String {
    arguments
        .trim_start()
        .split([' ', '\t', ','])
        .next()
        .unwrap_or("")
        .to_uppercase()
}

/// 跳过开头的 `-开关`、`--开关:"值"` 和 `/HIGH`
fn skip_switches(text: &str) -> &str {
    let mut text = text.trim();
    loop {
        let slash = text.strip_prefix('/').is_some_and(|rest| {
            let end = rest
                .find(|c: char| !c.is_ascii_alphabetic())
                .unwrap_or(rest.len());
            end > 0 && rest[end..].chars().next().is_none_or(char::is_whitespace)
        });
        if !slash && !text.starts_with('-') {
            return text;
        }
        text = first_token(text).1;
    }
}

/// 按不在引号、方括号里的分隔符分开；至少返回一段
fn split_outside(text: &str, delimiter: char) -> Vec<&str> {
    let (mut parts, mut start, mut depth) = (Vec::new(), 0, 0_i32);
    for (index, c, quoted) in scan(text) {
        if quoted {
            continue;
        }
        if c == '[' {
            depth += 1;
        } else if c == ']' {
            depth -= 1;
        } else if c == delimiter && depth <= 0 {
            parts.push(&text[start..index]);
            start = index + c.len_utf8();
        }
    }
    parts.push(&text[start..]);
    parts
}

/// TEAM 的各条命令。嵌套时里面一层用两个分隔符，再里面用三个
fn split_team(text: &str, delimiter: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let mut run = usize::from(c == delimiter);
        while run > 0 && chars.next_if_eq(&delimiter).is_some() {
            run += 1;
        }
        if run == 1 {
            parts.push(String::new());
        } else if let Some(part) = parts.last_mut() {
            part.extend(std::iter::repeat_n(c, run.saturating_sub(1).max(1)));
        }
    }
    parts
}

/// 条件命令的两个分支。紧跟在命令后面、或者后面是空格的 `!` 表示“否则”；`EXEC !` 的那个是隐藏窗口
fn else_parts(text: &str) -> Vec<&str> {
    let (mut parts, mut start) = (Vec::new(), 0);
    let mut previous: Option<char> = None;
    for (index, c, quoted) in scan(text) {
        if c == '!' && !quoted {
            let spaced = text[index + 1..].starts_with(char::is_whitespace);
            let after_command =
                previous.is_some_and(|c| !c.is_whitespace() && !"=*@$&^_!".contains(c));
            if spaced || after_command {
                parts.push(&text[start..index]);
                start = index + 1;
            }
        }
        previous = Some(c);
    }
    parts.push(&text[start..]);
    parts
}

/// 批处理一行里用 `&`、`|` 连着的几条命令；`^` 后面的字符没有特殊含义
fn split_commands(text: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for (_, c, quoted) in scan(text) {
        if !escaped && !quoted && c == '^' {
            escaped = true;
        } else if !escaped && !quoted && matches!(c, '&' | '|') {
            parts.push(String::new());
        } else {
            escaped = false;
            if let Some(part) = parts.last_mut() {
                part.push(c);
            }
        }
    }
    parts.retain(|part| !part.trim().is_empty());
    parts
}

/// 跳过 `if` 的条件，返回条件成立时执行的命令
fn after_if(text: &str) -> &str {
    let (mut word, mut rest) = first_token(text);
    while matches!(word.to_lowercase().as_str(), "/i" | "not") {
        (word, rest) = first_token(rest);
    }
    match word.to_lowercase().as_str() {
        "exist" | "defined" | "errorlevel" | "cmdextversion" => first_token(rest).1,
        // a==b 连着写
        _ if word.contains("==") && !word.ends_with("==") => rest,
        // a== b
        _ if word.ends_with("==") => first_token(rest).1,
        // a == b、a EQU b；a ==b
        _ => {
            let (operator, rest) = first_token(rest);
            if operator.starts_with("==") && operator.len() > 2 {
                rest
            } else {
                first_token(rest).1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "Program Files/LetRecoveryPE/LetRecoveryPE.exe";
    /// 官方 PE 镜像里的 pecmd.ini（节选）
    const OFFICIAL: &str = r#"//右下角调节分辨率
INIT IU

//关闭小数字键
NUMK 0

//禁用回收站
RECY *:\,0

//删除desktop.ini
TEAM FILE X:\Users\Public\Desktop\desktop.ini|FILE X:\Users\Default\Desktop\desktop.ini

//启动资源管理器
SHEL X:\Windows\explorer.exe

LINK %Programs%\记事本,X:\Windows\System32\notepad.exe
LINK %Programs%\注册表编辑器,%SystemRoot%\regedit.exe

//启动LetRecovery PE安装助手
EXEC X:\Program Files\LetRecoveryPE\LetRecoveryPE.exe
"#;

    struct Image(HashMap<String, (String, Vec<u8>)>);

    impl Image {
        fn new(extra: &[(&str, &[u8])]) -> Self {
            let common = [
                PROGRAM,
                "Windows/explorer.exe",
                "Windows/System32/pecmd.exe",
                "Windows/System32/cmd.exe",
                "Windows/System32/notepad.exe",
                "Windows/System32/winpeshl.exe",
                "Windows/System32/hidec.exe",
            ];
            Image(
                common
                    .iter()
                    .map(|path| (*path, &b"MZ"[..]))
                    .chain(extra.iter().copied())
                    .map(|(path, data)| (path.to_lowercase(), (path.to_owned(), data.to_vec())))
                    .collect(),
            )
        }
    }

    impl ImageFiles for Image {
        fn find(&self, path: &str) -> Option<String> {
            self.0
                .get(&path.to_lowercase())
                .map(|(name, _)| name.clone())
        }
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            self.0
                .get(&path.to_lowercase())
                .map(|(_, data)| data.clone())
        }
    }

    fn started(kind: Kind, script: &str, program: &str) -> Result<Launch, Problem> {
        Ok(Launch {
            kind,
            script: script.to_owned(),
            program: program.to_owned(),
        })
    }

    #[test]
    fn startup_commands_are_followed_to_letrecovery() {
        type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], Result<Launch, Problem>);
        let cases: &[Case] = &[
            // 官方镜像 load 大写
            (
                "X:\\WINDOWS\\SYSTEM32\\PECMD.EXE LOAD X:\\Windows\\System32\\PECMD.INI",
                &[("Windows/System32/pecmd.ini", OFFICIAL)],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 注释掉了
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "//右下角调节分辨率\nINIT IU\n\n//关闭小数字键\nNUMK 0\n\n//禁用回收站\nRECY *:\\,0\n\n//删除desktop.ini\nTEAM FILE X:\\Users\\Public\\Desktop\\desktop.ini|FILE X:\\Users\\Default\\Desktop\\desktop.ini\n\n//启动资源管理器\nSHEL X:\\Windows\\explorer.exe\n\nLINK %Programs%\\记事本,X:\\Windows\\System32\\notepad.exe\nLINK %Programs%\\注册表编辑器,%SystemRoot%\\regedit.exe\n\n//启动LetRecovery PE安装助手\n//EXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\n")],
                Err(Problem::NotStarted),
            ),
            // 行后注释、引号、等待
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nEXEC =!\"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\" //启动")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 开关
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nEXEC -wait --hide -wd:\"X:\\Program Files\" \"%ProgramFiles%\\LetRecoveryPE\\LetRecoveryPE.exe\"")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 变量
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "SET &D=X:\\Program Files\\LetRecoveryPE\nENVI A=%&D%\nEXEC %A%\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 条件和 else
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "IFEX X:\\a.txt,EXEC !X:\\b.exe! EXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 条件带方括号
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "FIND [ $%&A%=1, & 1=1 ],CALL X!EXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // TEAM 嵌套
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "TEAM WAIT 100|TEAM HIDE||EXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 子过程被调用
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "CALL GO\n_SUB GO\nEXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\n_END")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 子过程没人调用
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\n_SUB GO\nEXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\n_END")],
                Err(Problem::NotStarted),
            ),
            // LOAD 另一个脚本
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nLOAD \"%CurDir%\\my tools\\b.wcs\" 1 2"), ("Windows/System32/my tools/b.wcs", "EXEC X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/my tools/b.wcs", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // LOAD 全盘搜索
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "LOAD \\PE\\b.ini"), ("PE/b.ini", OFFICIAL)],
                started(Kind::Pecmd, "PE/b.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 不写 EXEC
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\n\"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 启动文件夹
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nLINK %Startup%\\LR,X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 只建了桌面图标
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nLINK %Desktop%\\LR,X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                Err(Problem::NotStarted),
            ),
            // 脚本里调批处理
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nEXEC !X:\\go.cmd"), ("go.cmd", "@echo off\r\nstart \"\" \"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"")],
                started(Kind::Batch, "go.cmd", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 换了目录
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "EXEC X:\\Tools\\LR\\LetRecoveryPE.exe"), ("Tools/LR/LetRecoveryPE.exe", "")],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Tools/LR/LetRecoveryPE.exe"),
            ),
            // 程序在别的盘
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nEXEC D:\\LR\\LetRecoveryPE.exe")],
                Err(Problem::ProgramMissing("D:\\LR\\LetRecoveryPE.exe".to_owned())),
            ),
            // 程序不存在
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "INIT\nEXEC X:\\Old Dir\\LetRecoveryPE.exe")],
                Err(Problem::ProgramMissing("X:\\Old Dir\\LetRecoveryPE.exe".to_owned())),
            ),
            // 不是 PECMD 脚本
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "<html>\n<body>\nhello\n</body>")],
                Err(Problem::Unreadable("Windows/System32/pecmd.ini".to_owned())),
            ),
            // 脚本不存在
            (
                "pecmd main X:\\none.ini",
                &[],
                Err(Problem::Unreadable("X:\\none.ini".to_owned())),
            ),
            // 互相加载不会死循环
            (
                "pecmd main pecmd.ini",
                &[("Windows/System32/pecmd.ini", "LOAD pecmd.ini\nLOAD a.ini"), ("Windows/System32/a.ini", "LOAD pecmd.ini")],
                Err(Problem::NotStarted),
            ),
            // 批处理 cmd /c
            (
                "cmd.exe /c X:\\Windows\\System32\\startnet.cmd",
                &[("Windows/System32/startnet.cmd", "wpeinit\r\ncd /d \"X:\\Program Files\\LetRecoveryPE\"\r\nLetRecoveryPE.exe")],
                started(Kind::Batch, "Windows/System32/startnet.cmd", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // cmd /k 直接写
            (
                "cmd /k \"start \"\" \"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"\"",
                &[],
                started(Kind::Batch, "", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 批处理 if/set/%~dp0
            (
                "X:\\go.bat",
                &[("go.bat", "@echo off\nrem start LetRecoveryPE.exe\nset \"LR=%~dp0Program Files\\LetRecoveryPE\"\nif not exist \"%LR%\\LetRecoveryPE.exe\" (goto end)\nif exist \"%LR%\\LetRecoveryPE.exe\" (start \"LR\" /max /d \"%LR%\" \"%LR%\\LetRecoveryPE.exe\") else (exit)\n:end")],
                started(Kind::Batch, "go.bat", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 批处理里注释掉
            (
                "X:\\go.bat",
                &[("go.bat", "rem \"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"\n:: start LetRecoveryPE.exe\necho X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                Err(Problem::NotStarted),
            ),
            // 批处理 call 与续行
            (
                "X:\\go.bat",
                &[("go.bat", "call X:\\b.cmd && echo ok"), ("b.cmd", "start \"\" ^\r\n \"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"")],
                started(Kind::Batch, "b.cmd", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 批处理再调 pecmd
            (
                "X:\\go.bat",
                &[("go.bat", "pecmd.exe load \"X:\\my pe\\a.ini\""), ("my pe/a.ini", OFFICIAL)],
                started(Kind::Pecmd, "my pe/a.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // winpeshl 默认 startnet
            (
                "winpeshl.exe",
                &[("Windows/System32/startnet.cmd", "wpeinit\n\"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\"")],
                started(Kind::Batch, "Windows/System32/startnet.cmd", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // winpeshl.ini 直接启动
            (
                "winpeshl.exe",
                &[("Windows/System32/winpeshl.ini", "[LaunchApp]\nAppPath = %SYSTEMDRIVE%\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Winpeshl, "Windows/System32/winpeshl.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // winpeshl.ini 经 pecmd
            (
                "winpeshl.exe",
                &[("Windows/System32/winpeshl.ini", "[LaunchApps]\nwpeinit.exe\n%windir%\\System32\\pecmd.exe, main %windir%\\System32\\pecmd.ini"), ("Windows/System32/pecmd.ini", OFFICIAL)],
                started(Kind::Pecmd, "Windows/System32/pecmd.ini", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // 直接就是 LR
            (
                "\"X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe\" /AUTO",
                &[],
                started(Kind::Command, "", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // hidec 代启动
            (
                "X:\\go.bat",
                &[("go.bat", "hidec /w X:\\Program Files\\LetRecoveryPE\\LetRecoveryPE.exe")],
                started(Kind::Batch, "go.bat", "Program Files/LetRecoveryPE/LetRecoveryPE.exe"),
            ),
            // PowerShell
            (
                "powershell -File X:\\a.ps1",
                &[],
                Err(Problem::Unsupported("powershell".to_owned())),
            ),
            // 不认识的外壳
            (
                "X:\\shell\\my.exe",
                &[],
                Err(Problem::Unsupported("my.exe".to_owned())),
            ),
            // 空命令
            (
                "  ",
                &[],
                Err(Problem::NoCommand),
            ),
        ];
        for (command, files, expected) in cases {
            let files: Vec<(&str, &[u8])> = files
                .iter()
                .map(|(path, text)| (*path, text.as_bytes()))
                .collect();
            let found = find(command, &Image::new(&files));
            assert_eq!(&found, expected, "{command} {files:?}");
        }
    }

    #[test]
    fn scripts_are_read_in_every_usual_encoding() {
        let wide: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(OFFICIAL.encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        let gbk = encoding_rs::GBK.encode(OFFICIAL).0.into_owned();
        for script in [wide, gbk, OFFICIAL.as_bytes().to_vec()] {
            let image = Image::new(&[("Windows/System32/pecmd.ini", &script)]);
            let launch = find("PECMD MAIN PECMD.INI", &image).unwrap();
            assert_eq!(launch.program, PROGRAM);
            assert_eq!(launch.directory(), "Program Files/LetRecoveryPE");
        }
        // CMPS 压缩、加密过的脚本读不懂，要说清楚，不能当成“没有启动”
        let packed = Image::new(&[("Windows/System32/pecmd.ini", &[1, 2, 3, 4])]);
        assert_eq!(
            find("pecmd main pecmd.ini", &packed),
            Err(Problem::Unreadable("Windows/System32/pecmd.ini".to_owned()))
        );
    }
}
