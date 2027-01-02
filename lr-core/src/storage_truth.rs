// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 硬盘报告的容量不可信时，分区到底有多大。
//!
//! 修改机器码的软件（常说的“解码”）会在磁盘驱动上加过滤，硬盘和分区的容量查询被拒绝，或者返回假的数字，于是明明有地方
//! 却提示“空间不足”。资源管理器显示的容量来自文件系统（`GetDiskFreeSpaceExW`），不经过那里；它要是也错了，用电脑的人
//! 早就发现了，所以拿它来核对。
//!
//! 只认不可能出现的情况，正常电脑不会误判：
//! - 文件系统比它所在的分区还大；
//! - 分区超出了硬盘的末尾，或者一块硬盘上各个分区加起来比硬盘还大。
//!
//! 反过来（分区比文件系统大很多）是正常的，例如把系统克隆到更大的分区以后没有扩展，不算矛盾。
//!
//! 发现矛盾时用能对得上的数字继续，并记下来（[`conflicts`]）：安装前据此询问用户，并且不再改动这块硬盘的分区表。

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// 分区末尾和文件系统末尾本来就会差一点，差这么多以内不算
const SLACK_BYTES: u64 = 1024 * 1024;

/// 哪里的数字对不上
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    /// 这个盘符所在的分区
    Partition(char),
    /// 这个编号的硬盘
    Disk(u32),
}

/// 一处矛盾
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeConflict {
    pub subject: Subject,
    /// 硬盘、分区表报告的大小（假的）
    pub reported: u64,
    /// 实际至少有这么大
    pub actual: u64,
}

/// 分区实际多大。`table`：分区表里的长度；`extent`：卷自己报告的长度；`shown`：资源管理器显示的总容量
fn real_partition_bytes(table: u64, extent: Option<u64>, shown: u64) -> u64 {
    if table.saturating_add(SLACK_BYTES) >= shown {
        return table;
    }
    match extent {
        Some(extent) if extent.saturating_add(SLACK_BYTES) >= shown => extent,
        _ => shown,
    }
}

/// 硬盘实际至少多大。`partition_end`：最后一个分区的末尾；`shown`：它上面各个分区在资源管理器里的总容量之和
fn real_disk_bytes(reported: u64, partition_end: u64, shown: u64) -> u64 {
    let least = partition_end.max(shown);
    if reported.saturating_add(SLACK_BYTES) >= least {
        reported
    } else {
        least
    }
}

fn found() -> MutexGuard<'static, BTreeMap<Subject, SizeConflict>> {
    static FOUND: OnceLock<Mutex<BTreeMap<Subject, SizeConflict>>> = OnceLock::new();
    FOUND
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 记下或者撤销一处矛盾（解码软件退出以后，重新读到的数字就对了）
fn settle(subject: Subject, reported: u64, actual: u64) -> u64 {
    if reported == actual {
        found().remove(&subject);
        return actual;
    }
    let conflict = SizeConflict {
        subject,
        reported,
        actual,
    };
    if found().insert(subject, conflict) != Some(conflict) {
        log::warn!(
            "[STORAGE TRUTH] {subject:?} 报告的大小 {reported} 字节与文件系统对不上，实际至少 {actual} 字节；可能有修改机器码的软件，改用后者"
        );
    }
    actual
}

/// 盘符 `letter` 所在分区的大小。分区表的数字比文件系统还小时，改用对得上的那个
pub fn partition_bytes(letter: char, table: u64, extent: Option<u64>, shown: Option<u64>) -> u64 {
    let actual = shown.map_or(table, |shown| real_partition_bytes(table, extent, shown));
    settle(
        Subject::Partition(letter.to_ascii_uppercase()),
        table,
        actual,
    )
}

/// 硬盘的大小。报告的数字装不下它上面已有的分区时，改用对得上的那个
pub fn disk_bytes(disk: u32, reported: u64, partition_end: u64, shown: u64) -> u64 {
    settle(
        Subject::Disk(disk),
        reported,
        real_disk_bytes(reported, partition_end, shown),
    )
}

