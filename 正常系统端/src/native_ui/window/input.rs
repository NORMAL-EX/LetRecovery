use super::*;

pub(super) fn device_change_requests_partition_refresh(event: usize) -> bool {
    matches!(
        event,
        DBT_DEVNODES_CHANGED | DBT_CONFIGCHANGED | DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE
    )
}

pub(super) const fn list_view_selection_state_changed(
    changed: u32,
    old_state: u32,
    new_state: u32,
) -> bool {
    changed & LVIF_STATE.0 != 0 && (old_state ^ new_state) & LVIS_SELECTED.0 != 0
}

pub(super) const fn list_view_item_became_selected(
    changed: u32,
    old_state: u32,
    new_state: u32,
) -> bool {
    changed & LVIF_STATE.0 != 0
        && old_state & LVIS_SELECTED.0 == 0
        && new_state & LVIS_SELECTED.0 != 0
}

pub(super) const fn list_view_state_image_changed(
    changed: u32,
    old_state: u32,
    new_state: u32,
) -> bool {
    const LVIS_STATEIMAGEMASK: u32 = 0xF000;
    changed & LVIF_STATE.0 != 0 && (old_state ^ new_state) & LVIS_STATEIMAGEMASK != 0
}

pub(super) const fn unattended_checked_for_source_preference(
    configured_preference: bool,
    source_has_unattend: bool,
) -> bool {
    configured_preference && !source_has_unattend
}

pub(super) fn should_apply_auto_discovered_image(
    discovery_pending: bool,
    current_generation: u64,
    discovery_generation: u64,
    current_text: &str,
) -> bool {
    discovery_pending
        && current_generation == discovery_generation
        && current_text.trim().is_empty()
}

pub(super) fn easy_catalogue_needs_resolution(
    config: &crate::download::config::EasyModeConfig,
) -> bool {
    config
        .system
        .iter()
        .flat_map(|entry| entry.values())
        .any(|system| system.volume.is_empty() && !system.os_download.trim().is_empty())
}

pub(super) fn is_installable_image(volume: &crate::core::dism::ImageInfo) -> bool {
    crate::core::dism::is_installable_image(volume)
}

pub(super) fn select_downloaded_installable_position(
    installable_volumes: &[crate::core::dism::ImageInfo],
    expected: Option<&crate::core::dism::ImageInfo>,
) -> Option<usize> {
    match expected {
        Some(expected) => installable_volumes
            .iter()
            .position(|image| image.index == expected.index),
        None => (!installable_volumes.is_empty()).then_some(0),
    }
}

pub(super) fn remote_metadata_requires_download_before_plan(
    select_first_installable_after_download: bool,
) -> bool {
    // This flag is set only after the metadata probe reports RangeUnsupported. Until the complete
    // file is inspected locally there is no selected image capacity on which a destructive plan
    // can be based.
    select_first_installable_after_download
}

pub(super) fn download_first_volume_placeholder() -> crate::core::dism::ImageInfo {
    crate::core::dism::ImageInfo {
        index: 1,
        name: crate::tr!("下载后自动选择第一个可安装分卷"),
        size_bytes: 0,
        hard_link_bytes: 0,
        installation_type: "Client".to_string(),
        major_version: None,
        minor_version: None,
        build: None,
        architecture: None,
        image_type: lr_core::image_meta::WimImageType::StandardInstall,
        verified_installable: true,
    }
}

pub(super) fn dism_image_from_core(
    image: lr_core::image_meta::ImageInfo,
) -> crate::core::dism::ImageInfo {
    crate::core::dism::ImageInfo {
        index: image.index,
        name: image.name,
        size_bytes: image.size_bytes,
        hard_link_bytes: image.hard_link_bytes,
        installation_type: image.installation_type,
        major_version: image.major_version,
        minor_version: image.minor_version,
        build: image.build,
        architecture: image.architecture,
        image_type: image.image_type,
        verified_installable: image.verified_installable,
    }
}

pub(super) fn remote_image_identity_matches(
    expected: &crate::core::dism::ImageInfo,
    actual: &crate::core::dism::ImageInfo,
) -> bool {
    expected.index == actual.index
        && expected.major_version == actual.major_version
        && expected.minor_version == actual.minor_version
        && expected.build == actual.build
        && expected.architecture == actual.architecture
        && expected
            .installation_type
            .eq_ignore_ascii_case(&actual.installation_type)
}

