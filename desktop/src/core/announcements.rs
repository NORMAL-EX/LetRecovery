// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 公告：从 [`lr_core::branding::ANNOUNCEMENTS_URL`] 读取（不通时换备用地址），挑出现在应该显示、并且还没看过的。
//!
//! 接口格式见 `docs/ANNOUNCEMENTS.md`，示例在 `docs/examples/announcements.json`（下面的测试会解析它）。
//! 一条写错只丢掉那一条；整个文件读不到或格式不对时当作没有公告，不影响使用。请求不带任何用户信息。
use std::collections::BTreeMap;
use std::io::Read;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use next_ui::{Announcement, AnnouncementKind, AnnouncementLevel};
use serde::Deserialize;

const SCHEMA_VERSION: u64 = 1;
const MAX_RESPONSE_BYTES: u64 = 512 * 1024;
const MAX_ANNOUNCEMENTS: usize = 50;
const MAX_ID_BYTES: usize = 80;
const MAX_TITLE_CHARS: usize = 80;
const MAX_BODY_CHARS: usize = 20_000;

#[derive(Debug, Deserialize)]
struct Feed {
    schema_version: u64,
    /// 逐条解析：一条写错不影响其他的
    announcements: Vec<serde_json::Value>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Tip,
    Popup,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Level {
    #[default]
    Info,
    Success,
    Warning,
    Critical,
}

#[derive(Clone, Debug, Deserialize)]
struct Link {
    text: String,
    url: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Translation {
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    link_text: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct Entry {
    id: String,
    kind: Kind,
    #[serde(default)]
    level: Level,
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    link: Option<Link>,
    /// 显示的起止时间（Unix 秒）；没写就不限
    #[serde(default)]
    starts_at: Option<i64>,
    #[serde(default)]
    ends_at: Option<i64>,
    /// 只给这些界面语言看；空 = 全部
    #[serde(default)]
    languages: Vec<String>,
    /// 只给这个范围内的版本看（含两端）
    #[serde(default)]
    min_version: Option<String>,
    #[serde(default)]
    max_version: Option<String>,
    /// 正文里有脚本时，脚本语言的版本（`docs/LETSCRIPT.md`）
    #[serde(default)]
    script: Option<u32>,
    /// 语言代码 → 译文。标题与正文默认是简体中文
    #[serde(default)]
    translations: BTreeMap<String, Translation>,
}

/// 判断是否显示要用到的情况
#[derive(Clone, Debug)]
pub struct Audience<'a> {
    /// 现在（Unix 秒）
    pub now: i64,
    pub language: &'a str,
    pub version: &'a str,
    /// 看过的公告
    pub read: &'a [String],
}

/// 读取还没看过的公告；失败时只记日志
pub fn load(read: &[String]) -> Vec<Announcement> {
    if !lr_core::branding::feature::ANNOUNCEMENTS {
        return Vec::new();
    }
    let Some((body, server_time)) = addresses().find_map(|url| {
        fetch(url, false)
            .or_else(|system| {
                // 与在线目录相同：系统代理或系统 TLS 不可用时，再直连试一次
                log::info!("[ANNOUNCEMENT] 按系统网络设置读取失败，改为直连: {system:#}");
                fetch(url, true)
            })
            .map_err(|error| log::info!("[ANNOUNCEMENT] 没有读到公告: {error:#}"))
            .ok()
    }) else {
        return Vec::new();
    };
    let language = crate::utils::i18n::current_language();
    let audience = Audience {
        // 本机时间可能不准：以服务器的时间为准
        now: server_time.unwrap_or_else(local_time),
        language: &language,
        version: lr_core::branding::VERSION.unwrap_or(env!("BUILD_VERSION")),
        read,
    };
    match select(&body, &audience) {
        Ok(list) => {
            log::info!("[ANNOUNCEMENT] 有 {} 条没看过的公告", list.len());
            list
        }
        Err(error) => {
            log::warn!("[ANNOUNCEMENT] 公告格式不对: {error:#}");
            Vec::new()
        }
    }
}

/// 依次试的地址：先直接从 Cloudflare 读，不通时经过自己的服务器
fn addresses() -> impl Iterator<Item = &'static str> {
    use lr_core::branding::{ANNOUNCEMENTS_SPARE_URL, ANNOUNCEMENTS_URL};
    std::iter::once(ANNOUNCEMENTS_URL).chain(ANNOUNCEMENTS_SPARE_URL)
}

fn local_time() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// 返回 (内容, 服务器时间)
fn fetch(url: &str, direct: bool) -> Result<(Vec<u8>, Option<i64>)> {
    let mut builder = reqwest::blocking::Client::builder()
        .user_agent(format!("LetRecovery/{}", env!("BUILD_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20));
    if direct {
        builder = builder.use_rustls_tls().no_proxy();
    }
    let response = builder
        .build()
        .context("创建 HTTP 客户端失败")?
        .get(url)
        .send()
        .with_context(|| format!("请求 {url} 失败"))?;
    if !response.status().is_success() {
        bail!("{url} 返回 HTTP {}", response.status());
    }
    let server_time = response
        .headers()
        .get(reqwest::header::DATE)
        .and_then(|value| value.to_str().ok())
        .and_then(next_ui::clock::parse_http_date);
    let mut body = Vec::new();
    response
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut body)
        .with_context(|| format!("读取 {url} 失败"))?;
    if body.len() as u64 > MAX_RESPONSE_BYTES {
        bail!("{url} 的内容超过 {MAX_RESPONSE_BYTES} 字节");
    }
    Ok((body, server_time))
}

/// 从接口返回的内容里挑出要显示的，顺序与接口一致
pub fn select(body: &[u8], audience: &Audience) -> Result<Vec<Announcement>> {
    let feed: Feed = serde_json::from_slice(body).context("不是有效的公告 JSON")?;
    if feed.schema_version != SCHEMA_VERSION {
        bail!("不认识的格式版本 {}", feed.schema_version);
    }
    let mut seen: Vec<String> = Vec::new();
    let mut list = Vec::new();
    for value in feed.announcements.into_iter().take(MAX_ANNOUNCEMENTS) {
        let entry = match serde_json::from_value::<Entry>(value)
            .map_err(anyhow::Error::from)
            .and_then(|entry| entry.check().map(|()| entry))
        {
            Ok(entry) => entry,
            Err(error) => {
                log::warn!("[ANNOUNCEMENT] 跳过写错的一条: {error:#}");
                continue;
            }
        };
        if seen.contains(&entry.id) {
            log::warn!("[ANNOUNCEMENT] 标识重复，只用第一条: {}", entry.id);
            continue;
        }
        seen.push(entry.id.clone());
        if entry.is_for(audience) {
            list.push(entry.localized(audience.language));
        }
    }
    Ok(list)
}

impl Entry {
    fn check(&self) -> Result<()> {
        let valid_id = !self.id.is_empty()
            && self.id.len() <= MAX_ID_BYTES
            && self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        if !valid_id {
            bail!("标识只能用字母、数字和 . _ -，最长 {MAX_ID_BYTES} 个字符");
        }
        let texts = std::iter::once((&self.title, &self.body)).chain(
            self.translations
                .values()
                .map(|translation| (&translation.title, &translation.body)),
        );
        for (title, body) in texts {
            if title.trim().is_empty() || title.chars().count() > MAX_TITLE_CHARS {
                bail!("{}: 标题为空或超过 {MAX_TITLE_CHARS} 字", self.id);
            }
            if body.chars().count() > MAX_BODY_CHARS {
                bail!("{}: 正文超过 {MAX_BODY_CHARS} 字", self.id);
            }
        }
        if let Some(link) = &self.link {
            if link.text.trim().is_empty() || !next_ui::markdown::allowed(&link.url) {
                bail!("{}: 链接要有文字，地址以 https:// 开头", self.id);
            }
        }
        Ok(())
    }

    fn is_for(&self, audience: &Audience) -> bool {
        let started = self.starts_at.is_none_or(|start| audience.now >= start);
        let ended = self.ends_at.is_some_and(|end| audience.now >= end);
        let language = self.languages.is_empty()
            || self
                .languages
                .iter()
                .any(|code| code.eq_ignore_ascii_case(audience.language));
        let version = version_numbers(audience.version);
        let new_enough = self
            .min_version
            .as_deref()
            .is_none_or(|min| version >= version_numbers(min));
        let old_enough = self
            .max_version
            .as_deref()
            .is_none_or(|max| version <= version_numbers(max));
        // 脚本用了这个版本还不认识的写法：不显示，免得只出来一半
        let readable = self.script.is_none_or(|v| v <= next_ui::SCRIPT_VERSION);
        started
            && !ended
            && readable
            && language
            && new_enough
            && old_enough
            && !audience.read.contains(&self.id)
    }

    /// 选好文字：有这个语言的译文就用；繁体中文由简体转换；其他语言没有译文时用英文，再没有就用原文
    fn localized(self, language: &str) -> Announcement {
        let find = |code: &str| {
            self.translations
                .iter()
                .find(|(known, _)| known.eq_ignore_ascii_case(code))
                .map(|(_, translation)| translation.clone())
        };
        let simplified = language.eq_ignore_ascii_case("zh-CN");
        let traditional = language.eq_ignore_ascii_case("zh-TW");
        let translation = find(language).or_else(|| {
            if simplified || traditional {
                None
            } else {
                find("en-US")
            }
        });
        let convert = |text: &str| {
            if traditional {
                lr_core::traditional_chinese::to_traditional_chinese(text)
            } else {
                text.to_owned()
            }
        };
        let (title, body, link_text) = match translation {
            Some(translation) => (translation.title, translation.body, translation.link_text),
            None => (convert(&self.title), convert(&self.body), None),
        };
        Announcement {
            id: self.id,
            kind: match self.kind {
                Kind::Tip => AnnouncementKind::Tip,
                Kind::Popup => AnnouncementKind::Popup,
            },
            level: match self.level {
                Level::Info => AnnouncementLevel::Info,
                Level::Success => AnnouncementLevel::Success,
                Level::Warning => AnnouncementLevel::Warning,
                Level::Critical => AnnouncementLevel::Critical,
            },
            title,
            body,
            link: self.link.map(|link| {
                let text = link_text.unwrap_or_else(|| convert(&link.text));
                (text, link.url)
            }),
        }
    }
}

/// `v1.0.0.1` → [1, 0, 0, 1]；末尾的 0 不影响比较
fn version_numbers(version: &str) -> Vec<u64> {
    let mut numbers: Vec<u64> = version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .map_while(|part| part.parse().ok())
        .collect();
    while numbers.last() == Some(&0) {
        numbers.pop();
    }
    numbers
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../docs/examples/announcements.json");
    /// 2026-12-26
    const NOW: i64 = 1_798_243_200;

    fn audience<'a>(language: &'a str, read: &'a [String]) -> Audience<'a> {
        Audience {
            now: NOW,
            language,
            version: "v1.0.0.1",
            read,
        }
    }

    fn feed(entries: &str) -> Vec<u8> {
        format!(r#"{{"schema_version":1,"announcements":[{entries}]}}"#).into_bytes()
    }

    fn ids(body: &[u8], audience: &Audience) -> Vec<String> {
        select(body, audience)
            .unwrap()
            .into_iter()
            .map(|a| a.id)
            .collect()
    }

    #[test]
    fn the_documented_example_is_valid() {
        let list = select(EXAMPLE.as_bytes(), &audience("zh-CN", &[])).unwrap();
        assert!(list.iter().any(|a| a.kind == AnnouncementKind::Tip));
        assert!(list.iter().any(|a| a.kind == AnnouncementKind::Popup));
        // 示例里每一条都要能通过检查，不能靠“跳过写错的”蒙混
        let feed: Feed = serde_json::from_str(EXAMPLE).unwrap();
        for value in feed.announcements {
            serde_json::from_value::<Entry>(value)
                .unwrap()
                .check()
                .unwrap();
        }
    }

    #[test]
    fn read_announcements_never_come_back() {
        let body = feed(
            r#"{"id":"a","kind":"tip","title":"甲"},{"id":"b","kind":"popup","title":"乙","body":"x"}"#,
        );
        assert_eq!(ids(&body, &audience("zh-CN", &[])), ["a", "b"]);
        let read = ["a".to_owned()];
        assert_eq!(ids(&body, &audience("zh-CN", &read)), ["b"]);
    }

    #[test]
    fn time_language_and_version_decide_who_sees_it() {
        let body = feed(&format!(
            r#"{{"id":"future","kind":"tip","title":"t","starts_at":{}}},
               {{"id":"past","kind":"tip","title":"t","ends_at":{}}},
               {{"id":"now","kind":"tip","title":"t","starts_at":{},"ends_at":{}}},
               {{"id":"en","kind":"tip","title":"t","languages":["en-US"]}},
               {{"id":"old","kind":"tip","title":"t","max_version":"1.0.0"}},
               {{"id":"new","kind":"tip","title":"t","min_version":"v1.0.0.1"}}"#,
            NOW + 1,
            NOW,
            NOW,
            NOW + 1,
        ));
        assert_eq!(ids(&body, &audience("zh-CN", &[])), ["now", "new"]);
        assert_eq!(ids(&body, &audience("en-us", &[])), ["now", "en", "new"]);
    }

    #[test]
    fn a_broken_entry_is_skipped_alone() {
        let body = feed(
            r#"{"id":"ok","kind":"tip","title":"t"},
               {"id":"ok","kind":"tip","title":"重复"},
               {"id":"坏 标识","kind":"tip","title":"t"},
               {"id":"kind","kind":"banner","title":"t"},
               {"id":"empty","kind":"tip","title":" "},
               {"id":"link","kind":"tip","title":"t","link":{"text":"x","url":"file:///C:/a.exe"}},
               {"id":"last","kind":"popup","title":"t","unknown_field":1}"#,
        );
        assert_eq!(ids(&body, &audience("zh-CN", &[])), ["ok", "last"]);
        assert!(select(b"<html>", &audience("zh-CN", &[])).is_err());
        assert!(select(
            br#"{"schema_version":2,"announcements":[]}"#,
            &audience("zh-CN", &[])
        )
        .is_err());
    }

    #[test]
    fn texts_follow_the_interface_language() {
        let body = feed(
            r#"{"id":"a","kind":"popup","title":"系统","body":"正文","link":{"text":"查看","url":"https://a.b"},
                "translations":{"en-US":{"title":"System","body":"Body","link_text":"View"}}}"#,
        );
        let show = |language: &str| select(&body, &audience(language, &[])).unwrap().remove(0);
        assert_eq!(show("zh-CN").title, "系统");
        assert_eq!(show("zh-TW").title, "系統");
        assert_eq!(show("en-US").title, "System");
        // 没有法文译文：用英文
        let french = show("fr-FR");
        assert_eq!(
            (french.title.as_str(), french.body.as_str()),
            ("System", "Body")
        );
        assert_eq!(french.link, Some(("View".into(), "https://a.b".into())));
    }

    #[test]
    fn versions_compare_by_number() {
        assert!(version_numbers("v1.0.0.10") > version_numbers("1.0.0.9"));
        assert_eq!(version_numbers("1.0"), version_numbers("v1.0.0.0"));
        assert!(version_numbers("2026.11.14") > version_numbers("1.0.0.1"));
    }
}
