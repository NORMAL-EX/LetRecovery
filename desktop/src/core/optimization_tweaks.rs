// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 系统优化项（新界面“高级选项 › 系统优化”与小白模式的勾选项）。
//!
//! 每一项是写进新系统注册表的几行 .reg 内容。安装时把用户自己选的注册表文件（可选）和选中的优化项合成一个 .reg，
//! 交给现有的“导入注册表文件”流程离线导入新系统：HKLM 写进新系统的 SOFTWARE / SYSTEM，HKCU 写进默认用户配置
//! （`lr_core::reg_file` 的映射），之后新建的账户都会带上。不新增交接字段，旧版 PE 照常工作。
//! 这些都是美化项：合成失败只记警告，按用户原来的设置继续安装。
use std::path::PathBuf;

/// 一个优化项
pub struct Tweak {
    /// 稳定的标识（存进配置）
    pub id: &'static str,
    /// 所在分组（`GROUPS` 的下标）
    pub group: usize,
    /// 显示的名称（中文原文，也是翻译键）
    pub label: &'static str,
    /// .reg 内容（不含文件头）
    pub reg: &'static str,
}

/// 分组名称（中文原文，也是翻译键）
pub const GROUPS: [&str; 4] = [
    "外观与资源管理器",
    "开始菜单与任务栏",
    "隐私与广告",
    "系统与性能",
];

/// 全部优化项（默认都不选，由用户勾选）
pub const TWEAKS: &[Tweak] = &[
    // ── 外观与资源管理器 ──
    Tweak {
        id: "show_ext",
        group: 0,
        label: "显示文件扩展名",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"HideFileExt"=dword:00000000"#,
    },
    Tweak {
        id: "show_hidden",
        group: 0,
        label: "显示隐藏的文件和文件夹",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"Hidden"=dword:00000001"#,
    },
    Tweak {
        id: "open_this_pc",
        group: 0,
        label: "资源管理器打开时显示“此电脑”",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"LaunchTo"=dword:00000001"#,
    },
    Tweak {
        id: "desktop_this_pc",
        group: 0,
        label: "桌面显示“此电脑”图标",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel]
"{20D04FE0-3AEA-1069-A2D8-08002B30309D}"=dword:00000000"#,
    },
    Tweak {
        id: "desktop_control_panel",
        group: 0,
        label: "桌面显示“控制面板”图标",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel]
"{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}"=dword:00000000"#,
    },
    Tweak {
        id: "desktop_user_files",
        group: 0,
        label: "桌面显示“用户的文件”图标",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel]
"{59031a47-3f72-44a7-89c5-5595fe6b30ee}"=dword:00000000"#,
    },
    Tweak {
        id: "no_shortcut_suffix",
        group: 0,
        label: "新建快捷方式时不添加“快捷方式”字样",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer]
"link"=hex:00,00,00,00

[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\NamingTemplates]
"ShortcutNameTemplate"="\"%s.lnk\"""#,
    },
    Tweak {
        id: "full_path_title",
        group: 0,
        label: "资源管理器标题栏显示完整路径",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState]
"FullPath"=dword:00000001"#,
    },
    Tweak {
        id: "no_recent_files",
        group: 0,
        label: "快速访问不显示最近使用的文件",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer]
"ShowRecent"=dword:00000000"#,
    },
    Tweak {
        id: "no_frequent_folders",
        group: 0,
        label: "快速访问不显示常用文件夹",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer]
"ShowFrequent"=dword:00000000"#,
    },
    Tweak {
        id: "no_sync_ads",
        group: 0,
        label: "资源管理器不显示同步服务的推广",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"ShowSyncProviderNotifications"=dword:00000000"#,
    },
    Tweak {
        id: "dark_mode",
        group: 0,
        label: "使用深色主题",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize]
"AppsUseLightTheme"=dword:00000000
"SystemUsesLightTheme"=dword:00000000"#,
    },
    // ── 开始菜单与任务栏 ──
    Tweak {
        id: "taskbar_left",
        group: 1,
        label: "任务栏图标靠左（Windows 11）",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"TaskbarAl"=dword:00000000"#,
    },
    Tweak {
        id: "no_search_box",
        group: 1,
        label: "任务栏不显示搜索框",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Search]
