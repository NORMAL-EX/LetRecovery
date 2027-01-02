// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从旧界面（native_ui/window.rs）移过来的、新界面仍在用的非界面逻辑。
#![allow(unused_imports, dead_code, clippy::all)]

use crate::core::cli_config::{
    BackupSpec as CliBackupSpec, CliBackupExecutionMode, CliBackupFormat, CliBackupOutputPolicy,
    CliBootMode, CliBootPcaMode, CliConfig, CliDriverAction, CliInstallMode, CliOperation,
    InstallSpec as CliInstallSpec, CLI_CONFIG_SCHEMA_VERSION,
};
use crate::core::native_backup_controller::{plan_backup_launch, BackupLaunchIntent};
use crate::core::native_backup_executor::{execute_backup, BackupExecution, BackupWorkerMessage};
use crate::core::native_bitlocker_gate::{
    execute_unlock, plan_backup_locked_volumes, plan_install_locked_volumes, validate_credential,
    BitLockerCredential as GateCredential, BitLockerVolumeSnapshot,
};
use crate::core::native_download_controller::{
    CatalogueState, ControllerIntent, DownloadAction, NativeDownloadController, ResourceCategory,
    SoftwareArchitecture,
};
use crate::core::native_download_executor::{
    DownloadFailureStage, DownloadWorker, DownloadWorkerCommand, DownloadWorkerError,
    DownloadWorkerMessage, NativeDownloadExecutor,
};
use crate::core::native_easy_mode_controller::{
    EasyInstallTarget, EasyModeAction, NativeEasyModeController,
};
use crate::core::native_expand_c_executor::{
    start_expand_c_handoff, ExpandCHandoffRequest, ExpandCWorkerMessage,
};
use crate::core::native_install_backend::ProductionInstallBackend;
use crate::core::native_install_controller::{
    windows7_driver_defaults, InstallMode, InstallTarget, NativeInstallState,
    SelectedImageMetadata, StartInstallIntent,
};
use crate::core::native_install_executor::{
    BitLockerRequirement, InstallExecutionContext, InstallExecutionEvent, InstallStage,
    NativeInstallExecutor, StableTargetIdentity,
};
use crate::core::native_tool_backend::{
    NativeToolBackend, NativeToolBackendRequest, NativeToolBackendResult,
};
use crate::core::native_tool_executor::{
    plan_execution, NativeToolExecutor, ReadOnlyToolRequest, ReadOnlyToolResult,
    ToolExecutionEvent, ToolExecutionPlan, ToolExecutionRequest,
};
use crate::core::ui_state::AdvancedOptionCapabilities;
use crate::download::config::{ConfigManager, OnlinePE, PeCache};
use crate::PreloadedConfig;
use lr_core::windows_compat::{
    dpi_for_system as GetDpiForSystem, dpi_for_window as GetDpiForWindow,
    enable_best_process_dpi_awareness as SetBestProcessDpiAwareness,
};
use lr_core::windows_hardware::MachineEnvironment;
use std::mem::size_of;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;
use windows::core::{w, HRESULT, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetMonitorInfoW, InvalidateRect, LineTo, MonitorFromWindow, MoveToEx, RedrawWindow,
    SelectObject, SetBkColor, SetBkMode, SetTextColor, DT_CALCRECT, DT_END_ELLIPSIS, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HBRUSH, HDC, HFONT, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, OPAQUE, PAINTSTRUCT, PEN_STYLE, RDW_ALLCHILDREN, RDW_ERASE,
    RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::FindResourceW;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, SetWindowTheme, DRAWITEMSTRUCT, HDF_OWNERDRAW, HDITEMW, HDI_TEXT,
    ICC_LISTVIEW_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX, LVCF_FMT, LVCF_TEXT,
    LVCF_WIDTH, LVCOLUMNW, LVCOLUMNW_FORMAT, LVIF_STATE, LVIF_TEXT, LVIS_SELECTED, LVITEMW,
    LVM_DELETEALLITEMS, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETEXTENDEDLISTVIEWSTYLE,
    LVN_ITEMCHANGED, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_REPORT, LVS_SHOWSELALWAYS,
    NMHDR, NMLISTVIEW, ODT_HEADER,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClassNameW, GetClientRect,
    GetMessageW, GetParent, GetSystemMetrics, GetWindowLongPtrW, GetWindowTextLengthW,
    IsWindowVisible, KillTimer, LoadCursorW, LoadImageW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, BN_CLICKED, BS_AUTOCHECKBOX, BS_OWNERDRAW, CBN_SELCHANGE, CBS_DROPDOWNLIST,
    CREATESTRUCTW, CW_USEDEFAULT, EN_CHANGE, EN_KILLFOCUS, ES_AUTOHSCROLL, GWLP_USERDATA,
    GWL_EXSTYLE, HICON, HMENU, ICON_BIG, ICON_SMALL, IDC_ARROW, IMAGE_ICON, LBN_SELCHANGE,
    LR_SHARED, MINMAXINFO, MSG, SM_CXICON, SM_CXSCREEN, SM_CXSMICON, SM_CYICON, SM_CYSCREEN,
    SM_CYSMICON, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_SHOW, SW_SHOWNORMAL, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CANCELMODE, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
    WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DEVICECHANGE, WM_DPICHANGED, WM_DRAWITEM,
    WM_ENTERSIZEMOVE, WM_ERASEBKGND, WM_EXITSIZEMOVE, WM_GETMINMAXINFO, WM_HSCROLL, WM_MOUSEWHEEL,
    WM_NCCREATE, WM_NOTIFY, WM_PAINT, WM_SETFONT, WM_SETICON, WM_SETTINGCHANGE, WM_SIZE, WM_SIZING,
    WM_SYSCOLORCHANGE, WM_THEMECHANGED, WM_TIMER, WM_VSCROLL, WNDCLASSEXW, WS_CHILD,
    WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_CONTROLPARENT, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE,
};

