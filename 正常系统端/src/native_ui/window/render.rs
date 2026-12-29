use super::*;

impl NativeWindow {
    pub(super) unsafe fn draw_footer_status(&self, item: &DRAWITEMSTRUCT) {
        let dc = item.hDC;
        let _ = FillRect(dc, &item.rcItem, self.brushes.window);
        let text = get_text(item.hwndItem);
        if text.is_empty() {
            return;
        }
        let mut wide = text.encode_utf16().collect::<Vec<_>>();
        let old_font = SelectObject(dc, self.font);
        let _ = SetBkMode(dc, TRANSPARENT);
        let color = self.control_palette().text;
        let _ = SetTextColor(dc, color);
        let mut measured = RECT {
            left: item.rcItem.left,
            top: 0,
            right: item.rcItem.right,
            bottom: 0,
        };
        let _ = DrawTextW(
            dc,
            &mut wide,
            &mut measured,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
        );
        let layout = footer_status_layout(
            self.scale(6),
            self.scale(28),
            measured.bottom.saturating_sub(measured.top),
            item.rcItem.bottom.saturating_sub(item.rcItem.top),
        );
        let mut text_rect = RECT {
            left: item.rcItem.left,
            top: layout.y,
            right: item.rcItem.right,
            bottom: layout.y.saturating_add(layout.height),
        };
        let flags = DT_WORDBREAK | DT_NOPREFIX;
        let _ = DrawTextW(dc, &mut wide, &mut text_rect, flags);
        let _ = SelectObject(dc, old_font);
    }

    pub(super) unsafe fn draw_list_header(&self, item: &DRAWITEMSTRUCT) {
        self.draw_header_cell(item.hDC, item.hwndItem, item.itemID as usize, item.rcItem);
    }

    unsafe fn draw_header_cell(&self, dc: HDC, header: HWND, index: usize, rect: RECT) {
        let palette = self.control_palette();
        let brush = CreateSolidBrush(palette.button);
        let _ = FillRect(dc, &rect, brush);
        let _ = DeleteObject(brush);

        let mut text = vec![0u16; 128];
        let mut header_item = HDITEMW {
            mask: HDI_TEXT,
            pszText: windows::core::PWSTR(text.as_mut_ptr()),
            cchTextMax: text.len() as i32,
            ..Default::default()
        };
        let _ = SendMessageW(
            header,
            0x120B,
            WPARAM(index),
            LPARAM((&mut header_item as *mut HDITEMW) as isize),
        );
        let length = text.iter().position(|ch| *ch == 0).unwrap_or(text.len());
        text.truncate(length);

        let _ = SetBkMode(dc, TRANSPARENT);
        let _ = SetTextColor(dc, palette.text);
        let old_font = SelectObject(dc, self.font);
        let mut text_rect = rect;
        text_rect.left += self.scale(8);
        text_rect.right -= self.scale(6);
        let _ = DrawTextW(
            dc,
            &mut text,
            &mut text_rect,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        let _ = SelectObject(dc, old_font);
        draw_line(
            dc,
            rect.right - 1,
            rect.top + self.scale(4),
            rect.right - 1,
            rect.bottom - self.scale(4),
            palette.separator,
        );
    }

    pub(super) unsafe fn draw_button(&self, item: &DRAWITEMSTRUCT) {
        let id = item.CtlID as u16;
        let is_nav = (ID_NAV_INSTALL..=ID_NAV_ABOUT).contains(&id);
        let is_current_nav = match self.page {
            Page::Install => id == ID_NAV_INSTALL,
            Page::Backup => id == ID_NAV_BACKUP,
            Page::Download => id == ID_NAV_DOWNLOAD,
            Page::Tools => id == ID_NAV_TOOLS,
            Page::Hardware => id == ID_NAV_HARDWARE,
            Page::About => id == ID_NAV_ABOUT,
        };
        let download_tab = match DownloadPage::command_intent(id) {
            Some(DownloadIntent::SelectTab(tab)) => Some(tab),
            _ => None,
        };
        let role = if let Some(tab) = download_tab {
            ButtonRole::Navigation {
                selected: self
                    .download_page
                    .as_ref()
                    .is_some_and(|page| page.selected_tab() == tab),
            }
        } else if is_nav {
            ButtonRole::Navigation {
                selected: is_current_nav,
            }
        } else {
            command_button_role(id)
        };
        let palette = self.control_palette();
        draw_inno_button(item, palette, role, self.font, self.dpi);
    }
}

pub(super) unsafe fn draw_line(dc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, color: COLORREF) {
    let pen = windows::Win32::Graphics::Gdi::CreatePen(PEN_STYLE(0), 1, color);
    let old = SelectObject(dc, pen);
    let _ = MoveToEx(dc, x1, y1, None);
    let _ = LineTo(dc, x2, y2);
    let _ = SelectObject(dc, old);
    let _ = DeleteObject(pen);
}

impl NativeWindow {
    pub(super) unsafe fn create_fonts(&mut self) {
        if !self.font.is_invalid() {
            let _ = DeleteObject(self.font);
        }
        if !self.font_bold.is_invalid() {
            let _ = DeleteObject(self.font_bold);
        }
        if !self.font_brand.is_invalid() {
            let _ = DeleteObject(self.font_brand);
        }
        // Keep every native surface on the same CJK-capable UI family.  Mixing Segoe UI on the
        // main window with Microsoft YaHei in tool dialogs changes glyph metrics and makes the
        // migrated interface visibly jump between pages.
        let face = wide("Microsoft YaHei");
        self.font = CreateFontW(
            -self.scale(12),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            PCWSTR(face.as_ptr()),
        );
        self.font_bold = CreateFontW(
            -self.scale(14),
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            PCWSTR(face.as_ptr()),
        );
        self.font_brand = CreateFontW(
            -self.scale(16),
            0,
            0,
            0,
            700,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            PCWSTR(face.as_ptr()),
        );
    }

