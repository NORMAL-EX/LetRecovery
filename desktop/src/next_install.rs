// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面的系统安装：规则与经典安装页相同。
//!
//! 镜像识别（含 ISO 挂载）、可安装映像筛选、三种安装模式及最后确认、选项、Win7/XP 存储驱动默认值、
//! 无人值守默认值、启动签名（PCA）校验、执行前的目标身份与 BitLocker 复核、PE 下载、执行与完成后的
//! 重启规则，都调用经典界面使用的同一批函数。新界面没有高级选项页，高级选项沿用已保存的设置
//! （可在经典界面中修改）；存储驱动默认值按“刚选好镜像和目标”时的规则重新计算，与经典界面一致。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::core::disk::Partition;
use crate::core::dism::ImageInfo;
use crate::core::native_install_controller::{
    windows7_driver_defaults, InstallMode as CoreMode, InstallTarget, NativeInstallState,
    SelectedImageMetadata, StartInstallIntent,
};
use crate::core::native_install_executor::{
    BitLockerRequirement, InstallExecutionContext, InstallExecutionEvent, InstallExecutionOutcome,
    NativeInstallExecutor, StableTargetIdentity,
};
use crate::core::ui_state::{BootModeSelection, DriverAction, InstallPrefs};
use crate::download::config::OnlinePE;
use crate::ui_support::install_support::{
    cached_disk_bus_type, classify_stable_target_probe, install_stage_label,
    reconcile_dual_boot_size_gib, StableTargetProbeResult,
};
use next_ui::{
    InstallCheck, InstallForm, InstallImage, InstallMode, InstallOptions, InstallTargetRow,
    JobEvent, JobOutcome, ToolConfirm,
};

/// 安装页的会话状态（镜像、目标分区、最后确认过的分区方案）
#[derive(Default)]
pub(crate) struct InstallSession {
    effective_path: Option<String>,
    volumes: Vec<ImageInfo>,
    mounted_iso: Option<PathBuf>,
    xp_source: Option<String>,
    targets: Vec<Partition>,
    firmware: Option<lr_core::boot_pca::FirmwarePcaInfo>,
    /// 自定义应答文件（已通过校验）
    custom_unattend: Option<String>,
    /// 全盘重装 / 双系统：最后确认时算出的方案，开始时必须与表单一致
    confirmed_plan: Option<(InstallForm, lr_core::custom_install::CustomInstallPlan)>,
}

impl InstallSession {
    fn is_gho(&self) -> bool {
        self.effective_path.as_deref().is_some_and(|path| {
            Path::new(path)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "gho" | "ghs"))
        })
    }

    fn selected_volume(&self, index: usize) -> Option<&ImageInfo> {
        self.volumes.get(index)
    }

    fn metadata(&self, index: usize) -> Option<SelectedImageMetadata> {
        if self.is_gho() {
            return None;
        }
        self.selected_volume(index)
            .map(|image| SelectedImageMetadata {
                volume_index: image.index,
                major_version: image.major_version,
                minor_version: image.minor_version,
                build: image.build,
                architecture: image.architecture,
            })
    }

    fn space_requirement(&self, index: usize) -> lr_core::custom_install::ImageSpaceRequirement {
        self.selected_volume(index)
            .map(|image| {
                lr_core::custom_install::image_space_requirement(
                    image.size_bytes,
                    image.hard_link_bytes,
                )
            })
            .unwrap_or_else(lr_core::custom_install::ImageSpaceRequirement::fallback)
    }

    fn target(&self, index: usize) -> Option<InstallTarget> {
        let partition = self.targets.get(index)?;
        let disk_bus_type = partition
            .disk_number
            .and_then(|disk| cached_disk_bus_type(disk, "[INSTALL TARGET]"));
        Some(InstallTarget {
            partition: partition.letter.clone(),
            disk_number: partition.disk_number,
            partition_number: partition.partition_number,
            disk_size_bytes: partition.disk_size_bytes,
            partition_offset_bytes: partition.partition_offset_bytes,
            partition_size_bytes: partition.partition_size_bytes,
            stable_identity: partition.stable_identity,
            disk_bus_type,
            style: partition.partition_style,
            is_current_system: partition.is_system_partition,
            has_windows: partition.has_windows,
        })
    }
}

fn driver_action(index: usize) -> DriverAction {
    match index {
        1 => DriverAction::SaveOnly,
        2 => DriverAction::None,
        _ => DriverAction::AutoImport,
    }
}

fn boot_mode(index: usize) -> BootModeSelection {
    match index {
        1 => BootModeSelection::UEFI,
        2 => BootModeSelection::Legacy,
        _ => BootModeSelection::Auto,
    }
}

pub(crate) fn options_from_prefs(prefs: &InstallPrefs) -> InstallOptions {
    InstallOptions {
        format: prefs.format_partition,
        add_boot: prefs.repair_boot,
        unattended: prefs.unattended_install,
        driver: match prefs.driver_action {
            DriverAction::AutoImport => 0,
            DriverAction::SaveOnly => 1,
            DriverAction::None => 2,
        },
        auto_reboot: prefs.auto_reboot,
        boot_mode: match prefs.boot_mode {
            BootModeSelection::Auto => 0,
            BootModeSelection::UEFI => 1,
            BootModeSelection::Legacy => 2,
        },
        boot_pca: match prefs.boot_pca_mode {
            lr_core::boot_pca::BootPcaMode::Auto => 0,
            lr_core::boot_pca::BootPcaMode::Pca2011 => 1,
            lr_core::boot_pca::BootPcaMode::Pca2023 => 2,
        },
    }
}

pub(crate) fn apply_options(prefs: &mut InstallPrefs, options: &InstallOptions) {
    prefs.format_partition = options.format;
    prefs.repair_boot = options.add_boot;
    prefs.unattended_install = options.unattended;
    prefs.driver_action = driver_action(options.driver);
    prefs.auto_reboot = options.auto_reboot;
    prefs.boot_mode = boot_mode(options.boot_mode);
    prefs.boot_pca_mode = match options.boot_pca {
        1 => lr_core::boot_pca::BootPcaMode::Pca2011,
        2 => lr_core::boot_pca::BootPcaMode::Pca2023,
        _ => lr_core::boot_pca::BootPcaMode::Auto,
    };
}

