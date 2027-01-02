// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 最小的 HTTP 客户端：用 Windows 自带的 WinHTTP。
//!
//! 只给新系统里的辅助程序用（PE 端程序不带完整的网络库）。主程序的下载仍走 `aria2` / `reqwest`。
//! 代理按系统设置，证书由系统校验，不允许从 HTTPS 跳到 HTTP。
use anyhow::{bail, Result};

/// 收到的数据：(这一块, 已收到, 总长度)。返回 false 就停止
pub type OnData<'a> = &'a mut dyn FnMut(&[u8], u64, Option<u64>) -> Result<bool>;

/// 服务器明确拒绝（4xx）：再试也没有用
#[derive(Debug)]
pub struct Rejected(pub u32);

impl std::fmt::Display for Rejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "HTTP {}", self.0)
    }
}

impl std::error::Error for Rejected {}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
struct Target {
    secure: bool,
    host: String,
    port: u16,
    path: String,
}

#[cfg_attr(not(windows), allow(dead_code))]
fn parse(address: &str) -> Result<Target> {
    let url = url::Url::parse(address)?;
    let secure = match url.scheme() {
        "https" => true,
        "http" => false,
        other => bail!("unsupported scheme {other}"),
    };
    let Some(host) = url.host_str() else {
        bail!("address has no host");
    };
    let mut path = url.path().to_owned();
    if let Some(query) = url.query() {
        path.push('?');
        path.push_str(query);
    }
    Ok(Target {
        secure,
        host: host.to_owned(),
        port: url
            .port_or_known_default()
            .unwrap_or(if secure { 443 } else { 80 }),
        path,
    })
}

/// 下载；内容一块块交给 `on_data`。连接断在中途时返回错误
#[cfg(windows)]
pub fn get(address: &str, on_data: OnData) -> Result<()> {
    imp::request(&parse(address)?, None, on_data)
}

/// 提交 JSON，服务器返回 2xx 才算成功
#[cfg(windows)]
pub fn post_json(address: &str, body: &str) -> Result<()> {
    imp::request(&parse(address)?, Some(body), &mut |_, _, _| Ok(true))
}

#[cfg(not(windows))]
pub fn get(_address: &str, _on_data: OnData) -> Result<()> {
    bail!("WinHTTP exists only on Windows")
}

#[cfg(not(windows))]
pub fn post_json(_address: &str, _body: &str) -> Result<()> {
    bail!("WinHTTP exists only on Windows")
}

#[cfg(windows)]
mod imp {
    use super::{OnData, Rejected, Target};
    use std::ffi::c_void;

    use anyhow::{bail, Context, Result};

    type Handle = *mut c_void;

