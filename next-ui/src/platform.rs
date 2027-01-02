// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 平台信息：系统位置（决定显示哪个国家或地区的节日）与测试用的日期覆盖。
use crate::model::{CivilDate, LocalMoment};

/// Windows“设置 → 时间和语言 → 区域 → 国家或地区”的两位代码（如 CN、DE）。读不到时返回空串。
pub fn system_region() -> String {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{GetGeoInfoW, GetUserGeoID, GEOCLASS_NATION, GEO_ISO2};
        // GetUserGeoID / GetGeoInfoW 自 Windows XP 起就有（kernel32），Win7 与 PE 都能用
        unsafe {
            let id = GetUserGeoID(GEOCLASS_NATION);
            if id <= 0 {
                return String::new();
            }
            let mut buf = [0u16; 8];
            let n = GetGeoInfoW(id, GEO_ISO2, Some(&mut buf), 0);
            if n <= 1 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..(n as usize - 1).min(buf.len())])
                .trim()
                .to_ascii_uppercase()
        }
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

/// 解析测试用日期：`2027-04-01` 或 `2027-04-01T10`（时刻缺省为 12 点）
pub fn parse_moment(s: &str) -> Option<LocalMoment> {
    let s = s.trim();
    let (date, hour) = match s.split_once(['T', ' ']) {
        Some((d, h)) => (d, h.split(':').next()?.parse::<u8>().ok()?),
        None => (s, 12),
    };
    let mut it = date.split('-');
    let year = it.next()?.parse::<i32>().ok()?;
    let month = it.next()?.parse::<u8>().ok()?;
    let day = it.next()?.parse::<u8>().ok()?;
    if !(1..=12).contains(&month)
        || day == 0
        || day > crate::lunar::days_in_month(year, month)
        || hour > 23
    {
        return None;
    }
    Some(LocalMoment {
        date: CivilDate::new(year, month, day),
        hour,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moments() {
        assert_eq!(
            parse_moment("2027-04-01"),
            Some(LocalMoment {
                date: CivilDate::new(2027, 4, 1),
                hour: 12
            })
        );
        assert_eq!(
            parse_moment("2026-12-24T20"),
            Some(LocalMoment {
                date: CivilDate::new(2026, 12, 24),
                hour: 20
            })
        );
        assert_eq!(parse_moment("2026-02-30"), None);
        assert_eq!(parse_moment("nonsense"), None);
    }
}
