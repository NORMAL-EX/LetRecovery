// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 卸载一个软件的全过程，工具箱的“软件列表”和在线下载页共用。
//!
//! - 卸载：运行软件自己的卸载程序，关掉以后找一遍残留，列出来让用户选要不要清掉；
//! - 强制卸载：卸载程序坏了时用。先列出要删的东西，用户勾选确认后再删。
//!
//! 页面每次构建都调用 [`dialog`]；[`steps`] 变了说明装着的软件可能变了，要重读。
use super::{lock, S};
use crate::i18n::format_bytes;
use crate::jobs::JobHandle;
use crate::modal::{ModalAction, ModalButton, ModalPart, ModalSpec, ModalState};
use crate::model::*;
use crate::t;
use fluent::prelude::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
pub(super) struct UninstallState {
    flow: Option<Flow>,
    ui: ModalState,
    steps: u64,
}

/// 正在卸载或修改的软件
struct Flow {
    app: AppRow,
    /// 强制卸载：不运行它自己的卸载程序
    force: bool,
    stage: Stage,
}

enum Stage {
    /// 等软件自己的卸载、修改程序
    Waiting(AppStep, JobHandle),
    /// 正在找残留
    Looking(Slot<Vec<AppTrace>>),
    /// 选择要删的
    Choosing(Vec<AppTrace>, BTreeSet<usize>),
    Removing(JobHandle),
    /// 结果：标题、说明、可不可以改用强制卸载
    Ended(String, String, bool),
}

/// 正在卸载、删除：不能离开这一页
pub(super) fn busy(s: &S) -> bool {
    matches!(
        s.uninstall.flow.as_ref().map(|flow| &flow.stage),
        Some(Stage::Waiting(..) | Stage::Removing(_))
    )
}

/// 到现在为止走完了几步
pub(super) fn steps(s: &S) -> u64 {
    s.uninstall.steps
}

/// 运行软件自己的卸载或修改程序
pub(super) fn run(ui: &mut Ui, s: &mut S, app: AppRow, step: AppStep) {
    match s.be.app_run(&app.id, step) {
        Ok(job) => {
            s.uninstall.ui.reset();
            s.uninstall.flow = Some(Flow {
                app,
                force: false,
                stage: Stage::Waiting(step, JobHandle::spawn(job, ui.proxy())),
            });
        }
        Err(error) => ui.toast(&t!("无法启动卸载程序"), &error, Severity::Error),
    }
    ui.rebuild();
}

/// 不运行它的卸载程序，直接找要删的
pub(super) fn force(ui: &mut Ui, s: &mut S, app: AppRow) {
    let stage = look(ui, s, &app.id);
    let force = true;
    s.uninstall.ui.reset();
    s.uninstall.flow = Some(Flow { app, force, stage });
}

/// 在后台找它的文件和注册表项
fn look(ui: &mut Ui, s: &S, id: &str) -> Stage {
    let slot: Slot<Vec<AppTrace>> = Slot::default();
    let (be, out, proxy, id) = (s.be.clone(), slot.clone(), ui.proxy(), id.to_owned());
    std::thread::spawn(move || {
        let found = be.app_traces(&id);
        *lock(&out) = Some(found);
        proxy.refresh();
    });
    Stage::Looking(slot)
}

/// 后台的事做完了就走到下一步
fn advance(ui: &mut Ui, s: &mut S) {
    let Some(flow) = s.uninstall.flow.as_ref() else {
        return;
    };
    let (force, name) = (flow.force, flow.app.name.clone());
    let next = match &flow.stage {
        Stage::Waiting(step, job) => match (job.view().outcome, step) {
            (None, _) => return,
            (Some(JobOutcome::Success { .. }), AppStep::Uninstall) => {
                let id = flow.app.id.clone();
                Some(look(ui, s, &id))
            }
            (Some(JobOutcome::Failed { title, detail }), _) => {
                let again = *step == AppStep::Uninstall;
                Some(Stage::Ended(title, detail, again))
            }
            // 修改完了、不等了：直接收起来
            _ => None,
        },
        Stage::Looking(slot) => {
            let Some(found) = lock(slot).take() else {
                return;
            };
            Some(if !found.is_empty() {
                let usual = |(at, trace): (usize, &AppTrace)| (!trace.personal).then_some(at);
                let picked = found.iter().enumerate().filter_map(usual).collect();
                Stage::Choosing(found, picked)
            } else if force {
                let detail = t!("未找到此软件的文件和注册表项。");
                Stage::Ended(t!("没有可删除的内容"), detail, false)
            } else {
                Stage::Ended(t!("已卸载 {}", name), t!("未发现残留。"), false)
            })
        }
        Stage::Removing(job) => match job.view().outcome {
            None => return,
            Some(
                JobOutcome::Success { title, detail, .. } | JobOutcome::Failed { title, detail },
            ) => Some(Stage::Ended(title, detail, false)),
            Some(JobOutcome::Cancelled { .. }) => None,
        },
        Stage::Choosing(..) | Stage::Ended(..) => return,
    };
    s.uninstall.steps += 1;
    s.uninstall.ui.reset();
    let flow = &mut s.uninstall.flow;
    *flow = next.and_then(|stage| {
        flow.take().map(|flow| Flow {
            app: flow.app,
            force: flow.force,
            stage,
        })
    });
    ui.rebuild();
}

