use super::*;

impl NativeWindow {
    pub(super) unsafe fn open_about_link(&self, hwnd: HWND, link: AboutLink) {
        // Commercial builds reuse the three About buttons for their promoted software.
        let promotions = lr_core::branding::promotions();
        let url = promotions
            .get(link as usize)
            .map(|(_, url)| url.as_str())
            .unwrap_or(match link {
                AboutLink::ProjectHomepage => lr_core::branding::HOMEPAGE_URL,
                AboutLink::Documentation => lr_core::branding::ISSUES_URL,
                AboutLink::License => lr_core::branding::LICENSE_URL,
            });
        let url = wide(url);
        let result = ShellExecuteW(
            hwnd,
            w!("open"),
            PCWSTR(url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        if result.0 as isize <= 32 {
            log::warn!("打开关于页链接失败: {link:?}");
        }
    }

    pub(super) unsafe fn relocalize_after_language_change(&mut self, hwnd: HWND) {
        // SetWindowText, ComboBox resets and ListView repopulation each invalidate their own
        // native HWND. Keep those intermediate mixed-language frames hidden and publish one
        // complete non-client/client/descendant transaction after layout has stabilised.
        let redraw = redraw::begin_page_transition(hwnd, "切换语言");
        set_text(hwnd, &crate::build_info::window_title());
        if let Some(handles) = &self.handles {
            for (control, label) in handles.nav.into_iter().zip([
                crate::tr!("系统安装"),
                crate::tr!("系统备份"),
                crate::tr!("在线下载"),
                crate::tr!("工具箱"),
                crate::tr!("硬件信息"),
                crate::tr!("关于"),
            ]) {
                set_text(control, &label);
            }

            set_text(handles.image_label, &crate::tr!("系统镜像:"));
            set_text(handles.browse, &crate::tr!("浏览..."));
            set_text(handles.image_volume_label, &crate::tr!("镜像卷:"));
            set_text(handles.partitions_label, &crate::tr!("选择安装分区:"));
            set_text(handles.custom_mode_label, &crate::tr!("安装模式:"));
            set_text(handles.dual_boot_size_label, &crate::tr!("新系统大小:"));
            let selected_mode = SendMessageW(handles.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0;
            let _ = SendMessageW(handles.custom_mode, 0x014B, WPARAM(0), LPARAM(0));
            for value in [
                crate::tr!("只重装所选分区"),
                crate::tr!("全盘重装"),
                crate::tr!("创建双系统"),
            ] {
                let value = wide(&value);
                let _ = SendMessageW(
                    handles.custom_mode,
                    0x0143,
                    WPARAM(0),
                    LPARAM(value.as_ptr() as isize),
                );
            }
            let _ = SendMessageW(
                handles.custom_mode,
                0x014E,
                WPARAM(usize::try_from(selected_mode.max(0)).unwrap_or_default()),
                LPARAM(0),
            );
            set_text(handles.format, &crate::tr!("格式化分区"));
            set_text(handles.boot, &crate::tr!("添加引导"));
            set_text(handles.unattend, &crate::tr!("无人值守"));
            set_text(handles.unattend_browse, &crate::tr!("选择无人值守文件..."));
            set_text(handles.unattend_clear, &crate::tr!("清除"));
            if self.custom_unattend_path.trim().is_empty() {
                set_text(
                    handles.unattend_path,
                    &crate::tr!("未选择则使用内置生成的无人值守配置"),
                );
            }
            set_text(handles.driver_label, &crate::tr!("驱动:"));
            replace_combo_labels(
                handles.driver,
                &[
                    crate::tr!("自动导入"),
                    crate::tr!("仅导出"),
                    crate::tr!("跳过"),
                ],
            );
            set_text(handles.reboot, &crate::tr!("立即重启"));
            set_text(handles.boot_label, &crate::tr!("引导模式:"));
            replace_combo_labels(
                handles.boot_mode,
                &[crate::tr!("自动"), crate::tr!("UEFI"), crate::tr!("Legacy")],
            );
            set_text(handles.pca_label, &crate::tr!("启动签名:"));
            self.update_pca_combo_labels();
            set_text(handles.automation_export, &crate::tr!("生成自动化"));
            set_text(handles.advanced, &crate::tr!("高级选项..."));
            set_text(handles.refresh, &crate::tr!("刷新分区"));
            update_list_column_titles(
                handles.partitions,
                &[
                    crate::tr!("分区卷"),
                    crate::tr!("总空间"),
                    crate::tr!("可用空间"),
                    crate::tr!("卷标"),
                    crate::tr!("分区表"),
                    crate::tr!("BitLocker"),
                    crate::tr!("状态"),
                ],
            );
            let long_state_labels = crate::tr!("未加密").chars().count() > 6;
            let _ = SendMessageW(
                handles.partitions,
                0x101E,
                WPARAM(5),
                LPARAM(self.scale(if long_state_labels { 120 } else { 92 }) as isize),
            );
            let _ = SendMessageW(
                handles.partitions,
                0x101E,
                WPARAM(6),
                LPARAM(self.scale(if long_state_labels { 148 } else { 80 }) as isize),
            );
            let _ = SendMessageW(handles.partitions, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
            self.populate_partitions(handles.partitions, false);
        }

        let backup_rows = self.backup_partition_rows();
        if let Some(page) = &self.backup_page {
            let selected = page.read_state().source_partition;
            page.relocalize();
            page.replace_partitions(&backup_rows, selected);
        }
        if let Some(page) = &self.download_page {
            page.relocalize(&DownloadLabels {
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
            });
        }
        if let Some(page) = &mut self.easy_page {
            page.relocalize(&EasyModeLabels {
                enabled: &crate::tr!("启用小白模式"),
                settings_tip: &crate::tr!("可在“关于”页面随时关闭小白模式。"),
                dismiss_tip: &crate::tr!("不再提示"),
                system: &crate::tr!("选择系统:"),
                volume: &crate::tr!("选择版本:"),
                loading: &crate::tr!("正在加载系统列表..."),
                install: &crate::tr!("一键安装"),
            });
        }
        if let Some(page) = &self.tools_page {
            page.relocalize(&ToolLabels {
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
            });
        }
        if let Some(page) = &self.hardware_page {
            page.relocalize(&HardwareLabels {
                introduction: &crate::tr!("当前计算机的系统和硬件摘要。"),
                loading: &crate::tr!("启动时未能读取硬件信息。请重新启动程序后重试。"),
                save: &crate::tr!("保存..."),
            });
            if let Some(info) = &self.config.hardware_info {
                page.set_rows(hardware_info_rows(info, self.config.system_info.as_ref()));
            }
        }
        if let Some(page) = &self.advanced_page {
            page.relocalize();
        }
        let easy_mode_available = !self
            .config
            .system_info
            .as_ref()
            .is_some_and(|info| info.is_pe_environment);
        if let Some(page) = &self.about_page {
            page.relocalize(easy_mode_available);
        }
        if let Some(dialog) = &mut self.hardware_inspector_dialog {
            dialog.relocalize();
        }
        self.update_system_status();
        self.select_page(hwnd, self.page);
        self.layout(hwnd);
        redraw::resume(hwnd, redraw);
    }

    pub(super) unsafe fn show_information(&self, hwnd: HWND, title: String, description: String) {
        let spec = DialogSpec {
            window_title: title.clone(),
            title,
            description,
            width: 620,
            height: 220,
            buttons: DialogButtons {
                primary: crate::tr!("确定"),
                secondary: None,
                cancel: None,
            },
        };
        if let Ok(mut dialog) = DialogShell::create(hwnd, spec) {
            dialog.fit_content_height(0);
            let _ = dialog.show_modal();
        }
    }

    /// Explains a PE boot entry that security software most likely blocked. The install stopped in
    /// its reversible phase and the PE boot transaction was rolled back, so the dialog can say
    /// that nothing changed. "Back to retry" only leaves the progress page: the user starts the
    /// install again from the normal page, so every selection check and the usual confirmation
    /// run again instead of being bypassed.
    pub(super) unsafe fn show_security_block_prompt(&mut self, hwnd: HWND, products: &[String]) {
        let product = products
            .first()
            .map(|name| crate::tr!("「{}」", name))
            .unwrap_or_else(|| crate::tr!("你的安全软件"));
        let spec = DialogSpec {
            window_title: crate::tr!("安装已安全停止"),
            title: crate::tr!("安全软件拦截了启动项修改"),
            description: crate::tr!(
                "LetRecovery 需要添加一个临时启动项才能重启进入安装环境，这一步被安全软件拦截了。安装已安全停止，电脑没有任何改动。\r\n\r\n1. 如果安全软件弹出了提示，请选择「允许」或「信任」。\r\n2. 如果没有弹窗，请在{}中把 LetRecovery 加入信任区（白名单）。\r\n3. 仍然不行的话，可以暂时关闭防护。重启进入安装环境后就不再需要它；如果没有继续安装，请记得重新打开。\r\n\r\n处理好后点击「返回重试」，然后重新开始安装。",
                product
            ),
            width: 620,
            height: 420,
            buttons: DialogButtons {
                primary: crate::tr!("返回重试"),
                secondary: None,
                cancel: Some(crate::tr!("关闭")),
            },
        };
        match DialogShell::create(hwnd, spec) {
            Ok(mut dialog) => {
                if dialog.show_modal() == DialogResult::Primary {
                    self.leave_progress(hwnd);
                }
            }
            Err(error) => log::warn!("[SECURITY BLOCK] 无法显示安全软件拦截提示: {error}"),
        }
    }
}
