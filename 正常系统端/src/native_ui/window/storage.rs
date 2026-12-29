use super::*;

#[derive(Clone)]
pub(super) enum PendingBitLockerIntent {
    Install(Box<crate::core::native_install_controller::StartInstallIntent>),
    Backup(Box<BackupLaunchIntent>),
}

impl PendingBitLockerIntent {
    pub(super) fn locked_volumes(
        &self,
        partitions: &[crate::core::disk::Partition],
    ) -> Result<Vec<String>, crate::core::native_bitlocker_gate::NativeBitLockerGateError> {
        let volumes: Vec<_> = partitions
            .iter()
            .map(BitLockerVolumeSnapshot::from)
            .collect();
        match self {
            Self::Install(intent) => {
                plan_install_locked_volumes(&intent.target_partition, &volumes)
            }
            Self::Backup(intent) => {
                let source = match &**intent {
                    BackupLaunchIntent::Direct(intent) => &intent.config.source_partition,
                    BackupLaunchIntent::ViaPe(intent) => &intent.config.source_partition,
                };
                plan_backup_locked_volumes(source, &volumes)
            }
        }
    }
}

#[derive(Clone)]
pub(super) struct PendingBitLockerGate {
    pub(super) intent: PendingBitLockerIntent,
    pub(super) current_drive: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BitLockerGateCompletion {
    KeepDialog,
    PromptNext,
    ContinuePending,
}

pub(super) const fn bitlocker_gate_completion(
    unlock_succeeded: bool,
    refresh_succeeded: bool,
    remaining_locked: usize,
) -> BitLockerGateCompletion {
    if !unlock_succeeded || !refresh_succeeded {
        BitLockerGateCompletion::KeepDialog
    } else if remaining_locked > 0 {
        BitLockerGateCompletion::PromptNext
    } else {
        BitLockerGateCompletion::ContinuePending
    }
}

impl NativeWindow {
    pub(super) unsafe fn populate_partitions(&self, list: HWND, add_columns: bool) {
        let preferred_install_target = crate::core::disk::preferred_install_partition_index(
            &self.partitions,
            self.is_pe_environment,
        );
        if add_columns {
            let long_state_labels = crate::tr!("未加密").chars().count() > 6;
            for (index, (title, width)) in [
                (crate::tr!("分区卷"), 130),
                (crate::tr!("总空间"), 88),
                (crate::tr!("可用空间"), 88),
                (crate::tr!("卷标"), 90),
                (crate::tr!("分区表"), 76),
                (
                    "BitLocker".to_owned(),
                    if long_state_labels { 120 } else { 92 },
                ),
                (crate::tr!("状态"), if long_state_labels { 148 } else { 80 }),
            ]
            .into_iter()
            .enumerate()
            {
                let mut text = wide(&title);
                let mut column = LVCOLUMNW {
                    mask: LVCF_FMT | LVCF_TEXT | LVCF_WIDTH,
                    fmt: LVCOLUMNW_FORMAT(HDF_OWNERDRAW.0),
                    cx: self.scale(width),
                    pszText: windows::core::PWSTR(text.as_mut_ptr()),
                    ..Default::default()
                };
                let _ = SendMessageW(
                    list,
                    LVM_INSERTCOLUMNW,
                    WPARAM(index),
                    LPARAM((&mut column as *mut LVCOLUMNW) as isize),
                );
            }
        }
        for (row, partition) in self.partitions.iter().enumerate() {
            let status = if partition.has_windows {
                crate::tr!("已有系统")
            } else {
                crate::tr!("空闲")
            };
            let first = if partition.is_system_partition {
                crate::tr!("{} (当前系统)", partition.letter)
            } else {
                partition.letter.clone()
            };
            let values = [
                first,
                crate::native_ui::layout::format_capacity_mb(partition.total_size_mb),
                crate::native_ui::layout::format_capacity_mb(partition.free_size_mb),
                partition.label.clone(),
                partition.partition_style.to_string(),
                localized_bitlocker_status(&partition.bitlocker_status),
                status,
            ];
            for (column, value) in values.into_iter().enumerate() {
                let mut value = wide(value);
                let mut item = LVITEMW {
                    mask: LVIF_TEXT,
                    iItem: row as i32,
                    iSubItem: column as i32,
                    pszText: windows::core::PWSTR(value.as_mut_ptr()),
                    ..Default::default()
                };
                let message = if column == 0 { LVM_INSERTITEMW } else { 0x104C };
                let _ = SendMessageW(
                    list,
                    message,
                    WPARAM(0),
                    LPARAM((&mut item as *mut LVITEMW) as isize),
                );
            }
            if preferred_install_target == Some(row) {
                let mut item = LVITEMW {
                    stateMask: LVIS_SELECTED,
                    state: LVIS_SELECTED,
                    iItem: row as i32,
                    ..Default::default()
                };
                let _ = SendMessageW(
                    list,
                    0x102B,
                    WPARAM(row),
                    LPARAM((&mut item as *mut LVITEMW) as isize),
                );
            }
        }
    }

