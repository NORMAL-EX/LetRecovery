use super::*;

const ID_PE_MAINTENANCE_SPINNER: u16 = 63_980;
const ID_PE_MAINTENANCE_STATUS: u16 = 63_981;

pub(super) fn pe_maintenance_status_message(
    stage: crate::core::pe::PeMaintenanceProgress,
) -> String {
    use crate::core::pe::PeMaintenanceProgress;
    match stage {
        PeMaintenanceProgress::LocatingPe => crate::tr!("正在查找本地 PE WIM…"),
        PeMaintenanceProgress::SnapshottingPe => {
            crate::tr!("正在复制 PE WIM 到一次性启动区…")
        }
        PeMaintenanceProgress::CollectingBitLockerKeys => {
            crate::tr!("正在获取可用的 BitLocker 恢复密钥…")
        }
        PeMaintenanceProgress::CreatingBootEntry => {
            crate::tr!("正在写入解锁材料并创建一次性 PE 启动项…")
        }
        PeMaintenanceProgress::SchedulingRestart => crate::tr!("正在安排系统重启…"),
        PeMaintenanceProgress::RestartScheduled => {
            crate::tr!("准备完成，系统即将重启进入 PE…")
        }
    }
}

pub(super) struct PeMaintenanceProgressDialog {
    pub(super) shell: DialogShell,
    pub(super) spinner: HWND,
    pub(super) status: HWND,
    pub(super) spinner_started: Instant,
    pub(super) running: bool,
}

impl PeMaintenanceProgressDialog {
    pub(super) unsafe fn create(owner: HWND) -> windows::core::Result<Self> {
        let mut shell = DialogShell::create(
            owner,
            DialogSpec {
                window_title: crate::tr!("正在进入 PE 维护环境"),
                title: crate::tr!("正在准备 PE 维护环境"),
                description: crate::tr!("正在创建一次性 PE 启动，完成后系统将自动重启。"),
                width: 500,
                height: 220,
                buttons: DialogButtons {
                    primary: crate::tr!("请稍候…"),
                    secondary: None,
                    cancel: None,
                },
            },
        )?;
        shell.fit_content_height(48);
        shell.set_primary_enabled(false);
        let content = shell.content();
        let spinner = child(
            content,
            w!("STATIC"),
            "",
            SS_OWNERDRAW_VALUE,
            ID_PE_MAINTENANCE_SPINNER,
        )?;
        let status = child(
            content,
            w!("STATIC"),
            &crate::tr!("正在查找本地 PE WIM…"),
            SS_CENTERIMAGE_VALUE,
            ID_PE_MAINTENANCE_STATUS,
        )?;
        let dialog = Self {
            shell,
            spinner,
            status,
            spinner_started: Instant::now(),
            running: true,
        };
        dialog.layout();
        Ok(dialog)
    }

    pub(super) unsafe fn show_modeless(&mut self) {
        self.layout();
        self.shell.show_modeless();
        self.layout();
    }

    pub(super) unsafe fn activate_if_visible(&self) -> bool {
        self.shell.activate_if_visible()
    }

    pub(super) unsafe fn animate(&mut self) {
        if !self.running {
            return;
        }
        let _ = InvalidateRect(self.spinner, None, false);
    }

    pub(super) unsafe fn draw_item(&self, item: &DRAWITEMSTRUCT, palette: theme::Palette) -> bool {
        if item.CtlID != u32::from(ID_PE_MAINTENANCE_SPINNER) {
            return false;
        }
        draw_indeterminate_ring(
            item.hDC,
            item.rcItem,
            self.spinner_started.elapsed().as_secs_f64(),
            palette,
        );
        true
    }

    pub(super) unsafe fn set_stage(&mut self, stage: crate::core::pe::PeMaintenanceProgress) {
        let message = pe_maintenance_status_message(stage);
        set_text(self.status, &message);
    }

