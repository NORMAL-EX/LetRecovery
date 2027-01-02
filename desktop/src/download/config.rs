// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// 在线系统镜像信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineSystem {
    pub download_url: String,
    pub display_name: String,
    pub is_win11: bool,
    /// 图标地址（可选）；没有时界面显示写着版本号的显示器
    #[serde(default)]
    pub icon_url: Option<String>,
    /// 服务端建议的保存文件名；旧目录可以省略。
    #[serde(default)]
    pub filename: Option<String>,
    /// 可选完整性信息。SHA-256 存在时优先，MD5 仅用于旧目录兼容。
    #[serde(default)]
    pub md5: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
}

/// 在线 PE 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlinePE {
    pub download_url: String,
    pub display_name: String,
    pub filename: String,
    /// MD5校验值（可选）
    #[serde(default)]
    pub md5: Option<String>,
    /// Optional SHA-256 checksum. Preferred over MD5 when present.
    #[serde(default)]
    pub sha256: Option<String>,
}

/// 本地缓存的PE配置（不含下载链接）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedPE {
    pub display_name: String,
    pub filename: String,
    /// MD5校验值（可选）
    #[serde(default)]
    pub md5: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
}

impl From<&OnlinePE> for CachedPE {
    fn from(pe: &OnlinePE) -> Self {
        Self {
            display_name: pe.display_name.clone(),
            filename: pe.filename.clone(),
            md5: pe.md5.clone(),
            sha256: pe.sha256.clone(),
        }
    }
}

impl CachedPE {
    /// 转换为OnlinePE（下载链接设为空）
    pub fn to_online_pe(&self) -> OnlinePE {
        OnlinePE {
            download_url: String::new(),
            display_name: self.display_name.clone(),
            filename: self.filename.clone(),
            md5: self.md5.clone(),
            sha256: self.sha256.clone(),
        }
    }
}

/// PE配置缓存文件结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PeCache {
    pub pe_list: Vec<CachedPE>,
    pub version: u32,
}

impl PeCache {
    const CACHE_VERSION: u32 = 1;

    /// 保存PE配置（不含下载链接），写入 config.json 的 pe_cache 字段
    pub fn save(pe_list: &[OnlinePE]) -> Result<()> {
        crate::core::app_config::AppConfig::replace_pe_cache(PeCache {
            pe_list: pe_list.iter().map(CachedPE::from).collect(),
            version: Self::CACHE_VERSION,
        })?;

        log::info!("PE配置已缓存到 config.json, 共 {} 项", pe_list.len());
        Ok(())
    }

    /// 从 config.json 的 pe_cache 字段加载PE配置
    pub fn load() -> Option<Vec<OnlinePE>> {
        let cache = crate::core::app_config::AppConfig::load().pe_cache;

        if cache.version != Self::CACHE_VERSION || cache.pe_list.is_empty() {
            log::info!("config.json 中无有效 PE 缓存");
            return None;
        }

        let pe_list: Vec<OnlinePE> = cache.pe_list.iter().map(|c| c.to_online_pe()).collect();

        log::info!("从 config.json 加载PE配置，共 {} 项", pe_list.len());
        Some(pe_list)
    }

    pub(crate) fn load_strict() -> Result<Option<Vec<OnlinePE>>> {
        let cache = crate::core::app_config::AppConfig::load_strict()?.pe_cache;
        if cache.version != Self::CACHE_VERSION || cache.pe_list.is_empty() {
            return Ok(None);
        }
        Ok(Some(
            cache.pe_list.iter().map(CachedPE::to_online_pe).collect(),
        ))
    }
}

