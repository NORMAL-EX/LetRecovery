// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 主页问候语下面的提示：根据这台电脑的实际情况决定说什么。
//!
//! [`insights`] 只看传进来的数据，不读系统，所以每一条都能在测试里走到。规则：
//! - 先说需要处理的事（时间不对、C 盘空间不足、上次没进 PE），再说值得知道的事，都没有时给一条使用建议；
//! - 一种情况只有一种说法，用书面语，不开玩笑；标题说明情况，说明里写影响或做法；
//! - 能动手解决的附带一个操作（[`Act`]）。
use crate::i18n::{format_bytes, format_date, format_span};
use crate::model::{CivilDate, LocalMoment, SystemPage};
use crate::t;

/// 主页显示的本机概况。读不到的项目留默认值，不显示、也不据此提示
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PcFacts {
    /// 产品名称，如“Windows 11 专业版”
    pub os_name: String,
    /// 24H2、22H2、SP1 等
    pub os_version: String,
    pub build: u32,
    /// 系统安装时间（Unix 秒，0 = 不知道）
    pub installed_at: i64,
    pub computer: String,
    pub cpu: String,
    pub cores: u32,
    pub threads: u32,
    pub memory_total: u64,
    pub memory_free: u64,
    /// 已插的内存条数、插槽数
    pub memory_sticks: u32,
    pub memory_slots: u32,
    pub gpu: String,
    /// 系统所在的硬盘
    pub disk_model: String,
    pub disk_bytes: u64,
    /// None = 不知道
    pub disk_ssd: Option<bool>,
    pub disk_nvme: bool,
    /// 系统盘，如 `C:`
    pub drive: String,
    pub drive_total: u64,
    pub drive_free: u64,
    /// 开机到现在的秒数
    pub uptime: u64,
    pub battery: Option<Battery>,
    pub uefi: Option<bool>,
    pub secure_boot: Option<bool>,
    pub encrypted: bool,
    /// 主板固件的发布年份
    pub firmware_year: Option<i32>,
    pub virtual_machine: bool,
    pub pe: bool,
    /// 上次重启后没有进入安装环境
    pub pe_missed: bool,
    /// 硬盘自检报告快要坏了
    pub disk_failing: bool,
    /// 还锁着的 BitLocker 分区，如 `D`
    pub locked_drives: Vec<String>,
    /// 没有装驱动的设备数
    pub missing_drivers: u32,
    /// Windows 更新装好了，等着重启
    pub restart_pending: bool,
    /// 时区与 UTC 相差的分钟数
    pub utc_offset: Option<i32>,
    /// 回收站里的东西有多大
    pub recycle_bytes: u64,
    /// 跟着开机启动的软件数
    pub startup_items: u32,
    /// 上次用本程序备份系统的时间（Unix 秒）；None = 不知道，0 = 没有备份过
    pub backup_at: Option<i64>,
    pub offline: bool,
    /// 屏幕现在的刷新率，以及这个分辨率下最高的刷新率
    pub refresh_rate: Option<(u32, u32)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    /// 接着电源
    pub plugged: bool,
    /// 现在能充到新电池的百分之几
    pub health: Option<u8>,
}

impl PcFacts {
    fn free_ratio(&self) -> f64 {
        if self.drive_total == 0 {
            1.0
        } else {
            self.drive_free as f64 / self.drive_total as f64
        }
    }
}

/// 时间同步进行到哪一步
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SyncStage {
    #[default]
    Idle,
    Running,
    Failed,
    /// 刚刚同步成功
    Done,
}

/// 判断用到的全部情况
#[derive(Clone, Debug)]
pub struct Situation<'a> {
    pub facts: &'a PcFacts,
    /// 标准时间减本机时间（毫秒）：正数 = 本机慢了；None = 还没测到
    pub offset_ms: Option<i64>,
    /// 同步之前慢 / 快了多少（刚同步成功时用来换说法）
    pub offset_before_ms: i64,
    pub sync: SyncStage,
    /// 本机时钟（Unix 秒）
    pub now: i64,
    /// 程序的构建时间（Unix 秒，0 = 不知道）
    pub built_at: i64,
    pub moment: LocalMoment,
    /// 小白模式：只保留能在主页直接完成的事
    pub easy: bool,
    /// 用户所在的国家或地区（两位代码）
    pub region: &'a str,
}

