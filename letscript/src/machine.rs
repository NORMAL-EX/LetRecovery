// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 运行语法树。每次刷新界面跑一遍；`state` 的变量留到下一遍。
use crate::parser::{Block, Expr, Function, Kind, Program, Stmt, TextPart, What};
use crate::value::{number, Call, Value};
use crate::{Error, CONTAINERS, HOST_CALLS};
use std::collections::HashMap;
use std::rc::Rc;

/// 一次刷新最多走多少步；正常的公告只要几百步
const FUEL: u32 = 200_000;
/// 函数最多套多少层
const MAX_CALLS: usize = 48;
/// 一个变量最多占多少字节，一段文字、一个列表最多多长
const MAX_WEIGHT: usize = 256 << 10;
const MAX_TEXT: usize = 64 << 10;
const MAX_LIST: usize = 5_000;

/// 脚本能用的界面和动作
pub trait Host {
    /// 显示一个控件或做一件事（[`crate::HOST_CALLS`] 里的）。控件改了值时用 [`Call::set`] 写回去；
    /// 按钮返回这次有没有被点
    fn call(&mut self, call: &mut Call) -> Result<Value, String>;
    /// 把里面的控件排在一起（[`crate::CONTAINERS`] 里的）；`body` 用来画里面的内容，可以不调用（折叠着的时候）
    fn container(
        &mut self,
        call: &mut Call,
        body: &mut dyn FnMut(&mut dyn Host),
    ) -> Result<(), String>;
}

enum Flow {
    Break,
    Continue,
    Return(Value),
}

type Scope = Vec<(String, Value)>;

pub struct Machine {
    program: Program,
    functions: HashMap<String, Rc<Function>>,
    states: Scope,
    /// 哪些 `state` 要存在电脑上
    kept: Vec<String>,
    /// 上次存着的
    saved: Scope,
    app: Value,
    seed: u64,
    scopes: Vec<Scope>,
    /// 当前函数的变量从第几层开始
    base: usize,
    flow: Option<Flow>,
    fuel: u32,
    calls: usize,
    /// 在第几轮循环、从哪里调用进来的
    path: Vec<u64>,
    changed: bool,
}

/// 现成的函数；带 `!` 的会改第一个参数那个变量
pub(crate) const BUILTINS: [&str; 59] = [
    "len",
    "upper",
    "lower",
    "trim",
    "split",
    "join",
    "replace",
    "contains",
    "starts_with",
    "ends_with",
    "slice",
    "repeat",
    "str",
    "num",
    "fixed",
    "percent",
    "bytes",
    "abs",
    "min",
    "max",
    "round",
    "floor",
    "ceil",
    "sqrt",
    "pow",
    "clamp",
    "sum",
    "avg",
    "range",
    "keys",
    "values",
    "has",
    "map",
    "filter",
    "find",
    "any",
    "all",
    "sort",
    "reverse",
    "index_of",
    "first",
    "last",
    "unique",
    "shuffle",
    "random",
    "push",
    "pop",
    "insert",
    "remove",
    "clear",
    "date",
    "year",
    "month",
    "day",
    "hour",
    "weekday",
    "days_until",
    "kind",
    "now",
];

pub(crate) fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
        || CONTAINERS.contains(&name)
        || HOST_CALLS.iter().any(|(n, _)| *n == name)
}

pub(crate) fn writes(name: &str) -> bool {
    ["push", "pop", "insert", "remove", "clear"].contains(&name)
}

impl Machine {
    /// `saved` 是上次用 `keep` 存下的；`seed` 决定随机数
    pub fn new(program: Program, saved: Vec<(String, Value)>, seed: u64) -> Machine {
        // 函数可以写在用到它的地方后面
        let functions = program
            .blocks
            .iter()
            .flat_map(|block| block.iter())
            .filter_map(|stmt| match &stmt.what {
                What::Define(f) => Some((f.name.clone(), f.clone())),
                _ => None,
            })
            .collect();
        Machine {
            program,
            functions,
            states: Vec::new(),
            kept: Vec::new(),
            saved,
            app: Value::None,
            seed,
            scopes: vec![Vec::new()],
            base: 0,
            flow: None,
            fuel: FUEL,
            calls: 0,
            path: Vec::new(),
            changed: false,
        }
    }

    /// 开始新的一遍；`app` 里的时间、主题可能变了
    pub fn begin(&mut self, app: Value) {
        self.app = app;
        self.scopes = vec![Vec::new()];
        self.base = 0;
        self.flow = None;
        self.fuel = FUEL;
        self.calls = 0;
        self.path.clear();
    }

    /// 跑第几段脚本。各段按顺序跑，前面定义的后面能用
    pub fn run(&mut self, block: usize, host: &mut dyn Host) -> Result<(), Error> {
        let Some(block) = self.program.blocks.get(block).cloned() else {
            return Ok(());
        };
        self.path = vec![0];
        for stmt in block.iter() {
            self.statement(stmt, host)?;
            if self.flow.take().is_some() {
                break;
            }
        }
        Ok(())
    }

