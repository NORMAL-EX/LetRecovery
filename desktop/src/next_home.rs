// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面的主页概况、清理 C 盘和在线软件安装：[`crate::next_backend`] 里对应功能的实现。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use next_ui::insight::{Battery, PcFacts};
use next_ui::{CivilDate, CleanItem, CleanScan, JobEvent, JobOutcome, LargeFile, Report};

use crate::core::app_config::AppConfig;
use crate::core::disk_cleanup::{self, CleanupEnv};
use crate::core::hardware_info::{self, BitLockerStatus, HardwareInfo};
use crate::core::software_install_location as location;
use crate::download::config::OnlineSoftware;
use crate::next_backend::{done, download_with_progress, failed, spawn_job, JobSender};

const WINDOWS_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";

// ───────────────────────────── 主页概况 ─────────────────────────────

fn registry_text(name: &str) -> Option<String> {
    lr_core::registry::OfflineRegistry::query_string_optional(WINDOWS_KEY, name)
        .ok()
        .flatten()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// 主板厂商没有填写型号时的占位文字
fn placeholder_name(name: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    name.is_empty()
        || [
            "to be filled",
            "system product name",
            "system manufacturer",
            "default string",
            "o.e.m",
            "not applicable",
        ]
        .iter()
        .any(|word| name.contains(word))
}

/// 从固件日期（`12/31/2024`、`20241231000000…`）里取年份
fn firmware_year(date: &str) -> Option<i32> {
    let mut digits = String::new();
    let mut groups = Vec::new();
    for c in date.chars().chain(Some(' ')) {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if !digits.is_empty() {
            groups.push(std::mem::take(&mut digits));
        }
    }
    groups.iter().find_map(|group| {
        let year: i32 = match group.len() {
            4 => group.parse().ok()?,
            8.. => group.get(..4)?.parse().ok()?,
            _ => return None,
        };
        (1995..2100).contains(&year).then_some(year)
    })
}

/// 有这两个键之一：更新或组件安装完成，等着重启
const RESTART_KEYS: [&str; 2] = [
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired",
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending",
];

/// 还锁着的 BitLocker 分区
fn locked_drives() -> Vec<String> {
    let Ok(mask) = lr_core::windows_storage::assigned_drive_letter_mask() else {
        return Vec::new();
    };
    let manager = crate::core::bitlocker::BitLockerManager::new();
    (b'C'..=b'Z')
        .filter(|letter| mask & (1 << (letter - b'A')) != 0)
        .map(char::from)
        .filter(|letter| manager.needs_unlock(*letter))
        .map(String::from)
        .collect()
}

/// 没有装好驱动的设备数。用户自己停用的设备不算
fn missing_drivers() -> u32 {
    /// 没有配置、需要重新安装、没有安装驱动（CM_PROB_*）
    const NO_DRIVER: [u32; 3] = [1, 18, 28];
    lr_core::driver::list_present_devices()
        .unwrap_or_default()
        .iter()
        .filter(|device| {
            !device.hardware_ids.is_empty()
                && device
                    .problem_number
                    .is_some_and(|problem| NO_DRIVER.contains(&problem))
        })
        .count() as u32
}

/// 跟着开机启动的软件数（注册表里的，不含在任务管理器里停用的）
fn startup_items() -> u32 {
    use lr_core::registry::OfflineRegistry as Registry;
    const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
    const RUN_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
    [
        ("HKLM", RUN, "Run"),
        ("HKLM", RUN_32, "Run32"),
        ("HKCU", RUN, "Run"),
    ]
    .iter()
    .map(|(root, key, approved)| {
        let states = format!(r"{root}\{APPROVED}\{approved}");
        Registry::enumerate_value_names(&format!(r"{root}\{key}"))
            .unwrap_or_default()
            .iter()
            .filter(|name| {
                // 第一个字节是奇数 = 在任务管理器里停用了；没有记录就是启用的
                Registry::query_binary(&states, name)
                    .ok()
                    .and_then(|state| state.first().copied())
                    .is_none_or(|state| state % 2 == 0)
            })
            .count() as u32
    })
    .sum()
}

#[cfg(windows)]
fn network_connected() -> bool {
    #[link(name = "wininet")]
    extern "system" {
        fn InternetGetConnectedState(flags: *mut u32, reserved: u32) -> i32;
    }
    let mut flags = 0;
    // SAFETY: `flags` is a live, writable u32; the reserved argument must be zero.
    unsafe { InternetGetConnectedState(&mut flags, 0) != 0 }
}

#[cfg(not(windows))]
fn network_connected() -> bool {
    true
}

/// 本机概况；读不到的项目留空
pub(crate) fn facts(
    is_pe: bool,
    uefi: bool,
    secure_boot: bool,
    pe_missed: bool,
    backup_at: i64,
) -> PcFacts {
    let mut facts = PcFacts {
        pe: is_pe,
        pe_missed,
        disk_failing: !lr_core::drive_health::failing_disks().is_empty(),
        locked_drives: locked_drives(),
        uefi: Some(uefi),
        secure_boot: Some(secure_boot),
        ..PcFacts::default()
    };
    let drive = if is_pe {
        None
    } else {
        lr_core::windows_storage::current_windows_drive_letter().ok()
    };
    if let Some(letter) = drive {
        facts.drive = format!("{letter}:");
    }
    if !is_pe {
        facts.build = registry_text("CurrentBuildNumber")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        facts.os_version = registry_text("DisplayVersion")
            .or_else(|| registry_text("ReleaseId"))
            .or_else(|| registry_text("CSDVersion"))
            .unwrap_or_default();
        facts.installed_at =
            lr_core::registry::OfflineRegistry::query_dword_optional(WINDOWS_KEY, "InstallDate")
                .ok()
                .flatten()
                .map_or(0, i64::from);
        facts.missing_drivers = missing_drivers();
        facts.restart_pending = RESTART_KEYS
            .iter()
            .any(|key| lr_core::registry::OfflineRegistry::key_exists(key).unwrap_or(false));
        facts.utc_offset = Some(crate::utils::local_time::now().offset().local_minus_utc() / 60);
        facts.recycle_bytes = crate::core::disk_cleanup::recycle_bin_bytes();
        facts.startup_items = startup_items();
        facts.backup_at = Some(backup_at);
        facts.offline = !network_connected();
        facts.refresh_rate = crate::core::hardware_info::primary_refresh_rate();
    }
    if let Ok(info) = HardwareInfo::collect() {
        facts.os_name = info.os.name.trim().to_owned();
        facts.cpu = info.cpu.name.trim().to_owned();
        facts.cores = info.cpu.cores;
        facts.threads = info.cpu.logical_processors;
        facts.memory_sticks = info.memory.sticks.len() as u32;
        facts.memory_slots = info.memory.slot_count;
        facts.gpu = info
            .gpus
            .first()
            .map(|gpu| hardware_info::beautify_gpu_name(&gpu.name))
            .unwrap_or_default();
        let maker = hardware_info::beautify_manufacturer_name(&info.computer_manufacturer);
        facts.computer = if placeholder_name(&info.computer_model) {
            info.motherboard.product.trim().to_owned()
        } else {
            let model = info.computer_model.trim();
            if placeholder_name(&maker) || model.starts_with(maker.trim()) {
                model.to_owned()
            } else {
                format!("{} {model}", maker.trim())
            }
        };
        facts.firmware_year = firmware_year(&info.bios.release_date);
        facts.encrypted = matches!(
            info.system_bitlocker_status,
            BitLockerStatus::Encrypted | BitLockerStatus::EncryptionInProgress
        );
        facts.virtual_machine = info.is_virtual_machine();
        // 系统所在的硬盘；不知道是哪一块时只在只有一块硬盘时才显示
        let number = drive.and_then(|letter| {
            lr_core::windows_storage::volume_identity(letter)
                .ok()
                .map(|identity| identity.disk_number)
        });
        let disk = number
            .and_then(|number| info.disks.iter().find(|disk| disk.disk_index == number))
            .or(match info.disks.as_slice() {
                [only] => Some(only),
                _ => None,
            });
        if let Some(disk) = disk {
            facts.disk_model = disk.model.trim().to_owned();
            facts.disk_bytes = disk.size;
            facts.disk_nvme = disk.interface_type.to_ascii_uppercase().contains("NVME");
            facts.disk_ssd = if disk.is_ssd || facts.disk_nvme {
                Some(true)
            } else if disk.media_type.to_ascii_lowercase().contains("hdd")
                || disk.media_type.contains("机械")
            {
                Some(false)
            } else {
                None
            };
        }
        facts.battery = info.battery.as_ref().map(|battery| Battery {
            percent: battery.charge_percent.min(100),
            plugged: battery.is_ac_connected || battery.is_charging,
            health: (battery.design_capacity_mwh > 0 && battery.full_charge_capacity_mwh > 0).then(
                || {
                    let ratio = u64::from(battery.full_charge_capacity_mwh) * 100
                        / u64::from(battery.design_capacity_mwh);
                    ratio.min(100) as u8
                },
            ),
        });
    }
    pulse(&mut facts);
    facts
}

/// 只刷新会变的几项，不碰 WMI，很快
pub(crate) fn pulse(facts: &mut PcFacts) {
    let letter = facts.drive.chars().next();
    if let Some((free, total)) =
        letter.and_then(crate::core::disk::DiskManager::get_volume_space_bytes_public)
    {
        facts.drive_free = free;
        facts.drive_total = total;
    }
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::{
            GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };
        facts.uptime = unsafe { GetTickCount64() } / 1000;
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() {
            facts.memory_total = status.ullTotalPhys;
            facts.memory_free = status.ullAvailPhys;
        }
        if let (Some(battery), Some((percent, plugged))) = (facts.battery.as_mut(), power_status())
        {
            battery.percent = percent;
            battery.plugged = plugged;
        }
    }
}

