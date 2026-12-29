use super::*;

#[cfg(windows)]
fn metadata_is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
}

#[cfg(not(windows))]
fn metadata_is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

pub(super) fn cleanup_target_private_pe_residue(target_partition: &str) -> anyhow::Result<usize> {
    let drive = target_partition.trim().trim_end_matches(['\\', '/']);
    if drive.len() != 2 || !drive.as_bytes()[0].is_ascii_alphabetic() || drive.as_bytes()[1] != b':'
    {
        anyhow::bail!("invalid target partition before private PE cleanup");
    }
    let root = std::path::PathBuf::from(format!(r"{drive}\{}", lr_core::branding::PE_DIR_NAME));
    cleanup_private_pe_residue_root(&root)
}

pub(super) fn cleanup_private_pe_residue_root(root: &std::path::Path) -> anyhow::Result<usize> {
    use anyhow::Context as _;

    let root_metadata = match std::fs::symlink_metadata(root) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error).context("inspect stale target PE directory"),
    };
    if !root_metadata.is_dir() || metadata_is_reparse_point(&root_metadata) {
        anyhow::bail!(
            "target private PE residue is not an ordinary directory: {}",
            root.display()
        );
    }

    let mut removed = 0usize;
    let mut retained = Vec::new();
    for entry in std::fs::read_dir(root).context("enumerate stale target PE directory")? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            retained.push(entry.file_name().to_string_lossy().into_owned());
            continue;
        };
        // handoff-*：旧系统上正常端交接用的临时文件，可能含 BitLocker 恢复密钥或账户密码，
        // 正常端在重启前来不及删除。它们只属于 LetRecovery，不能当成“非任务文件”留在新系统上。
        let handoff_secret = name.to_ascii_lowercase().starts_with("handoff-");
        let product_file = matches!(name.as_str(), "pe_guid.txt" | "pe_pending.txt")
            || handoff_secret
            || lr_core::handoff_auth::is_orphaned_private_pe_file_name(&name);
        if !product_file {
            retained.push(name);
            continue;
        }
        if handoff_secret {
            let path = entry.path();
            if let Ok(metadata) = std::fs::symlink_metadata(&path) {
                if metadata.is_file() && !metadata_is_reparse_point(&metadata) {
                    if let Ok(mut file) = std::fs::OpenOptions::new().write(true).open(&path) {
                        use std::io::Write;
                        let _ = file.write_all(&vec![0u8; metadata.len().min(1 << 20) as usize]);
                        let _ = file.sync_all();
                    }
                }
            }
        }
        let path = entry.path();
        let metadata = std::fs::symlink_metadata(&path)
            .with_context(|| format!("inspect stale target PE artifact {}", path.display()))?;
        if !metadata.is_file() || metadata_is_reparse_point(&metadata) {
            anyhow::bail!(
                "refusing to remove linked or non-file target PE artifact: {}",
                path.display()
            );
        }
        std::fs::remove_file(&path)
            .with_context(|| format!("remove stale target PE artifact {}", path.display()))?;
        match std::fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
            Ok(_) => anyhow::bail!(
                "target PE artifact remains after removal: {}",
                path.display()
            ),
        }
        removed += 1;
    }
    if std::fs::read_dir(root)?.next().is_none() {
        std::fs::remove_dir(root).context("remove empty stale target PE directory")?;
    } else if !retained.is_empty() {
        retained.sort();
        retained.truncate(8);
        log::warn!(
            "[PE INSTALL] 目标的 LetRecovery_PE 中含非任务文件，已保留: {}",
            retained.join(", ")
        );
    }
    if removed != 0 {
        log::info!(
            "[PE INSTALL] 已清理目标上次任务遗留的私有 PE 文件: count={} root={}",
            removed,
            root.display()
        );
    }
    Ok(removed)
}

pub(super) fn stage_authenticated_preinstalled_software(
    target_partition: &str,
    packages: &[lr_core::software_install::SelectedSoftwarePackage],
    artifacts: &[std::path::PathBuf],
) -> anyhow::Result<()> {
    if packages.is_empty() {
        if !artifacts.is_empty() {
            anyhow::bail!(
                "preinstalled-software artifacts exist without an authenticated selection"
            );
        }
        return Ok(());
    }
    if artifacts.len() != packages.len() {
        anyhow::bail!("preinstalled-software artifact count changed after authentication");
    }
    let source_directory = artifacts
        .first()
        .and_then(|path| path.parent())
        .ok_or_else(|| anyhow::anyhow!("preinstalled-software source directory is missing"))?;
    if artifacts
        .iter()
        .any(|path| path.parent() != Some(source_directory))
    {
        anyhow::bail!("preinstalled-software artifacts do not share one authenticated directory");
    }
    let target_root = std::path::PathBuf::from(format!(
        "{}\\",
        target_partition.trim_end_matches(['\\', '/'])
    ));
    let destination = target_root
        .join("LetRecovery_Scripts")
        .join(lr_core::software_install::STAGING_DIRECTORY_NAME);
    if destination.exists() {
        anyhow::bail!(
            "preinstalled-software destination already exists: {}",
            destination.display()
        );
    }
    let copied = lr_core::windows_file_copy::copy_tree_verified(source_directory, &destination)?;
    if copied != packages.len() {
        anyhow::bail!(
            "preinstalled-software copy count mismatch: expected {}, copied {}",
            packages.len(),
            copied
        );
    }
    log::info!(
        "[PREINSTALLED_SOFTWARE] status=staged count={} destination={}",
        copied,
        destination.display()
    );
    Ok(())
}

