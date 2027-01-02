// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Pure editor state for the dedicated native quick-partition dialog.
//!
//! This module deliberately performs no enumeration and no disk writes. It restores the legacy
//! editor's defaults and calculations, then emits fingerprinted requests for the existing
//! fail-closed native quick-partition boundary. Resizing an existing partition is represented as
//! a separate typed request so merely opening or editing the dialog can never resize a volume.

use super::disk::PartitionStyle;
use super::native_quick_partition::{
    validate_request, DiskFingerprint, DiskPartitionFingerprint, QuickPartitionError,
    QuickPartitionRequest,
};
use super::quick_partition::{
    get_unallocated_space_after_partition_bytes_with_disk, DiskPartitionInfo, PartitionLayout,
    PhysicalDisk, ResizePartitionResult,
};

const ESP_SIZE_GB: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct ExistingPartitionResizeRequest {
    pub disk: DiskFingerprint,
    pub partition_number: u32,
    pub drive_letter: char,
    pub current_size_mb: u64,
    pub new_size_mb: u64,
    pub used_size_mb: u64,
    /// Largest target which can be reached without moving another partition.
    pub no_move_max_size_mb: u64,
    /// Largest target advertised by the current layout, including space reclaimable from the
    /// immediately following basic data volume. The PE handoff re-queries the real VDS shrink
    /// limit before writing anything.
    pub move_max_size_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjacentPartitionTransferRequest {
    pub disk: DiskFingerprint,
    pub left_partition: DiskPartitionFingerprint,
    pub left_drive_letter: char,
    pub left_current_size_mb: u64,
    pub left_new_size_mb: u64,
    pub left_used_size_mb: u64,
    pub right_partition: DiskPartitionFingerprint,
    pub right_drive_letter: char,
    pub right_current_size_mb: u64,
    pub right_new_size_mb: u64,
    pub right_used_size_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartitionManagementAction {
    Delete {
        partition: DiskPartitionFingerprint,
    },
    Format {
        partition: DiskPartitionFingerprint,
        options: lr_core::windows_storage::FormatOptions,
    },
    AssignDriveLetter {
        partition: DiskPartitionFingerprint,
        drive_letter: char,
    },
    RemoveDriveLetter {
        partition: DiskPartitionFingerprint,
    },
    SetMbrActive {
        partition: DiskPartitionFingerprint,
        active: bool,
    },
    CreateNtfs {
        offset_bytes: u64,
        size_bytes: u64,
        drive_letter: char,
        label: String,
        initialize_style: Option<PartitionStyle>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionManagementRequest {
    pub disk: DiskFingerprint,
    pub action: PartitionManagementAction,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PendingPartitionOperation {
    Resize(ExistingPartitionResizeRequest),
    Transfer(AdjacentPartitionTransferRequest),
    Manage(PartitionManagementRequest),
}

/// Returns the transfer represented by the only supported compound offline plan.
///
/// A right-hand volume may first consume some or all unallocated space immediately after it, then
/// donate part of that enlarged extent to its left-hand neighbour in WinPE. Keeping these ordered
/// operations is essential: collapsing them into a single transfer would let WinPE move the donor
/// into the still-unallocated extent without shrinking it, producing a different final layout.
pub fn compound_offline_transfer_preview(
    operations: &[PendingPartitionOperation],
) -> Result<AdjacentPartitionTransferRequest, String> {
    let [PendingPartitionOperation::Resize(resize), PendingPartitionOperation::Transfer(transfer)] =
        operations
    else {
        return Err(crate::tr!(
            "连续空间转移必须依次包含右侧分区扩容和相邻分区转移"
        ));
    };
    if resize.disk != transfer.disk
        || resize.partition_number != transfer.right_partition.partition_number
        || resize.new_size_mb <= resize.current_size_mb
        || resize.new_size_mb > resize.no_move_max_size_mb
        || resize.new_size_mb > resize.move_max_size_mb
        || resize.new_size_mb != transfer.right_current_size_mb
        || transfer.left_current_size_mb != bytes_to_mib(transfer.left_partition.size_bytes)
        || transfer
            .left_new_size_mb
            .saturating_add(transfer.right_new_size_mb)
            != transfer
                .left_current_size_mb
                .saturating_add(transfer.right_current_size_mb)
    {
        return Err(crate::tr!(
            "连续空间转移的暂存布局不一致；请刷新磁盘布局后重新拖动"
        ));
    }
    Ok(transfer.clone())
}

/// Applies the direct, no-move prerequisite of a compound transfer and then fingerprints the
/// resulting adjacent pair for the existing typed WinPE handoff.
pub fn prepare_compound_offline_transfer(
    operations: &[PendingPartitionOperation],
) -> Result<AdjacentPartitionTransferRequest, ExistingPartitionResizeError> {
    let transfer = compound_offline_transfer_preview(operations)
        .map_err(ExistingPartitionResizeError::InvalidRequest)?;
    let resize = operations
        .iter()
        .find_map(|operation| match operation {
            PendingPartitionOperation::Resize(request) => Some(request),
            _ => None,
        })
        .expect("compound preview validated the resize");

    #[cfg(feature = "non-elevated-tests")]
    {
        let _ = (transfer, resize);
        Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
    }

    #[cfg(not(feature = "non-elevated-tests"))]
    {
        execute_existing_partition_resize(resize)?;
        let inventory = super::quick_partition::get_physical_disks();
        let disk = inventory
            .iter()
            .find(|disk| disk.disk_number == transfer.disk.disk_number)
            .ok_or(ExistingPartitionResizeError::DiskMissing(
                transfer.disk.disk_number,
            ))?;
        let left = disk
            .partitions
            .iter()
            .find(|partition| {
                partition.partition_number == transfer.left_partition.partition_number
            })
            .ok_or(ExistingPartitionResizeError::PartitionMissing(
                transfer.left_partition.partition_number,
            ))?;
        let right = disk
            .partitions
            .iter()
            .find(|partition| {
                partition.partition_number == transfer.right_partition.partition_number
            })
            .ok_or(ExistingPartitionResizeError::PartitionMissing(
                transfer.right_partition.partition_number,
            ))?;
        let left_letter = left
            .drive_letter
            .ok_or(ExistingPartitionResizeError::PartitionChanged)?;
        let right_letter = right
            .drive_letter
            .ok_or(ExistingPartitionResizeError::PartitionChanged)?;
        if !left_letter.eq_ignore_ascii_case(&transfer.left_drive_letter)
            || !right_letter.eq_ignore_ascii_case(&transfer.right_drive_letter)
            || left.offset_bytes.saturating_add(left.size_bytes) != right.offset_bytes
        {
            return Err(ExistingPartitionResizeError::PartitionChanged);
        }
        let left_current_size_mb = bytes_to_mib(left.size_bytes);
        let right_current_size_mb = bytes_to_mib(right.size_bytes);
        if left_current_size_mb.saturating_add(right_current_size_mb)
            != transfer
                .left_new_size_mb
                .saturating_add(transfer.right_new_size_mb)
        {
            return Err(ExistingPartitionResizeError::Execution(crate::tr!(
                "右侧分区扩容已完成，但重新读取的分区总大小与暂存布局不一致；已停止 WinPE 转移"
            )));
        }
        if transfer.left_new_size_mb < bytes_to_mib(left.used_bytes).saturating_add(100)
            || transfer.right_new_size_mb < bytes_to_mib(right.used_bytes).saturating_add(100)
        {
            return Err(ExistingPartitionResizeError::Execution(crate::tr!(
                "右侧分区扩容已完成，但重新读取的使用量已超过暂存安全范围；已停止 WinPE 转移"
            )));
        }
        Ok(AdjacentPartitionTransferRequest {
            disk: DiskFingerprint::from(disk),
            left_partition: DiskPartitionFingerprint::from(left),
            left_drive_letter: left_letter,
            left_current_size_mb,
            left_new_size_mb: transfer.left_new_size_mb,
            left_used_size_mb: bytes_to_mib(left.used_bytes),
            right_partition: DiskPartitionFingerprint::from(right),
            right_drive_letter: right_letter,
            right_current_size_mb,
            right_new_size_mb: transfer.right_new_size_mb,
            right_used_size_mb: bytes_to_mib(right.used_bytes),
        })
    }
}

pub fn execute_pending_partition_operations(
    operations: &[PendingPartitionOperation],
) -> Result<String, ExistingPartitionResizeError> {
    if operations.is_empty() {
        return Err(ExistingPartitionResizeError::InvalidRequest(
            "no pending partition operations".into(),
        ));
    }
    #[cfg(feature = "non-elevated-tests")]
    {
        let _ = operations;
        Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
    }
    #[cfg(not(feature = "non-elevated-tests"))]
    {
        execute_pending_partition_operations_production(operations)
    }
}

#[cfg(not(feature = "non-elevated-tests"))]
fn execute_pending_partition_operations_production(
    operations: &[PendingPartitionOperation],
) -> Result<String, ExistingPartitionResizeError> {
    let expected_disk = match &operations[0] {
        PendingPartitionOperation::Resize(request) => &request.disk,
        PendingPartitionOperation::Transfer(request) => &request.disk,
        PendingPartitionOperation::Manage(request) => &request.disk,
    };
    if operations.iter().any(|operation| {
        let disk = match operation {
            PendingPartitionOperation::Resize(request) => &request.disk,
            PendingPartitionOperation::Transfer(request) => &request.disk,
            PendingPartitionOperation::Manage(request) => &request.disk,
        };
        disk != expected_disk
    }) {
        return Err(ExistingPartitionResizeError::InvalidRequest(
            "all pending operations must target the same unchanged disk".into(),
        ));
    }
    let initial = super::quick_partition::get_physical_disks();
    let disk = initial
        .iter()
        .find(|disk| disk.disk_number == expected_disk.disk_number)
        .ok_or(ExistingPartitionResizeError::DiskMissing(
            expected_disk.disk_number,
        ))?;
    if DiskFingerprint::from(disk) != *expected_disk {
        return Err(ExistingPartitionResizeError::DiskChanged);
    }

    let mut messages = Vec::with_capacity(operations.len());
    for operation in operations {
        let inventory = super::quick_partition::get_physical_disks();
        let disk = inventory
            .iter()
            .find(|disk| disk.disk_number == expected_disk.disk_number)
            .ok_or(ExistingPartitionResizeError::DiskMissing(
                expected_disk.disk_number,
            ))?;
        match operation {
            PendingPartitionOperation::Resize(original) => {
                let partition = disk
                    .partitions
                    .iter()
                    .find(|partition| partition.partition_number == original.partition_number)
                    .ok_or(ExistingPartitionResizeError::PartitionMissing(
                        original.partition_number,
                    ))?;
                let request = ExistingPartitionResizeRequest {
                    disk: DiskFingerprint::from(disk),
                    partition_number: partition.partition_number,
                    drive_letter: partition
                        .drive_letter
                        .ok_or(ExistingPartitionResizeError::PartitionChanged)?,
                    current_size_mb: bytes_to_mib(partition.size_bytes),
                    new_size_mb: original.new_size_mb,
                    used_size_mb: bytes_to_mib(partition.used_bytes),
                    no_move_max_size_mb: original.no_move_max_size_mb,
                    move_max_size_mb: original.move_max_size_mb,
                };
                messages.push(execute_existing_partition_resize(&request)?.message);
            }
            PendingPartitionOperation::Transfer(_) => {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "adjacent partition transfer requires the typed WinPE handoff".into(),
                ));
            }
            PendingPartitionOperation::Manage(original) => {
                let action = rebase_management_action(&original.action, disk)?;
                let request = PartitionManagementRequest {
                    disk: DiskFingerprint::from(disk),
                    action,
                };
                messages.push(execute_partition_management(&request)?);
            }
        }
    }
    Ok(messages.join("；"))
}

#[cfg(not(feature = "non-elevated-tests"))]
fn rebase_management_action(
    action: &PartitionManagementAction,
    disk: &PhysicalDisk,
) -> Result<PartitionManagementAction, ExistingPartitionResizeError> {
    let current = |fingerprint: &DiskPartitionFingerprint| {
        disk.partitions
            .iter()
            .find(|partition| partition.offset_bytes == fingerprint.offset_bytes)
            .map(DiskPartitionFingerprint::from)
            .ok_or(ExistingPartitionResizeError::PartitionChanged)
    };
    Ok(match action {
        PartitionManagementAction::Delete { partition } => PartitionManagementAction::Delete {
            partition: current(partition)?,
        },
        PartitionManagementAction::Format { partition, options } => {
            PartitionManagementAction::Format {
                partition: current(partition)?,
                options: options.clone(),
            }
        }
        PartitionManagementAction::AssignDriveLetter {
            partition,
            drive_letter,
        } => PartitionManagementAction::AssignDriveLetter {
            partition: current(partition)?,
            drive_letter: *drive_letter,
        },
        PartitionManagementAction::RemoveDriveLetter { partition } => {
            PartitionManagementAction::RemoveDriveLetter {
                partition: current(partition)?,
            }
        }
        PartitionManagementAction::SetMbrActive { partition, active } => {
            PartitionManagementAction::SetMbrActive {
                partition: current(partition)?,
                active: *active,
            }
        }
        PartitionManagementAction::CreateNtfs {
            offset_bytes,
            size_bytes,
            drive_letter,
            label,
            initialize_style,
        } => PartitionManagementAction::CreateNtfs {
            offset_bytes: *offset_bytes,
            size_bytes: *size_bytes,
            drive_letter: *drive_letter,
            label: label.clone(),
            initialize_style: *initialize_style,
        },
    })
}

pub fn execute_partition_management(
    request: &PartitionManagementRequest,
) -> Result<String, ExistingPartitionResizeError> {
    #[cfg(feature = "non-elevated-tests")]
    {
        let _ = request;
        Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
    }
    #[cfg(not(feature = "non-elevated-tests"))]
    {
        execute_partition_management_production(request)
    }
}

#[cfg(not(feature = "non-elevated-tests"))]
fn execute_partition_management_production(
    request: &PartitionManagementRequest,
) -> Result<String, ExistingPartitionResizeError> {
    let before = super::quick_partition::get_physical_disks();
    let disk = before
        .iter()
        .find(|disk| disk.disk_number == request.disk.disk_number)
        .ok_or(ExistingPartitionResizeError::DiskMissing(
            request.disk.disk_number,
        ))?;
    if DiskFingerprint::from(disk) != request.disk {
        return Err(ExistingPartitionResizeError::DiskChanged);
    }
    let expected_layout = request.disk.layout_snapshot.as_ref().ok_or_else(|| {
        ExistingPartitionResizeError::Inventory(
            "canonical physical-disk identity is unavailable; refresh and retry".into(),
        )
    })?;
    let running = lr_core::windows_storage::volume_identity(
        lr_core::windows_storage::current_windows_drive_letter().map_err(|error| {
            ExistingPartitionResizeError::Inventory(format!(
                "cannot identify the running Windows volume: {error}"
            ))
        })?,
    )
    .map_err(|error| ExistingPartitionResizeError::Inventory(error.to_string()))?;
    let mut guards = super::partition_map::GuardContext::current(&before);
    // 以卷的精确位置为准，不依赖磁盘列表里的盘符
    guards.running = Some((running.disk_number, running.offset_bytes));
    let operation_on_partition = |fingerprint: &DiskPartitionFingerprint| {
        disk.partitions
            .iter()
            .find(|partition| DiskPartitionFingerprint::from(*partition) == *fingerprint)
            .ok_or(ExistingPartitionResizeError::PartitionChanged)
    };
    let disk_number = disk.disk_number;
    let result = match &request.action {
        PartitionManagementAction::Delete { partition } => {
            let partition = operation_on_partition(partition)?;
            reject_guarded(&guards, disk_number, partition)?;
            lr_core::windows_storage::delete_partition_checked(
                disk_number,
                partition.offset_bytes,
                true,
                expected_layout,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            crate::tr!("分区已删除")
        }
        PartitionManagementAction::Format { partition, options } => {
            let partition = operation_on_partition(partition)?;
            reject_guarded(&guards, disk_number, partition)?;
            if partition.is_esp || partition.is_msr || partition.is_recovery {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "special partitions cannot be formatted from this tool".into(),
                ));
            }
            let letter = partition.drive_letter.ok_or_else(|| {
                ExistingPartitionResizeError::InvalidRequest(
                    "partition needs a drive letter before formatting".into(),
                )
            })?;
            let expected = lr_core::windows_storage::VolumeIdentity {
                disk_number,
                offset_bytes: partition.offset_bytes,
                extent_length_bytes: partition.size_bytes,
            };
            let stable = lr_core::windows_storage::stable_volume_identity(letter)
                .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            if !lr_core::windows_storage::same_volume_identity(stable.extent, expected) {
                return Err(ExistingPartitionResizeError::PartitionChanged);
            }
            lr_core::windows_storage::format_drive_with_options_stable_checked(
                letter, stable, options,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            crate::tr!("分区已格式化为 {}", options.file_system.name())
        }
        PartitionManagementAction::AssignDriveLetter {
            partition,
            drive_letter,
        } => {
            let partition = operation_on_partition(partition)?;
            reject_running_windows(disk_number, partition, running)?;
            if partition.drive_letter.is_some() {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "partition already has a drive letter".into(),
                ));
            }
            lr_core::windows_storage::assign_partition_drive_letter_checked(
                disk_number,
                partition.offset_bytes,
                *drive_letter,
                expected_layout,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            crate::tr!("已分配盘符 {}:", drive_letter)
        }
        PartitionManagementAction::RemoveDriveLetter { partition } => {
            let partition = operation_on_partition(partition)?;
            reject_running_windows(disk_number, partition, running)?;
            let letter = partition.drive_letter.ok_or_else(|| {
                ExistingPartitionResizeError::InvalidRequest("partition has no drive letter".into())
            })?;
            lr_core::windows_storage::remove_partition_drive_letter_checked(
                disk_number,
                partition.offset_bytes,
                letter,
                expected_layout,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            crate::tr!("已移除盘符 {}:", letter)
        }
        PartitionManagementAction::SetMbrActive { partition, active } => {
            let partition = operation_on_partition(partition)?;
            reject_running_windows(disk_number, partition, running)?;
            if disk.partition_style != PartitionStyle::MBR {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "active flags are available only on MBR disks".into(),
                ));
            }
            lr_core::windows_storage::set_mbr_active_checked(
                disk_number,
                partition.offset_bytes,
                *active,
                expected_layout,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            if *active {
                crate::tr!("已设为活动分区")
            } else {
                crate::tr!("已取消活动分区")
            }
        }
        PartitionManagementAction::CreateNtfs {
            offset_bytes,
            size_bytes,
            drive_letter,
            label,
            initialize_style,
        } => {
            if *size_bytes == 0 {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "unallocated extent is empty".into(),
                ));
            }
            let end = offset_bytes.checked_add(*size_bytes).ok_or_else(|| {
                ExistingPartitionResizeError::InvalidRequest("unallocated extent overflows".into())
            })?;
            if end > disk.size_bytes
                || disk.partitions.iter().any(|partition| {
                    let partition_end = partition.offset_bytes.saturating_add(partition.size_bytes);
                    *offset_bytes < partition_end && end > partition.offset_bytes
                })
            {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "requested extent is no longer unallocated".into(),
                ));
            }
            if let Some(style) = initialize_style {
                if disk.is_initialized || !disk.partitions.is_empty() {
                    return Err(ExistingPartitionResizeError::InvalidRequest(
                        "only an empty, uninitialized disk can be initialized".into(),
                    ));
                }
                let style = match style {
                    PartitionStyle::GPT => lr_core::windows_storage::DiskStyle::Gpt,
                    PartitionStyle::MBR => lr_core::windows_storage::DiskStyle::Mbr,
                    PartitionStyle::Unknown => {
                        return Err(ExistingPartitionResizeError::InvalidRequest(
                            "initialization style must be GPT or MBR".into(),
                        ));
                    }
                };
                lr_core::windows_storage::clean_and_initialize_checked(
                    disk_number,
                    expected_layout,
                    style,
                )
                .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            } else if !disk.is_initialized {
                return Err(ExistingPartitionResizeError::InvalidRequest(
                    "an uninitialized disk requires an explicit GPT or MBR choice".into(),
                ));
            }
            let create_layout = if initialize_style.is_some() {
                lr_core::windows_storage::disk_layout_snapshot(disk_number)
                    .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?
            } else {
                expected_layout.clone()
            };
            lr_core::windows_storage::create_partition_checked(
                &lr_core::windows_storage::CreatePartitionRequest {
                    disk_number,
                    offset_bytes: *offset_bytes,
                    size_bytes: *size_bytes,
                    kind: lr_core::windows_storage::PartitionKind::BasicData,
                    file_system: Some(lr_core::windows_storage::FileSystem::Ntfs),
                    label: label.clone(),
                    drive_letter: Some(*drive_letter),
                    active: false,
                    preserve_gpt_metadata: None,
                },
                &create_layout,
            )
            .map_err(|error| ExistingPartitionResizeError::Execution(error.to_string()))?;
            crate::tr!("已创建分区 {}:", drive_letter)
        }
    };
    verify_partition_management(request)?;
    Ok(result)
}