/// (电量百分比, 是否接着电源)；没有电池或不知道时为 None
#[cfg(windows)]
/// 正在用电池时的电量；接着电源或者没有电池时返回 None
pub(crate) fn battery_in_use() -> Option<u8> {
    power_status()
        .filter(|(_, plugged)| !plugged)
        .map(|(percent, _)| percent)
}

fn power_status() -> Option<(u8, bool)> {
    #[repr(C)]
    #[derive(Default)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    }
    const NO_BATTERY: u8 = 0x80;
    let mut status = SystemPowerStatus::default();
    if unsafe { GetSystemPowerStatus(&mut status) } == 0
        || status.battery_flag & NO_BATTERY != 0
        || status.battery_life_percent > 100
    {
        return None;
    }
    Some((status.battery_life_percent, status.ac_line_status == 1))
}

// ───────────────────────────── 清理 C 盘 ─────────────────────────────

fn view(items: &[disk_cleanup::ScannedItem]) -> Vec<CleanItem> {
    items
        .iter()
        .filter_map(|item| {
            let category = disk_cleanup::category(item.key)?;
            Some(CleanItem {
                key: item.key.to_owned(),
                group: category.group,
                icon: category.icon,
                title: crate::tr!(category.label),
                detail: crate::tr!(category.detail),
                warning: if category.warning.is_empty() {
                    String::new()
                } else {
                    crate::tr!(category.warning)
                },
                bytes: item.bytes,
                recommended: category.recommended,
            })
        })
        .collect()
}

