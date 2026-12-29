//! Automatic diagnostic feedback shared by the desktop and PE clients.
//!
//! The compatibility protocol is a bounded, redacted projection. Keep the
//! original local log intact. A business terminal outranks observer failures.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

pub const PROTOCOL: u16 = 2;
pub const MAX_LINE_BYTES: usize = 1500;
pub const MAX_ERRORS: usize = 12;
pub const MAX_WARNINGS: usize = 10;
pub const MAX_ENVIRONMENT: usize = 40;
/// 失败前的上下文行数和总字节上限：足够结合前后步骤判断原因，又不会把整份日志传上去。
pub const MAX_CONTEXT: usize = 80;
pub const MAX_CONTEXT_BYTES: usize = 48 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeedbackReport {
    pub protocol: u16,
    pub client_version: String,
    pub stage: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub environment: Vec<String>,
    /// 失败前的最近日志（含 INFO），按时间顺序；不含环境行和反馈自身的日志。
    #[serde(default)]
    pub context: Vec<String>,
    /// 客户端本地去重用；服务端会按自己的规则重新计算签名，不信任这个值。
    pub fingerprint: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Error,
    Warn,
    Other,
}

fn prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn pattern(cell: &'static OnceLock<regex::Regex>, source: &str) -> &'static regex::Regex {
    cell.get_or_init(|| regex::Regex::new(source).expect("static feedback pattern"))
}

fn limited(text: &str, bytes: usize) -> String {
    if text.len() <= bytes {
        return text.to_owned();
    }
    // The suffix counts toward the wire limit, measured in UTF-8 bytes.
    format!("{}…", prefix(text, bytes.saturating_sub('…'.len_utf8())))
}

/// A public view of a complete log record, never a modified local record.
pub fn sanitize_line(line: &str) -> Option<String> {
    static URL: OnceLock<regex::Regex> = OnceLock::new();
    if line.to_ascii_uppercase().contains("PRIVATE KEY") {
        return None;
    }
    let text = crate::operation::redact_log_text(line)
        .replace("[BITLOCKER-RECOVERY-KEY-REDACTED]", "[恢复密钥]");
    let text = pattern(&URL, r#"(?i)https?://[^\s<>"']+"#).replace_all(&text, "[URL]");
    Some(limited(&text, MAX_LINE_BYTES))
}

#[derive(Clone, Copy)]
struct Record<'a> {
    line: &'a str,
    message: &'a str,
    level: Level,
    event: &'a str,
}

impl<'a> Record<'a> {
    fn parse(line: &'a str) -> Self {
        // Anchor the severity and event. Text quoted by a tool cannot start a
        // run or claim a terminal by containing the words ERROR or event=.
        static HEADER: OnceLock<regex::Regex> = OnceLock::new();
        let header = pattern(
            &HEADER,
            r"^\u{feff}?(?:\[[0-9][0-9:.TZ+ /-]*\]|[0-9][0-9:.T+-]*Z)\s+(INFO|WARN|ERROR|DEBUG|TRACE)\s+",
        );
        let (level, body) = if let Some(m) = header.captures(line) {
            let level = match &m[1] {
                "ERROR" => Level::Error,
                "WARN" => Level::Warn,
                _ => Level::Other,
            };
            (level, &line[m.get(0).unwrap().end()..])
        } else {
            (Level::Other, line)
        };
        let mut message = body;
        if body.len() != line.len() {
            if let Some((target, rest)) = body.split_once(' ') {
                if target.ends_with(':')
                    || (line.trim_start_matches('\u{feff}').starts_with('[')
                        && !target.contains('=')
                        && !target.starts_with('['))
                {
                    message = rest.trim_start();
                    if let Some((location, rest)) = message.split_once(": ") {
                        if location.contains(".rs:") {
                            message = rest;
                        }
                    }
                }
            }
        }
        let event = message
            .strip_prefix("event=")
            .and_then(|rest| rest.split_ascii_whitespace().next())
            .unwrap_or("");
        Self {
            line,
            message,
            level,
            event,
        }
    }

    fn field(&self, name: &str) -> Option<&'a str> {
        self.message
            .split_ascii_whitespace()
            .take_while(|word| !word.starts_with("cause="))
            .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
    }

    fn runtime_start(self) -> bool {
        self.event == "runtime.start"
            || [
                "LetRecovery 启动中",
                "LetRecovery PE 启动",
                "LetRecovery starting",
                "LetRecovery PE starting",
                "[诊断环境] 软件版本",
                "[诊断环境] PE 程序",
                "[Environment] Software version",
            ]
            .iter()
            .any(|s| self.message.trim_start_matches(['=', ' ']).starts_with(s))
    }
    fn environment(self) -> bool {
        session_environment(&self)
            || matches!(self.event, "install.snapshot" | "image.capacity_planned")
    }
    fn observer(self) -> bool {
        self.event.starts_with("diagnostics.")
            || self.event.starts_with("feedback.")
            || self.message.contains("LR_LOG_BARRIER_")
            || [
                "[FEEDBACK]",
                "[DIAGNOSTIC UI]",
                "[INSTALL LOG]",
                "[CHECKPOINT]",
                "[PE INSTALL] terminal_outcome=",
                "[CI AUTOMATION] terminal=",
            ]
            .iter()
            .any(|s| self.message.starts_with(s))
    }
}

