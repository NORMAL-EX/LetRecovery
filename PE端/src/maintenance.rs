//! Authenticated persistent PE payload cleanup and session-scoped driver export paths.
use crate::core;
use anyhow::Context;

fn validate_persistent_pe_payload(path: &std::path::Path, extension: &str) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("PE payload path has no parent"))?;
    let parent_name = parent
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("PE payload parent name is invalid"))?;
    if !path.is_absolute() || !parent_name.eq_ignore_ascii_case(lr_core::branding::PE_DIR_NAME) {
        anyhow::bail!("PE payload path is outside the persistent PE directory");
    }
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("PE payload filename is not valid Unicode"))?;
    if !name.starts_with("boot-") || !name.ends_with(extension) {
        anyhow::bail!("PE payload filename is not session-scoped");
    }
    Ok(())
}

#[cfg(test)]
fn persistent_pe_payloads_from_journal(contents: &str) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let lines: Vec<&str> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        anyhow::bail!("active PE BCD journal is empty");
    }
    if lines.len() == 2
        && lines
            .iter()
            .all(|line| line.starts_with('{') && line.ends_with('}'))
    {
        return Ok(vec![
            std::path::PathBuf::from(r"C:\LetRecovery_PE\boot.wim"),
            std::path::PathBuf::from(r"C:\LetRecovery_PE\boot.sdi"),
        ]);
    }
    let mut payloads = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 5 || fields[0] != "LRPE2" {
            anyhow::bail!("invalid PE BCD journal record");
        }
        let wim = std::path::PathBuf::from(fields[3]);
        let sdi = std::path::PathBuf::from(fields[4]);
        validate_persistent_pe_payload(&wim, ".wim")?;
        validate_persistent_pe_payload(&sdi, ".sdi")?;
        payloads.push(wim);
        payloads.push(sdi);
    }
    Ok(payloads)
}

fn remove_persistent_payload(path: &std::path::Path) -> anyhow::Result<()> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("inspect persistent PE payload {}", path.display()));
        }
    };
    #[cfg(windows)]
    let is_reparse = {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x0000_0400 != 0
    };
    #[cfg(not(windows))]
    let is_reparse = metadata.file_type().is_symlink();
    if is_reparse {
        anyhow::bail!(
            "refusing to remove a linked persistent PE payload: {}",
            path.display()
        );
    }
    std::fs::remove_file(path)
        .with_context(|| format!("remove persistent PE payload {}", path.display()))?;
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            log::info!("已删除持久 PE 会话载荷: {}", path.display());
            Ok(())
        }
        Err(error) => Err(error)
            .with_context(|| format!("read back persistent PE payload {}", path.display())),
        Ok(_) => anyhow::bail!(
            "persistent PE payload still exists after removal: {}",
            path.display()
        ),
    }
}

#[cfg(windows)]
fn lock_persistent_pe_root(path: &std::path::Path) -> anyhow::Result<std::fs::File> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::MetadataExt;
    use std::os::windows::io::FromRawHandle;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };

    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )
    }
    .context("open persistent PE root without delete sharing")?;
    let file = unsafe { std::fs::File::from_raw_handle(handle.0) };
    let metadata = file
        .metadata()
        .context("inspect locked persistent PE root")?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        anyhow::bail!("persistent PE root is a reparse point or not a directory");
    }
    Ok(file)
}

#[cfg(not(windows))]
fn lock_persistent_pe_root(path: &std::path::Path) -> anyhow::Result<std::fs::File> {
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        anyhow::bail!("persistent PE root is a symlink or not a directory");
    }
    Ok(std::fs::File::open(path)?)
}

const MAX_PERSISTENT_JOURNAL_BYTES: u64 = 256 * 1024;

struct LockedPersistentJournal {
    file: std::fs::File,
    contents: String,
}

