// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新系统第一次登录时右下角的小弹窗：恢复个人文件、下载和安装软件。
//!
//! 工作在 `lr_core`（`desktop_stage`、`first_logon`），画法在 `next_ui::toast`，这里只把两边接起来。
//! 正常端和 PE 端的程序都会被复制成新系统里的辅助程序，所以两边各有一份相同的文件。
use std::time::Duration;

use lr_core::desktop_stage::{self, Mark, Status};
use lr_core::first_logon::PersonalRestoreMonitor;
use next_ui::toast::{self, ToastRow, ToastView};

fn view(status: Status) -> ToastView {
    ToastView {
        caption: status.caption,
        title: status.title,
        count: status.count,
        progress: status.progress,
        mark: mark(status.mark),
        rows: status
            .rows
            .into_iter()
            .map(|row| ToastRow {
                name: row.name,
                detail: row.detail,
                progress: row.progress,
                mark: mark(row.mark),
            })
            .collect(),
        heading: status.heading,
    }
}

fn mark(mark: Mark) -> toast::Mark {
    match mark {
        Mark::Waiting => toast::Mark::Waiting,
        Mark::Busy => toast::Mark::Busy,
        Mark::Done => toast::Mark::Done,
        Mark::Failed => toast::Mark::Failed,
    }
}

/// 进入桌面后的收尾；全部做完才返回
pub fn desktop_stage() {
    let Some(stage) = desktop_stage::start() else {
        return;
    };
    // 桌面出现以后才有内容；没有软件要装时一直没有，不显示弹窗
    while !stage.has_status() && !stage.is_finished() {
        std::thread::sleep(Duration::from_millis(200));
    }
    if stage.has_status() {
        toast::show(next_ui::splash::system_prefers_dark(), false, || {
            stage.status().map(view)
        });
    }
    stage.wait();
}

/// 桌面启动之前恢复个人文件：这时本程序暂时代替桌面，等文件恢复完、真正的桌面启动以后才返回
pub fn personal_restore(session_id: &str) -> anyhow::Result<()> {
    let mut monitor = PersonalRestoreMonitor::open(session_id)?;
    let language = desktop_stage::staged_language();
    let shown = toast::show(next_ui::splash::system_prefers_dark(), true, || {
        monitor
            .poll()
            .map(|progress| view(desktop_stage::restore_status(&language, progress)))
    });
    if !shown {
        // 弹窗建不起来也不能提前退出：它一退出就等于注销
        while monitor.poll().is_some() {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    Ok(())
}

/// 预览弹窗的样子（测试构建）：下载、安装、完成、失败各走一遍，不做任何事
#[cfg(feature = "non-elevated-tests")]
pub fn preview() {
    let started = std::time::Instant::now();
    toast::show(next_ui::splash::system_prefers_dark(), false, move || {
        let at = started.elapsed().as_secs_f32();
        let step = |caption: &str, title: &str, count: &str, progress, mark| {
            Some(ToastView {
                caption: caption.to_owned(),
                title: title.to_owned(),
                count: count.to_owned(),
                progress,
                mark,
                ..ToastView::default()
            })
        };
        match at {
            _ if at < 3.0 => step(
                &format!("下载中 · {}%", (at / 3.0 * 100.0) as u32),
                "微信",
                "1/2",
                Some(at / 3.0),
                toast::Mark::Busy,
            ),
            _ if at < 6.0 => step("安装中", "微信", "1/2", None, toast::Mark::Busy),
            _ if at < 7.5 => step("已安装", "微信", "1/2", Some(1.0), toast::Mark::Done),
            _ if at < 10.0 => step("安装中", "7-Zip", "2/2", None, toast::Mark::Busy),
            _ if at < 12.5 => step("安装失败", "7-Zip", "2/2", None, toast::Mark::Failed),
            _ if at < 15.0 => step(
                "全部完成",
                "软件已全部安装完成",
                "",
                None,
                toast::Mark::Done,
            ),
            _ => None,
        }
    });
}
