// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 离线 Windows 版本检测实现。
//!
//! 提供对离线Windows分区的精确版本检测

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static VERSION_HIVE_ALIAS_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// Windows版本详细信息
#[derive(Debug, Clone)]
pub struct WindowsVersionInfo {
    pub product_name: String,
    pub display_version: Option<String>,
    pub current_build: Option<String>,
    pub edition_id: Option<String>,
}

impl WindowsVersionInfo {
    /// 格式化为显示字符串
    pub fn to_display_string(&self) -> String {
        // 首先尝试从ProductName中提取基本版本
        let base_version = extract_windows_version(&self.product_name);

        // 如果有DisplayVersion（如24H2、23H2等），附加上去
        if let Some(ref dv) = self.display_version {
            if !dv.is_empty() {
                return format!("{} {}", base_version, dv);
            }
        }

        // 如果没有DisplayVersion但有CurrentBuild，可以推断版本
        if let Some(ref build) = self.current_build {
            if let Some(version_from_build) = build_to_version(build) {
                // 判断是Win10还是Win11
                let win_version = if is_windows_11_build(build) || base_version.contains("11") {
                    "Windows 11"
                } else if base_version.contains("10") {
                    "Windows 10"
                } else {
                    &base_version
                };
                return format!("{} {} ({})", win_version, version_from_build, build);
            }
        }

        base_version
    }
}

/// 从ProductName中提取Windows版本
fn extract_windows_version(product_name: &str) -> String {
    if product_name.contains("Windows 11") {
        "Windows 11".to_string()
    } else if product_name.contains("Windows 10") {
        "Windows 10".to_string()
    } else if product_name.contains("Windows 8.1") {
        "Windows 8.1".to_string()
    } else if product_name.contains("Windows 8") {
        "Windows 8".to_string()
    } else if product_name.contains("Windows 7") {
        "Windows 7".to_string()
    } else if product_name.contains("Windows Vista") {
        "Windows Vista".to_string()
    } else if product_name.contains("Windows XP") {
        "Windows XP".to_string()
    } else if product_name.contains("Windows Server 2022") {
        "Server 2022".to_string()
    } else if product_name.contains("Windows Server 2019") {
        "Server 2019".to_string()
    } else if product_name.contains("Windows Server 2016") {
        "Server 2016".to_string()
    } else if product_name.contains("Windows Server") {
        "Windows Server".to_string()
    } else if !product_name.is_empty() {
        product_name.to_string()
    } else {
        "Windows".to_string()
    }
}

/// 根据Build号判断是否为Windows 11
fn is_windows_11_build(build: &str) -> bool {
    if let Ok(build_num) = build.parse::<u32>() {
        // Windows 11的Build号从22000开始
        build_num >= 22000
    } else {
        false
    }
}

/// 根据Build号推断版本号
fn build_to_version(build: &str) -> Option<String> {
    let build_num: u32 = build.parse().ok()?;

    // Windows 11 版本映射
    if build_num >= 26100 {
        Some("24H2".to_string())
    } else if build_num >= 22631 {
        Some("23H2".to_string())
    } else if build_num >= 22621 {
        Some("22H2".to_string())
    } else if build_num >= 22000 {
        Some("21H2".to_string())
    }
    // Windows 10 版本映射
    else if build_num >= 19045 {
        Some("22H2".to_string())
    } else if build_num >= 19044 {
        Some("21H2".to_string())
    } else if build_num >= 19043 {
        Some("21H1".to_string())
    } else if build_num >= 19042 {
        Some("20H2".to_string())
    } else if build_num >= 19041 {
        Some("2004".to_string())
    } else if build_num >= 18363 {
        Some("1909".to_string())
    } else if build_num >= 18362 {
        Some("1903".to_string())
    } else if build_num >= 17763 {
        Some("1809".to_string())
    } else if build_num >= 17134 {
        Some("1803".to_string())
    } else if build_num >= 16299 {
        Some("1709".to_string())
    } else if build_num >= 15063 {
        Some("1703".to_string())
    } else if build_num >= 14393 {
        Some("1607".to_string())
    } else if build_num >= 10586 {
        Some("1511".to_string())
    } else if build_num >= 10240 {
        Some("1507".to_string())
    }
    // Windows 8.1 / 8 / 7
    else if build_num >= 9600 {
        Some("8.1".to_string())
    } else if build_num >= 9200 {
        Some("8".to_string())
    } else if build_num >= 7601 {
        Some("SP1".to_string())
    } else if build_num >= 7600 {
        Some("RTM".to_string())
    } else {
        None
    }
}