pub(crate) fn clean_scan() -> Result<CleanScan, String> {
    let env = CleanupEnv::current().map_err(|error| {
        log::warn!("[CLEANUP] 无法确定系统盘: {error}");
        crate::tr!("无法确定 Windows 所在的磁盘。")
    })?;
    let items = disk_cleanup::scan(&env, &AtomicBool::new(false));
    log::info!("[CLEANUP] 扫描结果: {items:?}");
    let letter = env.drive.to_string_lossy().chars().next().unwrap_or('C');
    let (free, total) = crate::core::disk::DiskManager::get_volume_space_bytes_public(letter)
        .unwrap_or((disk_cleanup::free_bytes(&env.drive), 0));
    Ok(CleanScan {
        drive: format!("{letter}:"),
        total,
        free,
        groups: disk_cleanup::GROUPS
            .iter()
            .map(|name| crate::tr!(*name))
            .collect(),
        items: view(&items),
    })
}

/// 清理所选的项目；`guard` 在任务结束前一直持有（不能关闭窗口）
pub(crate) fn clean_job(keys: Vec<String>, guard: impl Send + 'static) -> Box<dyn next_ui::Job> {
    spawn_job(true, move |tx, cancel| {
        let _guard = guard;
        let env = match CleanupEnv::current() {
            Ok(env) => env,
            Err(error) => {
                log::warn!("[CLEANUP] 无法确定系统盘: {error}");
                return done(
                    &tx,
                    failed(
                        crate::tr!("无法完成清理"),
                        crate::tr!("无法确定 Windows 所在的磁盘。"),
                    ),
                );
            }
        };
        let before = disk_cleanup::free_bytes(&env.drive);
        let results = disk_cleanup::clean(&env, &keys, &cancel, &mut |progress| {
            let title = crate::tr!(progress.category.label);
            let _ = tx.send(JobEvent::Progress {
                percent: Some((progress.index * 100 / progress.total.max(1)) as u8),
                text: if progress.removed.bytes > 0 {
                    crate::tr!(
                        "正在清理：{}，已删除 {}",
                        title,
                        next_ui::i18n::format_bytes(progress.removed.bytes)
                    )
                } else {
                    crate::tr!("正在清理：{}", title)
                },
            });
        });
        let freed = disk_cleanup::free_bytes(&env.drive).saturating_sub(before);
        let counted: u64 = results.iter().map(|item| item.freed).sum();
        // 清理期间别的程序也在写盘：两个数取大的那个，不会显示成“腾出 0”
        let freed = freed.max(counted);
        done(
            &tx,
            clean_outcome(&results, freed, cancel.load(Ordering::SeqCst)),
        );
    })
}

