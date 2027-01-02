// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 主页问候语：按系统位置（国家或地区）判断今天是不是节日；不是节日就按时段问候。
//!
//! 问候语以简体中文原文为翻译键，五个语言包都有译文，所以德国的节日在日文界面下也显示为日文。
//! 只收录文化性、普遍庆祝的节日；有争议的政治纪念日不收录。地区不在表里时只认公历元旦。
use crate::emoji::Emoji;
use crate::lunar::{easter, lunar_from_civil, nth_weekday};
use crate::model::CivilDate;

#[derive(Clone, Copy, Debug)]
enum Rule {
    /// 公历某月某日起连续若干天
    Fixed { month: u8, day: u8, span: u8 },
    /// 某月第 n 个星期几（0 = 星期一；n = -1 为最后一个）
    Nth { month: u8, weekday: u8, n: i8 },
    /// 复活节前后若干天（负数在前）
    Easter(i16),
    /// 农历某月某日起连续若干天（不含闰月）
    Lunar { month: u8, day: u8, span: u8 },
    /// 农历除夕（年末最后一天，大小月都对）
    LunarEve,
    /// 法国母亲节：五月最后一个星期日；与圣灵降临节同日时改到六月第一个星期日
    FrenchMothersDay,
}

#[derive(Clone, Copy, Debug)]
struct Festival {
    regions: &'static [&'static str],
    rule: Rule,
    /// 问候语原文（翻译键）
    title: &'static str,
    emoji: Emoji,
}

/// 今天的问候
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Greeting {
    /// 原文（翻译键）
    pub title: &'static str,
    pub emoji: Emoji,
    /// 是节日（不是按时段的问候）
    pub festival: bool,
}

const ALL: &[&str] = &["*"];
const GREATER_CHINA: &[&str] = &["CN", "TW", "HK", "MO", "SG"];
const CHINESE_NEW_YEAR_GREGORIAN: &[&str] = &["CN", "TW", "HK", "MO", "SG", "KR"];
const WEST: &[&str] = &[
    "US", "CA", "GB", "IE", "AU", "NZ", "DE", "AT", "CH", "FR", "BE", "LU", "NL", "IT", "ES", "PT",
    "SE", "NO", "DK", "FI", "PL", "CZ",
];
const GERMAN: &[&str] = &["DE", "AT", "CH"];
const VALENTINE: &[&str] = &[
    "CN", "TW", "HK", "MO", "SG", "JP", "KR", "US", "CA", "GB", "IE", "AU", "NZ", "DE", "AT", "CH",
    "FR", "BE", "LU", "NL", "IT", "ES", "PT", "SE", "NO", "DK", "FI", "PL", "CZ",
];
const CHRISTMAS: &[&str] = VALENTINE;
const CHRISTMAS_EVE_EAST: &[&str] = &["TW", "HK", "MO", "SG", "JP", "KR"];
const EASTER: &[&str] = &[
    "US", "CA", "GB", "IE", "AU", "NZ", "DE", "AT", "CH", "FR", "BE", "LU", "NL", "IT", "ES", "PT",
    "SE", "NO", "DK", "FI", "PL", "CZ", "HK",
];
const MOTHERS_MAY: &[&str] = &[
    "CN", "TW", "HK", "MO", "SG", "JP", "US", "CA", "AU", "NZ", "DE", "AT", "CH", "IT", "BE", "NL",
    "DK", "FI",
];
const FATHERS_JUNE: &[&str] = &[
    "CN", "HK", "MO", "SG", "JP", "US", "CA", "GB", "IE", "FR", "NL",
];
const HALLOWEEN: &[&str] = &["US", "CA", "GB", "IE", "AU", "NZ", "JP"];
const BOXING_DAY: &[&str] = &["GB", "IE", "CA", "AU", "NZ"];

macro_rules! f {
    ($regions:expr, $rule:expr, $title:literal, $emoji:ident) => {
        Festival {
            regions: $regions,
            rule: $rule,
            title: $title,
            emoji: Emoji::$emoji,
        }
    };
}

