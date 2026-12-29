use super::*;

impl NativeWindow {
    pub(super) unsafe fn handle_download_intent(&mut self, hwnd: HWND, intent: DownloadIntent) {
        match intent {
            DownloadIntent::SelectTab(tab) => {
                let category = match tab {
                    DownloadTab::SystemImage => ResourceCategory::SystemImage,
                    DownloadTab::Software => ResourceCategory::Software,
                };
                let _ = self
                    .download_controller
                    .apply_intent(ControllerIntent::SelectCategory(category));
                // Switching tabs moves both lists, refills them and repaints the gap between
                // them. Do it under the same cover as a page switch so the old and new list
                // contents never show one after the other (the right list flashed).
                let transition = redraw::begin_page_transition(hwnd, "切换下载标签");
                if let Some(page) = &mut self.download_page {
                    page.select_tab(tab);
                    page.replace_software_categories(
                        &self.download_controller.software_category_names(),
                        self.download_controller.selected_software_category(),
                    );
                    page.replace_rows(&self.download_controller.rows());
                    for button in page.tabs {
                        let _ = InvalidateRect(button, None, true);
                    }
                }
                redraw::resume_client(hwnd, transition);
                redraw::ui_detail_dump_children(hwnd, "下载页切换标签后可见子窗口");
            }
            DownloadIntent::BrowseSaveFolder => {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    if let Some(page) = &self.download_page {
                        set_text(page.save_path, &path.to_string_lossy());
                    }
                }
            }
            DownloadIntent::RefreshCatalogue => {
                if self.catalogue_messages.is_some() {
                    return;
                }
                let _ = self
                    .download_controller
                    .apply_intent(ControllerIntent::RefreshCatalogue);
                if let Some(page) = &self.download_page {
                    page.set_status(&catalogue_status_message(self.download_controller.state()));
                }
                #[cfg(feature = "non-elevated-tests")]
                {
                    let message = crate::tr!("开发预览构建不会发起网络请求。");
                    self.download_controller.fail_refresh(message);
                    if let Some(page) = &self.download_page {
                        page.set_status(&catalogue_status_message(
                            self.download_controller.state(),
                        ));
                    }
                }
                #[cfg(not(feature = "non-elevated-tests"))]
                {
                    let (sender, receiver) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let _ = sender
                            .send(crate::download::server_config::RemoteConfig::load_from_server());
                    });
                    self.catalogue_messages = Some(receiver);
                    let _ = SetTimer(hwnd, CATALOGUE_TIMER_ID, 100, None);
                }
            }
            DownloadIntent::DownloadSelected | DownloadIntent::InstallSelected => {
                let Some(page) = &self.download_page else {
                    return;
                };
                if let Some(index) = page.selected_resource() {
                    let _ = self
                        .download_controller
                        .apply_intent(ControllerIntent::SelectResource(index));
                }
                let action = if intent == DownloadIntent::DownloadSelected {
                    DownloadAction::Download
                } else {
                    DownloadAction::InstallAfterDownload
                };
                let architecture = if self
                    .config
                    .system_info
                    .as_ref()
                    .is_some_and(|info| !info.is_64bit)
                {
                    SoftwareArchitecture::X86
                } else {
                    SoftwareArchitecture::X64
                };
                match self.download_controller.plan_selected(
                    action,
                    get_text(page.save_path),
                    architecture,
                    self.app_config.allow_insecure_http_downloads,
                    self.app_config.download_threads,
                ) {
                    Ok(plan) => {
                        log::info!(
                            "原生下载计划已生成: file={}, destination={}",
                            plan.filename,
                            plan.save_directory.display()
                        );
                        if intent == DownloadIntent::InstallSelected
                            && self.download_controller.category() == ResourceCategory::SystemImage
                            && std::path::Path::new(&plan.filename)
                                .extension()
                                .and_then(|extension| extension.to_str())
                                .is_some_and(|extension| {
                                    matches!(
                                        extension.to_ascii_lowercase().as_str(),
                                        "wim" | "esd" | "iso"
                                    )
                                })
                        {
                            self.select_page(hwnd, Page::Install);
                            self.load_remote_image_url(
                                hwnd,
                                RemoteImageDownload {
                                    plan,
                                    // The plan came verbatim from the fixed HTTPS catalogue and
                                    // already passed the controller's scoped legacy-HTTP policy.
                                    allow_insecure_http: true,
                                    select_first_installable_after_download: false,
                                },
                            );
                            return;
                        }
                        match NativeDownloadExecutor::start(plan) {
                            Ok(worker) => self.show_download_progress(hwnd, worker),
                            Err(error) => page.set_status(&crate::tr!("无法启动下载：{}", error)),
                        }
                    }
                    Err(error) => page.set_status(&crate::tr!("无法创建下载任务：{}", error)),
                }
            }
        }
    }

    pub(super) unsafe fn handle_easy_mode_command(&mut self, hwnd: HWND, command: EasyModeCommand) {
        let Some(page) = &self.easy_page else { return };
        match command {
            EasyModeCommand::ToggleEnabled => {
                let enabled = page.enabled_value();
                self.easy_controller
                    .apply(EasyModeAction::SetEnabled(enabled));
                self.app_config.set_easy_mode(enabled);
                self.select_page(hwnd, Page::Install);
            }
            EasyModeCommand::DismissSettingsTip => {
                self.easy_controller
                    .apply(EasyModeAction::DismissSettingsTip);
                self.app_config.dismiss_easy_mode_settings_tip();
            }
            EasyModeCommand::SelectSystem => {
                if let Some(index) = page.selected_system() {
                    self.easy_controller
                        .apply(EasyModeAction::SelectSystem(index));
                }
            }
            EasyModeCommand::SelectVolume => {
                if let Some(index) = page.selected_volume() {
                    self.easy_controller
                        .apply(EasyModeAction::SelectVolume(index));
                }
            }
            EasyModeCommand::StartInstall => {
                let system_partition = self
                    .partitions
                    .iter()
                    .find(|partition| partition.is_system_partition)
                    .map(|partition| EasyInstallTarget {
                        partition: partition.letter.clone(),
                        disk_number: partition.disk_number,
                        partition_number: partition.partition_number,
                        total_size_mb: partition.total_size_mb,
                        disk_size_bytes: partition.disk_size_bytes,
                        partition_offset_bytes: partition.partition_offset_bytes,
                        partition_size_bytes: partition.partition_size_bytes,
                        stable_identity: partition.stable_identity,
                    });
                let download_directory = dirs::download_dir()
                    .unwrap_or_else(|| std::env::temp_dir().join("LetRecovery"));
                match self.easy_controller.start_install_intent(
                    system_partition,
                    &download_directory,
                    std::env::var("USERNAME").ok().as_deref(),
                ) {
                    Ok(intent) => {
                        let target = intent.system_partition.partition.as_str();
                        let spec = DialogSpec {
                            window_title: crate::tr!("确认重装系统"),
                            title: crate::tr!("确认重装系统"),
                            description: crate::tr!(
                                "系统：{}\r\n目标分区：{}\r\n镜像卷：{}\r\n\r\n继续后将先下载并校验镜像，随后进入安装流程。目标分区的数据可能被清除。",
                                intent.system_name,
                                target,
                                intent.volume_number
                            ),
                            width: 640,
                            height: 340,
                            buttons: DialogButtons {
                                primary: crate::tr!("确认安装"),
                                secondary: None,
                                cancel: Some(crate::tr!("取消")),
                            },
                        };
                        let confirmed = DialogShell::create(hwnd, spec)
                            .map(|mut dialog| dialog.show_modal() == DialogResult::Primary)
                            .unwrap_or(false);
                        if !confirmed {
                            return;
                        }
                        let url = match lr_core::download_integrity::validate_download_url(
                            &intent.download_url,
                            // Easy-mode entries are loaded only from LetRecovery's fixed HTTPS
                            // service. That service still publishes historical Microsoft HTTP
                            // payload URLs, so give those verbatim catalogue entries the same
                            // scoped compatibility exception as the normal download controller.
                            true,
                        ) {
                            Ok(url) => url.into_string(),
                            Err(error) => {
                                log::error!("简易模式下载 URL 无效: {error}");
                                return;
                            }
                        };
                        if let Err(error) = lr_core::download_integrity::validate_download_filename(
                            &intent.filename,
                        ) {
                            log::error!("简易模式下载文件名无效: {error}");
                            return;
                        }
                        let integrity =
                            match lr_core::download_integrity::select_expected_hash(None, None) {
                                Ok(value) => value,
                                Err(error) => {
                                    log::error!("简易模式完整性元数据无效: {error}");
                                    return;
                                }
                            };
                        let plan = crate::core::native_download_controller::DownloadPlan {
                            url,
                            save_directory: intent.download_directory.clone(),
                            filename: intent.filename.clone(),
                            integrity,
                            completion: crate::core::native_download_controller::DownloadCompletion::OpenSystemImage(intent.download_path.clone()),
                            download_threads: self.app_config.download_threads,
                        };
                        match NativeDownloadExecutor::start(plan) {
                            Ok(worker) => {
                                self.pending_easy_install = Some(intent);
                                self.show_download_progress(hwnd, worker);
                            }
                            Err(error) => log::error!("无法启动简易模式下载: {error}"),
                        }
                    }
                    Err(error) => log::warn!("简易模式输入不完整: {error}"),
                }
            }
        }
        let easy_mode_enabled = self.easy_mode_enabled();
        if let Some(page) = &mut self.easy_page {
            page.update(&self.easy_controller.view());
            if self.page != Page::Install
                || !easy_mode_enabled
                || self.advanced_visible
                || self.progress_visible
            {
                page.show(false);
            }
        }
    }

    pub(super) unsafe fn poll_download_messages(&mut self, hwnd: HWND) {
        let mut messages = Vec::new();
        let mut disconnected = false;
        if let Some(worker) = &self.download_worker {
            loop {
                match worker.try_recv() {
                    Ok(message) => messages.push(message),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if messages.is_empty() && !disconnected {
            return;
        }

        // A worker can publish several progress snapshots before the 100 ms UI timer fires. Apply
        // them to one in-memory snapshot and repaint once, instead of erasing/repainting every
        // STATIC and owner-drawn bar for each queued message.
        let Some(page) = &self.progress_page else {
            return;
        };
        let mut state = page.state().clone();
        let mut terminal = false;
        let mut completion = None;
        let mut follow_up_result = None;
        let mut easy_install = None;
        let mut remote_install = None;
        let mut pe_install = None;
        let mut pe_backup = None;
        let mut pe_expand = None;
        for message in messages {
            if terminal {
                break;
            }
            match message {
                DownloadWorkerMessage::Starting => {
                    state.current_step = crate::tr!("正在连接下载服务器...");
                    state.status_text = crate::tr!("正在下载");
                }
                DownloadWorkerMessage::Progress {
                    completed_bytes,
                    total_bytes,
                    bytes_per_second,
                    paused,
                    ..
                } => {
                    state.overall = ProgressValue::new(completed_bytes, total_bytes);
                    state.step = state.overall;
                    state.current_step = if paused {
                        crate::tr!("下载已暂停")
                    } else {
                        crate::tr!("正在下载")
                    };
                    state.detail = crate::tr!(
                        "速度：{} MB/s",
                        format_args!("{:.1}", bytes_per_second as f64 / 1_048_576.0)
                    );
                }
                DownloadWorkerMessage::Verifying { algorithm } => {
                    state.current_step = crate::tr!("正在验证下载文件...");
                    state.detail = crate::tr!("校验算法：{}", format_args!("{algorithm:?}"));
                    state.cancellable = false;
                }
                DownloadWorkerMessage::Completed {
                    path,
                    integrity,
                    follow_up,
                } => {
                    state.overall = ProgressValue::new(100, 100);
                    state.step = state.overall;
                    state.status = ProgressStatus::Succeeded;
                    state.cancellable = false;
                    state.current_step = match integrity {
                        crate::core::native_download_executor::IntegrityOutcome::Passed(_) => {
                            crate::tr!("下载和完整性验证已完成")
                        }
                        crate::core::native_download_executor::IntegrityOutcome::NotProvided => {
                            crate::tr!("未提供文件校验值，已跳过完整性校验")
                        }
                    };
                    state.detail = path.display().to_string();
                    state.status_text = match &follow_up {
                            crate::core::native_download_controller::DownloadCompletion::None => {
                                crate::tr!("下载已完成，可返回在线下载页面。")
                            }
                            crate::core::native_download_controller::DownloadCompletion::OpenSystemImage(_) => {
                                crate::tr!("下载已完成，可继续选择安装目标。")
                            }
                            crate::core::native_download_controller::DownloadCompletion::RunDownloadedInstaller { silent_command, .. } => {
                                if silent_command.is_some() {
                                    crate::tr!("下载已完成，可继续静默安装。")
                                } else {
                                    crate::tr!("下载已完成，可继续打开文件。")
                                }
                            }
                        };
                    completion = Some(
                        if matches!(
                            follow_up,
                            crate::core::native_download_controller::DownloadCompletion::None
                        ) {
                            DownloadCompletionAction::ReturnToDownloads
                        } else {
                            DownloadCompletionAction::ContinueInstallation
                        },
                    );
                    follow_up_result = Some(follow_up);
                    easy_install = self.pending_easy_install.take();
                    remote_install = self.pending_remote_install.take();
                    pe_install = self.pending_install_after_pe_download.take();
                    pe_backup = self.pending_backup_after_pe_download.take();
                    pe_expand = self.pending_expand_after_pe_download.take();
                    terminal = true;
                }
                DownloadWorkerMessage::Cancelled => {
                    if self.pending_expand_after_pe_download.is_some() {
                        self.finish_expand_write_task();
                    }
                    self.pending_easy_install = None;
                    self.pending_remote_install = None;
                    self.pending_install_after_pe_download = None;
                    self.pending_backup_after_pe_download = None;
                    self.pending_expand_after_pe_download = None;
                    self.download_follow_up = None;
                    state.status = ProgressStatus::Cancelled;
                    state.cancellable = false;
                    state.current_step = crate::tr!("下载已取消");
                    state.status_text = crate::tr!("未执行下载后的安装或打开操作。");
                    terminal = true;
                }
                DownloadWorkerMessage::Failed(error) => {
                    if self.pending_expand_after_pe_download.is_some() {
                        self.finish_expand_write_task();
                    }
                    self.pending_easy_install = None;
                    self.pending_remote_install = None;
                    self.pending_install_after_pe_download = None;
                    self.pending_backup_after_pe_download = None;
                    self.pending_expand_after_pe_download = None;
                    self.download_follow_up = None;
                    log::warn!(
                        "原生下载失败: stage={:?}, detail={}",
                        error.stage,
                        error.message
                    );
                    state.status = ProgressStatus::Failed;
                    state.cancellable = false;
                    state.current_step = crate::tr!("下载失败");
                    state.detail = download_failure_message(&error);
                    state.status_text = crate::tr!("未执行下载后的安装或打开操作。");
                    terminal = true;
                }
            }
        }
        if disconnected && !terminal {
            if self.pending_expand_after_pe_download.is_some() {
                self.finish_expand_write_task();
            }
            self.pending_easy_install = None;
            self.pending_remote_install = None;
            self.pending_install_after_pe_download = None;
            self.pending_backup_after_pe_download = None;
            self.pending_expand_after_pe_download = None;
            self.download_follow_up = None;
            state.status = ProgressStatus::Failed;
            state.current_step = crate::tr!("下载任务异常结束");
            state.detail = crate::tr!("下载工作线程未返回完成状态，请刷新资源后重试。");
            state.status_text = crate::tr!("未执行下载后的安装或打开操作。");
            state.cancellable = false;
            terminal = true;
        }
        let composed = if terminal {
            redraw::begin_page_transition(hwnd, "下载状态切换")
        } else {
            None
        };
        let terminal_redraw_suspended = composed.is_some();
        if terminal_redraw_suspended {
            // WM_SETREDRAW is never sent to the top-level window: it clears WS_VISIBLE, which lets clicks
            // fall through to the window behind and lets DWM drop the window for a frame.
        }
        if let Some(page) = &mut self.progress_page {
            if let Some(completion) = completion {
                page.set_completion(ProgressCompletion::Download(completion));
            }
            page.update(state);
        }
        if terminal {
            self.download_follow_up = follow_up_result;
            self.download_worker = None;
            let _ = KillTimer(hwnd, DOWNLOAD_TIMER_ID);
            // The terminal command set differs from the running Cancel button. Re-layout before a
            // single child redraw so the newly shown Return/Continue button never appears at 0,0.
            self.layout(hwnd);
            if terminal_redraw_suspended {
                // See above: the top-level window was never frozen, so there is nothing to thaw.
            }
            redraw::resume_client(hwnd, composed);
        }
        if let Some(intent) = easy_install {
            self.start_easy_install_after_download(hwnd, intent);
        } else if let Some(pending) = remote_install {
            self.start_remote_install_after_download(hwnd, pending);
        } else if let Some(intent) = pe_install {
            self.start_install_execution(hwnd, intent);
        } else if pe_backup.is_some() {
            self.prepare_backup_from_page(hwnd);
        } else if let Some(request) = pe_expand {
            self.leave_progress(hwnd);
            if let Some(dialog) = &mut self.expand_c_dialog {
                dialog.show_modeless();
            }
            self.start_expand_c_execution(hwnd, request);
        }
    }

    unsafe fn start_remote_install_after_download(
        &mut self,
        hwnd: HWND,
        pending: PendingRemoteInstall,
    ) {
        let inspected = match crate::core::native_image_source::inspect_image_source(
            &pending.downloaded_path,
        ) {
            Ok(source) => source,
            Err(error) => {
                self.fail_remote_install_after_download(error.to_string());
                return;
            }
        };
        let crate::core::native_image_source::InspectedImageSource::WimFamily {
            effective_image_path,
            volumes,
            mounted_iso,
            ..
        } = inspected
        else {
            discard_stale_inspected_source(inspected);
            self.fail_remote_install_after_download(crate::tr!(
                "下载完成的文件不是可用的 WIM、ESD 或 Windows 安装 ISO。"
            ));
            return;
        };
        let installable_volumes = volumes
            .into_iter()
            .filter(is_installable_image)
            .collect::<Vec<_>>();
        let select_first_installable = pending.expected_image.is_none();
        let selected_position = select_downloaded_installable_position(
            &installable_volumes,
            pending.expected_image.as_ref(),
        );
        let Some(selected_position) = selected_position else {
            if let Some(path) = mounted_iso.as_ref() {
                let _ = crate::core::iso::IsoMounter::unmount_iso_by_path(&path.to_string_lossy());
            }
            let detail = if pending.expected_image.is_some() {
                crate::tr!("下载后的镜像中已找不到先前选择的安装卷。")
            } else {
                crate::tr!("下载后的镜像中没有明确可安装的 Windows 分卷。")
            };
            self.fail_remote_install_after_download(detail);
            return;
        };
        let actual = installable_volumes[selected_position].clone();
        if pending
            .expected_image
            .as_ref()
            .is_some_and(|expected| !remote_image_identity_matches(expected, &actual))
        {
            if let Some(path) = mounted_iso.as_ref() {
                let _ = crate::core::iso::IsoMounter::unmount_iso_by_path(&path.to_string_lossy());
            }
            self.fail_remote_install_after_download(crate::tr!(
                "下载后的镜像卷信息与下载前读取的元数据不一致，已停止安装。"
            ));
            return;
        }
        let capacity_requirement_changed = pending
            .expected_image
            .as_ref()
            .is_some_and(|expected| remote_image_capacity_requirement_changed(expected, &actual));
        let custom_plan_needs_reconfirmation = capacity_requirement_changed
            && pending.intent.as_ref().is_some_and(|intent| {
                intent.options.custom_install_plan.mode()
                    != lr_core::custom_install::CustomInstallMode::ReinstallPartition
            });
        let effective_image_text = effective_image_path.to_string_lossy().into_owned();
        let image_backing_path = mounted_iso
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut intent = pending.intent;
        if let Some(intent) = intent.as_mut() {
            intent.image_path.clone_from(&effective_image_text);
            intent.volume_index = actual.index;
            intent.image_backing_path.clone_from(&image_backing_path);
        }
        if let Some(handles) = self.handles {
            self.image_edit_programmatic_change = true;
            set_text(handles.image_edit, &effective_image_text);
            self.image_edit_programmatic_change = false;
            self.image_volumes = installable_volumes;
            let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
            for volume in &self.image_volumes {
                let label = wide(&volume.name);
                let _ = SendMessageW(
                    handles.image_volume,
                    0x0143,
                    WPARAM(0),
                    LPARAM(label.as_ptr() as isize),
                );
            }
            let _ = SendMessageW(
                handles.image_volume,
                0x014E,
                WPARAM(selected_position),
                LPARAM(0),
            );
        }
        self.effective_image_path = Some(effective_image_text);
        self.xp_i386_source = None;
        self.mounted_iso = mounted_iso;
        self.source_has_unattend = false;
        self.refresh_source_unattend();
        self.update_unattend_conflict();
        self.update_storage_driver_default();
        self.update_advanced_install_context();
        self.download_follow_up = None;
        self.remote_image_download = None;
        self.leave_progress_to(hwnd, Page::Install);
        if select_first_installable || custom_plan_needs_reconfirmation || intent.is_none() {
            self.request_pca_target_detection(hwnd);
            self.update_pca_detection_status();
            self.update_install_primary_state();
            if let Some(handles) = self.handles {
                set_text(
                    handles.status,
                    &if custom_plan_needs_reconfirmation {
                        crate::tr!(
                            "下载完成，已按本地镜像的实际展开容量刷新安装计划；请确认后再次点击安装。"
                        )
                    } else {
                        crate::tr!("下载完成，已默认选择第一个可安装分卷；请确认后再次点击安装。")
                    },
                );
            }
            return;
        }
        self.start_install_execution(
            hwnd,
            intent.expect("a metadata-confirmed remote install keeps its validated intent"),
        );
    }

    unsafe fn fail_remote_install_after_download(&mut self, detail: String) {
        self.download_follow_up = None;
        if let Some(page) = &mut self.progress_page {
            let mut state = page.state().clone();
            state.status = ProgressStatus::Failed;
            state.current_step = crate::tr!("无法继续系统安装");
            state.detail = detail;
            state.status_text = crate::tr!("镜像已下载，但安装前一致性检查未通过。");
            page.update(state);
        }
    }

    unsafe fn start_easy_install_after_download(
        &mut self,
        hwnd: HWND,
        intent: crate::core::native_easy_mode_controller::StartEasyInstallIntent,
    ) {
        let inspected =
            match crate::core::native_image_source::inspect_image_source(&intent.download_path) {
                Ok(source) => source,
                Err(error) => {
                    self.fail_easy_install_after_download(error.to_string());
                    return;
                }
            };
        let (effective_image_path, selected_image, mounted_iso) =
            match inspected {
                crate::core::native_image_source::InspectedImageSource::WimFamily {
                    effective_image_path,
                    volumes,
                    mounted_iso,
                    ..
                } => {
                    let Some(volume) = volumes.iter().find(|volume| {
                        volume.index == intent.volume_number && is_installable_image(volume)
                    }) else {
                        if let Some(path) = mounted_iso {
                            let _ = crate::core::iso::IsoMounter::unmount_iso_by_path(
                                &path.to_string_lossy(),
                            );
                        }
                        self.fail_easy_install_after_download(crate::tr!(
                            "下载的系统镜像中不存在配置指定的可安装卷，请刷新在线资源后重试。"
                        ));
                        return;
                    };
                    let has_remote_identity = intent.expected_major_version.is_some()
                        || intent.expected_minor_version.is_some()
                        || intent.expected_build.is_some()
                        || intent.expected_architecture.is_some()
                        || intent.expected_installation_type.is_some();
                    let remote_identity_matches =
                        intent
                            .expected_major_version
                            .is_none_or(|expected| volume.major_version == Some(expected))
                            && intent
                                .expected_minor_version
                                .is_none_or(|expected| volume.minor_version == Some(expected))
                            && intent
                                .expected_build
                                .is_none_or(|expected| volume.build == Some(expected))
                            && intent
                                .expected_architecture
                                .is_none_or(|expected| volume.architecture == Some(expected))
                            && intent.expected_installation_type.as_deref().is_none_or(
                                |expected| expected.eq_ignore_ascii_case(&volume.installation_type),
                            );
                    if has_remote_identity && !remote_identity_matches {
                        if let Some(path) = mounted_iso {
                            let _ = crate::core::iso::IsoMounter::unmount_iso_by_path(
                                &path.to_string_lossy(),
                            );
                        }
                        self.fail_easy_install_after_download(crate::tr!(
                            "下载后的镜像卷信息与下载前读取的元数据不一致，已停止安装。"
                        ));
                        return;
                    }
                    (
                        effective_image_path,
                        SelectedImageMetadata {
                            volume_index: volume.index,
                            major_version: volume.major_version,
                            minor_version: volume.minor_version,
                            build: volume.build,
                            architecture: volume.architecture,
                        },
                        mounted_iso,
                    )
                }
                other => {
                    discard_stale_inspected_source(other);
                    self.fail_easy_install_after_download(crate::tr!(
                        "下载完成的文件不是可用的 WIM、ESD 或 SWM 系统镜像。"
                    ));
                    return;
                }
            };
        if self.mounted_iso != mounted_iso {
            if let Some(previous) = self.mounted_iso.take() {
                let _ =
                    crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy());
            }
            self.mounted_iso = mounted_iso;
        }
        if !self.refresh_partitions() {
            self.fail_easy_install_after_download(crate::tr!(
                "下载完成后无法重新读取目标分区，已停止安装。"
            ));
            return;
        }
        let target = self
            .partitions
            .iter()
            .find(|partition| {
                intent.system_partition.matches_current(&EasyInstallTarget {
                    partition: partition.letter.clone(),
                    disk_number: partition.disk_number,
                    partition_number: partition.partition_number,
                    total_size_mb: partition.total_size_mb,
                    disk_size_bytes: partition.disk_size_bytes,
                    partition_offset_bytes: partition.partition_offset_bytes,
                    partition_size_bytes: partition.partition_size_bytes,
                    stable_identity: partition.stable_identity,
                })
            })
            .map(|partition| InstallTarget {
                partition: partition.letter.clone(),
                disk_number: partition.disk_number,
                partition_number: partition.partition_number,
                disk_size_bytes: partition.disk_size_bytes,
                partition_offset_bytes: partition.partition_offset_bytes,
                partition_size_bytes: partition.partition_size_bytes,
                stable_identity: partition.stable_identity,
                disk_bus_type: partition.disk_number.and_then(|disk_number| {
                    cached_disk_bus_type(disk_number, "[EASY INSTALL TARGET]")
                }),
                style: partition.partition_style,
                is_current_system: partition.is_system_partition,
                has_windows: partition.has_windows,
            });
        if target.is_none() {
            self.fail_easy_install_after_download(crate::tr!(
                "下载期间安装目标的磁盘、分区或容量发生变化，请重新选择后再试。"
            ));
            return;
        }
        let pe = self.available_pe();
        let state = NativeInstallState {
            image_path: effective_image_path.to_string_lossy().into_owned(),
            image_backing_path: self
                .mounted_iso
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            image_ready: true,
            selected_image: Some(selected_image),
            xp_i386_source: None,
            target,
            is_pe_environment: crate::core::disk::DiskManager::is_pe_environment(),
            pe_available: !pe.is_empty(),
            custom_unattend_path: String::new(),
            custom_unattend_error: None,
            partition_refresh_pending: false,
            partition_refresh_error: None,
            pca_detection_pending: false,
            pca_selection_error: None,
            advanced_options_enabled: false,
            prefs: intent.prefs,
        };
        match state.start_intent() {
            Ok(mut install) => {
                // Production builds always return false here.  The ci-automation build accepts
                // only the exact session-shaped opt-in set by the disposable-VM interactive
                // runner, so first logon can publish a terminal state before evidence collection.
                install.options.automation_shutdown_on_terminal =
                    ci_easy_mode_shutdown_on_terminal();
                self.start_install_execution(hwnd, install);
            }
            Err(error) => {
                if let Some(page) = &mut self.progress_page {
                    let mut state = page.state().clone();
                    state.status = ProgressStatus::Failed;
                    state.current_step = crate::tr!("无法开始一键安装");
                    state.detail = error.to_string();
                    state.status_text = crate::tr!("下载已完成，但安装前安全检查未通过。");
                    page.update(state);
                }
            }
        }
    }

    unsafe fn fail_easy_install_after_download(&mut self, detail: String) {
        if let Some(page) = &mut self.progress_page {
            let mut state = page.state().clone();
            state.status = ProgressStatus::Failed;
            state.current_step = crate::tr!("无法开始一键安装");
            state.detail = detail;
            state.status_text = crate::tr!("下载已完成，但安装前安全检查未通过。");
            page.update(state);
        }
    }
}
