// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 检测本机时间偏差：先用 SNTP（UDP 123，误差几十毫秒），不通时读明文 HTTP 响应的 Date 头（误差约 1 秒）。
//! 只读取网络时间，不改系统时间；改时间由正常端的 [`crate::Backend::set_system_time`] 完成。
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 偏差超过这个值（毫秒）就提示同步
pub const THRESHOLD_MS: i64 = 60_000;

/// 一次测量的结果
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// 标准时间 − 本机时间（毫秒）。正数 = 本机慢了
    pub offset_ms: i64,
    /// 测量完成时的本机时间（Unix 毫秒）；同步时用它加上经过的时间推算标准时间
    pub measured_at_ms: i64,
    /// 测量方式：true = SNTP
    pub precise: bool,
}

impl Reading {
    pub fn skewed(&self) -> bool {
        self.offset_ms.abs() >= THRESHOLD_MS
    }
    /// 当前的标准时间（Unix 毫秒）
    pub fn network_now_ms(&self) -> i64 {
        now_ms() + self.offset_ms
    }
}

pub fn now_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_millis() as i64,
        Err(e) => -(e.duration().as_millis() as i64),
    }
}

const NTP_UNIX_DELTA: i64 = 2_208_988_800;

fn ntp_to_unix_ms(secs: u32, frac: u32) -> i64 {
    // 1900 纪元；2036 年后高位回绕：小于 1970 的值归到下一个纪元
    let mut s = secs as i64 - NTP_UNIX_DELTA;
    if s < 0 {
        s += 1 << 32;
    }
    s * 1000 + ((frac as i64 * 1000) >> 32)
}

fn unix_ms_to_ntp(ms: i64) -> (u32, u32) {
    let s = ms.div_euclid(1000) + NTP_UNIX_DELTA;
    let frac = ((ms.rem_euclid(1000) << 32) / 1000) as u32;
    (s as u32, frac)
}

/// 单个 SNTP 服务器：返回偏差（毫秒）
pub fn sntp(server: &str, timeout: Duration) -> Result<i64, String> {
    let addr = (server, 123)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .find(|a| a.is_ipv4())
        .ok_or("no IPv4 address")?;
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    sock.connect(addr).map_err(|e| e.to_string())?;
    let mut req = [0u8; 48];
    req[0] = 0x23; // LI 0，版本 4，客户端
    let t1 = now_ms();
    let (s, f) = unix_ms_to_ntp(t1);
    req[40..44].copy_from_slice(&s.to_be_bytes());
    req[44..48].copy_from_slice(&f.to_be_bytes());
    sock.send(&req).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 96];
    let n = sock.recv(&mut buf).map_err(|e| e.to_string())?;
    let t4 = now_ms();
    if n < 48 {
        return Err("short reply".into());
    }
    let mode = buf[0] & 7;
    let stratum = buf[1];
    if mode != 4 || stratum == 0 || stratum > 15 {
        return Err(format!("bad reply (mode {mode}, stratum {stratum})"));
    }
    // 回应必须带回我们的发送时间戳，防止串包或伪造
    if buf[24..32] != req[40..48] {
        return Err("originate timestamp mismatch".into());
    }
    let rd = |o: usize| u32::from_be_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
    let t2 = ntp_to_unix_ms(rd(32), rd(36));
    let t3 = ntp_to_unix_ms(rd(40), rd(44));
    if rd(40) == 0 {
        return Err("empty transmit timestamp".into());
    }
    Ok(((t2 - t1) + (t3 - t4)) / 2)
}