/// 获取指定分区的Windows版本和架构信息
pub fn get_windows_version_info(partition: &str) -> (String, String) {
    let partition_root = partition.trim_end_matches('\\').trim_end_matches(':');
    let partition_letter = format!("{}:", partition_root);

    // 首先尝试从注册表获取
    if let Some(version_info) = read_version_from_registry(&partition_letter) {
        let arch = detect_architecture(&partition_letter);
        return (version_info.to_display_string(), arch);
    }

    // 注册表方法失败，尝试从kernel32.dll获取版本
    if let Some(version_info) = read_version_from_kernel32(&partition_letter) {
        let arch = detect_architecture(&partition_letter);
        return (version_info.to_display_string(), arch);
    }

    // 所有方法都失败，使用文件系统特征检测
    detect_windows_from_filesystem(&partition_letter)
}

fn partition_drive_letter(partition: &str) -> Option<char> {
    let value = partition.trim();
    let bytes = value.as_bytes();
    if bytes.len() < 2
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || bytes[2..].iter().any(|byte| !matches!(byte, b'\\' | b'/'))
    {
        return None;
    }
    Some(char::from(bytes[0]).to_ascii_uppercase())
}

fn partition_is_current_windows(partition: &str, current_windows_drive: char) -> bool {
    partition_drive_letter(partition)
        .is_some_and(|letter| letter.eq_ignore_ascii_case(&current_windows_drive))
}

fn query_version_values(reg_path: &str) -> WindowsVersionInfo {
    let query = |name: &str| lr_core::registry::OfflineRegistry::query_string(reg_path, name).ok();
    WindowsVersionInfo {
        product_name: query("ProductName").unwrap_or_else(|| "Windows".to_owned()),
        display_version: query("DisplayVersion"),
        current_build: query("CurrentBuild").or_else(|| query("CurrentBuildNumber")),
        edition_id: query("EditionID"),
    }
}