/// 附带的操作
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    SyncTime,
    CleanDisk,
    ExpandC,
    Install,
    Backup,
    Hardware,
    /// 解锁 BitLocker 分区
    Unlock,
    /// 打开 Windows 自己的设置页面
    Settings(SystemPage),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// 影响使用，应该先处理
    Alert,
    /// 值得处理
    Notice,
    /// 供了解
    Info,
    /// 使用建议：没有别的可说时才用
    Tip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Insight {
    /// 稳定的标识
    pub id: &'static str,
    pub level: Level,
    pub title: String,
    pub body: String,
    pub act: Option<Act>,
}

/// 本机时间偏差超过这么多才提示（与 [`crate::clock::THRESHOLD_MS`] 一致）
const SKEW_MS: i64 = crate::clock::THRESHOLD_MS;
const DAY_MS: i64 = 86_400_000;
const GB: u64 = 1024 * 1024 * 1024;

#[derive(Default)]
struct Picker {
    out: Vec<Insight>,
}

impl Picker {
    fn add(
        &mut self,
        id: &'static str,
        level: Level,
        act: Option<Act>,
        title: String,
        body: String,
    ) {
        self.out.push(Insight {
            id,
            level,
            title,
            body,
            act,
        });
    }
}

/// 所有适用的提示，最要紧的在最前面。至少有一条
pub fn insights(s: &Situation) -> Vec<Insight> {
    let mut p = Picker::default();
    clock(s, &mut p);
    if s.facts.pe_missed {
        p.add(
            "pe_missed",
            Level::Alert,
            Some(Act::Install),
            t!("上次未能进入安装环境"),
            t!("已改用兼容显示模式，请重试。"),
        );
    }
    disk(s, &mut p);
    system(s, &mut p);
    care(s, &mut p);
    machine(s, &mut p);
    tips(s, &mut p);
    let mut out = p.out;
    // 稳定排序：同一级里保持上面的先后
    out.sort_by_key(|i| i.level);
    if s.easy {
        // 小白模式里没有工具箱和备份页：去掉做不了的操作
        for insight in &mut out {
            if !matches!(
                insight.act,
                Some(Act::SyncTime | Act::Install | Act::Settings(_)) | None
            ) {
                insight.act = None;
            }
        }
    }
    out
}

/// 比程序的构建时间还早（留一天余量，避开时区差异）
fn before_build(s: &Situation) -> bool {
    s.built_at > 0 && s.now + 86_400 < s.built_at
}

fn clock(s: &Situation, p: &mut Picker) {
    let sync = Some(Act::SyncTime);
    match s.sync {
        // 刚同步成功：换成结果
        SyncStage::Done => {
            let body = if s.offset_before_ms.abs() >= SKEW_MS {
                t!("已修正 {} 的偏差。", format_span(s.offset_before_ms))
            } else {
                t!("系统时间与标准时间一致。")
            };
            p.add("sync_done", Level::Alert, None, t!("系统时间已校准"), body);
            return;
        }
        SyncStage::Failed => {
            p.add(
                "sync_failed",
                Level::Alert,
                sync,
                t!("无法同步时间"),
                t!("请检查网络连接后重试，或在 Windows 设置中手动修改时间。"),
            );
            return;
        }
        SyncStage::Idle | SyncStage::Running => {}
    }
    // 离线时测不到标准时间，但比构建时间还早就一定不对
    if before_build(s) {
        let date = CivilDate::from_unix(s.now);
        p.add(
            "before_build",
            Level::Alert,
            sync,
            t!("系统时间不正确"),
            t!(
                "当前系统时间为 {}，早于本程序的发布日期。",
                format_date(date.year, date.month, date.day)
            ),
        );
        return;
    }
    let Some(offset) = s.offset_ms.filter(|offset| offset.abs() >= SKEW_MS) else {
        return;
    };
    let span = format_span(offset);
    if offset >= DAY_MS {
        p.add(
            "slow_days",
            Level::Alert,
            sync,
            t!("系统时间比标准时间慢 {}", span),
            t!("如果同步后再次变慢，可能是主板电池电量不足。"),
        );
    } else if offset > 0 {
        p.add(
            "slow",
            Level::Alert,
            sync,
            t!("系统时间比标准时间慢 {}", span),
            t!("时间不准确可能导致网页无法打开或软件无法登录。"),
        );
    } else {
        p.add(
            "fast",
            Level::Alert,
            sync,
            t!("系统时间比标准时间快 {}", span),
            t!("网站证书可能被判定为过期，导致网页和更新无法打开。"),
        );
    }
}

