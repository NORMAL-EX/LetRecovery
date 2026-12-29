use super::*;

impl NativeWindow {
    /// LETRECOVERY_UI_AUDIT: shows every page (and both download tabs) and logs every text that
    /// does not fit its control in the current language. LETRECOVERY_UI_AUDIT_PAUSE_MS keeps each
    /// page on screen for that long, and LETRECOVERY_UI_AUDIT_MARKERS names a folder where a file
    /// per page is written when it is shown (for taking screenshots from outside).
    pub(super) unsafe fn run_ui_audit(&mut self, hwnd: HWND) {
        let pause = std::env::var("LETRECOVERY_UI_AUDIT_PAUSE_MS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(300);
        let markers = std::env::var("LETRECOVERY_UI_AUDIT_MARKERS").ok();
        let bench = std::env::var_os("LETRECOVERY_UI_RESIZE_BENCH").is_some();
        // Window sizes to audit, e.g. "1399x943,1100x760"; the current size when unset.
        let sizes: Vec<(i32, i32)> = std::env::var("LETRECOVERY_UI_AUDIT_SIZES")
            .ok()
            .map(|value| {
                value
                    .split(',')
                    .filter_map(|size| {
                        let (width, height) = size.trim().split_once('x')?;
                        Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let sizes = if sizes.is_empty() {
            vec![(0, 0)]
        } else {
            sizes
        };
        for (width, height) in sizes {
            if width > 0 && height > 0 {
                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    0,
                    0,
                    width,
                    height,
                    windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                        | SWP_NOZORDER
                        | SWP_NOACTIVATE,
                );
            }
            let mut window = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut window);
            let size_name = format!(
                "{}x{}",
                window.right - window.left,
                window.bottom - window.top
            );
            for (page, name) in [
                (Page::Install, "install"),
                (Page::Backup, "backup"),
                (Page::Download, "download"),
                (Page::Tools, "tools"),
                (Page::Hardware, "hardware"),
                (Page::About, "about"),
            ] {
                self.select_page(hwnd, page);
                let tabs: &[(Option<DownloadTab>, &str)] = if page == Page::Download {
                    &[(None, ""), (Some(DownloadTab::Software), "-software")]
                } else {
                    &[(None, "")]
                };
                for (tab, suffix) in tabs {
                    if let Some(tab) = tab {
                        self.handle_download_intent(hwnd, DownloadIntent::SelectTab(*tab));
                    }
                    let label = format!("{size_name}-{name}{suffix}");
                    pump_messages_for(pause.min(400));
                    crate::native_ui::ui_audit::audit_surface(hwnd, &format!("主窗口/{label}"));
                    if let Some(folder) = &markers {
                        let _ = std::fs::write(
                            std::path::Path::new(folder).join(format!("{label}.ready")),
                            b"1",
                        );
                    }
                    pump_messages_for(pause);
                    if bench {
                        self.run_resize_benchmark(hwnd, &label);
                    }
                }
                if page == Page::Download {
                    self.handle_download_intent(
                        hwnd,
                        DownloadIntent::SelectTab(DownloadTab::SystemImage),
                    );
                }
            }
        }
        if std::env::var_os("LETRECOVERY_UI_AUDIT_TOOLS").is_some() {
            self.run_tool_window_audit(hwnd, markers.as_deref(), pause);
        }
        self.select_page(hwnd, Page::Install);
        if let Some(folder) = &markers {
            let _ = std::fs::write(std::path::Path::new(folder).join("done.ready"), b"1");
        }
        log::info!("[UI 文本检查] 主窗口各页面检查完成");
    }

    /// LETRECOVERY_UI_AUDIT_TOOLS: opens every tool window in turn (each audits itself when it is
    /// first shown), then closes it. Message boxes a tool raises are dismissed by a watcher so
    /// the walk cannot stop at one. Tools that start external programs are skipped.
    unsafe fn run_tool_window_audit(&mut self, hwnd: HWND, markers: Option<&str>, pause: u64) {
        use std::sync::atomic::{AtomicBool, Ordering};
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumThreadWindows, EnumWindows, GetClassNameW, GetWindow, GetWindowThreadProcessId,
            PostMessageW, GW_OWNER, WM_CLOSE,
        };
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let watcher_stop = stop.clone();
        let process = std::process::id();
        let watcher = std::thread::spawn(move || {
            unsafe extern "system" fn close_message_box(
                window: HWND,
                lparam: LPARAM,
            ) -> windows::Win32::Foundation::BOOL {
                let mut owner_process = 0u32;
                let _ = GetWindowThreadProcessId(window, Some(&mut owner_process));
                if owner_process == lparam.0 as u32 && IsWindowVisible(window).as_bool() {
                    let mut class = [0u16; 16];
                    let length = GetClassNameW(window, &mut class).max(0) as usize;
                    if String::from_utf16_lossy(&class[..length]) == "#32770" {
                        let _ = PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
                windows::Win32::Foundation::BOOL(1)
            }
            while !watcher_stop.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let _ = EnumWindows(Some(close_message_box), LPARAM(process as isize));
            }
        });
        struct Owned {
            owner: HWND,
            windows: Vec<HWND>,
        }
        unsafe extern "system" fn collect_owned(
            window: HWND,
            lparam: LPARAM,
        ) -> windows::Win32::Foundation::BOOL {
            let owned = &mut *(lparam.0 as *mut Owned);
            if GetWindow(window, GW_OWNER).ok() == Some(owned.owner)
                && IsWindowVisible(window).as_bool()
            {
                owned.windows.push(window);
            }
            windows::Win32::Foundation::BOOL(1)
        }
        for (index, intent) in ToolIntent::ALL.into_iter().enumerate() {
            if matches!(
                intent,
                ToolIntent::RunGhost | ToolIntent::RunSpaceSniffer | ToolIntent::EnterPeMaintenance
            ) {
                continue;
            }
            // LETRECOVERY_UI_AUDIT_TOOLS may name the tools to open (e.g. "VerifyFileHash,...").
            if let Ok(filter) = std::env::var("LETRECOVERY_UI_AUDIT_TOOLS") {
                let name = format!("{intent:?}");
                if filter.chars().any(|c| c.is_ascii_alphabetic())
                    && !filter.split(',').any(|entry| entry.trim() == name)
                {
                    continue;
                }
            }
            log::info!("[UI 文本检查] 打开工具 {:?}", intent);
            self.handle_tool_intent(hwnd, intent);
            pump_messages_for(pause.max(900));
            // Select some text in the tool's first multi-line field, so the screenshot shows the
            // selection colours.
            {
                unsafe extern "system" fn find_report(
                    window: HWND,
                    lparam: LPARAM,
                ) -> windows::Win32::Foundation::BOOL {
                    let found = &mut *(lparam.0 as *mut HWND);
                    let mut class = [0u16; 16];
                    let length =
                        windows::Win32::UI::WindowsAndMessaging::GetClassNameW(window, &mut class)
                            .max(0) as usize;
                    if found.is_invalid()
                        && String::from_utf16_lossy(&class[..length]).eq_ignore_ascii_case("Edit")
                        && GetWindowLongPtrW(
                            window,
                            windows::Win32::UI::WindowsAndMessaging::GWL_STYLE,
                        ) & 0x0004
                            != 0
                        && IsWindowVisible(window).as_bool()
                    {
                        *found = window;
                    }
                    windows::Win32::Foundation::BOOL(1)
                }
                let mut owned = Owned {
                    owner: hwnd,
                    windows: Vec::new(),
                };
                let _ = EnumThreadWindows(
                    windows::Win32::System::Threading::GetCurrentThreadId(),
                    Some(collect_owned),
                    LPARAM(&mut owned as *mut Owned as isize),
                );
                for window in owned.windows {
                    let mut report = HWND::default();
                    let _ = windows::Win32::UI::WindowsAndMessaging::EnumChildWindows(
                        window,
                        Some(find_report),
                        LPARAM(&mut report as *mut HWND as isize),
                    );
                    if !report.is_invalid() {
                        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(report);
                        let _ = SendMessageW(report, 0x00b1, WPARAM(0), LPARAM(10));
                    }
                }
                pump_messages_for(300);
            }
            if let Some(folder) = markers {
                let _ = std::fs::write(
                    std::path::Path::new(folder).join(format!("tool-{index:02}.ready")),
                    b"1",
                );
            }
            pump_messages_for(pause);
            let mut owned = Owned {
                owner: hwnd,
                windows: Vec::new(),
            };
            let _ = EnumThreadWindows(
                windows::Win32::System::Threading::GetCurrentThreadId(),
                Some(collect_owned),
                LPARAM(&mut owned as *mut Owned as isize),
            );
            for window in owned.windows {
                let _ = PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            pump_messages_for(500);
        }
        stop.store(true, Ordering::SeqCst);
        let _ = watcher.join();
    }

    /// Drives the same code path as a live resize (WM_ENTERSIZEMOVE, one WM_SIZE per step,
    /// WM_EXITSIZEMOVE) through 80 small size steps and logs how long each step took, so the
    /// cost of following the pointer can be measured per page.
    unsafe fn run_resize_benchmark(&mut self, hwnd: HWND, label: &str) {
        let mut window = RECT::default();
        if windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut window).is_err() {
            return;
        }
        let (width, height) = (window.right - window.left, window.bottom - window.top);
        let _ = SendMessageW(hwnd, WM_ENTERSIZEMOVE, WPARAM(0), LPARAM(0));
        let _ = redraw::take_profile();
        let mut steps = Vec::with_capacity(80);
        for step in 0..80i32 {
            let phase = if step < 40 { step } else { 80 - step };
            let started = std::time::Instant::now();
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                0,
                0,
                width - phase * 4,
                height - phase * 3,
                windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            steps.push(started.elapsed().as_secs_f64() * 1000.0);
        }
        let _ = SendMessageW(hwnd, WM_EXITSIZEMOVE, WPARAM(0), LPARAM(0));
        let profile = redraw::take_profile();
        for (name, total, count) in profile.into_iter().take(14) {
            log::info!(
                "[UI 改大小测速] {label}  {name}: 共 {:.1} ms，{count} 次，每步 {:.2} ms",
                total,
                total / 80.0
            );
        }
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            width,
            height,
            windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let mut sorted = steps.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let average = steps.iter().sum::<f64>() / steps.len().max(1) as f64;
        log::info!(
            "[UI 改大小测速] {label}: {} 步，平均 {:.2} ms，中位 {:.2} ms，95% {:.2} ms，最长 {:.2} ms",
            steps.len(),
            average,
            sorted[sorted.len() / 2],
            sorted[sorted.len() * 95 / 100],
            sorted[sorted.len() - 1]
        );
    }
}
