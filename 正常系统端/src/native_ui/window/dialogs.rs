use super::*;

impl NativeWindow {
    pub(super) unsafe fn poll_tool_dialogs(&mut self, hwnd: HWND) {
        self.poll_feedback_prompt();
        self.poll_device_dialogs(hwnd);
        let quick_partition_intent = self.pending_quick_partition_command.take().or_else(|| {
            self.quick_partition_dialog
                .as_mut()
                .and_then(|dialog| dialog.take_intent())
        });
        match quick_partition_intent {
            Some(QuickPartitionDialogIntent::Close) => {
                self.quick_partition_generation = self.quick_partition_generation.wrapping_add(1);
                self.quick_partition_dialog = None;
            }
            Some(QuickPartitionDialogIntent::RefreshInventory) => {
                self.quick_partition_generation = self.quick_partition_generation.wrapping_add(1);
                self.start_quick_partition_inventory(self.quick_partition_generation);
            }
            Some(QuickPartitionDialogIntent::RequestConfirmation(request)) => {
                let spec = DialogSpec {
                    window_title: crate::tr!("确认一键分区"),
                    title: crate::tr!("确认一键分区"),
                    description: crate::tr!(
                        "将清除物理磁盘 {} 上的全部分区和数据，并按当前规划重新分区。\n\n此操作无法撤销，请再次核对磁盘型号、容量和分区规划。",
                        request.disk.disk_number
                    ),
                    width: 650,
                    height: 340,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认一键分区"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            let started = self.start_confirmed_tool(
                                MutatingToolKind::QuickPartition,
                                &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::QuickPartition {
                                    request,
                                },
                            );
                            if started {
                                self.quick_partition_generation =
                                    self.quick_partition_generation.wrapping_add(1);
                                self.quick_partition_dialog = None;
                            } else if let Some(dialog) = &mut self.quick_partition_dialog {
                                dialog.set_operation_error(crate::tr!(
                                    "另一个写入任务正在执行，请等待其完成后再试。"
                                ));
                                dialog.show_modeless();
                            }
                        } else if let Some(dialog) = &mut self.quick_partition_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => log::error!("创建一键分区二次确认对话框失败: {error}"),
                }
            }
            Some(QuickPartitionDialogIntent::RequestFormatOptions(target)) => {
                if let Some(options) =
                    prompt_partition_format_options(hwnd, self.font, &target.current_label)
                {
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.stage_format(target, options);
                        dialog.show_modeless();
                    }
                } else if let Some(dialog) = &mut self.quick_partition_dialog {
                    dialog.show_modeless();
                }
            }
            Some(QuickPartitionDialogIntent::ApplyPending(operations)) => {
                let offline_expand = pending_offline_expand_request(&operations);
                let compound_expand = pending_compound_offline_expand_preview(&operations);
                let has_offline_expand = pending_requires_offline_expand(&operations);
                if has_offline_expand && offline_expand.is_none() && compound_expand.is_none() {
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.set_operation_error(crate::tr!(
                            "当前版本只支持使用目标卷后方已有连续未分配空间的纯扩展；需要收缩、转移或移动分区的暂存方案不会创建 PE 交接。"
                        ));
                        dialog.show_modeless();
                    }
                    return;
                }
                let offline_preview = offline_expand.as_ref().or(compound_expand.as_ref());
                let spec = DialogSpec {
                    window_title: crate::tr!("确认分区操作"),
                    title: crate::tr!("确认分区操作"),
                    description: offline_preview.map_or_else(
                        || {
                            crate::tr!(
                                "将应用 {} 项暂存的分区修改。\n\n执行前会重新读取磁盘身份和分区布局，每一步完成后都会复核结果。此操作可能导致数据丢失。",
                                operations.len()
                            )
                        },
                        |request| {
                            if request.borrow_from_left {
                                crate::tr!(
                                    "将把分区 {}: 扩大到 {:.1} GB。需要先收缩左侧紧邻分区并向左移动目标分区；操作将在 WinPE 中执行并需要重启，请先备份重要数据。",
                                    request.target_partition,
                                    request.target_size_mb as f64 / 1024.0
                                )
                            } else {
                                crate::tr!(
                                    "将把分区 {}: 扩大到 {:.1} GB。需要先收缩并向右移动紧邻的后方分区；操作将在 WinPE 中执行并需要重启，请先备份重要数据。",
                                    request.target_partition,
                                    request.target_size_mb as f64 / 1024.0
                                )
                            }
                        },
                    ),
                    width: 620,
                    height: 260,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认执行"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        confirmation.fit_content_height(0);
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(request) = offline_expand {
                                if let Some(dialog) = &mut self.quick_partition_dialog {
                                    dialog.set_operation_status(crate::tr!("正在准备扩容环境..."));
                                }
                                self.start_expand_c_execution(hwnd, request);
                            } else if compound_expand.is_some() {
                                if let Err(error) = self.quick_partition_compound_pe_ready() {
                                    if let Some(dialog) = &mut self.quick_partition_dialog {
                                        dialog.set_operation_error(error);
                                        dialog.show_modeless();
                                    }
                                    return;
                                }
                                if let Some(dialog) = &mut self.quick_partition_dialog {
                                    dialog.set_operation_status(crate::tr!(
                                        "正在应用右侧分区扩容并复核磁盘布局..."
                                    ));
                                }
                                self.start_quick_partition_compound_offline(operations);
                            } else {
                                self.start_quick_partition_pending(operations);
                            }
                        } else if let Some(dialog) = &mut self.quick_partition_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => log::error!("创建分区操作二次确认对话框失败: {error}"),
                }
            }
            Some(QuickPartitionDialogIntent::CloseWithPending { apply_allowed }) => {
                let spec = DialogSpec {
                    window_title: crate::tr!("保存分区修改"),
                    title: crate::tr!("存在未应用的修改"),
                    description: crate::tr!("关闭前是否应用已暂存的分区修改？"),
                    width: 560,
                    height: 240,
                    buttons: DialogButtons {
                        primary: crate::tr!("应用"),
                        secondary: Some(crate::tr!("放弃修改")),
                        cancel: Some(crate::tr!("取消")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        confirmation.fit_content_height(0);
                        confirmation.set_primary_enabled(apply_allowed);
                        match confirmation.show_modal() {
                            DialogResult::Primary => {
                                let operations = self
                                    .quick_partition_dialog
                                    .as_ref()
                                    .map(|dialog| dialog.pending_operations())
                                    .unwrap_or_default();
                                if !operations.is_empty() {
                                    let offline_expand =
                                        pending_offline_expand_request(&operations);
                                    let compound_expand =
                                        pending_compound_offline_expand_preview(&operations);
                                    if pending_requires_offline_expand(&operations)
                                        && offline_expand.is_none()
                                        && compound_expand.is_none()
                                    {
                                        if let Some(dialog) = &mut self.quick_partition_dialog {
                                            dialog.set_operation_error(crate::tr!(
                                                "当前版本只支持使用目标卷后方已有连续未分配空间的纯扩展；需要收缩、转移或移动分区的暂存方案不会创建 PE 交接。"
                                            ));
                                            dialog.show_modeless();
                                        }
                                        return;
                                    }
                                    if let Some(request) = offline_expand {
                                        if let Some(dialog) = &mut self.quick_partition_dialog {
                                            dialog.set_operation_status(crate::tr!(
                                                "正在准备扩容环境..."
                                            ));
                                        }
                                        self.start_expand_c_execution(hwnd, request);
                                    } else if compound_expand.is_some() {
                                        if let Err(error) = self.quick_partition_compound_pe_ready()
                                        {
                                            if let Some(dialog) = &mut self.quick_partition_dialog {
                                                dialog.set_operation_error(error);
                                                dialog.show_modeless();
                                            }
                                            return;
                                        }
                                        if let Some(dialog) = &mut self.quick_partition_dialog {
                                            dialog.set_operation_status(crate::tr!(
                                                "正在应用右侧分区扩容并复核磁盘布局..."
                                            ));
                                        }
                                        self.start_quick_partition_compound_offline(operations);
                                    } else {
                                        self.start_quick_partition_pending(operations);
                                    }
                                }
                            }
                            DialogResult::Secondary => {
                                self.quick_partition_generation =
                                    self.quick_partition_generation.wrapping_add(1);
                                self.quick_partition_dialog = None;
                            }
                            DialogResult::Cancel => {
                                if let Some(dialog) = &mut self.quick_partition_dialog {
                                    dialog.show_modeless();
                                }
                            }
                        }
                    }
                    Err(error) => log::error!("创建未应用修改确认对话框失败: {error}"),
                }
            }
            None => {}
        }
        let bitlocker_intent = self.pending_bitlocker_manage_command.take().or_else(|| {
            self.bitlocker_manage_dialog
                .as_mut()
                .and_then(|dialog| dialog.take_intent())
        });
        match bitlocker_intent {
            Some(BitLockerManageDialogIntent::Close) => {
                self.bitlocker_manage_generation = self.bitlocker_manage_generation.wrapping_add(1);
                self.bitlocker_manage_dialog = None;
            }
            Some(BitLockerManageDialogIntent::RefreshInventory) => {
                self.bitlocker_manage_generation = self.bitlocker_manage_generation.wrapping_add(1);
                self.start_bitlocker_manage_inventory(self.bitlocker_manage_generation);
            }
            Some(BitLockerManageDialogIntent::ExportRecoveryKey(key)) => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("BitLocker-Recovery-Key.txt")
                    .add_filter(crate::tr!("文本文件"), &["txt"])
                    .save_file()
                {
                    if let Err(error) = std::fs::write(path, key.expose()) {
                        log::warn!("导出 BitLocker 恢复密钥失败: {error}");
                    }
                }
                if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                    dialog.show_modeless();
                }
            }
            Some(BitLockerManageDialogIntent::RequestOperation(operation)) => {
                let read_only = matches!(
                    &operation,
                    crate::core::native_bitlocker_manage::BitLockerManageIntent::ReadRecoveryKey { .. }
                );
                let confirmed = if read_only {
                    true
                } else {
                    let spec = DialogSpec {
                        window_title: crate::tr!("确认 BitLocker 操作"),
                        title: crate::tr!("确认 BitLocker 操作"),
                        description: crate::tr!(
                            "将对所选 BitLocker 分区执行当前操作。执行前会重新读取卷状态并复核操作是否仍然可用。"
                        ),
                        width: 620,
                        height: 300,
                        buttons: DialogButtons {
                            primary: crate::tr!("确认执行"),
                            secondary: None,
                            cancel: Some(crate::tr!("返回检查")),
                        },
                    };
                    match DialogShell::create(hwnd, spec) {
                        Ok(mut confirmation) => confirmation.show_modal() == DialogResult::Primary,
                        Err(error) => {
                            log::error!("创建 BitLocker 二次确认对话框失败: {error}");
                            false
                        }
                    }
                };
                if confirmed {
                    if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                        dialog.set_running(if read_only {
                            crate::tr!("正在读取恢复密钥...")
                        } else {
                            crate::tr!("正在执行 BitLocker 操作...")
                        });
                    }
                    self.start_bitlocker_manage_operation(operation);
                } else if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                    dialog.show_modeless();
                }
            }
            None => {}
        }
        if let Some(dialog) = &mut self.hardware_inspector_dialog {
            dialog.refresh_layout();
        }
        let hardware_inspector_intent = self
            .hardware_inspector_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match hardware_inspector_intent {
            Some(HardwareInspectorIntent::Refresh) => self.start_hardware_inspector(hwnd),
            Some(HardwareInspectorIntent::Close) => {
                self.hardware_inspector_generation =
                    self.hardware_inspector_generation.wrapping_add(1);
                self.hardware_inspector_dialog = None;
            }
            None => {}
        }

        self.poll_background_dialogs(hwnd);
        self.poll_expansion_dialog(hwnd);
        if !self.has_tool_dialog_activity() {
            let _ = KillTimer(hwnd, TOOL_DIALOG_TIMER_ID);
        }
    }

    unsafe fn poll_device_dialogs(&mut self, hwnd: HWND) {
        if let Some(dialog) = &mut self.pe_maintenance_dialog {
            if dialog.take_close() {
                self.pe_maintenance_dialog = None;
                let _ = KillTimer(hwnd, PE_MAINTENANCE_ANIMATION_TIMER_ID);
            }
        } else {
            let _ = KillTimer(hwnd, PE_MAINTENANCE_ANIMATION_TIMER_ID);
        }
        if let Some(dialog) = &mut self.preinstall_dialog {
            dialog.reconcile_category_selection();
        }
        match self
            .preinstall_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent())
        {
            Some(PreinstallDialogIntent::Apply(packages)) => {
                let selected = packages.len();
                self.preinstall_selection_user_set = true;
                self.app_config
                    .install_prefs
                    .advanced_options
                    .preinstalled_software = packages;
                if let Some(page) = &self.advanced_page {
                    page.set_preinstalled_software_count(selected);
                }
                self.preinstall_dialog = None;
            }
            Some(PreinstallDialogIntent::Close) => self.preinstall_dialog = None,
            None => {}
        }
        match self
            .time_sync_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent())
        {
            Some(TimeSyncDialogIntent::Confirm) => {
                self.time_sync_dialog = None;
                self.start_confirmed_tool(
                    MutatingToolKind::TimeSynchronization,
                    &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::SynchronizeTime {
                        server: String::new(),
                    },
                );
            }
            Some(TimeSyncDialogIntent::Close) => self.time_sync_dialog = None,
            None => {}
        }
        match self
            .network_reset_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent())
        {
            Some(NetworkResetDialogIntent::Confirm) => {
                self.network_reset_dialog = None;
                self.start_confirmed_tool(
                    MutatingToolKind::ResetNetwork,
                    &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ResetNetwork,
                );
            }
            Some(NetworkResetDialogIntent::Close) => self.network_reset_dialog = None,
            None => {}
        }
        let batch_format_intent = self
            .batch_format_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match batch_format_intent {
            Some(BatchFormatDialogIntent::Refresh) => {
                self.batch_format_generation = self.batch_format_generation.wrapping_add(1);
                self.start_batch_format_inventory(self.batch_format_generation);
            }
            Some(BatchFormatDialogIntent::Close) => {
                self.batch_format_generation = self.batch_format_generation.wrapping_add(1);
                self.batch_format_dialog = None;
            }
            Some(BatchFormatDialogIntent::RequestConfirmation(execution)) => {
                let selected = match &execution {
                    crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::BatchFormat {
                        partitions,
                        ..
                    } => partitions.join("、"),
                    _ => String::new(),
                };
                let spec = DialogSpec {
                    window_title: crate::tr!("确认格式化所选分区"),
                    title: crate::tr!("确认格式化所选分区"),
                    description: crate::tr!(
                        "将格式化以下分区并清除其中全部数据：{}\n\n此操作无法撤销。",
                        selected
                    ),
                    width: 620,
                    height: 300,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认格式化"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        confirmation.fit_content_height(0);
                        if confirmation.show_modal() == DialogResult::Primary {
                            if self.start_confirmed_tool(MutatingToolKind::BatchFormat, &execution)
                            {
                                self.batch_format_generation =
                                    self.batch_format_generation.wrapping_add(1);
                                self.batch_format_dialog = None;
                            } else if let Some(dialog) = &mut self.batch_format_dialog {
                                dialog.set_inventory(Err(crate::tr!(
                                    "另一个写入任务正在执行，请等待其完成后再试。"
                                )));
                                dialog.show_modeless();
                            }
                        } else if let Some(dialog) = &mut self.batch_format_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建批量格式化二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.batch_format_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let storage_driver_intent = self
            .storage_driver_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match storage_driver_intent {
            Some(StorageDriverDialogIntent::Close) => {
                self.storage_driver_generation = self.storage_driver_generation.wrapping_add(1);
                self.storage_driver_dialog = None;
            }
            Some(StorageDriverDialogIntent::RequestConfirmation(request)) => {
                let spec = DialogSpec {
                    window_title: crate::tr!("确认导入存储控制器驱动"),
                    title: crate::tr!("确认导入存储控制器驱动"),
                    description: crate::tr!(
                        "将把 LetRecovery 随包提供的存储控制器驱动导入离线 Windows：{}\n\n继续前请确认目标系统分区正确。",
                        request.target
                    ),
                    width: 620,
                    height: 300,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认导入"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(dialog) = &mut self.storage_driver_dialog {
                                dialog.set_preparing();
                                dialog.show_modeless();
                            }
                            self.start_storage_driver_prepare(
                                self.storage_driver_generation,
                                request,
                            );
                        } else if let Some(dialog) = &mut self.storage_driver_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建存储控制器驱动二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.storage_driver_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let password_reset_intent = self
            .password_reset_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match password_reset_intent {
            Some(PasswordResetDialogIntent::Close) => {
                self.password_reset_generation = self.password_reset_generation.wrapping_add(1);
                self.password_reset_dialog = None;
            }
            Some(PasswordResetDialogIntent::ReloadTargets) => {
                self.password_reset_generation = self.password_reset_generation.wrapping_add(1);
                let generation = self.password_reset_generation;
                if let Some(dialog) = &mut self.password_reset_dialog {
                    dialog.set_busy(crate::tr!("正在检测 Windows 系统..."));
                }
                self.start_password_reset_targets(generation);
            }
            Some(PasswordResetDialogIntent::LoadAccounts(target)) => {
                self.start_password_reset_accounts(self.password_reset_generation, target);
            }
            Some(PasswordResetDialogIntent::RequestConfirmation(request)) => {
                let target = match &request.target {
                    crate::core::native_password_reset::PasswordResetTarget::CurrentSystem => {
                        crate::tr!("当前系统（在线）")
                    }
                    crate::core::native_password_reset::PasswordResetTarget::OfflineWindows(
                        root,
                    ) => crate::tr!("离线 Windows（{}）", root),
                };
                let spec = DialogSpec {
                    window_title: crate::tr!("确认重置账户密码"),
                    title: crate::tr!("确认重置账户密码"),
                    description: crate::tr!(
                        "目标：{}\n账户：{}\n\n将清空该账户密码并启用账户。",
                        target,
                        request.account
                    ),
                    width: 620,
                    height: 320,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认重置"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(dialog) = &mut self.password_reset_dialog {
                                dialog.set_busy(crate::tr!("正在重置所选账户密码..."));
                            }
                            self.start_password_reset_execution(
                                self.password_reset_generation,
                                request,
                            );
                        } else if let Some(dialog) = &mut self.password_reset_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建密码重置二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.password_reset_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let driver_transfer_intent = self
            .driver_transfer_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match driver_transfer_intent {
            Some(crate::core::native_driver_transfer::DriverTransferIntent::Close) => {
                self.driver_transfer_dialog = None;
            }
            Some(crate::core::native_driver_transfer::DriverTransferIntent::BrowseDirectory(_)) => {
                if let Some(dialog) = &mut self.driver_transfer_dialog {
                    dialog.show_modeless();
                }
            }
            Some(crate::core::native_driver_transfer::DriverTransferIntent::Execute(request)) => {
                let (operation, mode) = match request.mode {
                    crate::core::native_driver_transfer::DriverTransferMode::Export => (
                        crate::tr!("导出驱动"),
                        crate::native_ui::tool_dialogs_mutating::DriverTransferMode::Backup,
                    ),
                    crate::core::native_driver_transfer::DriverTransferMode::Import => (
                        crate::tr!("导入驱动"),
                        crate::native_ui::tool_dialogs_mutating::DriverTransferMode::Restore,
                    ),
                };
                let execution =
                    crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::TransferDrivers {
                        mode,
                        directory: request.directory.clone(),
                        system_root: request.windows_root.clone(),
                    };
                let spec = DialogSpec {
                    window_title: crate::tr!("确认驱动操作"),
                    title: crate::tr!("确认驱动操作"),
                    description: crate::tr!(
                        "操作：{}\n系统分区：{}\n目录：{}\n\n请确认目标和目录正确。",
                        operation,
                        request.windows_root,
                        request.directory
                    ),
                    width: 620,
                    height: 320,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认执行"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            self.driver_transfer_dialog = None;
                            self.start_confirmed_tool(
                                MutatingToolKind::DriverBackupRestore,
                                &execution,
                            );
                        } else if let Some(dialog) = &mut self.driver_transfer_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建驱动备份还原二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.driver_transfer_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let boot_repair_intent = self
            .boot_repair_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match boot_repair_intent {
            Some(BootRepairDialogIntent::Close) => {
                self.boot_repair_generation = self.boot_repair_generation.wrapping_add(1);
                self.boot_repair_dialog = None;
            }
            Some(BootRepairDialogIntent::Refresh) => {
                self.boot_repair_generation = self.boot_repair_generation.wrapping_add(1);
                let generation = self.boot_repair_generation;
                self.start_boot_repair_inventory(generation);
            }
            Some(BootRepairDialogIntent::RequestConfirmation(request)) => {
                let spec = DialogSpec {
                    window_title: crate::tr!("确认修复 Windows 引导"),
                    title: crate::tr!("确认修复 Windows 引导"),
                    description: crate::tr!(
                        "目标系统分区：{}\n\nLetRecovery 将自动根据目标磁盘和系统环境选择正确的引导修复方式。",
                        request.target_partition
                    ),
                    width: 620,
                    height: 320,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认修复"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(dialog) = &mut self.boot_repair_dialog {
                                dialog.set_running();
                            }
                            self.start_boot_repair_execution(self.boot_repair_generation, request);
                        } else if let Some(dialog) = &mut self.boot_repair_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建引导修复二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.boot_repair_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let appx_intent = self
            .appx_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match appx_intent {
            Some(crate::core::native_appx_selection::NativeAppxDialogIntent::Close) => {
                self.appx_generation = self.appx_generation.wrapping_add(1);
                self.appx_dialog = None;
            }
            Some(crate::core::native_appx_selection::NativeAppxDialogIntent::LoadPackages {
                inventory_target,
            }) => self.start_appx_packages(inventory_target),
            Some(crate::core::native_appx_selection::NativeAppxDialogIntent::RequestRemoval(
                request,
            )) => {
                let target = match &request.target {
                    crate::core::native_appx::AppxTarget::CurrentSystem => {
                        crate::tr!("当前系统（在线）")
                    }
                    crate::core::native_appx::AppxTarget::OfflineWindows(root) => {
                        crate::tr!("离线 Windows（{}）", root)
                    }
                };
                let execution =
                    crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::RemoveAppx {
                        packages: request.packages.clone(),
                        offline_root: match &request.target {
                            crate::core::native_appx::AppxTarget::CurrentSystem => {
                                "__CURRENT__".to_owned()
                            }
                            crate::core::native_appx::AppxTarget::OfflineWindows(root) => {
                                root.clone()
                            }
                        },
                    };
                let spec = DialogSpec {
                    window_title: crate::tr!("确认移除所选 APPX 应用"),
                    title: crate::tr!("确认移除所选 APPX 应用"),
                    description: crate::tr!(
                        "目标：{}\n已选择 {} 个应用。\n\n受保护的系统关键包不会被移除。",
                        target,
                        request.packages.len()
                    ),
                    width: 620,
                    height: 320,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认移除"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            self.appx_generation = self.appx_generation.wrapping_add(1);
                            self.appx_dialog = None;
                            self.start_confirmed_tool(MutatingToolKind::RemoveAppx, &execution);
                        } else if let Some(dialog) = &mut self.appx_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建 APPX 移除二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.appx_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let nvidia_intent = self
            .nvidia_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match nvidia_intent {
            Some(NvidiaRemovalDialogIntent::Close) => {
                self.nvidia_generation = self.nvidia_generation.wrapping_add(1);
                self.nvidia_dialog = None;
            }
            Some(NvidiaRemovalDialogIntent::LoadHardwareReport) => {
                self.start_nvidia_hardware(self.nvidia_generation);
            }
            Some(NvidiaRemovalDialogIntent::ReloadTargetsAndHardware) => {
                self.nvidia_generation = self.nvidia_generation.wrapping_add(1);
                let generation = self.nvidia_generation;
                let is_pe = self
                    .config
                    .system_info
                    .as_ref()
                    .is_some_and(|info| info.is_pe_environment);
                if let Some(dialog) = &mut self.nvidia_dialog {
                    dialog.set_busy(crate::tr!("正在刷新目标和硬件信息..."));
                }
                self.start_nvidia_targets(generation, !is_pe);
                self.start_nvidia_hardware(generation);
            }
            Some(NvidiaRemovalDialogIntent::RequestConfirmation(request)) => {
                let scope = crate::core::native_nvidia_removal::removal_scope(&request.target)
                    .unwrap_or_else(|error| error.to_string());
                let spec = DialogSpec {
                    window_title: crate::tr!("确认卸载 NVIDIA 驱动"),
                    title: crate::tr!("确认卸载 NVIDIA 驱动"),
                    description: crate::tr!("{}\n\n操作完成后可能需要重新启动 Windows。", scope),
                    width: 640,
                    height: 330,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认卸载"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(dialog) = &mut self.nvidia_dialog {
                                dialog.set_busy(crate::tr!("正在卸载 NVIDIA 驱动..."));
                            }
                            self.start_nvidia_removal(self.nvidia_generation, request);
                        } else if let Some(dialog) = &mut self.nvidia_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建 NVIDIA 驱动卸载二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.nvidia_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        let partition_copy_intent = self
            .partition_copy_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match partition_copy_intent {
            Some(PartitionCopyDialogIntent::Close) => {
                if self
                    .partition_copy_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.state().copying)
                {
                    if let Some(dialog) = &mut self.partition_copy_dialog {
                        dialog.show_modeless();
                    }
                } else {
                    self.partition_copy_generation = self.partition_copy_generation.wrapping_add(1);
                    self.partition_copy_dialog = None;
                }
            }
            Some(PartitionCopyDialogIntent::RefreshInventory) => {
                self.partition_copy_generation = self.partition_copy_generation.wrapping_add(1);
                self.start_partition_copy_inventory(hwnd, self.partition_copy_generation);
            }
            Some(PartitionCopyDialogIntent::RequestConfirmation(request)) => {
                let spec = DialogSpec {
                    window_title: crate::tr!("确认分区对拷"),
                    title: crate::tr!("确认分区对拷"),
                    description: crate::tr!(
                        "将把 {} 的全部文件复制到 {}。\n\n目标分区中的同名文件可能被覆盖；请再次确认源分区和目标分区。",
                        request.source,
                        request.target
                    ),
                    width: 640,
                    height: 330,
                    buttons: DialogButtons {
                        primary: crate::tr!("确认开始对拷"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            if let Some(dialog) = &mut self.partition_copy_dialog {
                                dialog.set_copying(true);
                            }
                            self.start_partition_copy_execution(
                                self.partition_copy_generation,
                                request,
                            );
                        } else if let Some(dialog) = &mut self.partition_copy_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        log::error!("创建分区对拷二次确认对话框失败: {error}");
                        if let Some(dialog) = &mut self.partition_copy_dialog {
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
    }

    unsafe fn poll_background_dialogs(&mut self, hwnd: HWND) {
        let mut remove = Vec::new();
        let mut read_only_jobs = Vec::new();
        for (index, dialog) in self.tool_dialogs.iter_mut().enumerate() {
            let kind = dialog.kind();
            let Some(intent) = dialog.take_intent() else {
                continue;
            };
            match intent {
                ToolDialogIntent::Close => {
                    if kind == ToolDialogKind::VerifyImage {
                        if let Some(cancel) = &self.image_verify_cancel {
                            cancel.store(true, Ordering::SeqCst);
                        }
                    }
                    remove.push(index);
                }
                ToolDialogIntent::BrowseGhoImage => {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(crate::tr!("Ghost 镜像"), &["gho", "ghs"])
                        .pick_file()
                    {
                        dialog.set_gho_password_state(
                            &crate::native_ui::tool_dialogs::GhoPasswordState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::ReadGhoPassword { path } => {
                    read_only_jobs.push((kind, ReadOnlyToolRequest::GhoPassword { path }));
                }
                ToolDialogIntent::CopyGhoPassword { password } => {
                    if let Err(error) = clipboard_win::set_clipboard_string(&password) {
                        log::warn!("复制 GHO 密码到剪贴板失败: {error}");
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::BrowseImageForVerification => {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            crate::tr!("系统镜像"),
                            &["wim", "esd", "swm", "gho", "ghs", "iso"],
                        )
                        .pick_file()
                    {
                        dialog.set_image_verification_state(
                            &crate::native_ui::tool_dialogs::ImageVerificationState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::BrowseFileForHash => {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        dialog.set_file_hash_state(
                            &crate::native_ui::tool_dialogs::FileHashState {
                                path: path.to_string_lossy().into_owned(),
                                ..Default::default()
                            },
                        );
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::VerifyFileHash { path, expected } => {
                    read_only_jobs.push((kind, ReadOnlyToolRequest::Sha256 { path, expected }));
                }
                ToolDialogIntent::VerifyImage { path } => {
                    read_only_jobs.push((kind, ReadOnlyToolRequest::VerifyImage { path }));
                }
                ToolDialogIntent::CancelImageVerification => {
                    if let Some(cancel) = &self.image_verify_cancel {
                        cancel.store(true, Ordering::SeqCst);
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::RefreshNetworkInformation => {
                    read_only_jobs.push((kind, ReadOnlyToolRequest::NetworkInformation));
                }
                ToolDialogIntent::RefreshSoftwareList => {
                    read_only_jobs.push((kind, ReadOnlyToolRequest::InstalledSoftware));
                }
                ToolDialogIntent::CopyNetworkReport => {
                    let report = dialog.report_text();
                    if let Err(error) = clipboard_win::set_clipboard_string(&report) {
                        log::warn!("复制网络信息到剪贴板失败: {error}");
                    }
                    dialog.show_modeless();
                }
                ToolDialogIntent::ExportSoftwareList => {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("installed_software.txt")
                        .add_filter(crate::tr!("文本文件"), &["txt"])
                        .save_file()
                    {
                        if let Err(error) = std::fs::write(path, dialog.report_text()) {
                            log::warn!("导出软件列表失败: {error}");
                        }
                    }
                    dialog.show_modeless();
                }
            }
        }
        for index in remove.into_iter().rev() {
            self.tool_dialogs.remove(index);
        }
        for (kind, request) in read_only_jobs {
            self.start_read_only_tool(kind, request);
        }
        let mut remove_mutating = Vec::new();
        let mut confirmed_jobs = Vec::new();
        let mut cancel_bitlocker_gate = false;
        for (index, dialog) in self.mutating_tool_dialogs.iter_mut().enumerate() {
            let is_bitlocker_gate = self.pending_bitlocker_gate.is_some()
                && dialog.kind() == MutatingToolKind::ManageBitLocker;
            let Some(intent) = dialog.take_intent() else {
                continue;
            };
            match intent {
                MutatingDialogIntent::Close => {
                    remove_mutating.push(index);
                    cancel_bitlocker_gate |= is_bitlocker_gate;
                }
                MutatingDialogIntent::BrowsePath => {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        let mut state = dialog.state().clone();
                        state.path = path.to_string_lossy().into_owned();
                        dialog.set_state(state);
                    }
                    dialog.show_modeless();
                }
                MutatingDialogIntent::RequestConfirmation { summary, .. } => {
                    let spec = DialogSpec {
                        window_title: crate::tr!("确认执行此操作"),
                        title: crate::tr!("确认执行此操作"),
                        description: summary,
                        width: 620,
                        height: 300,
                        buttons: DialogButtons {
                            primary: crate::tr!("确认执行"),
                            secondary: None,
                            cancel: Some(crate::tr!("返回检查")),
                        },
                    };
                    match DialogShell::create(hwnd, spec) {
                        Ok(mut confirmation) => {
                            if confirmation.show_modal() == DialogResult::Primary {
                                if let Some(MutatingDialogIntent::Execute(execution)) =
                                    dialog.confirm(true)
                                {
                                    confirmed_jobs.push((
                                        dialog.kind(),
                                        execution,
                                        is_bitlocker_gate,
                                    ));
                                }
                            } else {
                                dialog.show_modeless();
                            }
                        }
                        Err(error) => {
                            log::error!("创建二次确认对话框失败: {error}");
                            dialog.show_modeless();
                        }
                    }
                }
                MutatingDialogIntent::Execute(execution) => {
                    confirmed_jobs.push((dialog.kind(), execution, is_bitlocker_gate));
                }
            }
        }
        for index in remove_mutating.into_iter().rev() {
            self.mutating_tool_dialogs.remove(index);
        }
        if cancel_bitlocker_gate {
            self.pending_bitlocker_gate = None;
            let _ = EnableWindow(hwnd, true);
        }
        for (kind, execution, is_bitlocker_gate) in confirmed_jobs {
            if is_bitlocker_gate {
                self.start_bitlocker_gate_unlock(&execution);
            } else {
                self.start_confirmed_tool(kind, &execution);
            }
        }
    }

    unsafe fn poll_expansion_dialog(&mut self, hwnd: HWND) {
        if let Some(receiver) = &self.expand_c_analysis {
            match receiver.try_recv() {
                Ok(Ok(analysis)) => {
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.apply_analysis(analysis.into());
                    }
                    self.expand_c_analysis = None;
                }
                Ok(Err(error)) => {
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.set_error(error.to_string());
                    }
                    self.expand_c_analysis = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.set_error(crate::tr!("C 盘扩容分析任务异常结束"));
                    }
                    self.expand_c_analysis = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let expand_messages: Vec<_> = self
            .expand_c_execution
            .as_ref()
            .map(|receiver| receiver.try_iter().collect())
            .unwrap_or_default();
        let mut failure_reason = None;
        for message in expand_messages {
            match message {
                ExpandCWorkerMessage::Progress(status) => {
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.set_executing(true, status.clone());
                    }
                    if self.expand_from_quick_partition {
                        if let Some(dialog) = &mut self.quick_partition_dialog {
                            dialog.set_operation_status(status);
                        }
                    }
                }
                ExpandCWorkerMessage::ReadyToReboot => {
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.set_executing(false, crate::tr!("准备完成，即将重启进入 WinPE..."));
                    }
                    if self.expand_from_quick_partition {
                        if let Some(dialog) = &mut self.quick_partition_dialog {
                            dialog.finish_pending_apply();
                            dialog.set_operation_status(crate::tr!(
                                "准备完成，即将重启进入 WinPE..."
                            ));
                        }
                    }
                    self.expand_c_execution = None;
                    self.expand_from_quick_partition = false;
                    self.finish_expand_write_task();
                    crate::core::pe::PeManager::reboot();
                }
                ExpandCWorkerMessage::Failed(error) => {
                    log::error!(
                        "event=task.failed phase=expand code=handoff cause={}",
                        lr_core::operation::redact_log_text(&error)
                    );
                    failure_reason = Some(error.clone());
                    if let Some(dialog) = &mut self.expand_c_dialog {
                        dialog.set_error(error.clone());
                    }
                    if self.expand_from_quick_partition {
                        if let Some(dialog) = &mut self.quick_partition_dialog {
                            dialog.set_operation_error(error);
                        }
                    }
                    self.expand_c_execution = None;
                    self.expand_from_quick_partition = false;
                    self.finish_expand_write_task();
                    break;
                }
            }
        }
        if let Some(reason) = failure_reason {
            self.show_terminal_error_log_prompt(hwnd, reason);
        }
        let expand_intent = self
            .expand_c_dialog
            .as_mut()
            .and_then(|dialog| dialog.take_intent());
        match expand_intent {
            Some(ExpandCDialogIntent::Analyze) => self.start_expand_c_analysis(hwnd),
            Some(ExpandCDialogIntent::Close) => {
                self.expand_c_dialog = None;
                self.expand_c_analysis = None;
            }
            Some(ExpandCDialogIntent::RequestConfirmation(request)) => {
                let moving = if request.requires_partition_move {
                    let donor = request
                        .donor_drive_letter
                        .map_or_else(|| crate::tr!("后方分区"), |letter| format!("{}:", letter));
                    crate::tr!(
                        "此目标需要把 {} 整体往后挪（必要时先收缩 {}），会复制这些分区的全部数据，分区越大耗时越长，进行中切勿断电或强制关机。",
                        request.move_description,
                        donor
                    )
                } else {
                    crate::tr!("此目标只使用相邻未分配空间。")
                };
                let spec = DialogSpec {
                    window_title: crate::tr!("确认无损扩大 C 盘"),
                    title: crate::tr!("确认无损扩大 C 盘"),
                    description: crate::tr!(
                        "目标大小：{} GB。{} 操作将在 WinPE 中执行，请确保重要数据已有备份。",
                        format_args!("{:.1}", request.target_size_mb as f64 / 1024.0),
                        moving
                    ),
                    width: 640,
                    height: if request.requires_partition_move {
                        380
                    } else {
                        320
                    },
                    buttons: DialogButtons {
                        primary: crate::tr!("确认扩容"),
                        secondary: None,
                        cancel: Some(crate::tr!("返回检查")),
                    },
                };
                match DialogShell::create(hwnd, spec) {
                    Ok(mut confirmation) => {
                        if confirmation.show_modal() == DialogResult::Primary {
                            self.start_expand_c_execution(hwnd, *request);
                        } else if let Some(dialog) = &mut self.expand_c_dialog {
                            dialog.show_modeless();
                        }
                    }
                    Err(error) => {
                        if let Some(dialog) = &mut self.expand_c_dialog {
                            dialog.set_error(error.to_string());
                            dialog.show_modeless();
                        }
                    }
                }
            }
            None => {}
        }
        // Consume user commands before asynchronous results. Otherwise a late inventory result can
        // call show_modeless on a just-closed dialog and erase the close result before it is seen.
        self.poll_tool_worker_messages(hwnd);
    }
}