/// 按优先级排列：同一天有多个节日时取最先匹配的一个
const FESTIVALS: &[Festival] = &[
    // —— 中华传统节日（农历）
    f!(GREATER_CHINA, Rule::LunarEve, "除夕快乐", Firecracker),
    f!(
        GREATER_CHINA,
        Rule::Lunar {
            month: 1,
            day: 1,
            span: 7
        },
        "春节快乐",
        RedEnvelope
    ),
    f!(
        GREATER_CHINA,
        Rule::Lunar {
            month: 1,
            day: 15,
            span: 1
        },
        "元宵节快乐",
        RedPaperLantern
    ),
    f!(
        GREATER_CHINA,
        Rule::Lunar {
            month: 5,
            day: 5,
            span: 1
        },
        "端午安康",
        Dragon
    ),
    f!(
        GREATER_CHINA,
        Rule::Lunar {
            month: 7,
            day: 7,
            span: 1
        },
        "七夕快乐",
        MilkyWay
    ),
    f!(
        GREATER_CHINA,
        Rule::Lunar {
            month: 8,
            day: 15,
            span: 1
        },
        "中秋快乐",
        MoonCake
    ),
    f!(
        &["CN"],
        Rule::Lunar {
            month: 12,
            day: 8,
            span: 1
        },
        "腊八节快乐",
        BowlWithSpoon
    ),
    // —— 韩国（农历）：设立、秋夕各三天
    f!(&["KR"], Rule::LunarEve, "春节快乐", Kite),
    f!(
        &["KR"],
        Rule::Lunar {
            month: 1,
            day: 1,
            span: 2
        },
        "春节快乐",
        Kite
    ),
    f!(
        &["KR"],
        Rule::Lunar {
            month: 4,
            day: 8,
            span: 1
        },
        "佛诞节快乐",
        Lotus
    ),
    f!(
        &["KR"],
        Rule::Lunar {
            month: 8,
            day: 14,
            span: 3
        },
        "中秋快乐",
        FullMoon
    ),
    // —— 日本：十五夜赏月
    f!(
        &["JP"],
        Rule::Lunar {
            month: 8,
            day: 15,
            span: 1
        },
        "中秋快乐",
        MoonViewing
    ),
    // —— 新年
    f!(
        &["JP"],
        Rule::Fixed {
            month: 1,
            day: 1,
            span: 3
        },
        "新年快乐",
        PineDecoration
    ),
    f!(
        CHINESE_NEW_YEAR_GREGORIAN,
        Rule::Fixed {
            month: 1,
            day: 1,
            span: 1
        },
        "新年快乐",
        PartyPopper
    ),
    // —— 各国公历节日
    f!(
        &["CN"],
        Rule::Fixed {
            month: 3,
            day: 8,
            span: 1
        },
        "妇女节快乐",
        Tulip
    ),
    f!(
        &["CN"],
        Rule::Fixed {
            month: 5,
            day: 1,
            span: 1
        },
        "劳动节快乐",
        HammerAndWrench
    ),
    f!(
        &["FR"],
        Rule::Fixed {
            month: 5,
            day: 1,
            span: 1
        },
        "劳动节快乐",
        Blossom
    ),
    f!(
        &["CN"],
        Rule::Fixed {
            month: 6,
            day: 1,
            span: 1
        },
        "儿童节快乐",
        Balloon
    ),
    f!(
        &["TW"],
        Rule::Fixed {
            month: 4,
            day: 4,
            span: 1
        },
        "儿童节快乐",
        Balloon
    ),
    f!(
        &["KR"],
        Rule::Fixed {
            month: 5,
            day: 5,
            span: 1
        },
        "儿童节快乐",
        Balloon
    ),
    f!(
        &["JP"],
        Rule::Fixed {
            month: 5,
            day: 5,
            span: 1
        },
        "儿童节快乐",
        CarpStreamer
    ),
    f!(
        &["KR"],
        Rule::Fixed {
            month: 5,
            day: 8,
            span: 1
        },
        "父母节快乐",
        Bouquet
    ),
    f!(
        &["CN"],
        Rule::Fixed {
            month: 9,
            day: 10,
            span: 1
        },
        "教师节快乐",
        Books
    ),
    f!(
        &["TW"],
        Rule::Fixed {
            month: 9,
            day: 28,
            span: 1
        },
        "教师节快乐",
        Books
    ),
    f!(
        &["CN"],
        Rule::Fixed {
            month: 10,
            day: 1,
            span: 7
        },
        "国庆节快乐",
        Fireworks
    ),
    f!(
        &["SG"],
        Rule::Fixed {
            month: 8,
            day: 9,
            span: 1
        },
        "新加坡国庆日快乐",
        Fireworks
    ),
    f!(
        &["US"],
        Rule::Fixed {
            month: 7,
            day: 4,
            span: 1
        },
        "美国独立日快乐",
        StatueOfLiberty
    ),
    f!(
        &["CA"],
        Rule::Fixed {
            month: 7,
            day: 1,
            span: 1
        },
        "加拿大日快乐",
        MapleLeaf
    ),
    f!(
        &["FR"],
        Rule::Fixed {
            month: 7,
            day: 14,
            span: 1
        },
        "法国国庆日快乐",
        Fireworks
    ),
    f!(
        &["DE"],
        Rule::Fixed {
            month: 10,
            day: 3,
            span: 1
        },
        "德国统一日快乐",
        Handshake
    ),
    f!(
        &["KR"],
        Rule::Fixed {
            month: 10,
            day: 9,
            span: 1
        },
        "韩文日快乐",
        WritingHand
    ),
    f!(
        &["JP"],
        Rule::Nth {
            month: 1,
            weekday: 0,
            n: 2
        },
        "成人节快乐",
        Kimono
    ),
    f!(
        &["JP"],
        Rule::Fixed {
            month: 3,
            day: 3,
            span: 1
        },
        "女儿节快乐",
        JapaneseDolls
    ),
    f!(
        &["JP"],
        Rule::Fixed {
            month: 7,
            day: 7,
            span: 1
        },
        "七夕快乐",
        TanabataTree
    ),
    f!(
        &["JP"],
        Rule::Nth {
            month: 9,
            weekday: 0,
            n: 3
        },
        "敬老节快乐",
        TeacupWithoutHandle
    ),
    // —— 德语区
    f!(&["DE"], Rule::Easter(-48), "狂欢节快乐", PerformingArts),
    f!(GERMAN, Rule::Easter(39), "父亲节快乐", Necktie),
    f!(GERMAN, Rule::Easter(49), "圣灵降临节快乐", Dove),
    f!(
        &["DE"],
        Rule::Nth {
            month: 10,
            weekday: 6,
            n: 1
        },
        "丰收节快乐",
        SheafOfRice
    ),
    f!(
        &["DE", "AT"],
        Rule::Fixed {
            month: 11,
            day: 11,
            span: 1
        },
        "圣马丁节快乐",
        RedPaperLantern
    ),
    f!(
        GERMAN,
        Rule::Fixed {
            month: 12,
            day: 6,
            span: 1
        },
        "圣尼古拉节快乐",
        SantaClaus
    ),
    // —— 法国
    f!(
        &["FR"],
        Rule::Fixed {
            month: 1,
            day: 6,
            span: 1
        },
        "主显节快乐",
        Crown
    ),
    f!(
        &["FR"],
        Rule::Fixed {
            month: 2,
            day: 2,
            span: 1
        },
        "圣烛节快乐",
        Pancakes
    ),
    f!(
        &["FR"],
        Rule::Fixed {
            month: 6,
            day: 21,
            span: 1
        },
        "音乐节快乐",
        MusicalNotes
    ),
    // —— 英语国家
    f!(&["GB", "IE"], Rule::Easter(-47), "煎饼节快乐", Pancakes),
    f!(
        &["US", "IE"],
        Rule::Fixed {
            month: 3,
            day: 17,
            span: 1
        },
        "圣帕特里克节快乐",
        Shamrock
    ),
    f!(
        &["US"],
        Rule::Nth {
            month: 11,
            weekday: 3,
            n: 4
        },
        "感恩节快乐",
        Turkey
    ),
    f!(
        &["CA"],
        Rule::Nth {
            month: 10,
            weekday: 0,
            n: 2
        },
        "感恩节快乐",
        Turkey
    ),
    f!(
        BOXING_DAY,
        Rule::Fixed {
            month: 12,
            day: 26,
            span: 1
        },
        "节礼日快乐",
        WrappedGift
    ),
    // —— 复活节、母亲节、父亲节
    f!(EASTER, Rule::Easter(0), "复活节快乐", HatchingChick),
    f!(&["GB", "IE"], Rule::Easter(-21), "母亲节快乐", Bouquet),
    f!(&["FR"], Rule::FrenchMothersDay, "母亲节快乐", Bouquet),
    f!(
        MOTHERS_MAY,
        Rule::Nth {
            month: 5,
            weekday: 6,
            n: 2
        },
        "母亲节快乐",
        Bouquet
    ),
    f!(
        &["TW"],
        Rule::Fixed {
            month: 8,
            day: 8,
            span: 1
        },
        "父亲节快乐",
        Necktie
    ),
    f!(
        &["AU", "NZ"],
        Rule::Nth {
            month: 9,
            weekday: 6,
            n: 1
        },
        "父亲节快乐",
        Necktie
    ),
    f!(
        FATHERS_JUNE,
        Rule::Nth {
            month: 6,
            weekday: 6,
            n: 3
        },
        "父亲节快乐",
        Necktie
    ),
    // —— 国际性节日
    f!(
        VALENTINE,
        Rule::Fixed {
            month: 2,
            day: 14,
            span: 1
        },
        "情人节快乐",
        HeartWithRibbon
    ),
    f!(
        HALLOWEEN,
        Rule::Fixed {
            month: 10,
            day: 31,
            span: 1
        },
        "万圣节快乐",
        JackOLantern
    ),
    f!(
        &["CN"],
        Rule::Fixed {
            month: 12,
            day: 24,
            span: 1
        },
        "平安夜快乐",
        RedApple
    ),
    f!(
        CHRISTMAS_EVE_EAST,
        Rule::Fixed {
            month: 12,
            day: 24,
            span: 1
        },
        "平安夜快乐",
        ChristmasTree
    ),
    f!(
        WEST,
        Rule::Fixed {
            month: 12,
            day: 24,
            span: 1
        },
        "平安夜快乐",
        WrappedGift
    ),
    f!(
        GERMAN,
        Rule::Fixed {
            month: 12,
            day: 25,
            span: 2
        },
        "圣诞快乐",
        ChristmasTree
    ),
    f!(
        CHRISTMAS,
        Rule::Fixed {
            month: 12,
            day: 25,
            span: 1
        },
        "圣诞快乐",
        ChristmasTree
    ),
    f!(
        &["JP"],
        Rule::Fixed {
            month: 12,
            day: 31,
            span: 1
        },
        "跨年快乐",
        Bell
    ),
    f!(
        WEST,
        Rule::Fixed {
            month: 12,
            day: 31,
            span: 1
        },
        "跨年快乐",
        ClinkingGlasses
    ),
    // —— 其他地区：只认公历元旦
    f!(
        ALL,
        Rule::Fixed {
            month: 1,
            day: 1,
            span: 1
        },
        "新年快乐",
        PartyPopper
    ),
];

