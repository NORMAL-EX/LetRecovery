// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 多语言：界面文字一律以简体中文原文为键，经正常端的翻译函数（`utils::i18n::translate`）取译文，
//! 与经典界面共用 `assets/release/lang` 里的五个语言包；繁体中文、定制版改名也由那里处理。
//!
//! FluentRS 自己会翻译少量文字（导航标题、开关的“开 / 关”、表格空白提示、输入框右键菜单）。
//! [`sync_fluent`] 把这些文字按当前语言做成一个语言包交给 FluentRS，两边始终一致。
use std::sync::RwLock;

type Translator = Box<dyn Fn(&str) -> String + Send + Sync>;

static TRANSLATOR: RwLock<Option<Translator>> = RwLock::new(None);
static LANGUAGE: RwLock<String> = RwLock::new(String::new());

/// 设置翻译函数；不设置时显示原文
pub fn set_translator(f: impl Fn(&str) -> String + Send + Sync + 'static) {
    *TRANSLATOR.write().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
}

/// 记录当前语言代码（日期格式按它选择）
pub fn set_language_code(code: &str) {
    *LANGUAGE.write().unwrap_or_else(|e| e.into_inner()) = code.to_string();
}

pub fn language_code() -> String {
    let code = LANGUAGE.read().unwrap_or_else(|e| e.into_inner()).clone();
    if code.is_empty() {
        "zh-CN".into()
    } else {
        code
    }
}

/// 一选好语言就接上译文。主窗口之外的小窗口（启动前的提示、使用密码、意外退出的提示）比主窗口先出现，等不到它来接。
/// 调用时不能拿着 `translate` 要用的锁：生成界面库的语言包时会马上回头来查
pub fn connect(translate: fn(&str) -> String, code: &str) {
    set_translator(translate);
    set_language_code(code);
    sync_fluent(&[]);
}

/// 翻译；没有译文时返回原文
pub fn tr(text: &str) -> String {
    match &*TRANSLATOR.read().unwrap_or_else(|e| e.into_inner()) {
        Some(f) => f(text),
        None => text.to_string(),
    }
}

/// 先翻译模板，再把译文里的 `{}` 依次换成参数（与正常端 `tr!` 的规则相同）
pub fn tr_args(text: &str, args: &[String]) -> String {
    let t = tr(text);
    let mut out = String::with_capacity(t.len() + 16);
    let mut rest = t.as_str();
    let mut it = args.iter();
    while let Some(p) = rest.find("{}") {
        out.push_str(&rest[..p]);
        match it.next() {
            Some(a) => out.push_str(a),
            None => out.push_str("{}"),
        }
        rest = &rest[p + 2..];
    }
    out.push_str(rest);
    out
}

/// `t!("原文")`、`t!("模板 {}", 参数)`
#[macro_export]
macro_rules! t {
    ($text:expr) => { $crate::i18n::tr($text) };
    ($text:expr, $($arg:expr),+ $(,)?) => { $crate::i18n::tr_args($text, &[$(format!("{}", $arg)),+]) };
}

/// FluentRS 内部会经 `fluent::i18n::tr` 翻译的文字（库源码中的全部中文界面字面量）
const FLUENT_BUILTIN: &[&str] = &[
    "开",
    "关",
    "暂无数据",
    "全选",
    "剪切",
    "复制",
    "恢复",
    "撤消",
    "粘贴",
    "未选择",
    // 界面函数一直出错时的说明（app/root.rs 的 failed_page）
    "界面出错了",
    "原因已写进日志。正在进行的任务不受影响。",
    "重试",
];

/// 按当前语言给 FluentRS 生成语言包：内置文字 + 导航标题（`titles` 为原文）
pub fn sync_fluent(titles: &[&str]) {
    let mut json = String::from("{\"language\":\"LetRecovery\",\"author\":\"\",\"data\":{");
    let mut first = true;
    for key in FLUENT_BUILTIN.iter().chain(titles.iter()) {
        if !first {
            json.push(',');
        }
        first = false;
        push_json_str(&mut json, key);
        json.push(':');
        push_json_str(&mut json, &tr(key));
    }
    json.push_str("}}");
    // 每种语言一个语言包代码：换语言时代码变了，FluentRS 才会换导航栏等处已经显示的文字
    let code = format!("lr-{}", language_code());
    if fluent::i18n::add(&code, &json).is_ok() {
        fluent::i18n::set_language(&code);
        fluent::i18n::refresh();
    }
}

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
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