/// 删除、格式化：与分区图用同一条规则，执行前按最新的磁盘状态再判断一次
#[cfg(not(feature = "non-elevated-tests"))]
fn reject_guarded(
    guards: &super::partition_map::GuardContext,
    disk_number: u32,
    partition: &DiskPartitionInfo,
) -> Result<(), ExistingPartitionResizeError> {
    match super::partition_map::guard(guards, disk_number, partition) {
        Some(reason) => Err(ExistingPartitionResizeError::InvalidRequest(
            reason.message(),
        )),
        None => Ok(()),
    }
}

/// 盘符、活动标志：只保护正在运行的 Windows 所在分区
#[cfg(not(feature = "non-elevated-tests"))]
fn reject_running_windows(
    disk_number: u32,
    partition: &DiskPartitionInfo,
    running: lr_core::windows_storage::VolumeIdentity,
) -> Result<(), ExistingPartitionResizeError> {
    if disk_number == running.disk_number && partition.offset_bytes == running.offset_bytes {
        return Err(ExistingPartitionResizeError::InvalidRequest(
            super::partition_map::Guard::RunningWindows.message(),
        ));
    }
    Ok(())
}

#[cfg(not(feature = "non-elevated-tests"))]
fn verify_partition_management(
    request: &PartitionManagementRequest,
) -> Result<(), ExistingPartitionResizeError> {
    let after = super::quick_partition::get_physical_disks();
    let disk = after
        .iter()
        .find(|disk| disk.disk_number == request.disk.disk_number)
        .ok_or(ExistingPartitionResizeError::DiskMissing(
            request.disk.disk_number,
        ))?;
    let valid = match &request.action {
        PartitionManagementAction::Delete { partition } => !disk
            .partitions
            .iter()
            .any(|current| current.offset_bytes == partition.offset_bytes),
        PartitionManagementAction::Format { partition, options } => disk
            .partitions
            .iter()
            .find(|current| current.offset_bytes == partition.offset_bytes)
            .is_some_and(|current| {
                current
                    .file_system
                    .eq_ignore_ascii_case(options.file_system.name())
                    && current.label == options.label
            }),
        PartitionManagementAction::AssignDriveLetter {
            partition,
            drive_letter,
        } => disk
            .partitions
            .iter()
            .find(|current| current.offset_bytes == partition.offset_bytes)
            .is_some_and(|current| {
                current
                    .drive_letter
                    .is_some_and(|letter| letter.eq_ignore_ascii_case(drive_letter))
            }),
        PartitionManagementAction::RemoveDriveLetter { partition } => disk
            .partitions
            .iter()
            .find(|current| current.offset_bytes == partition.offset_bytes)
            .is_some_and(|current| current.drive_letter.is_none()),
        PartitionManagementAction::SetMbrActive { partition, active } => disk
            .partitions
            .iter()
            .find(|current| current.offset_bytes == partition.offset_bytes)
            .is_some_and(|current| current.is_active == *active),
        PartitionManagementAction::CreateNtfs {
            offset_bytes,
            size_bytes,
            drive_letter,
            label: _,
            initialize_style: _,
        } => disk
            .partitions
            .iter()
            .find(|current| current.offset_bytes == *offset_bytes)
            .is_some_and(|current| {
                current.size_bytes == *size_bytes
                    && current.file_system.eq_ignore_ascii_case("NTFS")
                    && current
                        .drive_letter
                        .is_some_and(|letter| letter.eq_ignore_ascii_case(drive_letter))
            }),
    };
    let style_valid = match &request.action {
        PartitionManagementAction::CreateNtfs {
            initialize_style: Some(expected),
            ..
        } => disk.partition_style == *expected,
        _ => true,
    };
    if valid && style_valid {
        Ok(())
    } else {
        Err(ExistingPartitionResizeError::Execution(
            "post-operation partition inventory does not match the requested state".into(),
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingPartitionResizeOutcome {
    pub message: String,
    pub new_size_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExistingPartitionResizeError {
    DevelopmentBuildDenied,
    InvalidRequest(String),
    Inventory(String),
    DiskMissing(u32),
    DiskChanged,
    PartitionMissing(u32),
    PartitionChanged,
    Execution(String),
}

impl std::fmt::Display for ExistingPartitionResizeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DevelopmentBuildDenied => formatter.write_str(
                "existing partition resize is disabled in non-elevated development builds",
            ),
            Self::InvalidRequest(detail) | Self::Inventory(detail) | Self::Execution(detail) => {
                formatter.write_str(detail)
            }
            Self::DiskMissing(number) => write!(formatter, "disk {number} is no longer present"),
            Self::DiskChanged => formatter.write_str(
                "the selected disk identity or partition layout changed; refresh and review again",
            ),
            Self::PartitionMissing(number) => {
                write!(formatter, "partition {number} is no longer present")
            }
            Self::PartitionChanged => formatter.write_str(
                "the selected partition drive letter, size, or used space changed; refresh and review again",
            ),
        }
    }
}

impl std::error::Error for ExistingPartitionResizeError {}

pub trait ExistingPartitionResizeInventory {
    fn enumerate(&mut self) -> Result<Vec<PhysicalDisk>, String>;
}

pub trait ExistingPartitionResizeRunner {
    fn run(&mut self, request: &ExistingPartitionResizeRequest) -> ResizePartitionResult;
}

/// Executes a resize only after a fresh inventory proves that the exact disk and partition are
/// unchanged and that the requested size still fits the adjacent unallocated range.
pub(crate) fn execute_existing_partition_resize_with_backends(
    request: &ExistingPartitionResizeRequest,
    system_drive: char,
    inventory: &mut dyn ExistingPartitionResizeInventory,
    runner: &mut dyn ExistingPartitionResizeRunner,
) -> Result<ExistingPartitionResizeOutcome, ExistingPartitionResizeError> {
    validate_resize_request_shape(request)?;
    let disks = inventory
        .enumerate()
        .map_err(ExistingPartitionResizeError::Inventory)?;
    let disk = disks
        .iter()
        .find(|disk| disk.disk_number == request.disk.disk_number)
        .ok_or(ExistingPartitionResizeError::DiskMissing(
            request.disk.disk_number,
        ))?;
    if DiskFingerprint::from(disk) != request.disk {
        return Err(ExistingPartitionResizeError::DiskChanged);
    }
    validate_resize_request_against_disk(request, disk, system_drive)?;
    if request.disk.layout_snapshot.is_none() {
        return Err(ExistingPartitionResizeError::Inventory(
            "canonical physical-disk identity is unavailable; refresh and retry".into(),
        ));
    }
    if request.new_size_mb > request.no_move_max_size_mb {
        return Err(ExistingPartitionResizeError::InvalidRequest(
            "this expansion requires the typed WinPE partition-move handoff".into(),
        ));
    }
    let result = runner.run(request);
    if !result.success {
        return Err(ExistingPartitionResizeError::Execution(result.message));
    }
    if result.new_size_mb != request.new_size_mb {
        return Err(ExistingPartitionResizeError::Execution(
            "resize runner reported an unexpected final size".into(),
        ));
    }
    Ok(ExistingPartitionResizeOutcome {
        message: result.message,
        new_size_mb: result.new_size_mb,
    })
}

/// Production wrapper. Development builds return before constructing an inventory or runner, so
/// tests and UI visual regression runs cannot reach host disk enumeration or storage writes.
pub fn execute_existing_partition_resize(
    request: &ExistingPartitionResizeRequest,
) -> Result<ExistingPartitionResizeOutcome, ExistingPartitionResizeError> {
    #[cfg(feature = "non-elevated-tests")]
    {
        let _ = request;
        Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
    }
    #[cfg(not(feature = "non-elevated-tests"))]
    {
        struct Inventory;
        impl ExistingPartitionResizeInventory for Inventory {
            fn enumerate(&mut self) -> Result<Vec<PhysicalDisk>, String> {
                Ok(super::quick_partition::get_physical_disks())
            }
        }
        struct Runner;
        impl ExistingPartitionResizeRunner for Runner {
            fn run(&mut self, request: &ExistingPartitionResizeRequest) -> ResizePartitionResult {
                super::quick_partition::resize_existing_partition(
                    request.disk.disk_number,
                    request.partition_number,
                    Some(request.drive_letter),
                    request.current_size_mb,
                    request.new_size_mb,
                    request.used_size_mb,
                )
            }
        }
        let system_drive =
            lr_core::windows_storage::current_windows_drive_letter().map_err(|error| {
                ExistingPartitionResizeError::Inventory(format!(
                    "cannot identify the running Windows volume: {error}"
                ))
            })?;
        execute_existing_partition_resize_with_backends(
            request,
            system_drive,
            &mut Inventory,
            &mut Runner,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorRow {
    Existing(usize),
    Planned(usize),
}

#[derive(Clone, Debug)]
pub struct QuickPartitionDialogState {
    pub loading: bool,
    pub disks: Vec<PhysicalDisk>,
    pub selected_disk_number: Option<u32>,
    pub partition_style: PartitionStyle,
    pub recommended_style: PartitionStyle,
    pub planned: Vec<PartitionLayout>,
    pub selected_row: Option<EditorRow>,
    pub resize_size_text: String,
    pub message: String,
    used_drive_letters: Vec<char>,
    system_drive: char,
}

impl QuickPartitionDialogState {
    pub fn new(
        recommended_style: PartitionStyle,
        used_drive_letters: Vec<char>,
        system_drive: char,
    ) -> Self {
        let recommended_style = normalize_style(recommended_style);
        Self {
            loading: true,
            disks: Vec::new(),
            selected_disk_number: None,
            partition_style: recommended_style,
            recommended_style,
            planned: Vec::new(),
            selected_row: None,
            resize_size_text: String::new(),
            message: crate::tr!("正在加载磁盘列表..."),
            used_drive_letters: used_drive_letters
                .into_iter()
                .map(|letter| letter.to_ascii_uppercase())
                .collect(),
            system_drive: system_drive.to_ascii_uppercase(),
        }
    }

    pub fn begin_refresh(&mut self) {
        self.loading = true;
        self.disks.clear();
        self.selected_disk_number = None;
        self.planned.clear();
        self.clear_row_selection();
        self.message = crate::tr!("正在加载磁盘列表...");
    }

    pub fn apply_inventory(&mut self, result: Result<Vec<PhysicalDisk>, String>) {
        self.loading = false;
        match result {
            Ok(mut disks) => {
                disks.sort_by_key(|disk| disk.disk_number);
                disks.dedup_by_key(|disk| disk.disk_number);
                self.disks = disks;
                self.selected_disk_number = None;
                self.planned.clear();
                self.clear_row_selection();
                // 只有一块磁盘时选它；否则先选 Windows 所在的磁盘
                let number = match self.disks.as_slice() {
                    [only] => Some(only.disk_number),
                    disks => super::partition_map::running_partition(disks, self.system_drive)
                        .map(|(number, _)| number),
                };
                if number.is_some() {
                    self.select_disk(number);
                }
                self.message = if self.disks.is_empty() {
                    crate::tr!("未检测到物理磁盘")
                } else {
                    String::new()
                };
            }
            Err(error) => {
                self.disks.clear();
                self.selected_disk_number = None;
                self.planned.clear();
                self.clear_row_selection();
                self.message = crate::tr!("加载失败：{}", error);
            }
        }
    }

    pub fn selected_disk(&self) -> Option<&PhysicalDisk> {
        let number = self.selected_disk_number?;
        self.disks.iter().find(|disk| disk.disk_number == number)
    }

    pub fn select_disk(&mut self, disk_number: Option<u32>) {
        self.selected_disk_number =
            disk_number.filter(|number| self.disks.iter().any(|disk| disk.disk_number == *number));
        self.planned.clear();
        self.clear_row_selection();
        self.partition_style = self
            .selected_disk()
            .filter(|disk| disk.is_initialized)
            .map_or(self.recommended_style, |disk| {
                normalize_style(disk.partition_style)
            });
        self.message.clear();
    }

    pub fn set_partition_style(&mut self, style: PartitionStyle) {
        self.partition_style = normalize_style(style);
        if self.partition_style == PartitionStyle::MBR {
            let removed_esp = self.planned.iter().any(|layout| layout.is_esp);
            self.planned.retain(|layout| !layout.is_esp);
            if removed_esp {
                self.clear_row_selection();
            }
        }
        self.message.clear();
    }

    pub fn rows(&self) -> impl Iterator<Item = EditorRow> + '_ {
        let existing = self
            .selected_disk()
            .into_iter()
            .flat_map(|disk| (0..disk.partitions.len()).map(EditorRow::Existing));
        existing.chain((0..self.planned.len()).map(EditorRow::Planned))
    }

    pub fn select_row(&mut self, row: Option<EditorRow>) {
        self.selected_row = row.filter(|row| self.row_exists(*row));
        self.resize_size_text = self
            .selected_row
            .and_then(|row| self.row_size_gb(row))
            .map(|size| format!("{size:.1}"))
            .unwrap_or_default();
        self.message.clear();
    }

    pub fn add_data_partition(&mut self) -> bool {
        let Some(disk) = self.selected_disk().cloned() else {
            self.message = crate::tr!("请先选择要分区的磁盘");
            return false;
        };
        let drive_letter = self.plan_drive_letters().into_iter().next();
        let available = self.unallocated_gb(&disk);
        if available >= 1.0 {
            self.planned.push(PartitionLayout {
                size_gb: round_tenth(available),
                drive_letter,
                label: String::new(),
                is_esp: false,
                file_system: "NTFS".into(),
            });
            self.select_row(Some(EditorRow::Planned(self.planned.len() - 1)));
            return true;
        }
        if let Some(index) = self
            .planned
            .iter()
            .rposition(|layout| !layout.is_esp && layout.size_gb >= 2.0)
        {
            let original = self.planned[index].size_gb;
            let split = ((original / 5.0) * 10.0).floor() / 10.0;
            if split >= 1.0 {
                self.planned[index].size_gb = round_tenth(original - split);
                self.planned.push(PartitionLayout {
                    size_gb: split,
                    drive_letter,
                    label: String::new(),
                    is_esp: false,
                    file_system: "NTFS".into(),
                });
                self.select_row(Some(EditorRow::Planned(self.planned.len() - 1)));
                return true;
            }
        }
        self.message = crate::tr!("无法创建新分区：没有足够的可用空间");
        false
    }

    pub fn add_esp_partition(&mut self) -> bool {
        if self.partition_style != PartitionStyle::GPT {
            self.message = crate::tr!("ESP 分区仅适用于 GPT 分区表");
            return false;
        }
        let Some(disk) = self.selected_disk().cloned() else {
            self.message = crate::tr!("请先选择要分区的磁盘");
            return false;
        };
        if self.planned.iter().any(|layout| layout.is_esp) {
            self.message = crate::tr!("已存在 ESP 分区");
            return false;
        }
        if self.unallocated_gb(&disk) < ESP_SIZE_GB {
            let Some(index) = self
                .planned
                .iter()
                .position(|layout| !layout.is_esp && layout.size_gb > ESP_SIZE_GB + 1.0)
            else {
                self.message = crate::tr!("无法创建 ESP 分区：没有足够的可用空间");
                return false;
            };
            self.planned[index].size_gb -= ESP_SIZE_GB;
        }
        self.planned.insert(
            0,
            PartitionLayout {
                size_gb: ESP_SIZE_GB,
                drive_letter: None,
                label: "EFI".into(),
                is_esp: true,
                file_system: "FAT32".into(),
            },
        );
        self.select_row(Some(EditorRow::Planned(0)));
        true
    }

    pub fn delete_selected(&mut self) -> bool {
        match self.selected_row {
            Some(EditorRow::Planned(index)) if index < self.planned.len() => {
                self.planned.remove(index);
                self.clear_row_selection();
                true
            }
            Some(EditorRow::Existing(_)) => {
                self.message = crate::tr!("无法删除已有分区，一键分区会清除整个磁盘");
                false
            }
            _ => false,
        }
    }

    pub fn apply_resize_text(&mut self) -> Result<Option<ExistingPartitionResizeRequest>, String> {
        let size = self
            .resize_size_text
            .trim()
            .parse::<f64>()
            .map_err(|_| crate::tr!("请输入有效的数字"))?;
        let row = self.selected_row.ok_or_else(|| crate::tr!("未选择分区"))?;
        match row {
            EditorRow::Planned(index) => {
                let max = self.max_planned_size(index)?;
                if !(0.5..=max).contains(&size) {
                    return Err(crate::tr!(
                        "大小必须在 0.5 GB 到 {} GB 之间",
                        format!("{max:.1}")
                    ));
                }
                self.planned[index].size_gb = size;
                self.message.clear();
                Ok(None)
            }
            EditorRow::Existing(index) => self.existing_resize_request(index, size).map(Some),
        }
    }

    pub fn quick_partition_request(&self) -> Result<QuickPartitionRequest, String> {
        let disk = self
            .selected_disk()
            .ok_or_else(|| crate::tr!("请先选择要分区的磁盘"))?;
        if self.planned.is_empty() {
            return Err(crate::tr!("请至少添加一个新分区"));
        }
        let request = QuickPartitionRequest {
            disk: DiskFingerprint::from(disk),
            partition_style: self.partition_style,
            layouts: self.planned.clone(),
        };
        validate_request(&request).map_err(localize_plan_error)?;
        Ok(request)
    }

    pub fn available_drive_letters(&self) -> Vec<char> {
        let used = self.used_letters_for_selected_disk();
        ('C'..='Z')
            .filter(|letter| !used.contains(letter))
            .collect()
    }

    /// 规划整盘重新分区时可用的盘符：这个磁盘上现有分区的盘符会空出来
    pub fn plan_drive_letters(&self) -> Vec<char> {
        let released: Vec<char> = self
            .selected_disk()
            .map(|disk| {
                disk.partitions
                    .iter()
                    .filter_map(|partition| partition.drive_letter)
                    .map(|letter| letter.to_ascii_uppercase())
                    .collect()
            })
            .unwrap_or_default();
        let planned: Vec<char> = self
            .planned
            .iter()
            .filter_map(|layout| layout.drive_letter)
            .collect();
        ('C'..='Z')
            .filter(|letter| {
                !planned.contains(letter)
                    && (released.contains(letter)
                        || !self
                            .used_drive_letters
                            .iter()
                            .any(|used| used.eq_ignore_ascii_case(letter)))
            })
            .collect()
    }

    /// 已有分区不移动其他分区时可以调整到的大小（GB）；不能调整时返回 None
    pub fn resize_range(&self, index: usize) -> Option<(f64, f64)> {
        let disk = self.selected_disk()?;
        let partition = disk.partitions.get(index)?;
        validate_existing_resize_target(partition, self.system_drive).ok()?;
        let min = (partition.used_gb() + 0.1).max(0.5);
        let max = bytes_to_mib(partition.size_bytes.saturating_add(
            get_unallocated_space_after_partition_bytes_with_disk(disk, partition.partition_number),
        )) as f64
            / 1024.0;
        Some((min, (max * 10.0).floor() / 10.0))
    }

    pub fn running_windows_drive(&self) -> char {
        self.system_drive
    }

    pub fn existing_resize_request_mb(
        &self,
        index: usize,
        new_size_mb: u64,
    ) -> Result<ExistingPartitionResizeRequest, String> {
        self.existing_resize_request(index, new_size_mb as f64 / 1024.0)
    }

    pub fn adjacent_transfer_request_mb(
        &self,
        left_index: usize,
        right_index: usize,
        left_new_size_mb: u64,
    ) -> Result<AdjacentPartitionTransferRequest, String> {
        let disk = self
            .selected_disk()
            .ok_or_else(|| crate::tr!("请先选择要分区的磁盘"))?;
        let left = disk
            .partitions
            .get(left_index)
            .ok_or_else(|| crate::tr!("分区信息不可用"))?;
        let right = disk
            .partitions
            .get(right_index)
            .ok_or_else(|| crate::tr!("分区信息不可用"))?;
        self.adjacent_transfer_request_from_current_sizes_mb(
            left_index,
            right_index,
            bytes_to_mib(left.size_bytes),
            bytes_to_mib(right.size_bytes),
            left_new_size_mb,
        )
    }

    pub fn adjacent_transfer_request_from_current_sizes_mb(
        &self,
        left_index: usize,
        right_index: usize,
        left_current_size_mb: u64,
        right_current_size_mb: u64,
        left_new_size_mb: u64,
    ) -> Result<AdjacentPartitionTransferRequest, String> {
        let disk = self
            .selected_disk()
            .ok_or_else(|| crate::tr!("请先选择要分区的磁盘"))?;
        if right_index != left_index.saturating_add(1) {
            return Err(crate::tr!("相邻分区信息不可用"));
        }
        let left = disk
            .partitions
            .get(left_index)
            .ok_or_else(|| crate::tr!("分区信息不可用"))?;
        let right = disk
            .partitions
            .get(right_index)
            .ok_or_else(|| crate::tr!("分区信息不可用"))?;
        validate_existing_resize_target(left, self.system_drive)?;
        validate_existing_resize_target(right, self.system_drive)?;
        let left_end = left.offset_bytes.saturating_add(left.size_bytes);
        if right.offset_bytes != left_end {
            return Err(crate::tr!("只能在两个紧邻分区之间转移空间"));
        }
        let total_size_mb = left_current_size_mb.saturating_add(right_current_size_mb);
        if left_new_size_mb == left_current_size_mb || left_new_size_mb >= total_size_mb {
            return Err(crate::tr!("分区大小没有变化"));
        }
        let right_new_size_mb = total_size_mb - left_new_size_mb;
        let left_minimum = bytes_to_mib(left.used_bytes).saturating_add(100);
        let right_minimum = bytes_to_mib(right.used_bytes).saturating_add(100);
        if left_new_size_mb < left_minimum || right_new_size_mb < right_minimum {
            return Err(crate::tr!("调整后的分区空间不足以容纳现有数据"));
        }
        Ok(AdjacentPartitionTransferRequest {
            disk: DiskFingerprint::from(disk),
            left_partition: DiskPartitionFingerprint::from(left),
            left_drive_letter: left.drive_letter.expect("validated drive letter"),
            left_current_size_mb,
            left_new_size_mb,
            left_used_size_mb: bytes_to_mib(left.used_bytes),
            right_partition: DiskPartitionFingerprint::from(right),
            right_drive_letter: right.drive_letter.expect("validated drive letter"),
            right_current_size_mb,
            right_new_size_mb,
            right_used_size_mb: bytes_to_mib(right.used_bytes),
        })
    }

    fn existing_resize_request(
        &self,
        index: usize,
        new_size_gb: f64,
    ) -> Result<ExistingPartitionResizeRequest, String> {
        let disk = self
            .selected_disk()
            .ok_or_else(|| crate::tr!("请先选择要分区的磁盘"))?;
        let partition = disk
            .partitions
            .get(index)
            .ok_or_else(|| crate::tr!("分区信息不可用"))?;
        validate_existing_resize_target(partition, self.system_drive)?;
        let min = (partition.used_gb() + 0.1).max(0.5);
        let current_size_mb = bytes_to_mib(partition.size_bytes);
        let no_move_max_size_mb = bytes_to_mib(partition.size_bytes.saturating_add(
            get_unallocated_space_after_partition_bytes_with_disk(disk, partition.partition_number),
        ));
        let move_max_size_mb = no_move_max_size_mb.saturating_add(
            following_partition_reclaimable_mib(disk, partition, self.system_drive),
        );
        let max = move_max_size_mb as f64 / 1024.0;
        if new_size_gb < min || new_size_gb > max {
            return Err(crate::tr!(
                "大小必须在 {} GB 到 {} GB 之间",
                format!("{min:.1}"),
                format!("{max:.1}")
            ));
        }
        Ok(ExistingPartitionResizeRequest {
            disk: DiskFingerprint::from(disk),
            partition_number: partition.partition_number,
            drive_letter: partition.drive_letter.expect("validated drive letter"),
            current_size_mb,
            new_size_mb: gib_to_mib(new_size_gb),
            used_size_mb: bytes_to_mib(partition.used_bytes),
            no_move_max_size_mb,
            move_max_size_mb,
        })
    }

    fn max_planned_size(&self, index: usize) -> Result<f64, String> {
        if index >= self.planned.len() {
            return Err(crate::tr!("分区信息不可用"));
        }
        let disk = self
            .selected_disk()
            .ok_or_else(|| crate::tr!("请先选择要分区的磁盘"))?;
        let other: f64 = self
            .planned
            .iter()
            .enumerate()
            .filter(|(current, _)| *current != index)
            .map(|(_, layout)| layout.size_gb)
            .sum();
        // 开始时整个磁盘都会清空，现有分区不占规划的空间
        Ok((disk.size_gb() - other).max(0.0))
    }

    fn unallocated_gb(&self, disk: &PhysicalDisk) -> f64 {
        let planned: f64 = self.planned.iter().map(|layout| layout.size_gb).sum();
        (disk.size_gb() - planned).max(0.0)
    }

    fn used_letters_for_selected_disk(&self) -> Vec<char> {
        let mut used = self.used_drive_letters.clone();
        if let Some(disk) = self.selected_disk() {
            used.extend(
                disk.partitions
                    .iter()
                    .filter_map(|partition| partition.drive_letter),
            );
        }
        used.extend(self.planned.iter().filter_map(|layout| layout.drive_letter));
        used.into_iter()
            .map(|letter| letter.to_ascii_uppercase())
            .collect()
    }

    fn row_exists(&self, row: EditorRow) -> bool {
        match row {
            EditorRow::Existing(index) => self
                .selected_disk()
                .is_some_and(|disk| index < disk.partitions.len()),
            EditorRow::Planned(index) => index < self.planned.len(),
        }
    }

    fn row_size_gb(&self, row: EditorRow) -> Option<f64> {
        match row {
            EditorRow::Existing(index) => self
                .selected_disk()?
                .partitions
                .get(index)
                .map(DiskPartitionInfo::size_gb),
            EditorRow::Planned(index) => self.planned.get(index).map(|layout| layout.size_gb),
        }
    }

    fn clear_row_selection(&mut self) {
        self.selected_row = None;
        self.resize_size_text.clear();
    }
}

fn validate_resize_request_shape(
    request: &ExistingPartitionResizeRequest,
) -> Result<(), ExistingPartitionResizeError> {
    if request.disk.size_bytes == 0 {
        return Err(invalid_resize("selected disk reports zero capacity"));
    }
    if request.partition_number == 0 {
        return Err(invalid_resize("partition number must be non-zero"));
    }
    if !request.drive_letter.is_ascii_alphabetic() {
        return Err(invalid_resize("drive letter must be an ASCII letter"));
    }
    if request.current_size_mb == 0 || request.new_size_mb == 0 {
        return Err(invalid_resize("partition sizes must be non-zero"));
    }
    if request.used_size_mb > request.current_size_mb {
        return Err(invalid_resize(
            "used space cannot exceed the current partition size",
        ));
    }
    let minimum = request.used_size_mb.saturating_add(100);
    if request.new_size_mb < minimum {
        return Err(invalid_resize(format!(
            "target size must be at least {minimum} MiB"
        )));
    }
    if request.no_move_max_size_mb < request.current_size_mb
        || request.move_max_size_mb < request.no_move_max_size_mb
        || request.new_size_mb > request.move_max_size_mb
    {
        return Err(invalid_resize("partition move limits are inconsistent"));
    }
    Ok(())
}

fn validate_resize_request_against_disk(
    request: &ExistingPartitionResizeRequest,
    disk: &PhysicalDisk,
    system_drive: char,
) -> Result<(), ExistingPartitionResizeError> {
    let partition = disk
        .partitions
        .iter()
        .find(|partition| partition.partition_number == request.partition_number)
        .ok_or(ExistingPartitionResizeError::PartitionMissing(
            request.partition_number,
        ))?;
    let current_size_mb = bytes_to_mib(partition.size_bytes);
    let used_size_mb = bytes_to_mib(partition.used_bytes);
    if partition
        .drive_letter
        .map(|letter| letter.to_ascii_uppercase())
        != Some(request.drive_letter.to_ascii_uppercase())
        || current_size_mb != request.current_size_mb
        || used_size_mb != request.used_size_mb
    {
        return Err(ExistingPartitionResizeError::PartitionChanged);
    }
    validate_existing_resize_target(partition, system_drive)
        .map_err(ExistingPartitionResizeError::InvalidRequest)?;
    let no_move_maximum = bytes_to_mib(partition.size_bytes.saturating_add(
        get_unallocated_space_after_partition_bytes_with_disk(disk, request.partition_number),
    ));
    let maximum = no_move_maximum.saturating_add(following_partition_reclaimable_mib(
        disk,
        partition,
        system_drive,
    ));
    if request.no_move_max_size_mb != no_move_maximum || request.move_max_size_mb != maximum {
        return Err(ExistingPartitionResizeError::DiskChanged);
    }
    if request.new_size_mb > maximum {
        return Err(invalid_resize(format!(
            "target size exceeds the current adjacent limit of {maximum} MiB"
        )));
    }
    Ok(())
}

fn following_partition_reclaimable_mib(
    disk: &PhysicalDisk,
    target: &DiskPartitionInfo,
    system_drive: char,
) -> u64 {
    let target_end = target.offset_bytes.saturating_add(target.size_bytes);
    let Some(next) = disk
        .partitions
        .iter()
        .filter(|partition| partition.offset_bytes >= target_end)
        .min_by_key(|partition| partition.offset_bytes)
    else {
        return 0;
    };
    if validate_existing_resize_target(next, system_drive).is_err() {
        return 0;
    }
    bytes_to_mib(
        next.size_bytes
            .saturating_sub(next.used_bytes.saturating_add(100 * 1024 * 1024)),
    )
}

fn validate_existing_resize_target(
    partition: &DiskPartitionInfo,
    system_drive: char,
) -> Result<(), String> {
    if partition.is_esp {
        return Err(crate::tr!("ESP分区不支持调整大小"));
    }
    if partition.is_msr {
        return Err(crate::tr!("MSR分区不支持调整大小"));
    }
    if partition.is_recovery {
        return Err(crate::tr!("恢复分区不支持调整大小"));
    }
    let letter = partition
        .drive_letter
        .ok_or_else(|| crate::tr!("分区没有盘符，无法调整大小"))?;
    if letter.eq_ignore_ascii_case(&system_drive) {
        return Err(crate::tr!("无法调整当前系统分区大小"));
    }
    if !partition.file_system.trim().eq_ignore_ascii_case("NTFS") {
        return Err(crate::tr!("仅支持调整 NTFS 分区大小"));
    }
    Ok(())
}

fn localize_plan_error(error: QuickPartitionError) -> String {
    match error {
        QuickPartitionError::InvalidPlan(detail) => crate::tr!("分区规划无效：{}", detail),
        other => other.to_string(),
    }
}

fn normalize_style(style: PartitionStyle) -> PartitionStyle {
    match style {
        PartitionStyle::MBR => PartitionStyle::MBR,
        _ => PartitionStyle::GPT,
    }
}

fn round_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn gib_to_mib(value: f64) -> u64 {
    (value * 1024.0).round().max(0.0) as u64
}

fn bytes_to_mib(value: u64) -> u64 {
    value / 1024 / 1024
}

fn invalid_resize(detail: impl Into<String>) -> ExistingPartitionResizeError {
    ExistingPartitionResizeError::InvalidRequest(detail.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    fn disk(number: u32, initialized: bool, style: PartitionStyle) -> PhysicalDisk {
        PhysicalDisk {
            disk_number: number,
            size_bytes: 100 * GIB as u64,
            model: format!("Test Disk {number}"),
            partition_style: style,
            is_initialized: initialized,
            partitions: Vec::new(),
            unallocated_bytes: 100 * GIB as u64,
        }
    }

    fn resizable_disk() -> PhysicalDisk {
        let mut value = disk(5, true, PartitionStyle::GPT);
        value.partitions.push(DiskPartitionInfo {
            partition_number: 7,
            size_bytes: 50 * GIB as u64,
            offset_bytes: 1024 * 1024,
            drive_letter: Some('D'),
            label: "Data".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "basic".into(),
            used_bytes: 10 * GIB as u64,
            free_bytes: 40 * GIB as u64,
            is_active: false,
        });
        value.unallocated_bytes = 50 * GIB as u64;
        value
    }

    fn resize_request() -> ExistingPartitionResizeRequest {
        let disk = resizable_disk();
        ExistingPartitionResizeRequest {
            disk: DiskFingerprint::from(&disk),
            partition_number: 7,
            drive_letter: 'D',
            current_size_mb: 50 * 1024,
            new_size_mb: 40 * 1024,
            used_size_mb: 10 * 1024,
            no_move_max_size_mb: 100 * 1024 - 1,
            move_max_size_mb: 100 * 1024 - 1,
        }
    }

    struct Inventory(Result<Vec<PhysicalDisk>, String>);

    impl ExistingPartitionResizeInventory for Inventory {
        fn enumerate(&mut self) -> Result<Vec<PhysicalDisk>, String> {
            self.0.clone()
        }
    }

    struct Runner {
        calls: usize,
        result: ResizePartitionResult,
    }

    impl ExistingPartitionResizeRunner for Runner {
        fn run(&mut self, _request: &ExistingPartitionResizeRequest) -> ResizePartitionResult {
            self.calls += 1;
            self.result.clone()
        }
    }

    fn runner() -> Runner {
        Runner {
            calls: 0,
            result: ResizePartitionResult {
                success: true,
                message: "resized".into(),
                new_size_mb: 40 * 1024,
            },
        }
    }

    #[test]
    fn one_disk_is_auto_selected_without_inventing_a_layout() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec!['C'], 'C');
        state.apply_inventory(Ok(vec![disk(2, false, PartitionStyle::Unknown)]));
        assert_eq!(state.selected_disk_number, Some(2));
        assert_eq!(state.partition_style, PartitionStyle::GPT);
        assert!(state.planned.is_empty());
    }

    #[test]
    fn initialized_disk_keeps_its_style_and_mbr_removes_only_planned_esp() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![disk(1, true, PartitionStyle::MBR)]));
        assert_eq!(state.partition_style, PartitionStyle::MBR);
        state.set_partition_style(PartitionStyle::GPT);
        assert!(state.add_esp_partition());
        assert!(state.add_data_partition());
        state.set_partition_style(PartitionStyle::MBR);
        assert_eq!(state.planned.len(), 1);
        assert!(!state.planned[0].is_esp);
    }

    #[test]
    fn data_partition_restores_legacy_default_letter_size_label_and_file_system() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec!['C', 'D'], 'C');
        state.apply_inventory(Ok(vec![disk(3, false, PartitionStyle::Unknown)]));
        assert!(state.add_data_partition());
        let layout = &state.planned[0];
        assert_eq!(layout.size_gb, 100.0);
        assert_eq!(layout.drive_letter, Some('E'));
        assert_eq!(layout.label, "");
        assert_eq!(layout.file_system, "NTFS");
    }

    #[test]
    fn adding_second_partition_splits_the_last_new_data_partition_like_legacy_ui() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![disk(3, false, PartitionStyle::Unknown)]));
        assert!(state.add_data_partition());
        assert!(state.add_data_partition());
        assert_eq!(state.planned[0].size_gb, 80.0);
        assert_eq!(state.planned[1].size_gb, 20.0);
    }

    #[test]
    fn request_contains_only_new_rows_and_the_complete_disk_fingerprint() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        let mut selected = disk(4, true, PartitionStyle::GPT);
        selected.partitions.push(DiskPartitionInfo {
            partition_number: 1,
            size_bytes: 20 * GIB as u64,
            offset_bytes: 1024 * 1024,
            drive_letter: Some('D'),
            label: "Old".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "basic".into(),
            used_bytes: 5 * GIB as u64,
            free_bytes: 15 * GIB as u64,
            is_active: false,
        });
        state.apply_inventory(Ok(vec![selected]));
        assert!(state.add_data_partition());
        let request = state.quick_partition_request().unwrap();
        assert_eq!(request.disk.partitions.len(), 1);
        assert_eq!(request.layouts.len(), 1);
        // 开始时整个磁盘都会清空：原来 20 GB 的分区不占规划的空间，盘符也可以重新使用
        assert_eq!(request.layouts[0].size_gb, 100.0);
        assert!(state.plan_drive_letters().contains(&'D'));
    }

    #[test]
    fn existing_resize_is_typed_and_never_changes_editor_inventory() {
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![resizable_disk()]));
        state.select_row(Some(EditorRow::Existing(0)));
        state.resize_size_text = "40".into();
        let request = state.apply_resize_text().unwrap().unwrap();
        assert_eq!(request.disk.disk_number, 5);
        assert_eq!(request.partition_number, 7);
        assert_eq!(request.new_size_mb, 40 * 1024);
        assert_eq!(state.selected_disk().unwrap().partitions[0].size_gb(), 50.0);
    }

    #[test]
    fn resize_to_end_of_unallocated_extent_keeps_combined_byte_precision() {
        const MIB: u64 = 1024 * 1024;
        let mut value = disk(9, true, PartitionStyle::GPT);
        value.size_bytes = 602 * MIB;
        value.partitions = vec![DiskPartitionInfo {
            partition_number: 1,
            size_bytes: 600 * MIB + MIB / 2,
            offset_bytes: MIB,
            drive_letter: Some('D'),
            label: "Data".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "basic".into(),
            used_bytes: 100 * MIB,
            free_bytes: 500 * MIB + MIB / 2,
            is_active: false,
        }];
        value.unallocated_bytes = MIB / 2;
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![value]));

        let request = state.existing_resize_request_mb(0, 601).unwrap();
        assert_eq!(request.current_size_mb, 600);
        assert_eq!(request.no_move_max_size_mb, 601);
        assert_eq!(request.new_size_mb, 601);
    }

    #[test]
    fn adjacent_data_volume_contributes_a_pe_move_expansion_range() {
        let mut value = disk(8, true, PartitionStyle::GPT);
        value.size_bytes = 700 * GIB as u64;
        value.partitions = vec![
            DiskPartitionInfo {
                partition_number: 1,
                size_bytes: 200 * GIB as u64,
                offset_bytes: GIB as u64,
                drive_letter: Some('D'),
                label: "Data".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 100 * GIB as u64,
                free_bytes: 100 * GIB as u64,
                is_active: false,
            },
            DiskPartitionInfo {
                partition_number: 2,
                size_bytes: 400 * GIB as u64,
                offset_bytes: 201 * GIB as u64,
                drive_letter: Some('E'),
                label: "More data".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 150 * GIB as u64,
                free_bytes: 250 * GIB as u64,
                is_active: false,
            },
        ];
        value.unallocated_bytes = 99 * GIB as u64;
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![value]));
        state.select_row(Some(EditorRow::Existing(0)));
        let request = state.existing_resize_request_mb(0, 300 * 1024).unwrap();
        assert_eq!(request.no_move_max_size_mb, 200 * 1024);
        assert!(request.move_max_size_mb >= 300 * 1024);
        assert!(request.new_size_mb > request.no_move_max_size_mb);
    }

    #[test]
    fn adjacent_transfer_preserves_total_capacity_and_binds_both_partitions() {
        let mut value = disk(8, true, PartitionStyle::GPT);
        value.size_bytes = 601 * GIB as u64;
        value.partitions = vec![
            DiskPartitionInfo {
                partition_number: 1,
                size_bytes: 200 * GIB as u64,
                offset_bytes: GIB as u64,
                drive_letter: Some('D'),
                label: "Data".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 100 * GIB as u64,
                free_bytes: 100 * GIB as u64,
                is_active: false,
            },
            DiskPartitionInfo {
                partition_number: 2,
                size_bytes: 400 * GIB as u64,
                offset_bytes: 201 * GIB as u64,
                drive_letter: Some('E'),
                label: "More data".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 150 * GIB as u64,
                free_bytes: 250 * GIB as u64,
                is_active: false,
            },
        ];
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![value]));
        let request = state
            .adjacent_transfer_request_mb(0, 1, 150 * 1024)
            .unwrap();
        assert_eq!(request.left_new_size_mb, 150 * 1024);
        assert_eq!(request.right_new_size_mb, 450 * 1024);
        assert_eq!(
            request.left_new_size_mb + request.right_new_size_mb,
            request.left_current_size_mb + request.right_current_size_mb
        );
        assert_eq!(request.left_partition.partition_number, 1);
        assert_eq!(request.right_partition.partition_number, 2);
    }

    #[test]
    fn adjacent_transfer_rejects_a_gap_between_partitions() {
        let mut value = resizable_disk();
        let mut second = value.partitions[0].clone();
        second.partition_number = 8;
        second.drive_letter = Some('E');
        second.offset_bytes = value.partitions[0]
            .offset_bytes
            .saturating_add(value.partitions[0].size_bytes)
            .saturating_add(GIB as u64);
        value.partitions.push(second);
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![value]));
        assert!(state.adjacent_transfer_request_mb(0, 1, 40 * 1024).is_err());
    }

    fn compound_transfer_operations() -> Vec<PendingPartitionOperation> {
        let mut value = disk(9, true, PartitionStyle::GPT);
        value.size_bytes = 300 * GIB as u64 + 1024 * 1024;
        value.partitions = vec![
            DiskPartitionInfo {
                partition_number: 1,
                size_bytes: 100 * GIB as u64,
                offset_bytes: 1024 * 1024,
                drive_letter: Some('D'),
                label: "D".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 20 * GIB as u64,
                free_bytes: 80 * GIB as u64,
                is_active: false,
            },
            DiskPartitionInfo {
                partition_number: 2,
                size_bytes: 100 * GIB as u64,
                offset_bytes: 100 * GIB as u64 + 1024 * 1024,
                drive_letter: Some('E'),
                label: "E".into(),
                file_system: "NTFS".into(),
                is_esp: false,
                is_msr: false,
                is_recovery: false,
                partition_type: "basic".into(),
                used_bytes: 20 * GIB as u64,
                free_bytes: 80 * GIB as u64,
                is_active: false,
            },
        ];
        value.unallocated_bytes = 100 * GIB as u64;
        let resize = ExistingPartitionResizeRequest {
            disk: DiskFingerprint::from(&value),
            partition_number: 2,
            drive_letter: 'E',
            current_size_mb: 100 * 1024,
            new_size_mb: 200 * 1024,
            used_size_mb: 20 * 1024,
            no_move_max_size_mb: 200 * 1024,
            move_max_size_mb: 200 * 1024,
        };
        let mut state = QuickPartitionDialogState::new(PartitionStyle::GPT, vec![], 'C');
        state.apply_inventory(Ok(vec![value]));
        let transfer = state
            .adjacent_transfer_request_from_current_sizes_mb(
                0,
                1,
                100 * 1024,
                200 * 1024,
                150 * 1024,
            )
            .unwrap();
        vec![
            PendingPartitionOperation::Resize(resize),
            PendingPartitionOperation::Transfer(transfer),
        ]
    }

    #[test]
    fn compound_transfer_preserves_the_expanded_pair_total() {
        let operations = compound_transfer_operations();
        let transfer = compound_offline_transfer_preview(&operations).unwrap();
        assert_eq!(transfer.left_current_size_mb, 100 * 1024);
        assert_eq!(transfer.right_current_size_mb, 200 * 1024);
        assert_eq!(transfer.left_new_size_mb, 150 * 1024);
        assert_eq!(transfer.right_new_size_mb, 150 * 1024);
        assert_eq!(
            transfer.left_new_size_mb + transfer.right_new_size_mb,
            300 * 1024
        );
    }

    #[test]
    fn compound_transfer_preserves_a_partially_consumed_trailing_extent() {
        let mut operations = compound_transfer_operations();
        let PendingPartitionOperation::Resize(resize) = &mut operations[0] else {
            unreachable!()
        };
        resize.new_size_mb = 150 * 1024;
        let PendingPartitionOperation::Transfer(transfer) = &mut operations[1] else {
            unreachable!()
        };
        transfer.right_current_size_mb = 150 * 1024;
        transfer.left_new_size_mb = 125 * 1024;
        transfer.right_new_size_mb = 125 * 1024;
        let transfer = compound_offline_transfer_preview(&operations).unwrap();
        assert_eq!(
            transfer.left_new_size_mb + transfer.right_new_size_mb,
            250 * 1024
        );
    }

    #[test]
    fn non_elevated_compound_transfer_is_denied_before_disk_io() {
        #[cfg(feature = "non-elevated-tests")]
        assert_eq!(
            prepare_compound_offline_transfer(&compound_transfer_operations()),
            Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
        );
    }

    #[test]
    fn missing_canonical_identity_stops_before_injected_runner() {
        let request = resize_request();
        let mut inventory = Inventory(Ok(vec![resizable_disk()]));
        let mut runner = runner();
        let outcome = execute_existing_partition_resize_with_backends(
            &request,
            'C',
            &mut inventory,
            &mut runner,
        )
        .unwrap_err();
        assert!(matches!(
            outcome,
            ExistingPartitionResizeError::Inventory(_)
        ));
        assert_eq!(runner.calls, 0);
    }

    #[test]
    fn changed_disk_fingerprint_fails_before_injected_runner() {
        let request = resize_request();
        let mut changed = resizable_disk();
        changed.model = "different disk".into();
        let mut inventory = Inventory(Ok(vec![changed]));
        let mut runner = runner();
        assert_eq!(
            execute_existing_partition_resize_with_backends(
                &request,
                'C',
                &mut inventory,
                &mut runner,
            ),
            Err(ExistingPartitionResizeError::DiskChanged)
        );
        assert_eq!(runner.calls, 0);
    }

    #[test]
    fn changed_used_space_fails_partition_recheck_before_injected_runner() {
        let request = resize_request();
        let mut changed = resizable_disk();
        changed.partitions[0].used_bytes += 1024 * 1024;
        let mut inventory = Inventory(Ok(vec![changed]));
        let mut runner = runner();
        assert_eq!(
            execute_existing_partition_resize_with_backends(
                &request,
                'C',
                &mut inventory,
                &mut runner,
            ),
            Err(ExistingPartitionResizeError::PartitionChanged)
        );
        assert_eq!(runner.calls, 0);
    }

    #[test]
    fn stale_or_out_of_range_target_never_reaches_injected_runner() {
        let mut request = resize_request();
        request.new_size_mb = 101 * 1024;
        let mut inventory = Inventory(Ok(vec![resizable_disk()]));
        let mut runner = runner();
        assert!(matches!(
            execute_existing_partition_resize_with_backends(
                &request,
                'C',
                &mut inventory,
                &mut runner,
            ),
            Err(ExistingPartitionResizeError::InvalidRequest(_))
        ));
        assert_eq!(runner.calls, 0);
    }

    #[test]
    fn non_elevated_wrapper_denies_before_production_inventory_or_runner() {
        #[cfg(feature = "non-elevated-tests")]
        assert_eq!(
            execute_existing_partition_resize(&resize_request()),
            Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
        );
    }

    #[test]
    fn non_elevated_pending_batch_is_denied_before_any_disk_io() {
        #[cfg(feature = "non-elevated-tests")]
        assert_eq!(
            execute_pending_partition_operations(&[PendingPartitionOperation::Resize(
                resize_request()
            )]),
            Err(ExistingPartitionResizeError::DevelopmentBuildDenied)
        );
    }

    #[test]
    fn system_esp_msr_recovery_and_letterless_existing_rows_cannot_resize() {
        let templates = [
            (true, false, false, Some('D')),
            (false, true, false, Some('D')),
            (false, false, true, Some('D')),
            (false, false, false, None),
            (false, false, false, Some('C')),
        ];
        for (is_esp, is_msr, is_recovery, drive_letter) in templates {
            let partition = DiskPartitionInfo {
                partition_number: 1,
                size_bytes: 10 * GIB as u64,
                offset_bytes: 0,
                drive_letter,
                label: String::new(),
                file_system: "NTFS".into(),
                is_esp,
                is_msr,
                is_recovery,
                partition_type: String::new(),
                used_bytes: GIB as u64,
                free_bytes: 9 * GIB as u64,
                is_active: false,
            };
            assert!(validate_existing_resize_target(&partition, 'C').is_err());
        }
    }
}
