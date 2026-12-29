use super::*;

#[cfg(feature = "ci-automation")]
pub(super) fn ci_existing_target_driver_scenario_run_id() -> Option<String> {
    let value = std::env::var("LETRECOVERY_CI_DRIVER_SCENARIO").ok()?;
    let run_id = value.strip_prefix("existing_target_candidate:")?;
    (run_id.len() == 32
        && run_id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))
    .then(|| run_id.to_owned())
}

#[cfg(feature = "ci-automation")]
pub(super) fn ci_stale_disabled_driver_scenario_run_id() -> Option<String> {
    let value = std::env::var("LETRECOVERY_CI_HANDOFF_SCENARIO").ok()?;
    let run_id = value.strip_prefix("stale_disabled_driver:")?;
    (run_id.len() == 32
        && run_id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))
    .then(|| run_id.to_owned())
}

#[cfg(feature = "ci-automation")]
pub(super) fn stage_ci_stale_disabled_driver_fixture(
    data_dir: &Path,
    run_id: &str,
) -> anyhow::Result<()> {
    let root = data_dir.join("drivers");
    std::fs::create_dir_all(&root).context("create CI stale disabled-driver directory")?;
    let fixture_root = root.join(format!("lrci-stale-tree-{run_id}"));
    std::fs::create_dir(&fixture_root).context("create CI run-scoped stale driver tree")?;
    let fixture = fixture_root.join(format!("lrci-stale-empty-{run_id}.bin"));
    std::fs::write(&fixture, []).context("write CI zero-byte stale driver artifact")?;
    let empty_root = fixture_root.join("legacy-empty-set");
    std::fs::create_dir(&empty_root).context("create CI stale empty-file set")?;
    for index in 0..256_u16 {
        std::fs::write(empty_root.join(format!("empty-{index:03}.bin")), [])
            .context("write CI stale empty-file set member")?;
    }
    let mut deep_root = fixture_root.join("legacy-depth");
    for level in 0..8_u8 {
        deep_root = deep_root.join(format!("level-{level:02}-abcdefghijklmnop"));
    }
    std::fs::create_dir_all(&deep_root).context("create CI stale deep path")?;
    let long_component = format!("{}.bin", "l".repeat(120));
    let long_path = deep_root.join(&long_component);
    std::fs::write(&long_path, []).context("write CI stale long-component file")?;
    let long_path_utf16_units = long_path.to_string_lossy().encode_utf16().count();
    if long_path_utf16_units <= 260 {
        anyhow::bail!("CI stale long-path fixture did not exceed 260 UTF-16 code units");
    }
    std::fs::write(
        fixture_root.join(format!("legacy-{run_id}.inf")),
        b"; ignored historical driver package\r\n",
    )
    .context("write CI stale INF")?;
    std::fs::write(
        fixture_root.join(format!("legacy-{run_id}.sys")),
        b"ignored historical driver payload\r\n",
    )
    .context("write CI stale SYS")?;
    let large = fixture_root.join(format!("legacy-large-{run_id}.bin"));
    let large_file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&large)
        .context("create CI stale large logical file")?;
    large_file
        .set_len(64 * 1024 * 1024)
        .context("size CI stale large logical file")?;
    std::fs::write(
        root.join(format!("unrelated-history-{run_id}.dat")),
        b"unrelated stale directory noise must be tolerated\r\n",
    )
    .context("write CI unrelated stale driver noise")?;
    #[cfg(windows)]
    {
        let cycle = root.join(format!("lrci-stale-cycle-{run_id}"));
        std::os::windows::fs::symlink_dir(&root, &cycle)
            .context("create CI stale driver reparse cycle")?;
    }
    #[cfg(not(windows))]
    anyhow::bail!("CI stale disabled-driver reparse fixture requires Windows");
    log::warn!(
        "[CI HANDOFF REGRESSION] staged extreme stale disabled-driver tree run_id={} root={} file={} length=0 empty_set=256 long_component={} long_path_utf16_units={} large_logical_bytes={} sibling_noise=true reparse_cycle=true",
        run_id,
        fixture_root.display(),
        fixture.display(),
        long_component.len(),
        long_path_utf16_units,
        64 * 1024 * 1024
    );
    Ok(())
}

#[cfg(feature = "ci-automation")]
pub(super) fn write_ci_stale_driver_manifest_receipt(
    run_id: &str,
    manifest_artifact_count: usize,
    preserved_driver_artifact_count: usize,
    run_fixture_artifact_count_any_role: usize,
) -> anyhow::Result<()> {
    let path = PathBuf::from(
        std::env::var_os("LETRECOVERY_CI_STALE_DRIVER_RECEIPT")
            .ok_or_else(|| anyhow::anyhow!("CI stale-driver product receipt path is missing"))?,
    );
    write_ci_stale_driver_manifest_receipt_to(
        &path,
        run_id,
        manifest_artifact_count,
        preserved_driver_artifact_count,
        run_fixture_artifact_count_any_role,
    )
}