    /// `state` 变过没有：变过就要马上再刷新一遍，让前面画过的跟上
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// 要存在电脑上的变量
    pub fn kept(&self) -> Vec<(String, Value)> {
        self.states
            .iter()
            .filter(|(name, _)| self.kept.contains(name))
            .cloned()
            .collect()
    }

    /// 一个 `state` 现在的值（测试和检查用）
    pub fn state(&self, name: &str) -> Option<&Value> {
        self.states.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    fn burn(&mut self, line: u32) -> Result<(), Error> {
        if self.fuel == 0 {
            return Err(Error::new(line, "脚本跑得太久了，可能有停不下来的循环"));
        }
        self.fuel -= 1;
        Ok(())
    }

    fn key(&self, id: u32) -> u64 {
        let start = 0xcbf2_9ce4_8422_2325_u64 ^ u64::from(id);
        self.path.iter().fold(start, |k, v| {
            (k ^ v).wrapping_mul(0x100_0000_01b3).rotate_left(23)
        })
    }

    // ── 变量 ──────────────────────────────────────────

    fn lookup(&self, name: &str) -> Option<Value> {
        let find = |scope: &Scope| scope.iter().rev().find(|(n, _)| n == name).cloned();
        self.scopes[self.base..]
            .iter()
            .rev()
            .find_map(find)
            .or_else(|| find(&self.scopes[0]))
            .or_else(|| find(&self.states))
            .map(|(_, v)| v)
    }

    fn variable(&mut self, name: &str) -> Option<(&mut Value, bool)> {
        let at = |scope: &Scope| scope.iter().rposition(|(n, _)| n == name);
        let local = (self.base..self.scopes.len())
            .rev()
            .chain(std::iter::once(0))
            .find_map(|i| at(&self.scopes[i]).map(|j| (i, j)));
        if let Some((i, j)) = local {
            return Some((&mut self.scopes[i][j].1, false));
        }
        let j = at(&self.states)?;
        Some((&mut self.states[j].1, true))
    }

    fn define(&mut self, name: &str, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            match scope.iter_mut().find(|(n, _)| n == name) {
                Some(slot) => slot.1 = value,
                None => scope.push((name.to_owned(), value)),
            }
        }
    }

    /// 写回变量、列表的一项或表的一项
    fn assign(&mut self, place: &Expr, value: Value, host: &mut dyn Host) -> Result<(), Error> {
        let line = place.line;
        if value.weight() > MAX_WEIGHT {
            return Err(Error::new(line, "数据太大了"));
        }
        let mut keys = Vec::new();
        let mut inner = place;
        let name = loop {
            match &inner.kind {
                Kind::Index(next, key) => {
                    keys.push(self.eval(key, host)?);
                    inner = next;
                }
                Kind::Name(name) => break name.clone(),
                _ => return Err(Error::new(line, "= 左边应该是变量")),
            }
        };
        let Some((mut slot, state)) = self.variable(&name) else {
            let message = format!("没有叫 {name} 的变量，先用 state 或 let 定义它");
            return Err(Error::new(line, message));
        };
        for key in keys.iter().rev() {
            slot = match slot {
                Value::List(items) => {
                    let at = key.as_number().unwrap_or(-1.0);
                    let items = Rc::make_mut(items);
                    let size = items.len();
                    match items.get_mut(at.max(0.0) as usize) {
                        Some(item) if at >= 0.0 => item,
                        _ => {
                            let message = format!("列表只有 {size} 项，没有第 {} 项", number(at));
                            return Err(Error::new(line, message));
                        }
                    }
                }
                Value::Map(items) => {
                    let key = key.to_string();
                    let items = Rc::make_mut(items);
                    let at = items.iter().position(|(k, _)| *k == key);
                    let at = at.unwrap_or_else(|| {
                        items.push((key, Value::None));
                        items.len() - 1
                    });
                    &mut items[at].1
                }
                other => {
                    let message = format!("{}里没有一项一项的东西", other.kind());
                    return Err(Error::new(line, message));
                }
            };
        }
        let changed = *slot != value;
        if changed {
            *slot = value;
        }
        self.changed |= changed && state;
        Ok(())
    }

    // ── 语句 ──────────────────────────────────────────

    /// 跑一段，返回最后一句的值
    fn block(&mut self, block: &Block, host: &mut dyn Host) -> Result<Value, Error> {
        self.scopes.push(Vec::new());
        let result = self.statements(block, host);
        self.scopes.pop();
        result
    }
    fn statements(&mut self, block: &Block, host: &mut dyn Host) -> Result<Value, Error> {
        let mut last = Value::None;
        for stmt in block.iter() {
            last = self.statement(stmt, host)?;
            if self.flow.is_some() {
                break;
            }
        }
        Ok(last)
    }