    pub(super) unsafe fn apply_native_dark_theme(&mut self, hwnd: HWND) {
        let enabled: i32 = i32::from(self.palette.dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&enabled as *const i32).cast(),
            size_of::<i32>() as u32,
        );
        let control_palette = self.control_palette();
        self.brushes = Brushes::new(control_palette);

        let Some(h) = self.handles else { return };
        let control_theme = if self.palette.dark {
            w!("DarkMode_Explorer")
        } else {
            w!("Explorer")
        };
        for control in h.nav.iter().copied().chain([
            h.browse,
            h.format,
            h.boot,
            h.unattend,
            h.unattend_browse,
            h.unattend_clear,
            h.reboot,
            h.automation_export,
            h.advanced,
            h.refresh,
            h.primary,
        ]) {
            let _ = SetWindowTheme(control, control_theme, PCWSTR::null());
        }
        // The main installation check boxes are created directly by this window rather than by a
        // page object with its own `apply_theme` method.  Merely assigning Explorer/DarkExplorer
        // leaves Windows 10 drawing a light glyph and black caption in dark mode.  Route these
        // controls through the shared deterministic checkbox renderer just like the backup and
        // easy-mode pages do.  Reapplying this on a system-theme change also refreshes the
        // subclass palette reference without changing USER32's checkbox behaviour.
        for checkbox in [h.format, h.boot, h.unattend, h.reboot] {
            theme::apply_control_theme(
                checkbox,
                control_palette,
                theme::NativeControlKind::General,
            );
        }
        for field in [
            h.image_edit,
            h.image_volume,
            h.custom_mode,
            h.dual_boot_size,
            h.driver,
            h.boot_mode,
            h.pca_mode,
        ] {
            theme::apply_control_theme(field, control_palette, theme::NativeControlKind::Field);
        }

