use super::*;

fn install_phase_label(
    phase: crate::core::native_install_executor::InstallExecutionPhase,
) -> String {
    use crate::core::native_install_executor::InstallExecutionPhase as Phase;
    match phase {
        Phase::InspectBitLocker => crate::tr!("检查 BitLocker"),
        Phase::AwaitBitLockerDecryption => crate::tr!("等待 BitLocker 解密"),
        Phase::VerifyPcaBeforeDiskWrite => crate::tr!("检查启动签名兼容性"),
        Phase::ResolveStableTarget => crate::tr!("确认目标磁盘"),
        Phase::RunDiskpartScripts => crate::tr!("执行分区脚本"),
        Phase::ResolveTargetAfterDiskpart => crate::tr!("重新确认目标分区"),
        Phase::PreparePreinstalledSoftware => crate::tr!("下载预装软件"),
        Phase::FormatTarget => crate::tr!("格式化目标分区"),
        Phase::ExportHostDrivers => crate::tr!("导出驱动"),
        Phase::ApplyXpTextModeSource => crate::tr!("准备 XP/2003 文本安装"),
        Phase::ApplyGhostImage => crate::tr!("恢复 Ghost 镜像"),
        Phase::ApplyWimImage => crate::tr!("释放系统镜像"),
        Phase::ProcessDrivers => crate::tr!("处理驱动"),
        Phase::RepairBoot => crate::tr!("修复引导"),
        Phase::StageDirectPreinstalledSoftware => crate::tr!("准备预装软件到新系统"),
        Phase::ApplyAdvancedOptions => crate::tr!("应用高级选项"),
        Phase::FinishDirectInstall => crate::tr!("完成安装"),
        Phase::VerifyPeEnvironment => crate::tr!("验证 PE 环境"),
        Phase::InstallPeBootEntry => crate::tr!("安装 PE 启动项"),
        Phase::SelectDataPartition => crate::tr!("选择数据分区"),
        Phase::PersistPcaCompatibilityPackage => crate::tr!("准备启动签名兼容包"),
        Phase::ExportDriversToPeData => crate::tr!("导出驱动到 PE 数据区"),
        Phase::VerifySourceImage => crate::tr!("校验镜像"),
        Phase::CopySourceImage => crate::tr!("复制镜像文件"),
        Phase::StagePreinstalledSoftware => crate::tr!("暂存预装软件"),
        Phase::StageUefiSeven => crate::tr!("准备 UEFI 兼容文件"),
        Phase::StageUserDrivers => crate::tr!("准备用户驱动"),
        Phase::WritePeInstallConfig => crate::tr!("写入配置文件"),
        Phase::ReadyToRebootIntoPe => crate::tr!("准备重启"),
    }
}