    fn statement(&mut self, stmt: &Stmt, host: &mut dyn Host) -> Result<Value, Error> {
        self.burn(stmt.line)?;
        match &stmt.what {
            What::Do(value) => return self.eval(value, host),
            What::Let(name, value) => {
                let value = self.eval(value, host)?;
                self.define(name, value);
            }
            What::State(name, value) | What::Keep(name, value) => {
                let keep = matches!(stmt.what, What::Keep(..));
                if self.state(name).is_none() {
                    let saved = self.saved.iter().find(|(n, _)| keep && n == name).cloned();
                    let value = match saved {
                        Some((_, value)) => value,
                        None => self.eval(value, host)?,
                    };
                    self.states.push((name.clone(), value));
                    if keep {
                        self.kept.push(name.clone());
                    }
                }
            }
            What::Assign(place, sign, value) => {
                let mut value = self.eval(value, host)?;
                if let Some(sign) = sign {
                    let old = self.eval(place, host)?;
                    value = binary(sign, old, value).map_err(|m| Error::new(stmt.line, m))?;
                }
                self.assign(place, value, host)?;
            }
            What::Define(function) => {
                // 写在函数或循环里面的，只在里面看得见
                if self.scopes.len() > 1 {
                    let value = self.closure(function);
                    self.define(&function.name, value);
                }
            }
            What::While(condition, body) => {
                let mut round = 0;
                while self.eval(condition, host)?.truthy() {
                    self.burn(stmt.line)?;
                    self.path.push(round);
                    let result = self.block(body, host);
                    self.path.pop();
                    result?;
                    round += 1;
                    if self.leaves_loop() {
                        break;
                    }
                }
            }
            What::For(index, item, list, body) => {
                let list = self.eval(list, host)?;
                let items: Vec<(Value, Value)> = match &list {
                    Value::List(l) => (0..)
                        .map(|i| Value::Number(i.into()))
                        .zip(l.iter().cloned())
                        .collect(),
                    Value::Map(m) => m.iter().map(|(k, v)| (Value::text(k), v.clone())).collect(),
                    Value::Text(t) => t
                        .chars()
                        .enumerate()
                        .map(|(i, c)| (Value::Number(i as f64), Value::text(c.to_string())))
                        .collect(),
                    Value::None => Vec::new(),
                    other => {
                        let message = format!("for 要用列表，这里是{}", other.kind());
                        return Err(Error::new(stmt.line, message));
                    }
                };
                for (round, (key, value)) in items.into_iter().enumerate() {
                    self.burn(stmt.line)?;
                    self.path.push(round as u64);
                    self.scopes.push(Vec::new());
                    if let Some(index) = index {
                        self.define(index, key);
                    }
                    self.define(item, value);
                    let result = self.statements(body, host);
                    self.scopes.pop();
                    self.path.pop();
                    result?;
                    if self.leaves_loop() {
                        break;
                    }
                }
            }
            What::Return(value) => {
                let value = match value {
                    Some(value) => self.eval(value, host)?,
                    None => Value::None,
                };
                self.flow = Some(Flow::Return(value));
            }
            What::Break => self.flow = Some(Flow::Break),
            What::Continue => self.flow = Some(Flow::Continue),
        }
        Ok(Value::None)
    }

    fn leaves_loop(&mut self) -> bool {
        match self.flow {
            Some(Flow::Continue) => {
                self.flow = None;
                false
            }
            Some(Flow::Break) => {
                self.flow = None;
                true
            }
            Some(Flow::Return(_)) => true,
            None => false,
        }
    }

    // ── 求值 ──────────────────────────────────────────

    fn closure(&self, function: &Rc<Function>) -> Value {
        // 函数记住定义时看得见的变量
        let seen: Scope = self.scopes[self.base..]
            .iter()
            .flat_map(|scope| scope.iter().cloned())
            .collect();
        Value::Function(function.clone(), Rc::new(seen))
    }

