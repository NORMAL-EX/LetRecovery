use super::*;

#[cfg(feature = "non-elevated-tests")]
pub(super) fn running_progress_preview_state() -> LongTaskProgress {
    LongTaskProgress {
        title: crate::tr!("正在安装系统"),
        description: crate::tr!("正在应用系统镜像和安装选项，请勿关闭程序。"),
        current_step: crate::tr!("应用系统镜像"),
        detail: crate::tr!("正在释放 Windows 映像并应用安装选项…"),
        overall: ProgressValue::new(46, 100),
        step: ProgressValue::new(58, 100),
        status: ProgressStatus::Running,
        status_text: crate::tr!("UI 预览：未启动任何安装任务。"),
        cancellable: false,
    }
}

impl NativeWindow {
    pub(super) unsafe fn enter_progress(
        &mut self,
        hwnd: HWND,
        initial: LongTaskProgress,
        timer_id: usize,
    ) {
        let Some(handles) = &self.handles else { return };
        self.feedback_prompt = None;
        let redraw = redraw::begin_page_transition(hwnd, "进入进度页");
        self.progress_visible = true;
        for control in handles
            .nav
            .into_iter()
            .chain([
                handles.brand,
                handles.title,
                handles.description,
                handles.image_label,
                handles.image_edit,
                handles.browse,
                handles.image_volume_label,
                handles.image_volume,
                handles.partitions_label,
                handles.partitions,
                handles.format,
                handles.boot,
                handles.unattend,
                handles.unattend_browse,
                handles.unattend_clear,
                handles.unattend_path,
                handles.driver_label,
                handles.driver,
                handles.reboot,
                handles.boot_label,
                handles.boot_mode,
                handles.pca_label,
                handles.pca_mode,
                handles.automation_export,
                handles.advanced,
                handles.refresh,
                handles.status,
                handles.primary,
            ])
            .chain(custom_install_mode_controls(handles))
        {
            let _ = ShowWindow(control, SW_HIDE);
        }
        if let Some(page) = &self.backup_page {
            page.show(false);
        }
        if let Some(page) = &self.download_page {
            page.show(false);
        }
        if let Some(page) = &self.easy_page {
            page.show(false);
        }
        if let Some(page) = &self.tools_page {
            page.show(false);
        }
        if let Some(page) = &self.hardware_page {
            page.show(false);
        }
        if let Some(page) = &self.about_page {
            page.show(false);
        }
        if let Some(page) = &mut self.progress_page {
            page.set_completion(ProgressCompletion::Generic);
            page.update(initial);
            page.show(true);
        }
        self.layout(hwnd);
        if redraw.is_some() {
            redraw::resume(hwnd, redraw);
        } else {
            let _ = InvalidateRect(hwnd, None, false);
        }
        let _ = SetTimer(hwnd, timer_id, 100, None);
    }

    #[cfg(feature = "non-elevated-tests")]
    pub(super) unsafe fn show_running_progress_preview(&mut self, hwnd: HWND) {
        // Reuse the production transition so the preview exercises the exact same visibility,
        // layout, font, theme and progress-painting path. No controller or worker is attached.
        self.enter_progress(hwnd, running_progress_preview_state(), INSTALL_TIMER_ID);
        // enter_progress normally attaches the controller polling timer. The preview has no
        // controller by design, so remove it before the message loop can dispatch a tick.
        let _ = KillTimer(hwnd, INSTALL_TIMER_ID);
    }

    #[cfg(feature = "non-elevated-tests")]
    pub(super) unsafe fn show_pe_maintenance_preview(
        &mut self,
        hwnd: HWND,
    ) -> windows::core::Result<()> {
        // Keep the toolbox visible behind the exact production dialog so the preview matches the
        // real button flow. This intentionally bypasses PeManager, BCD, BitLocker and restart
        // controllers; only the dialog's UI timer is active.
        self.select_page(hwnd, Page::Tools);
        let mut dialog = PeMaintenanceProgressDialog::create(hwnd)?;
        dialog.set_stage(crate::core::pe::PeMaintenanceProgress::CollectingBitLockerKeys);
        dialog.show_modeless();
        self.pe_maintenance_dialog = Some(dialog);
        let _ = SetTimer(
            hwnd,
            PE_MAINTENANCE_ANIMATION_TIMER_ID,
            PE_MAINTENANCE_ANIMATION_INTERVAL_MS,
            None,
        );
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
        Ok(())
    }

    pub(super) unsafe fn show_backup_progress(&mut self, hwnd: HWND, execution: BackupExecution) {
        self.backup_execution = Some(execution);
        self.enter_progress(
            hwnd,
            LongTaskProgress {
                title: crate::tr!("正在备份系统"),
                description: crate::tr!("正在创建系统镜像，请勿关闭程序。"),
                current_step: crate::tr!("正在准备备份任务..."),
                detail: String::new(),
                overall: ProgressValue::new(0, 100),
                step: ProgressValue::new(0, 100),
                status: ProgressStatus::Running,
                status_text: String::new(),
                cancellable: true,
            },
            BACKUP_TIMER_ID,
        );
    }

    pub(super) unsafe fn show_download_progress(&mut self, hwnd: HWND, worker: DownloadWorker) {
        self.download_worker = Some(worker);
        self.enter_progress(
            hwnd,
            LongTaskProgress {
                title: crate::tr!("正在下载"),
                description: crate::tr!("正在下载并验证所选文件，请勿关闭程序。"),
                current_step: crate::tr!("正在启动下载引擎..."),
                detail: String::new(),
                overall: ProgressValue::new(0, 100),
                step: ProgressValue::new(0, 100),
                status: ProgressStatus::Running,
                status_text: crate::tr!("准备中"),
                cancellable: true,
            },
            DOWNLOAD_TIMER_ID,
        );
    }