    const ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const FLAG_SECURE: u32 = 0x0080_0000;
    const OPTION_SECURE_PROTOCOLS: u32 = 84;
    const PROTOCOL_TLS1_2: u32 = 0x0800;
    const PROTOCOL_TLS1_3: u32 = 0x2000;
    const QUERY_STATUS_CODE: u32 = 19;
    const QUERY_CONTENT_LENGTH: u32 = 5;
    const QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access: u32,
            proxy: *const u16,
            bypass: *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpSetOption(handle: Handle, option: u32, buffer: *const c_void, length: u32)
            -> i32;
        fn WinHttpSetTimeouts(
            handle: Handle,
            resolve: i32,
            connect: i32,
            send: i32,
            receive: i32,
        ) -> i32;
        fn WinHttpConnect(session: Handle, host: *const u16, port: u16, reserved: u32) -> Handle;
        fn WinHttpOpenRequest(
            connection: Handle,
            verb: *const u16,
            path: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept: *const *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpSendRequest(
            request: Handle,
            headers: *const u16,
            headers_length: u32,
            optional: *const c_void,
            optional_length: u32,
            total_length: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: Handle, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: Handle,
            level: u32,
            name: *const u16,
            buffer: *mut c_void,
            length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpReadData(
            request: Handle,
            buffer: *mut c_void,
            length: u32,
            read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: Handle) -> i32;
    }

    struct Owned(Handle);

    impl Owned {
        fn new(handle: Handle, what: &str) -> Result<Owned> {
            if handle.is_null() {
                return Err(std::io::Error::last_os_error()).with_context(|| what.to_owned());
            }
            Ok(Owned(handle))
        }
    }

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle came from WinHTTP and is closed once.
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    fn check(result: i32, what: &str) -> Result<()> {
        if result == 0 {
            return Err(std::io::Error::last_os_error()).with_context(|| what.to_owned());
        }
        Ok(())
    }

    /// 数字类型的响应头；没有时返回 None
    unsafe fn number(request: Handle, name: u32) -> Option<u32> {
        let mut value = 0_u32;
        let mut length = 4_u32;
        let result = WinHttpQueryHeaders(
            request,
            name | QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut value as *mut _ as *mut c_void,
            &mut length,
            std::ptr::null_mut(),
        );
        (result != 0).then_some(value)
    }

    /// 总长度可能超过 4 GB，按文字读
    unsafe fn content_length(request: Handle) -> Option<u64> {
        let mut text = [0_u16; 32];
        let mut length = std::mem::size_of_val(&text) as u32;
        let result = WinHttpQueryHeaders(
            request,
            QUERY_CONTENT_LENGTH,
            std::ptr::null(),
            text.as_mut_ptr() as *mut c_void,
            &mut length,
            std::ptr::null_mut(),
        );
        if result == 0 {
            return None;
        }
        String::from_utf16_lossy(&text[..(length as usize / 2).min(text.len())])
            .trim_end_matches('\0')
            .trim()
            .parse()
            .ok()
    }

    pub fn request(target: &Target, body: Option<&str>, on_data: OnData) -> Result<()> {
        let agent = wide("LetRecovery");
        let (host, path) = (wide(&target.host), wide(&target.path));
        let verb = wide(if body.is_some() { "POST" } else { "GET" });
        // SAFETY: every string is NUL-terminated and outlives the call that borrows it; handles are
        // owned by `Owned` and closed in reverse order; buffers are passed with their exact sizes.
        unsafe {
            // 自动代理要 Windows 8.1；更早的系统用固定的代理设置
            let mut session = WinHttpOpen(
                agent.as_ptr(),
                ACCESS_TYPE_AUTOMATIC_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            );
            if session.is_null() {
                session = WinHttpOpen(
                    agent.as_ptr(),
                    ACCESS_TYPE_DEFAULT_PROXY,
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                );
            }
            let session = Owned::new(session, "WinHttpOpen")?;
            // 旧系统不认识 TLS 1.3，设置会失败，再只要 1.2
            for protocols in [PROTOCOL_TLS1_2 | PROTOCOL_TLS1_3, PROTOCOL_TLS1_2] {
                if WinHttpSetOption(
                    session.0,
                    OPTION_SECURE_PROTOCOLS,
                    &protocols as *const _ as *const c_void,
                    4,
                ) != 0
                {
                    break;
                }
            }
            WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 30_000);
            let connection = Owned::new(
                WinHttpConnect(session.0, host.as_ptr(), target.port, 0),
                "WinHttpConnect",
            )?;
            let request = Owned::new(
                WinHttpOpenRequest(
                    connection.0,
                    verb.as_ptr(),
                    path.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    if target.secure { FLAG_SECURE } else { 0 },
                ),
                "WinHttpOpenRequest",
            )?;
            let headers = wide("Content-Type: application/json\r\n");
            let sent = match body {
                Some(body) => WinHttpSendRequest(
                    request.0,
                    headers.as_ptr(),
                    u32::MAX,
                    body.as_ptr() as *const c_void,
                    body.len() as u32,
                    body.len() as u32,
                    0,
                ),
                None => {
                    WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0)
                }
            };
            check(sent, "WinHttpSendRequest")?;
            check(
                WinHttpReceiveResponse(request.0, std::ptr::null_mut()),
                "WinHttpReceiveResponse",
            )?;
            let status = number(request.0, QUERY_STATUS_CODE).unwrap_or(0);
            match status {
                200..=299 => {}
                // 429 是“太频繁”，过一会儿再试有用
                400..=499 if status != 429 => return Err(Rejected(status).into()),
                _ => bail!("HTTP {status}"),
            }
            let total = content_length(request.0);
            let mut buffer = vec![0_u8; 1 << 16];
            let mut done = 0_u64;
            loop {
                let mut read = 0_u32;
                check(
                    WinHttpReadData(
                        request.0,
                        buffer.as_mut_ptr() as *mut c_void,
                        buffer.len() as u32,
                        &mut read,
                    ),
                    "WinHttpReadData",
                )?;
                if read == 0 {
                    break;
                }
                done += u64::from(read);
                if !on_data(&buffer[..read as usize], done, total)? {
                    bail!("cancelled");
                }
            }
            if total.is_some_and(|total| total != done) {
                bail!("received {done} of {} bytes", total.unwrap_or(0));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_split_for_winhttp() {
        assert_eq!(
            parse("https://example.com/a%20b/c.exe?x=1").unwrap(),
            Target {
                secure: true,
                host: "example.com".into(),
                port: 443,
                path: "/a%20b/c.exe?x=1".into(),
            }
        );
        assert_eq!(parse("http://example.com:8080").unwrap().port, 8080);
        assert!(parse("ftp://example.com/a").is_err());
        assert!(parse("not an address").is_err());
    }
}