    fn eval(&mut self, expr: &Expr, host: &mut dyn Host) -> Result<Value, Error> {
        self.burn(expr.line)?;
        let fail = |message: String| Error::new(expr.line, message);
        Ok(match &expr.kind {
            Kind::None => Value::None,
            Kind::Bool(b) => Value::Bool(*b),
            Kind::Number(n) => Value::Number(*n),
            Kind::Text(parts) => {
                let mut out = String::new();
                for part in parts {
                    match part {
                        TextPart::Plain(t) => out.push_str(t),
                        TextPart::Value(e) => out.push_str(&self.eval(e, host)?.to_string()),
                    }
                }
                Value::text(out)
            }
            Kind::Name(name) if name == "app" => self.app.clone(),
            Kind::Name(name) => match self.lookup(name) {
                Some(value) => value,
                None => match self.functions.get(name) {
                    Some(f) => Value::Function(f.clone(), Rc::default()),
                    None => return Err(fail(format!("没有叫 {name} 的变量"))),
                },
            },
            Kind::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    out.push(self.eval(item, host)?);
                }
                Value::list(out)
            }
            Kind::Map(items) => {
                let mut out: Scope = Vec::with_capacity(items.len());
                for (key, value) in items {
                    let value = self.eval(value, host)?;
                    match out.iter_mut().find(|(k, _)| k == key) {
                        Some(slot) => slot.1 = value,
                        None => out.push((key.clone(), value)),
                    }
                }
                Value::map(out)
            }
            Kind::Index(inner, key) => {
                let inner = self.eval(inner, host)?;
                let key = self.eval(key, host)?;
                index(&inner, &key)
            }
            Kind::Not(value) => Value::Bool(!self.eval(value, host)?.truthy()),
            Kind::Negate(value) => {
                let value = self.eval(value, host)?;
                let n = value.as_number();
                Value::Number(-n.ok_or_else(|| fail(format!("{}不能加负号", value.kind())))?)
            }
            Kind::Binary(sign, left, right) => {
                let left = self.eval(left, host)?;
                // 前面已经能定下来的，后面就不算了
                match (*sign, left.truthy()) {
                    ("&&", false) | ("||", true) => return Ok(left),
                    ("&&" | "||", _) => return self.eval(right, host),
                    ("??", _) => {
                        return match left {
                            Value::None => self.eval(right, host),
                            value => Ok(value),
                        }
                    }
                    _ => {}
                }
                let right = self.eval(right, host)?;
                binary(sign, left, right).map_err(fail)?
            }
            Kind::If(condition, then, otherwise) => {
                if self.eval(condition, host)?.truthy() {
                    self.block(then, host)?
                } else if let Some(otherwise) = otherwise {
                    self.block(otherwise, host)?
                } else {
                    Value::None
                }
            }
            Kind::Match(value, arms, otherwise) => {
                let value = self.eval(value, host)?;
                for (patterns, body) in arms {
                    for pattern in patterns {
                        if self.eval(pattern, host)? == value {
                            return self.block(body, host);
                        }
                    }
                }
                match otherwise {
                    Some(body) => self.block(body, host)?,
                    None => Value::None,
                }
            }
            Kind::Function(function) => self.closure(function),
            Kind::Call(what, args, block) => {
                let mut values = Vec::new();
                let mut named = Vec::new();
                for arg in args {
                    let value = self.eval(&arg.value, host)?;
                    match &arg.name {
                        Some(name) => named.push((name.as_str(), value)),
                        None => values.push(value),
                    }
                }
                // 变量里放的是函数就调用它；放的是别的，说明只是和现成的函数同名
                let name = match &what.kind {
                    Kind::Name(name) if !matches!(self.lookup(name), Some(Value::Function(..))) => {
                        name.as_str()
                    }
                    _ => "",
                };
                if BUILTINS.contains(&name) {
                    values.extend(named.into_iter().map(|(_, v)| v));
                    return self.builtin(name, values, args.first().map(|a| &a.value), expr, host);
                }
                let host_call = is_builtin(name);
                if !host_call {
                    let function = self.eval(what, host)?;
                    self.path.push(u64::from(expr.id) << 32);
                    let result = self.invoke(&function, values, named, expr.line, host);
                    self.path.pop();
                    return result;
                }
                let mut call = Call {
                    name,
                    args: values,
                    named,
                    key: self.key(expr.id),
                    line: expr.line,
                    changed: None,
                };
                if let Some(block) = block {
                    let mut result = Ok(Value::None);
                    host.container(&mut call, &mut |inner| {
                        if result.is_ok() {
                            result = self.block(block, inner);
                        }
                    })
                    .map_err(fail)?;
                    result?;
                    // 展开、收起也是值：expander(open: 变量) 写回去
                    if let (Some(value), Some(place)) = (
                        call.changed.take(),
                        args.iter().find(|a| a.name.as_deref() == Some("open")),
                    ) {
                        self.assign(&place.value, value, host)?;
                    }
                    return Ok(Value::None);
                }
                let value = host.call(&mut call).map_err(fail)?;
                if let (Some(value), Some(place)) = (call.changed.take(), args.first()) {
                    self.assign(&place.value, value, host)?;
                }
                value
            }
        })
    }

    /// 调用脚本里写的函数
    fn invoke(
        &mut self,
        function: &Value,
        args: Vec<Value>,
        named: Vec<(&str, Value)>,
        line: u32,
        host: &mut dyn Host,
    ) -> Result<Value, Error> {
        let Value::Function(function, seen) = function else {
            return Err(Error::new(line, format!("{}不能当函数用", function.kind())));
        };
        if self.calls >= MAX_CALLS {
            return Err(Error::new(line, "函数套得太多层了"));
        }
        if args.len() > function.params.len() {
            let message = format!("这个函数只有 {} 个参数", function.params.len());
            return Err(Error::new(line, message));
        }
        if let Some((name, _)) = named
            .iter()
            .find(|(n, _)| !function.params.iter().any(|(p, _)| p == n))
        {
            return Err(Error::new(line, format!("这个函数没有叫 {name} 的参数")));
        }
        let base = std::mem::replace(&mut self.base, self.scopes.len());
        self.calls += 1;
        self.scopes.push(seen.as_ref().clone());
        self.scopes.push(Vec::new());
        let result = (|| {
            let mut args = args.into_iter();
            for (name, default) in &function.params {
                let given = args.next().or_else(|| {
                    named
                        .iter()
                        .find(|(n, _)| n == name)
                        .map(|(_, v)| v.clone())
                });
                let value = match (given, default) {
                    (Some(value), _) => value,
                    (None, Some(default)) => self.eval(default, host)?,
                    (None, None) => Value::None,
                };
                self.define(name, value);
            }
            self.statements(&function.body, host)
        })();
        self.scopes.truncate(self.base);
        self.base = base;
        self.calls -= 1;
        let last = result?;
        Ok(match self.flow.take() {
            Some(Flow::Return(value)) => value,
            _ => last,
        })
    }

    // ── 现成的函数 ────────────────────────────────────

    fn builtin(
        &mut self,
        name: &str,
        args: Vec<Value>,
        place: Option<&Expr>,
        expr: &Expr,
        host: &mut dyn Host,
    ) -> Result<Value, Error> {
        let line = expr.line;
        let fail = |message: String| Error::new(line, message);
        let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
        // 会改变量的：改好以后写回去
        if writes(name) {
            let (changed, value) = edit(name, &args).map_err(fail)?;
            if let Some(place) = place {
                self.assign(place, changed, host)?;
            }
            return Ok(value);
        }
        // 对每一项调用函数的
        if ["map", "filter", "find", "any", "all"].contains(&name)
            || (name == "sort" && matches!(args.get(1), Some(Value::Function(..))))
        {
            let function = arg(1);
            let mut pairs = Vec::new();
            for item in arg(0).as_list() {
                self.burn(line)?;
                let mark = self.invoke(&function, vec![item.clone()], Vec::new(), line, host)?;
                let done = match name {
                    "find" => mark.truthy().then(|| item.clone()),
                    "any" => mark.truthy().then_some(Value::Bool(true)),
                    "all" => (!mark.truthy()).then_some(Value::Bool(false)),
                    _ => None,
                };
                if let Some(value) = done {
                    return Ok(value);
                }
                pairs.push((item.clone(), mark));
            }
            return Ok(match name {
                "map" => Value::list(pairs.into_iter().map(|(_, m)| m).collect()),
                "filter" => {
                    let kept = pairs.into_iter().filter(|(_, m)| m.truthy());
                    Value::list(kept.map(|(item, _)| item).collect())
                }
                "sort" => {
                    pairs.sort_by(|a, b| order(&a.1, &b.1));
                    Value::list(pairs.into_iter().map(|(item, _)| item).collect())
                }
                "find" => Value::None,
                other => Value::Bool(other == "all"),
            });
        }
        match name {
            // 同一处每次刷新都是同一个数，不会一闪一闪
            "random" => {
                let (low, high) = match (arg(0).as_number(), arg(1).as_number()) {
                    (Some(a), Some(b)) => (a, b),
                    (Some(a), None) => (0.0, a),
                    _ => return Ok(Value::Number(self.chance(self.key(expr.id)))),
                };
                let span = (high - low).floor().max(0.0) + 1.0;
                let step = (self.chance(self.key(expr.id)) * span).floor();
                Ok(Value::Number(low + step))
            }
            "shuffle" => {
                let mut items = arg(0).as_list().to_vec();
                let key = self.key(expr.id);
                for i in (1..items.len()).rev() {
                    let j = (self.chance(key ^ i as u64) * (i + 1) as f64) as usize;
                    items.swap(i, j.min(i));
                }
                Ok(Value::list(items))
            }
            "now" => Ok(self.app.get("now").cloned().unwrap_or(Value::Number(0.0))),
            "date" | "year" | "month" | "day" | "hour" | "weekday" | "days_until" => {
                let offset = self.app.get("utc_offset").and_then(Value::as_number);
                let now = self.app.get("now").and_then(Value::as_number);
                let clock = (now.unwrap_or(0.0), offset.unwrap_or(0.0));
                Ok(calendar(name, &args, clock))
            }
            _ => plain(name, &args).map_err(fail),
        }
    }

    /// 0..1，由种子和位置决定
    fn chance(&self, key: u64) -> f64 {
        let mut n = self.seed ^ key;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        n ^= n >> 31;
        (n >> 11) as f64 / (1_u64 << 53) as f64
    }
}

