use super::*;

impl NativeWindow {
    pub(super) unsafe fn poll_tool_worker_messages(&mut self, hwnd: HWND) {
        let messages: Vec<_> = self.tool_worker_messages.try_iter().collect();
        for message in messages {
            match message {
                ToolWorkerMessage::Progress(
                    kind,
                    request,
                    ToolExecutionEvent::Progress { percentage, detail },
                ) => {
                    if let Some(dialog) = self
                        .tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == kind)
                    {
                        match kind {
                            ToolDialogKind::VerifyImage => dialog.set_image_verification_state(
                                &crate::native_ui::tool_dialogs::ImageVerificationState {
                                    path: read_only_request_path(&request).to_owned(),
                                    verifying: true,
                                    percentage,
                                    result: detail,
                                    ..Default::default()
                                },
                            ),
                            ToolDialogKind::VerifyFileHash => dialog.set_file_hash_state(
                                &crate::native_ui::tool_dialogs::FileHashState {
                                    path: read_only_request_path(&request).to_owned(),
                                    expected: read_only_expected_hash(&request).to_owned(),
                                    verifying: true,
                                    percentage,
                                    result: detail,
                                    ..Default::default()
                                },
                            ),
                            _ => {}
                        }
                    }
                }
                ToolWorkerMessage::Completed(kind, request, result) => {
                    if kind == ToolDialogKind::VerifyImage {
                        self.image_verify_cancel = None;
                    }
                    let Some(dialog) = self
                        .tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == kind)
                    else {
                        continue;
                    };
                    apply_tool_result(dialog, &request, result);
                    dialog.show_modeless();
                }
                ToolWorkerMessage::MutatingCompleted { task, kind, result } => {
                    if !self.write_task_gate.finish(task) {
                        log::warn!("忽略非当前写任务的迟到完成消息: {task:?}");
                        continue;
                    }
                    self.tool_background_jobs = self.tool_background_jobs.saturating_sub(1);
                    if let Some(dialog) = self
                        .mutating_tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == kind)
                    {
                        let mut state = dialog.state().clone();
                        state.loading = false;
                        state.status =
                            result.unwrap_or_else(|error| crate::tr!("操作失败：{}", error));
                        dialog.set_state(state);
                        dialog.show_modeless();
                    } else {
                        match result {
                            Ok(message) => log::info!("工具操作完成: {message}"),
                            Err(error) => log::error!("工具操作失败: {error}"),
                        }
                    }
                }
                ToolWorkerMessage::ExternalCompleted(action, result) => {
                    self.tool_background_jobs = self.tool_background_jobs.saturating_sub(1);
                    match result {
                        Ok(message) => {
                            log::info!("外部工具启动成功: action={action:?}, result={message}")
                        }
                        Err(error) => {
                            log::error!("外部工具启动失败: action={action:?}, error={error}")
                        }
                    }
                }
                ToolWorkerMessage::PeMaintenanceCompleted { task, result } => {
                    if !self.write_task_gate.finish(task) {
                        log::warn!("忽略非当前 PE 维护任务的迟到完成消息: {task:?}");
                        continue;
                    }
                    self.tool_background_jobs = self.tool_background_jobs.saturating_sub(1);
                    match result {
                        Ok(()) => {
                            if let Some(dialog) = &mut self.pe_maintenance_dialog {
                                dialog.set_stage(
                                    crate::core::pe::PeMaintenanceProgress::RestartScheduled,
                                );
                            }
                            log::info!("PE 维护启动事务已提交，等待系统重启");
                        }
                        Err(error) => {
                            log::error!("进入 PE 维护环境失败: {error}");
                            if let Some(dialog) = &mut self.pe_maintenance_dialog {
                                dialog.set_error(&error);
                            }
                        }
                    }
                }
                ToolWorkerMessage::PeMaintenanceProgress { task, stage } => {
                    if self.write_task_gate.active() != Some(task) {
                        log::warn!("忽略非当前 PE 维护任务的迟到进度消息: {task:?}");
                        continue;
                    }
                    if let Some(dialog) = &mut self.pe_maintenance_dialog {
                        dialog.set_stage(stage);
                    }
                }
                ToolWorkerMessage::BitLockerGateCompleted { drive, result } => {
                    self.handle_bitlocker_gate_completed(hwnd, drive, result);
                }
                ToolWorkerMessage::DynamicInventoryCompleted {
                    kind,
                    target,
                    generation,
                    result,
                } => {
                    if let Some(dialog) = self
                        .mutating_tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == kind)
                    {
                        dialog.apply_dynamic_inventory(&target, generation, result);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::FirstChoiceInventoryCompleted { kind, result } => {
                    let target = if let Some(dialog) = self
                        .mutating_tool_dialogs
                        .iter_mut()
                        .find(|dialog| dialog.kind() == kind)
                    {
                        dialog
                            .apply_first_choice_inventory(result, &crate::tr!("未找到可用目标。"));
                        let target = dialog.begin_dynamic_inventory_load();
                        dialog.show_modeless();
                        target
                    } else {
                        None
                    };
                    if let Some((target, generation)) = target {
                        self.start_dynamic_tool_inventory(kind, target, generation);
                    }
                }
                ToolWorkerMessage::BatchFormatInventoryCompleted { generation, result } => {
                    if !dialog_response_matches(
                        self.batch_format_generation,
                        None,
                        generation,
                        None,
                    ) {
                        continue;
                    }
                    if let Some(dialog) = &mut self.batch_format_dialog {
                        dialog.set_inventory(result);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::StorageDriverTargetsCompleted { generation, result } => {
                    if !dialog_response_matches(
                        self.storage_driver_generation,
                        None,
                        generation,
                        None,
                    ) {
                        continue;
                    }
                    if let Some(dialog) = &mut self.storage_driver_dialog {
                        dialog.set_targets(result);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::StorageDriverPrepared {
                    generation,
                    target,
                    result,
                } => {
                    let current_target = self
                        .storage_driver_dialog
                        .as_ref()
                        .and_then(|dialog| dialog.state().selected_target());
                    if !dialog_response_matches(
                        self.storage_driver_generation,
                        current_target,
                        generation,
                        Some(&target),
                    ) {
                        continue;
                    }
                    match result {
                        Ok(execution) => {
                            if self.start_confirmed_tool(
                                MutatingToolKind::ImportStorageDriver,
                                &execution,
                            ) {
                                self.storage_driver_generation =
                                    self.storage_driver_generation.wrapping_add(1);
                                self.storage_driver_dialog = None;
                            } else if let Some(dialog) = &mut self.storage_driver_dialog {
                                dialog.set_targets(Err(crate::tr!(
                                    "另一个写入任务正在执行，请等待其完成后再试。"
                                )));
                                dialog.show_modeless();
                            }
                        }
                        Err(error) => {
                            if let Some(dialog) = &mut self.storage_driver_dialog {
                                dialog.set_targets(Err(error));
                                dialog.show_modeless();
                            }
                        }
                    }
                }
                ToolWorkerMessage::PasswordResetTargetsCompleted { generation, result } => {
                    if generation != self.password_reset_generation {
                        continue;
                    }
                    let next = if let Some(dialog) = &mut self.password_reset_dialog {
                        match result {
                            Ok(targets) => dialog.apply_targets(targets),
                            Err(error) => {
                                dialog.set_operation_result(crate::tr!(
                                    "读取 Windows 系统列表失败：{}",
                                    error
                                ));
                                None
                            }
                        }
                    } else {
                        None
                    };
                    if let Some(PasswordResetDialogIntent::LoadAccounts(target)) = next {
                        self.start_password_reset_accounts(generation, target);
                    }
                    if let Some(dialog) = &mut self.password_reset_dialog {
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::PasswordResetAccountsCompleted {
                    generation,
                    target,
                    result,
                } => {
                    if generation == self.password_reset_generation {
                        if let Some(dialog) = &mut self.password_reset_dialog {
                            dialog.apply_accounts(&target, result);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::PasswordResetCompleted {
                    generation,
                    request,
                    result,
                } => {
                    if generation == self.password_reset_generation {
                        if let Some(dialog) = &mut self.password_reset_dialog {
                            let message = match result {
                                Ok(_) => crate::tr!(
                                    "账户“{}”的密码已清空，账户已启用。",
                                    request.account
                                ),
                                Err(error) => crate::tr!("密码重置失败：{}", error),
                            };
                            dialog.set_operation_result(message);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::DriverTransferInventoryCompleted(result) => {
                    if let Some(dialog) = &mut self.driver_transfer_dialog {
                        let mut state = dialog.state().clone();
                        state.inventory_loading = false;
                        state.selected_windows = None;
                        match result {
                            Ok(targets) => {
                                state.windows_targets = targets;
                                state.selected_windows = state
                                    .windows_targets
                                    .first()
                                    .map(|target| target.value.clone());
                                state.status = if state.windows_targets.is_empty() {
                                    crate::tr!("未检测到包含 Windows 的分区")
                                } else {
                                    String::new()
                                };
                            }
                            Err(error) => {
                                state.windows_targets.clear();
                                state.status = crate::tr!("读取 Windows 系统列表失败：{}", error);
                            }
                        }
                        dialog.set_state(state);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::BootRepairTargetsCompleted { generation, result } => {
                    if generation == self.boot_repair_generation {
                        if let Some(dialog) = &mut self.boot_repair_dialog {
                            match result {
                                Ok(targets) => dialog.apply_targets(targets),
                                Err(error) => dialog
                                    .set_status(crate::tr!("读取 Windows 系统列表失败：{}", error)),
                            }
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::BootRepairCompleted { generation, result } => {
                    if generation == self.boot_repair_generation {
                        if let Some(dialog) = &mut self.boot_repair_dialog {
                            dialog.set_status(match result {
                                Ok(message) => message,
                                Err(error) => crate::tr!("引导修复失败：{}", error),
                            });
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::AppxTargetsCompleted { generation, result } => {
                    if generation == self.appx_generation {
                        let load = if let Some(dialog) = &mut self.appx_dialog {
                            let load = dialog.set_targets(result);
                            dialog.show_modeless();
                            load
                        } else {
                            None
                        };
                        if let Some(
                            crate::core::native_appx_selection::NativeAppxDialogIntent::LoadPackages {
                                inventory_target,
                            },
                        ) = load
                        {
                            self.start_appx_packages(inventory_target);
                        }
                    }
                }
                ToolWorkerMessage::AppxPackagesCompleted {
                    generation,
                    target,
                    result,
                } => {
                    if generation == self.appx_generation {
                        if let Some(dialog) = &mut self.appx_dialog {
                            let _ = dialog.set_packages(&target, result);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::NvidiaTargetsCompleted { generation, result } => {
                    if generation == self.nvidia_generation {
                        if let Some(dialog) = &mut self.nvidia_dialog {
                            match result {
                                Ok(targets) => dialog.apply_targets(targets),
                                Err(error) => dialog.set_operation_result(crate::tr!(
                                    "读取 Windows 系统列表失败：{}",
                                    error
                                )),
                            }
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::NvidiaHardwareCompleted { generation, result } => {
                    if generation == self.nvidia_generation {
                        if let Some(dialog) = &mut self.nvidia_dialog {
                            dialog.apply_hardware_report(result);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::NvidiaRemovalCompleted { generation, result } => {
                    if generation == self.nvidia_generation {
                        if let Some(dialog) = &mut self.nvidia_dialog {
                            dialog.set_operation_result(match result {
                                Ok(message) => message,
                                Err(error) => crate::tr!("NVIDIA 驱动卸载失败：{}", error),
                            });
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::PartitionCopyInventoryCompleted { generation, result } => {
                    if generation == self.partition_copy_generation {
                        if let Some(dialog) = &mut self.partition_copy_dialog {
                            dialog.set_inventory(result);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::PartitionCopyResumeChecked { generation, result } => {
                    if generation == self.partition_copy_generation {
                        if let Some(dialog) = &mut self.partition_copy_dialog {
                            dialog.set_resume_state(match result {
                                Ok(true) => PartitionCopyResumeState::Resumable,
                                Ok(false) => PartitionCopyResumeState::NewCopy,
                                Err(error) => PartitionCopyResumeState::Unavailable(error),
                            });
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::PartitionCopyProgress {
                    generation,
                    progress,
                } => {
                    if generation == self.partition_copy_generation {
                        if let Some(dialog) = &mut self.partition_copy_dialog {
                            dialog.apply_progress(progress);
                        }
                    }
                }
                ToolWorkerMessage::PartitionCopyCompleted { generation, result } => {
                    if generation == self.partition_copy_generation {
                        if let Some(dialog) = &mut self.partition_copy_dialog {
                            let progress = match result {
                                Ok(result) => {
                                    crate::core::native_partition_copy::PartitionCopyProgress {
                                        current_file: result.message,
                                        copied_count: result.copied_count,
                                        total_count: result.total_count,
                                        skipped_count: result.skipped_count,
                                        failed_count: result.failed_count,
                                        failed_files: result.failed_files,
                                        completed: true,
                                        error: None,
                                    }
                                }
                                Err(error) => {
                                    crate::core::native_partition_copy::PartitionCopyProgress {
                                        current_file: String::new(),
                                        completed: true,
                                        error: Some(error),
                                        ..Default::default()
                                    }
                                }
                            };
                            dialog.apply_progress(progress);
                            dialog.set_copying(false);
                            dialog.show_modeless();
                        }
                    }
                }
                ToolWorkerMessage::QuickPartitionInventoryCompleted { generation, result } => {
                    if !dialog_response_matches(
                        self.quick_partition_generation,
                        None,
                        generation,
                        None,
                    ) {
                        continue;
                    }
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.set_inventory(result);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::QuickPartitionPendingCompleted {
                    generation,
                    target_disk,
                    task,
                    result,
                } => {
                    if !self.write_task_gate.finish(task) {
                        log::warn!("忽略非当前快速分区写任务的迟到完成消息: {task:?}");
                        continue;
                    }
                    let current_target = self
                        .quick_partition_dialog
                        .as_ref()
                        .and_then(|dialog| dialog.state().selected_disk_number);
                    if self.quick_partition_generation != generation
                        || current_target != Some(target_disk)
                    {
                        continue;
                    }
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        match result {
                            Ok(message) => dialog.set_operation_status(message),
                            Err(error) => {
                                dialog.set_operation_error(crate::tr!("分区操作失败：{}", error))
                            }
                        }
                    }
                    self.start_quick_partition_inventory(generation);
                }
                ToolWorkerMessage::QuickPartitionCompoundOfflinePrepared {
                    generation,
                    target_disk,
                    task,
                    result,
                } => match result {
                    Ok(request) => {
                        if self.write_task_gate.active() != Some(task) {
                            log::warn!("忽略非当前连续分区写任务的迟到完成消息: {task:?}");
                            continue;
                        }
                        let response_matches = self.quick_partition_generation == generation
                            && self
                                .quick_partition_dialog
                                .as_ref()
                                .and_then(|dialog| dialog.state().selected_disk_number)
                                == Some(target_disk);
                        if response_matches {
                            if let Some(dialog) = &mut self.quick_partition_dialog {
                                dialog.set_operation_status(crate::tr!("正在准备扩容环境..."));
                            }
                        }
                        self.start_expand_c_execution(hwnd, request);
                    }
                    Err(error) => {
                        if !self.write_task_gate.finish(task) {
                            log::warn!("忽略非当前连续分区写任务的迟到失败消息: {task:?}");
                            continue;
                        }
                        let response_matches = self.quick_partition_generation == generation
                            && self
                                .quick_partition_dialog
                                .as_ref()
                                .and_then(|dialog| dialog.state().selected_disk_number)
                                == Some(target_disk);
                        if response_matches {
                            if let Some(dialog) = &mut self.quick_partition_dialog {
                                dialog.set_operation_error(crate::tr!(
                                    "连续分区调整失败：{}。请刷新磁盘布局后再继续。",
                                    error
                                ));
                                dialog.show_modeless();
                            }
                        }
                    }
                },
                ToolWorkerMessage::BitLockerManageInventoryCompleted { generation, result } => {
                    if !dialog_response_matches(
                        self.bitlocker_manage_generation,
                        None,
                        generation,
                        None,
                    ) {
                        continue;
                    }
                    if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                        dialog.set_inventory(result);
                        dialog.show_modeless();
                    }
                }
                ToolWorkerMessage::BitLockerManageOperationCompleted {
                    generation,
                    volume,
                    recovery_key,
                    task,
                    result,
                } => {
                    if let Some(task) = task {
                        if !self.write_task_gate.finish(task) {
                            log::warn!("忽略非当前 BitLocker 写任务的迟到完成消息: {task:?}");
                            continue;
                        }
                    }
                    let current_volume = self
                        .bitlocker_manage_dialog
                        .as_ref()
                        .and_then(|dialog| dialog.state().selected_volume.as_deref());
                    if !dialog_response_matches(
                        self.bitlocker_manage_generation,
                        current_volume,
                        generation,
                        Some(&volume),
                    ) {
                        continue;
                    }
                    if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                        if recovery_key {
                            dialog.set_recovery_key(result);
                        } else {
                            dialog.set_operation_result(
                                result.unwrap_or_else(|error| crate::tr!("操作失败：{}", error)),
                            );
                        }
                        dialog.show_modeless();
                    }
                    if !recovery_key {
                        self.bitlocker_manage_generation =
                            self.bitlocker_manage_generation.wrapping_add(1);
                        self.start_bitlocker_manage_inventory(self.bitlocker_manage_generation);
                    }
                }
                ToolWorkerMessage::HardwareInspectorCompleted { generation, result } => {
                    if generation == self.hardware_inspector_generation {
                        if let Some(dialog) = &mut self.hardware_inspector_dialog {
                            dialog.apply_snapshot(*result);
                            dialog.show_modeless();
                        }
                    }
                }
            }
        }
    }
}
