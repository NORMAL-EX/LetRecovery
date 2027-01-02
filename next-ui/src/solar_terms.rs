// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 二十四节气：哪天是什么节气，以及主页上那天说的话。日期在 `solar_terms_data.rs`（由脚本按太阳位置算出）。
use crate::model::CivilDate;
use crate::solar_terms_data::{EARLIEST, FIRST_YEAR, YEARS};
use crate::t;

/// 这一天是第几个节气（0 = 小寒 … 23 = 冬至）；不是节气或超出表的范围时返回 None
pub fn on(date: CivilDate) -> Option<usize> {
    let year = YEARS.get(usize::try_from(date.year - FIRST_YEAR).ok()?)?;
    let first = usize::from(date.month.checked_sub(1)?) * 2;
    [first, first + 1].into_iter().find(|index| {
        EARLIEST
            .get(*index)
            .is_some_and(|earliest| date.day == earliest + (year[*index] - b'0'))
    })
}

pub fn name(index: usize) -> String {
    match index {
        0 => t!("小寒"),
        1 => t!("大寒"),
        2 => t!("立春"),
        3 => t!("雨水"),
        4 => t!("惊蛰"),
        5 => t!("春分"),
        6 => t!("清明"),
        7 => t!("谷雨"),
        8 => t!("立夏"),
        9 => t!("小满"),
        10 => t!("芒种"),
        11 => t!("夏至"),
        12 => t!("小暑"),
        13 => t!("大暑"),
        14 => t!("立秋"),
        15 => t!("处暑"),
        16 => t!("白露"),
        17 => t!("秋分"),
        18 => t!("寒露"),
        19 => t!("霜降"),
        20 => t!("立冬"),
        21 => t!("小雪"),
        22 => t!("大雪"),
        _ => t!("冬至"),
    }
}

/// 有过节气习惯的地方
pub fn observed_in(region: &str) -> bool {
    ["CN", "HK", "MO", "TW", "SG", "MY", "JP", "KR"].contains(&region)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_match_the_almanac() {
        for (year, month, day, index) in [
            (2025, 2, 3, 2),
            (2026, 3, 20, 5),
            (2026, 4, 5, 6),
            (2026, 6, 21, 11),
            (2026, 9, 23, 17),
            (2026, 12, 22, 23),
            (2027, 1, 5, 0),
            (2027, 2, 4, 2),
            (2027, 12, 22, 23),
        ] {
            assert_eq!(
                on(CivilDate::new(year, month, day)),
                Some(index),
                "{year}-{month}-{day}"
            );
            assert_eq!(on(CivilDate::new(year, month, day + 1)), None);
        }
        assert_eq!(on(CivilDate::new(2024, 12, 21)), None);
        assert_eq!(on(CivilDate::new(2101, 1, 5)), None);
    }

    #[test]
    fn every_year_has_all_of_them_in_order() {
        for year in FIRST_YEAR..FIRST_YEAR + YEARS.len() as i32 {
            let mut found = Vec::new();
            for month in 1..=12 {
                for day in 1..=31 {
                    found.extend(on(CivilDate::new(year, month, day)));
                }
            }
            assert_eq!(found, (0..24).collect::<Vec<_>>(), "{year}");
        }
    }
}
