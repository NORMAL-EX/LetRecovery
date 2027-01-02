// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 日志写到 `Windows\Temp\LetRecovery-Setup-<进程号>.log`，安装出问题时用来排查。
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

struct FileLog(Mutex<Option<File>>);

impl log::Log for FileLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        if let Ok(mut file) = self.0.lock() {
            if let Some(file) = file.as_mut() {
                let _ = writeln!(file, "{} {}", record.level(), record.args());
            }
        }
    }

    fn flush(&self) {}
}

/// 开始记日志；文件建不起来时不记，不影响安装
pub fn start() {
    let folder = std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("Temp"))
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    // 只建新文件，不覆盖、不跟随别人放在那里的同名文件
    let file =
        File::create_new(folder.join(format!("LetRecovery-Setup-{}.log", std::process::id()))).ok();
    if log::set_boxed_logger(Box::new(FileLog(Mutex::new(file)))).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}
