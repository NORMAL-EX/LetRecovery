// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
use super::*;

/// 把画出来的东西记成一行行文字；`press` 里写着这次点哪个按钮、改哪个控件
#[derive(Default)]
struct Paper {
    lines: Vec<String>,
    press: Vec<(&'static str, Value)>,
    keys: Vec<u64>,
    depth: usize,
}

impl Host for Paper {
    fn call(&mut self, call: &mut Call) -> Result<Value, String> {
        let label = match call.name {
            "button" | "link" | "text" | "submit" => call.text(0, "text"),
            _ => call.text(1, "label"),
        };
        self.keys.push(call.key);
        let pad = "  ".repeat(self.depth);
        let writes = HOST_CALLS.iter().any(|(n, w)| *n == call.name && *w);
        self.lines.push(if writes {
            format!("{pad}{} {label} = {}", call.name, call.text(0, ""))
        } else {
            format!("{pad}{} {label}", call.name)
        });
        let hit = self.press.iter().position(|(name, _)| *name == label);
        Ok(match hit {
            Some(at) if writes => {
                let value = self.press.remove(at).1;
                call.set(value);
                Value::Bool(true)
            }
            Some(at) => self.press.remove(at).1,
            None => Value::Bool(false),
        })
    }
    fn container(
        &mut self,
        call: &mut Call,
        body: &mut dyn FnMut(&mut dyn Host),
    ) -> Result<(), String> {
        let pad = "  ".repeat(self.depth);
        self.lines.push(format!("{pad}{}", call.name));
        self.depth += 1;
        body(self);
        self.depth -= 1;
        Ok(())
    }
}

fn app() -> Value {
    Value::map(vec![
        ("version".into(), Value::text("1.0.0.1")),
        // 2026-12-31 20:15 北京时间
        ("now".into(), Value::Number(1_798_719_300.0)),
        ("utc_offset".into(), Value::Number(28_800.0)),
    ])
}

fn compile(source: &str) -> Result<Program, Error> {
    Program::parse(&[(1, source.to_owned())])
}

fn machine(source: &str) -> Machine {
    Machine::new(compile(source).unwrap(), Vec::new(), 7)
}

fn pass(machine: &mut Machine, press: &[(&'static str, Value)]) -> Result<Vec<String>, Error> {
    let mut paper = Paper {
        press: press.to_vec(),
        ..Paper::default()
    };
    machine.begin(app());
    machine.run(0, &mut paper)?;
    Ok(paper.lines)
}

fn lines(source: &str) -> Vec<String> {
    pass(&mut machine(source), &[]).unwrap()
}

/// 一个算式的结果
fn value(source: &str) -> String {
    let mut m = machine(&format!("state out = {source}"));
    pass(&mut m, &[]).unwrap_or_else(|e| panic!("{source}: {e}"));
    m.state("out").unwrap().to_string()
}

fn failure(source: &str) -> String {
    let result = compile(source)
        .and_then(|program| pass(&mut Machine::new(program, Vec::new(), 1), &[]).map(|_| ()));
    result.unwrap_err().to_string()
}

const RATING: &str = r#"
    state stars = 0
    state reasons = []
    keep done = false
    if done {
        text("谢谢！")
    } else {
        rating(stars, "打几分")
        if stars > 0 && stars <= 3 {
            checks(reasons, "哪里不好", ["慢", "难用"])
        }
        row {
            if button("提交", enabled: stars > 0) { done = true }
        }
    }
"#;

#[test]
fn state_survives_and_the_screen_follows() {
    let mut m = machine(RATING);
    let first = pass(&mut m, &[]).unwrap();
    assert_eq!(first, ["rating 打几分 = 0", "row", "  button 提交"]);
    assert!(!m.take_changed());
    pass(&mut m, &[("打几分", Value::Number(2.0))]).unwrap();
    assert!(m.take_changed());
    let slow = Value::list(vec!["慢".into()]);
    let low = pass(&mut m, &[("哪里不好", slow)]).unwrap();
    assert_eq!(low[1], "checks 哪里不好 = ");
    pass(&mut m, &[("提交", Value::Bool(true))]).unwrap();
    assert_eq!(pass(&mut m, &[]).unwrap(), ["text 谢谢！"]);
    assert_eq!(m.state("reasons").unwrap().to_json(), r#"["慢"]"#);
    // 只有 keep 的存下来，下次打开还在
    assert_eq!(m.kept(), [("done".to_owned(), Value::Bool(true))]);
    let mut again = Machine::new(compile(RATING).unwrap(), m.kept(), 7);
    assert_eq!(pass(&mut again, &[]).unwrap(), ["text 谢谢！"]);
}

#[test]
fn arithmetic_text_and_logic() {
    for (source, expected) in [
        ("1 + 2 * 3 - 4 / 2", "5"),
        ("-7 % 3", "2"),
        ("0.1 + 0.2", "0.3"),
        ("(1 + 2) * 3", "9"),
        (r#""共 {1 + 1} 个{"!"}""#, "共 2 个!"),
        (r#""a" + 1"#, "a1"),
        (r#"2 > 1 && "b" > "a""#, "true"),
        (r#"none ?? "默认""#, "默认"),
        ("0 || 5", "5"),
        ("3 in 1..5", "true"),
        (r#""月" in "一月""#, "true"),
        (r#"if 1 > 2 { "大" } else if 2 > 1 { "小" }"#, "小"),
        (r#"match 3 { 1, 2 => "低", 3 => "中", else => "高" }"#, "中"),
        ("[1, 2, 3].map(x => x * 2).sum()", "12"),
        (r#"[3, 1, 2].sort().join("-")"#, "1-2-3"),
        (r#"["bb", "a"].sort(x => len(x)).first()"#, "a"),
        ("(1..4).filter(n => n % 2 == 0)", "2、4"),
        (r#"{ a: 1, "b c": [2, 3] }["b c"][-1]"#, "3"),
        ("{ a: { b: 5 } }.a.b", "5"),
        (r#"fixed(3.14159, 2) + "/" + percent(0.256)"#, "3.14/26%"),
        ("bytes(1572864)", "1.5 MB"),
        (r#""一二三".length"#, "3"),
        (r#"num("12") + 1"#, "13"),
        ("app.version", "1.0.0.1"),
        ("1_000 + 1", "1001"),
        (r#"replace("a-b-c", "-", "+")"#, "a+b+c"),
    ] {
        assert_eq!(value(source), expected, "{source}");
    }
}

#[test]
fn dates_use_the_local_clock() {
    for (source, expected) in [
        ("date()", "2026-12-31"),
        (r#"date(now(), "M月d日 HH:mm")"#, "12月31日 20:15"),
        ("weekday()", "4"),
        (r#"days_until("2027-02-17")"#, "48"),
        (r#"days_until("2026-12-31")"#, "0"),
        (r#"year("2028-02-29") + month("2028-02-29")"#, "2030"),
    ] {
        assert_eq!(value(source), expected, "{source}");
    }
}

#[test]
fn functions_loops_and_closures() {
    let out = lines(
        r#"
        text(greet("小明"))
        fn greet(name, mark = "！") { "你好，{name}{mark}" }
        fn sum_to(n) {
            let total = 0
            for i in 1..n {
                if i % 2 == 0 { continue }
                if i > 7 { break }
                total += i
            }
            return total
        }
        text(sum_to(100))
        let plus = (a, b) => a + b
        text(plus(1, 2))
        let n = 3
        while n > 0 { n -= 1 }
        text(n)
        for key, item in { a: 1, b: 2 } { text("{key}{item}") }
        for i, item in ["x"] { text("{i}{item}") }
        "#,
    );
    assert_eq!(
        out,
        [
            "text 你好，小明！",
            "text 16",
            "text 3",
            "text 0",
            "text a1",
            "text b2",
            "text 0x"
        ]
    );
}

#[test]
fn values_are_copied_and_places_are_changed() {
    let mut m = machine(
        r#"
        state a = [1, 2]
        state b = a
        state deep = { list: [{ n: 1 }] }
        push(b, 3)
        a.push(9)
        deep.list[0].n = 7
        deep.fresh = "新"
        remove(a, 1)
        "#,
    );
    pass(&mut m, &[]).unwrap();
    assert_eq!(m.state("a").unwrap().to_json(), "[2,9]");
    assert_eq!(m.state("b").unwrap().to_json(), "[1,2,3]");
    let deep = m.state("deep").unwrap().to_json();
    assert_eq!(deep, r#"{"list":[{"n":7}],"fresh":"新"}"#);
}

#[test]
fn controls_in_a_loop_are_told_apart() {
    let source = "for i in 1..3 { button(\"x\") }\nfn b() { button(\"y\") }\nb()\nb()";
    let mut m = machine(source);
    let mut keys = Vec::new();
    for _ in 0..2 {
        let mut paper = Paper::default();
        m.begin(app());
        m.run(0, &mut paper).unwrap();
        keys.push(paper.keys);
    }
    assert_eq!(keys[0], keys[1]);
    let mut unique = keys[0].clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 5);
}

#[test]
fn random_does_not_flicker() {
    let mut m = machine("text(random(1, 100))\ntext(shuffle([1, 2, 3, 4, 5]))");
    let first = pass(&mut m, &[]).unwrap();
    assert_eq!(first, pass(&mut m, &[]).unwrap());
}

#[test]
fn runaway_scripts_are_stopped() {
    for (source, message) in [
        ("while true { }", "停不下来"),
        ("fn f() { f() }\nf()", "套得太多层"),
        ("let s = \"啊\"\nwhile true { s = s + s }", "文字太长"),
        ("let l = [1]\nwhile true { l = l + l }", "列表太长"),
        ("text(1..100000)", "范围太大"),
        ("text(pow(10, 999))", "太大"),
        ("text(1 / 0)", "除以 0"),
    ] {
        let error = failure(source);
        assert!(error.contains(message), "{source}: {error}");
    }
    // 一层层套起来的括号
    let deep = "(".repeat(500) + "1" + &")".repeat(500);
    assert!(failure(&deep).contains("嵌套太多"));
    assert!(failure(&format!("text({}1)", "!".repeat(500))).contains("嵌套太多"));
}

#[test]
fn mistakes_are_explained() {
    for (source, line, message) in [
        ("let a = 1\nbuton(\"x\")", 2, "是不是 button"),
        ("text(a)", 1, "没有叫 a 的变量"),
        ("b = 1", 1, "先用 state 或 let"),
        ("rating(3, \"x\")", 1, "应该是变量"),
        ("if true {\ntext(1)", 2, "少了一个 }"),
        ("let app = 1", 1, "换个名字"),
        ("fn text(a) { a }", 1, "换个名字"),
        ("text(\"abc)", 1, "没有结尾的引号"),
        ("text(\"{a\")", 1, "没有对应的 }"),
        ("let x = 1 2", 1, "一行只写一句"),
        ("text([1] - 1)", 1, "不能用 -"),
        ("fn f(a) { a }\nf(1, 2)", 2, "只有 1 个参数"),
        ("fn f(a) { a }\nf(b: 2)", 2, "没有叫 b 的参数"),
        ("text(@)", 1, "看不懂的符号"),
        ("let l = [1]\nl[5] = 2", 2, "列表只有 1 项"),
    ] {
        let error = failure(source);
        let start = format!("第 {line} 行");
        let good = error.starts_with(&start) && error.contains(message);
        assert!(good, "{source}: {error}");
    }
}

#[test]
fn chinese_punctuation_is_accepted() {
    let source = "let a = [1，2]；text（“共 {len(a)} 个”）";
    assert_eq!(lines(source), ["text 共 2 个"]);
}

#[test]
fn json_is_escaped() {
    let json = Value::map(vec![
        ("a\"".into(), Value::text("行\n\\")),
        ("n".into(), Value::Number(0.5)),
    ]);
    assert_eq!(json.to_json(), "{\"a\\\"\":\"行\\n\\\\\",\"n\":0.5}");
}

#[test]
fn variables_may_share_a_name_with_a_function() {
    let shown =
        lines("state text = \"甲\"\nlet open = true\nif open { text(text) }\ntext(len(text))");
    assert_eq!(shown, ["text 甲", "text 1"]);
    // 变量里放的是函数时，调用的是它
    assert_eq!(
        lines("let upper = t => t + \"!\"\ntext(upper(\"a\"))"),
        ["text a!"]
    );
}

#[test]
fn options_may_show_something_else() {
    struct Seen(Vec<(String, String)>);
    impl Host for Seen {
        fn call(&mut self, call: &mut Call) -> Result<Value, String> {
            self.0 = call.options();
            Ok(Value::text(call.label()))
        }
        fn container(
            &mut self,
            _: &mut Call,
            _: &mut dyn FnMut(&mut dyn Host),
        ) -> Result<(), String> {
            Ok(())
        }
    }
    let options = |source: &str| {
        let mut m = machine(source);
        let mut seen = Seen(Vec::new());
        m.begin(app());
        m.run(0, &mut seen).unwrap();
        seen.0
    };
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let same = [pair("甲", "甲"), pair("乙", "乙")];
    assert_eq!(options("state a = \"\"\nradio(a, [\"甲\", \"乙\"])"), same);
    let two = [pair("甲", "A"), pair("乙", "B")];
    for source in [
        "state a = \"\"\nradio(a, {\"甲\": \"A\", \"乙\": \"B\"})",
        "state a = \"\"\nselect(a, \"Pick\", {\"甲\": \"A\", \"乙\": \"B\"}, hint: \"…\")",
    ] {
        assert_eq!(options(source), two);
    }
}