fn index(inner: &Value, key: &Value) -> Value {
    match inner {
        Value::Map(_) => inner.get(&key.to_string()).cloned().unwrap_or_default(),
        Value::List(items) => match key.as_number() {
            Some(n) => {
                // -1 是最后一项
                let at = if n < 0.0 { items.len() as f64 + n } else { n };
                if at < 0.0 {
                    return Value::None;
                }
                items.get(at as usize).cloned().unwrap_or_default()
            }
            None if key.to_string() == "length" => Value::Number(items.len() as f64),
            None => Value::None,
        },
        Value::Text(t) => match key.as_number() {
            Some(n) if n >= 0.0 => t
                .chars()
                .nth(n as usize)
                .map(|c| Value::text(c.to_string()))
                .unwrap_or_default(),
            None if key.to_string() == "length" => Value::Number(t.chars().count() as f64),
            _ => Value::None,
        },
        _ => Value::None,
    }
}

fn binary(sign: &str, left: Value, right: Value) -> Result<Value, String> {
    use Value::{Bool, List, Number, Text};
    let numbers = match (&left, &right) {
        (Number(a), Number(b)) => Some((*a, *b)),
        _ => None,
    };
    let result = match (sign, numbers) {
        ("==", _) => Bool(left == right),
        ("!=", _) => Bool(left != right),
        ("+", Some((a, b))) => Number(a + b),
        ("-", Some((a, b))) => Number(a - b),
        ("*", Some((a, b))) => Number(a * b),
        ("/" | "%", Some((_, 0.0))) => return Err("不能除以 0".to_owned()),
        ("/", Some((a, b))) => Number(a / b),
        ("%", Some((a, b))) => Number(a.rem_euclid(b)),
        ("..", Some((a, b))) => {
            // 两头都算：1..5 是 1、2、3、4、5
            if b - a > MAX_LIST as f64 {
                return Err(format!("范围太大，最多 {MAX_LIST} 个"));
            }
            let mut out = Vec::new();
            let mut n = a;
            while n <= b {
                out.push(Number(n));
                n += 1.0;
            }
            Value::list(out)
        }
        ("+", None) => match (&left, &right) {
            (List(a), List(b)) => {
                if a.len() + b.len() > MAX_LIST {
                    return Err(format!("列表太长，最多 {MAX_LIST} 项"));
                }
                Value::list(a.iter().chain(b.iter()).cloned().collect())
            }
            (Text(_), _) | (_, Text(_)) => {
                let text = format!("{left}{right}");
                if text.len() > MAX_TEXT {
                    return Err("文字太长了".to_owned());
                }
                Value::text(text)
            }
            _ => return Err(format!("{}和{}不能相加", left.kind(), right.kind())),
        },
        ("in", _) => Bool(match &right {
            List(items) => items.contains(&left),
            Value::Map(_) => right.get(&left.to_string()).is_some(),
            Text(t) => t.contains(&left.to_string()),
            _ => false,
        }),
        ("<" | ">" | "<=" | ">=", _) => {
            let comparable = numbers.is_some() || matches!((&left, &right), (Text(_), Text(_)));
            if !comparable {
                return Err(format!("{}和{}不能比大小", left.kind(), right.kind()));
            }
            let found = order(&left, &right);
            Bool(match sign {
                "<" => found.is_lt(),
                ">" => found.is_gt(),
                "<=" => found.is_le(),
                _ => found.is_ge(),
            })
        }
        _ => {
            return Err(format!(
                "{}和{}不能用 {sign} 计算",
                left.kind(),
                right.kind()
            ))
        }
    };
    Ok(match result {
        Number(n) if !n.is_finite() => return Err("算出来的数太大了".to_owned()),
        value => value,
    })
}