fn disk(s: &Situation, p: &mut Picker) {
    let f = s.facts;
    if f.drive_total == 0 || f.pe {
        return;
    }
    let drive = f.drive.trim_end_matches(':').to_string();
    let (free, total) = (format_bytes(f.drive_free), format_bytes(f.drive_total));
    if f.drive_free < 3 * GB || f.free_ratio() < 0.03 {
        p.add(
            "disk_full",
            Level::Alert,
            Some(Act::CleanDisk),
            t!("{} 盘空间不足", drive),
            t!("仅剩 {}，更新可能无法安装，文件可能无法保存。", free),
        );
    } else if f.free_ratio() < 0.12 {
        p.add(
            "disk_low",
            Level::Notice,
            Some(Act::CleanDisk),
            t!("{} 盘可用空间较少", drive),
            t!("剩余 {}，共 {}。建议清理不需要的文件。", free, total),
        );
    } else if f.drive_total < 100 * GB && f.disk_bytes > f.drive_total * 2 {
        p.add(
            "disk_small",
            Level::Info,
            Some(Act::ExpandC),
            t!("{} 盘容量较小", drive),
            t!("共 {}，可以从同一磁盘的其他分区调整部分空间。", total),
        );
    }
    if f.disk_ssd == Some(false) && !f.virtual_machine {
        p.add(
            "hdd",
            Level::Info,
            Some(Act::Hardware),
            t!("系统安装在机械硬盘上"),
            t!("更换为固态硬盘可以明显缩短启动时间。"),
        );
    }
}

/// 普通版本停止更新的日期：(构建号, 名称, 年, 月)。来源：Microsoft 生命周期页面（家庭版与专业版）
const RETIRED: [(u32, &str, i32, u8); 5] = [
    (22000, "21H2", 2023, 10),
    (22621, "22H2", 2024, 10),
    (22631, "23H2", 2025, 11),
    (26100, "24H2", 2026, 10),
    (26200, "25H2", 2027, 10),
];

/// 长期服务版、企业版、教育版的支持期限不同，不能按普通版本判断
fn long_term_edition(name: &str) -> bool {
    let name = name.to_lowercase();
    [
        "ltsc",
        "ltsb",
        "enterprise",
        "education",
        "iot",
        "server",
        "企业",
        "教育",
    ]
    .iter()
    .any(|word| name.contains(word))
}

fn system(s: &Situation, p: &mut Picker) {
    let f = s.facts;
    if f.pe || f.build == 0 {
        return;
    }
    let today = s.moment.date;
    let reinstall = Some(Act::Install);
    let long_term = long_term_edition(&f.os_name);
    match f.build {
        // LetRecovery 只能在 Windows 7 及以上运行，更早的系统不会走到这里
        7000..=8999 => p.add(
            "os_7",
            Level::Notice,
            reinstall,
            t!("Windows 7 已停止支持"),
            t!("自 2020 年 1 月起不再提供安全更新，建议升级系统。"),
        ),
        9000..=9999 => p.add(
            "os_8",
            Level::Notice,
            reinstall,
            t!("Windows 8 已停止支持"),
            t!("自 2023 年 1 月起不再提供安全更新，建议升级系统。"),
        ),
        10000..=19044 if !long_term => p.add(
            "os_10_old",
            Level::Notice,
            reinstall,
            t!("Windows 10 {} 已停止更新", version(f)),
            t!("建议安装较新的版本。"),
        ),
        19045..=21999 if !long_term => p.add(
            "os_10",
            Level::Notice,
            reinstall,
            t!("Windows 10 已停止常规更新"),
            t!("自 2025 年 10 月起不再提供常规更新，可以升级到 Windows 11。"),
        ),
        22000..=29999 if !long_term => {
            let current = (today.year, today.month);
            let retired = RETIRED
                .iter()
                .find(|(build, ..)| *build == f.build)
                .filter(|(_, _, year, month)| current > (*year, *month));
            if let Some((_, name, ..)) = retired {
                p.add(
                    "os_11_old",
                    Level::Notice,
                    Some(Act::Settings(SystemPage::Update)),
                    t!("Windows 11 {} 已停止更新", name),
                    t!("请在 Windows 更新中安装新版本，以继续接收安全更新。"),
                );
            }
        }
        _ => {}
    }
    if f.installed_at > 0 && s.now > f.installed_at && !before_build(s) {
        installed(s, p);
    }
}

