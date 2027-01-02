// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新系统第一次启动时要做、又不能在离线阶段做的几件事：移除“Windows 安全中心”界面和预装应用、关闭保留存储。
//!
//! 由暂存在 `LetRecovery_Scripts` 里的辅助程序执行（以前是三个 PowerShell 脚本）：specialize 阶段运行
//! `--internal-online-task <名称>`，首次登录时再补做一次应用移除。真正的工作在另一个有时限的进程里做：
//! Windows 安装程序会一直等命令结束，应用服务卡住时不能让它停在安装界面。这些都是可选的清理，失败只记日志，
//! 安装照常继续。
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::first_logon::ACCOUNT_HELPER_FILE_NAME;

const TASK_ARGUMENT: &str = "--internal-online-task";
const WORKER_ARGUMENT: &str = "--internal-online-worker";
/// 记着这次安装要做哪些，首次登录时据此补做
const REQUEST_FILE_NAME: &str = "online-tasks.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnlineTask {
    /// 移除“Windows 安全中心”界面
    SecurityUi,
    /// 移除预装应用
    PreinstalledApps,
    /// 关闭保留存储
    ReservedStorage,
}

impl OnlineTask {
    const ALL: [OnlineTask; 3] = [
        OnlineTask::SecurityUi,
        OnlineTask::PreinstalledApps,
        OnlineTask::ReservedStorage,
    ];

    pub fn name(self) -> &'static str {
        match self {
            OnlineTask::SecurityUi => "security-ui",
            OnlineTask::PreinstalledApps => "preinstalled-apps",
            OnlineTask::ReservedStorage => "reserved-storage",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|task| task.name() == name)
    }

    /// 最多做这么久（毫秒）
    fn limit(self) -> u32 {
        match self {
            OnlineTask::SecurityUi => 180_000,
            OnlineTask::PreinstalledApps => 900_000,
            OnlineTask::ReservedStorage => 240_000,
        }
    }
}

/// specialize 阶段的命令行。路径里没有空格，不需要引号
pub fn command_line(task: OnlineTask) -> String {
    format!(
        r"%SystemDrive%\LetRecovery_Scripts\{ACCOUNT_HELPER_FILE_NAME} {TASK_ARGUMENT} {}",
        task.name()
    )
}

/// 这次安装要做 `task`：确认辅助程序已经放进新系统，并记下来。返回辅助程序的位置
pub fn request(target_partition: &str, task: OnlineTask) -> Result<PathBuf> {
    let drive = target_partition.trim().trim_end_matches(['\\', '/']);
    if drive.len() != 2 || !drive.as_bytes()[0].is_ascii_alphabetic() || !drive.ends_with(':') {
        bail!("target partition must be a drive letter, got {target_partition:?}");
    }
    request_in(
        &PathBuf::from(format!("{drive}\\")).join("LetRecovery_Scripts"),
        task,
    )
}

fn request_in(directory: &Path, task: OnlineTask) -> Result<PathBuf> {
    let helper = directory.join(ACCOUNT_HELPER_FILE_NAME);
    let metadata = std::fs::symlink_metadata(&helper)
        .with_context(|| format!("inspect {}", helper.display()))?;
    if !metadata.is_file() {
        bail!("{} is not a regular file", helper.display());
    }
    if !requested_in(directory).contains(&task) {
        let path = directory.join(REQUEST_FILE_NAME);
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .with_context(|| format!("open {}", path.display()))?;
        writeln!(file, "{}", task.name())
            .and_then(|()| file.sync_all())
            .with_context(|| format!("write {}", path.display()))?;
    }
    Ok(helper)
}

/// `directory` 里记着的、这次安装要做的事
pub fn requested_in(directory: &Path) -> Vec<OnlineTask> {
    std::fs::read_to_string(directory.join(REQUEST_FILE_NAME))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| OnlineTask::from_name(line.trim()))
        .collect()
}