fn order(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a.as_number(), b.as_number()) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        _ => a.to_string().cmp(&b.to_string()),
    }
}

/// 会改第一个参数的：返回改好的和函数的值
fn edit(name: &str, args: &[Value]) -> Result<(Value, Value), String> {
    let first = args.first().cloned().unwrap_or_default();
    if let (Value::Map(items), "remove") = (&first, name) {
        let key = args.get(1).map(Value::to_string).unwrap_or_default();
        let kept = items.iter().filter(|(k, _)| *k != key).cloned().collect();
        let old = first.get(&key).cloned().unwrap_or_default();
        return Ok((Value::map(kept), old));
    }
    let mut items = match &first {
        Value::List(l) => l.as_ref().clone(),
        Value::None => Vec::new(),
        Value::Text(_) if name == "clear" => return Ok((Value::text(""), Value::None)),
        Value::Map(_) if name == "clear" => return Ok((Value::map(Vec::new()), Value::None)),
        other => return Err(format!("{name} 要用在列表上，这里是{}", other.kind())),
    };
    let place = |v: Option<&Value>| v.and_then(Value::as_number).map(|n| n.max(0.0) as usize);
    let mut out = Value::None;
    match name {
        "push" => items.extend(args.iter().skip(1).cloned()),
        "pop" => out = items.pop().unwrap_or_default(),
        "insert" => {
            let at = place(args.get(1)).unwrap_or(0).min(items.len());
            items.insert(at, args.get(2).cloned().unwrap_or_default());
        }
        // 按值去掉；要按位置去掉用 slice 拼
        "remove" => {
            let target = args.get(1).cloned().unwrap_or_default();
            if let Some(at) = items.iter().position(|v| *v == target) {
                out = items.remove(at);
            }
        }
        _ => items.clear(),
    }
    if items.len() > MAX_LIST {
        return Err(format!("列表太长，最多 {MAX_LIST} 项"));
    }
    Ok((Value::list(items), out))
}

