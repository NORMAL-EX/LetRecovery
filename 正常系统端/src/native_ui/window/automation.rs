use super::*;

impl NativeWindow {
    unsafe fn show_automation_export_success(
        &self,
        hwnd: HWND,
        bundle: &crate::core::automation_export::ExportedAutomation,
    ) {
        let spec = DialogSpec {
            window_title: crate::tr!("自动化配置已生成"),
            title: crate::tr!("自动化配置已生成"),
            description: crate::tr!("已根据当前页面设置生成 CLI 配置和启动脚本。"),
            width: 700,
            height: 300,
            buttons: DialogButtons {
                primary: crate::tr!("确定"),
                secondary: None,
                cancel: None,
            },
        };
        let Ok(mut dialog) = DialogShell::create(hwnd, spec) else {
            return;
        };
        dialog.fit_content_height(110);
        let content = dialog.content();
        let location = match child(content, w!("STATIC"), &crate::tr!("位置："), 0, 61_100) {
            Ok(control) => control,
            Err(_) => return,
        };
        let path_text = bundle.directory.display().to_string();
        let path = match child(content, w!("STATIC"), &path_text, SS_PATH_ELLIPSIS, 61_101) {
            Ok(control) => control,
            Err(_) => return,
        };
        let note = match child(
            content,
            w!("STATIC"),
            &crate::tr!("请先检查 JSON，再以管理员身份运行对应的 CMD 文件。磁盘编号和已挂载镜像路径只适用于当前硬件与当前会话；换机或重新挂载镜像后请重新生成。"),
            0,
            61_102,
        ) {
            Ok(control) => control,
            Err(_) => return,
        };
        let mut rect = RECT::default();
        let _ = GetClientRect(content, &mut rect);
        let layout = automation_information_layout(
            rect.right.saturating_sub(rect.left),
            rect.bottom.saturating_sub(rect.top),
            GetDpiForWindow(dialog.hwnd()).max(96),
        );
        for (control, rect) in [
            (location, layout.location_label),
            (path, layout.path),
            (note, layout.note),
        ] {
            let _ = MoveWindow(control, rect.x, rect.y, rect.width, rect.height, true);
        }
        let _ = dialog.show_modal();
    }

    pub(super) unsafe fn export_current_automation(&mut self, hwnd: HWND) {
        let result = match self.page {
            Page::Install => self.export_install_automation(),
            Page::Backup => self.export_backup_automation(),
            _ => Err(crate::tr!("当前页面不支持生成自动化配置。")),
        };
        match result {
            Ok(bundle) => self.show_automation_export_success(hwnd, &bundle),
            Err(error) => self.show_information(
                hwnd,
                crate::tr!("无法生成自动化配置"),
                crate::tr!("请检查当前页面设置后重试：{}", error),
            ),
        }
    }

