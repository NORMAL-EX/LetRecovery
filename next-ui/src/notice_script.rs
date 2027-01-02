// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 能操作的公告：把正文里的脚本（`letscript`，写法见 `docs/LETSCRIPT.md`）画成界面，收集评分、投票和意见。
//!
//! 脚本来自网络，能做的事都在 [`Stage`] 里：画控件、打开网页、提交表单、切换页面，碰不到文件和注册表。
//! 脚本写错了只影响那一段：显示一条说明，正文的其余部分照常显示。
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fluent::ext::Control;
use fluent::prelude::*;
use fluent::vis::V;
use letscript::{check, Call, Host, Machine, Segment, Value};

use crate::controls_ext::{choices, text_link};
use crate::model::Backend;
use crate::t;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// 脚本要主程序做的事
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(String),
    Copy(String),
    /// 关掉，不再显示
    Close,
    /// 关掉，过几天再显示
    Later(f64),
    /// 去软件里的某一页（`letscript::check::PAGES` 里的第几个）
    Go(usize),
}

enum Sending {
    Ready,
    Busy,
    Sent,
    Failed(String),
}

type Slot<T> = Arc<Mutex<Option<T>>>;

/// 一条打开着的公告。变量在两次刷新之间保留
pub struct Running {
    id: String,
    segments: Vec<Segment>,
    machine: Machine,
    /// 脚本错在哪里
    broken: Option<String>,
    room: Room,
    /// 上次存下来的内容
    saved: String,
}

/// 控件用到的、跟着公告走的状态
struct Room {
    acts: Vec<Act>,
    sending: Sending,
    /// 刚刚提交成功：只在这一次刷新里为真
    just_sent: bool,
    /// 脚本这次要提交的内容
    outbox: Option<String>,
    answer: Slot<Result<(), String>>,
    results: Value,
    /// 后台线程取来的文字，到界面线程再解析
    results_slot: Slot<String>,
    /// 要不要去取结果、是不是已经在取
    wants_results: bool,
    asked: Arc<AtomicBool>,
    timers: HashMap<u64, f64>,
    opened: Option<f64>,
}

/// 正文里有没有脚本
pub fn scripted(body: &str) -> bool {
    letscript::split(body).map_or(true, |(segments, _)| {
        segments.iter().any(|s| matches!(s, Segment::Script(_)))
    })
}

/// 存在电脑上的内容：`{"sent":…,"kept":{…}}`
fn recall(text: &str) -> (bool, Vec<(String, Value)>) {
    let memory = Value::from_json(text).unwrap_or_default();
    let sent = memory.get("sent").is_some_and(Value::truthy);
    let kept = match memory.get("kept") {
        Some(Value::Map(map)) => map.as_ref().clone(),
        _ => Vec::new(),
    };
    (sent, kept)
}