/// 只看参数就能算的
fn plain(name: &str, args: &[Value]) -> Result<Value, String> {
    let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
    let text = |i: usize| arg(i).to_string();
    let first = arg(0);
    let numeric = |i: usize| -> Result<f64, String> {
        let value = arg(i);
        value
            .as_number()
            .ok_or_else(|| format!("{name} 要用数，这里是{}", value.kind()))
    };
    // min、max、sum、avg 可以给一个列表，也可以直接给几个数
    let numbers = || -> Result<Vec<f64>, String> {
        let items = match &first {
            Value::List(l) => l.as_ref().clone(),
            _ => args.to_vec(),
        };
        items
            .iter()
            .map(|v| {
                v.as_number()
                    .ok_or_else(|| format!("{name} 要用数，这里是{}", v.kind()))
            })
            .collect()
    };
    Ok(match name {
        "len" => Value::Number(match &first {
            Value::Text(t) => t.chars().count(),
            Value::List(l) => l.len(),
            Value::Map(m) => m.len(),
            _ => 0,
        } as f64),
        "upper" => Value::text(text(0).to_uppercase()),
        "lower" => Value::text(text(0).to_lowercase()),
        "trim" => Value::text(text(0).trim()),
        "str" => Value::text(text(0)),
        "num" => first.as_number().map_or(Value::None, Value::Number),
        "kind" => Value::text(match first {
            Value::None => "none",
            Value::Bool(_) => "bool",
            Value::Number(_) => "number",
            Value::Text(_) => "text",
            Value::List(_) => "list",
            Value::Map(_) => "map",
            Value::Function(..) => "function",
        }),
        "split" => {
            let (whole, by) = (text(0), text(1));
            Value::list(if by.is_empty() {
                whole.chars().map(|c| Value::text(c.to_string())).collect()
            } else {
                whole.split(by.as_str()).map(Value::text).collect()
            })
        }
        "join" => {
            let items: Vec<String> = first.as_list().iter().map(Value::to_string).collect();
            Value::text(items.join(&text(1)))
        }
        "replace" => {
            let (whole, from) = (text(0), text(1));
            if from.is_empty() {
                Value::text(whole)
            } else {
                Value::text(limited(whole.replace(&from, &text(2)))?)
            }
        }
        "contains" => binary("in", arg(1), first)?,
        "starts_with" => Value::Bool(text(0).starts_with(&text(1))),
        "ends_with" => Value::Bool(text(0).ends_with(&text(1))),
        "repeat" => {
            let times = numeric(1)?.clamp(0.0, MAX_LIST as f64) as usize;
            if text(0).len() * times > MAX_TEXT {
                return Err("文字太长了".to_owned());
            }
            Value::text(text(0).repeat(times))
        }
        "slice" => {
            let from = numeric(1)?.max(0.0) as usize;
            let count = arg(2)
                .as_number()
                .map_or(usize::MAX, |n| n.max(0.0) as usize);
            match &first {
                Value::List(l) => Value::list(l.iter().skip(from).take(count).cloned().collect()),
                _ => Value::text(text(0).chars().skip(from).take(count).collect::<String>()),
            }
        }
        "fixed" => {
            let digits = arg(1).as_number().unwrap_or(1.0).clamp(0.0, 6.0) as usize;
            Value::text(format!("{:.digits$}", numeric(0)?))
        }
        "percent" => {
            let digits = arg(1).as_number().unwrap_or(0.0).clamp(0.0, 3.0) as usize;
            Value::text(format!("{:.digits$}%", numeric(0)? * 100.0))
        }
        "bytes" => {
            let mut n = numeric(0)?;
            let mut unit = 0;
            while n >= 1024.0 && unit < 4 {
                n /= 1024.0;
                unit += 1;
            }
            let name = ["B", "KB", "MB", "GB", "TB"][unit];
            Value::text(if unit == 0 {
                format!("{n:.0} {name}")
            } else {
                format!("{n:.1} {name}")
            })
        }
        "abs" => Value::Number(numeric(0)?.abs()),
        "floor" => Value::Number(numeric(0)?.floor()),
        "ceil" => Value::Number(numeric(0)?.ceil()),
        "round" => {
            let scale = 10_f64.powi(arg(1).as_number().unwrap_or(0.0).clamp(0.0, 9.0) as i32);
            Value::Number((numeric(0)? * scale).round() / scale)
        }
        "sqrt" => Value::Number(numeric(0)?.max(0.0).sqrt()),
        "pow" => {
            let n = numeric(0)?.powf(numeric(1)?);
            if !n.is_finite() {
                return Err("算出来的数太大了".to_owned());
            }
            Value::Number(n)
        }
        "clamp" => {
            let (low, high) = (numeric(1)?, numeric(2)?);
            Value::Number(numeric(0)?.max(low).min(high.max(low)))
        }
        "min" => numbers()?
            .into_iter()
            .reduce(f64::min)
            .map_or(Value::None, Value::Number),
        "max" => numbers()?
            .into_iter()
            .reduce(f64::max)
            .map_or(Value::None, Value::Number),
        "sum" => Value::Number(numbers()?.iter().sum()),
        "avg" => {
            let numbers = numbers()?;
            if numbers.is_empty() {
                Value::None
            } else {
                Value::Number(numbers.iter().sum::<f64>() / numbers.len() as f64)
            }
        }
        // range(5) 是 0 到 4
        "range" => {
            let count = numeric(0)?.clamp(0.0, MAX_LIST as f64) as usize;
            Value::list((0..count).map(|i| Value::Number(i as f64)).collect())
        }
        "keys" => match &first {
            Value::Map(m) => Value::list(m.iter().map(|(k, _)| Value::text(k)).collect()),
            _ => Value::list(Vec::new()),
        },
        "values" => match &first {
            Value::Map(m) => Value::list(m.iter().map(|(_, v)| v.clone()).collect()),
            other => Value::list(other.as_list().to_vec()),
        },
        "has" => Value::Bool(first.get(&text(1)).is_some()),
        "sort" => {
            let mut items = first.as_list().to_vec();
            items.sort_by(order);
            Value::list(items)
        }
        "reverse" => match &first {
            Value::Text(t) => Value::text(t.chars().rev().collect::<String>()),
            other => Value::list(other.as_list().iter().rev().cloned().collect()),
        },
        "index_of" => {
            let target = arg(1);
            let at = first.as_list().iter().position(|v| *v == target);
            at.map_or(Value::None, |i| Value::Number(i as f64))
        }
        "first" => first.as_list().first().cloned().unwrap_or_default(),
        "last" => first.as_list().last().cloned().unwrap_or_default(),
        "unique" => {
            let mut out: Vec<Value> = Vec::new();
            for item in first.as_list() {
                if !out.contains(item) {
                    out.push(item.clone());
                }
            }
            Value::list(out)
        }
        _ => return Err(format!("没有叫 {name} 的函数")),
    })
}