/// Directory on the formatted target that receives an image rebuilt from scattered raw chunks.
const REASSEMBLY_DIRECTORY: &str = "LetRecovery_Reassembly";

pub(super) fn reassembled_image_path(
    target_partition: &str,
    image_path: &str,
) -> std::path::PathBuf {
    let file_name = std::path::Path::new(image_path)
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_else(|| std::ffi::OsString::from("install.image"));
    std::path::PathBuf::from(format!(
        "{}\\{}",
        target_partition.trim_end_matches(['\\', '/']),
        REASSEMBLY_DIRECTORY
    ))
    .join(file_name)
}

/// Concatenate the authenticated raw chunks in manifest order onto the formatted target and
/// prove that the result has exactly the length and SHA-256 bound in the authenticated config.
pub(super) fn reassemble_chunked_image(
    task: &crate::core::config::AuthenticatedOperationTask,
    target_partition: &str,
    config: &crate::core::config::InstallConfig,
    tx: &Sender<WorkerMessage>,
) -> anyhow::Result<std::path::PathBuf> {
    use anyhow::Context as _;

    let chunks = task.install_image_chunk_paths()?;
    if chunks.is_empty() {
        anyhow::bail!("认证清单中没有镜像分块");
    }
    let destination = reassembled_image_path(target_partition, &config.image_path);
    let directory = destination
        .parent()
        .context("拼回路径没有父目录")?
        .to_path_buf();
    if directory.exists() {
        std::fs::remove_dir_all(&directory)
            .with_context(|| format!("清理旧的拼回目录 {}", directory.display()))?;
    }
    std::fs::create_dir_all(&directory)
        .with_context(|| format!("创建拼回目录 {}", directory.display()))?;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .with_context(|| format!("创建拼回的镜像 {}", destination.display()))?;
    let total = config.image_chunked_length.max(1);
    let mut last_percentage = u8::MAX;
    let (length, sha256) = lr_core::hash::concatenate_files_and_sha256(
        &chunks,
        std::io::BufWriter::with_capacity(4 << 20, &file),
        |done| {
            let percentage = (done.saturating_mul(100) / total).min(100) as u8;
            if percentage != last_percentage {
                last_percentage = percentage;
                let _ = tx.send(WorkerMessage::SetProgress(percentage));
            }
            Ok(())
        },
    )
    .with_context(|| format!("写入拼回的镜像 {}", destination.display()))?;
    file.sync_all().context("刷新拼回的镜像")?;
    drop(file);
    if length != config.image_chunked_length
        || !sha256.eq_ignore_ascii_case(config.image_chunked_sha256.trim())
    {
        let _ = std::fs::remove_dir_all(&directory);
        anyhow::bail!(
            "拼回的镜像与认证值不一致：长度 {} / {}，SHA-256 {} / {}",
            length,
            config.image_chunked_length,
            sha256,
            config.image_chunked_sha256
        );
    }
    Ok(destination)
}

/// After an in-place target staging install, the staged payload sits inside the new system's
/// `LetRecovery_Data`. Delete every entry except the handoff log directory; failures are only
/// logged because the new system is already complete.
pub(super) fn remove_in_place_payload(public_data_dir: &std::path::Path) {
    let entries = match std::fs::read_dir(public_data_dir) {
        Ok(entries) => entries,
        Err(error) => {
            log::warn!(
                "[SCATTER] 读取目标盘内暂存目录 {} 失败，暂存文件未清理: {error}",
                public_data_dir.display()
            );
            return;
        }
    };
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(lr_core::install_log_handoff::HANDOFF_LOG_DIRECTORY)
        {
            continue;
        }
        let path = entry.path();
        let result = match entry.file_type() {
            Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(&path),
            _ => std::fs::remove_file(&path),
        };
        match result {
            Ok(()) => log::info!("[SCATTER] 已删除目标盘内暂存条目 {}", path.display()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => log::warn!(
                "[SCATTER] 删除目标盘内暂存条目 {} 失败，可以在新系统中手动删除: {error}",
                path.display()
            ),
        }
    }
}

/// Remove the rebuilt image after the installation finished; failures are only logged.
pub(super) fn remove_reassembled_image(target_partition: &str) {
    let directory = std::path::PathBuf::from(format!(
        "{}\\{}",
        target_partition.trim_end_matches(['\\', '/']),
        REASSEMBLY_DIRECTORY
    ));
    match std::fs::remove_dir_all(&directory) {
        Ok(()) => log::info!(
            "[SCATTER] 已删除目标分区上拼回的镜像 {}",
            directory.display()
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::warn!(
            "[SCATTER] 删除拼回的镜像 {} 失败，可以在新系统中手动删除: {error}",
            directory.display()
        ),
    }
}
