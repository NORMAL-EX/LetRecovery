// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 本地时间。
//!
//! 系统没有时区资料时（精简过的系统、注册表损坏），`chrono::Local::now()` 会直接崩溃，写日志这种小事也会让程序闪退。
//! 所以取本地时间一律用这里的：查不到时区时，用系统时钟上本地时间和标准时间的差。

use chrono::{DateTime, Duration, FixedOffset, Local, LocalResult, TimeZone, Utc};

pub fn now() -> DateTime<FixedOffset> {
    at(Utc::now())
}

/// 某个时刻是本地的几点；按那时候的时差算（夏令时）
pub fn at(time: impl Into<DateTime<Utc>>) -> DateTime<FixedOffset> {
    let time = time.into();
    if has_time_zone(time) {
        time.with_timezone(&Local).fixed_offset()
    } else {
        time.with_timezone(&clock_offset())
    }
}

/// 查不到时区资料时，这个函数只返回“没有”，不会崩溃。夏令时跳过的那一小时也是“没有”，隔几小时再问一次
fn has_time_zone(time: DateTime<Utc>) -> bool {
    let time = time.naive_utc();
    [time, time + Duration::hours(4)]
        .iter()
        .any(|time| !matches!(Local.offset_from_local_datetime(time), LocalResult::None))
}

fn clock_offset() -> FixedOffset {
    use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

    // 两次之间可能刚好跨过一分钟，所以按一刻钟取整：世界上的时差都是一刻钟的整数倍
    let (local, utc) = unsafe { (GetLocalTime(), GetSystemTime()) };
    let seconds = |t: windows::Win32::Foundation::SYSTEMTIME| {
        Utc.with_ymd_and_hms(
            t.wYear.into(),
            t.wMonth.into(),
            t.wDay.into(),
            t.wHour.into(),
            t.wMinute.into(),
            t.wSecond.into(),
        )
        .single()
        .map(|t| t.timestamp())
    };
    let quarters = seconds(local)
        .zip(seconds(utc))
        .map_or(0, |(local, utc)| (local - utc + 450).div_euclid(900));
    i32::try_from(quarters * 900)
        .ok()
        .and_then(FixedOffset::east_opt)
        .unwrap_or(FixedOffset::east_opt(0).expect("zero is a valid offset"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 有没有时区资料都能算，而且两种办法对得上
    #[test]
    fn local_time_never_panics() {
        let time = Utc.with_ymd_and_hms(2026, 12, 31, 12, 0, 0).unwrap();
        assert_eq!(at(time).timestamp(), time.timestamp());
        assert_eq!(now().offset(), at(Utc::now()).offset());
        let offset = clock_offset().local_minus_utc();
        assert_eq!(offset % 900, 0);
        assert!((-12 * 3600..=14 * 3600).contains(&offset), "{offset}");
        if has_time_zone(Utc::now()) {
            assert_eq!(now().offset().local_minus_utc(), offset);
        }
    }
}