impl LockedPersistentJournal {
    fn verify_unchanged(&mut self) -> anyhow::Result<()> {
        use std::io::{Read, Seek};

        let length = self.file.metadata()?.len();
        if length > MAX_PERSISTENT_JOURNAL_BYTES {
            anyhow::bail!("persistent PE journal grew beyond its bounded size");
        }
        self.file.rewind()?;
        let mut bytes = Vec::with_capacity(length as usize);
        self.file
            .by_ref()
            .take(MAX_PERSISTENT_JOURNAL_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PERSISTENT_JOURNAL_BYTES
            || bytes.as_slice() != self.contents.as_bytes()
        {
            anyhow::bail!("persistent PE journal changed after authentication");
        }
        Ok(())
    }
}

fn read_persistent_journal(
    path: &std::path::Path,
) -> anyhow::Result<Option<LockedPersistentJournal>> {
    use std::io::Read;

    #[cfg(windows)]
    let mut file = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Foundation::GENERIC_READ;
        use windows::Win32::Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ};

        match std::fs::OpenOptions::new()
            .read(true)
            .access_mode(GENERIC_READ.0)
            // Keep the exact journal object stable while matching and deleting only this session's
            // BCD/payload objects. Denying write/delete sharing avoids a path reopen race.
            .share_mode(FILE_SHARE_READ.0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).with_context(|| format!("open {}", path.display())),
        }
    };
    #[cfg(not(windows))]
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("open {}", path.display())),
    };
    let metadata = file
        .metadata()
        .with_context(|| format!("inspect locked {}", path.display()))?;
    #[cfg(windows)]
    let is_reparse = {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x0000_0400 != 0
    };
    #[cfg(not(windows))]
    let is_reparse = metadata.file_type().is_symlink();
    if !metadata.is_file() || is_reparse {
        anyhow::bail!(
            "persistent PE journal is not a regular file: {}",
            path.display()
        );
    }
    if metadata.len() > MAX_PERSISTENT_JOURNAL_BYTES {
        anyhow::bail!("persistent PE journal exceeds its bounded size");
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.by_ref()
        .take(MAX_PERSISTENT_JOURNAL_BYTES + 1)
        .read_to_end(&mut bytes)
        .with_context(|| format!("read locked persistent PE journal {}", path.display()))?;
    if bytes.len() as u64 > MAX_PERSISTENT_JOURNAL_BYTES {
        anyhow::bail!("persistent PE journal exceeds its bounded size");
    }
    let contents = String::from_utf8(bytes)
        .with_context(|| format!("decode persistent PE journal {}", path.display()))?;
    Ok(Some(LockedPersistentJournal { file, contents }))
}

#[cfg(test)]
fn merge_persistent_pe_payload_journals(
    active: Option<&str>,
    pending: Option<&str>,
) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let mut payloads = Vec::new();
    for (role, contents) in [("active", active), ("pending", pending)] {
        if let Some(contents) = contents {
            if role == "pending"
                && (contents
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count()
                    != 1
                    || !contents.trim().starts_with("LRPE2\t"))
            {
                anyhow::bail!("pending PE BCD journal must contain exactly one LRPE2 record");
            }
            let parsed = persistent_pe_payloads_from_journal(contents)
                .with_context(|| format!("parse {role} PE BCD journal"))?;
            if role == "pending" && parsed.len() != 2 {
                anyhow::bail!("pending PE BCD journal must contain exactly one LRPE2 record");
            }
            for path in parsed {
                if !payloads.iter().any(|existing: &std::path::PathBuf| {
                    existing
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&path.to_string_lossy())
                }) {
                    payloads.push(path);
                }
            }
        }
    }
    Ok(payloads)
}

#[derive(Clone, Debug)]
struct TrustedPersistentPeRecord {
    ramdisk_guid: String,
    loader_guid: String,
    session_id: String,
    wim_name: String,
    sdi_name: String,
    root_identity: lr_core::install_handoff::CanonicalInstallTargetV2,
    purpose: lr_core::handoff_auth::HandoffPurpose,
    capsule_sha256: [u8; 32],
}

