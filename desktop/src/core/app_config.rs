// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 应用配置模块
//! 管理 config.json 配置文件，用于存储用户偏好设置

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::utils::path::get_exe_dir;

static CONFIG_WRITE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn config_write_lock() -> &'static Mutex<()> {
    CONFIG_WRITE_LOCK.get_or_init(|| Mutex::new(()))
}

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 小白模式是否启用
    #[serde(default)]
    pub easy_mode_enabled: bool,

    /// 使用模式：beginner（小白）/ normal（正常，默认）/ advanced（高级）。小白模式与
    /// `easy_mode_enabled` 始终同步；未知值按正常模式处理，不会让整个配置文件解析失败。
    #[serde(default, deserialize_with = "deserialize_ui_mode")]
    pub ui_mode: UiMode,

    /// 已同意的用户协议版本。小于 [`CURRENT_TERMS_VERSION`] 时启动会先显示欢迎页。
    #[serde(default)]
    pub accepted_terms_version: u32,

    /// 是否已关闭小白模式提示（在非小白模式下显示的提示）
    #[serde(default)]
    pub easy_mode_tip_dismissed: bool,

    /// 是否已关闭小白模式下的设置提示
    #[serde(default)]
    pub easy_mode_settings_tip_dismissed: bool,

    /// 是否启用日志记录（默认启用）
    #[serde(default = "default_log_enabled")]
    pub log_enabled: bool,

    /// 自动反馈模式：disabled、normal、normal_and_pe（默认 normal_and_pe）
    #[serde(default = "default_automatic_feedback_mode")]
    pub automatic_feedback_mode: String,

    /// 将当前 Wi-Fi 配置和本机无线网卡驱动交接给支持网络运行时的 PE（需换用带 Wi-Fi 的 PE WIM）；
    /// 默认关闭。
    #[serde(default)]
    pub pe_network_enabled: bool,

    /// 日志保留天数（默认7天）
    #[serde(default = "default_log_retention_days")]
    pub log_retention_days: u32,

    /// 界面语言代码（默认 "zh-CN"）
    #[serde(default = "default_language")]
    pub language: String,

    /// PE 配置缓存（原 pe_cache.json，已并入 config.json）
    #[serde(default)]
    pub pe_cache: crate::download::config::PeCache,

    /// WIM 镜像引擎：0=libwim（默认，内置），1=wimgapi（系统原生 API）
    #[serde(default)]
    pub wim_engine: u8,

    /// 旧版高级模式开关，仅用于读取旧配置；加载后固定关闭且保存时不再写回。
    #[serde(default, skip_serializing)]
    pub enable_advanced_options: bool,

    /// 在安装/备份页显示 CLI 自动化配置导出按钮。该高级入口默认关闭。
    #[serde(default)]
    pub automation_export_enabled: bool,

    /// 在正常系统端工具箱显示“进入 PE 维护环境”。缺省和 false 均不暴露该高级入口。
    #[serde(default)]
    pub pe_maintenance_entry_enabled: bool,

    /// Compatibility switch for trusted deployments that still publish HTTP
    /// download URLs. HTTPS remains the secure default.
    #[serde(default)]
    pub allow_insecure_http_downloads: bool,

    /// 单个下载任务使用的并行分片数，只接受 8、16、32 三档。aria2 的单服务器
    /// 连接上限仍限制为 16；旧配置没有此字段时保持迁移前的 16 连接行为。
    #[serde(default = "default_download_threads")]
    pub download_threads: u8,

    /// 在线下载的保存位置（“关于”页设置）。缺省时使用程序目录下的 `downloads`；只有用户改过
    /// 才写入配置文件，发布包的默认配置不包含此字段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_directory: Option<String>,

    /// 新界面的应用主题：0 跟随系统、1 浅色、2 深色。旧配置没有此字段时跟随系统。
    #[serde(default)]
    pub ui_theme: u8,

    /// 「系统安装」页选项偏好（记住上次勾选状态，下次启动自动恢复）。
    #[serde(default)]
    pub install_prefs: crate::core::ui_state::InstallPrefs,

    /// 分散暂存：为 true 时经 PE 安装不再尝试缩卷新建数据分区（不调用 VDS 与存储管理 API），
    /// 直接使用已有分区。已有某个分区能装下全部文件时只用它；否则把镜像、驱动等按需分散到
    /// 多个已有分区。缺省为 false：先按原逻辑选择或新建数据分区，只有缩卷建分区失败或无处可放时
    /// 才自动改用分散暂存。
    #[serde(default)]
    pub scattered_staging_enabled: bool,

    /// 自动检查更新：主窗口创建后在后台检查新版本并提示升级（默认开启）。bin\pe 中的 PE 镜像被修改后，
    /// 升级提示里选择“禁用更新功能”会关闭此项并保留修改过的镜像和当前版本；它只停止检查和升级，
    /// 系统安装、备份等功能不受影响。用户可在关于页重新勾选。
    #[serde(default = "default_update_check_enabled")]
    pub update_check_enabled: bool,

    /// 显示主页（默认开启）。关闭后启动直接进入“系统安装”，时间与新版本提示改在那一页显示。
    #[serde(default = "default_home_page_enabled")]
    pub home_page_enabled: bool,

    /// 安装环境使用兼容显示模式（BCD `vga`）。上次重启后没能进入 PE 时自动打开，也可以在设置里改（issue #26）。
    #[serde(default)]
    pub pe_compatible_display: bool,

    /// 上次自动选的下载位置。没有指定下载位置时，还放得下就继续用它。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_download_directory: Option<String>,

    /// 上次备份系统成功的时间（Unix 秒，0 = 没有备份过）。主页据此提醒。
    #[serde(default, skip_serializing_if = "is_zero")]
    pub last_backup_at: i64,

    /// 看过的公告（服务器给出的标识）。看过的不再显示；只留最近的一批。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read_announcements: Vec<String>,

    /// 软件的默认安装位置：每个软件装到它下面同名的文件夹。没有设置时用安装程序自己的默认位置（issue #29）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_install_root: Option<String>,

    /// 单独指定过安装位置的软件：目录里的软件标识 → 完整路径
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub software_install_dirs: std::collections::BTreeMap<String, String>,
}

