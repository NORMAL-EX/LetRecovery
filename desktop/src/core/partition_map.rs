// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 一键分区的分区图：把物理磁盘变成一块一块的分区，并算出每一块能做什么、为什么不能做。
//!
//! 哪些分区受保护（[`guard`]）只在这里定义，界面和真正执行前的检查用同一条规则：
//! - 正在运行的 Windows 所在分区，任何磁盘上都不能删除、格式化或去掉盘符；
//! - 系统所在的磁盘上，启动用的分区（EFI、微软保留、MBR 活动分区）和恢复分区不能删除、格式化；
//! - 放着虚拟内存文件、或者本程序正在上面运行的分区不能删除、格式化；
//! - 其余普通数据分区都可以操作，包括与 Windows 在同一块磁盘上的。
use next_ui::{BlockAction, BlockRole, DiskBlock};

use super::disk::PartitionStyle;
use super::quick_partition::{DiskPartitionInfo, PartitionLayout, PhysicalDisk};

const MIB: u64 = 1024 * 1024;
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
/// 分区按 1 MiB 对齐留下的小空隙不显示
const MIN_FREE: u64 = 64 * MIB;

/// 分区不能删除、格式化的原因
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    RunningWindows,
    BootPartition,
    RecoveryPartition,
    PageFile,
    RunningProgram,
}

impl Guard {
    pub fn message(self) -> String {
        match self {
            Guard::RunningWindows => {
                crate::tr!("Windows 正在此分区上运行，无法删除或格式化。")
            }
            Guard::BootPartition => crate::tr!("电脑启动需要此分区，无法删除或格式化。"),
            Guard::RecoveryPartition => {
                crate::tr!("此分区为 Windows 恢复分区，用于修复系统。")
            }
            Guard::PageFile => {
                crate::tr!("此分区中有正在使用的虚拟内存文件，请先在系统设置中将其移动到其他分区。")
            }
            Guard::RunningProgram => {
                crate::tr!("本程序正在此分区上运行，请先将程序复制到其他分区后再打开。")
            }
        }
    }
}

/// 判断保护要用到的当前状态
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuardContext {
    /// 正在运行的 Windows：(磁盘号, 分区起始位置)。PE 里没有
    pub running: Option<(u32, u64)>,
    /// 本程序所在的盘符
    pub program: Option<char>,
    /// 有虚拟内存文件的盘符
    pub page_files: Vec<char>,
}

impl GuardContext {
    pub fn current(disks: &[PhysicalDisk]) -> GuardContext {
        let letters: Vec<char> = disks
            .iter()
            .flat_map(|disk| disk.partitions.iter())
            .filter_map(|partition| partition.drive_letter)
            .collect();
        let windows = lr_core::windows_storage::current_windows_drive_letter().ok();
        GuardContext {
            running: windows.and_then(|letter| running_partition(disks, letter)),
            program: std::env::current_exe()
                .ok()
                .and_then(|path| lr_core::windows_storage::path_drive_letter(&path)),
            page_files: letters
                .into_iter()
                .filter(|letter| {
                    ["pagefile.sys", "swapfile.sys"]
                        .iter()
                        .any(|name| in_use(&format!("{letter}:\\{name}")))
                })
                .collect(),
        }
    }
}

/// 盘符对应的 (磁盘号, 分区起始位置)
pub fn running_partition(disks: &[PhysicalDisk], letter: char) -> Option<(u32, u64)> {
    disks.iter().find_map(|disk| {
        disk.partitions
            .iter()
            .find(|partition| same_letter(partition.drive_letter, letter))
            .map(|partition| (disk.disk_number, partition.offset_bytes))
    })
}

fn same_letter(letter: Option<char>, expected: char) -> bool {
    letter.is_some_and(|letter| letter.eq_ignore_ascii_case(&expected))
}

/// 系统正在使用的文件：看得到，或者因为被占用而拒绝访问
fn in_use(path: &str) -> bool {
    const ERROR_ACCESS_DENIED: i32 = 5;
    const ERROR_SHARING_VIOLATION: i32 = 32;
    match std::fs::symlink_metadata(path) {
        Ok(_) => true,
        Err(error) => matches!(
            error.raw_os_error(),
            Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION)
        ),
    }
}

/// 这个分区能不能删除、格式化；None = 可以
pub fn guard(
    context: &GuardContext,
    disk_number: u32,
    partition: &DiskPartitionInfo,
) -> Option<Guard> {
    if context.running == Some((disk_number, partition.offset_bytes)) {
        return Some(Guard::RunningWindows);
    }
    if context.running.is_some_and(|(disk, _)| disk == disk_number) {
        if partition.is_esp || partition.is_msr || partition.is_active {
            return Some(Guard::BootPartition);
        }
        if partition.is_recovery {
            return Some(Guard::RecoveryPartition);
        }
    }
    let letter = partition.drive_letter?;
    if context
        .page_files
        .iter()
        .any(|drive| drive.eq_ignore_ascii_case(&letter))
    {
        return Some(Guard::PageFile);
    }
    context
        .program
        .is_some_and(|drive| drive.eq_ignore_ascii_case(&letter))
        .then_some(Guard::RunningProgram)
}