    pub(super) unsafe fn set_error(&mut self, error: &str) {
        self.running = false;
        let _ = ShowWindow(self.spinner, SW_HIDE);
        set_text(self.status, &crate::tr!("准备 PE 维护环境失败：{}", error));
        self.shell.relocalize(
            &crate::tr!("无法进入 PE 维护环境"),
            &crate::tr!("无法进入 PE 维护环境"),
            &crate::tr!("PE 维护环境没有完成准备。请查看下方错误后重试。"),
            &crate::tr!("关闭"),
        );
        self.shell.set_primary_enabled(true);
        self.show_modeless();
    }

    pub(super) unsafe fn take_close(&mut self) -> bool {
        !self.running && self.shell.take_result().is_some()
    }

    pub(super) unsafe fn layout(&self) {
        let mut rect = RECT::default();
        let _ = GetClientRect(self.shell.content(), &mut rect);
        let width = (rect.right - rect.left).max(0);
        let height = (rect.bottom - rect.top).max(0);
        let dpi = GetDpiForWindow(self.shell.hwnd()).max(96);
        let spinner_size = ((16_i64 * i64::from(dpi) + 48) / 96) as i32;
        let gap = ((10_i64 * i64::from(dpi) + 48) / 96) as i32;
        let spinner_top = (height - spinner_size).max(0) / 2;
        let _ = MoveWindow(
            self.spinner,
            0,
            spinner_top,
            spinner_size,
            spinner_size,
            true,
        );
        let _ = MoveWindow(
            self.status,
            spinner_size + gap,
            0,
            (width - spinner_size - gap).max(0),
            height,
            true,
        );
    }
}

impl NativeWindow {
    pub(super) unsafe fn quick_partition_compound_pe_ready(&self) -> Result<(), String> {
        let pe = self.available_pe();
        let pe = pe
            .first()
            .ok_or_else(|| crate::tr!("没有可用的 PE 环境，无法扩容"))?;
        #[cfg(feature = "non-elevated-tests")]
        {
            let _ = pe;
            Err(crate::tr!("没有可用的 PE 环境，无法扩容"))
        }
        #[cfg(not(feature = "non-elevated-tests"))]
        {
            match crate::core::pe::PeManager::check_cached_pe(
                &pe.filename,
                pe.sha256.as_deref(),
                pe.md5.as_deref(),
            ) {
                Ok(lr_core::cached_artifact::CachedArtifactStatus::Ready { .. }) => Ok(()),
                Ok(lr_core::cached_artifact::CachedArtifactStatus::Missing) => {
                    Err(crate::tr!("所选 PE 文件不存在，请重新下载。"))
                }
                Err(error) => Err(crate::tr!("PE 文件不可用：{}", error)),
            }
        }
    }

    pub(super) fn finish_expand_write_task(&mut self) {
        if let Some(task) = self.write_task_gate.active() {
            if matches!(
                task.kind,
                WriteTaskKind::QuickPartitionCompound | WriteTaskKind::ExpandC
            ) {
                let _ = self.write_task_gate.finish(task);
            }
        }
    }

