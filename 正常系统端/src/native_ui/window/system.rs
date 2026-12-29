use super::*;

pub(super) fn reusable_pca_target_result(
    cached: Option<&PcaTargetCacheEntry>,
    target: &PcaTargetKey,
) -> Option<Result<(), String>> {
    cached
        .filter(|entry| &entry.target == target)
        .map(|entry| entry.result.clone())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PcaTargetContext {
    pub(super) repair_boot: bool,
    pub(super) boot_mode: crate::core::ui_state::BootModeSelection,
    pub(super) partition_style: crate::core::disk::PartitionStyle,
    pub(super) image_supports_pca: bool,
}

pub(super) fn pca_target_uses_uefi(
    boot_mode: crate::core::ui_state::BootModeSelection,
    partition_style: crate::core::disk::PartitionStyle,
) -> bool {
    use crate::core::ui_state::BootModeSelection;
    match boot_mode {
        BootModeSelection::Legacy => false,
        BootModeSelection::UEFI => true,
        BootModeSelection::Auto => partition_style != crate::core::disk::PartitionStyle::MBR,
    }
}

pub(super) fn pca_target_probe_required(context: PcaTargetContext) -> bool {
    context.repair_boot
        && pca_target_uses_uefi(context.boot_mode, context.partition_style)
        && context.image_supports_pca
}

pub(super) fn pca_target_error_blocks(target_error: bool) -> bool {
    target_error
}

pub(super) fn install_primary_enabled(validation_ok: bool, pca_pending: bool) -> bool {
    validation_ok && !pca_pending
}

pub(super) fn network_speed_text(speed_bps: u64) -> String {
    if speed_bps == 0 {
        crate::tr!("未知")
    } else {
        format!("{} Mbps", speed_bps / 1_000_000)
    }
}

pub(super) fn pca_target_result_is_current(
    active_generation: u64,
    active_target: Option<&PcaTargetKey>,
    message: &PcaTargetMessage,
) -> bool {
    active_generation == message.generation && active_target == Some(&message.target)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PcaPendingStatus {
    FirmwareCompatibility,
    TargetEfiSignature,
}

pub(super) const fn pca_pending_status(
    selection_is_relevant: bool,
    firmware_pending: bool,
    target_pending: bool,
) -> Option<PcaPendingStatus> {
    if !selection_is_relevant {
        None
    } else if firmware_pending {
        Some(PcaPendingStatus::FirmwareCompatibility)
    } else if target_pending {
        Some(PcaPendingStatus::TargetEfiSignature)
    } else {
        None
    }
}

impl NativeWindow {
    pub(super) fn request_pca_firmware_detection(&mut self, hwnd: HWND) {
        #[cfg(feature = "non-elevated-tests")]
        {
            let _ = hwnd;
            self.pca_detection_pending = false;
        }
        #[cfg(not(feature = "non-elevated-tests"))]
        {
            self.pca_detection_pending = true;
            let startup_receiver = self
                .config
                .pca_firmware_receiver
                .lock()
                .ok()
                .and_then(|mut receiver| receiver.take());
            let window = hwnd.0 as usize;
            std::thread::spawn(move || {
                let result = startup_receiver
                    .and_then(|receiver| receiver.recv().ok())
                    .unwrap_or_else(lr_core::boot_pca::inspect_firmware_pca);
                let payload = Box::into_raw(Box::new(result));
                unsafe {
                    if PostMessageW(
                        HWND(window as *mut _),
                        WM_PCA_FIRMWARE_READY,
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

    pub(super) fn clear_pca_target_detection(&mut self) {
        if self.pca_target_key.is_some()
            || self.pca_target_detection_pending
            || self.pca_target_detection_error.is_some()
        {
            self.pca_target_generation = self.pca_target_generation.wrapping_add(1);
        }
        self.pca_target_key = None;
        self.pca_target_detection_pending = false;
        self.pca_target_detection_error = None;
    }

    unsafe fn pca_target_context(&self) -> Option<(PcaTargetKey, PcaTargetContext)> {
        let target = self.selected_install_target()?;
        Some((
            PcaTargetKey {
                partition: target.partition,
                disk_number: target.disk_number,
                partition_number: target.partition_number,
            },
            PcaTargetContext {
                repair_boot: self.app_config.install_prefs.repair_boot,
                boot_mode: self.app_config.install_prefs.boot_mode,
                partition_style: target.style,
                image_supports_pca: self.selected_image_supports_pca(),
            },
        ))
    }

    pub(super) unsafe fn request_pca_target_detection(&mut self, hwnd: HWND) {
        let Some((target, context)) = self.pca_target_context() else {
            self.clear_pca_target_detection();
            return;
        };
        if !pca_target_probe_required(context) {
            self.clear_pca_target_detection();
            return;
        }
        if self.pca_target_key.as_ref() == Some(&target) {
            return;
        }

        self.pca_target_generation = self.pca_target_generation.wrapping_add(1);
        self.pca_target_key = Some(target.clone());
        self.pca_target_detection_error = None;
        if let Some(result) = reusable_pca_target_result(self.pca_target_cache.as_ref(), &target) {
            self.pca_target_detection_pending = false;
            self.pca_target_detection_error = result.err();
            return;
        }

        #[cfg(feature = "non-elevated-tests")]
        {
            let _ = hwnd;
            self.pca_target_detection_pending = false;
        }
        #[cfg(not(feature = "non-elevated-tests"))]
        {
            self.pca_target_detection_pending = true;
            let generation = self.pca_target_generation;
            let partition = target.partition.clone();
            let window = hwnd.0 as usize;
            std::thread::spawn(move || {
                let result = crate::core::bcdedit::BootManager::new()
                    .inspect_existing_esp_pca(&partition)
                    .map(|_| ())
                    .map_err(|error| error.to_string());
                let payload = Box::into_raw(Box::new(PcaTargetMessage {
                    generation,
                    target,
                    result,
                }));
                unsafe {
                    if PostMessageW(
                        HWND(window as *mut _),
                        WM_PCA_TARGET_READY,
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

    pub(super) unsafe fn update_pca_detection_status(&self) {
        if !may_publish_install_chrome(self.page, self.advanced_visible, self.progress_visible) {
            return;
        }
        if should_replay_partition_refresh_error(
            self.page,
            self.advanced_visible,
            self.progress_visible,
            self.partition_refresh_error.as_deref(),
        ) {
            if self.handles.is_some() {
                self.set_footer_status(&crate::tr!("刷新分区信息失败，请手动刷新后重试。"));
            }
            return;
        }
        let selection_is_relevant = self.pca_selection_is_relevant();
        if !selection_is_relevant {
            return;
        }
        let Some(_handles) = self.handles else { return };
        if let Some(pending) = pca_pending_status(
            selection_is_relevant,
            self.pca_detection_pending,
            self.pca_target_detection_pending,
        ) {
            let text = match pending {
                PcaPendingStatus::FirmwareCompatibility => {
                    crate::tr!("正在检测 PCA 兼容性，请稍候。")
                }
                PcaPendingStatus::TargetEfiSignature => {
                    crate::tr!("正在检测目标磁盘的 EFI 引导签名...")
                }
            };
            self.set_footer_status(&text);
        } else if let Some(error) = self.pca_target_detection_error.as_ref() {
            self.set_footer_status(error);
        } else if let Some(error) = self.pca_selection_error() {
            self.set_footer_status(&error);
        } else {
            self.set_footer_status(&crate::tr!("目标磁盘 EFI 引导签名检测完成。"));
        }
    }

    unsafe fn selected_target_uses_uefi(&self) -> bool {
        self.selected_install_target().is_some_and(|target| {
            pca_target_uses_uefi(self.app_config.install_prefs.boot_mode, target.style)
        })
    }

    unsafe fn selected_image_supports_pca(&self) -> bool {
        let Some(handles) = self.handles else {
            return false;
        };
        if self.xp_i386_source.is_some() {
            return false;
        }
        let selected = SendMessageW(handles.image_volume, 0x0147, WPARAM(0), LPARAM(0)).0;
        usize::try_from(selected)
            .ok()
            .and_then(|index| self.image_volumes.get(index))
            .is_some_and(|image| {
                lr_core::pca_preflight::supports_pca_selection(
                    image.major_version,
                    image.architecture,
                )
            })
    }

    pub(super) unsafe fn pca_selection_is_relevant(&self) -> bool {
        self.app_config.install_prefs.repair_boot
            && self.selected_target_uses_uefi()
            && self.selected_image_supports_pca()
    }

    pub(super) unsafe fn pca_selection_error(&self) -> Option<String> {
        if !self.pca_selection_is_relevant() {
            return None;
        }
        if let Some(error) = self.pca_target_detection_error.as_ref() {
            let target_error_blocks = pca_target_error_blocks(true);
            if target_error_blocks {
                return Some(error.clone());
            }
        }
        let firmware = self.pca_firmware.as_ref()?;
        if firmware.secure_boot_enabled != Some(true) {
            return None;
        }
        match self.app_config.install_prefs.boot_pca_mode {
            lr_core::boot_pca::BootPcaMode::Pca2011
                if firmware.revokes_pca2011 == Some(true)
                    || firmware.trusts_pca2011 == Some(false) =>
            {
                Some(crate::tr!("当前固件无法启动 PCA2011，引导签名选择无效。"))
            }
            lr_core::boot_pca::BootPcaMode::Pca2023
                if firmware.trusts_pca2023 == Some(false) =>
            {
                Some(crate::tr!("当前固件未信任 PCA2023，引导签名选择无效。"))
            }
            lr_core::boot_pca::BootPcaMode::Auto
                if firmware.revokes_pca2011 == Some(true)
                    && firmware.trusts_pca2023 != Some(true) =>
            {
                Some(crate::tr!(
                    "固件已撤销 PCA2011，但无法确认 PCA2023 信任；请完成固件证书更新，或手动选择 PCA2023。"
                ))
            }
            _ => None,
        }
    }

    fn automatic_pca_label(&self) -> String {
        let use_pca2023 = self.pca_firmware.as_ref().is_some_and(|firmware| {
            firmware.secure_boot_enabled == Some(true)
                && (firmware.trusts_pca2023 == Some(true) || firmware.revokes_pca2011 == Some(true))
        });
        if use_pca2023 {
            crate::tr!("自动（PCA2023）")
        } else {
            crate::tr!("自动（PCA2011）")
        }
    }

    pub(super) unsafe fn update_pca_combo_labels(&self) {
        let Some(handles) = self.handles else { return };
        replace_combo_labels(
            handles.pca_mode,
            &[
                self.automatic_pca_label(),
                "PCA2011".to_owned(),
                "PCA2023".to_owned(),
            ],
        );
    }

    pub(super) unsafe fn update_system_status(&self) {
        if self.handles.is_none() {
            return;
        }
        let info = self.config.system_info.clone();
        if let Some(info) = info {
            self.set_footer_status(&crate::tr!(
                "启动模式: {} | TPM: {} | 安全启动: {}",
                info.boot_mode,
                if info.tpm_enabled {
                    crate::tr!("已启用")
                } else {
                    crate::tr!("未启用")
                },
                if info.secure_boot {
                    crate::tr!("已开启")
                } else {
                    crate::tr!("未开启")
                }
            ));
        } else {
            self.set_footer_status(&crate::tr!("启动模式: 未知 | TPM: 未知 | 安全启动: 未知"));
        }
    }
}