/// 分区图里每一块对应的对象（与 `DiskBlock` 同序）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// `PhysicalDisk::partitions` 里的序号
    Existing(usize),
    /// 未分配的空间
    Free { offset: u64, size: u64 },
    /// 规划里的序号
    Planned(usize),
    /// 规划里剩下的空间
    Rest,
}

/// 未分配的空间，两端按 1 MiB 对齐；GPT 末尾留出备份分区表
pub fn free_extents(disk: &PhysicalDisk) -> Vec<(u64, u64)> {
    let end = if disk.partition_style == PartitionStyle::MBR {
        disk.size_bytes
    } else {
        disk.size_bytes.saturating_sub(MIB)
    };
    let mut occupied: Vec<(u64, u64)> = disk
        .partitions
        .iter()
        .map(|p| (p.offset_bytes, p.offset_bytes.saturating_add(p.size_bytes)))
        .collect();
    occupied.sort_unstable();
    occupied.push((end, end));
    let mut cursor = MIB;
    let mut free = Vec::new();
    for (start, stop) in occupied {
        let from = cursor.next_multiple_of(MIB);
        let to = start.min(end) / MIB * MIB;
        if to > from && to - from >= MIN_FREE {
            free.push((from, to - from));
        }
        cursor = cursor.max(stop);
    }
    free
}

/// 调整大小的范围（GB），由正常端按经典界面的规则给出
pub type ResizeRange<'a> = &'a dyn Fn(usize) -> Option<(f64, f64)>;

/// 现有布局的分区图
pub fn existing_blocks(
    disk: &PhysicalDisk,
    context: &GuardContext,
    can_assign: bool,
    can_expand: bool,
    resize: ResizeRange<'_>,
) -> (Vec<DiskBlock>, Vec<Target>) {
    let mut items: Vec<(u64, Target)> = disk
        .partitions
        .iter()
        .enumerate()
        .map(|(index, p)| (p.offset_bytes, Target::Existing(index)))
        .collect();
    items.extend(
        free_extents(disk)
            .into_iter()
            .map(|(offset, size)| (offset, Target::Free { offset, size })),
    );
    items.sort_by_key(|(offset, _)| *offset);
    items
        .into_iter()
        .map(|(_, target)| {
            let block = match target {
                Target::Existing(index) => {
                    existing_block(disk, index, context, can_assign, can_expand, resize(index))
                }
                Target::Free { size, .. } => free_block(size, can_assign),
                Target::Planned(_) | Target::Rest => DiskBlock::default(),
            };
            (block, target)
        })
        .unzip()
}

fn free_block(bytes: u64, can_create: bool) -> DiskBlock {
    DiskBlock {
        role: BlockRole::Free,
        title: crate::tr!("未分配"),
        bytes,
        actions: if can_create {
            vec![BlockAction::Create]
        } else {
            Vec::new()
        },
        ..DiskBlock::default()
    }
}

fn existing_block(
    disk: &PhysicalDisk,
    index: usize,
    context: &GuardContext,
    can_assign: bool,
    can_expand: bool,
    resize: Option<(f64, f64)>,
) -> DiskBlock {
    let p = &disk.partitions[index];
    let protection = guard(context, disk.disk_number, p);
    let running = protection == Some(Guard::RunningWindows);
    let special = p.is_esp || p.is_msr || p.is_recovery;
    let role = if running {
        BlockRole::System
    } else if p.is_esp {
        BlockRole::Boot
    } else if p.is_msr {
        BlockRole::Reserved
    } else if p.is_recovery {
        BlockRole::Recovery
    } else if protection == Some(Guard::BootPartition) {
        BlockRole::Boot
    } else {
        BlockRole::Data
    };
    let mut actions = Vec::new();
    if p.drive_letter.is_some() {
        actions.push(BlockAction::Open);
    }
    if running && can_expand {
        actions.push(BlockAction::ExpandC);
    }
    // 没有盘符的分区调整不了大小：文件系统接口要按盘符打开
    let resize = resize.filter(|(min, max)| max > min && !running);
    if resize.is_some() {
        actions.push(BlockAction::Resize);
    }
    if !special && !running {
        if can_assign {
            actions.push(BlockAction::Letter);
        }
        if p.drive_letter.is_some() {
            actions.push(BlockAction::RemoveLetter);
        }
        if disk.partition_style == PartitionStyle::MBR && !p.is_active {
            actions.push(BlockAction::SetActive);
        }
    }
    if protection.is_none() {
        if !special && p.drive_letter.is_some() {
            actions.push(BlockAction::Format);
        }
        actions.push(BlockAction::Delete);
    }
    DiskBlock {
        role,
        title: title(p),
        file_system: p.file_system.trim().to_string(),
        bytes: p.size_bytes,
        used: (p.drive_letter.is_some() && p.used_bytes > 0).then_some(p.used_bytes),
        letter: p.drive_letter,
        label: p.label.clone(),
        actions,
        note: protection.map(Guard::message).unwrap_or_default(),
        resize,
    }
}