impl Rule {
    fn matches(self, date: CivilDate) -> bool {
        match self {
            Rule::Fixed { month, day, span } => {
                let start = CivilDate::new(date.year, month, day).days();
                let d = date.days();
                d >= start && d < start + span as i32
            }
            Rule::Nth { month, weekday, n } => {
                nth_weekday(date.year, month, weekday, n) == Some(date)
            }
            Rule::Easter(offset) => easter(date.year).add_days(offset as i32) == date,
            Rule::Lunar { month, day, span } => (0..span as i32).any(|back| {
                lunar_from_civil(date.add_days(-back))
                    .is_some_and(|l| !l.leap && l.month == month && l.day == day)
            }),
            Rule::LunarEve => lunar_from_civil(date).is_some_and(|l| l.year_end),
            Rule::FrenchMothersDay => {
                let last_may = nth_weekday(date.year, 5, 6, -1);
                let pentecost = easter(date.year).add_days(49);
                let day = if last_may == Some(pentecost) {
                    nth_weekday(date.year, 6, 6, 1)
                } else {
                    last_may
                };
                day == Some(date)
            }
        }
    }
}

/// 今天（`date`）在 `region`（ISO 两位字母）是什么节日
pub fn festival(date: CivilDate, region: &str) -> Option<Greeting> {
    let region = region.trim().to_ascii_uppercase();
    FESTIVALS
        .iter()
        .filter(|f| f.regions == ALL || f.regions.contains(&region.as_str()))
        .find(|f| f.rule.matches(date))
        .map(|f| Greeting {
            title: f.title,
            emoji: f.emoji,
            festival: true,
        })
}

