// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! First-logon finalizer of a newly installed Windows.
//!
//! `LetRecovery-first-logon.cmd` starts the staged helper executable
//! (`LetRecovery_Scripts\LetRecovery-account-helper.exe --internal-first-logon`), which runs this
//! module. It replaces the former `first-logon-finalize.ps1`: account transitions, personal-file
//! restore, the Wi-Fi profile, the custom script and the automation power-off all use Windows APIs
//! directly; nothing needs PowerShell. Preinstalled software and the anonymous success report wait
//! until the desktop is there (`desktop_stage`).
//!
//! The order of the steps, their time limits, the exit codes (0 done, 3 failed, 4 automation
//! power-off not accepted) and the log lines are the same as in the former PowerShell finalizer.

use std::path::Path;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// Configuration written next to the helper when the new system is staged.
pub const CONFIG_FILE_NAME: &str = "first-logon.json";
pub const CONFIG_SCHEMA: u32 = 1;
const CONFIG_MAX_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FirstLogonConfig {
    pub schema: u32,
    /// Entries produced by `software_install::first_logon_plan_bytes`.
    pub software_plan: serde_json::Value,
    pub automation_shutdown_on_terminal: bool,
    pub personal_restore_session_id: String,
    pub temporary_oobe_account_hex: String,
    pub builtin_administrator_name_hex: String,
}

impl FirstLogonConfig {
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        serde_json::to_vec_pretty(self).context("serialize first-logon configuration")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let config: Self =
            serde_json::from_slice(bytes).context("parse first-logon configuration")?;
        if config.schema != CONFIG_SCHEMA {
            bail!(
                "unsupported first-logon configuration schema {}",
                config.schema
            );
        }
        if !config.software_plan.is_array() {
            bail!("first-logon software plan is not a list");
        }
        Ok(config)
    }

    pub(crate) fn read(directory: &Path) -> Result<Self> {
        let path = directory.join(CONFIG_FILE_NAME);
        let metadata = std::fs::symlink_metadata(&path)
            .with_context(|| format!("first-logon configuration is missing: {}", path.display()))?;
        if !metadata.is_file() || metadata.len() > CONFIG_MAX_BYTES {
            bail!("first-logon configuration is not an ordinary bounded file");
        }
        Self::from_bytes(&std::fs::read(&path)?)
    }
}

/// 隐藏窗口运行一个程序并等它结束；超时会结束它并返回 None
pub(crate) fn run_hidden(program: &Path, arguments: &str, timeout_ms: u32) -> Result<Option<u32>> {
    imp::run_hidden(program, arguments, timeout_ms)
}

/// Runs the finalizer and returns the process exit code.
pub fn run(personal_restore_at_shell: bool) -> i32 {
    imp::run(personal_restore_at_shell)
}

/// Windows command-line text for one installer argument. The plan keeps the arguments exactly as
/// `Start-Process -ArgumentList` passed them (joined with spaces, no added quotes, which NSIS
/// `/D=` paths rely on); only the installer path LetRecovery itself substitutes is quoted when it
/// contains spaces.
pub(crate) fn installer_argument(argument: &str, installer: &str) -> String {
    if argument == crate::software_install::FIRST_LOGON_INSTALLER_ARGUMENT_PLACEHOLDER {
        if installer.contains(' ') {
            format!("\"{installer}\"")
        } else {
            installer.to_owned()
        }
    } else {
        argument.to_owned()
    }
}

/// Name of the top-level `<name>` element of a WLAN profile (the profile name).
fn wlan_profile_name(xml: &str) -> Option<String> {
    let start = xml.find("<WLANProfile")?;
    let rest = &xml[start..];
    let open = rest.find("<name>")? + "<name>".len();
    let close = rest[open..].find("</name>")?;
    let raw = rest[open..open + close].trim();
    if raw.is_empty() {
        return None;
    }
    Some(
        raw.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
    )
}

