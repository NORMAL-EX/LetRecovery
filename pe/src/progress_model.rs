// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! PE 进度界面的数据模型（页面、流程种类、详情页内容）与预览数据。原来在旧的 Win32 进度窗口模块里，
//! 旧窗口已删除，新界面（fluent_progress）继续用这些。
#![allow(dead_code, unused_imports, clippy::all)]

#[cfg(any(test, feature = "non-elevated-tests"))]
use crate::app::{WorkerMessage, MAX_WORKER_MESSAGES_PER_POLL};
use crate::app::{WorkflowRecoverySnapshot, WorkflowSession};
use crate::core::config::{ConfigFileManager, OperationType};
use crate::core::config::{DriverActionMode, InstallConfig};
use crate::ui::progress::{BackupStep, InstallStep, ProgressState};
use lr_core::boot_pca::BootPcaMode;
use lr_core::operation::OperationStatus;
use std::fmt;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativePage {
    #[default]
    Overview,
    Progress,
    AdvancedOptions,
    Error,
    Recovery,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkflowKind {
    Install,
    Backup,
    Expand,
    #[default]
    Missing,
}

impl From<Option<OperationType>> for WorkflowKind {
    fn from(value: Option<OperationType>) -> Self {
        match value {
            Some(OperationType::Install) => Self::Install,
            Some(OperationType::Backup) => Self::Backup,
            Some(OperationType::Expand) => Self::Expand,
            None => Self::Missing,
        }
    }
}

/// Owns presentation routing separately from the workflow state.
///
/// `navigate` never replaces `workflow`, which lets later PE parts migrate one complete page at a
/// time without restarting the install/backup/expand worker or losing its receiver/checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeWindowState<W> {
    pub page: NativePage,
    pub workflow: W,
}

impl<W> NativeWindowState<W> {
    pub fn new(workflow: W) -> Self {
        Self {
            page: NativePage::Overview,
            workflow,
        }
    }

    pub fn navigate(&mut self, page: NativePage) {
        self.page = page;
    }