/// 按时段问候：5–12 点早上，12–18 点下午，其余晚上
pub fn time_greeting(hour: u8) -> Greeting {
    match hour {
        5..=11 => Greeting {
            title: "早上好",
            emoji: Emoji::Sunrise,
            festival: false,
        },
        12..=17 => Greeting {
            title: "下午好",
            emoji: Emoji::Sun,
            festival: false,
        },
        _ => Greeting {
            title: "晚上好",
            emoji: Emoji::CrescentMoon,
            festival: false,
        },
    }
}

/// 今天的问候语
pub fn greeting(date: CivilDate, hour: u8, region: &str) -> Greeting {
    festival(date, region).unwrap_or_else(|| time_greeting(hour))
}

/// 愚人节（4 月 1 日，各地相同）
pub fn is_april_fools(date: CivilDate) -> bool {
    date.month == 4 && date.day == 1
}

/// 全部问候语原文（检查语言包是否齐全）
pub fn all_titles() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = FESTIVALS.iter().map(|f| f.title).collect();
    v.extend(["早上好", "下午好", "晚上好", "愚人节快乐"]);
    v.sort_unstable();
    v.dedup();
    v
}

/// LetRecovery 自己的纪念日：2026 年 1 月 1 日写下第一行代码，2026 年 1 月 25 日第一次提交到 git。
/// 每年这两天，主页和窗口的标题会变，并带上雪花。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Milestone {
    /// 第一行代码，过了几年
    FirstLine(i32),
    /// 第一次提交，过了几年
    FirstCommit(i32),
}

