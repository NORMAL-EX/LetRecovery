// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 发布公告前检查脚本：`letscript check 文件.md…`。有问题时逐条说明并以非 0 退出。
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let files = match arguments.split_first() {
        Some((command, files)) if command == "check" && !files.is_empty() => files,
        _ => {
            eprintln!("用法：letscript check 文件.md…");
            return ExitCode::from(2);
        }
    };
    let mut bad = 0;
    for file in files {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("{file}: {error}");
                bad += 1;
                continue;
            }
        };
        let (text, skipped, form) = without_settings(&text);
        for mut problem in letscript::check::body(text, &form) {
            problem.line += skipped;
            eprintln!("{file}: {problem}");
            bad += 1;
        }
    }
    if bad > 0 {
        eprintln!("{bad} 处问题");
        return ExitCode::FAILURE;
    }
    println!("{} 个文件没有问题", files.len());
    ExitCode::SUCCESS
}

/// 去掉开头 `---` 之间的设置。返回 (正文, 去掉了几行, form 里的名称)；报的行号要是文件里的
fn without_settings(text: &str) -> (&str, u32, Vec<String>) {
    let text = text.trim_start_matches('\u{feff}');
    let mut form = Vec::new();
    if !text.starts_with("---") {
        return (text, 0, form);
    }
    let mut at = 0;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        at += line.len();
        if index > 0 && line.trim() == "---" {
            return (&text[at..], index as u32 + 1, form);
        }
        if let Some(value) = line.strip_prefix("form:") {
            form = letscript::check::form_fields(value);
        }
    }
    (text, 0, Vec::new())
}