fn parse_trusted_persistent_pe_record(line: &str) -> anyhow::Result<TrustedPersistentPeRecord> {
    let fields = line.split('\t').collect::<Vec<_>>();
    if fields.len() != 14 || fields[0] != "LRPE4" {
        anyhow::bail!("not an LRPE4 persistent PE journal record");
    }
    let session_id = fields[5];
    lr_core::handoff_auth::validate_session_id(session_id).context("invalid LRPE4 SessionId")?;
    let wim = std::path::PathBuf::from(fields[3]);
    let sdi = std::path::PathBuf::from(fields[4]);
    validate_persistent_pe_payload(&wim, ".wim")?;
    validate_persistent_pe_payload(&sdi, ".sdi")?;
    let identity = lr_core::install_handoff::canonical_target_from_fields(
        Some(lr_core::install_handoff::CANONICAL_TARGET_VERSION),
        Some(fields[6]),
        Some(fields[7].parse().context("parse LRPE4 root offset")?),
        Some(fields[8].parse().context("parse LRPE4 root length")?),
        Some(fields[9]),
        Some(fields[10]),
        (fields[11] != "none").then_some(fields[11]),
    )?
    .context("LRPE4 root identity is absent")?;
    Ok(TrustedPersistentPeRecord {
        ramdisk_guid: fields[1].to_string(),
        loader_guid: fields[2].to_string(),
        session_id: session_id.to_string(),
        wim_name: wim
            .file_name()
            .and_then(|value| value.to_str())
            .context("LRPE4 WIM filename is invalid")?
            .to_string(),
        sdi_name: sdi
            .file_name()
            .and_then(|value| value.to_str())
            .context("LRPE4 SDI filename is invalid")?
            .to_string(),
        root_identity: identity,
        purpose: lr_core::handoff_auth::HandoffPurpose::parse(fields[12])?,
        capsule_sha256: lr_core::install_handoff::decode_hex_array::<32>(
            fields[13],
            "LRPE4 capsule SHA-256",
        )?,
    })
}

fn rewrite_persistent_journal_without_line(
    root: &std::path::Path,
    journal: &std::path::Path,
    original: &str,
    removed_line: &str,
) -> anyhow::Result<()> {
    let remaining = original
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && *line != removed_line)
        .collect::<Vec<_>>();
    if remaining.is_empty() {
        remove_persistent_payload(journal)?;
        return Ok(());
    }
    let bytes = format!("{}\r\n", remaining.join("\r\n")).into_bytes();
    let temporary = lr_core::scoped_temp_file::ScopedTempFile::create_in(
        root,
        "pe-journal-cleanup",
        "tmp",
        &bytes,
    )?;
    temporary.persist_replace(journal)?;
    let actual = std::fs::read(journal)?;
    if actual != bytes {
        anyhow::bail!("persistent PE journal readback mismatch after exact cleanup");
    }
    Ok(())
}

fn persistent_record_matches_running(
    record: &TrustedPersistentPeRecord,
    session_id: &str,
    purpose: lr_core::handoff_auth::HandoffPurpose,
    capsule_sha256: &[u8; 32],
) -> bool {
    record.session_id == session_id
        && record.purpose == purpose
        && record.capsule_sha256 == *capsule_sha256
}

fn persistent_pe_root_for_volume(volume_guid_root: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(volume_guid_root).join(lr_core::branding::PE_DIR_NAME)
}

fn remove_empty_private_pe_root(root: &std::path::Path) -> anyhow::Result<bool> {
    if std::fs::read_dir(root)?.next().is_some() {
        return Ok(false);
    }
    match std::fs::remove_dir(root) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(error) => {
            return Err(error).with_context(|| {
                format!("remove empty private PE payload root {}", root.display())
            });
        }
    }
    match std::fs::symlink_metadata(root) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error)
            .with_context(|| format!("read back private PE payload root {}", root.display())),
        Ok(_) => anyhow::bail!(
            "private PE payload root still exists after exact removal: {}",
            root.display()
        ),
    }
}