fn version(f: &PcFacts) -> String {
    if f.os_version.is_empty() {
        f.build.to_string()
    } else {
        f.os_version.clone()
    }
}

/// 系统装了多久
fn installed(s: &Situation, p: &mut Picker) {
    let since = CivilDate::from_unix(s.facts.installed_at);
    let today = s.moment.date;
    let days = today.days() - since.days();
    let years =
        today.year - since.year - i32::from((today.month, today.day) < (since.month, since.day));
    if (0..=7).contains(&days) {
        p.add(
            "fresh",
            Level::Notice,
            Some(Act::Backup),
            t!("系统刚刚安装完成"),
            t!("建议现在创建备份，以便日后还原。"),
        );
    } else if years >= 6 {
        p.add(
            "very_old_install",
            Level::Info,
            Some(Act::Install),
            t!("当前系统已使用 {} 年", years),
            t!("如果运行缓慢，可以考虑重新安装。"),
        );
    } else if years >= 3 {
        p.add(
            "old_install",
            Level::Info,
            Some(Act::Backup),
            t!("当前系统已使用 {} 年", years),
            t!("建议定期创建备份。"),
        );
    }
}

fn machine(s: &Situation, p: &mut Picker) {
    let f = s.facts;
    if f.pe {
        p.add(
            "pe",
            Level::Info,
            Some(Act::Install),
            t!("当前为 PE 环境"),
            t!("可以直接安装或还原系统。"),
        );
        return;
    }
    if let Some(b) = f.battery {
        if b.percent < 20 && !b.plugged {
            p.add(
                "battery_low",
                Level::Notice,
                None,
                t!("电池电量仅剩 {}%", b.percent),
                t!("安装或备份系统前，请先连接电源。"),
            );
        }
        if let Some(health) = b.health.filter(|health| (1..60).contains(health)) {
            p.add(
                "battery_worn",
                Level::Info,
                None,
                t!("电池容量已下降"),
                t!("当前最大容量约为设计容量的 {}%。", health),
            );
        }
    }
    let days = f.uptime / 86_400;
    if days >= 7 {
        let level = if days >= 30 {
            Level::Notice
        } else {
            Level::Info
        };
        p.add(
            "uptime",
            level,
            None,
            t!("电脑已连续运行 {} 天", days),
            t!("重新启动后，更新和驱动程序才能完全生效。"),
        );
    }
    // 内存
    let gb = ((f.memory_total as f64) / GB as f64).round() as u32;
    if f.memory_total > 0 {
        if f.memory_free * 100 < f.memory_total * 12 {
            p.add(
                "memory_full",
                Level::Info,
                None,
                t!("可用内存不足"),
                t!(
                    "剩余 {}，关闭不使用的软件可以释放内存。",
                    format_bytes(f.memory_free)
                ),
            );
        }
        if gb <= 4 {
            p.add(
                "memory_small",
                Level::Info,
                Some(Act::Hardware),
                t!("内存容量为 {} GB", gb),
                t!("同时运行较多软件时，速度可能较慢。"),
            );
        } else if f.memory_sticks == 1 && f.memory_slots >= 2 {
            p.add(
                "memory_single",
                Level::Info,
                Some(Act::Hardware),
                t!("仅安装了一条内存"),
                t!("再安装一条相同规格的内存组成双通道，可以提升核芯显卡的性能。"),
            );
        }
    }
    let gpu = f.gpu.to_lowercase();
    if gpu.contains("basic display") || gpu.contains("基本显示") {
        p.add(
            "gpu_driver",
            Level::Notice,
            Some(Act::Settings(SystemPage::Update)),
            t!("尚未安装显卡驱动程序"),
            t!("当前使用系统自带的基本显示驱动，画面可能不流畅。"),
        );
    }
    // 启动方式与固件
    if !f.virtual_machine {
        if f.uefi == Some(false) {
            p.add(
                "legacy",
                Level::Info,
                Some(Act::Hardware),
                t!("当前以传统 BIOS 方式启动"),
                t!("安装 Windows 11 前，请在主板设置中确认是否支持 UEFI。"),
            );
        } else if f.secure_boot == Some(false) && f.build >= 22000 {
            p.add(
                "secure_boot",
                Level::Info,
                None,
                t!("安全启动未开启"),
                t!("部分游戏和软件要求开启安全启动，可以在主板设置中更改。"),
            );
        }
        if let Some(year) = f.firmware_year {
            let age = s.moment.date.year - year;
            if (6..40).contains(&age) {
                p.add(
                    "firmware",
                    Level::Info,
                    None,
                    t!("主板固件发布于 {} 年", year),
                    t!("制造商可能已提供新版本，更新后可以改善兼容性。"),
                );
            }
        }
    }
    if f.encrypted {
        p.add(
            "encrypted",
            Level::Info,
            None,
            t!("系统盘已加密"),
            t!("重新安装系统前，请先将 BitLocker 恢复密钥保存到其他位置。"),
        );
    }
}