/// 读取镜像（后台线程）
pub(crate) fn inspect(
    session: &std::sync::Mutex<InstallSession>,
    prefs: &InstallPrefs,
    path: &Path,
) -> Result<InstallImage, String> {
    use crate::core::native_image_source::{inspect_image_source, InspectedImageSource};
    // 换镜像前卸载上一次挂载的 ISO（与经典界面相同）
    let previous = super::next_backend::lock(session).mounted_iso.take();
    if let Some(previous) = previous {
        if let Err(error) =
            crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy())
        {
            log::warn!("切换镜像前卸载 ISO 失败: {error}");
        }
    }
    {
        let mut s = super::next_backend::lock(session);
        s.effective_path = None;
        s.volumes.clear();
        s.xp_source = None;
        s.confirmed_plan = None;
        if s.firmware.is_none() {
            s.firmware = Some(lr_core::boot_pca::inspect_firmware_pca());
        }
    }
    let source = inspect_image_source(path).map_err(|error| error.to_string())?;
    let mut s = super::next_backend::lock(session);
    let mut note = String::new();
    match source {
        InspectedImageSource::WimFamily {
            effective_image_path,
            volumes,
            mounted_iso,
            ..
        } => {
            s.effective_path = Some(effective_image_path.to_string_lossy().into_owned());
            s.volumes = volumes
                .into_iter()
                .filter(crate::core::dism::is_installable_image)
                .collect();
            s.mounted_iso = mounted_iso;
            if s.volumes.is_empty() {
                return Err(crate::tr!("系统镜像中没有可用的安装卷。"));
            }
        }
        InspectedImageSource::Ghost { path } => {
            s.effective_path = Some(path.to_string_lossy().into_owned());
            note = crate::tr!("Ghost 镜像已就绪。");
        }
        InspectedImageSource::XpTextMode {
            i386_directory,
            mounted_iso,
            ..
        } => {
            s.xp_source = Some(i386_directory.to_string_lossy().into_owned());
            s.mounted_iso = mounted_iso;
            note = crate::tr!("已识别 XP/2003 文本模式安装源。");
        }
    }
    // 镜像自带应答文件时，无人值守默认不勾选（与经典界面相同）
    let source_has_unattend = match (&s.xp_source, &s.effective_path) {
        (Some(xp), _) => crate::core::native_image_source::source_has_unattend(Path::new(xp), 1),
        (None, Some(path)) => crate::core::native_image_source::source_has_unattend(
            Path::new(path),
            s.volumes.first().map_or(1, |image| image.index),
        ),
        _ => false,
    };
    Ok(InstallImage {
        path: path.display().to_string(),
        volumes: s.volumes.iter().map(|image| image.name.clone()).collect(),
        note,
        unattended_default: prefs.unattended_install && !source_has_unattend,
    })
}

/// 在线镜像（还没下载）：用 Range 读到的映像信息填进会话，高级选项按版本显示；下载完成后再读本地文件
pub(crate) fn set_remote_volumes(
    session: &std::sync::Mutex<InstallSession>,
    prefs: &InstallPrefs,
    volumes: Vec<ImageInfo>,
) -> Result<InstallImage, String> {
    let mut s = super::next_backend::lock(session);
    s.effective_path = None;
    s.xp_source = None;
    s.volumes = volumes
        .into_iter()
        .filter(crate::core::dism::is_installable_image)
        .collect();
    if s.volumes.is_empty() {
        return Err(crate::tr!("系统镜像中没有可用的安装卷。"));
    }
    Ok(InstallImage {
        path: crate::tr!("在线镜像"),
        volumes: s.volumes.iter().map(|image| image.name.clone()).collect(),
        note: crate::tr!("已在线读取镜像信息。"),
        unattended_default: prefs.unattended_install,
    })
}

/// 设置或清除自定义应答文件；内容校验与经典界面相同（XP/2003 为 winnt.sif）
pub(crate) fn set_custom_unattend(
    session: &std::sync::Mutex<InstallSession>,
    path: Option<&Path>,
) -> Result<(), String> {
    let Some(path) = path else {
        super::next_backend::lock(session).custom_unattend = None;
        return Ok(());
    };
    let content = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let body = content.trim_start_matches('\u{feff}');
    let path_text = path.to_string_lossy().into_owned();
    let is_sif =
        path_text.to_ascii_lowercase().ends_with(".sif") || body.trim_start().starts_with('[');
    let result = if is_sif {
        crate::core::install_config::validate_winnt_sif(&content)
    } else {
        crate::core::install_config::validate_unattend_xml(&content)
    };
    result.map_err(|error| error.to_string())?;
    let mut s = super::next_backend::lock(session);
    s.custom_unattend = Some(path_text);
    s.confirmed_plan = None;
    Ok(())
}

pub(crate) fn custom_unattend(session: &std::sync::Mutex<InstallSession>) -> Option<String> {
    super::next_backend::lock(session).custom_unattend.clone()
}

/// 卸载安装页挂载的 ISO（新界面关闭时）
pub(crate) fn release(session: &std::sync::Mutex<InstallSession>) {
    let mounted = super::next_backend::lock(session).mounted_iso.take();
    if let Some(iso) = mounted {
        if let Err(error) =
            crate::core::iso::IsoMounter::unmount_iso_by_path(&iso.to_string_lossy())
        {
            log::warn!("[新界面] 卸载 ISO 失败: {error}");
        }
    }
}

/// 重新读取目标分区（后台线程）
pub(crate) fn targets(
    session: &std::sync::Mutex<InstallSession>,
) -> Result<Vec<InstallTargetRow>, String> {
    #[cfg(feature = "ui-demo")]
    let partitions = crate::core::ui_demo::partitions();
    #[cfg(not(feature = "ui-demo"))]
    let partitions = crate::core::disk::DiskManager::get_install_candidates().map_err(|error| {
        log::warn!("[新界面] 读取安装目标失败: {error}");
        crate::tr!("刷新分区信息失败，请手动刷新后重试。")
    })?;
    let rows = partitions
        .iter()
        .map(|p| InstallTargetRow {
            volume: p.letter.clone(),
            label: p.label.clone(),
            total: crate::ui_support::format::format_capacity_mb(p.total_size_mb),
            free: crate::ui_support::format::format_capacity_mb(p.free_size_mb),
            bitlocker: crate::tr!(p.bitlocker_status.as_str()),
            status: if let Some(obstacle) = p.install_obstacle() {
                crate::tr!("无法选择：{}", obstacle)
            } else if p.is_system_partition {
                crate::tr!("当前系统")
            } else if p.has_windows {
                crate::tr!("已有系统")
            } else {
                crate::tr!("空闲")
            },
        })
        .collect();
    let mut s = super::next_backend::lock(session);
    s.targets = partitions;
    s.confirmed_plan = None;
    Ok(rows)
}

/// 安装页现在列出的分区
pub(crate) fn target_list(
    session: &std::sync::Mutex<InstallSession>,
) -> Vec<crate::core::disk::Partition> {
    super::next_backend::lock(session).targets.clone()
}

/// 硬盘报告的容量和资源管理器对不上，而且按它报告的数字装不下：多半是误报，开始之前问用户
pub(crate) fn space_doubt(
    session: &std::sync::Mutex<InstallSession>,
    form: &InstallForm,
    keep_files: bool,
) -> Option<next_ui::SpaceDoubt> {
    let s = super::next_backend::lock(session);
    let target = s.targets.get(form.target)?;
    let image = s.selected_volume(form.volume)?;
    let demand = lr_core::apply_capacity::Demand::new(
        s.effective_path.as_deref().unwrap_or_default(),
        image.size_bytes,
        image.hard_link_bytes,
        image.build,
    );
    let conflict =
        lr_core::storage_truth::conflict_for(target.letter.chars().next()?, target.disk_number)?;
    let doubt = judge_space(form.mode, demand, conflict, target)?;
    // 不格式化时重启以后不会再核对，真的不够就不能放行；开始安装时会说明还差多少
    let formats = form.mode == InstallMode::FullDisk || (form.options.format && !keep_files);
    if !doubt.enough && !formats {
        return None;
    }
    log::warn!("[新界面] 空间不足可能是误报: {conflict:?} {demand:?} → {doubt:?}");
    Some(doubt)
}