/// 当前用户协议版本。协议内容有实质变化时加一，所有用户会在下次启动时重新确认。
pub const CURRENT_TERMS_VERSION: u32 = 2;

/// 界面使用模式。小白模式只保留一键重装；正常模式隐藏少用的高级设置；高级模式显示全部。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiMode {
    Beginner,
    #[default]
    Normal,
    Advanced,
}

fn deserialize_ui_mode<'de, D>(deserializer: D) -> Result<UiMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value.as_str() {
        Some("beginner") => UiMode::Beginner,
        Some("advanced") => UiMode::Advanced,
        _ => UiMode::Normal,
    })
}

fn is_zero(value: &i64) -> bool {
    *value == 0
}

/// 日志默认启用
fn default_log_enabled() -> bool {
    true
}

/// 主页默认显示；旧配置没有该字段时同样显示。
fn default_home_page_enabled() -> bool {
    true
}

/// 自动检查更新默认开启；旧配置没有该字段时同样开启。
fn default_update_check_enabled() -> bool {
    true
}

/// 日志默认保留7天
fn default_automatic_feedback_mode() -> String {
    String::from("normal_and_pe")
}

fn default_log_retention_days() -> u32 {
    7
}

/// 默认语言为简体中文
fn default_language() -> String {
    String::from("zh-CN")
}

/// 把旧配置或损坏配置归一到 UI 暴露的 8、16、32 三档。
///
/// 12 和 24 是相邻档位的中点；中点选择更高一档，避免旧的较大配置被意外降得
/// 过低。aria2 的 `max-connection-per-server` 会在执行边界单独限制为 16。
pub const fn normalize_download_threads(threads: u8) -> u8 {
    match threads {
        0..=11 => 8,
        12..=23 => 16,
        _ => 32,
    }
}

const fn default_download_threads() -> u8 {
    16
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            easy_mode_enabled: false,
            ui_mode: UiMode::Normal,
            accepted_terms_version: 0,
            easy_mode_tip_dismissed: false,
            easy_mode_settings_tip_dismissed: false,
            log_enabled: true, // 日志默认启用
            automatic_feedback_mode: default_automatic_feedback_mode(),
            pe_network_enabled: false,
            log_retention_days: 7,           // 默认保留7天
            language: String::from("zh-CN"), // 默认简体中文
            pe_cache: crate::download::config::PeCache::default(),
            wim_engine: 0, // 默认 libwim
            enable_advanced_options: false,
            automation_export_enabled: false,
            pe_maintenance_entry_enabled: false,
            allow_insecure_http_downloads: false,
            download_threads: default_download_threads(),
            download_directory: None,
            ui_theme: 0,
            install_prefs: crate::core::ui_state::InstallPrefs::default(),
            scattered_staging_enabled: false,
            update_check_enabled: true,
            home_page_enabled: true,
            pe_compatible_display: false,
            auto_download_directory: None,
            last_backup_at: 0,
            read_announcements: Vec::new(),
            software_install_root: None,
            software_install_dirs: std::collections::BTreeMap::new(),
        }
    }
}

