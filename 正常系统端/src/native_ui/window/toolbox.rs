use super::*;

#[cfg(feature = "non-elevated-tests")]
pub(super) fn quick_partition_visual_fixture() -> Vec<crate::core::quick_partition::PhysicalDisk> {
    use crate::core::disk::PartitionStyle;
    use crate::core::quick_partition::{DiskPartitionInfo, PhysicalDisk};

    const MIB: u64 = 1024 * 1024;
    pub(super) const GIB: u64 = 1024 * MIB;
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

impl NativeWindow {
    unsafe fn activate_visible_tool_dialog(&self) -> bool {
        self.tool_dialogs
            .iter()
            .any(|dialog| dialog.shell.activate_if_visible())
            || self
                .mutating_tool_dialogs
                .iter()
                .any(|dialog| dialog.shell.activate_if_visible())
            || self
                .time_sync_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .network_reset_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .batch_format_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .storage_driver_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .password_reset_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .driver_transfer_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.activate_if_visible())
            || self
                .boot_repair_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .preinstall_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .appx_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .nvidia_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .partition_copy_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .quick_partition_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .bitlocker_manage_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .expand_c_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.shell.activate_if_visible())
            || self
                .hardware_inspector_dialog
                .as_ref()
                .is_some_and(|dialog| dialog.activate_if_visible())
    }

    pub(super) unsafe fn handle_tool_intent(&mut self, hwnd: HWND, intent: ToolIntent) {
        let Some(action) =
            crate::core::native_tools_controller::NativeToolAction::from_native_index(
                intent as usize,
            )
        else {
            return;
        };
        let plan = crate::core::native_tools_controller::plan_tool(action);
        let environment = if crate::core::disk::DiskManager::is_pe_environment() {
            crate::core::native_tools_controller::ToolEnvironment::Pe
        } else {
            crate::core::native_tools_controller::ToolEnvironment::Desktop
        };
        if !plan.is_supported(environment) {
            log::warn!("当前环境不支持工具操作: {action:?}");
            return;
        }
        // Consume a pending Close/command result before deciding whether another tool may open.
        // This also prevents a just-hidden dialog from surviving until a later tool restarts the
        // polling timer.
        self.poll_tool_dialogs(hwnd);
        if self.activate_visible_tool_dialog() {
            return;
        }
        log::info!(
            "原生工具意图已安全路由: action={action:?}, route={:?}, safety={:?}",
            plan.route,
            plan.safety
        );
        if intent == ToolIntent::EnterPeMaintenance {
            self.start_pe_maintenance(hwnd);
            return;
        }
        if intent == ToolIntent::HardwareInspector {
            match NativeHardwareInspectorDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.hardware_inspector_dialog = Some(dialog);
                    self.start_hardware_inspector(hwnd);
                }
                Err(error) => log::error!("创建详细硬件检测对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::ExpandC {
            match NativeExpandCDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.expand_c_dialog = Some(dialog);
                    self.start_expand_c_analysis(hwnd);
                }
                Err(error) => log::error!("创建无损扩大 C 盘对话框失败: {error}"),
            }
            return;
        }
        if matches!(intent, ToolIntent::RunGhost | ToolIntent::RunSpaceSniffer) {
            self.start_external_tool(hwnd, action);
            return;
        }
        if intent == ToolIntent::TimeSynchronization {
            match NativeTimeSyncDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.time_sync_dialog = Some(dialog);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建系统时间校准对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::ResetNetwork {
            match NativeNetworkResetDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.network_reset_dialog = Some(dialog);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建网络重置对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::BatchFormat {
            self.batch_format_generation = self.batch_format_generation.wrapping_add(1);
            let generation = self.batch_format_generation;
            match NativeBatchFormatDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.batch_format_dialog = Some(dialog);
                    self.start_batch_format_inventory(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建批量格式化对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::ImportStorageDriver {
            self.storage_driver_generation = self.storage_driver_generation.wrapping_add(1);
            let generation = self.storage_driver_generation;
            match NativeStorageDriverDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.storage_driver_dialog = Some(dialog);
                    self.start_storage_driver_inventory(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建存储控制器驱动导入对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::ResetPassword {
            self.password_reset_generation = self.password_reset_generation.wrapping_add(1);
            let generation = self.password_reset_generation;
            let is_pe = self
                .config
                .system_info
                .as_ref()
                .is_some_and(|info| info.is_pe_environment);
            let targets = if is_pe {
                Vec::new()
            } else {
                vec![PasswordResetTargetOption {
                    target: crate::core::native_password_reset::PasswordResetTarget::CurrentSystem,
                    label: crate::tr!("当前系统（在线）"),
                }]
            };
            match NativePasswordResetDialog::create(hwnd, targets) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.password_reset_dialog = Some(dialog);
                    self.start_password_reset_targets(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建密码重置对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::DriverBackupRestore {
            let state = crate::core::native_driver_transfer::DriverTransferState {
                inventory_loading: true,
                status: crate::tr!("正在检测 Windows 分区，请稍候"),
                ..Default::default()
            };
            match NativeDriverTransferDialog::create(hwnd, state) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.driver_transfer_dialog = Some(dialog);
                    self.start_driver_transfer_inventory();
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建驱动备份还原对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::RepairBoot {
            self.boot_repair_generation = self.boot_repair_generation.wrapping_add(1);
            let generation = self.boot_repair_generation;
            match NativeBootRepairDialog::create(hwnd, Vec::new()) {
                Ok(mut dialog) => {
                    dialog.set_loading();
                    dialog.show_modeless();
                    self.boot_repair_dialog = Some(dialog);
                    self.start_boot_repair_inventory(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建一键修复引导对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::RemoveAppx {
            self.appx_generation = self.appx_generation.wrapping_add(1);
            let generation = self.appx_generation;
            let is_pe = self
                .config
                .system_info
                .as_ref()
                .is_some_and(|info| info.is_pe_environment);
            let state = crate::core::native_appx_selection::NativeAppxDialogState::loading(
                is_pe,
                crate::tr!("正在检测 Windows 系统..."),
            );
            match NativeAppxDialog::create(hwnd, state) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.appx_dialog = Some(dialog);
                    self.start_appx_targets(generation, !is_pe);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建 APPX 移除对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::NvidiaDriverRemoval {
            self.nvidia_generation = self.nvidia_generation.wrapping_add(1);
            let generation = self.nvidia_generation;
            let is_pe = self
                .config
                .system_info
                .as_ref()
                .is_some_and(|info| info.is_pe_environment);
            let targets = if is_pe {
                Vec::new()
            } else {
                vec![NvidiaRemovalTargetOption {
                    target: crate::core::native_nvidia_removal::NvidiaRemovalTarget::CurrentSystem,
                    label: crate::tr!("当前系统（在线）"),
                }]
            };
            match NativeNvidiaRemovalDialog::create(hwnd, targets) {
                Ok(mut dialog) => {
                    let _ = dialog.begin_initial_load();
                    dialog.show_modeless();
                    self.nvidia_dialog = Some(dialog);
                    self.start_nvidia_targets(generation, !is_pe);
                    self.start_nvidia_hardware(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建 NVIDIA 驱动卸载对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::PartitionCopy {
            self.partition_copy_generation = self.partition_copy_generation.wrapping_add(1);
            let generation = self.partition_copy_generation;
            match NativePartitionCopyDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.partition_copy_dialog = Some(dialog);
                    self.start_partition_copy_inventory(hwnd, generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建分区对拷对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::QuickPartition {
            self.quick_partition_generation = self.quick_partition_generation.wrapping_add(1);
            let generation = self.quick_partition_generation;
            let recommended_style =
                if self.config.system_info.as_ref().is_some_and(|info| {
                    info.boot_mode == crate::core::system_info::BootMode::Legacy
                }) {
                    crate::core::disk::PartitionStyle::MBR
                } else {
                    crate::core::disk::PartitionStyle::GPT
                };
            let used_drive_letters = self
                .partitions
                .iter()
                .filter_map(|partition| partition.letter.chars().next())
                .collect();
            let system_drive = match lr_core::windows_storage::current_windows_drive_letter() {
                Ok(letter) => letter,
                Err(error) => {
                    let message = crate::tr!("无法识别当前运行的 Windows 分区：{}", error);
                    log::error!("{message}");
                    return;
                }
            };
            match NativeQuickPartitionDialog::create(
                hwnd,
                recommended_style,
                used_drive_letters,
                system_drive,
            ) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.quick_partition_dialog = Some(dialog);
                    self.start_quick_partition_inventory(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建一键分区对话框失败: {error}"),
            }
            return;
        }
        if intent == ToolIntent::ManageBitLocker {
            self.bitlocker_manage_generation = self.bitlocker_manage_generation.wrapping_add(1);
            let generation = self.bitlocker_manage_generation;
            match NativeBitLockerManageDialog::create(hwnd) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.bitlocker_manage_dialog = Some(dialog);
                    self.start_bitlocker_manage_inventory(generation);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                }
                Err(error) => log::error!("创建 BitLocker 管理对话框失败: {error}"),
            }
            return;
        }
        let kind = match intent {
            ToolIntent::NetworkInformation => Some(ToolDialogKind::NetworkInformation),
            ToolIntent::SoftwareList => Some(ToolDialogKind::SoftwareList),
            ToolIntent::ReadGhoPassword => Some(ToolDialogKind::ReadGhoPassword),
            ToolIntent::VerifyImage => Some(ToolDialogKind::VerifyImage),
            ToolIntent::VerifyFileHash => Some(ToolDialogKind::VerifyFileHash),
            _ => None,
        };
        if let Some(kind) = kind {
            match NativeToolDialog::create(hwnd, kind) {
                Ok(mut dialog) => {
                    dialog.show_modeless();
                    self.tool_dialogs.push(dialog);
                    let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                    match kind {
                        ToolDialogKind::NetworkInformation => {
                            self.start_read_only_tool(kind, ReadOnlyToolRequest::NetworkInformation)
                        }
                        ToolDialogKind::SoftwareList => {
                            self.start_read_only_tool(kind, ReadOnlyToolRequest::InstalledSoftware)
                        }
                        _ => {}
                    }
                }
                Err(error) => log::error!("创建原生工具对话框失败: {error}"),
            }
        }
    }

    unsafe fn start_external_tool(
        &mut self,
        hwnd: HWND,
        action: crate::core::native_tools_controller::NativeToolAction,
    ) {
        let plan = plan_execution(ToolExecutionRequest::NativeAction {
            action,
            // The legacy button click itself is the explicit request to launch the bundled tool.
            confirmed: true,
        });
        let ToolExecutionPlan::External(external) = plan else {
            log::error!("无法生成外部工具启动计划");
            return;
        };
        self.tool_background_jobs = self.tool_background_jobs.saturating_add(1);
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let request = NativeToolBackendRequest::External(external);
            let result = NativeToolBackend::execute(&request)
                .map(format_tool_backend_result)
                .unwrap_or_else(|error| Err(error.to_string()));
            let _ = sender.send(ToolWorkerMessage::ExternalCompleted(action, result));
        });
    }

    pub(super) unsafe fn start_read_only_tool(
        &mut self,
        kind: ToolDialogKind,
        request: ReadOnlyToolRequest,
    ) {
        if let Some(dialog) = self
            .tool_dialogs
            .iter_mut()
            .find(|dialog| dialog.kind() == kind)
        {
            match &request {
                ReadOnlyToolRequest::NetworkInformation => dialog.set_network_state(
                    &crate::native_ui::tool_dialogs::NetworkInformationState {
                        loading: true,
                        ..Default::default()
                    },
                ),
                ReadOnlyToolRequest::InstalledSoftware => {
                    dialog.set_software_state(&crate::native_ui::tool_dialogs::SoftwareListState {
                        loading: true,
                        ..Default::default()
                    })
                }
                ReadOnlyToolRequest::GhoPassword { path } => dialog.set_gho_password_state(
                    &crate::native_ui::tool_dialogs::GhoPasswordState {
                        path: path.clone(),
                        reading: true,
                        ..Default::default()
                    },
                ),
                ReadOnlyToolRequest::VerifyImage { path } => dialog.set_image_verification_state(
                    &crate::native_ui::tool_dialogs::ImageVerificationState {
                        path: path.clone(),
                        verifying: true,
                        ..Default::default()
                    },
                ),
                ReadOnlyToolRequest::Sha256 { path, expected } => {
                    dialog.set_file_hash_state(&crate::native_ui::tool_dialogs::FileHashState {
                        path: path.clone(),
                        expected: expected.clone(),
                        verifying: true,
                        ..Default::default()
                    })
                }
            }
            dialog.show_modeless();
        }

        let cancel = if matches!(request, ReadOnlyToolRequest::VerifyImage { .. }) {
            if let Some(previous) = self.image_verify_cancel.take() {
                previous.store(true, Ordering::SeqCst);
            }
            let flag = Arc::new(AtomicBool::new(false));
            self.image_verify_cancel = Some(Arc::clone(&flag));
            Some(flag)
        } else {
            None
        };
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let plan = crate::core::native_tool_executor::plan_execution(
                ToolExecutionRequest::ReadOnly(request.clone()),
            );
            let progress_sender = sender.clone();
            let progress_request = request.clone();
            let mut reporter = move |event| {
                let _ = progress_sender.send(ToolWorkerMessage::Progress(
                    kind,
                    progress_request.clone(),
                    event,
                ));
            };
            let result =
                NativeToolExecutor::execute_read_only_with_cancel(&plan, &mut reporter, cancel)
                    .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::Completed(kind, request, result));
        });
    }

    pub(super) fn start_dynamic_tool_inventory(
        &self,
        kind: MutatingToolKind,
        target: String,
        generation: u64,
    ) {
        let inventory_kind = match kind {
            MutatingToolKind::ResetPassword => {
                crate::core::native_tool_inventory::DynamicInventoryKind::ResetPasswordAccounts
            }
            MutatingToolKind::RemoveAppx => {
                crate::core::native_tool_inventory::DynamicInventoryKind::RemoveAppxPackages
            }
            MutatingToolKind::NvidiaDriverRemoval => {
                crate::core::native_tool_inventory::DynamicInventoryKind::NvidiaDevices
            }
            _ => return,
        };
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_tool_inventory::load_dynamic(inventory_kind, &target)
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::DynamicInventoryCompleted {
                kind,
                target,
                generation,
                result,
            });
        });
    }

    fn start_first_choice_inventory(&self, kind: MutatingToolKind, include_current: bool) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let result = if kind == MutatingToolKind::QuickPartition {
                crate::core::native_tool_inventory::load_physical_disks()
            } else {
                crate::core::native_tool_inventory::load_windows_targets(
                    &partitions,
                    include_current,
                )
            }
            .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::FirstChoiceInventoryCompleted { kind, result });
        });
    }

    pub(super) unsafe fn start_confirmed_tool(
        &mut self,
        kind: MutatingToolKind,
        execution: &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent,
    ) -> bool {
        let request = match confirmed_tool_backend_request(kind, execution) {
            Ok(request) => request,
            Err(error) => {
                if let Some(dialog) = self
                    .mutating_tool_dialogs
                    .iter_mut()
                    .find(|dialog| dialog.kind() == kind)
                {
                    let mut state = dialog.state().clone();
                    state.status = error;
                    dialog.set_state(state);
                    dialog.show_modeless();
                }
                return false;
            }
        };
        let Some(task) = self
            .write_task_gate
            .try_begin(WriteTaskKind::Confirmed(kind))
        else {
            let message = crate::tr!("另一个写入任务正在执行，请等待其完成后再试。");
            if let Some(dialog) = self
                .mutating_tool_dialogs
                .iter_mut()
                .find(|dialog| dialog.kind() == kind)
            {
                let mut state = dialog.state().clone();
                state.loading = false;
                state.status = message.clone();
                dialog.set_state(state);
                dialog.show_modeless();
            }
            log::warn!("拒绝并发启动工具写任务 {kind:?}: {message}");
            return false;
        };
        if let Some(dialog) = self
            .mutating_tool_dialogs
            .iter_mut()
            .find(|dialog| dialog.kind() == kind)
        {
            let mut state = dialog.state().clone();
            state.loading = true;
            state.status = crate::tr!("正在执行已确认的操作...");
            dialog.set_state(state);
            dialog.show_modeless();
        }
        self.tool_background_jobs = self.tool_background_jobs.saturating_add(1);
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = match NativeToolBackend::execute(&request) {
                Ok(result) => format_tool_backend_result(result),
                Err(error) => Err(error.to_string()),
            };
            let _ = sender.send(ToolWorkerMessage::MutatingCompleted { task, kind, result });
        });
        true
    }

    pub(super) unsafe fn handle_tool_content_action(
        &mut self,
        command_id: u16,
        control: HWND,
    ) -> bool {
        let intent = self
            .tool_dialogs
            .iter()
            .find(|dialog| dialog.owns_content_action(control))
            .and_then(|dialog| dialog.handle_content_action(command_id));
        match intent {
            Some(ToolDialogIntent::BrowseGhoImage) => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(crate::tr!("Ghost 镜像"), &["gho", "ghs"])
                    .pick_file()
                {
                    if let Some(dialog) = self
                        .tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == ToolDialogKind::ReadGhoPassword)
                    {
                        dialog.set_gho_password_state(
                            &crate::native_ui::tool_dialogs::GhoPasswordState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                        dialog.show_modeless();
                    }
                }
                true
            }
            Some(ToolDialogIntent::BrowseImageForVerification) => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        crate::tr!("系统镜像"),
                        &["wim", "esd", "swm", "gho", "ghs", "iso"],
                    )
                    .pick_file()
                {
                    if let Some(dialog) = self
                        .tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == ToolDialogKind::VerifyImage)
                    {
                        dialog.set_image_verification_state(
                            &crate::native_ui::tool_dialogs::ImageVerificationState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                        dialog.show_modeless();
                    }
                }
                true
            }
            Some(ToolDialogIntent::BrowseFileForHash) => {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    if let Some(dialog) = self
                        .tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == ToolDialogKind::VerifyFileHash)
                    {
                        dialog.set_file_hash_state(
                            &crate::native_ui::tool_dialogs::FileHashState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                        dialog.show_modeless();
                    }
                }
                true
            }
            Some(ToolDialogIntent::CopyGhoPassword { password }) => {
                if let Err(error) = clipboard_win::set_clipboard_string(&password) {
                    log::warn!("复制 GHO 密码到剪贴板失败: {error}");
                }
                true
            }
            Some(ToolDialogIntent::CancelImageVerification) => {
                if let Some(cancel) = &self.image_verify_cancel {
                    cancel.store(true, Ordering::SeqCst);
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn has_tool_dialog_activity(&self) -> bool {
        self.feedback_prompt.is_some()
            || !self.tool_dialogs.is_empty()
            || !self.mutating_tool_dialogs.is_empty()
            || self.time_sync_dialog.is_some()
            || self.network_reset_dialog.is_some()
            || self.batch_format_dialog.is_some()
            || self.storage_driver_dialog.is_some()
            || self.password_reset_dialog.is_some()
            || self.driver_transfer_dialog.is_some()
            || self.boot_repair_dialog.is_some()
            || self.preinstall_dialog.is_some()
            || self.appx_dialog.is_some()
            || self.nvidia_dialog.is_some()
            || self.partition_copy_dialog.is_some()
            || self.quick_partition_dialog.is_some()
            || self.bitlocker_manage_dialog.is_some()
            || self.expand_c_dialog.is_some()
            || self.expand_c_analysis.is_some()
            || self.expand_c_execution.is_some()
            || self.hardware_inspector_dialog.is_some()
            || self.pe_maintenance_dialog.is_some()
            || self.tool_background_jobs != 0
            || self.write_task_gate.active().is_some()
    }

    fn request_hardware_refresh(&self, hwnd: HWND) {
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = crate::core::hardware_info::HardwareInfo::collect().ok();
            let payload = Box::into_raw(Box::new(result));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_HARDWARE_INFO_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
    }
}