fn clean_outcome(results: &[disk_cleanup::CleanedItem], freed: u64, cancelled: bool) -> JobOutcome {
    let size = next_ui::i18n::format_bytes(freed);
    if cancelled {
        return JobOutcome::Cancelled {
            detail: crate::tr!("已释放 {}，其余项目未清理。", size),
        };
    }
    let rows: Vec<Vec<String>> = results
        .iter()
        .map(|item| {
            let name = disk_cleanup::category(item.key)
                .map(|category| crate::tr!(category.label))
                .unwrap_or_default();
            let state = match &item.error {
                Some(error) => error.clone(),
                None => next_ui::i18n::format_bytes(item.freed),
            };
            vec![name, state]
        })
        .collect();
    let skipped: u64 = results.iter().map(|item| item.skipped).sum();
    JobOutcome::Success {
        title: crate::tr!("已释放 {}", size),
        detail: if skipped > 0 {
            crate::tr!("有 {} 个文件正在使用，已跳过。", skipped)
        } else {
            String::new()
        },
        report: Some(Report::Table {
            columns: vec![crate::tr!("项目"), crate::tr!("释放的空间")],
            rows,
        }),
        restart: false,
    }
}

pub(crate) fn large_files() -> Result<Vec<LargeFile>, String> {
    let env = CleanupEnv::current().map_err(|error| {
        log::warn!("[CLEANUP] 无法确定系统盘: {error}");
        crate::tr!("无法确定 Windows 所在的磁盘。")
    })?;
    let files = disk_cleanup::large_files(&env, &AtomicBool::new(false), &mut |_| {})
        .map_err(|error| error.to_string())?;
    Ok(files
        .into_iter()
        .map(|file| {
            let date = CivilDate::from_unix(file.modified);
            LargeFile {
                path: file.path,
                bytes: file.bytes,
                date: next_ui::i18n::format_date(date.year, date.month, date.day),
            }
        })
        .collect())
}

// ───────────────────────────── 在线软件安装 ─────────────────────────────

/// 一次软件安装要用到的内容
pub(crate) struct SoftwareInstall {
    pub(crate) software: OnlineSoftware,
    /// 已翻译，给用户看的
    pub(crate) name: String,
    /// 静默安装命令；None = 厂商不支持，打开它的窗口替用户点完
    pub(crate) template: Option<String>,
    pub(crate) plan: crate::core::native_download_controller::DownloadPlan,
    /// None = 用安装程序自己的默认位置
    pub(crate) directory: Option<PathBuf>,
}