/// 两端的 `main` 一开始就调用：是这里的内部命令就执行，返回退出代码
pub fn handle(arguments: &[String]) -> Option<i32> {
    let [_, command, name] = arguments else {
        return None;
    };
    let task = OnlineTask::from_name(name)?;
    match command.as_str() {
        TASK_ARGUMENT => {
            if let Err(error) = run_bounded(task) {
                note(task, &format!("start failed: {error:#}"));
            }
            // 可选的清理不能让 Windows 安装失败
            Some(0)
        }
        WORKER_ARGUMENT => {
            note(task, "started");
            match work(task) {
                Ok(()) => note(task, "completed"),
                Err(error) => note(task, &format!("warning: {error:#}")),
            }
            Some(0)
        }
        _ => None,
    }
}

/// 在有时限的进程里做；超时就结束它
pub fn run_bounded(task: OnlineTask) -> Result<()> {
    let program = std::env::current_exe().context("locate the running program")?;
    let finished = crate::first_logon_runner::run_hidden(
        &program,
        &format!("{WORKER_ARGUMENT} {}", task.name()),
        task.limit(),
    )?;
    if finished.is_none() {
        note(task, "warning: timed out");
    }
    Ok(())
}

/// 记一行日志
fn note(task: OnlineTask, text: &str) {
    log::info!("[ONLINE] {}: {text}", task.name());
    let Some(folder) = std::env::var_os("ProgramData")
        .map(|root| PathBuf::from(root).join("LetRecovery").join("Logs"))
    else {
        return;
    };
    let _ = std::fs::create_dir_all(&folder);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("OnlineTasks.log"))
    {
        let _ = writeln!(file, "{}: {text}", task.name());
    }
}

fn work(task: OnlineTask) -> Result<()> {
    match task {
        OnlineTask::ReservedStorage => disable_reserved_storage(),
        OnlineTask::SecurityUi => {
            let families: Vec<&str> = crate::sec_health_ui::SEC_HEALTH_UI_IDENTITIES
                .iter()
                .map(|identity| identity.package_family_name)
                .collect();
            let removed = remove_apps(task, &families);
            // 当前正在推送的安全中心更新也先隐藏，免得马上又装回来
            if let Err(error) = hide_update("5007651") {
                note(task, &format!("hide update: {error:#}"));
            }
            removed
        }
        OnlineTask::PreinstalledApps => {
            let families: Vec<&str> = crate::offline_appx::CURATED_PREINSTALLED_APPX
                .iter()
                .map(|identity| identity.package_family_name)
                .collect();
            remove_apps(task, &families)
        }
    }
}

fn system_program(name: &str) -> PathBuf {
    std::env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join("System32")
        .join(name)
}

/// 保留存储只有联机命令，没有公开的 API：直接运行 dism，不经过 PowerShell
fn disable_reserved_storage() -> Result<()> {
    let dism = system_program("dism.exe");
    let run = |arguments: &str| -> Result<()> {
        match crate::first_logon_runner::run_hidden(&dism, arguments, 110_000)? {
            Some(0) => Ok(()),
            Some(code) => bail!("dism {arguments} exited with {code}"),
            None => bail!("dism {arguments} timed out"),
        }
    };
    run("/Online /Set-ReservedStorageState /State:Disabled /Quiet /NoRestart")?;
    run("/Online /Get-ReservedStorageState /Quiet /NoRestart")
}

/// 应用的“已下线”标记：Windows 看到这些键就不会给新用户重新装回来
#[cfg_attr(not(windows), allow(dead_code))]
fn retirement_keys(family: &str, packages: &[String], users: &[String]) -> Vec<String> {
    const STORE: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore";
    // 只用于拼注册表路径：不是普通应用名称的一律不用
    let plain = |value: &&String| {
        !value.is_empty()
            && value.len() <= 512
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._~-".contains(&b))
    };
    let mut keys = vec![format!(r"{STORE}\Deprovisioned\{family}")];
    for package in packages.iter().filter(plain) {
        for user in users.iter().filter(plain) {
            keys.push(format!(r"{STORE}\EndOfLife\{user}\{package}"));
        }
    }
    keys
}