    pub(super) unsafe fn start_expand_c_execution(&mut self, _hwnd: HWND, request: ExpandCRequest) {
        if request.requires_unsupported_raw_move() {
            let message = crate::tr!(
                "这个扩容方案不受支持（只能使用相邻未分配空间，或移动紧挨在后面的一个 NTFS 数据分区）；未创建 PE 交接或启动项。"
            );
            if let Some(dialog) = &mut self.expand_c_dialog {
                dialog.set_error(message.clone());
            }
            if let Some(dialog) = &mut self.quick_partition_dialog {
                dialog.set_operation_error(message);
                dialog.show_modeless();
            }
            return;
        }
        let task = match self.write_task_gate.active() {
            Some(task)
                if matches!(
                    task.kind,
                    WriteTaskKind::QuickPartitionCompound | WriteTaskKind::ExpandC
                ) =>
            {
                task
            }
            Some(_) => {
                let message = crate::tr!("另一个写入任务正在执行，请等待其完成后再试。");
                if let Some(dialog) = &mut self.expand_c_dialog {
                    dialog.set_error(message.clone());
                }
                if let Some(dialog) = &mut self.quick_partition_dialog {
                    dialog.set_operation_error(message);
                }
                return;
            }
            None => self
                .write_task_gate
                .try_begin(WriteTaskKind::ExpandC)
                .expect("empty write-task gate must accept expand-C task"),
        };
        self.expand_from_quick_partition =
            self.quick_partition_dialog.is_some() && self.expand_c_dialog.is_none();
        let pe = self.available_pe();
        let Some(pe) = pe.first().cloned() else {
            if let Some(dialog) = &mut self.expand_c_dialog {
                dialog.set_error(crate::tr!("没有可用的 PE 环境，无法扩容"));
            }
            if self.expand_from_quick_partition {
                if let Some(dialog) = &mut self.quick_partition_dialog {
                    dialog.set_operation_error(crate::tr!("没有可用的 PE 环境，无法扩容"));
                }
            }
            let _ = self.write_task_gate.finish(task);
            return;
        };
        #[cfg(not(feature = "non-elevated-tests"))]
        match crate::core::pe::PeManager::check_cached_pe(
            &pe.filename,
            pe.sha256.as_deref(),
            pe.md5.as_deref(),
        ) {
            Ok(lr_core::cached_artifact::CachedArtifactStatus::Missing) => {
                let integrity = match lr_core::download_integrity::select_expected_hash(
                    pe.sha256.as_deref(),
                    pe.md5.as_deref(),
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        if let Some(dialog) = &mut self.expand_c_dialog {
                            dialog.set_error(crate::tr!("PE 校验配置无效：{}", error));
                        }
                        if self.expand_from_quick_partition {
                            if let Some(dialog) = &mut self.quick_partition_dialog {
                                dialog
                                    .set_operation_error(crate::tr!("PE 校验配置无效：{}", error));
                            }
                        }
                        let _ = self.write_task_gate.finish(task);
                        return;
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
                let mut download_started = false;
                match NativeDownloadExecutor::start(plan) {
                    Ok(worker) => {
                        download_started = true;
                        self.pending_expand_after_pe_download = Some(request);
                        if let Some(dialog) = &self.expand_c_dialog {
                            let _ = ShowWindow(dialog.shell.hwnd(), SW_HIDE);
                        }
                        self.show_download_progress(_hwnd, worker);
                    }
                    Err(error) => {
                        if let Some(dialog) = &mut self.expand_c_dialog {
                            dialog.set_error(crate::tr!("无法下载所需 PE 环境：{}", error));
                        }
                        if self.expand_from_quick_partition {
                            if let Some(dialog) = &mut self.quick_partition_dialog {
                                dialog.set_operation_error(crate::tr!(
                                    "无法下载所需 PE 环境：{}",
                                    error
                                ));
                            }
                        }
                    }
                }
                if !download_started {
                    let _ = self.write_task_gate.finish(task);
                }
                return;
            }
            Ok(lr_core::cached_artifact::CachedArtifactStatus::Ready { .. }) => {}
            Err(error) => {
                if let Some(dialog) = &mut self.expand_c_dialog {
                    dialog.set_error(crate::tr!("PE 文件不可用：{}", error));
                }
                if self.expand_from_quick_partition {
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.set_operation_error(crate::tr!("PE 文件不可用：{}", error));
                    }
                }
                let _ = self.write_task_gate.finish(task);
                return;
            }
        }
        let handoff = ExpandCHandoffRequest {
            target_partition: request.target_partition,
            expected_disk: request.expected_disk,
            expected_partition_number: request.expected_partition_number,
            target_size_mb: request.target_size_mb,
            use_maximum: request.use_maximum,
            analyzed_current_size_mb: request.analyzed_current_size_mb,
            analyzed_max_size_mb: request.analyzed_max_size_mb,
            analyzed_no_move_max_mb: request.analyzed_no_move_max_mb,
            strict_analysis_snapshot: request.strict_analysis_snapshot,
            borrow_from_left: request.borrow_from_left,
            donor_target_size_mb: request.donor_target_size_mb,
            requires_partition_move: request.requires_partition_move,
            expected_donor_partition_number: request.expected_donor_partition_number,
            expected_donor_offset_bytes: request.expected_donor_offset_bytes,
            expected_donor_size_bytes: request.expected_donor_size_bytes,
            expected_moved_partitions: request.expected_moved_partitions,
            minimum_free_mb: request.minimum_free_mb,
            wim_engine: self.app_config.wim_engine,
            pe,
        };
        self.feedback_prompt = None;
        log::info!("event=task.started operation=expand");
        match start_expand_c_handoff(handoff) {
            Ok(receiver) => {
                if let Some(dialog) = &mut self.expand_c_dialog {
                    dialog.set_executing(true, crate::tr!("正在准备扩容环境..."));
                }
                if self.expand_from_quick_partition {
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.set_operation_status(crate::tr!("正在准备扩容环境..."));
                    }
                }
                self.expand_c_execution = Some(receiver);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.expand_c_dialog {
                    dialog.set_error(error.to_string());
                }
                if self.expand_from_quick_partition {
                    if let Some(dialog) = &mut self.quick_partition_dialog {
                        dialog.set_operation_error(error.to_string());
                    }
                }
                let _ = self.write_task_gate.finish(task);
            }
        }
    }

    pub(super) unsafe fn start_pe_maintenance(&mut self, hwnd: HWND) {
        if self.is_pe_environment || !self.app_config.pe_maintenance_entry_enabled {
            log::warn!("拒绝未启用或 PE 环境中的维护入口请求");
            return;
        }
        if self
            .pe_maintenance_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.activate_if_visible())
        {
            return;
        }
        let Some(task) = self.write_task_gate.try_begin(WriteTaskKind::PeMaintenance) else {
            self.show_information(
                hwnd,
                crate::tr!("无法进入 PE 维护环境"),
                crate::tr!("另一个写入任务正在执行，请等待其完成后再试。"),
            );
            return;
        };
        let mut dialog = match PeMaintenanceProgressDialog::create(hwnd) {
            Ok(dialog) => dialog,
            Err(error) => {
                let _ = self.write_task_gate.finish(task);
                self.show_information(
                    hwnd,
                    crate::tr!("无法进入 PE 维护环境"),
                    crate::tr!("无法打开 PE 准备进度窗口：{}", error),
                );
                return;
            }
        };
        dialog.show_modeless();
        self.pe_maintenance_dialog = Some(dialog);
        let _ = SetTimer(
            hwnd,
            PE_MAINTENANCE_ANIMATION_TIMER_ID,
            PE_MAINTENANCE_ANIMATION_INTERVAL_MS,
            None,
        );
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
        let pe = maintenance_pe_from_catalogue(&self.pe_catalogue).or_else(|| {
            matches!(
                crate::core::pe::PeManager::find_cached_pe(
                    lr_core::branding::PE_WIM_NAME,
                    None,
                    None
                ),
                Ok(lr_core::cached_artifact::CachedArtifactPresence::Present { .. })
            )
            .then(|| OnlinePE {
                download_url: String::new(),
                display_name: "LetRecovery PE".to_owned(),
                filename: lr_core::branding::PE_WIM_NAME.to_owned(),
                md5: None,
                sha256: None,
            })
        });
        let Some(pe) = pe else {
            let _ = self.write_task_gate.finish(task);
            if let Some(dialog) = &mut self.pe_maintenance_dialog {
                dialog.set_error(&crate::tr!("没有可用的 PE 环境，请先在下载页面获取 PE。"));
            }
            return;
        };
        let language = self.app_config.language.clone();
        let sender = self.tool_worker_sender.clone();
        self.tool_background_jobs = self.tool_background_jobs.saturating_add(1);
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
        std::thread::spawn(move || {
            #[cfg(feature = "non-elevated-tests")]
            let result = {
                let _ = (&pe, &language);
                Err("PE maintenance boot is disabled in non-elevated test builds".to_owned())
            };
            #[cfg(not(feature = "non-elevated-tests"))]
            let result =
                crate::core::pe::enter_pe_maintenance_with_progress(&pe, &language, |stage| {
                    let _ = sender.send(ToolWorkerMessage::PeMaintenanceProgress { task, stage });
                })
                .map_err(|error| error.to_string());
            let _ = sender.send(ToolWorkerMessage::PeMaintenanceCompleted { task, result });
        });
    }
}