#[cfg(feature = "ci-automation")]
pub(super) fn write_ci_stale_driver_manifest_receipt_to(
    path: &Path,
    run_id: &str,
    manifest_artifact_count: usize,
    preserved_driver_artifact_count: usize,
    run_fixture_artifact_count_any_role: usize,
) -> anyhow::Result<()> {
    if path.file_name().and_then(|name| name.to_str())
        != Some("stale-disabled-driver-product-receipt.json")
    {
        anyhow::bail!("CI stale-driver product receipt has an unexpected filename");
    }
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("CI stale-driver product receipt has no parent"))?;
    let parent_metadata =
        std::fs::symlink_metadata(parent).context("inspect CI stale-driver receipt parent")?;
    if !parent_metadata.is_dir() || parent_metadata.file_type().is_symlink() {
        anyhow::bail!("CI stale-driver product receipt parent is not an ordinary directory");
    }
    if preserved_driver_artifact_count != 0 || run_fixture_artifact_count_any_role != 0 {
        anyhow::bail!(
            "disabled-driver handoff unexpectedly contains stale artifacts: preserved={} run_fixture_any_role={}",
            preserved_driver_artifact_count,
            run_fixture_artifact_count_any_role
        );
    }
    let bytes = format!(
        concat!(
            "{{\r\n",
            "  \"schema_version\": 1,\r\n",
            "  \"run_id\": \"{}\",\r\n",
            "  \"driver_export_requested\": false,\r\n",
            "  \"driver_action_mode\": 0,\r\n",
            "  \"restore_drivers\": false,\r\n",
            "  \"drivers_directory_skipped\": true,\r\n",
            "  \"manifest_artifact_count\": {},\r\n",
            "  \"preserved_driver_artifact_count\": {},\r\n",
            "  \"run_fixture_artifact_count_any_role\": {}\r\n",
            "}}\r\n"
        ),
        run_id,
        manifest_artifact_count,
        preserved_driver_artifact_count,
        run_fixture_artifact_count_any_role
    );
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .context("create CI stale-driver product receipt")?;
    output
        .write_all(bytes.as_bytes())
        .context("write CI stale-driver product receipt")?;
    output
        .sync_all()
        .context("flush CI stale-driver product receipt")?;
    Ok(())
}

#[cfg(feature = "ci-automation")]
fn ci_inf_model_id_is_safe(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 1024
        && id.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b'\\' | b'&' | b'_' | b'-' | b'{' | b'}' | b'.')
        })
}

#[cfg(feature = "ci-automation")]
pub(super) fn select_ci_storage_fixture_device(
    devices: Vec<lr_core::driver::StoragePathDevice>,
) -> Option<(lr_core::driver::StoragePathDevice, String)> {
    let mut candidates = devices
        .into_iter()
        .filter(lr_core::driver::StoragePathDevice::is_storage_controller)
        .filter_map(|device| {
            let model_id = device
                .hardware_ids
                .iter()
                .chain(device.compatible_ids.iter())
                .find(|id| ci_inf_model_id_is_safe(id))?
                .clone();
            Some((device, model_id))
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        left.0
            .instance_id
            .to_ascii_lowercase()
            .cmp(&right.0.instance_id.to_ascii_lowercase())
    });
    candidates.into_iter().next()
}

