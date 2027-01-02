// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 开始重装之前替用户想一遍：没接电源、文件会被清空、别的盘要恢复密钥……
//!
//! 只列出确实需要留意的，没有就直接继续；都不阻止安装。
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use next_ui::{CheckNote, InstallForm, InstallMode};

use crate::core::bitlocker::VolumeStatus;
use crate::core::disk::Partition;

/// 少于这么多就不提：新电脑的文件夹里本来就有几个小文件
const WORTH_MENTIONING: u64 = 20 << 20;
/// 数文件最多花这么久
const COUNT_LIMIT: Duration = Duration::from_secs(3);

/// 要检查的情况；与读取分开，方便测试
#[derive(Clone, Debug, Default)]
struct Facts {
    /// 用电池供电时的电量
    battery: Option<u8>,
    disk_failing: bool,
    /// 会被清空的个人文件
    lost_bytes: u64,
    /// 还没有数完
    lost_more: bool,
    /// 重装后要用恢复密钥才能打开的盘
    encrypted: Vec<String>,
    /// 不带现在的驱动
    without_drivers: bool,
    /// 会用到、又被写入筛选器保护着的盘：重启后写进去的东西都会丢掉
    write_filtered: Vec<String>,
}

/// `targets` 是安装页列出的分区；`keep_files` = 选了保留个人文件
pub(crate) fn run(
    form: &InstallForm,
    targets: &[Partition],
    keep_files: bool,
    in_pe: bool,
) -> Vec<CheckNote> {
    let Some(target) = targets.get(form.target) else {
        return Vec::new();
    };
    let mut facts = Facts {
        disk_failing: target
            .disk_number
            .is_some_and(|disk| lr_core::drive_health::failing_disks().contains(&disk)),
        ..Facts::default()
    };
    if !in_pe {
        facts.battery = crate::next_home::battery_in_use();
        facts.without_drivers = form.options.driver == 2;
        // 安装文件和启动项写在系统盘上，目标盘要直接写入
        let system = std::env::var("SystemDrive").unwrap_or_default();
        facts.write_filtered = crate::core::hardware_info::write_filter_volumes()
            .into_iter()
            .filter(|drive| {
                [system.as_str(), target.letter.as_str()]
                    .iter()
                    .any(|used| used.eq_ignore_ascii_case(drive))
            })
            .collect();
    }
    let everything = form.mode == InstallMode::FullDisk;
    let erased = |letter: &str| everything || letter.eq_ignore_ascii_case(&target.letter);
    if form.mode != InstallMode::DualBoot {
        if !in_pe && !keep_files {
            let folders: Vec<PathBuf> = [
                dirs::desktop_dir(),
                dirs::document_dir(),
                dirs::download_dir(),
                dirs::picture_dir(),
                dirs::video_dir(),
                dirs::audio_dir(),
            ]
            .into_iter()
            .flatten()
            .filter(|folder| folder.to_string_lossy().get(..2).is_some_and(erased))
            .collect();
            (facts.lost_bytes, facts.lost_more) = count(&folders, Instant::now() + COUNT_LIMIT);
        }
        facts.encrypted = targets
            .iter()
            .filter(|volume| {
                !erased(&volume.letter)
                    && matches!(
                        volume.bitlocker_status,
                        VolumeStatus::EncryptedLocked | VolumeStatus::EncryptedUnlocked
                    )
            })
            .map(|volume| volume.letter.clone())
            .collect();
    }
    notes(&facts)
}

/// 文件夹一共多大；(字节数, 有没有因为超时没数完)
fn count(folders: &[PathBuf], deadline: Instant) -> (u64, bool) {
    let mut total = 0;
    let mut folders = folders.to_vec();
    while let Some(folder) = folders.pop() {
        if Instant::now() >= deadline {
            return (total, true);
        }
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if is_link(&entry.path(), &metadata) {
                continue;
            }
            if metadata.is_dir() {
                folders.push(entry.path());
            } else {
                total += metadata.len();
            }
        }
    }
    (total, false)
}

#[cfg(windows)]
fn is_link(_path: &Path, metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(path: &Path, _metadata: &std::fs::Metadata) -> bool {
    path.is_symlink()
}

fn notes(facts: &Facts) -> Vec<CheckNote> {
    let mut notes = Vec::new();
    let mut add = |title: String, detail: String| notes.push(CheckNote { title, detail });
    if !facts.write_filtered.is_empty() {
        add(
            crate::tr!("{} 已启用写入保护，无法完成重装", facts.write_filtered.join(" ")),
            crate::tr!("此电脑启用了企业版、教育版的“统一写入筛选器”，写入的内容（包括安装文件）会在重启后全部丢失。请先以管理员身份运行 uwfmgr filter disable，重启后再重装。"),
        );
    }
    if facts.disk_failing {
        add(
            crate::tr!("硬盘可能出现故障"),
            crate::tr!("硬盘自检报告异常。请先将重要文件复制到其他磁盘，建议更换硬盘后再安装。"),
        );
    }
    if facts.lost_bytes >= WORTH_MENTIONING {
        let size = next_ui::i18n::format_bytes(facts.lost_bytes);
        add(
            if facts.lost_more {
                crate::tr!("超过 {} 的个人文件将被清除", size)
            } else {
                crate::tr!("{} 的个人文件将被清除", size)
            },
            crate::tr!("这些文件位于桌面、文档、下载等文件夹中。如需保留，请在高级选项中开启“保留个人文件重装”，或先将文件复制到其他磁盘。"),
        );
    }
    if !facts.encrypted.is_empty() {
        let drives = facts.encrypted.join(" ");
        add(
            crate::tr!("{} 在重装后需要使用恢复密钥解锁", drives),
            crate::tr!(
                "这些磁盘已使用 BitLocker 加密。请先确认已保存恢复密钥；如果没有，请先关闭加密。"
            ),
        );
    }
    if let Some(percent) = facts.battery {
        add(
            crate::tr!("当前使用电池供电（{}%）", percent),
            crate::tr!("重装需要较长时间，中途断电可能导致系统无法启动。请连接电源。"),
        );
    }
    if facts.without_drivers {
        add(
            crate::tr!("安装完成后可能无法连接网络"),
            crate::tr!(
                "“驱动”设为“跳过”时，新系统可能缺少网卡驱动。设为“自动导入”可以保留当前的驱动。"
            ),
        );
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_shown_when_everything_is_fine() {
        assert!(notes(&Facts::default()).is_empty());
        let few = Facts {
            lost_bytes: 1 << 20,
            ..Facts::default()
        };
        assert!(notes(&few).is_empty());
    }

    #[test]
    fn the_most_serious_problem_comes_first() {
        let found = notes(&Facts {
            battery: Some(40),
            disk_failing: true,
            lost_bytes: 5 << 30,
            lost_more: true,
            encrypted: vec!["D:".into(), "E:".into()],
            without_drivers: true,
            write_filtered: vec!["C:".into()],
        });
        assert_eq!(found.len(), 6);
        assert!(found[0].title.contains("C:"));
        assert!(found[3].title.contains("D: E:"));
        assert!(found[4].title.contains("40"));
    }

    #[test]
    fn counting_stops_at_the_deadline() {
        let root = std::env::temp_dir().join(format!("lr-precheck-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("a"), [0; 10]).unwrap();
        std::fs::write(root.join("sub/b"), [0; 5]).unwrap();
        let later = Instant::now() + Duration::from_secs(30);
        assert_eq!(count(std::slice::from_ref(&root), later), (15, false));
        assert!(count(std::slice::from_ref(&root), Instant::now()).1);
        std::fs::remove_dir_all(root).unwrap();
    }
}