#[cfg(not(windows))]
mod imp {
    pub fn run(_personal_restore_at_shell: bool) -> i32 {
        3
    }
    pub fn run_hidden(_: &std::path::Path, _: &str, _: u32) -> anyhow::Result<Option<u32>> {
        anyhow::bail!("only available on Windows")
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::io::Write as _;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Component, Path, PathBuf};
    use std::time::{Duration, Instant};

    use anyhow::{anyhow, bail, Context, Result};
    use windows::core::{PCSTR, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, BOOL, HANDLE, WAIT_TIMEOUT};
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_GENERIC_WRITE, FILE_SHARE_READ,
    };
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::System::Threading::{
        CreateProcessW, GetExitCodeProcess, TerminateProcess, WaitForSingleObject,
        CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, INFINITE, PROCESS_INFORMATION,
        STARTF_USESHOWWINDOW, STARTF_USESTDHANDLES, STARTUPINFOW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    use super::{wlan_profile_name, FirstLogonConfig};

    const HELPER_TIMEOUT_MS: u32 = 600_000;
    const RESTORE_TIMEOUT_MS: u32 = 21_600_000;
    const CUSTOM_SCRIPT_TIMEOUT_MS: u32 = 7_200_000;
    const TIMEOUT_EXIT_CODE: u32 = 1460;

    struct OwnedHandle(HANDLE);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    struct Log {
        path: PathBuf,
    }

    impl Log {
        fn line(&self, text: &str) {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            {
                let _ = file.write_all(format!("{text}\r\n").as_bytes());
            }
        }
    }

    fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }

    /// Starts `program` with its window hidden, like `Start-Process -WindowStyle Hidden`.
    /// `arguments` is the command-line text after the quoted program path.
    fn start_hidden(program: &Path, arguments: &str, output: Option<&Path>) -> Result<OwnedHandle> {
        let mut command_line = format!("\"{}\"", program.display());
        if !arguments.is_empty() {
            command_line.push(' ');
            command_line.push_str(arguments);
        }
        let mut command_line: Vec<u16> = command_line.encode_utf16().chain(Some(0)).collect();
        let application = wide(program.as_os_str());
        let mut startup = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            dwFlags: STARTF_USESHOWWINDOW,
            wShowWindow: SW_HIDE.0 as u16,
            ..Default::default()
        };
        let output = match output {
            Some(path) => {
                let security = SECURITY_ATTRIBUTES {
                    nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                    lpSecurityDescriptor: std::ptr::null_mut(),
                    bInheritHandle: BOOL(1),
                };
                let path_wide = wide(path.as_os_str());
                let handle = unsafe {
                    CreateFileW(
                        PCWSTR(path_wide.as_ptr()),
                        FILE_GENERIC_WRITE.0,
                        FILE_SHARE_READ,
                        Some(&security),
                        CREATE_ALWAYS,
                        FILE_ATTRIBUTE_NORMAL,
                        None,
                    )
                }
                .with_context(|| format!("create {}", path.display()))?;
                Some(OwnedHandle(handle))
            }
            None => None,
        };
        if let Some(handle) = &output {
            startup.dwFlags |= STARTF_USESTDHANDLES;
            startup.hStdOutput = handle.0;
            startup.hStdError = handle.0;
        }
        let mut information = PROCESS_INFORMATION::default();
        unsafe {
            CreateProcessW(
                PCWSTR(application.as_ptr()),
                PWSTR(command_line.as_mut_ptr()),
                None,
                None,
                BOOL::from(output.is_some()),
                CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
                None,
                PCWSTR::null(),
                &startup,
                &mut information,
            )
        }
        .with_context(|| format!("start {}", program.display()))?;
        unsafe {
            let _ = CloseHandle(information.hThread);
        }
        Ok(OwnedHandle(information.hProcess))
    }

    /// Waits for the process; `None` when the time limit passed (the process is then ended).
    fn wait(process: &OwnedHandle, timeout_ms: u32) -> Option<u32> {
        if unsafe { WaitForSingleObject(process.0, timeout_ms) } == WAIT_TIMEOUT {
            unsafe {
                let _ = TerminateProcess(process.0, TIMEOUT_EXIT_CODE);
                let _ = WaitForSingleObject(process.0, 5_000);
            }
            return None;
        }
        let mut code = 0u32;
        unsafe {
            let _ = GetExitCodeProcess(process.0, &mut code);
        }
        Some(code)
    }

    pub fn run_hidden(program: &Path, arguments: &str, timeout_ms: u32) -> Result<Option<u32>> {
        Ok(wait(&start_hidden(program, arguments, None)?, timeout_ms))
    }

    /// Runs one step with a time limit. A timeout is logged and reported as exit code 1460.
    fn run_bounded(
        log: &Log,
        program: &Path,
        arguments: &str,
        timeout_ms: u32,
        label: &str,
    ) -> Result<u32> {
        let process = start_hidden(program, arguments, None)?;
        match wait(&process, timeout_ms) {
            Some(code) => Ok(code),
            None => {
                log.line(&format!("{label}: warning timeout={timeout_ms}ms"));
                Ok(TIMEOUT_EXIT_CODE)
            }
        }
    }

    fn system_volume_root() -> Result<PathBuf> {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .ok_or_else(|| anyhow!("system volume root is unavailable"))?;
        let mut root = PathBuf::new();
        for component in system_root.components() {
            match component {
                Component::Prefix(_) | Component::RootDir => root.push(component.as_os_str()),
                _ => break,
            }
        }
        if !root.has_root() {
            bail!("system volume root is unavailable");
        }
        Ok(root)
    }

    fn system_directory() -> PathBuf {
        std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
            .join("System32")
    }

    struct Paths {
        directory: PathBuf,
        helper: PathBuf,
        shell_gate: PathBuf,
        shell_released: PathBuf,
        shell_verified: PathBuf,
    }

    enum Completion {
        Finished,
        RestartScheduled,
    }

    fn decode_account(hex: &str) -> Result<String> {
        crate::windows_accounts::decode_account_name_utf16_hex(hex).map_err(anyhow::Error::from)
    }

    fn require_helper(paths: &Paths, what: &str) -> Result<()> {
        if !paths.helper.is_file() {
            bail!("{what} helper is missing");
        }
        Ok(())
    }

    fn helper_step(
        log: &Log,
        paths: &Paths,
        arguments: &[&str],
        timeout_ms: u32,
        label: &str,
    ) -> Result<u32> {
        run_bounded(log, &paths.helper, &arguments.join(" "), timeout_ms, label)
    }

    pub fn run(personal_restore_at_shell: bool) -> i32 {
        let program_data = std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        let log_directory = program_data.join("LetRecovery").join("Logs");
        let _ = std::fs::create_dir_all(&log_directory);
        let log = Log {
            path: log_directory.join("FirstLogon-finalize.log"),
        };
        let root = match system_volume_root() {
            Ok(root) => root,
            Err(error) => {
                log.line(&format!("First-logon finalization: failed: {error:#}"));
                return 3;
            }
        };
        let directory = root.join("LetRecovery_Scripts");
        let paths = Paths {
            helper: directory.join(crate::first_logon::ACCOUNT_HELPER_FILE_NAME),
            shell_gate: directory.join(crate::first_logon::PERSONAL_RESTORE_SHELL_GATE_FILE_NAME),
            shell_released: directory
                .join(crate::first_logon::PERSONAL_RESTORE_SHELL_RELEASED_FILE_NAME),
            shell_verified: directory
                .join(crate::first_logon::PERSONAL_RESTORE_SHELL_VERIFIED_FILE_NAME),
            directory,
        };
        let config = match FirstLogonConfig::read(&paths.directory) {
            Ok(config) => config,
            Err(error) => {
                log.line(&format!("First-logon finalization: failed: {error:#}"));
                return 3;
            }
        };

        let mut final_exit_code = 0;
        let mut restart_scheduled = false;
        match steps(&log, &paths, &config, personal_restore_at_shell) {
            Ok(Completion::Finished) => log.line("First-logon finalization: completed"),
            Ok(Completion::RestartScheduled) => restart_scheduled = true,
            Err(error) => {
                log.line(&format!("First-logon finalization: failed: {error:#}"));
                let session = config.personal_restore_session_id.as_str();
                if !session.is_empty()
                    && paths.shell_gate.exists()
                    && !paths.shell_released.exists()
                    && paths.helper.is_file()
                {
                    match helper_step(
                        &log,
                        &paths,
                        &["--internal-rearm-personal-restore-before-shell", session],
                        HELPER_TIMEOUT_MS,
                        "Personal files restore: retry RunOnce rearm",
                    ) {
                        Ok(code) => log.line(&format!(
                            "Personal files restore: retry RunOnce rearm exit={code}"
                        )),
                        Err(error) => log.line(&format!(
                            "Personal files restore: retry RunOnce rearm failed: {error:#}"
                        )),
                    }
                }
                eprintln!("LETRECOVERY_FIRST_LOGON_FAILURE {error:#}");
                final_exit_code = 3;
            }
        }
        log.line("First-logon staging cleanup: deferred until the finalizer exits");
        // 装软件、上报这些要等进了桌面再做；留下标记后，启动脚本不会先把暂存目录删掉
        if !restart_scheduled
            && final_exit_code == 0
            && !personal_restore_at_shell
            && crate::desktop_stage::prepare(&paths.directory)
        {
            if config.automation_shutdown_on_terminal {
                crate::desktop_stage::run_without_window();
            } else if let Err(error) =
                start_hidden(&paths.helper, crate::desktop_stage::ARGUMENT, None)
            {
                log.line(&format!("Desktop stage: start failed: {error:#}"));
            }
        }
        let session_done = config.personal_restore_session_id.is_empty()
            || personal_restore_at_shell
            || paths.shell_released.exists();
        if !restart_scheduled && config.automation_shutdown_on_terminal && session_done {
            match crate::windows_shutdown::schedule_graceful_shutdown(
                300,
                "LetRecovery automation finished; this test machine will power off.",
            ) {
                Ok(()) => log.line(
                    "Automation shutdown: accepted timeout=300s force_apps_closed=false reboot=false",
                ),
                Err(error) => {
                    log.line(&format!("Automation shutdown: failed detail={error:#}"));
                    if final_exit_code == 0 {
                        final_exit_code = 4;
                    }
                }
            }
        }
        final_exit_code
    }

    fn steps(
        log: &Log,
        paths: &Paths,
        config: &FirstLogonConfig,
        at_shell: bool,
    ) -> Result<Completion> {
        let session = config.personal_restore_session_id.as_str();
        let builtin_hex = config.builtin_administrator_name_hex.as_str();
        let temporary_hex = config.temporary_oobe_account_hex.as_str();
        if !at_shell {
            if !builtin_hex.is_empty() {
                require_helper(paths, "built-in Administrator transition")?;
                let temporary_name = decode_account(temporary_hex)?;
                let current = crate::windows_accounts::current_local_account_name()
                    .map_err(anyhow::Error::from)?;
                if current.eq_ignore_ascii_case(&temporary_name) {
                    if !session.is_empty() {
                        let code = helper_step(
                            log,
                            paths,
                            &["--internal-activate-personal-restore-shell-gate", session],
                            HELPER_TIMEOUT_MS,
                            "Personal files restore: Shell gate activation",
                        )?;
                        if code != 0 {
                            bail!(
                                "personal-file Shell gate activation failed with exit code {code}"
                            );
                        }
                        log.line("Personal files restore: Shell gate armed for final built-in Administrator logon");
                    }
                    let arguments: Vec<&str> = if session.is_empty() {
                        vec![
                            "--internal-begin-builtin-administrator-transition",
                            builtin_hex,
                            temporary_hex,
                        ]
                    } else {
                        vec![
                            "--internal-begin-builtin-administrator-transition-with-personal-restore",
                            builtin_hex,
                            temporary_hex,
                            session,
                        ]
                    };
                    log.line("First-logon transition: requesting pre-desktop restart force_apps_closed=true");
                    let code = helper_step(
                        log,
                        paths,
                        &arguments,
                        HELPER_TIMEOUT_MS,
                        "Built-in Administrator transition",
                    )?;
                    if code != 0 {
                        bail!("built-in Administrator transition failed with exit code {code}");
                    }
                    log.line("Built-in Administrator transition: restart scheduled");
                    return Ok(Completion::RestartScheduled);
                }
                let code = helper_step(
                    log,
                    paths,
                    &[
                        "--internal-finish-builtin-administrator-transition",
                        builtin_hex,
                        temporary_hex,
                    ],
                    HELPER_TIMEOUT_MS,
                    "Built-in Administrator transition finalization",
                )?;
                if code != 0 {
                    bail!("built-in Administrator transition finalization failed with exit code {code}");
                }
                log.line("Built-in Administrator transition: final account and profile verified");
            }
            if !session.is_empty() && builtin_hex.is_empty() && !paths.shell_gate.exists() {
                require_helper(paths, "personal-file restore")?;
                log.line(
                    "First-logon transition: requesting pre-desktop restart force_apps_closed=true",
                );
                let code = helper_step(
                    log,
                    paths,
                    &["--internal-begin-personal-restore-second-logon", session],
                    HELPER_TIMEOUT_MS,
                    "Personal files restore: second-logon preparation",
                )?;
                if code != 0 {
                    bail!("personal-file second-logon preparation failed with exit code {code}");
                }
                log.line("Personal files restore: second logon and immediate restart scheduled before desktop");
                return Ok(Completion::RestartScheduled);
            }
            if !temporary_hex.is_empty() {
                require_helper(paths, "temporary OOBE account cleanup")?;
                let code = helper_step(
                    log,
                    paths,
                    &["--internal-delete-temporary-oobe-account", temporary_hex],
                    HELPER_TIMEOUT_MS,
                    "Temporary OOBE account cleanup",
                )?;
                if code != 0 {
                    bail!("temporary OOBE account cleanup failed with exit code {code}");
                }
                log.line("Temporary OOBE account cleanup: completed");
            }
            if paths.helper.is_file() {
                match helper_step(
                    log,
                    paths,
                    &["--internal-cleanup-disabled-defaultuser0"],
                    300_000,
                    "Windows default OOBE account cleanup",
                ) {
                    Ok(0) => log.line("Windows default OOBE account cleanup: completed"),
                    Ok(code) => log.line(&format!(
                        "Windows default OOBE account cleanup: warning exit={code}"
                    )),
                    Err(error) => log.line(&format!(
                        "Windows default OOBE account cleanup: warning start_failed={error:#}"
                    )),
                }
            }
            if !session.is_empty() {
                if !paths.shell_gate.exists() {
                    bail!("personal-file Shell gate state is missing on the restore logon");
                }
                log.line("Personal files restore: starting before Explorer");
                let code = helper_step(
                    log,
                    paths,
                    &["--internal-restore-personal-files-before-shell", session],
                    RESTORE_TIMEOUT_MS,
                    "Personal files restore: pre-Explorer restore",
                )?;
                if code != 0 {
                    bail!("pre-Explorer personal-file restore failed with exit code {code}");
                }
                if !paths.shell_released.exists() {
                    bail!("personal-file Shell release receipt is missing");
                }
                log.line(
                    "Personal files restore: verified before Explorer; original Shell released",
                );
            }
            // OOBE 期间可能又注册了预装应用：再移除一次。保留存储只需要在 specialize 阶段关一次
            for task in crate::online_tasks::requested_in(&paths.directory) {
                if task == crate::online_tasks::OnlineTask::ReservedStorage {
                    continue;
                }
                log.line(&format!("Online task {}: starting", task.name()));
                match crate::online_tasks::run_bounded(task) {
                    Ok(()) => log.line(&format!("Online task {}: finished", task.name())),
                    Err(error) => log.line(&format!(
                        "Online task {}: warning start_failed={error:#}",
                        task.name()
                    )),
                }
            }
            import_wifi_profile(log, &paths.directory.join("LR_WiFi.xml"));
            let custom = paths.directory.join("firstlogon.bat");
            if custom.is_file() {
                log.line("Custom first-logon script: starting");
                let comspec = std::env::var_os("ComSpec")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| system_directory().join("cmd.exe"));
                let code = run_bounded(
                    log,
                    &comspec,
                    &format!("/d /c call \"{}\"", custom.display()),
                    CUSTOM_SCRIPT_TIMEOUT_MS,
                    "Custom first-logon script",
                )?;
                if code != 0 {
                    bail!("custom first-logon script failed with exit code {code}");
                }
            }
        }
        if at_shell {
            if session.is_empty() {
                bail!("personal-file Explorer-stage restore is not configured");
            }
            log.line("Personal files restore: starting");
            require_helper(paths, "personal-file restore")?;
            let output = paths.directory.join("personal-restore.output.txt");
            let _ = std::fs::remove_file(&output);
            let result = (|| -> Result<u32> {
                let process = start_hidden(
                    &paths.helper,
                    &format!("--internal-restore-personal-files-at-shell {session}"),
                    Some(&output),
                )?;
                Ok(wait(&process, INFINITE).unwrap_or(TIMEOUT_EXIT_CODE))
            })();
            if let Ok(text) = std::fs::read(&output) {
                for line in String::from_utf8_lossy(&text).lines() {
                    log.line(&format!("Personal files restore: {line}"));
                }
            }
            let _ = std::fs::remove_file(&output);
            let code = result?;
            if code != 0 {
                bail!("personal-file restore helper failed with exit code {code}");
            }
            log.line("Personal files restore: completed");
        } else if !session.is_empty() && !paths.shell_released.exists() {
            bail!("personal-file restore did not produce the pre-Explorer Shell release receipt");
        }
        // The Explorer-stage worker runs after the main finalizer already retired the one-shot
        // autologon, deleted the LSA secret and removed the transition marker; it only restores
        // personal files.
        if !at_shell && !builtin_hex.is_empty() {
            let code = helper_step(
                log,
                paths,
                &[
                    "--internal-retire-builtin-administrator-transition",
                    builtin_hex,
                    temporary_hex,
                ],
                HELPER_TIMEOUT_MS,
                "Built-in Administrator transition retirement",
            )?;
            if code != 0 {
                bail!("built-in Administrator transition retirement failed with exit code {code}");
            }
            log.line("Built-in Administrator transition: temporary autologon retired");
        }
        if !at_shell && !session.is_empty() {
            let pid = wait_for_verified_shell(paths, session)?;
            log.line(&format!(
                "Personal files restore: verified current-session Explorer shell pid={pid}"
            ));
        }
        Ok(Completion::Finished)
    }

    fn wait_for_verified_shell(paths: &Paths, session: &str) -> Result<u32> {
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            if let Ok(receipt) = std::fs::read_to_string(&paths.shell_verified) {
                if let Some((receipt_session, pid)) = receipt.split_once(':') {
                    let pid_ok = !pid.is_empty()
                        && pid.len() <= 10
                        && !pid.starts_with('0')
                        && pid.bytes().all(|byte| byte.is_ascii_digit());
                    if receipt_session == session && pid_ok {
                        if let Ok(pid) = pid.parse::<u32>() {
                            return Ok(pid);
                        }
                    }
                }
            }
            if Instant::now() >= deadline {
                bail!("verified current-session Explorer Shell receipt timed out");
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    type WlanOpenHandle =
        unsafe extern "system" fn(u32, *const c_void, *mut u32, *mut *mut c_void) -> u32;
    type WlanEnumInterfaces =
        unsafe extern "system" fn(*mut c_void, *const c_void, *mut *mut c_void) -> u32;
    type WlanSetProfile = unsafe extern "system" fn(
        *mut c_void,
        *const u8,
        u32,
        PCWSTR,
        PCWSTR,
        BOOL,
        *const c_void,
        *mut u32,
    ) -> u32;
    type WlanGetProfile = unsafe extern "system" fn(
        *mut c_void,
        *const u8,
        PCWSTR,
        *const c_void,
        *mut PWSTR,
        *mut u32,
        *mut u32,
    ) -> u32;
    type WlanFreeMemory = unsafe extern "system" fn(*const c_void);
    type WlanCloseHandle = unsafe extern "system" fn(*mut c_void, *const c_void) -> u32;

    /// WLAN_INTERFACE_INFO: GUID (16) + WCHAR[256] + WLAN_INTERFACE_STATE (4).
    const WLAN_INTERFACE_INFO_SIZE: usize = 16 + 512 + 4;
    /// WLAN_INTERFACE_INFO_LIST header: dwNumberOfItems + dwIndex.
    const WLAN_INTERFACE_LIST_HEADER: usize = 8;

    fn read_profile_text(path: &Path) -> Result<String> {
        let bytes = std::fs::read(path)?;
        if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
            let units = bytes[2..]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect::<Vec<_>>();
            return String::from_utf16(&units).context("Wi-Fi profile is not valid UTF-16");
        }
        let text = String::from_utf8(bytes).context("Wi-Fi profile is not valid UTF-8")?;
        Ok(text.trim_start_matches('\u{feff}').to_owned())
    }

    /// Adds the saved Wi-Fi profile to every wireless interface and reads it back, like the
    /// former PowerShell `NativeWifiProfile.Import`. wlanapi.dll is loaded at run time because
    /// systems without the WLAN service do not have it.
    fn import_wifi_once(path: &Path) -> Result<String> {
        let source = read_profile_text(path)?;
        let name =
            wlan_profile_name(&source).ok_or_else(|| anyhow!("Wi-Fi profile has no name"))?;
        let module = unsafe { LoadLibraryW(windows::core::w!("wlanapi.dll")) }
            .context("load wlanapi.dll")?;
        macro_rules! function {
            ($name:literal, $type:ty) => {{
                let address =
                    unsafe { GetProcAddress(module, PCSTR(concat!($name, "\0").as_ptr())) }
                        .ok_or_else(|| anyhow!(concat!("wlanapi.dll has no ", $name)))?;
                unsafe {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, $type>(address)
                }
            }};
        }
        let open: WlanOpenHandle = function!("WlanOpenHandle", WlanOpenHandle);
        let enumerate: WlanEnumInterfaces = function!("WlanEnumInterfaces", WlanEnumInterfaces);
        let set_profile: WlanSetProfile = function!("WlanSetProfile", WlanSetProfile);
        let get_profile: WlanGetProfile = function!("WlanGetProfile", WlanGetProfile);
        let free: WlanFreeMemory = function!("WlanFreeMemory", WlanFreeMemory);
        let close: WlanCloseHandle = function!("WlanCloseHandle", WlanCloseHandle);

        let mut negotiated = 0u32;
        let mut handle: *mut c_void = std::ptr::null_mut();
        let status = unsafe { open(2, std::ptr::null(), &mut negotiated, &mut handle) };
        if status != 0 {
            bail!("WlanOpenHandle={status}");
        }
        let source_wide: Vec<u16> = source.encode_utf16().chain(Some(0)).collect();
        let name_wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let mut list: *mut c_void = std::ptr::null_mut();
        let result = (|| -> Result<String> {
            let status = unsafe { enumerate(handle, std::ptr::null(), &mut list) };
            if status != 0 {
                bail!("WlanEnumInterfaces={status}");
            }
            let count = unsafe { *(list as *const u32) } as usize;
            if count == 0 {
                bail!("WlanEnumInterfaces returned no wireless interface");
            }
            let mut errors = Vec::new();
            let mut verified = 0usize;
            for index in 0..count {
                let guid = unsafe {
                    (list as *const u8)
                        .add(WLAN_INTERFACE_LIST_HEADER + index * WLAN_INTERFACE_INFO_SIZE)
                };
                let mut reason = 0u32;
                let status = unsafe {
                    set_profile(
                        handle,
                        guid,
                        0,
                        PCWSTR(source_wide.as_ptr()),
                        PCWSTR::null(),
                        BOOL(1),
                        std::ptr::null(),
                        &mut reason,
                    )
                };
                if status != 0 {
                    errors.push(format!("set={status}/reason={reason}"));
                    continue;
                }
                let mut returned = PWSTR::null();
                let mut flags = 0u32;
                let mut access = 0u32;
                let status = unsafe {
                    get_profile(
                        handle,
                        guid,
                        PCWSTR(name_wide.as_ptr()),
                        std::ptr::null(),
                        &mut returned,
                        &mut flags,
                        &mut access,
                    )
                };
                if status != 0 || returned.is_null() {
                    errors.push(format!("readback={status}"));
                    continue;
                }
                let actual = unsafe { returned.to_string() }.unwrap_or_default();
                unsafe { free(returned.0 as *const c_void) };
                if wlan_profile_name(&actual).as_deref() != Some(name.as_str()) {
                    errors.push("readback-name-mismatch".to_owned());
                    continue;
                }
                verified += 1;
            }
            if verified == 0 {
                bail!(
                    "no interface accepted and read back the profile; {}",
                    errors.join(",")
                );
            }
            Ok(format!("verified interfaces={verified}"))
        })();
        unsafe {
            if !list.is_null() {
                free(list);
            }
            close(handle, std::ptr::null());
        }
        result
    }

    fn import_wifi_profile(log: &Log, path: &Path) {
        if !path.is_file() {
            return;
        }
        log.line("Wi-Fi profile import: starting");
        let mut last_error = String::new();
        for attempt in 1..=12 {
            match import_wifi_once(path) {
                Ok(result) => {
                    log.line(&format!("Wi-Fi profile import: {result}"));
                    return;
                }
                Err(error) => {
                    last_error = format!("{error:#}");
                    if attempt < 12 {
                        std::thread::sleep(Duration::from_secs(5));
                    }
                }
            }
        }
        log.line(&format!(
            "Wi-Fi profile import: warning failed after bounded retries: {last_error}; remaining first-logon work continues"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_and_rejects_other_schemas() {
        let config = FirstLogonConfig {
            schema: CONFIG_SCHEMA,
            software_plan: serde_json::json!([{"id": "7zip"}]),
            automation_shutdown_on_terminal: true,
            personal_restore_session_id: "0123456789abcdef0123456789abcdef".into(),
            temporary_oobe_account_hex: String::new(),
            builtin_administrator_name_hex: String::new(),
        };
        let bytes = config.to_bytes().unwrap();
        assert_eq!(FirstLogonConfig::from_bytes(&bytes).unwrap(), config);
        let mut other = config.clone();
        other.schema = 99;
        assert!(FirstLogonConfig::from_bytes(&other.to_bytes().unwrap()).is_err());
    }

    #[test]
    fn installer_arguments_keep_start_process_semantics() {
        let placeholder = crate::software_install::FIRST_LOGON_INSTALLER_ARGUMENT_PLACEHOLDER;
        assert_eq!(installer_argument("/S", r"C:\x\a.exe"), "/S");
        assert_eq!(
            installer_argument(r"/D=C:\Program Files\App", r"C:\x\a.exe"),
            r"/D=C:\Program Files\App"
        );
        assert_eq!(
            installer_argument(placeholder, r"C:\x\a.msi"),
            r"C:\x\a.msi"
        );
        assert_eq!(
            installer_argument(placeholder, r"C:\x y\a.msi"),
            r#""C:\x y\a.msi""#
        );
    }

    #[test]
    fn wlan_profile_name_reads_the_top_level_name() {
        let xml = "<?xml version=\"1.0\"?><WLANProfile xmlns=\"x\"><name>Cafe &amp; Bar</name><SSIDConfig><SSID><name>other</name></SSID></SSIDConfig></WLANProfile>";
        assert_eq!(wlan_profile_name(xml).as_deref(), Some("Cafe & Bar"));
        assert_eq!(
            wlan_profile_name("<WLANProfile><name> </name></WLANProfile>"),
            None
        );
    }
}