impl Running {
    pub fn open(id: &str, body: &str, memory: &str) -> Running {
        let (sent, kept) = recall(memory);
        let (segments, program, broken) = match letscript::split(body) {
            Ok((segments, program)) => (segments, program, None),
            Err(error) => {
                let empty = letscript::Program::parse(&[]).unwrap_or_default();
                (Vec::new(), empty, Some(error.to_string()))
            }
        };
        // 打乱顺序用的种子：同一台电脑上同一条公告每次都一样
        let seed = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |sum, b| {
            (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        Running {
            id: id.to_owned(),
            segments,
            machine: Machine::new(program, kept, seed),
            broken,
            room: Room {
                acts: Vec::new(),
                sending: if sent { Sending::Sent } else { Sending::Ready },
                just_sent: false,
                outbox: None,
                answer: Arc::default(),
                results: Value::None,
                results_slot: Arc::default(),
                wants_results: false,
                asked: Arc::default(),
                timers: HashMap::new(),
                opened: None,
            },
            saved: memory.to_owned(),
        }
    }

    /// 画一遍。`app` 是脚本里的 `app`：版本、语言、时间等
    pub fn show(&mut self, ui: &mut Ui, be: &Arc<dyn Backend>, app: Value) -> Vec<Act> {
        self.receive(ui);
        self.machine.begin(app);
        self.room.opened.get_or_insert(ui.now());
        for (at, segment) in self.segments.iter().enumerate() {
            let machine = &mut self.machine;
            let room = &mut self.room;
            let broken = &mut self.broken;
            ui.keyed(at, |ui| match segment {
                Segment::Markdown(text) => {
                    if let Some(url) = crate::markdown::show(ui, text) {
                        room.acts.push(Act::Open(url));
                    }
                }
                Segment::Script(block) if broken.is_none() => {
                    let result = ui.column_gap(12.0, |ui| {
                        machine.run(
                            *block,
                            &mut Stage {
                                ui,
                                room: &mut *room,
                            },
                        )
                    });
                    if let Err(error) = result {
                        be.notice_problem(&self.id, &error.to_string());
                        *broken = Some(error.to_string());
                        ui.rebuild();
                    }
                }
                Segment::Script(_) => {}
            });
        }
        if let Some(reason) = &self.broken {
            ui.infobar(&t!("这条公告有一部分无法显示"), reason, Severity::Warning);
        }
        self.room.just_sent = false;
        // 控件改了变量：马上再画一遍，让前面画过的跟上
        if self.machine.take_changed() {
            ui.rebuild();
        }
        self.send(ui, be);
        self.ask_results(ui, be);
        self.save(be);
        std::mem::take(&mut self.room.acts)
    }

    /// 收下后台线程的结果
    fn receive(&mut self, ui: &mut Ui) {
        if let Some(answer) = lock(&self.room.answer).take() {
            self.room.sending = match answer {
                Ok(()) => {
                    self.room.just_sent = true;
                    // 结果里要算上自己这一票
                    self.room.asked.store(false, Ordering::Release);
                    Sending::Sent
                }
                Err(reason) => Sending::Failed(reason),
            };
            ui.rebuild();
        }
        if let Some(results) = lock(&self.room.results_slot).take() {
            self.room.results = Value::from_json(&results).unwrap_or_default();
        }
    }

    fn send(&mut self, ui: &mut Ui, be: &Arc<dyn Backend>) {
        let Some(data) = self.room.outbox.take() else {
            return;
        };
        if matches!(self.room.sending, Sending::Busy | Sending::Sent) {
            return;
        }
        self.room.sending = Sending::Busy;
        let (be, id) = (be.clone(), self.id.clone());
        let (slot, proxy) = (self.room.answer.clone(), ui.proxy());
        std::thread::spawn(move || {
            let answer = be.notice_send(&id, &data);
            *lock(&slot) = Some(answer);
            proxy.refresh();
        });
        ui.rebuild();
    }

    fn ask_results(&mut self, ui: &mut Ui, be: &Arc<dyn Backend>) {
        if !std::mem::take(&mut self.room.wants_results)
            || self.room.asked.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let (be, id) = (be.clone(), self.id.clone());
        let (slot, proxy) = (self.room.results_slot.clone(), ui.proxy());
        std::thread::spawn(move || {
            if let Some(results) = be.notice_results(&id) {
                *lock(&slot) = Some(results);
                proxy.refresh();
            }
        });
    }

    /// `keep` 的变量、有没有提交过，变了就存下来
    fn save(&mut self, be: &Arc<dyn Backend>) {
        let sent = matches!(self.room.sending, Sending::Sent);
        let kept = self.machine.kept();
        if !sent && kept.is_empty() {
            return;
        }
        let memory = Value::map(vec![
            ("sent".into(), Value::Bool(sent)),
            ("kept".into(), Value::map(kept)),
        ])
        .to_json();
        if memory != self.saved {
            be.remember_notice(&self.id, &memory);
            self.saved = memory;
        }
    }
}

/// 脚本看到的界面
struct Stage<'r, 'a> {
    ui: &'r mut Ui<'a>,
    room: &'r mut Room,
}

fn severity(kind: &str) -> Severity {
    match kind {
        "success" => Severity::Success,
        "warning" => Severity::Warning,
        "error" => Severity::Error,
        _ => Severity::Info,
    }
}

/// 标签、数字这样成对的内容：{名称: 数字} 或 [[名称, 数字], …]
fn pairs(value: Option<&Value>) -> Result<Vec<(String, f64)>, String> {
    let wrong = || "bars 要给 {名称: 数字} 或 [[名称, 数字]]".to_owned();
    match value {
        Some(Value::Map(map)) => map
            .iter()
            .map(|(k, v)| Ok((k.clone(), v.as_number().ok_or_else(wrong)?)))
            .collect(),
        Some(Value::List(list)) => list
            .iter()
            .map(|row| match row.as_list() {
                [name, number] => Ok((name.to_string(), number.as_number().ok_or_else(wrong)?)),
                _ => Err(wrong()),
            })
            .collect(),
        // 结果还没取到：先不画
        None => Ok(Vec::new()),
        Some(_) => Err(wrong()),
    }
}

impl Host for Stage<'_, '_> {
    fn call(&mut self, call: &mut Call) -> Result<Value, String> {
        let Stage { ui, room } = self;
        let key = call.key;
        ui.keyed(key, |ui| control(ui, room, call))
    }

    fn container(
        &mut self,
        call: &mut Call,
        body: &mut dyn FnMut(&mut dyn Host),
    ) -> Result<(), String> {
        let Stage { ui, room } = self;
        let gap = call
            .number(usize::MAX, "gap")
            .map(|g| g.clamp(0.0, 48.0) as f32);
        let mut inside = |ui: &mut Ui| body(&mut Stage { ui, room });
        let (key, name) = (call.key, call.name);
        ui.keyed(key, |ui| {
            match name {
                "row" => ui.row_gap(gap.unwrap_or(8.0), inside),
                "center" => ui.center(inside),
                "right" => ui.right(inside),
                "card" => ui.card(inside),
                "grid" => {
                    let n = call.number(0, "columns").unwrap_or(2.0).clamp(1.0, 6.0) as usize;
                    ui.grid(&vec![Col::Star(1.0); n], inside)
                }
                "expander" => {
                    let mut open = call.arg(1, "open").is_some_and(Value::truthy);
                    let before = open;
                    ui.expander(&mut open, &call.text(0, "title"), |ui| inside(ui));
                    if open != before {
                        call.set(Value::Bool(open));
                    }
                }
                _ => ui.column_gap(gap.unwrap_or(12.0), inside),
            }
            Ok(())
        })
    }
}

fn control(ui: &mut Ui, room: &mut Room, call: &mut Call) -> Result<Value, String> {
    let on = call.flag("enabled", true);
    let label = call.label();
    let above = |ui: &mut Ui| {
        if !label.is_empty() {
            ui.text(&label).fill();
        }
    };
    let mut changed = false;
    match call.name {
        "title" => drop(ui.subtitle(&call.text(0, "text")).fill()),
        "text" => drop(ui.text(&call.text(0, "text")).fill()),
        "strong" => drop(ui.strong(&call.text(0, "text")).fill()),
        "hint" => drop(ui.hint(&call.text(0, "text")).fill()),
        "caption" => drop(ui.caption(&call.text(0, "text")).fill()),
        "markdown" => {
            if let Some(url) = crate::markdown::show(ui, &call.text(0, "text")) {
                room.acts.push(Act::Open(url));
            }
        }
        "divider" => ui.separator(),
        "space" => ui.space(call.number(0, "size").unwrap_or(8.0).clamp(0.0, 80.0) as f32),
        "button" => {
            let text = call.text(0, "text");
            let button = if call.flag("primary", false) {
                ui.primary(&text)
            } else {
                ui.button(&text)
            };
            return Ok(Value::Bool(button.enabled(on).clicked()));
        }
        "link" => {
            let clicked = text_link(ui, &call.text(0, "text"));
            if clicked && call.arg(1, "url").is_some() {
                let url = call.text(1, "url");
                check::address(&url)?;
                room.acts.push(Act::Open(url));
            }
            return Ok(Value::Bool(clicked));
        }
        "checkbox" | "toggle" => {
            let mut value = call.arg(0, "value").is_some_and(Value::truthy);
            changed = if call.name == "toggle" {
                ui.toggle(&mut value, &label).enabled(on).changed()
            } else {
                ui.checkbox(&mut value, &label).enabled(on).changed()
            };
            if changed {
                call.set(Value::Bool(value));
            }
        }
        "radio" | "chips" | "select" | "tabs" => {
            let (keys, options): (Vec<String>, Vec<String>) = call.options().into_iter().unzip();
            let now = call.text(0, "value");
            let mut at = keys.iter().position(|key| *key == now);
            let hint = call.text(usize::MAX, "hint");
            ui.column_gap(6.0, |ui| {
                above(ui);
                // 还没选的时候，这几个控件用“超出范围”表示
                let mut index = at.unwrap_or(options.len());
                match call.name {
                    "radio" => changed = ui.radio(&mut index, &options).enabled(on).changed(),
                    "chips" => changed = ui.enabled(on, |ui| choices(ui, &mut index, &options)),
                    "tabs" => {
                        let names: Vec<&str> = options.iter().map(String::as_str).collect();
                        changed = ui.tabs(&mut index, &names).changed();
                    }
                    _ => {
                        changed = ui
                            .select_opt(&mut at, &options)
                            .placeholder(&hint)
                            .enabled(on)
                            .fill()
                            .changed();
                        index = at.unwrap_or(options.len());
                    }
                }
                at = Some(index);
            });
            if let Some(chosen) = at.filter(|_| changed).and_then(|at| keys.get(at)) {
                call.set(Value::text(chosen));
            }
        }
        "checks" => {
            let options = call.options();
            let place = |key: &String| options.iter().position(|(k, _)| k == key);
            let mut chosen: Vec<String> = call
                .arg(0, "value")
                .map(|v| v.as_list().iter().map(Value::to_string).collect())
                .unwrap_or_default();
            ui.column_gap(6.0, |ui| {
                above(ui);
                for (at, (key, shown)) in options.iter().enumerate() {
                    let mut value = chosen.contains(key);
                    if ui.keyed(at, |ui| {
                        ui.checkbox(&mut value, shown).enabled(on).changed()
                    }) {
                        changed = true;
                        if value {
                            chosen.push(key.clone());
                        } else {
                            chosen.retain(|c| c != key);
                        }
                    }
                }
            });
            if changed {
                // 按选项的顺序，不按点的顺序
                chosen.sort_by_key(place);
                call.set(Value::list(chosen.iter().map(Value::text).collect()));
            }
        }
        "slider" | "number" => {
            let min = call.number(1, "min").ok_or("min 要写数字")?;
            let max = call.number(2, "max").ok_or("max 要写数字")?;
            if min >= max {
                return Err(format!("{} 的 min 要小于 max", call.name));
            }
            let mut value = call.number(0, "value").unwrap_or(min).clamp(min, max);
            ui.column_gap(6.0, |ui| {
                above(ui);
                changed = if call.name == "slider" {
                    ui.slider(&mut value, min, max).enabled(on).fill().changed()
                } else {
                    ui.number(&mut value, min, max).enabled(on).changed()
                };
            });
            if changed {
                if let Some(step) = call.number(usize::MAX, "step").filter(|s| *s > 0.0) {
                    value = (min + ((value - min) / step).round() * step).clamp(min, max);
                }
                call.set(Value::Number(value));
            }
        }
        "textbox" => {
            let mut text = call.text(0, "value");
            let hint = call.text(usize::MAX, "hint");
            let lines = call
                .number(usize::MAX, "lines")
                .unwrap_or(1.0)
                .clamp(1.0, 12.0) as u16;
            let most = call
                .number(usize::MAX, "max")
                .unwrap_or(500.0)
                .clamp(1.0, 5000.0) as usize;
            ui.column_gap(6.0, |ui| {
                above(ui);
                let field = if lines > 1 {
                    ui.text_area(&mut text, lines)
                } else {
                    ui.input(&mut text)
                };
                changed = field
                    .placeholder(&hint)
                    .max_length(most)
                    .enabled(on)
                    .fill()
                    .changed();
            });
            if changed {
                call.set(Value::text(text));
            }
        }
        "rating" => {
            // 还没打分时控件要给 -1，给 0 会亮一颗星
            let now = call.number(0, "value").unwrap_or(0.0).min(5.0);
            let mut value = if now < 0.5 { -1.0 } else { now };
            ui.row_gap(12.0, |ui| {
                changed = ui.rating(&mut value).enabled(on).changed();
                if !label.is_empty() {
                    ui.hint(&label);
                }
            });
            if changed {
                call.set(Value::Number(value.max(0.0).round()));
            }
        }
        "progress" => {
            let part = call
                .number(0, "value")
                .map(|v| if v > 1.0 { v / 100.0 } else { v });
            ui.progress(part.map(|v| v.clamp(0.0, 1.0))).fill();
        }
        "spinner" => waiting(ui, &call.text(0, "text")),
        "info" | "success" | "warning" | "error" => {
            let (title, text) = (call.text(0, "title"), call.text(1, "text"));
            ui.infobar(&title, &text, severity(call.name)).fill();
        }
        "tag" => {
            let kind = call.text(1, "kind");
            tag(ui, &call.text(0, "text"), &kind);
        }
        "table" => table(ui, call),
        "bars" => bars(ui, call)?,
        "steps" => {
            let items = call
                .arg(0, "items")
                .map(|v| v.as_list().iter().map(Value::to_string).collect::<Vec<_>>())
                .unwrap_or_default();
            let at = call.number(1, "at").unwrap_or(0.0).max(0.0) as usize;
            for (index, item) in items.iter().enumerate() {
                let text = format!("{}. {item}", index + 1);
                match index.cmp(&at) {
                    std::cmp::Ordering::Less => drop(ui.hint(&format!("✓ {item}")).fill()),
                    std::cmp::Ordering::Equal => drop(ui.strong(&text).fill()),
                    std::cmp::Ordering::Greater => drop(ui.hint(&text).fill()),
                }
            }
        }
        "submit" => return submit(ui, room, call, on),
        "send" => {
            check::data(call.arg(0, "data"))?;
            room.outbox = call.arg(0, "data").map(Value::to_json);
        }
        "status" => {
            return Ok(Value::text(match room.sending {
                Sending::Ready => "ready",
                Sending::Busy => "sending",
                Sending::Sent => "sent",
                Sending::Failed(_) => "failed",
            }))
        }
        "results" => {
            room.wants_results = true;
            return Ok(room.results.clone());
        }
        "open" => {
            let url = call.text(0, "url");
            check::address(&url)?;
            room.acts.push(Act::Open(url));
        }
        "copy" => room.acts.push(Act::Copy(call.text(0, "text"))),
        "message" => {
            let kind = severity(&call.text(1, "kind"));
            ui.toast(&call.text(0, "text"), "", kind);
        }
        "close" => room.acts.push(Act::Close),
        "later" => {
            let days = call.number(0, "days").unwrap_or(1.0);
            room.acts.push(Act::Later(days.clamp(0.04, 365.0)));
        }
        "go" => room.acts.push(Act::Go(check::page(&call.text(0, "page"))?)),
        "every" => {
            // 太快了会一直占着处理器
            let gap = call.number(0, "seconds").unwrap_or(1.0).max(0.1);
            let now = ui.now();
            let next = room.timers.entry(call.key).or_insert(now + gap);
            let due = now >= *next;
            if due {
                *next = now + gap;
            }
            ui.refresh_after(*next - now);
            return Ok(Value::Bool(due));
        }
        "elapsed" => {
            return Ok(Value::Number(
                (ui.now() - room.opened.unwrap_or(ui.now())).floor(),
            ))
        }
        other => return Err(format!("这个版本还不支持 {other}")),
    }
    Ok(Value::Bool(changed))
}

fn waiting(ui: &mut Ui, text: &str) {
    ui.row_gap(10.0, |ui| {
        ui.spinner(None).width(20.0).height(20.0);
        if !text.is_empty() {
            ui.hint(text);
        }
    });
}

/// 提交按钮：正在提交、已经提交、没有成功都由它自己显示
fn submit(ui: &mut Ui, room: &mut Room, call: &mut Call, on: bool) -> Result<Value, String> {
    check::data(call.arg(1, "data"))?;
    match &room.sending {
        Sending::Busy => waiting(ui, &t!("正在提交")),
        Sending::Sent => {
            let done = call.text(usize::MAX, "done");
            let done = if done.is_empty() {
                t!("已提交，谢谢！")
            } else {
                done
            };
            ui.infobar(&done, "", Severity::Success).fill();
            return Ok(Value::Bool(room.just_sent));
        }
        Sending::Ready | Sending::Failed(_) => {
            if let Sending::Failed(reason) = &room.sending {
                ui.infobar(&t!("没有提交成功"), reason, Severity::Error)
                    .fill();
            }
            if ui.primary(&call.text(0, "text")).enabled(on).clicked() {
                room.outbox = call.arg(1, "data").map(Value::to_json);
                ui.rebuild();
            }
        }
    }
    Ok(Value::Bool(false))
}

fn table(ui: &mut Ui, call: &Call) {
    let row = |v: &Value| -> Vec<String> { v.as_list().iter().map(Value::to_string).collect() };
    let header = call.arg(usize::MAX, "header").map(row).unwrap_or_default();
    let rows: Vec<Vec<String>> = call
        .arg(0, "rows")
        .map(|v| v.as_list().iter().take(100).map(row).collect())
        .unwrap_or_default();
    let n = rows
        .iter()
        .map(Vec::len)
        .chain([header.len()])
        .max()
        .unwrap_or(0)
        .min(8);
    if n == 0 {
        return;
    }
    ui.grid(&vec![Col::Star(1.0); n], |ui| {
        for cell in header.iter().take(n) {
            ui.strong(cell).fill();
        }
        for row in &rows {
            for at in 0..n {
                ui.text(row.get(at).map_or("", String::as_str)).fill();
            }
        }
    });
}

/// 横条图：投票结果。每条的长度是它占总数的比例
fn bars(ui: &mut Ui, call: &Call) -> Result<(), String> {
    let data = pairs(call.arg(0, "data"))?;
    let marked = call.text(usize::MAX, "highlight");
    let total: f64 = data.iter().map(|(_, n)| n.max(0.0)).sum();
    ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
        for (name, number) in data.iter().take(40) {
            let part = if total > 0.0 {
                number.max(0.0) / total
            } else {
                0.0
            };
            if *name == marked {
                ui.strong(name);
            } else {
                ui.text(name);
            }
            ui.progress(Some(part)).fill();
            ui.hint(&format!("{:.0}%", part * 100.0));
        }
    });
    Ok(())
}

