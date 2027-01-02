// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 能操作的公告（评分、投票、意见）：提交内容、取大家的结果，记住填过什么、交过没有、推迟到什么时候再显示。
//!
//! 只有用户自己点了提交才会发送，发的就是他填的内容，外加软件版本和界面语言。
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use anyhow::{Context, Result};
use lr_core::notice_form::{device, solve, Challenge};
use serde::{Deserialize, Serialize};

const ENDPOINT: &str = lr_core::branding::NOTICE_URL;
/// 本机最多记这么多条公告；再多就去掉最早的
const REMEMBERED: usize = 100;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Note {
    /// 脚本里 `keep` 的变量和有没有提交过，由界面读写
    #[serde(skip_serializing_if = "String::is_empty")]
    memory: String,
    /// 到这个时间（Unix 秒）以前不显示
    #[serde(skip_serializing_if = "is_zero")]
    until: i64,
}

fn is_zero(value: &i64) -> bool {
    *value == 0
}

type Notes = BTreeMap<String, Note>;

fn file() -> PathBuf {
    crate::utils::path::get_exe_dir()
        .join("cache")
        .join("notices.json")
}

fn notes() -> MutexGuard<'static, Notes> {
    static NOTES: OnceLock<Mutex<Notes>> = OnceLock::new();
    NOTES
        .get_or_init(|| {
            let saved = std::fs::read(file()).ok();
            Mutex::new(
                saved
                    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                    .unwrap_or_default(),
            )
        })
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn change(id: &str, edit: impl FnOnce(&mut Note)) {
    let mut notes = notes();
    edit(notes.entry(id.to_owned()).or_default());
    // 标识以日期开头，最前面的最早
    while notes.len() > REMEMBERED {
        notes.pop_first();
    }
    let path = file();
    let saved = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, serde_json::to_vec_pretty(&*notes)?));
    if let Err(error) = saved {
        log::warn!("[ANNOUNCEMENT] 没有存下 {}: {error}", path.display());
    }
}

pub fn memory(id: &str) -> String {
    notes()
        .get(id)
        .map(|note| note.memory.clone())
        .unwrap_or_default()
}

pub fn remember(id: &str, memory: &str) {
    change(id, |note| note.memory = memory.to_owned());
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub fn postpone(id: &str, days: f64) {
    let until = now() + (days * 86_400.0) as i64;
    change(id, |note| note.until = until);
}

/// 用户说过几天再看，现在还没到
pub fn postponed(id: &str) -> bool {
    notes().get(id).is_some_and(|note| now() < note.until)
}

// ───────────────────────────── 网络 ─────────────────────────────

fn client(direct: bool) -> Result<reqwest::blocking::Client> {
    let builder = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("LetRecovery/", env!("BUILD_VERSION")));
    let builder = if direct {
        builder.use_rustls_tls().no_proxy()
    } else {
        builder
    };
    Ok(builder.build()?)
}

/// (状态码, 返回的 JSON)。和在线目录一样：系统代理或 TLS 不可用时再直连试一次
fn request(
    build: impl Fn(&reqwest::blocking::Client) -> reqwest::blocking::RequestBuilder,
) -> Result<(u16, serde_json::Value)> {
    let once = |direct| -> Result<(u16, serde_json::Value)> {
        let response = build(&client(direct)?).send()?;
        let status = response.status().as_u16();
        Ok((status, response.json().context("返回的不是 JSON")?))
    };
    once(false).or_else(|system| {
        log::info!("[ANNOUNCEMENT] 按系统网络设置连接失败，改为直连: {system:#}");
        once(true)
    })
}

/// 能直接显示给用户的原因
fn reason(status: u16, code: &str) -> String {
    match (status, code) {
        (404 | 410, _) => crate::tr!("这次收集已经结束。"),
        (429, _) => crate::tr!("提交得太频繁了，请过一会儿再试。"),
        (_, "invalid_data") => crate::tr!("填写的内容有误，请检查后再提交。"),
        _ => crate::tr!("服务器暂时无法接收，请稍后再试。"),
    }
}

/// 只用来算出这台电脑在每条公告里的编号，本身不会发送
fn machine() -> String {
    use lr_core::registry::OfflineRegistry as Registry;
    Registry::query_string_optional(r"HKLM\SOFTWARE\Microsoft\Cryptography", "MachineGuid")
        .ok()
        .flatten()
        .filter(|guid| !guid.trim().is_empty())
        .or_else(|| super::install_stats::client_id().ok())
        .unwrap_or_default()
}

