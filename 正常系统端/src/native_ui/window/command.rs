use super::*;

pub(super) unsafe fn dispatch_command(
    hwnd: HWND,
    state: Option<&mut NativeWindow>,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(state) = state {
        let command_id = (wparam.0 & 0xffff) as u16;
        let notification = ((wparam.0 >> 16) & 0xffff) as u16;
        let source = HWND(lparam.0 as *mut _);
        if is_non_click_button_notification(source, notification) {
            return LRESULT(0);
        }
        if state.handle_tool_content_action(command_id, source) {
            return LRESULT(0);
        }
        if command_id == crate::native_ui::preinstall_dialog::ID_PREINSTALL_AUTO_SELECT {
            if notification == BN_CLICKED as u16 {
                if let Some(dialog) = &mut state.preinstall_dialog {
                    dialog.toggle_auto_select();
                }
            }
            return LRESULT(0);
        }
        if NativeHardwareInspectorDialog::owns_command(command_id) {
            if notification == BN_CLICKED as u16 {
                if let Some(dialog) = &mut state.hardware_inspector_dialog {
                    dialog.handle_command(command_id);
                }
            }
            return LRESULT(0);
        }
        if NativeQuickPartitionDialog::owns_command(command_id) {
            if let Some(dialog) = &mut state.quick_partition_dialog {
                state.pending_quick_partition_command = dialog.handle_command(command_id);
            }
            return LRESULT(0);
        }
        if NativeBitLockerManageDialog::owns_command(command_id) {
            if let Some(dialog) = &mut state.bitlocker_manage_dialog {
                state.pending_bitlocker_manage_command = dialog.handle_command(command_id);
            }
            return LRESULT(0);
        }
        if NativeBatchFormatDialog::owns_command(command_id) {
            if let Some(dialog) = &mut state.batch_format_dialog {
                dialog.handle_command(command_id);
            }
            return LRESULT(0);
        }
        if NativeAppxDialog::accepts_command(command_id, notification) {
            let outcome = state
                .appx_dialog
                .as_mut()
                .map(|dialog| dialog.handle_command(command_id));
            match outcome {
                Some(Ok(Some(
                    crate::core::native_appx_selection::NativeAppxDialogIntent::LoadPackages {
                        inventory_target,
                    },
                ))) => state.start_appx_packages(inventory_target),
                Some(Err(error)) => {
                    if let Some(dialog) = &mut state.appx_dialog {
                        dialog.set_status(error.to_string());
                        dialog.show_modeless();
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        let driver_browse = state
            .driver_transfer_dialog
            .as_ref()
            .and_then(|dialog| dialog.intent_for_command(command_id));
        if matches!(
            driver_browse,
            Some(crate::core::native_driver_transfer::DriverTransferIntent::BrowseDirectory(_))
        ) {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                if let Some(dialog) = &mut state.driver_transfer_dialog {
                    dialog.set_directory(&path.to_string_lossy());
                    dialog.show_modeless();
                }
            } else if let Some(dialog) = &mut state.driver_transfer_dialog {
                dialog.show_modeless();
            }
            return LRESULT(0);
        }
        if let Some(dialog) = &mut state.driver_transfer_dialog {
            if dialog.handle_command(command_id) {
                return LRESULT(0);
            }
        }
        let advanced_intent = state
            .advanced_page
            .as_ref()
            .and_then(|page| page.intent_for_command(command_id));
        match advanced_intent {
            Some(AdvancedPageIntent::Browse(target)) => {
                state.browse_advanced_path(target);
            }
            Some(AdvancedPageIntent::SelectPreinstalledSoftware) => {
                if state
                    .preinstall_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.shell.activate_if_visible())
                {
                    return LRESULT(0);
                }
                let categories = state.download_controller.preinstall_software_categories();
                if categories.is_empty() {
                    log::warn!("预装应用目录当前不可用，不显示选择窗口");
                    return LRESULT(0);
                }
                let selected = state
                    .app_config
                    .install_prefs
                    .advanced_options
                    .preinstalled_software
                    .clone();
                // 打开时不再自动勾选。检测到的“目标系统已安装且在目录里”的软件只作为对话框
                // 顶部“自动勾选”按钮的建议，按一次勾上，再按一次取消。
                let suggested = match state
                .selected_partition_record()
                .map(|partition| partition.letter.clone())
            {
                Some(target) => match crate::core::native_software_detection::detect_installed_display_names(&target)
                    .and_then(|installed| {
                        crate::core::native_software_detection::default_packages_for_installed_names(
                            &categories,
                            &installed,
                        )
                    }) {
                    Ok(defaults) => {
                        log::info!(
                            "[SOFTWARE DETECTION] target={} matched {} server-catalogue application(s) for the auto-select button",
                            target,
                            defaults.len()
                        );
                        defaults
                    }
                    Err(error) => {
                        log::warn!(
                            "[SOFTWARE DETECTION] target={} auto-select suggestions unavailable: {error:#}",
                            target
                        );
                        Vec::new()
                    }
                },
                None => Vec::new(),
            };
                let _ = state.preinstall_selection_user_set;
                match NativePreinstallDialog::create(hwnd, categories, &selected, &suggested) {
                    Ok(mut dialog) => {
                        dialog.show_modeless();
                        state.preinstall_dialog = Some(dialog);
                        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
                    }
                    Err(error) => {
                        log::error!("创建预装应用选择窗口失败: {error}");
                    }
                }
                return LRESULT(0);
            }
            None => {}
        }
        if notification == EN_CHANGE as u16 {
            let control = HWND(lparam.0 as *mut _);
            if let Some(dialog) = &mut state.bitlocker_manage_dialog {
                if dialog.owns_credential(control) {
                    dialog.handle_credential_changed();
                    return LRESULT(0);
                }
            }
            if let Some(dialog) = &mut state.expand_c_dialog {
                if dialog.owns_target_edit(control) {
                    dialog.handle_target_edit_changed();
                }
            }
        }
        if notification == CBN_SELCHANGE as u16 {
            let control = HWND(lparam.0 as *mut _);
            if let Some(dialog) = &mut state.quick_partition_dialog {
                if dialog.owns_choice(control) {
                    dialog.handle_choice_changed(control);
                    return LRESULT(0);
                }
            }
            if let Some(dialog) = &mut state.bitlocker_manage_dialog {
                if dialog.owns_choice(control) {
                    dialog.handle_choice_changed(control);
                    return LRESULT(0);
                }
            }
            let copy_request = if let Some(dialog) = &mut state.partition_copy_dialog {
                if dialog.owns_choice(control) {
                    dialog.handle_choice_changed(control)
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(request) = copy_request {
                state.start_partition_copy_resume_check(state.partition_copy_generation, request);
                return LRESULT(0);
            }
            if let Some(dialog) = &mut state.nvidia_dialog {
                if dialog.owns_target_combo(control) {
                    dialog.handle_target_changed();
                    return LRESULT(0);
                }
            }
            if let Some(dialog) = &mut state.boot_repair_dialog {
                if dialog.owns_target_combo(control) {
                    dialog.handle_target_changed();
                    return LRESULT(0);
                }
            }
            if let Some(dialog) = &mut state.storage_driver_dialog {
                if dialog.owns_target(control) {
                    dialog.handle_target_changed();
                    return LRESULT(0);
                }
            }
            let password_target = if let Some(dialog) = &mut state.password_reset_dialog {
                if dialog.owns_target_combo(control) {
                    dialog.handle_target_changed()
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(PasswordResetDialogIntent::LoadAccounts(target)) = password_target {
                state.start_password_reset_accounts(state.password_reset_generation, target);
                return LRESULT(0);
            }
            if let Some(dialog) = state
                .mutating_tool_dialogs
                .iter_mut()
                .find(|dialog| dialog.owns_choice(control))
            {
                dialog.handle_choice_changed(control);
            }
            let dynamic = state
                .mutating_tool_dialogs
                .iter_mut()
                .find(|dialog| dialog.owns_first_choice(control))
                .and_then(|dialog| {
                    let kind = dialog.kind();
                    dialog
                        .begin_dynamic_inventory_load()
                        .map(|(target, generation)| (kind, target, generation))
                });
            if let Some((kind, target, generation)) = dynamic {
                state.start_dynamic_tool_inventory(kind, target, generation);
            }
        }
        if notification == LBN_SELCHANGE as u16 {
            let control = HWND(lparam.0 as *mut _);
            if let Some(dialog) = &mut state.password_reset_dialog {
                if dialog.owns_account_list(control) {
                    dialog.handle_account_changed();
                    return LRESULT(0);
                }
            }
        }
        let wifi_toggled = notification == 0
            && state
                .advanced_page
                .as_ref()
                .is_some_and(|page| page.handles().system_checks[9] == HWND(lparam.0 as *mut _));
        if wifi_toggled {
            state.handle_wifi_migration_toggle(hwnd);
        }
        if notification == BN_CLICKED as u16 {
            let control = HWND(lparam.0 as *mut _);
            if let Some(page) = &state.advanced_page {
                if page.owns_dependency_toggle(control) {
                    page.handle_dependency_toggle(control);
                }
            }
        }
        match command_id {
            ID_NAV_INSTALL => state.navigate_to(hwnd, Page::Install),
            ID_NAV_BACKUP => state.navigate_to(hwnd, Page::Backup),
            ID_NAV_DOWNLOAD if !state.easy_mode_enabled() => {
                state.navigate_to(hwnd, Page::Download)
            }
            ID_NAV_TOOLS if !state.easy_mode_enabled() => state.navigate_to(hwnd, Page::Tools),
            ID_NAV_HARDWARE => state.navigate_to(hwnd, Page::Hardware),
            ID_NAV_ABOUT => state.navigate_to(hwnd, Page::About),
            ID_ADVANCED if state.page == Page::Hardware => state.save_hardware_report(hwnd),
            ID_ADVANCED => state.toggle_advanced_page(hwnd),
            ID_FORMAT => {
                state.persist_install_preferences();
                state.update_unattend_conflict();
                state.update_install_primary_state();
            }
            ID_BOOT => {
                state.persist_install_preferences();
                state.update_advanced_install_context();
                state.request_pca_target_detection(hwnd);
                state.update_pca_detection_status();
                state.update_install_primary_state();
            }
            ID_REBOOT | ID_DRIVER_COMBO => state.persist_install_preferences(),
            ID_BOOT_COMBO if notification == CBN_SELCHANGE as u16 => {
                state.persist_install_preferences();
                state.update_advanced_install_context();
                state.request_pca_target_detection(hwnd);
                state.update_pca_detection_status();
                state.update_install_primary_state();
            }
            ID_CUSTOM_INSTALL_MODE if notification == CBN_SELCHANGE as u16 => {
                state.sync_install_preferences_from_controls();
                state.sync_dual_boot_size_with_selected_image();
                // Full-disk and dual-boot modes cannot keep personal files; refresh the
                // advanced page so that option disappears (and is cleared) immediately.
                state.update_advanced_install_context();
                state.layout(hwnd);
                state.update_install_primary_state();
                redraw::invalidate_client_tree(hwnd);
            }
            ID_DUAL_BOOT_SIZE if notification == EN_CHANGE as u16 => {
                state.note_dual_boot_size_edited();
                state.update_install_primary_state();
            }
            ID_PCA_MODE if notification == CBN_SELCHANGE as u16 => {
                state.persist_install_preferences();
                if let (Some(handles), Some(error)) = (state.handles, state.pca_selection_error()) {
                    set_text(handles.status, &error);
                }
                state.update_install_primary_state();
            }
            ID_BROWSE => state.browse_for_image(hwnd),
            crate::native_ui::pages::backup::ID_BROWSE => {
                state.browse_for_backup();
                state.update_backup_primary_state();
            }
            crate::native_ui::pages::backup::ID_FORMAT => {
                if let Some(page) = &state.backup_page {
                    page.update_format_controls();
                }
                state.update_backup_primary_state();
            }
            crate::native_ui::pages::backup::ID_SWM_SIZE
            | crate::native_ui::pages::backup::ID_SAVE_PATH
            | crate::native_ui::pages::backup::ID_NAME
            | crate::native_ui::pages::backup::ID_DESCRIPTION
            | crate::native_ui::pages::backup::ID_INCREMENTAL => {
                state.update_backup_primary_state();
            }
            ID_REFRESH => {
                if state.refresh_partitions() {
                    state.request_pca_target_detection(hwnd);
                    state.update_pca_detection_status();
                }
                state.update_install_primary_state();
            }
            ID_IMAGE_EDIT if notification == EN_CHANGE as u16 => {
                state.handle_image_edit_changed(hwnd)
            }
            ID_IMAGE_EDIT if notification == EN_KILLFOCUS as u16 => state.commit_image_edit(hwnd),
            ID_IMAGE_EDIT => {}
            ID_IMAGE_VOLUME if notification == CBN_SELCHANGE as u16 => {
                state.sync_dual_boot_size_with_selected_image();
                state.refresh_source_unattend();
                state.update_unattend_conflict();
                state.update_storage_driver_default();
                state.update_advanced_install_context();
                state.request_pca_target_detection(hwnd);
                state.update_pca_detection_status();
                state.update_install_primary_state();
            }
            ID_UNATTEND => {
                state.persist_install_preferences();
                state.update_advanced_install_context();
                state.update_unattend_controls_visibility();
                state.update_install_primary_state();
                state.redraw_install_volume_layout_frame(hwnd, None);
            }
            ID_UNATTEND_BROWSE => state.browse_for_unattend(),
            ID_UNATTEND_CLEAR => state.clear_custom_unattend(),
            ID_AUTOMATION_EXPORT => state.export_current_automation(hwnd),
            ID_PRIMARY => state.handle_primary_action(hwnd),
            _ => {}
        }
        if matches!(
            command_id,
            ID_CANCEL_OPERATION | ID_PROGRESS_PRIMARY | ID_PROGRESS_SECONDARY
        ) {
            if let Some(intent) = state
                .progress_page
                .as_ref()
                .and_then(|page| page.command_intent(command_id))
            {
                state.handle_progress_command(hwnd, intent);
            }
        }
        if state.page == Page::Install && state.easy_mode_enabled() {
            if let Some(command) = EasyModePage::command(command_id) {
                let is_combo = matches!(
                    command,
                    EasyModeCommand::SelectSystem | EasyModeCommand::SelectVolume
                );
                if !is_combo || notification == CBN_SELCHANGE as u16 {
                    state.handle_easy_mode_command(hwnd, command);
                }
            }
        } else if state.page == Page::Download {
            if let Some(intent) = DownloadPage::command_intent(command_id) {
                state.handle_download_intent(hwnd, intent);
            }
        } else if state.page == Page::Tools {
            if let Some(intent) = ToolsPage::command_intent(command_id) {
                state.handle_tool_intent(hwnd, intent);
            }
        } else if state.page == Page::Hardware {
            if HardwareInfoPage::command_intent(command_id) == Some(InfoIntent::SaveHardwareText) {
                state.save_hardware_report(hwnd);
            }
        } else if state.page == Page::About {
            match AboutPage::command_intent(command_id) {
                Some(InfoIntent::OpenLink(link)) => state.open_about_link(hwnd, link),
                Some(InfoIntent::ToggleEasyMode) if notification == CBN_SELCHANGE as u16 => {
                    let is_pe = state
                        .config
                        .system_info
                        .as_ref()
                        .is_some_and(|info| info.is_pe_environment);
                    let mode = state.about_page.as_ref().map(|page| page.selected_mode());
                    if let (false, Some(mode)) = (is_pe, mode) {
                        state.apply_ui_mode(hwnd, mode);
                    }
                }
                Some(InfoIntent::SelectLanguage) if notification == CBN_SELCHANGE as u16 => {
                    let language = state
                        .about_page
                        .as_ref()
                        .and_then(|page| page.selected_language_code());
                    if let Some(language) = language {
                        if language != state.app_config.language {
                            state.app_config.set_language(&language);
                            state.relocalize_after_language_change(hwnd);
                        }
                    }
                }
                Some(InfoIntent::RefreshLanguages) => {
                    if let Some(page) = &state.about_page {
                        page.refresh_language_choices();
                    }
                }
                Some(InfoIntent::ToggleLogging) => {
                    if let Some(page) = &state.about_page {
                        let enabled = page.logging_enabled();
                        state.app_config.set_log_enabled(enabled);
                        page.set_logging_enabled(enabled);
                    }
                }
                Some(InfoIntent::ToggleAutomationExport) => {
                    if let Some(page) = &state.about_page {
                        let enabled = page.automation_export_enabled();
                        state.app_config.set_automation_export_enabled(enabled);
                        page.set_automation_export_enabled(enabled);
                        state.layout_page_switch_chrome(hwnd);
                    }
                }
                Some(InfoIntent::ToggleAutomaticFeedback) => {
                    if let Some(page) = &state.about_page {
                        let enabled = page.automatic_feedback_enabled();
                        state.app_config.set_automatic_feedback_enabled(enabled);
                        let _ = state.app_config.save();
                    }
                }
                Some(InfoIntent::ToggleUpdateCheck) => {
                    if let Some(page) = &state.about_page {
                        let enabled = page.update_check_enabled();
                        state.app_config.set_update_check_enabled(enabled);
                        log::info!(
                            "[UPDATE] 用户{}了“自动检查更新”，下次启动生效",
                            if enabled { "开启" } else { "关闭" }
                        );
                    }
                }
                Some(InfoIntent::SelectWimEngine) => {
                    if let Some(page) = &state.about_page {
                        state.app_config.set_wim_engine(page.selected_wim_engine());
                    }
                }
                Some(InfoIntent::SelectDownloadThreads) if notification == CBN_SELCHANGE as u16 => {
                    if let Some(page) = &state.about_page {
                        state
                            .app_config
                            .set_download_threads(page.selected_download_threads());
                    }
                }
                Some(InfoIntent::OpenLogDirectory) => state.open_log_directory(hwnd),
                _ => {}
            }
        }
    }
    LRESULT(0)
}
