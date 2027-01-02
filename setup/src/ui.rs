// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把安装界面（`next_ui::setup_view`）和安装过程接起来：读磁盘、安装、卸载都在后台线程，界面只看结果。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use fluent::prelude::*;
use lr_core::drive_choice::{self, DriveFacts, Reason, StorageMedia};
use next_ui::setup_view::{InUse, Relation, SetupAction, SetupPhase, SetupView, TITLE_BAR, WINDOW};
use next_ui::{t, SmartPlace};

use crate::engine::{self, SetupError};
use crate::integration::{self, Existing};
use crate::payload::Payload;
use crate::running;

/// LetRecovery 开着时多久看一次
const WATCH: std::time::Duration = std::time::Duration::from_secs(1);

/// 后台线程写、界面读
#[derive(Default)]
struct Shared {
    drives: Option<Vec<DriveFacts>>,
    phase: Option<SetupPhase>,
    /// 开着的 LetRecovery 自己退出了：接着装
    clear: bool,
    /// 用户在系统对话框里选的文件夹
    picked: Option<PathBuf>,
}

type SharedState = Arc<Mutex<Shared>>;

fn lock(shared: &SharedState) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|error| error.into_inner())
}

struct Session {
    view: SetupView,
    /// None = 卸载
    payload: Option<Arc<Payload>>,
    desktop_icon: bool,
    drives: Vec<DriveFacts>,
    shared: SharedState,
    cancel: Arc<AtomicBool>,
    started: bool,
    /// 正在盯着 LetRecovery 有没有退出；换下来的那个看到自己不再是最新的就停
    watch: Arc<AtomicU32>,
}

fn license() -> &'static str {
    if next_ui::i18n::language_code().starts_with("zh") {
        include_str!("../../installer/LICENSE.zh-CN.txt")
    } else {
        include_str!("../../LICENSE")
    }
}

/// 给用户看的理由
fn explain(choice: &drive_choice::Choice) -> String {
    let letter = choice.drive.letter;
    let free = next_ui::i18n::format_bytes(choice.drive.free);
    let first = match choice.drive.media {
        StorageMedia::SolidState => t!("{} 盘为固态硬盘，剩余 {}。", letter, free),
        StorageMedia::Rotational => t!("{} 盘为机械硬盘，剩余 {}。", letter, free),
        StorageMedia::Unknown => t!("{} 盘剩余 {}。", letter, free),
    };
    if choice.reasons.contains(&Reason::SurvivesReinstall) {
        // 中文、日文的句子之间不空格
        let gap = if first.ends_with('。') { "" } else { " " };
        first + gap + &t!("重新安装系统时不会被清除。")
    } else {
        first
    }
}

/// 安装或更新
pub fn install(
    payload: Payload,
    existing: Option<Existing>,
    directory: Option<PathBuf>,
    desktop_icon: bool,
) -> i32 {
    let (installed, relation) = match &existing {
        Some(existing) => {
            let old = engine::installed_manifest(&existing.directory);
            let relation = engine::relation(
                &payload.manifest.version,
                payload.release().as_ref(),
                old.as_ref(),
                &existing.version,
            );
            let version = old.map_or_else(|| existing.version.clone(), |old| old.version);
            (version, relation)
        }
        None => (String::new(), Relation::New),
    };
    let mut view = SetupView {
        version: payload.manifest.version.clone(),
        needed: engine::required_bytes(&payload),
        launch: true,
        license: license().to_owned(),
        installed,
        relation,
        ..SetupView::default()
    };
    match directory.or_else(|| existing.map(|existing| existing.directory)) {
        // 命令行指定了位置，或者装过：直接用
        Some(directory) => {
            view.place.directory = Some(engine::target_directory(&directory));
        }
        None => view.locating = true,
    }
    run(Session {
        view,
        payload: Some(Arc::new(payload)),
        desktop_icon,
        drives: Vec::new(),
        shared: SharedState::default(),
        cancel: Arc::default(),
        started: false,
        watch: Arc::default(),
    })
}

