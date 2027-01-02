// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 替用户选磁盘：下载的文件、软件和 LetRecovery 自己，默认放到哪个盘。
//!
//! [`drives`] 读取各盘的情况，[`choose`] 按用途挑一个，并给出原因让界面显示。规则是纯函数，不读系统状态，
//! 主程序和安装程序共用。用户随时可以改成自己的位置；这里只决定默认值。
//!
//! 与安装时的数据暂存盘选择（`data_staging`）是两回事：那边要保证一次重装能完成，这里只是选一个合适的默认位置。

pub use crate::data_staging::{StorageAttachment, StorageMedia};

pub const GIB: u64 = 1 << 30;

/// 一个盘的情况
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveFacts {
    pub letter: char,
    pub file_system: String,
    pub total: u64,
    pub free: u64,
    pub media: StorageMedia,
    pub attachment: StorageAttachment,
    /// Windows 所在的盘：重装时会清空
    pub system: bool,
}

/// 放什么东西
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// 系统镜像等大文件。重装时还要用到，所以尽量不放系统盘
    Downloads,
    /// 平时使用的软件：越快越好，系统盘宽裕时就放系统盘
    Software,
    /// LetRecovery 自己：重装以后最好还在
    Program,
}

impl Purpose {
    /// 除了内容本身，还希望剩下的空间
    fn reserve(self) -> u64 {
        match self {
            // 一个系统镜像 6–8 GB，安装前可能还要解压或合并
            Purpose::Downloads => 12 * GIB,
            Purpose::Software => 8 * GIB,
            Purpose::Program => 2 * GIB,
        }
    }

    fn accepts(self, drive: &DriveFacts) -> bool {
        let modern = ["NTFS", "ReFS"]
            .iter()
            .any(|name| drive.file_system.eq_ignore_ascii_case(name));
        match self {
            // FAT32 放不下超过 4 GB 的镜像
            Purpose::Downloads => modern || drive.file_system.eq_ignore_ascii_case("exFAT"),
            // 软件要靠 NTFS 的权限防止被别的程序改动；也不装到随时会拔掉的盘上
            Purpose::Software | Purpose::Program => {
                modern && drive.attachment != StorageAttachment::External
            }
        }
    }
}

/// 为什么选它，最重要的在前面
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// 重装系统时不会被清掉
    SurvivesReinstall,
    /// 固态硬盘，比别的盘快
    Faster,
    /// 剩余空间最多
    MostSpace,
    /// 系统盘空间充足，软件放在系统盘最省事
    SystemDriveRoomy,
    /// 系统盘剩得不多，放到别的盘
    SystemDriveTight,
    /// 只有这个盘合适
    OnlyChoice,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub drive: DriveFacts,
    pub reasons: Vec<Reason>,
    /// 空间够不够；所有盘都不够时仍给出最合适的一个，由调用方提示
    pub enough: bool,
}

/// 用掉 `needed` 之后仍然宽裕：剩下至少 60 GB，或者至少 20 GB 且不低于总容量的一成
fn roomy(drive: &DriveFacts, needed: u64) -> bool {
    let left = drive.free.saturating_sub(needed);
    left >= 60 * GIB || left >= (20 * GIB).max(drive.total / 10)
}

fn speed(media: StorageMedia) -> u8 {
    match media {
        StorageMedia::SolidState => 2,
        StorageMedia::Unknown => 1,
        StorageMedia::Rotational => 0,
    }
}

/// 比较顺序：空间够不够 → 是不是内置硬盘 → 重装后还在不在 → 用完还宽不宽裕 → 快不快 → 剩余空间。
/// 每一项都是越大越好。
type Rank = (bool, bool, bool, bool, u8, bool, u64);

fn rank(drive: &DriveFacts, purpose: Purpose, needed: u64) -> Rank {
    let keeps_after_reinstall = !drive.system;
    let (place, home) = match purpose {
        Purpose::Downloads | Purpose::Program => (keeps_after_reinstall, false),
        // 同样快、同样宽裕时，软件装在系统盘最不容易出问题
        Purpose::Software => (false, drive.system),
    };
    (
        drive.free >= needed,
        drive.attachment != StorageAttachment::External,
        place,
        roomy(drive, needed),
        speed(drive.media),
        home,
        drive.free,
    )
}