/// 按当前语言写日期（关于页的到期日等）
pub fn format_date(year: i32, month: u8, day: u8) -> String {
    let lang = language_code();
    let m = month.clamp(1, 12) as usize - 1;
    match lang.split('-').next().unwrap_or("") {
        "en" => {
            const M: [&str; 12] = [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ];
            format!("{} {}, {}", M[m], day, year)
        }
        "de" => {
            const M: [&str; 12] = [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ];
            format!("{}. {} {}", day, M[m], year)
        }
        "fr" => {
            const M: [&str; 12] = [
                "janvier",
                "février",
                "mars",
                "avril",
                "mai",
                "juin",
                "juillet",
                "août",
                "septembre",
                "octobre",
                "novembre",
                "décembre",
            ];
            format!(
                "{} {} {}",
                if day == 1 {
                    "1er".to_string()
                } else {
                    day.to_string()
                },
                M[m],
                year
            )
        }
        "ko" => format!("{}년 {}월 {}일", year, month, day),
        _ => format!("{}年{}月{}日", year, month, day),
    }
}

/// 时长（时间差提示用）：取最大的单位，按当前语言的翻译模板写
pub fn format_span(ms: i64) -> String {
    let s = (ms.unsigned_abs() / 1000).max(1);
    if s < 60 {
        t!("{} 秒", s)
    } else if s < 3600 {
        t!("{} 分钟", s / 60)
    } else if s < 86_400 {
        t!("{} 小时", s / 3600)
    } else if s < 86_400 * 365 {
        t!("{} 天", s / 86_400)
    } else {
        t!("{} 年", s / (86_400 * 365))
    }
}

/// 字节数（下载进度）
pub fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{} {}", b, UNITS[0])
    } else {
        format!("{:.1} {}", v, UNITS[u])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn args_fill_in_order() {
        assert_eq!(
            tr_args("已用 {} / {}", &["1".into(), "2".into()]),
            "已用 1 / 2"
        );
        assert_eq!(tr_args("{} 与 {}", &["a".into()]), "a 与 {}");
    }
    #[test]
    fn json_escapes_controls() {
        let mut s = String::new();
        push_json_str(&mut s, "a\"b\\c\n");
        assert_eq!(s, "\"a\\\"b\\\\c\\n\"");
    }
    #[test]
    fn bytes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024 * 1024), "5.0 GB");
    }
}

/// 本包里真正参与编译的源文件：从 lib.rs 起顺着 `mod` 声明找。目录里留着的旧文件（例如新包解压覆盖到旧目录时，
/// 已经删掉的模块）不算，免得检查到早就不用的代码
#[cfg(test)]
pub(crate) fn crate_sources() -> Vec<std::path::PathBuf> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = vec![src.join("lib.rs")];
    let mut next = 0;
    while next < found.len() {
        let text = std::fs::read_to_string(&found[next]).unwrap();
        next += 1;
        let mut path = None;
        for line in text.lines().map(str::trim) {
            if let Some(file) = line.strip_prefix("#[path = \"") {
                path = file.split('"').next().map(str::to_owned);
                continue;
            }
            let declared = line
                .trim_start_matches("pub(crate) ")
                .trim_start_matches("pub ")
                .strip_prefix("mod ")
                .and_then(|name| name.strip_suffix(';'));
            if let Some(name) = declared {
                let file = src.join(path.take().unwrap_or_else(|| format!("{name}.rs")));
                if file.is_file() && !found.contains(&file) {
                    found.push(file);
                }
            }
            if !line.starts_with("#[") && !line.starts_with("//") {
                path = None;
            }
        }
    }
    found
}

