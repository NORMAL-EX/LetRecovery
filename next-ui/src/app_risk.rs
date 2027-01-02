// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 程序文件被改动过时的提醒：说清楚是哪些文件，建议重新下载，但仍然让用户自己决定要不要继续。
use super::S;
use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec, ModalState};
use crate::t;
use fluent::prelude::*;

const WEBSITE: &str = "https://letrecovery.net";
/// 最多列出这么多个文件
const LISTED: usize = 6;

#[derive(Default)]
pub(super) struct RiskState {
    /// 检查完而且没有问题，或者用户已经选了继续
    settled: bool,
    ui: ModalState,
}

/// 需要时显示提醒；正在显示时返回 true（别的对话框先等着）
pub(super) fn dialog(ui: &mut Ui, s: &mut S) -> bool {
    if s.risk.settled {
        return false;
    }
    let Some(problems) = s.be.file_problems() else {
        // 还在检查
        ui.refresh_after(0.5);
        return false;
    };
    if problems.is_empty() {
        s.risk.settled = true;
        return false;
    }
    let mut list = problems[..problems.len().min(LISTED)].join("\n");
    if problems.len() > LISTED {
        list.push('\n');
        list.push_str(&t!("另有 {} 个文件", problems.len() - LISTED));
    }
    let spec = ModalSpec {
        title: t!("可能存在安全风险"),
        parts: vec![
            ModalPart::Text(t!(
                "以下文件与官方版本不一致，可能已被恶意软件修改。不建议继续使用，请从官方网站重新下载。"
            )),
            ModalPart::Text(list),
        ],
        buttons: vec![
            ModalButton::primary(&t!("退出"), true),
            ModalButton::normal(&t!("打开官方网站")).keep_open(),
            ModalButton::normal(&t!("仍然使用")),
        ],
    };
    match modal::show(ui, &mut s.risk.ui, Some(&spec)) {
        Some(ModalAction::Button(0)) => super::debug::exit(ui, s),
        Some(ModalAction::Button(1)) => s.be.open_url(WEBSITE),
        Some(_) => {
            s.risk.settled = true;
            // 收起对话框
            modal::show(ui, &mut s.risk.ui, None);
            ui.rebuild();
        }
        None => {}
    }
    !s.risk.settled
}
