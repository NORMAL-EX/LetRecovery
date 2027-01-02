// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 发布前检查公告里的脚本：先看写法，再真的跑几遍——每个按钮都点一次、每个控件都改一次，把只有点了才会出现的错误找出来。
use crate::{split, Call, Error, Host, Machine, Program, Value, HOST_CALLS};

/// 模拟的界面：记下出现过哪些能操作的控件，轮到 `press` 那一个时当作用户操作了它
struct Rehearsal {
    press: Option<u64>,
    seen: Vec<u64>,
    status: &'static str,
    results: Value,
    /// 公告开头 form 里写的名称
    fields: Vec<String>,
}

impl Rehearsal {
    /// 服务器只收 form 里写了的
    fn submits(&self, value: Option<&Value>) -> Result<(), String> {
        data(value)?;
        if self.fields.is_empty() {
            return Err("公告开头没有写 form，服务器不会收".into());
        }
        let Some(Value::Map(map)) = value else {
            return Ok(());
        };
        match map.iter().find(|(key, _)| !self.fields.contains(key)) {
            Some((key, _)) => Err(format!(
                "form 里没有 {key}，只有 {}",
                self.fields.join("、")
            )),
            None => Ok(()),
        }
    }
}

impl Host for Rehearsal {
    fn call(&mut self, call: &mut Call) -> Result<Value, String> {
        let writes = HOST_CALLS.iter().any(|(n, w)| *n == call.name && *w);
        let clicks = matches!(call.name, "button" | "link" | "submit" | "every");
        if writes || clicks {
            self.seen.push(call.key);
        }
        let now = self.press == Some(call.key);
        if writes && now {
            let value = changed(call)?;
            call.set(value);
        } else if writes {
            // 选项写错了，不操作也要发现
            changed(call)?;
        }
        Ok(match call.name {
            "status" => Value::text(self.status),
            "results" => self.results.clone(),
            "elapsed" => Value::Number(12.0),
            "submit" => {
                self.submits(call.arg(1, "data"))?;
                Value::Bool(now)
            }
            "send" => {
                self.submits(call.arg(0, "data"))?;
                Value::None
            }
            "open" => {
                address(&call.text(0, "url"))?;
                Value::None
            }
            "link" => {
                if call.arg(1, "url").is_some() {
                    address(&call.text(1, "url"))?;
                }
                Value::Bool(now)
            }
            "go" => {
                page(&call.text(0, "page"))?;
                Value::None
            }
            _ => Value::Bool(now),
        })
    }
    fn container(
        &mut self,
        _: &mut Call,
        body: &mut dyn FnMut(&mut dyn Host),
    ) -> Result<(), String> {
        body(self);
        Ok(())
    }
}

/// 用户操作以后可能变成的值
fn changed(call: &Call) -> Result<Value, String> {
    let options = || -> Result<Vec<String>, String> {
        let list: Vec<String> = call.options().into_iter().map(|(key, _)| key).collect();
        if list.is_empty() {
            return Err(format!(
                "{} 没有可选的内容，选项要写成列表，如 [\"甲\", \"乙\"]",
                call.name
            ));
        }
        Ok(list)
    };
    Ok(match call.name {
        "checkbox" | "toggle" => Value::Bool(!call.arg(0, "value").is_some_and(Value::truthy)),
        "radio" | "select" | "chips" | "tabs" => Value::text(options()?.last().unwrap()),
        "checks" => Value::list(options()?.iter().map(Value::text).collect()),
        "slider" | "number" => {
            let (min, max) = (call.number(1, "min"), call.number(2, "max"));
            match (min, max) {
                (Some(min), Some(max)) if min < max => Value::Number(max),
                _ => return Err(format!("{} 的 min 要小于 max", call.name)),
            }
        }
        "rating" => Value::Number(4.0),
        _ => Value::text("写一点意见"),
    })
}

/// 提交的内容必须是表：键是字段名
pub fn data(value: Option<&Value>) -> Result<(), String> {
    match value {
        Some(Value::Map(map)) if !map.is_empty() => Ok(()),
        _ => Err("要提交的内容写成 {字段: 值}".into()),
    }
}

/// 只能打开网页，不能打开本机的文件或别的程序
pub fn address(url: &str) -> Result<(), String> {
    let rest = url.strip_prefix("https://").unwrap_or_default();
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let fine = !host.is_empty()
        && !host.contains('@')
        && !url.chars().any(|c| c.is_whitespace() || c.is_control());
    if fine {
        Ok(())
    } else {
        Err(format!("只能打开 https:// 开头的网址，这里是 {url:?}"))
    }
}

/// 软件里的页面
pub const PAGES: [&str; 8] = [
    "home", "install", "backup", "download", "tools", "hardware", "settings", "about",
];

pub fn page(name: &str) -> Result<usize, String> {
    PAGES
        .iter()
        .position(|page| *page == name)
        .ok_or_else(|| format!("没有叫 {name} 的页面，有 {}", PAGES.join("、")))
}

fn app() -> Value {
    Value::map(vec![
        ("version".into(), Value::text("1.0.0.1")),
        ("language".into(), Value::text("zh-CN")),
        ("dark".into(), Value::Bool(false)),
        ("windows".into(), Value::Number(26_200.0)),
        ("now".into(), Value::Number(1_798_719_300.0)),
        ("utc_offset".into(), Value::Number(28_800.0)),
    ])
}

