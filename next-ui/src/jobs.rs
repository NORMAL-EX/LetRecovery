// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 后台任务：在线程里轮询 [`Job`] 的事件，界面按快照显示进度、结果和报告。
use crate::controls_ext::{feedback_button, fit_col, FitRows};
use crate::model::{Job, JobEvent, JobOutcome, Report};
use crate::t;
use crate::widgets::{ActionInfoBar, Tone};
use fluent::prelude::*;
use std::sync::{Arc, Mutex, MutexGuard};

/// 任务当前的样子（界面每次构建取一份快照）
#[derive(Clone, Debug, Default)]
pub struct JobView {
    pub percent: Option<u8>,
    pub text: String,
    pub cancellable: bool,
    pub cancelling: bool,
    pub outcome: Option<JobOutcome>,
    /// 步骤条（安装、备份）：各步骤名称与当前步骤
    pub steps: Option<(Vec<String>, usize)>,
    /// 做完会自己重启
    pub restarting: bool,
}

pub struct JobHandle {
    job: Arc<dyn Job>,
    view: Arc<Mutex<JobView>>,
    /// 结果里“复制”按钮上次复制的时刻（按钮显示“已复制”）
    copied: Arc<Mutex<Option<f64>>>,
    /// 结果信息栏开始关闭的时刻：步骤条跟着一起淡出
    dismissing: Arc<Mutex<Option<f64>>>,
    /// 点了“立即重启”的时刻
    restart_at: Arc<Mutex<Option<f64>>>,
}

/// 点了“立即重启”以后，这么久还没重启就把按钮放回来（秒）
const RESTART_WAIT: f64 = 30.0;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl JobHandle {
    /// 开始轮询（每 200 毫秒取一次事件，有变化就通知界面）
    pub fn spawn(job: Box<dyn Job>, proxy: Proxy) -> JobHandle {
        let job: Arc<dyn Job> = Arc::from(job);
        let view = Arc::new(Mutex::new(JobView {
            steps: None,
            cancellable: job.cancellable(),
            ..JobView::default()
        }));
        let (j, v) = (job.clone(), view.clone());
        std::thread::spawn(move || loop {
            let mut changed = false;
            let mut done = false;
            while let Some(ev) = j.try_event() {
                changed = true;
                let mut g = lock(&v);
                match ev {
                    JobEvent::Progress { percent, text } => {
                        g.percent = percent;
                        if !text.is_empty() {
                            g.text = text;
                        }
                    }
                    JobEvent::Steps(titles, current) => {
                        g.steps = Some((titles, current));
                    }
                    JobEvent::Uncancellable(text) => {
                        g.cancellable = false;
                        g.text = text;
                    }
                    JobEvent::Restarting => g.restarting = true,
                    JobEvent::Done(o) => {
                        g.outcome = Some(o);
                        done = true;
                    }
                }
            }
            if changed {
                proxy.refresh();
            }
            if done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        });
        JobHandle {
            job,
            view,
            copied: Arc::new(Mutex::new(None)),
            dismissing: Arc::new(Mutex::new(None)),
            restart_at: Arc::new(Mutex::new(None)),
        }
    }
    /// 结果里“复制”按钮上次复制的时刻
    pub fn copied_at(&self) -> Option<f64> {
        *lock(&self.copied)
    }
    pub fn view(&self) -> JobView {
        lock(&self.view).clone()
    }
    pub fn finished(&self) -> bool {
        lock(&self.view).outcome.is_some()
    }
    /// 都做完了，只差重启：页面上不再放别的，免得用户以为还要再选什么
    pub fn waits_for_restart(&self) -> bool {
        matches!(
            lock(&self.view).outcome,
            Some(JobOutcome::Success { restart: true, .. })
        )
    }
    pub fn cancel(&self) {
        lock(&self.view).cancelling = true;
        self.job.cancel();
    }
}

/// 用户在任务视图上的操作
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobAction {
    None,
    /// 关闭结果
    Dismiss,
    Restart,
    Copy,
}

/// 把报告写成纯文本（复制用）
pub fn report_text(report: &Report) -> String {
    match report {
        Report::Pairs(p) => p
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join("\r\n"),
        Report::Table { columns, rows } => {
            let mut out = columns.join("\t");
            for r in rows {
                out.push_str("\r\n");
                out.push_str(&r.join("\t"));
            }
            out
        }
    }
}