/// `conflict`：哪个数字是假的。按假数字装不下才需要问
fn judge_space(
    mode: InstallMode,
    demand: lr_core::apply_capacity::Demand,
    conflict: lr_core::storage_truth::SizeConflict,
    target: &Partition,
) -> Option<next_ui::SpaceDoubt> {
    use lr_core::storage_truth::Subject;
    let whole_disk = matches!(conflict.subject, Subject::Disk(_));
    // 双系统要的是能缩出多少，由 Windows 说了算；只重装一个分区时，整块硬盘报告多大没有关系
    match mode {
        InstallMode::DualBoot => return None,
        InstallMode::Reinstall if whole_disk => return None,
        _ => {}
    }
    if demand.fits(conflict.reported) {
        return None;
    }
    Some(next_ui::SpaceDoubt {
        drive: target.letter.clone(),
        shown_total: target.total_size_mb << 20,
        shown_free: target.free_size_bytes,
        reported: conflict.reported,
        whole_disk,
        enough: demand.fits(conflict.actual),
    })
}

pub(crate) fn dual_boot_size(
    session: &InstallSession,
    volume: usize,
    target: Option<usize>,
) -> next_ui::DualBootSize {
    use lr_core::custom_install::GIB;
    let required = session.space_requirement(volume).windows_partition_bytes;
    let suggested = reconcile_dual_boot_size_gib(None, None, required).0;
    let least = required.div_ceil(GIB);
    let Some(source) = target.and_then(|target| session.targets.get(target)) else {
        return next_ui::DualBootSize {
            from: String::new(),
            suggested,
            least,
            most: suggested,
        };
    };
    let most = dual_boot_room(source) / GIB;
    next_ui::DualBootSize {
        from: source.letter.clone(),
        suggested: suggested.min(most).max(least),
        least,
        most,
    }
}

fn dual_boot_room(source: &Partition) -> u64 {
    crate::core::custom_install_plan::dual_boot_room(
        source
            .partition_size_bytes
            .unwrap_or(source.total_size_mb << 20),
        source.free_size_bytes,
    )
}

/// 按表单组装经典界面同样的安装状态，并给出启动签名的选择错误
fn build_state(
    session: &InstallSession,
    base: &InstallPrefs,
    form: &InstallForm,
    plan: lr_core::custom_install::CustomInstallPlan,
    pe_available: bool,
    vmware_tools: Option<&lr_core::software_install::SelectedSoftwarePackage>,
) -> Result<NativeInstallState, String> {
    let image_path = session.effective_path.clone().unwrap_or_default();
    if image_path.trim().is_empty() && session.xp_source.is_none() {
        return Err(crate::tr!("请选择系统镜像。"));
    }
    if !session.is_gho()
        && session.xp_source.is_none()
        && session.selected_volume(form.volume).is_none()
    {
        return Err(crate::tr!("请选择要安装的镜像卷。"));
    }
    let target = session
        .target(form.target)
        .ok_or_else(|| crate::tr!("请选择一个用于当前安装模式的分区。"))?;
    let mut prefs = base.clone();
    apply_options(&mut prefs, &form.options);
    let custom = !matches!(
        plan,
        lr_core::custom_install::CustomInstallPlan::ReinstallPartition
    );
    prefs.custom_install_plan = plan;
    if custom {
        prefs.repair_boot = true;
    }
    // 关闭无人值守后，预装软件不能留在执行快照里（与经典界面相同）
    if !prefs.unattended_install {
        prefs.advanced_options.preinstalled_software.clear();
        prefs.advanced_options.install_vmware_tools = false;
        prefs.advanced_options.keep_program = false;
        prefs.advanced_options.bring_back_software = false;
    }
    // 在新系统里保留 LetRecovery：它会被清掉时，打成安装包当作一个预装软件带过去
    if prefs.advanced_options.keep_program {
        use crate::core::program_package::{erased_drives, package, plan, KeepPlan};
        let erased = erased_drives(&prefs.custom_install_plan, &target.partition);
        match plan(&crate::utils::path::get_exe_dir(), &erased) {
            KeepPlan::Package => prefs.advanced_options.preinstalled_software.push(package()),
            KeepPlan::Shortcut(_) => {}
            KeepPlan::Unavailable => {
                log::warn!("[KEEP PROGRAM] 没有安装程序本体，不能把 LetRecovery 带到新系统");
                prefs.advanced_options.keep_program = false;
            }
        }
    }
    // VMware 虚拟机里勾选了 VMware Tools：加入同一份预装列表（与经典界面相同）
    if prefs.unattended_install && prefs.advanced_options.install_vmware_tools {
        if let Some(package) = vmware_tools {
            if !prefs
                .advanced_options
                .preinstalled_software
                .iter()
                .any(|selected| selected.id.eq_ignore_ascii_case(&package.id))
            {
                prefs
                    .advanced_options
                    .preinstalled_software
                    .push(package.clone());
            }
        }
    }
    // 存储驱动默认值：按刚选好镜像和目标时的规则计算（与经典界面相同）
    let metadata = session.metadata(form.volume);
    let selected = session.selected_volume(form.volume);
    let (win7_usb3, win7_nvme) = windows7_driver_defaults(metadata, target.disk_bus_type);
    let advanced = &mut prefs.advanced_options;
    advanced.win7_inject_usb3_driver = win7_usb3;
    advanced.win7_usb3_driver_path.clear();
    advanced.win7_inject_nvme_driver = win7_nvme;
    advanced.win7_nvme_driver_path.clear();
    advanced.win7_fix_storage_bsod = false;
    advanced.win7_uefi_patch = false;
    advanced.import_storage_controller_drivers =
        selected.is_some_and(|image| image.major_version.is_some_and(|major| major >= 10));
    if session.xp_source.is_some() || selected.is_some_and(|image| image.major_version == Some(5)) {
        advanced.xp_inject_usb3_driver = true;
        advanced.xp_inject_nvme_driver = true;
        advanced.xp_defaults_applied = true;
    }
    let pca_selection_error = pca_selection_error(session, &prefs, &target, form.volume);
    Ok(NativeInstallState {
        image_ready: !image_path.trim().is_empty() || session.xp_source.is_some(),
        selected_image: metadata,
        image_path,
        image_backing_path: session
            .mounted_iso
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default(),
        xp_i386_source: session.xp_source.clone(),
        target: Some(target),
        is_pe_environment: crate::core::disk::DiskManager::is_pe_environment(),
        pe_available,
        custom_unattend_path: session.custom_unattend.clone().unwrap_or_default(),
        custom_unattend_error: None,
        partition_refresh_pending: false,
        partition_refresh_error: None,
        pca_detection_pending: false,
        pca_selection_error,
        advanced_options_enabled: true,
        prefs,
    })
}

fn target_uses_uefi(mode: BootModeSelection, style: crate::core::disk::PartitionStyle) -> bool {
    match mode {
        BootModeSelection::Legacy => false,
        BootModeSelection::UEFI => true,
        BootModeSelection::Auto => style != crate::core::disk::PartitionStyle::MBR,
    }
}