/// Windows 的内部版本号，如 26200；脚本可以按它显示不同的内容
pub fn windows_build() -> u32 {
    use lr_core::registry::OfflineRegistry as Registry;
    static BUILD: OnceLock<u32> = OnceLock::new();
    *BUILD.get_or_init(|| {
        Registry::query_string_optional(
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuild",
        )
        .ok()
        .flatten()
        .and_then(|build| build.trim().parse().ok())
        .unwrap_or(0)
    })
}

/// 提交；失败时返回能直接显示的原因
pub fn send(id: &str, data: &str) -> Result<(), String> {
    let offline = |error: anyhow::Error| {
        log::warn!("[ANNOUNCEMENT] 提交 {id} 时连不上服务器: {error:#}");
        crate::tr!("无法连接服务器，请稍后再试。")
    };
    let (status, body) = request(|client| {
        client
            .get(ENDPOINT)
            .query(&[("challenge", "1"), ("id", id)])
    })
    .map_err(offline)?;
    if status != 200 {
        log::warn!("[ANNOUNCEMENT] 提交 {id} 前没有拿到题目: HTTP {status} {body}");
        return Err(reason(status, body["error"].as_str().unwrap_or_default()));
    }
    let challenge: Challenge =
        serde_json::from_value(body).map_err(|error| offline(error.into()))?;
    let device = device(&machine(), id);
    let language = crate::utils::i18n::current_language();
    let Some(submission) = solve(
        &challenge,
        id,
        &device,
        env!("BUILD_VERSION"),
        &language,
        data,
    ) else {
        log::warn!("[ANNOUNCEMENT] 服务器出的题太难: {}", challenge.difficulty);
        return Err(crate::tr!("服务器暂时无法接收，请稍后再试。"));
    };
    let (status, body) =
        request(|client| client.post(ENDPOINT).json(&submission)).map_err(offline)?;
    let code = body["error"].as_str().unwrap_or_default();
    match (status, code) {
        (200, _) => {
            log::info!("[ANNOUNCEMENT] 已提交 {id}");
            Ok(())
        }
        // 以前交过（换了文件夹、重装过软件）：对用户来说就是交好了
        (409, "already_sent") => {
            log::info!("[ANNOUNCEMENT] {id} 以前提交过");
            Ok(())
        }
        _ => {
            log::warn!("[ANNOUNCEMENT] 服务器没有接受 {id}: HTTP {status} {code}");
            Err(reason(status, code))
        }
    }
}

/// 大家填的结果；没有公布或连不上时没有
pub fn results(id: &str) -> Option<String> {
    match request(|client| client.get(ENDPOINT).query(&[("id", id)])) {
        Ok((200, body)) => Some(body.to_string()),
        Ok((status, _)) => {
            log::info!("[ANNOUNCEMENT] {id} 的结果没有公布: HTTP {status}");
            None
        }
        Err(error) => {
            log::info!("[ANNOUNCEMENT] 没有取到 {id} 的结果: {error:#}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_can_be_shown_to_the_user() {
        for (status, code) in [
            (404, "not_found"),
            (429, "rate_limited"),
            (400, "invalid_data"),
            (500, "internal_error"),
            (403, ""),
        ] {
            let text = reason(status, code);
            assert!(text.ends_with('。') && !text.contains(code) || code.is_empty());
        }
    }

    /// 和真的后端联调，平时不跑：先在本机运行 `cloudpe-api`，公告里有一条 survey（rating 1–5，公布结果），
    /// 再用 `LR_BRAND_NOTICE_URL=http://127.0.0.1:8330/v1/notice` 编译
    #[test]
    #[ignore = "needs a local cloudpe-api"]
    fn a_real_server_accepts_it_once() {
        assert!(ENDPOINT.starts_with("http://127.0.0.1"), "{ENDPOINT}");
        send("survey", r#"{"rating":4}"#).unwrap();
        // 再交一次：用户看到的仍是交好了，但只算一份
        send("survey", r#"{"rating":1}"#).unwrap();
        let shown: serde_json::Value = serde_json::from_str(&results("survey").unwrap()).unwrap();
        println!("{shown}");
        assert_eq!(shown["total"], 1);
        assert!(send("survey", r#"{"rating":9}"#).is_err());
        assert!(send("survey", r#"{"other":1}"#).is_err());
        assert!(send("gone", r#"{"rating":4}"#).is_err());
        assert!(results("gone").is_none());
    }
}