impl AppConfig {
    /// 获取配置文件路径
    fn get_config_path() -> PathBuf {
        get_exe_dir().join("config.json")
    }

    /// 从文件加载配置
    /// 如果文件不存在或解析失败，返回默认配置
    ///
    /// 注意：此方法可能在日志系统初始化之前被调用，
    /// 因此使用 load_silent() 进行静默加载
    pub fn load() -> Self {
        Self::load_silent()
    }

    /// Strict loader for automation safety boundaries. Unlike GUI preference loading, a present
    /// but unreadable or malformed file is an error and must not become an empty/default catalog.
    pub(crate) fn load_strict() -> anyhow::Result<Self> {
        let config_path = Self::get_config_path();
        if !config_path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&config_path)
            .map_err(|error| anyhow::anyhow!("read {}: {error}", config_path.display()))?;
        let config = serde_json::from_str::<Self>(&content)
            .map_err(|error| anyhow::anyhow!("parse {}: {error}", config_path.display()))?;
        Ok(config.normalized())
    }

    /// Automation may explicitly ask to inherit the adjacent GUI preferences.  In that mode a
    /// missing file is not equivalent to the application's defaults: it would make the automated
    /// run differ silently from the configuration the operator asked us to reproduce.
    pub(crate) fn load_required_strict() -> anyhow::Result<Self> {
        let config_path = Self::get_config_path();
        if !config_path.exists() {
            anyhow::bail!(
                "required adjacent application configuration is missing: {}",
                config_path.display()
            );
        }
        Self::load_strict()
    }

    /// 静默加载配置（不输出日志）
    /// 用于在日志系统初始化之前加载配置
    fn load_silent() -> Self {
        let config_path = Self::get_config_path();

        if !config_path.exists() {
            return Self::default();
        }

        match std::fs::read_to_string(&config_path) {
            Ok(content) => serde_json::from_str::<AppConfig>(&content)
                .map(Self::normalized)
                .unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    fn write_atomic(&self, config_path: &Path) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        let directory = config_path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("config.json path has no parent directory"))?;
        let (temporary, mut file) = lr_core::scoped_temp_file::ScopedTempFile::create_writer_in(
            directory, "config", "json",
        )?;
        file.write_all(content.as_bytes())?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        temporary.persist_replace(config_path)?;
        log::info!("配置文件已保存");
        Ok(())
    }

    fn merge_latest_pe_cache(&self, latest: Self) -> Self {
        let mut merged = self.clone();
        merged.pe_cache = latest.pe_cache;
        merged
    }

    /// 保存普通应用配置。
    ///
    /// PE 目录由异步在线目录刷新独立维护，因此这里必须在同一写锁内重新读取并
    /// 保留磁盘上的最新 PE 缓存，避免窗口持有的旧快照把刚写入的目录覆盖为空。
    pub fn save(&self) -> anyhow::Result<()> {
        let _guard = config_write_lock()
            .lock()
            .map_err(|_| anyhow::anyhow!("config.json write lock is poisoned"))?;
        let config_path = Self::get_config_path();
        self.merge_latest_pe_cache(Self::load_silent())
            .write_atomic(&config_path)
    }

    /// 只替换 PE 目录缓存，同时保留磁盘上最新的用户偏好。
    pub(crate) fn replace_pe_cache(
        pe_cache: crate::download::config::PeCache,
    ) -> anyhow::Result<()> {
        let _guard = config_write_lock()
            .lock()
            .map_err(|_| anyhow::anyhow!("config.json write lock is poisoned"))?;
        let config_path = Self::get_config_path();
        let mut latest = Self::load_silent();
        latest.pe_cache = pe_cache;
        latest.write_atomic(&config_path)
    }

    fn normalized(mut self) -> Self {
        // 日志是排查问题的唯一依据，界面不再提供关闭开关；旧配置里的 false 也按开启处理。
        self.log_enabled = true;
        if self.easy_mode_enabled {
            self.ui_mode = UiMode::Beginner;
        } else if self.ui_mode == UiMode::Beginner {
            self.easy_mode_enabled = true;
        }
        if !matches!(
            self.automatic_feedback_mode.as_str(),
            "disabled" | "normal" | "normal_and_pe"
        ) {
            self.automatic_feedback_mode = default_automatic_feedback_mode();
        }
        self.download_threads = normalize_download_threads(self.download_threads);
        // The removed global Advanced Mode and DiskPart switches remain readable for compatibility
        // but can never be re-enabled. Supported installation advanced options keep their ordinary
        // persisted preferences; sensitive and session-only fields are already `serde(skip)`.
        self.enable_advanced_options = false;
        self.install_prefs.advanced_options.apply_runtime_defaults();
        self.install_prefs.run_diskpart_scripts = false;
        self
    }

    pub fn ui_mode(&self) -> UiMode {
        self.ui_mode
    }

    /// 切换使用模式并保存。小白模式与旧的 `easy_mode_enabled` 同步。
    pub fn set_ui_mode(&mut self, mode: UiMode) {
        // Builds without easy mode never enter it, whatever an old config or dialog says.
        let mode = if mode == UiMode::Beginner && !lr_core::branding::feature::EASY_MODE {
            UiMode::Normal
        } else {
            mode
        };
        self.ui_mode = mode;
        self.easy_mode_enabled = mode == UiMode::Beginner;
        self.enable_advanced_options = false;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 自动化导出按钮只在高级模式下出现，即使旧配置里打开过。
    pub fn automation_export_visible(&self) -> bool {
        lr_core::branding::feature::AUTOMATION_EXPORT
            && self.automation_export_enabled
            && self.ui_mode == UiMode::Advanced
    }

    /// 是否需要显示首次启动欢迎页（选择使用模式并同意当前版本的用户协议）。
    pub fn needs_welcome(&self) -> bool {
        self.accepted_terms_version < CURRENT_TERMS_VERSION
    }

    /// 记录欢迎页的选择并保存。
    pub fn complete_welcome(&mut self, mode: UiMode) {
        self.accepted_terms_version = CURRENT_TERMS_VERSION;
        self.set_ui_mode(mode);
    }

    /// 设置小白模式状态并保存
    pub fn set_easy_mode(&mut self, enabled: bool) {
        self.easy_mode_enabled = enabled;
        self.ui_mode = if enabled {
            UiMode::Beginner
        } else if self.ui_mode == UiMode::Beginner {
            UiMode::Normal
        } else {
            self.ui_mode
        };
        self.enable_advanced_options = false;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 关闭小白模式下的设置提示
    pub fn dismiss_easy_mode_settings_tip(&mut self) {
        self.easy_mode_settings_tip_dismissed = true;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置日志记录状态并保存
    pub fn automatic_feedback_mode(&self) -> &str {
        self.automatic_feedback_mode.as_str()
    }

    pub fn set_automatic_feedback_mode(&mut self, mode: &str) {
        self.automatic_feedback_mode = match mode {
            "disabled" | "normal" | "normal_and_pe" => mode.to_owned(),
            _ => default_automatic_feedback_mode(),
        };
        let _ = self.save();
    }

    pub fn automatic_feedback_enabled(&self) -> bool {
        lr_core::branding::feature::AUTOMATIC_FEEDBACK && self.automatic_feedback_mode != "disabled"
    }

    pub fn pe_network_enabled(&self) -> bool {
        self.pe_network_enabled
    }
    pub fn set_automatic_feedback_enabled(&mut self, enabled: bool) {
        self.automatic_feedback_mode = if enabled {
            default_automatic_feedback_mode()
        } else {
            "disabled".to_string()
        };
    }

    pub fn set_log_enabled(&mut self, enabled: bool) {
        self.log_enabled = enabled;
        // 更新运行时状态
        crate::utils::logger::LogManager::set_enabled(enabled);
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置 WIM 镜像引擎并保存（同时更新进程级引擎选择，立即生效）
    pub fn set_wim_engine(&mut self, engine: u8) {
        self.wim_engine = engine;
        lr_core::set_active_engine(lr_core::WimEngine::from_u8(engine));
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 将当前配置中的引擎选择应用到进程级全局（启动时调用一次）
    pub fn apply_wim_engine(&self) {
        lr_core::set_active_engine(lr_core::WimEngine::from_u8(self.wim_engine));
    }

    /// 保存新界面的应用主题（0 跟随系统、1 浅色、2 深色）
    pub fn set_ui_theme(&mut self, theme: u8) {
        let theme = theme.min(2);
        if self.ui_theme == theme {
            return;
        }
        self.ui_theme = theme;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置单个下载任务的并行连接数。新值从下一个下载任务开始生效。
    /// 记住在线下载的保存位置并立即保存；空白表示恢复默认位置。
    pub fn set_download_directory(&mut self, directory: &str) {
        let directory = directory.trim();
        let value = (!directory.is_empty()).then(|| directory.to_owned());
        if self.download_directory == value {
            return;
        }
        self.download_directory = value;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    pub fn set_home_page_enabled(&mut self, enabled: bool) {
        self.home_page_enabled = enabled;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    pub fn set_pe_compatible_display(&mut self, enabled: bool) {
        self.pe_compatible_display = enabled;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 记下刚刚备份成功
    pub fn set_last_backup_now(&mut self) {
        self.last_backup_at = chrono::Utc::now().timestamp();
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 记下自动选的下载位置
    pub fn set_auto_download_directory(&mut self, directory: &str) {
        if self.auto_download_directory.as_deref() == Some(directory) {
            return;
        }
        self.auto_download_directory = Some(directory.to_owned());
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 记下看过的公告；太多时丢掉最早的
    pub fn mark_announcement_read(&mut self, id: &str) {
        const KEEP: usize = 200;
        if self.read_announcements.iter().any(|read| read == id) {
            return;
        }
        self.read_announcements.push(id.to_owned());
        let extra = self.read_announcements.len().saturating_sub(KEEP);
        self.read_announcements.drain(..extra);
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 软件的默认安装位置；空串表示恢复为安装程序自己的默认位置
    pub fn set_software_install_root(&mut self, directory: &str) {
        let directory = directory.trim();
        self.software_install_root = (!directory.is_empty()).then(|| directory.to_owned());
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 单独指定某个软件的安装位置；空串表示取消单独指定
    pub fn set_software_install_dir(&mut self, id: &str, directory: &str) {
        let directory = directory.trim();
        if directory.is_empty() {
            self.software_install_dirs.remove(id);
        } else {
            self.software_install_dirs
                .insert(id.to_owned(), directory.to_owned());
        }
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    pub fn set_download_threads(&mut self, threads: u8) {
        self.download_threads = normalize_download_threads(threads);
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置安装/备份页的自动化配置导出入口并立即保存。
    pub fn set_automation_export_enabled(&mut self, enabled: bool) {
        self.automation_export_enabled = enabled;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置“自动检查更新”并立即保存。关闭后启动时不再检查和提示升级；安装、备份等功能不受影响。
    pub fn set_update_check_enabled(&mut self, enabled: bool) {
        self.update_check_enabled = enabled;
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }

    /// 设置界面语言并保存
    ///
    /// # Arguments
    /// * `language_code` - 语言代码（如 "zh-CN", "zh-TW", "en-US"）
    pub fn set_language(&mut self, language_code: &str) {
        self.language = language_code.to_string();
        // 切换运行时语言
        crate::utils::i18n::switch_language(language_code);
        if let Err(error) = crate::utils::dprk_easter_egg::sync_for_language(language_code) {
            log::warn!("同步朝鲜文彩蛋失败: {error:#}");
        }
        if let Err(e) = self.save() {
            log::warn!("保存配置失败: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_json_without_download_threads_keeps_legacy_connection_count() {
        let config: AppConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config.download_threads, 16);
        assert!(!config.automation_export_enabled);
        assert_eq!(config.automatic_feedback_mode, "normal_and_pe");
    }

    #[test]
    fn automatic_feedback_mode_accepts_only_three_states() {
        let absent: AppConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(absent.normalized().automatic_feedback_mode, "normal_and_pe");
        let invalid: AppConfig =
            serde_json::from_str(r#"{"automatic_feedback_mode":"secret"}"#).unwrap();
        assert_eq!(
            invalid.normalized().automatic_feedback_mode,
            "normal_and_pe"
        );
        let normal: AppConfig =
            serde_json::from_str(r#"{"automatic_feedback_mode":"normal"}"#).unwrap();
        assert_eq!(normal.normalized().automatic_feedback_mode, "normal");
    }

    #[test]
    fn pe_network_is_off_by_default_and_round_trips() {
        let absent: AppConfig = serde_json::from_str("{}").unwrap();
        assert!(!absent.pe_network_enabled);
        let enabled: AppConfig = serde_json::from_str(r#"{"pe_network_enabled":true}"#).unwrap();
        assert!(enabled.pe_network_enabled);
    }

    #[test]
    fn update_check_is_on_by_default_and_round_trips() {
        let absent: AppConfig = serde_json::from_str("{}").unwrap();
        assert!(absent.update_check_enabled);
        assert!(AppConfig::default().update_check_enabled);
        let disabled: AppConfig =
            serde_json::from_str(r#"{"update_check_enabled":false}"#).unwrap();
        let disabled = disabled.normalized();
        assert!(!disabled.update_check_enabled);
        let saved = serde_json::to_string(&disabled).unwrap();
        assert!(saved.contains(r#""update_check_enabled":false"#));
    }

    #[test]
    fn download_threads_are_normalized_to_supported_tiers() {
        assert_eq!(normalize_download_threads(0), 8);
        assert_eq!(normalize_download_threads(8), 8);
        assert_eq!(normalize_download_threads(11), 8);
        assert_eq!(normalize_download_threads(12), 16);
        assert_eq!(normalize_download_threads(16), 16);
        assert_eq!(normalize_download_threads(23), 16);
        assert_eq!(normalize_download_threads(24), 32);
        assert_eq!(normalize_download_threads(32), 32);
        assert_eq!(normalize_download_threads(u8::MAX), 32);
    }

    #[test]
    fn loaded_legacy_thread_values_are_normalized_before_use() {
        let mut config: AppConfig = serde_json::from_str(r#"{"download_threads":20}"#).unwrap();
        assert_eq!(config.download_threads, 20);
        config = config.normalized();
        assert_eq!(config.download_threads, 16);
    }

    #[test]
    fn legacy_advanced_mode_is_always_discarded() {
        let config: AppConfig =
            serde_json::from_str(r#"{"easy_mode_enabled":false,"enable_advanced_options":true}"#)
                .unwrap();
        let normalized = config.normalized();
        assert!(!normalized.enable_advanced_options);
    }

    #[test]
    fn supported_advanced_preferences_survive_while_legacy_diskpart_is_reset() {
        let config: AppConfig = serde_json::from_str(
            r#"{"install_prefs":{"run_diskpart_scripts":true,"advanced_options":{"disable_windows_defender":true}}}"#,
        )
        .unwrap();
        let normalized = config.normalized();
        assert!(!normalized.install_prefs.run_diskpart_scripts);
        assert!(
            normalized
                .install_prefs
                .advanced_options
                .disable_windows_defender
        );
    }

    #[test]
    fn pe_maintenance_entry_is_opt_in_and_absent_means_false() {
        let absent: AppConfig = serde_json::from_str("{}").unwrap();
        let disabled: AppConfig =
            serde_json::from_str(r#"{"pe_maintenance_entry_enabled":false}"#).unwrap();
        let enabled: AppConfig =
            serde_json::from_str(r#"{"pe_maintenance_entry_enabled":true}"#).unwrap();

        assert!(!absent.pe_maintenance_entry_enabled);
        assert!(!disabled.pe_maintenance_entry_enabled);
        assert!(enabled.pe_maintenance_entry_enabled);
    }

    #[test]
    fn persisted_wifi_migration_without_session_profile_is_reset_on_load() {
        let config: AppConfig =
            serde_json::from_str(r#"{"install_prefs":{"advanced_options":{"migrate_wifi":true}}}"#)
                .unwrap();
        assert!(config.install_prefs.advanced_options.migrate_wifi);

        let normalized = config.normalized();

        assert!(!normalized.install_prefs.advanced_options.migrate_wifi);
        assert!(normalized
            .install_prefs
            .advanced_options
            .wifi_profile_xml
            .is_empty());
    }

    #[test]
    fn stale_ui_snapshot_cannot_erase_a_newer_pe_catalogue() {
        let stale_ui = AppConfig {
            language: "en-US".to_owned(),
            ..Default::default()
        };

        let latest = AppConfig {
            pe_cache: crate::download::config::PeCache {
                pe_list: vec![crate::download::config::CachedPE {
                    display_name: "LetRecovery PE".to_owned(),
                    filename: lr_core::branding::PE_WIM_NAME.to_owned(),
                    md5: Some("900150983CD24FB0D6963F7D28E17F72".to_owned()),
                    sha256: None,
                }],
                version: 1,
            },
            ..Default::default()
        };

        let merged = stale_ui.merge_latest_pe_cache(latest);
        assert_eq!(merged.language, "en-US");
        assert_eq!(merged.pe_cache.pe_list.len(), 1);
        assert_eq!(merged.pe_cache.pe_list[0].filename, "LetRecovery_PE.wim");
    }
}