/// 起始的那一年
const MILESTONE_YEAR: i32 = 2026;

pub fn milestone(date: CivilDate) -> Option<Milestone> {
    let years = date.year - MILESTONE_YEAR;
    match (date.month, date.day) {
        _ if years < 0 => None,
        (1, 1) => Some(Milestone::FirstLine(years)),
        (1, 25) => Some(Milestone::FirstCommit(years)),
        _ => None,
    }
}

impl Milestone {
    /// (标题, 说明)
    pub fn text(self) -> (String, String) {
        match self {
            Milestone::FirstLine(0) => (
                crate::t!("LetRecovery 诞生了"),
                crate::t!("2026 年 1 月 1 日，写下了第一行代码。"),
            ),
            Milestone::FirstLine(years) => (
                crate::t!("新年快乐，LetRecovery {} 岁了", years),
                crate::t!("2026 年 1 月 1 日，写下了第一行代码。"),
            ),
            Milestone::FirstCommit(0) => (
                crate::t!("LetRecovery 的第一次提交"),
                crate::t!("2026 年 1 月 25 日，代码第一次提交到 git。"),
            ),
            Milestone::FirstCommit(years) => (
                crate::t!("第一次提交 {} 周年", years),
                crate::t!("2026 年 1 月 25 日，代码第一次提交到 git。"),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn title(y: i32, m: u8, d: u8, region: &str) -> Option<&'static str> {
        festival(CivilDate::new(y, m, d), region).map(|g| g.title)
    }

    #[test]
    fn milestones_return_every_year_after_the_project_started() {
        assert_eq!(milestone(CivilDate::new(2025, 1, 1)), None);
        assert_eq!(
            milestone(CivilDate::new(2026, 1, 1)),
            Some(Milestone::FirstLine(0))
        );
        // 2027 年元旦是 1 岁
        assert_eq!(
            milestone(CivilDate::new(2027, 1, 1)),
            Some(Milestone::FirstLine(1))
        );
        assert_eq!(
            milestone(CivilDate::new(2027, 1, 25)),
            Some(Milestone::FirstCommit(1))
        );
        assert_eq!(milestone(CivilDate::new(2027, 1, 24)), None);
    }

    #[test]
    fn chinese_festivals() {
        assert_eq!(title(2026, 2, 16, "CN"), Some("除夕快乐"));
        assert_eq!(title(2026, 2, 17, "CN"), Some("春节快乐"));
        assert_eq!(title(2026, 2, 23, "CN"), Some("春节快乐")); // 初七
        assert_eq!(title(2026, 2, 24, "CN"), None); // 初八
        assert_eq!(title(2026, 3, 3, "CN"), Some("元宵节快乐"));
        assert_eq!(title(2026, 6, 19, "CN"), Some("端午安康"));
        assert_eq!(title(2026, 9, 25, "CN"), Some("中秋快乐"));
        assert_eq!(title(2026, 10, 1, "CN"), Some("国庆节快乐"));
        assert_eq!(title(2026, 10, 7, "CN"), Some("国庆节快乐"));
        assert_eq!(title(2026, 10, 8, "CN"), None);
        assert_eq!(title(2026, 12, 24, "CN"), Some("平安夜快乐"));
        assert_eq!(title(2027, 2, 14, "CN"), Some("情人节快乐"));
        assert_eq!(title(2027, 2, 6, "TW"), Some("春节快乐"));
        assert_eq!(title(2026, 10, 1, "TW"), None); // 不收录有争议的纪念日
    }
    #[test]
    fn other_regions() {
        assert_eq!(title(2026, 10, 3, "DE"), Some("德国统一日快乐"));
        assert_eq!(title(2026, 5, 14, "DE"), Some("父亲节快乐")); // 2026 耶稣升天节
        assert_eq!(title(2026, 2, 16, "DE"), Some("狂欢节快乐")); // 2026 玫瑰星期一
        assert_eq!(title(2026, 12, 26, "DE"), Some("圣诞快乐"));
        assert_eq!(title(2026, 11, 26, "US"), Some("感恩节快乐"));
        assert_eq!(title(2026, 10, 12, "CA"), Some("感恩节快乐"));
        assert_eq!(title(2026, 4, 5, "FR"), Some("复活节快乐"));
        assert_eq!(title(2026, 5, 31, "FR"), Some("母亲节快乐"));
        assert_eq!(title(2026, 3, 15, "GB"), Some("母亲节快乐"));
        assert_eq!(title(2026, 2, 17, "KR"), Some("春节快乐"));
        assert_eq!(title(2026, 2, 16, "KR"), Some("春节快乐"));
        assert_eq!(title(2026, 2, 18, "KR"), Some("春节快乐"));
        assert_eq!(title(2026, 9, 24, "KR"), Some("中秋快乐"));
        assert_eq!(title(2026, 1, 12, "JP"), Some("成人节快乐"));
        assert_eq!(title(2026, 1, 3, "JP"), Some("新年快乐"));
        assert_eq!(title(2026, 1, 1, "BR"), Some("新年快乐"));
        assert_eq!(title(2026, 12, 25, "BR"), None);
    }
    #[test]
    fn french_mothers_day_moves_for_pentecost() {
        // 2024：圣灵降临节 5 月 19 日，五月最后一个星期日是 26 日 → 不冲突
        assert_eq!(title(2024, 5, 26, "FR"), Some("母亲节快乐"));
        // 2050：复活节 4 月 10 日，圣灵降临节 5 月 29 日 = 五月最后一个星期日 → 改到 6 月 5 日
        assert_eq!(title(2050, 6, 5, "FR"), Some("母亲节快乐"));
    }
    #[test]
    fn every_greeting_is_translated() {
        for code in ["en-US", "ja-JP", "ko-KR", "fr-FR", "de-DE"] {
            let path = format!(
                "{}/../assets/release/lang/{code}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let text = std::fs::read_to_string(&path).unwrap();
            let v: serde_json::Value = serde_json::from_str(&text).unwrap();
            let data = v["data"].as_object().unwrap();
            for t in all_titles() {
                assert!(data.contains_key(t), "{code} lacks {t}");
            }
        }
    }
    #[test]
    fn time_of_day() {
        assert_eq!(time_greeting(6).title, "早上好");
        assert_eq!(time_greeting(14).title, "下午好");
        assert_eq!(time_greeting(23).title, "晚上好");
        assert_eq!(time_greeting(2).title, "晚上好");
    }
}
