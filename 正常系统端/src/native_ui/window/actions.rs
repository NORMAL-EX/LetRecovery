use super::*;

pub(super) fn read_only_request_path(request: &ReadOnlyToolRequest) -> &str {
    match request {
        ReadOnlyToolRequest::Sha256 { path, .. }
        | ReadOnlyToolRequest::GhoPassword { path }
        | ReadOnlyToolRequest::VerifyImage { path } => path,
        ReadOnlyToolRequest::InstalledSoftware | ReadOnlyToolRequest::NetworkInformation => "",
    }
}

pub(super) fn read_only_expected_hash(request: &ReadOnlyToolRequest) -> &str {
    match request {
        ReadOnlyToolRequest::Sha256 { expected, .. } => expected,
        _ => "",
    }
}

pub(super) fn initial_mutating_tool_state(
    kind: MutatingToolKind,
    partitions: &[crate::core::disk::Partition],
    is_pe: bool,
) -> MutatingToolState {
    let volumes: Vec<String> = partitions
        .iter()
        .map(|partition| partition.letter.clone())
        .collect();
    let data_volumes: Vec<String> = partitions
        .iter()
        .filter(|partition| !partition.is_system_partition)
        .map(|partition| partition.letter.clone())
        .collect();
    let windows_volumes: Vec<String> = partitions
        .iter()
        .filter(|partition| partition.has_windows)
        .map(|partition| partition.letter.clone())
        .collect();
    let mut systems = windows_volumes.clone();
    if !is_pe {
        systems.insert(0, "当前系统".to_string());
    }
    systems.dedup();
    let mut disks = Vec::new();
    for disk in partitions
        .iter()
        .filter_map(|partition| partition.disk_number)
    {
        let disk = disk.to_string();
        if !disks.contains(&disk) {
            disks.push(disk);
        }
    }

    let mut state = MutatingToolState {
        status: crate::tr!("请从列表选择目标和选项后继续。"),
        ..Default::default()
    };
    match kind {
        MutatingToolKind::PartitionCopy => {
            state.first_choices = data_volumes.clone();
            state.second_choices = data_volumes;
        }
        MutatingToolKind::BatchFormat => {
            state.first_choices = vec!["NTFS".into(), "FAT32".into(), "exFAT".into()];
            state.value = "NTFS".into();
            state.available_items = data_volumes;
        }
        MutatingToolKind::ImportStorageDriver => {
            state.first_choices = windows_volumes;
        }
        MutatingToolKind::DriverBackupRestore => {
            state.first_choices = systems;
        }
        MutatingToolKind::RepairBoot => {
            state.first_choices = windows_volumes;
            state.second_choices = vec!["Auto".into(), "UEFI".into(), "Legacy".into()];
            state.value = "Auto".into();
        }
        MutatingToolKind::ManageBitLocker => {
            state.first_choices = volumes;
            state.second_choices = vec![
                crate::tr!("解锁"),
                crate::tr!("暂停保护"),
                crate::tr!("恢复保护"),
                crate::tr!("解密"),
            ];
            state.value = state.second_choices.first().cloned().unwrap_or_default();
        }
        MutatingToolKind::ResetPassword
        | MutatingToolKind::RemoveAppx
        | MutatingToolKind::NvidiaDriverRemoval => {
            state.first_choices = systems;
            state.status = crate::tr!("选择系统后加载可选项目。");
        }
        MutatingToolKind::QuickPartition => {
            state.first_choices = disks;
            state.second_choices = vec!["GPT".into(), "MBR".into()];
            state.quick_partition_style = crate::core::disk::PartitionStyle::GPT;
            state.value = "GPT".into();
        }
        MutatingToolKind::TimeSynchronization => {
            state.value = "ntp.aliyun.com".into();
        }
        MutatingToolKind::RunGhost
        | MutatingToolKind::ResetNetwork
        | MutatingToolKind::RunSpaceSniffer => {}
    }
    state
}

