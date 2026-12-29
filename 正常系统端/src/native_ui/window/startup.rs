use super::*;

use windows::Win32::System::LibraryLoader::FindResourceW;

pub(super) unsafe fn load_application_icons(
    instance: HINSTANCE,
) -> windows::core::Result<(HICON, HICON)> {
    const APPLICATION_ICON_ID: usize = 1;
    let resource = PCWSTR(APPLICATION_ICON_ID as *const u16);
    if FindResourceW(instance, resource, PCWSTR(14 as *const u16)).is_invalid() {
        // RT_GROUP_ICON missing (a build without the resource script): use the stock icon rather
        // than refusing to start.
        let icon = windows::Win32::UI::WindowsAndMessaging::LoadIconW(
            None,
            windows::Win32::UI::WindowsAndMessaging::IDI_APPLICATION,
        )?;
        return Ok((icon, icon));
    }
    let large = LoadImageW(
        instance,
        resource,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXICON),
        GetSystemMetrics(SM_CYICON),
        LR_SHARED,
    )?;
    let small = LoadImageW(
        instance,
        resource,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_SHARED,
    )?;
    Ok((HICON(large.0), HICON(small.0)))
}

pub(crate) fn enable_process_dpi_awareness() {
    let _ = SetBestProcessDpiAwareness();
}

pub fn run(config: Arc<PreloadedConfig>) -> windows::core::Result<()> {
    run_with_presentation(config, StartupPresentation::Main)
}

#[cfg(feature = "non-elevated-tests")]
pub fn run_progress_preview(config: Arc<PreloadedConfig>) -> windows::core::Result<()> {
    run_with_presentation(config, StartupPresentation::ProgressPreview)
}

#[cfg(feature = "non-elevated-tests")]
pub fn run_pe_maintenance_preview(config: Arc<PreloadedConfig>) -> windows::core::Result<()> {
    run_with_presentation(config, StartupPresentation::PeMaintenancePreview)
}

#[cfg(feature = "non-elevated-tests")]
pub fn run_about_preview(config: Arc<PreloadedConfig>) -> windows::core::Result<()> {
    run_with_presentation(config, StartupPresentation::AboutPreview)
}

fn run_with_presentation(
    config: Arc<PreloadedConfig>,
    startup_presentation: StartupPresentation,
) -> windows::core::Result<()> {
    unsafe {
        // Keep this idempotent call for embedders, while `main` establishes the same context before
        // any startup validation can display an early MessageBox.
        enable_process_dpi_awareness();
        let controls = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            // The v6 manifest selects visual styles; initializing standard classes before any
            // page HWND is created lets Edit/Combo use those host styles as documented.
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls);
        let instance = GetModuleHandleW(None)?;
        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let (large_icon, small_icon) = load_application_icons(HINSTANCE(instance.0))?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            // Preserve the existing client image during live resize. Microsoft documents that
            // CS_HREDRAW/CS_VREDRAW invalidate the complete client on every width/height change;
            // this UI instead preserves valid client pixels and lets USER32 invalidate only the
            // newly exposed areas of the root and its resized children.
            style: Default::default(),
            lpfnWndProc: Some(window_proc),
            hInstance: HINSTANCE(instance.0),
            hCursor: cursor,
            hIcon: large_icon,
            hIconSm: small_icon,
            hbrBackground: HBRUSH::default(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return Err(windows::core::Error::from_win32());
        }
        let mut state = Box::new(NativeWindow::new(config, startup_presentation));
        let title_text = crate::build_info::window_title();
        let title = wide(&title_text);
        let initial_dpi = GetDpiForSystem().max(96) as i32;
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        let (window_width, window_height) =
            preferred_window_size(initial_dpi, screen_width, screen_height);
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            CLASS_NAME,
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            window_width,
            window_height,
            HWND::default(),
            HMENU::default(),
            HINSTANCE(instance.0),
            Some((&mut *state as *mut NativeWindow).cast()),
        )?;
        if let Some(config) = state.pending_easy_catalogue.take() {
            state.request_easy_catalogue_resolution(hwnd, config);
        }
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(large_icon.0 as isize),
        );
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_SMALL as usize),
            LPARAM(small_icon.0 as isize),
        );
        // Reconcile the size after the HWND is assigned to its actual monitor. On some
        // per-monitor-v2 configurations `GetDpiForSystem` still reports 96 during startup.
        let actual_dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let (corrected_width, corrected_height) = if actual_dpi != initial_dpi {
            preferred_window_size(actual_dpi, screen_width, screen_height)
        } else {
            (window_width, window_height)
        };
        // Startup placement is deliberately stateless: always center the new window in the
        // nearest monitor work area instead of inheriting a prior drag position from the shell.
        center_window_in_nearest_work_area(hwnd, corrected_width, corrected_height);
        // The main shell must remain a normal opaque input owner from creation onward. A temporary
        // WS_EX_LAYERED first-frame barrier proved capable of leaking hit testing to a window
        // behind LetRecovery on both Windows 7 and Windows 11. Build the complete child tree while
        // hidden, then publish one synchronous ordinary-window frame instead.
        if !main_window_ex_style_owns_input(GetWindowLongPtrW(hwnd, GWL_EXSTYLE)) {
            let _ = DestroyWindow(hwnd);
            return Err(windows::core::Error::new(
                HRESULT(0x8000_4005_u32 as i32),
                "LetRecovery main window has an unsafe click-through extended style",
            ));
        }
        redraw::show_top_level_without_flash(hwnd);
        // WinPE's reduced USER32/UxTheme implementation can defer the first paint of child
        // controls until later messages. If we enter the message loop immediately, the
        // compositor may present stock white Edit/Combo/List surfaces before their installed
        // subclasses and palette get a turn to paint. Complete one whole-window paint
        // transaction synchronously while still inside the initial ShowWindow call sequence.
        // Omitting RDW_ERASE is intentional: erasing with a stock class brush would recreate the
        // white intermediate frame this startup barrier is meant to prevent.
        let _ = RedrawWindow(
            hwnd,
            None,
            None,
            RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
        if !main_window_ex_style_owns_input(GetWindowLongPtrW(hwnd, GWL_EXSTYLE)) {
            let _ = DestroyWindow(hwnd);
            return Err(windows::core::Error::new(
                HRESULT(0x8000_4005_u32 as i32),
                "LetRecovery main window entered an unsafe click-through state",
            ));
        }
        crate::native_ui::syscolor_hook::install();
        {
            let (selection_text, selection_fill) =
                theme::list_selection_colors(theme::Palette::system(), false);
            crate::native_ui::syscolor_hook::set_selection_colors(selection_fill, selection_text);
        }
        if crate::native_ui::ui_audit::enabled() {
            let _ = PostMessageW(hwnd, WM_RUN_UI_AUDIT, WPARAM(0), LPARAM(0));
        }
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        drop(state);
        Ok(())
    }
}

