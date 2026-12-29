use super::*;

pub(super) unsafe fn set_text(hwnd: HWND, value: &str) {
    // Unchanged text is not re-sent: every WM_SETTEXT repaints the control.
    redraw::set_window_text_if_changed(hwnd, value);
}

pub(super) unsafe fn replace_combo_labels(combo: HWND, labels: &[String]) {
    let selected = SendMessageW(combo, 0x0147, WPARAM(0), LPARAM(0)).0;
    let _ = SendMessageW(combo, 0x014B, WPARAM(0), LPARAM(0));
    for label in labels {
        let label = wide(label);
        let _ = SendMessageW(combo, 0x0143, WPARAM(0), LPARAM(label.as_ptr() as isize));
    }
    let selected = usize::try_from(selected)
        .ok()
        .filter(|index| *index < labels.len())
        .unwrap_or(usize::MAX);
    let _ = SendMessageW(combo, 0x014E, WPARAM(selected), LPARAM(0));
}

pub(super) unsafe fn update_list_column_titles(list: HWND, titles: &[String]) {
    for (index, title) in titles.iter().enumerate() {
        let mut title = wide(title);
        let mut column = LVCOLUMNW {
            mask: LVCF_TEXT,
            pszText: windows::core::PWSTR(title.as_mut_ptr()),
            ..Default::default()
        };
        let _ = SendMessageW(
            list,
            0x1060,
            WPARAM(index),
            LPARAM((&mut column as *mut LVCOLUMNW) as isize),
        );
    }
}

pub(super) unsafe fn get_text(hwnd: HWND) -> String {
    let length = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let copied = windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(hwnd, &mut buffer);
    String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
}

