use super::InstallExecutionPhase;

/// Stable backend code for a PE boot entry that bcdedit could not write because the process was
/// ended without reporting anything (most likely security software). The UI keys its dedicated
/// guidance on this code instead of on localized text.
pub const PE_BOOT_CHANGE_BLOCKED: &str = "pe_boot_change_blocked";

#[derive(Debug)]
pub struct InstallBackendError {
    pub code: &'static str,
    pub detail: lr_core::operation::Failure,
    kind: lr_core::operation::OperationErrorKind,
}

impl InstallBackendError {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self::from_source(code, anyhow::Error::msg(detail.into()))
    }

    pub fn from_source(code: &'static str, source: anyhow::Error) -> Self {
        Self {
            code,
            detail: lr_core::operation::Failure::new(source),
            kind: lr_core::operation::OperationErrorKind::Unknown,
        }
    }

    pub fn cancelled(detail: impl Into<String>) -> Self {
        Self {
            kind: lr_core::operation::OperationErrorKind::Cancelled,
            ..Self::new("cancelled", detail)
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.kind == lr_core::operation::OperationErrorKind::Cancelled
    }

    pub fn with_rollback(
        mut self,
        secondary_code: &'static str,
        result: anyhow::Result<()>,
    ) -> Self {
        if result.is_err() {
            self.detail = self.detail.context(self.code);
            self.code = secondary_code;
        }
        self.detail = self.detail.with_recovery(result);
        self
    }
}

impl std::fmt::Display for InstallBackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for InstallBackendError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.detail.primary().as_ref())
    }
}

#[derive(Debug)]
pub enum InstallExecutionError {
    DevelopmentBuildDenied,
    MissingStableTarget,
    BitLockerUnlockRequired,
    XpTextModeRequiresBootRepair,
    Cancelled,
    Backend {
        phase: InstallExecutionPhase,
        source: InstallBackendError,
    },
}

impl InstallExecutionError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::DevelopmentBuildDenied => "development_build_denied",
            Self::MissingStableTarget => "missing_stable_target",
            Self::BitLockerUnlockRequired => "bitlocker_unlock_required",
            Self::XpTextModeRequiresBootRepair => "xp_text_mode_requires_boot_repair",
            Self::Cancelled => "cancelled",
            Self::Backend { source, .. } => source.code,
        }
    }

    /// Whether the PE boot entry was most likely blocked by security software.
    pub fn boot_change_blocked(&self) -> bool {
        matches!(self, Self::Backend { source, .. } if source.code == PE_BOOT_CHANGE_BLOCKED)
    }

    /// Returns a concise localized message suitable for the progress page.
    ///
    /// Backend `detail` is intentionally excluded here: it remains available through
    /// [`std::fmt::Display`] for logs and support diagnostics. Source-image verification uses a
    /// fixed, non-sensitive support code plus common causes so a screenshot remains actionable.
    pub fn user_message(&self) -> String {
        if self.boot_change_blocked() {
            return crate::tr!("安全软件拦截了启动项修改。安装已安全停止，电脑没有任何改动。");
        }
        match self {
            Self::DevelopmentBuildDenied => {
                crate::tr!("开发测试构建禁止执行真实系统安装。")
            }
            Self::MissingStableTarget => {
                crate::tr!("目标分区状态已变化，安装已在写入前停止。请刷新分区后重试。")
            }
            Self::BitLockerUnlockRequired => {
                crate::tr!("目标分区已被 BitLocker 锁定。请先解锁分区，再重新开始安装。")
            }
            Self::XpTextModeRequiresBootRepair => crate::tr!(
                "XP/2003 文本模式安装必须同时写入 NT5 引导。请启用“添加引导”后重试。"
            ),
            Self::Cancelled => crate::tr!("安装已取消。"),
            Self::Backend {
                phase: InstallExecutionPhase::VerifySourceImage,
                ..
            } => crate::tr!(
                "系统镜像校验失败，未复制到 PE 环境。\r\n可能原因：镜像损坏或下载不完整、SWM 分卷缺失、源磁盘读取异常，或安全软件拦截校验组件（诊断代码：IMG_VERIFY_FAILED）。"
            ),
            Self::Backend {
                phase: InstallExecutionPhase::VerifyPcaBeforeDiskWrite,
                source,
            } if matches!(
                source.code,
                "storage_driver_hardware_enumeration"
                    | "storage_driver_selection"
                    | "storage_driver_package_verification"
            ) => crate::tr!(
                "启动存储控制器驱动检查失败，尚未继续写入目标系统。请通过错误弹窗打开日志文件。"
            ),
            Self::Backend {
                phase: InstallExecutionPhase::SelectDataPartition,
                source,
            } if source.code == "scatter_no_space" => crate::tr!(
                "无法新建数据分区，已有分区的剩余空间也放不下全部安装文件。请释放其他分区的空间后重试；镜像不能分块时，需要有一个分区能单独放下镜像。"
            ),
            Self::Backend {
                phase: InstallExecutionPhase::SelectDataPartition,
                source,
            } if source.code == "scatter_requires_new_pe" => crate::tr!(
                "当前 PE 版本太旧，不支持把安装文件分散放在已有分区。请更新 PE（用新版 PE端 重新打包）后重试。"
            ),
            Self::Backend {
                phase: InstallExecutionPhase::SelectDataPartition,
                source,
            } if source.code == "no_data_partition" => crate::tr!(
                "没有任何单个分区能容纳全部安装文件。多个分区末尾的空闲区彼此不连续，不能合并成一个普通数据分区；程序不会把磁盘转换为动态跨区卷。请释放一个分区的空间，或连接容量足够的外置磁盘。"
            ),
            // The capacity precheck already wrote a translated, actionable sentence (required size,
            // partition, available size); a generic phase message would hide it.
            Self::Backend { source, .. }
                if matches!(source.code, "target_too_small" | "dual_boot_source_too_small") =>
            {
                source.detail.to_string()
            }
            Self::Backend { phase, .. } => phase.user_failure_message(),
        }
    }
}