/// 明文 HTTP 的 Date 头：返回偏差（毫秒）
pub fn http_date(host: &str, path: &str, timeout: Duration) -> Result<i64, String> {
    let addr = (host, 80)
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("no address")?;
    let t1 = now_ms();
    let mut s = TcpStream::connect_timeout(&addr, timeout).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(timeout)).ok();
    s.set_write_timeout(Some(timeout)).ok();
    let req = format!("HEAD {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: LetRecovery\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    while buf.len() < 16 * 1024 {
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Err(e) => {
                if buf.is_empty() {
                    return Err(e.to_string());
                }
                break;
            }
        }
    }
    let t4 = now_ms();
    let head = String::from_utf8_lossy(&buf);
    let date = head
        .lines()
        .find_map(|l| {
            l.split_once(':')
                .filter(|(k, _)| k.trim().eq_ignore_ascii_case("date"))
                .map(|(_, v)| v.trim().to_string())
        })
        .ok_or("no Date header")?;
    let server = parse_http_date(&date).ok_or_else(|| format!("bad Date header: {date}"))?;
    // Date 只到秒：取该秒的中点
    Ok(server * 1000 + 500 - (t1 + t4) / 2)
}

/// IMF-fixdate：`Sun, 06 Nov 1994 08:49:37 GMT` → Unix 秒
pub fn parse_http_date(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 5 {
        return None;
    }
    let day: u8 = parts[1].parse().ok()?;
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let month = MONTHS
        .iter()
        .position(|m| parts[2].to_ascii_lowercase().starts_with(m))? as u8
        + 1;
    let year: i32 = parts[3].parse().ok()?;
    let hms: Vec<i64> = parts[4].split(':').filter_map(|p| p.parse().ok()).collect();
    if hms.len() != 3 || !(1..=31).contains(&day) {
        return None;
    }
    let days = crate::lunar::days_from_civil(year, month, day) as i64;
    Some(days * 86_400 + hms[0] * 3600 + hms[1] * 60 + hms[2])
}

/// 依次尝试 SNTP 服务器和 HTTP 站点，返回第一个成功的测量。`region` 决定先试哪些服务器。
pub fn measure(region: &str) -> Result<Reading, String> {
    let china = matches!(region, "CN" | "HK" | "MO" | "TW");
    let ntp: &[&str] = if china {
        &[
            "ntp.aliyun.com",
            "ntp.tencent.com",
            "cn.pool.ntp.org",
            "time.windows.com",
        ]
    } else {
        &[
            "time.windows.com",
            "pool.ntp.org",
            "time.cloudflare.com",
            "ntp.aliyun.com",
        ]
    };
    let mut errors = Vec::new();
    for server in ntp {
        match sntp(server, Duration::from_millis(1500)) {
            Ok(offset_ms) => {
                return Ok(Reading {
                    offset_ms,
                    measured_at_ms: now_ms(),
                    precise: true,
                })
            }
            Err(e) => errors.push(format!("{server}: {e}")),
        }
    }
    let http: &[(&str, &str)] = if china {
        &[
            ("www.baidu.com", "/"),
            ("www.msftconnecttest.com", "/connecttest.txt"),
        ]
    } else {
        &[
            ("www.msftconnecttest.com", "/connecttest.txt"),
            ("captive.apple.com", "/"),
        ]
    };
    for (host, path) in http {
        match http_date(host, path, Duration::from_secs(3)) {
            Ok(offset_ms) => {
                return Ok(Reading {
                    offset_ms,
                    measured_at_ms: now_ms(),
                    precise: false,
                })
            }
            Err(e) => errors.push(format!("{host}: {e}")),
        }
    }
    Err(errors.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn http_date_parses() {
        assert_eq!(
            parse_http_date("Sun, 06 Nov 1994 08:49:37 GMT"),
            Some(784_111_777)
        );
        assert_eq!(
            parse_http_date("Fri, 11 Dec 2026 14:00:00 GMT"),
            Some(1_796_997_600)
        );
        assert_eq!(parse_http_date("garbage"), None);
    }
    #[test]
    fn ntp_round_trip() {
        for ms in [0i64, 1_796_997_600_123, 2_085_978_496_000 + 5_000] {
            let (s, f) = unix_ms_to_ntp(ms);
            assert!((ntp_to_unix_ms(s, f) - ms).abs() <= 1, "{ms}");
        }
    }
}