pub(super) fn confirmed_tool_backend_request(
    kind: MutatingToolKind,
    execution: &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent,
) -> Result<NativeToolBackendRequest, String> {
    use crate::core::native_tools_controller::NativeToolAction as Action;
    let action = match kind {
        MutatingToolKind::NvidiaDriverRemoval => Action::NvidiaDriverRemoval,
        MutatingToolKind::PartitionCopy => Action::PartitionCopy,
        MutatingToolKind::BatchFormat => Action::BatchFormat,
        MutatingToolKind::ImportStorageDriver => Action::ImportStorageDriver,
        MutatingToolKind::QuickPartition => Action::QuickPartition,
        MutatingToolKind::RemoveAppx => Action::RemoveAppx,
        MutatingToolKind::DriverBackupRestore => Action::DriverBackupRestore,
        MutatingToolKind::RepairBoot => Action::RepairBoot,
        MutatingToolKind::TimeSynchronization => Action::TimeSynchronization,
        MutatingToolKind::RunGhost => Action::RunGhost,
        MutatingToolKind::ResetNetwork => Action::ResetNetwork,
        MutatingToolKind::RunSpaceSniffer => Action::RunSpaceSniffer,
        MutatingToolKind::ManageBitLocker => Action::ManageBitLocker,
        MutatingToolKind::ResetPassword => Action::ResetPassword,
    };
    match crate::core::native_tool_executor::plan_execution(ToolExecutionRequest::NativeAction {
        action,
        confirmed: true,
    }) {
        ToolExecutionPlan::External(plan) => match (kind, execution) {
            (
                MutatingToolKind::RunGhost,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::LaunchGhost,
            )
            | (
                MutatingToolKind::RunSpaceSniffer,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::LaunchSpaceSniffer,
            ) => Ok(NativeToolBackendRequest::External(plan)),
            _ => Err(crate::tr!("工具执行计划与对话框不匹配。")),
        },
        ToolExecutionPlan::Mutating(plan) => match (kind, execution) {
            (
                MutatingToolKind::QuickPartition,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::QuickPartition {
                    request,
                },
            ) => Ok(NativeToolBackendRequest::QuickPartition {
                plan,
                request: request.clone(),
            }),
            (
                MutatingToolKind::NvidiaDriverRemoval,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::RemoveNvidiaDrivers {
                    offline_root,
                    ..
                },
            ) => Ok(NativeToolBackendRequest::RemoveNvidiaDrivers {
                plan,
                offline_target: offline_root.clone(),
            }),
            (
                MutatingToolKind::PartitionCopy,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::CopyPartition {
                    source,
                    target,
                },
            ) => Ok(NativeToolBackendRequest::PartitionCopy {
                plan,
                request: crate::core::native_partition_copy::PartitionCopyRequest {
                    source: source.clone(),
                    target: target.clone(),
                },
            }),
            (
                MutatingToolKind::BatchFormat,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::BatchFormat {
                    partitions,
                    file_system,
                    volume_label,
                },
            ) => Ok(NativeToolBackendRequest::BatchFormat {
                plan,
                request: crate::core::native_batch_format::BatchFormatRequest {
                    drives: partitions.clone(),
                    file_system: file_system.clone(),
                    volume_label: volume_label.clone(),
                },
            }),
            (
                MutatingToolKind::RemoveAppx,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::RemoveAppx {
                    packages,
                    offline_root,
                },
            ) => Ok(NativeToolBackendRequest::RemoveAppx {
                plan,
                request: crate::core::native_appx::RemoveAppxRequest {
                    target: if offline_root == "__CURRENT__" {
                        crate::core::native_appx::AppxTarget::CurrentSystem
                    } else {
                        crate::core::native_appx::AppxTarget::OfflineWindows(offline_root.clone())
                    },
                    packages: packages.clone(),
                },
            }),
            (
                MutatingToolKind::ImportStorageDriver,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ImportStorageDriver {
                    directory,
                    offline_root,
                    ..
                },
            ) => Ok(NativeToolBackendRequest::ImportStorageDriver {
                plan,
                target: offline_root.clone(),
                driver_directory: directory.clone(),
            }),
            (
                MutatingToolKind::DriverBackupRestore,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::TransferDrivers {
                    mode,
                    directory,
                    system_root,
                },
            ) => Ok(NativeToolBackendRequest::TransferDrivers {
                plan,
                mode: match mode {
                    crate::native_ui::tool_dialogs_mutating::DriverTransferMode::Backup => {
                        crate::core::native_tool_backend::DriverTransferMode::Backup
                    }
                    crate::native_ui::tool_dialogs_mutating::DriverTransferMode::Restore => {
                        crate::core::native_tool_backend::DriverTransferMode::Restore
                    }
                },
                system_partition: (!system_root.trim().is_empty()).then(|| system_root.clone()),
                directory: directory.clone(),
            }),
            (
                MutatingToolKind::RepairBoot,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::RepairBoot {
                    windows_partition,
                    boot_mode,
                },
            ) => Ok(NativeToolBackendRequest::RepairBoot {
                plan,
                target: windows_partition.clone(),
                boot_mode: match boot_mode {
                    crate::native_ui::tool_dialogs_mutating::BootRepairMode::Auto => {
                        crate::core::native_tool_backend::BootRepairMode::Auto
                    }
                    crate::native_ui::tool_dialogs_mutating::BootRepairMode::Uefi => {
                        crate::core::native_tool_backend::BootRepairMode::Uefi
                    }
                    crate::native_ui::tool_dialogs_mutating::BootRepairMode::Legacy => {
                        crate::core::native_tool_backend::BootRepairMode::Legacy
                    }
                },
            }),
            (
                MutatingToolKind::TimeSynchronization,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::SynchronizeTime {
                    ..
                },
            ) => Ok(NativeToolBackendRequest::SynchronizeTime(plan)),
            (
                MutatingToolKind::ResetNetwork,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ResetNetwork,
            ) => Ok(NativeToolBackendRequest::ResetNetwork(plan)),
            (
                MutatingToolKind::ManageBitLocker,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ManageBitLocker {
                    volume,
                    action,
                    credential,
                },
            ) => {
                let operation = match (action, credential) {
                    (
                        crate::native_ui::tool_dialogs_mutating::BitLockerAction::Unlock,
                        Some(crate::native_ui::tool_dialogs_mutating::BitLockerCredential::Password(value)),
                    ) => crate::core::native_tool_backend::BitLockerOperation::UnlockWithPassword(
                        value.clone(),
                    ),
                    (
                        crate::native_ui::tool_dialogs_mutating::BitLockerAction::Unlock,
                        Some(crate::native_ui::tool_dialogs_mutating::BitLockerCredential::RecoveryKey(value)),
                    ) => {
                        crate::core::native_tool_backend::BitLockerOperation::UnlockWithRecoveryKey(
                            value.clone(),
                        )
                    }
                    (crate::native_ui::tool_dialogs_mutating::BitLockerAction::SuspendProtection, None) => {
                        crate::core::native_tool_backend::BitLockerOperation::SuspendProtection
                    }
                    (crate::native_ui::tool_dialogs_mutating::BitLockerAction::ResumeProtection, None) => {
                        crate::core::native_tool_backend::BitLockerOperation::ResumeProtection
                    }
                    (crate::native_ui::tool_dialogs_mutating::BitLockerAction::Decrypt, None) => {
                        crate::core::native_tool_backend::BitLockerOperation::Decrypt
                    }
                    _ => return Err(crate::tr!("BitLocker 操作缺少有效凭据。")),
                };
                Ok(NativeToolBackendRequest::ManageBitLocker {
                    plan,
                    volume: volume.clone(),
                    operation,
                })
            }
            (
                MutatingToolKind::ResetPassword,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ResetPasswords {
                    target:
                        crate::native_ui::tool_dialogs_mutating::PasswordResetTarget::OfflineWindows(
                            target,
                        ),
                    accounts,
                    enable_accounts,
                },
            ) => Ok(NativeToolBackendRequest::ResetOfflinePassword {
                plan,
                target: target.clone(),
                accounts: accounts.clone(),
                enable_accounts: *enable_accounts,
            }),
            (
                MutatingToolKind::ResetPassword,
                crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ResetPasswords {
                    target:
                        crate::native_ui::tool_dialogs_mutating::PasswordResetTarget::CurrentSystem,
                    ..
                },
            ) => Err(crate::tr!(
                "当前系统密码重置后端尚未迁移，请选择离线 Windows。"
            )),
            _ => Err(crate::tr!("工具执行计划与对话框不匹配。")),
        },
        _ => Err(crate::tr!("工具执行计划未通过确认校验。")),
    }
}

