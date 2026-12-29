use super::*;

impl NativeWindow {
    pub(super) fn scale(&self, value: i32) -> i32 {
        value * self.dpi as i32 / 96
    }

    pub(super) fn easy_mode_enabled(&self) -> bool {
        effective_easy_mode_enabled(self.app_config.easy_mode_enabled, self.is_pe_environment)
    }

    /// 关于页切换“使用模式”。小白模式沿用原来的简化安装界面；只有高级模式显示 WIM 引擎、
    /// 下载线程和自动化导出等少用的设置。设置立即生效，不需要重启。
    pub(super) unsafe fn apply_ui_mode(
        &mut self,
        hwnd: HWND,
        mode: crate::core::app_config::UiMode,
    ) {
        self.app_config.set_ui_mode(mode);
        let easy = mode == crate::core::app_config::UiMode::Beginner;
        if mode != crate::core::app_config::UiMode::Advanced
            && !self.custom_unattend_path.trim().is_empty()
        {
            // The custom answer-file controls exist only in Advanced mode. Hidden means unused:
            // drop the selection so the built-in unattend configuration applies again.
            self.clear_custom_unattend();
        }
        // Expert rows of the advanced-options page follow the mode immediately.
        self.update_advanced_install_context();
        self.update_unattend_controls_visibility();
        self.easy_controller.apply(EasyModeAction::SetEnabled(easy));
        if let Some(page) = &self.about_page {
            page.set_mode_state(mode, true);
        }
        if let Some(easy_page) = &mut self.easy_page {
            easy_page.update(&self.easy_controller.view());
            // 关于页仍是当前页：update 可能显示小白页的条件控件，这里立即恢复隐藏。
            easy_page.show(false);
        }
        if self.page == Page::About {
            if let Some(page) = &self.about_page {
                page.show(true);
            }
        }
        self.layout_page_switch_chrome(hwnd);
        self.relayout_navigation_for_current_mode(hwnd);
        // 模式切换会显示/隐藏关于页的多行控件；整页重绘一次，避免旧位置残留半个下拉框。
        let _ = RedrawWindow(
            hwnd,
            None,
            None,
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
    }

    /// Horizontal footer-status band (left inset and the command buttons' left edge).
    pub(super) fn footer_status_horizontal(
        &self,
        _hwnd: HWND,
        status_right_edge: i32,
    ) -> FooterStatusHorizontalLayout {
        footer_status_horizontal_layout(status_right_edge, self.dpi)
    }

    unsafe fn relayout_navigation_for_current_mode(&self, hwnd: HWND) {
        let Some(handles) = self.handles else {
            return;
        };
        let redraw = redraw::begin_page_transition(hwnd, "重排导航栏");
        let visibility = navigation_visibility(self.easy_mode_enabled(), self.progress_visible);
        for (index, control) in handles.nav.into_iter().enumerate() {
            let _ = ShowWindow(control, if visibility[index] { SW_SHOW } else { SW_HIDE });
        }
        self.layout(hwnd);
        for control in handles.nav {
            let _ = InvalidateRect(control, None, false);
        }
        if redraw.is_some() {
            redraw::resume_client(hwnd, redraw);
        } else {
            let _ = RedrawWindow(
                hwnd,
                None,
                None,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
        }
    }

    pub(super) unsafe fn set_footer_status(&self, text: &str) {
        let Some(handles) = self.handles else { return };
        set_text(handles.status, text);
        let _ = InvalidateRect(handles.status, None, false);
    }

    pub(super) fn install_page_content_visible(&self) -> bool {
        self.page == Page::Install
            && !self.easy_mode_enabled()
            && !self.advanced_visible
            && !self.progress_visible
    }

    pub(super) unsafe fn redraw_install_volume_layout_frame(
        &self,
        hwnd: HWND,
        row_visibility: Option<bool>,
    ) {
        let composed = redraw::suspend(hwnd);
        let redraw_was_suspended = composed.is_some();
        if redraw_was_suspended {
            // WM_SETREDRAW is never sent to the top-level window: it clears WS_VISIBLE, which lets clicks
            // fall through to the window behind and lets DWM drop the window for a frame.
        }
        if let (Some(handles), Some(visible)) = (self.handles, row_visibility) {
            let command = if visible { SW_SHOW } else { SW_HIDE };
            let _ = ShowWindow(handles.image_volume_label, command);
            let _ = ShowWindow(handles.image_volume, command);
        }
        self.layout(hwnd);
        if redraw_was_suspended {
            redraw::resume_client(hwnd, composed);
        } else {
            let _ = InvalidateRect(hwnd, None, false);
        }
    }

    /// Reveals or collapses the optional image-volume row with three deterministic linear frames.
    /// The row itself remains hidden while space is moving, so it cannot overlap the partition
    /// list; no focus, selection or business state is changed by this transition.
    pub(super) unsafe fn set_install_volume_row_visible(&mut self, hwnd: HWND, visible: bool) {
        let Some(_) = self.handles else {
            return;
        };
        let _ = KillTimer(hwnd, INSTALL_VOLUME_LAYOUT_TIMER_ID);
        let current_expansion = self
            .install_volume_layout_transition
            .map(InstallVolumeLayoutTransition::expansion)
            .unwrap_or(if self.install_volume_row_presented {
                34
            } else {
                0
            });
        let target_expansion = if visible { 34 } else { 0 };
        let can_animate = self.install_page_content_visible()
            && IsWindowVisible(hwnd).as_bool()
            && current_expansion != target_expansion;

        if !can_animate {
            self.install_volume_layout_transition = None;
            self.install_volume_row_presented = visible;
            self.redraw_install_volume_layout_frame(
                hwnd,
                Some(visible && self.install_page_content_visible()),
            );
            return;
        }

        // Keep the row itself out of the z-order while the reserved space moves. It is shown only
        // in the final atomic frame, preventing transient overlap and native ComboBox focus churn.
        self.install_volume_layout_transition = Some(InstallVolumeLayoutTransition::new(
            current_expansion,
            visible,
        ));
        self.redraw_install_volume_layout_frame(hwnd, Some(false));
        let _ = SetTimer(
            hwnd,
            INSTALL_VOLUME_LAYOUT_TIMER_ID,
            INSTALL_VOLUME_LAYOUT_TICK_MS,
            None,
        );
    }

    pub(super) unsafe fn advance_install_volume_layout(&mut self, hwnd: HWND) {
        let Some(mut transition) = self.install_volume_layout_transition else {
            let _ = KillTimer(hwnd, INSTALL_VOLUME_LAYOUT_TIMER_ID);
            return;
        };
        let complete = transition.advance();
        self.install_volume_layout_transition = Some(transition);
        if complete {
            let _ = KillTimer(hwnd, INSTALL_VOLUME_LAYOUT_TIMER_ID);
            self.install_volume_row_presented = transition.target != 0;
            self.install_volume_layout_transition = None;
            self.redraw_install_volume_layout_frame(
                hwnd,
                Some(self.install_volume_row_presented && self.install_page_content_visible()),
            );
        } else {
            self.redraw_install_volume_layout_frame(hwnd, None);
        }
    }

    pub(super) unsafe fn select_page(&mut self, hwnd: HWND, page: Page) {
        self.select_page_impl(hwnd, page, true);
    }

    /// A navigation click on the page that is already fully shown does nothing. Re-running the
    /// complete page switch for every repeated click re-laid out and repainted dozens of
    /// controls, which was visible as flicker.
    pub(super) unsafe fn navigate_to(&mut self, hwnd: HWND, page: Page) {
        if self.page == page && !self.advanced_visible && !self.progress_visible {
            return;
        }
        self.select_page(hwnd, page);
    }

    pub(super) unsafe fn select_page_impl(&mut self, hwnd: HWND, page: Page, manage_redraw: bool) {
        let Some(h) = self.handles else { return };
        self.synchronize_install_state(AdvancedStateBoundary::PageExit);
        // Navigation and advanced-page switches settle any in-flight three-frame transition. The
        // target is derived from the already accepted image inventory, never from focus/selection.
        let _ = KillTimer(hwnd, INSTALL_VOLUME_LAYOUT_TIMER_ID);
        self.install_volume_layout_transition = None;
        self.install_volume_row_presented = !self.image_volumes.is_empty();
        if page != Page::Hardware {
            let _ = KillTimer(hwnd, HARDWARE_COPY_TIMER_ID);
            self.hardware_copy_feedback.expire();
        }
        // A page switch changes the visibility and geometry of dozens of child windows.  Letting
        // every ShowWindow call paint immediately exposes intermediate layouts as flashes. Suspend
        // the visible top level and every descendant; WM_SETREDRAW is per HWND and freezing only
        // the parent does not stop a child common control from publishing its own intermediate DC.
        let redraw = manage_redraw
            .then(|| redraw::begin_page_transition(hwnd, "切换页面"))
            .flatten();
        if self.advanced_visible {
            if let Some(advanced) = &self.advanced_page {
                advanced.show(false);
            }
            self.advanced_visible = false;
        }
        self.page = page;
        let navigation_visibility =
            navigation_visibility(self.easy_mode_enabled(), self.progress_visible);
        for (index, control) in h.nav.into_iter().enumerate() {
            let visible = navigation_visibility[index];
            let _ = ShowWindow(control, if visible { SW_SHOW } else { SW_HIDE });
        }
        let (title, description, primary) = match page {
            Page::Install => (
                crate::tr!("系统安装"),
                crate::tr!("选择系统镜像、目标分区和安装选项。"),
                crate::tr!("开始安装"),
            ),
            Page::Backup => (
                crate::tr!("系统备份"),
                crate::tr!("选择源分区、保存位置和备份格式。"),
                crate::tr!("开始备份"),
            ),
            Page::Download => (
                crate::tr!("在线下载"),
                crate::tr!("下载 Windows 镜像、驱动和常用软件。"),
                crate::tr!("下载"),
            ),
            Page::Tools => (
                crate::tr!("工具箱"),
                crate::tr!("运行系统维护、修复和诊断工具。"),
                crate::tr!("打开"),
            ),
            Page::Hardware => (
                crate::tr!("系统与硬件信息"),
                crate::tr!("查看当前计算机的系统与硬件摘要。"),
                crate::tr!("复制信息"),
            ),
            Page::About => (
                crate::build_info::about_title(),
                crate::build_info::display_version(),
                crate::tr!("关闭"),
            ),
        };
        set_text(h.title, &title);
        set_text(h.description, &description);
        set_text(h.primary, &primary);
        set_text(h.automation_export, &crate::tr!("生成自动化"));
        set_text(
            h.advanced,
            &if page == Page::Hardware {
                crate::tr!("保存...")
            } else {
                crate::tr!("高级选项...")
            },
        );
        let _ = EnableWindow(h.primary, page != Page::Install);
        let easy_visible = page == Page::Install && self.easy_mode_enabled();
        let install_visible = page == Page::Install && !easy_visible;
        for control in [
            h.image_label,
            h.image_edit,
            h.browse,
            h.image_volume_label,
            h.image_volume,
            h.partitions_label,
            h.partitions,
            h.format,
            h.boot,
            h.unattend,
            h.unattend_browse,
            h.unattend_clear,
            h.unattend_path,
            h.driver_label,
            h.driver,
            h.reboot,
            h.boot_label,
            h.boot_mode,
        ]
        .into_iter()
        .chain(custom_install_mode_controls(&h))
        {
            let _ = ShowWindow(
                control,
                if install_visible {
                    SW_SHOW
                } else {
                    windows::Win32::UI::WindowsAndMessaging::SW_HIDE
                },
            );
        }
        let _ = ShowWindow(
            h.automation_export,
            if self.app_config.automation_export_visible()
                && (install_visible || page == Page::Backup)
            {
                SW_SHOW
            } else {
                windows::Win32::UI::WindowsAndMessaging::SW_HIDE
            },
        );
        let _ = ShowWindow(
            h.advanced,
            if install_visible || page == Page::Hardware {
                SW_SHOW
            } else {
                windows::Win32::UI::WindowsAndMessaging::SW_HIDE
            },
        );
        let _ = ShowWindow(
            h.refresh,
            if install_visible {
                SW_SHOW
            } else {
                windows::Win32::UI::WindowsAndMessaging::SW_HIDE
            },
        );
        self.update_unattend_controls_visibility();
        // PCA controls have stricter, image-dependent visibility than the rest of the install
        // page. Reapply that policy after every page switch instead of showing them wholesale.
        self.update_advanced_install_context();
        if install_visible && self.image_volumes.is_empty() {
            let _ = ShowWindow(h.image_volume_label, SW_HIDE);
            let _ = ShowWindow(h.image_volume, SW_HIDE);
        }
        if let Some(backup) = &self.backup_page {
            backup.show(page == Page::Backup);
        }
        if let Some(download) = &self.download_page {
            download.show(page == Page::Download);
        }
        if let Some(easy) = &self.easy_page {
            easy.show(easy_visible);
        }
        if let Some(tools) = &self.tools_page {
            tools.show(page == Page::Tools);
        }
        if let Some(hardware) = &self.hardware_page {
            hardware.show(page == Page::Hardware);
        }
        if let Some(about) = &self.about_page {
            about.show(page == Page::About);
        }
        let show_global_primary = !matches!(page, Page::Download | Page::Tools) && !easy_visible;
        let _ = ShowWindow(
            h.primary,
            if show_global_primary {
                SW_SHOW
            } else {
                windows::Win32::UI::WindowsAndMessaging::SW_HIDE
            },
        );
        match primary_state_refresh_for_page(page) {
            PrimaryStateRefresh::Install => self.update_install_primary_state(),
            PrimaryStateRefresh::Backup => self.update_backup_primary_state(),
            PrimaryStateRefresh::None => {}
        }
        // Firmware/boot-mode status is global machine state, so it remains visible on every page.
        // The install page may then replace the stable summary with its PCA-specific status.
        match footer_state_refresh_for_page(page) {
            FooterStateRefresh::Install => {
                self.update_system_status();
                self.update_pca_detection_status();
            }
            FooterStateRefresh::Status => self.update_system_status(),
        }
        // Hidden surfaces are intentionally not laid out during startup or resize. Arrange the
        // newly visible surface here before publishing the atomic page-switch frame; otherwise a
        // page first opened after startup still has its child HWNDs at their creation geometry.
        self.layout(hwnd);
        for nav in h.nav {
            let _ = InvalidateRect(nav, None, false);
        }
        if redraw.is_some() {
            redraw::resume_client(hwnd, redraw);
        } else if manage_redraw {
            let _ = InvalidateRect(hwnd, None, false);
        }
        redraw::ui_detail_dump_children(hwnd, "切换页面后可见子窗口");
    }

    pub(super) unsafe fn handle_primary_action(&mut self, hwnd: HWND) {
        match self.page {
            Page::Install => {
                // A server without Range support has not supplied any trustworthy per-volume
                // TOTALBYTES/HARDLINKBYTES yet. Download and inspect it locally before building or
                // confirming a full-disk/dual-boot plan; the opaque 80-GiB fallback is not a
                // download eligibility gate and must not reject an image that actually fits.
                if let Some(remote) = self.remote_image_download.clone().filter(|remote| {
                    remote_metadata_requires_download_before_plan(
                        remote.select_first_installable_after_download,
                    )
                }) {
                    let downloaded_path = remote.plan.save_directory.join(&remote.plan.filename);
                    match NativeDownloadExecutor::start(remote.plan) {
                        Ok(worker) => {
                            self.pending_remote_install = Some(PendingRemoteInstall {
                                intent: None,
                                expected_image: None,
                                downloaded_path,
                            });
                            self.show_download_progress(hwnd, worker);
                        }
                        Err(error) => {
                            if let Some(handles) = self.handles {
                                set_text(
                                    handles.status,
                                    &crate::tr!("无法启动镜像下载：{}", error),
                                );
                            }
                        }
                    }
                    return;
                }
                match self.prepare_custom_install_plan(hwnd) {
                    Ok(true) => {}
                    Ok(false) => return,
                    Err(error) => {
                        if let Some(handles) = self.handles {
                            set_text(handles.status, &error);
                        }
                        return;
                    }
                }
                match self.final_install_intent() {
                    Ok(intent) => {
                        if let Some(handles) = &self.handles {
                            set_text(
                                handles.status,
                                &crate::tr!("安装配置已通过安全校验，正在准备执行环境。"),
                            );
                        }
                        log::info!(
                            "原生安装意图已生成: mode={:?}, target={}, volume={}",
                            intent.mode,
                            intent.target_partition,
                            intent.volume_index
                        );
                        // 匿名安装量统计：开始安装时登记一次，与错误报告共用“关于”页开关。
                        crate::core::install_stats::begin_install(
                            if format!("{:?}", intent.mode).eq_ignore_ascii_case("ViaPe") {
                                "via_pe"
                            } else {
                                "direct"
                            },
                            self.is_pe_environment,
                            self.app_config.automatic_feedback_enabled(),
                        );
                        if let Some(remote) = self.remote_image_download.clone() {
                            let downloaded_path =
                                remote.plan.save_directory.join(&remote.plan.filename);
                            let selected = self.handles.and_then(|handles| {
                                let index = SendMessageW(
                                    handles.image_volume,
                                    0x0147,
                                    WPARAM(0),
                                    LPARAM(0),
                                )
                                .0;
                                self.image_volumes
                                    .get(usize::try_from(index).ok()?)
                                    .cloned()
                            });
                            let Some(expected_image) = selected else {
                                if let Some(handles) = self.handles {
                                    set_text(handles.status, &crate::tr!("请选择要安装的镜像卷。"));
                                }
                                return;
                            };
                            let select_first_installable_after_download =
                                remote.select_first_installable_after_download;
                            match NativeDownloadExecutor::start(remote.plan) {
                                Ok(worker) => {
                                    self.pending_remote_install = Some(PendingRemoteInstall {
                                        intent: Some(intent),
                                        expected_image: (!select_first_installable_after_download)
                                            .then_some(expected_image),
                                        downloaded_path,
                                    });
                                    self.show_download_progress(hwnd, worker);
                                }
                                Err(error) => {
                                    if let Some(handles) = self.handles {
                                        set_text(
                                            handles.status,
                                            &crate::tr!("无法启动镜像下载：{}", error),
                                        );
                                    }
                                }
                            }
                            return;
                        }
                        self.start_install_execution(hwnd, intent);
                    }
                    Err(error) => {
                        // The old build showed this only in the status bar, so support logs never
                        // explained why an installation did not start.
                        log::warn!("[INSTALL VALIDATION] 安装未开始: {error}");
                        if let Some(handles) = &self.handles {
                            set_text(handles.status, &error.to_string());
                        }
                    }
                }
            }
            Page::Backup => self.prepare_backup_from_page(hwnd),
            Page::Hardware => {
                if let Some(page) = &self.hardware_page {
                    if let Err(error) = clipboard_win::set_clipboard_string(&page.report_text()) {
                        log::warn!("复制硬件信息失败: {error}");
                    } else if let Some(handles) = self.handles {
                        self.hardware_copy_feedback.start();
                        set_text(handles.primary, &crate::tr!("已复制"));
                        let _ = KillTimer(hwnd, HARDWARE_COPY_TIMER_ID);
                        let _ = SetTimer(hwnd, HARDWARE_COPY_TIMER_ID, 3_000, None);
                        let _ = InvalidateRect(handles.primary, None, false);
                    }
                }
            }
            Page::About => PostQuitMessage(0),
            Page::Download | Page::Tools => {}
        }
    }
}