#[cfg(windows)]
fn remove_apps(task: OnlineTask, families: &[&str]) -> Result<()> {
    use crate::registry::OfflineRegistry as Registry;

    let mut users = vec!["S-1-5-18".to_owned()];
    users.extend(
        Registry::enumerate_subkeys(
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore",
        )
        .unwrap_or_default()
        .into_iter()
        .filter(|name| name.starts_with("S-1-5-21-")),
    );
    let store = apps::Store::open()?;
    let mut left = Vec::new();
    for family in families {
        let packages = store.installed(family)?;
        if packages.is_empty() {
            continue;
        }
        for key in retirement_keys(family, &packages, &users) {
            if let Err(error) = Registry::create_key(&key) {
                note(task, &format!("{family}: marker {error:#}"));
            }
        }
        // 有的应用被设成不能移除，先放开
        let policy = format!(
            "/Online /Set-NonRemovableAppPolicy /PackageFamily:{family} /NonRemovable:0 /Quiet /NoRestart"
        );
        let _ = crate::first_logon_runner::run_hidden(&system_program("dism.exe"), &policy, 60_000);
        if let Err(error) = store.deprovision(family) {
            note(task, &format!("{family}: deprovision {error:#}"));
        }
        for package in &packages {
            if let Err(error) = store.remove(package) {
                note(task, &format!("{package}: remove {error:#}"));
            }
        }
        left.extend(store.installed(family)?);
    }
    if left.is_empty() {
        Ok(())
    } else {
        bail!("still installed: {}", left.join(", "))
    }
}

#[cfg(not(windows))]
fn remove_apps(_task: OnlineTask, _families: &[&str]) -> Result<()> {
    bail!("app packages exist only on Windows")
}

/// Windows 自己的应用管理器。combase.dll 在 Windows 7 上没有，所以运行时才加载；其余都是接口调用
#[cfg(windows)]
mod apps {
    use std::ffi::c_void;

    use anyhow::{Context, Result};
    use windows::core::{s, w, IInspectable, Interface, HRESULT, HSTRING};
    use windows::Management::Deployment::{PackageManager, RemovalOptions};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    type RoInitialize = unsafe extern "system" fn(u32) -> HRESULT;
    type RoActivateInstance = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
    const RO_INIT_MULTITHREADED: u32 = 1;

    pub struct Store(PackageManager);

    impl Store {
        pub fn open() -> Result<Self> {
            // SAFETY: both functions have the documented signatures; the activated object is owned
            // by `inspectable`, and the class name outlives the call that borrows it.
            unsafe {
                let library = LoadLibraryW(w!("combase.dll")).context("load combase.dll")?;
                let initialize: RoInitialize = std::mem::transmute(
                    GetProcAddress(library, s!("RoInitialize")).context("RoInitialize")?,
                );
                let activate: RoActivateInstance = std::mem::transmute(
                    GetProcAddress(library, s!("RoActivateInstance"))
                        .context("RoActivateInstance")?,
                );
                // 已经用别的方式初始化过也能继续
                let _ = initialize(RO_INIT_MULTITHREADED);
                let class = HSTRING::from("Windows.Management.Deployment.PackageManager");
                let mut instance = std::ptr::null_mut();
                activate(std::mem::transmute_copy(&class), &mut instance)
                    .ok()
                    .context("activate PackageManager")?;
                let inspectable = IInspectable::from_raw(instance);
                Ok(Self(
                    inspectable.cast().context("PackageManager interface")?,
                ))
            }
        }

        /// 所有用户装着的、这个系列的包的完整名称
        pub fn installed(&self, family: &str) -> Result<Vec<String>> {
            let mut names = Vec::new();
            let packages = self
                .0
                .FindPackagesByPackageFamilyName(&HSTRING::from(family))
                .with_context(|| format!("find {family}"))?;
            for package in packages {
                names.push(package.Id()?.FullName()?.to_string_lossy());
            }
            Ok(names)
        }