fn whole_gib_for_capacity(bytes: u64) -> u64 {
    bytes.div_ceil(lr_core::custom_install::GIB)
}

pub(crate) fn reconcile_dual_boot_size_gib(
    current: Option<u64>,
    last_automatic: Option<u64>,
    required_bytes: u64,
) -> (u64, Option<u64>) {
    let required = whole_gib_for_capacity(required_bytes);
    // The automatic value is a practical system size, never the bare image minimum: the
    // image-derived "expanded size + 2 GB" leaves no room for drivers, updates or the first boot.
    let automatic = required.max(whole_gib_for_capacity(
        lr_core::custom_install::OPAQUE_IMAGE_FALLBACK_BYTES,
    ));
    match current {
        Some(value) if value >= required && last_automatic != Some(value) => (value, None),
        _ => (automatic, Some(automatic)),
    }
}

#[cfg(feature = "non-elevated-tests")]
pub(crate) fn quick_partition_visual_fixture() -> Vec<crate::core::quick_partition::PhysicalDisk> {
    use crate::core::disk::PartitionStyle;
    use crate::core::quick_partition::{DiskPartitionInfo, PhysicalDisk};

    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * MIB;
    let Ok(windows_letter) = lr_core::windows_storage::current_windows_drive_letter() else {
        return Vec::new();
    };
    let partitions = vec![
        DiskPartitionInfo {
            partition_number: 1,
            size_bytes: 512 * MIB,
            offset_bytes: MIB,
            drive_letter: None,
            label: "EFI".into(),
            file_system: "FAT32".into(),
            is_esp: true,
            is_msr: false,
            is_recovery: false,
            partition_type: "EFI System".into(),
            used_bytes: 96 * MIB,
            free_bytes: 416 * MIB,
            is_active: false,
        },
        DiskPartitionInfo {
            partition_number: 2,
            size_bytes: 240 * GIB,
            offset_bytes: 513 * MIB,
            drive_letter: Some(windows_letter),
            label: "Windows".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "Basic data".into(),
            used_bytes: 126 * GIB,
            free_bytes: 114 * GIB,
            is_active: false,
        },
        DiskPartitionInfo {
            partition_number: 3,
            size_bytes: 400 * GIB,
            offset_bytes: 240 * GIB + 513 * MIB,
            drive_letter: Some('D'),
            label: "Data".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "Basic data".into(),
            used_bytes: 310 * GIB,
            free_bytes: 90 * GIB,
            is_active: false,
        },
        DiskPartitionInfo {
            partition_number: 4,
            size_bytes: 200 * GIB,
            offset_bytes: 640 * GIB + 513 * MIB,
            drive_letter: Some('E'),
            label: "Archive".into(),
            file_system: "NTFS".into(),
            is_esp: false,
            is_msr: false,
            is_recovery: false,
            partition_type: "Basic data".into(),
            used_bytes: 100 * GIB,
            free_bytes: 100 * GIB,
            is_active: false,
        },
    ];
    let size_bytes = 954 * GIB;
    let allocated_bytes = partitions.iter().map(|item| item.size_bytes).sum::<u64>();
    vec![PhysicalDisk {
        disk_number: 0,
        size_bytes,
        model: "LetRecovery UI QA Disk".into(),
        partition_style: PartitionStyle::GPT,
        is_initialized: true,
        partitions,
        unallocated_bytes: size_bytes.saturating_sub(allocated_bytes),
    }]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StableTargetProbeResult {
    Match,
    Changed(lr_core::windows_storage::StableVolumeIdentity),
    Unavailable(String),
}

/// Bus type is auxiliary install evidence. Cache it per disk so UI refreshes neither repeat the
/// IOCTLs nor flood the log when a filter driver rejects them (the old build logged the same
/// warning dozens of times per second).
pub(crate) fn cached_disk_bus_type(
    disk_number: u32,
    context: &str,
) -> Option<lr_core::windows_storage::DiskBusType> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    type Entry = (Instant, Option<lr_core::windows_storage::DiskBusType>);
    static CACHE: OnceLock<Mutex<HashMap<u32, Entry>>> = OnceLock::new();
    const TTL: Duration = Duration::from_secs(60);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some((captured, value)) = guard.get(&disk_number) {
            if captured.elapsed() < TTL {
                return *value;
            }
        }
    }
    let value = match lr_core::windows_storage::disk_bus_type(disk_number) {
        Ok(bus) => Some(bus),
        Err(error) => {
            lr_core::windows_storage::warn_storage_once(&format!("bus:{disk_number}"), || {
                format!(
                    "{context} cannot confirm bus type for physical disk {disk_number}: {error}"
                )
            });
            None
        }
    };
    if let Ok(mut guard) = cache.lock() {
        guard.insert(disk_number, (Instant::now(), value));
    }
    value
}