"SearchboxTaskbarMode"=dword:00000000"#,
    },
    Tweak {
        id: "no_task_view",
        group: 1,
        label: "任务栏不显示任务视图按钮",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"ShowTaskViewButton"=dword:00000000"#,
    },
    Tweak {
        id: "no_widgets",
        group: 1,
        label: "关闭小组件和资讯",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Dsh]
"AllowNewsAndInterests"=dword:00000000

[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds]
"EnableFeeds"=dword:00000000"#,
    },
    Tweak {
        id: "no_chat",
        group: 1,
        label: "任务栏不显示“聊天”按钮",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"TaskbarMn"=dword:00000000"#,
    },
    Tweak {
        id: "no_copilot",
        group: 1,
        label: "关闭 Copilot",
        reg: r#"[HKEY_CURRENT_USER\Software\Policies\Microsoft\Windows\WindowsCopilot]
"TurnOffWindowsCopilot"=dword:00000001

[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot]
"TurnOffWindowsCopilot"=dword:00000001"#,
    },
    Tweak {
        id: "no_web_search",
        group: 1,
        label: "开始菜单搜索不显示网络结果",
        reg: r#"[HKEY_CURRENT_USER\Software\Policies\Microsoft\Windows\Explorer]
"DisableSearchBoxSuggestions"=dword:00000001

[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Search]
"BingSearchEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_search_highlights",
        group: 1,
        label: "关闭搜索要点",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\SearchSettings]
"IsDynamicSearchBoxEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_recent_items",
        group: 1,
        label: "开始菜单和跳转列表不显示最近打开的项目",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"Start_TrackDocs"=dword:00000000"#,
    },
    Tweak {
        id: "no_recently_added",
        group: 1,
        label: "开始菜单不显示最近添加的应用",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\Explorer]
"HideRecentlyAddedApps"=dword:00000001"#,
    },
    Tweak {
        id: "never_combine",
        group: 1,
        label: "任务栏按钮从不合并",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"TaskbarGlomLevel"=dword:00000002"#,
    },
    Tweak {
        id: "clock_seconds",
        group: 1,
        label: "任务栏时钟显示秒",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced]
"ShowSecondsInSystemClock"=dword:00000001"#,
    },
    // ── 隐私与广告 ──
    Tweak {
        id: "no_ad_id",
        group: 2,
        label: "关闭广告 ID",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo]
"Enabled"=dword:00000000

[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo]
"DisabledByGroupPolicy"=dword:00000001"#,
    },
    Tweak {
        id: "min_telemetry",
        group: 2,
        label: "诊断数据降到最少",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\DataCollection]
"AllowTelemetry"=dword:00000000"#,
    },
    Tweak {
        id: "no_activity",
        group: 2,
        label: "关闭活动历史记录",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\System]
"EnableActivityFeed"=dword:00000000
"PublishUserActivities"=dword:00000000
"UploadUserActivities"=dword:00000000"#,
    },
    Tweak {
        id: "no_tips",
        group: 2,
        label: "关闭锁屏、开始菜单和“设置”中的提示与推荐",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager]
"RotatingLockScreenOverlayEnabled"=dword:00000000
"SoftLandingEnabled"=dword:00000000
"SystemPaneSuggestionsEnabled"=dword:00000000
"SubscribedContent-338387Enabled"=dword:00000000
"SubscribedContent-338388Enabled"=dword:00000000
"SubscribedContent-338389Enabled"=dword:00000000
"SubscribedContent-338393Enabled"=dword:00000000
"SubscribedContent-353694Enabled"=dword:00000000
"SubscribedContent-353696Enabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_auto_apps",
        group: 2,
        label: "禁止自动安装推荐的应用",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\CloudContent]
"DisableWindowsConsumerFeatures"=dword:00000001

[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager]
"SilentInstalledAppsEnabled"=dword:00000000
"PreInstalledAppsEnabled"=dword:00000000
"OemPreInstalledAppsEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_tailored",
        group: 2,
        label: "关闭“定制体验”",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Privacy]
"TailoredExperiencesWithDiagnosticDataEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_scoobe",
        group: 2,
        label: "更新后不再提示“完成设备设置”",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement]
"ScoobeSystemSettingEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_error_report",
        group: 2,
        label: "关闭 Windows 错误报告",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\Windows Error Reporting]
"Disabled"=dword:00000001"#,
    },
    Tweak {
        id: "no_cortana",
        group: 2,
        label: "关闭 Cortana",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\Windows Search]
"AllowCortana"=dword:00000000"#,
    },
    Tweak {
        id: "no_edge_first_run",
        group: 2,
        label: "Edge 不显示首次运行向导",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Edge]
"HideFirstRunExperience"=dword:00000001"#,
    },
    // ── 系统与性能 ──
    Tweak {
        id: "no_fast_startup",
        group: 3,
        label: "关闭快速启动",
        reg: r#"[HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager\Power]
"HiberbootEnabled"=dword:00000000"#,
    },
    Tweak {
        id: "no_hibernate",
        group: 3,
        label: "关闭休眠（释放休眠文件占用的空间）",
        reg: r#"[HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Power]
"HibernateEnabled"=dword:00000000
"HibernateEnabledDefault"=dword:00000000"#,
    },
    Tweak {
        id: "numlock_on",
        group: 3,
        label: "开机时打开数字锁定键",
        reg: r#"[HKEY_CURRENT_USER\Control Panel\Keyboard]
"InitialKeyboardIndicators"="2""#,
    },
    Tweak {
        id: "no_mouse_accel",
        group: 3,
        label: "关闭“提高指针精确度”",
        reg: r#"[HKEY_CURRENT_USER\Control Panel\Mouse]
"MouseSpeed"="0"
"MouseThreshold1"="0"
"MouseThreshold2"="0""#,
    },
    Tweak {
        id: "no_sticky_keys",
        group: 3,
        label: "关闭粘滞键、切换键的快捷键提示",
        reg: r#"[HKEY_CURRENT_USER\Control Panel\Accessibility\StickyKeys]
"Flags"="506"

[HKEY_CURRENT_USER\Control Panel\Accessibility\ToggleKeys]
"Flags"="58"

[HKEY_CURRENT_USER\Control Panel\Accessibility\Keyboard Response]
"Flags"="122""#,
    },
    Tweak {
        id: "no_game_dvr",
        group: 3,
        label: "关闭 Xbox 游戏栏录制",
        reg: r#"[HKEY_CURRENT_USER\System\GameConfigStore]
"GameDVR_Enabled"=dword:00000000

[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Microsoft\Windows\GameDVR]
"AllowGameDVR"=dword:00000000"#,
    },
    Tweak {
        id: "no_autoplay",
        group: 3,
        label: "关闭自动播放",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers]
"DisableAutoplay"=dword:00000001"#,
    },
    Tweak {
        id: "no_remote_assist",
        group: 3,
        label: "关闭远程协助",
        reg: r#"[HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Remote Assistance]
"fAllowToGetHelp"=dword:00000000"#,
    },
    Tweak {
        id: "menu_delay",
        group: 3,
        label: "菜单弹出更快",
        reg: r#"[HKEY_CURRENT_USER\Control Panel\Desktop]
"MenuShowDelay"="100""#,
    },
    Tweak {
        id: "no_transparency",
        group: 3,
        label: "关闭透明效果",
        reg: r#"[HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize]
"EnableTransparency"=dword:00000000"#,
    },
    Tweak {
        id: "verbose_status",
        group: 3,
        label: "开关机时显示详细状态信息",
        reg: r#"[HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System]
"VerboseStatus"=dword:00000001"#,
    },
];

/// 小白模式里直接列出的几项（常用、安全，不需要懂技术）
pub const EASY: [&str; 6] = [
    "show_ext",
    "desktop_this_pc",
    "no_tips",
    "no_auto_apps",
    "no_web_search",
    "no_widgets",
];

