use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PartitionSelectionKey {
    pub(super) letter: String,
    pub(super) disk_number: Option<u32>,
    pub(super) partition_number: Option<u32>,
    pub(super) total_size_mb: u64,
}

impl From<&crate::core::disk::Partition> for PartitionSelectionKey {
    fn from(partition: &crate::core::disk::Partition) -> Self {
        Self {
            letter: partition.letter.clone(),
            disk_number: partition.disk_number,
            partition_number: partition.partition_number,
            total_size_mb: partition.total_size_mb,
        }
    }
}

impl PartitionSelectionKey {
    pub(super) fn matches(&self, partition: &crate::core::disk::Partition) -> bool {
        match (
            self.disk_number,
            self.partition_number,
            partition.disk_number,
            partition.partition_number,
        ) {
            (Some(expected_disk), Some(expected_partition), Some(disk), Some(partition_number)) => {
                expected_disk == disk
                    && expected_partition == partition_number
                    && self.total_size_mb == partition.total_size_mb
            }
            _ => {
                self.letter.eq_ignore_ascii_case(&partition.letter)
                    && self.total_size_mb == partition.total_size_mb
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct HardwareCopyFeedback {
    pub(super) active: bool,
}

impl HardwareCopyFeedback {
    pub(super) fn start(&mut self) {
        self.active = true;
    }

    pub(super) fn expire(&mut self) {
        self.active = false;
    }

    pub(super) const fn caption_key(self) -> &'static str {
        if self.active {
            "已复制"
        } else {
            "复制信息"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InstallControlSnapshot {
    pub(super) custom_mode_index: isize,
    pub(super) format_partition: bool,
    pub(super) repair_boot: bool,
    pub(super) unattended_install: bool,
    pub(super) auto_reboot: bool,
    pub(super) driver_index: isize,
    pub(super) boot_mode_index: isize,
    pub(super) pca_mode_index: isize,
}

impl InstallControlSnapshot {
    pub(super) fn apply_to(self, prefs: &mut crate::core::ui_state::InstallPrefs) {
        let selected_mode = match self.custom_mode_index {
            1 => lr_core::custom_install::CustomInstallMode::RepartitionAllDisks,
            2 => lr_core::custom_install::CustomInstallMode::DualBoot,
            _ => lr_core::custom_install::CustomInstallMode::ReinstallPartition,
        };
        if prefs.custom_install_plan.mode() != selected_mode {
            prefs.custom_install_plan = lr_core::custom_install::CustomInstallPlan::default();
        }
        prefs.format_partition = self.format_partition;
        prefs.repair_boot = self.repair_boot;
        prefs.unattended_install = self.unattended_install;
        prefs.auto_reboot = self.auto_reboot;
        prefs.run_diskpart_scripts = false;
        prefs.driver_action = match self.driver_index {
            1 => crate::core::ui_state::DriverAction::SaveOnly,
            2 => crate::core::ui_state::DriverAction::None,
            _ => crate::core::ui_state::DriverAction::AutoImport,
        };
        prefs.boot_mode = match self.boot_mode_index {
            1 => crate::core::ui_state::BootModeSelection::UEFI,
            2 => crate::core::ui_state::BootModeSelection::Legacy,
            _ => crate::core::ui_state::BootModeSelection::Auto,
        };
        prefs.boot_pca_mode = match self.pca_mode_index {
            1 => lr_core::boot_pca::BootPcaMode::Pca2011,
            2 => lr_core::boot_pca::BootPcaMode::Pca2023,
            _ => lr_core::boot_pca::BootPcaMode::Auto,
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AdvancedStateBoundary {
    PageExit,
    InstallSnapshot,
    ContextRefresh,
    StorageDefaultsRefresh,
    WindowClose,
}

impl AdvancedStateBoundary {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::PageExit => "page_exit",
            Self::InstallSnapshot => "install_snapshot",
            Self::ContextRefresh => "context_refresh",
            Self::StorageDefaultsRefresh => "storage_defaults_refresh",
            Self::WindowClose => "window_close",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AdvancedStatePolicy {
    pub(super) capture_install_controls: bool,
    pub(super) capture_advanced_controls: bool,
    pub(super) persist_preferences: bool,
}

pub(super) const fn advanced_state_policy(
    advanced_visible: bool,
    boundary: AdvancedStateBoundary,
) -> AdvancedStatePolicy {
    let capture_install_controls = matches!(
        boundary,
        AdvancedStateBoundary::InstallSnapshot | AdvancedStateBoundary::WindowClose
    );
    let persist_preferences = matches!(
        boundary,
        AdvancedStateBoundary::InstallSnapshot | AdvancedStateBoundary::WindowClose
    ) || (advanced_visible
        && matches!(boundary, AdvancedStateBoundary::PageExit));
    AdvancedStatePolicy {
        capture_install_controls,
        capture_advanced_controls: advanced_visible,
        persist_preferences,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WriteTaskKind {
    Confirmed(MutatingToolKind),
    QuickPartitionPending,
    QuickPartitionCompound,
    ExpandC,
    BitLockerManage,
    PeMaintenance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WriteTaskToken {
    pub(super) generation: u64,
    pub(super) kind: WriteTaskKind,
}

#[derive(Default)]
pub(super) struct WriteTaskGate {
    pub(super) generation: u64,
    pub(super) active: Option<WriteTaskToken>,
}

impl WriteTaskGate {
    pub(super) fn try_begin(&mut self, kind: WriteTaskKind) -> Option<WriteTaskToken> {
        if self.active.is_some() {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        let token = WriteTaskToken {
            generation: self.generation,
            kind,
        };
        self.active = Some(token);
        Some(token)
    }

    pub(super) fn finish(&mut self, token: WriteTaskToken) -> bool {
        if self.active != Some(token) {
            return false;
        }
        self.active = None;
        true
    }

    pub(super) fn active(&self) -> Option<WriteTaskToken> {
        self.active
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Install,
    Backup,
    Download,
    Tools,
    Hardware,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ActiveLayoutSurface {
    Progress,
    Advanced,
    Easy,
    Standard(Page),
}

pub(super) fn active_layout_surface(
    progress_visible: bool,
    advanced_visible: bool,
    easy_mode_enabled: bool,
    page: Page,
) -> ActiveLayoutSurface {
    if progress_visible {
        ActiveLayoutSurface::Progress
    } else if advanced_visible {
        ActiveLayoutSurface::Advanced
    } else if easy_mode_enabled {
        ActiveLayoutSurface::Easy
    } else {
        ActiveLayoutSurface::Standard(page)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrimaryStateRefresh {
    Install,
    Backup,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FooterStateRefresh {
    Install,
    Status,
}

pub(super) const fn primary_state_refresh_for_page(page: Page) -> PrimaryStateRefresh {
    match page {
        Page::Install => PrimaryStateRefresh::Install,
        Page::Backup => PrimaryStateRefresh::Backup,
        Page::Download | Page::Tools | Page::Hardware | Page::About => PrimaryStateRefresh::None,
    }
}

pub(super) const fn footer_state_refresh_for_page(page: Page) -> FooterStateRefresh {
    if matches!(page, Page::Install) {
        FooterStateRefresh::Install
    } else {
        FooterStateRefresh::Status
    }
}

pub(super) fn may_publish_install_chrome(
    page: Page,
    advanced_visible: bool,
    progress_visible: bool,
) -> bool {
    page == Page::Install && !advanced_visible && !progress_visible
}

pub(super) fn should_replay_partition_refresh_error(
    page: Page,
    advanced_visible: bool,
    progress_visible: bool,
    partition_refresh_error: Option<&str>,
) -> bool {
    may_publish_install_chrome(page, advanced_visible, progress_visible)
        && partition_refresh_error.is_some()
}

pub(super) fn image_request_start_publishes_chrome(
    page: Page,
    advanced_visible: bool,
    progress_visible: bool,
) -> bool {
    may_publish_install_chrome(page, advanced_visible, progress_visible)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RemoteImageChrome {
    NoInstallableVolumes,
    Ready,
    Failed,
}

pub(super) fn remote_image_chrome_for_page(
    page: Page,
    advanced_visible: bool,
    progress_visible: bool,
    chrome: RemoteImageChrome,
) -> Option<RemoteImageChrome> {
    may_publish_install_chrome(page, advanced_visible, progress_visible).then_some(chrome)
}