impl NativeWindow {
    pub(super) fn new(
        config: Arc<PreloadedConfig>,
        startup_presentation: StartupPresentation,
    ) -> Self {
        let palette = theme::Palette::system();
        let app_config = config.app_config.clone();
        let is_pe_environment = config
            .system_info
            .as_ref()
            .map(|info| info.is_pe_environment)
            .unwrap_or_else(crate::core::disk::DiskManager::is_pe_environment);
        let partitions = config.partitions.clone();
        let mut download_controller = NativeDownloadController::default();
        let machine_environment = lr_core::windows_hardware::collect_machine_identity().environment;
        let mut pe_catalogue = PeCache::load().unwrap_or_default();
        let mut easy_controller = NativeEasyModeController::new(
            effective_easy_mode_enabled(app_config.easy_mode_enabled, is_pe_environment),
            app_config.easy_mode_settings_tip_dismissed,
        );
        let mut pending_easy_catalogue = None;
        if let Some(remote) = &config.remote_config {
            crate::utils::i18n::set_catalogue_translations(remote.catalogue_translations.clone());
            let catalogue = ConfigManager {
                systems: remote
                    .dl_content
                    .as_deref()
                    .map(ConfigManager::parse_system_list)
                    .unwrap_or_default(),
                pe_list: remote
                    .pe_content
                    .as_deref()
                    .map(ConfigManager::parse_pe_list)
                    .unwrap_or_default(),
                software_list: remote
                    .soft_content
                    .as_deref()
                    .map(ConfigManager::parse_software_list)
                    .unwrap_or_default(),
                software_categories: remote
                    .soft_content
                    .as_deref()
                    .map(ConfigManager::parse_software_categories)
                    .unwrap_or_default(),
                ..ConfigManager::default()
            };
            download_controller.replace_trusted_remote_catalogue(&catalogue);
            if !catalogue.pe_list.is_empty() {
                pe_catalogue = catalogue.pe_list.clone();
                if let Err(error) = PeCache::save(&catalogue.pe_list) {
                    log::warn!("保存 PE 目录缓存失败: {error}");
                }
            }
            let easy_config = remote
                .easy_content
                .as_deref()
                .and_then(|content| serde_json::from_str(content).ok());
            if easy_config
                .as_ref()
                .is_some_and(easy_catalogue_needs_resolution)
            {
                easy_controller.set_catalogue(None, true);
                pending_easy_catalogue = easy_config;
            } else {
                easy_controller.set_catalogue(easy_config.as_ref(), false);
            }
        }
        let (tool_worker_sender, tool_worker_messages) = std::sync::mpsc::channel();
        let dual_boot_auto_size_gib = Some(whole_gib_for_capacity(
            lr_core::custom_install::OPAQUE_IMAGE_FALLBACK_BYTES,
        ));
        Self {
            startup_presentation,
            page: Page::Install,
            dpi: 96,
            font: HFONT::default(),
            font_bold: HFONT::default(),
            font_brand: HFONT::default(),
            palette,
            brushes: Brushes::new(palette),
            handles: None,
            app_config,
            is_pe_environment,
            partitions,
            partition_refresh_generation: 0,
            partition_refresh_in_flight: false,
            partition_refresh_requested: false,
            quick_partition_refresh_requested: false,
            partition_refresh_error: None,
            partition_list_replacing: false,
            install_selection_update_pending: false,
            image_volumes: Vec::new(),
            install_volume_row_presented: false,
            install_volume_layout_transition: None,
            effective_image_path: None,
            xp_i386_source: None,
            mounted_iso: None,
            image_request_generation: 0,
            image_edit_programmatic_change: false,
            dual_boot_auto_size_gib,
            auto_image_discovery_pending: true,
            advanced_defaults_target: None,
            custom_unattend_path: String::new(),
            custom_unattend_error: None,
            source_has_unattend: false,
            pca_firmware: None,
            pca_detection_pending: false,
            pca_target_generation: 0,
            pca_target_key: None,
            pca_target_cache: None,
            pca_target_detection_pending: false,
            pca_target_detection_error: None,
            backup_page: None,
            download_page: None,
            download_controller,
            machine_environment,
            pe_catalogue,
            easy_page: None,
            easy_controller,
            pending_easy_catalogue,
            easy_catalogue_generation: 0,
            pending_easy_install: None,
            remote_image_download: None,
            pending_remote_install: None,
            pending_install_after_pe_download: None,
            pending_backup_after_pe_download: None,
            pending_expand_after_pe_download: None,
            expand_from_quick_partition: false,
            pending_bitlocker_gate: None,
            tools_page: None,
            hardware_page: None,
            hardware_copy_feedback: HardwareCopyFeedback::default(),
            about_page: None,
            advanced_page: None,
            progress_page: None,
            progress_visible: false,
            close_after_task: false,
            backup_execution: None,
            download_worker: None,
            download_follow_up: None,
            install_messages: None,
            install_cancel: None,
            install_progress_phase: None,
            install_auto_reboot: false,
            install_has_pending_first_logon_software: false,
            install_requires_secure_boot_disable: false,
            catalogue_messages: None,
            tool_dialogs: Vec::new(),
            tool_background_jobs: 0,
            write_task_gate: WriteTaskGate::default(),
            image_verify_cancel: None,
            mutating_tool_dialogs: Vec::new(),
            time_sync_dialog: None,
            network_reset_dialog: None,
            batch_format_dialog: None,
            batch_format_generation: 0,
            storage_driver_dialog: None,
            storage_driver_generation: 0,
            password_reset_dialog: None,
            password_reset_generation: 0,
            driver_transfer_dialog: None,
            boot_repair_dialog: None,
            boot_repair_generation: 0,
            preinstall_dialog: None,
            preinstall_selection_user_set: false,
            appx_dialog: None,
            appx_generation: 0,
            nvidia_dialog: None,
            nvidia_generation: 0,
            partition_copy_dialog: None,
            partition_copy_generation: 0,
            quick_partition_dialog: None,
            quick_partition_generation: 0,
            pending_quick_partition_command: None,
            bitlocker_manage_dialog: None,
            bitlocker_manage_generation: 0,
            pending_bitlocker_manage_command: None,
            expand_c_dialog: None,
            expand_c_analysis: None,
            expand_c_execution: None,
            hardware_inspector_dialog: None,
            hardware_inspector_generation: 0,
            feedback_prompt: None,
            pe_maintenance_dialog: None,
            tool_worker_sender,
            tool_worker_messages,
            advanced_visible: false,
            size_move_loop: false,
            live_resize: false,
            config,
        }
    }

