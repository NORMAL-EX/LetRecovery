//! Immediate PE file logging, writer health and startup evidence.
static ACTIVE_LOG_PATH: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// The packaged executable can run from a read-only ISO. Try writable WinPE locations in a stable
/// order and remember the exact file selected so the final handoff never guesses a different path.
fn log_file_candidates() -> Vec<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(executable) = std::env::current_exe() {
        if let Some(directory) = executable.parent() {
            candidates.push(directory.join(lr_core::install_log_handoff::PE_LOG_FILE));
        }
    }
    candidates.push(std::path::PathBuf::from(format!(
        "X:\\{}",
        lr_core::install_log_handoff::PE_LOG_FILE
    )));
    candidates.push(std::env::temp_dir().join(lr_core::install_log_handoff::PE_LOG_FILE));
    if let Ok(directory) = std::env::current_dir() {
        candidates.push(directory.join(lr_core::install_log_handoff::PE_LOG_FILE));
    }
    candidates.dedup_by(|left, right| {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    });
    candidates
}

pub(super) fn active_log_path() -> Option<&'static std::path::PathBuf> {
    ACTIVE_LOG_PATH.get()
}

pub(super) fn runtime_log_directory() -> Option<std::path::PathBuf> {
    active_log_path()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .or_else(pe_program_directory)
}

/// Keep the immediate flush per line. Persist at publication boundaries only.
/// Report gaps through the underlying writer, never through log! under the lock.
struct ImmediateWriter<W> {
    inner: W,
    failed: u64,
}

impl<W: std::io::Write> ImmediateWriter<W> {
    fn write_record(&mut self, line: &str) {
        let result = self.write_and_flush(line);
        self.failed = if result.is_ok() {
            0
        } else {
            self.failed.saturating_add(1)
        };
    }

    fn write_and_flush(&mut self, line: &str) -> std::io::Result<()> {
        if self.failed > 0 {
            writeln!(
                self.inner,
                "\r\nevent=diagnostics.incomplete endpoint=pe write_errors={}\r",
                self.failed
            )?;
        }
        writeln!(self.inner, "{line}\r")?;
        self.inner.flush()
    }

    fn persist(&mut self, sync: impl FnOnce(&W) -> std::io::Result<()>) {
        if self.inner.flush().and_then(|()| sync(&self.inner)).is_err() {
            self.write_record("event=diagnostics.incomplete endpoint=pe reason=sync_failed");
        } else if self.failed > 0 {
            self.write_record("event=diagnostics.resumed endpoint=pe");
        }
    }
}

struct FileLogger {
    file: std::sync::Mutex<ImmediateWriter<std::fs::File>>,
    level: log::LevelFilter,
}

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let ts = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ");
        let line = format!(
            "[{ts}] {} {} {}",
            record.level(),
            record.target(),
            record.args()
        );
        if let Ok(mut writer) = self.file.lock() {
            writer.write_record(&line);
        }
    }

    fn flush(&self) {
        if let Ok(mut writer) = self.file.lock() {
            writer.persist(std::fs::File::sync_all);
        }
    }
}

/// 初始化日志：自实现的文件日志器（每条 flush）。文件打不开时静默跳过，不影响启动。
fn init_file_logger() {
    let mut selected = None;
    for path in log_file_candidates() {
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            Ok(file) => {
                selected = Some((path, file));
                break;
            }
            Err(_) => continue,
        }
    }
    let Some((path, file)) = selected else {
        return;
    };
    let logger = Box::new(FileLogger {
        file: std::sync::Mutex::new(ImmediateWriter {
            inner: file,
            failed: 0,
        }),
        level: log::LevelFilter::Info,
    });
    if log::set_boxed_logger(logger).is_ok() {
        let _ = ACTIVE_LOG_PATH.set(path);
        log::set_max_level(log::LevelFilter::Info);
    }
}

fn pe_program_directory() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
}

/// 安装 panic 钩子，把线程 panic 的位置与信息写入日志（再调用默认钩子）。
fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unavailable".to_string());
        log::error!("event=workflow.failed phase=worker code=panic location={location}");
        default_hook(info);
    }));
}

fn diagnostic_option(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "true",
        Some(false) => "false",
        None => "unavailable",
    }
}

pub(super) fn start() {
    init_file_logger();
    install_panic_hook();
    log::info!(
        "event=runtime.start endpoint=pe schema_version=1 version={} arch={} ci_automation={}",
        env!("BUILD_VERSION"),
        std::env::consts::ARCH,
        cfg!(feature = "ci-automation")
    );
    let firmware = lr_core::boot_pca::inspect_firmware_pca();
    log::info!("event=device.snapshot endpoint=pe source=firmware secure_boot={} trusts_pca2011={} trusts_pca2023={} revokes_pca2011={} probe_error={}",
        diagnostic_option(firmware.secure_boot_enabled),diagnostic_option(firmware.trusts_pca2011),
        diagnostic_option(firmware.trusts_pca2023),diagnostic_option(firmware.revokes_pca2011),firmware.error.is_some());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconfirmed_persistence_is_visible_before_publication() {
        let mut writer = ImmediateWriter {
            inner: Vec::<u8>::new(),
            failed: 0,
        };
        writer.write_record("event=install.failed phase=apply code=image");
        writer.persist(|_| Err(std::io::Error::other("unavailable")));
        let text = String::from_utf8(writer.inner).unwrap();
        assert!(text.starts_with("event=install.failed"));
        assert!(text.ends_with("event=diagnostics.incomplete endpoint=pe reason=sync_failed\r\n"));
        assert!(lr_core::feedback::failure_summary(&text)
            .unwrap()
            .contains("code=image"));
    }
}