/// 给 `purpose` 挑一个盘；`size` 是要放的内容有多大（不知道就填 0）。没有合适的盘时返回 None。
pub fn choose(drives: &[DriveFacts], purpose: Purpose, size: u64) -> Option<Choice> {
    let needed = size.saturating_add(purpose.reserve());
    let suitable: Vec<&DriveFacts> = drives
        .iter()
        .filter(|drive| purpose.accepts(drive))
        .collect();
    let mut best = *suitable.first()?;
    for drive in &suitable[1..] {
        // 完全一样时保留盘符靠前的
        if rank(drive, purpose, needed) > rank(best, purpose, needed) {
            best = drive;
        }
    }
    describe(drives, best.letter, purpose, size)
}

/// 说明为什么用 `letter` 这个盘（已经选定时用，例如沿用上次的位置）；它不存在或不适合这个用途时返回 None
pub fn describe(
    drives: &[DriveFacts],
    letter: char,
    purpose: Purpose,
    size: u64,
) -> Option<Choice> {
    let needed = size.saturating_add(purpose.reserve());
    let suitable = || drives.iter().filter(|drive| purpose.accepts(drive));
    let best = suitable().find(|drive| drive.letter.eq_ignore_ascii_case(&letter))?;
    let others: Vec<&DriveFacts> = suitable()
        .filter(|drive| drive.letter != best.letter)
        .collect();
    let system = drives.iter().find(|drive| drive.system);
    let mut reasons = Vec::new();
    if others.is_empty() {
        reasons.push(Reason::OnlyChoice);
    } else {
        match purpose {
            Purpose::Downloads | Purpose::Program if !best.system && system.is_some() => {
                reasons.push(Reason::SurvivesReinstall);
            }
            Purpose::Software if best.system => reasons.push(Reason::SystemDriveRoomy),
            Purpose::Software if system.is_some_and(|drive| !roomy(drive, needed)) => {
                reasons.push(Reason::SystemDriveTight);
            }
            _ => {}
        }
        if best.media == StorageMedia::SolidState
            && others.iter().any(|d| d.media == StorageMedia::Rotational)
        {
            reasons.push(Reason::Faster);
        }
        if others.iter().all(|drive| drive.free < best.free) {
            reasons.push(Reason::MostSpace);
        }
    }
    reasons.truncate(2);
    Some(Choice {
        drive: best.clone(),
        reasons,
        enough: best.free >= needed,
    })
}

/// 上次自动选好的盘还能不能接着用：还在、还合适、放得下就不换，免得文件散在几个盘里
pub fn still_suitable(drives: &[DriveFacts], letter: char, purpose: Purpose, size: u64) -> bool {
    drives.iter().any(|drive| {
        drive.letter.eq_ignore_ascii_case(&letter)
            && purpose.accepts(drive)
            && drive.free >= size.saturating_add(purpose.reserve())
    })
}

/// 本机可以放文件的盘（内置和移动硬盘；不含网络盘、光驱、只读和没有解锁的盘）。
///
/// 会访问每一个盘，休眠的机械硬盘要几秒才能转起来，不要在界面线程调用。
pub fn drives() -> Vec<DriveFacts> {
    letters().into_iter().filter_map(drive).collect()
}

/// 本机磁盘（内置硬盘、移动硬盘、U 盘）的盘符。只问系统，不访问磁盘，休眠的硬盘不会被叫醒
#[cfg(windows)]
pub fn letters() -> Vec<char> {
    // SAFETY: no arguments; returns a bit mask.
    let mask = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
    // A、B 留给软驱
    (b'C'..=b'Z')
        .filter(|letter| mask & (1 << (letter - b'A')) != 0)
        .map(char::from)
        .filter(|letter| platform::is_local(*letter))
        .collect()
}

#[cfg(not(windows))]
pub fn letters() -> Vec<char> {
    Vec::new()
}