fn pca_relevant(
    session: &InstallSession,
    prefs: &InstallPrefs,
    target: &InstallTarget,
    volume: usize,
) -> bool {
    let image_supports = session.xp_source.is_none()
        && session.selected_volume(volume).is_some_and(|image| {
            lr_core::pca_preflight::supports_pca_selection(image.major_version, image.architecture)
        });
    prefs.repair_boot && target_uses_uefi(prefs.boot_mode, target.style) && image_supports
}

/// 与经典界面 `pca_selection_error` 相同的固件规则（目标 ESP 的检查在执行前进行）
fn pca_selection_error(
    session: &InstallSession,
    prefs: &InstallPrefs,
    target: &InstallTarget,
    volume: usize,
) -> Option<String> {
    if !pca_relevant(session, prefs, target, volume) {
        return None;
    }
    let firmware = session.firmware.as_ref()?;
    if firmware.secure_boot_enabled != Some(true) {
        return None;
    }
    match prefs.boot_pca_mode {
        lr_core::boot_pca::BootPcaMode::Pca2011
            if firmware.revokes_pca2011 == Some(true) || firmware.trusts_pca2011 == Some(false) =>
        {
            Some(crate::tr!("当前固件无法启动 PCA2011，引导签名选择无效。"))
        }
        lr_core::boot_pca::BootPcaMode::Pca2023 if firmware.trusts_pca2023 == Some(false) => {
            Some(crate::tr!("当前固件未信任 PCA2023，引导签名选择无效。"))
        }
        lr_core::boot_pca::BootPcaMode::Auto
            if firmware.revokes_pca2011 == Some(true) && firmware.trusts_pca2023 != Some(true) =>
        {
            Some(crate::tr!(
                "固件已撤销 PCA2011，但无法确认 PCA2023 信任；请完成固件证书更新，或手动选择 PCA2023。"
            ))
        }
        _ => None,
    }
}

/// 全盘重装 / 双系统的分区方案与最后确认文字（与经典界面相同）
fn custom_plan(
    session: &InstallSession,
    form: &InstallForm,
) -> Result<
    (
        lr_core::custom_install::CustomInstallPlan,
        Option<ToolConfirm>,
    ),
    String,
> {
    use lr_core::custom_install::{CustomInstallPlan, GIB};
    if form.mode == InstallMode::Reinstall {
        return Ok((CustomInstallPlan::ReinstallPartition, None));
    }
    let selected = session
        .targets
        .get(form.target)
        .cloned()
        .ok_or_else(|| crate::tr!("请选择一个用于当前安装模式的分区。"))?;
    let image = session.space_requirement(form.volume);
    if form.mode == InstallMode::FullDisk {
        let windows_disk = selected
            .disk_number
            .ok_or_else(|| crate::tr!("所选分区没有可确认的物理磁盘。"))?;
        let inventory = crate::core::custom_install_plan::capture_disk_inventory()
            .map_err(|error| crate::tr!("读取当前内部硬盘列表失败：{}", error))?;
        let internal: Vec<_> = inventory
            .iter()
            .filter(|disk| {
                disk.attachment == lr_core::data_staging::StorageAttachment::Internal
                    && disk.marker_letter.is_some()
            })
            .collect();
        if internal.is_empty() {
            return Err(crate::tr!("未找到可由用户确认的电脑内部硬盘。"));
        }
        let confirmed = vec![windows_disk];
        let plan = crate::core::custom_install_plan::build_full_disk_plan(
            &inventory,
            &confirmed,
            windows_disk,
            image,
        )
        .map_err(|error| error.to_string())?;
        let disk_list = internal
            .iter()
            .filter(|disk| confirmed.contains(&disk.disk_number))
            .map(|disk| format!("• {}", disk.display_name()))
            .collect::<Vec<_>>()
            .join("\r\n");
        let confirm = ToolConfirm {
            title: crate::tr!("全盘重装前最后确认"),
            content: crate::tr!(
                "即将清空以下电脑内置硬盘：\r\n{}\r\n\r\n这些硬盘上现有的 Windows、分区和个人文件都会被删除，请先确认重要文件已经备份。\r\n\r\n新系统将安装到你选择的硬盘，程序会自动分配 Windows 分区和数据分区；其他内置硬盘会重新建立为数据盘。安装过程中请勿关机或拔出硬盘。",
                disk_list
            ),
            primary: crate::tr!("我已备份，开始全盘重装"),
        };
        return Ok((plan, Some(confirm)));
    }
    let size_gib = form.dual_size_gb;
    let requested = size_gib
        .checked_mul(GIB)
        .ok_or_else(|| crate::tr!("新系统分区大小超出支持范围。"))?;
    if requested < image.windows_partition_bytes {
        return Err(crate::tr!(
            "新系统分区至少需要 {:.1} GB（所选镜像展开大小加 2 GB）。",
            image.windows_partition_bytes as f64 / GIB as f64
        ));
    }
    let dual = crate::core::custom_install_plan::build_dual_boot_request(&selected, requested, 0)
        .map_err(|error| {
        // 别的分区放得下时直接说出来
        let others: Vec<&str> = session
            .targets
            .iter()
            .filter(|other| other.letter != selected.letter && dual_boot_room(other) >= requested)
            .map(|other| other.letter.as_str())
            .collect();
        if others.is_empty() {
            error.to_string()
        } else {
            format!(
                "{error}\r\n{}",
                crate::tr!("{} 的空间足够。", others.join(" "))
            )
        }
    })?;
    let confirm = ToolConfirm {
        title: crate::tr!("创建双系统前最后确认"),
        content: crate::tr!(
            "将在 {}: 分区末尾划出 {} GB 空间，新建一个 Windows 分区，并把新系统加入开机启动菜单。若没有其它空间足够的数据分区，程序会在同一次缩卷中额外建立一个数据分区，用于存放本次安装文件；其最低大小按实际文件总量加 2 GB 计算。\r\n\r\n原来的 Windows 和其他分区不会被格式化，但缩小分区和修改启动项仍有风险，请先备份重要文件。如果空间不足或磁盘布局不符合要求，程序会在正常 Windows 中停止，不会重启后才报错。",
            dual.source_drive_letter,
            size_gib
        ),
        primary: crate::tr!("我已备份，开始创建双系统"),
    };
    Ok((CustomInstallPlan::DualBoot(dual), Some(confirm)))
}

/// 开始前检查：分区方案、经典界面的全部校验；通过后记下方案
pub(crate) fn check(
    session: &std::sync::Mutex<InstallSession>,
    prefs: &InstallPrefs,
    form: &InstallForm,
    pe_available: bool,
    vmware_tools: Option<&lr_core::software_install::SelectedSoftwarePackage>,
) -> InstallCheck {
    let mut s = super::next_backend::lock(session);
    if let Some(obstacle) = s
        .targets
        .get(form.target)
        .and_then(crate::core::disk::Partition::install_obstacle)
    {
        return InstallCheck::Invalid(crate::tr!(
            "此分区无法安装系统：{}。请将日志发送给我们，或选择其他分区。",
            obstacle
        ));
    }
    let (plan, confirm) = match custom_plan(&s, form) {
        Ok(value) => value,
        Err(error) => return InstallCheck::Invalid(error),
    };
    let state = match build_state(&s, prefs, form, plan.clone(), pe_available, vmware_tools) {
        Ok(state) => state,
        Err(error) => return InstallCheck::Invalid(error),
    };
    if let Err(error) = state.start_intent() {
        log::warn!("[新界面][INSTALL VALIDATION] 安装未开始: {error}");
        return InstallCheck::Invalid(error.to_string());
    }
    s.confirmed_plan = Some((form.clone(), plan));
    InstallCheck::Ready(confirm)
}