/// 中国、日本、韩国等地全境只有一个时区，设成别的多半是重装后没改过来
fn expected_utc_offset(region: &str) -> Option<i32> {
    match region {
        "CN" | "HK" | "MO" | "TW" | "SG" | "MY" => Some(8 * 60),
        "JP" | "KR" => Some(9 * 60),
        _ => None,
    }
}

/// 480 → `UTC+8`，-210 → `UTC-3:30`
fn utc_name(minutes: i32) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let (hours, rest) = (minutes.abs() / 60, minutes.abs() % 60);
    if rest == 0 {
        format!("UTC{sign}{hours}")
    } else {
        format!("UTC{sign}{hours}:{rest:02}")
    }
}

/// 平时不容易注意到、但值得打理的事
fn care(s: &Situation, p: &mut Picker) {
    let f = s.facts;
    if f.disk_failing {
        p.add(
            "disk_failing",
            Level::Alert,
            Some(Act::Backup),
            t!("硬盘可能出现故障"),
            t!("硬盘自检报告异常。请先将重要文件备份到其他硬盘，再更换硬盘。"),
        );
    }
    if !f.locked_drives.is_empty() {
        p.add(
            "drive_locked",
            Level::Notice,
            Some(Act::Unlock),
            t!("{} 盘已锁定", f.locked_drives.join("、")),
            t!("解锁后才能访问其中的文件。如果忘记密钥，可以使用查找恢复密钥功能。"),
        );
    }
    if f.pe {
        return;
    }
    if f.missing_drivers > 0 {
        p.add(
            "missing_drivers",
            Level::Notice,
            Some(Act::Settings(SystemPage::Update)),
            t!("{} 个设备缺少驱动程序", f.missing_drivers),
            t!("连接网络并运行 Windows 更新，通常可以自动安装。"),
        );
    }
    if f.restart_pending {
        p.add(
            "restart_pending",
            Level::Notice,
            None,
            t!("Windows 更新等待重新启动"),
            t!("更新已安装，重新启动后才能完成。"),
        );
    }
    if let (Some(now), Some(expected)) = (f.utc_offset, expected_utc_offset(s.region)) {
        if now != expected {
            p.add(
                "time_zone",
                Level::Notice,
                Some(Act::Settings(SystemPage::DateTime)),
                t!("时区设置可能不正确"),
                t!(
                    "当前为 {}，所在地区通常使用 {}。",
                    utc_name(now),
                    utc_name(expected)
                ),
            );
        }
    }
    if f.recycle_bytes >= 5 * GB {
        p.add(
            "recycle_bin",
            Level::Info,
            Some(Act::CleanDisk),
            t!("回收站占用 {}", format_bytes(f.recycle_bytes)),
            t!("确认不再需要其中的文件后，可以清空回收站。"),
        );
    }
    if f.startup_items >= 12 {
        p.add(
            "startup_items",
            Level::Info,
            Some(Act::Settings(SystemPage::Startup)),
            t!("{} 个软件随系统启动", f.startup_items),
            t!("关闭不常用的启动项可以缩短启动时间。"),
        );
    }
    match f.backup_at {
        // 没有记录，或者那次备份的是重装之前的系统
        Some(at) if at <= f.installed_at => p.add(
            "never_backed_up",
            Level::Info,
            Some(Act::Backup),
            t!("尚未备份当前系统"),
            t!("建议创建备份，以便出现问题时还原。"),
        ),
        Some(at) if s.now - at > 180 * 86_400 => p.add(
            "old_backup",
            Level::Info,
            Some(Act::Backup),
            t!("上次备份距今 {} 天", (s.now - at) / 86_400),
            t!("此后安装的软件和更改的设置不在备份中，建议重新备份。"),
        ),
        _ => {}
    }
    if f.offline {
        p.add(
            "offline",
            Level::Info,
            None,
            t!("未连接网络"),
            t!("可以使用本机的镜像安装系统，但无法在线下载。"),
        );
    }
    if let Some((now, best)) = f.refresh_rate {
        if now > 0 && best >= now + 20 {
            p.add(
                "refresh_rate",
                Level::Info,
                Some(Act::Settings(SystemPage::Display)),
                t!("屏幕刷新率可以提高"),
                t!("当前为 {} Hz，屏幕最高支持 {} Hz。", now, best),
            );
        }
    }
}