/// 显示任务：进行中为进度卡片，结束后为信息栏（成功 / 失败 / 已取消）加报告
pub fn show(ui: &mut Ui, title: &str, h: &JobHandle, table: &mut TableState) -> JobAction {
    let v = h.view();
    // 步骤条（安装、备份）：在进度与结果上面；失败时标成错误
    if let Some((titles, current)) = &v.steps {
        let names: Vec<String> = titles.iter().map(|t| crate::i18n::tr(t)).collect();
        let refs: Vec<&str> = names.iter().map(|t| t.as_str()).collect();
        let failed = matches!(v.outcome, Some(JobOutcome::Failed { .. }));
        // current = 步骤数表示全部完成（直接安装、直接备份）；经 PE 的流程停在“重启后…”那一步
        let mut c = (*current).min(refs.len());
        ui.card(|ui| {
            let fade = *lock(&h.dismissing);
            ui.steps(&mut c, &refs).error(failed).fade_out(fade);
        });
    }
    let mut action = JobAction::None;
    let mut closing: Option<f64> = None;
    match &v.outcome {
        None => {
            let mut cancel = false;
            ui.card(|ui| {
                ui.strong(title);
                ui.progress(v.percent.map(|p| p as f64 / 100.0));
                if !v.text.is_empty() {
                    ui.caption(&v.text);
                }
                if v.cancellable {
                    ui.right(|ui| {
                        cancel = ui
                            .button(&t!(if v.cancelling {
                                "正在取消"
                            } else {
                                "取消"
                            }))
                            .enabled(!v.cancelling)
                            .clicked();
                    });
                }
            });
            if cancel {
                h.cancel();
            }
        }
        Some(JobOutcome::Success {
            title,
            detail,
            restart: true,
            ..
        }) => {
            if restart_panel(ui, h, v.restarting, title, detail) {
                action = JobAction::Restart;
            }
        }
        Some(JobOutcome::Success {
            title,
            detail,
            report,
            restart: false,
        }) => {
            if ui
                .custom(ActionInfoBar::new, |w| {
                    w.set(title, detail, Tone::Success, "", true);
                    closing = w.closing_since();
                })
                .fill()
                .changed()
            {
                action = JobAction::Dismiss;
            }
            if let Some(rep) = report {
                let mut copy = false;
                match rep {
                    Report::Pairs(pairs) => {
                        // 复制按钮放在结果卡片里，不另占一行
                        ui.card(|ui| {
                            ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                                for (k, val) in pairs {
                                    ui.hint(k);
                                    ui.text(val);
                                }
                            });
                            copy = ui.right(|ui| {
                                feedback_button(
                                    ui,
                                    &t!("复制"),
                                    &t!("已复制"),
                                    false,
                                    true,
                                    h.copied_at(),
                                )
                            });
                        });
                    }
                    Report::Table { columns, rows } => {
                        let cols: Vec<Column> = columns
                            .iter()
                            .enumerate()
                            .map(|(i, c)| {
                                let values = rows.iter().filter_map(|row| row.get(i));
                                let (min, max) = if i == 0 {
                                    (200.0, 420.0)
                                } else {
                                    (90.0, 260.0)
                                };
                                let width = fit_col(ui, c, values.map(String::as_str), min, max);
                                Column::new(c).fill(width)
                            })
                            .collect();
                        ui.table(table, &cols, rows.len(), |r, c| {
                            rows.get(r)
                                .and_then(|row| row.get(c))
                                .cloned()
                                .unwrap_or_default()
                        })
                        .empty('\u{E8A5}', &t!("暂无数据"), "")
                        .fit_rows(rows.len(), 360.0);
                        copy = ui.right(|ui| {
                            feedback_button(
                                ui,
                                &t!("复制"),
                                &t!("已复制"),
                                false,
                                true,
                                h.copied_at(),
                            )
                        });
                    }
                }
                if copy {
                    *lock(&h.copied) = Some(ui.now());
                    action = JobAction::Copy;
                }
            }
        }
        Some(JobOutcome::Failed { title, detail }) => {
            if ui
                .custom(ActionInfoBar::new, |w| {
                    w.set(title, detail, Tone::Error, "", true);
                    closing = w.closing_since();
                })
                .fill()
                .changed()
            {
                action = JobAction::Dismiss;
            }
        }
        Some(JobOutcome::Cancelled { detail }) => {
            if ui
                .custom(ActionInfoBar::new, |w| {
                    w.set(&t!("已取消"), detail, Tone::Info, "", true);
                    closing = w.closing_since();
                })
                .fill()
                .changed()
            {
                action = JobAction::Dismiss;
            }
        }
    }
    if closing.is_some() && *lock(&h.dismissing) != closing {
        *lock(&h.dismissing) = closing;
        ui.rebuild();
    }
    action
}

/// 都做完了，等着重启：居中一句话和一个按钮。返回是否点了“立即重启”
fn restart_panel(ui: &mut Ui, h: &JobHandle, auto: bool, title: &str, detail: &str) -> bool {
    let now = ui.now();
    let clicked_at = *lock(&h.restart_at);
    let waiting = auto || clicked_at.is_some_and(|at| now - at < RESTART_WAIT);
    ui.space(20.0);
    if waiting {
        if clicked_at.is_some() {
            ui.refresh_after(1.0);
        }
        crate::controls_ext::loading_state(ui, &t!("正在重启"), detail);
        return false;
    }
    crate::controls_ext::empty_state(ui, '\u{E930}', title, detail);
    let clicked = ui.center(|ui| ui.primary(&t!("立即重启")).min_width(120.0).clicked());
    if clicked {
        *lock(&h.restart_at) = Some(now);
        ui.rebuild();
    }
    clicked
}

/// 用户点“重试”“刷新”后，加载状态至少显示这么久：读取失败得很快（没联网、目标不存在）时加载圈不会一闪而过，
/// 也看得出确实重新试过了
pub const RETRY_MIN: std::time::Duration = std::time::Duration::from_millis(800);

/// 从 `started` 起不足 `min` 就等到 `min`（只在后台线程里调用）
pub fn hold(started: std::time::Instant, min: std::time::Duration) {
    if let Some(rest) = min.checked_sub(started.elapsed()) {
        std::thread::sleep(rest);
    }
}