/// 生成执行意图（只接受刚检查并确认过的表单）
/// 返回执行意图，以及执行前是否要检查目标 ESP 的启动签名
pub(crate) fn intent(
    session: &std::sync::Mutex<InstallSession>,
    prefs: &InstallPrefs,
    form: &InstallForm,
    pe_available: bool,
    vmware_tools: Option<&lr_core::software_install::SelectedSoftwarePackage>,
) -> Result<(StartInstallIntent, bool), String> {
    let s = super::next_backend::lock(session);
    let plan = match &s.confirmed_plan {
        Some((checked, plan)) if checked == form => plan.clone(),
        _ => return Err(crate::tr!("安装设置已变化，请重新开始。")),
    };
    let state = build_state(&s, prefs, form, plan, pe_available, vmware_tools)?;
    let probe_pca = state
        .target
        .as_ref()
        .is_some_and(|target| pca_relevant(&s, &state.prefs, target, form.volume));
    let intent = state.start_intent().map_err(|error| error.to_string())?;
    Ok((intent, probe_pca))
}

/// 把执行器的阶段与进度事件转成界面事件（总进度按阶段区间换算）
/// 步骤名称的原文（新界面显示时再翻译，换语言后跟着换）
fn install_stage_key(stage: crate::core::native_install_executor::InstallStage) -> &'static str {
    use crate::core::native_install_executor::InstallStage as S;
    match stage {
        S::Prepare => "准备",
        S::ApplyImage => "释放镜像",
        S::Configure => "配置系统",
        S::Finish => "完成",
        S::CopyFiles => "复制文件",
        S::PrepareRestart => "准备重启",
        S::InstallAfterRestart => "重启后安装",
    }
}

/// 步骤条的各步骤：直接安装是“准备、释放镜像、配置系统、完成”，经 PE 安装是“准备、复制文件、准备重启、重启后安装”
pub(crate) fn install_steps(
    direct: bool,
) -> Vec<crate::core::native_install_executor::InstallStage> {
    use crate::core::native_install_executor::InstallStage as S;
    if direct {
        vec![S::Prepare, S::ApplyImage, S::Configure, S::Finish]
    } else {
        vec![
            S::Prepare,
            S::CopyFiles,
            S::PrepareRestart,
            S::InstallAfterRestart,
        ]
    }
}

pub(crate) fn progress_reporter(
    progress: std::sync::mpsc::Sender<JobEvent>,
    stages: Vec<crate::core::native_install_executor::InstallStage>,
) -> impl FnMut(InstallExecutionEvent) {
    let mut range = (0u8, 100u8);
    let labels: Vec<String> = stages
        .iter()
        .map(|s| install_stage_key(*s).to_string())
        .collect();
    let _ = progress.send(JobEvent::Steps(labels.clone(), 0));
    move |event: InstallExecutionEvent| match event {
        InstallExecutionEvent::Started { .. } => {}
        InstallExecutionEvent::PhaseStarted {
            phase,
            cancellable,
            overall,
            ..
        } => {
            range = (overall.start, overall.end);
            if let Some(index) = stages.iter().position(|s| *s == phase.stage()) {
                let _ = progress.send(JobEvent::Steps(labels.clone(), index));
            }
            let text = install_stage_label(phase.stage());
            if !cancellable {
                let _ = progress.send(JobEvent::Uncancellable(text.clone()));
            }
            let _ = progress.send(JobEvent::Progress {
                percent: Some(overall.start),
                text,
            });
        }
        InstallExecutionEvent::Progress {
            phase,
            percentage,
            detail,
        } => {
            let (start, end) = range;
            let span = u32::from(end.saturating_sub(start));
            let value = start as u32 + span * u32::from(percentage.min(100)) / 100;
            let text = if detail.is_empty() {
                install_stage_label(phase.stage())
            } else {
                detail
            };
            let _ = progress.send(JobEvent::Progress {
                percent: Some(value.min(100) as u8),
                text,
            });
        }
        InstallExecutionEvent::PhaseCompleted { overall_end, .. } => {
            let _ = progress.send(JobEvent::Progress {
                percent: Some(overall_end),
                text: String::new(),
            });
        }
        InstallExecutionEvent::Completed(_) => {
            // 直接安装：全部完成；经 PE 安装：停在“重启后安装”
            let done = stages
                .iter()
                .position(|s| {
                    *s == crate::core::native_install_executor::InstallStage::InstallAfterRestart
                })
                .unwrap_or(stages.len());
            let _ = progress.send(JobEvent::Steps(labels.clone(), done));
        }
    }
}

fn send(tx: &std::sync::mpsc::Sender<JobEvent>, event: JobEvent) {
    let _ = tx.send(event);
}

fn fail(tx: &std::sync::mpsc::Sender<JobEvent>, title: String, detail: impl Into<String>) {
    send(
        tx,
        JobEvent::Done(JobOutcome::Failed {
            title,
            detail: detail.into(),
        }),
    );
}