#[cfg(test)]
mod coverage_tests {
    /// 新界面和它在 desktop 里的后端：写在 `t!` / `tr!` / `tr_args` 里的原文，五个语言文件都要有译文。
    /// 防止再出现“换成别的语言后还有几处是中文”。只看字面量；`{}` 占位的模板也按原文比对
    #[test]
    fn every_new_ui_text_is_translated() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut sources: Vec<std::path::PathBuf> = super::crate_sources()
            .into_iter()
            // 本文件只有测试用的文字，下面的标记也会匹配到自己
            .filter(|p| !p.ends_with("i18n.rs"))
            .collect();
        assert!(sources.len() > 30, "只找到 {} 个源文件", sources.len());
        for f in [
            "next_backend.rs",
            "next_install.rs",
            "next_demo.rs",
            "next_home.rs",
            "next_search.rs",
            "next_software.rs",
            "core/installed_apps.rs",
            "core/image_finder.rs",
            "core/partition_map.rs",
            "core/software_install_location.rs",
            "core/smart_location.rs",
        ] {
            sources.push(root.join("desktop/src").join(f));
        }
        // 安装程序与主程序共用语言文件
        for f in ["integration.rs", "main.rs", "ui.rs"] {
            sources.push(root.join("setup/src").join(f));
        }
        let mut keys = std::collections::BTreeSet::new();
        // 系统优化、清理 C 盘的分组名（GROUPS 数组里的原文）
        for f in ["optimization_tweaks.rs", "disk_cleanup.rs"] {
            let path = root.join("desktop/src/core").join(f);
            let text = std::fs::read_to_string(&path).unwrap();
            if let Some(i) = text.find("pub const GROUPS") {
                let block = &text[i..i + text[i..].find("];").unwrap()];
                for part in block.split('"').skip(1).step_by(2) {
                    keys.insert(part.to_string());
                }
            }
            sources.push(path);
        }
        for path in &sources {
            let text = std::fs::read_to_string(path).unwrap();
            // t! / tr! / tr_args，系统优化项与清理项目的文字（label、detail、warning），工具卡片的标题与说明
            // （=> ""）、按钮文字（Direct / Modal）
            for marker in [
                "t!(",
                "tr!(",
                "tr_args(",
                "label: ",
                "detail: ",
                "warning: ",
                "=> ",
                "Direct(",
                "Modal(",
            ] {
                for (i, _) in text.match_indices(marker) {
                    // 只认独立的宏名（跳过 format!( 这类以 t!( 结尾的名字）
                    let before = text[..i].chars().next_back();
                    if marker.ends_with('(')
                        && before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                    {
                        continue;
                    }
                    // 文字太长时 rustfmt 会换行，引号可能在下一行
                    let rest = text[i + marker.len()..].trim_start();
                    let Some(rest) = rest.strip_prefix('"') else {
                        continue;
                    };
                    let Some(end) = find_end(rest) else { continue };
                    let key = unescape(&rest[..end]);
                    if key.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                        keys.insert(key);
                    }
                }
            }
        }
        // 测试里刻意构造的模板、注释示例
        for skip in ["原文", "模板 {}", "已用 {} / {}", "{} 与 {}"] {
            keys.remove(skip);
        }
        assert!(keys.len() > 300, "只找到 {} 条原文，扫描有问题", keys.len());
        for code in ["en-US", "de-DE", "fr-FR", "ja-JP", "ko-KR"] {
            let path = root.join(format!("assets/release/lang/{code}.json"));
            let json = std::fs::read_to_string(&path).unwrap();
            let missing: Vec<&String> = keys
                .iter()
                .filter(|k| !json.contains(&format!("\"{}\":", escape_json(k))))
                .collect();
            assert!(
                missing.is_empty(),
                "{code} 缺少 {} 条译文：{missing:?}",
                missing.len()
            );
        }
    }

    /// 字面量的结尾（跳过转义的引号）
    fn find_end(s: &str) -> Option<usize> {
        let mut escaped = false;
        for (i, c) in s.char_indices() {
            match c {
                '\\' if !escaped => escaped = true,
                '"' if !escaped => return Some(i),
                _ => escaped = false,
            }
        }
        None
    }

    fn unescape(raw: &str) -> String {
        let mut out = String::new();
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            }
        }
        out
    }

    fn escape_json(s: &str) -> String {
        let mut out = String::new();
        super::push_json_str(&mut out, s);
        out.trim_matches('"').to_string()
    }
}