/// 在线软件信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OnlineSoftware {
    /// 服务端稳定标识；旧目录可以省略。
    #[serde(default)]
    pub id: String,
    /// 软件名称
    pub name: String,
    /// 软件描述
    pub description: String,
    /// 更新日期
    #[serde(default)]
    pub update_date: String,
    /// 文件大小
    #[serde(default)]
    pub file_size: String,
    /// v4 目录提供的软件版本；显示用，也和装着的比新旧。服务器认不出来时没有。
    #[serde(default)]
    pub version: Option<String>,
    /// 装好后在“已安装的应用”里叫什么，和 `name` 不一样时才有（“Git for Windows”登记成“Git”）
    #[serde(default)]
    pub installed_names: Vec<String>,
    /// 装好后在卸载信息里的键名，比名称准；不确定的没有
    #[serde(default)]
    pub uninstall_key: Option<String>,
    /// 图标URL（可选）
    #[serde(default)]
    pub icon_url: Option<String>,
    /// 下载URL（64位）
    pub download_url: String,
    /// 下载URL（32位，可选）
    #[serde(default)]
    pub download_url_x86: Option<String>,
    /// XP系统下载URL（可选）
    #[serde(default)]
    pub download_url_nt5: Option<String>,
    /// 文件名
    pub filename: String,
    /// v4 目录提供的静默安装命令模板。`{installer}` 代表下载后的绝对路径。
    #[serde(default)]
    pub silent_command: Option<String>,
    /// 厂商不支持静默安装时，自动点安装窗口要用的线索（见 `lr_core::auto_install`）
    #[serde(default)]
    pub auto_install: Option<lr_core::auto_install::Hints>,
    /// 下载时要带的 Referer：厂商的下载站只认从官网点下载的浏览器，`User-Agent` 也一起换。
    /// 这样的软件在目录里另放一份，旧版软件看不到
    #[serde(default)]
    pub referer: Option<String>,
    /// 安装程序是否要求管理员权限。
    #[serde(default)]
    pub requires_admin: bool,
    /// 服务端将 VMware Tools 标记为安装高级选项中的独立项目。它不会出现在
    /// 通用“预装应用”分类选择窗口中。
    #[serde(default)]
    pub vm_tools: bool,
    #[serde(default)]
    pub md5: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub md5_x86: Option<String>,
    #[serde(default)]
    pub sha256_x86: Option<String>,
    #[serde(default)]
    pub md5_nt5: Option<String>,
    #[serde(default)]
    pub sha256_nt5: Option<String>,
}

/// v4 软件分类。在线下载页和预装应用选择器共用这一结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwareCategory {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub items: Vec<OnlineSoftware>,
}

/// v4 软件分类目录的内部序列化格式。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SoftwareCategoryList {
    #[serde(default)]
    pub categories: Vec<SoftwareCategory>,
}

/// 软件列表JSON格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwareList {
    pub software: Vec<OnlineSoftware>,
}

/// 在线GPU驱动信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineGpuDriver {
    /// 驱动名称
    pub name: String,
    /// 驱动描述
    pub description: String,
    /// 更新日期
    pub update_date: String,
    /// 文件大小
    pub file_size: String,
    /// 图标URL（可选）
    #[serde(default)]
    pub icon_url: Option<String>,
    /// 下载URL
    pub download_url: String,
    /// 文件名
    pub filename: String,
    #[serde(default)]
    pub md5: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
}

/// GPU驱动列表JSON格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuDriverList {
    pub software: Vec<OnlineGpuDriver>,
}

/// 配置管理器
#[derive(Debug, Clone, Default)]
pub struct ConfigManager {
    pub systems: Vec<OnlineSystem>,
    pub pe_list: Vec<OnlinePE>,
    pub software_list: Vec<OnlineSoftware>,
    /// v4 软件分类；旧平铺目录会映射为一个兼容分类。
    pub software_categories: Vec<SoftwareCategory>,
    /// GPU驱动列表
    pub gpu_driver_list: Vec<OnlineGpuDriver>,
    /// 小白模式配置
    pub easy_mode_config: Option<EasyModeConfig>,
}

impl ConfigManager {
    /// Returns the single server-authorized VMware Tools entry. Duplicate flags are
    /// treated as an invalid catalogue instead of silently selecting by response order.
    pub fn vmware_tools_entry(&self) -> Option<&OnlineSoftware> {
        let mut matches = self
            .software_list
            .iter()
            .filter(|software| software.vm_tools);
        let first = matches.next()?;
        if matches.next().is_some() {
            log::warn!("v4 catalogue contains multiple vm_tools entries; option suppressed");
            None
        } else {
            Some(first)
        }
    }

    /// 从远程配置内容加载（包含软件列表）
    ///
    /// # Arguments
    /// * `dl_content` - 系统镜像列表内容
    /// * `pe_content` - PE 列表内容
    /// * `soft_content` - 软件列表内容（JSON格式）
    pub fn load_from_content_with_soft(
        dl_content: Option<&str>,
        pe_content: Option<&str>,
        soft_content: Option<&str>,
    ) -> Self {
        let systems = dl_content.map(Self::parse_system_list).unwrap_or_default();

        let pe_list = pe_content.map(Self::parse_pe_list).unwrap_or_default();

        let software_categories = soft_content
            .map(Self::parse_software_categories)
            .unwrap_or_default();
        let software_list = flatten_software_categories(&software_categories);

        Self {
            systems,
            pe_list,
            software_list,
            software_categories,
            gpu_driver_list: Vec::new(),
            easy_mode_config: None,
        }
    }