/// 从当前系统的在线注册表或其它分区的离线注册表读取 Windows 版本信息。
///
/// 当前 Windows 卷由共享的 `GetWindowsDirectoryW` 边界确定，不能写死为 `C:`。
/// 如果该权威查询失败，为避免误把当前正在使用的 SOFTWARE 当作离线 hive 加载，
/// 本层直接跳过注册表探测并交给文件版本回退。
fn read_version_from_registry(partition: &str) -> Option<WindowsVersionInfo> {
    let current_windows_drive = match lr_core::windows_storage::current_windows_drive_letter() {
        Ok(letter) => letter,
        Err(error) => {
            log::warn!(
                "[WindowsVersionDetect] 无法确定当前 Windows 卷，跳过注册表版本探测: {}",
                error
            );
            return None;
        }
    };

    if partition_is_current_windows(partition, current_windows_drive) {
        return Some(query_version_values(
            "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        ));
    }

    let software_hive = format!("{}\\Windows\\System32\\config\\SOFTWARE", partition);

    if !Path::new(&software_hive).exists() {
        return None;
    }

    // 生成唯一的临时注册表加载点名称
    let partition_id = partition_drive_letter(partition).unwrap_or('V');
    let sequence = VERSION_HIVE_ALIAS_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp_key = format!("LR_VER_{partition_id}_{}_{sequence}", std::process::id());
    let reg_path = format!("HKLM\\{}\\Microsoft\\Windows NT\\CurrentVersion", temp_key);

    if let Err(error) = lr_core::registry::OfflineRegistry::load_hive(&temp_key, &software_hive) {
        log::warn!(
            "[WindowsVersionDetect] RegLoadKeyW failed for {}: {}",
            software_hive,
            error
        );
        return None;
    }

    let result = query_version_values(&reg_path);
    if let Err(error) = lr_core::registry::OfflineRegistry::unload_hive(&temp_key) {
        log::warn!(
            "[WindowsVersionDetect] RegUnLoadKeyW failed for {}: {}",
            temp_key,
            error
        );
        return None;
    }
    Some(result)
}

/// 从kernel32.dll读取版本信息
fn read_version_from_kernel32(partition: &str) -> Option<WindowsVersionInfo> {
    let kernel32_path = format!("{}\\Windows\\System32\\kernel32.dll", partition);
    let version =
        lr_core::windows_file_version::query_file_version(Path::new(&kernel32_path)).ok()?;
    let major = u32::from(version.major);
    let minor = u32::from(version.minor);
    let build = u32::from(version.build);

    let product_name = if major == 10 && build >= 22000 {
        "Windows 11".to_string()
    } else if major == 10 {
        "Windows 10".to_string()
    } else if major == 6 && minor == 3 {
        "Windows 8.1".to_string()
    } else if major == 6 && minor == 2 {
        "Windows 8".to_string()
    } else if major == 6 && minor == 1 {
        "Windows 7".to_string()
    } else if major == 6 && minor == 0 {
        "Windows Vista".to_string()
    } else {
        format!("Windows {}.{}", major, minor)
    };

    Some(WindowsVersionInfo {
        product_name,
        display_version: None,
        current_build: Some(build.to_string()),
        edition_id: None,
    })
}

/// 从文件系统检测Windows版本
fn detect_windows_from_filesystem(partition: &str) -> (String, String) {
    let arch = detect_architecture(partition);

    // 检查ntoskrnl.exe存在来确认是Windows
    let ntoskrnl = format!("{}\\Windows\\System32\\ntoskrnl.exe", partition);
    if !Path::new(&ntoskrnl).exists() {
        return ("Unknown".to_string(), arch);
    }

    // 使用文件特征来判断Windows版本
    let system32 = format!("{}\\Windows\\System32", partition);
    let system_apps = format!("{}\\Windows\\SystemApps", partition);

    // Windows 11 特征：新的开始菜单组件
    let win11_start = format!(
        "{}\\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy",
        system_apps
    );
    let win11_widgets = format!(
        "{}\\MicrosoftWindows.Client.WebExperience_cw5n1h2txyewy",
        system_apps
    );

    // Windows 10 特征
    let win10_cortana = format!("{}\\Microsoft.Windows.Cortana_cw5n1h2txyewy", system_apps);
    let win10_edge_legacy = format!("{}\\Microsoft.MicrosoftEdge_8wekyb3d8bbwe", system_apps);

    // 检测Windows 11
    // Windows 11有新的Widgets应用并且StartMenuExperienceHost有特定版本
    if Path::new(&win11_widgets).exists()
        || (Path::new(&win11_start).exists() && has_win11_start_menu_features(partition))
    {
        return ("Windows 11".to_string(), arch);
    }

    // 检测Windows 10
    if Path::new(&system_apps).exists() {
        // 有SystemApps目录，至少是Windows 10
        if Path::new(&win10_cortana).exists() || Path::new(&win10_edge_legacy).exists() {
            return ("Windows 10".to_string(), arch);
        }
        // 有SystemApps但没有特定应用，可能是精简版Win10或早期版本
        return ("Windows 10".to_string(), arch);
    }

    // 检查servicing目录（Vista及以上）
    let servicing = format!("{}\\Windows\\servicing", partition);
    let winsxs = format!("{}\\Windows\\WinSxS", partition);

    if Path::new(&servicing).exists() && Path::new(&winsxs).exists() {
        // Vista/7/8系列
        // 检查Modern UI特征（Windows 8+）
        let immersive_shell = format!("{}\\twinui.dll", system32);
        if Path::new(&immersive_shell).exists() {
            // Windows 8或8.1
            let win81_feature = format!("{}\\Windows\\WinStore", partition);
            if Path::new(&win81_feature).exists() {
                return ("Windows 8.1".to_string(), arch);
            }
            return ("Windows 8".to_string(), arch);
        }

        // 没有Modern UI，是Windows 7或Vista
        let win7_feature = format!("{}\\Windows\\System32\\drivers\\wimmount.sys", partition);
        if Path::new(&win7_feature).exists() {
            return ("Windows 7".to_string(), arch);
        }

        return ("Windows Vista".to_string(), arch);
    }

    // XP及更早版本
    let xp_feature = format!("{}\\Windows\\System32\\config\\software", partition);
    if Path::new(&xp_feature).exists() {
        return ("Windows XP".to_string(), arch);
    }

    ("Windows".to_string(), arch)
}

/// 检查是否有Windows 11的开始菜单特征
fn has_win11_start_menu_features(partition: &str) -> bool {
    // Windows 11的开始菜单有新的XAML布局文件
    let start_layout = format!(
        "{}\\Windows\\SystemApps\\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\\StartMenuExperienceHost.exe",
        partition
    );

    if !Path::new(&start_layout).exists() {
        return false;
    }

    // 检查文件大小或创建时间等特征来区分Win10和Win11
    // Windows 11的StartMenuExperienceHost.exe通常更大
    if let Ok(metadata) = std::fs::metadata(&start_layout) {
        // Windows 11的开始菜单EXE通常超过2MB
        return metadata.len() > 2_000_000;
    }

    false
}

/// 检测系统架构
pub fn detect_architecture(partition: &str) -> String {
    // 检查SysWOW64目录是否存在来判断是否为64位系统
    let syswow64 = format!("{}\\Windows\\SysWOW64", partition);
    if Path::new(&syswow64).exists() {
        // 进一步检查是否为ARM64
        let arm64_folder = format!(
            "{}\\Windows\\System32\\DriverStore\\FileRepository",
            partition
        );
        if Path::new(&arm64_folder).exists() {
            // 检查是否有ARM64驱动
            if let Ok(entries) = std::fs::read_dir(&arm64_folder) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if name.contains("arm64") {
                        return "ARM64".to_string();
                    }
                }
            }
        }
        "x64".to_string()
    } else {
        "x86".to_string()
    }
}