/// 安装任务：复核目标 → BitLocker → 启动签名 → 执行计划 → 需要时下载 PE → 执行（工作线程里）
pub(crate) fn run_job(
    intent: StartInstallIntent,
    probe_pca: bool,
    pe: Option<OnlinePE>,
    download_threads: u8,
    tx: std::sync::mpsc::Sender<JobEvent>,
    cancel: Arc<AtomicBool>,
) {
    send(
        &tx,
        JobEvent::Progress {
            percent: None,
            text: crate::tr!("正在执行安装前安全检查..."),
        },
    );
    // 1. 重新读取分区并复核目标的物理身份（与经典界面相同）
    let Ok(partitions) = crate::core::disk::DiskManager::get_install_partitions() else {
        return fail(
            &tx,
            crate::tr!("安装失败"),
            crate::tr!("无法重新读取目标分区和 BitLocker 状态，安装已停止。"),
        );
    };
    let expected = StableTargetIdentity {
        disk_number: intent.target_disk_number,
        partition_number: intent.target_partition_number,
        disk_size_bytes: intent.target_disk_size_bytes,
        partition_offset_bytes: intent.target_partition_offset_bytes,
        partition_size_bytes: intent.target_partition_size_bytes,
        stable_volume: intent.target_stable_identity,
    };
    let probe = intent
        .target_partition
        .chars()
        .next()
        .filter(|letter| letter.is_ascii_alphabetic())
        .ok_or_else(|| crate::tr!("安装目标盘符无效：{}", intent.target_partition))
        .and_then(|letter| {
            lr_core::windows_storage::stable_volume_identity(letter)
                .map_err(|error| error.to_string())
        });
    match classify_stable_target_probe(expected, probe) {
        StableTargetProbeResult::Match => {}
        StableTargetProbeResult::Changed(actual) => {
            log::warn!("[INSTALL TARGET IDENTITY] physical range changed: expected={expected:?}, actual={actual:?}");
            return fail(
                &tx,
                crate::tr!("安装失败"),
                crate::tr!("安装目标的物理分区身份已确认发生变化，请重新选择目标后再试。"),
            );
        }
        StableTargetProbeResult::Unavailable(error) => {
            log::warn!(
                "[INSTALL TARGET IDENTITY] cannot re-query {} ({}); continuing with the captured extent",
                intent.target_partition,
                error
            );
        }
    }
    let Some(partition) = partitions
        .iter()
        .find(|p| p.letter.eq_ignore_ascii_case(&intent.target_partition))
    else {
        return fail(
            &tx,
            crate::tr!("安装失败"),
            crate::tr!("无法重新读取安装目标的分区和 BitLocker 状态，安装已停止。请刷新后重试。"),
        );
    };
    // 2. BitLocker：需要解锁的卷交给经典界面处理
    let volumes: Vec<crate::core::native_bitlocker_gate::BitLockerVolumeSnapshot> =
        partitions.iter().map(Into::into).collect();
    match crate::core::native_bitlocker_gate::plan_install_locked_volumes(
        &intent.target_partition,
        &volumes,
    ) {
        Ok(locked) if !locked.is_empty() => {
            return fail(
                &tx,
                crate::tr!("安装失败"),
                crate::tr!("所选分区已被 BitLocker 锁定，请先在工具箱的“管理 BitLocker”中解锁。"),
            )
        }
        Ok(_) => {}
        Err(error) => {
            return fail(
                &tx,
                crate::tr!("安装失败"),
                crate::tr!("无法检查 BitLocker 锁定卷：{}", error),
            )
        }
    }
    let bitlocker = if intent.mode == CoreMode::ViaPe {
        BitLockerRequirement::Ready
    } else {
        match partition.bitlocker_status {
            crate::core::bitlocker::VolumeStatus::EncryptedLocked => {
                BitLockerRequirement::UnlockRequired
            }
            crate::core::bitlocker::VolumeStatus::Decrypting => {
                BitLockerRequirement::AwaitDecryption
            }
            _ => BitLockerRequirement::Ready,
        }
    };
    // 3. 启动签名：目标 ESP 的检查（经典界面在选择目标时进行）
    if probe_pca {
        if let Err(error) =
            crate::core::bcdedit::BootManager::new().inspect_existing_esp_pca(&partition.letter)
        {
            return fail(&tx, crate::tr!("安装失败"), error.to_string());
        }
    }
    // 4. 执行计划
    let context = InstallExecutionContext {
        stable_target: Some(expected),
        bitlocker,
    };
    let plan = match NativeInstallExecutor::build_plan(&intent, &context) {
        Ok(plan) => plan,
        Err(error) => {
            log::error!("无法建立原生安装计划: {error}");
            crate::core::install_stats::report_failed("error");
            return fail(&tx, crate::tr!("安装失败"), error.user_message());
        }
    };
    let stages = crate::core::native_install_executor::install_stages(&plan);
    log::info!("[新界面] 安装阶段: {:?}", stages);
    // 5. 重启后安装：需要时先下载 PE
    if intent.mode == CoreMode::ViaPe {
        let Some(pe) = pe else {
            return fail(
                &tx,
                crate::tr!("安装失败"),
                crate::tr!("所选 PE 环境已不可用，请刷新后重试。"),
            );
        };
        if let Err(outcome) =
            super::next_backend::ensure_pe_cached(&pe, download_threads, &tx, &cancel)
        {
            return send(&tx, JobEvent::Done(outcome));
        }
    }
    // 6. 执行
    let requires_secure_boot_disable = intent.mode == CoreMode::Direct
        && intent.options.repair_boot
        && intent.options.advanced_options.win7_uefi_patch
        && lr_core::boot_pca::inspect_firmware_pca().secure_boot_enabled == Some(true);
    let pending_first_logon = intent.mode == CoreMode::Direct
        && !intent
            .options
            .advanced_options
            .preinstalled_software
            .is_empty();
    let auto_reboot = intent.options.auto_reboot;
    let mut backend = crate::core::native_install_backend::ProductionInstallBackend::new(&intent);
    let mut reporter =
        progress_reporter(tx.clone(), install_steps(intent.mode == CoreMode::Direct));
    let cancellation = || cancel.load(Ordering::SeqCst);
    // 取消后撤销：记下各分区上暂存目录现在的样子，取消时删掉这次新建的
    let staging = crate::core::staging_rollback::StagingSnapshot::capture();
    match NativeInstallExecutor::execute(
        &intent,
        &context,
        &mut backend,
        &mut reporter,
        &cancellation,
    ) {
        Ok(outcome) => {
            let (title, detail, restart) = match outcome {
                InstallExecutionOutcome::DirectInstallCompleted => {
                    let detail = if requires_secure_boot_disable {
                        let warning = crate::tr!("Windows 7 UEFI 已安装完成，但当前 Secure Boot（安全启动）仍处于开启状态。请先进入 BIOS/UEFI 关闭 Secure Boot，再启动新系统。程序不会自动重启。");
                        if pending_first_logon {
                            format!(
                                "{}\r\n{}",
                                warning,
                                crate::tr!(
                                    "Windows 离线部署已完成。预装软件将在首次登录阶段继续安装。"
                                )
                            )
                        } else {
                            warning
                        }
                    } else if pending_first_logon {
                        crate::tr!("Windows 离线部署已完成。预装软件将在首次登录阶段继续安装。")
                    } else {
                        crate::tr!("重启后进入新安装的系统。")
                    };
                    (
                        crate::tr!("系统安装已完成"),
                        detail,
                        !requires_secure_boot_disable,
                    )
                }
                InstallExecutionOutcome::ReadyToRebootIntoPe => (
                    crate::tr!("准备完成"),
                    crate::tr!("重启后会自动继续安装，请先保存正在编辑的文件。"),
                    true,
                ),
            };
            // 用户勾选了“完成后自动重启”（Win7 UEFI 仍开着安全启动时除外，与经典界面相同）
            let restarts_itself = auto_reboot && !requires_secure_boot_disable;
            if restarts_itself {
                send(&tx, JobEvent::Restarting);
            }
            send(
                &tx,
                JobEvent::Done(JobOutcome::Success {
                    title,
                    detail,
                    report: None,
                    restart,
                }),
            );
            if restarts_itself {
                log::info!("安装完成，用户已选择立即重启");
                crate::core::pe::PeManager::reboot();
            }
        }
        Err(crate::core::native_install_executor::InstallExecutionError::Cancelled) => {
            crate::core::install_stats::report_failed("cancelled");
            // 只会在还没开始改动系统的阶段取消：把这次复制到硬盘上的暂存文件删掉
            let report = staging.rollback();
            let detail = if report.failed.is_empty() {
                crate::tr!("安装已取消，本次复制的文件已删除，系统未作更改。")
            } else {
                crate::tr!(
                    "安装已取消，系统未作更改；有 {} 项暂存文件未能删除，详见日志。",
                    report.failed.len()
                )
            };
            send(&tx, JobEvent::Done(JobOutcome::Cancelled { detail }));
        }
        Err(error) => {
            log::error!("原生安装执行失败: {error}");
            crate::core::install_stats::report_failed("error");
            let mut detail = error.user_message();
            if error.boot_change_blocked() {
                let names = crate::core::hardware_info::registered_antivirus_names();
                if !names.is_empty() {
                    detail = format!(
                        "{}\r\n{}",
                        detail,
                        crate::tr!("可能被安全软件拦截：{}", names.join("、"))
                    );
                }
            }
            fail(&tx, crate::tr!("安装失败"), detail);
        }
    }
}