    pub(super) unsafe fn leave_progress(&mut self, hwnd: HWND) {
        self.leave_progress_to(hwnd, self.page);
    }

    pub(super) unsafe fn leave_progress_to(&mut self, hwnd: HWND, destination: Page) {
        // Returning from a full-window task used to show and move every child one by one.  The
        // intermediate states were visible as a short flash, especially on software-rendered or
        // remote desktops.  Suspend painting until the destination page has its final layout.
        let redraw = redraw::begin_page_transition(hwnd, "离开进度页");
        self.progress_visible = false;
        if let Some(page) = &self.progress_page {
            page.show(false);
        }
        if let Some(handles) = &self.handles {
            for control in handles.nav.into_iter().chain([
                handles.brand,
                handles.title,
                handles.description,
                handles.status,
            ]) {
                let _ = ShowWindow(control, SW_SHOW);
            }
        }
        self.select_page_impl(hwnd, destination, false);
        self.layout(hwnd);
        redraw::resume(hwnd, redraw);
    }

    pub(super) unsafe fn handle_progress_command(&mut self, hwnd: HWND, intent: ProgressIntent) {
        match intent {
            ProgressIntent::CancelRequested => {
                if let Some(execution) = &self.backup_execution {
                    execution.request_cancel();
                    if let Some(page) = &mut self.progress_page {
                        let mut state = page.state().clone();
                        state.status = ProgressStatus::Cancelling;
                        state.status_text = crate::tr!("正在请求取消，请等待当前安全点...");
                        state.cancellable = false;
                        page.update(state);
                    }
                } else if let Some(cancel) = &self.install_cancel {
                    cancel.store(true, Ordering::SeqCst);
                    if let Some(page) = &mut self.progress_page {
                        let mut state = page.state().clone();
                        state.status = ProgressStatus::Cancelling;
                        state.status_text = crate::tr!("正在等待当前安装阶段安全停止...");
                        state.cancellable = false;
                        page.update(state);
                    }
                } else if let Some(worker) = &self.download_worker {
                    let _ = worker.send(DownloadWorkerCommand::Cancel);
                    if let Some(page) = &mut self.progress_page {
                        let mut state = page.state().clone();
                        state.status = ProgressStatus::Cancelling;
                        state.status_text = crate::tr!("正在取消下载...");
                        state.cancellable = false;
                        page.update(state);
                    }
                }
            }
            ProgressIntent::RestartNow => {
                #[cfg(feature = "non-elevated-tests")]
                log::warn!("开发隔离构建拒绝执行重启");
                #[cfg(not(feature = "non-elevated-tests"))]
                crate::core::pe::PeManager::reboot();
            }
            ProgressIntent::ContinueDownloadedInstallation => match self.download_follow_up.take() {
                Some(
                    crate::core::native_download_controller::DownloadCompletion::OpenSystemImage(
                        path,
                    ),
                ) => {
                    self.leave_progress_to(hwnd, Page::Install);
                    self.load_image_path(hwnd, path);
                }
                Some(crate::core::native_download_controller::DownloadCompletion::RunDownloadedInstaller {
                    path,
                    silent_command,
                    requires_admin,
                }) => {
                    #[cfg(feature = "non-elevated-tests")]
                    {
                        let _ = (&silent_command, requires_admin);
                        log::warn!("开发隔离构建拒绝启动下载文件: {}", path.display());
                    }
                    #[cfg(not(feature = "non-elevated-tests"))]
                    if let Some(template) = silent_command {
                        let parsed = match lr_core::software_install::parse_silent_install_template(&template, &path) {
                            Ok(parsed) => parsed,
                            Err(error) => {
                                log::error!("静默安装命令无效: {error}");
                                self.leave_progress(hwnd);
                                return;
                            }
                        };
                        let program = match parsed.program {
                            lr_core::software_install::SilentInstallerProgram::DownloadedInstaller(program) => program,
                            lr_core::software_install::SilentInstallerProgram::WindowsInstaller => {
                                let Some(root) = std::env::var_os("SystemRoot") else {
                                    log::error!("无法解析 SystemRoot，不能启动 Windows Installer");
                                    self.leave_progress(hwnd);
                                    return;
                                };
                                PathBuf::from(root).join("System32").join("msiexec.exe")
                            }
                        };
                        let request = lr_core::command::CommandRequest::new(program).args(parsed.arguments);
                        match lr_core::command::CommandExecutor::execute(&lr_core::command::SystemCommandExecutor, &request) {
                                Ok(outcome) if outcome.succeeded() => {
                                log::info!("软件下载后的静默安装已完成 requires_admin={requires_admin}");
                            }
                            Ok(outcome) => {
                                log::error!(
                                    "软件下载后的静默安装失败 exit={:?} stderr={}",
                                    outcome.exit_code(),
                                    String::from_utf8_lossy(outcome.stderr()).trim()
                                );
                            }
                            Err(error) => log::error!("无法启动软件下载后的静默安装: {error}"),
                        }
                    } else {
                        let verb = wide("open");
                        let target = wide(&path);
                        let _ = ShellExecuteW(
                            hwnd,
                            PCWSTR(verb.as_ptr()),
                            PCWSTR(target.as_ptr()),
                            PCWSTR::null(),
                            PCWSTR::null(),
                            SW_SHOWNORMAL,
                        );
                    }
                    self.leave_progress(hwnd);
                }
                _ => self.leave_progress(hwnd),
            },
            ProgressIntent::Back
            | ProgressIntent::RestartLater
            | ProgressIntent::ReturnToDownloads => {
                self.download_follow_up = None;
                self.leave_progress(hwnd);
            }
        }
    }
}