/// 下载 → 静默安装；不支持静默的、静默装不上的，打开它的窗口替用户点完
pub(crate) fn software_job(
    request: SoftwareInstall,
    guard: impl Send + 'static,
) -> Box<dyn next_ui::Job> {
    spawn_job(true, move |tx, cancel| {
        let _guard = guard;
        let outcome = install_software(request, &tx, &cancel);
        done(&tx, outcome);
    })
}

fn install_software(
    request: SoftwareInstall,
    tx: &JobSender,
    cancel: &Arc<AtomicBool>,
) -> JobOutcome {
    let title = crate::tr!("{} 安装失败", request.name);
    let directory = request.directory.filter(|_| request.template.is_some());
    // 位置有问题时先说，不用等下载完
    if let Some(directory) = &directory {
        if let Err(error) = location::check_path(directory) {
            return failed(title, error);
        }
    }
    let installer = request.plan.save_directory.join(&request.plan.filename);
    if let Err(outcome) =
        download_with_progress(request.plan, &crate::tr!("正在下载"), &title, tx, cancel)
    {
        return outcome;
    }
    if let Some(template) = &request.template {
        match install_silently(&request.name, template, &installer, directory, tx) {
            Ok(Silent::Done { place, restart }) => {
                remember(&request.software, place.as_deref());
                let note = match &place {
                    Some(place) => crate::tr!("已安装到 {}。", place.display()),
                    None => crate::tr!("已安装到软件的默认位置。"),
                };
                let restart = if restart {
                    crate::tr!("重启电脑后才能完全生效。")
                } else {
                    String::new()
                };
                return installed_outcome(&request.name, format!("{note}{restart}"));
            }
            Ok(Silent::Refused) => {}
            Err(error) => return failed(title, error),
        }
    }
    let outcome = install_with_window(&request.name, &request.software, &installer, tx);
    if matches!(outcome, JobOutcome::Success { .. }) {
        remember(&request.software, None);
    }
    outcome
}

/// 记下装的是目录里的哪一份，以后好判断有没有更新
fn remember(software: &OnlineSoftware, place: Option<&Path>) {
    use crate::core::{installed_apps, software_presence};
    let (apps, path) = (installed_apps::list(), software_presence::records_path());
    software_presence::remember(software, place, &apps, &path);
}

fn installed_outcome(name: &str, detail: String) -> JobOutcome {
    JobOutcome::Success {
        title: crate::tr!("{} 已安装", name),
        detail,
        report: None,
        restart: false,
    }
}

enum Silent {
    Done {
        /// 装在用户选的位置；None = 软件自己的默认位置
        place: Option<PathBuf>,
        restart: bool,
    },
    /// 安装程序不接受静默安装（或者装到一半退出了）
    Refused,
}

/// 不出现窗口地安装
fn install_silently(
    name: &str,
    template: &str,
    installer: &Path,
    directory: Option<PathBuf>,
    tx: &JobSender,
) -> Result<Silent, String> {
    let kind = location::installer_kind(installer);
    let directory = directory.filter(|_| kind.supports_directory());
    if let Some(directory) = &directory {
        let bytes = std::fs::metadata(installer).map_or(0, |metadata| metadata.len());
        location::prepare_directory(directory, bytes)?;
    }
    let (command, applied) =
        location::install_command(installer, template, kind, directory.as_deref())?;
    // 安装程序开始后不能半途停下
    let _ = tx.send(JobEvent::Uncancellable(crate::tr!("正在安装")));
    log::info!(
        "[SOFTWARE] 静默安装 {name}: 类型={kind:?} 位置={directory:?} 已带位置参数={applied}"
    );
    Ok(match location::run(&command)? {
        location::InstallOutcome::Failed(code) => {
            log::warn!("[SOFTWARE] {name} 的安装程序返回 {code:?}，改为打开它的窗口");
            // 刚才为它建的空文件夹不留下
            if let Some(directory) = &directory {
                let _ = std::fs::remove_dir(directory);
            }
            Silent::Refused
        }
        done => Silent::Done {
            place: directory.filter(|_| applied),
            restart: done == location::InstallOutcome::RestartNeeded,
        },
    })
}