    /// 从远程配置内容加载（完整版+GPU驱动，包含所有配置）
    ///
    /// # Arguments
    /// * `dl_content` - 系统镜像列表内容
    /// * `pe_content` - PE 列表内容
    /// * `soft_content` - 软件列表内容（JSON格式）
    /// * `easy_content` - 小白模式配置内容（JSON格式）
    /// * `gpu_content` - GPU驱动列表内容（JSON格式）
    pub fn load_from_content_full_with_gpu(
        dl_content: Option<&str>,
        pe_content: Option<&str>,
        soft_content: Option<&str>,
        easy_content: Option<&str>,
        gpu_content: Option<&str>,
    ) -> Self {
        let systems = dl_content.map(Self::parse_system_list).unwrap_or_default();

        let pe_list = pe_content.map(Self::parse_pe_list).unwrap_or_default();

        let software_categories = soft_content
            .map(Self::parse_software_categories)
            .unwrap_or_default();
        let software_list = flatten_software_categories(&software_categories);

        let easy_mode_config = easy_content.and_then(EasyModeConfig::parse);

        let gpu_driver_list = gpu_content
            .map(Self::parse_gpu_driver_list)
            .unwrap_or_default();

        Self {
            systems,
            pe_list,
            software_list,
            software_categories,
            gpu_driver_list,
            easy_mode_config,
        }
    }

