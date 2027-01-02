// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在线目录里软件和系统镜像的图标。
//!
//! 系统镜像用对应版本的 Windows 标志，取自公开的图标库 dashboard-icons（经 jsDelivr）；目录写了 `icon_url` 时用目录的。
//! 目录里的 `icon_url` 一般直接指向软件官网上的图标，自己的服务器不存图标。官网可能打不开、改版或返回网页，
//! 所以取不到就算了，界面会显示通用图标；图片解码与大小限制在 [`next_ui::item_icon`]。
use anyhow::{bail, Context, Result};
use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;

/// 有些官网按浏览器的 User-Agent 才给图标
const USER_AGENT: &str = concat!(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) LetRecovery/",
    env!("BUILD_VERSION")
);

/// 图标库固定在一个版本上，图标不会突然变样
const LIBRARY: &str = "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons@a3b1928ca23eb004d33577c7473474aeb0d58bef";
/// jsDelivr 的几个入口：有的地区第一个打不开
const MIRRORS: [&str; 3] = [
    "fastly.jsdelivr.net",
    "gcore.jsdelivr.net",
    "testingcf.jsdelivr.net",
];

/// 系统镜像该用哪个标志：(地址, 是否单色)。7 及更早的标志是彩色的，保持原样
pub fn system_logo(name: &str) -> Option<(String, bool)> {
    let version = next_ui::item_icon::system_version(name)?;
    let (file, single_color) = match version.as_str() {
        "11" | "2025" => ("svg/microsoft-windows.svg", true),
        "8" | "8.1" | "10" | "2012" | "2016" | "2019" | "2022" => ("svg/windows-10.svg", true),
        "7" | "2008" => ("png/windows-7.png", false),
        "XP" | "2003" => ("png/windows-xp.png", false),
        _ => return None,
    };
    Some((format!("{LIBRARY}/{file}"), single_color))
}

/// 目录给的地址能不能用：只接受 HTTPS
pub fn usable(url: Option<&str>) -> bool {
    url.and_then(|url| reqwest::Url::parse(url.trim()).ok())
        .is_some_and(|url| url.scheme() == "https" && url.host_str().is_some())
}

/// 下载图标；失败时只记日志。在后台线程调用
pub fn fetch(url: &str) -> Option<Vec<u8>> {
    let url = url.trim();
    if !usable(Some(url)) || cfg!(feature = "non-elevated-tests") {
        return None;
    }
    let mut result = fetch_once(url);
    if result.is_err() {
        // 同一个文件换个入口再试
        if let Some(path) = url.strip_prefix("https://cdn.jsdelivr.net/") {
            for host in MIRRORS {
                result = fetch_once(&format!("https://{host}/{path}"));
                if result.is_ok() {
                    break;
                }
            }
        }
    }
    result
        .map_err(|error| log::info!("[ICON] 没有取到图标: {error:#}"))
        .ok()
}

fn fetch_once(url: &str) -> Result<Vec<u8>> {
    download(url, false).or_else(|system| {
        // 系统的 TLS 或代理有问题时直连再试一次；只是慢的话就不再等一遍
        let slow = system
            .downcast_ref::<reqwest::Error>()
            .is_some_and(reqwest::Error::is_timeout);
        if slow {
            Err(system)
        } else {
            download(url, true)
        }
    })
}

fn client(direct: bool) -> Result<reqwest::blocking::Client> {
    // 几十个图标共用连接，不用每个都重新握手
    static CLIENTS: [OnceLock<reqwest::blocking::Client>; 2] = [OnceLock::new(), OnceLock::new()];
    let slot = &CLIENTS[usize::from(direct)];
    if let Some(client) = slot.get() {
        return Ok(client.clone());
    }
    let mut builder = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(12))
        .https_only(true);
    if direct {
        builder = builder.use_rustls_tls().no_proxy();
    }
    let client = builder.build().context("创建 HTTP 客户端失败")?;
    Ok(slot.get_or_init(|| client).clone())
}

fn download(url: &str, direct: bool) -> Result<Vec<u8>> {
    let response = client(direct)?
        .get(url)
        .header(reqwest::header::ACCEPT, "image/png,image/svg+xml,image/*")
        .send()?;
    if !response.status().is_success() {
        bail!("{url} 返回 HTTP {}", response.status());
    }
    let limit = next_ui::item_icon::MAX_BYTES as u64;
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .with_context(|| format!("读取 {url} 失败"))?;
    if bytes.len() as u64 > limit {
        bail!("{url} 超过 {limit} 字节");
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{system_logo, usable};

    #[test]
    fn each_windows_version_has_its_own_logo() {
        let file = |name: &str| {
            system_logo(name)
                .map(|(url, single)| (url.rsplit('/').next().unwrap().to_owned(), single))
        };
        assert_eq!(
            file("Windows 11 25H2 专业版"),
            Some(("microsoft-windows.svg".into(), true))
        );
        assert_eq!(
            file("Win10 LTSC 2021"),
            Some(("windows-10.svg".into(), true))
        );
        assert_eq!(
            file("Windows Server 2025"),
            Some(("microsoft-windows.svg".into(), true))
        );
        assert_eq!(file("Windows 7 SP1"), Some(("windows-7.png".into(), false)));
        assert_eq!(file("Ubuntu 24.04"), None);
        assert!(usable(Some(&system_logo("Windows 11").unwrap().0)));
    }

    #[test]
    fn only_https_addresses_are_used() {
        assert!(usable(Some("https://www.7-zip.org/7ziplogo.png")));
        assert!(usable(Some("  https://example.com/a.ico  ")));
        for bad in [
            "",
            "http://example.com/a.png",
            "file:///C:/a.png",
            r"\\server\share\a.png",
            "https://",
            "a.png",
        ] {
            assert!(!usable(Some(bad)), "{bad}");
        }
        assert!(!usable(None));
    }
}
