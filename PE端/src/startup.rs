//! Startup prerequisites, authenticated language, best-effort volume unlock and maintenance.
use crate::{core, utils};
use anyhow::Context;

/// Loads a hardware-matched Intel VMD package into the running WinPE before any volume scan.
/// Drvload is the Microsoft-supported runtime path; this does not persist a driver in the PE WIM.
pub(super) fn load_matching_vmd_driver_into_running_pe() -> anyhow::Result<()> {
    let hardware_ids = lr_core::driver::list_present_hardware_ids()
        .map_err(|error| anyhow::anyhow!("present-device enumeration failed: {error}"))?;
    let packages = lr_core::storage_driver_match::select_builtin_storage_driver_packages(
        hardware_ids.iter().map(String::as_str),
    )
    .map_err(anyhow::Error::new)?;
    log::info!(
        "event=device.snapshot endpoint=pe source=vmd matched_packages={}",
        packages.len()
    );
    if packages.is_empty() {
        log::info!("[VMD/PE] no supported Intel VMD controller is present");
        return Ok(());
    }

    lr_core::driver_trust::ensure_pe_driver_signing_trust()
        .context("initialize WinPE trust before loading the matched VMD package")?;
    log::info!("[VMD/PE] PE driver signing trust is ready");

    let package_root = utils::path::get_exe_dir()
        .join("drivers")
        .join("storage_controller");
    for package in packages {
        let directory = package_root.join(package.directory_name());
        let verified = lr_core::storage_driver_match::verify_builtin_storage_driver_package(
            package, &directory,
        )?;
        let inf = verified.inf_path();

        let request = lr_core::command::CommandRequest::new("drvload.exe").arg(inf);
        match lr_core::command::execute_request(&lr_core::command::SystemCommandExecutor, &request)
        {
            Ok(outcome) if outcome.succeeded() => {
                log::info!("[VMD/PE] runtime VMD driver loaded: {}", inf.display());
            }
            Ok(outcome) => {
                let stdout = lr_core::encoding::decode_windows_console_output(outcome.stdout());
                let stderr = lr_core::encoding::decode_windows_console_output(outcome.stderr());
                let present = lr_core::driver::list_present_devices().map_err(|status_error| {
                    anyhow::anyhow!(
                        "drvload rejected {} (exit {:?}): stdout={} stderr={}; authoritative devnode status query also failed: {status_error}",
                        inf.display(),
                        outcome.exit_code(),
                        stdout.trim(),
                        stderr.trim()
                    )
                })?;
                let (usable, summary) = matched_vmd_controller_runtime_state(package, &present);
                if usable {
                    // DrvLoad returns a nonzero code when it has no driver to select, including an
                    // already-bound controller. The supported runtime fact is the current PnP
                    // devnode state: continue only when every exact generation-defining VMD node
                    // is already started and has no Configuration Manager problem.
                    log::warn!(
                        "[VMD/PE] drvload returned exit {:?}, but the exact matched controller is already operational; continuing: package={:?} state={} stdout={} stderr={}",
                        outcome.exit_code(),
                        package,
                        summary,
                        stdout.trim(),
                        stderr.trim()
                    );
                } else {
                    anyhow::bail!(
                        "drvload rejected {} (exit {:?}) and the matched VMD controller is not operational: state={} stdout={} stderr={}",
                        inf.display(),
                        outcome.exit_code(),
                        summary,
                        stdout.trim(),
                        stderr.trim()
                    );
                }
            }
            Err(error) => {
                anyhow::bail!("failed to start drvload for {}: {error}", inf.display());
            }
        }
    }
    Ok(())
}