/// 使用建议：没有别的可说时用，每天换一条
fn tips(s: &Situation, p: &mut Picker) {
    if s.facts.pe {
        return;
    }
    for (id, act, title, body) in [
        (
            "tip_backup",
            Some(Act::Backup),
            t!("建议定期备份系统"),
            t!("系统备份会将整个系统盘保存为一个文件，可以随时还原。"),
        ),
        (
            "tip_files",
            None,
            t!("桌面上的文件保存在系统盘中"),
            t!("重新安装会清空系统盘，请先备份桌面、文档和下载中的文件。"),
        ),
        (
            "tip_slow",
            Some(Act::CleanDisk),
            t!("电脑运行缓慢时不一定需要重新安装"),
            t!("可以先清理磁盘空间，并关闭不常用的启动项。"),
        ),
        (
            "tip_drivers",
            None,
            t!("重新安装时可以保留驱动程序"),
            t!("将“驱动”设为“自动导入”，安装完成后即可联网。"),
        ),
        (
            "tip_verify",
            None,
            t!("可以校验系统镜像是否完整"),
            t!("请使用工具箱中的“校验系统镜像”。"),
        ),
        (
            "tip_password",
            None,
            t!("忘记登录密码时不需要重新安装"),
            t!("在 PE 环境中打开工具箱，可以重置本地账户的密码。"),
        ),
        (
            "tip_easy",
            None,
            t!("小白模式仅保留必要的步骤"),
            t!("可以在“设置”中切换使用模式。"),
        ),
        (
            "tip_expand",
            Some(Act::ExpandC),
            t!("系统盘空间可以扩大"),
            t!("无需重新安装，也不会影响现有文件。"),
        ),
    ] {
        p.add(id, Level::Tip, act, title, body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILT: i64 = 1_797_000_000; // 2026-12-11

    fn facts() -> PcFacts {
        PcFacts {
            os_name: "Windows 11 专业版".into(),
            os_version: "25H2".into(),
            build: 26200,
            drive: "C:".into(),
            drive_total: 500 * GB,
            drive_free: 200 * GB,
            disk_bytes: 1000 * GB,
            memory_total: 16 * GB,
            memory_free: 8 * GB,
            cores: 8,
            threads: 16,
            cpu: "CPU".into(),
            uptime: 7200,
            uefi: Some(true),
            secure_boot: Some(true),
            ..PcFacts::default()
        }
    }

    fn at(year: i32, month: u8, day: u8, hour: u8) -> LocalMoment {
        LocalMoment {
            date: CivilDate::new(year, month, day),
            hour,
        }
    }

    fn situation(facts: &PcFacts) -> Situation<'_> {
        let moment = at(2026, 12, 16, 15);
        Situation {
            facts,
            offset_ms: Some(0),
            offset_before_ms: 0,
            sync: SyncStage::Idle,
            now: i64::from(moment.date.days()) * 86_400 + 15 * 3600,
            built_at: BUILT,
            moment,
            easy: false,
            region: "CN",
        }
    }

    fn first(s: &Situation) -> Insight {
        insights(s).remove(0)
    }
    fn ids(f: &PcFacts) -> Vec<&'static str> {
        insights(&situation(f)).iter().map(|i| i.id).collect()
    }

    #[test]
    fn a_healthy_pc_only_gets_general_advice() {
        let f = facts();
        let list = insights(&situation(&f));
        assert!(list.len() >= 7);
        assert!(list.iter().all(|i| i.level == Level::Tip), "{list:?}");
    }

    #[test]
    fn a_clock_behind_the_build_date_is_noticed_even_offline() {
        let f = facts();
        let mut s = situation(&f);
        s.now = 1_600_000_000;
        s.offset_ms = None;
        let i = first(&s);
        assert_eq!((i.id, i.act), ("before_build", Some(Act::SyncTime)));
        // 联网测到偏差时也是同一条，而不是普通的“慢”
        s.offset_ms = Some(190_000_000_000);
        assert_eq!(first(&s).id, "before_build");
    }

    #[test]
    fn slow_and_fast_clocks_are_told_apart() {
        let f = facts();
        let mut s = situation(&f);
        for (offset, id) in [
            (5 * 60_000, "slow"),
            (3 * DAY_MS, "slow_days"),
            (-5 * 60_000, "fast"),
            (-800 * DAY_MS, "fast"),
        ] {
            s.offset_ms = Some(offset);
            let i = first(&s);
            assert_eq!((i.id, i.act), (id, Some(Act::SyncTime)));
        }
        s.offset_ms = Some(10_000);
        assert_ne!(first(&s).act, Some(Act::SyncTime));
    }

    #[test]
    fn a_successful_sync_replaces_the_warning() {
        let f = facts();
        let mut s = situation(&f);
        s.sync = SyncStage::Done;
        s.offset_before_ms = 5 * 60_000;
        let i = first(&s);
        assert_eq!((i.id, i.act), ("sync_done", None));
        assert!(i.body.contains("偏差"));
        s.sync = SyncStage::Failed;
        let i = first(&s);
        assert_eq!((i.id, i.act), ("sync_failed", Some(Act::SyncTime)));
    }

    #[test]
    fn a_full_disk_recommends_cleaning() {
        let mut f = facts();
        f.drive_free = 2 * GB;
        let i = first(&situation(&f));
        assert_eq!((i.id, i.act), ("disk_full", Some(Act::CleanDisk)));
        f.drive_free = 50 * GB;
        assert_eq!(first(&situation(&f)).id, "disk_low");
    }

    #[test]
    fn every_old_windows_gets_its_own_line() {
        for (build, name, id) in [
            (7601, "Windows 7 旗舰版", "os_7"),
            (9600, "Windows 8.1", "os_8"),
            (17763, "Windows 10 专业版", "os_10_old"),
            (19045, "Windows 10 专业版", "os_10"),
            (22621, "Windows 11 专业版", "os_11_old"),
        ] {
            let mut f = facts();
            f.build = build;
            f.os_name = name.into();
            assert!(ids(&f).contains(&id), "{build} → {id}");
        }
        // 长期服务版还在支持期内，不能说它停止更新
        let mut f = facts();
        f.build = 17763;
        f.os_name = "Windows 10 Enterprise LTSC 2019".into();
        assert!(!ids(&f).iter().any(|id| id.starts_with("os_")));
    }

    #[test]
    fn easy_mode_only_offers_what_it_can_do() {
        let mut f = facts();
        f.drive_free = 2 * GB;
        let mut s = situation(&f);
        s.easy = true;
        assert!(insights(&s)
            .iter()
            .all(|i| matches!(i.act, None | Some(Act::SyncTime | Act::Install))));
    }

    #[test]
    fn neglected_things_are_pointed_out() {
        let mut f = facts();
        for id in [
            "drive_locked",
            "missing_drivers",
            "time_zone",
            "offline",
            "old_backup",
        ] {
            assert!(!ids(&f).contains(&id), "{id}");
        }
        f.disk_failing = true;
        assert_eq!(ids(&f)[0], "disk_failing");
        f.locked_drives = vec!["D".into(), "E".into()];
        f.missing_drivers = 3;
        f.restart_pending = true;
        f.utc_offset = Some(-8 * 60);
        f.recycle_bytes = 12 * GB;
        f.startup_items = 20;
        f.backup_at = Some(0);
        f.offline = true;
        f.refresh_rate = Some((60, 144));
        let all = ids(&f);
        for id in [
            "drive_locked",
            "missing_drivers",
            "restart_pending",
            "time_zone",
            "recycle_bin",
            "startup_items",
            "never_backed_up",
            "offline",
            "refresh_rate",
        ] {
            assert!(all.contains(&id), "{id}");
        }
        // 上次备份之后重装过：那份备份不是现在这个系统
        f.installed_at = 1_750_000_000;
        f.backup_at = Some(1_740_000_000);
        assert!(ids(&f).contains(&"never_backed_up"));
        f.backup_at = Some(1_760_000_000);
        assert!(ids(&f).contains(&"old_backup"));
        // 时区正确、刷新率差不多时不提
        f.utc_offset = Some(8 * 60);
        f.refresh_rate = Some((60, 75));
        assert!(!ids(&f).contains(&"time_zone") && !ids(&f).contains(&"refresh_rate"));
        assert_eq!(
            (utc_name(-210), utc_name(480)),
            ("UTC-3:30".into(), "UTC+8".into())
        );
    }

    /// 走遍各种情况：每条都有标题和说明，说明以句号结尾，不出现口语和感叹、反问
    #[test]
    fn every_message_is_complete_and_formal() {
        let base = facts();
        let mut variants: Vec<PcFacts> = vec![base.clone()];
        let mut with = |change: &dyn Fn(&mut PcFacts)| {
            let mut f = base.clone();
            change(&mut f);
            variants.push(f);
        };
        for build in [7601, 9600, 17763, 19045, 22621] {
            with(&move |f| f.build = build);
        }
        for days in [2, 365 * 4, 365 * 8] {
            with(&move |f| f.installed_at = 1_797_300_000 - days * 86_400);
        }
        with(&|f| f.drive_free = GB);
        with(&|f| f.drive_free = 40 * GB);
        with(&|f| f.drive_total = 60 * GB);
        with(&|f| f.disk_ssd = Some(false));
        with(&|f| f.uptime = 40 * 86_400);
        with(&|f| f.memory_total = 4 * GB);
        with(&|f| f.memory_free = GB);
        with(&|f| (f.memory_sticks, f.memory_slots) = (1, 2));
        with(&|f| f.gpu = "Microsoft Basic Display Adapter".into());
        with(&|f| f.uefi = Some(false));
        with(&|f| f.secure_boot = Some(false));
        with(&|f| f.firmware_year = Some(2016));
        with(&|f| f.encrypted = true);
        with(&|f| f.pe = true);
        with(&|f| f.pe_missed = true);
        with(&|f| {
            f.battery = Some(Battery {
                percent: 10,
                plugged: false,
                health: Some(50),
            })
        });
        with(&|f| {
            f.disk_failing = true;
            f.locked_drives = vec!["D".into()];
            f.missing_drivers = 2;
            f.restart_pending = true;
            f.utc_offset = Some(0);
            f.recycle_bytes = 9 * GB;
            f.startup_items = 30;
            f.backup_at = Some(0);
            f.offline = true;
            f.refresh_rate = Some((60, 165));
        });
        with(&|f| f.backup_at = Some(1_700_000_000));
        let mut seen = std::collections::BTreeSet::new();
        let mut collect = |s: &Situation| {
            for i in insights(s) {
                seen.insert((i.title, i.body));
            }
        };
        for f in &variants {
            collect(&situation(f));
        }
        for (offset, sync, now) in [
            (5 * 60_000, SyncStage::Idle, 0),
            (3 * DAY_MS, SyncStage::Idle, 0),
            (-5 * 60_000, SyncStage::Idle, 0),
            (0, SyncStage::Done, 0),
            (0, SyncStage::Failed, 0),
            (0, SyncStage::Idle, 1_600_000_000),
        ] {
            let mut s = situation(&base);
            s.offset_ms = Some(offset);
            s.sync = sync;
            if now != 0 {
                s.now = now;
            }
            collect(&s);
        }
        assert!(seen.len() >= 48, "{}", seen.len());
        for (title, body) in &seen {
            assert!(
                !title.is_empty() && body.ends_with('。'),
                "{title} / {body}"
            );
            for word in [
                "没能", "装好", "一下", "吧", "呢", "！", "？", "还剩", "快要",
            ] {
                assert!(
                    !title.contains(word) && !body.contains(word),
                    "{title} / {body}"
                );
            }
        }
    }
}