/// 打开安装程序自己的窗口，替用户点完（`lr_core::auto_install`）；点不下去时请用户自己装完
#[cfg(windows)]
fn install_with_window(
    name: &str,
    software: &OnlineSoftware,
    installer: &Path,
    tx: &JobSender,
) -> JobOutcome {
    use crate::core::native_software_detection::Aliases;
    use lr_core::auto_install::{run, Outcome, Step};
    let title = crate::tr!("{} 安装失败", name);
    let aliases = Aliases::of(software);
    let same = |installed: &str| aliases.fit(installed, "");
    let hints = software.auto_install.clone().unwrap_or_default();
    let mut tell = |step| {
        let text = match step {
            Step::Working => crate::tr!("正在自动操作它的安装窗口，请稍候"),
            Step::YourTurn => crate::tr!("请在打开的安装窗口中完成安装"),
        };
        let _ = tx.send(JobEvent::Uncancellable(text));
    };
    let evidence = crate::utils::path::get_exe_dir().join("log");
    match run(installer, &hints, &same, Some(&evidence), &mut tell) {
        Ok(Outcome::Installed) => installed_outcome(name, String::new()),
        Ok(Outcome::NotInstalled) => JobOutcome::Cancelled {
            detail: crate::tr!("没有检测到安装完成。安装包在 {}。", installer.display()),
        },
        Ok(Outcome::Refused(text)) => failed(title, text),
        Err(error) => {
            log::warn!(
                "[SOFTWARE] 无法启动安装程序 {}: {error}",
                installer.display()
            );
            failed(title, crate::tr!("无法启动安装程序，可能被安全软件拦截。"))
        }
    }
}

#[cfg(not(windows))]
fn install_with_window(name: &str, _: &OnlineSoftware, _: &Path, _: &JobSender) -> JobOutcome {
    failed(crate::tr!("{} 安装失败", name), String::new())
}

/// 软件会装到哪里
pub(crate) fn software_location(
    config: &AppConfig,
    id: &str,
    name: &str,
    installed: Option<&Path>,
    automatic: Option<&Path>,
) -> next_ui::SoftwareLocation {
    let custom = config.software_install_dirs.contains_key(id);
    next_ui::SoftwareLocation {
        directory: location::chosen_directory(
            config,
            id,
            name,
            installed.map(Path::to_path_buf),
            automatic,
        ),
        custom,
        installed: installed.is_some() && !custom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firmware_dates_come_in_several_formats() {
        assert_eq!(firmware_year("12/31/2024"), Some(2024));
        assert_eq!(firmware_year("20190715000000.000000+000"), Some(2019));
        assert_eq!(firmware_year("2021-03-04"), Some(2021));
        assert_eq!(firmware_year("07/15/19"), None);
        assert_eq!(firmware_year(""), None);
    }

    #[test]
    fn placeholder_models_are_not_shown() {
        for name in [
            "",
            "To Be Filled By O.E.M.",
            "System Product Name",
            "Default string",
        ] {
            assert!(placeholder_name(name), "{name}");
        }
        assert!(!placeholder_name("MS-7E16"));
    }

    #[test]
    fn failures_are_listed_next_to_what_was_freed() {
        let item = |key, freed, skipped, error: Option<&str>| disk_cleanup::CleanedItem {
            key,
            freed,
            skipped,
            error: error.map(str::to_owned),
        };
        let results = [
            item("user_temp", 1 << 20, 2, None),
            item("hibernation", 0, 0, Some("无法关闭休眠")),
        ];
        let JobOutcome::Success { detail, report, .. } = clean_outcome(&results, 1 << 20, false)
        else {
            panic!("expected success");
        };
        assert!(detail.contains('2'));
        let Some(Report::Table { rows, .. }) = report else {
            panic!("expected table");
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1][1], "无法关闭休眠");
        assert!(matches!(
            clean_outcome(&results, 1, true),
            JobOutcome::Cancelled { .. }
        ));
    }
}