impl NativeWindow {
    pub(super) unsafe fn start_install_execution(
        &mut self,
        hwnd: HWND,
        intent: crate::core::native_install_controller::StartInstallIntent,
    ) {
        self.feedback_prompt = None;
        if !self.refresh_partitions() {
            if let Some(handles) = &self.handles {
                set_text(
                    handles.status,
                    &crate::tr!("无法重新读取目标分区和 BitLocker 状态，安装已停止。"),
                );
            }
            return;
        }
        let expected_target = StableTargetIdentity {
            disk_number: intent.target_disk_number,
            partition_number: intent.target_partition_number,
            disk_size_bytes: intent.target_disk_size_bytes,
            partition_offset_bytes: intent.target_partition_offset_bytes,
            partition_size_bytes: intent.target_partition_size_bytes,
            stable_volume: intent.target_stable_identity,
        };
        let target_letter = intent
            .target_partition
            .chars()
            .next()
            .filter(|letter| letter.is_ascii_alphabetic());
        let probe = target_letter
            .ok_or_else(|| crate::tr!("安装目标盘符无效：{}", intent.target_partition))
            .and_then(|letter| {
                lr_core::windows_storage::stable_volume_identity(letter)
                    .map_err(|error| error.to_string())
            });
        match classify_stable_target_probe(expected_target, probe) {
            StableTargetProbeResult::Match => {}
            StableTargetProbeResult::Changed(actual) => {
                log::warn!(
                    "[INSTALL TARGET IDENTITY] physical range changed: expected={expected_target:?}, actual={actual:?}"
                );
                if let Some(handles) = &self.handles {
                    set_text(
                        handles.status,
                        &crate::tr!("安装目标的物理分区身份已确认发生变化，请重新选择目标后再试。"),
                    );
                }
                return;
            }
            StableTargetProbeResult::Unavailable(error) => {
                // "Cannot verify" is not "changed": filter drivers can reject identity queries.
                // The exact extent captured with the intent is still used by later phases.
                log::warn!(
                    "[INSTALL TARGET IDENTITY] cannot re-query {} ({}); continuing with the captured extent",
                    intent.target_partition,
                    error
                );
            }
        }
        let partition = self.partitions.iter().find(|partition| {
            partition
                .letter
                .eq_ignore_ascii_case(&intent.target_partition)
        });
        if partition.is_none() {
            log::error!(
                "[INSTALL TARGET IDENTITY] verified volume {} is absent from refreshed partition and BitLocker inventory",
                intent.target_partition
            );
            if let Some(handles) = &self.handles {
                set_text(
                    handles.status,
                    &crate::tr!(
                        "无法重新读取安装目标的分区和 BitLocker 状态，安装已停止。请刷新后重试。"
                    ),
                );
            }
            return;
        }
        self.log_install_diagnostic_environment(&intent);
        let pending = PendingBitLockerIntent::Install(Box::new(intent.clone()));
        match pending.locked_volumes(&self.partitions) {
            Ok(locked) if !locked.is_empty() => {
                self.begin_bitlocker_gate(hwnd, pending, locked);
                return;
            }
            Err(error) => {
                if let Some(handles) = &self.handles {
                    set_text(
                        handles.status,
                        &crate::tr!("无法检查 BitLocker 锁定卷：{}", error),
                    );
                }
                return;
            }
            _ => {}
        }
        let bitlocker = if intent.mode == InstallMode::ViaPe {
            BitLockerRequirement::Ready
        } else {
            match partition.map(|partition| partition.bitlocker_status) {
                Some(crate::core::bitlocker::VolumeStatus::EncryptedLocked) => {
                    BitLockerRequirement::UnlockRequired
                }
                Some(crate::core::bitlocker::VolumeStatus::Decrypting) => {
                    BitLockerRequirement::AwaitDecryption
                }
                _ => BitLockerRequirement::Ready,
            }
        };
        let context = InstallExecutionContext {
            stable_target: Some(expected_target),
            bitlocker,
        };
        if let Err(error) = NativeInstallExecutor::build_plan(&intent, &context) {
            log::error!("event=install.failed phase=preflight code={}", error.code());
            if let Some(handles) = &self.handles {
                set_text(handles.status, &error.user_message());
            }
            self.show_terminal_error_log_prompt(hwnd, error.user_message());
            return;
        }

        #[cfg(not(feature = "non-elevated-tests"))]
        if self.prepare_pe_download_for_install(hwnd, &intent) {
            return;
        }

        let (sender, receiver) = std::sync::mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        self.install_auto_reboot = intent.options.auto_reboot;
        self.install_has_pending_first_logon_software = intent.mode == InstallMode::Direct
            && !intent
                .options
                .advanced_options
                .preinstalled_software
                .is_empty();
        self.install_requires_secure_boot_disable = intent.mode == InstallMode::Direct
            && intent.options.repair_boot
            && intent.options.advanced_options.win7_uefi_patch
            && lr_core::boot_pca::inspect_firmware_pca().secure_boot_enabled == Some(true);
        std::thread::spawn(move || {
            let mut backend = ProductionInstallBackend::new(&intent);
            let mut reporter = move |event| {
                // Security Center inspection belongs on the worker, never on the UI thread.
                let security_block = matches!(
                    &event,
                    InstallExecutionEvent::Failed {
                        boot_change_blocked: true,
                        ..
                    }
                )
                .then(crate::core::hardware_info::registered_antivirus_names);
                let _ = sender.send(InstallWorkerMessage {
                    event,
                    security_block,
                });
            };
            let cancellation = || worker_cancel.load(Ordering::SeqCst);
            // All terminal outcomes, including rejection before phase 1, flow through the reporter.
            let _ = NativeInstallExecutor::execute(
                &intent,
                &context,
                &mut backend,
                &mut reporter,
                &cancellation,
            );
        });
        self.install_messages = Some(receiver);
        self.install_cancel = Some(cancel);
        self.enter_progress(
            hwnd,
            LongTaskProgress {
                title: crate::tr!("正在安装系统"),
                description: crate::tr!("正在应用系统镜像和安装选项，请勿关闭程序。"),
                current_step: crate::tr!("正在执行安装前安全检查..."),
                detail: String::new(),
                overall: ProgressValue::new(0, 100),
                step: ProgressValue::new(0, 100),
                status: ProgressStatus::Running,
                status_text: crate::tr!("准备中"),
                cancellable: true,
            },
            INSTALL_TIMER_ID,
        );
    }

