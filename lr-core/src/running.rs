// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 让安装程序看得出软件有没有开着、有没有任务在做，没有任务时可以把它关掉。
//!
//! 用两个命名事件：软件运行时一直拿着 `alive`，每个任务（安装、备份、下载……）进行期间拿着 `busy`。没人拿着时名字就不存在，
//! 所以闪退、被结束以后也不会留下“还在忙”。由任务自己登记，不让界面每帧去算：窗口最小化时界面不运行，会停在旧的状态。
//!
//! 别的程序也能建同名的事件，最多让安装程序以为“还在忙”而等下去，做不了别的。
use std::path::Path;

/// 开着的软件在做什么
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    /// 没有任务，可以关
    Idle,
    /// 有任务在做
    Busy,
    /// 看不出来：这个版本还不会登记
    Unknown,
}

/// 任务进行期间拿着它，放开就是做完了
#[must_use]
pub struct Task {
    _held: Option<system::Held>,
}

/// 登记“开着”。进程结束时自动消失
pub fn announce() {
    static ALIVE: std::sync::OnceLock<Option<system::Held>> = std::sync::OnceLock::new();
    ALIVE.get_or_init(|| system::hold(system::ALIVE));
}

/// 开始一个任务
pub fn begin() -> Task {
    Task {
        _held: system::hold(system::BUSY),
    }
}

/// 这台电脑上开着的软件在做什么。先用 [`is_running`] 确认它真的开着
pub fn activity() -> Activity {
    if system::exists(system::BUSY) {
        Activity::Busy
    } else if system::exists(system::ALIVE) {
        Activity::Idle
    } else {
        Activity::Unknown
    }
}

/// 有没有从 `program` 这个文件启动的进程
pub fn is_running(program: &Path) -> bool {
    !system::instances(program).is_empty()
}

/// 关掉从 `program` 启动的全部进程：先请它们自己关窗口，过两秒还在就结束掉。都退出了返回 true
pub fn close(program: &Path) -> bool {
    system::close(program)
}