    pub(super) fn has_active_long_task(&self) -> bool {
        self.backup_execution.is_some()
            || self.download_worker.is_some()
            || self.install_messages.is_some()
            || self.expand_c_execution.is_some()
            || self.image_verify_cancel.is_some()
    }

    pub(super) unsafe fn request_safe_close(&mut self, hwnd: HWND) {
        if self.close_after_task {
            return;
        }
        self.close_after_task = true;
        if let Some(execution) = &self.backup_execution {
            execution.request_cancel();
        }
        if let Some(worker) = &self.download_worker {
            let _ = worker.send(DownloadWorkerCommand::Cancel);
        }
        if let Some(cancel) = &self.install_cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if let Some(cancel) = &self.image_verify_cancel {
            cancel.store(true, Ordering::SeqCst);
        }
        if let Some(page) = &mut self.progress_page {
            let mut progress = page.state().clone();
            if progress.cancellable {
                progress.status = ProgressStatus::Cancelling;
                progress.current_step = crate::tr!("正在请求取消...");
                progress.status_text =
                    crate::tr!("窗口将在当前操作到达安全停止点或正常完成后关闭。");
                progress.cancellable = false;
                page.update(progress);
            }
        }
        self.show_information(
            hwnd,
            crate::tr!("正在安全结束操作"),
            crate::tr!("不能在安装、备份、下载或磁盘操作进行中直接退出。程序已请求取消；无法立即中断的阶段完成后，窗口将自动关闭。"),
        );
    }
}
