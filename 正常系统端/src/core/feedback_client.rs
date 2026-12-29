//! 自动错误报告客户端。只上传 [`lr_core::feedback::build_report`] 提取的摘要，同一问题
//! 24 小时内只发送一次；后台线程确认落盘并生成单份快照，界面只轮询本次通道。

use anyhow::{Context, Result};
use lr_core::feedback::FeedbackReport;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{mpsc::Receiver, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const FEEDBACK_URL: &str = lr_core::branding::FEEDBACK_URL;
const RESEND_AFTER_SECS: u64 = 24 * 60 * 60;
const MAX_REMEMBERED: usize = 64;

/// A receiver belongs to exactly one error dialog. The worker never holds an HWND.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FeedbackUpdate {
    Ready {
        path: PathBuf,
        summary: Option<String>,
    },
    Unavailable,
    Sent(String),
}

pub(crate) fn start(automatic: bool) -> Result<Receiver<FeedbackUpdate>> {
    // Queue before returning control to the next task. No probing, reads, sync or network on UI.
    let barrier = crate::utils::logger::LogManager::begin_barrier()?;
    spawn(
        automatic,
        move || {
            let snapshot = barrier.confirm()?;
            Ok((snapshot.path().to_owned(), snapshot.read_text()?))
        },
        upload_log,
    )
}

fn spawn(
    automatic: bool,
    read: impl FnOnce() -> Result<(PathBuf, String)> + Send + 'static,
    upload: impl FnOnce(&FeedbackReport) -> Result<String> + Send + 'static,
) -> Result<Receiver<FeedbackUpdate>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("feedback".into())
        .spawn(move || {
            let (path, text) = match read() {
                Ok(snapshot) => snapshot,
                Err(_) => {
                    log::warn!(
                        "event=diagnostics.snapshot_failed endpoint=desktop purpose=feedback"
                    );
                    let _ = sender.send(FeedbackUpdate::Unavailable);
                    return;
                }
            };
            let report = lr_core::feedback::build_report(&text, env!("BUILD_VERSION"), "normal");
            drop(text);
            let _ = sender.send(FeedbackUpdate::Ready {
                path,
                summary: report.as_ref().and_then(FeedbackReport::summary),
            });
            if let Some(report) = report.filter(|_| automatic) {
                match upload(&report) {
                    Ok(ticket) => {
                        log::info!("event=feedback.sent ticket={ticket}");
                        let _ = sender.send(FeedbackUpdate::Sent(ticket));
                    }
                    Err(_) => log::warn!("event=feedback.upload_failed manual_log=available"),
                }
            }
        })?;
    Ok(receiver)
}

fn upload_log(report: &FeedbackReport) -> Result<String> {
    // Previous dialogs can finish after dismissal. Serialize the check/send/remember
    // transaction on background workers so simultaneous reports share a ticket.
    static UPLOAD: Mutex<()> = Mutex::new(());
    let _guard = UPLOAD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(ticket) = recently_sent(&report.fingerprint) {
        log::info!("event=feedback.reused ticket={ticket}");
        return Ok(ticket);
    }
    let body = serde_json::to_vec(report)?;
    let ticket = post_report(&body)?;
    remember_sent(&report.fingerprint, &ticket);
    Ok(ticket)
}

fn client(direct: bool) -> Result<reqwest::blocking::Client> {
    let builder = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .user_agent(concat!("LetRecovery/", env!("BUILD_VERSION")));
    let builder = if direct {
        builder.use_rustls_tls().no_proxy()
    } else {
        builder
    };
    Ok(builder.build()?)
}

fn post_report(body: &[u8]) -> Result<String> {
    match send_once(&client(false)?, body) {
        Ok(ticket) => Ok(ticket),
        // 与在线目录相同：系统 TLS/代理异常（例如握手阶段被中断）时，改用内置 Rustls 直连重试一次。
        Err(native_error) => send_once(&client(true)?, body).map_err(|direct_error| {
            anyhow::anyhow!(
                "system TLS/proxy error: {native_error:#}; direct rustls error: {direct_error:#}"
            )
        }),
    }
}

