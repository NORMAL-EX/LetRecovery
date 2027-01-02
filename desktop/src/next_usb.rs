// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面的“制作启动 U 盘”：列出 U 盘，准备好 PE 镜像，再交给 `core::usb_media`。
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use next_ui::{JobEvent, JobOutcome, UsbDisk};

use crate::core::usb_media::{self, Step};
use crate::next_backend::{done, ensure_pe_cached, failed, spawn_job};

pub(crate) fn disks() -> Result<Vec<UsbDisk>, String> {
    let disks = usb_media::list().map_err(|error| {
        log::warn!("[USB] 读取 U 盘失败: {error:#}");
        crate::tr!("读取磁盘信息失败，请重新插入 U 盘后重试。")
    })?;
    Ok(disks
        .into_iter()
        .map(|disk| UsbDisk {
            number: disk.number,
            name: if disk.model.is_empty() {
                crate::tr!("U 盘")
            } else {
                disk.model
            },
            bytes: disk.size,
            letters: disk
                .letters
                .iter()
                .map(|letter| format!("{letter}:"))
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect())
}

pub(crate) fn job(
    disk: UsbDisk,
    pe: crate::download::config::OnlinePE,
    threads: u8,
    guard: impl Send + 'static,
) -> Box<dyn next_ui::Job> {
    spawn_job(true, move |tx, cancel| {
        let _guard = guard;
        let title = || crate::tr!("U 盘制作失败");
        // 没有下载过 PE 镜像时先下载
        if let Err(outcome) = ensure_pe_cached(&pe, threads, &tx, &cancel) {
            return done(&tx, outcome);
        }
        let Some(image) = pe_image(&pe) else {
            return done(&tx, failed(title(), crate::tr!("未找到 PE 镜像。")));
        };
        // 重新读一次：编号没变，但可能换了一个 U 盘
        let expected = usb_media::list().ok().and_then(|disks| {
            disks
                .into_iter()
                .find(|found| found.number == disk.number && found.size == disk.bytes)
        });
        let Some(expected) = expected else {
            return done(
                &tx,
                failed(title(), crate::tr!("U 盘已拔出，请重新插入后重试。")),
            );
        };
        log::info!(
            "[USB] 制作启动 U 盘: 磁盘 {} {} {} 字节",
            expected.number,
            expected.model,
            expected.size
        );
        let mut progress = |step: Step, percent: u8| {
            let text = match step {
                Step::Preparing => crate::tr!("正在清空 U 盘"),
                Step::CopyingImage => crate::tr!("正在复制 PE 镜像"),
                Step::CopyingProgram => crate::tr!("正在复制 LetRecovery"),
                Step::WritingBoot => crate::tr!("正在写入启动文件"),
            };
            let _ = tx.send(JobEvent::Progress {
                percent: Some(percent),
                text,
            });
        };
        let cancelled = || cancel.load(Ordering::SeqCst);
        let result = usb_media::create(
            &expected,
            &image,
            &crate::utils::path::get_exe_dir(),
            &mut progress,
            &cancelled,
        );
        let outcome = match result {
            Ok(letter) => {
                log::info!("[USB] 启动 U 盘已完成: {letter}:");
                JobOutcome::Success {
                    title: crate::tr!("启动 U 盘制作完成"),
                    detail: crate::tr!("开机时按 F12、F11 或 Esc 选择从 U 盘启动。"),
                    report: None,
                    restart: false,
                }
            }
            Err(_) if cancelled() => JobOutcome::Cancelled {
                detail: crate::tr!("U 盘已清空，但无法用于启动。"),
            },
            Err(error) => {
                log::warn!("[USB] 制作失败: {error:#}");
                failed(title(), format!("{error:#}"))
            }
        };
        done(&tx, outcome);
    })
}

fn pe_image(pe: &crate::download::config::OnlinePE) -> Option<PathBuf> {
    use lr_core::cached_artifact::CachedArtifactStatus;
    match crate::core::pe::PeManager::check_cached_pe(
        &pe.filename,
        pe.sha256.as_deref(),
        pe.md5.as_deref(),
    ) {
        Ok(CachedArtifactStatus::Ready { path, .. }) => Some(path),
        _ => None,
    }
}