// ───────────────────────────── 小标签 ─────────────────────────────

struct Tag {
    text: String,
    kind: Severity,
    plain: bool,
    rect: fluent::geom::Rect,
}

fn tag(ui: &mut Ui, text: &str, kind: &str) {
    ui.custom(
        || Tag {
            text: String::new(),
            kind: Severity::Info,
            plain: true,
            rect: Default::default(),
        },
        |w| {
            w.text = text.to_owned();
            w.kind = severity(kind);
            w.plain = kind.is_empty();
        },
    );
}

impl Control for Tag {
    fn measure(&mut self, cx: &fluent::ui::Ctx) -> (f32, f32) {
        let width = fluent::app::draw::text_w(cx, &self.text, 12.0, 400);
        (width.ceil() + 16.0, 22.0)
    }
    fn rect(&self) -> fluent::geom::Rect {
        self.rect
    }
    fn set_rect(&mut self, r: fluent::geom::Rect) {
        self.rect = r;
    }
    fn paint(&mut self, cv: &mut fluent::canvas::Canvas, cx: &fluent::ui::Ctx) {
        use fluent::app::draw;
        let (back, ink) = match self.kind {
            _ if self.plain => (
                "SubtleFillColorSecondaryBrush",
                "TextFillColorSecondaryBrush",
            ),
            Severity::Info => (
                "SystemFillColorAttentionBackgroundBrush",
                "SystemFillColorAttentionBrush",
            ),
            Severity::Success => (
                "SystemFillColorSuccessBackgroundBrush",
                "SystemFillColorSuccessBrush",
            ),
            Severity::Warning => (
                "SystemFillColorCautionBackgroundBrush",
                "SystemFillColorCautionBrush",
            ),
            Severity::Error => (
                "SystemFillColorCriticalBackgroundBrush",
                "SystemFillColorCriticalBrush",
            ),
        };
        let r = draw::snap(self.rect, cx.scale);
        draw::fill_rrect(cv, r, 11.0, draw::col(cx, back, 0x1400_0000));
        let ink = draw::col(cx, ink, 0xFF55_5555);
        draw::text_vc(cv, cx, &self.text, r.x + 8.0, r.y, r.h, 12.0, 400, ink);
    }
    fn vis(&self, v: &mut V, _cx: &fluent::ui::Ctx) {
        v.r(self.rect)
            .s(&self.text)
            .u(self.kind as u64)
            .b(self.plain);
    }
}