pub fn find(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

/// 选中的优化项合成的 .reg 内容（不含文件头）；没有可用的项返回 None
fn tweak_body(selected: &[String]) -> Option<String> {
    let parts: Vec<&str> = TWEAKS
        .iter()
        .filter(|t| selected.iter().any(|s| s == t.id))
        .map(|t| t.reg)
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(
        parts
            .join("\r\n\r\n")
            .replace("\r\n", "\n")
            .replace('\n', "\r\n"),
    )
}

/// 读用户自己的 .reg（UTF-16LE 带 BOM、UTF-8 都可以），去掉文件头，返回正文
fn user_body(path: &str) -> anyhow::Result<String> {
    let bytes = std::fs::read(path)?;
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16(&units)?
    } else {
        let raw = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
        match String::from_utf8(raw.to_vec()) {
            Ok(text) => text,
            Err(_) => {
                // 旧的 REGEDIT4 文件常是 ANSI（中文系统为 GBK）；解不开就报错，安装时只导入用户的文件
                let (text, _, bad) = encoding_rs::GBK.decode(raw);
                if bad {
                    anyhow::bail!("注册表文件不是 UTF-16、UTF-8 或 GBK 编码，无法与优化项合并");
                }
                text.into_owned()
            }
        }
    };
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default().trim();
    let header = first.eq_ignore_ascii_case("Windows Registry Editor Version 5.00")
        || first.eq_ignore_ascii_case("REGEDIT4");
    let body: Vec<&str> = if header {
        lines.collect()
    } else {
        text.lines().collect()
    };
    Ok(body.join("\r\n"))
}

/// 合成要导入的 .reg：用户自己的注册表文件（启用时）在前，选中的优化项在后；写到临时目录，返回路径。
/// 没有选中任何优化项时返回 None（按用户原来的设置）
pub fn compose(selected: &[String], user_file: Option<&str>) -> anyhow::Result<Option<PathBuf>> {
    let out = std::env::temp_dir()
        .join("LetRecovery")
        .join("optimization.reg");
    compose_to(selected, user_file, &out)
}

/// 同 [`compose`]，写到指定位置（生成自动化时与 CLI 配置放在一起，之后运行 CMD 时文件还在）
pub fn compose_to(
    selected: &[String],
    user_file: Option<&str>,
    out: &std::path::Path,
) -> anyhow::Result<Option<PathBuf>> {
    let Some(tweaks) = tweak_body(selected) else {
        return Ok(None);
    };
    let mut text = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    if let Some(path) = user_file.filter(|p| !p.trim().is_empty()) {
        text.push_str(&user_body(path)?);
        text.push_str("\r\n\r\n");
    }
    text.push_str(&tweaks);
    text.push_str("\r\n");
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(out, bytes)?;
    Ok(Some(out.to_path_buf()))
}

/// 安装时实际导入的注册表文件：(是否导入, 路径)。选了优化项时换成合成的文件；合成失败只记警告，按原来的设置继续
pub fn effective_registry(
    selected: &[String],
    import_user_file: bool,
    user_file: &str,
) -> (bool, String) {
    let user = import_user_file.then_some(user_file);
    match compose(selected, user) {
        Ok(Some(path)) => {
            log::info!(
                "[系统优化] 已合成注册表文件（{} 项优化）: {}",
                selected.len(),
                path.display()
            );
            (true, path.display().to_string())
        }
        Ok(None) => (import_user_file, user_file.to_string()),
        Err(error) => {
            log::warn!("[系统优化] 合成注册表文件失败，不应用优化项: {error:#}");
            (import_user_file, user_file.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_has_at_least_thirty_unique_items() {
        assert!(TWEAKS.len() >= 30);
        let mut ids: Vec<&str> = TWEAKS.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), TWEAKS.len());
        for t in TWEAKS {
            assert!(t.group < GROUPS.len());
            assert!(t.reg.starts_with("[HKEY_"), "{}", t.id);
        }
        for id in EASY {
            assert!(find(id).is_some(), "{id}");
        }
    }

    #[test]
    fn compose_writes_utf16_reg_with_selected_items() {
        let path = compose(&["show_ext".into(), "no_hibernate".into()], None)
            .unwrap()
            .unwrap();
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let text = String::from_utf16(&units).unwrap();
        assert!(text.starts_with("Windows Registry Editor Version 5.00\r\n"));
        assert!(text.contains("\"HideFileExt\"=dword:00000000"));
        assert!(text.contains("\"HibernateEnabled\"=dword:00000000"));
        assert!(!text.contains("TaskbarAl"));
        assert!(compose(&[], None).unwrap().is_none());
    }
}