#[cfg(feature = "ci-automation")]
pub(super) fn stage_ci_existing_target_driver_fixture(
    destination: &Path,
    run_id: &str,
) -> Result<(), anyhow::Error> {
    let devices = lr_core::driver::list_current_windows_storage_path_devices()
        .context("enumerate current Windows storage path for CI driver fixture")?;
    let (device, model_id) = select_ci_storage_fixture_device(devices).ok_or_else(|| {
        anyhow::anyhow!("no storage-path controller with an INF-safe PnP ID was found")
    })?;

    let storage_root = destination.join("lr-ci-rejected-storage");
    let optional_root = destination.join("lr-ci-rejected-optional");
    if storage_root.exists() || optional_root.exists() {
        anyhow::bail!("CI driver fixture destination already exists");
    }
    std::fs::create_dir(&storage_root).context("create CI storage-driver fixture directory")?;
    std::fs::create_dir(&optional_root).context("create CI optional-driver fixture directory")?;

    let storage_inf = format!(
        concat!(
            "; LetRecovery disposable-VM CI fixture. It is deliberately unsigned and must be rejected.\r\n",
            "; RunId={run_id}\r\n",
            "[Version]\r\n",
            "Signature=\"$WINDOWS NT$\"\r\n",
            "Class=SCSIAdapter\r\n",
            "ClassGuid={{4D36E97B-E325-11CE-BFC1-08002BE10318}}\r\n",
            "Provider=%Provider%\r\n",
            "DriverVer=08/28/2026,99.99.9999.0\r\n",
            "CatalogFile=lrci_storage.cat\r\n\r\n",
            "[Manufacturer]\r\n",
            "%Provider%=Models,NTamd64\r\n\r\n",
            "[Models.NTamd64]\r\n",
            "%DeviceDesc%=Install,{model_id}\r\n\r\n",
            "[Install.NT]\r\n",
            "CopyFiles=DriverCopyFiles\r\n\r\n",
            "[Install.NT.Services]\r\n",
            "AddService=lrci_storage,0x00000002,Service\r\n\r\n",
            "[Service]\r\n",
            "DisplayName=%DeviceDesc%\r\n",
            "ServiceType=1\r\n",
            "StartType=0\r\n",
            "ErrorControl=1\r\n",
            "ServiceBinary=%12%\\lrci_storage.sys\r\n\r\n",
            "[DestinationDirs]\r\n",
            "DriverCopyFiles=12\r\n\r\n",
            "[DriverCopyFiles]\r\n",
            "lrci_storage.sys\r\n\r\n",
            "[Strings]\r\n",
            "Provider=\"LetRecovery CI\"\r\n",
            "DeviceDesc=\"LetRecovery CI rejected storage candidate\"\r\n"
        ),
        run_id = run_id,
        model_id = model_id,
    );
    let optional_inf = format!(
        concat!(
        "; LetRecovery disposable-VM CI fixture. It is deliberately unsigned, boot-start and unrelated.\r\n",
        "; RunId={run_id}\r\n",
        "[Version]\r\n",
        "Signature=\"$WINDOWS NT$\"\r\n",
        // Use a boot-storage class so x64 DISM deterministically enforces signing. The synthetic
        // ROOT model is unrelated to every real controller and is deliberately absent from the
        // topology-authenticated requirement manifest, so its rejection remains optional.
        "Class=SCSIAdapter\r\n",
        "ClassGuid={{4D36E97B-E325-11CE-BFC1-08002BE10318}}\r\n",
        "Provider=%Provider%\r\n",
        "DriverVer=08/28/2026,99.99.9999.0\r\n",
        "CatalogFile=lrci_optional.cat\r\n\r\n",
        "[Manufacturer]\r\n",
        "%Provider%=Models,NTamd64\r\n\r\n",
        "[Models.NTamd64]\r\n",
        "%DeviceDesc%=Install,ROOT\\LETRECOVERY_CI_OPTIONAL_{run_id}\r\n\r\n",
        "[Install.NT]\r\n",
        "CopyFiles=DriverCopyFiles\r\n\r\n",
        "[Install.NT.Services]\r\n",
        "AddService=lrci_optional,0x00000002,Service\r\n\r\n",
        "[Service]\r\n",
        "DisplayName=%DeviceDesc%\r\n",
        "ServiceType=1\r\n",
        // Boot-start is intentional in this disposable fixture. Together with SCSIAdapter it makes
        // x64 DISM deterministically reject the unsigned package. Its synthetic ROOT model is
        // absent from the storage manifest, proving a rejected unrelated package remains non-fatal.
        "StartType=0\r\n",
        "ErrorControl=1\r\n",
        "ServiceBinary=%12%\\lrci_optional.sys\r\n\r\n",
        "[DestinationDirs]\r\n",
        "DriverCopyFiles=12\r\n\r\n",
        "[DriverCopyFiles]\r\n",
        "lrci_optional.sys\r\n\r\n",
        "[Strings]\r\n",
        "Provider=\"LetRecovery CI\"\r\n",
        "DeviceDesc=\"LetRecovery CI rejected optional package\"\r\n"
    ),
        run_id = run_id
    );
    std::fs::write(storage_root.join("lrci_storage.inf"), storage_inf)
        .context("write CI storage-driver INF")?;
    std::fs::write(
        storage_root.join("lrci_storage.sys"),
        b"LR-CI-NOT-A-SIGNED-DRIVER\r\n",
    )
    .context("write CI storage-driver payload")?;
    std::fs::write(optional_root.join("lrci_optional.inf"), optional_inf)
        .context("write CI optional-driver INF")?;
    std::fs::write(
        optional_root.join("lrci_optional.sys"),
        b"LR-CI-NOT-A-SIGNED-DRIVER\r\n",
    )
    .context("write CI optional-driver payload")?;

    let mut requirements = lr_core::driver::load_storage_driver_requirements(destination)
        .context("load exported storage-driver manifest before CI fixture")?;
    if !requirements.is_empty() {
        anyhow::bail!(
            "CI existing-target scenario requires an inbox-only baseline storage path, found {} pre-existing OEM requirements",
            requirements.len()
        );
    }
    requirements.push(lr_core::driver::StorageDriverRequirement {
        description: format!(
            "LetRecovery CI target-existing candidate: {}",
            device.description
        ),
        source_inf: "lrci_storage.inf".to_owned(),
        hardware_ids: device.hardware_ids,
        compatible_ids: device.compatible_ids,
        device_instance_id: Some(device.instance_id.clone()),
    });
    lr_core::driver::write_storage_driver_requirements(destination, &requirements)
        .context("publish storage-driver manifest with CI target-existing requirement")?;
    log::info!(
        "[CI DRIVER SCENARIO] staged run_id={} storage_inf=lrci_storage.inf optional_inf=lrci_optional.inf device={} model_id={}",
        run_id,
        device.instance_id,
        model_id
    );
    Ok(())
}