fn limited(text: String) -> Result<String, String> {
    if text.len() > MAX_TEXT {
        return Err("文字太长了".to_owned());
    }
    Ok(text)
}

/// 日期。`clock` 是现在（Unix 秒）和时区差（秒）；日期写成 `2027-02-17`，也可以是 Unix 秒
fn calendar(name: &str, args: &[Value], clock: (f64, f64)) -> Value {
    let (now, offset) = clock;
    let given = |i: usize| match args.get(i) {
        None | Some(Value::None) => Some(now + offset),
        Some(Value::Text(t)) => day_of(t).map(|d| d as f64 * 86_400.0),
        Some(value) => value.as_number().map(|n| n + offset),
    };
    let Some(moment) = given(0) else {
        return Value::None;
    };
    let days = (moment / 86_400.0).floor();
    let seconds = moment - days * 86_400.0;
    let (year, month, day) = civil(days as i64);
    let hour = (seconds / 3_600.0).floor();
    Value::Number(match name {
        "year" => year as f64,
        "month" => f64::from(month),
        "day" => f64::from(day),
        "hour" => hour,
        // 1 是星期一，7 是星期日
        "weekday" => (days as i64 + 3).rem_euclid(7) as f64 + 1.0,
        "days_until" => days - ((now + offset) / 86_400.0).floor(),
        _ => {
            let pattern = match args.get(1) {
                Some(Value::Text(t)) => t.to_string(),
                _ => "yyyy-MM-dd".to_owned(),
            };
            let minute = ((seconds - hour * 3_600.0) / 60.0).floor();
            let mut out = pattern.replace("yyyy", &format!("{year:04}"));
            for (long, short, value) in [
                ("MM", "M", f64::from(month)),
                ("dd", "d", f64::from(day)),
                ("HH", "H", hour),
                ("mm", "m", minute),
            ] {
                out = out.replace(long, &format!("{value:02}"));
                out = out.replace(short, &format!("{value}"));
            }
            return Value::text(out);
        }
    })
}

/// `2027-02-17` → 从 1970-01-01 起第几天
fn day_of(text: &str) -> Option<i64> {
    let mut parts = text.trim().get(..10)?.split('-').map(str::parse::<i64>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let of_year = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    Some(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468)
}

fn civil(days: i64) -> (i64, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z - era * 146_097;
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * of_year + 2) / 153;
    let day = of_year - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    (year, month as u8, day as u8)
}

#[cfg(test)]
#[path = "machine_tests.rs"]
mod tests;