pub(crate) fn classify_stable_target_probe(
    expected: StableTargetIdentity,
    actual: Result<lr_core::windows_storage::StableVolumeIdentity, String>,
) -> StableTargetProbeResult {
    match actual {
        Ok(actual) if expected.matches_stable_volume(actual) => StableTargetProbeResult::Match,
        Ok(actual) => StableTargetProbeResult::Changed(actual),
        Err(error) => StableTargetProbeResult::Unavailable(error),
    }
}

pub(crate) fn install_stage_label(stage: InstallStage) -> String {
    match stage {
        InstallStage::Prepare => crate::tr!("准备"),
        InstallStage::ApplyImage => crate::tr!("释放镜像"),
        InstallStage::Configure => crate::tr!("配置系统"),
        InstallStage::Finish => crate::tr!("完成"),
        InstallStage::CopyFiles => crate::tr!("复制文件"),
        InstallStage::PrepareRestart => crate::tr!("准备重启"),
        InstallStage::InstallAfterRestart => crate::tr!("重启后安装"),
    }
}

pub(crate) fn enable_process_dpi_awareness() {
    let _ = SetBestProcessDpiAwareness();
}

// ---- 以下测试从旧界面移过来（只保留仍然适用的） ----
#[cfg(test)]
mod tests {
    // @item use super::*;
    use super::*;

    // @item use super::*;
    use super::*;

