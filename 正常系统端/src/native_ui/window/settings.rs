use super::*;

impl NativeWindow {
    unsafe fn install_control_snapshot(&self) -> Option<InstallControlSnapshot> {
        let Some(h) = &self.handles else {
            return None;
        };
        let checked = |control: HWND| SendMessageW(control, 0x00F0, WPARAM(0), LPARAM(0)).0 == 1;
        Some(InstallControlSnapshot {
            custom_mode_index: SendMessageW(h.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0,
            format_partition: checked(h.format),
            repair_boot: checked(h.boot),
            unattended_install: checked(h.unattend),
            auto_reboot: checked(h.reboot),
            driver_index: SendMessageW(h.driver, 0x0147, WPARAM(0), LPARAM(0)).0,
            boot_mode_index: SendMessageW(h.boot_mode, 0x0147, WPARAM(0), LPARAM(0)).0,
            pca_mode_index: SendMessageW(h.pca_mode, 0x0147, WPARAM(0), LPARAM(0)).0,
        })
    }

    pub(super) unsafe fn sync_install_preferences_from_controls(&mut self) {
        if let Some(snapshot) = self.install_control_snapshot() {
            snapshot.apply_to(&mut self.app_config.install_prefs);
        }
    }

    pub(super) unsafe fn persist_install_preferences(&mut self) {
        self.sync_install_preferences_from_controls();
        if let Err(error) = self.app_config.save() {
            log::warn!("保存原生 UI 安装偏好失败: {error}");
        }
    }

    pub(super) unsafe fn synchronize_install_state(&mut self, boundary: AdvancedStateBoundary) {
        let policy = advanced_state_policy(self.advanced_visible, boundary);
        if policy.capture_install_controls {
            self.sync_install_preferences_from_controls();
        }
        if policy.capture_advanced_controls {
            if let Some(advanced) = &self.advanced_page {
                let data = &mut self.app_config.install_prefs.advanced_options;
                advanced.read_into(data);
                data.apply_runtime_defaults();
                log::info!(
                    "[ADVANCED STATE] captured boundary={} update={} defender={} reserved_storage={} remove_apps={}",
                    boundary.label(),
                    data.disable_windows_update,
                    data.disable_windows_defender,
                    data.disable_reserved_storage,
                    data.remove_uwp_apps
                );
            } else {
                log::warn!(
                    "[ADVANCED STATE] advanced page is visible without controls at boundary={}; retaining the in-memory model",
                    boundary.label()
                );
            }
        }
        if policy.persist_preferences {
            if let Err(error) = self.app_config.save() {
                // Preferences are already captured in memory. A local config write failure must
                // not interrupt installation or turn an optional optimization into a blocking UI.
                log::warn!(
                    "[ADVANCED STATE] failed to persist preferences at boundary={}; continuing with the in-memory snapshot: {error}",
                    boundary.label()
                );
            }
        }
    }

    pub(super) unsafe fn update_unattend_controls_visibility(&self) {
        let Some(handles) = &self.handles else { return };
        let visible = self.page == Page::Install
            && !self.easy_mode_enabled()
            && !self.advanced_visible
            && !self.progress_visible
            && self.app_config.ui_mode() == crate::core::app_config::UiMode::Advanced
            && SendMessageW(handles.unattend, 0x00F0, WPARAM(0), LPARAM(0)).0 == 1;
        let command = if visible { SW_SHOW } else { SW_HIDE };
        let _ = ShowWindow(handles.unattend_browse, command);
        let _ = ShowWindow(handles.unattend_path, command);
        let _ = ShowWindow(
            handles.unattend_clear,
            if visible && !self.custom_unattend_path.trim().is_empty() {
                SW_SHOW
            } else {
                SW_HIDE
            },
        );
    }

    pub(super) unsafe fn browse_for_unattend(&mut self) {
        let mut dialog = rfd::FileDialog::new();
        if self.xp_i386_source.is_some() {
            dialog = dialog
                .add_filter(crate::tr!("XP/2003 应答文件"), &["sif"])
                .add_filter(crate::tr!("所有文件"), &["*"]);
        } else {
            dialog = dialog
                .add_filter(crate::tr!("无人值守文件"), &["xml"])
                .add_filter(crate::tr!("所有文件"), &["*"]);
        }
        let Some(path) = dialog.pick_file() else {
            return;
        };
        let path_text = path.to_string_lossy().into_owned();
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                let body = content.trim_start_matches('\u{feff}');
                let is_sif = path_text.to_ascii_lowercase().ends_with(".sif")
                    || body.trim_start().starts_with('[');
                self.custom_unattend_error = if is_sif {
                    crate::core::install_config::validate_winnt_sif(&content).err()
                } else {
                    crate::core::install_config::validate_unattend_xml(&content).err()
                };
                self.custom_unattend_path = path_text;
            }
            Err(error) => {
                self.custom_unattend_path = path_text;
                self.custom_unattend_error = Some(error.to_string());
            }
        }
        if let Some(handles) = &self.handles {
            let text = match &self.custom_unattend_error {
                Some(error) => crate::tr!("无人值守文件语法错误：{}（已禁用安装）", error),
                None => crate::tr!("已选择：{}", self.custom_unattend_path),
            };
            set_text(handles.unattend_path, &text);
        }
        self.update_unattend_controls_visibility();
        self.update_advanced_install_context();
        self.update_install_primary_state();
    }

    pub(super) unsafe fn clear_custom_unattend(&mut self) {
        self.custom_unattend_path.clear();
        self.custom_unattend_error = None;
        if let Some(handles) = &self.handles {
            set_text(
                handles.unattend_path,
                &crate::tr!("未选择则使用内置生成的无人值守配置"),
            );
        }
        self.update_unattend_controls_visibility();
        self.update_install_primary_state();
    }

    pub(super) unsafe fn toggle_advanced_page(&mut self, hwnd: HWND) {
        if self.advanced_page.is_none() {
            return;
        }
        if self.advanced_visible {
            // `select_page_impl` owns the page-exit capture and best-effort persistence. Keeping a
            // single exit boundary prevents this button path from diverging from navigation.
            self.select_page(hwnd, Page::Install);
            return;
        }
        // Re-detect on every opening unless a profile is already captured: a Wi-Fi connection
        // made after the first opening must not stay hidden for the rest of the session.
        if !self.advanced_visible
            && self
                .app_config
                .install_prefs
                .advanced_options
                .wifi_profile_xml
                .trim()
                .is_empty()
        {
            let available = crate::core::native_wifi::connected_wifi_available().unwrap_or(false);
            self.app_config.install_prefs.advanced_options.wifi_detected = Some(available);
        }
        self.update_advanced_install_context();
        let Some(h) = &self.handles else { return };

        // The same owner-draw button is reused at a different position as “Save and return”.
        // Clear the hot/pressed state left by the click before moving it; otherwise the old
        // pointer position does not generate WM_MOUSELEAVE until the user moves the mouse and
        // the stale button surface can cover the first frame at its new position.
        let _ = SendMessageW(h.advanced, WM_CANCELMODE, WPARAM(0), LPARAM(0));
        let redraw = redraw::begin_page_transition(hwnd, "切换高级选项");
        self.advanced_visible = true;
        if let Some(advanced) = &self.advanced_page {
            // Hidden child controls are not authoritative. Publish the latest in-memory model on
            // every entry so a previous page session or late background refresh cannot reappear.
            advanced.apply(&self.app_config.install_prefs.advanced_options);
            let ssid = self
                .app_config
                .install_prefs
                .advanced_options
                .wifi_ssid
                .as_str();
            advanced.set_wifi_caption((!ssid.is_empty()).then_some(ssid));
        }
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
            h.pca_label,
            h.pca_mode,
            h.automation_export,
            h.refresh,
            h.primary,
        ]
        .into_iter()
        .chain(custom_install_mode_controls(h))
        {
            let _ = ShowWindow(control, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
        }
        set_text(h.title, &crate::tr!("高级选项"));
        set_text(
            h.description,
            &crate::tr!("配置系统优化、驱动、脚本和兼容性选项。"),
        );
        set_text(h.advanced, &crate::tr!("保存并返回"));
        if let Some(advanced) = &self.advanced_page {
            advanced.show(true);
            // Dialog shells reassert descendant themes after their final ShowWindow pass. Do the
            // same for this embedded page so its checkboxes use exactly the same shared painter
            // and current light/dark palette as controls that were visible during startup.
            advanced.apply_theme(self.control_palette());
        }
        // The advanced page leaves only “Save and return” in the global command bar. Repack it
        // after hiding the normal Install commands rather than retaining the three-button layout.
        self.layout(hwnd);
        if redraw.is_some() {
            redraw::resume(hwnd, redraw);
        } else {
            let _ = RedrawWindow(
                hwnd,
                None,
                None,
                RDW_INVALIDATE | RDW_FRAME | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
        }
    }

    pub(super) unsafe fn update_install_primary_state(&mut self) {
        // Creating an EDIT control with non-empty initial text synchronously sends EN_CHANGE to
        // its parent before `create_children` has published the complete `Handles` set.  Startup
        // notifications are not user input and must not run validation against a half-built UI.
        // A panic here crosses the Win32 callback boundary and terminates the GUI process with
        // FAST_FAIL_FATAL_APP_EXIT before the main window can be shown.
        if self.handles.is_none() {
            return;
        }
        // Programmatic defaults (CB_SETCURSEL/BM_SETCHECK) do not emit CBN_SELCHANGE or
        // BN_CLICKED. Synchronize the visible controls first so the enabled state and the click
        // path both use the same current preferences even before the user touches a ComboBox.
        self.sync_install_preferences_from_controls();
        let validation = self.install_intent();
        let pca_pending = pca_pending_status(
            self.pca_selection_is_relevant(),
            self.pca_detection_pending,
            self.pca_target_detection_pending,
        )
        .is_some();
        let enabled = install_primary_enabled(validation.is_ok(), pca_pending);
        if !may_publish_install_chrome(self.page, self.advanced_visible, self.progress_visible) {
            return;
        }
        let Some(h) = &self.handles else { return };
        let was_enabled = IsWindowEnabled(h.primary).as_bool();
        if was_enabled != enabled {
            let _ = EnableWindow(h.primary, enabled);
            let _ = InvalidateRect(h.primary, None, false);
            if was_enabled && !enabled {
                if let Err(error) = validation {
                    log::warn!("安装按钮因校验状态变化被禁用: {error:?}");
                    if !pca_pending {
                        self.set_footer_status(&error.to_string());
                    }
                }
            }
        }
        // Selection changes can move an already-enabled install intent back behind either PCA
        // probe. Keep the dedicated loading text authoritative instead of replacing it with the
        // generic validation error emitted while disabling the command.
        if pca_pending {
            self.update_pca_detection_status();
        }
    }

    pub(super) unsafe fn update_backup_primary_state(&self) {
        if self.page != Page::Backup {
            return;
        }
        let (Some(handles), Some(page)) = (&self.handles, &self.backup_page) else {
            return;
        };
        let rows: Vec<_> = self
            .partitions
            .iter()
            .map(|partition| BackupPartitionRow {
                volume: partition.letter.clone(),
                total_size: String::new(),
                used_size: String::new(),
                label: partition.label.clone(),
                bitlocker: localized_bitlocker_status(&partition.bitlocker_status),
                status: String::new(),
                has_windows: partition.has_windows,
                is_system_partition: partition.is_system_partition,
            })
            .collect();
        let state = page.read_state();
        let is_pe_environment = crate::core::disk::DiskManager::is_pe_environment();
        page.update_source_warning(&rows, is_pe_environment);
        let mut enabled = state.validate(&rows).is_ok();
        if let Some(index) = state.source_partition {
            let requires_pe = rows
                .get(index)
                .is_some_and(|partition| partition.is_system_partition)
                && !is_pe_environment;
            if requires_pe && self.available_pe().is_empty() {
                enabled = false;
                set_text(
                    page.handles().warning,
                    &crate::tr!("备份当前系统分区需要可用的 PE 环境。"),
                );
            }
        }
        if IsWindowEnabled(handles.primary).as_bool() != enabled {
            let _ = EnableWindow(handles.primary, enabled);
            let _ = InvalidateRect(handles.primary, None, false);
        }
    }

    pub(super) unsafe fn handle_install_partition_changed(&mut self, hwnd: HWND) {
        let Some(handles) = &self.handles else { return };
        let target = self.selected_install_target();
        if target
            .as_ref()
            .is_some_and(|target| target.is_current_system || target.has_windows)
        {
            let _ = SendMessageW(handles.format, 0x00F1, WPARAM(1), LPARAM(0));
            let _ = SendMessageW(handles.boot, 0x00F1, WPARAM(1), LPARAM(0));
            self.app_config.install_prefs.format_partition = true;
            self.app_config.install_prefs.repair_boot = true;
            if let Err(error) = self.app_config.save() {
                log::warn!("保存目标分区推荐安装选项失败: {error}");
            }
        }
        self.layout(hwnd);
        self.apply_unattend_default();
        self.update_unattend_conflict();
        self.update_storage_driver_default();
        self.update_advanced_install_context();
        self.request_pca_target_detection(hwnd);
        self.update_pca_detection_status();
        self.update_install_primary_state();
        redraw::invalidate_client_tree(hwnd);
    }

    pub(super) unsafe fn update_unattend_conflict(&mut self) {
        let Some(handles) = &self.handles else { return };
        // 目标安装分区中的 Panther/Sysprep 文件属于旧系统，格式化后会被删除，不能
        // 用来推断本次所选镜像是否自带应答文件。冲突判断只看源镜像/安装介质。
        let _ = EnableWindow(handles.unattend, true);
        self.update_unattend_controls_visibility();
    }

    pub(super) unsafe fn refresh_source_unattend(&mut self) {
        let (path, index) = if let Some(path) = self.xp_i386_source.as_deref() {
            (path, 1)
        } else if let Some(path) = self.effective_image_path.as_deref() {
            let index = self
                .handles
                .and_then(|handles| {
                    usize::try_from(
                        SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0,
                    )
                    .ok()
                })
                .and_then(|selected| self.image_volumes.get(selected))
                .or_else(|| self.image_volumes.first())
                .map_or(1, |image| image.index);
            (path, index)
        } else {
            self.source_has_unattend = false;
            self.apply_unattend_default();
            return;
        };
        self.source_has_unattend = crate::core::native_image_source::source_has_unattend(
            std::path::Path::new(path),
            index,
        );
        self.apply_unattend_default();
    }

    pub(super) unsafe fn apply_unattend_default(&mut self) {
        let Some(handles) = self.handles else { return };
        let enabled = unattended_checked_for_source_preference(
            self.app_config.install_prefs.unattended_install,
            self.source_has_unattend,
        );
        let _ = SendMessageW(
            handles.unattend,
            0x00F1,
            WPARAM(usize::from(enabled)),
            LPARAM(0),
        );
        self.update_unattend_controls_visibility();
    }

    pub(super) unsafe fn update_advanced_install_context(&mut self) {
        // Capture under the old capability set before rows are hidden or reshaped. Otherwise a
        // late image/unattend callback can make `read_into` skip the user's last visible edit.
        self.synchronize_install_state(AdvancedStateBoundary::ContextRefresh);
        self.sync_dual_boot_size_with_selected_image();
        let Some(handles) = &self.handles else { return };
        let selected_index = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
        let selected = usize::try_from(selected_index)
            .ok()
            .and_then(|index| self.image_volumes.get(index));
        let capabilities = AdvancedOptionCapabilities::for_target(
            selected.and_then(|image| image.major_version),
            selected.and_then(|image| image.minor_version),
            selected.and_then(|image| image.build),
            self.xp_i386_source.is_some(),
        );
        #[cfg(feature = "non-elevated-tests")]
        let capabilities = if std::env::var_os("LETRECOVERY_UI_TEST_IMAGE_VOLUME")
            .is_some_and(|fixture| fixture.to_string_lossy().eq_ignore_ascii_case("windows7"))
        {
            // Startup inventory reconciliation intentionally owns the production vector. The
            // non-elevated visual fixture has no real image worker, so keep its declared version
            // available after that reconciliation solely for deterministic pixel QA.
            AdvancedOptionCapabilities::for_target(Some(6), Some(1), Some(7_601), false)
        } else {
            capabilities
        };
        let show_pca = self.page == Page::Install
            && !self.easy_mode_enabled()
            && !self.advanced_visible
            && !self.progress_visible
            && self.pca_selection_is_relevant();
        let pca_command = if show_pca { SW_SHOW } else { SW_HIDE };
        let _ = ShowWindow(handles.pca_label, pca_command);
        let _ = ShowWindow(handles.pca_mode, pca_command);
        let unattended_enabled =
            SendMessageW(handles.unattend, 0x00F0, WPARAM(0), LPARAM(0)).0 == 1;
        let source_is_gho = self.effective_image_path.as_deref().is_some_and(|path| {
            let extension = std::path::Path::new(path)
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            extension.eq_ignore_ascii_case("gho") || extension.eq_ignore_ascii_case("ghs")
        });
        // Mirror the install-time gate in `NativeInstallState::start_intent`: keeping personal
        // files needs full Windows (never PE), "reinstall the selected partition" mode, a target
        // that already contains Windows and a Windows 7+ WIM/ESD/SWM source. Offering it anywhere
        // else only produced "安装未开始" after the user pressed Install.
        let custom_mode_index = SendMessageW(handles.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0;
        let image_major = selected.and_then(|image| image.major_version);
        let target_has_windows = self
            .selected_install_target()
            .is_some_and(|target| target.has_windows);
        let personal_files_available = !self.is_pe_environment
            && custom_mode_index <= 0
            && self.xp_i386_source.is_none()
            && !source_is_gho
            && image_major.is_none_or(|major| major >= 6)
            && target_has_windows;
        if !personal_files_available {
            // The page is not always visible when the context changes, so clear the captured
            // session value as well; otherwise a hidden, previously checked option still blocks.
            let options = &mut self.app_config.install_prefs.advanced_options;
            options.preserve_personal_files = false;
        }
        // LetRecovery imports a migrated Wi-Fi profile only through its own first-logon
        // finalizer, which exists only with the built-in answer file.
        let builtin_unattend = unattended_enabled && self.custom_unattend_path.trim().is_empty();
        let wifi_detected = self
            .app_config
            .install_prefs
            .advanced_options
            .wifi_detected
            .unwrap_or(false);
        if let Some(page) = &mut self.advanced_page {
            let preinstall_catalogue_available = !self
                .download_controller
                .preinstall_software_categories()
                .is_empty();
            let vmware_tools_available = self.machine_environment == MachineEnvironment::Vmware
                && self.download_controller.vmware_tools_entry().is_some();
            page.set_context(AdvancedPageContext {
                unattended_enabled,
                builtin_administrator_available: unattended_enabled
                    && self.custom_unattend_path.trim().is_empty()
                    && !capabilities.xp
                    && !source_is_gho,
                wifi_available: builtin_unattend && wifi_detected,
                preinstall_catalogue_available,
                vmware_tools_available,
                target_capabilities: capabilities,
                personal_files_available,
                expert_options_visible: self.app_config.ui_mode()
                    == crate::core::app_config::UiMode::Advanced,
            });
        }
    }

    pub(super) unsafe fn handle_wifi_migration_toggle(&mut self, hwnd: HWND) {
        let Some(page) = &self.advanced_page else {
            return;
        };
        let checkbox = page.handles().system_checks[9];
        let checked = SendMessageW(checkbox, 0x00F0, WPARAM(0), LPARAM(0)).0 == 1;
        if !checked {
            let data = &mut self.app_config.install_prefs.advanced_options;
            data.migrate_wifi = false;
            data.wifi_profile_xml.clear();
            data.wifi_ssid.clear();
            page.set_wifi_caption(None);
            return;
        }
        match crate::core::native_wifi::capture_connected_wifi() {
            Ok(profile) => {
                let data = &mut self.app_config.install_prefs.advanced_options;
                data.migrate_wifi = true;
                data.wifi_detected = Some(true);
                data.wifi_ssid = profile.ssid;
                data.wifi_profile_xml = profile.xml;
                page.set_wifi_caption(Some(&data.wifi_ssid));
            }
            Err(error) => {
                let _ = SendMessageW(checkbox, 0x00F1, WPARAM(0), LPARAM(0));
                let data = &mut self.app_config.install_prefs.advanced_options;
                data.migrate_wifi = false;
                data.wifi_profile_xml.clear();
                data.wifi_ssid.clear();
                page.set_wifi_caption(None);
                self.show_information(
                    hwnd,
                    crate::tr!("无法迁移 Wi-Fi 配置"),
                    crate::tr!("未能读取当前连接的 Wi-Fi 配置：{}", error),
                );
            }
        }
    }

    pub(super) unsafe fn browse_advanced_path(&self, target: AdvancedBrowseTarget) {
        let selected = match target {
            AdvancedBrowseTarget::DeployScript | AdvancedBrowseTarget::FirstLoginScript => {
                rfd::FileDialog::new().pick_file()
            }
            AdvancedBrowseTarget::RegistryFile => rfd::FileDialog::new()
                .add_filter(crate::tr!("注册表文件"), &["reg"])
                .pick_file(),
            AdvancedBrowseTarget::CustomDriversDirectory
            | AdvancedBrowseTarget::CustomFilesDirectory
            | AdvancedBrowseTarget::Windows7Usb3Drivers
            | AdvancedBrowseTarget::Windows7NvmeDrivers => rfd::FileDialog::new().pick_folder(),
        };
        if let (Some(page), Some(path)) = (&self.advanced_page, selected) {
            page.set_path(target, &path.to_string_lossy());
        }
    }

    pub(super) unsafe fn update_storage_driver_default(&mut self) {
        let Some(handles) = self.handles else { return };
        // This refresh may publish controller-owned Win7/storage defaults back to every control.
        // First merge visible user-owned fields into the model so a later full apply cannot replay
        // a stale snapshot over them. Do this before borrowing the selected image inventory.
        self.synchronize_install_state(AdvancedStateBoundary::StorageDefaultsRefresh);
        let selected_index = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
        let selected = usize::try_from(selected_index)
            .ok()
            .and_then(|index| self.image_volumes.get(index));
        let selected_metadata = selected.map(|image| SelectedImageMetadata {
            volume_index: image.index,
            major_version: image.major_version,
            minor_version: image.minor_version,
            build: image.build,
            architecture: image.architecture,
        });
        let target_disk_number = self
            .selected_install_target()
            .and_then(|target| target.disk_number);
        let target_bus = target_disk_number
            .and_then(|disk_number| cached_disk_bus_type(disk_number, "[WIN7 DRIVERS]"));
        let target = selected.map(|image| {
            format!(
                "{}::{}::{}::disk={:?}::bus={:?}",
                self.effective_image_path.as_deref().unwrap_or_default(),
                image.index,
                image.name,
                target_disk_number,
                target_bus
            )
        });
        if target == self.advanced_defaults_target {
            return;
        }
        self.advanced_defaults_target = target;
        let (win7_usb3, win7_nvme) = windows7_driver_defaults(selected_metadata, target_bus);
        let advanced = &mut self.app_config.install_prefs.advanced_options;
        advanced.win7_inject_usb3_driver = win7_usb3;
        advanced.win7_usb3_driver_path.clear();
        advanced.win7_inject_nvme_driver = win7_nvme;
        advanced.win7_nvme_driver_path.clear();
        advanced.win7_fix_storage_bsod = false;
        advanced.win7_uefi_patch = false;
        advanced.import_storage_controller_drivers =
            selected.is_some_and(|image| image.major_version.is_some_and(|major| major >= 10));
        if self.xp_i386_source.is_some()
            || selected.is_some_and(|image| image.major_version == Some(5))
        {
            advanced.xp_inject_usb3_driver = true;
            advanced.xp_inject_nvme_driver = true;
            advanced.xp_defaults_applied = true;
        }
        if let Some(page) = &self.advanced_page {
            page.apply(advanced);
        }
    }
}