    #[cfg(not(feature = "non-elevated-tests"))]
    unsafe fn prepare_pe_download_for_install(
        &mut self,
        hwnd: HWND,
        intent: &crate::core::native_install_controller::StartInstallIntent,
    ) -> bool {
        if intent.mode != crate::core::native_install_controller::InstallMode::ViaPe {
            return false;
        }
        let Some(index) = intent.pe_index else {
            return false;
        };
        let available = self.available_pe();
        let Some(pe) = available.get(index) else {
            if let Some(handles) = &self.handles {
                set_text(
                    handles.status,
                    &crate::tr!("所选 PE 环境已不可用，请刷新后重试。"),
                );
            }
            return true;
        };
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
                        if let Some(handles) = &self.handles {
                            set_text(handles.status, &crate::tr!("PE 校验配置无效：{}", error));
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
                        self.pending_install_after_pe_download = Some(intent.clone());
                        self.show_download_progress(hwnd, worker);
                    }
                    Err(error) => {
                        if let Some(handles) = &self.handles {
                            set_text(
                                handles.status,
                                &crate::tr!("无法下载所需 PE 环境：{}", error),
                            );
                        }
                    }
                }
                true
            }
            Err(error) => {
                if let Some(handles) = &self.handles {
                    set_text(
                        handles.status,
                        &crate::tr!("缓存的 PE 文件未通过安全校验：{}", error),
                    );
                }
                true
            }
        }
    }

    pub(super) unsafe fn poll_install_messages(&mut self, hwnd: HWND) {
        let mut messages = Vec::new();
        let mut disconnected = false;
        if let Some(receiver) = &self.install_messages {
            loop {
                match receiver.try_recv() {
                    Ok(message) => messages.push(message),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        let mut reboot_after_completion = false;
        let mut failure_reason = None;
        let mut security_block_prompt: Option<Vec<String>> = None;
        for message in messages {
            let mut terminal = false;
            if let Some(page) = &mut self.progress_page {
                let mut state = page.state().clone();
                match message.event {
                    InstallExecutionEvent::Started { total_phases: _ } => {
                        self.install_progress_phase = None;
                        state.overall = ProgressValue::new(0, 100);
                        state.current_step = crate::tr!("安装任务已启动");
                        state.status_text.clear();
                    }
                    InstallExecutionEvent::PhaseStarted {
                        phase,
                        cancellable,
                        overall,
                        ..
                    } => {
                        self.install_progress_phase = Some((phase, overall));
                        state.overall = ProgressValue::new(
                            state.overall.completed.max(u64::from(overall.start)),
                            100,
                        );
                        state.step = ProgressValue::new(0, 100);
                        state.current_step = install_phase_label(phase);
                        state.cancellable = cancellable;
                        // Do not keep the preceding phase's "100%" detail while the new phase is
                        // already at 0%. The next progress event supplies phase-specific detail.
                        state.detail.clear();
                    }
                    InstallExecutionEvent::Progress {
                        phase,
                        percentage,
                        detail,
                    } => {
                        state.step = ProgressValue::new(u64::from(percentage), 100);
                        let mapped = self
                            .install_progress_phase
                            .filter(|(active, _)| *active == phase)
                            .map(|(_, range)| range.map(percentage))
                            .unwrap_or_else(|| {
                                log::warn!(
                                    "[NATIVE INSTALL PROGRESS] ignored a phase/range mismatch for {phase:?}"
                                );
                                state.overall.completed.min(100) as u8
                            });
                        state.overall =
                            ProgressValue::new(state.overall.completed.max(u64::from(mapped)), 100);
                        state.detail = detail;
                    }
                    InstallExecutionEvent::PhaseCompleted { overall_end, .. } => {
                        state.overall = ProgressValue::new(
                            state.overall.completed.max(u64::from(overall_end)),
                            100,
                        );
                        state.step = ProgressValue::new(100, 100);
                    }
                    InstallExecutionEvent::Completed(outcome) => {
                        // 正常端的工作已交接完成；是否真正装好由新系统首次登录后确认。
                        crate::core::install_stats::finish_handoff();
                        state.overall = ProgressValue::new(100, 100);
                        state.step = state.overall;
                        state.status = ProgressStatus::Succeeded;
                        state.cancellable = false;
                        state.status_text = match outcome {
                            crate::core::native_install_executor::InstallExecutionOutcome::DirectInstallCompleted => {
                                state.current_step = crate::tr!("系统安装已完成");
                                page.set_completion(ProgressCompletion::DirectInstall);
                                if self.install_requires_secure_boot_disable {
                                    let warning = crate::tr!("Windows 7 UEFI 已安装完成，但当前 Secure Boot（安全启动）仍处于开启状态。请先进入 BIOS/UEFI 关闭 Secure Boot，再启动新系统。程序不会自动重启。");
                                    if self.install_has_pending_first_logon_software {
                                        format!(
                                            "{}\r\n{}",
                                            warning,
                                            crate::tr!("Windows 离线部署已完成。预装软件将在首次登录阶段继续安装。")
                                        )
                                    } else {
                                        warning
                                    }
                                } else if self.install_has_pending_first_logon_software {
                                    crate::tr!("Windows 离线部署已完成。预装软件将在首次登录阶段继续安装。")
                                } else {
                                    crate::tr!("系统安装已完成。")
                                }
                            }
                            crate::core::native_install_executor::InstallExecutionOutcome::ReadyToRebootIntoPe => {
                                state.current_step = crate::tr!("PE 环境准备完成");
                                page.set_completion(ProgressCompletion::ViaPePrepared);
                                crate::tr!("PE 环境准备完成，请选择立即重启或稍后重启。")
                            }
                        };
                        reboot_after_completion =
                            self.install_auto_reboot && !self.install_requires_secure_boot_disable;
                        terminal = true;
                    }
                    InstallExecutionEvent::Failed {
                        message: failure, ..
                    } => {
                        let security_block = message.security_block;
                        crate::core::install_stats::report_failed("error");
                        state.status = ProgressStatus::Failed;
                        state.current_step = crate::tr!("安装失败");
                        state.detail = failure.clone();
                        state.cancellable = false;
                        state.status_text = crate::tr!("安装已安全停止，请检查错误信息。");
                        // A security-software block has its own explanation; the generic log
                        // prompt would only add a second popup for an already known cause.
                        failure_reason = security_block.is_none().then_some(failure);
                        security_block_prompt = security_block;
                        terminal = true;
                    }
                    InstallExecutionEvent::Cancelled { .. } => {
                        crate::core::install_stats::report_failed("cancelled");
                        state.status = ProgressStatus::Cancelled;
                        state.cancellable = false;
                        state.detail.clear();
                        state.current_step = crate::tr!("安装已取消");
                        state.status_text =
                            crate::tr!("安装已在安全阶段停止。请检查目标分区状态后再重试。");
                        terminal = true;
                    }
                }
                page.update(state);
            }
            if terminal {
                self.install_messages = None;
                self.install_cancel = None;
                let _ = KillTimer(hwnd, INSTALL_TIMER_ID);
                break;
            }
        }
        if disconnected && self.install_messages.is_some() {
            if let Some(page) = &mut self.progress_page {
                let mut state = page.state().clone();
                state.status = ProgressStatus::Failed;
                state.current_step = crate::tr!("安装任务异常结束");
                state.status_text =
                    crate::tr!("安装工作线程未返回完成状态，请检查目标分区和日志后再重试。");
                state.cancellable = false;
                page.update(state);
            }
            self.install_messages = None;
            self.install_cancel = None;
            let _ = KillTimer(hwnd, INSTALL_TIMER_ID);
            log::error!("event=install.failed phase=worker code=disconnected");
            crate::core::install_stats::report_failed("error");
            failure_reason = Some(crate::tr!(
                "安装工作线程未返回完成状态，请检查目标分区和日志后再重试。"
            ));
        }
        if let Some(reason) = failure_reason {
            self.show_terminal_error_log_prompt(hwnd, reason);
        }
        if let Some(products) = security_block_prompt {
            self.show_security_block_prompt(hwnd, &products);
        }
        if reboot_after_completion {
            log::info!("安装完成，用户已选择立即重启");
            crate::core::pe::PeManager::reboot();
        }
    }
}