/// 看一个盘；不是本机磁盘、读不了或者只读时返回 None。休眠的硬盘要等它转起来，所以几个盘最好各用一个线程
#[cfg(windows)]
pub fn drive(letter: char) -> Option<DriveFacts> {
    // 空的读卡器等不要弹“请插入磁盘”
    let _quiet = platform::QuietErrors::new();
    let system = std::env::var("SystemDrive")
        .ok()
        .and_then(|drive| drive.chars().next())
        .map(|letter| letter.to_ascii_uppercase());
    platform::read(letter, system)
}

#[cfg(not(windows))]
pub fn drive(_: char) -> Option<DriveFacts> {
    None
}

#[cfg(windows)]
mod platform {
    use super::{DriveFacts, StorageAttachment, StorageMedia};
    use std::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        BusType1394, BusTypeFileBackedVirtual, BusTypeMmc, BusTypeNvme, BusTypeSCM, BusTypeSd,
        BusTypeUsb, BusTypeVirtual, CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW,
        GetVolumeInformationW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::Ioctl::{
        PropertyStandardQuery, StorageDeviceProperty, StorageDeviceSeekPenaltyProperty,
        DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_DEVICE_DESCRIPTOR,
        STORAGE_PROPERTY_ID, STORAGE_PROPERTY_QUERY,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const READ_ONLY_VOLUME: u32 = 0x0008_0000;
    const SEM_FAILCRITICALERRORS: u32 = 1;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadErrorMode(new_mode: u32, old_mode: *mut u32) -> i32;
    }

    /// 本线程暂时不弹系统的磁盘错误对话框
    pub struct QuietErrors(u32);