/// 小白模式：下载完成后读取镜像、核对配置给出的映像信息、复核目标分区，生成与经典界面相同的安装意图
pub(crate) fn easy_intent_after_download(
    session: &std::sync::Mutex<InstallSession>,
    intent: crate::core::native_easy_mode_controller::StartEasyInstallIntent,
    pe_available: bool,
) -> Result<StartInstallIntent, String> {
    use crate::core::native_easy_mode_controller::EasyInstallTarget;
    use crate::core::native_image_source::{inspect_image_source, InspectedImageSource};
    let source = inspect_image_source(&intent.download_path).map_err(|error| error.to_string())?;
    let InspectedImageSource::WimFamily {
        effective_image_path,
        volumes,
        mounted_iso,
        ..
    } = source
    else {
        return Err(crate::tr!(
            "下载完成的文件不是可用的 WIM、ESD 或 SWM 系统镜像。"
        ));
    };
    let unmount = |iso: &Option<PathBuf>| {
        if let Some(path) = iso {
            let _ = crate::core::iso::IsoMounter::unmount_iso_by_path(&path.to_string_lossy());
        }
    };
    let Some(volume) = volumes
        .iter()
        .find(|v| v.index == intent.volume_number && crate::core::dism::is_installable_image(v))
    else {
        unmount(&mounted_iso);
        return Err(crate::tr!(
            "下载的系统镜像中不存在配置指定的可安装卷，请刷新在线资源后重试。"
        ));
    };
    let has_identity = intent.expected_major_version.is_some()
        || intent.expected_minor_version.is_some()
        || intent.expected_build.is_some()
        || intent.expected_architecture.is_some()
        || intent.expected_installation_type.is_some();
    let matches = intent
        .expected_major_version
        .is_none_or(|e| volume.major_version == Some(e))
        && intent
            .expected_minor_version
            .is_none_or(|e| volume.minor_version == Some(e))
        && intent
            .expected_build
            .is_none_or(|e| volume.build == Some(e))
        && intent
            .expected_architecture
            .is_none_or(|e| volume.architecture == Some(e))
        && intent
            .expected_installation_type
            .as_deref()
            .is_none_or(|e| e.eq_ignore_ascii_case(&volume.installation_type));
    if has_identity && !matches {
        unmount(&mounted_iso);
        return Err(crate::tr!(
            "下载后的镜像卷信息与下载前读取的元数据不一致，已停止安装。"
        ));
    }
    let selected = SelectedImageMetadata {
        volume_index: volume.index,
        major_version: volume.major_version,
        minor_version: volume.minor_version,
        build: volume.build,
        architecture: volume.architecture,
    };
    // 挂载的 ISO 记在安装页会话里，新界面关闭时卸载
    {
        let mut s = super::next_backend::lock(session);
        if s.mounted_iso != mounted_iso {
            if let Some(previous) = s.mounted_iso.take() {
                let _ =
                    crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy());
            }
            s.mounted_iso = mounted_iso.clone();
        }
    }
    let partitions = crate::core::disk::DiskManager::get_install_partitions()
        .map_err(|_| crate::tr!("下载完成后无法重新读取目标分区，已停止安装。"))?;
    let target = partitions
        .iter()
        .find(|p| {
            intent.system_partition.matches_current(&EasyInstallTarget {
                partition: p.letter.clone(),
                disk_number: p.disk_number,
                partition_number: p.partition_number,
                total_size_mb: p.total_size_mb,
                disk_size_bytes: p.disk_size_bytes,
                partition_offset_bytes: p.partition_offset_bytes,
                partition_size_bytes: p.partition_size_bytes,
                stable_identity: p.stable_identity,
            })
        })
        .map(|p| InstallTarget {
            partition: p.letter.clone(),
            disk_number: p.disk_number,
            partition_number: p.partition_number,
            disk_size_bytes: p.disk_size_bytes,
            partition_offset_bytes: p.partition_offset_bytes,
            partition_size_bytes: p.partition_size_bytes,
            stable_identity: p.stable_identity,
            disk_bus_type: p
                .disk_number
                .and_then(|d| cached_disk_bus_type(d, "[EASY INSTALL TARGET]")),
            style: p.partition_style,
            is_current_system: p.is_system_partition,
            has_windows: p.has_windows,
        })
        .ok_or_else(|| {
            crate::tr!("下载期间安装目标的磁盘、分区或容量发生变化，请重新选择后再试。")
        })?;
    let state = NativeInstallState {
        image_path: effective_image_path.to_string_lossy().into_owned(),
        image_backing_path: mounted_iso
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default(),
        image_ready: true,
        selected_image: Some(selected),
        xp_i386_source: None,
        target: Some(target),
        is_pe_environment: crate::core::disk::DiskManager::is_pe_environment(),
        pe_available,
        custom_unattend_path: String::new(),
        custom_unattend_error: None,
        partition_refresh_pending: false,
        partition_refresh_error: None,
        pca_detection_pending: false,
        pca_selection_error: None,
        advanced_options_enabled: false,
        prefs: intent.prefs,
    };
    state.start_intent().map_err(|error| error.to_string())
}

/// 所选映像对应的高级选项能力；还没读取镜像时为 None
pub(crate) fn capabilities(
    session: &std::sync::Mutex<InstallSession>,
    volume: usize,
) -> Option<crate::core::ui_state::AdvancedOptionCapabilities> {
    let s = super::next_backend::lock(session);
    if s.effective_path.is_none() && s.xp_source.is_none() {
        return None;
    }
    let image = s.selected_volume(volume);
    Some(
        crate::core::ui_state::AdvancedOptionCapabilities::for_target(
            image.and_then(|i| i.major_version),
            image.and_then(|i| i.minor_version),
            image.and_then(|i| i.build),
            s.xp_source.is_some(),
        ),
    )
}

