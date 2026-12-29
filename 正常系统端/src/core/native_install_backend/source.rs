use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StagedImageSetKind {
    Single,
    Swm,
    Ghost,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct StagedImageSet {
    pub(super) kind: StagedImageSetKind,
    pub(super) main_name: String,
    pub(super) volumes: Vec<PathBuf>,
}

fn extension_is(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
}

fn strip_prefix_ascii_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    value
        .get(..prefix.len())
        .filter(|candidate| candidate.eq_ignore_ascii_case(prefix))?;
    value.get(prefix.len()..)
}

pub(super) fn enumerate_staged_image_set(source: &Path) -> Result<StagedImageSet, String> {
    // ImDisk/虚拟光驱等卷上 GetFinalPathNameByHandle 可能返回“函数不正确”，文件本身却能正常读取。
    // 规范化失败但文件确实存在时退回绝对路径继续，只有文件不存在才报错。
    let source = match std::fs::canonicalize(source) {
        Ok(path) => path,
        Err(error) => {
            let absolute = std::path::absolute(source).unwrap_or_else(|_| source.to_path_buf());
            if absolute.is_file() {
                log::warn!(
                    "[NATIVE INSTALL] canonicalize split image source failed ({error}); using {}",
                    absolute.display()
                );
                absolute
            } else {
                return Err(format!("canonicalize split image source: {error}"));
            }
        }
    };
    let source = source.as_path();
    let source_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "source image has no Unicode file name".to_string())?;
    if extension_is(source, "ghs") {
        return Err("select the primary .gho volume instead of a .ghs span".to_string());
    }
    if !extension_is(source, "swm") && !extension_is(source, "gho") {
        return Ok(StagedImageSet {
            kind: StagedImageSetKind::Single,
            main_name: source_name.to_string(),
            volumes: vec![source.to_path_buf()],
        });
    }

    let parent = source
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| "split image source has no parent directory".to_string())?;
    let stem = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .ok_or_else(|| "split image source has no Unicode stem".to_string())?;

    if extension_is(source, "swm") {
        let trimmed = stem.trim_end_matches(|value: char| value.is_ascii_digit());
        if trimmed.len() != stem.len()
            && !trimmed.is_empty()
            && parent.join(format!("{trimmed}.swm")).is_file()
        {
            return Err("select the primary SWM volume (for example install.swm)".to_string());
        }
        let mut indexed = BTreeMap::new();
        for entry in std::fs::read_dir(parent).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if !extension_is(&path, "swm") {
                continue;
            }
            let Some(candidate) = path.file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            let index = if candidate.eq_ignore_ascii_case(stem) {
                Some(1_usize)
            } else if let Some(suffix) =
                strip_prefix_ascii_case(candidate, stem).filter(|suffix| !suffix.is_empty())
            {
                suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_digit())
                    .then(|| suffix.parse::<usize>().ok())
                    .flatten()
                    .filter(|index| *index >= 2 && suffix == index.to_string())
            } else {
                None
            };
            if let Some(index) = index {
                if indexed.insert(index, path).is_some() {
                    return Err(format!("duplicate SWM volume index {index}"));
                }
            }
        }
        if indexed.get(&1) != Some(&source.to_path_buf()) {
            return Err("the selected SWM path is not the primary volume".to_string());
        }
        for expected in 1..=indexed.keys().next_back().copied().unwrap_or(0) {
            if !indexed.contains_key(&expected) {
                return Err(format!("missing SWM volume {stem}{expected}.swm"));
            }
        }
        return Ok(StagedImageSet {
            kind: StagedImageSetKind::Swm,
            main_name: source_name.to_string(),
            volumes: indexed.into_values().collect(),
        });
    }

    let mut indexed = BTreeMap::new();
    indexed.insert(0_usize, source.to_path_buf());
    for entry in std::fs::read_dir(parent).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if !extension_is(&path, "ghs") {
            continue;
        }
        let Some(candidate) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let index = if candidate.eq_ignore_ascii_case(stem) {
            Some(1_usize)
        } else if let Some(suffix) =
            strip_prefix_ascii_case(candidate, stem).filter(|suffix| !suffix.is_empty())
        {
            suffix
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| suffix.parse::<usize>().ok())
                .flatten()
                .filter(|index| {
                    *index >= 1 && (suffix == index.to_string() || suffix == format!("{index:03}"))
                })
        } else {
            None
        };
        if let Some(index) = index {
            if indexed.insert(index, path).is_some() {
                return Err(format!("duplicate Ghost span index {index}"));
            }
        }
    }
    let last = indexed.keys().next_back().copied().unwrap_or(0);
    for expected in 0..=last {
        if !indexed.contains_key(&expected) {
            return Err(format!("missing Ghost span index {expected}"));
        }
    }
    Ok(StagedImageSet {
        kind: StagedImageSetKind::Ghost,
        main_name: source_name.to_string(),
        volumes: indexed.into_values().collect(),
    })
}