pub(super) fn remote_image_capacity_requirement_changed(
    expected: &crate::core::dism::ImageInfo,
    actual: &crate::core::dism::ImageInfo,
) -> bool {
    lr_core::custom_install::image_space_requirement(expected.size_bytes, expected.hard_link_bytes)
        != lr_core::custom_install::image_space_requirement(
            actual.size_bytes,
            actual.hard_link_bytes,
        )
}

pub(super) unsafe fn discard_stale_inspected_source(
    source: crate::core::native_image_source::InspectedImageSource,
) {
    use crate::core::native_image_source::InspectedImageSource;
    let mounted_iso = match source {
        InspectedImageSource::WimFamily { mounted_iso, .. }
        | InspectedImageSource::XpTextMode { mounted_iso, .. } => mounted_iso,
        InspectedImageSource::Ghost { .. } => None,
    };
    if let Some(path) = mounted_iso {
        if let Err(error) =
            crate::core::iso::IsoMounter::unmount_iso_by_path(&path.to_string_lossy())
        {
            log::warn!("清理过期镜像请求的 ISO 挂载失败: {error}");
        }
    }
}

impl NativeWindow {
    pub(super) unsafe fn browse_for_image(&mut self, hwnd: HWND) {
        self.auto_image_discovery_pending = false;
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                crate::tr!("系统镜像"),
                &["wim", "esd", "swm", "gho", "ghs", "iso"],
            )
            .pick_file()
        {
            self.load_image_path(hwnd, path);
        }
    }

    pub(super) unsafe fn handle_image_edit_changed(&mut self, hwnd: HWND) {
        if self.image_edit_programmatic_change {
            return;
        }
        self.auto_image_discovery_pending = false;
        self.remote_image_download = None;
        let Some(handles) = self.handles else { return };
        // A visible path must never remain associated with metadata from a previously inspected
        // source. Invalidate the generation immediately; a late result is discarded by the
        // existing generation/text check and can never re-enable installation for stale input.
        self.image_request_generation = self.image_request_generation.wrapping_add(1);
        if let Some(previous) = self.mounted_iso.take() {
            if let Err(error) =
                crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy())
            {
                log::warn!("手工修改镜像路径时卸载旧 ISO 失败: {error}");
            }
        }
        self.image_volumes.clear();
        self.effective_image_path = None;
        self.xp_i386_source = None;
        self.source_has_unattend = false;
        self.clear_pca_target_detection();
        self.update_advanced_install_context();
        let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
        self.set_install_volume_row_visible(hwnd, false);
        self.apply_unattend_default();
        self.update_unattend_conflict();
        let _ = EnableWindow(handles.primary, false);
        let path = get_text(handles.image_edit);
        set_text(
            handles.status,
            &if path.trim().is_empty() {
                crate::tr!("请选择系统镜像。")
            } else {
                crate::tr!("镜像路径已更改，离开输入框后将重新读取。")
            },
        );
    }

    pub(super) unsafe fn commit_image_edit(&mut self, hwnd: HWND) {
        if self.image_edit_programmatic_change {
            return;
        }
        let Some(handles) = self.handles else { return };
        let path = get_text(handles.image_edit);
        let path = path.trim();
        if !path.is_empty() {
            if path.to_ascii_lowercase().starts_with("https://")
                || path.to_ascii_lowercase().starts_with("http://")
            {
                // Pasting an explicit HTTP image URL is itself the compatibility opt-in for this
                // one user-selected source. Catalogue and unattended downloads continue to use
                // the application-wide HTTPS policy.
                let manually_allowed_http = path.to_ascii_lowercase().starts_with("http://");
                let allow_insecure_http =
                    self.app_config.allow_insecure_http_downloads || manually_allowed_http;
                let download_directory = dirs::download_dir()
                    .unwrap_or_else(|| std::env::temp_dir().join("LetRecovery"));
                match crate::core::native_download_controller::plan_remote_system_image(
                    path,
                    download_directory,
                    lr_core::download_integrity::IntegrityRequirement::NotProvided,
                    allow_insecure_http,
                    self.app_config.download_threads,
                ) {
                    Ok(plan) => self.load_remote_image_url(
                        hwnd,
                        RemoteImageDownload {
                            plan,
                            allow_insecure_http,
                            select_first_installable_after_download: false,
                        },
                    ),
                    Err(error) => set_text(
                        handles.status,
                        &crate::tr!("无法读取远程系统镜像：{}", error),
                    ),
                }
            } else {
                self.load_image_path(hwnd, std::path::PathBuf::from(path));
            }
        }
    }

    pub(super) unsafe fn load_image_path(&mut self, hwnd: HWND, path: std::path::PathBuf) {
        self.auto_image_discovery_pending = false;
        self.remote_image_download = None;
        let Some(h) = self.handles else { return };
        let publish_install_chrome = image_request_start_publishes_chrome(
            self.page,
            self.advanced_visible,
            self.progress_visible,
        );
        if let Some(previous) = self.mounted_iso.take() {
            if let Err(error) =
                crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy())
            {
                log::warn!("切换镜像前卸载 ISO 失败: {error}");
            }
        }
        self.image_edit_programmatic_change = true;
        set_text(h.image_edit, &path.to_string_lossy());
        self.image_edit_programmatic_change = false;
        self.image_volumes.clear();
        self.effective_image_path = None;
        self.xp_i386_source = None;
        self.clear_pca_target_detection();
        self.update_advanced_install_context();
        let _ = SendMessageW(h.image_volume, 0x014B, WPARAM(0), LPARAM(0));
        self.set_install_volume_row_visible(hwnd, false);
        if publish_install_chrome {
            let _ = EnableWindow(h.primary, false);
            self.set_footer_status(&crate::tr!("正在读取系统镜像卷..."));
        }
        self.image_request_generation = self.image_request_generation.wrapping_add(1);
        self.request_image_info(
            hwnd,
            path.to_string_lossy().into_owned(),
            self.image_request_generation,
        );
    }

    pub(super) unsafe fn load_remote_image_url(&mut self, hwnd: HWND, source: RemoteImageDownload) {
        self.auto_image_discovery_pending = false;
        let Some(handles) = self.handles else { return };
        if let Some(previous) = self.mounted_iso.take() {
            if let Err(error) =
                crate::core::iso::IsoMounter::unmount_iso_by_path(&previous.to_string_lossy())
            {
                log::warn!("切换远程镜像前卸载 ISO 失败: {error}");
            }
        }
        self.image_edit_programmatic_change = true;
        set_text(handles.image_edit, &source.plan.url);
        self.image_edit_programmatic_change = false;
        self.image_volumes.clear();
        self.effective_image_path = None;
        self.xp_i386_source = None;
        self.source_has_unattend = false;
        self.clear_pca_target_detection();
        self.update_advanced_install_context();
        let _ = SendMessageW(handles.image_volume, 0x014B, WPARAM(0), LPARAM(0));
        self.set_install_volume_row_visible(hwnd, false);
        let _ = EnableWindow(handles.primary, false);
        self.set_footer_status(&crate::tr!(
            "正在验证远程镜像链接、断点续传能力和分卷信息..."
        ));
        self.image_request_generation = self.image_request_generation.wrapping_add(1);
        let generation = self.image_request_generation;
        let url = source.plan.url.clone();
        let allow_insecure_http = source.allow_insecure_http;
        self.remote_image_download = Some(source);
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = match crate::core::remote_wim_metadata::read_remote_image_info(
                &url,
                allow_insecure_http,
            ) {
                Ok(images) => Ok(images),
                Err(error) if crate::core::remote_wim_metadata::is_range_unsupported(&error) => {
                    Err(RemoteImageInfoFailure::RangeUnsupported)
                }
                Err(error) => Err(RemoteImageInfoFailure::Failed(error.to_string())),
            };
            let payload = Box::into_raw(Box::new(RemoteImageInfoMessage {
                generation,
                requested_url: url,
                result,
            }));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_REMOTE_IMAGE_INFO_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
    }

    fn request_image_info(&self, hwnd: HWND, path: String, generation: u64) {
        let window = hwnd.0 as usize;
        std::thread::spawn(move || {
            let result = crate::core::native_image_source::inspect_image_source(&path);
            let payload = Box::into_raw(Box::new(ImageInfoMessage {
                generation,
                requested_path: path,
                result,
            }));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_IMAGE_INFO_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
    }

    pub(super) fn request_auto_image_discovery(&self, hwnd: HWND) {
        let window = hwnd.0 as usize;
        let generation = self.image_request_generation;
        std::thread::spawn(move || {
            let payload = Box::into_raw(Box::new(AutoImageDiscoveryMessage {
                generation,
                path: crate::core::native_image_source::discover_unique_windows_install_image(),
            }));
            unsafe {
                if PostMessageW(
                    HWND(window as *mut _),
                    WM_AUTO_IMAGE_DISCOVERY_READY,
                    WPARAM(0),
                    LPARAM(payload as isize),
                )
                .is_err()
                {
                    drop(Box::from_raw(payload));
                }
            }
        });
    }
}
