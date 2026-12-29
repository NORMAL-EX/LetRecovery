use super::*;

impl NativeWindow {
    pub(super) unsafe fn browse_for_backup(&self) {
        let Some(page) = &self.backup_page else {
            return;
        };
        let format = page.selected_format();
        let extension = format.extension();
        let default_name = format!("backup.{extension}");
        let Some(path) = rfd::FileDialog::new()
            .add_filter(format.filter_description(), &[extension])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        let path = if path.extension().is_none() {
            path.with_extension(extension)
        } else {
            path
        };
        page.set_save_path(&path.to_string_lossy(), path.exists());
    }

    /// Re-enters the complete backup preflight from live controls. This is used for the
    /// initial click, after BitLocker unlock, and after a PE download so no cached intent can
    /// bypass a fresh disk inventory, route decision, or lock-state check.
    pub(super) unsafe fn prepare_backup_from_page(&mut self, hwnd: HWND) {
        let Some(page) = &self.backup_page else {
            return;
        };
        let warning = page.handles().warning;
        if !self.refresh_partitions() {
            set_text(
                warning,
                &crate::tr!("无法重新读取备份源和 BitLocker 状态，备份已停止。"),
            );
            return;
        }

        let Some(page) = &self.backup_page else {
            return;
        };
        let backup_state = page.read_state();
        let rows = self.backup_partition_rows();
        let config = match backup_state.to_backup_config(&rows, self.app_config.wim_engine) {
            Ok(config) => config,
            Err(error) => {
                set_text(warning, &error.to_string());
                return;
            }
        };
        let Some(source) = self.partitions.iter().find(|partition| {
            partition
                .letter
                .eq_ignore_ascii_case(&config.source_partition)
        }) else {
            set_text(warning, &crate::tr!("所选备份分区已不可用，请重新选择"));
            return;
        };
        let pe = self.available_pe();
        let plan = match plan_backup_launch(
            &config,
            crate::core::disk::DiskManager::is_pe_environment(),
            source.is_system_partition,
            pe.first(),
        ) {
            Ok(plan) => plan,
            Err(error) => {
                set_text(warning, &error.to_string());
                return;
            }
        };
        let route = match &plan.intent {
            BackupLaunchIntent::Direct(_) => crate::tr!("直接备份"),
            BackupLaunchIntent::ViaPe(_) => crate::tr!("PE 环境备份"),
        };
        set_text(warning, &crate::tr!("备份配置已通过安全验证：{}。", route));
        log::info!(
            "原生备份意图已生成: route={route}, source={}",
            config.source_partition
        );
        let pending = PendingBitLockerIntent::Backup(Box::new(plan.intent));
        match pending.locked_volumes(&self.partitions) {
            Ok(locked) if !locked.is_empty() => self.begin_bitlocker_gate(hwnd, pending, locked),
            Ok(_) => {
                let PendingBitLockerIntent::Backup(intent) = pending else {
                    unreachable!()
                };
                self.start_backup_execution(hwnd, *intent);
            }
            Err(error) => set_text(warning, &crate::tr!("无法检查 BitLocker 锁定卷：{}", error)),
        }
    }

    unsafe fn start_backup_execution(&mut self, hwnd: HWND, intent: BackupLaunchIntent) {
        #[cfg(not(feature = "non-elevated-tests"))]
        if self.prepare_pe_download_for_backup(hwnd, &intent) {
            return;
        }
        self.feedback_prompt = None;
        log::info!("event=backup.started endpoint=desktop");
        match execute_backup(intent) {
            Ok(execution) => self.show_backup_progress(hwnd, execution),
            Err(error) => {
                if let Some(page) = &self.backup_page {
                    set_text(
                        page.handles().warning,
                        &crate::tr!("无法启动备份：{}", error),
                    );
                }
            }
        }
    }