        /// 不再给新用户安装（Windows 10 2004 起才有；更早的版本在移除时一起处理）
        pub fn deprovision(&self, family: &str) -> Result<()> {
            let result = self
                .0
                .DeprovisionPackageForAllUsersAsync(&HSTRING::from(family))?
                .get()?;
            result.ExtendedErrorCode()?.ok()?;
            Ok(())
        }

        pub fn remove(&self, package: &str) -> Result<()> {
            let result = self
                .0
                .RemovePackageWithOptionsAsync(
                    &HSTRING::from(package),
                    RemovalOptions::RemoveForAllUsers,
                )?
                .get()?;
            result.ExtendedErrorCode()?.ok()?;
            Ok(())
        }
    }
}

/// 隐藏正在推送的某个更新；没有推送就什么都不做
#[cfg(windows)]
fn hide_update(article: &str) -> Result<()> {
    use windows::core::BSTR;
    use windows::Win32::Foundation::VARIANT_BOOL;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::System::UpdateAgent::{IUpdateSession, UpdateSession};

    // SAFETY: COM is initialised for this thread; every interface is owned by a local.
    unsafe {
        // 已经初始化过也能继续
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let session: IUpdateSession = CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER)
            .context("create the update session")?;
        let searcher = session.CreateUpdateSearcher()?;
        let found = searcher.Search(&BSTR::from("IsInstalled=0 and Type='Software'"))?;
        let updates = found.Updates()?;
        for index in 0..updates.Count()? {
            let update = updates.get_Item(index)?;
            let articles = update.KBArticleIDs()?;
            let mut wanted = false;
            for at in 0..articles.Count()? {
                wanted |= articles.get_Item(at)? == article;
            }
            // 强制更新隐藏不了
            if wanted && !update.IsMandatory()?.as_bool() {
                update.SetIsHidden(VARIANT_BOOL::from(true))?;
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn hide_update(_article: &str) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_name_the_staged_helper_and_nothing_else() {
        for task in OnlineTask::ALL {
            let line = command_line(task);
            assert!(line.starts_with(r"%SystemDrive%\LetRecovery_Scripts\"));
            assert!(line.ends_with(task.name()) && !line.to_lowercase().contains("powershell"));
            assert_eq!(OnlineTask::from_name(task.name()), Some(task));
        }
        assert_eq!(OnlineTask::from_name("anything else"), None);
        assert_eq!(
            handle(&["a.exe".into(), "--other".into(), "security-ui".into()]),
            None
        );
        assert_eq!(handle(&["a.exe".into()]), None);
    }

    #[test]
    fn requests_need_the_helper_and_are_remembered_once() {
        let folder = std::env::temp_dir().join(format!("lr-online-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        assert!(request_in(&folder, OnlineTask::SecurityUi).is_err());
        assert!(requested_in(&folder).is_empty());
        std::fs::write(folder.join(ACCOUNT_HELPER_FILE_NAME), b"MZ").unwrap();
        for _ in 0..2 {
            request_in(&folder, OnlineTask::SecurityUi).unwrap();
        }
        request_in(&folder, OnlineTask::ReservedStorage).unwrap();
        assert_eq!(
            requested_in(&folder),
            [OnlineTask::SecurityUi, OnlineTask::ReservedStorage]
        );
        std::fs::remove_dir_all(folder).unwrap();
        assert!(request("not a drive", OnlineTask::SecurityUi).is_err());
    }

    #[test]
    fn retirement_keys_never_leave_the_app_store_branch() {
        let packages = ["A.B_1.0_x64__abc".to_owned(), r"..\evil".to_owned()];
        let users = ["S-1-5-18".to_owned(), "S-1-5-21-1-2-3-1001".to_owned()];
        let keys = retirement_keys("A.B_abc", &packages, &users);
        assert_eq!(keys.len(), 3);
        assert!(keys
            .iter()
            .all(|key| key.contains(r"\AppxAllUserStore\") && !key.contains("..")));
    }
}