fn title(p: &DiskPartitionInfo) -> String {
    let label = p.label.trim();
    match p.drive_letter {
        Some(letter) if label.is_empty() => format!("{letter}:"),
        Some(letter) => format!("{letter}: {label}"),
        None if p.is_esp => crate::tr!("EFI 系统分区"),
        None if p.is_msr => crate::tr!("微软保留分区"),
        None if p.is_recovery => crate::tr!("恢复分区"),
        None if label.is_empty() => crate::tr!("分区 {}", p.partition_number),
        None => label.to_string(),
    }
}

/// 整盘重新分区的规划
pub fn planned_blocks(
    disk: &PhysicalDisk,
    planned: &[PartitionLayout],
) -> (Vec<DiskBlock>, Vec<Target>) {
    let mut blocks = Vec::new();
    let mut targets = Vec::new();
    let mut left = disk.size_bytes;
    for (index, layout) in planned.iter().enumerate() {
        let bytes = ((layout.size_gb * GIB) as u64).min(left);
        left -= bytes;
        let label = layout.label.trim();
        blocks.push(DiskBlock {
            role: if layout.is_esp {
                BlockRole::Boot
            } else {
                BlockRole::New
            },
            title: match layout.drive_letter {
                _ if layout.is_esp => crate::tr!("EFI 系统分区"),
                Some(letter) if label.is_empty() => format!("{letter}:"),
                Some(letter) => format!("{letter}: {label}"),
                None if label.is_empty() => crate::tr!("新分区 {}", index + 1),
                None => label.to_string(),
            },
            file_system: layout.file_system.clone(),
            bytes,
            letter: layout.drive_letter,
            label: layout.label.clone(),
            actions: vec![BlockAction::Delete],
            ..DiskBlock::default()
        });
        targets.push(Target::Planned(index));
    }
    // 四舍五入产生的零头不显示
    if left >= (0.2 * GIB) as u64 {
        blocks.push(free_block(left, true));
        targets.push(Target::Rest);
    }
    (blocks, targets)
}

