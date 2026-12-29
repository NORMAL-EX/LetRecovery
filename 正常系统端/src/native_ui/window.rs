use std::mem::size_of;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Instant;

use crate::native_ui::{GetDpiForSystem, GetDpiForWindow, SetBestProcessDpiAwareness};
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

use super::controls::{
    begin_layout_batch, center_single_line_edit_in_row, child, draw_indeterminate_ring,
    draw_inno_button, move_layout_window as MoveWindow, wide, ButtonRole,
};

// SS_CENTERIMAGE vertically centers a one-line label; SS_ENDELLIPSIS prevents Win32 STATIC from
// word-wrapping long translations into a second line that the fixed row height would clip.
const SS_CENTERIMAGE_VALUE: i32 = 0x0000_0200;
const SS_SINGLE_LINE_ELLIPSIS: i32 = SS_CENTERIMAGE_VALUE | 0x0000_4000;
const SS_PATH_ELLIPSIS: i32 = SS_SINGLE_LINE_ELLIPSIS | 0x0000_0080;
const SS_OWNERDRAW_VALUE: i32 = 0x0000_000d;
use super::dialog::{DialogButtons, DialogResult, DialogShell, DialogSpec};
use super::driver_transfer_dialog::NativeDriverTransferDialog;
use super::layout::{
    centered_control_y_ceil, control_text_width, control_wrapped_height, fitted_button_width,
    measure_text, LayoutMetrics,
};
use super::pages::advanced::{
    AdvancedBrowseTarget, AdvancedPage, AdvancedPageContext, AdvancedPageIntent,
};
use super::pages::backup::{
    localized_backup_defaults, BackupPage, BackupPageState, BackupPartitionRow,
};
use super::pages::download::{
    DownloadIntent, DownloadLabels, DownloadPage, DownloadTab, PageRect, ID_RESOURCE_LIST,
    ID_SOFTWARE_CATEGORIES,
};
use super::pages::easy_mode::{EasyModeCommand, EasyModeLabels, EasyModePage};
use super::pages::info::{
    hardware_info_rows, AboutLabels, AboutLink, AboutPage, HardwareInfoPage, HardwareInfoRow,
    HardwareLabels, InfoIntent,
};
use super::pages::progress::{
    DownloadCompletionAction, LongTaskProgress, ProgressCompletion, ProgressIntent, ProgressPage,
    ProgressStatus, ProgressValue, ID_CANCEL_OPERATION, ID_PROGRESS_PRIMARY, ID_PROGRESS_SECONDARY,
};
use super::pages::tools::{ToolIntent, ToolLabels, ToolsPage};
use super::preinstall_dialog::{NativePreinstallDialog, PreinstallDialogIntent};
use super::redraw;
use super::theme::{self, Brushes};
use super::tool_dialogs::{NativeToolDialog, ToolDialogIntent, ToolDialogKind};
use super::tool_dialogs_mutating::{
    MutatingDialogIntent, MutatingToolKind, MutatingToolState, NativeMutatingToolDialog,
};
use super::tools::appx::NativeAppxDialog;
use super::tools::batch_format::{
    BatchFormatDialogIntent, BatchFormatVolume, NativeBatchFormatDialog,
};
use super::tools::bitlocker_manage::{BitLockerManageDialogIntent, NativeBitLockerManageDialog};
use super::tools::boot_repair::{BootRepairDialogIntent, NativeBootRepairDialog};
use super::tools::expand_c::{ExpandCDialogIntent, ExpandCRequest, NativeExpandCDialog};
use super::tools::hardware_inspector::{HardwareInspectorIntent, NativeHardwareInspectorDialog};
use super::tools::network_reset::{NativeNetworkResetDialog, NetworkResetDialogIntent};
use super::tools::nvidia_removal::{
    NativeNvidiaRemovalDialog, NvidiaRemovalDialogIntent, NvidiaRemovalTargetOption,
};
use super::tools::partition_copy::{
    NativePartitionCopyDialog, PartitionCopyDialogIntent, PartitionCopyInventoryRow,
    PartitionCopyResumeState,
};
use super::tools::password_reset::{
    NativePasswordResetDialog, PasswordResetDialogIntent, PasswordResetTargetOption,
};
use super::tools::quick_partition::{NativeQuickPartitionDialog, QuickPartitionDialogIntent};
use super::tools::storage_driver::{NativeStorageDriverDialog, StorageDriverDialogIntent};
use super::tools::time_sync::{NativeTimeSyncDialog, TimeSyncDialogIntent};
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
    BitLockerRequirement, InstallExecutionContext, InstallExecutionEvent, NativeInstallExecutor,
    StableTargetIdentity,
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
use lr_core::windows_hardware::MachineEnvironment;