/// 按当前安装设置生成 CLI 配置（与经典界面的“生成自动化”相同的字段）
pub(crate) fn automation_config(
    session: &std::sync::Mutex<InstallSession>,
    prefs: &InstallPrefs,
    form: &InstallForm,
) -> Result<crate::core::cli_config::CliConfig, String> {
    use crate::core::cli_config::{
        CliBootMode, CliBootPcaMode, CliConfig, CliDriverAction, CliInstallMode, CliOperation,
        InstallSpec as CliInstallSpec, CLI_CONFIG_SCHEMA_VERSION,
    };
    let s = super::next_backend::lock(session);
    let target = s
        .targets
        .get(form.target)
        .ok_or_else(|| crate::tr!("请选择安装目标分区。"))?;
    let target_partition = target.letter.trim().to_owned();
    if target_partition.is_empty() {
        return Err(crate::tr!("所选安装目标没有有效盘符。"));
    }
    let image_path = s
        .xp_source
        .clone()
        .or_else(|| s.effective_path.clone())
        .filter(|path| !path.trim().is_empty())
        .ok_or_else(|| crate::tr!("请选择系统镜像。"))?;
    let volume_index = s.volumes.get(form.volume).map(|v| v.index).unwrap_or(1);
    let (install_mode, confirmed_disk_numbers, dual_boot_size_gib) = match form.mode {
        InstallMode::Reinstall => (CliInstallMode::ReinstallPartition, Vec::new(), None),
        InstallMode::FullDisk => (
            CliInstallMode::RepartitionAllDisks,
            vec![target
                .disk_number
                .ok_or_else(|| crate::tr!("所选分区没有可确认的物理磁盘。"))?],
            None,
        ),
        _ => (
            CliInstallMode::DualBoot,
            Vec::new(),
            Some(form.dual_size_gb),
        ),
    };
    // 系统优化：与用户自己的注册表文件合成一个，放在 cli 目录（与 JSON 在一起），CLI 安装时照常导入
    let mut advanced =
        crate::core::automation_export::advanced_spec_from_options(&prefs.advanced_options);
    let a = &prefs.advanced_options;
    if !a.optimization_tweaks.is_empty() {
        let out = crate::utils::path::get_exe_dir()
            .join("cli")
            .join("install-optimization.reg");
        let user = a
            .import_registry_file
            .then_some(a.registry_file_path.as_str());
        match crate::core::optimization_tweaks::compose_to(&a.optimization_tweaks, user, &out) {
            Ok(Some(path)) => advanced.registry_file_path = path.display().to_string(),
            Ok(None) => {}
            Err(error) => {
                return Err(crate::tr!("无法生成系统优化的注册表文件：{}", error));
            }
        }
    }
    let repair_boot = prefs.repair_boot || install_mode != CliInstallMode::ReinstallPartition;
    Ok(CliConfig {
        schema_version: CLI_CONFIG_SCHEMA_VERSION,
        operation: CliOperation::Install(Box::new(CliInstallSpec {
            target_partition,
            install_mode,
            confirmed_disk_numbers,
            dual_boot_size_gib,
            image_path,
            image_backing_path: s
                .mounted_iso
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            volume_index,
            format_partition: prefs.format_partition,
            repair_boot,
            unattended: prefs.unattended_install,
            auto_reboot: prefs.auto_reboot,
            automation_shutdown_on_terminal: false,
            driver_action: match prefs.driver_action {
                crate::core::ui_state::DriverAction::None => CliDriverAction::None,
                crate::core::ui_state::DriverAction::SaveOnly => CliDriverAction::SaveOnly,
                crate::core::ui_state::DriverAction::AutoImport => CliDriverAction::AutoImport,
            },
            boot_mode: match prefs.boot_mode {
                crate::core::ui_state::BootModeSelection::Auto => CliBootMode::Auto,
                crate::core::ui_state::BootModeSelection::UEFI => CliBootMode::Uefi,
                crate::core::ui_state::BootModeSelection::Legacy => CliBootMode::Legacy,
            },
            boot_pca_mode: match prefs.boot_pca_mode {
                lr_core::boot_pca::BootPcaMode::Auto => CliBootPcaMode::Auto,
                lr_core::boot_pca::BootPcaMode::Pca2011 => CliBootPcaMode::Pca2011,
                lr_core::boot_pca::BootPcaMode::Pca2023 => CliBootPcaMode::Pca2023,
            },
            custom_unattend_path: if prefs.unattended_install {
                s.custom_unattend.clone().unwrap_or_default()
            } else {
                String::new()
            },
            inherit_app_install_prefs: false,
            preinstalled_software_ids: prefs
                .advanced_options
                .preinstalled_software
                .iter()
                .map(|package| package.id.clone())
                .collect(),
            advanced,
        })),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lr_core::apply_capacity::Demand;
    use lr_core::storage_truth::{SizeConflict, Subject};
    const GIB: u64 = 1 << 30;

    fn target() -> Partition {
        Partition {
            letter: "C:".into(),
            total_size_mb: 237 * 1024,
            free_size_mb: 86 * 1024,
            free_size_bytes: 86 * GIB,
            label: String::new(),
            is_system_partition: true,
            has_windows: true,
            partition_style: crate::core::disk::PartitionStyle::GPT,
            disk_number: Some(0),
            partition_number: Some(3),
            disk_size_bytes: Some(476 * GIB),
            partition_offset_bytes: Some(1 << 20),
            partition_size_bytes: Some(237 * GIB),
            partition_kind: None,
            install_target_eligible: true,
            storage_media: lr_core::data_staging::StorageMedia::Unknown,
            stable_identity: None,
            bitlocker_status: crate::core::bitlocker::VolumeStatus::NotEncrypted,
        }
    }
    fn conflict(subject: Subject, reported: u64, actual: u64) -> SizeConflict {
        SizeConflict {
            subject,
            reported,
            actual,
        }
    }
    fn windows_11() -> Demand {
        Demand {
            expanded_bytes: 20 * GIB,
            image_file_bytes: 5 * GIB,
            solid_image: false,
            compact_supported: true,
        }
    }

    #[test]
    fn a_made_up_small_partition_is_questioned_with_the_numbers_explorer_shows() {
        let lie = conflict(Subject::Partition('C'), 3 * GIB, 237 * GIB);
        let doubt = judge_space(InstallMode::Reinstall, windows_11(), lie, &target()).unwrap();
        assert_eq!(doubt.drive, "C:");
        assert_eq!((doubt.shown_total, doubt.shown_free), (237 * GIB, 86 * GIB));
        assert_eq!((doubt.reported, doubt.whole_disk), (3 * GIB, false));
        assert!(doubt.enough);
    }

    #[test]
    fn it_admits_when_the_real_size_is_not_enough_either() {
        let lie = conflict(Subject::Partition('C'), 3 * GIB, 12 * GIB);
        let doubt = judge_space(InstallMode::Reinstall, windows_11(), lie, &target()).unwrap();
        assert!(!doubt.enough);
    }

    #[test]
    fn nothing_is_asked_when_the_lie_does_not_matter() {
        let ask = |mode, lie| judge_space(mode, windows_11(), lie, &target()).is_some();
        // 假数字也装得下
        let harmless = conflict(Subject::Partition('C'), 100 * GIB, 237 * GIB);
        assert!(!ask(InstallMode::Reinstall, harmless));
        // 整块硬盘的容量只在全盘重装时用得到
        let disk = conflict(Subject::Disk(0), 4 * GIB, 476 * GIB);
        assert!(!ask(InstallMode::Reinstall, disk) && ask(InstallMode::FullDisk, disk));
        let partition = conflict(Subject::Partition('C'), 3 * GIB, 237 * GIB);
        assert!(!ask(InstallMode::DualBoot, partition));
    }
}
