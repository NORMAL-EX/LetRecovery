use super::*;

pub(super) fn pending_offline_expand_request(
    _operations: &[crate::core::native_quick_partition_dialog::PendingPartitionOperation],
) -> Option<ExpandCRequest> {
    // Offline resize/transfer plans require partition shrink or raw movement. Keep them out of
    // the PE handoff until the checked PhysicalDrive+journal transaction is complete.
    None
}

pub(super) fn pending_compound_offline_expand_preview(
    _operations: &[crate::core::native_quick_partition_dialog::PendingPartitionOperation],
) -> Option<ExpandCRequest> {
    None
}

pub(super) fn pending_requires_offline_expand(
    operations: &[crate::core::native_quick_partition_dialog::PendingPartitionOperation],
) -> bool {
    use crate::core::native_quick_partition_dialog::PendingPartitionOperation;
    operations.iter().any(|operation| {
        matches!(
            operation,
            PendingPartitionOperation::Resize(request)
                if request.new_size_mb > request.no_move_max_size_mb
        ) || matches!(operation, PendingPartitionOperation::Transfer(_))
    })
}

pub(super) fn whole_gib_for_capacity(bytes: u64) -> u64 {
    bytes.div_ceil(lr_core::custom_install::GIB)
}

pub(super) fn reconcile_dual_boot_size_gib(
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

pub(super) fn dialog_response_matches(
    current_generation: u64,
    current_target: Option<&str>,
    response_generation: u64,
    response_target: Option<&str>,
) -> bool {
    current_generation == response_generation
        && match response_target {
            Some(response_target) => {
                current_target.is_some_and(|current| current.eq_ignore_ascii_case(response_target))
            }
            None => true,
        }
}

pub(super) fn bitlocker_intent_volume(
    intent: &crate::core::native_bitlocker_manage::BitLockerManageIntent,
) -> &str {
    use crate::core::native_bitlocker_manage::BitLockerManageIntent;
    match intent {
        BitLockerManageIntent::Unlock { volume, .. }
        | BitLockerManageIntent::Decrypt { volume }
        | BitLockerManageIntent::ReadRecoveryKey { volume }
        | BitLockerManageIntent::SuspendProtection { volume }
        | BitLockerManageIntent::ResumeProtection { volume } => volume,
    }
}

pub(super) fn pending_partition_target_disk(
    operations: &[crate::core::native_quick_partition_dialog::PendingPartitionOperation],
) -> Option<u32> {
    use crate::core::native_quick_partition_dialog::PendingPartitionOperation;
    let disk_number = |operation: &PendingPartitionOperation| match operation {
        PendingPartitionOperation::Resize(request) => request.disk.disk_number,
        PendingPartitionOperation::Transfer(request) => request.disk.disk_number,
        PendingPartitionOperation::Manage(request) => request.disk.disk_number,
    };
    let target = operations.first().map(disk_number)?;
    operations
        .iter()
        .all(|operation| disk_number(operation) == target)
        .then_some(target)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum StableTargetProbeResult {
    Match,
    Changed(lr_core::windows_storage::StableVolumeIdentity),
    Unavailable(String),
}

/// Bus type is auxiliary install evidence. Cache it per disk so UI refreshes neither repeat the
/// IOCTLs nor flood the log when a filter driver rejects them (the old build logged the same
/// warning dozens of times per second).
pub(super) fn cached_disk_bus_type(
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

pub(super) fn classify_stable_target_probe(
    expected: StableTargetIdentity,
    actual: Result<lr_core::windows_storage::StableVolumeIdentity, String>,
) -> StableTargetProbeResult {
    match actual {
        Ok(actual) if expected.matches_stable_volume(actual) => StableTargetProbeResult::Match,
        Ok(actual) => StableTargetProbeResult::Changed(actual),
        Err(error) => StableTargetProbeResult::Unavailable(error),
    }
}

pub(super) unsafe fn prompt_partition_format_options(
    owner: HWND,
    font: HFONT,
    current_label: &str,
) -> Option<lr_core::windows_storage::FormatOptions> {
    let mut dialog = DialogShell::create(
        owner,
        DialogSpec {
            window_title: crate::tr!("格式化分区"),
            title: crate::tr!("格式化选项"),
            description: crate::tr!("选择文件系统、卷标、分配单元大小和格式化方式。"),
            width: 520,
            height: 320,
            buttons: DialogButtons {
                primary: crate::tr!("保存修改"),
                secondary: None,
                cancel: Some(crate::tr!("取消")),
            },
        },
    )
    .ok()?;
    let parent = dialog.content();
    let fs_label = child(parent, w!("STATIC"), &crate::tr!("文件系统:"), 0, 0).ok()?;
    let fs = child(
        parent,
        w!("COMBOBOX"),
        "",
        CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
        64_900,
    )
    .ok()?;
    let volume_label = child(parent, w!("STATIC"), &crate::tr!("卷标:"), 0, 0).ok()?;
    let volume = child(
        parent,
        w!("EDIT"),
        current_label,
        ES_AUTOHSCROLL | WS_TABSTOP.0 as i32,
        64_901,
    )
    .ok()?;
    let unit_label = child(parent, w!("STATIC"), &crate::tr!("分配单元大小:"), 0, 0).ok()?;
    let unit = child(
        parent,
        w!("COMBOBOX"),
        "",
        CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
        64_902,
    )
    .ok()?;
    let quick = child(
        parent,
        w!("BUTTON"),
        &crate::tr!("执行快速格式化"),
        BS_AUTOCHECKBOX | WS_TABSTOP.0 as i32,
        64_903,
    )
    .ok()?;
    for text in ["NTFS", "FAT32", "exFAT"] {
        let value = wide(text);
        let _ = SendMessageW(fs, 0x0143, WPARAM(0), LPARAM(value.as_ptr() as isize));
    }
    let _ = SendMessageW(fs, 0x014E, WPARAM(0), LPARAM(0));
    for text in [
        crate::tr!("默认"),
        "4096".into(),
        "8192".into(),
        "16384".into(),
        "32768".into(),
        "65536".into(),
    ] {
        let value = wide(&text);
        let _ = SendMessageW(unit, 0x0143, WPARAM(0), LPARAM(value.as_ptr() as isize));
    }
    let _ = SendMessageW(unit, 0x014E, WPARAM(0), LPARAM(0));
    let _ = SendMessageW(quick, 0x00F1, WPARAM(1), LPARAM(0));

    let dpi = GetDpiForWindow(dialog.hwnd()).max(96);
    let metrics = LayoutMetrics::for_dpi(dpi);
    let mut rect = RECT::default();
    let _ = GetClientRect(parent, &mut rect);
    let width = (rect.right - rect.left).max(1);
    let label_width = [fs_label, volume_label, unit_label]
        .into_iter()
        .map(|label| measure_text(parent, font, &get_text(label), None).width)
        .max()
        .unwrap_or_default()
        .saturating_add(8 * dpi as i32 / 96)
        .clamp(120 * dpi as i32 / 96, width * 2 / 5);
    let field_x = label_width + metrics.control_gap;
    let field_width = (width - field_x).max(1);
    let mut y = 0;
    for (label, control) in [(fs_label, fs), (volume_label, volume), (unit_label, unit)] {
        let _ = MoveWindow(label, 0, y, label_width, metrics.field_height, true);
        let _ = MoveWindow(
            control,
            field_x,
            y,
            field_width,
            if control == volume {
                metrics.field_height
            } else {
                160 * dpi as i32 / 96
            },
            true,
        );
        y += metrics.field_height + metrics.control_gap;
    }
    let _ = MoveWindow(quick, field_x, y, field_width, metrics.button_height, true);
    y += metrics.button_height;
    dialog.fit_content_height((y * 96 / dpi as i32).max(0));
    if dialog.show_modal() != DialogResult::Primary {
        return None;
    }
    let file_system = match SendMessageW(fs, 0x0147, WPARAM(0), LPARAM(0)).0 {
        1 => lr_core::windows_storage::FileSystem::Fat32,
        2 => lr_core::windows_storage::FileSystem::ExFat,
        _ => lr_core::windows_storage::FileSystem::Ntfs,
    };
    let allocation_unit_size = match SendMessageW(unit, 0x0147, WPARAM(0), LPARAM(0)).0 {
        1 => 4096,
        2 => 8192,
        3 => 16384,
        4 => 32768,
        5 => 65536,
        _ => 0,
    };
    Some(lr_core::windows_storage::FormatOptions {
        file_system,
        label: get_text(volume),
        allocation_unit_size,
        quick: SendMessageW(quick, 0x00F0, WPARAM(0), LPARAM(0)).0 == 1,
        force_dismount: false,
    })
}

impl NativeWindow {
    pub(super) fn available_pe(&self) -> Vec<OnlinePE> {
        self.pe_catalogue.clone()
    }

    pub(super) unsafe fn selected_install_target(&self) -> Option<InstallTarget> {
        let handles = self.handles.as_ref()?;
        let selected = SendMessageW(handles.partitions, 0x100C, WPARAM(usize::MAX), LPARAM(2)).0;
        let partition = self.partitions.get(usize::try_from(selected).ok()?)?;
        let disk_bus_type = partition
            .disk_number
            .and_then(|disk_number| cached_disk_bus_type(disk_number, "[INSTALL TARGET]"));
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

    pub(super) unsafe fn final_install_intent(
        &mut self,
    ) -> Result<
        crate::core::native_install_controller::StartInstallIntent,
        crate::core::native_install_controller::InstallValidationError,
    > {
        // The returned intent owns a clone of these preferences. A config write failure is only a
        // persistence warning; it cannot invalidate the already captured in-memory snapshot.
        self.synchronize_install_state(AdvancedStateBoundary::InstallSnapshot);
        self.install_intent()
    }

    pub(super) unsafe fn selected_partition_record(&self) -> Option<&crate::core::disk::Partition> {
        let handles = self.handles.as_ref()?;
        let selected = SendMessageW(handles.partitions, 0x100C, WPARAM(usize::MAX), LPARAM(2)).0;
        self.partitions.get(usize::try_from(selected).ok()?)
    }

    unsafe fn selected_image_space_requirement(
        &self,
    ) -> lr_core::custom_install::ImageSpaceRequirement {
        let Some(handles) = self.handles else {
            return lr_core::custom_install::ImageSpaceRequirement::fallback();
        };
        let selected = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
        self.image_volumes
            .get(usize::try_from(selected).unwrap_or(usize::MAX))
            .map(|image| {
                lr_core::custom_install::image_space_requirement(
                    image.size_bytes,
                    image.hard_link_bytes,
                )
            })
            .unwrap_or_else(lr_core::custom_install::ImageSpaceRequirement::fallback)
    }

    pub(super) unsafe fn sync_dual_boot_size_with_selected_image(&mut self) {
        let Some(handles) = self.handles else { return };
        if SendMessageW(handles.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0 != 2 {
            return;
        }
        let current = get_text(handles.dual_boot_size).trim().parse::<u64>().ok();
        let (value, automatic) = reconcile_dual_boot_size_gib(
            current,
            self.dual_boot_auto_size_gib,
            self.selected_image_space_requirement()
                .windows_partition_bytes,
        );
        self.dual_boot_auto_size_gib = automatic;
        if current != Some(value) {
            set_text(handles.dual_boot_size, &value.to_string());
        }
    }

    pub(super) unsafe fn note_dual_boot_size_edited(&mut self) {
        let Some(handles) = self.handles else { return };
        let current = get_text(handles.dual_boot_size).trim().parse::<u64>().ok();
        if current != self.dual_boot_auto_size_gib {
            self.dual_boot_auto_size_gib = None;
        }
    }

    pub(super) unsafe fn prepare_custom_install_plan(
        &mut self,
        hwnd: HWND,
    ) -> Result<bool, String> {
        let handles = self
            .handles
            .ok_or_else(|| crate::tr!("安装界面尚未准备完成。"))?;
        let mode_index = SendMessageW(handles.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0;
        if mode_index <= 0 {
            self.app_config.install_prefs.custom_install_plan =
                lr_core::custom_install::CustomInstallPlan::ReinstallPartition;
            return Ok(true);
        }
        let selected = self
            .selected_partition_record()
            .cloned()
            .ok_or_else(|| crate::tr!("请选择一个用于当前安装模式的分区。"))?;
        let image = self.selected_image_space_requirement();
        let plan = if mode_index == 1 {
            let windows_disk = selected
                .disk_number
                .ok_or_else(|| crate::tr!("所选分区没有可确认的物理磁盘。"))?;
            let inventory = crate::core::custom_install_plan::capture_disk_inventory()
                .map_err(|error| crate::tr!("读取当前内部硬盘列表失败：{}", error))?;
            let internal = inventory
                .iter()
                .filter(|disk| {
                    disk.attachment == lr_core::data_staging::StorageAttachment::Internal
                        && disk.marker_letter.is_some()
                })
                .collect::<Vec<_>>();
            if internal.is_empty() {
                return Err(crate::tr!("没有找到可由用户确认的电脑内部硬盘。"));
            }
            // The partition list currently authorizes one Windows target disk; it is not a
            // multi-disk picker. Never turn every visible internal disk into an implicit erase
            // selection merely because it can host a marker.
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
            let spec = DialogSpec {
                window_title: crate::tr!("全盘重装前最后确认"),
                title: crate::tr!("全盘重装前最后确认"),
                description: crate::tr!(
                    "即将清空以下电脑内置硬盘：\r\n{}\r\n\r\n这些硬盘上现有的 Windows、分区和个人文件都会被删除，请先确认重要文件已经备份。\r\n\r\n新系统将安装到你选择的硬盘，程序会自动分配 Windows 分区和数据分区；其他内置硬盘会重新建立为数据盘。安装过程中请勿关机或拔出硬盘。",
                    disk_list
                ),
                width: 700,
                height: 420,
                buttons: DialogButtons {
                    primary: crate::tr!("我已备份，开始全盘重装"),
                    secondary: None,
                    cancel: Some(crate::tr!("返回检查")),
                },
            };
            let confirmed = DialogShell::create(hwnd, spec)
                .map(|mut dialog| {
                    dialog.fit_content_height(0);
                    dialog.show_modal() == DialogResult::Primary
                })
                .map_err(|error| error.to_string())?;
            if !confirmed {
                return Ok(false);
            }
            plan
        } else if mode_index == 2 {
            let size_gib = get_text(handles.dual_boot_size)
                .trim()
                .parse::<u64>()
                .map_err(|_| crate::tr!("请输入有效的新系统分区大小（GB）。"))?;
            let requested = size_gib
                .checked_mul(lr_core::custom_install::GIB)
                .ok_or_else(|| crate::tr!("新系统分区大小超出支持范围。"))?;
            if requested < image.windows_partition_bytes {
                return Err(crate::tr!(
                    "新系统分区至少需要 {:.1} GB（所选镜像展开大小加 2 GB）。",
                    image.windows_partition_bytes as f64 / lr_core::custom_install::GIB as f64
                ));
            }
            let dual =
                crate::core::custom_install_plan::build_dual_boot_request(&selected, requested, 0)
                    .map_err(|error| error.to_string())?;
            let spec = DialogSpec {
                window_title: crate::tr!("创建双系统前最后确认"),
                title: crate::tr!("创建双系统前最后确认"),
                description: crate::tr!(
                    "将在 {}: 分区末尾划出 {} GB 空间，新建一个 Windows 分区，并把新系统加入开机启动菜单。若没有其它空间足够的数据分区，程序会在同一次缩卷中额外建立一个数据分区，用于存放本次安装文件；其最低大小按实际文件总量加 2 GB 计算。\r\n\r\n原来的 Windows 和其他分区不会被格式化，但缩小分区和修改启动项仍有风险，请先备份重要文件。如果空间不足或磁盘布局不符合要求，程序会在正常 Windows 中停止，不会重启后才报错。",
                    dual.source_drive_letter,
                    size_gib
                ),
                width: 700,
                height: 350,
                buttons: DialogButtons {
                    primary: crate::tr!("我已备份，开始创建双系统"),
                    secondary: None,
                    cancel: Some(crate::tr!("返回检查")),
                },
            };
            let confirmed = DialogShell::create(hwnd, spec)
                .map(|mut dialog| {
                    dialog.fit_content_height(0);
                    dialog.show_modal() == DialogResult::Primary
                })
                .map_err(|error| error.to_string())?;
            if !confirmed {
                return Ok(false);
            }
            lr_core::custom_install::CustomInstallPlan::DualBoot(dual)
        } else {
            return Err(crate::tr!("未知的安装模式。"));
        };
        self.app_config.install_prefs.custom_install_plan = plan;
        self.app_config.install_prefs.repair_boot = true;
        Ok(true)
    }

    pub(super) unsafe fn install_intent(
        &self,
    ) -> Result<
        crate::core::native_install_controller::StartInstallIntent,
        crate::core::native_install_controller::InstallValidationError,
    > {
        let handles = self.handles.as_ref().expect("native controls must exist");
        let mut prefs = self.app_config.install_prefs.clone();
        // Preinstalled packages are implemented by the built-in unattended first-logon plan.
        // If unattended setup was disabled after a previous selection, the now-hidden choices
        // must not survive into the execution snapshot or turn into a late validation failure.
        if !prefs.unattended_install {
            prefs.advanced_options.preinstalled_software.clear();
            prefs.advanced_options.install_vmware_tools = false;
        }
        // VMware Tools is deliberately not part of the general selection dialog. Resolve the
        // separate checkbox into the same validated runtime package list only when every current
        // gate still holds at the installation snapshot boundary.
        if prefs.unattended_install
            && prefs.advanced_options.install_vmware_tools
            && self.machine_environment == MachineEnvironment::Vmware
        {
            if let Some(software) = self.download_controller.vmware_tools_entry() {
                if !prefs
                    .advanced_options
                    .preinstalled_software
                    .iter()
                    .any(|selected| selected.id.eq_ignore_ascii_case(&software.id))
                {
                    if let Some(package) =
                        crate::core::native_download_controller::NativeDownloadController::selected_package(software)
                    {
                        prefs.advanced_options.preinstalled_software.push(package);
                    }
                }
            }
        }
        let image_path = self.effective_image_path.clone().unwrap_or_default();
        let is_gho = std::path::Path::new(&image_path)
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                matches!(extension.to_ascii_lowercase().as_str(), "gho" | "ghs")
            });
        let pe = self.available_pe();
        NativeInstallState {
            image_ready: !image_path.trim().is_empty() || self.xp_i386_source.is_some(),
            selected_image: if is_gho {
                None
            } else {
                let index = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
                self.image_volumes
                    .get(usize::try_from(index).unwrap_or(usize::MAX))
                    .map(|image| SelectedImageMetadata {
                        volume_index: image.index,
                        major_version: image.major_version,
                        minor_version: image.minor_version,
                        build: image.build,
                        architecture: image.architecture,
                    })
            },
            image_path,
            image_backing_path: self
                .mounted_iso
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            xp_i386_source: self.xp_i386_source.clone(),
            target: self.selected_install_target(),
            is_pe_environment: crate::core::disk::DiskManager::is_pe_environment(),
            pe_available: !pe.is_empty(),
            custom_unattend_path: self.custom_unattend_path.clone(),
            custom_unattend_error: self.custom_unattend_error.clone(),
            partition_refresh_pending: self.partition_refresh_requested
                || self.partition_refresh_in_flight,
            partition_refresh_error: self.partition_refresh_error.clone(),
            pca_detection_pending: self.pca_detection_pending || self.pca_target_detection_pending,
            pca_selection_error: self.pca_selection_error(),
            advanced_options_enabled: self.advanced_page.is_some(),
            prefs,
        }
        .start_intent()
    }
}
