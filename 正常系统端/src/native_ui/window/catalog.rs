use super::*;

pub(super) fn catalogue_status_message(state: &CatalogueState) -> String {
    match state {
        CatalogueState::NotLoaded => String::new(),
        CatalogueState::Loading => crate::tr!("正在刷新在线资源目录..."),
        CatalogueState::Ready => crate::tr!("在线资源目录已刷新。"),
        CatalogueState::Failed(message) => message.clone(),
    }
}

pub(super) fn maintenance_pe_from_catalogue(catalogue: &[OnlinePE]) -> Option<OnlinePE> {
    catalogue
        .iter()
        .find(|pe| {
            pe.filename
                .eq_ignore_ascii_case(lr_core::branding::PE_WIM_NAME)
        })
        .cloned()
}

impl NativeWindow {
    pub(super) unsafe fn request_easy_catalogue_resolution(
        &mut self,
        hwnd: HWND,
        config: crate::download::config::EasyModeConfig,
    ) {
        self.easy_catalogue_generation = self.easy_catalogue_generation.wrapping_add(1);
        let generation = self.easy_catalogue_generation;
        self.easy_controller.set_catalogue(None, true);
        if let Some(page) = &mut self.easy_page {
            page.update(&self.easy_controller.view());
        }
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            // Easy-mode configuration originates from the fixed HTTPS catalogue.  Preserve its
            // narrowly scoped compatibility with historical Microsoft HTTP payload URLs.
            let result = crate::core::remote_wim_metadata::resolve_easy_mode_config(&config, true)
                .map_err(|error| error.to_string());
            let payload = Box::into_raw(Box::new(EasyCatalogueMessage { generation, result }));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_EASY_CATALOGUE_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
    }

    /// Starts the incremental-update check on a worker thread. The result arrives as
    /// `WM_APP_UPDATE_READY`, so the network request never delays the first frame.
    pub(super) unsafe fn poll_catalogue_messages(&mut self, hwnd: HWND) {
        let remote = match self
            .catalogue_messages
            .as_ref()
            .map(|receiver| receiver.try_recv())
        {
            None | Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return,
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                self.catalogue_messages = None;
                let _ = KillTimer(hwnd, CATALOGUE_TIMER_ID);
                let error = crate::tr!("远程资源目录加载线程异常结束，请重试。");
                self.download_controller.fail_refresh(error.clone());
                if let Some(page) = &self.download_page {
                    page.set_status(&catalogue_status_message(self.download_controller.state()));
                }
                return;
            }
            Some(Ok(remote)) => remote,
        };

        self.catalogue_messages = None;
        let _ = KillTimer(hwnd, CATALOGUE_TIMER_ID);
        if !remote.loaded {
            let error = remote
                .error
                .unwrap_or_else(|| crate::tr!("远程资源目录加载失败"));
            self.download_controller.fail_refresh(error.clone());
            if let Some(page) = &self.download_page {
                page.set_status(&catalogue_status_message(self.download_controller.state()));
            }
            return;
        }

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
        self.download_controller
            .replace_trusted_remote_catalogue(&catalogue);
        if !catalogue.pe_list.is_empty() {
            self.pe_catalogue = catalogue.pe_list.clone();
            if let Err(error) = PeCache::save(&catalogue.pe_list) {
                log::warn!("刷新 PE 目录后保存本地缓存失败: {error}");
            }
            self.update_backup_primary_state();
            if self.handles.is_some() {
                self.layout(hwnd);
                self.update_install_primary_state();
                redraw::invalidate_client_tree(hwnd);
            }
        }
        if let Some(page) = &mut self.download_page {
            page.replace_software_categories(
                &self.download_controller.software_category_names(),
                self.download_controller.selected_software_category(),
            );
            page.replace_rows(&self.download_controller.rows());
            page.set_status(&catalogue_status_message(self.download_controller.state()));
        }

        let easy_config = remote
            .easy_content
            .as_deref()
            .and_then(crate::download::config::EasyModeConfig::parse);
        if easy_config
            .as_ref()
            .is_some_and(easy_catalogue_needs_resolution)
        {
            self.request_easy_catalogue_resolution(hwnd, easy_config.expect("checked above"));
        } else {
            self.easy_controller
                .set_catalogue(easy_config.as_ref(), false);
        }
        let easy_mode_enabled = self.easy_mode_enabled();
        if let Some(page) = &mut self.easy_page {
            page.update(&self.easy_controller.view());
            if self.page != Page::Install
                || !easy_mode_enabled
                || self.advanced_visible
                || self.progress_visible
            {
                page.show(false);
            }
        }
    }
}