pub(crate) fn cleanup_persistent_pe_boot_payload(
    authenticated_handoff: &core::config::AuthenticatedOperationGuard,
) -> anyhow::Result<()> {
    authenticated_handoff.verify_unchanged()?;
    let session_id = authenticated_handoff.session_id();
    let purpose = authenticated_handoff.purpose();
    let capsule_sha256 = authenticated_handoff.capsule_sha256()?;
    let mut matches = Vec::new();
    for volume_root in lr_core::windows_storage::volume_guid_paths()? {
        let root = persistent_pe_root_for_volume(&volume_root);
        if !root.is_dir() {
            continue;
        }
        for name in ["pe_guid.txt", "pe_pending.txt"] {
            let journal = root.join(name);
            let Ok(Some(locked_journal)) = read_persistent_journal(&journal) else {
                // Unreadable, linked, non-file or malformed same-name journals cannot match the
                // complete authenticated tuple. Ignore them so they cannot hide a valid record on
                // another current volume; zero exact matches remains a failure below.
                continue;
            };
            let lines = locked_journal
                .contents
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>();
            let mut journal_matches = Vec::new();
            for line in &lines {
                if !line.starts_with("LRPE4\t") {
                    continue;
                }
                if line.split('\t').nth(5) != Some(session_id) {
                    continue;
                }
                let Ok(record) = parse_trusted_persistent_pe_record(line) else {
                    // A same-name stale, truncated or otherwise malformed journal is environment
                    // noise. It cannot match the complete authenticated tuple and must not hide a
                    // valid record on another volume.
                    continue;
                };
                if !persistent_record_matches_running(&record, session_id, purpose, &capsule_sha256)
                {
                    continue;
                }
                if name == "pe_pending.txt" && lines.len() != 1 {
                    continue;
                }
                // This journal authorizes only deletion of this session's bounded BCD objects and
                // private payload filenames. The running private WIM already supplies the exact
                // SessionId, purpose and capsule digest. Requiring the normal-Windows disk GUID,
                // layout digest, disk number or historical extent to match again provides no
                // additional authenticity, but can falsely block cleanup after legitimate WinPE
                // enumeration or topology changes. Keep root_identity parseable for journal
                // compatibility/diagnostics; never use it as a cross-reboot gate.
                journal_matches.push(((*line).to_string(), record));
            }
            if journal_matches.len() > 1 {
                anyhow::bail!(
                    "expected exactly one stable/session-bound LRPE4 journal, found multiple exact records in {}",
                    journal.display()
                );
            }
            if let Some((line, record)) = journal_matches.pop() {
                matches.push((root.clone(), journal, line, record, locked_journal));
            }
        }
    }
    if matches.len() != 1 {
        anyhow::bail!(
            "expected exactly one stable/session-bound LRPE4 journal, found {}",
            matches.len()
        );
    }
    let (root, journal, line, record, mut locked_journal) = matches.pop().unwrap();
    let root_lock = lock_persistent_pe_root(&root)?;
    locked_journal.verify_unchanged()?;
    log::info!(
        "[PE HANDOFF] matched LRPE4 by current session/purpose/capsule; historical root geometry is diagnostic only: offset={} length={} style={:?}",
        record.root_identity.partition_offset_bytes,
        record.root_identity.partition_length_bytes,
        record.root_identity.style
    );
    crate::core::bcdedit::BootManager::new()
        .delete_trusted_pe_boot_objects(&record.loader_guid, &record.ramdisk_guid)?;
    remove_persistent_payload(&root.join(&record.wim_name))?;
    remove_persistent_payload(&root.join(&record.sdi_name))?;
    // Keep the exact ordinary, non-reparse journal object locked until every operation it
    // authorizes has completed. The protected root remains locked while the handle is released and
    // the journal is atomically rewritten without this one exact record.
    locked_journal.verify_unchanged()?;
    let contents = locked_journal.contents.clone();
    drop(locked_journal);
    rewrite_persistent_journal_without_line(&root, &journal, &contents, &line)?;
    if journal.exists()
        && std::fs::read_to_string(journal)?
            .lines()
            .any(|candidate| candidate.trim() == line)
    {
        anyhow::bail!("trusted LRPE4 journal record remains after cleanup");
    }
    drop(root_lock);
    if remove_empty_private_pe_root(&root)? {
        // This directory is not a mounted image; it is the private on-disk RAM-boot payload root.
        // Remove only the now-empty exact directory (never recursively) so a subsequent system
        // backup cannot archive a product-generated placeholder.
        log::info!(
            "[PE HANDOFF] removed empty private PE payload root: {}",
            root.display()
        );
    } else {
        log::warn!(
            "[PE HANDOFF] private PE payload root still contains unrelated entries and was retained: {}",
            root.display()
        );
    }
    Ok(())
}