impl ProductionInstallBackend {
    pub(super) fn supports_fused_verify_copy(path: &Path) -> bool {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("wim") || extension.eq_ignore_ascii_case("esd")
            })
    }

    pub(super) fn supports_authenticated_verify_receipt(path: &Path) -> bool {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                matches!(extension.to_ascii_lowercase().as_str(), "wim" | "esd")
            })
    }

    pub(super) fn verification_result_can_issue_receipt(
        result: &crate::core::image_verify::VerifyResult,
    ) -> bool {
        result.status == crate::core::image_verify::VerifyStatus::Valid
            && result.full_wimlib_verification_performed
    }

    pub(super) fn lock_published_verified_image(
        &mut self,
        destination: &Path,
        expected_length: u64,
        copied_sha256: &str,
        staged_readback_sha256: &str,
    ) -> Result<(), InstallBackendError> {
        // This is deliberately the first operation after atomic publication. The guard denies
        // write/delete sharing and remains owned by the backend through manifest publication.
        let lock = lr_core::install_source_lock::LockedInstallSourceSet::acquire_pinned_original(
            destination,
        )
        .map_err(|error| Self::error("lock_published_verified_image", error))?;
        let identities = lock
            .artifact_identities()
            .map_err(|error| Self::error("identify_published_verified_image", error))?;
        let copied_sha256 =
            lr_core::install_handoff::decode_hex_array::<32>(copied_sha256, "copied image SHA-256")
                .map_err(|error| Self::error("decode_copied_image_sha256", error))?;
        let staged_readback_sha256 = lr_core::install_handoff::decode_hex_array::<32>(
            staged_readback_sha256,
            "staged image readback SHA-256",
        )
        .map_err(|error| Self::error("decode_staged_image_sha256", error))?;
        let identity = identities.as_slice();
        if identity.len() != 1
            || identity[0].length_bytes != expected_length
            || identity[0].sha256 != copied_sha256
            || identity[0].sha256 != staged_readback_sha256
        {
            return Err(InstallBackendError::new(
                "published_verified_image_identity_mismatch",
                "the locked published image differs from copy-stream or staged-readback evidence",
            ));
        }
        self.staged_source_image_receipt = Some(VerifiedStagedImageReceipt {
            identity: identity[0].clone(),
        });
        self.pe_source_lock = Some(lock);
        Ok(())
    }

    pub(super) fn receipt_matches_manifest_identities(
        receipt: Option<&VerifiedStagedImageReceipt>,
        staged_path: &Path,
        config: &crate::core::install_config::InstallConfig,
        identities: &[lr_core::install_source_lock::LockedSourceArtifactIdentity],
    ) -> Result<bool, InstallBackendError> {
        let Some(receipt) = receipt else {
            return Ok(false);
        };
        if !Self::supports_authenticated_verify_receipt(staged_path)
            || config.is_gho
            || config.is_xp
            || config.is_xp_i386
        {
            return Err(InstallBackendError::new(
                "invalid_source_verification_receipt_combination",
                "a source verification receipt is valid only for one-file WIM/ESD handoff",
            ));
        }
        if identities != std::slice::from_ref(&receipt.identity) {
            return Err(InstallBackendError::new(
                "source_verification_receipt_identity_mismatch",
                "manifest image identities do not exactly match the verification receipt",
            ));
        }
        Ok(true)
    }

    pub(super) fn source_verification_is_deferred_to_copy(intent: &StartInstallIntent) -> bool {
        intent.mode == InstallMode::ViaPe
            && Self::supports_fused_verify_copy(Path::new(&intent.image_path))
    }

    #[cfg(windows)]
    pub(super) fn open_locked_source(path: &Path) -> std::io::Result<File> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Storage::FileSystem::{FILE_FLAG_SEQUENTIAL_SCAN, FILE_SHARE_READ};

        let mut options = OpenOptions::new();
        options
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .custom_flags(FILE_FLAG_SEQUENTIAL_SCAN.0);
        options.open(path)
    }

    pub(super) fn lock_direct_source_set(
        &mut self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        self.direct_source_lock = None;
        self.direct_xp_source_lock = None;
        if intent.mode != InstallMode::Direct {
            return Ok(());
        }
        if intent.options.is_xp_i386 {
            self.direct_xp_source_lock = Some(
                lr_core::install_source_lock::LockedInstallTree::acquire(Path::new(
                    &intent.image_path,
                ))
                .map_err(|error| Self::error("lock_direct_xp_source_tree", error))?,
            );
            return Ok(());
        }
        self.direct_source_lock = Some(
            lr_core::install_source_lock::LockedInstallSourceSet::acquire(Path::new(
                &intent.image_path,
            ))
            .map_err(|error| Self::error("lock_direct_source_set", error))?,
        );
        Ok(())
    }

    pub(super) fn verify_direct_source_set_unchanged(
        &self,
        intent: &StartInstallIntent,
    ) -> Result<(), InstallBackendError> {
        if intent.mode != InstallMode::Direct {
            return Ok(());
        }
        if intent.options.is_xp_i386 {
            return self
                .direct_xp_source_lock
                .as_ref()
                .ok_or_else(|| {
                    InstallBackendError::new(
                        "direct_xp_source_lock_missing",
                        "XP apply reached without its verification tree manifest",
                    )
                })?
                .verify_unchanged()
                .map_err(|error| Self::error("direct_xp_source_changed_after_verify", error));
        }
        self.direct_source_lock
            .as_ref()
            .ok_or_else(|| {
                InstallBackendError::new(
                    "direct_source_lock_missing",
                    "direct image apply reached without the verification source lock",
                )
            })?
            .verify_unchanged()
            .map_err(|error| Self::error("direct_source_changed_after_verify", error))
    }

    pub(super) fn immutable_image_path(&self, intent: &StartInstallIntent) -> String {
        self.direct_source_lock
            .as_ref()
            .map(|locked| locked.selected_path().to_string_lossy().into_owned())
            .unwrap_or_else(|| intent.image_path.clone())
    }

    fn immutable_xp_source_path(&self, intent: &StartInstallIntent) -> String {
        self.direct_xp_source_lock
            .as_ref()
            .map(|locked| locked.selected_path().to_string_lossy().into_owned())
            .unwrap_or_else(|| intent.image_path.clone())
    }
}