pub(super) fn dialog(ui: &mut Ui, s: &mut S) {
    advance(ui, s);
    let state = &mut s.uninstall;
    let Some(flow) = state.flow.as_mut() else {
        crate::modal::show(ui, &mut state.ui, None);
        return;
    };
    let name = flow.app.name.clone();
    let removing = if flow.force {
        t!("强制卸载 {}", name)
    } else {
        t!("清理 {} 的残留", name)
    };
    let spec = match &flow.stage {
        Stage::Waiting(step, job) => {
            let view = job.view();
            ModalSpec {
                title: match step {
                    AppStep::Uninstall => t!("正在卸载 {}", name),
                    AppStep::Modify => t!("正在修改 {}", name),
                },
                parts: vec![ModalPart::Progress(view.percent, view.text)],
                buttons: vec![ModalButton::normal(&t!("不再等待"))
                    .enabled(view.cancellable && !view.cancelling)
                    .keep_open()],
            }
        }
        Stage::Looking(_) => ModalSpec {
            title: removing,
            parts: vec![ModalPart::Progress(None, t!("正在查找文件和注册表项"))],
            buttons: vec![ModalButton::normal(&t!("取消"))],
        },
        Stage::Choosing(_, picked) => ModalSpec {
            title: removing,
            parts: vec![ModalPart::Text(if flow.force {
                t!("仅在软件自带的卸载程序无法使用时使用。将删除以下选中的内容，文件会移到回收站，注册表项会先备份。")
            } else {
                t!("软件已卸载，但留下了以下内容。选中的文件会移到回收站，注册表项会先备份。")
            })],
            buttons: vec![
                ModalButton::primary(
                    &if flow.force {
                        t!("强制卸载")
                    } else {
                        t!("清理")
                    },
                    !picked.is_empty(),
                )
                .keep_open(),
                ModalButton::normal(&if flow.force {
                    t!("取消")
                } else {
                    t!("保留")
                }),
            ],
        },
        Stage::Removing(job) => {
            let view = job.view();
            ModalSpec {
                title: removing,
                parts: vec![ModalPart::Progress(view.percent, view.text)],
                buttons: vec![ModalButton::normal(&t!("取消")).enabled(false).keep_open()],
            }
        }
        Stage::Ended(title, detail, again) => {
            let mut buttons = Vec::new();
            if *again {
                buttons.push(ModalButton::normal(&t!("强制卸载")).keep_open());
            }
            buttons.push(ModalButton::normal(&t!("关闭")));
            ModalSpec {
                title: title.clone(),
                parts: vec![ModalPart::Text(detail.clone())],
                buttons,
            }
        }
    };
    let action = crate::modal::show_with(ui, &mut state.ui, Some(&spec), |ui| {
        if let Stage::Choosing(found, picked) = &mut flow.stage {
            trace_list(ui, found, picked);
        }
    });
    if let Some(action) = action {
        answer(ui, s, action);
    }
}

/// 要删的东西：勾选框里是种类和大小，下面一行小字是位置
fn trace_list(ui: &mut Ui, found: &[AppTrace], picked: &mut BTreeSet<usize>) {
    for (at, trace) in found.iter().enumerate() {
        ui.keyed(at, |ui| {
            ui.column_gap(0.0, |ui| {
                let mut label = trace.kind.clone();
                if trace.bytes > 0 {
                    label = format!("{label}  {}", format_bytes(trace.bytes));
                }
                if trace.personal {
                    label = format!("{label}  {}", t!("（可能包含个人设置）"));
                }
                let mut on = picked.contains(&at);
                if ui.checkbox(&mut on, &label).changed() {
                    if on {
                        picked.insert(at);
                    } else {
                        picked.remove(&at);
                    }
                }
                ui.caption(&trace.path).fill().margin([28.0, 0.0, 0.0, 0.0]);
            });
        });
    }
}

fn answer(ui: &mut Ui, s: &mut S, action: ModalAction) {
    let Some(flow) = s.uninstall.flow.as_mut() else {
        return;
    };
    let main = action == ModalAction::Button(0);
    match &flow.stage {
        Stage::Waiting(_, job) => job.cancel(),
        Stage::Choosing(_, picked) if main => {
            let picked: Vec<usize> = picked.iter().copied().collect();
            match s.be.app_remove(&flow.app.id, &picked) {
                Ok(job) => flow.stage = Stage::Removing(JobHandle::spawn(job, ui.proxy())),
                Err(error) => ui.toast(&t!("无法开始清理"), &error, Severity::Error),
            }
        }
        Stage::Removing(_) => {}
        Stage::Ended(_, _, true) if main => {
            let app = flow.app.clone();
            force(ui, s, app);
        }
        _ => s.uninstall.flow = None,
    }
    ui.rebuild();
}
