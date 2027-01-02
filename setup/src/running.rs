// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 要装的位置上 LetRecovery 正开着时怎么办：没有任务就可以关掉它接着装，有任务要等它做完。
//! 怎么看出来、怎么关在 `lr_core::running`。
use std::path::Path;
use std::time::Duration;

use lr_core::running::{self, Activity};
use next_ui::setup_view::InUse;

use crate::engine::{self, SetupError, PROGRAM};

/// 开着的 LetRecovery 在做什么；没开着返回 None
pub fn look(root: &Path) -> Option<InUse> {
    if !running::is_running(&root.join(PROGRAM)) {
        return None;
    }
    Some(match running::activity() {
        Activity::Idle => InUse::Idle,
        Activity::Busy => InUse::Busy,
        Activity::Unknown => InUse::Unknown,
    })
}

/// 关掉它。返回程序文件是不是可以替换了
pub fn close(root: &Path) -> bool {
    let closed = running::close(&root.join(PROGRAM));
    // 它下载用的辅助程序；软件被结束时这个可能还留着
    running::close(&root.join("bin").join("aria2c.exe"));
    log::info!("[SETUP] 关闭正在运行的 LetRecovery: {closed}");
    // 进程退出以后，文件要过一会儿才放开
    for _ in 0..30 {
        if !engine::in_use(root) {
            return closed;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// 静默安装、静默卸载：没有人可以问。确定没有任务就关掉它，有任务、或者看不出来就不动
pub fn make_way(root: &Path) -> Result<(), SetupError> {
    match look(root) {
        None => Ok(()),
        Some(InUse::Idle) if close(root) => Ok(()),
        Some(what) => {
            log::warn!("[SETUP] LetRecovery 正在运行，没有关闭它: {what:?}");
            Err(SetupError::InUse)
        }
    }
}