impl NativeWindow {
    pub(super) unsafe fn create_children(&mut self, hwnd: HWND) -> windows::core::Result<()> {
        self.dpi = GetDpiForWindow(hwnd);
        self.create_fonts();

        let brand = child(hwnd, w!("STATIC"), "LetRecovery", SS_CENTER_STYLE, 299)?;
        let nav_labels = [
            crate::tr!("系统安装"),
            crate::tr!("系统备份"),
            crate::tr!("在线下载"),
            crate::tr!("工具箱"),
            crate::tr!("硬件信息"),
            crate::tr!("关于"),
        ];
        let nav_ids = [
            ID_NAV_INSTALL,
            ID_NAV_BACKUP,
            ID_NAV_DOWNLOAD,
            ID_NAV_TOOLS,
            ID_NAV_HARDWARE,
            ID_NAV_ABOUT,
        ];
        let mut nav = [HWND::default(); 6];
        for (index, (label, id)) in nav_labels.into_iter().zip(nav_ids).enumerate() {
            nav[index] = child(
                hwnd,
                w!("BUTTON"),
                &label,
                BS_OWNERDRAW | WS_TABSTOP.0 as i32,
                id,
            )?;
        }

        let title = child(hwnd, w!("STATIC"), &crate::tr!("系统安装"), 0, 300)?;
        let description = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("选择系统镜像、目标分区和安装选项。"),
            0,
            301,
        )?;
        let image_label = child(hwnd, w!("STATIC"), &crate::tr!("系统镜像:"), 0, 302)?;
        let image_edit = CreateWindowExW(
            // Keep the native Edit text/caret/IME, but never create a second square CLIENTEDGE
            // behind the deterministic Windows 11 field frame.
            WINDOW_EX_STYLE(0x0000_0004),
            w!("EDIT"),
            w!(""),
            WINDOW_STYLE((WS_CHILD | WS_VISIBLE | WS_TABSTOP).0 | ES_AUTOHSCROLL as u32),
            0,
            0,
            0,
            0,
            hwnd,
            HMENU(ID_IMAGE_EDIT as isize as *mut _),
            HINSTANCE::default(),
            None,
        )?;
        center_single_line_edit_in_row(image_edit);
        let browse = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("浏览..."),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_BROWSE,
        )?;
        let image_volume_label = child(hwnd, w!("STATIC"), &crate::tr!("镜像卷:"), 0, 307)?;
        let image_volume = child(
            hwnd,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
            ID_IMAGE_VOLUME,
        )?;
        let _ = ShowWindow(image_volume_label, SW_HIDE);
        let _ = ShowWindow(image_volume, SW_HIDE);
        let partitions_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("选择安装分区:"),
            SS_SINGLE_LINE_ELLIPSIS,
            303,
        )?;
        let partitions = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("SysListView32"),
            w!(""),
            WINDOW_STYLE((WS_CHILD | WS_VISIBLE | WS_TABSTOP).0 | LVS_REPORT | LVS_SHOWSELALWAYS),
            0,
            0,
            0,
            0,
            hwnd,
            HMENU(ID_PARTITIONS as isize as *mut _),
            HINSTANCE::default(),
            None,
        )?;
        let _ = SendMessageW(
            partitions,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            WPARAM(0),
            LPARAM((LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as isize),
        );
        self.populate_partitions(partitions, true);

        let custom_mode_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("安装模式:"),
            SS_SINGLE_LINE_ELLIPSIS,
            311,
        )?;
        let custom_mode = child(
            hwnd,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
            ID_CUSTOM_INSTALL_MODE,
        )?;
        for value in [
            crate::tr!("只重装所选分区"),
            crate::tr!("全盘重装"),
            crate::tr!("创建双系统"),
        ] {
            let value = wide(&value);
            let _ = SendMessageW(
                custom_mode,
                0x0143,
                WPARAM(0),
                LPARAM(value.as_ptr() as isize),
            );
        }
        let custom_mode_index = match self.app_config.install_prefs.custom_install_plan.mode() {
            lr_core::custom_install::CustomInstallMode::ReinstallPartition => 0,
            lr_core::custom_install::CustomInstallMode::RepartitionAllDisks => 1,
            lr_core::custom_install::CustomInstallMode::DualBoot => 2,
        };
        let _ = SendMessageW(custom_mode, 0x014E, WPARAM(custom_mode_index), LPARAM(0));
        let dual_boot_size_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("新系统大小:"),
            SS_SINGLE_LINE_ELLIPSIS,
            312,
        )?;
        let dual_boot_size_text = self
            .dual_boot_auto_size_gib
            .unwrap_or_else(|| {
                whole_gib_for_capacity(lr_core::custom_install::OPAQUE_IMAGE_FALLBACK_BYTES)
            })
            .to_string();
        let dual_boot_size = child(
            hwnd,
            w!("EDIT"),
            &dual_boot_size_text,
            ES_AUTOHSCROLL | 0x2000 | WS_TABSTOP.0 as i32, // ES_NUMBER
            ID_DUAL_BOOT_SIZE,
        )?;
        let _ = SendMessageW(dual_boot_size, 0x00C5, WPARAM(4), LPARAM(0));
        center_single_line_edit_in_row(dual_boot_size);
        let dual_boot_size_unit = child(hwnd, w!("STATIC"), "GB", SS_CENTERIMAGE_VALUE, 313)?;

        let format = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("格式化分区"),
            BS_AUTOCHECKBOX | WS_TABSTOP.0 as i32,
            ID_FORMAT,
        )?;
        let boot = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("添加引导"),
            BS_AUTOCHECKBOX | WS_TABSTOP.0 as i32,
            ID_BOOT,
        )?;
        let unattend = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("无人值守"),
            BS_AUTOCHECKBOX | WS_TABSTOP.0 as i32,
            ID_UNATTEND,
        )?;
        let unattend_browse = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("选择无人值守文件..."),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_UNATTEND_BROWSE,
        )?;
        let unattend_clear = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("清除"),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_UNATTEND_CLEAR,
        )?;
        let unattend_path = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("未选择则使用内置生成的无人值守配置"),
            0,
            309,
        )?;
        // SS_CENTERIMAGE keeps this inline field label on the same visual baseline as the
        // checkbox captions and the closed ComboBox in every DPI bucket.
        let driver_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("驱动:"),
            SS_SINGLE_LINE_ELLIPSIS,
            304,
        )?;
        let driver = child(
            hwnd,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
            ID_DRIVER_COMBO,
        )?;
        for value in [
            crate::tr!("自动导入"),
            crate::tr!("仅导出"),
            crate::tr!("跳过"),
        ] {
            let value = wide(&value);
            let _ = SendMessageW(driver, 0x0143, WPARAM(0), LPARAM(value.as_ptr() as isize));
        }
        let driver_index = match self.app_config.install_prefs.driver_action {
            crate::core::ui_state::DriverAction::AutoImport => 0,
            crate::core::ui_state::DriverAction::SaveOnly => 1,
            crate::core::ui_state::DriverAction::None => 2,
        };
        let _ = SendMessageW(driver, 0x014E, WPARAM(driver_index), LPARAM(0));
        let reboot = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("立即重启"),
            BS_AUTOCHECKBOX | WS_TABSTOP.0 as i32,
            ID_REBOOT,
        )?;
        let prefs = &self.app_config.install_prefs;
        for (checkbox, checked) in [
            (format, prefs.format_partition),
            (boot, prefs.repair_boot),
            (unattend, prefs.unattended_install),
            (reboot, prefs.auto_reboot),
        ] {
            let _ = SendMessageW(checkbox, 0x00F1, WPARAM(usize::from(checked)), LPARAM(0));
        }
        let boot_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("引导模式:"),
            SS_SINGLE_LINE_ELLIPSIS,
            305,
        )?;
        let boot_mode = child(
            hwnd,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
            ID_BOOT_COMBO,
        )?;
        for value in [crate::tr!("自动"), "UEFI".to_owned(), "Legacy".to_owned()] {
            let value = wide(&value);
            let _ = SendMessageW(
                boot_mode,
                0x0143,
                WPARAM(0),
                LPARAM(value.as_ptr() as isize),
            );
        }
        let boot_index = match prefs.boot_mode {
            crate::core::ui_state::BootModeSelection::Auto => 0,
            crate::core::ui_state::BootModeSelection::UEFI => 1,
            crate::core::ui_state::BootModeSelection::Legacy => 2,
        };
        let _ = SendMessageW(boot_mode, 0x014E, WPARAM(boot_index), LPARAM(0));
        let pca_label = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("启动签名:"),
            SS_SINGLE_LINE_ELLIPSIS,
            310,
        )?;
        let pca_mode = child(
            hwnd,
            w!("COMBOBOX"),
            "",
            CBS_DROPDOWNLIST | WS_TABSTOP.0 as i32,
            ID_PCA_MODE,
        )?;
        for value in [
            crate::tr!("自动（PCA2011）"),
            "PCA2011".to_owned(),
            "PCA2023".to_owned(),
        ] {
            let value = wide(&value);
            let _ = SendMessageW(pca_mode, 0x0143, WPARAM(0), LPARAM(value.as_ptr() as isize));
        }
        let pca_index = match prefs.boot_pca_mode {
            lr_core::boot_pca::BootPcaMode::Auto => 0,
            lr_core::boot_pca::BootPcaMode::Pca2011 => 1,
            lr_core::boot_pca::BootPcaMode::Pca2023 => 2,
        };
        let _ = SendMessageW(pca_mode, 0x014E, WPARAM(pca_index), LPARAM(0));
        let _ = ShowWindow(pca_label, SW_HIDE);
        let _ = ShowWindow(pca_mode, SW_HIDE);
        let advanced = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("高级选项..."),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_ADVANCED,
        )?;
        let automation_export = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("生成自动化"),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_AUTOMATION_EXPORT,
        )?;
        let refresh = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("刷新分区"),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_REFRESH,
        )?;
        let status = child(
            hwnd,
            w!("STATIC"),
            &crate::tr!("启动模式: 检测中 | TPM: 检测中 | 安全启动: 检测中"),
            SS_OWNERDRAW_VALUE,
            306,
        )?;
        let primary = child(
            hwnd,
            w!("BUTTON"),
            &crate::tr!("开始安装"),
            BS_OWNERDRAW | WS_TABSTOP.0 as i32,
            ID_PRIMARY,
        )?;
        let _ = EnableWindow(primary, false);

        let handles = Handles {
            brand,
            nav,
            title,
            description,
            image_label,
            image_edit,
            browse,
            image_volume_label,
            image_volume,
            partitions_label,
            partitions,
            custom_mode_label,
            custom_mode,
            dual_boot_size_label,
            dual_boot_size,
            dual_boot_size_unit,
            format,
            boot,
            unattend,
            unattend_browse,
            unattend_clear,
            unattend_path,
            driver_label,
            driver,
            reboot,
            boot_label,
            boot_mode,
            pca_label,
            pca_mode,
            automation_export,
            advanced,
            refresh,
            status,
            primary,
        };
        self.handles = Some(handles);
        #[cfg(feature = "non-elevated-tests")]
        if let Some(fixture) = std::env::var_os("LETRECOVERY_UI_TEST_IMAGE_VOLUME") {
            let windows_7 = fixture.to_string_lossy().eq_ignore_ascii_case("windows7");
            let (name, major_version, minor_version, build) = if windows_7 {
                ("Windows 7 Professional (UI fixture)", 6, 1, 7_601)
            } else {
                ("Windows 11 Professional (UI fixture)", 10, 0, 26_100)
            };
            self.image_volumes = vec![crate::core::dism::ImageInfo {
                index: 1,
                name: name.to_owned(),
                size_bytes: 8 * 1024 * 1024 * 1024,
                hard_link_bytes: 0,
                installation_type: "Client".to_owned(),
                major_version: Some(major_version),
                minor_version: Some(minor_version),
                build: Some(build),
                architecture: Some(9),
                image_type: lr_core::image_meta::WimImageType::StandardInstall,
                verified_installable: true,
            }];
            self.effective_image_path = Some(r"C:\UI-Fixture\sources\install.wim".to_owned());
            self.install_volume_row_presented = true;
            set_text(image_edit, r"C:\UI-Fixture\sources\install.wim");
            let label = wide(name);
            let _ = SendMessageW(
                image_volume,
                0x0143, // CB_ADDSTRING
                WPARAM(0),
                LPARAM(label.as_ptr() as isize),
            );
            let _ = SendMessageW(image_volume, 0x014E, WPARAM(0), LPARAM(0)); // CB_SETCURSEL
            let _ = ShowWindow(image_volume_label, SW_SHOW);
            let _ = ShowWindow(image_volume, SW_SHOW);
            for (row, values) in [
                [
                    "C: (当前系统)",
                    "299.0 GB",
                    "48.5 GB",
                    "OS",
                    "GPT",
                    "未加密",
                    "已有系统",
                ],
                ["D:", "200.0 GB", "30.3 GB", "", "GPT", "未加密", "空闲"],
                ["E:", "428.5 GB", "110.3 GB", "", "GPT", "未加密", "空闲"],
            ]
            .into_iter()
            .enumerate()
            {
                for (column, value) in values.into_iter().enumerate() {
                    let mut value = wide(value);
                    let mut item = LVITEMW {
                        mask: LVIF_TEXT,
                        iItem: row as i32,
                        iSubItem: column as i32,
                        pszText: windows::core::PWSTR(value.as_mut_ptr()),
                        ..Default::default()
                    };
                    let message = if column == 0 { LVM_INSERTITEMW } else { 0x104c };
                    let _ = SendMessageW(
                        partitions,
                        message,
                        WPARAM(0),
                        LPARAM((&mut item as *mut LVITEMW) as isize),
                    );
                }
            }
            let mut selected = LVITEMW {
                stateMask: LVIS_SELECTED,
                state: LVIS_SELECTED,
                iItem: 0,
                ..Default::default()
            };
            let _ = SendMessageW(
                partitions,
                0x102b,
                WPARAM(0),
                LPARAM((&mut selected as *mut LVITEMW) as isize),
            );
        }
        self.update_pca_combo_labels();
        self.create_secondary_pages(hwnd)?;
        #[cfg(feature = "non-elevated-tests")]
        if std::env::var_os("LETRECOVERY_UI_TEST_IMAGE_VOLUME").is_some() {
            // The deterministic image fixture is installed before secondary pages exist. Publish
            // its version capability mask now so visual QA exercises the same advanced-page state
            // that a real completed image scan would produce.
            self.update_advanced_install_context();
        }
        // The firmware probe already started alongside process preloading. Attach its receiver
        // before the initial page transaction so a preloaded install intent can never become
        // briefly actionable while PCA compatibility is still unknown.
        self.request_pca_firmware_detection(hwnd);
        // Child HWNDs are created visible by default, while easy mode intentionally hides the
        // ordinary Install page and its shared command bar. Reconcile the initial route before
        // the top-level window is ever shown; merely laying out an invisible command at the right
        // edge leaves a still-visible HWND clipped to a narrow rectangle on small displays.
        self.select_page_impl(hwnd, Page::Install, false);
        // Keep the first visible status useful: startup PCA work remains silent until a selected
        // image and target make it relevant, while the boot/TPM/Secure Boot summary is immediate.
        self.update_system_status();
        // ComboBox popup rows and the clipped closed-field surface are sized from the control's
        // current font. Apply the final DPI-aware UI font first; theming a stock-font ComboBox and
        // replacing its font afterwards can expose the old selection-field bottom band as a thick
        // underline and leaves newly added controls with inconsistent text metrics.
        self.apply_fonts();
        self.apply_native_dark_theme(hwnd);
        self.layout(hwnd);
        #[cfg(feature = "non-elevated-tests")]
        match self.startup_presentation {
            StartupPresentation::Main => {}
            StartupPresentation::ProgressPreview => self.show_running_progress_preview(hwnd),
            StartupPresentation::PeMaintenancePreview => {
                self.show_pe_maintenance_preview(hwnd)?;
            }
            StartupPresentation::AboutPreview => self.select_page(hwnd, Page::About),
        }
        Ok(())
    }

    unsafe fn create_secondary_pages(&mut self, hwnd: HWND) -> windows::core::Result<()> {
        let backup_rows: Vec<_> = self
            .partitions
            .iter()
            .map(|partition| BackupPartitionRow {
                volume: partition.letter.clone(),
                total_size: crate::native_ui::layout::format_capacity_mb(partition.total_size_mb),
                used_size: crate::native_ui::layout::format_capacity_mb(
                    partition
                        .total_size_mb
                        .saturating_sub(partition.free_size_mb),
                ),
                label: partition.label.clone(),
                bitlocker: localized_bitlocker_status(&partition.bitlocker_status),
                status: if partition.has_windows {
                    crate::tr!("已有系统")
                } else {
                    crate::tr!("空闲")
                },
                has_windows: partition.has_windows,
                is_system_partition: partition.is_system_partition,
            })
            .collect();
        let backup_timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let (backup_name, backup_description) = localized_backup_defaults(&backup_timestamp);
        let backup_initial = BackupPageState {
            name: backup_name,
            description: backup_description,
            ..BackupPageState::default()
        };
        let backup = BackupPage::create(hwnd, &backup_rows, &backup_initial, &backup_timestamp)?;
        backup.apply_font(self.font);
        backup.apply_theme(self.palette);
        self.backup_page = Some(backup);

        let advanced = AdvancedPage::create(
            hwnd,
            &self.app_config.install_prefs.advanced_options,
            AdvancedPageContext {
                unattended_enabled: self.app_config.install_prefs.unattended_install,
                expert_options_visible: self.app_config.ui_mode()
                    == crate::core::app_config::UiMode::Advanced,
                ..AdvancedPageContext::default()
            },
        )?;
        advanced.apply_font(self.font, self.font_bold);
        advanced.apply_theme(self.palette);
        advanced.show(false);
        self.advanced_page = Some(advanced);

        let download = DownloadPage::create(
            hwnd,
            self.font,
            &DownloadLabels {
                system_tab: &crate::tr!("系统镜像"),
                software_tab: &crate::tr!("常用软件"),
                status_ready: &self.initial_download_status(),
                name_column: &crate::tr!("名称"),
                type_column: &crate::tr!("类型"),
                size_column: &crate::tr!("大小"),
                save_path: &crate::tr!("保存位置:"),
                browse: &crate::tr!("浏览..."),
                refresh: &crate::tr!("刷新"),
                download: &crate::tr!("下载"),
                install: &crate::tr!("安装"),
            },
        )?;
        download.apply_theme(self.palette);
        download.replace_software_categories(
            &self.download_controller.software_category_names(),
            self.download_controller.selected_software_category(),
        );
        download.replace_rows(&self.download_controller.rows());
        let default_download_path = crate::utils::path::get_exe_dir().join("downloads");
        set_text(download.save_path, &default_download_path.to_string_lossy());
        self.download_page = Some(download);

        let mut easy = EasyModePage::create(
            hwnd,
            self.font,
            &EasyModeLabels {
                enabled: &crate::tr!("启用小白模式"),
                settings_tip: &crate::tr!("可在“关于”页面随时关闭小白模式。"),
                dismiss_tip: &crate::tr!("不再提示"),
                system: &crate::tr!("选择系统:"),
                volume: &crate::tr!("选择版本:"),
                loading: &crate::tr!("正在加载系统列表..."),
                install: &crate::tr!("一键安装"),
            },
        )?;
        easy.update(&self.easy_controller.view());
        // `EasyModePage::update` refreshes conditional children such as the settings tip.
        // Keep the page hidden until `select_page` has made the final page-visibility decision;
        // otherwise an asynchronous catalogue refresh can place those children over the normal
        // install controls because both pages share the main window as their parent.
        easy.show(false);
        easy.apply_theme(self.palette);
        self.easy_page = Some(easy);

        let tools = ToolsPage::create(
            hwnd,
            self.font,
            &ToolLabels {
                introduction: &crate::tr!("选择要运行的系统维护、修复或诊断工具。"),
                buttons: [
                    &crate::tr!("卸载 NVIDIA 驱动"),
                    &crate::tr!("分区对拷"),
                    &crate::tr!("批量格式化"),
                    &crate::tr!("导入存储驱动"),
                    &crate::tr!("一键分区"),
                    &crate::tr!("移除 APPX"),
                    &crate::tr!("驱动备份与恢复"),
                    &crate::tr!("修复系统引导"),
                    &crate::tr!("网络信息"),
                    &crate::tr!("软件列表"),
                    &crate::tr!("时间同步"),
                    &crate::tr!("运行 Ghost"),
                    &crate::tr!("查看 GHO 密码"),
                    &crate::tr!("重置网络"),
                    &crate::tr!("磁盘空间分析"),
                    &crate::tr!("校验系统镜像"),
                    &crate::tr!("管理 BitLocker"),
                    &crate::tr!("文件哈希校验"),
                    &crate::tr!("重置系统密码"),
                ],
            },
        )?;
        let is_pe_environment = self
            .config
            .system_info
            .as_ref()
            .is_some_and(|info| info.is_pe_environment);
        let supports_appx = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .and_then(|root| {
                crate::core::system_utils::get_file_version(
                    &root.join("System32").join("ntdll.dll"),
                )
            })
            .is_some_and(|version| version.0 >= 10);
        if !supports_appx {
            log::info!("当前 Windows 不支持 AppX 工具，已从工具箱隐藏相关入口");
        }
        tools.apply_environment(
            is_pe_environment,
            supports_appx,
            self.app_config.pe_maintenance_entry_enabled,
        );
        self.tools_page = Some(tools);

        let hardware = HardwareInfoPage::create(
            hwnd,
            self.font,
            &HardwareLabels {
                introduction: &crate::tr!("当前计算机的系统和硬件摘要。"),
                loading: &crate::tr!("启动时未能读取硬件信息。请重新启动程序后重试。"),
                save: &crate::tr!("保存..."),
            },
        )?;
        if let Some(info) = &self.config.hardware_info {
            hardware.set_rows(hardware_info_rows(info, self.config.system_info.as_ref()));
        }
        hardware.apply_theme(self.palette);
        self.hardware_page = Some(hardware);

        let about_product_name = crate::build_info::product_name();
        let about_version = crate::build_info::display_version();
        let about_description = crate::build_info::description();
        let about = AboutPage::create(
            hwnd,
            self.font,
            self.font_bold,
            &AboutLabels {
                product_name: &about_product_name,
                version_label: &crate::tr!("版本:"),
                version: &about_version,
                description: &about_description,
                link_labels: [
                    &crate::tr!("项目主页"),
                    &crate::tr!("问题反馈"),
                    &crate::tr!("许可协议"),
                ],
                easy_mode: &crate::tr!("启用小白模式"),
                easy_mode_enabled: self.easy_mode_enabled(),
                easy_mode_available: !self.is_pe_environment,
                mode: self.app_config.ui_mode(),
                log_enabled: self.app_config.log_enabled,
                automation_export_enabled: self.app_config.automation_export_enabled,
                automatic_feedback_enabled: self.app_config.automatic_feedback_enabled(),
                update_check_available: !self.is_pe_environment
                    && crate::core::app_update::is_available_in_build(),
                update_check_enabled: self.app_config.update_check_enabled,
                wim_engine: self.app_config.wim_engine,
                download_threads: self.app_config.download_threads,
            },
        )?;
        about.apply_theme(self.palette);
        self.about_page = Some(about);

        let progress = ProgressPage::create(hwnd, LongTaskProgress::default())?;
        progress.apply_font(self.font, self.font_bold);
        progress.apply_theme(self.palette);
        progress.show(false);
        self.progress_page = Some(progress);
        Ok(())
    }

    pub(super) fn initial_download_status(&self) -> String {
        #[cfg(feature = "non-elevated-tests")]
        if self.config.remote_config.is_none() {
            return crate::tr!("开发预览构建不会发起网络请求，在线资源目录未加载。");
        }
        // 在线目录在窗口创建后异步刷新，预加载阶段的 config.remote_config 永远是 None。旧代码据此
        // 显示“加载超时”，下载页被重建（例如切换语言）时，已经加载成功、表格里有内容的目录也会
        // 被显示成失败，必须再点一次“刷新”。状态只能来自控制器的真实目录状态。
        match self.download_controller.state() {
            CatalogueState::Ready if self.download_controller.rows().is_empty() => {
                crate::tr!("服务器未返回此分类的可用资源。")
            }
            CatalogueState::Ready => crate::tr!("选择要下载的资源。"),
            CatalogueState::NotLoaded | CatalogueState::Loading => {
                crate::tr!("正在刷新在线资源目录...")
            }
            CatalogueState::Failed(message) => message.clone(),
        }
    }
}