    #[cfg(test)]
    pub fn into_workflow(self) -> W {
        self.workflow
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetailRow {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AdvancedOptionsSummary {
    pub rows: Vec<DetailRow>,
}

impl AdvancedOptionsSummary {
    pub(crate) fn from_install_config(config: &InstallConfig) -> Self {
        let mut rows = vec![
            row(
                crate::tr!("无人值守安装"),
                enabled_text(config.unattended || !config.custom_unattend_file.is_empty()),
            ),
            row(crate::tr!("驱动处理"), driver_action_text(config)),
            row(
                crate::tr!("安装 CAB 更新包"),
                enabled_text(config.install_cab_packages),
            ),
            row(
                crate::tr!("移除快捷方式小箭头"),
                enabled_text(config.remove_shortcut_arrow),
            ),
            row(
                crate::tr!("恢复经典右键菜单"),
                enabled_text(config.restore_classic_context_menu),
            ),
            row(
                crate::tr!("跳过 Windows 11 联网要求"),
                enabled_text(config.bypass_nro),
            ),
            row(
                crate::tr!("移除 Windows Update"),
                enabled_text(config.disable_windows_update),
            ),
            row(
                crate::tr!("移除 Defender 与 Windows 安全中心"),
                enabled_text(config.disable_windows_defender),
            ),
            row(
                crate::tr!("禁用保留存储"),
                enabled_text(config.disable_reserved_storage),
            ),
            row(
                crate::tr!("禁用用户账户控制（UAC）"),
                enabled_text(config.disable_uac),
            ),
            row(
                crate::tr!("禁用设备自动加密"),
                enabled_text(config.disable_device_encryption),
            ),
            row(
                crate::tr!("移除指定预装应用"),
                enabled_text(config.remove_uwp_apps),
            ),
            row(
                crate::tr!("导入存储控制器驱动"),
                enabled_text(config.import_storage_controller_drivers),
            ),
            row(
                crate::tr!("自定义用户名"),
                configured_text(&config.custom_username),
            ),
            row(
                crate::tr!("自定义系统盘卷标"),
                configured_text(&config.volume_label),
            ),
            row(
                crate::tr!("自定义无人值守文件"),
                configured_text(&config.custom_unattend_file),
            ),
            row(crate::tr!("启动模式"), boot_mode_text(config.boot_mode)),
            row(crate::tr!("启动签名"), pca_mode_text(config.boot_pca_mode)),
        ];
        if config.is_xp {
            rows.push(row(
                crate::tr!("XP 注入 USB3 驱动"),
                enabled_text(config.xp_inject_usb3_driver),
            ));
            rows.push(row(
                crate::tr!("XP 注入 NVMe 驱动"),
                enabled_text(config.xp_inject_nvme_driver),
            ));
        } else if config.win7_uefi_patch
            || config.win7_inject_usb3_driver
            || config.win7_inject_nvme_driver
        {
            rows.extend(
                [
                    row(
                        crate::tr!("Windows 7 UEFI 补丁"),
                        enabled_text(config.win7_uefi_patch),
                    ),
                    row(
                        crate::tr!("Windows 7 注入 USB3 驱动"),
                        enabled_text(config.win7_inject_usb3_driver),
                    ),
                    row(
                        crate::tr!("Windows 7 注入 NVMe 驱动"),
                        enabled_text(config.win7_inject_nvme_driver),
                    ),
                    row(
                        crate::tr!("尝试修复 0xA5（禁用处理器电源驱动）"),
                        enabled_text(config.win7_fix_acpi_bsod),
                    ),
                    row(
                        crate::tr!("Windows 7 修复存储控制器蓝屏"),
                        enabled_text(config.win7_fix_storage_bsod),
                    ),
                ]
                .into_iter()
                .skip(1)
                .take(2),
            );
        }
        Self { rows }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetailPageContent {
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<DetailRow>,
    pub note: String,
}

pub(crate) fn page_content(
    page: NativePage,
    workflow: WorkflowKind,
    progress: &ProgressState,
    recovery: &WorkflowRecoverySnapshot,
    advanced: Option<&AdvancedOptionsSummary>,
) -> DetailPageContent {
    match page {
        NativePage::AdvancedOptions => DetailPageContent {
            title: crate::tr!("高级选项"),
            subtitle: crate::tr!("以下选项来自本次安装配置，仅供核对。"),
            rows: advanced
                .map(|summary| summary.rows.clone())
                .unwrap_or_else(|| {
                    vec![row(
                        crate::tr!("状态"),
                        crate::tr!("本次任务没有可显示的安装高级选项。"),
                    )]
                }),
            note: crate::tr!("此页面不会修改配置，也不会重新启动安装任务。"),
        },
        NativePage::Error => DetailPageContent {
            title: crate::tr!("操作失败"),
            subtitle: crate::tr!("任务已停止，请根据以下信息检查环境。"),
            rows: vec![
                row(crate::tr!("任务类型"), workflow_text(workflow)),
                row(
                    crate::tr!("失败阶段"),
                    current_step_text(progress, workflow),
                ),
                row(crate::tr!("结果"), crate::tr!("操作未完成")),
                row(
                    crate::tr!("诊断信息"),
                    crate::tr!("详细错误已写入 LetRecoveryPE.log。"),
                ),
            ],
            note: crate::tr!("请修正问题后从原入口重新开始；程序不会自动重试非幂等步骤。"),
        },
        NativePage::Recovery => recovery_content(workflow, progress, recovery),
        NativePage::Overview | NativePage::Progress => DetailPageContent {
            title: String::new(),
            subtitle: String::new(),
            rows: Vec::new(),
            note: String::new(),
        },
    }
}

fn recovery_content(
    workflow: WorkflowKind,
    progress: &ProgressState,
    recovery: &WorkflowRecoverySnapshot,
) -> DetailPageContent {
    let mut rows = vec![
        row(crate::tr!("任务类型"), workflow_text(workflow)),
        row(
            crate::tr!("当前步骤"),
            current_step_text(progress, workflow),
        ),
        row(
            crate::tr!("总体进度"),
            format!("{}%", progress.overall_progress),
        ),
        row(crate::tr!("工作线程"), worker_state_text(recovery)),
    ];
    if let Some(checkpoint) = &recovery.checkpoint {
        rows.extend([
            row(
                crate::tr!("检查点状态"),
                checkpoint_status_text(checkpoint.status),
            ),
            row(
                crate::tr!("检查点步骤"),
                checkpoint
                    .current_step
                    .as_deref()
                    .map(|step| crate::tr!(step))
                    .unwrap_or_else(|| crate::tr!("尚未记录步骤")),
            ),
            row(crate::tr!("检查点修订"), checkpoint.revision.to_string()),
            row(
                crate::tr!("上次任务中断记录"),
                if checkpoint.previous_interrupted {
                    crate::tr!("已生成脱敏诊断摘要")
                } else {
                    crate::tr!("未检测到")
                },
            ),
            row(
                crate::tr!("支持信息"),
                if checkpoint.support_bundle_available {
                    crate::tr!("已生成 LetRecovery-support.json")
                } else {
                    crate::tr!("尚未生成")
                },
            ),
        ]);
    } else {
        rows.push(row(
            crate::tr!("检查点状态"),
            crate::tr!("当前没有可用的检查点摘要"),
        ));
    }
    DetailPageContent {
        title: crate::tr!("恢复信息"),
        subtitle: crate::tr!("查看当前任务的只读检查点与安全收尾状态。"),
        rows,
        note: crate::tr!("检查点仅用于诊断，不表示可以从断点继续执行。"),
    }
}

fn row(label: impl Into<String>, value: impl Into<String>) -> DetailRow {
    DetailRow {
        label: label.into(),
        value: value.into(),
    }
}

fn enabled_text(enabled: bool) -> String {
    if enabled {
        crate::tr!("已启用")
    } else {
        crate::tr!("未启用")
    }
}

fn configured_text(value: &str) -> String {
    if value.trim().is_empty() {
        crate::tr!("未配置")
    } else {
        crate::tr!("已配置（内容已隐藏）")
    }
}

fn driver_action_text(config: &InstallConfig) -> String {
    match config.driver_action_mode {
        DriverActionMode::None if config.restore_drivers => crate::tr!("自动导入（兼容配置）"),
        DriverActionMode::None => crate::tr!("无"),
        DriverActionMode::SaveOnly => crate::tr!("仅保存"),
        DriverActionMode::AutoImport => crate::tr!("自动导入"),
    }
}

fn boot_mode_text(mode: u8) -> String {
    match mode {
        1 => crate::tr!("UEFI"),
        2 => crate::tr!("Legacy"),
        _ => crate::tr!("自动"),
    }
}

fn pca_mode_text(mode: BootPcaMode) -> String {
    match mode {
        BootPcaMode::Auto => crate::tr!("自动"),
        BootPcaMode::Pca2011 => crate::tr!("PCA2011"),
        BootPcaMode::Pca2023 => crate::tr!("PCA2023"),
    }
}

fn workflow_text(workflow: WorkflowKind) -> String {
    match workflow {
        WorkflowKind::Install => crate::tr!("系统安装"),
        WorkflowKind::Backup => crate::tr!("系统备份"),
        WorkflowKind::Expand => crate::tr!("无损扩大系统盘"),
        WorkflowKind::Missing => crate::tr!("未知任务"),
    }
}

fn current_step_text(progress: &ProgressState, workflow: WorkflowKind) -> String {
    if !progress.has_current_step {
        return crate::tr!("正在准备操作...");
    }
    match workflow {
        WorkflowKind::Install => crate::tr!(progress.current_install_step.name()),
        WorkflowKind::Backup => crate::tr!(progress.current_backup_step.name()),
        WorkflowKind::Expand => progress
            .status_message
            .split(['\r', '\n'])
            .next()
            .filter(|value| !value.trim().is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| crate::tr!("无损扩大分区")),
        WorkflowKind::Missing => crate::tr!("未知"),
    }
}

fn worker_state_text(recovery: &WorkflowRecoverySnapshot) -> String {
    if recovery.worker_finished {
        crate::tr!("工作线程已结束")
    } else if recovery.worker_started {
        crate::tr!("正在运行或安全收尾")
    } else {
        crate::tr!("尚未启动")
    }
}

fn checkpoint_status_text(status: OperationStatus) -> String {
    match status {
        OperationStatus::Pending => crate::tr!("等待中"),
        OperationStatus::Running => crate::tr!("进行中"),
        OperationStatus::Interrupted => crate::tr!("已中断"),
        OperationStatus::Failed => crate::tr!("失败"),
        OperationStatus::Cancelled => crate::tr!("已取消"),
        OperationStatus::Succeeded => crate::tr!("已完成"),
    }
}

#[cfg(any(test, feature = "non-elevated-tests"))]
pub(crate) fn seed_running_preview(
    sender: &std::sync::mpsc::Sender<WorkerMessage>,
    operation_type: OperationType,
) {
    match operation_type {
        OperationType::Install => {
            let _ = sender.send(WorkerMessage::SetInstallStep(InstallStep::VerifyImage));
            let _ = sender.send(WorkerMessage::SetProgress(100));
            let _ = sender.send(WorkerMessage::SetInstallStep(InstallStep::FormatPartition));
            let _ = sender.send(WorkerMessage::SetProgress(100));
            let _ = sender.send(WorkerMessage::SetInstallStep(InstallStep::ApplyImage));
            let _ = sender.send(WorkerMessage::SetProgress(58));
        }
        OperationType::Backup => {
            let _ = sender.send(WorkerMessage::SetBackupStep(BackupStep::ReadConfig));
            let _ = sender.send(WorkerMessage::SetProgress(100));
            let _ = sender.send(WorkerMessage::SetBackupStep(BackupStep::CaptureImage));
            let _ = sender.send(WorkerMessage::SetProgress(58));
        }
        OperationType::Expand => {
            let _ = sender.send(WorkerMessage::SetProgress(58));
        }
    }
    for index in 0..MAX_WORKER_MESSAGES_PER_POLL {
        let _ = sender.send(WorkerMessage::SetProgress(58));
        let _ = sender.send(WorkerMessage::SetStatus(format!(
            "UI message-flood preview {index}"
        )));
    }
}