    // @item steps_bar_and_maintenance_window_strings_are_translated
    #[test]
    fn steps_bar_and_maintenance_window_strings_are_translated() {
        let catalogues = [
            include_str!("../../../assets/release/lang/en-US.json"),
            include_str!("../../../assets/release/lang/de-DE.json"),
            include_str!("../../../assets/release/lang/fr-FR.json"),
            include_str!("../../../assets/release/lang/ja-JP.json"),
            include_str!("../../../assets/release/lang/ko-KR.json"),
        ];
        let required = [
                "准备",
                "释放镜像",
                "配置系统",
                "完成",
                "复制文件",
                "准备重启",
                "重启后安装",
                "安装期间请勿关闭程序。",
                "重启到维护环境",
                "正在准备，完成后自动重启…",
                "无法进入维护环境",
                "请稍候…",
                "保留个人文件",
                "要保留个人文件吗？",
                "桌面、文档、下载、图片、音乐和视频里的文件会在重装后放回原处。其他位置的文件和已安装的软件不会保留。",
                "保留",
                "不保留",
                "系统：{}\r\n目标分区：{}\r\n镜像卷：{}\r\n\r\n继续后将先下载并校验镜像，随后进入安装流程。个人文件会保留，目标分区的其他数据会被清除。",
            ];
        for catalogue in catalogues {
            let document: serde_json::Value =
                serde_json::from_str(catalogue).expect("language catalogue must be valid JSON");
            let translations = document["data"]
                .as_object()
                .expect("language catalogue must contain a data object");
            for key in required {
                let value = translations
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_else(|| panic!("missing translation: {key}"));
                assert!(!value.trim().is_empty(), "empty translation: {key}");
            }
        }
    }

    // @item dual_boot_capacity_rounds_only_the_integer_ui_value_up
    #[test]
    fn dual_boot_capacity_rounds_only_the_integer_ui_value_up() {
        let gib = lr_core::custom_install::GIB;
        assert_eq!(whole_gib_for_capacity(31 * gib), 31);
        assert_eq!(whole_gib_for_capacity(31 * gib + 1), 32);
    }

    // @item dual_boot_image_change_replaces_only_automatic_or_too_small_values
    #[test]
    fn dual_boot_image_change_replaces_only_automatic_or_too_small_values() {
        let gib = lr_core::custom_install::GIB;
        assert_eq!(
            reconcile_dual_boot_size_gib(Some(80), Some(80), 31 * gib + 1),
            (80, Some(80))
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(Some(96), None, 31 * gib + 1),
            (96, None)
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(Some(20), None, 31 * gib + 1),
            (80, Some(80))
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(None, None, 31 * gib + 1),
            (80, Some(80))
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(Some(80), Some(80), 20 * gib),
            (80, Some(80))
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(Some(20), None, 20 * gib),
            (20, None)
        );
        assert_eq!(
            reconcile_dual_boot_size_gib(None, None, 100 * gib),
            (100, Some(100))
        );
    }

    // @item use crate::download::config::{EasyModeConfig, EasyModeSystem};
    use crate::download::config::{EasyModeConfig, EasyModeSystem};

    // @item use std::collections::HashMap;
    use std::collections::HashMap;

    // @item test_installable_image
    fn test_installable_image(index: u32) -> crate::core::dism::ImageInfo {
        crate::core::dism::ImageInfo {
            index,
            name: format!("Windows image {index}"),
            size_bytes: 1,
            hard_link_bytes: 0,
            installation_type: "Client".to_owned(),
            major_version: Some(10),
            minor_version: Some(0),
            build: Some(22621),
            architecture: Some(9),
            image_type: lr_core::image_meta::WimImageType::StandardInstall,
            verified_installable: true,
        }
    }