const CLASS_NAME: PCWSTR = w!("LetRecovery.Native.MainWindow");
const SS_CENTER_STYLE: i32 = 0x0000_0001;

// Keeps the longest English navigation caption readable at 100-200% DPI without leaving an
// oversized empty rail beside the centred button captions.
const NAV_WIDTH: i32 = 168;
const HEADER_HEIGHT: i32 = 66;
const COMMAND_HEIGHT: i32 = 56;
const WM_HARDWARE_INFO_READY: u32 = 0x8001;
const WM_IMAGE_INFO_READY: u32 = 0x8002;
const WM_PCA_FIRMWARE_READY: u32 = 0x8003;
const WM_PCA_TARGET_READY: u32 = 0x8004;
const WM_TOOL_WORKER_READY: u32 = 0x8005;
const WM_REFRESH_SYSTEM_THEME: u32 = 0x8000 + 0x4e3;
const WM_RUN_UI_AUDIT: u32 = 0x8000 + 0x4e4;

/// Processes pending messages for `milliseconds` (painting, posted layout work) while the audit
/// walks the pages. A WM_QUIT seen here is posted again for the real message loop.
unsafe fn pump_messages_for(milliseconds: u64) {
    let end = std::time::Instant::now() + std::time::Duration::from_millis(milliseconds);
    let mut message = MSG::default();
    loop {
        while windows::Win32::UI::WindowsAndMessaging::PeekMessageW(
            &mut message,
            None,
            0,
            0,
            windows::Win32::UI::WindowsAndMessaging::PM_REMOVE,
        )
        .as_bool()
        {
            if message.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
                PostQuitMessage(message.wParam.0 as i32);
                return;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if std::time::Instant::now() >= end {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
static MAIN_THEME_REFRESH_PENDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
const WM_PARTITIONS_READY: u32 = 0x8006;
const WM_INSTALL_PARTITION_SELECTION_CHANGED: u32 = 0x8007;
const WM_AUTO_IMAGE_DISCOVERY_READY: u32 = 0x8008;
const WM_EASY_CATALOGUE_READY: u32 = 0x8009;
const WM_REMOTE_IMAGE_INFO_READY: u32 = 0x800a;
const WM_APP_UPDATE_READY: u32 = 0x800b;
const BACKUP_TIMER_ID: usize = 1;
const DOWNLOAD_TIMER_ID: usize = 2;
const INSTALL_TIMER_ID: usize = 3;
const TOOL_DIALOG_TIMER_ID: usize = 4;
const CATALOGUE_TIMER_ID: usize = 5;
const HARDWARE_COPY_TIMER_ID: usize = 6;
const INSTALL_VOLUME_LAYOUT_TIMER_ID: usize = 7;
const PARTITION_REFRESH_TIMER_ID: usize = 8;
const ADVANCED_SCROLL_TIMER_ID: usize = 9;
const PE_MAINTENANCE_ANIMATION_TIMER_ID: usize = 10;
const APP_UPDATE_RETRY_TIMER_ID: usize = 11;
const PE_MAINTENANCE_ANIMATION_INTERVAL_MS: u32 = 16;
const INSTALL_VOLUME_LAYOUT_TICK_MS: u32 = 40;
const INSTALL_VOLUME_LAYOUT_FRAMES: u8 = 3;
const PARTITION_REFRESH_DEBOUNCE_MS: u32 = 350;
const ADVANCED_SCROLL_TICK_MS: u32 = 16;

const DBT_DEVNODES_CHANGED: usize = 0x0007;
const DBT_CONFIGCHANGED: usize = 0x0018;
const DBT_DEVICEARRIVAL: usize = 0x8000;
const DBT_DEVICEREMOVECOMPLETE: usize = 0x8004;

fn localized_bitlocker_status(status: &crate::core::bitlocker::VolumeStatus) -> String {
    crate::tr!(status.as_str())
}

fn image_architecture_label(architecture: Option<u16>) -> &'static str {
    match architecture {
        Some(0) => "x86",
        Some(9) => "x64",
        Some(12) => "ARM64",
        Some(_) => "unsupported",
        None => "unavailable",
    }
}

fn download_failure_message(error: &DownloadWorkerError) -> String {
    let normalized = error.message.to_ascii_lowercase();
    if error.stage == DownloadFailureStage::Transfer
        && (normalized.contains("resource not found")
            || normalized.contains("http 404")
            || normalized.contains("status 404"))
    {
        return crate::tr!("服务器中的资源文件不存在或链接已失效，请刷新后重试。");
    }
    error.message.clone()
}

const ID_NAV_INSTALL: u16 = 100;
const ID_NAV_BACKUP: u16 = 101;
const ID_NAV_DOWNLOAD: u16 = 102;
const ID_NAV_TOOLS: u16 = 103;
const ID_NAV_HARDWARE: u16 = 104;
const ID_NAV_ABOUT: u16 = 105;
const ID_IMAGE_EDIT: u16 = 200;
const ID_BROWSE: u16 = 201;
const ID_PARTITIONS: u16 = 202;
const ID_FORMAT: u16 = 203;
const ID_BOOT: u16 = 204;
const ID_UNATTEND: u16 = 205;
const ID_DRIVER: u16 = 206;
const ID_REBOOT: u16 = 207;
const ID_DRIVER_COMBO: u16 = 208;
const ID_BOOT_COMBO: u16 = 209;
const ID_ADVANCED: u16 = 210;
const ID_REFRESH: u16 = 211;
const ID_PRIMARY: u16 = 212;
const ID_IMAGE_VOLUME: u16 = 213;
const ID_UNATTEND_BROWSE: u16 = 215;
const ID_UNATTEND_CLEAR: u16 = 216;
const ID_PCA_MODE: u16 = 217;
const ID_CUSTOM_INSTALL_MODE: u16 = 218;
const ID_DUAL_BOOT_SIZE: u16 = 219;
const ID_AUTOMATION_EXPORT: u16 = 220;

#[cfg(feature = "ci-automation")]
fn ci_easy_mode_shutdown_on_terminal() -> bool {
    std::env::var("LETRECOVERY_CI_EASY_MODE").is_ok_and(|run_id| {
        run_id.len() == 32
            && run_id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

#[cfg(not(feature = "ci-automation"))]
const fn ci_easy_mode_shutdown_on_terminal() -> bool {
    false
}

const fn command_button_role(id: u16) -> ButtonRole {
    if id == ID_PRIMARY {
        ButtonRole::Primary
    } else {
        ButtonRole::Secondary
    }
}

#[derive(Clone, Copy)]
struct Handles {
    brand: HWND,
    nav: [HWND; 6],
    title: HWND,
    description: HWND,
    image_label: HWND,
    image_edit: HWND,
    browse: HWND,
    image_volume_label: HWND,
    image_volume: HWND,
    partitions_label: HWND,
    partitions: HWND,
    custom_mode_label: HWND,
    custom_mode: HWND,
    dual_boot_size_label: HWND,
    dual_boot_size: HWND,
    dual_boot_size_unit: HWND,
    format: HWND,
    boot: HWND,
    unattend: HWND,
    unattend_browse: HWND,
    unattend_clear: HWND,
    unattend_path: HWND,
    driver_label: HWND,
    driver: HWND,
    reboot: HWND,
    boot_label: HWND,
    boot_mode: HWND,
    pca_label: HWND,
    pca_mode: HWND,
    automation_export: HWND,
    advanced: HWND,
    refresh: HWND,
    status: HWND,
    primary: HWND,
}

fn custom_install_mode_controls(handles: &Handles) -> [HWND; 5] {
    [
        handles.custom_mode_label,
        handles.custom_mode,
        handles.dual_boot_size_label,
        handles.dual_boot_size,
        handles.dual_boot_size_unit,
    ]
}

const fn custom_install_mode_visibility(
    install_page_visible: bool,
    image_ready: bool,
    dual_boot_selected: bool,
) -> [bool; 5] {
    let mode_visible = install_page_visible && image_ready;
    [
        mode_visible,
        mode_visible,
        mode_visible && dual_boot_selected,
        mode_visible && dual_boot_selected,
        mode_visible && dual_boot_selected,
    ]
}

struct NativeWindow {
    startup_presentation: StartupPresentation,
    page: Page,
    dpi: u32,
    font: HFONT,
    font_bold: HFONT,
    font_brand: HFONT,
    palette: theme::Palette,
    brushes: Brushes,
    handles: Option<Handles>,
    app_config: crate::core::app_config::AppConfig,
    is_pe_environment: bool,
    partitions: Vec<crate::core::disk::Partition>,
    partition_refresh_generation: u64,
    partition_refresh_in_flight: bool,
    partition_refresh_requested: bool,
    quick_partition_refresh_requested: bool,
    partition_refresh_error: Option<String>,
    partition_list_replacing: bool,
    install_selection_update_pending: bool,
    image_volumes: Vec<crate::core::dism::ImageInfo>,
    install_volume_row_presented: bool,
    install_volume_layout_transition: Option<InstallVolumeLayoutTransition>,
    effective_image_path: Option<String>,
    xp_i386_source: Option<String>,
    mounted_iso: Option<std::path::PathBuf>,
    image_request_generation: u64,
    image_edit_programmatic_change: bool,
    dual_boot_auto_size_gib: Option<u64>,
    auto_image_discovery_pending: bool,
    advanced_defaults_target: Option<String>,
    custom_unattend_path: String,
    custom_unattend_error: Option<String>,
    source_has_unattend: bool,
    pca_firmware: Option<lr_core::boot_pca::FirmwarePcaInfo>,
    pca_detection_pending: bool,
    pca_target_generation: u64,
    pca_target_key: Option<PcaTargetKey>,
    pca_target_cache: Option<PcaTargetCacheEntry>,
    pca_target_detection_pending: bool,
    pca_target_detection_error: Option<String>,
    backup_page: Option<BackupPage>,
    download_page: Option<DownloadPage>,
    download_controller: NativeDownloadController,
    machine_environment: MachineEnvironment,
    pe_catalogue: Vec<OnlinePE>,
    easy_page: Option<EasyModePage>,
    easy_controller: NativeEasyModeController,
    pending_easy_catalogue: Option<crate::download::config::EasyModeConfig>,
    easy_catalogue_generation: u64,
    pending_easy_install: Option<crate::core::native_easy_mode_controller::StartEasyInstallIntent>,
    remote_image_download: Option<RemoteImageDownload>,
    pending_remote_install: Option<PendingRemoteInstall>,
    pending_install_after_pe_download:
        Option<crate::core::native_install_controller::StartInstallIntent>,
    pending_backup_after_pe_download: Option<BackupLaunchIntent>,
    pending_expand_after_pe_download: Option<ExpandCRequest>,
    expand_from_quick_partition: bool,
    pending_bitlocker_gate: Option<PendingBitLockerGate>,
    tools_page: Option<ToolsPage>,
    hardware_page: Option<HardwareInfoPage>,
    hardware_copy_feedback: HardwareCopyFeedback,
    about_page: Option<AboutPage>,
    advanced_page: Option<AdvancedPage>,
    progress_page: Option<ProgressPage>,
    progress_visible: bool,
    close_after_task: bool,
    backup_execution: Option<BackupExecution>,
    download_worker: Option<DownloadWorker>,
    download_follow_up: Option<crate::core::native_download_controller::DownloadCompletion>,
    install_messages: Option<Receiver<InstallWorkerMessage>>,
    install_cancel: Option<Arc<AtomicBool>>,
    install_progress_phase: Option<(
        crate::core::native_install_executor::InstallExecutionPhase,
        crate::core::native_install_executor::InstallProgressRange,
    )>,
    install_auto_reboot: bool,
    install_has_pending_first_logon_software: bool,
    install_requires_secure_boot_disable: bool,
    catalogue_messages: Option<Receiver<crate::download::server_config::RemoteConfig>>,
    tool_dialogs: Vec<NativeToolDialog>,
    tool_background_jobs: usize,
    write_task_gate: WriteTaskGate,
    image_verify_cancel: Option<Arc<AtomicBool>>,
    mutating_tool_dialogs: Vec<NativeMutatingToolDialog>,
    time_sync_dialog: Option<NativeTimeSyncDialog>,
    network_reset_dialog: Option<NativeNetworkResetDialog>,
    batch_format_dialog: Option<NativeBatchFormatDialog>,
    batch_format_generation: u64,
    storage_driver_dialog: Option<NativeStorageDriverDialog>,
    storage_driver_generation: u64,
    password_reset_dialog: Option<NativePasswordResetDialog>,
    password_reset_generation: u64,
    driver_transfer_dialog: Option<NativeDriverTransferDialog>,
    boot_repair_dialog: Option<NativeBootRepairDialog>,
    boot_repair_generation: u64,
    preinstall_dialog: Option<NativePreinstallDialog>,
    /// Session-only distinction between an untouched empty default and an operator who explicitly
    /// applied an empty selection. A later dialog open must never re-check applications that the
    /// operator deliberately cleared.
    preinstall_selection_user_set: bool,
    appx_dialog: Option<NativeAppxDialog>,
    appx_generation: u64,
    nvidia_dialog: Option<NativeNvidiaRemovalDialog>,
    nvidia_generation: u64,
    partition_copy_dialog: Option<NativePartitionCopyDialog>,
    partition_copy_generation: u64,
    quick_partition_dialog: Option<NativeQuickPartitionDialog>,
    quick_partition_generation: u64,
    pending_quick_partition_command: Option<QuickPartitionDialogIntent>,
    bitlocker_manage_dialog: Option<NativeBitLockerManageDialog>,
    bitlocker_manage_generation: u64,
    pending_bitlocker_manage_command: Option<BitLockerManageDialogIntent>,
    expand_c_dialog: Option<NativeExpandCDialog>,
    expand_c_analysis: Option<
        Receiver<
            Result<
                crate::core::native_expand_c_controller::NativeExpandCAnalysis,
                crate::core::native_expand_c_controller::NativeExpandCAnalysisError,
            >,
        >,
    >,
    expand_c_execution: Option<Receiver<ExpandCWorkerMessage>>,
    hardware_inspector_dialog: Option<NativeHardwareInspectorDialog>,
    hardware_inspector_generation: u64,
    feedback_prompt: Option<diagnostics::FeedbackPrompt>,
    pe_maintenance_dialog: Option<PeMaintenanceProgressDialog>,
    tool_worker_sender: std::sync::mpsc::Sender<ToolWorkerMessage>,
    tool_worker_messages: Receiver<ToolWorkerMessage>,
    advanced_visible: bool,
    size_move_loop: bool,
    live_resize: bool,
    config: Arc<PreloadedConfig>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum StartupPresentation {
    #[default]
    Main,
    #[cfg(feature = "non-elevated-tests")]
    ProgressPreview,
    #[cfg(feature = "non-elevated-tests")]
    PeMaintenancePreview,
    #[cfg(feature = "non-elevated-tests")]
    AboutPreview,
}

impl Drop for NativeWindow {
    fn drop(&mut self) {
        if let Some(path) = self.mounted_iso.take() {
            if let Err(error) =
                crate::core::iso::IsoMounter::unmount_iso_by_path(&path.to_string_lossy())
            {
                log::warn!("卸载原生安装页 ISO 失败: {error}");
            }
        }
        unsafe {
            if !self.font.is_invalid() {
                let _ = DeleteObject(self.font);
            }
            if !self.font_bold.is_invalid() {
                let _ = DeleteObject(self.font_bold);
            }
            if !self.font_brand.is_invalid() {
                let _ = DeleteObject(self.font_brand);
            }
        }
    }
}

mod state;
use state::*;

mod messages;
use messages::*;

mod controls;
use controls::*;

mod render;
use render::*;

mod navigation;

mod install;
use install::*;

mod install_worker;

mod backup;

mod toolbox;
#[cfg(feature = "non-elevated-tests")]
use toolbox::*;

mod download;

mod dialogs;

mod diagnostics;

mod settings;

mod update;

mod startup;
pub(crate) use startup::enable_process_dpi_awareness;
pub use startup::run;
#[cfg(feature = "non-elevated-tests")]
pub use startup::{run_about_preview, run_pe_maintenance_preview, run_progress_preview};

mod storage;
use storage::*;

mod layout;
use layout::*;

mod events;
use events::*;

mod progress;

mod about;

mod paint;

mod system;
use system::*;

mod actions;
use actions::*;

mod input;
use input::*;

mod automation;

mod command;
use command::*;

mod workers;

mod catalog;
use catalog::*;

mod maintenance;
use maintenance::*;

mod tool_results;

mod audit;

#[cfg(test)]
mod layout_tests;

#[cfg(test)]
mod tests;