    unsafe fn selected_install_partition_key(&self, list: HWND) -> Option<PartitionSelectionKey> {
        let selected = SendMessageW(list, 0x100C, WPARAM(usize::MAX), LPARAM(2)).0;
        usize::try_from(selected)
            .ok()
            .and_then(|index| self.partitions.get(index))
            .map(PartitionSelectionKey::from)
    }

    unsafe fn selected_backup_partition_key(&self) -> Option<PartitionSelectionKey> {
        self.backup_page
            .as_ref()
            .and_then(|page| page.read_state().source_partition)
            .and_then(|index| self.partitions.get(index))
            .map(PartitionSelectionKey::from)
    }

    unsafe fn apply_partition_inventory(
        &mut self,
        partitions: Vec<crate::core::disk::Partition>,
    ) -> bool {
        let Some(list) = self.handles.as_ref().map(|handles| handles.partitions) else {
            return false;
        };
        let previous_install_target = self.selected_install_partition_key(list);
        let previous_backup_source = self.selected_backup_partition_key();
        self.partitions = partitions;
        let selected_install_target = previous_install_target
            .as_ref()
            .and_then(|key| {
                self.partitions
                    .iter()
                    .position(|partition| key.matches(partition))
            })
            .or_else(|| {
                crate::core::disk::preferred_install_partition_index(
                    &self.partitions,
                    self.is_pe_environment,
                )
            });
        let selected_backup_source = previous_backup_source.as_ref().and_then(|key| {
            self.partitions
                .iter()
                .position(|partition| key.matches(partition))
        });

        self.partition_list_replacing = true;
        let _ = SendMessageW(list, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
        self.populate_partitions(list, false);
        let mut clear_selection = LVITEMW {
            stateMask: LVIS_SELECTED,
            state: Default::default(),
            iItem: -1,
            ..Default::default()
        };
        let _ = SendMessageW(
            list,
            0x102B,
            WPARAM(usize::MAX),
            LPARAM((&mut clear_selection as *mut LVITEMW) as isize),
        );
        if let Some(row) = selected_install_target {
            let mut select = LVITEMW {
                stateMask: LVIS_SELECTED,
                state: LVIS_SELECTED,
                iItem: row as i32,
                ..Default::default()
            };
            let _ = SendMessageW(
                list,
                0x102B,
                WPARAM(row),
                LPARAM((&mut select as *mut LVITEMW) as isize),
            );
        }
        self.partition_list_replacing = false;

        let backup_rows = self.backup_partition_rows();
        if let Some(page) = &self.backup_page {
            page.replace_partitions(&backup_rows, selected_backup_source);
        }
        self.update_backup_primary_state();
        true
    }

    pub(super) unsafe fn refresh_partitions(&mut self) -> bool {
        match crate::core::disk::DiskManager::get_install_partitions() {
            Ok(partitions) => {
                self.partition_refresh_error = None;
                self.apply_partition_inventory(partitions)
            }
            Err(error) => {
                log::warn!("原生 UI 刷新分区失败: {error}");
                self.partition_refresh_error = Some(error.to_string());
                if may_publish_install_chrome(
                    self.page,
                    self.advanced_visible,
                    self.progress_visible,
                ) {
                    if let Some(handles) = self.handles {
                        set_text(
                            handles.status,
                            &crate::tr!("刷新分区信息失败，请手动刷新后重试。"),
                        );
                    }
                }
                false
            }
        }
    }

    pub(super) unsafe fn schedule_partition_refresh(&mut self, hwnd: HWND) {
        self.partition_refresh_requested = true;
        self.quick_partition_refresh_requested = self.quick_partition_dialog.is_some();
        self.partition_refresh_error = None;
        let _ = KillTimer(hwnd, PARTITION_REFRESH_TIMER_ID);
        if self.pca_target_detection_pending {
            // The read-only PCA probe temporarily assigns and removes an ESP drive letter. Those
            // operations generate device-change broadcasts while the storage probe transaction is
            // still active. Defer the inventory scan until the probe has posted its terminal result
            // so a transient snapshot cannot replace a previously stable target.
            return;
        }
        if may_publish_install_chrome(self.page, self.advanced_visible, self.progress_visible) {
            if let Some(handles) = self.handles {
                set_text(handles.status, &crate::tr!("正在刷新分区信息，请稍候。"));
            }
            self.update_install_primary_state();
        }
        let _ = SetTimer(
            hwnd,
            PARTITION_REFRESH_TIMER_ID,
            PARTITION_REFRESH_DEBOUNCE_MS,
            None,
        );
    }

    pub(super) unsafe fn start_scheduled_partition_refresh(&mut self, hwnd: HWND) {
        let _ = KillTimer(hwnd, PARTITION_REFRESH_TIMER_ID);
        if self.pca_target_detection_pending
            || self.partition_refresh_in_flight
            || !self.partition_refresh_requested
        {
            return;
        }
        self.partition_refresh_requested = false;
        self.partition_refresh_in_flight = true;
        self.partition_refresh_generation = self.partition_refresh_generation.wrapping_add(1);
        let generation = self.partition_refresh_generation;
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = crate::core::disk::DiskManager::get_install_partitions()
                .map_err(|error| error.to_string());
            let payload = Box::into_raw(Box::new(PartitionRefreshMessage { generation, result }));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_PARTITIONS_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
        if self.quick_partition_refresh_requested {
            self.quick_partition_refresh_requested = false;
            let refresh = self
                .quick_partition_dialog
                .as_mut()
                .is_some_and(|dialog| dialog.mark_inventory_changed());
            if refresh {
                if let Some(dialog) = &mut self.quick_partition_dialog {
                    dialog.set_loading();
                }
                self.quick_partition_generation = self.quick_partition_generation.wrapping_add(1);
                self.start_quick_partition_inventory(self.quick_partition_generation);
            }
        }
    }

    pub(super) unsafe fn finish_partition_refresh(
        &mut self,
        hwnd: HWND,
        message: PartitionRefreshMessage,
    ) {
        if message.generation != self.partition_refresh_generation {
            return;
        }
        self.partition_refresh_in_flight = false;
        match message.result {
            Ok(partitions) => {
                self.partition_refresh_error = None;
                if self.apply_partition_inventory(partitions) {
                    self.request_pca_target_detection(hwnd);
                    self.update_pca_detection_status();
                }
            }
            Err(error) => {
                log::warn!("设备变更后的异步分区刷新失败: {error}");
                self.partition_refresh_error = Some(error);
                if may_publish_install_chrome(
                    self.page,
                    self.advanced_visible,
                    self.progress_visible,
                ) {
                    if let Some(handles) = self.handles {
                        set_text(
                            handles.status,
                            &crate::tr!("刷新分区信息失败，请手动刷新后重试。"),
                        );
                    }
                }
            }
        }
        if self.partition_refresh_requested {
            self.schedule_partition_refresh(hwnd);
        }
        if may_publish_install_chrome(self.page, self.advanced_visible, self.progress_visible) {
            self.update_install_primary_state();
        }
    }

    pub(super) fn backup_partition_rows(&self) -> Vec<BackupPartitionRow> {
        self.partitions
            .iter()
            .map(|partition| BackupPartitionRow {
                volume: partition.letter.clone(),
                total_size: crate::native_ui::layout::format_capacity_mb(partition.total_size_mb),
                used_size: crate::native_ui::layout::format_capacity_mb(
                    partition
                        .total_size_mb
                        .saturating_sub(partition.free_size_mb),
                ),
                label: partition.label.clone(),
                bitlocker: localized_bitlocker_status(&partition.bitlocker_status),
                status: if partition.has_windows {
                    crate::tr!("已有系统")
                } else {
                    crate::tr!("空闲")
                },
                has_windows: partition.has_windows,
                is_system_partition: partition.is_system_partition,
            })
            .collect()
    }

    pub(super) unsafe fn begin_bitlocker_gate(
        &mut self,
        hwnd: HWND,
        intent: PendingBitLockerIntent,
        locked_volumes: Vec<String>,
    ) {
        let Some(current_drive) = locked_volumes.first().cloned() else {
            self.continue_pending_bitlocker_intent(hwnd, intent);
            return;
        };

        // A gate owns the single ManageBitLocker dialog while it is pending. This prevents a
        // toolbox dialog result from being mistaken for an install/backup unlock result.
        self.mutating_tool_dialogs
            .retain(|dialog| dialog.kind() != MutatingToolKind::ManageBitLocker);
        self.pending_bitlocker_gate = Some(PendingBitLockerGate {
            intent,
            current_drive: current_drive.clone(),
        });

        match NativeMutatingToolDialog::create(hwnd, MutatingToolKind::ManageBitLocker) {
            Ok(mut dialog) => {
                dialog.set_state(MutatingToolState {
                    target: current_drive,
                    available_items: locked_volumes,
                    bitlocker_action: crate::native_ui::tool_dialogs_mutating::BitLockerAction::Unlock,
                    status: crate::tr!("这个分区被 BitLocker 锁定了。输入它的解锁密码即可继续安装，也可以直接粘贴 48 位恢复密钥。"),
                    ..Default::default()
                });
                dialog.show_modeless();
                self.mutating_tool_dialogs.push(dialog);
                let _ = EnableWindow(hwnd, false);
                let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
            }
            Err(error) => {
                self.pending_bitlocker_gate = None;
                log::error!("创建 BitLocker 安全门禁对话框失败: {error}");
                if let Some(handles) = &self.handles {
                    set_text(
                        handles.status,
                        &crate::tr!("无法打开 BitLocker 解锁对话框：{}", error),
                    );
                }
            }
        }
    }

    pub(super) unsafe fn start_bitlocker_gate_unlock(
        &mut self,
        execution: &crate::native_ui::tool_dialogs_mutating::MutatingToolIntent,
    ) {
        let Some(pending) = &self.pending_bitlocker_gate else {
            return;
        };
        let (volume, credential) = match execution {
            crate::native_ui::tool_dialogs_mutating::MutatingToolIntent::ManageBitLocker {
                volume,
                action: crate::native_ui::tool_dialogs_mutating::BitLockerAction::Unlock,
                credential: Some(credential),
            } if volume.eq_ignore_ascii_case(&pending.current_drive) => {
                (volume.clone(), credential)
            }
            _ => {
                self.set_bitlocker_gate_error(crate::tr!(
                    "BitLocker 解锁请求与当前安装或备份目标不匹配。"
                ));
                return;
            }
        };
        let input = match credential {
            crate::native_ui::tool_dialogs_mutating::BitLockerCredential::Password(value) => {
                GateCredential::Password(value.clone())
            }
            crate::native_ui::tool_dialogs_mutating::BitLockerCredential::RecoveryKey(value) => {
                GateCredential::RecoveryKey(value.clone())
            }
        };
        let credential = match validate_credential(input) {
            Ok(credential) => credential,
            Err(error) => {
                self.set_bitlocker_gate_error(crate::tr!("BitLocker 凭据无效：{}", error));
                return;
            }
        };
        if let Some(dialog) = self
            .mutating_tool_dialogs
            .iter_mut()
            .find(|dialog| dialog.kind() == MutatingToolKind::ManageBitLocker)
        {
            let mut state = dialog.state().clone();
            state.loading = true;
            state.status = crate::tr!("正在解锁 BitLocker 卷 {}...", volume);
            dialog.set_state(state);
            dialog.show_modeless();
        }

        let sender = self.tool_worker_sender.clone();
        std::thread::spawn(move || {
            let result = execute_unlock(&volume, &credential)
                .map_err(|error| error.to_string())
                .and_then(|outcome| {
                    if outcome.success {
                        Ok(())
                    } else {
                        Err(match outcome.error_code {
                            Some(code) => format!("{} ({code:#010X})", outcome.message),
                            None => outcome.message,
                        })
                    }
                });
            let _ = sender.send(ToolWorkerMessage::BitLockerGateCompleted {
                drive: volume,
                result,
            });
        });
    }

    unsafe fn set_bitlocker_gate_error(&mut self, message: String) {
        if let Some(dialog) = self
            .mutating_tool_dialogs
            .iter_mut()
            .find(|dialog| dialog.kind() == MutatingToolKind::ManageBitLocker)
        {
            let mut state = dialog.state().clone();
            state.loading = false;
            state.status = message;
            dialog.set_state(state);
            dialog.show_modeless();
        }
    }

    pub(super) unsafe fn handle_bitlocker_gate_completed(
        &mut self,
        hwnd: HWND,
        drive: String,
        result: Result<(), String>,
    ) {
        let Some(pending) = &self.pending_bitlocker_gate else {
            return;
        };
        if !drive.eq_ignore_ascii_case(&pending.current_drive) {
            self.set_bitlocker_gate_error(crate::tr!(
                "收到的 BitLocker 解锁结果与当前等待的卷不匹配。"
            ));
            return;
        }
        if let Err(error) = result {
            self.set_bitlocker_gate_error(crate::tr!("BitLocker 解锁失败：{}", error));
            return;
        }

        let refreshed = self.refresh_partitions();
        if bitlocker_gate_completion(true, refreshed, 0) == BitLockerGateCompletion::KeepDialog {
            self.set_bitlocker_gate_error(crate::tr!(
                "BitLocker 已报告解锁成功，但无法重新读取分区状态。请重试。"
            ));
            return;
        }
        let remaining = match self
            .pending_bitlocker_gate
            .as_ref()
            .expect("gate remains pending during refresh")
            .intent
            .locked_volumes(&self.partitions)
        {
            Ok(remaining) => remaining,
            Err(error) => {
                self.set_bitlocker_gate_error(crate::tr!("重新检查 BitLocker 状态失败：{}", error));
                return;
            }
        };
        match bitlocker_gate_completion(true, true, remaining.len()) {
            BitLockerGateCompletion::PromptNext => {
                let next = remaining[0].clone();
                if let Some(pending) = &mut self.pending_bitlocker_gate {
                    pending.current_drive = next.clone();
                }
                if let Some(dialog) = self
                    .mutating_tool_dialogs
                    .iter_mut()
                    .find(|dialog| dialog.kind() == MutatingToolKind::ManageBitLocker)
                {
                    dialog.set_state(MutatingToolState {
                        target: next,
                        available_items: remaining,
                        bitlocker_action:
                            crate::native_ui::tool_dialogs_mutating::BitLockerAction::Unlock,
                        status: crate::tr!("请继续解锁下一被 BitLocker 锁定的卷。"),
                        ..Default::default()
                    });
                    dialog.show_modeless();
                }
            }
            BitLockerGateCompletion::ContinuePending => {
                self.mutating_tool_dialogs
                    .retain(|dialog| dialog.kind() != MutatingToolKind::ManageBitLocker);
                let _ = EnableWindow(hwnd, true);
                if let Some(pending) = self.pending_bitlocker_gate.take() {
                    self.continue_pending_bitlocker_intent(hwnd, pending.intent);
                }
            }
            BitLockerGateCompletion::KeepDialog => unreachable!(),
        }
    }

    unsafe fn continue_pending_bitlocker_intent(
        &mut self,
        hwnd: HWND,
        intent: PendingBitLockerIntent,
    ) {
        match intent {
            PendingBitLockerIntent::Install(intent) => self.start_install_execution(hwnd, *intent),
            PendingBitLockerIntent::Backup(_) => self.prepare_backup_from_page(hwnd),
        }
    }
}