pub(crate) fn save_only_driver_destination(
    target_partition: &str,
    session_id: &str,
) -> anyhow::Result<std::path::PathBuf> {
    let token = session_id.trim().trim_matches(['{', '}']);
    if token.is_empty()
        || token.len() > 64
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        anyhow::bail!("SaveOnly requires a valid non-empty installation SessionId");
    }
    Ok(std::path::PathBuf::from(format!(
        "{}\\LetRecovery_Drivers\\session-{}",
        target_partition,
        token.to_ascii_lowercase()
    )))
}

#[cfg(test)]
mod persistent_payload_tests {
    use super::*;
    #[test]
    fn private_pe_root_is_removed_only_when_empty() {
        let workspace = lr_core::scoped_temp_file::ScopedTempDir::create_in(
            &std::env::temp_dir(),
            "pe-root-cleanup-test",
        )
        .unwrap();
        let empty = workspace.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        assert!(remove_empty_private_pe_root(&empty).unwrap());
        assert!(!empty.exists());

        let occupied = workspace.path().join("occupied");
        std::fs::create_dir(&occupied).unwrap();
        std::fs::write(occupied.join("foreign.bin"), b"keep").unwrap();
        assert!(!remove_empty_private_pe_root(&occupied).unwrap());
        assert_eq!(
            std::fs::read(occupied.join("foreign.bin")).unwrap(),
            b"keep"
        );
    }