pub fn uninstall(directory: PathBuf, everything: bool) -> i32 {
    let version = integration::existing()
        .filter(|existing| existing.directory == directory)
        .map(|existing| existing.version)
        .unwrap_or_default();
    run(Session {
        view: SetupView {
            uninstall: true,
            version: if version.is_empty() {
                version
            } else {
                format!("v{version}")
            },
            place: SmartPlace {
                directory: Some(directory),
                ..SmartPlace::default()
            },
            everything,
            ..SetupView::default()
        },
        payload: None,
        desktop_icon: false,
        drives: Vec::new(),
        shared: SharedState::default(),
        cancel: Arc::default(),
        started: false,
        watch: Arc::default(),
    })
}

fn run(mut session: Session) -> i32 {
    let title = if session.view.uninstall {
        t!("卸载 LetRecovery")
    } else {
        t!("LetRecovery 安装程序")
    };
    // 标题栏不写字，窗口里已经有大标题；任务栏上仍显示名字
    let bar = Some((TITLE_BAR, None));
    fluent::app::run_with_title_bar(&title, WINDOW, bar, move |ui| session.frame(ui))
}

impl Session {
    fn frame(&mut self, ui: &mut Ui) {
        if !self.started {
            self.started = true;
            if self.payload.is_some() {
                self.read_drives(ui);
            }
        }
        if self.receive(ui) && self.launch() {
            ui.quit();
            return;
        }
        if matches!(self.view.phase, SetupPhase::Working { .. }) || self.view.locating {
            ui.refresh_after(0.1);
        }
        match self.view.frame(ui) {
            Some(SetupAction::Browse) => self.browse(ui),
            Some(SetupAction::Automatic) => {
                self.choose_place();
                ui.rebuild();
            }
            Some(SetupAction::Start) => {
                self.start(ui, false);
                ui.rebuild();
            }
            Some(SetupAction::CloseRunning) => {
                self.start(ui, true);
                ui.rebuild();
            }
            Some(SetupAction::Back) => {
                self.watch.fetch_add(1, Ordering::Relaxed);
                self.view.phase = SetupPhase::Ready;
                ui.rebuild();
            }
            Some(SetupAction::Cancel) => self.cancel.store(true, Ordering::Relaxed),
            Some(SetupAction::Launch) => {
                if self.launch() {
                    ui.quit();
                } else {
                    ui.rebuild();
                }
            }
            Some(SetupAction::Close) => ui.quit(),
            None => {}
        }
    }

    /// 收下后台线程的结果。返回 true = 刚装好，要接着启动 LetRecovery
    fn receive(&mut self, ui: &Ui) -> bool {
        let (drives, phase, picked, clear) = {
            let mut shared = lock(&self.shared);
            (
                shared.drives.take(),
                shared.phase.take(),
                shared.picked.take(),
                std::mem::take(&mut shared.clear),
            )
        };
        let waiting = |phase: &SetupPhase| matches!(phase, SetupPhase::Running(_));
        if let Some(drives) = drives {
            self.drives = drives;
            if self.view.locating {
                self.view.locating = false;
                self.choose_place();
            } else {
                self.check_place();
            }
        }
        let mut launch = false;
        if let Some(phase) = phase {
            // 有没做成的事要让用户看到，就不关窗口
            let done = matches!(&phase, SetupPhase::Done { note } if note.is_empty());
            launch = done && self.view.launch && self.payload.is_some();
            let (before, now) = (waiting(&self.view.phase), waiting(&phase));
            self.view.phase = phase;
            if now && !before {
                self.watch_running(ui);
            }
        }
        if clear && waiting(&self.view.phase) {
            self.start(ui, false);
        }
        if let Some(folder) = picked {
            self.view.place = SmartPlace {
                directory: Some(engine::target_directory(&folder)),
                ..SmartPlace::default()
            };
            self.check_place();
        }
        launch
    }

    fn read_drives(&self, ui: &Ui) {
        let (shared, proxy) = (self.shared.clone(), ui.proxy());
        std::thread::spawn(move || {
            let drives = if cfg!(feature = "ui-demo") {
                crate::demo::drives()
            } else {
                drive_choice::drives()
            };
            lock(&shared).drives = Some(drives);
            proxy.refresh();
        });
    }

