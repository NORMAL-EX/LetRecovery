use super::*;

impl NativeWindow {
    pub(super) fn log_install_diagnostic_environment(&self, intent: &StartInstallIntent) {
        use crate::diagnostics::{partition_fields, value};
        let volume = self
            .image_volumes
            .iter()
            .find(|volume| volume.index == intent.volume_index);
        let source = if intent.options.is_xp_i386 {
            "xp_i386"
        } else if intent.is_gho {
            "ghost"
        } else {
            "wim"
        };
        let mode = match intent.mode {
            InstallMode::Direct => "direct",
            InstallMode::ViaPe => "via_pe",
        };
        // Use only existing metadata; image size is an indexed volume estimate,
        // never the size of the container or a reason to re-open a network path.
        log::info!("event=install.snapshot endpoint=desktop mode={mode} source={source} index={} image_volume_bytes={} major={} minor={} build={} architecture={} pe_index={}",
            intent.volume_index, value(volume.map(|v| v.size_bytes)),
            value(volume.and_then(|v| v.major_version)), value(volume.and_then(|v| v.minor_version)),
            value(volume.and_then(|v| v.build)), image_architecture_label(volume.and_then(|v| v.architecture)),
            value(intent.pe_index));
        if let Some(p) = self.partitions.iter().find(|p| {
            p.disk_number == Some(intent.target_disk_number)
                && p.partition_number == Some(intent.target_partition_number)
        }) {
            log::info!(
                "event=install.snapshot endpoint=desktop role=target {}",
                partition_fields(p)
            );
        } else {
            log::info!("event=install.snapshot endpoint=desktop role=target disk={} partition={} state=unavailable", intent.target_disk_number, intent.target_partition_number);
        }
    }

    pub(super) unsafe fn save_hardware_report(&self, hwnd: HWND) {
        let Some(page) = &self.hardware_page else {
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt"])
            .set_file_name("LetRecovery-hardware-info.txt")
            .save_file()
        else {
            return;
        };
        let path = if path.extension().is_none() {
            path.with_extension("txt")
        } else {
            path
        };
        let report = format!("\u{feff}{}", page.report_text());
        match std::fs::write(&path, report) {
            Ok(()) => self.show_information(
                hwnd,
                crate::tr!("硬件信息已保存"),
                crate::tr!("硬件信息已保存到：{}", path.display()),
            ),
            Err(error) => self.show_information(
                hwnd,
                crate::tr!("保存硬件信息失败"),
                crate::tr!("无法写入文件：{}", error),
            ),
        }
    }

    pub(super) unsafe fn open_log_directory(&self, hwnd: HWND) {
        let path = crate::utils::logger::LogManager::get_log_dir();
        if !path.exists() {
            self.show_information(
                hwnd,
                crate::tr!("日志目录不可用"),
                crate::tr!("当前尚未生成日志目录。"),
            );
            return;
        }
        let target = wide(&path);
        let result = ShellExecuteW(
            hwnd,
            w!("open"),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        if result.0 as isize <= 32 {
            log::warn!("打开日志目录失败: {}", path.display());
        }
    }

    pub(super) unsafe fn show_terminal_error_log_prompt(&mut self, hwnd: HWND, reason: String) {
        self.feedback_prompt = None;
        let updates =
            crate::core::feedback_client::start(self.app_config.automatic_feedback_enabled());
        let prompt = PromptState {
            reason,
            path: None,
            ticket: None,
            unavailable: updates.is_err(),
        };
        let mut shell = match DialogShell::create(
            hwnd,
            DialogSpec {
                window_title: crate::tr!("操作出错"),
                title: crate::tr!("LetRecovery 遇到错误"),
                description: prompt.description(),
                width: 640,
                height: 280,
                buttons: DialogButtons {
                    primary: crate::tr!("打开文件"),
                    secondary: None,
                    cancel: Some(crate::tr!("关闭")),
                },
            },
        ) {
            Ok(dialog) => dialog,
            Err(_) => {
                log::warn!("event=diagnostics.prompt_failed");
                self.show_information(hwnd, crate::tr!("操作出错"), prompt.description());
                return;
            }
        };
        shell.fit_content_height(0);
        shell.set_primary_enabled(false);
        shell.show_modeless();
        self.feedback_prompt = Some(FeedbackPrompt {
            shell,
            prompt,
            updates: updates.ok(),
        });
        let _ = SetTimer(hwnd, TOOL_DIALOG_TIMER_ID, 100, None);
    }

    pub(super) unsafe fn poll_feedback_prompt(&mut self) {
        let Some(active) = self.feedback_prompt.as_mut() else {
            return;
        };
        // Check dismissal before pending updates. Dropping this receiver also
        // makes old replies unreachable after the next operation or WM_DESTROY.
        if let Some(command) = active.shell.take_result() {
            if command == DialogResult::Primary {
                if let Some(path) = active.prompt.path.take() {
                    if lr_core::windows_diagnostics::reveal_file_in_explorer(path).is_err() {
                        log::warn!("event=diagnostics.reveal_failed");
                    }
                }
            }
            self.feedback_prompt = None;
            return;
        }
        let Some(updates) = active.updates.as_ref() else {
            return;
        };
        let mut changed = false;
        loop {
            match updates.try_recv() {
                Ok(update) => {
                    active.prompt.apply(update);
                    changed = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    active.updates = None;
                    if active.prompt.path.is_none() {
                        active.prompt.unavailable = true;
                        changed = true;
                    }
                    break;
                }
            }
        }
        if changed {
            active.shell.relocalize(
                &crate::tr!("操作出错"),
                &crate::tr!("LetRecovery 遇到错误"),
                &active.prompt.description(),
                &crate::tr!("打开文件"),
            );
            active.shell.fit_content_height(0);
            active
                .shell
                .set_primary_enabled(active.prompt.path.is_some());
        }
    }
}

use crate::core::feedback_client::FeedbackUpdate;

pub(super) struct FeedbackPrompt {
    shell: DialogShell,
    prompt: PromptState,
    updates: Option<Receiver<FeedbackUpdate>>,
}

struct PromptState {
    reason: String,
    path: Option<PathBuf>,
    ticket: Option<String>,
    unavailable: bool,
}

impl PromptState {
    fn apply(&mut self, update: FeedbackUpdate) {
        match update {
            FeedbackUpdate::Unavailable => self.unavailable = true,
            FeedbackUpdate::Ready { path, summary } => {
                self.path = Some(path);
                // Prefer the localized terminal message to a raw backend chain.
                if self.reason.trim().is_empty() {
                    self.reason = summary.unwrap_or_default();
                }
            }
            FeedbackUpdate::Sent(ticket) => self.ticket = Some(ticket),
        }
    }

    fn description(&self) -> String {
        let mut text = crate::tr!("出错原因：{}", self.reason);
        if let Some(path) = &self.path {
            text.push_str("\r\n\r\n");
            text.push_str(&crate::tr!("操作已停止。请将下面的日志文件提供给开发者，以便定位并解决问题。\r\n\r\n日志文件：{}",path.display()));
        } else if self.unavailable {
            text.push_str("\r\n\r\n");
            text.push_str(&crate::tr!(
                "操作已停止，但日志文件未能完成落盘。请保留当前界面并将此情况告知开发者。"
            ));
        }
        if let Some(ticket) = &self.ticket {
            text.push_str(&crate::tr!(
                "\r\n\r\n错误报告已自动发送（编号 {}）。在交流群反馈时提供这个编号即可。",
                ticket
            ));
        }
        text
    }
}