    impl QuietErrors {
        pub fn new() -> Self {
            let mut previous = 0;
            // SAFETY: `previous` is a live, writable u32.
            unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut previous) };
            Self(previous)
        }
    }

    impl Drop for QuietErrors {
        fn drop(&mut self) {
            // SAFETY: restores the mode returned by the call in `new`.
            unsafe { SetThreadErrorMode(self.0, std::ptr::null_mut()) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// 是不是本机磁盘（不是光驱、网络盘）
    pub fn is_local(letter: char) -> bool {
        let root = wide(&format!("{letter}:\\"));
        // SAFETY: `root` is NUL-terminated and outlives the call.
        let kind = unsafe { GetDriveTypeW(PCWSTR::from_raw(root.as_ptr())) };
        matches!(kind, DRIVE_REMOVABLE | DRIVE_FIXED)
    }

    pub fn read(letter: char, system: Option<char>) -> Option<DriveFacts> {
        let root = wide(&format!("{letter}:\\"));
        let root = PCWSTR::from_raw(root.as_ptr());
        // SAFETY: `root` points to a NUL-terminated string that outlives every call below; the
        // output buffers are live locals of the documented types.
        unsafe {
            let kind = GetDriveTypeW(root);
            if !matches!(kind, DRIVE_REMOVABLE | DRIVE_FIXED) {
                return None;
            }
            let mut flags = 0;
            let mut name = [0_u16; 32];
            GetVolumeInformationW(root, None, None, None, Some(&mut flags), Some(&mut name))
                .ok()?;
            if flags & READ_ONLY_VOLUME != 0 {
                return None;
            }
            let mut free = 0;
            let mut total = 0;
            GetDiskFreeSpaceExW(root, Some(&mut free), Some(&mut total), None).ok()?;
            let (media, mut attachment) = device(letter);
            if kind == DRIVE_REMOVABLE {
                attachment = StorageAttachment::External;
            }
            let length = name.iter().position(|c| *c == 0).unwrap_or(name.len());
            Some(DriveFacts {
                letter,
                file_system: String::from_utf16_lossy(&name[..length]),
                total,
                free,
                media,
                attachment,
                system: system == Some(letter),
            })
        }
    }

    /// 查询一项设备属性；返回内容比结构体短时视为不支持
    unsafe fn query<T: Default>(handle: HANDLE, property: STORAGE_PROPERTY_ID) -> Option<T> {
        let request = STORAGE_PROPERTY_QUERY {
            PropertyId: property,
            QueryType: PropertyStandardQuery,
            AdditionalParameters: [0],
        };
        let mut answer = T::default();
        let mut returned = 0;
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(&request as *const _ as *const c_void),
            std::mem::size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(&mut answer as *mut _ as *mut c_void),
            std::mem::size_of::<T>() as u32,
            Some(&mut returned),
            None,
        )
        .ok()?;
        (returned as usize >= std::mem::size_of::<T>()).then_some(answer)
    }

    /// 固态还是机械、内置还是外接；读不到时如实返回 Unknown，不猜
    fn device(letter: char) -> (StorageMedia, StorageAttachment) {
        let path = wide(&format!("\\\\.\\{letter}:"));
        // SAFETY: `path` is NUL-terminated and outlives the call. Access 0 only allows querying
        // properties. The handle is closed exactly once below.
        unsafe {
            let handle = match CreateFileW(
                PCWSTR::from_raw(path.as_ptr()),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            ) {
                Ok(handle) if handle != INVALID_HANDLE_VALUE => handle,
                _ => return (StorageMedia::Unknown, StorageAttachment::Unknown),
            };
            let seek: Option<DEVICE_SEEK_PENALTY_DESCRIPTOR> =
                query(handle, StorageDeviceSeekPenaltyProperty);
            let bus = query::<STORAGE_DEVICE_DESCRIPTOR>(handle, StorageDeviceProperty)
                .map(|descriptor| descriptor.BusType.0);
            let _ = CloseHandle(handle);
            let media = match seek.map(|descriptor| descriptor.IncursSeekPenalty.0 != 0) {
                Some(true) => StorageMedia::Rotational,
                Some(false) => StorageMedia::SolidState,
                None if bus.is_some_and(|b| [BusTypeNvme.0, BusTypeSCM.0].contains(&b)) => {
                    StorageMedia::SolidState
                }
                None => StorageMedia::Unknown,
            };
            let attachment = match bus {
                Some(b)
                    if [BusType1394.0, BusTypeUsb.0, BusTypeSd.0, BusTypeMmc.0].contains(&b) =>
                {
                    StorageAttachment::External
                }
                Some(b) if [BusTypeVirtual.0, BusTypeFileBackedVirtual.0].contains(&b) => {
                    StorageAttachment::Unknown
                }
                Some(_) => StorageAttachment::Internal,
                None => StorageAttachment::Unknown,
            };
            (media, attachment)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SSD: StorageMedia = StorageMedia::SolidState;
    const HDD: StorageMedia = StorageMedia::Rotational;

    fn drive(letter: char, media: StorageMedia, total: u64, free: u64) -> DriveFacts {
        DriveFacts {
            letter,
            file_system: "NTFS".into(),
            total: total * GIB,
            free: free * GIB,
            media,
            attachment: StorageAttachment::Internal,
            system: letter == 'C',
        }
    }
    fn external(mut drive: DriveFacts, file_system: &str) -> DriveFacts {
        drive.attachment = StorageAttachment::External;
        drive.file_system = file_system.into();
        drive
    }
    fn pick(drives: &[DriveFacts], purpose: Purpose) -> (char, Vec<Reason>) {
        let choice = choose(drives, purpose, 0).unwrap();
        (choice.drive.letter, choice.reasons)
    }

    #[test]
    fn downloads_stay_off_the_drive_that_a_reinstall_erases() {
        let drives = [drive('C', SSD, 500, 300), drive('D', HDD, 1000, 100)];
        assert_eq!(
            pick(&drives, Purpose::Downloads),
            ('D', vec![Reason::SurvivesReinstall])
        );
        // D 盘放不下一个镜像时才用 C 盘
        let drives = [drive('C', SSD, 500, 300), drive('D', HDD, 1000, 5)];
        assert_eq!(pick(&drives, Purpose::Downloads).0, 'C');
    }

    #[test]
    fn a_roomy_ssd_beats_a_bigger_hard_disk() {
        let drives = [
            drive('C', SSD, 200, 40),
            drive('D', HDD, 4000, 3000),
            drive('E', SSD, 800, 300),
        ];
        assert_eq!(
            pick(&drives, Purpose::Downloads),
            ('E', vec![Reason::SurvivesReinstall, Reason::Faster])
        );
        // 固态盘快满时，用空间大的机械盘
        let drives = [
            drive('C', SSD, 200, 40),
            drive('D', HDD, 4000, 3000),
            drive('E', SSD, 800, 25),
        ];
        assert_eq!(
            pick(&drives, Purpose::Downloads),
            ('D', vec![Reason::SurvivesReinstall, Reason::MostSpace])
        );
    }

    #[test]
    fn software_stays_on_the_system_drive_until_it_gets_tight() {
        let roomy = [drive('C', SSD, 500, 200), drive('D', SSD, 500, 400)];
        assert_eq!(
            pick(&roomy, Purpose::Software),
            ('C', vec![Reason::SystemDriveRoomy])
        );
        let tight = [drive('C', SSD, 120, 15), drive('D', HDD, 1000, 600)];
        assert_eq!(
            pick(&tight, Purpose::Software),
            ('D', vec![Reason::SystemDriveTight, Reason::MostSpace])
        );
        // 系统在机械盘上、另有宽裕的固态盘：装到固态盘
        let slow = [drive('C', HDD, 500, 300), drive('D', SSD, 500, 300)];
        assert_eq!(pick(&slow, Purpose::Software), ('D', vec![Reason::Faster]));
    }

    #[test]
    fn external_drives_are_only_a_last_resort_for_downloads() {
        let stick = external(drive('E', SSD, 256, 200), "exFAT");
        let drives = [drive('C', SSD, 500, 300), stick.clone()];
        // 有内置盘可用时不选移动盘，即使内置盘是系统盘
        assert_eq!(pick(&drives, Purpose::Downloads).0, 'C');
        assert_eq!(pick(&drives, Purpose::Program).0, 'C');
        let full = [drive('C', SSD, 120, 3), stick.clone()];
        assert_eq!(pick(&full, Purpose::Downloads).0, 'E');
        // 软件不装到移动盘上：空间不够也如实说
        let choice = choose(&full, Purpose::Software, 0).unwrap();
        assert_eq!((choice.drive.letter, choice.enough), ('C', false));
        assert_eq!(choice.reasons, [Reason::OnlyChoice]);
        // FAT32 放不下大镜像
        let fat = external(drive('F', SSD, 32, 30), "FAT32");
        assert_eq!(choose(&[fat], Purpose::Downloads, 0), None);
        assert_eq!(choose(&[], Purpose::Program, 0), None);
    }

    #[test]
    fn letrecovery_itself_survives_a_reinstall_when_possible() {
        let drives = [
            drive('C', SSD, 500, 300),
            drive('D', SSD, 400, 200),
            drive('E', HDD, 2000, 1500),
        ];
        assert_eq!(
            pick(&drives, Purpose::Program),
            ('D', vec![Reason::SurvivesReinstall, Reason::Faster])
        );
        assert_eq!(
            pick(&drives[..1], Purpose::Program),
            ('C', vec![Reason::OnlyChoice])
        );
        // 读不出类型的盘排在固态和机械之间
        let drives = [
            drive('D', HDD, 500, 300),
            drive('E', StorageMedia::Unknown, 500, 200),
        ];
        assert_eq!(pick(&drives, Purpose::Program).0, 'E');
    }

    #[test]
    fn the_size_of_the_content_counts() {
        let drives = [drive('C', SSD, 500, 100), drive('D', SSD, 100, 40)];
        assert_eq!(
            choose(&drives, Purpose::Downloads, 5 * GIB)
                .unwrap()
                .drive
                .letter,
            'D'
        );
        assert_eq!(
            choose(&drives, Purpose::Downloads, 50 * GIB)
                .unwrap()
                .drive
                .letter,
            'C'
        );
    }

    #[test]
    fn an_earlier_choice_is_kept_while_it_still_fits() {
        let drives = [drive('C', SSD, 500, 300), drive('D', HDD, 1000, 100)];
        assert!(still_suitable(&drives, 'd', Purpose::Downloads, 8 * GIB));
        assert!(!still_suitable(&drives, 'D', Purpose::Downloads, 95 * GIB));
        assert!(!still_suitable(&drives, 'E', Purpose::Downloads, 0));
    }

    #[test]
    fn identical_drives_prefer_the_earlier_letter() {
        let drives = [drive('D', SSD, 500, 300), drive('E', SSD, 500, 300)];
        assert_eq!(pick(&drives, Purpose::Downloads).0, 'D');
    }
}
