// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 程序意外退出：出错时怎么记见 `lr_core::crash`，这里决定写到哪里、怎么告诉用户，以及下次打开时把没发送过的记录
//! 当作错误报告发出去。
//!
//! 发送的只有出错原因、代码位置和软件、系统的版本（和操作失败时的错误报告一样经过 `lr_core::feedback` 整理），
//! 转储文件不发送；关掉了“匿名统计与错误报告”就不发。
use std::path::Path;
use std::time::Duration;

use lr_core::crash;

use super::app_config::AppConfig;
use crate::utils::logger::LogManager;

/// 用这个参数启动时只显示意外退出的提示，后面可以跟着记录文件
pub const NOTICE: &str = "--internal-crash-notice";
/// 一次最多补发几份
const MOST: usize = 3;
/// 打开软件以后过多久再发：先让出网络和处理器
const LATER: Duration = Duration::from_secs(20);

/// 开始记录。关掉了日志时不写文件，只告诉用户
pub fn install(config: &AppConfig) {
    crash::install(crash::Options {
        folder: config.log_enabled.then(LogManager::get_log_dir),
        environment: environment(),
        notice: Some(NOTICE),
        explain: Some(explain),
    });
    #[cfg(feature = "non-elevated-tests")]
    rehearse();
}

fn environment() -> String {
    const KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let text = |name: &str| {
        lr_core::registry::OfflineRegistry::query_string_optional(KEY, name)
            .ok()
            .flatten()
            .unwrap_or_default()
    };
    format!(
        "version={} | channel={} | windows={} {}",
        env!("BUILD_VERSION"),
        if crate::build_info::DEV {
            "dev-build"
        } else {
            "production"
        },
        text("ProductName"),
        text("CurrentBuildNumber"),
    )
}

/// 另开的这一份：只显示提示，可以重新打开软件
pub fn notice(record: Option<&str>) {
    crate::ui_support::install_support::enable_process_dpi_awareness();
    crate::utils::i18n::init(&AppConfig::load().language);
    // 别人也能带着参数启动它：只认日志文件夹里的记录
    let folder = LogManager::get_log_dir();
    let record = record
        .map(Path::new)
        .filter(|path| path.parent() == Some(folder.as_path()) && path.is_file())
        .map(Path::to_path_buf);
    let shown = record.as_ref().map(|path| path.display().to_string());
    let reopen = next_ui::standalone::crash("LetRecovery", &shown.unwrap_or_default(), move || {
        if let Some(record) = record.clone() {
            if let Err(error) = lr_core::windows_diagnostics::reveal_file_in_explorer(record) {
                log::warn!("[CRASH] 无法打开文件夹: {error}");
            }
        }
    });
    if reopen == Some(true) {
        if let Ok(program) = std::env::current_exe() {
            let _ = std::process::Command::new(program).spawn();
        }
    }
}

/// 提示窗口开不起来时，出错的程序自己用系统消息框说
fn explain(record: Option<&Path>) -> (String, String) {
    let mut text = crate::tr!("LetRecovery 遇到问题，需要关闭。");
    if let Some(record) = record {
        text.push_str("\n\n");
        text.push_str(&crate::tr!(
            "原因已记录在以下文件中，反馈问题时请附上它：\n{}",
            record.display()
        ));
    }
    (crate::tr!("LetRecovery 意外退出"), text)
}

/// 上次意外退出、还没有报告过的，在后台发送
pub fn send_previous(config: &AppConfig) {
    if cfg!(feature = "non-elevated-tests") || !config.automatic_feedback_enabled() {
        return;
    }
    let records = crash::unsent(&LogManager::get_log_dir());
    if records.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(LATER);
        for record in records.into_iter().take(MOST) {
            let Ok(text) = std::fs::read(&record) else {
                continue;
            };
            match super::feedback_client::upload_log(&String::from_utf8_lossy(&text), "normal") {
                Ok(ticket) => {
                    log::info!("[CRASH] 上次意外退出的原因已发送: {ticket}");
                    crash::mark_sent(&record);
                }
                // 多半是没有网络，下次打开再试
                Err(error) => log::warn!("[CRASH] 意外退出的原因没有发送成功: {error:#}"),
            }
        }
    });
}

/// 测试版用来看效果：`LETRECOVERY_CRASH=main|thread|access|stack`，打开几秒以后真的出错
#[cfg(feature = "non-elevated-tests")]
fn rehearse() {
    let Ok(kind) = std::env::var("LETRECOVERY_CRASH") else {
        return;
    };
    #[inline(never)]
    fn deeper(n: u64) -> u64 {
        let block = std::hint::black_box([n; 64]);
        if std::hint::black_box(n) == u64::MAX {
            return 0;
        }
        block[(n % 64) as usize] + deeper(n + 1)
    }
    if kind == "main" {
        panic!("演练：主线程出错");
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(6));
        match kind.as_str() {
            "thread" => panic!("演练：后台线程出错"),
            "access" => unsafe {
                std::ptr::write_volatile(std::hint::black_box(0x10 as *mut u32), 1)
            },
            "stack" => {
                std::hint::black_box(deeper(0));
            }
            _ => {}
        }
    });
}
