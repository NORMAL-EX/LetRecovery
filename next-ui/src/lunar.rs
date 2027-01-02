// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 公历日期工具与农历换算（农历数据见 `lunar_data.rs`，覆盖 1901–2100 年）。
use crate::lunar_data::{FIRST_YEAR, YEARS};
use crate::model::CivilDate;

/// 1970-01-01 起的天数（Howard Hinnant 的 days_from_civil）
pub fn days_from_civil(y: i32, m: u8, d: u8) -> i32 {
    let (m, d) = (m as i32, d as i32);
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i32) -> CivilDate {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    CivilDate {
        year: if m <= 2 { y + 1 } else { y },
        month: m as u8,
        day: d as u8,
    }
}

impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> CivilDate {
        CivilDate { year, month, day }
    }
    pub fn days(self) -> i32 {
        days_from_civil(self.year, self.month, self.day)
    }
    /// 0 = 星期一 … 6 = 星期日
    pub fn weekday(self) -> u8 {
        (self.days() + 3).rem_euclid(7) as u8
    }
    pub fn add_days(self, n: i32) -> CivilDate {
        civil_from_days(self.days() + n)
    }
    pub fn from_unix(secs: i64) -> CivilDate {
        civil_from_days(secs.div_euclid(86_400) as i32)
    }
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// 某月第 n 个星期几（n 从 1 开始；n = -1 表示最后一个）。weekday：0 = 星期一
pub fn nth_weekday(year: i32, month: u8, weekday: u8, n: i8) -> Option<CivilDate> {
    if n > 0 {
        let first = CivilDate::new(year, month, 1).weekday();
        let day = 1 + (weekday as i32 - first as i32).rem_euclid(7) + 7 * (n as i32 - 1);
        (day <= days_in_month(year, month) as i32).then(|| CivilDate::new(year, month, day as u8))
    } else {
        let last = days_in_month(year, month);
        let lw = CivilDate::new(year, month, last).weekday();
        let day = last as i32 - (lw as i32 - weekday as i32).rem_euclid(7);
        Some(CivilDate::new(year, month, day as u8))
    }
}

/// 复活节（格里历，匿名算法）
pub fn easter(year: i32) -> CivilDate {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    CivilDate::new(year, month as u8, day as u8)
}

/// 农历日期
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub leap: bool,
    /// 农历年的最后一天（除夕）
    pub year_end: bool,
}

/// 公历 → 农历；超出 1901–2100 返回 None
pub fn lunar_from_civil(date: CivilDate) -> Option<LunarDate> {
    let days = date.days();
    let idx = match YEARS.binary_search_by_key(&days, |e| e.1) {
        Ok(i) => i,
        Err(0) => return None,
        Err(i) => i - 1,
    };
    let (year, start, leap, bits) = YEARS[idx];
    debug_assert_eq!(year, FIRST_YEAR + idx as i32);
    let count = if leap > 0 { 13 } else { 12 };
    let mut offset = days - start;
    for i in 0..count {
        let len = if bits >> i & 1 == 1 { 30 } else { 29 };
        if offset < len {
            let (month, is_leap) = if leap > 0 && i == leap as usize {
                (leap, true)
            } else if leap > 0 && i > leap as usize {
                (i as u8, false)
            } else {
                (i as u8 + 1, false)
            };
            return Some(LunarDate {
                year,
                month,
                day: offset as u8 + 1,
                leap: is_leap,
                year_end: i == count - 1 && offset == len - 1,
            });
        }
        offset -= len;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lunar(y: i32, m: u8, d: u8) -> (u8, u8, bool) {
        let l = lunar_from_civil(CivilDate::new(y, m, d)).unwrap();
        (l.month, l.day, l.leap)
    }
    #[test]
    fn civil_round_trip() {
        for z in -30_000..60_000 {
            assert_eq!(civil_from_days(z).days(), z);
        }
        assert_eq!(CivilDate::new(1970, 1, 1).weekday(), 3);
        assert_eq!(CivilDate::new(2026, 12, 11).weekday(), 4);
    }
    #[test]
    fn known_lunar_dates() {
        assert_eq!(lunar(2026, 2, 17), (1, 1, false)); // 2026 春节
        assert_eq!(lunar(2026, 3, 3), (1, 15, false)); // 元宵
        assert_eq!(lunar(2026, 6, 19), (5, 5, false)); // 端午
        assert_eq!(lunar(2026, 9, 25), (8, 15, false)); // 中秋
        assert_eq!(lunar(2027, 2, 6), (1, 1, false));
        assert_eq!(lunar(2023, 3, 22), (2, 1, true)); // 2023 闰二月初一
        assert!(
            lunar_from_civil(CivilDate::new(2026, 2, 16))
                .unwrap()
                .year_end
        ); // 2026 除夕
        assert!(
            lunar_from_civil(CivilDate::new(2025, 1, 28))
                .unwrap()
                .year_end
        ); // 2025 除夕（小月，廿九）
    }
    #[test]
    fn easter_dates() {
        assert_eq!(easter(2024), CivilDate::new(2024, 3, 31));
        assert_eq!(easter(2025), CivilDate::new(2025, 4, 20));
        assert_eq!(easter(2026), CivilDate::new(2026, 4, 5));
        assert_eq!(easter(2027), CivilDate::new(2027, 3, 28));
    }
    #[test]
    fn weekday_rules() {
        assert_eq!(
            nth_weekday(2026, 11, 3, 4),
            Some(CivilDate::new(2026, 11, 26))
        ); // 美国感恩节
        assert_eq!(
            nth_weekday(2026, 5, 6, 2),
            Some(CivilDate::new(2026, 5, 10))
        ); // 母亲节
        assert_eq!(
            nth_weekday(2026, 5, 6, -1),
            Some(CivilDate::new(2026, 5, 31))
        );
    }
}