pub(super) fn format_tool_backend_result(
    result: NativeToolBackendResult,
) -> Result<String, String> {
    let succeeded = tool_backend_result_succeeded(&result);
    let message = match result {
        NativeToolBackendResult::ExternalStarted => crate::tr!("外部工具已启动。"),
        NativeToolBackendResult::TimeSynchronization {
            success,
            message,
            old_time,
            new_time,
        } => crate::tr!(
            "{}\r\n同步前：{}\r\n同步后：{}",
            if success {
                crate::tr!("时间同步成功")
            } else {
                message
            },
            old_time.unwrap_or_default(),
            new_time.unwrap_or_default()
        ),
        NativeToolBackendResult::NetworkReset { succeeded, failed } => {
            crate::tr!("网络重置完成：成功 {} 项，失败 {} 项。", succeeded, failed)
        }
        NativeToolBackendResult::NvidiaRemoval {
            success,
            message,
            needs_reboot,
            uninstalled_count,
            failed_count,
        } => crate::tr!(
            "{}\r\n已卸载：{}，失败：{}，需要重启：{}",
            if success {
                crate::tr!("NVIDIA 驱动清理完成")
            } else {
                message
            },
            uninstalled_count,
            failed_count,
            if needs_reboot {
                crate::tr!("是")
            } else {
                crate::tr!("否")
            }
        ),
        NativeToolBackendResult::BatchFormat(result) => {
            let mut summary = crate::tr!(
                "批量格式化完成：成功 {} 个卷，失败 {} 个卷。",
                result.success_count,
                result.fail_count
            );
            for volume in result.volumes {
                summary.push_str("\r\n");
                summary.push_str(&volume.drive);
                summary.push_str("  ");
                if volume.success {
                    summary.push_str(&crate::tr!("操作成功"));
                } else {
                    summary.push_str(&crate::tr!("操作失败：{}", volume.message));
                }
            }
            summary
        }
        NativeToolBackendResult::AppxRemoval(result) => crate::tr!(
            "APPX 移除完成：成功 {} 个，失败 {} 个。",
            result.removed,
            result.failed
        ),
        NativeToolBackendResult::PartitionCopy(result) => {
            let mut summary = crate::tr!(
                "分区对拷完成：复制 {}，跳过 {}，失败 {}，总计 {}。",
                result.copied_count,
                result.skipped_count,
                result.failed_count,
                result.total_count
            );
            if result.resumed {
                summary.push_str(&crate::tr!("\r\n本次操作从有效断点继续。"));
            }
            if result.partial_success {
                summary.push_str(&crate::tr!("\r\n部分文件复制失败，断点已保留。"));
                for failed in result.failed_files.iter().take(8) {
                    summary.push_str("\r\n");
                    summary.push_str(failed);
                }
            }
            summary
        }
        NativeToolBackendResult::Completed { message } => message,
        NativeToolBackendResult::BitLocker {
            success,
            message,
            error_code,
        } => match error_code {
            Some(code) => crate::tr!(
                "{}\r\n错误代码：{}",
                if success {
                    crate::tr!("操作成功")
                } else {
                    message
                },
                code
            ),
            None => message,
        },
    };
    if succeeded {
        Ok(message)
    } else {
        Err(message)
    }
}