        for list in [
            Some(h.partitions),
            self.backup_page
                .as_ref()
                .map(|page| page.handles().source_list),
            self.download_page.as_ref().map(|page| page.resources),
            self.hardware_page.as_ref().map(|page| page.report),
        ]
        .into_iter()
        .flatten()
        {
            let _ = theme::apply_list_view_theme(list, control_palette);
        }

        // ListView does not consistently inherit the dark client colors before Windows 11.
        // Explicit colors keep the control readable while retaining native header/selection drawing.
        let _ = SendMessageW(
            h.partitions,
            0x1001,
            WPARAM(0),
            LPARAM(control_palette.edit.0 as isize),
        );
        let _ = SendMessageW(
            h.partitions,
            0x1026,
            WPARAM(0),
            LPARAM(control_palette.edit.0 as isize),
        );
        let _ = SendMessageW(
            h.partitions,
            0x1024,
            WPARAM(0),
            LPARAM(control_palette.text.0 as isize),
        );
        if let Some(page) = &self.backup_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.advanced_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.download_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.progress_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.easy_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.hardware_page {
            page.apply_theme(control_palette);
        }
        if let Some(page) = &self.about_page {
            page.apply_theme(control_palette);
        }
    }

    pub(super) fn control_palette(&self) -> theme::Palette {
        self.palette
    }

    pub(super) unsafe fn refresh_system_theme(&mut self, hwnd: HWND) {
        let palette = theme::Palette::system();
        let (selection_text, selection_fill) = theme::list_selection_colors(palette, false);
        crate::native_ui::syscolor_hook::set_selection_colors(selection_fill, selection_text);
        // WM_THEMECHANGED invalidates cached UxTheme handles even when the light/dark bit did not
        // change.  Reapply the complete control tree every time, but keep the visible transition
        // atomic so pages and their scrollbars cannot expose a mixture of old and new colours.
        let redraw = redraw::begin_page_transition(hwnd, "切换主题");
        self.palette = palette;
        self.apply_native_dark_theme(hwnd);
        redraw::resume(hwnd, redraw);
    }

    pub(super) unsafe fn apply_fonts(&self) {
        if let Some(h) = &self.handles {
            for hwnd in h.nav.iter().copied().chain([
                h.description,
                h.image_label,
                h.image_edit,
                h.browse,
                h.image_volume_label,
                h.image_volume,
                h.partitions_label,
                h.partitions,
                h.custom_mode_label,
                h.custom_mode,
                h.dual_boot_size_label,
                h.dual_boot_size,
                h.dual_boot_size_unit,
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
                h.advanced,
                h.refresh,
                h.status,
                h.primary,
            ]) {
                let _ = SendMessageW(hwnd, WM_SETFONT, WPARAM(self.font.0 as usize), LPARAM(1));
            }
            let _ = SendMessageW(
                h.title,
                WM_SETFONT,
                WPARAM(self.font_bold.0 as usize),
                LPARAM(1),
            );
            let _ = SendMessageW(
                h.brand,
                WM_SETFONT,
                WPARAM(self.font_brand.0 as usize),
                LPARAM(1),
            );
        }
        if let Some(page) = &self.backup_page {
            page.apply_font(self.font);
        }
        if let Some(page) = &self.download_page {
            page.apply_font(self.font);
        }
        if let Some(page) = &self.easy_page {
            page.apply_font(self.font);
        }
        if let Some(page) = &self.tools_page {
            page.apply_font(self.font);
        }
        if let Some(page) = &self.hardware_page {
            page.apply_font(self.font);
        }
        if let Some(page) = &self.about_page {
            page.apply_font(self.font, self.font_bold);
        }
        if let Some(page) = &self.advanced_page {
            page.apply_font(self.font, self.font_bold);
        }
        if let Some(page) = &self.progress_page {
            page.apply_font(self.font, self.font_bold);
        }
    }
}