/// 跑一遍；控件改了变量时马上再跑一遍，和真的界面一样
fn pass(machine: &mut Machine, blocks: usize, stage: &mut Rehearsal) -> Result<(), Error> {
    for _ in 0..8 {
        machine.begin(app());
        for block in 0..blocks {
            machine.run(block, stage)?;
        }
        stage.press = None;
        if !machine.take_changed() {
            break;
        }
    }
    Ok(())
}

/// 收集到的结果：每一项都有平均和各选项的人数，脚本取哪一种都不会错
fn sample(fields: &[String]) -> Value {
    let one = Value::from_json(r#"{"average":4.5,"counts":{"5":1}}"#).unwrap_or_default();
    let all = fields
        .iter()
        .map(|name| (name.clone(), one.clone()))
        .collect();
    Value::map(vec![
        ("total".into(), Value::Number(2.0)),
        ("fields".into(), Value::map(all)),
    ])
}

/// `form` 那一行里的名称：`rating 1-5; text 500` → rating、text
pub fn form_fields(line: &str) -> Vec<String> {
    line.split(';')
        .filter_map(|part| part.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// 检查一条公告的正文；`fields` 是开头 form 里写的名称。返回发现的问题；没有问题时是空的
pub fn body(text: &str, fields: &[String]) -> Vec<Error> {
    let (segments, program) = match split(text) {
        Ok(parts) => parts,
        Err(error) => return vec![error],
    };
    let blocks = segments
        .iter()
        .filter(|s| matches!(s, crate::Segment::Script(_)))
        .count();
    let mut problems: Vec<Error> = Vec::new();
    let mut run = |program: &Program, press: Option<u64>, status, results: Value| {
        let mut machine = Machine::new(program.clone(), Vec::new(), 7);
        let mut stage = Rehearsal {
            press: None,
            seen: Vec::new(),
            status,
            results,
            fields: fields.to_vec(),
        };
        let mut result = pass(&mut machine, blocks, &mut stage);
        if result.is_ok() && press.is_some() {
            stage.press = press;
            result = pass(&mut machine, blocks, &mut stage);
        }
        if let Err(error) = result {
            if !problems.contains(&error) {
                problems.push(error);
            }
        }
        stage.seen
    };
    let mut seen = run(&program, None, "ready", Value::None);
    for status in ["sending", "sent", "failed"] {
        run(&program, None, status, sample(fields));
    }
    // 点了以后可能出现新的控件，接着点；最多试两百个
    let mut done = Vec::new();
    while let Some(key) = seen.iter().find(|k| !done.contains(*k)).copied() {
        if done.len() >= 200 {
            break;
        }
        done.push(key);
        seen.extend(run(&program, Some(key), "ready", Value::None));
    }
    problems.sort_by_key(|error| error.line);
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script(source: &str) -> Vec<String> {
        let fields = form_fields("rating 1-5; text 500; from 搜索|朋友推荐");
        body(&format!("```letscript\n{source}\n```\n"), &fields)
            .iter()
            .map(Error::to_string)
            .collect()
    }

    #[test]
    fn a_correct_survey_passes() {
        let source = r#"
state stars = 0
state why = ""
state ways = []
rating(stars)
if stars > 0 and stars < 4 {
    textbox(why, hint: "哪里不好用？", lines: 3, max: 500)
}
checks(ways, ["搜索", "朋友推荐"])
if status() == "sent" { success("谢谢！") }
else { submit("提交", {rating: stars, text: why, from: ways}, enabled: stars > 0) }
if results() != none { text("{results().total} 人") }
"#;
        assert_eq!(script(source), Vec::<String>::new());
    }

    #[test]
    fn mistakes_behind_a_click_are_found() {
        let source =
            "state open_ = false\nif button(\"更多\") { open_ = true }\nif open_ { text(1 + {}) }";
        assert_eq!(script(source).len(), 1);
        assert!(
            script(source)[0].starts_with("第 4 行"),
            "{:?}",
            script(source)
        );
    }

    /// 照着文档写不能出错
    #[test]
    fn every_example_in_the_documentation_works() {
        let doc = include_str!("../../docs/LETSCRIPT.md");
        let fields = form_fields("rating 1-5; text 500; way 搜索|朋友推荐|其他");
        let mut lines = doc.lines().enumerate();
        let mut count = 0;
        while let Some((at, line)) = lines.next() {
            if line != "```letscript" {
                continue;
            }
            let example: Vec<&str> = lines
                .by_ref()
                .map(|(_, line)| line)
                .take_while(|line| *line != "```")
                .collect();
            let text = format!("```letscript\n{}\n```\n", example.join("\n"));
            let problems = body(&text, &fields);
            assert!(
                problems.is_empty(),
                "第 {} 行开始的例子：{problems:?}",
                at + 1
            );
            count += 1;
        }
        assert!(count > 10, "{count}");
    }

    #[test]
    fn wrong_arguments_are_explained() {
        for (source, part) in [
            ("text(\"a\", lines: 3)", "没有叫 lines 的参数"),
            ("text()", "少了参数 text"),
            ("button(\"a\", true)", "要写上名字"),
            ("state a = 0\nslider(a, 5, 5)", "min 要小于 max"),
            ("state a = 0\nradio(a, \"男\")", "写成列表"),
            ("open(\"file:///c:/\")", "https://"),
            ("open(\"https://a@evil.com/\")", "https://"),
            ("submit(\"提交\", 5)", "{字段: 值}"),
            ("submit(\"提交\", {score: 5})", "form 里没有 score"),
            ("go(\"registry\")", "没有叫 registry 的页面"),
        ] {
            let found = script(source).join("\n");
            assert!(found.contains(part), "{source}: {found}");
        }
    }
}