pub(super) fn tool_backend_result_succeeded(result: &NativeToolBackendResult) -> bool {
    match result {
        NativeToolBackendResult::ExternalStarted | NativeToolBackendResult::Completed { .. } => {
            true
        }
        NativeToolBackendResult::TimeSynchronization { success, .. }
        | NativeToolBackendResult::NvidiaRemoval { success, .. }
        | NativeToolBackendResult::BitLocker { success, .. } => *success,
        NativeToolBackendResult::NetworkReset { failed, .. } => *failed == 0,
        NativeToolBackendResult::AppxRemoval(result) => result.failed == 0,
        NativeToolBackendResult::BatchFormat(result) => result.fail_count == 0,
        NativeToolBackendResult::PartitionCopy(result) => result.success,
    }
}

pub(super) unsafe fn apply_tool_result(
    dialog: &mut NativeToolDialog,
    request: &ReadOnlyToolRequest,
    result: Result<ReadOnlyToolResult, String>,
) {
    let error_text = |error: String| crate::tr!("操作失败：{}", error);
    match result {
        Ok(ReadOnlyToolResult::Sha256(result)) => {
            dialog.set_file_hash_state(&crate::native_ui::tool_dialogs::FileHashState {
                path: result.path.clone(),
                expected: result.expected.clone(),
                outcome: Some(result),
                percentage: 100,
                ..Default::default()
            });
        }
        Ok(ReadOnlyToolResult::GhoPassword(result)) => {
            dialog.set_gho_password_state(&crate::native_ui::tool_dialogs::GhoPasswordState {
                path: result.path.clone(),
                outcome: Some(result),
                ..Default::default()
            });
        }
        Ok(ReadOnlyToolResult::ImageVerification(result)) => {
            dialog.set_image_verification_state(
                &crate::native_ui::tool_dialogs::ImageVerificationState {
                    path: result.path.clone(),
                    percentage: 100,
                    outcome: Some(result),
                    ..Default::default()
                },
            );
        }
        Ok(ReadOnlyToolResult::InstalledSoftware(records)) => {
            dialog.set_software_state(&crate::native_ui::tool_dialogs::SoftwareListState {
                records,
                ..Default::default()
            });
        }
        Ok(ReadOnlyToolResult::NetworkInformation(records)) => {
            let report = records
                .into_iter()
                .map(|record| {
                    crate::tr!(
                        "名称：{}\r\n描述：{}\r\n类型：{}\r\n状态：{}\r\n速度：{}\r\nMAC：{}\r\nIP：{}",
                        record.name,
                        record.description,
                        crate::tr!(record.adapter_type.as_str()),
                        crate::tr!(record.status.as_str()),
                        network_speed_text(record.speed),
                        record.mac_address,
                        record.ip_addresses.join(", ")
                    )
                })
                .collect::<Vec<_>>()
                .join("\r\n\r\n");
            dialog.set_network_state(&crate::native_ui::tool_dialogs::NetworkInformationState {
                report,
                ..Default::default()
            });
        }
        Err(error) => match request {
            ReadOnlyToolRequest::Sha256 { path, expected } => {
                dialog.set_file_hash_state(&crate::native_ui::tool_dialogs::FileHashState {
                    path: path.clone(),
                    expected: expected.clone(),
                    result: error_text(error),
                    ..Default::default()
                })
            }
            ReadOnlyToolRequest::GhoPassword { path } => {
                dialog.set_gho_password_state(&crate::native_ui::tool_dialogs::GhoPasswordState {
                    path: path.clone(),
                    result: error_text(error),
                    ..Default::default()
                })
            }
            ReadOnlyToolRequest::VerifyImage { path } => dialog.set_image_verification_state(
                &crate::native_ui::tool_dialogs::ImageVerificationState {
                    path: path.clone(),
                    result: error_text(error),
                    ..Default::default()
                },
            ),
            ReadOnlyToolRequest::InstalledSoftware => {
                dialog.set_software_state(&crate::native_ui::tool_dialogs::SoftwareListState {
                    rows: vec![error_text(error)],
                    ..Default::default()
                })
            }
            ReadOnlyToolRequest::NetworkInformation => {
                dialog.set_network_state(&crate::native_ui::tool_dialogs::NetworkInformationState {
                    report: error_text(error),
                    ..Default::default()
                })
            }
        },
    }
}
