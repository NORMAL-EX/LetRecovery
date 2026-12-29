use super::*;

impl NativeWindow {
    pub(super) unsafe fn start_expand_c_analysis(&mut self, hwnd: HWND) {
        if let Some(dialog) = &mut self.expand_c_dialog {
            dialog.set_loading();
        }
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(crate::core::native_expand_c_controller::analyze_expand_c());
        });
        self.expand_c_analysis = Some(receiver);
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
    }

    pub(super) unsafe fn start_hardware_inspector(&mut self, hwnd: HWND) {
        self.hardware_inspector_generation = self.hardware_inspector_generation.wrapping_add(1);
        let generation = self.hardware_inspector_generation;
        if let Some(dialog) = &mut self.hardware_inspector_dialog {
            dialog.set_loading();
        }
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result =
                Box::new(crate::core::hardware_inspector::HardwareInspectorSnapshot::collect());
            let _ =
                sender.send(ToolWorkerMessage::HardwareInspectorCompleted { generation, result });
        });
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
    }

    pub(super) fn start_quick_partition_inventory(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            #[cfg(feature = "non-elevated-tests")]
            let result = if std::env::var_os("LETRECOVERY_UI_QUICK_PARTITION_FIXTURE").is_some() {
                Ok(quick_partition_visual_fixture())
            } else {
                Err(crate::tr!("开发测试构建已禁用物理磁盘读取。"))
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result = Ok(crate::core::quick_partition::get_physical_disks());
            let _ = sender
                .send(ToolWorkerMessage::QuickPartitionInventoryCompleted { generation, result });
        });
    }

    pub(super) fn start_quick_partition_pending(
        &mut self,
        operations: Vec<crate::core::native_quick_partition_dialog::PendingPartitionOperation>,
    ) {
        let Some(target_disk) = pending_partition_target_disk(&operations) else {
            if let Some(dialog) = &mut self.quick_partition_dialog {
                unsafe {
                    dialog.set_operation_error(crate::tr!(
                        "分区操作目标为空或跨越多个物理磁盘，已拒绝执行。"
                    ));
                    dialog.show_modeless();
                }
            }
            return;
        };
        let Some(task) = self
            .write_task_gate
            .try_begin(WriteTaskKind::QuickPartitionPending)
        else {
            if let Some(dialog) = &mut self.quick_partition_dialog {
                unsafe {
                    dialog.set_operation_error(crate::tr!(
                        "另一个写入任务正在执行，请等待其完成后再试。"
                    ));
                    dialog.show_modeless();
                }
            }
            return;
        };
        if let Some(dialog) = &mut self.quick_partition_dialog {
            unsafe { dialog.finish_pending_apply() };
        }
        let generation = self.quick_partition_generation;
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result =
                crate::core::native_quick_partition_dialog::execute_pending_partition_operations(
                    &operations,
                )
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::QuickPartitionPendingCompleted {
                generation,
                target_disk,
                task,
                result,
            });
        });
    }

    pub(super) fn start_quick_partition_compound_offline(
        &mut self,
        _operations: Vec<crate::core::native_quick_partition_dialog::PendingPartitionOperation>,
    ) {
        if let Some(dialog) = &mut self.quick_partition_dialog {
            unsafe {
                dialog.set_operation_error(crate::tr!(
                    "当前版本只支持使用目标卷后方已有连续未分配空间的纯扩展；需要收缩、转移或移动分区的方案尚未开放。"
                ));
                dialog.show_modeless();
            }
        }
    }

    pub(super) fn start_bitlocker_manage_inventory(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_bitlocker_manage::read_inventory()
                .map_err(|error| error.to_string());
            let _ = sender
                .send(ToolWorkerMessage::BitLockerManageInventoryCompleted { generation, result });
        });
    }

    pub(super) fn start_bitlocker_manage_operation(
        &mut self,
        intent: crate::core::native_bitlocker_manage::BitLockerManageIntent,
    ) {
        let recovery_key = matches!(
            intent,
            crate::core::native_bitlocker_manage::BitLockerManageIntent::ReadRecoveryKey { .. }
        );
        let task = if recovery_key {
            None
        } else {
            let Some(task) = self
                .write_task_gate
                .try_begin(WriteTaskKind::BitLockerManage)
            else {
                if let Some(dialog) = &mut self.bitlocker_manage_dialog {
                    unsafe {
                        dialog.set_operation_result(crate::tr!(
                            "另一个写入任务正在执行，请等待其完成后再试。"
                        ));
                        dialog.show_modeless();
                    }
                }
                return;
            };
            Some(task)
        };
        let generation = self.bitlocker_manage_generation;
        let volume = bitlocker_intent_volume(&intent).to_owned();
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_bitlocker_manage::execute_intent(intent);
            let _ = sender.send(ToolWorkerMessage::BitLockerManageOperationCompleted {
                generation,
                volume,
                recovery_key,
                task,
                result,
            });
        });
    }

    pub(super) fn start_batch_format_inventory(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_batch_format::inventory_current()
                .map(|volumes| {
                    volumes
                        .into_iter()
                        .map(|volume| {
                            BatchFormatVolume::new(
                                volume.drive,
                                volume.label,
                                volume.file_system,
                                volume.total_size_mb,
                                volume.free_size_mb,
                            )
                        })
                        .collect()
                })
                .map_err(|error| error.to_string());
            let _ = sender
                .send(ToolWorkerMessage::BatchFormatInventoryCompleted { generation, result });
        });
    }

    pub(super) fn start_storage_driver_inventory(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let result =
                crate::core::native_tool_inventory::load_windows_targets(&partitions, true)
                    .map(|entries| {
                        entries
                            .into_iter()
                            .skip(1)
                            .map(|entry| {
                                crate::core::native_storage_driver::StorageDriverTarget::new(
                                    entry.value,
                                    entry.label,
                                )
                            })
                            .collect()
                    })
                    .map_err(|error| error.to_string());
            let _ = sender
                .send(ToolWorkerMessage::StorageDriverTargetsCompleted { generation, result });
        });
    }

    pub(super) fn start_storage_driver_prepare(
        &self,
        generation: u64,
        request: crate::core::native_storage_driver::StorageDriverImportRequest,
    ) {
        let target = request.target.clone();
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            #[cfg(feature = "non-elevated-tests")]
            let _ = &request;
            #[cfg(feature = "non-elevated-tests")]
            let result = Err(
                crate::core::native_storage_driver::StorageDriverImportError::DevelopmentBuildDenied
                    .to_string(),
            );

            #[cfg(not(feature = "non-elevated-tests"))]
            let result = (|| {
                let partitions = crate::core::disk::DiskManager::get_partitions()
                    .map_err(|error| error.to_string())?;
                let fresh_targets =
                    crate::core::native_tool_inventory::load_windows_targets(&partitions, true)
                        .map_err(|error| error.to_string())?
                        .into_iter()
                        .skip(1)
                        .map(|entry| {
                            crate::core::native_storage_driver::StorageDriverTarget::new(
                                entry.value,
                                entry.label,
                            )
                        })
                        .collect::<Vec<_>>();
                let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
                let plan = crate::core::native_storage_driver::prepare_current(
                    &request,
                    &fresh_targets,
                    &system_drive,
                )
                .map_err(|error| error.to_string())?;
                let hardware_ids = lr_core::driver::list_present_hardware_ids()
                    .map_err(|error| error.to_string())?;
                let packages =
                    lr_core::storage_driver_match::select_builtin_storage_driver_packages(
                        hardware_ids.iter().map(String::as_str),
                    )
                    .map_err(|error| error.to_string())?;
                let [package] = packages.as_slice() else {
                    return Err(crate::tr!(
                        "未检测到唯一匹配的 Intel VMD 控制器，已拒绝导入随包存储驱动。"
                    ));
                };
                let directory = plan.driver_directory().join(package.directory_name());
                let verified =
                    lr_core::storage_driver_match::verify_builtin_storage_driver_package(
                        *package, &directory,
                    )
                    .map_err(|error| error.to_string())?;
                Ok(
                    crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ImportStorageDriver {
                        directory: verified.directory().to_string_lossy().into_owned(),
                        offline_root: plan.target().to_owned(),
                        recursive: false,
                    },
                )
            })();

            let _ = sender.send(ToolWorkerMessage::StorageDriverPrepared {
                generation,
                target,
                result,
            });
        });
    }

    pub(super) fn start_password_reset_targets(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        let include_current = !self
            .config
            .system_info
            .as_ref()
            .is_some_and(|info| info.is_pe_environment);
        std::thread::spawn(move || {
            let targets = if include_current {
                vec![PasswordResetTargetOption {
                    target: crate::core::native_password_reset::PasswordResetTarget::CurrentSystem,
                    label: crate::tr!("当前系统（在线）"),
                }]
            } else {
                Vec::new()
            };
            #[cfg(feature = "non-elevated-tests")]
            let result = {
                let _ = partitions;
                Ok(targets)
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result = {
                let mut targets = targets;
                crate::core::native_tool_inventory::load_windows_targets(
                    &partitions,
                    include_current,
                )
                    .map(|entries| {
                        targets.extend(entries.into_iter().skip(usize::from(include_current)).map(|entry| {
                            PasswordResetTargetOption {
                                target: crate::core::native_password_reset::PasswordResetTarget::OfflineWindows(
                                    entry.value,
                                ),
                                label: entry.label,
                            }
                        }));
                        targets
                    })
                    .map_err(|error| error.to_string())
            };
            let _ = sender
                .send(ToolWorkerMessage::PasswordResetTargetsCompleted { generation, result });
        });
    }

    pub(super) fn start_password_reset_accounts(
        &self,
        generation: u64,
        target: crate::core::native_password_reset::PasswordResetTarget,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_password_reset::load_password_reset_accounts(&target)
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::PasswordResetAccountsCompleted {
                generation,
                target,
                result,
            });
        });
    }

    pub(super) fn start_password_reset_execution(
        &self,
        generation: u64,
        request: crate::core::native_password_reset::PasswordResetRequest,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_password_reset::execute_password_reset(&request)
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::PasswordResetCompleted {
                generation,
                request,
                result,
            });
        });
    }

    pub(super) fn start_driver_transfer_inventory(&self) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let result =
                crate::core::native_tool_inventory::load_windows_targets(&partitions, false)
                    .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::DriverTransferInventoryCompleted(result));
        });
    }

    pub(super) fn start_boot_repair_inventory(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_tool_inventory::load_boot_repair_targets(&partitions)
                .map_err(|error| error.to_string());
            let _ =
                sender.send(ToolWorkerMessage::BootRepairTargetsCompleted { generation, result });
        });
    }

    pub(super) fn start_boot_repair_execution(
        &self,
        generation: u64,
        request: crate::core::native_boot_repair::BootRepairRequest,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            #[cfg(feature = "non-elevated-tests")]
            let result = {
                let _ = request;
                Err(crate::tr!("开发测试构建已禁用引导修复执行。"))
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result = (|| {
                let partitions = crate::core::disk::DiskManager::get_partitions()
                    .map_err(|error| error.to_string())?;
                let fresh_targets =
                    crate::core::native_tool_inventory::load_boot_repair_targets(&partitions)
                        .map_err(|error| error.to_string())?;
                let plan = match plan_execution(ToolExecutionRequest::NativeAction {
                    action: crate::core::native_tools_controller::NativeToolAction::RepairBoot,
                    confirmed: true,
                }) {
                    ToolExecutionPlan::Mutating(plan) => plan,
                    _ => return Err(crate::tr!("工具执行计划与对话框不匹配。")),
                };
                let backend_request = crate::core::native_boot_repair::build_backend_request(
                    plan,
                    &request,
                    &fresh_targets,
                )
                .map_err(|error| error.to_string())?;
                let result = NativeToolBackend::execute(&backend_request)
                    .map_err(|error| error.to_string())?;
                format_tool_backend_result(result)
            })();
            let _ = sender.send(ToolWorkerMessage::BootRepairCompleted { generation, result });
        });
    }

    pub(super) fn start_appx_targets(&self, generation: u64, include_current: bool) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            #[cfg(feature = "non-elevated-tests")]
            let result = {
                let _ = partitions;
                Ok(if include_current {
                    vec![crate::core::native_tool_inventory::InventoryEntry {
                        value: "当前系统".to_owned(),
                        label: crate::tr!("当前系统"),
                        disk_fingerprint: None,
                    }]
                } else {
                    Vec::new()
                })
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result = crate::core::native_tool_inventory::load_windows_targets(
                &partitions,
                include_current,
            )
            .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::AppxTargetsCompleted { generation, result });
        });
    }

    pub(super) fn start_appx_packages(&mut self, target: String) {
        self.appx_generation = self.appx_generation.wrapping_add(1);
        let generation = self.appx_generation;
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_tool_inventory::load_dynamic(
                crate::core::native_tool_inventory::DynamicInventoryKind::RemoveAppxPackages,
                &target,
            )
            .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::AppxPackagesCompleted {
                generation,
                target,
                result,
            });
        });
    }

    pub(super) fn start_nvidia_targets(&self, generation: u64, include_current: bool) {
        let sender = self.tool_worker_sender.clone();
        let partitions = self.partitions.clone();
        std::thread::spawn(move || {
            let targets = if include_current {
                vec![NvidiaRemovalTargetOption {
                    target: crate::core::native_nvidia_removal::NvidiaRemovalTarget::CurrentSystem,
                    label: crate::tr!("当前系统（在线）"),
                }]
            } else {
                Vec::new()
            };
            #[cfg(feature = "non-elevated-tests")]
            let result = {
                let _ = partitions;
                Ok(targets)
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result = {
                let mut targets = targets;
                crate::core::native_tool_inventory::load_windows_targets(
                    &partitions,
                    include_current,
                )
                    .map(|entries| {
                        targets.extend(entries.into_iter().skip(usize::from(include_current)).map(|entry| {
                            NvidiaRemovalTargetOption {
                                target: crate::core::native_nvidia_removal::NvidiaRemovalTarget::OfflineWindows(
                                    entry.value,
                                ),
                                label: entry.label,
                            }
                        }));
                        targets
                    })
                    .map_err(|error| error.to_string())
            };
            let _ = sender.send(ToolWorkerMessage::NvidiaTargetsCompleted { generation, result });
        });
    }

    pub(super) fn start_nvidia_hardware(&self, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_nvidia_removal::load_hardware_report()
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::NvidiaHardwareCompleted { generation, result });
        });
    }

    pub(super) fn start_nvidia_removal(
        &self,
        generation: u64,
        request: crate::core::native_nvidia_removal::NvidiaRemovalRequest,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = (|| {
                #[cfg(not(feature = "non-elevated-tests"))]
                if let crate::core::native_nvidia_removal::NvidiaRemovalTarget::OfflineWindows(
                    root,
                ) = &request.target
                {
                    let partitions = crate::core::disk::DiskManager::get_partitions()
                        .map_err(|error| error.to_string())?;
                    let targets = crate::core::native_tool_inventory::load_windows_targets(
                        &partitions,
                        false,
                    )
                    .map_err(|error| error.to_string())?;
                    if !targets
                        .iter()
                        .any(|entry| entry.value.eq_ignore_ascii_case(root))
                    {
                        return Err(crate::tr!("所选系统分区已不可用，请重新选择"));
                    }
                }
                let plan = match plan_execution(ToolExecutionRequest::NativeAction {
                    action:
                        crate::core::native_tools_controller::NativeToolAction::NvidiaDriverRemoval,
                    confirmed: true,
                }) {
                    ToolExecutionPlan::Mutating(plan) => plan,
                    _ => return Err(crate::tr!("工具执行计划与对话框不匹配。")),
                };
                let backend_request =
                    crate::core::native_nvidia_removal::build_backend_request(&request, plan)
                        .map_err(|error| error.to_string())?;
                let result = NativeToolBackend::execute(&backend_request)
                    .map_err(|error| error.to_string())?;
                format_tool_backend_result(result)
            })();
            let _ = sender.send(ToolWorkerMessage::NvidiaRemovalCompleted { generation, result });
        });
    }

    pub(super) fn start_partition_copy_inventory(&self, hwnd: HWND, generation: u64) {
        let sender = self.tool_worker_sender.clone();
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = crate::core::native_partition_copy::read_inventory()
                .map(|items| {
                    items
                        .into_iter()
                        .map(PartitionCopyInventoryRow::from)
                        .collect()
                })
                .map_err(|error| error.to_string());
            if sender
                .send(ToolWorkerMessage::PartitionCopyInventoryCompleted { generation, result })
                .is_ok()
            {
                unsafe {
                    let _ = PostMessageW(
                        HWND(window as *mut _),
                        WM_TOOL_WORKER_READY,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        });
    }

    pub(super) fn start_partition_copy_resume_check(
        &self,
        generation: u64,
        request: crate::core::native_partition_copy::PartitionCopyRequest,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = crate::core::native_partition_copy::validate_current(&request)
                .map(|plan| plan.resume())
                .map_err(|error| error.to_string());
            let _ =
                sender.send(ToolWorkerMessage::PartitionCopyResumeChecked { generation, result });
        });
    }

    pub(super) fn start_partition_copy_execution(
        &self,
        generation: u64,
        request: crate::core::native_partition_copy::PartitionCopyRequest,
    ) {
        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = (|| {
                match plan_execution(ToolExecutionRequest::NativeAction {
                    action: crate::core::native_tools_controller::NativeToolAction::PartitionCopy,
                    confirmed: true,
                }) {
                    ToolExecutionPlan::Mutating(_) => {}
                    _ => return Err(crate::tr!("工具执行计划与对话框不匹配。")),
                }
                let plan = crate::core::native_partition_copy::validate_current(&request)
                    .map_err(|error| error.to_string())?;
                crate::core::native_partition_copy::execute_with_progress(&plan, |progress| {
                    let _ = sender.send(ToolWorkerMessage::PartitionCopyProgress {
                        generation,
                        progress: progress.clone(),
                    });
                })
                .map_err(|error| error.to_string())
            })();
            let _ = sender.send(ToolWorkerMessage::PartitionCopyCompleted { generation, result });
        });
    }
}
