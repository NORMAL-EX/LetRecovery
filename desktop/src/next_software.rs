// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面的“软件列表”：把 `core::installed_apps` 整理成界面要的样子。
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use next_ui::{AppPlace, AppRow, AppStep, AppTrace, Installed, Job, JobEvent, JobOutcome};

use crate::core::installed_apps::{self, InstalledApp, Trace, TraceKind};
use crate::core::software_presence::{self, Found, Records};
use crate::download::config::SoftwareCategory;
use crate::next_backend::{done, failed, spawn_job};

/// 最近一次列出的软件
static APPS: Mutex<Vec<InstalledApp>> = Mutex::new(Vec::new());
/// 正在处理的软件。卸载以后列表里就没有它了，找残留、清理残留时还要用
static HELD: Mutex<Option<InstalledApp>> = Mutex::new(None);
/// 最近一次找到的残留，以及是哪个软件的
static TRACES: Mutex<(String, Vec<Trace>)> = Mutex::new((String::new(), Vec::new()));

/// 卸载程序都结束以后，登记可能晚一点才消失
const SETTLE: Duration = Duration::from_millis(1500);

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

fn app(id: &str) -> Option<InstalledApp> {
    let listed = lock(&APPS).iter().find(|app| app.id == id).cloned();
    listed.or_else(|| lock(&HELD).clone().filter(|app| app.id == id))
}

/// 开始处理这个软件
fn hold(id: &str) -> Option<InstalledApp> {
    let app = app(id)?;
    *lock(&HELD) = Some(app.clone());
    Some(app)
}

fn missing() -> String {
    crate::tr!("找不到此软件，它可能已被卸载。")
}

pub(crate) fn list() -> Vec<AppRow> {
    let apps = installed_apps::list();
    let rows = apps.iter().map(row).collect();
    *lock(&APPS) = apps;
    rows
}

/// 目录里的软件，本机装着哪些。列出来的同时更新上面的列表，卸载时要用
pub(crate) fn present(categories: &[SoftwareCategory]) -> HashMap<String, Found> {
    let apps = installed_apps::list();
    let records = Records::load(&software_presence::records_path());
    let found = software_presence::find(categories, &apps, &records);
    *lock(&APPS) = apps;
    found
}

pub(crate) fn installed(found: &Found) -> Installed {
    Installed {
        app: row(&found.app),
        outdated: found.outdated,
    }
}

fn row(app: &InstalledApp) -> AppRow {
    let day = app.installed_on.map_or(0, |(year, month, day)| {
        year.unsigned_abs() * 10_000 + u32::from(month) * 100 + u32::from(day)
    });
    AppRow {
        id: app.id.clone(),
        name: app.name.clone(),
        version: app.version.clone(),
        publisher: app.publisher.clone(),
        bytes: app.bytes,
        day,
        date: app
            .installed_on
            .map(|(year, month, day)| next_ui::i18n::format_date(year, month, day))
            .unwrap_or_default(),
        can_uninstall: app.can_uninstall,
        can_modify: app.can_modify,
        has_folder: app.folder.is_some(),
        has_link: !app.link.is_empty(),
    }
}

pub(crate) fn icon(id: &str) -> Option<Vec<u8>> {
    installed_apps::icon(&app(id)?)
}

/// 要打开的网址；文件夹和注册表在这里直接打开，返回 None
pub(crate) fn open(id: &str, place: AppPlace) -> Result<Option<String>, String> {
    let app = app(id).ok_or_else(missing)?;
    match place {
        AppPlace::Website => Ok(Some(app.link)),
        AppPlace::Search => Ok(Some(format!(
            "https://www.bing.com/search?q={}",
            percent_encode(&app.name)
        ))),
        AppPlace::Folder => {
            let folder = app.folder.filter(|folder| folder.is_dir());
            let folder = folder.ok_or_else(|| crate::tr!("安装文件夹已不存在。"))?;
            open_folder(&folder)
        }
        AppPlace::Registry => open_registry(&app.id),
    }
}

fn open_folder(folder: &std::path::Path) -> Result<Option<String>, String> {
    lr_core::command::new_command("explorer.exe")
        .arg(folder)
        .spawn()
        .map(|_| None)
        .map_err(|error| error.to_string())
}

/// 注册表编辑器打开时会回到上次看的那一项：先把“上次”改成要看的
fn open_registry(id: &str) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let full = id.replacen("HKLM\\", "HKEY_LOCAL_MACHINE\\", 1).replacen(
            "HKCU\\",
            "HKEY_CURRENT_USER\\",
            1,
        );
        winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Applets\Regedit")
            .and_then(|(key, _)| key.set_value("LastKey", &format!("Computer\\{full}")))
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(windows))]
    let _ = id;
    // /m：已经开着一个时也另开一个，不然看不到要看的那一项
    lr_core::command::new_command("regedit.exe")
        .arg("/m")
        .spawn()
        .map(|_| None)
        .map_err(|error| error.to_string())
}

fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}