    fn choose_place(&mut self) {
        let (directory, choice) = integration::default_directory(&self.drives, self.view.needed);
        self.view.place = SmartPlace {
            directory: Some(directory),
            automatic: true,
            note: choice.as_ref().map(explain).unwrap_or_default(),
        };
        self.check_place();
    }

    fn check_place(&mut self) {
        self.view.problem = match &self.view.place.directory {
            Some(directory) => {
                integration::check_directory(directory, &self.drives, self.view.needed)
                    .err()
                    .unwrap_or_default()
            }
            None => String::new(),
        };
    }

    fn browse(&self, ui: &Ui) {
        let (shared, proxy) = (self.shared.clone(), ui.proxy());
        // 打开对话框时停在现在的位置；它可能还没建立，就从上一级开始
        let initial = self.view.place.directory.as_deref().and_then(|directory| {
            directory
                .ancestors()
                .find(|path| path.is_dir())
                .map(Path::to_path_buf)
        });
        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new();
            if let Some(owner) = lr_core::dialog_owner::current() {
                dialog = dialog.set_parent(&owner);
            }
            if let Some(initial) = initial {
                dialog = dialog.set_directory(initial);
            }
            if let Some(folder) = dialog.pick_folder() {
                lock(&shared).picked = Some(folder);
                proxy.refresh();
            }
        });
    }

    /// 每秒看一次开着的 LetRecovery：任务做完了就可以关，自己退出了就接着装
    fn watch_running(&self, ui: &Ui) {
        let Some(directory) = self.view.place.directory.clone() else {
            return;
        };
        let turn = self.watch.fetch_add(1, Ordering::Relaxed) + 1;
        let (shared, proxy, watch) = (self.shared.clone(), ui.proxy(), self.watch.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(WATCH);
            let found = running::look(&directory);
            let mut shared = lock(&shared);
            // 用户已经点了“关闭并继续”或“取消”
            if watch.load(Ordering::Relaxed) != turn {
                return;
            }
            match found {
                Some(what) => shared.phase = Some(SetupPhase::Running(what)),
                None => shared.clear = true,
            }
            proxy.refresh();
            if found.is_none() {
                return;
            }
        });
    }

    /// 开始安装或卸载；`close` = 先关掉正在运行的 LetRecovery
    fn start(&mut self, ui: &Ui, close: bool) {
        let Some(directory) = self.view.place.directory.clone() else {
            return;
        };
        self.watch.fetch_add(1, Ordering::Relaxed);
        self.cancel.store(false, Ordering::Relaxed);
        self.view.phase = SetupPhase::Working {
            percent: 0,
            file: String::new(),
            cancellable: self.payload.is_some(),
        };
        let (shared, proxy, cancel) = (self.shared.clone(), ui.proxy(), self.cancel.clone());
        let payload = self.payload.clone();
        let (desktop_icon, everything) = (self.desktop_icon, self.view.everything);
        std::thread::spawn(move || {
            if close {
                // 点的时候可能又开始了任务
                let busy = running::look(&directory) == Some(InUse::Busy);
                let phase = if busy {
                    Some(SetupPhase::Running(InUse::Busy))
                } else if running::close(&directory) {
                    None
                } else {
                    Some(SetupPhase::Failed {
                        message: t!("无法关闭 LetRecovery。请手动关闭，再单击“重试”。"),
                    })
                };
                if let Some(phase) = phase {
                    lock(&shared).phase = Some(phase);
                    proxy.refresh();
                    return;
                }
            }
            let mut report = |done: u64, total: u64, file: &str| {
                lock(&shared).phase = Some(SetupPhase::Working {
                    percent: percent(done, total),
                    file: file.to_owned(),
                    // 全部解压完以后就开始换文件了
                    cancellable: payload.is_some() && done < total,
                });
            };
            let result = if cfg!(feature = "ui-demo") {
                crate::demo::run(&cancel, &mut report)
            } else {
                match &payload {
                    Some(payload) => {
                        perform_install(payload, &directory, desktop_icon, &cancel, &mut report)
                    }
                    None => perform_uninstall(&directory, everything, &mut report),
                }
            };
            lock(&shared).phase = Some(finished(result, payload.is_none(), &directory));
            proxy.refresh();
        });
    }

    /// 启动装好的 LetRecovery；没能启动时留在窗口里说明，返回 false
    fn launch(&mut self) -> bool {
        let Some(directory) = &self.view.place.directory else {
            return true;
        };
        if cfg!(feature = "ui-demo") {
            return true;
        }
        let program = directory.join(engine::PROGRAM);
        let started = std::process::Command::new(&program)
            .current_dir(directory)
            .spawn();
        if let Err(error) = &started {
            log::warn!("[SETUP] 无法打开 {}: {error}", program.display());
            self.view.phase = SetupPhase::Done {
                note: t!("无法启动 LetRecovery。请从“开始”菜单打开。"),
            };
        }
        started.is_ok()
    }
}