    #[test]
    fn lrpe4_parser_preserves_session_guids_stable_root_and_capsule_binding() {
        let record = parse_trusted_persistent_pe_record(concat!(
            "LRPE4\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\LetRecovery_PE\\boot-session.wim\t",
            "C:\\LetRecovery_PE\\boot-session.sdi\t",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\t",
            "1111111111111111111111111111111111111111111111111111111111111111\t",
            "1048576\t8000000\tGPT\t33333333333333333333333333333333\t",
            "2222222222222222222222222222222222222222222222222222222222222222\t",
            "install\t4444444444444444444444444444444444444444444444444444444444444444"
        ))
        .unwrap();
        assert_eq!(record.session_id, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert_eq!(record.wim_name, "boot-session.wim");
        assert_eq!(record.root_identity.partition_offset_bytes, 1_048_576);
        assert_eq!(
            record.purpose,
            lr_core::handoff_auth::HandoffPurpose::Install
        );
        assert_eq!(record.capsule_sha256, [0x44; 32]);
    }

    #[test]
    fn lrpe4_parser_accepts_private_payload_on_non_c_system_volume() {
        let record = parse_trusted_persistent_pe_record(concat!(
            "LRPE4\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "D:\\LetRecovery_PE\\boot-session.wim\t",
            "D:\\LetRecovery_PE\\boot-session.sdi\t",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\t",
            "1111111111111111111111111111111111111111111111111111111111111111\t",
            "1048576\t8000000\tGPT\t33333333333333333333333333333333\t",
            "2222222222222222222222222222222222222222222222222222222222222222\t",
            "backup\t4444444444444444444444444444444444444444444444444444444444444444"
        ))
        .unwrap();
        assert_eq!(record.wim_name, "boot-session.wim");
        assert_eq!(record.sdi_name, "boot-session.sdi");
        assert_eq!(
            record.purpose,
            lr_core::handoff_auth::HandoffPurpose::Backup
        );
    }

    #[test]
    fn persistent_cleanup_binding_ignores_historical_disk_inventory() {
        let record = parse_trusted_persistent_pe_record(concat!(
            "LRPE4\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\LetRecovery_PE\\boot-session.wim\t",
            "C:\\LetRecovery_PE\\boot-session.sdi\t",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\t",
            // Deliberately unrelated historical disk/layout values. They remain parseable for
            // journal compatibility but are not part of the running-session match.
            "9999999999999999999999999999999999999999999999999999999999999999\t",
            "4608\t8000512\tGPT\t33333333333333333333333333333333\t",
            "2222222222222222222222222222222222222222222222222222222222222222\t",
            "install\t4444444444444444444444444444444444444444444444444444444444444444"
        ))
        .unwrap();
        assert!(persistent_record_matches_running(
            &record,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            lr_core::handoff_auth::HandoffPurpose::Install,
            &[0x44; 32],
        ));
        assert!(!persistent_record_matches_running(
            &record,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            lr_core::handoff_auth::HandoffPurpose::Install,
            &[0x44; 32],
        ));
        assert!(!persistent_record_matches_running(
            &record,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            lr_core::handoff_auth::HandoffPurpose::Install,
            &[0x55; 32],
        ));
    }

    #[test]
    fn persistent_cleanup_scans_a_volume_guid_root_without_a_drive_letter() {
        assert_eq!(
            persistent_pe_root_for_volume(r"\\?\Volume{12345678-1234-1234-1234-123456789abc}\"),
            std::path::PathBuf::from(
                r"\\?\Volume{12345678-1234-1234-1234-123456789abc}\LetRecovery_PE"
            )
        );
    }

    #[test]
    fn lrpe2_journal_resolves_only_session_scoped_payloads() {
        let payloads = persistent_pe_payloads_from_journal(concat!(
            "LRPE2\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\LetRecovery_PE\\boot-session.wim\t",
            "C:\\LetRecovery_PE\\boot-session.sdi\r\n"
        ))
        .unwrap();
        assert_eq!(payloads.len(), 2);
        assert!(payloads[0].ends_with("boot-session.wim"));
        assert!(payloads[1].ends_with("boot-session.sdi"));
    }

    #[test]
    fn persistent_payload_journal_rejects_empty_and_escaped_paths() {
        assert!(persistent_pe_payloads_from_journal("").is_err());
        assert!(persistent_pe_payloads_from_journal(concat!(
            "LRPE2\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\Windows\\boot-session.wim\t",
            "C:\\LetRecovery_PE\\boot-session.sdi\r\n"
        ))
        .is_err());
    }

    #[test]
    fn pending_only_crash_window_still_resolves_session_payloads() {
        let pending = concat!(
            "LRPE2\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\LetRecovery_PE\\boot-pending.wim\t",
            "C:\\LetRecovery_PE\\boot-pending.sdi\r\n"
        );

        let payloads = merge_persistent_pe_payload_journals(None, Some(pending)).unwrap();

        assert_eq!(payloads.len(), 2);
        assert!(payloads[0].ends_with("boot-pending.wim"));
        assert!(payloads[1].ends_with("boot-pending.sdi"));
    }

    #[test]
    fn pending_journal_rejects_multiple_or_legacy_records() {
        let record = concat!(
            "LRPE2\t{11111111-1111-1111-1111-111111111111}\t",
            "{22222222-2222-2222-2222-222222222222}\t",
            "C:\\LetRecovery_PE\\boot-pending.wim\t",
            "C:\\LetRecovery_PE\\boot-pending.sdi\r\n"
        );
        assert!(
            merge_persistent_pe_payload_journals(None, Some(&format!("{record}{record}"))).is_err()
        );
        assert!(merge_persistent_pe_payload_journals(
            None,
            Some("{11111111-1111-1111-1111-111111111111}\r\n{22222222-2222-2222-2222-222222222222}\r\n")
        )
        .is_err());
    }

    #[test]
    fn save_only_destination_is_session_scoped_and_rejects_path_syntax() {
        let destination =
            save_only_driver_destination("C:", "{11111111-1111-1111-1111-111111111111}").unwrap();
        assert!(destination
            .ends_with("LetRecovery_Drivers\\session-11111111-1111-1111-1111-111111111111"));
        assert!(save_only_driver_destination("C:", "../escape").is_err());
        assert!(save_only_driver_destination("C:", "").is_err());
    }
}