pub(crate) fn run(
    id: &str,
    step: AppStep,
    guard: impl Send + 'static,
) -> Result<Box<dyn Job>, String> {
    let app = hold(id).ok_or_else(missing)?;
    let launch = match step {
        AppStep::Uninstall => installed_apps::uninstall_command(&app),
        AppStep::Modify => installed_apps::modify_command(&app),
    };
    let launch = launch.ok_or_else(|| crate::tr!("此软件没有提供卸载程序，可以使用强制卸载。"))?;
    Ok(spawn_job(true, move |tx, cancel| {
        let _guard = guard;
        let _ = tx.send(JobEvent::Progress {
            percent: None,
            text: crate::tr!("请在打开的窗口中完成操作"),
        });
        let uninstall = step == AppStep::Uninstall;
        // 登记没了就是卸载好了：有的卸载程序最后会打开一个网页，不用等它关掉
        let stop = || {
            cancel.load(Ordering::Relaxed) || (uninstall && !installed_apps::is_registered(&app))
        };
        if let Err(error) = installed_apps::run(&launch, &stop) {
            return done(&tx, failed(crate::tr!("无法启动卸载程序"), error));
        }
        if cancel.load(Ordering::Relaxed) {
            let detail = String::new();
            return done(&tx, JobOutcome::Cancelled { detail });
        }
        std::thread::sleep(SETTLE);
        let outcome = if uninstall && installed_apps::is_registered(&app) {
            failed(
                crate::tr!("未卸载 {}", app.name),
                crate::tr!("卸载程序已关闭，但软件仍在列表中。如果卸载程序无法正常使用，可以使用强制卸载。"),
            )
        } else {
            JobOutcome::Success {
                title: if uninstall {
                    crate::tr!("已卸载 {}", app.name)
                } else {
                    crate::tr!("修改程序已关闭")
                },
                detail: String::new(),
                report: None,
                restart: false,
            }
        };
        done(&tx, outcome);
    }))
}

pub(crate) fn traces(id: &str) -> Vec<AppTrace> {
    let Some(app) = hold(id) else {
        return Vec::new();
    };
    // 重新列一遍：别的软件可能刚装上或卸掉
    let all = installed_apps::list();
    let found = installed_apps::traces(&app, &all, &AtomicBool::new(false));
    log::info!("[APPS] {} 有 {} 处残留", app.name, found.len());
    let rows = found
        .iter()
        .map(|trace| AppTrace {
            kind: match trace.kind {
                TraceKind::Folder => crate::tr!("文件夹"),
                TraceKind::Shortcut => crate::tr!("快捷方式"),
                TraceKind::Key => crate::tr!("注册表项"),
                TraceKind::Value => crate::tr!("开机启动项"),
                TraceKind::Service => crate::tr!("服务"),
            },
            path: trace.path.clone(),
            bytes: trace.bytes,
            personal: trace.personal,
        })
        .collect();
    *lock(&TRACES) = (app.id, found);
    rows
}

/// 删注册表项之前的备份放在哪里
fn backup_folder(name: &str) -> PathBuf {
    let time = crate::utils::local_time::now().format("%Y%m%d-%H%M%S");
    let name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(24)
        .collect();
    crate::utils::path::get_exe_dir()
        .join("cache")
        .join("removed-apps")
        .join(format!("{time}-{name}"))
}

pub(crate) fn remove(
    id: &str,
    picked: &[usize],
    guard: impl Send + 'static,
) -> Result<Box<dyn Job>, String> {
    let app = app(id).ok_or_else(missing)?;
    let chosen: Vec<Trace> = {
        let found = lock(&TRACES);
        if found.0 != app.id {
            return Err(missing());
        }
        let pick = |at: &usize| found.1.get(*at).cloned();
        picked.iter().filter_map(pick).collect()
    };
    Ok(spawn_job(false, move |tx, cancel| {
        let _guard = guard;
        let total = chosen.len().max(1);
        let progress = Mutex::new(tx.clone());
        let left = installed_apps::remove(
            &chosen,
            &backup_folder(&app.name),
            &cancel,
            &|at, trace: &Trace| {
                let _ = lock(&progress).send(JobEvent::Progress {
                    percent: Some((at * 100 / total) as u8),
                    text: trace.path.clone(),
                });
            },
        );
        let outcome = if left.is_empty() {
            JobOutcome::Success {
                title: crate::tr!("清理完成"),
                detail: crate::tr!("文件已移到回收站。"),
                report: None,
                restart: false,
            }
        } else {
            let paths: Vec<&str> = left.iter().map(|trace| trace.path.as_str()).collect();
            failed(
                crate::tr!("有 {} 处未能删除", left.len()),
                crate::tr!(
                    "文件可能正在使用。请关闭相关程序或重启电脑后重试：\n{}",
                    paths.join("\n")
                ),
            )
        };
        done(&tx, outcome);
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_words_are_encoded() {
        assert_eq!(percent_encode("7-Zip 26"), "7-Zip%2026");
        assert_eq!(percent_encode("微信&a=b"), "%E5%BE%AE%E4%BF%A1%26a%3Db");
    }

    /// 卸载以后列表重读过，里面没有它了，残留照样要能清理
    #[test]
    fn a_removed_app_can_still_be_cleaned_up() {
        let app = InstalledApp::sample("Contoso", "1.0");
        let id = app.id.clone();
        lock(&APPS).push(app);
        assert!(hold(&id).is_some());
        lock(&APPS).clear();
        assert_eq!(super::app(&id).unwrap().name, "Contoso");
        assert!(super::app("other").is_none());
    }

    #[test]
    fn rows_carry_a_sortable_day() {
        let mut app = InstalledApp::default();
        app.installed_on = Some((2026, 8, 4));
        assert_eq!(row(&app).day, 20_260_804);
        assert_eq!(row(&InstalledApp::default()).day, 0);
    }
}