#[cfg(feature = "ci-automation")]
pub(super) fn write_ci_driver_budget_receipt(
    run_id: &str,
    planned_driver_bytes: u64,
    actual_driver_bytes: u64,
    current_free_bytes: u64,
    remaining_required_bytes: u64,
    reconciled_budget: StagingPayloadBudget,
) -> anyhow::Result<()> {
    let path = PathBuf::from(
        std::env::var_os("LETRECOVERY_CI_DRIVER_BUDGET_RECEIPT")
            .ok_or_else(|| anyhow::anyhow!("CI driver budget receipt path is missing"))?,
    );
    write_ci_driver_budget_receipt_to(
        &path,
        run_id,
        planned_driver_bytes,
        actual_driver_bytes,
        current_free_bytes,
        remaining_required_bytes,
        reconciled_budget,
    )
}

#[cfg(feature = "ci-automation")]
pub(super) fn write_ci_driver_budget_receipt_to(
    path: &Path,
    run_id: &str,
    planned_driver_bytes: u64,
    actual_driver_bytes: u64,
    current_free_bytes: u64,
    remaining_required_bytes: u64,
    reconciled_budget: StagingPayloadBudget,
) -> anyhow::Result<()> {
    if path.file_name().and_then(|name| name.to_str()) != Some("driver-budget-reconciliation.json")
    {
        anyhow::bail!("CI driver budget receipt has an unexpected filename");
    }
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("CI driver budget receipt has no parent"))?;
    let parent_metadata =
        std::fs::symlink_metadata(parent).context("inspect CI driver budget receipt parent")?;
    if !parent_metadata.is_dir() || parent_metadata.file_type().is_symlink() {
        anyhow::bail!("CI driver budget receipt parent is not an ordinary directory");
    }
    let bytes = format!(
        concat!(
            "{{\r\n",
            "  \"schema_version\": 2,\r\n",
            "  \"run_id\": \"{}\",\r\n",
            "  \"planned_driver_bytes\": {},\r\n",
            "  \"actual_driver_bytes\": {},\r\n",
            "  \"current_free_bytes\": {},\r\n",
            "  \"remaining_required_bytes\": {},\r\n",
            "  \"image_bytes\": {},\r\n",
            "  \"materialized_pca_bytes\": {},\r\n",
            "  \"user_driver_bytes\": {},\r\n",
            "  \"uefiseven_bytes\": {},\r\n",
            "  \"preinstalled_software_bytes\": {},\r\n",
            "  \"operational_headroom_bytes\": {}\r\n",
            "}}\r\n"
        ),
        run_id,
        planned_driver_bytes,
        actual_driver_bytes,
        current_free_bytes,
        remaining_required_bytes,
        reconciled_budget.image_bytes,
        reconciled_budget.pca_bytes,
        reconciled_budget.user_driver_bytes,
        reconciled_budget.uefiseven_bytes,
        reconciled_budget.preinstalled_software_bytes,
        STAGING_OPERATIONAL_HEADROOM_BYTES
    );
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .context("create CI driver budget receipt")?;
    output
        .write_all(bytes.as_bytes())
        .context("write CI driver budget receipt")?;
    output
        .sync_all()
        .context("flush CI driver budget receipt")?;
    Ok(())
}
