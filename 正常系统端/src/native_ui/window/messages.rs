use super::*;

pub(super) struct InstallWorkerMessage {
    pub(super) event: InstallExecutionEvent,
    pub(super) security_block: Option<Vec<String>>,
}

pub(super) struct ImageInfoMessage {
    pub(super) generation: u64,
    pub(super) requested_path: String,
    pub(super) result: Result<
        crate::core::native_image_source::InspectedImageSource,
        crate::core::native_image_source::ImageSourceError,
    >,
}

pub(super) struct AutoImageDiscoveryMessage {
    pub(super) generation: u64,
    pub(super) path: Option<std::path::PathBuf>,
}

pub(super) struct EasyCatalogueMessage {
    pub(super) generation: u64,
    pub(super) result: Result<crate::download::config::EasyModeConfig, String>,
}

pub(super) struct RemoteImageInfoMessage {
    pub(super) generation: u64,
    pub(super) requested_url: String,
    pub(super) result: Result<Vec<lr_core::image_meta::ImageInfo>, RemoteImageInfoFailure>,
}

pub(super) enum RemoteImageInfoFailure {
    RangeUnsupported,
    Failed(String),
}

#[derive(Clone, Debug)]
pub(super) struct RemoteImageDownload {
    pub(super) plan: crate::core::native_download_controller::DownloadPlan,
    pub(super) allow_insecure_http: bool,
    pub(super) select_first_installable_after_download: bool,
}

#[derive(Clone, Debug)]
pub(super) struct PendingRemoteInstall {
    /// Absent when the server did not support Range metadata. In that case downloading and local
    /// image inspection must happen before a capacity-bearing custom-install intent is built.
    pub(super) intent: Option<crate::core::native_install_controller::StartInstallIntent>,
    pub(super) expected_image: Option<crate::core::dism::ImageInfo>,
    pub(super) downloaded_path: std::path::PathBuf,
}

pub(super) struct PartitionRefreshMessage {
    pub(super) generation: u64,
    pub(super) result: Result<Vec<crate::core::disk::Partition>, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PcaTargetKey {
    pub(super) partition: String,
    pub(super) disk_number: Option<u32>,
    pub(super) partition_number: Option<u32>,
}

pub(super) struct PcaTargetMessage {
    pub(super) generation: u64,
    pub(super) target: PcaTargetKey,
    pub(super) result: Result<(), String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PcaTargetCacheEntry {
    pub(super) target: PcaTargetKey,
    pub(super) result: Result<(), String>,
}

pub(super) enum ToolWorkerMessage {
    Progress(ToolDialogKind, ReadOnlyToolRequest, ToolExecutionEvent),
    Completed(
        ToolDialogKind,
        ReadOnlyToolRequest,
        Result<ReadOnlyToolResult, String>,
    ),
    MutatingCompleted {
        task: WriteTaskToken,
        kind: MutatingToolKind,
        result: Result<String, String>,
    },
    ExternalCompleted(
        crate::core::native_tools_controller::NativeToolAction,
        Result<String, String>,
    ),
    PeMaintenanceCompleted {
        task: WriteTaskToken,
        result: Result<(), String>,
    },
    PeMaintenanceProgress {
        task: WriteTaskToken,
        stage: crate::core::pe::PeMaintenanceProgress,
    },
    BitLockerGateCompleted {
        drive: String,
        result: Result<(), String>,
    },
    DynamicInventoryCompleted {
        kind: MutatingToolKind,
        target: String,
        generation: u64,
        result: Result<Vec<crate::core::native_tool_inventory::InventoryEntry>, String>,
    },
    FirstChoiceInventoryCompleted {
        kind: MutatingToolKind,
        result: Result<Vec<crate::core::native_tool_inventory::InventoryEntry>, String>,
    },
    BatchFormatInventoryCompleted {
        generation: u64,
        result: Result<Vec<BatchFormatVolume>, String>,
    },
    StorageDriverTargetsCompleted {
        generation: u64,
        result: Result<Vec<crate::core::native_storage_driver::StorageDriverTarget>, String>,
    },
    StorageDriverPrepared {
        generation: u64,
        target: String,
        result: Result<crate::native_ui::tool_dialogs_mutating::MutatingToolIntent, String>,
    },
    PasswordResetTargetsCompleted {
        generation: u64,
        result: Result<Vec<PasswordResetTargetOption>, String>,
    },
    PasswordResetAccountsCompleted {
        generation: u64,
        target: crate::core::native_password_reset::PasswordResetTarget,
        result: Result<Vec<crate::core::native_password_reset::PasswordResetAccount>, String>,
    },
    PasswordResetCompleted {
        generation: u64,
        request: crate::core::native_password_reset::PasswordResetRequest,
        result: Result<crate::core::native_password_reset::PasswordResetResult, String>,
    },
    DriverTransferInventoryCompleted(
        Result<Vec<crate::core::native_tool_inventory::InventoryEntry>, String>,
    ),
    BootRepairTargetsCompleted {
        generation: u64,
        result: Result<Vec<crate::core::native_boot_repair::BootRepairTarget>, String>,
    },
    BootRepairCompleted {
        generation: u64,
        result: Result<String, String>,
    },
    AppxTargetsCompleted {
        generation: u64,
        result: Result<Vec<crate::core::native_tool_inventory::InventoryEntry>, String>,
    },
    AppxPackagesCompleted {
        generation: u64,
        target: String,
        result: Result<Vec<crate::core::native_tool_inventory::InventoryEntry>, String>,
    },
    NvidiaTargetsCompleted {
        generation: u64,
        result: Result<Vec<NvidiaRemovalTargetOption>, String>,
    },
    NvidiaHardwareCompleted {
        generation: u64,
        result: Result<crate::core::native_nvidia_removal::NvidiaHardwareReport, String>,
    },
    NvidiaRemovalCompleted {
        generation: u64,
        result: Result<String, String>,
    },
    PartitionCopyInventoryCompleted {
        generation: u64,
        result: Result<Vec<PartitionCopyInventoryRow>, String>,
    },
    PartitionCopyResumeChecked {
        generation: u64,
        result: Result<bool, String>,
    },
    PartitionCopyProgress {
        generation: u64,
        progress: crate::core::native_partition_copy::PartitionCopyProgress,
    },
    PartitionCopyCompleted {
        generation: u64,
        result: Result<crate::core::native_partition_copy::PartitionCopyExecutionResult, String>,
    },
    QuickPartitionInventoryCompleted {
        generation: u64,
        result: Result<Vec<crate::core::quick_partition::PhysicalDisk>, String>,
    },
    QuickPartitionPendingCompleted {
        generation: u64,
        target_disk: u32,
        task: WriteTaskToken,
        result: Result<String, String>,
    },
    QuickPartitionCompoundOfflinePrepared {
        generation: u64,
        target_disk: u32,
        task: WriteTaskToken,
        result: Result<ExpandCRequest, String>,
    },
    BitLockerManageInventoryCompleted {
        generation: u64,
        result: Result<Vec<crate::core::native_bitlocker_manage::BitLockerManageVolume>, String>,
    },
    BitLockerManageOperationCompleted {
        generation: u64,
        volume: String,
        recovery_key: bool,
        task: Option<WriteTaskToken>,
        result: Result<String, String>,
    },
    HardwareInspectorCompleted {
        generation: u64,
        result: Box<Result<crate::core::hardware_inspector::HardwareInspectorSnapshot, String>>,
    },
}