/// 跨版本、跨机器稳定的错误签名：去掉时间戳、源码行号、GUID、长数字和盘符后取哈希。
pub fn fingerprint(line: &str) -> String {
    static LOCATION: OnceLock<regex::Regex> = OnceLock::new();
    static GUID: OnceLock<regex::Regex> = OnceLock::new();
    static HEX: OnceLock<regex::Regex> = OnceLock::new();
    static NUMBER: OnceLock<regex::Regex> = OnceLock::new();
    static DRIVE: OnceLock<regex::Regex> = OnceLock::new();
    let text = pattern(
        &LOCATION,
        r"^\S+Z\s+(?:ERROR|WARN)\s+\S+:\s+\S+\.rs:\d+:\s*",
    )
    .replace(line, "");
    let text = pattern(
        &GUID,
        r"\{?[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}\}?",
    )
    .replace_all(&text, "{GUID}");
    let text = pattern(&HEX, r"\b[0-9A-Fa-f]{16,}\b").replace_all(&text, "<hex>");
    let text = pattern(&NUMBER, r"\d{5,}").replace_all(&text, "<n>");
    let text = pattern(&DRIVE, r"\b[A-Za-z]:\\").replace_all(&text, "?:\\");
    let digest = Sha256::digest(text.trim().as_bytes());
    digest
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Keep complete source records until the final projection. Buffered work is
/// bounded even if the input contains many thousands of failed package lines.
fn push_last<'a>(rows: &mut std::collections::VecDeque<&'a str>, row: &'a str, max: usize) {
    if rows.len() == max {
        rows.pop_front();
    }
    rows.push_back(row);
}

fn newest_run(text: &str) -> &str {
    let mut start = text.len();
    for raw in text.split_inclusive('\n').rev() {
        start -= raw.len();
        if Record::parse(raw.trim_end_matches(['\r', '\n'])).runtime_start() {
            break;
        }
    }
    &text[start..]
}