/// 获取Windows分区信息列表（用于下拉框显示）
pub fn get_windows_partition_infos(
    partitions: &[crate::core::disk::Partition],
) -> Vec<super::tool_types::WindowsPartitionInfo> {
    partitions
        .iter()
        .filter(|p| p.has_windows && p.letter.to_uppercase() != "X:")
        .map(|p| {
            let (version, arch) = get_windows_version_info(&p.letter);
            super::tool_types::WindowsPartitionInfo {
                letter: p.letter.clone(),
                windows_version: version,
                architecture: arch,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{partition_drive_letter, partition_is_current_windows};

    #[test]
    fn current_windows_partition_uses_dynamic_drive_letter() {
        assert!(partition_is_current_windows("D:", 'd'));
        assert!(partition_is_current_windows(" d:\\\\ ", 'D'));
        assert!(partition_is_current_windows("d:/", 'D'));
        assert!(!partition_is_current_windows("C:", 'D'));
    }

    #[test]
    fn partition_drive_parser_rejects_non_root_paths() {
        assert_eq!(partition_drive_letter("E:"), Some('E'));
        assert_eq!(partition_drive_letter("e:\\"), Some('E'));
        assert_eq!(partition_drive_letter("E:\\Windows"), None);
        assert_eq!(partition_drive_letter("\\\\?\\Volume{value}\\"), None);
        assert_eq!(partition_drive_letter(""), None);
    }
}