    /// 解析系统列表
    /// v3 使用 JSON 数组；v2 继续兼容 URL,显示名称,Win11/Win10 文本。
    pub fn parse_system_list(content: &str) -> Vec<OnlineSystem> {
        if let Ok(systems) = serde_json::from_str::<Vec<OnlineSystem>>(content) {
            return systems;
        }

        content
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
            .filter_map(|line| {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 3 {
                    Some(OnlineSystem {
                        download_url: parts[0].trim().to_string(),
                        display_name: parts[1].trim().to_string(),
                        is_win11: parts[2].trim().eq_ignore_ascii_case("Win11"),
                        icon_url: None,
                        filename: None,
                        md5: None,
                        sha256: None,
                    })
                } else if parts.len() >= 2 {
                    Some(OnlineSystem {
                        download_url: parts[0].trim().to_string(),
                        display_name: parts[1].trim().to_string(),
                        is_win11: parts[1].to_lowercase().contains("11"),
                        icon_url: None,
                        filename: None,
                        md5: None,
                        sha256: None,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    /// 解析 PE 列表
    /// v3 使用 JSON 数组；v2 继续兼容 URL,显示名称,文件名[,MD5[,SHA256]] 文本。
    pub fn parse_pe_list(content: &str) -> Vec<OnlinePE> {
        if let Ok(pe_list) = serde_json::from_str::<Vec<OnlinePE>>(content) {
            return pe_list;
        }

        content
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim().starts_with('#'))
            .filter_map(|line| {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 4 {
                    // 4字段格式: URL,显示名称,文件名,MD5
                    let md5_str = parts[3].trim();
                    let md5 = if md5_str.is_empty() {
                        None
                    } else {
                        Some(md5_str.to_uppercase())
                    };
                    let sha256 = parts.get(4).and_then(|value| {
                        let value = value.trim();
                        (!value.is_empty()).then(|| value.to_uppercase())
                    });
                    Some(OnlinePE {
                        download_url: parts[0].trim().to_string(),
                        display_name: parts[1].trim().to_string(),
                        filename: parts[2].trim().to_string(),
                        md5,
                        sha256,
                    })
                } else if parts.len() >= 3 {
                    Some(OnlinePE {
                        download_url: parts[0].trim().to_string(),
                        display_name: parts[1].trim().to_string(),
                        filename: parts[2].trim().to_string(),
                        md5: None,
                        sha256: None,
                    })
                } else if parts.len() >= 2 {
                    let url = parts[0].trim();
                    let filename = url.split('/').next_back().unwrap_or("pe.wim").to_string();
                    Some(OnlinePE {
                        download_url: url.to_string(),
                        display_name: parts[1].trim().to_string(),
                        filename,
                        md5: None,
                        sha256: None,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    /// 解析软件列表（JSON格式）
    pub fn parse_software_list(content: &str) -> Vec<OnlineSoftware> {
        flatten_software_categories(&Self::parse_software_categories(content))
    }

    /// 解析 v4 分类目录；旧平铺目录继续映射为单一“软件”分类。
    pub fn parse_software_categories(content: &str) -> Vec<SoftwareCategory> {
        if let Ok(list) = serde_json::from_str::<SoftwareCategoryList>(content) {
            return list.categories;
        }
        match serde_json::from_str::<SoftwareList>(content) {
            Ok(list) if !list.software.is_empty() => vec![SoftwareCategory {
                id: "legacy".into(),
                name: "软件".into(),
                description: String::new(),
                items: list.software,
            }],
            Ok(_) => Vec::new(),
            Err(e) => {
                log::warn!("解析软件分类目录失败: {}", e);
                Vec::new()
            }
        }
    }

    /// 解析GPU驱动列表（JSON格式）
    pub fn parse_gpu_driver_list(content: &str) -> Vec<OnlineGpuDriver> {
        match serde_json::from_str::<GpuDriverList>(content) {
            Ok(list) => list.software,
            Err(e) => {
                log::warn!("解析GPU驱动列表失败: {}", e);
                Vec::new()
            }
        }
    }

    /// 检查配置是否为空
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty() && self.pe_list.is_empty()
    }
}

fn flatten_software_categories(categories: &[SoftwareCategory]) -> Vec<OnlineSoftware> {
    categories
        .iter()
        .flat_map(|category| category.items.iter().cloned())
        .collect()
}

/// 小白模式分卷信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EasyModeVolume {
    /// 实际分卷号（WIM索引）
    pub number: u32,
    /// 分卷显示名称
    pub name: String,
    #[serde(default)]
    pub major_version: Option<u16>,
    #[serde(default)]
    pub minor_version: Option<u16>,
    #[serde(default)]
    pub build: Option<u32>,
    #[serde(default)]
    pub architecture: Option<u16>,
    #[serde(default)]
    pub installation_type: Option<String>,
}

/// 小白模式系统信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EasyModeSystem {
    /// 系统Logo URL
    #[serde(default)]
    pub os_logo: String,
    /// 系统下载链接
    pub os_download: String,
    /// 分卷列表
    #[serde(default)]
    pub volume: Vec<EasyModeVolume>,
}

/// 小白模式配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EasyModeConfig {
    /// 系统列表，每个元素是一个HashMap，键为系统名称
    pub system: Vec<std::collections::HashMap<String, EasyModeSystem>>,
}

impl EasyModeConfig {
    /// 从JSON字符串解析
    pub fn parse(content: &str) -> Option<Self> {
        match serde_json::from_str::<EasyModeConfig>(content) {
            Ok(config) => {
                log::info!("小白模式配置加载成功，共 {} 个系统", config.system.len());
                Some(config)
            }
            Err(e) => {
                log::warn!("解析小白模式配置失败: {}", e);
                None
            }
        }
    }

    /// 获取所有系统（展平为Vec）
    pub fn get_systems(&self) -> Vec<(String, EasyModeSystem)> {
        self.system
            .iter()
            .flat_map(|map| map.iter().map(|(name, sys)| (name.clone(), sys.clone())))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{ConfigManager, EasyModeConfig};

    const MD5: &str = "900150983CD24FB0D6963F7D28E17F72";
    const SHA256: &str = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";

    #[test]
    fn legacy_pe_metadata_keeps_md5_compatibility() {
        let input = format!("https://example.com/pe.wim,PE,pe.wim,{MD5}");
        let parsed = ConfigManager::parse_pe_list(&input);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].md5.as_deref(), Some(MD5));
        assert_eq!(parsed[0].sha256, None);
    }

    #[test]
    fn pe_metadata_accepts_optional_sha256_fifth_field() {
        let input = format!("https://example.com/pe.wim,PE,pe.wim,{MD5},{SHA256}");
        let parsed = ConfigManager::parse_pe_list(&input);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].md5.as_deref(), Some(MD5));
        assert_eq!(parsed[0].sha256.as_deref(), Some(SHA256));
    }

    #[test]
    fn empty_checksum_fields_remain_missing() {
        let parsed = ConfigManager::parse_pe_list("https://example.com/pe.wim,PE,pe.wim,,");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].md5, None);
        assert_eq!(parsed[0].sha256, None);
    }

    #[test]
    fn easy_mode_accepts_url_only_entries_without_volume_metadata() {
        let parsed = EasyModeConfig::parse(
            r#"{"system":[{"Windows":{"os_download":"https://example.com/install.esd"}}]}"#,
        )
        .unwrap();
        let systems = parsed.get_systems();
        assert_eq!(systems.len(), 1);
        assert!(systems[0].1.volume.is_empty());
    }
}
