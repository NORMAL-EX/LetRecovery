// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Side-effect-free controller for the native online-download page.
//!
//! The Win32 page owns controls and notifications. This module owns catalogue
//! selection and turns an explicit user action into a validated task plan. It
//! never creates directories, starts aria2, opens files, or performs network
//! requests.

use std::fmt;
use std::path::{Path, PathBuf};

use lr_core::download_integrity::{
    select_expected_hash, validate_download_filename, validate_download_url, DownloadFilenameError,
    DownloadUrlError, IntegrityConfigError, IntegrityRequirement,
};
use lr_core::software_install::SelectedSoftwarePackage;

use crate::download::config::{ConfigManager, OnlineSoftware, OnlineSystem, SoftwareCategory};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceCategory {
    #[default]
    SystemImage,
    Software,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CatalogueState {
    #[default]
    NotLoaded,
    Loading,
    Ready,
    Failed(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoftwareArchitecture {
    #[default]
    X64,
    X86,
    Nt5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadAction {
    Download,
    InstallAfterDownload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DownloadCompletion {
    None,
    OpenSystemImage(PathBuf),
    RunDownloadedInstaller {
        path: PathBuf,
        silent_command: Option<String>,
        requires_admin: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadPlan {
    pub url: String,
    pub save_directory: PathBuf,
    pub filename: String,
    pub integrity: IntegrityRequirement,
    pub completion: DownloadCompletion,
    /// Per-file parallel connections passed explicitly to aria2.
    pub download_threads: u8,
    /// 见 `OnlineSoftware::referer`
    pub referer: Option<String>,
}

pub fn plan_remote_system_image(
    url: &str,
    save_directory: impl AsRef<Path>,
    integrity: IntegrityRequirement,
    allow_insecure_http: bool,
    download_threads: u8,
) -> Result<DownloadPlan, DownloadPlanError> {
    let save_directory = save_directory.as_ref();
    if save_directory.as_os_str().is_empty() {
        return Err(DownloadPlanError::EmptySaveDirectory);
    }
    let validated =
        validate_download_url(url, allow_insecure_http).map_err(DownloadPlanError::InvalidUrl)?;
    let filename = filename_from_url(validated.as_str(), "system.esd")?;
    let downloaded_path = save_directory.join(&filename);
    Ok(DownloadPlan {
        url: validated.into_string(),
        save_directory: save_directory.to_path_buf(),
        filename,
        integrity,
        completion: DownloadCompletion::OpenSystemImage(downloaded_path),
        download_threads: crate::core::app_config::normalize_download_threads(download_threads),
        referer: None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceRow {
    pub name: String,
    pub resource_type: String,
    pub size: String,
    /// 软件的一句话介绍（已翻译）
    pub description: String,
    pub date: String,
    /// 下载后能直接安装：有静默安装命令，或者至少是个安装程序（打开它的窗口让用户自己装）
    pub installable: bool,
    /// 厂商不支持静默安装：装的时候会弹出它自己的窗口，由软件替用户点完
    pub attended: bool,
    /// 有图标可以下载：目录给的，或者认得出版本的系统镜像
    pub icon: bool,
    /// 图标是单色的系统标志
    pub logo: bool,
}

fn silent(software: &OnlineSoftware) -> bool {
    software
        .silent_command
        .as_deref()
        .is_some_and(|command| !command.trim().is_empty())
}

/// 下载下来的是安装程序（不是压缩包、文档）
fn is_installer(filename: &str) -> bool {
    let name = filename.to_ascii_lowercase();
    name.ends_with(".exe") || name.ends_with(".msi")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerIntent {
    SelectCategory(ResourceCategory),
    SelectSoftwareCategory(usize),
    SelectResource(usize),
    RefreshCatalogue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerEffect {
    SelectionChanged,
    RefreshRequested,
}

#[derive(Debug)]
pub enum DownloadPlanError {
    CatalogueUnavailable,
    NoSelection,
    SelectionOutOfRange,
    EmptySaveDirectory,
    InvalidUrl(DownloadUrlError),
    InvalidFilename(DownloadFilenameError),
    InvalidIntegrity(IntegrityConfigError),
    InvalidSilentCommand(String),
}

impl fmt::Display for DownloadPlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CatalogueUnavailable => f.write_str("online catalogue is not ready"),
            Self::NoSelection => f.write_str("no online resource is selected"),
            Self::SelectionOutOfRange => f.write_str("selected online resource no longer exists"),
            Self::EmptySaveDirectory => f.write_str("download save directory is empty"),
            Self::InvalidUrl(error) => write!(f, "{error}"),
            Self::InvalidFilename(error) => write!(f, "{error}"),
            Self::InvalidIntegrity(error) => write!(f, "{error}"),
            Self::InvalidSilentCommand(error) => {
                write!(f, "invalid silent install command: {error}")
            }
        }
    }
}

impl std::error::Error for DownloadPlanError {}

#[derive(Clone, Debug, Default)]
pub struct NativeDownloadController {
    state: CatalogueState,
    /// Only the catalogue fetched through LetRecovery's fixed HTTPS endpoint
    /// may opt its selected legacy entries into HTTP transport.  This is kept
    /// separate from the user's explicit compatibility switch so arbitrary or
    /// locally constructed catalogues remain HTTPS-only by default.
    trusted_remote_legacy_http: bool,
    category: ResourceCategory,
    selected_system: Option<usize>,
    selected_software: Option<usize>,
    selected_software_category: usize,
    systems: Vec<OnlineSystem>,
    software_categories: Vec<SoftwareCategory>,
    vmware_tools: Option<OnlineSoftware>,
}

impl NativeDownloadController {
    pub fn state(&self) -> &CatalogueState {
        &self.state
    }

    pub const fn category(&self) -> ResourceCategory {
        self.category
    }

    pub fn begin_refresh(&mut self) {
        self.state = CatalogueState::Loading;
    }

    pub fn fail_refresh(&mut self, message: impl Into<String>) {
        self.state = CatalogueState::Failed(message.into());
    }

    /// Replaces the visible catalogue after the existing remote loader has
    /// completed. Network access remains outside this controller.
    pub fn replace_catalogue(&mut self, config: &ConfigManager) {
        self.replace_catalogue_inner(config, false);
    }

    /// Replaces the catalogue obtained from LetRecovery's fixed HTTPS service.
    ///
    /// The service still publishes historical HTTP URLs for some Microsoft
    /// images and third-party software.  Only URLs selected verbatim from this
    /// HTTPS-delivered catalogue receive that compatibility exception; other
    /// catalogues and arbitrary URLs remain subject to the explicit opt-in.
    pub(crate) fn replace_trusted_remote_catalogue(&mut self, config: &ConfigManager) {
        self.replace_catalogue_inner(config, true);
    }

    fn replace_catalogue_inner(&mut self, config: &ConfigManager, trusted_remote: bool) {
        self.systems.clone_from(&config.systems);
        self.software_categories =
            if config.software_categories.is_empty() && !config.software_list.is_empty() {
                vec![SoftwareCategory {
                    id: "legacy".into(),
                    name: "软件".into(),
                    description: String::new(),
                    items: config.software_list.clone(),
                }]
            } else {
                config.software_categories.clone()
            };
        self.trusted_remote_legacy_http = trusted_remote;
        self.vmware_tools = config.vmware_tools_entry().cloned();
        self.clamp_selections();
        self.state = CatalogueState::Ready;
    }

    /// Returns the ordinary preinstallation catalogue. VMware Tools is intentionally excluded:
    /// it has its own environment-gated checkbox on the advanced-options page.
    pub fn preinstall_software_categories(&self) -> Vec<SoftwareCategory> {
        if !matches!(self.state, CatalogueState::Ready) {
            return Vec::new();
        }
        self.software_categories
            .iter()
            .filter_map(|category| {
                let items = category
                    .items
                    .iter()
                    .filter(|software| {
                        // 第一次进桌面时补下载用的不是 aria2，带不了 Referer
                        !software.vm_tools
                            && software.referer.is_none()
                            && (silent(software) || software.auto_install.is_some())
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                (!items.is_empty()).then(|| SoftwareCategory {
                    id: category.id.clone(),
                    name: category.name.clone(),
                    description: category.description.clone(),
                    items,
                })
            })
            .collect()
    }

    pub fn vmware_tools_entry(&self) -> Option<&OnlineSoftware> {
        matches!(self.state, CatalogueState::Ready)
            .then_some(self.vmware_tools.as_ref())
            .flatten()
    }

    pub fn selected_package(software: &OnlineSoftware) -> Option<SelectedSoftwarePackage> {
        if software.referer.is_some() {
            return None;
        }
        // 不支持静默安装、但知道怎么点的，也能预装
        let (silent_command, auto_install) = if silent(software) {
            (software.silent_command.clone()?, None)
        } else {
            let hints = software.auto_install.clone()?;
            (
                lr_core::software_install::PLAIN_COMMAND.to_owned(),
                Some(hints),
            )
        };
        Some(SelectedSoftwarePackage {
            id: software.id.clone(),
            name: software.name.clone(),
            download_url: software.download_url.clone(),
            filename: software.filename.clone(),
            silent_command,
            requires_admin: software.requires_admin,
            auto_install,
            // 写错的当作没有，不影响安装
            sha256: software
                .sha256
                .clone()
                .filter(|sum| sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit())),
        })
    }

    pub fn apply_intent(&mut self, intent: ControllerIntent) -> ControllerEffect {
        match intent {
            ControllerIntent::SelectCategory(category) => {
                self.category = category;
                ControllerEffect::SelectionChanged
            }
            ControllerIntent::SelectSoftwareCategory(index) => {
                self.selected_software_category = index;
                self.selected_software = None;
                ControllerEffect::SelectionChanged
            }
            ControllerIntent::SelectResource(index) => {
                *self.active_selection_mut() = Some(index);
                ControllerEffect::SelectionChanged
            }
            ControllerIntent::RefreshCatalogue => {
                self.begin_refresh();
                ControllerEffect::RefreshRequested
            }
        }
    }

    pub fn selected_index(&self) -> Option<usize> {
        match self.category {
            ResourceCategory::SystemImage => self.selected_system,
            ResourceCategory::Software => self.selected_software,
        }
    }

    pub fn software_category_names(&self) -> Vec<String> {
        self.software_categories
            .iter()
            .map(|category| crate::utils::i18n::translate_catalogue(&category.name))
            .collect()
    }

    pub const fn selected_software_category(&self) -> usize {
        self.selected_software_category
    }

    /// 指定分类里的一个软件
    pub fn system_at(&self, index: usize) -> Option<&OnlineSystem> {
        self.systems.get(index)
    }

    /// 分类在目录里的标识（“browser”等）
    pub fn software_category_id(&self, category: usize) -> &str {
        self.software_categories
            .get(category)
            .map_or("", |category| category.id.as_str())
    }

    pub fn software_at(&self, category: usize, index: usize) -> Option<&OnlineSoftware> {
        self.software_categories.get(category)?.items.get(index)
    }

    fn active_software(&self) -> &[OnlineSoftware] {
        self.software_categories
            .get(self.selected_software_category)
            .map(|category| category.items.as_slice())
            .unwrap_or_default()
    }

    pub fn rows(&self) -> Vec<ResourceRow> {
        match self.category {
            ResourceCategory::SystemImage => self
                .systems
                .iter()
                .map(|system| ResourceRow {
                    // Server catalogue text is Simplified Chinese; translate the visible row only.
                    name: crate::utils::i18n::translate_catalogue(&system.display_name),
                    resource_type: if system.is_win11 {
                        "Windows 11"
                    } else {
                        "Windows 10"
                    }
                    .into(),
                    size: String::new(),
                    description: String::new(),
                    date: String::new(),
                    installable: true,
                    attended: false,
                    icon: system_icon(system).is_some(),
                    logo: system_icon(system).is_some_and(|(_, logo)| logo),
                })
                .collect(),
            ResourceCategory::Software => self
                .active_software()
                .iter()
                .map(|software| ResourceRow {
                    name: crate::utils::i18n::translate_catalogue(&software.name),
                    resource_type: software.version.clone().unwrap_or_default(),
                    size: software.file_size.trim().to_owned(),
                    description: crate::utils::i18n::translate_catalogue(&software.description),
                    date: software.update_date.trim().to_owned(),
                    installable: silent(software) || is_installer(&software.filename),
                    attended: !silent(software),
                    icon: crate::core::item_icons::usable(software.icon_url.as_deref()),
                    logo: false,
                })
                .collect(),
        }
    }

    pub fn plan_selected(
        &self,
        action: DownloadAction,
        save_directory: impl AsRef<Path>,
        architecture: SoftwareArchitecture,
        allow_insecure_http: bool,
        download_threads: u8,
    ) -> Result<DownloadPlan, DownloadPlanError> {
        if self.state != CatalogueState::Ready {
            return Err(DownloadPlanError::CatalogueUnavailable);
        }
        let save_directory = save_directory.as_ref();
        if save_directory.as_os_str().is_empty() {
            return Err(DownloadPlanError::EmptySaveDirectory);
        }
        let index = self
            .selected_index()
            .ok_or(DownloadPlanError::NoSelection)?;

        let allow_catalogue_http = allow_insecure_http || self.trusted_remote_legacy_http;
        let (url, filename, completion_kind, sha256, md5) = match self.category {
            ResourceCategory::SystemImage => {
                let system = self
                    .systems
                    .get(index)
                    .ok_or(DownloadPlanError::SelectionOutOfRange)?;
                let validated = validate_download_url(&system.download_url, allow_catalogue_http)
                    .map_err(DownloadPlanError::InvalidUrl)?;
                let filename = match system.filename.as_deref().filter(|value| !value.is_empty()) {
                    Some(filename) => {
                        validate_download_filename(filename)
                            .map_err(DownloadPlanError::InvalidFilename)?;
                        filename.to_string()
                    }
                    None => filename_from_url(validated.as_str(), "system.iso")?,
                };
                (
                    validated.into_string(),
                    filename,
                    CompletionKind::SystemImage,
                    system.sha256.clone(),
                    system.md5.clone(),
                )
            }
            ResourceCategory::Software => {
                let software = self
                    .active_software()
                    .get(index)
                    .ok_or(DownloadPlanError::SelectionOutOfRange)?;
                let source = select_software_source(software, architecture);
                let url = source.url;
                let validated = validate_download_url(url, allow_catalogue_http)
                    .map_err(DownloadPlanError::InvalidUrl)?;
                validate_download_filename(&software.filename)
                    .map_err(DownloadPlanError::InvalidFilename)?;
                (
                    validated.into_string(),
                    software.filename.clone(),
                    CompletionKind::Executable,
                    source.sha256.map(str::to_owned),
                    source.md5.map(str::to_owned),
                )
            }
        };

        // Hashes remain optional for compatibility with the current public catalogue.  When the
        // fixed service starts publishing them, they must not be discarded on the way to the
        // executor; a malformed declared hash is still a fail-closed configuration error.
        let integrity = select_expected_hash(sha256.as_deref(), md5.as_deref())
            .map_err(DownloadPlanError::InvalidIntegrity)?;
        let downloaded_path = save_directory.join(&filename);
        let completion = match (action, completion_kind) {
            (DownloadAction::Download, _) => DownloadCompletion::None,
            (DownloadAction::InstallAfterDownload, CompletionKind::SystemImage) => {
                DownloadCompletion::OpenSystemImage(downloaded_path)
            }
            (DownloadAction::InstallAfterDownload, CompletionKind::Executable) => {
                let software = self
                    .active_software()
                    .get(index)
                    .ok_or(DownloadPlanError::SelectionOutOfRange)?;
                if let Some(template) = software.silent_command.as_deref() {
                    lr_core::software_install::parse_silent_install_template(
                        template,
                        &downloaded_path,
                    )
                    .map_err(|error| DownloadPlanError::InvalidSilentCommand(error.to_string()))?;
                }
                DownloadCompletion::RunDownloadedInstaller {
                    path: downloaded_path,
                    silent_command: software.silent_command.clone(),
                    requires_admin: software.requires_admin,
                }
            }
        };

        let referer = match self.category {
            ResourceCategory::SystemImage => None,
            ResourceCategory::Software => self
                .active_software()
                .get(index)
                .and_then(|software| software.referer.clone())
                .filter(|referer| is_plain_https(referer)),
        };
        Ok(DownloadPlan {
            url,
            save_directory: save_directory.to_path_buf(),
            filename,
            integrity,
            completion,
            download_threads: crate::core::app_config::normalize_download_threads(download_threads),
            referer,
        })
    }

    fn active_selection_mut(&mut self) -> &mut Option<usize> {
        match self.category {
            ResourceCategory::SystemImage => &mut self.selected_system,
            ResourceCategory::Software => &mut self.selected_software,
        }
    }

    fn clamp_selections(&mut self) {
        if self
            .selected_system
            .is_some_and(|i| i >= self.systems.len())
        {
            self.selected_system = None;
        }
        if self.selected_software_category >= self.software_categories.len() {
            self.selected_software_category = 0;
            self.selected_software = None;
        }
        if self
            .selected_software
            .is_some_and(|i| i >= self.active_software().len())
        {
            self.selected_software = None;
        }
    }
}

#[derive(Clone, Copy)]
enum CompletionKind {
    SystemImage,
    Executable,
}

struct SoftwareSource<'a> {
    url: &'a str,
    sha256: Option<&'a str>,
    md5: Option<&'a str>,
}

/// 目录里写的 Referer 要放进请求头：只认普通的网址，不能夹带换行
fn is_plain_https(text: &str) -> bool {
    text.starts_with("https://") && text.bytes().all(|b| b.is_ascii_graphic())
}

fn select_software_source(
    software: &OnlineSoftware,
    architecture: SoftwareArchitecture,
) -> SoftwareSource<'_> {
    match architecture {
        SoftwareArchitecture::X64 => SoftwareSource {
            url: &software.download_url,
            sha256: software.sha256.as_deref(),
            md5: software.md5.as_deref(),
        },
        SoftwareArchitecture::X86 => match software.download_url_x86.as_deref() {
            Some(url) => SoftwareSource {
                url,
                sha256: software.sha256_x86.as_deref(),
                md5: software.md5_x86.as_deref(),
            },
            None => SoftwareSource {
                url: &software.download_url,
                sha256: software.sha256.as_deref(),
                md5: software.md5.as_deref(),
            },
        },
        SoftwareArchitecture::Nt5 => {
            if let Some(url) = software.download_url_nt5.as_deref() {
                SoftwareSource {
                    url,
                    sha256: software.sha256_nt5.as_deref(),
                    md5: software.md5_nt5.as_deref(),
                }
            } else if let Some(url) = software.download_url_x86.as_deref() {
                SoftwareSource {
                    url,
                    sha256: software.sha256_x86.as_deref(),
                    md5: software.md5_x86.as_deref(),
                }
            } else {
                SoftwareSource {
                    url: &software.download_url,
                    sha256: software.sha256.as_deref(),
                    md5: software.md5.as_deref(),
                }
            }
        }
    }
}

fn filename_from_url(url: &str, fallback: &str) -> Result<String, DownloadPlanError> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let filename = path
        .rsplit('/')
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_string();
    validate_download_filename(&filename).map_err(DownloadPlanError::InvalidFilename)?;
    Ok(filename)
}

/// 系统镜像的图标：(地址, 是不是单色的系统标志)。目录写了就用目录的
pub fn system_icon(system: &OnlineSystem) -> Option<(String, bool)> {
    use crate::core::item_icons;
    match system.icon_url.as_deref() {
        Some(url) if item_icons::usable(Some(url)) => Some((url.to_owned(), false)),
        _ => item_icons::system_logo(&system.display_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ConfigManager {
        ConfigManager {
            systems: vec![OnlineSystem {
                download_url: "https://example.com/Windows11.iso".into(),
                display_name: "Windows 11".into(),
                is_win11: true,
                icon_url: None,
                filename: None,
                md5: None,
                sha256: None,
            }],
            software_list: vec![OnlineSoftware {
                id: "tool".into(),
                name: "Tool".into(),
                file_size: "1 MB".into(),
                version: Some("1.0".into()),
                download_url: "https://example.com/tool-x64.exe".into(),
                download_url_x86: Some("https://example.com/tool-x86.exe".into()),
                download_url_nt5: Some("https://example.com/tool-nt5.exe".into()),
                filename: "tool.exe".into(),
                silent_command: Some("{installer} /S".into()),
                requires_admin: true,
                ..OnlineSoftware::default()
            }],
            ..Default::default()
        }
    }

    /// 向日葵的下载站只认从官网点过来的：下载时带上，也不能放进预装（补下载时带不了）
    #[test]
    fn software_that_needs_a_referer() {
        let referer = "https://sunlogin.oray.com/download";
        let mut config = config();
        config.software_list[0].referer = Some(referer.into());
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectCategory(ResourceCategory::Software));
        controller.apply_intent(ControllerIntent::SelectResource(0));
        let plan = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap();
        assert_eq!(plan.referer.as_deref(), Some(referer));
        assert!(controller.preinstall_software_categories().is_empty());
        assert!(NativeDownloadController::selected_package(&config.software_list[0]).is_none());
        assert!(is_plain_https("https://sunlogin.oray.com/download"));
        assert!(!is_plain_https("https://a/\r\nX-Evil: 1"));
        assert!(!is_plain_https("http://a/"));
    }

    #[test]
    fn system_install_plan_is_validated_and_points_to_downloaded_image() {
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config());
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let plan = controller
            .plan_selected(
                DownloadAction::InstallAfterDownload,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap();

        assert_eq!(plan.filename, "Windows11.iso");
        assert_eq!(plan.integrity, IntegrityRequirement::NotProvided);
        assert_eq!(
            plan.completion,
            DownloadCompletion::OpenSystemImage(PathBuf::from(r"D:\Downloads\Windows11.iso"))
        );
    }

    #[test]
    fn remote_install_plan_preserves_url_and_download_destination() {
        let plan = plan_remote_system_image(
            "https://example.com/install.esd?token=redacted",
            r"D:\Downloads",
            IntegrityRequirement::NotProvided,
            false,
            32,
        )
        .unwrap();
        assert_eq!(plan.filename, "install.esd");
        assert_eq!(plan.url, "https://example.com/install.esd?token=redacted");
        assert_eq!(
            plan.completion,
            DownloadCompletion::OpenSystemImage(PathBuf::from(r"D:\Downloads\install.esd"))
        );
    }

    #[test]
    fn arbitrary_remote_install_plan_rejects_http_without_opt_in() {
        assert!(plan_remote_system_image(
            "http://example.com/install.wim",
            r"D:\Downloads",
            IntegrityRequirement::NotProvided,
            false,
            16,
        )
        .is_err());

        let explicitly_allowed = plan_remote_system_image(
            "http://example.com/install.iso?token=redacted",
            r"D:\Downloads",
            IntegrityRequirement::NotProvided,
            true,
            16,
        )
        .unwrap();
        assert_eq!(
            explicitly_allowed.url,
            "http://example.com/install.iso?token=redacted"
        );
        assert_eq!(explicitly_allowed.filename, "install.iso");
    }

    #[test]
    fn declared_system_sha256_reaches_the_download_executor() {
        let mut config = config();
        config.systems[0].filename = Some("server-name.esd".into());
        config.systems[0].sha256 =
            Some("BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD".into());
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let plan = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap();

        assert_eq!(plan.filename, "server-name.esd");
        assert!(matches!(plan.integrity, IntegrityRequirement::Required(_)));
    }

    #[test]
    fn alternate_architecture_never_reuses_the_x64_hash() {
        let mut config = config();
        config.software_list[0].sha256 =
            Some("BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD".into());
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectCategory(ResourceCategory::Software));
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let plan = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X86,
                false,
                16,
            )
            .unwrap();

        assert_eq!(plan.integrity, IntegrityRequirement::NotProvided);
    }

    #[test]
    fn software_architecture_urls_preserve_nt5_and_x86_fallbacks() {
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config());
        controller.apply_intent(ControllerIntent::SelectCategory(ResourceCategory::Software));
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let plan = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::Nt5,
                false,
                16,
            )
            .unwrap();
        assert_eq!(plan.url, "https://example.com/tool-nt5.exe");
        assert_eq!(plan.completion, DownloadCompletion::None);
    }

    #[test]
    fn http_requires_explicit_compatibility_opt_in() {
        let mut config = config();
        config.systems[0].download_url = "http://example.com/system.iso".into();
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let error = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap_err();
        assert!(matches!(
            error,
            DownloadPlanError::InvalidUrl(DownloadUrlError::HttpRequiresOptIn)
        ));
    }

    #[test]
    fn fixed_https_catalogue_may_preserve_its_selected_legacy_http_url() {
        let mut config = config();
        config.software_list[0].download_url =
            "http://pan.yyej.com/f/example/legacy-tool.exe".into();
        let mut controller = NativeDownloadController::default();
        controller.replace_trusted_remote_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectCategory(ResourceCategory::Software));
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let plan = controller
            .plan_selected(
                DownloadAction::InstallAfterDownload,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap();

        assert_eq!(plan.url, "http://pan.yyej.com/f/example/legacy-tool.exe");
        assert_eq!(
            plan.completion,
            DownloadCompletion::RunDownloadedInstaller {
                path: PathBuf::from(r"D:\Downloads\tool.exe"),
                silent_command: Some("{installer} /S".into()),
                requires_admin: true,
            }
        );
    }

    #[test]
    fn replacing_trusted_catalogue_with_local_data_revokes_http_compatibility() {
        let mut config = config();
        config.systems[0].download_url = "http://example.com/system.iso".into();
        let mut controller = NativeDownloadController::default();
        controller.replace_trusted_remote_catalogue(&config);
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let error = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap_err();
        assert!(matches!(
            error,
            DownloadPlanError::InvalidUrl(DownloadUrlError::HttpRequiresOptIn)
        ));
    }

    #[test]
    fn server_filename_cannot_escape_save_directory() {
        let mut config = config();
        config.software_list[0].filename = r"..\evil.exe".into();
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config);
        controller.apply_intent(ControllerIntent::SelectCategory(ResourceCategory::Software));
        controller.apply_intent(ControllerIntent::SelectResource(0));

        let error = controller
            .plan_selected(
                DownloadAction::Download,
                r"D:\Downloads",
                SoftwareArchitecture::X64,
                false,
                16,
            )
            .unwrap_err();
        assert!(matches!(
            error,
            DownloadPlanError::InvalidFilename(DownloadFilenameError::PathComponent)
        ));
    }

    #[test]
    fn selection_is_cleared_when_refreshed_catalogue_shrinks() {
        let mut controller = NativeDownloadController::default();
        controller.replace_catalogue(&config());
        controller.apply_intent(ControllerIntent::SelectResource(8));
        controller.replace_catalogue(&config());
        assert_eq!(controller.selected_index(), None);
    }
}
