// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把记号读成语法树。写错时说明哪一行、应该怎么写。
use crate::lexer::{tokens, Part, Token};
use crate::machine::is_builtin;
use crate::{Error, CONTAINERS, HOST_CALLS};
use std::rc::Rc;

/// 嵌套太深多半是写错了，也防止把栈用光
const MAX_DEPTH: usize = 60;

pub(crate) type Block = Rc<Vec<Stmt>>;

#[derive(Clone, Debug)]
pub(crate) struct Stmt {
    pub line: u32,
    pub what: What,
}

#[derive(Clone, Debug)]
pub(crate) enum What {
    /// 第一次运行时算一次，之后一直留着
    State(String, Expr),
    /// 同上，还会存在这台电脑上
    Keep(String, Expr),
    Let(String, Expr),
    Assign(Expr, Option<&'static str>, Expr),
    Define(Rc<Function>),
    While(Expr, Block),
    For(Option<String>, String, Expr, Block),
    Return(Option<Expr>),
    Break,
    Continue,
    Do(Expr),
}

#[derive(Clone, Debug)]
pub(crate) struct Expr {
    pub line: u32,
    /// 每一处都不同，控件靠它认出自己
    pub id: u32,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub(crate) enum Kind {
    None,
    Bool(bool),
    Number(f64),
    Text(Vec<TextPart>),
    Name(String),
    List(Vec<Expr>),
    Map(Vec<(String, Expr)>),
    Index(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Negate(Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Block, Option<Block>),
    Match(Box<Expr>, Vec<(Vec<Expr>, Block)>, Option<Block>),
    Function(Rc<Function>),
    Call(Box<Expr>, Vec<Argument>, Option<Block>),
}

#[derive(Clone, Debug)]
pub(crate) enum TextPart {
    Plain(String),
    Value(Expr),
}

#[derive(Clone, Debug)]
pub(crate) struct Argument {
    pub name: Option<String>,
    pub value: Expr,
}

#[derive(Debug)]
pub struct Function {
    pub(crate) name: String,
    pub(crate) params: Vec<(String, Option<Expr>)>,
    pub(crate) body: Block,
}

/// 编译好的脚本：几段，共用变量和函数
#[derive(Clone, Debug, Default)]
pub struct Program {
    pub(crate) blocks: Vec<Block>,
}

impl Program {
    /// 每一段是 (第一行的行号, 源码)
    pub fn parse(sources: &[(u32, String)]) -> Result<Program, Error> {
        let mut next = 0;
        let mut names = Vec::new();
        let mut blocks = Vec::new();
        for (line, source) in sources {
            let mut parser = Parser {
                tokens: tokens(source, *line)?,
                at: 0,
                depth: 0,
                next,
                names: std::mem::take(&mut names),
                called: Vec::new(),
                plain: false,
            };
            let mut block = Vec::new();
            parser.skip_lines();
            while *parser.peek() != Token::End {
                block.push(parser.statement()?);
                parser.end_of_statement()?;
            }
            next = parser.next;
            names = parser.names;
            blocks.push((Rc::new(block), parser.called));
        }
        // 函数可以写在用到它的地方后面，所以全部读完才能查有没有写错名字
        for (name, line) in blocks.iter().flat_map(|(_, called)| called) {
            if !names.contains(name) {
                let hint = nearest(name, &names);
                let hint = hint.map(|n| format!("，是不是 {n}？")).unwrap_or_default();
                return Err(Error::new(*line, format!("没有叫 {name} 的函数{hint}")));
            }
        }
        Ok(Program {
            blocks: blocks.into_iter().map(|(block, _)| block).collect(),
        })
    }
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
}

/// 只差一两个字母的名字
fn nearest(name: &str, names: &[String]) -> Option<String> {
    let known = HOST_CALLS.iter().map(|(n, _)| *n).chain(CONTAINERS);
    let known = known.chain(crate::machine::BUILTINS);
    known
        .map(str::to_owned)
        .chain(names.iter().cloned())
        .map(|other| (distance(name, &other), other))
        .filter(|(far, _)| *far <= 2)
        .min_by_key(|(far, _)| *far)
        .map(|(_, other)| other)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut last = i;
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let here = (last + usize::from(x != *y))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], here);
        }
    }
    row[b.len()]
}

