use super::*;

impl NativeWindow {
    pub(super) fn request_app_update_check(&self, hwnd: HWND) {
        if !crate::core::app_update::is_enabled() {
            return;
        }
        if !self.app_config.update_check_enabled {
            log::info!("[UPDATE] 已关闭“自动检查更新”，本次启动不检查新版本");
            return;
        }
        let window = hwnd.0 as usize;
        let spawned = std::thread::Builder::new()
            .name("lr-update-check".to_owned())
            .spawn(move || {
                let result = crate::core::app_update::check_for_update();
                let payload = Box::into_raw(Box::new(result));
                unsafe {
                    if PostMessageW(
                        HWND(window as *mut _),
                        WM_APP_UPDATE_READY,
                        WPARAM(0),
                        LPARAM(payload as isize),
                    )
                    .is_err()
                    {
                        drop(Box::from_raw(payload));
                    }
                }
            });
        if let Err(error) = spawned {
            log::warn!("[UPDATE] 无法启动更新检查线程: {error}");
        }
    }

    /// Shows the update prompt unless a long task runs (then the offer waits for the next start)
    /// or a modal dialog owns the window (then it is retried shortly).
    pub(super) unsafe fn present_app_update(
        &mut self,
        hwnd: HWND,
        offer: crate::core::app_update::UpdateOffer,
    ) {
        if !self.app_config.update_check_enabled {
            // Turned off on the About page while the check or a deferred prompt was pending.
            log::info!(
                "[UPDATE] 已关闭“自动检查更新”，不再提示新版本 {}",
                offer.manifest.version
            );
            return;
        }
        if self.has_active_long_task() || self.close_after_task {
            log::info!(
                "[UPDATE] 发现新版本 {}，但当前有正在执行的任务，本次运行不再提示",
                offer.manifest.version
            );
            return;
        }
        if !windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(hwnd).as_bool()
            || self.progress_visible
        {
            crate::native_ui::update_dialog::defer(offer);
            let _ = SetTimer(hwnd, APP_UPDATE_RETRY_TIMER_ID, 3000, None);
            return;
        }
        match crate::native_ui::update_dialog::run(hwnd, &offer) {
            crate::native_ui::update_dialog::UpdateDialogOutcome::RestartRequired => {
                crate::core::app_update::request_restart();
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            crate::native_ui::update_dialog::UpdateDialogOutcome::DisableUpdates => {
                // Only the update check stops; the modified bundled PE keeps serving installs.
                self.app_config.set_update_check_enabled(false);
                if let Some(page) = &self.about_page {
                    page.set_update_check_enabled(false);
                }
                log::info!("[UPDATE] 已禁用更新功能，可在关于页重新勾选“自动检查更新”");
            }
            crate::native_ui::update_dialog::UpdateDialogOutcome::Declined
            | crate::native_ui::update_dialog::UpdateDialogOutcome::NotInstalled => {}
        }
    }
}