// The desktop records the selected image and target before planning, then the
// executor starts. A rejected plan can fail without ever reaching install.started.
// Keep that pair together; never inherit an earlier task's image or capacity plan.
fn task_start(run: &str, active: impl Fn(&Record<'_>) -> bool) -> usize {
    let mut offset = 0;
    let mut start = 0;
    let mut pending_image = false;
    for raw in run.split_inclusive('\n') {
        let record = Record::parse(raw.trim_end_matches(['\r', '\n']));
        if active(&record) {
            match record.event {
                "install.snapshot" if record.field("mode").is_some() => {
                    start = offset;
                    pending_image = true;
                }
                "install.started" if pending_image => pending_image = false,
                "install.started" | "backup.started" | "task.started" => {
                    start = offset;
                    pending_image = false;
                }
                "install.failed" | "install.completed" | "install.cancelled" => {
                    pending_image = false
                }
                _ => {}
            }
        }
        offset += raw.len();
    }
    start
}

fn session_environment(record: &Record<'_>) -> bool {
    matches!(record.event, "runtime.start" | "device.snapshot")
        || record.message.starts_with("[诊断环境]")
        || record.message.starts_with("[Environment]")
}

/// Build protocol 2 from the current run only. A merged log may retain the
/// preceding desktop environment but never borrows its errors for WinPE.
pub fn build_report(log: &str, client_version: &str, stage: &str) -> Option<FeedbackReport> {
    use std::collections::VecDeque;
    let restricted = crate::operation::restrict_private_blocks(log);
    let log = restricted.as_ref();
    let (paired, current) = match log.rsplit_once("===== LetRecovery WinPE log =====") {
        Some((desktop, pe)) if !pe.trim().starts_with("[not available") => {
            (Some(newest_run(desktop)), pe)
        }
        Some((desktop, _)) => (None, desktop),
        None => (None, log),
    };
    let run = newest_run(current);
    let run_id = run
        .lines()
        .next()
        .and_then(|line| Record::parse(line).field("run_id"));
    let active = |record: &Record<'_>| {
        record.field("visibility") != Some("local")
            && !record.observer()
            && !matches!((run_id,record.field("run_id")),(Some(a),Some(b)) if a!=b)
    };
    let from = task_start(run, active);
    let mut primary = None;
    let mut legacy = None;
    let mut offset = from;
    for raw in run[from..].split_inclusive('\n') {
        let record = Record::parse(raw.trim_end_matches(['\r', '\n']));
        let index = offset;
        offset += raw.len();
        if !active(&record) {
            continue;
        }
        match record.event {
            "install.completed" | "install.cancelled" | "backup.completed" | "backup.cancelled"
            | "task.completed" | "task.cancelled" => {
                primary = None;
                legacy = None;
            }
            "install.failed" | "backup.failed" | "task.failed" | "workflow.failed" => {
                primary = Some((index, record))
            }
            _ if record.level == Level::Error && !record.environment() => {
                legacy = Some((index, record))
            }
            _ => {}
        }
    }
    let (end, failure) = primary.or(legacy)?;
    let mut errors = VecDeque::new();
    let mut warnings = VecDeque::new();
    let mut environment = VecDeque::new();
    let mut context = VecDeque::new();
    if let Some(desktop) = paired {
        let public = |r: &Record<'_>| r.field("visibility") != Some("local") && !r.observer();
        let split = task_start(desktop, public);
        for record in desktop[..split]
            .lines()
            .map(Record::parse)
            .filter(session_environment)
            .chain(
                desktop[split..]
                    .lines()
                    .map(Record::parse)
                    .filter(|r| r.environment()),
            )
            .filter(public)
        {
            push_last(&mut environment, record.line, MAX_ENVIRONMENT / 2);
        }
    }
    for record in run[..from]
        .lines()
        .map(Record::parse)
        .filter(&active)
        .filter(session_environment)
    {
        push_last(&mut environment, record.line, MAX_ENVIRONMENT);
    }
    for record in run[from..end].lines().map(Record::parse).filter(&active) {
        if record.environment() {
            push_last(&mut environment, record.line, MAX_ENVIRONMENT);
            continue;
        }
        if record.line.trim().is_empty() {
            continue;
        }
        push_last(&mut context, record.line, MAX_CONTEXT);
        match record.level {
            Level::Error => push_last(&mut errors, record.line, MAX_ERRORS - 1),
            Level::Warn => push_last(&mut warnings, record.line, MAX_WARNINGS),
            Level::Other => {}
        }
    }
    let project = |rows: VecDeque<&str>| {
        rows.into_iter()
            .filter_map(sanitize_line)
            .collect::<Vec<_>>()
    };
    let mut context = project(context);
    let mut size = context.iter().map(String::len).sum::<usize>();
    while size > MAX_CONTEXT_BYTES {
        size -= context.remove(0).len();
    }
    let mut errors = project(errors);
    let root = sanitize_line(failure.line)?;
    let fingerprint = match (failure.event, failure.field("code")) {
        ("install.failed" | "backup.failed" | "task.failed" | "workflow.failed", Some(code)) => {
            fingerprint(&format!(
                "{} {} {code}",
                failure.event,
                failure.field("phase").unwrap_or("unknown")
            ))
        }
        _ => fingerprint(&root),
    };
    errors.push(root);
    Some(FeedbackReport {
        protocol: PROTOCOL,
        client_version: client_version.into(),
        stage: stage.into(),
        errors,
        warnings: project(warnings),
        environment: project(environment),
        context,
        fingerprint,
    })
}

/// Use exactly the same root cause for the human summary and the wire report.
pub fn failure_summary(log: &str) -> Option<String> {
    build_report(log, "", "")?.summary()
}