/// 现在已知的全部矛盾
pub fn conflicts() -> Vec<SizeConflict> {
    found().values().copied().collect()
}

/// 某个分区或者它所在的硬盘有没有矛盾；分区自己的优先
pub fn conflict_for(letter: char, disk: Option<u32>) -> Option<SizeConflict> {
    let found = found();
    found
        .get(&Subject::Partition(letter.to_ascii_uppercase()))
        .or_else(|| disk.and_then(|disk| found.get(&Subject::Disk(disk))))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn ordinary_partitions_keep_the_size_from_the_partition_table() {
        // 文件系统总是比分区小一点
        assert_eq!(
            real_partition_bytes(237 * GIB, None, 237 * GIB - 4096),
            237 * GIB
        );
        // 克隆到更大的分区以后没有扩展：分区表是对的
        assert_eq!(
            real_partition_bytes(500 * GIB, Some(500 * GIB), 100 * GIB),
            500 * GIB
        );
        // 差一点点不算矛盾
        assert_eq!(
            real_partition_bytes(100 * GIB, None, 100 * GIB + 512),
            100 * GIB
        );
        // 读不到资源管理器的数字时没有东西可以核对
        assert_eq!(partition_bytes('Q', 3 * GIB, None, None), 3 * GIB);
        assert_eq!(conflict_for('q', None), None);
    }

    #[test]
    fn a_partition_smaller_than_its_file_system_is_a_lie() {
        assert_eq!(real_partition_bytes(3 * GIB, None, 237 * GIB), 237 * GIB);
        // 卷自己报告的长度放得下文件系统：它是精确的，用它
        let exact = 237 * GIB + 4096;
        assert_eq!(real_partition_bytes(3 * GIB, Some(exact), 237 * GIB), exact);
        // 卷报告的也是假的
        assert_eq!(
            real_partition_bytes(3 * GIB, Some(4 * GIB), 237 * GIB),
            237 * GIB
        );
        assert_eq!(real_partition_bytes(0, None, 237 * GIB), 237 * GIB);
    }

    #[test]
    fn a_disk_cannot_be_smaller_than_what_is_on_it() {
        assert_eq!(real_disk_bytes(476 * GIB, 475 * GIB, 470 * GIB), 476 * GIB);
        assert_eq!(real_disk_bytes(4 * GIB, 475 * GIB, 470 * GIB), 475 * GIB);
        // 分区表也是假的，只能靠资源管理器
        assert_eq!(real_disk_bytes(4 * GIB, 3 * GIB, 470 * GIB), 470 * GIB);
        assert_eq!(real_disk_bytes(0, 0, 0), 0);
    }

    #[test]
    fn conflicts_are_remembered_and_forgotten_when_the_numbers_agree_again() {
        assert_eq!(
            partition_bytes('z', 3 * GIB, None, Some(90 * GIB)),
            90 * GIB
        );
        assert_eq!(disk_bytes(9_001, 4 * GIB, 95 * GIB, 90 * GIB), 95 * GIB);
        let partition = conflict_for('Z', Some(9_001)).unwrap();
        assert_eq!(partition.subject, Subject::Partition('Z'));
        assert_eq!((partition.reported, partition.actual), (3 * GIB, 90 * GIB));
        // 解码软件退出以后重新读取
        assert_eq!(
            partition_bytes('Z', 91 * GIB, None, Some(90 * GIB)),
            91 * GIB
        );
        assert_eq!(
            conflict_for('Z', Some(9_001)).map(|c| c.subject),
            Some(Subject::Disk(9_001))
        );
        disk_bytes(9_001, 96 * GIB, 95 * GIB, 90 * GIB);
        assert_eq!(conflict_for('Z', Some(9_001)), None);
        assert!(!conflicts()
            .iter()
            .any(|c| c.subject == Subject::Disk(9_001)));
    }
}