/// 不能整盘重新分区的原因；可以时为空
pub fn plan_blocked(
    disk: &PhysicalDisk,
    context: &GuardContext,
    has_windows: impl Fn(char) -> bool,
) -> String {
    if context
        .running
        .is_some_and(|(number, _)| number == disk.disk_number)
    {
        return crate::tr!("Windows 正在此磁盘上运行，无法清空整个磁盘。请在 PE 环境中操作。");
    }
    let letters: Vec<char> = disk
        .partitions
        .iter()
        .filter_map(|partition| partition.drive_letter)
        .collect();
    if let Some(letter) = letters.iter().copied().find(|letter| has_windows(*letter)) {
        return crate::tr!(
            "{}: 中安装了 Windows。如果确定不再需要，请先删除该分区，再重新划分整个磁盘。",
            letter
        );
    }
    let blocked = disk
        .partitions
        .iter()
        .find_map(|partition| guard(context, disk.disk_number, partition));
    blocked.map(Guard::message).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    fn part(number: u32, offset: u64, size: u64, letter: Option<char>) -> DiskPartitionInfo {
        DiskPartitionInfo {
            partition_number: number,
            size_bytes: size,
            offset_bytes: offset,
            drive_letter: letter,
            label: String::new(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: String::new(),
            used_bytes: if letter.is_some() { size / 2 } else { 0 },
            free_bytes: size / 2,
            is_active: false,
        }
    }

    /// EFI、C:、D:、恢复分区，末尾 100 GB 未分配
    fn system_disk() -> PhysicalDisk {
        let mut efi = part(1, MIB, 100 * MIB, None);
        efi.is_esp = true;
        let c = part(2, 101 * MIB, 200 * GB, Some('C'));
        let d = part(3, c.offset_bytes + c.size_bytes, 100 * GB, Some('D'));
        let mut recovery = part(4, d.offset_bytes + d.size_bytes, GB, None);
        recovery.is_recovery = true;
        let used = recovery.offset_bytes + recovery.size_bytes;
        PhysicalDisk {
            disk_number: 0,
            size_bytes: used + 100 * GB,
            model: "Disk".into(),
            partition_style: PartitionStyle::GPT,
            is_initialized: true,
            partitions: vec![efi, c, d, recovery],
            unallocated_bytes: 100 * GB,
        }
    }

    fn context(disk: &PhysicalDisk) -> GuardContext {
        GuardContext {
            running: running_partition(std::slice::from_ref(disk), 'c'),
            ..GuardContext::default()
        }
    }

    #[test]
    fn data_partitions_next_to_windows_can_be_deleted_and_formatted() {
        let disk = system_disk();
        let (blocks, targets) =
            existing_blocks(&disk, &context(&disk), true, true, &|_| Some((1.0, 5.0)));
        assert_eq!(blocks.len(), 5);
        assert_eq!(targets[2], Target::Existing(2));
        let d = &blocks[2];
        assert_eq!(d.role, BlockRole::Data);
        assert!(d.actions.contains(&BlockAction::Format));
        assert!(d.actions.contains(&BlockAction::Delete));
        assert!(d.note.is_empty());
        // 运行中的 Windows、EFI、恢复分区仍然受保护
        for (index, role) in [
            (0, BlockRole::Boot),
            (1, BlockRole::System),
            (3, BlockRole::Recovery),
        ] {
            assert_eq!(blocks[index].role, role);
            assert!(!blocks[index].actions.contains(&BlockAction::Delete));
            assert!(!blocks[index].actions.contains(&BlockAction::Format));
            assert!(!blocks[index].note.is_empty());
        }
        assert!(blocks[1].actions.contains(&BlockAction::ExpandC));
        assert!(!blocks[1].actions.contains(&BlockAction::Resize));
        // 末尾的未分配空间可以新建
        assert_eq!(blocks[4].role, BlockRole::Free);
        assert_eq!(blocks[4].actions, [BlockAction::Create]);
    }

    #[test]
    fn page_files_the_program_and_the_active_partition_are_protected() {
        let mut disk = system_disk();
        let mut ctx = context(&disk);
        ctx.page_files = vec!['d'];
        assert_eq!(guard(&ctx, 0, &disk.partitions[2]), Some(Guard::PageFile));
        ctx.page_files.clear();
        ctx.program = Some('D');
        assert_eq!(
            guard(&ctx, 0, &disk.partitions[2]),
            Some(Guard::RunningProgram)
        );
        ctx.program = None;
        disk.partitions[2].is_active = true;
        assert_eq!(
            guard(&ctx, 0, &disk.partitions[2]),
            Some(Guard::BootPartition)
        );
        // 别的磁盘上的 EFI、活动分区不参与本机启动
        assert_eq!(guard(&ctx, 1, &disk.partitions[2]), None);
        assert_eq!(guard(&ctx, 1, &disk.partitions[0]), None);
    }

    #[test]
    fn nothing_is_running_from_the_disk_inside_pe() {
        let disk = system_disk();
        let ctx = GuardContext::default();
        assert!(disk.partitions.iter().all(|p| guard(&ctx, 0, p).is_none()));
        assert!(plan_blocked(&disk, &ctx, |_| false).is_empty());
        assert!(!plan_blocked(&disk, &ctx, |letter| letter == 'C').is_empty());
        assert!(!plan_blocked(&disk, &context(&disk), |_| false).is_empty());
    }

    #[test]
    fn free_space_is_aligned_and_leaves_the_backup_table() {
        let disk = system_disk();
        let free = free_extents(&disk);
        assert_eq!(free.len(), 1);
        let (offset, size) = free[0];
        assert_eq!(offset % MIB, 0);
        assert_eq!(size % MIB, 0);
        assert!(offset + size <= disk.size_bytes - MIB);
        // 空磁盘整个都是未分配
        let empty = PhysicalDisk {
            partitions: Vec::new(),
            ..disk
        };
        assert_eq!(free_extents(&empty).len(), 1);
    }

    #[test]
    fn a_plan_shows_new_partitions_and_the_rest() {
        let disk = system_disk();
        let layout = |size_gb: f64, esp: bool| PartitionLayout {
            size_gb,
            drive_letter: (!esp).then_some('E'),
            label: String::new(),
            is_esp: esp,
            file_system: "NTFS".into(),
        };
        let (blocks, targets) = planned_blocks(&disk, &[layout(0.5, true), layout(100.0, false)]);
        assert_eq!(targets.last(), Some(&Target::Rest));
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[1].title, "E:");
        // 用满时没有剩余
        let full = disk.size_bytes as f64 / GIB;
        assert_eq!(planned_blocks(&disk, &[layout(full, false)]).0.len(), 1);
    }
}