    #[cfg(not(feature = "non-elevated-tests"))]
    unsafe fn prepare_pe_download_for_backup(
        &mut self,
        hwnd: HWND,
        intent: &BackupLaunchIntent,
    ) -> bool {
        let BackupLaunchIntent::ViaPe(preparation) = intent else {
            return false;
        };
        let pe = &preparation.pe;
        match crate::core::pe::PeManager::check_cached_pe(
            &pe.filename,
            pe.sha256.as_deref(),
            pe.md5.as_deref(),
        ) {
            Ok(lr_core::cached_artifact::CachedArtifactStatus::Ready { .. }) => false,
            Ok(lr_core::cached_artifact::CachedArtifactStatus::Missing) => {
                let integrity = match lr_core::download_integrity::select_expected_hash(
                    pe.sha256.as_deref(),
                    pe.md5.as_deref(),
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        if let Some(page) = &self.backup_page {
                            set_text(
                                page.handles().warning,
                                &crate::tr!("PE 校验配置无效：{}", error),
                            );
                        }
                        return true;
                    }
                };
                let plan = crate::core::native_download_controller::DownloadPlan {
                    url: pe.download_url.clone(),
                    save_directory: crate::utils::path::get_pe_download_cache_dir(),
                    filename: pe.filename.clone(),
                    integrity,
                    completion: crate::core::native_download_controller::DownloadCompletion::None,
                    download_threads: self.app_config.download_threads,
                };
                match NativeDownloadExecutor::start(plan) {
                    Ok(worker) => {
                        self.pending_backup_after_pe_download = Some(intent.clone());
                        self.show_download_progress(hwnd, worker);
                    }
                    Err(error) => {
                        if let Some(page) = &self.backup_page {
                            set_text(
                                page.handles().warning,
                                &crate::tr!("无法下载所需 PE 环境：{}", error),
                            );
                        }
                    }
                }
                true
            }
            Err(error) => {
                if let Some(page) = &self.backup_page {
                    set_text(
                        page.handles().warning,
                        &crate::tr!("PE 文件不可用：{}", error),
                    );
                }
                true
            }
        }
    }

    pub(super) unsafe fn poll_backup_messages(&mut self, hwnd: HWND) {
        let mut messages = Vec::new();
        let mut disconnected = false;
        if let Some(execution) = &self.backup_execution {
            loop {
                match execution.messages.try_recv() {
                    Ok(message) => messages.push(message),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        let mut failure_reason = None;
        for message in messages {
            let mut terminal = false;
            if let Some(page) = &mut self.progress_page {
                let mut state = page.state().clone();
                match message {
                    BackupWorkerMessage::Started { .. } => {
                        state.current_step = crate::tr!("备份任务已启动");
                        state.status_text = crate::tr!("正在备份");
                    }
                    BackupWorkerMessage::Progress { percentage, status } => {
                        state.overall = ProgressValue::new(u64::from(percentage), 100);
                        state.step = state.overall;
                        state.current_step = status;
                    }
                    BackupWorkerMessage::CancellationRequested {
                        operation_may_still_be_running,
                    } => {
                        state.status = ProgressStatus::Cancelling;
                        state.status_text = if operation_may_still_be_running {
                            crate::tr!("已请求取消；当前镜像引擎可能仍在完成安全收尾。")
                        } else {
                            crate::tr!("正在取消备份...")
                        };
                    }
                    BackupWorkerMessage::PeCommitStarted => {
                        state.current_step = crate::tr!("正在提交 PE 启动环境");
                        state.status_text = crate::tr!("已进入不可取消的提交阶段，请勿关闭程序。");
                        state.cancellable = false;
                    }
                    BackupWorkerMessage::Completed { mode } => {
                        log::info!("event=backup.completed endpoint=desktop");
                        state.overall = ProgressValue::new(100, 100);
                        state.step = state.overall;
                        state.status = ProgressStatus::Succeeded;
                        match mode {
                            crate::core::native_backup_controller::BackupLaunchMode::Direct => {
                                state.current_step = crate::tr!("系统备份已完成");
                                state.status_text = crate::tr!("备份文件已成功创建。");
                                page.set_completion(ProgressCompletion::Generic);
                            }
                            crate::core::native_backup_controller::BackupLaunchMode::ViaPe => {
                                state.current_step = crate::tr!("PE 备份环境准备完成");
                                state.status_text =
                                    crate::tr!("系统将在重启进入 PE 后执行实际备份。");
                                page.set_completion(ProgressCompletion::ViaPePrepared);
                            }
                        }
                        terminal = true;
                    }
                    BackupWorkerMessage::Cancelled { output_may_exist } => {
                        log::info!("event=backup.cancelled output_may_exist={output_may_exist}");
                        state.status = ProgressStatus::Cancelled;
                        state.current_step = crate::tr!("备份已取消");
                        state.status_text = if output_may_exist {
                            crate::tr!("目标位置可能保留未完成文件，请确认后再使用。")
                        } else {
                            crate::tr!("未创建备份文件。")
                        };
                        terminal = true;
                    }
                    BackupWorkerMessage::Failed { error, .. } => {
                        log::error!(
                            "event=backup.failed phase=worker code=execution cause={}",
                            lr_core::operation::redact_log_text(&error)
                        );
                        failure_reason = Some(error.clone());
                        state.status = ProgressStatus::Failed;
                        state.current_step = crate::tr!("备份失败");
                        state.detail = error;
                        state.status_text = crate::tr!("请检查错误信息后重试。");
                        terminal = true;
                    }
                }
                page.update(state);
            }
            if terminal {
                self.backup_execution = None;
                let _ = KillTimer(hwnd, BACKUP_TIMER_ID);
                break;
            }
        }
        if disconnected && self.backup_execution.is_some() {
            if let Some(page) = &mut self.progress_page {
                let mut state = page.state().clone();
                state.status = ProgressStatus::Failed;
                state.current_step = crate::tr!("备份任务异常结束");
                state.status_text =
                    crate::tr!("备份工作线程未返回完成状态，请勿使用可能残留的输出文件。");
                state.cancellable = false;
                page.update(state);
            }
            self.backup_execution = None;
            let _ = KillTimer(hwnd, BACKUP_TIMER_ID);
            log::error!("event=backup.failed phase=worker code=disconnected");
            failure_reason = Some(crate::tr!(
                "备份工作线程未返回完成状态，请勿使用可能残留的输出文件。"
            ));
        }
        if let Some(reason) = failure_reason {
            self.show_terminal_error_log_prompt(hwnd, reason);
        }
    }
}