    unsafe fn export_install_automation(
        &mut self,
    ) -> Result<crate::core::automation_export::ExportedAutomation, String> {
        self.synchronize_install_state(AdvancedStateBoundary::InstallSnapshot);
        let handles = self
            .handles
            .ok_or_else(|| crate::tr!("安装界面尚未准备完成。"))?;
        let target = self
            .selected_partition_record()
            .cloned()
            .ok_or_else(|| crate::tr!("请选择安装目标分区。"))?;
        let target_partition = target.letter.trim().to_owned();
        if target_partition.is_empty() {
            return Err(crate::tr!("所选安装目标没有有效盘符。"));
        }
        let image_path = self
            .xp_i386_source
            .clone()
            .or_else(|| self.effective_image_path.clone())
            .filter(|path| !path.trim().is_empty())
            .ok_or_else(|| crate::tr!("请选择系统镜像。"))?;
        let selected_volume = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
        let volume_index = usize::try_from(selected_volume)
            .ok()
            .and_then(|index| self.image_volumes.get(index))
            .map(|image| image.index)
            .unwrap_or(1);
        let mode_index = SendMessageW(handles.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0;
        let (install_mode, confirmed_disk_numbers, dual_boot_size_gib) = match mode_index {
            index if index <= 0 => (CliInstallMode::ReinstallPartition, Vec::new(), None),
            1 => (
                CliInstallMode::RepartitionAllDisks,
                vec![target
                    .disk_number
                    .ok_or_else(|| crate::tr!("所选分区没有可确认的物理磁盘。"))?],
                None,
            ),
            2 => (
                CliInstallMode::DualBoot,
                Vec::new(),
                Some(
                    get_text(handles.dual_boot_size)
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| crate::tr!("请输入有效的新系统分区大小（GB）。"))?,
                ),
            ),
            _ => return Err(crate::tr!("未知的安装模式。")),
        };
        let prefs = self.app_config.install_prefs.clone();
        let repair_boot = prefs.repair_boot || install_mode != CliInstallMode::ReinstallPartition;
        let preinstalled_software_ids = prefs
            .advanced_options
            .preinstalled_software
            .iter()
            .map(|package| package.id.clone())
            .collect();
        let advanced =
            crate::core::automation_export::advanced_spec_from_options(&prefs.advanced_options);
        let config = CliConfig {
            schema_version: CLI_CONFIG_SCHEMA_VERSION,
            operation: CliOperation::Install(Box::new(CliInstallSpec {
                target_partition,
                install_mode,
                confirmed_disk_numbers,
                dual_boot_size_gib,
                image_path,
                image_backing_path: self
                    .mounted_iso
                    .as_ref()
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                volume_index,
                format_partition: prefs.format_partition,
                repair_boot,
                unattended: prefs.unattended_install,
                auto_reboot: prefs.auto_reboot,
                // The ordinary GUI never powers a newly installed system off. The disposable VM
                // easy-mode matrix needs an observable terminal state after first logon, so the
                // CI-only binary accepts one exact session-shaped opt-in inherited by the GUI.
                automation_shutdown_on_terminal: ci_easy_mode_shutdown_on_terminal(),
                driver_action: match prefs.driver_action {
                    crate::core::ui_state::DriverAction::None => CliDriverAction::None,
                    crate::core::ui_state::DriverAction::SaveOnly => CliDriverAction::SaveOnly,
                    crate::core::ui_state::DriverAction::AutoImport => CliDriverAction::AutoImport,
                },
                boot_mode: match prefs.boot_mode {
                    crate::core::ui_state::BootModeSelection::Auto => CliBootMode::Auto,
                    crate::core::ui_state::BootModeSelection::UEFI => CliBootMode::Uefi,
                    crate::core::ui_state::BootModeSelection::Legacy => CliBootMode::Legacy,
                },
                boot_pca_mode: match prefs.boot_pca_mode {
                    lr_core::boot_pca::BootPcaMode::Auto => CliBootPcaMode::Auto,
                    lr_core::boot_pca::BootPcaMode::Pca2011 => CliBootPcaMode::Pca2011,
                    lr_core::boot_pca::BootPcaMode::Pca2023 => CliBootPcaMode::Pca2023,
                },
                custom_unattend_path: if prefs.unattended_install {
                    self.custom_unattend_path.clone()
                } else {
                    String::new()
                },
                inherit_app_install_prefs: false,
                preinstalled_software_ids,
                advanced,
            })),
        };
        crate::core::automation_export::export(config, "install", "install")
            .map_err(|error| error.to_string())
    }

    unsafe fn export_backup_automation(
        &self,
    ) -> Result<crate::core::automation_export::ExportedAutomation, String> {
        let page = self
            .backup_page
            .as_ref()
            .ok_or_else(|| crate::tr!("备份界面尚未准备完成。"))?;
        let state = page.read_state();
        let rows = self.backup_partition_rows();
        state.validate(&rows).map_err(|error| error.to_string())?;
        let source = rows
            .get(
                state
                    .source_partition
                    .ok_or_else(|| crate::tr!("请选择要备份的分区"))?,
            )
            .ok_or_else(|| crate::tr!("所选备份分区已不可用，请重新选择"))?;
        let format = match state.format {
            crate::native_ui::pages::backup::BackupFormat::Wim => CliBackupFormat::Wim,
            crate::native_ui::pages::backup::BackupFormat::Esd => CliBackupFormat::Esd,
            crate::native_ui::pages::backup::BackupFormat::Swm
            | crate::native_ui::pages::backup::BackupFormat::Gho => {
                return Err(crate::tr!(
                    "当前 CLI 自动化仅支持 WIM 和 ESD 备份；请切换格式后重新生成。"
                ))
            }
        };
        let output_policy = if state.incremental {
            CliBackupOutputPolicy::Append
        } else if std::path::Path::new(state.save_path.trim()).exists() {
            CliBackupOutputPolicy::Replace
        } else {
            CliBackupOutputPolicy::Create
        };
        let config = CliConfig {
            schema_version: CLI_CONFIG_SCHEMA_VERSION,
            operation: CliOperation::Backup(CliBackupSpec {
                source_partition: source.volume.clone(),
                save_path: state.save_path,
                name: state.name,
                description: state.description,
                format,
                execution_mode: CliBackupExecutionMode::Auto,
                output_policy,
                auto_reboot: false,
            }),
        };
        crate::core::automation_export::export(config, "backup", "backup")
            .map_err(|error| error.to_string())
    }
}
