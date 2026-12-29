use super::*;

impl NativeWindow {
    /// Width of the navigation column: the design width, or wider when a translated navigation
    /// caption needs more (buttons sit 10 px inside the column and keep 12 px around the text).
    pub(super) unsafe fn nav_width(&self, hwnd: HWND) -> i32 {
        let base = self.scale(NAV_WIDTH);
        let Some(h) = self.handles else {
            return base;
        };
        let widest = h
            .nav
            .iter()
            .map(|item| measure_text(hwnd, self.font, &get_text(*item), None).width)
            .max()
            .unwrap_or(0);
        (widest + self.scale(24) + self.scale(20))
            .max(base)
            .min(self.scale(280))
    }

    pub(super) unsafe fn layout(&self, hwnd: HWND) {
        let _profile = redraw::profile_scope("排版/总计");
        let Some(h) = self.handles else { return };
        let _layout_batch = begin_layout_batch();
        // Geometry is committed synchronously, but child painting is published once by the root
        // transaction after the complete visible page has been arranged.
        let repaint = false;
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let nav = self.nav_width(hwnd);
        let header = self.scale(HEADER_HEIGHT);
        let command = self.scale(COMMAND_HEIGHT);
        let margin = self.scale(24);
        let content_left = if self.progress_visible {
            margin
        } else {
            nav + margin
        };
        let content_right = width - margin;
        let content_width = (content_right - content_left).max(0);
        let footer_y = height - command;

        let _ = MoveWindow(
            h.brand,
            self.scale(10),
            self.scale(14),
            nav - self.scale(20),
            self.scale(26),
            repaint,
        );
        let mut visible_nav_row = 0i32;
        let navigation_visibility = navigation_visibility(self.easy_mode_enabled(), false);
        for (i, item) in h.nav.iter().enumerate() {
            if !navigation_visibility[i] {
                continue;
            }
            let _ = MoveWindow(
                *item,
                self.scale(10),
                self.scale(58 + visible_nav_row * 34),
                nav - self.scale(20),
                self.scale(28),
                repaint,
            );
            visible_nav_row += 1;
        }
        let _ = MoveWindow(
            h.title,
            content_left,
            self.scale(16),
            (content_width - self.scale(68)).max(0),
            self.scale(22),
            repaint,
        );
        // The page description keeps one line when it fits; a longer translation first gets the
        // full content width, then wraps, and the page content starts below its last line.
        let description_left = content_left + self.scale(16);
        let mut description_width = (content_width - self.scale(90)).max(0);
        if control_text_width(h.description) > description_width {
            description_width = (content_right - description_left).max(0);
        }
        let description_height =
            control_wrapped_height(h.description, description_width).max(self.scale(20));
        let _ = MoveWindow(
            h.description,
            description_left,
            self.scale(42),
            description_width,
            description_height,
            repaint,
        );
        let header = header + (description_height - self.scale(20)).max(0);
        let y = header + self.scale(14);
        let compact_chinese = self
            .app_config
            .language
            .to_ascii_lowercase()
            .starts_with("zh");
        if self.install_page_content_visible() {
            let metrics = LayoutMetrics::for_dpi(self.dpi);
            let measured_install_label_width = [h.image_label, h.image_volume_label]
                .into_iter()
                .map(|control| measure_text(hwnd, self.font, &get_text(control), None).width)
                .max()
                .unwrap_or_default()
                + self.scale(8);
            let label_width = measured_install_label_width
                .max(self.scale(if compact_chinese { 68 } else { 108 }))
                .min(content_width / 3);
            let browse_width = fitted_button_width(h.browse, self.dpi, self.scale(80));
            let image_row_height = metrics.field_height.max(self.scale(24));
            let _ = MoveWindow(
                h.image_label,
                content_left,
                centered_control_y_ceil(y, image_row_height, metrics.label_height),
                label_width,
                metrics.label_height,
                repaint,
            );
            let _ = MoveWindow(
                h.image_edit,
                content_left + label_width,
                centered_control_y_ceil(y, image_row_height, metrics.field_height),
                (content_width - label_width - browse_width - self.scale(10)).max(0),
                metrics.field_height,
                repaint,
            );
            let _ = MoveWindow(
                h.browse,
                content_right - browse_width,
                centered_control_y_ceil(y, image_row_height, self.scale(24)),
                browse_width,
                self.scale(24),
                repaint,
            );
            let volume_y = y + self.scale(32);
            let volume_closed_height =
                theme::combo_closed_height(h.image_volume, metrics.field_height);
            let volume_row_height = volume_closed_height.max(metrics.label_height);
            let _ = MoveWindow(
                h.image_volume_label,
                content_left,
                centered_control_y_ceil(volume_y, volume_row_height, metrics.label_height),
                label_width,
                metrics.label_height,
                repaint,
            );
            let _ = MoveWindow(
                h.image_volume,
                content_left + label_width,
                centered_control_y_ceil(volume_y, volume_row_height, volume_closed_height),
                (content_width - label_width).clamp(0, self.scale(420)),
                self.scale(180),
                repaint,
            );
            let image_volume_layout_active = self.page == Page::Install
                && !self.easy_mode_enabled()
                && !self.advanced_visible
                && !self.progress_visible;
            let volume_row_expansion = if image_volume_layout_active {
                self.install_volume_layout_transition
                    .map(InstallVolumeLayoutTransition::expansion)
                    .unwrap_or(if self.install_volume_row_presented {
                        34
                    } else {
                        0
                    })
            } else {
                0
            };
            let table_label_y = install_partition_heading_y(y, self.dpi, volume_row_expansion);
            let _ = MoveWindow(
                h.partitions_label,
                content_left,
                table_label_y,
                content_width,
                metrics.label_height,
                repaint,
            );
            let table_y = table_label_y + self.scale(26);
            let option_rows = 6;
            let reserved_below_table = self.scale(22 + option_rows * 34);
            let table_height = self
                .scale(140)
                .min((footer_y - table_y - reserved_below_table).max(0));
            let _ = MoveWindow(
                h.partitions,
                content_left,
                table_y,
                content_width,
                table_height,
                repaint,
            );
            let options_y = table_y + table_height + self.scale(12);
            let second_y = options_y + self.scale(34);
            let check_width = |control: HWND| {
                measure_text(hwnd, self.font, &get_text(control), None).width + self.scale(26)
            };
            let format_width = check_width(h.format);
            let boot_width = check_width(h.boot);
            let unattended_width = check_width(h.unattend);
            let reboot_width = check_width(h.reboot).max(self.scale(72));
            let driver_label_width = measure_text(hwnd, self.font, &get_text(h.driver_label), None)
                .width
                + self.scale(2);
            let driver_width = self.scale(116);
            let required_option_width = format_width
                + boot_width
                + unattended_width
                + reboot_width
                + driver_label_width
                + driver_width
                + metrics.control_gap * 5
                + metrics.tight_gap;
            let very_compact_options = content_width < required_option_width;
            let driver_closed_height = theme::combo_closed_height(h.driver, metrics.field_height);
            let option_row_height = driver_closed_height.max(self.scale(24));
            let check_y = centered_control_y_ceil(options_y, option_row_height, self.scale(24));
            let _ = MoveWindow(
                h.format,
                content_left,
                check_y,
                format_width,
                self.scale(24),
                repaint,
            );
            let boot_x = content_left + format_width + metrics.control_gap;
            let _ = MoveWindow(h.boot, boot_x, check_y, boot_width, self.scale(24), repaint);
            let unattended_x = boot_x + boot_width + metrics.control_gap;
            let _ = MoveWindow(
                h.unattend,
                unattended_x,
                check_y,
                unattended_width,
                self.scale(24),
                repaint,
            );
            let driver_x = if very_compact_options {
                content_left
            } else {
                unattended_x + unattended_width + metrics.control_gap
            };
            let driver_y = if very_compact_options {
                second_y + self.scale(34)
            } else {
                options_y
            };
            let driver_field_x = driver_x + driver_label_width + metrics.tight_gap;
            // Checkbox controls include an 8px visual tail after their caption.  Add the same tail
            // after the driver field so the field-to-Restart glyph distance matches the preceding
            // checkbox-to-checkbox rhythm instead of appearing cramped in a wide window.
            let reboot_gap = metrics.control_gap + self.scale(8);
            let driver_width = if very_compact_options {
                (content_width - driver_label_width - metrics.tight_gap).max(0)
            } else {
                driver_width
                    .min((content_right - driver_field_x - reboot_gap - reboot_width).max(0))
            };
            let reboot_x = if very_compact_options {
                content_right - reboot_width
            } else {
                driver_field_x + driver_width + reboot_gap
            };
            let _ = MoveWindow(
                h.driver_label,
                driver_x,
                centered_control_y_ceil(driver_y, option_row_height, metrics.label_height),
                driver_label_width,
                metrics.label_height,
                repaint,
            );
            let _ = MoveWindow(
                h.driver,
                driver_field_x,
                centered_control_y_ceil(driver_y, option_row_height, driver_closed_height),
                driver_width,
                self.scale(180),
                repaint,
            );
            let _ = MoveWindow(
                h.reboot,
                reboot_x,
                check_y,
                reboot_width,
                self.scale(24),
                repaint,
            );
            let install_mode_label_width = shared_install_mode_label_width(
                measure_text(hwnd, self.font, &crate::tr!("引导模式:"), None).width,
                measure_text(hwnd, self.font, &crate::tr!("启动签名:"), None).width,
                self.scale(2),
                self.scale(60),
                self.scale(132),
            );
            let boot_mode_closed_height =
                theme::combo_closed_height(h.boot_mode, metrics.field_height);
            let second_row_height = boot_mode_closed_height.max(self.scale(24));
            let _ = MoveWindow(
                h.boot_label,
                content_left,
                centered_control_y_ceil(second_y, second_row_height, metrics.label_height),
                install_mode_label_width,
                metrics.label_height,
                repaint,
            );
            let boot_mode_x = content_left + install_mode_label_width + self.scale(4);
            let boot_mode_width = self.scale(124);
            let _ = MoveWindow(
                h.boot_mode,
                boot_mode_x,
                centered_control_y_ceil(second_y, second_row_height, boot_mode_closed_height),
                boot_mode_width,
                self.scale(180),
                repaint,
            );
            let unattend_browse_width = fitted_button_width(
                h.unattend_browse,
                self.dpi,
                self.scale(if compact_chinese { 132 } else { 180 }),
            )
            .min(self.scale(360));
            let unattend_clear_width = self.scale(if compact_chinese { 58 } else { 76 });
            let unattend_x = boot_mode_x + boot_mode_width + self.scale(12);
            let _ = MoveWindow(
                h.unattend_browse,
                unattend_x,
                second_y,
                unattend_browse_width.min((content_right - unattend_x).max(0)),
                self.scale(24),
                repaint,
            );
            let clear_x = unattend_x + unattend_browse_width + self.scale(8);
            let has_custom_unattend = !self.custom_unattend_path.trim().is_empty();
            if has_custom_unattend {
                let _ = MoveWindow(
                    h.unattend_clear,
                    clear_x,
                    second_y,
                    unattend_clear_width.min((content_right - clear_x).max(0)),
                    self.scale(24),
                    repaint,
                );
            } else {
                // A hidden owner-drawn button must not overlap the hint. Windows can retain its last
                // composed pixels while the row is being relaid out, which looked like an unlabeled
                // button underneath the built-in unattended-config hint.
                let _ = MoveWindow(h.unattend_clear, 0, 0, 0, 0, false);
            }
            // Do not reserve room for Clear until a custom answer file actually exists.
            let inline_path_x = if !has_custom_unattend {
                clear_x
            } else {
                clear_x + unattend_clear_width + self.scale(8)
            };
            let inline_path_width = (content_right - inline_path_x).max(0);
            // The hint stays beside the buttons only when it fits there on one line; a wrapped
            // second line would be cut off by the one-line label.
            let hint_width = control_text_width(h.unattend_path);
            // The custom answer-file controls exist only in Advanced mode; outside it they are
            // hidden and must not push the following option row down.
            let custom_unattend_visible =
                self.app_config.ui_mode() == crate::core::app_config::UiMode::Advanced;
            let path_on_own_row = custom_unattend_visible
                && (inline_path_width < self.scale(260) || hint_width > inline_path_width);
            let path_y = if path_on_own_row {
                if very_compact_options {
                    driver_y + self.scale(34)
                } else {
                    second_y + self.scale(34)
                }
            } else {
                second_y
            };
            let path_x = if path_on_own_row {
                content_left
            } else {
                inline_path_x
            };
            let path_width = (content_right - path_x).max(0);
            let path_height =
                control_wrapped_height(h.unattend_path, path_width).max(self.scale(20));
            let _ = MoveWindow(
                h.unattend_path,
                path_x,
                path_y + self.scale(3),
                path_width,
                path_height,
                repaint,
            );
            let third_y = if path_on_own_row {
                path_y + path_height + self.scale(8)
            } else {
                second_y + self.scale(34)
            };
            let custom_mode_row_y = third_y;
            let custom_mode_label_width =
                measure_text(hwnd, self.font, &get_text(h.custom_mode_label), None)
                    .width
                    .clamp(self.scale(60), self.scale(112));
            let custom_mode_closed_height =
                theme::combo_closed_height(h.custom_mode, metrics.field_height);
            let custom_mode_row_height = custom_mode_closed_height.max(metrics.label_height);
            let custom_mode_x = content_left + custom_mode_label_width + self.scale(4);
            let dual_boot_selected =
                SendMessageW(h.custom_mode, 0x0147, WPARAM(0), LPARAM(0)).0 == 2;
            let desired_pca_label_width =
                measure_text(hwnd, self.font, &get_text(h.pca_label), None)
                    .width
                    .saturating_add(self.scale(2))
                    .clamp(self.scale(60), self.scale(156));
            // Partition/full-disk keep both selectors on one row. At the minimum supported window
            // width the two combo boxes share the remaining space instead of allowing the PCA field
            // to collapse or overlap the right edge. Dual boot uses its capacity controls on this row,
            // so PCA moves to the following row and can use its preferred width.
            let supplement_layout = install_mode_supplement_layout(InstallModeSupplementMetrics {
                content_left,
                content_right,
                custom_mode_x,
                preferred_custom_mode_width: self.scale(190),
                desired_pca_label_width,
                preferred_pca_combo_width: self.scale(144),
                minimum_combo_width: self.scale(88),
                custom_mode_row_y,
                inline_gap: self.scale(12),
                label_gap: self.scale(4),
                next_row_offset: self.scale(34),
                dual_boot_selected,
            });
            let _ = MoveWindow(
                h.custom_mode_label,
                content_left,
                centered_control_y_ceil(
                    custom_mode_row_y,
                    custom_mode_row_height,
                    metrics.label_height,
                ),
                custom_mode_label_width,
                metrics.label_height,
                repaint,
            );
            let custom_mode_width = supplement_layout.custom_mode_width;
            let _ = MoveWindow(
                h.custom_mode,
                custom_mode_x,
                centered_control_y_ceil(
                    custom_mode_row_y,
                    custom_mode_row_height,
                    custom_mode_closed_height,
                ),
                custom_mode_width,
                self.scale(180),
                repaint,
            );
            let image_ready = self
                .effective_image_path
                .as_deref()
                .is_some_and(|path| !path.trim().is_empty())
                || self.xp_i386_source.is_some();
            let custom_mode_visibility = custom_install_mode_visibility(
                self.install_page_content_visible(),
                image_ready,
                dual_boot_selected,
            );
            for (control, visible) in custom_install_mode_controls(&h)
                .into_iter()
                .zip(custom_mode_visibility)
            {
                let _ = ShowWindow(control, if visible { SW_SHOW } else { SW_HIDE });
            }
            let dual_label_x = custom_mode_x + custom_mode_width + self.scale(12);
            let dual_label_width =
                measure_text(hwnd, self.font, &get_text(h.dual_boot_size_label), None)
                    .width
                    .clamp(self.scale(72), self.scale(120));
            let dual_edit_x = dual_label_x + dual_label_width + self.scale(4);
            let dual_edit_width = self.scale(56);
            let _ = MoveWindow(
                h.dual_boot_size_label,
                dual_label_x,
                centered_control_y_ceil(
                    custom_mode_row_y,
                    custom_mode_row_height,
                    metrics.label_height,
                ),
                dual_label_width,
                metrics.label_height,
                repaint,
            );
            let _ = MoveWindow(
                h.dual_boot_size,
                dual_edit_x,
                centered_control_y_ceil(
                    custom_mode_row_y,
                    custom_mode_row_height,
                    metrics.field_height,
                ),
                dual_edit_width,
                metrics.field_height,
                repaint,
            );
            let _ = MoveWindow(
                h.dual_boot_size_unit,
                dual_edit_x + dual_edit_width + self.scale(4),
                centered_control_y_ceil(
                    custom_mode_row_y,
                    custom_mode_row_height,
                    metrics.label_height,
                ),
                self.scale(28),
                metrics.label_height,
                repaint,
            );
            let pca_row_y = supplement_layout.pca_row_y;
            let pca_x = supplement_layout.pca_x;
            let pca_closed_height = theme::combo_closed_height(h.pca_mode, metrics.field_height);
            let pca_row_height = pca_closed_height.max(metrics.label_height);
            let _ = MoveWindow(
                h.pca_label,
                pca_x,
                centered_control_y_ceil(pca_row_y, pca_row_height, metrics.label_height),
                supplement_layout.pca_label_width,
                metrics.label_height,
                repaint,
            );
            let pca_combo_x = supplement_layout.pca_combo_x;
            let _ = MoveWindow(
                h.pca_mode,
                pca_combo_x,
                centered_control_y_ceil(pca_row_y, pca_row_height, pca_closed_height),
                supplement_layout.pca_combo_width,
                self.scale(180),
                repaint,
            );
        }
        let button_gap = self.scale(8);
        let command_visibility = command_bar_visibility(
            self.page,
            self.easy_mode_enabled(),
            self.app_config.automation_export_visible(),
            self.advanced_visible,
            self.progress_visible,
        );
        // Wide enough for the longest translated command caption.
        let widest_command = [h.automation_export, h.advanced, h.refresh, h.primary]
            .into_iter()
            .map(|button| control_text_width(button) + self.scale(24))
            .max()
            .unwrap_or(0);
        let preferred_button_width = self
            .scale(if compact_chinese { 96 } else { 136 })
            .max(widest_command.min(self.scale(260)));
        let command_button_width = command_button_width(
            content_width,
            button_gap,
            preferred_button_width,
            command_visibility,
        );
        // Pack the controls that are actually visible. In particular, Hardware has Save and
        // Copy but no Refresh; reserving the hidden middle slot left an obvious empty gap after a
        // page switch. Keeping this calculation independent of the previous page also makes a
        // relayout after localization or DPI changes deterministic.
        let command_layout = command_bar_layout(
            content_right,
            button_gap,
            command_button_width,
            command_visibility,
        );
        let advanced_x = if self.advanced_visible {
            centered_command_button_x(content_left, content_width, command_button_width)
        } else {
            command_layout.x[1].unwrap_or(content_right)
        };
        let automation_x = command_layout.x[0].unwrap_or(content_right);
        let refresh_x = command_layout.x[2].unwrap_or(content_right);
        let primary_x = command_layout.x[3].unwrap_or(content_right);
        let status_right_edge =
            command_status_right_edge(self.advanced_visible, advanced_x, command_layout.left_edge);
        let status_layout = self.footer_status_horizontal(hwnd, status_right_edge);
        let _ = MoveWindow(
            h.automation_export,
            automation_x,
            footer_y + self.scale(12),
            command_button_width,
            self.scale(28),
            repaint,
        );
        let _ = MoveWindow(
            h.advanced,
            advanced_x,
            footer_y + self.scale(12),
            command_button_width,
            self.scale(28),
            repaint,
        );
        let _ = MoveWindow(
            h.refresh,
            refresh_x,
            footer_y + self.scale(12),
            command_button_width,
            self.scale(28),
            repaint,
        );
        let _ = MoveWindow(
            h.primary,
            primary_x,
            footer_y + self.scale(12),
            command_button_width,
            self.scale(28),
            repaint,
        );
        // A long translated status (boot mode, TPM, secure boot) may take three lines: give it
        // the whole command bar height instead of cutting off the last line.
        let (status_y, status_height) = footer_status_vertical(footer_y, command, self.dpi);
        let _ = MoveWindow(
            h.status,
            status_layout.x,
            status_y,
            status_layout.width,
            status_height,
            repaint,
        );
        let page_top = if self.progress_visible {
            margin
        } else {
            header + self.scale(14)
        };
        let page_height = if self.progress_visible {
            (height - margin * 2).max(0)
        } else {
            (footer_y - page_top - self.scale(10)).max(0)
        };
        let page_rect = PageRect {
            x: content_left,
            y: page_top,
            width: content_width,
            height: page_height,
        };
        match active_layout_surface(
            self.progress_visible,
            self.advanced_visible,
            self.easy_mode_enabled(),
            self.page,
        ) {
            ActiveLayoutSurface::Progress => {
                if let Some(page) = &self.progress_page {
                    page.layout(content_left, page_top, content_width, page_height, self.dpi);
                }
            }
            ActiveLayoutSurface::Advanced => {
                if let Some(page) = &self.advanced_page {
                    page.layout(content_left, page_top, content_width, page_height, self.dpi);
                }
            }
            ActiveLayoutSurface::Easy => {
                if let Some(page) = &self.easy_page {
                    page.layout(page_rect, self.dpi);
                }
            }
            ActiveLayoutSurface::Standard(Page::Install) => {}
            ActiveLayoutSurface::Standard(Page::Backup) => {
                if let Some(page) = &self.backup_page {
                    page.layout(content_left, page_top, content_width, self.dpi);
                }
            }
            ActiveLayoutSurface::Standard(Page::Download) => {
                if let Some(page) = &self.download_page {
                    page.layout(page_rect, self.dpi);
                }
            }
            ActiveLayoutSurface::Standard(Page::Tools) => {
                if let Some(page) = &self.tools_page {
                    page.layout(page_rect, self.dpi);
                }
            }
            ActiveLayoutSurface::Standard(Page::Hardware) => {
                if let Some(page) = &self.hardware_page {
                    page.layout(page_rect, self.dpi);
                }
            }
            ActiveLayoutSurface::Standard(Page::About) => {
                if let Some(page) = &self.about_page {
                    page.layout(page_rect, self.dpi);
                }
            }
        }
    }