pub(super) fn matched_vmd_controller_runtime_state(
    package: lr_core::storage_driver_match::BuiltInStorageDriverPackage,
    devices: &[lr_core::driver::PresentDeviceState],
) -> (bool, String) {
    let matched = devices
        .iter()
        .filter(|device| package.matches_hardware_ids(&device.hardware_ids))
        .collect::<Vec<_>>();
    let summary = if matched.is_empty() {
        "no matching present devnode".to_owned()
    } else {
        matched
            .iter()
            .map(|device| {
                format!(
                    "query_cr=0x{:08X} status=0x{:08X} problem={}",
                    device.status_query_cr,
                    device.devnode_status,
                    device
                        .problem_number
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "none".to_owned())
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    (
        !matched.is_empty()
            && matched
                .iter()
                .all(|device| device.is_started_without_problem()),
        summary,
    )
}

/// 探测界面语言：从（正常系统端随重启写入的）配置文件读取 Language 字段。
/// 找不到数据分区或配置时返回空串（即简体中文内置）。
pub(super) fn detect_ui_language(guard: &core::config::AuthenticatedOperationGuard) -> String {
    let Ok(text) = std::str::from_utf8(guard.exact_config_bytes()) else {
        return String::new();
    };
    let mut language = None;
    for line in text.lines() {
        let Some(value) = line.strip_prefix("Language=") else {
            continue;
        };
        if language.is_some()
            || value.len() > 32
            || !value
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            return String::new();
        }
        language = Some(value.to_owned());
    }
    language.unwrap_or_default()
}

pub(super) fn unlock_handoff_volumes_best_effort(
    guard: &core::config::AuthenticatedOperationGuard,
) -> anyhow::Result<(usize, usize)> {
    guard.verify_unchanged()?;
    let Some(secret) = guard.protected_bitlocker_secret_bytes() else {
        return Ok((0, 0));
    };
    let keys = lr_core::bl_passthrough::parse_keys(secret).map_err(anyhow::Error::msg)?;
    let mask = match lr_core::windows_storage::assigned_drive_letter_mask() {
        Ok(mask) => mask,
        Err(error) => {
            log::warn!("event=handoff.unlock_skipped reason=enumeration_failed cause={error}");
            return Ok((0, 0));
        }
    };
    let api = match lr_core::fveapi::FveApi::instance() {
        Ok(api) => api,
        Err(error) => {
            log::warn!("event=handoff.unlock_skipped reason=fve_unavailable cause={error}");
            guard.verify_unchanged()?;
            return Ok((0, 0));
        }
    };
    let mut attempted_volumes = 0usize;
    let mut unlocked_volumes = 0usize;
    for index in 0..26_u32 {
        if mask & (1_u32 << index) == 0 {
            continue;
        }
        let drive = format!("{}:", char::from(b'A' + index as u8));
        if !maintenance_volume_may_need_unlock(&drive) {
            continue;
        }
        attempted_volumes += 1;
        let handle = match api.open_volume(&drive) {
            Ok(handle) => handle,
            Err(error) => {
                log::warn!("event=handoff.volume_open_failed volume={drive} cause={error}");
                continue;
            }
        };
        let mut last_error = None;
        for key in keys.iter() {
            match handle.unlock_with_recovery_key(key) {
                Ok(()) => {
                    unlocked_volumes += 1;
                    last_error = None;
                    log::info!("event=handoff.volume_unlocked volume={drive}");
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        if let Some(error) = last_error {
            log::warn!("event=handoff.volume_unlock_failed volume={drive} cause={error}");
        }
    }
    guard.verify_unchanged()?;
    Ok((attempted_volumes, unlocked_volumes))
}

fn maintenance_volume_may_need_unlock(drive: &str) -> bool {
    use lr_core::fveapi::{FveApi, FveError, FveLockStatus};

    let Ok(api) = FveApi::instance() else {
        return true;
    };
    match api.get_status_by_path(drive) {
        Ok(info) => info.lock_status == FveLockStatus::Locked,
        Err(FveError::VolumeLocked | FveError::KeyRequired) => true,
        Err(FveError::NotEncrypted | FveError::NotBitLockerVolume | FveError::NotSupported) => {
            false
        }
        Err(_) => true,
    }
}

pub(super) fn remain_in_hidden_pe_maintenance() -> ! {
    log::info!("event=maintenance.ready window=hidden");
    loop {
        std::thread::park();
    }
}

pub(super) fn is_removed_pe_cli_invocation(args: &[String]) -> bool {
    args.len() == 2
        && matches!(
            args[1].to_ascii_lowercase().as_str(),
            "/peinstall" | "--pe-install" | "/pebackup" | "--pe-backup"
        )
}

/// 显示错误消息框
pub(super) fn show_error_message(message: &str) {
    #[cfg(feature = "ci-automation")]
    {
        log::error!("PE startup error: {message}");
        crate::finalize_ci_failure(message);
    }
    #[cfg(all(windows, not(feature = "ci-automation")))]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr::null_mut;

        let wide_message: Vec<u16> = OsStr::new(message)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let wide_title: Vec<u16> = OsStr::new("LetRecovery PE 错误")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            #[link(name = "user32")]
            extern "system" {
                fn MessageBoxW(
                    hwnd: *mut std::ffi::c_void,
                    text: *const u16,
                    caption: *const u16,
                    utype: u32,
                ) -> i32;
            }
            MessageBoxW(null_mut(), wide_message.as_ptr(), wide_title.as_ptr(), 0x10);
            // MB_ICONERROR
        }
    }

    #[cfg(all(not(windows), not(feature = "ci-automation")))]
    {
        log::error!("错误: {}", message);
    }
}