struct Parser {
    tokens: Vec<(Token, u32)>,
    at: usize,
    depth: usize,
    next: u32,
    /// 定义过的名字
    names: Vec<String>,
    /// 当成函数用过的、还不认识的名字
    called: Vec<(String, u32)>,
    /// `match` 的条件里 `=>` 不是箭头函数
    plain: bool,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.at.min(self.tokens.len() - 1)].0
    }
    fn after(&self, n: usize) -> &Token {
        &self.tokens[(self.at + n).min(self.tokens.len() - 1)].0
    }
    fn line(&self) -> u32 {
        self.tokens[self.at.min(self.tokens.len() - 1)].1
    }
    fn take(&mut self) -> Token {
        let token = self.peek().clone();
        self.at += 1;
        token
    }
    fn is(&self, sign: &str) -> bool {
        matches!(self.peek(), Token::Sign(s) if *s == sign)
    }
    fn accept(&mut self, sign: &str) -> bool {
        let found = self.is(sign);
        self.at += usize::from(found);
        found
    }
    fn expect(&mut self, sign: &str) -> Result<(), Error> {
        if self.accept(sign) {
            return Ok(());
        }
        Err(self.unexpected(&format!("这里应该是 {sign}")))
    }
    fn unexpected(&self, wanted: &str) -> Error {
        let found = match self.peek() {
            Token::Line | Token::End => "这一行就结束了".to_owned(),
            Token::Sign(s) => format!("却是 {s}"),
            Token::Name(n) => format!("却是 {n}"),
            Token::Number(n) => format!("却是 {n}"),
            Token::Text(_) => "却是一段文字".to_owned(),
        };
        Error::new(self.line(), format!("{wanted}，{found}"))
    }
    fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Name(n) if n == word)
    }
    fn name(&mut self) -> Result<String, Error> {
        match self.peek().clone() {
            Token::Name(n) if !KEYWORDS.contains(&n.as_str()) => {
                self.at += 1;
                Ok(n)
            }
            Token::Name(n) => Err(Error::new(
                self.line(),
                format!("{n} 有特殊含义，请换个名字"),
            )),
            _ => Err(self.unexpected("这里应该是一个名字")),
        }
    }
    fn skip_lines(&mut self) {
        while matches!(self.peek(), Token::Line) || self.is(";") {
            self.at += 1;
        }
    }
    fn end_of_statement(&mut self) -> Result<(), Error> {
        if !matches!(self.peek(), Token::Line | Token::End) && !self.is(";") && !self.is("}") {
            return Err(self.unexpected("一行只写一句，两句之间换行或用 ;"));
        }
        self.skip_lines();
        Ok(())
    }
    fn expr(&mut self, line: u32, kind: Kind) -> Expr {
        self.next += 1;
        Expr {
            line,
            id: self.next,
            kind,
        }
    }
    fn deeper(&mut self) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Error::new(self.line(), "嵌套太多层了"));
        }
        Ok(())
    }

    fn block(&mut self) -> Result<Block, Error> {
        self.deeper()?;
        let plain = std::mem::take(&mut self.plain);
        self.expect("{")?;
        let mut block = Vec::new();
        self.skip_lines();
        while !self.accept("}") {
            if *self.peek() == Token::End {
                return Err(Error::new(self.line(), "少了一个 }"));
            }
            block.push(self.statement()?);
            self.end_of_statement()?;
        }
        self.plain = plain;
        self.depth -= 1;
        Ok(Rc::new(block))
    }

    fn statement(&mut self) -> Result<Stmt, Error> {
        let line = self.line();
        let word = match self.peek() {
            Token::Name(n) => n.clone(),
            _ => String::new(),
        };
        let what = match word.as_str() {
            "state" | "keep" | "let" => {
                self.at += 1;
                let name = self.name()?;
                if name == "app" {
                    return Err(Error::new(line, "app 是软件的信息，请换个名字"));
                }
                self.expect("=")?;
                // 变量可以和现成的函数同名：state text = "" 以后，text("…") 仍然是显示文字
                if !is_builtin(&name) {
                    self.names.push(name.clone());
                }
                let value = self.expression()?;
                match word.as_str() {
                    "state" => What::State(name, value),
                    "keep" => What::Keep(name, value),
                    _ => What::Let(name, value),
                }
            }
            // fn(x) { … } 是没有名字的函数，当表达式读
            "fn" if matches!(self.after(1), Token::Name(_)) => {
                self.at += 1;
                let name = self.name()?;
                if is_builtin(&name) {
                    return Err(Error::new(line, format!("{name} 是现成的函数，请换个名字")));
                }
                self.names.push(name.clone());
                What::Define(self.function(name)?)
            }
            "while" => {
                self.at += 1;
                What::While(self.expression()?, self.block()?)
            }
            "for" => {
                self.at += 1;
                let mut item = self.name()?;
                let mut index = None;
                if self.accept(",") {
                    index = Some(std::mem::replace(&mut item, self.name()?));
                }
                if !self.is_word("in") {
                    return Err(self.unexpected("for 要写成 for 项 in 列表 { … }，这里应该是 in"));
                }
                self.at += 1;
                self.names.extend(index.clone());
                self.names.push(item.clone());
                let list = self.expression()?;
                What::For(index, item, list, self.block()?)
            }
            "return" => {
                self.at += 1;
                let bare = matches!(self.peek(), Token::Line | Token::End) || self.is("}");
                What::Return(if bare { None } else { Some(self.expression()?) })
            }
            "break" => {
                self.at += 1;
                What::Break
            }
            "continue" => {
                self.at += 1;
                What::Continue
            }
            _ => {
                let left = self.expression()?;
                let sign = match self.peek() {
                    Token::Sign(s @ ("=" | "+=" | "-=" | "*=" | "/=")) => Some(*s),
                    _ => None,
                };
                match sign {
                    None => What::Do(left),
                    Some(sign) => {
                        if !is_place(&left) {
                            return Err(Error::new(line, format!("{sign} 左边应该是变量")));
                        }
                        self.at += 1;
                        let value = self.expression()?;
                        let sign = match sign {
                            "+=" => Some("+"),
                            "-=" => Some("-"),
                            "*=" => Some("*"),
                            "/=" => Some("/"),
                            _ => None,
                        };
                        What::Assign(left, sign, value)
                    }
                }
            }
        };
        Ok(Stmt { line, what })
    }

    fn function(&mut self, name: String) -> Result<Rc<Function>, Error> {
        self.expect("(")?;
        let mut params = Vec::new();
        self.skip_lines();
        while !self.accept(")") {
            let param = self.name()?;
            self.names.push(param.clone());
            let default = if self.accept("=") {
                Some(self.expression()?)
            } else {
                None
            };
            params.push((param, default));
            self.skip_lines();
            if !self.is(")") {
                self.expect(",")?;
                self.skip_lines();
            }
        }
        Ok(Rc::new(Function {
            name,
            params,
            body: self.block()?,
        }))
    }

    fn expression(&mut self) -> Result<Expr, Error> {
        self.deeper()?;
        let value = self.binary(0)?;
        self.depth -= 1;
        Ok(value)
    }

    fn binary(&mut self, level: usize) -> Result<Expr, Error> {
        const LEVELS: [&[&str]; 7] = [
            &["??"],
            &["||"],
            &["&&"],
            &["==", "!=", "<", ">", "<=", ">=", "in"],
            &[".."],
            &["+", "-"],
            &["*", "/", "%"],
        ];
        let Some(signs) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut left = self.binary(level + 1)?;
        loop {
            let found = match self.peek() {
                Token::Sign(s) => signs.iter().find(|sign| *sign == s),
                Token::Name(n) if n == "in" => signs.iter().find(|sign| **sign == "in"),
                _ => None,
            };
            let Some(sign) = found else {
                return Ok(left);
            };
            let line = self.line();
            self.at += 1;
            // 运算符后面可以换行
            self.skip_newlines();
            let right = self.binary(level + 1)?;
            left = self.expr(line, Kind::Binary(sign, Box::new(left), Box::new(right)));
        }
    }
    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Token::Line) {
            self.at += 1;
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        let line = self.line();
        if self.accept("!") {
            self.deeper()?;
            let value = Box::new(self.unary()?);
            self.depth -= 1;
            return Ok(self.expr(line, Kind::Not(value)));
        }
        if self.accept("-") {
            self.deeper()?;
            let value = Box::new(self.unary()?);
            self.depth -= 1;
            return Ok(self.expr(line, Kind::Negate(value)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, Error> {
        let mut value = self.primary()?;
        loop {
            let line = self.line();
            if self.is("(") {
                let args = self.arguments()?;
                value = self.call(line, value, args)?;
            } else if self.accept("[") {
                self.skip_lines();
                let index = self.expression()?;
                self.skip_lines();
                self.expect("]")?;
                value = self.expr(line, Kind::Index(Box::new(value), Box::new(index)));
            } else if self.accept(".") {
                let name = match self.take() {
                    Token::Name(n) => n,
                    _ => {
                        self.at -= 1;
                        return Err(self.unexpected(". 后面应该是名字"));
                    }
                };
                if self.is("(") {
                    // 列表.push(x) 就是 push(列表, x)
                    let mut args = self.arguments()?;
                    args.insert(0, Argument { name: None, value });
                    let function = self.expr(line, Kind::Name(name));
                    value = self.call(line, function, args)?;
                } else {
                    let key = Kind::Text(vec![TextPart::Plain(name)]);
                    let key = self.expr(line, key);
                    value = self.expr(line, Kind::Index(Box::new(value), Box::new(key)));
                }
            } else {
                return Ok(value);
            }
        }
    }

    fn arguments(&mut self) -> Result<Vec<Argument>, Error> {
        self.expect("(")?;
        let plain = std::mem::take(&mut self.plain);
        let mut args: Vec<Argument> = Vec::new();
        self.skip_lines();
        while !self.accept(")") {
            let named = matches!(
                (self.peek(), self.after(1)),
                (Token::Name(_), Token::Sign(":"))
            );
            let name = if named {
                let name = match self.take() {
                    Token::Name(n) => n,
                    _ => String::new(),
                };
                self.at += 1;
                self.skip_lines();
                Some(name)
            } else {
                if args.iter().any(|a| a.name.is_some()) {
                    return Err(Error::new(self.line(), "写了名字的参数要放在后面"));
                }
                None
            };
            let value = self.expression()?;
            args.push(Argument { name, value });
            self.skip_lines();
            if !self.is(")") {
                self.expect(",")?;
                self.skip_lines();
            }
        }
        self.plain = plain;
        Ok(args)
    }

    fn call(&mut self, line: u32, what: Expr, args: Vec<Argument>) -> Result<Expr, Error> {
        let mut block = None;
        if let Kind::Name(name) = &what.kind {
            let name = name.clone();
            let bound = HOST_CALLS.iter().find(|(n, _)| *n == name);
            if CONTAINERS.contains(&name.as_str()) {
                block = Some(self.block()?);
            } else if bound.is_none() && !is_builtin(&name) {
                self.called.push((name.clone(), line));
            }
            // 变量名和控件重名时按变量算
            if !self.names.contains(&name) {
                let names: Vec<&str> = args.iter().filter_map(|a| a.name.as_deref()).collect();
                crate::check_arguments(&name, args.len() - names.len(), &names)
                    .map_err(|message| Error::new(line, message))?;
            }
            let writes = bound.is_some_and(|(_, writes)| *writes) || crate::machine::writes(&name);
            if writes && !args.first().is_some_and(|a| is_place(&a.value)) {
                let message = format!("{name} 的第一个参数应该是变量，它会改这个变量");
                return Err(Error::new(line, message));
            }
        }
        Ok(self.expr(line, Kind::Call(Box::new(what), args, block)))
    }

    /// 箭头函数：`x => x * 2`、`(a, b) => a + b`
    fn arrow(&mut self) -> Result<Option<Rc<Function>>, Error> {
        if self.plain {
            return Ok(None);
        }
        let start = self.at;
        let mut params = Vec::new();
        if let (Token::Name(name), Token::Sign("=>")) = (self.peek().clone(), self.after(1)) {
            params.push((name, None));
            self.at += 2;
        } else if self.is("(") {
            let mut at = 1;
            loop {
                match (self.after(at).clone(), self.after(at + 1)) {
                    (Token::Sign(")"), Token::Sign("=>")) if at == 1 => break,
                    (Token::Name(name), Token::Sign(",")) => {
                        params.push((name, None));
                        at += 2;
                    }
                    (Token::Name(name), Token::Sign(")")) => {
                        params.push((name, None));
                        at += 1;
                        break;
                    }
                    _ => return Ok(None),
                }
            }
            if !matches!(self.after(at + 1), Token::Sign("=>")) {
                return Ok(None);
            }
            self.at = start + at + 2;
        } else {
            return Ok(None);
        }
        self.names.extend(params.iter().map(|(n, _)| n.clone()));
        let line = self.line();
        let body = if self.is("{") {
            self.block()?
        } else {
            let value = self.expression()?;
            Rc::new(vec![Stmt {
                line,
                what: What::Do(value),
            }])
        };
        Ok(Some(Rc::new(Function {
            name: String::new(),
            params,
            body,
        })))
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let line = self.line();
        if let Some(function) = self.arrow()? {
            return Ok(self.expr(line, Kind::Function(function)));
        }
        let kind = match self.take() {
            Token::Number(n) => Kind::Number(n),
            Token::Text(parts) => {
                let mut out = Vec::new();
                for part in parts {
                    out.push(match part {
                        Part::Plain(t) => TextPart::Plain(t),
                        Part::Code(code, line) => TextPart::Value(self.inner(&code, line)?),
                    });
                }
                Kind::Text(out)
            }
            Token::Name(word) => match word.as_str() {
                "true" => Kind::Bool(true),
                "false" => Kind::Bool(false),
                "none" => Kind::None,
                "app" => Kind::Name("app".to_owned()),
                "if" => self.condition()?,
                "match" => self.choose()?,
                "fn" => Kind::Function(self.function(String::new())?),
                word if CONTAINERS.contains(&word) => {
                    // row { … }：没有参数时括号可以不写
                    let args = if self.is("(") {
                        self.arguments()?
                    } else {
                        Vec::new()
                    };
                    let name = self.expr(line, Kind::Name(word.to_owned()));
                    return self.call(line, name, args);
                }
                word if KEYWORDS.contains(&word) => {
                    return Err(Error::new(line, format!("{word} 不能写在这里")));
                }
                word => Kind::Name(word.to_owned()),
            },
            Token::Sign("(") => {
                let plain = std::mem::take(&mut self.plain);
                self.skip_lines();
                let value = self.expression()?;
                self.skip_lines();
                self.expect(")")?;
                self.plain = plain;
                return Ok(value);
            }
            Token::Sign("[") => {
                let mut items = Vec::new();
                self.skip_lines();
                while !self.accept("]") {
                    items.push(self.expression()?);
                    self.skip_lines();
                    if !self.is("]") {
                        self.expect(",")?;
                        self.skip_lines();
                    }
                }
                Kind::List(items)
            }
            Token::Sign("{") => self.map()?,
            _ => {
                self.at -= 1;
                return Err(self.unexpected("这里应该是一个值"));
            }
        };
        Ok(self.expr(line, kind))
    }

    /// 夹在文字里的 `{ … }`
    fn inner(&mut self, code: &str, line: u32) -> Result<Expr, Error> {
        let mut parser = Parser {
            tokens: tokens(code, line)?,
            at: 0,
            depth: self.depth + 1,
            next: self.next,
            names: std::mem::take(&mut self.names),
            called: std::mem::take(&mut self.called),
            plain: false,
        };
        let value = parser.expression();
        let rest = parser.peek().clone();
        self.next = parser.next;
        self.names = parser.names;
        self.called = parser.called;
        if value.is_ok() && !matches!(rest, Token::Line | Token::End) {
            return Err(Error::new(line, "文字里的 { } 只能写一个值"));
        }
        value
    }

    fn map(&mut self) -> Result<Kind, Error> {
        let mut items: Vec<(String, Expr)> = Vec::new();
        self.skip_lines();
        while !self.accept("}") {
            let line = self.line();
            let key = match self.take() {
                Token::Name(n) => n,
                Token::Text(parts) => match parts.as_slice() {
                    [Part::Plain(t)] => t.clone(),
                    _ => return Err(Error::new(line, "表里的名字不能带 { }")),
                },
                _ => {
                    self.at -= 1;
                    return Err(self.unexpected("表要写成 { 名字: 值 }，这里应该是名字"));
                }
            };
            // { stars } 就是 { stars: stars }
            let value = if self.accept(":") {
                self.skip_lines();
                self.expression()?
            } else {
                self.expr(line, Kind::Name(key.clone()))
            };
            items.push((key, value));
            self.skip_lines();
            if !self.is("}") {
                self.expect(",")?;
                self.skip_lines();
            }
        }
        Ok(Kind::Map(items))
    }

    fn condition(&mut self) -> Result<Kind, Error> {
        let condition = self.expression()?;
        let then = self.block()?;
        // else 可以写在下一行
        let mut look = 0;
        while matches!(self.after(look), Token::Line) {
            look += 1;
        }
        if !matches!(self.after(look), Token::Name(n) if n == "else") {
            return Ok(Kind::If(Box::new(condition), then, None));
        }
        self.at += look + 1;
        let otherwise = if self.is_word("if") {
            let line = self.line();
            self.at += 1;
            self.deeper()?;
            let kind = self.condition()?;
            self.depth -= 1;
            let value = self.expr(line, kind);
            Rc::new(vec![Stmt {
                line,
                what: What::Do(value),
            }])
        } else {
            self.block()?
        };
        Ok(Kind::If(Box::new(condition), then, Some(otherwise)))
    }

    fn choose(&mut self) -> Result<Kind, Error> {
        let value = self.expression()?;
        self.expect("{")?;
        let mut arms = Vec::new();
        let mut otherwise = None;
        self.skip_lines();
        while !self.accept("}") {
            if *self.peek() == Token::End {
                return Err(Error::new(self.line(), "match 少了一个 }"));
            }
            let mut patterns = Vec::new();
            let last = self.is_word("else");
            if last {
                self.at += 1;
            } else {
                self.plain = true;
                loop {
                    patterns.push(self.expression()?);
                    if !self.accept(",") {
                        break;
                    }
                }
                self.plain = false;
            }
            self.expect("=>")?;
            let body = if self.is("{") {
                self.block()?
            } else {
                Rc::new(vec![self.statement()?])
            };
            if last {
                otherwise = Some(body);
            } else {
                arms.push((patterns, body));
            }
            self.accept(",");
            self.skip_lines();
        }
        Ok(Kind::Match(Box::new(value), arms, otherwise))
    }
}

/// 可以写回去的：变量、列表的一项、表的一项
fn is_place(value: &Expr) -> bool {
    match &value.kind {
        Kind::Name(_) => true,
        Kind::Index(inner, _) => is_place(inner),
        _ => false,
    }
}

const KEYWORDS: [&str; 17] = [
    "state", "keep", "let", "fn", "if", "else", "for", "in", "while", "match", "return", "break",
    "continue", "true", "false", "none", "app",
];