    // @item custom_install_confirmation_translations_exist_with_matching_placeholders
    #[test]
    fn custom_install_confirmation_translations_exist_with_matching_placeholders() {
        let catalogues = [
            include_str!("../../../assets/release/lang/en-US.json"),
            include_str!("../../../assets/release/lang/de-DE.json"),
            include_str!("../../../assets/release/lang/fr-FR.json"),
            include_str!("../../../assets/release/lang/ja-JP.json"),
            include_str!("../../../assets/release/lang/ko-KR.json"),
        ];
        let required = [
                "全盘重装前最后确认",
                "即将清空以下电脑内置硬盘：\r\n{}\r\n\r\n这些硬盘上现有的 Windows、分区和个人文件都会被删除，请先确认重要文件已经备份。\r\n\r\n新系统将安装到你选择的硬盘，程序会自动分配 Windows 分区和数据分区；其他内置硬盘会重新建立为数据盘。安装过程中请勿关机或拔出硬盘。",
                "我已备份，开始全盘重装",
                "创建双系统前最后确认",
                "将在 {}: 分区末尾划出 {} GB 空间，新建一个 Windows 分区，并把新系统加入开机启动菜单。若没有其它空间足够的数据分区，程序会在同一次缩卷中额外建立一个数据分区，用于存放本次安装文件；其最低大小按实际文件总量加 2 GB 计算。\r\n\r\n原来的 Windows 和其他分区不会被格式化，但缩小分区和修改启动项仍有风险，请先备份重要文件。如果空间不足或磁盘布局不符合要求，程序会在正常 Windows 中停止，不会重启后才报错。",
                "我已备份，开始创建双系统",
                "下载完成，已按本地镜像的实际展开容量刷新安装计划；请确认后再次点击安装。",
                "准备完成",
                "显示自动化配置导出（高级）",
                "生成自动化",
                "自动化配置已生成",
                "无法生成自动化配置",
                "请检查当前页面设置后重试：{}",
            ];
        for catalogue in catalogues {
            let document: serde_json::Value =
                serde_json::from_str(catalogue).expect("language catalogue must be valid JSON");
            let translations = document["data"]
                .as_object()
                .expect("language catalogue must contain a data object");
            for key in required {
                let value = translations
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_else(|| panic!("missing custom-install translation: {key}"));
                assert_eq!(
                    key.matches("{}").count(),
                    value.matches("{}").count(),
                    "placeholder count differs for {key:?}"
                );
            }
        }
    }

    // @item install_target_probe_distinguishes_changed_identity_from_query_failure
    #[test]
    fn install_target_probe_distinguishes_changed_identity_from_query_failure() {
        let actual = lr_core::windows_storage::StableVolumeIdentity {
            extent: lr_core::windows_storage::VolumeIdentity {
                disk_number: 2,
                offset_bytes: 1_048_576,
                extent_length_bytes: 500_000_000_000,
            },
            disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [1; 16] },
            partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                partition_id: [2; 16],
            },
            device_id_hash: Some([3; 32]),
        };
        let expected = super::StableTargetIdentity {
            disk_number: 2,
            partition_number: 9,
            disk_size_bytes: 2_000_000_000_000,
            partition_offset_bytes: 1_048_576,
            partition_size_bytes: 500_000_000_000,
            stable_volume: actual,
        };
        assert_eq!(
            classify_stable_target_probe(expected, Ok(actual)),
            StableTargetProbeResult::Match
        );

        for changed in [
            lr_core::windows_storage::StableVolumeIdentity {
                extent: lr_core::windows_storage::VolumeIdentity {
                    disk_number: 3,
                    ..actual.extent
                },
                ..actual
            },
            lr_core::windows_storage::StableVolumeIdentity {
                extent: lr_core::windows_storage::VolumeIdentity {
                    offset_bytes: actual.extent.offset_bytes + 4096,
                    ..actual.extent
                },
                ..actual
            },
            lr_core::windows_storage::StableVolumeIdentity {
                extent: lr_core::windows_storage::VolumeIdentity {
                    extent_length_bytes: actual.extent.extent_length_bytes - 4096,
                    ..actual.extent
                },
                ..actual
            },
            lr_core::windows_storage::StableVolumeIdentity {
                disk: lr_core::windows_storage::StableDiskIdentity::Gpt { disk_id: [8; 16] },
                ..actual
            },
            lr_core::windows_storage::StableVolumeIdentity {
                partition: lr_core::windows_storage::StablePartitionIdentity::Gpt {
                    partition_id: [9; 16],
                },
                ..actual
            },
            lr_core::windows_storage::StableVolumeIdentity {
                device_id_hash: Some([7; 32]),
                ..actual
            },
        ] {
            assert_eq!(
                classify_stable_target_probe(expected, Ok(changed)),
                StableTargetProbeResult::Changed(changed)
            );
        }
        assert_eq!(
            classify_stable_target_probe(expected, Err("open volume: access denied (5)".into())),
            StableTargetProbeResult::Unavailable("open volume: access denied (5)".into())
        );
    }
}