    /// Repositions only global command-bar controls. Page switches use `layout`, which now lays out
    /// exactly one visible surface; this helper remains for settings that change only footer
    /// visibility without changing the active page.
    pub(super) unsafe fn layout_page_switch_chrome(&self, hwnd: HWND) {
        let Some(h) = self.handles else { return };
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let width = (rect.right - rect.left).max(0);
        let height = (rect.bottom - rect.top).max(0);
        let nav = self.nav_width(hwnd);
        let command = self.scale(COMMAND_HEIGHT);
        let margin = self.scale(24);
        let content_left = if self.progress_visible {
            margin
        } else {
            nav + margin
        };
        let content_right = width - margin;
        let content_width = (content_right - content_left).max(0);
        let footer_y = height - command;
        let compact_chinese = self
            .app_config
            .language
            .to_ascii_lowercase()
            .starts_with("zh");
        let button_gap = self.scale(8);
        let command_visibility = command_bar_visibility(
            self.page,
            self.easy_mode_enabled(),
            self.app_config.automation_export_visible(),
            self.advanced_visible,
            self.progress_visible,
        );
        // Wide enough for the longest translated command caption.
        let widest_command = [h.automation_export, h.advanced, h.refresh, h.primary]
            .into_iter()
            .map(|button| control_text_width(button) + self.scale(24))
            .max()
            .unwrap_or(0);
        let preferred_button_width = self
            .scale(if compact_chinese { 96 } else { 136 })
            .max(widest_command.min(self.scale(260)));
        let command_button_width = command_button_width(
            content_width,
            button_gap,
            preferred_button_width,
            command_visibility,
        );
        let command_layout = command_bar_layout(
            content_right,
            button_gap,
            command_button_width,
            command_visibility,
        );
        let advanced_x = if self.advanced_visible {
            centered_command_button_x(content_left, content_width, command_button_width)
        } else {
            command_layout.x[1].unwrap_or(content_right)
        };
        let status_right_edge =
            command_status_right_edge(self.advanced_visible, advanced_x, command_layout.left_edge);
        let status_layout = self.footer_status_horizontal(hwnd, status_right_edge);
        for (control, x) in [
            (
                h.automation_export,
                command_layout.x[0].unwrap_or(content_right),
            ),
            (h.advanced, advanced_x),
            (h.refresh, command_layout.x[2].unwrap_or(content_right)),
            (h.primary, command_layout.x[3].unwrap_or(content_right)),
        ] {
            let _ = MoveWindow(
                control,
                x,
                footer_y + self.scale(12),
                command_button_width,
                self.scale(28),
                false,
            );
        }
        let (status_y, status_height) = footer_status_vertical(footer_y, command, self.dpi);
        let _ = MoveWindow(
            h.status,
            status_layout.x,
            status_y,
            status_layout.width,
            status_height,
            false,
        );
    }
}
