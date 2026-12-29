use super::*;

pub(super) unsafe fn is_non_click_button_notification(source: HWND, notification: u16) -> bool {
    if source.0.is_null() || notification == BN_CLICKED as u16 {
        return false;
    }
    let mut class_name = [0u16; 32];
    let length = GetClassNameW(source, &mut class_name);
    length > 0
        && String::from_utf16_lossy(&class_name[..length as usize]).eq_ignore_ascii_case("Button")
}

unsafe fn control_has_class(control: HWND, expected: &str) -> bool {
    if control.0.is_null() {
        return false;
    }
    let mut class_name = [0u16; 32];
    let length = GetClassNameW(control, &mut class_name);
    length > 0
        && String::from_utf16_lossy(&class_name[..length as usize]).eq_ignore_ascii_case(expected)
}

pub(super) unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
    }
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut NativeWindow;
    let state = state_ptr.as_mut();
    match message {
        WM_CREATE => {
            if let Some(state) = state {
                if let Err(error) = state.create_children(hwnd) {
                    log::error!("创建原生 Win32 控件失败: {error}");
                    return LRESULT(-1);
                }
                #[cfg(not(feature = "non-elevated-tests"))]
                state.request_auto_image_discovery(hwnd);
                #[cfg(not(feature = "non-elevated-tests"))]
                state.handle_download_intent(hwnd, DownloadIntent::RefreshCatalogue);
                #[cfg(not(feature = "non-elevated-tests"))]
                state.request_app_update_check(hwnd);
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let minmax = lparam.0 as *mut MINMAXINFO;
            if !minmax.is_null() {
                let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut monitor_info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let (work_width, work_height) =
                    if GetMonitorInfoW(monitor, &mut monitor_info).as_bool() {
                        (
                            monitor_info.rcWork.right - monitor_info.rcWork.left,
                            monitor_info.rcWork.bottom - monitor_info.rcWork.top,
                        )
                    } else {
                        (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
                    };
                let (minimum_width, minimum_height) =
                    minimum_window_size(GetDpiForWindow(hwnd) as i32, work_width, work_height);
                (*minmax).ptMinTrackSize.x = minimum_width;
                (*minmax).ptMinTrackSize.y = minimum_height;
            }
            LRESULT(0)
        }
        windows::Win32::UI::WindowsAndMessaging::WM_NCLBUTTONDOWN => {
            redraw::nc_left_button_down_with_live_drag(hwnd, wparam, lparam)
        }
        WM_ENTERSIZEMOVE => {
            crate::native_ui::controls::set_live_resize(true);
            if let Some(state) = state {
                // Entering the modal move/size loop does not tell us whether the user grabbed a
                // caption or a sizing border. Defer paint suppression until WM_SIZING/WM_SIZE so
                // an ordinary window move keeps its current smooth DWM path.
                state.size_move_loop = true;
            }
            LRESULT(0)
        }
        WM_SIZING => {
            if let Some(state) = state {
                state.live_resize = true;
            }
            // The proposed RECT is not modified.
            LRESULT(1)
        }
        WM_SIZE => {
            // Minimized: keep the layout as it is. Laying the page out for a 0x0 client and then
            // back on restore rebuilt and repainted everything before the tool windows came back.
            if wparam.0 == 1 {
                return LRESULT(0);
            }
            if let Some(state) = state {
                if state.size_move_loop {
                    // Follow the pointer: lay the page out on every size step instead of
                    // deferring the new size until the mouse button is released.
                    state.live_resize = true;
                }
                let trace_start = redraw::trace_now();
                state.layout(hwnd);
                let layout_done = redraw::trace_now();
                if state.live_resize {
                    // Paint the relaid-out controls inside this size step, so the content moves
                    // with the frame instead of trailing it by a message-loop turn.
                    let _ = RedrawWindow(hwnd, None, None, RDW_UPDATENOW | RDW_ALLCHILDREN);
                    redraw::trace_resize_step(hwnd, trace_start, layout_done);
                    redraw::present_live_resize_step();
                }
            }
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            redraw::trace_resize_finished(hwnd, "主窗口");
            crate::native_ui::controls::set_live_resize(false);
            if let Some(state) = state {
                state.size_move_loop = false;
                if state.live_resize {
                    state.live_resize = false;
                    state.layout(hwnd);
                    let _ = RedrawWindow(
                        hwnd,
                        None,
                        None,
                        RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN | RDW_UPDATENOW,
                    );
                }
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            if let Some(state) = state {
                let suggested = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
                state.dpi = GetDpiForWindow(hwnd);
                state.create_fonts();
                state.apply_fonts();
                // Recompute ComboBox selection/popup metrics and the clipped closed-field region
                // from the new DPI font. Keeping the old region after WM_DPICHANGED can recreate
                // the same bottom-band artifact fixed during initial construction.
                state.apply_native_dark_theme(hwnd);
                state.layout(hwnd);
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
            // One light/dark switch delivers a burst of these messages; the main window refreshes
            // once for the whole burst instead of running a covered transition for each message.
            if state.is_some()
                && theme::settings_change_affects_theme(message, wparam, lparam)
                && !MAIN_THEME_REFRESH_PENDING.swap(true, std::sync::atomic::Ordering::SeqCst)
            {
                let _ = PostMessageW(hwnd, WM_REFRESH_SYSTEM_THEME, WPARAM(0), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_RUN_UI_AUDIT => {
            if let Some(state) = state {
                state.run_ui_audit(hwnd);
            }
            LRESULT(0)
        }
        WM_REFRESH_SYSTEM_THEME => {
            MAIN_THEME_REFRESH_PENDING.store(false, std::sync::atomic::Ordering::SeqCst);
            if let Some(state) = state {
                crate::native_ui::combo_popup::close_any(false);
                state.refresh_system_theme(hwnd);
            }
            LRESULT(0)
        }
        WM_DEVICECHANGE => {
            if let Some(state) = state {
                if device_change_requests_partition_refresh(wparam.0) {
                    state.schedule_partition_refresh(hwnd);
                    return LRESULT(1);
                }
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_TOOL_WORKER_READY => {
            if let Some(state) = state {
                state.poll_tool_dialogs(hwnd);
            }
            LRESULT(0)
        }
        WM_HARDWARE_INFO_READY => {
            if let Some(state) = state {
                let result = Box::from_raw(
                    lparam.0 as *mut Option<crate::core::hardware_info::HardwareInfo>,
                );
                if let Some(page) = &state.hardware_page {
                    if let Some(info) = result.as_ref() {
                        page.set_rows(hardware_info_rows(info, state.config.system_info.as_ref()));
                    } else {
                        page.set_rows(vec![HardwareInfoRow {
                            category: crate::tr!("状态"),
                            item: crate::tr!("硬件信息"),
                            value: crate::tr!("读取硬件信息失败，请稍后重试。"),
                        }]);
                    }
                }
            }
            LRESULT(0)
        }
        WM_PCA_FIRMWARE_READY => {
            if let Some(state) = state {
                let firmware = *Box::from_raw(lparam.0 as *mut lr_core::boot_pca::FirmwarePcaInfo);
                state.pca_firmware = Some(firmware);
                state.pca_detection_pending = false;
                state.update_pca_combo_labels();
                state.update_pca_detection_status();
                state.update_install_primary_state();
            }
            LRESULT(0)
        }
        WM_PCA_TARGET_READY => {
            if let Some(state) = state {
                let message = *Box::from_raw(lparam.0 as *mut PcaTargetMessage);
                if pca_target_result_is_current(
                    state.pca_target_generation,
                    state.pca_target_key.as_ref(),
                    &message,
                ) {
                    state.pca_target_detection_pending = false;
                    state.pca_target_cache = Some(PcaTargetCacheEntry {
                        target: message.target,
                        result: message.result.clone(),
                    });
                    state.pca_target_detection_error = message.result.err();
                    state.update_pca_detection_status();
                    if state.partition_refresh_requested {
                        state.schedule_partition_refresh(hwnd);
                    } else {
                        state.update_install_primary_state();
                    }
                }
            }
            LRESULT(0)
        }
        WM_PARTITIONS_READY => {
            if let Some(state) = state {
                let message = *Box::from_raw(lparam.0 as *mut PartitionRefreshMessage);
                state.finish_partition_refresh(hwnd, message);
            }
            LRESULT(0)
        }
        WM_INSTALL_PARTITION_SELECTION_CHANGED => {
            if let Some(state) = state {
                state.install_selection_update_pending = false;
                let redraw = redraw::suspend(hwnd);
                state.handle_install_partition_changed(hwnd);
                redraw::resume_client(hwnd, redraw);
            }
            LRESULT(0)
        }
        WM_AUTO_IMAGE_DISCOVERY_READY => {
            let message = *Box::from_raw(lparam.0 as *mut AutoImageDiscoveryMessage);
            if let Some(state) = state {
                let discovery_pending = state.auto_image_discovery_pending;
                state.auto_image_discovery_pending = false;
                if let (Some(handles), Some(path)) = (state.handles, message.path) {
                    let current_text = get_text(handles.image_edit);
                    if should_apply_auto_discovered_image(
                        discovery_pending,
                        state.image_request_generation,
                        message.generation,
                        &current_text,
                    ) {
                        state.load_image_path(hwnd, path);
                    }
                }
            }
            LRESULT(0)
        }
        WM_IMAGE_INFO_READY => {
            if let Some(state) = state {
                let message = Box::from_raw(lparam.0 as *mut ImageInfoMessage);
                if message.generation != state.image_request_generation
                    || get_text(
                        state
                            .handles
                            .as_ref()
                            .map(|handles| handles.image_edit)
                            .unwrap_or_default(),
                    ) != message.requested_path
                {
                    if let Ok(source) = message.result {
                        discard_stale_inspected_source(source);
                    }
                    return LRESULT(0);
                }
                let Some(handles) = state.handles else {
                    return LRESULT(0);
                };
                let publish_install_chrome = may_publish_install_chrome(
                    state.page,
                    state.advanced_visible,
                    state.progress_visible,
                );
                match message.result {
                    Ok(source) => {
                        use crate::core::native_image_source::InspectedImageSource;
                        state.image_volumes.clear();
                        state.effective_image_path = None;
                        state.xp_i386_source = None;
                        state.mounted_iso = None;
                        match source {
                            InspectedImageSource::WimFamily {
                                effective_image_path,
                                volumes,
                                mounted_iso,
                                ..
                            } => {
                                state.effective_image_path =
                                    Some(effective_image_path.to_string_lossy().into_owned());
                                state.image_volumes =
                                    volumes.into_iter().filter(is_installable_image).collect();
                                state.mounted_iso = mounted_iso;
                            }
                            InspectedImageSource::Ghost { path } => {
                                state.effective_image_path =
                                    Some(path.to_string_lossy().into_owned());
                            }
                            InspectedImageSource::XpTextMode {
                                i386_directory,
                                mounted_iso,
                                ..
                            } => {
                                state.xp_i386_source =
                                    Some(i386_directory.to_string_lossy().into_owned());
                                state.mounted_iso = mounted_iso;
                            }
                        }
                        let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
                        for volume in &state.image_volumes {
                            let label = wide(&volume.name);
                            let _ = SendMessageW(
                                handles.image_volume,
                                0x0143,
                                WPARAM(0),
                                LPARAM(label.as_ptr() as isize),
                            );
                        }
                        if state.xp_i386_source.is_some() {
                            if publish_install_chrome {
                                set_text(
                                    handles.status,
                                    &crate::tr!("已识别 XP/2003 文本模式安装源。"),
                                );
                            }
                        } else if state.image_volumes.is_empty()
                            && state.effective_image_path.as_deref().is_some_and(|path| {
                                !matches!(
                                    crate::core::native_image_source::classify_image_source(
                                        std::path::Path::new(path)
                                    ),
                                    crate::core::native_image_source::ImageSourceKind::Ghost
                                )
                            })
                        {
                            if publish_install_chrome {
                                set_text(
                                    handles.status,
                                    &crate::tr!("系统镜像中没有可用的安装卷。"),
                                );
                            }
                        } else if state.image_volumes.is_empty() {
                            if publish_install_chrome {
                                set_text(handles.status, &crate::tr!("Ghost 镜像已就绪。"));
                            }
                        } else {
                            let _ =
                                SendMessageW(handles.image_volume, 0x014E, WPARAM(0), LPARAM(0));
                            state.update_storage_driver_default();
                            state.update_advanced_install_context();
                            if publish_install_chrome {
                                set_text(
                                    handles.status,
                                    &crate::tr!("系统镜像读取完成，请选择目标分区。"),
                                );
                            }
                        }
                        let has_image_volume_row = !state.image_volumes.is_empty();
                        state.set_install_volume_row_visible(hwnd, has_image_volume_row);
                        state.refresh_source_unattend();
                        state.update_unattend_conflict();
                        state.request_pca_target_detection(hwnd);
                        state.update_pca_detection_status();
                        state.update_install_primary_state();
                    }
                    Err(error) => {
                        state.image_volumes.clear();
                        state.clear_pca_target_detection();
                        state.update_advanced_install_context();
                        state.source_has_unattend = false;
                        state.apply_unattend_default();
                        state.set_install_volume_row_visible(hwnd, false);
                        if publish_install_chrome {
                            set_text(handles.status, &crate::tr!("读取系统镜像失败：{}", error));
                            let _ = EnableWindow(handles.primary, false);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_REMOTE_IMAGE_INFO_READY => {
            if let Some(state) = state {
                let message = Box::from_raw(lparam.0 as *mut RemoteImageInfoMessage);
                let current_url = state
                    .handles
                    .map(|handles| get_text(handles.image_edit))
                    .unwrap_or_default();
                if message.generation != state.image_request_generation
                    || current_url != message.requested_url
                {
                    return LRESULT(0);
                }
                let Some(handles) = state.handles else {
                    return LRESULT(0);
                };
                match message.result {
                    Ok(images) => {
                        state.image_volumes = images
                            .into_iter()
                            .map(dism_image_from_core)
                            .filter(is_installable_image)
                            .collect();
                        let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
                        for volume in &state.image_volumes {
                            let label = wide(&volume.name);
                            let _ = SendMessageW(
                                handles.image_volume,
                                0x0143,
                                WPARAM(0),
                                LPARAM(label.as_ptr() as isize),
                            );
                        }
                        if state.image_volumes.is_empty() {
                            state.effective_image_path = None;
                            state.remote_image_download = None;
                            if remote_image_chrome_for_page(
                                state.page,
                                state.advanced_visible,
                                state.progress_visible,
                                RemoteImageChrome::NoInstallableVolumes,
                            )
                            .is_some()
                            {
                                set_text(
                                    handles.status,
                                    &crate::tr!("远程系统镜像中没有可用的安装卷。"),
                                );
                            }
                        } else {
                            state.effective_image_path = Some(message.requested_url);
                            let _ =
                                SendMessageW(handles.image_volume, 0x014E, WPARAM(0), LPARAM(0));
                            state.update_storage_driver_default();
                            state.update_advanced_install_context();
                            if remote_image_chrome_for_page(
                                state.page,
                                state.advanced_visible,
                                state.progress_visible,
                                RemoteImageChrome::Ready,
                            )
                            .is_some()
                            {
                                set_text(handles.status, "");
                            }
                        }
                        state.source_has_unattend = false;
                        state.apply_unattend_default();
                        state.set_install_volume_row_visible(hwnd, !state.image_volumes.is_empty());
                        state.update_unattend_conflict();
                        state.request_pca_target_detection(hwnd);
                        state.update_pca_detection_status();
                        state.update_install_primary_state();
                    }
                    Err(RemoteImageInfoFailure::RangeUnsupported) => {
                        if let Some(remote) = state.remote_image_download.as_mut() {
                            remote.select_first_installable_after_download = true;
                        }
                        state.image_volumes = vec![download_first_volume_placeholder()];
                        state.effective_image_path = Some(message.requested_url);
                        let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
                        let label = wide(&state.image_volumes[0].name);
                        let _ = SendMessageW(
                            handles.image_volume,
                            0x0143,
                            WPARAM(0),
                            LPARAM(label.as_ptr() as isize),
                        );
                        let _ = SendMessageW(handles.image_volume, 0x014E, WPARAM(0), LPARAM(0));
                        state.source_has_unattend = false;
                        state.clear_pca_target_detection();
                        state.update_advanced_install_context();
                        state.apply_unattend_default();
                        state.set_install_volume_row_visible(hwnd, true);
                        state.update_unattend_conflict();
                        set_text(
                            handles.status,
                            &crate::tr!(
                                "服务器不支持分段读取；将先完整下载，并自动选择下载后确认的第一个可安装分卷。"
                            ),
                        );
                        state.update_install_primary_state();
                    }
                    Err(RemoteImageInfoFailure::Failed(error)) => {
                        state.image_volumes.clear();
                        state.effective_image_path = None;
                        state.remote_image_download = None;
                        state.set_install_volume_row_visible(hwnd, false);
                        state.clear_pca_target_detection();
                        state.update_advanced_install_context();
                        if remote_image_chrome_for_page(
                            state.page,
                            state.advanced_visible,
                            state.progress_visible,
                            RemoteImageChrome::Failed,
                        )
                        .is_some()
                        {
                            set_text(
                                handles.status,
                                &crate::tr!(
                                    "读取远程系统镜像失败（支持 WIM/ESD/ISO 直链；若服务器不支持分段读取会先完整下载）：{}",
                                    error
                                ),
                            );
                            let _ = EnableWindow(handles.primary, false);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_APP_UPDATE_READY => {
            // Always reclaim the payload, even when the window state is already gone.
            let result = Box::from_raw(
                lparam.0 as *mut anyhow::Result<Option<crate::core::app_update::UpdateOffer>>,
            );
            match *result {
                Ok(Some(offer)) => {
                    if let Some(state) = state {
                        state.present_app_update(hwnd, offer);
                    }
                }
                Ok(None) => {}
                Err(error) => log::info!("[UPDATE] 检查更新失败（不影响使用）: {error:#}"),
            }
            LRESULT(0)
        }
        WM_EASY_CATALOGUE_READY => {
            if let Some(state) = state {
                let message = Box::from_raw(lparam.0 as *mut EasyCatalogueMessage);
                if message.generation == state.easy_catalogue_generation {
                    match message.result {
                        Ok(config) => state.easy_controller.set_catalogue(Some(&config), false),
                        Err(error) => {
                            log::warn!("远程系统镜像元数据读取失败: {error}");
                            state.easy_controller.set_catalogue(None, false);
                        }
                    }
                    let easy_mode_enabled = state.easy_mode_enabled();
                    if let Some(page) = &mut state.easy_page {
                        page.update(&state.easy_controller.view());
                        if state.page != Page::Install
                            || !easy_mode_enabled
                            || state.advanced_visible
                            || state.progress_visible
                        {
                            page.show(false);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => dispatch_command(hwnd, state, wparam, lparam),
        WM_MOUSEWHEEL => {
            if let Some(state) = state {
                if state.advanced_visible {
                    if let Some(page) = &state.advanced_page {
                        let delta = ((wparam.0 >> 16) as u16) as i16;
                        if page.scroll_wheel(delta) {
                            let _ = SetTimer(
                                hwnd,
                                ADVANCED_SCROLL_TIMER_ID,
                                ADVANCED_SCROLL_TICK_MS,
                                None,
                            );
                            return LRESULT(0);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_HSCROLL => {
            if let Some(state) = state {
                let control = HWND(lparam.0 as *mut _);
                if let Some(dialog) = &mut state.expand_c_dialog {
                    if dialog.owns_slider(control) {
                        dialog.handle_slider_changed();
                        return LRESULT(0);
                    }
                }
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_VSCROLL => {
            if let Some(state) = state {
                if state.advanced_visible {
                    if let Some(page) = &state.advanced_page {
                        if lparam.0 == page.viewport().0 as isize && page.handle_vscroll(wparam.0) {
                            return LRESULT(0);
                        }
                    }
                }
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_TIMER => {
            if let Some(state) = state {
                if wparam.0 == BACKUP_TIMER_ID {
                    state.poll_backup_messages(hwnd);
                } else if wparam.0 == DOWNLOAD_TIMER_ID {
                    state.poll_download_messages(hwnd);
                } else if wparam.0 == INSTALL_TIMER_ID {
                    state.poll_install_messages(hwnd);
                } else if wparam.0 == TOOL_DIALOG_TIMER_ID {
                    state.poll_tool_dialogs(hwnd);
                } else if wparam.0 == PE_MAINTENANCE_ANIMATION_TIMER_ID {
                    if let Some(dialog) = &mut state.pe_maintenance_dialog {
                        dialog.animate();
                    } else {
                        let _ = KillTimer(hwnd, PE_MAINTENANCE_ANIMATION_TIMER_ID);
                    }
                } else if wparam.0 == APP_UPDATE_RETRY_TIMER_ID {
                    let _ = KillTimer(hwnd, APP_UPDATE_RETRY_TIMER_ID);
                    if let Some(offer) = crate::native_ui::update_dialog::take_deferred() {
                        state.present_app_update(hwnd, offer);
                    }
                } else if wparam.0 == CATALOGUE_TIMER_ID {
                    state.poll_catalogue_messages(hwnd);
                } else if wparam.0 == HARDWARE_COPY_TIMER_ID {
                    let _ = KillTimer(hwnd, HARDWARE_COPY_TIMER_ID);
                    state.hardware_copy_feedback.expire();
                    if state.page == Page::Hardware {
                        if let Some(handles) = state.handles {
                            set_text(handles.primary, &crate::tr!("复制信息"));
                            let _ = InvalidateRect(handles.primary, None, false);
                        }
                    }
                } else if wparam.0 == INSTALL_VOLUME_LAYOUT_TIMER_ID {
                    state.advance_install_volume_layout(hwnd);
                } else if wparam.0 == PARTITION_REFRESH_TIMER_ID {
                    state.start_scheduled_partition_refresh(hwnd);
                } else if wparam.0 == ADVANCED_SCROLL_TIMER_ID {
                    let keep_scrolling = state.advanced_visible
                        && state
                            .advanced_page
                            .as_ref()
                            .is_some_and(|page| page.advance_smooth_scroll());
                    if !keep_scrolling {
                        let _ = KillTimer(hwnd, ADVANCED_SCROLL_TIMER_ID);
                    }
                }
                if state.close_after_task && !state.has_active_long_task() {
                    let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            if let Some(state) = state {
                let header = &*(lparam.0 as *const NMHDR);
                if header.code == LVN_ITEMCHANGED
                    && state
                        .preinstall_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.owns_category_list(header.hwndFrom))
                {
                    let change = &*(lparam.0 as *const NMLISTVIEW);
                    if change.iItem >= 0
                        && list_view_item_became_selected(
                            change.uChanged.0,
                            change.uOldState,
                            change.uNewState,
                        )
                    {
                        if let Some(dialog) = &mut state.preinstall_dialog {
                            dialog.handle_category_changed(change.iItem as usize);
                        }
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .quick_partition_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.owns_list(header.hwndFrom))
                {
                    if let Some(dialog) = &mut state.quick_partition_dialog {
                        dialog.handle_list_changed();
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .bitlocker_manage_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.owns_list(header.hwndFrom))
                {
                    if let Some(dialog) = &mut state.bitlocker_manage_dialog {
                        dialog.handle_list_changed();
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .partition_copy_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.owns_list(header.hwndFrom))
                {
                    let request = state
                        .partition_copy_dialog
                        .as_mut()
                        .and_then(|dialog| dialog.handle_list_changed(header.hwndFrom));
                    if let Some(request) = request {
                        state.start_partition_copy_resume_check(
                            state.partition_copy_generation,
                            request,
                        );
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .preinstall_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.accepts_list_change(header.hwndFrom))
                {
                    let change = &*(lparam.0 as *const NMLISTVIEW);
                    if list_view_state_image_changed(
                        change.uChanged.0,
                        change.uOldState,
                        change.uNewState,
                    ) {
                        if let Some(dialog) = &mut state.preinstall_dialog {
                            dialog.handle_list_changed();
                        }
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .appx_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.accepts_list_change(header.hwndFrom))
                {
                    if let Some(dialog) = &mut state.appx_dialog {
                        dialog.handle_list_changed();
                    }
                } else if header.code == LVN_ITEMCHANGED
                    && state
                        .batch_format_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.owns_list(header.hwndFrom))
                {
                    if let Some(dialog) = &mut state.batch_format_dialog {
                        dialog.handle_list_changed();
                    }
                } else if header.idFrom == ID_PARTITIONS as usize && header.code == LVN_ITEMCHANGED
                {
                    let change = &*(lparam.0 as *const NMLISTVIEW);
                    let selection_state_changed = list_view_selection_state_changed(
                        change.uChanged.0,
                        change.uOldState,
                        change.uNewState,
                    );
                    if !state.partition_list_replacing
                        && selection_state_changed
                        && !state.install_selection_update_pending
                    {
                        // A single selection move normally sends one notification for the old row
                        // and another for the new row. Defer and coalesce both so expensive target
                        // checks and layout run once against the final ListView state, outside the
                        // control's synchronous notification/paint transaction.
                        state.install_selection_update_pending = true;
                        if PostMessageW(
                            hwnd,
                            WM_INSTALL_PARTITION_SELECTION_CHANGED,
                            WPARAM(0),
                            LPARAM(0),
                        )
                        .is_err()
                        {
                            state.install_selection_update_pending = false;
                            let redraw = redraw::suspend(hwnd);
                            state.handle_install_partition_changed(hwnd);
                            redraw::resume_client(hwnd, redraw);
                        }
                    }
                } else if header.idFrom == crate::native_ui::pages::backup::ID_SOURCE_LIST as usize
                    && header.code == LVN_ITEMCHANGED
                {
                    state.update_backup_primary_state();
                } else if header.idFrom == ID_SOFTWARE_CATEGORIES as usize
                    && header.code == LVN_ITEMCHANGED
                {
                    let change = &*(lparam.0 as *const NMLISTVIEW);
                    if change.iItem >= 0
                        && list_view_item_became_selected(
                            change.uChanged.0,
                            change.uOldState,
                            change.uNewState,
                        )
                    {
                        let _ = state.download_controller.apply_intent(
                            ControllerIntent::SelectSoftwareCategory(change.iItem as usize),
                        );
                        if let Some(page) = &state.download_page {
                            page.replace_rows(&state.download_controller.rows());
                        }
                    }
                } else if header.idFrom == ID_RESOURCE_LIST as usize
                    && header.code == LVN_ITEMCHANGED
                {
                    if let Some(index) = state
                        .download_page
                        .as_ref()
                        .and_then(|page| page.selected_resource())
                    {
                        let _ = state
                            .download_controller
                            .apply_intent(ControllerIntent::SelectResource(index));
                    }
                }
            }
            LRESULT(0)
        }
        WM_DRAWITEM => {
            if let Some(state) = state {
                let original = &*(lparam.0 as *const DRAWITEMSTRUCT);
                // Owner-drawn buttons and custom statics are composed off-screen and copied in
                // one BitBlt, so their background never shows before their text and glyph.
                let draw =
                    |item: &DRAWITEMSTRUCT| -> bool {
                        let handled =
                            state.pe_maintenance_dialog.as_ref().is_some_and(|dialog| {
                                dialog.draw_item(item, state.control_palette())
                            }) || state
                                .advanced_page
                                .as_ref()
                                .is_some_and(|page| page.draw_item(item, state.control_palette()))
                                || state.progress_page.as_ref().is_some_and(|page| {
                                    page.draw_item(item, state.control_palette())
                                });
                        if !handled {
                            if state
                                .handles
                                .is_some_and(|handles| item.hwndItem == handles.status)
                            {
                                state.draw_footer_status(item);
                            } else if item.CtlType.0 == ODT_HEADER {
                                state.draw_list_header(item);
                            } else {
                                state.draw_button(item);
                            }
                        }
                        true
                    };
                redraw::draw_item_buffered(original, draw);
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CTLCOLOREDIT => {
            if let Some(state) = state {
                let dc = HDC(wparam.0 as *mut _);
                let control = HWND(lparam.0 as *mut _);
                let palette = state.control_palette();
                let background = palette.edit_brush_color_for(control);
                let _ = SetTextColor(dc, palette.edit_text_color_for(control));
                let _ = SetBkColor(dc, background);
                let brush = if background == palette.edit {
                    state.brushes.edit_opaque
                } else {
                    state.brushes.edit
                };
                return LRESULT(brush.0 as isize);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CTLCOLORLISTBOX => {
            if let Some(state) = state {
                let dc = HDC(wparam.0 as *mut _);
                let palette = state.control_palette();
                let _ = SetTextColor(dc, palette.text);
                let _ = SetBkColor(dc, palette.edit);
                return LRESULT(state.brushes.list.0 as isize);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CTLCOLORSTATIC => {
            if let Some(state) = state {
                let dc = HDC(wparam.0 as *mut _);
                let control = HWND(lparam.0 as *mut _);
                // Disabled and read-only Edit controls send WM_CTLCOLORSTATIC instead of
                // WM_CTLCOLOREDIT. Keep their field surface identical to enabled edits while
                // using the disabled caption colour, rather than painting the window background
                // through the Edit client area as a mismatched grey block.
                if control_has_class(control, "Edit") {
                    let palette = state.control_palette();
                    let enabled = IsWindowEnabled(control).as_bool();
                    let background = palette.edit_brush_color_for(control);
                    let _ = SetTextColor(
                        dc,
                        if enabled {
                            palette.edit_text_color_for(control)
                        } else {
                            palette.text_disabled
                        },
                    );
                    let _ = SetBkColor(dc, background);
                    let brush = if background == palette.edit {
                        state.brushes.edit_opaque
                    } else {
                        state.brushes.edit
                    };
                    return LRESULT(brush.0 as isize);
                }
                let advanced_static = state.advanced_page.as_ref().is_some_and(|page| {
                    GetParent(control).is_ok_and(|parent| parent == page.viewport())
                });
                let palette = state.control_palette();
                let _ = SetTextColor(dc, palette.text);
                let _ = SetBkColor(dc, state.control_palette().window);
                // ScrollWindowEx moves the existing pixels and the child HWND in one transaction.
                // Advanced-page STATIC labels must therefore erase with the page brush when they
                // repaint; transparent text would blend over the copied glyphs and create a
                // persistent one-frame-offset shadow after scrolling.
                let _ = SetBkMode(dc, if advanced_static { OPAQUE } else { TRANSPARENT });
                return LRESULT(state.brushes.window.0 as isize);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CTLCOLORBTN => {
            if let Some(state) = state {
                let dc = HDC(wparam.0 as *mut _);
                let _ = SetTextColor(dc, state.control_palette().text);
                let _ = SetBkColor(dc, state.palette.window);
                let _ = SetBkMode(dc, TRANSPARENT);
                return LRESULT(state.brushes.window.0 as isize);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            if let Some(state) = state {
                let mut paint = PAINTSTRUCT::default();
                let target_dc = BeginPaint(hwnd, &mut paint);
                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &mut rect);
                // Only the invalid part is composed and published (a resize step or a hidden
                // control exposes a strip, not the whole window). Every pixel of it is filled
                // below, so nothing needs to be read back from the screen first.
                let buffer = redraw::PaintBuffer::begin_opaque(target_dc, rect, paint.rcPaint);
                let dc = buffer.dc();
                let carrier = state.brushes.window;
                let _ = FillRect(dc, &rect, carrier);
                // Long tasks intentionally occupy the complete client area.  Painting the normal
                // navigation rail underneath their transparent STATIC controls leaked the old
                // navigation separator through as several disconnected vertical strokes.
                let nav_width = state.nav_width(hwnd);
                if !state.progress_visible {
                    let nav_rect = RECT {
                        left: 0,
                        top: 0,
                        right: nav_width,
                        bottom: rect.bottom - state.scale(COMMAND_HEIGHT),
                    };
                    let _ = FillRect(dc, &nav_rect, carrier);
                    let footer_rect = RECT {
                        left: 0,
                        top: rect.bottom - state.scale(COMMAND_HEIGHT),
                        right: rect.right,
                        bottom: rect.bottom,
                    };
                    let _ = FillRect(dc, &footer_rect, carrier);
                    draw_line(
                        dc,
                        nav_width,
                        0,
                        nav_width,
                        rect.bottom - state.scale(COMMAND_HEIGHT),
                        state.palette.separator,
                    );
                }
                buffer.present();
                let _ = EndPaint(hwnd, &paint);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_CLOSE => {
            if let Some(state) = state {
                if state.has_active_long_task() {
                    state.request_safe_close(hwnd);
                    return LRESULT(0);
                }
                state.synchronize_install_state(AdvancedStateBoundary::WindowClose);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_DESTROY => {
            if let Some(state) = state {
                state.feedback_prompt = None;
                if let Some(execution) = &state.backup_execution {
                    execution.request_cancel();
                }
                if let Some(worker) = &state.download_worker {
                    let _ = worker.send(DownloadWorkerCommand::Cancel);
                }
                if let Some(cancel) = &state.install_cancel {
                    cancel.store(true, Ordering::SeqCst);
                }
                if let Some(cancel) = &state.image_verify_cancel {
                    cancel.store(true, Ordering::SeqCst);
                }
            }
            let _ = KillTimer(hwnd, BACKUP_TIMER_ID);
            let _ = KillTimer(hwnd, DOWNLOAD_TIMER_ID);
            let _ = KillTimer(hwnd, INSTALL_TIMER_ID);
            let _ = KillTimer(hwnd, TOOL_DIALOG_TIMER_ID);
            let _ = KillTimer(hwnd, PE_MAINTENANCE_ANIMATION_TIMER_ID);
            let _ = KillTimer(hwnd, CATALOGUE_TIMER_ID);
            let _ = KillTimer(hwnd, HARDWARE_COPY_TIMER_ID);
            let _ = KillTimer(hwnd, INSTALL_VOLUME_LAYOUT_TIMER_ID);
            let _ = KillTimer(hwnd, PARTITION_REFRESH_TIMER_ID);
            crate::utils::dprk_easter_egg::shutdown();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}