#[cfg(windows)]
mod system {
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, BOOL, ERROR_FILE_NOT_FOUND, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, OpenEventW, OpenProcess, QueryFullProcessImageNameW, TerminateProcess,
        WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, SYNCHRONIZATION_SYNCHRONIZE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };

    /// 软件总是以管理员身份运行，安装程序可能在另一个登录会话里，所以用全局的名字
    pub const ALIVE: PCWSTR = w!("Global\\LetRecovery-alive");
    pub const BUSY: PCWSTR = w!("Global\\LetRecovery-busy");

    /// 自己退出给多久、结束以后再等多久
    const ASKED: Duration = Duration::from_secs(2);
    const KILLED: Duration = Duration::from_secs(5);

    /// 用完自动关掉的句柄。存成整数，可以放进别的线程
    pub struct Held(isize);
    impl Held {
        fn handle(&self) -> HANDLE {
            HANDLE(self.0 as *mut _)
        }
    }
    impl Drop for Held {
        fn drop(&mut self) {
            // SAFETY: the handle is owned by this value and closed once.
            unsafe {
                let _ = CloseHandle(self.handle());
            }
        }
    }

    pub fn hold(name: PCWSTR) -> Option<Held> {
        // SAFETY: `name` is a static NUL-terminated string; default security, manual reset.
        let event = unsafe { CreateEventW(None, true, false, name) };
        event
            .inspect_err(|error| log::warn!("[RUNNING] 无法登记: {error}"))
            .ok()
            .map(|event| Held(event.0 as isize))
    }

    /// 打不开但不是“没有这个名字”，也说明它在
    pub fn exists(name: PCWSTR) -> bool {
        // SAFETY: `name` is a static NUL-terminated string; the handle is closed by `Held`.
        match unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, name) } {
            Ok(event) => {
                drop(Held(event.0 as isize));
                true
            }
            Err(error) => error.code() != ERROR_FILE_NOT_FOUND.to_hresult(),
        }
    }

    /// 系统里全部进程：(编号, 程序文件名)
    fn processes() -> Vec<(u32, String)> {
        let mut found = Vec::new();
        // SAFETY: the snapshot is closed by `Held`; the entry carries its own size as documented.
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return found;
            };
            let snapshot = Held(snapshot.0 as isize);
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut more = Process32FirstW(snapshot.handle(), &mut entry).is_ok();
            while more {
                let name = &entry.szExeFile;
                let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
                found.push((entry.th32ProcessID, String::from_utf16_lossy(&name[..end])));
                more = Process32NextW(snapshot.handle(), &mut entry).is_ok();
            }
        }
        found
    }

    fn program_of(id: u32) -> Option<PathBuf> {
        // SAFETY: the handle is closed by `Held`; the buffer length is passed in and read back.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
            let process = Held(process.0 as isize);
            let mut buffer = vec![0u16; 1024];
            let mut length = buffer.len() as u32;
            QueryFullProcessImageNameW(
                process.handle(),
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
            .ok()?;
            Some(PathBuf::from(String::from_utf16_lossy(
                &buffer[..length as usize],
            )))
        }
    }

    /// 从 `program` 启动的进程，不算自己
    pub fn instances(program: &Path) -> Vec<u32> {
        // 两边都换成真实路径再比：可能经过联接、短文件名或 subst 出来的盘符
        let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        let same = |a: &Path, b: &Path| {
            a.as_os_str().to_string_lossy().to_lowercase()
                == b.as_os_str().to_string_lossy().to_lowercase()
        };
        let (Some(name), wanted) = (program.file_name(), real(program)) else {
            return Vec::new();
        };
        let own = std::process::id();
        processes()
            .into_iter()
            .filter(|(id, file)| *id != own && name.eq_ignore_ascii_case(file))
            .filter(|(id, _)| program_of(*id).is_some_and(|path| same(&real(&path), &wanted)))
            .map(|(id, _)| id)
            .collect()
    }

    /// 请这些进程的窗口都关掉；返回问了几个窗口
    fn ask(ids: &[u32]) -> usize {
        struct Search<'a> {
            ids: &'a [u32],
            asked: usize,
        }
        unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> BOOL {
            // SAFETY: `data` is the `Search` below, alive and unaliased during the enumeration.
            let search = unsafe { &mut *(data.0 as *mut Search) };
            let mut id = 0;
            // SAFETY: `window` comes from the enumeration; the calls tolerate windows that are gone.
            unsafe {
                GetWindowThreadProcessId(window, Some(&mut id));
                if search.ids.contains(&id)
                    && IsWindowVisible(window).as_bool()
                    && PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok()
                {
                    search.asked += 1;
                }
            }
            true.into()
        }
        let mut search = Search { ids, asked: 0 };
        // SAFETY: the callback only runs during this call and `search` outlives it.
        unsafe {
            let _ = EnumWindows(
                Some(visit),
                LPARAM(std::ptr::from_mut(&mut search) as isize),
            );
        }
        search.asked
    }

    /// 在 `limit` 之内等它们退出，返回还没退出的
    fn wait(processes: Vec<(u32, Held)>, limit: Duration) -> Vec<(u32, Held)> {
        let end = Instant::now() + limit;
        processes
            .into_iter()
            .filter(|(_, process)| {
                let left = end.saturating_duration_since(Instant::now()).as_millis() as u32;
                // SAFETY: the handle is owned by the list and was opened with synchronize access.
                unsafe { WaitForSingleObject(process.handle(), left) != WAIT_OBJECT_0 }
            })
            .collect()
    }

    pub fn close(program: &Path) -> bool {
        let ids = instances(program);
        let access = PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
        let open = |id: &u32| {
            // SAFETY: plain call; the returned handle is owned by `Held`.
            let process = unsafe { OpenProcess(access, false, *id) };
            process
                .inspect_err(|error| log::warn!("[RUNNING] 无法打开进程 {id}: {error}"))
                .ok()
                .map(|process| (*id, Held(process.0 as isize)))
        };
        let mut processes: Vec<(u32, Held)> = ids.iter().filter_map(open).collect();
        if ask(&ids) > 0 {
            processes = wait(processes, ASKED);
        }
        for (id, process) in &processes {
            log::info!("[RUNNING] 结束 {} (pid {id})", program.display());
            // SAFETY: the handle was opened with terminate access and is still owned here.
            if let Err(error) = unsafe { TerminateProcess(process.handle(), 1) } {
                log::warn!("[RUNNING] 无法结束进程 {id}: {error}");
            }
        }
        wait(processes, KILLED).is_empty() && instances(program).is_empty()
    }
}

#[cfg(not(windows))]
mod system {
    use std::path::Path;

    pub struct Held;
    pub const ALIVE: &str = "alive";
    pub const BUSY: &str = "busy";
    pub fn hold(_: &str) -> Option<Held> {
        None
    }
    pub fn exists(_: &str) -> bool {
        false
    }
    pub fn instances(_: &Path) -> Vec<u32> {
        Vec::new()
    }
    pub fn close(_: &Path) -> bool {
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_task_is_visible_while_it_lasts() {
        announce();
        let task = begin();
        assert_eq!(activity(), Activity::Busy);
        let second = begin();
        drop(task);
        // 还有一个没做完
        assert_eq!(activity(), Activity::Busy);
        drop(second);
        assert_eq!(activity(), Activity::Idle);
    }

    /// 只认从这个文件启动的；同名的别处的不算，也不会去动
    #[test]
    fn only_processes_started_from_this_file_are_closed() {
        let system = std::env::var_os("SystemRoot").unwrap();
        let source = Path::new(&system).join("System32").join("cmd.exe");
        let root = std::env::temp_dir().join(format!("lr-running-{}", std::process::id()));
        let (here, there) = (
            root.join("a").join("Tool.exe"),
            root.join("b").join("Tool.exe"),
        );
        for path in [&here, &there] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::copy(&source, path).unwrap();
        }
        let start = |path: &Path| {
            std::process::Command::new(path)
                .args(["/c", "pause"])
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        assert!(!is_running(&here));
        let (mut first, mut other) = (start(&here), start(&there));
        assert!(is_running(&here) && is_running(&there));
        assert!(close(&here));
        assert!(!is_running(&here) && is_running(&there));
        assert!(first.try_wait().unwrap().is_some());
        assert!(other.try_wait().unwrap().is_none());
        other.kill().unwrap();
        other.wait().unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}
