// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 演示：界面走完整个流程，但什么都不写。只在 `ui-demo` 功能下使用。
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use lr_core::drive_choice::{DriveFacts, StorageAttachment, StorageMedia, GIB};

use crate::engine::{Report, SetupError};

pub fn drives() -> Vec<DriveFacts> {
    let drive = |letter: char, media, total: u64, free: u64| DriveFacts {
        letter,
        file_system: "NTFS".into(),
        total: total * GIB,
        free: free * GIB,
        media,
        attachment: StorageAttachment::Internal,
        system: letter == 'C',
    };
    vec![
        drive('C', StorageMedia::SolidState, 200, 88),
        drive('D', StorageMedia::SolidState, 400, 320),
        drive('E', StorageMedia::Rotational, 1863, 1204),
    ]
}

pub fn run(cancel: &AtomicBool, report: Report) -> Result<String, SetupError> {
    const FILES: [&str; 5] = [
        "LetRecovery.exe",
        "lang/en-US.json",
        "bin/aria2c.exe",
        "bin/pe/LetRecovery_PE.wim",
        "bin/release-manifest.json",
    ];
    const STEPS: u64 = 60;
    for step in 0..=STEPS {
        if cancel.load(Ordering::Relaxed) {
            return Err(SetupError::Cancelled);
        }
        let file = FILES[(step as usize * FILES.len() / (STEPS as usize + 1)).min(4)];
        report(step, STEPS, file);
        std::thread::sleep(Duration::from_millis(60));
    }
    std::thread::sleep(Duration::from_millis(600));
    Ok(String::new())
}