impl FeedbackReport {
    pub fn summary(&self) -> Option<String> {
        let text = Record::parse(self.errors.last()?).message.trim();
        (!text.is_empty()).then(|| limited(text, 600))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "2026-10-28T01:00:00.000000Z  INFO LetRecovery: main.rs:1: LetRecovery 启动中...\n\
2026-10-28T01:00:01.000000Z ERROR LetRecovery::x: x.rs:9: an older run failed\n\
2026-10-29T01:17:10.000000Z  INFO LetRecovery: main.rs:1: LetRecovery 启动中...\n\
2026-10-29T01:17:10.100000Z  INFO LetRecovery: main.rs:2: [诊断环境] 镜像: file=C:\\Users\\alice\\Downloads\\win.iso\n\
2026-10-29T01:17:11.000000Z  INFO LetRecovery: main.rs:3: unlock with password=hunter2\n\
2026-10-29T01:17:12.000000Z  WARN LetRecovery::p: p.rs:21: [BOOT PCA] 读取 SecureBoot 失败\n\
2026-10-29T01:17:12.500000Z ERROR LetRecovery::w: window.rs:12131: phase X failed: key 111111-222222-333333-444444-555555-666666-777777-888888\n\
2026-10-29T01:17:13.000000Z  WARN LetRecovery::w: window.rs:13759: [FEEDBACK] previous upload failed\n";

    #[test]
    fn report_keeps_only_the_last_run_and_strips_personal_data() {
        let report = build_report(LOG, "v2026.10.29", "normal").unwrap();
        assert_eq!(report.protocol, PROTOCOL);
        assert_eq!(report.errors.len(), 1);
        assert!(report.errors[0].contains("[恢复密钥]"));
        assert!(!report.errors[0].contains("111111"));
        assert_eq!(report.warnings.len(), 1);
        assert!(!report.warnings[0].contains("[FEEDBACK]"));
        assert_eq!(report.environment.len(), 1);
        assert!(report.environment[0].contains("%USERPROFILE%\\Downloads"));
        assert!(!report.environment[0].contains("alice"));
        let json = serde_json::to_string(&report).unwrap();
        assert!(!json.contains("hunter2"));
        assert!(!json.contains("older run"));
    }

    #[test]
    fn fingerprint_ignores_line_numbers_and_drive_letters() {
        assert_eq!(
            fingerprint("2026-10-29T01:00:00Z ERROR LetRecovery::w: window.rs:12131: canonicalize D:\\a.wim"),
            fingerprint("2026-10-30T02:00:00Z ERROR LetRecovery::w: window.rs:12125: canonicalize E:\\a.wim")
        );
    }

    #[test]
    fn logs_without_errors_produce_no_report() {
        assert!(
            build_report("2026-10-29T01:00:00Z  INFO a: b.rs:1: ok\n", "v1", "normal").is_none()
        );
    }

    #[test]
    fn mixed_log_uses_current_pe_primary_and_keeps_paired_desktop_environment() {
        let log=format!("{LOG}===== LetRecovery WinPE log =====\r\n\
            [2026-12-21T12:34:56.123Z] INFO pe LetRecovery PE 启动\n\
            [2026-12-21T12:34:56.124Z] ERROR pe previous PE failure\n\
            [2026-12-29T12:34:56.122Z] INFO pe event=runtime.start endpoint=pe run_id=R2\n\
            [2026-12-29T12:34:56.123Z] INFO pe event=device.snapshot extent_bytes=9007199254740993\n\
            [2026-12-29T12:34:56.124Z] ERROR pe event=install.failed phase=apply code=image_write win32=5 run_id=R2\n\
            [2026-12-29T12:34:56.125Z] ERROR pe event=install.failed phase=boot code=later run_id=R1\n\
            [2026-12-29T12:34:56.126Z] ERROR pe [INSTALL LOG] disk unavailable\n\
            [2026-12-29T12:34:56.127Z] ERROR pe [FEEDBACK] upload failed");
        let report = build_report(&log, "v1", "pe").unwrap();
        assert_eq!(report.errors.len(), 1);
        assert!(report
            .environment
            .iter()
            .any(|s| s.contains("9007199254740993")));
        assert!(report
            .environment
            .iter()
            .any(|s| s.contains("%USERPROFILE%")));
        assert!(failure_summary(&log)
            .unwrap()
            .starts_with("event=install.failed phase=apply code=image_write win32=5"));
        assert!(build_report(&format!("{log}\nevent=install.started"), "v1", "pe").is_none());
    }

    #[test]
    fn old_pe_format_and_repeated_attempts_do_not_reuse_an_older_failure() {
        let log = "[2026-12-21T00:00:00Z] INFO pe ===== LetRecovery PE 启动 =====\r\n\
            [2026-12-21T00:00:01Z] ERROR pe old error\r\n\
            [2026-12-22T00:00:00Z] INFO pe ===== LetRecovery PE 启动 =====\r\n\
            [2026-12-22T00:00:01Z] WARN pe setup retry\r\n\
            [2026-12-22T00:00:02Z] ERROR pe actual error\r\n\
            [2026-12-22T00:00:03Z] ERROR pe [PE INSTALL] terminal_outcome=failed";
        assert_eq!(failure_summary(log).as_deref(), Some("actual error"));
        let report = build_report(log, "v1", "pe").unwrap();
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(report.errors.len(), 1);
        for stop in ["install.cancelled", "install.completed", "runtime.start"] {
            assert!(build_report(&format!("{log}\nevent={stop}\n"), "v1", "pe").is_none());
        }
    }

    #[test]
    fn repeated_tasks_keep_the_new_image_but_not_previous_attempts_or_old_failures() {
        let previous = "event=runtime.start endpoint=desktop\nevent=device.snapshot source=firmware\n\
            event=install.snapshot mode=direct index=OLD\nevent=install.snapshot role=target disk=OLD\n\
            event=install.started\nevent=image.capacity_planned available=OLD\n\
            event=install.failed phase=apply code=OLD\n";
        let fresh = "event=install.snapshot mode=via_pe index=NEW\nevent=install.snapshot role=target disk=NEW\n";
        for suffix in ["event=install.failed phase=preflight code=plan", "event=install.started\nevent=install.failed phase=apply code=image", "event=install.started\n===== LetRecovery WinPE log =====\nevent=runtime.start endpoint=pe\nevent=install.started\nevent=install.failed phase=boot code=bcd"] {
            let report = build_report(&format!("{previous}{fresh}{suffix}"), "v1", "normal").unwrap();
            let json = serde_json::to_string(&report).unwrap();
            assert!(!json.contains("OLD"));
            assert!(json.contains("source=firmware") && json.contains("disk=NEW") && json.contains("index=NEW"));
        }
        let backup = build_report(
            &format!("{previous}event=backup.started\nevent=backup.failed code=b"),
            "v1",
            "normal",
        )
        .unwrap();
        assert!(!serde_json::to_string(&backup).unwrap().contains("OLD"));
    }

    #[test]
    fn byte_limits_include_ellipsis_and_context_never_splits_a_utf8_scalar() {
        let row = "🧪测".repeat(402);
        let mut log = "event=runtime.start endpoint=desktop\n".to_string();
        for i in 0..160 {
            log.push_str(&format!("2026-12-29T01:00:00Z WARN app: {i} {row}\n"));
        }
        log.push_str(&format!(
            "event=install.failed phase=apply code=apply_wim cause={row}"
        ));
        let report = build_report(&log, "v1", "normal").unwrap();
        assert_eq!(report.warnings.len(), MAX_WARNINGS);
        assert!(report.context.iter().map(String::len).sum::<usize>() <= MAX_CONTEXT_BYTES);
        assert!(report
            .context
            .iter()
            .chain(&report.errors)
            .chain(&report.warnings)
            .all(|s| s.len() <= MAX_LINE_BYTES && s.ends_with('…')));
        assert!(failure_summary(&log).unwrap().len() <= 600);
        assert!(log.ends_with(&row));
    }

    #[test]
    fn local_fields_and_multiline_secrets_never_cross_the_feedback_boundary() {
        for header in ["-----BEGIN RSA PRIVATE KEY-----\r\n", ""] {
            let log = format!("{header}PRIVATE_MATERIAL\r\n-----END RSA PRIVATE KEY-----\r\n\
                2026-12-29T01:00:00Z INFO app: a.rs:1: event=device.snapshot source=hardware visibility=local model=PRIVATE_MODEL\r\n\
                2026-12-29T01:00:00Z ERROR app: a.rs:2: event=install.failed phase=apply code=image");
            for input in [log.clone(),format!("{log}\r\n===== LetRecovery WinPE log =====\r\nevent=install.failed phase=boot code=bcd")] {
                let report = build_report(&input,"v","normal").unwrap();
                let json = serde_json::to_string(&report).unwrap();
                assert!(!json.contains("PRIVATE_"));
                assert_eq!(report.errors.len(),1);
            }
        }
    }

    #[test]
    fn public_feedback_does_not_retain_credentials_or_identifiers() {
        let text = r#"password="two words" pwd=pass123 api-key=key123 password: 'in single quotes' C:\Users\Alice Doe\Downloads\a.wim reader@example.org https://user:qwerty@example.org/file?sig=123secret bearer oauth_token 111111 222222 333333 444444 555555 666666 777777 888888 computer_name=HOST22 serial=SN987654 session_id=LR123 12:34:56:AB:CD:EF 12345678-1234-1234-1234-123456789ABC"#;
        let out = sanitize_line(text).unwrap();
        for secret in [
            "two words",
            "pass123",
            "key123",
            "in single",
            "Alice",
            "reader@",
            "qwerty",
            "123secret",
            "oauth_token",
            "111111",
            "HOST22",
            "SN987654",
            "LR123",
            "AB:CD",
            "12345678",
        ] {
            assert!(!out.contains(secret), "{secret}: {out}");
        }
    }
}