fn send_once(client: &reqwest::blocking::Client, body: &[u8]) -> Result<String> {
    let response = client
        .post(FEEDBACK_URL)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_vec())
        .send()
        .context("feedback request failed")?;
    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("feedback API returned {status}");
    }
    let value: serde_json::Value = response.json().context("invalid feedback response")?;
    value
        .get("ticket_id")
        .and_then(|value| value.as_str())
        .filter(|ticket| valid_ticket(ticket))
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("feedback response omitted ticket_id"))
}

fn valid_ticket(ticket: &str) -> bool {
    !ticket.is_empty()
        && ticket.len() <= 64
        && ticket
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn sent_index_path() -> PathBuf {
    crate::utils::logger::LogManager::get_log_dir().join("feedback-sent.json")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

fn load_sent() -> HashMap<String, (String, u64)> {
    std::fs::read(sent_index_path())
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn recently_sent(fingerprint: &str) -> Option<String> {
    let (ticket, sent_at) = load_sent().remove(fingerprint)?;
    (valid_ticket(&ticket) && now_secs().saturating_sub(sent_at) < RESEND_AFTER_SECS)
        .then_some(ticket)
}

fn remember_sent(fingerprint: &str, ticket: &str) {
    let now = now_secs();
    let mut entries: Vec<(String, (String, u64))> = load_sent()
        .into_iter()
        .filter(|(_, (_, sent_at))| now.saturating_sub(*sent_at) < RESEND_AFTER_SECS)
        .collect();
    entries.retain(|(key, _)| key != fingerprint);
    entries.push((fingerprint.to_owned(), (ticket.to_owned(), now)));
    entries.sort_by_key(|(_, (_, sent_at))| std::cmp::Reverse(*sent_at));
    entries.truncate(MAX_REMEMBERED);
    let index: HashMap<_, _> = entries.into_iter().collect();
    match serde_json::to_vec(&index) {
        Ok(bytes) => {
            if let Err(error) = std::fs::write(sent_index_path(), bytes) {
                log::warn!("event=feedback.index_failed cause={error}");
            }
        }
        Err(error) => log::warn!("event=feedback.serialization_failed cause={error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, TryRecvError};

    fn sample() -> (PathBuf, String) {
        (
            PathBuf::from("exact.log"),
            "event=install.failed phase=apply code=source cause=password=secret".into(),
        )
    }

    #[test]
    fn a_slow_upload_cannot_delay_the_snapshot_or_reach_another_dialog() {
        let (release, wait) = channel();
        let (done, finished) = channel();
        let first = spawn(
            true,
            || Ok(sample()),
            move |report| {
                let summary = report.summary().unwrap();
                assert!(!summary.contains("secret"));
                wait.recv().unwrap();
                done.send(summary).unwrap();
                Ok("old-ticket".into())
            },
        )
        .unwrap();
        let FeedbackUpdate::Ready { path, summary } = first.recv().unwrap() else {
            panic!()
        };
        assert_eq!(path, PathBuf::from("exact.log"));
        assert_eq!(first.try_recv(), Err(TryRecvError::Empty));
        drop(first);
        let second = spawn(true, || Ok(sample()), |_| Ok("new-ticket".into())).unwrap();
        release.send(()).unwrap();
        assert_eq!(finished.recv().unwrap(), summary.unwrap());
        assert!(matches!(second.recv(), Ok(FeedbackUpdate::Ready { .. })));
        assert_eq!(
            second.recv().unwrap(),
            FeedbackUpdate::Sent("new-ticket".into())
        );
        assert!(second.recv().is_err());
    }

    #[test]
    fn disabled_feedback_or_missing_evidence_never_uploads() {
        for (automatic, snapshot) in [
            (false, Ok(sample())),
            (true, Ok((PathBuf::from("empty.log"), String::new()))),
            (true, Err(anyhow::anyhow!("sync failed"))),
        ] {
            let expected_failure = snapshot.is_err();
            let (called, attempts) = channel();
            let updates = spawn(
                automatic,
                move || snapshot,
                move |_| {
                    called.send(()).unwrap();
                    Ok("unexpected".into())
                },
            )
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>();
            assert_eq!(updates.len(), 1);
            assert_eq!(updates[0] == FeedbackUpdate::Unavailable, expected_failure);
            assert!(attempts.recv().is_err());
        }
    }
}