impl InstallExecutionPhase {
    fn user_failure_message(self) -> String {
        match self {
            Self::InspectBitLocker | Self::AwaitBitLockerDecryption => {
                crate::tr!("无法确认目标分区的 BitLocker 状态，安装已安全停止。")
            }
            Self::VerifyPcaBeforeDiskWrite | Self::PersistPcaCompatibilityPackage => {
                crate::tr!("启动签名兼容性检查失败，尚未继续写入目标系统。")
            }
            Self::ResolveStableTarget
            | Self::RunDiskpartScripts
            | Self::ResolveTargetAfterDiskpart
            | Self::FormatTarget => {
                crate::tr!("准备目标磁盘或分区失败，安装已停止。")
            }
            Self::ExportHostDrivers
            | Self::ProcessDrivers
            | Self::ExportDriversToPeData
            | Self::StageUserDrivers => crate::tr!("处理系统驱动失败，安装已停止。"),
            Self::ApplyXpTextModeSource | Self::ApplyGhostImage | Self::ApplyWimImage => {
                crate::tr!("释放系统镜像失败，安装已停止。")
            }
            Self::RepairBoot => crate::tr!("写入 Windows 启动文件失败，安装已停止。"),
            Self::StageDirectPreinstalledSoftware => {
                crate::tr!("准备预装软件到新系统失败，安装已停止。")
            }
            Self::ApplyAdvancedOptions => {
                crate::tr!("应用安装高级选项失败，安装已停止。")
            }
            Self::PreparePreinstalledSoftware => {
                crate::tr!("下载预装软件失败，尚未开始修改目标系统。")
            }
            Self::FinishDirectInstall => crate::tr!("完成系统安装时发生错误。"),
            Self::VerifyPeEnvironment | Self::InstallPeBootEntry | Self::SelectDataPartition => {
                crate::tr!("准备 PE 安装环境失败，未进入重启阶段。")
            }
            Self::VerifySourceImage => crate::tr!("系统镜像校验失败，未复制到 PE 环境。"),
            Self::CopySourceImage => crate::tr!("复制系统镜像到 PE 数据分区失败。"),
            Self::StagePreinstalledSoftware => crate::tr!("复制预装软件到 PE 数据分区失败。"),
            Self::StageUefiSeven => crate::tr!("准备 UEFISeven 启动文件失败。"),
            Self::WritePeInstallConfig => crate::tr!("写入 PE 安装配置失败，未进入重启阶段。"),
            Self::ReadyToRebootIntoPe => crate::tr!("完成 PE 安装交接时发生错误。"),
        }
    }
}

impl std::fmt::Display for InstallExecutionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DevelopmentBuildDenied => formatter
                .write_str("installation execution is disabled in non-elevated development builds"),
            Self::MissingStableTarget => {
                formatter.write_str("a stable disk and partition identity is required")
            }
            Self::BitLockerUnlockRequired => {
                formatter.write_str("BitLocker volumes must be unlocked before installation")
            }
            Self::XpTextModeRequiresBootRepair => {
                formatter.write_str("XP/2003 text-mode installation requires NT5 boot preparation")
            }
            Self::Cancelled => formatter.write_str("installation was cancelled"),
            Self::Backend { phase, source } => write!(
                formatter,
                "installation phase {} failed ({}): {}",
                phase.name(),
                source.code,
                source.detail
            ),
        }
    }
}

impl std::error::Error for InstallExecutionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Backend { source, .. } => Some(source),
            _ => None,
        }
    }
}