fn percent(done: u64, total: u64) -> u32 {
    if total == 0 {
        return 0;
    }
    u32::try_from(u128::from(done) * 100 / u128::from(total)).unwrap_or(100)
}

/// 安装，返回补充说明
pub fn perform_install(
    payload: &Payload,
    directory: &Path,
    desktop_icon: bool,
    cancel: &AtomicBool,
    report: engine::Report,
) -> Result<String, SetupError> {
    let created = !directory.exists();
    integration::create_directory(directory)?;
    if let Err(error) = engine::install(payload, directory, cancel, report) {
        // 取消或失败：刚建立的空文件夹也收走
        if created {
            engine::remove_empty(directory);
        }
        return Err(error);
    }
    let problems = integration::register(
        directory,
        &payload.manifest.version,
        payload.total_bytes(),
        desktop_icon,
    );
    log::info!("[SETUP] 已安装到 {}", directory.display());
    Ok(if problems.is_empty() {
        String::new()
    } else {
        t!(
            "部分快捷方式未能创建，可以直接从 {} 打开。",
            directory.display()
        )
    })
}

/// 卸载，返回补充说明
pub fn perform_uninstall(
    directory: &Path,
    everything: bool,
    report: engine::Report,
) -> Result<String, SetupError> {
    engine::uninstall(directory, everything, report)?;
    integration::unregister();
    log::info!("[SETUP] 已从 {} 卸载", directory.display());
    Ok(if !everything && directory.exists() {
        t!("设置和下载的文件仍保留在 {}。", directory.display())
    } else {
        String::new()
    })
}

fn finished(result: Result<String, SetupError>, uninstall: bool, directory: &Path) -> SetupPhase {
    match result {
        Ok(note) => SetupPhase::Done { note },
        Err(SetupError::Cancelled) => SetupPhase::Ready,
        Err(SetupError::InUse) => match running::look(directory) {
            Some(what) => SetupPhase::Running(what),
            // 找不到它的进程：多半是杀毒软件正在检查这个文件
            None => SetupPhase::Failed {
                message: t!("LetRecovery 正在运行。请先关闭，再单击“重试”。"),
            },
        },
        Err(SetupError::Failed(error)) => {
            log::error!("[SETUP] 失败: {error:#}");
            let reason = format!("{error:#}");
            SetupPhase::Failed {
                message: if uninstall {
                    reason
                } else {
                    // 安装失败时文件都换回来了
                    t!("原有文件未作更改。原因：{}", reason)
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_stay_in_range() {
        assert_eq!(percent(0, 0), 0);
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(u64::MAX, u64::MAX), 100);
    }

    #[test]
    fn cancelling_returns_to_the_first_page() {
        let nowhere = Path::new(r"C:\没有这个文件夹");
        assert_eq!(
            finished(Err(SetupError::Cancelled), false, nowhere),
            SetupPhase::Ready
        );
        // 文件被占用，但没有找到 LetRecovery 的进程
        assert!(matches!(
            finished(Err(SetupError::InUse), true, nowhere),
            SetupPhase::Failed { .. }
        ));
    }
}
