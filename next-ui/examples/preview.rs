// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 无头预览：用模拟后端把各页面画成 PNG（Linux 上也能跑）。
//!
//! ```text
//! FLUENT_FONT_DIR=<含 msyh.ttc 等字体的目录> cargo run -p letrecovery-next-ui --example preview -- <输出目录>
//! ```
//! 语言包从 assets/release/lang 读取。
use fluent::app::headless::Headless;
use fluent::res::Theme;
use next_ui::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, OnceLock};

static TABLE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn set_language(code: &str) {
    let table = TABLE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = HashMap::new();
    if code != "zh-CN" {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/release/lang")
            .join(format!("{code}.json"));
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let v: serde_json::Value =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).expect("language json");
        if let Some(d) = v.get("data").and_then(|d| d.as_object()) {
            for (k, v) in d {
                if let Some(s) = v.as_str() {
                    map.insert(k.clone(), s.to_string());
                }
            }
        }
    }
    *table.lock().unwrap() = map;
    i18n::set_language_code(code);
    i18n::set_translator(|s| {
        TABLE
            .get()
            .and_then(|t| t.lock().unwrap().get(s).cloned())
            .unwrap_or_else(|| s.to_string())
    });
}

struct Mock {
    lang: Mutex<String>,
    clock_failure: bool,
}

struct FakeTask {
    events: Mutex<Vec<DownloadEvent>>,
}
impl DownloadTask for FakeTask {
    fn try_event(&self) -> Option<DownloadEvent> {
        let mut e = self.events.lock().unwrap();
        if e.is_empty() {
            None
        } else {
            Some(e.remove(0))
        }
    }
    fn pause(&self) {}
    fn resume(&self) {}
    fn cancel(&self) {}
}

impl Backend for Mock {
    fn load_catalogue(&self) -> Result<Catalogue, CatalogueError> {
        if self.clock_failure {
            return Err(CatalogueError::Clock(
                "invalid peer certificate: NotValidYet".into(),
            ));
        }
        let sys = |n: &str, d: &str| CatalogueRow {
            name: n.into(),
            detail: d.into(),
            installable: true,
            attended: false,
            ..CatalogueRow::default()
        };
        let soft = |n: &str, v: &str, about: &str, size: &str| CatalogueRow {
            name: n.into(),
            detail: v.into(),
            description: about.into(),
            size: size.into(),
            date: "2026-11-02".into(),
            installable: true,
            attended: false,
            icon: std::env::var_os("PREVIEW_ICONS").is_some(),
        };
        let group = |kind: &str, name: &str, rows: Vec<CatalogueRow>| SoftwareGroup {
            kind: kind.into(),
            name: name.into(),
            rows,
        };
        Ok(Catalogue {
            systems: vec![
                sys("Windows 11 25H2 专业版", "Windows 11"),
                sys("Windows 11 24H2 专业版", "Windows 11"),
                sys("Windows 11 LTSC 2024", "Windows 11"),
                sys("Windows 10 22H2 专业版", "Windows 10"),
                sys("Windows 10 LTSC 2021", "Windows 10"),
            ],
            software: vec![
                group(
                    "browser",
                    "网页浏览器",
                    vec![
                        soft(
                            "Google Chrome 企业版",
                            "143.0",
                            "访问网站、运行网页应用和管理浏览数据",
                            "118 MB",
                        ),
                        soft("Mozilla Firefox", "146.0", "Mozilla 出品的浏览器", "71 MB"),
                    ],
                ),
                group(
                    "communication",
                    "聊天与会议",
                    vec![
                        soft(
                            "微信 Windows 版",
                            "4.1.5",
                            "即时聊天、文件传输和视频通话",
                            "210 MB",
                        ),
                        soft(
                            "腾讯 QQ",
                            "9.9.25",
                            "即时聊天、文件传输和视频通话",
                            "232 MB",
                        ),
                    ],
                ),
                group(
                    "archive",
                    "压缩与解压",
                    vec![
                        soft(
                            "7-Zip",
                            "26.02",
                            "压缩和解压文件，支持 7z、ZIP、RAR 等格式",
                            "1.6 MB",
                        ),
                        soft(
                            "WinRAR 简体中文版",
                            "7.23",
                            "创建和打开常见压缩文件",
                            "3.9 MB",
                        ),
                    ],
                ),
                group(
                    "utility",
                    "常用工具",
                    vec![soft(
                        "Everything",
                        "1.4.1",
                        "按文件名快速查找整台电脑上的文件",
                        "2.1 MB",
                    )],
                ),
                group(
                    "system",
                    "系统维护",
                    vec![CatalogueRow {
                        installable: false,
                        attended: true,
                        ..soft("Snappy Driver Installer", "1.25", "离线安装驱动", "5.3 MB")
                    }],
                ),
            ]
            .into_iter()
            // 正式目录里的其余分类：看看分类按钮换行的样子
            .chain(
                [
                    ("security", "安全防护", "火绒安全软件"),
                    ("office", "办公与笔记", "Obsidian"),
                    ("document", "文档与 PDF", "Sumatra PDF"),
                    ("cloud", "云盘与同步", "Microsoft OneDrive"),
                    ("development", "开发工具", "Visual Studio Code"),
                    ("runtime", "运行库与环境", ".NET 桌面运行时"),
                    ("network", "网络工具", "WinSCP"),
                    ("remote", "远程控制", "RustDesk"),
                    ("download", "下载工具", "Free Download Manager"),
                    ("media", "影音播放与制作", "VLC media player"),
                    ("graphics", "图像与设计", "GIMP"),
                    ("game", "游戏平台", "Steam"),
                ]
                .map(|(kind, name, item)| group(kind, name, vec![soft(item, "1.0", "", "60 MB")])),
            )
            .collect(),
        })
    }
    /// PREVIEW_ICONS：一个目录，里面是各软件的图标
    fn item_icon(&self, item: ItemRef) -> Option<Vec<u8>> {
        let dir = PathBuf::from(std::env::var_os("PREVIEW_ICONS")?);
        let (group, index) = match item {
            ItemRef::Software { group, index } => (group, index),
            ItemRef::System(index) => {
                let name = if index < 3 {
                    "windows-11"
                } else {
                    "windows-10"
                };
                return std::fs::read(dir.join(format!("{name}.svg"))).ok();
            }
        };
        let files: [&[&str]; 5] = [
            &["google-chrome", "firefox"],
            &["wechat", "qq"],
            &["7zip", "winrar"],
            &["everything"],
            &["sdi"],
        ];
        let name = files.get(group)?.get(index)?;
        std::fs::read(dir.join(format!("{name}.png"))).ok()
    }
    fn start_download(&self, _item: ItemRef, _dir: &Path) -> Result<Box<dyn DownloadTask>, String> {
        if std::env::var("PREVIEW_ONLY").is_ok_and(|only| only == "message") {
            return Err(String::new());
        }
        Ok(Box::new(FakeTask {
            events: Mutex::new(vec![
                DownloadEvent::Started,
                DownloadEvent::Progress {
                    done: 2_190_000_000,
                    total: 5_640_000_000,
                    speed: 23_400_000,
                    paused: false,
                },
            ]),
        }))
    }
    fn download_directory(&self) -> PathBuf {
        PathBuf::from("D:\\LetRecovery\\downloads")
    }
    fn set_download_directory(&self, _d: &Path) {}
    fn download_place(&self) -> SmartPlace {
        SmartPlace {
            directory: Some(self.download_directory()),
            automatic: true,
            note: "D 盘是固态硬盘，还剩 220.0 GB。重装系统时不会被清掉。".into(),
        }
    }
    fn found_images(&self) -> FoundImages {
        let image = |path: &str| FoundImage { path: path.into() };
        // PREVIEW_FOUND：none = 还一个都没找到；many = 找到很多、路径很长，还在找
        match std::env::var("PREVIEW_FOUND").as_deref() {
            Ok("none") => {
                return FoundImages {
                    searching: true,
                    images: Vec::new(),
                }
            }
            Ok("many") => {
                let long = "E:\\LetRecovery-main\\LetRecovery\\.codex-worktrees\\staging-capacity-fix\\artifacts\\release-2026-09-07-1be7536ff90b4772bd0fd57950e0d582\\pkg\\install.wim";
                let mut images = vec![
                    image("E:\\镜像\\29671.1000.260911-1426.RS_PRERELEASE_CLIENTMULTI_X64FRE_ZH-CN.ISO"),
                    image(long),
                    image("E:\\LetRecovery-VMTest\\cache\\windows-c83c7f48f4\\install.wim"),
                    image("D:\\Win1124H2.WIM"),
                    image("E:\\镜像\\zh-cn_windows_10_business_editions_version_22h2_updated_oct_2025_x64_dvd_d4e92df7.iso"),
                    image("E:\\镜像\\cn_windows_7_ultimate_with_sp1_x64_dvd_u_677408.iso"),
                ];
                for i in 1..8 {
                    images.push(image(&format!("F:\\备份\\2026-1{i}\\系统备份.wim")));
                }
                return FoundImages {
                    searching: true,
                    images,
                };
            }
            _ => {}
        }
        FoundImages {
            searching: false,
            images: vec![
                image("D:\\系统\\Win11_25H2_x64.iso"),
                image("D:\\系统\\Windows10_LTSC.iso"),
                image("E:\\备份\\我的系统.wim"),
            ],
        }
    }
    fn search_status(&self) -> SearchStatus {
        SearchStatus {
            reading: String::new(),
            files: 1_284_306,
            version: 1,
        }
    }
    fn search(
        &self,
        _text: &str,
        _kind: FileKind,
        _cancel: &std::sync::atomic::AtomicBool,
    ) -> Option<SearchResult> {
        let row = |name: &str, folder: &str, size: &str| FileRow {
            path: Path::new(folder).join(name),
            name: name.into(),
            folder: folder.into(),
            size: size.into(),
            modified: "2026-12-20 09:12".into(),
            is_folder: false,
        };
        let mut rows = vec![
            row("报告 2026.docx", "C:\\Users\\小明\\Documents", "48.2 KB"),
            row("季度报告.xlsx", "D:\\工作\\2026", "312.0 KB"),
            row("Win11_25H2_x64.iso", "D:\\系统", "5.6 GB"),
        ];
        if std::env::var_os("PREVIEW_MANY").is_some() {
            rows = rows.iter().cycle().take(90).cloned().collect();
        }
        Some(SearchResult { total: 1840, rows })
    }
    fn software_place(&self) -> SmartPlace {
        SmartPlace {
            directory: None,
            automatic: true,
            note: "C 盘是固态硬盘，还剩 88.0 GB。系统盘空间充足。".into(),
        }
    }
    fn pick_folder(&self, _i: &Path) -> Option<PathBuf> {
        None
    }
    fn reveal(&self, _p: &Path) {}
    fn set_system_time(&self, _ms: i64) -> Result<(), String> {
        Ok(())
    }
    fn set_language(&self, code: &str) {
        *self.lang.lock().unwrap() = code.into();
    }
    fn current_language(&self) -> String {
        self.lang.lock().unwrap().clone()
    }
    fn set_theme(&self, _t: ThemeChoice) {}
    fn open_url(&self, _u: &str) {}
    fn copy_text(&self, _t: &str) -> bool {
        true
    }
    fn tools(&self) -> Vec<ToolId> {
        use ToolId::*;
        vec![
            RepairBoot,
            DriverBackupRestore,
            ImportStorageDriver,
            TimeSync,
            ResetNetwork,
            ResetPassword,
            RemoveNvidia,
            RemoveAppx,
            QuickPartition,
            PartitionCopy,
            BatchFormat,
            ExpandC,
            ManageBitLocker,
            DiskSpace,
            RunGhost,
            HardwareInspector,
            NetworkInfo,
            SoftwareList,
            VerifyImage,
            FileHash,
            GhoPassword,
        ]
    }
    fn tool_is_native(&self, tool: ToolId) -> bool {
        matches!(
            tool,
            ToolId::FileHash
                | ToolId::GhoPassword
                | ToolId::VerifyImage
                | ToolId::SoftwareList
                | ToolId::NetworkInfo
                | ToolId::ResetNetwork
                | ToolId::TimeSync
                | ToolId::RunGhost
                | ToolId::DiskSpace
                | ToolId::RepairBoot
                | ToolId::DriverBackupRestore
                | ToolId::RemoveNvidia
                | ToolId::EnterPeMaintenance
                | ToolId::ImportStorageDriver
                | ToolId::ResetPassword
                | ToolId::BatchFormat
                | ToolId::ExpandC
                | ToolId::CleanDisk
                | ToolId::QuickPartition
                | ToolId::PartitionCopy
                | ToolId::ManageBitLocker
                | ToolId::HardwareInspector
                | ToolId::RemoveAppx
        )
    }
    /// 没装的、旧了的、最新的、不让卸载的
    fn software_present(&self) -> Vec<(ItemRef, Installed)> {
        let here = |group, index, version: &str, outdated, can_uninstall| {
            let app = AppRow {
                id: format!("{group}-{index}"),
                name: "Contoso".into(),
                version: version.into(),
                can_uninstall,
                ..AppRow::default()
            };
            (
                ItemRef::Software { group, index },
                Installed { app, outdated },
            )
        };
        vec![
            here(0, 1, "146.0", false, false),
            here(1, 0, "4.1.2.17", true, true),
            here(2, 0, "26.02", false, true),
            here(3, 0, "1.4.0", true, true),
            here(4, 0, "1.25", false, true),
        ]
    }
    fn installed_apps(&self) -> Result<Vec<AppRow>, String> {
        const MB: u64 = 1 << 20;
        let app = |name: &str, version: &str, publisher: &str, mb: u64, day: u8| AppRow {
            id: name.into(),
            name: name.into(),
            version: version.into(),
            publisher: publisher.into(),
            bytes: (mb > 0).then_some(mb * MB),
            day: u32::from(day),
            date: i18n::format_date(2026, 12, day),
            can_uninstall: true,
            can_modify: true,
            has_folder: true,
            has_link: true,
        };
        Ok(vec![
            app("7-Zip 26.01 (x64)", "26.01", "Igor Pavlov", 6, 3),
            app(
                "Microsoft Edge",
                "147.0.3910.60",
                "Microsoft Corporation",
                0,
                28,
            ),
            app("Mozilla Firefox (x64 zh-CN)", "146.0.1", "Mozilla", 245, 19),
            app("OBS Studio", "32.0.4", "OBS Project", 612, 8),
            app("微信", "4.1.2.17", "腾讯科技(深圳)有限公司", 1431, 21),
        ])
    }
    fn app_run(&self, _id: &str, _step: AppStep) -> Result<Box<dyn Job>, String> {
        Ok(Box::new(WindowJob {
            started: std::time::Instant::now(),
            told: false.into(),
        }))
    }
    fn app_traces(&self, id: &str) -> Vec<AppTrace> {
        vec![
            AppTrace {
                kind: i18n::tr("文件夹"),
                path: format!("C:\\Program Files\\{id}"),
                bytes: 38 << 20,
                personal: false,
            },
            AppTrace {
                kind: i18n::tr("注册表项"),
                path: format!("HKCU\\SOFTWARE\\{id}"),
                bytes: 0,
                personal: true,
            },
        ]
    }
    fn run_tool(&self, request: ToolRequest) -> Result<Box<dyn Job>, String> {
        let outcome = match request {
            ToolRequest::NetworkInfo => JobOutcome::Success {
                title: i18n::tr("读取完成"),
                detail: String::new(),
                report: Some(Report::Table {
                    columns: vec![i18n::tr("名称"), i18n::tr("IP 地址"), i18n::tr("状态")],
                    rows: vec![
                        vec![
                            "以太网 (Intel(R) I219-V)".into(),
                            "192.168.1.23".into(),
                            "Up".into(),
                        ],
                        vec!["WLAN".into(), String::new(), "Down".into()],
                    ],
                }),
                restart: false,
            },
            _ => JobOutcome::Success {
                title: i18n::tr("校验完成"),
                detail: String::new(),
                report: Some(Report::Pairs(vec![
                    (i18n::tr("文件"), "D:\\Images\\Win11_25H2.iso".into()),
                    (
                        "SHA-256".into(),
                        "9f8e7d6c5b4a39281706f5e4d3c2b1a09f8e7d6c5b4a39281706f5e4d3c2b1a0".into(),
                    ),
                ])),
                restart: false,
            },
        };
        Ok(Box::new(FakeJob {
            events: Mutex::new(vec![JobEvent::Done(outcome)]),
        }))
    }
    fn tool_targets(&self, _tool: ToolId) -> Result<Vec<(String, String)>, String> {
        Ok(vec![
            ("C:".into(), "C: [Windows 11 专业版] [x64]".into()),
            ("D:".into(), "D: [Windows 10 专业版] [x64]".into()),
        ])
    }
    fn busy(&self) -> bool {
        false
    }
    fn appx_packages(&self, _t: &str) -> Result<Vec<(String, String)>, String> {
        if std::env::var_os("PREVIEW_MANY").is_some() {
            let one = |i: usize| {
                let name = format!("Microsoft.SampleApplication{i}_8wekyb3d8bbwe");
                (name, format!("示例应用 {i}"))
            };
            return Ok((1..=46).map(one).collect());
        }
        Ok(vec![
            (
                "Microsoft.BingWeather_8wekyb3d8bbwe".into(),
                "MSN 天气".into(),
            ),
            (
                "Microsoft.ZuneMusic_8wekyb3d8bbwe".into(),
                "媒体播放器".into(),
            ),
        ])
    }
    fn bitlocker_unlock(&self, _v: &str, _r: bool, _s: String) -> Result<Box<dyn Job>, String> {
        Err("preview".into())
    }
    fn read_clipboard(&self) -> Option<String> {
        None
    }
    fn bitlocker_volumes(&self) -> Result<Vec<LockVolume>, String> {
        Ok(vec![LockVolume {
            drive: "C:".into(),
            label: "Windows".into(),
            total: "237.9 GB".into(),
            status: i18n::tr("未加密"),
            protection: String::new(),
        }])
    }
    fn format_volumes(&self) -> Result<Vec<FormatVolume>, String> {
        let v = |d: &str, l: &str, f: &str, t: &str, r: &str| FormatVolume {
            drive: d.into(),
            label: l.into(),
            file_system: f.into(),
            total: t.into(),
            free: r.into(),
        };
        Ok(vec![
            v("D:", "Data", "NTFS", "931.5 GB", "528.8 GB"),
            v("E:", "USB", "exFAT", "57.6 GB", "41.2 GB"),
        ])
    }
    fn tool_accounts(&self, _t: &str) -> Result<Vec<(String, String)>, String> {
        Ok(vec![
            ("Administrator".into(), "Administrator（已禁用）".into()),
            ("Alice".into(), "Alice".into()),
        ])
    }
    fn tool_confirmation(&self, _r: &ToolRequest) -> Option<ToolConfirm> {
        None
    }
    fn pick_file(&self, _t: &str, _f: &[(String, Vec<String>)]) -> Option<PathBuf> {
        None
    }
    fn backup_sources(&self) -> Result<Vec<VolumeRow>, String> {
        let row = |v: &str, l: &str, t: &str, u: &str, w: bool, sys: bool| VolumeRow {
            volume: v.into(),
            label: l.into(),
            total: t.into(),
            used: u.into(),
            bitlocker: i18n::tr("未加密"),
            status: i18n::tr(if w { "已有系统" } else { "空闲" }),
            has_windows: w,
            is_system: sys,
        };
        Ok(vec![
            row("C:", "Windows", "237.9 GB", "118.4 GB", true, true),
            row("D:", "Data", "931.5 GB", "402.7 GB", false, false),
        ])
    }
    fn backup_defaults(&self) -> BackupDefaults {
        BackupDefaults {
            name: i18n::tr_args("系统备份_{}", &["20261211_1500".into()]),
            description: i18n::tr("使用 LetRecovery 创建的系统备份"),
            source: Some(0),
            in_pe: false,
        }
    }
    fn pick_save_file(&self, _s: &Path, _e: &str, _d: &str) -> Option<PathBuf> {
        None
    }
    fn start_backup(&self, _form: BackupForm) -> Result<Box<dyn Job>, String> {
        Ok(Box::new(FakeJob {
            events: Mutex::new(vec![JobEvent::Progress {
                percent: Some(42),
                text: i18n::tr("正在备份"),
            }]),
        }))
    }
    fn restart(&self) {}
    fn advanced_items(&self, _v: usize) -> Result<Vec<AdvItem>, String> {
        let t = |k: &str, sec: &str, l: &str, on: bool| AdvItem {
            key: k.into(),
            section: sec.into(),
            label: l.into(),
            kind: AdvKind::Toggle,
            on,
            text: String::new(),
            parent: None,
        };
        let f = |k: &str, sec: &str, l: &str, kind: AdvKind, text: &str, parent: &str| AdvItem {
            key: k.into(),
            section: sec.into(),
            label: l.into(),
            kind,
            on: false,
            text: text.into(),
            parent: Some(parent.into()),
        };
        let mut items = vec![
            t("sys0", "系统设置", "移除快捷方式箭头", true),
            t("sys1", "系统设置", "恢复经典右键菜单", true),
            t("sys2", "系统设置", "跳过 Windows 11 联网要求", false),
            t("deploy", "部署脚本", "部署过程中运行脚本", true),
            f(
                "deploy_path",
                "部署脚本",
                "脚本",
                AdvKind::File(vec!["bat".into(), "cmd".into()]),
                "D:\\Scripts\\setup.cmd",
                "deploy",
            ),
            t("admin", "用户与系统盘", "启用内置 Administrator 账户", true),
            f(
                "admin_name",
                "用户与系统盘",
                "Administrator 账户名",
                AdvKind::Text,
                "Administrator",
                "admin",
            ),
            f(
                "admin_password",
                "用户与系统盘",
                "Administrator 密码",
                AdvKind::Password,
                "",
                "admin",
            ),
        ];
        for (g, group) in ["外观与资源管理器", "隐私与广告"].iter().enumerate() {
            let key = format!("tweakgroup:{g}");
            items.push(AdvItem {
                key: key.clone(),
                section: "系统优化".into(),
                label: (*group).into(),
                kind: AdvKind::Group,
                on: false,
                text: String::new(),
                parent: None,
            });
            for (n, label) in ["显示文件扩展名", "桌面显示“此电脑”图标", "关闭广告 ID"]
                .iter()
                .enumerate()
            {
                items.push(AdvItem {
                    key: format!("tweak:{g}{n}"),
                    section: "系统优化".into(),
                    label: (*label).into(),
                    kind: AdvKind::Toggle,
                    on: n == 0,
                    text: String::new(),
                    parent: Some(key.clone()),
                });
            }
        }
        Ok(items)
    }
    fn set_advanced_toggle(&self, _k: &str, _on: bool) -> Result<(), String> {
        Ok(())
    }
    fn set_advanced_text(&self, _k: &str, _t: &str) {}
    fn save_advanced(&self) {}
    fn preinstall_options(&self) -> Vec<(String, String, bool)> {
        vec![
            ("7zip".into(), "压缩 · 7-Zip".into(), true),
            ("vscode".into(), "开发 · Visual Studio Code".into(), false),
        ]
    }
    fn set_preinstall(&self, _ids: &[String]) {}
    fn quick_load(&self) {}
    fn quick_view(&self) -> QuickView {
        const GB: u64 = 1 << 30;
        use BlockAction as A;
        let block = |role: BlockRole, title: &str, bytes: u64, used: Option<u64>| DiskBlock {
            role,
            title: title.into(),
            bytes,
            used,
            ..DiskBlock::default()
        };
        let disk = |title: &str, detail: &str, system: bool| DiskChoice {
            title: title.into(),
            detail: detail.into(),
            system,
        };
        let planning = PLANNING.load(Relaxed);
        let blocks = if planning {
            vec![
                DiskBlock {
                    file_system: "FAT32".into(),
                    ..block(BlockRole::Boot, "EFI 系统分区", GB / 2, None)
                },
                DiskBlock {
                    file_system: "NTFS".into(),
                    letter: Some('E'),
                    label: "Data".into(),
                    actions: vec![A::Delete],
                    ..block(BlockRole::New, "E: Data", 300 * GB, None)
                },
                DiskBlock {
                    actions: vec![A::Create],
                    ..block(BlockRole::Free, "未分配", 165 * GB, None)
                },
            ]
        } else if std::env::var_os("PREVIEW_DISK").is_some() {
            // 分区很多、C 盘快满的磁盘
            const MB: u64 = 1 << 20;
            let volume = |role, title: &str, bytes, free: f64, letter| DiskBlock {
                file_system: "NTFS".into(),
                letter: Some(letter),
                actions: vec![A::Open, A::Resize, A::Letter, A::Format, A::Delete],
                resize: Some((180.5, 480.0)),
                ..block(role, title, bytes, Some(bytes - (free * GB as f64) as u64))
            };
            vec![
                DiskBlock {
                    file_system: "FAT32".into(),
                    note: "电脑启动需要此分区，无法删除或格式化。".into(),
                    ..block(BlockRole::Boot, "EFI 系统分区", 260 * MB, None)
                },
                block(BlockRole::Reserved, "微软保留分区", 16 * MB, None),
                volume(BlockRole::System, "C: OS", 299 * GB, 15.1, 'C'),
                block(BlockRole::Recovery, "恢复分区", GB, None),
                volume(BlockRole::Data, "D:", 200 * GB, 54.8, 'D'),
                volume(BlockRole::Data, "E:", 428 * GB, 55.7, 'E'),
                DiskBlock {
                    actions: vec![A::Create],
                    ..block(BlockRole::Free, "未分配", 900 * MB, None)
                },
                block(BlockRole::Recovery, "分区 7", 24 * GB, None),
                block(BlockRole::Recovery, "恢复分区", 260 * MB, None),
            ]
        } else {
            vec![
                DiskBlock {
                    file_system: "FAT32".into(),
                    note: "电脑启动需要此分区，无法删除或格式化。".into(),
                    ..block(BlockRole::Boot, "EFI 系统分区", GB / 4, None)
                },
                DiskBlock {
                    file_system: "NTFS".into(),
                    letter: Some('C'),
                    actions: vec![A::Open, A::ExpandC],
                    note: "Windows 正在此分区上运行，无法删除或格式化。".into(),
                    ..block(BlockRole::System, "C: Windows", 200 * GB, Some(191 * GB))
                },
                DiskBlock {
                    file_system: "NTFS".into(),
                    letter: Some('D'),
                    label: "资料".into(),
                    actions: vec![
                        A::Open,
                        A::Resize,
                        A::Letter,
                        A::RemoveLetter,
                        A::Format,
                        A::Delete,
                    ],
                    resize: Some((180.5, 480.0)),
                    ..block(BlockRole::Data, "D: 资料", 400 * GB, Some(180 * GB))
                },
                DiskBlock {
                    note: "此分区为 Windows 恢复分区，用于修复系统。".into(),
                    file_system: "NTFS".into(),
                    ..block(BlockRole::Recovery, "恢复分区", GB * 3 / 4, None)
                },
                DiskBlock {
                    actions: vec![A::Create],
                    ..block(BlockRole::Free, "未分配", 80 * GB, None)
                },
            ]
        };
        QuickView {
            disks: vec![
                disk("磁盘 0 · WD Blue SN580", "931.5 GB · GPT", true),
                disk("磁盘 1 · Samsung T7", "465.7 GB · GPT", false),
            ],
            selected_disk: Some(DISK.load(Relaxed)),
            gpt: true,
            selected: Some(if planning { 1 } else { PICKED.load(Relaxed) }),
            blocks,
            planning,
            plan_blocked: if DISK.load(Relaxed) == 0 {
                "Windows 正在此磁盘上运行，无法清空整个磁盘。请在 PE 环境中操作。".into()
            } else {
                String::new()
            },
            editing: planning.then(|| (300.0, Some('E'), "Data".into(), "NTFS".into())),
            letters: vec!['E', 'F', 'G'],
            can_add_esp: false,
            ..QuickView::default()
        }
    }
    fn pc_facts(&self) -> Option<insight::PcFacts> {
        const GB: u64 = 1 << 30;
        // PREVIEW_OLD_PC：旧系统、C 盘快满，能看到要处理的提示
        let old = std::env::var_os("PREVIEW_OLD_PC").is_some();
        Some(insight::PcFacts {
            os_name: if old {
                "Windows 7 旗舰版"
            } else {
                "Windows 11 专业版"
            }
            .into(),
            os_version: if old { "SP1" } else { "25H2" }.into(),
            build: if old { 7601 } else { 26200 },
            installed_at: 1_690_000_000,
            computer: "联想 ThinkBook 14 G6+".into(),
            cpu: "Intel Core Ultra 7 155H".into(),
            cores: 16,
            threads: 22,
            memory_total: 32 * GB,
            memory_free: 19 * GB,
            memory_sticks: 2,
            memory_slots: 2,
            gpu: "Intel Arc Graphics".into(),
            disk_model: "WD Blue SN580".into(),
            disk_bytes: 931 * GB,
            disk_ssd: Some(true),
            disk_nvme: true,
            drive: "C:".into(),
            drive_total: 200 * GB,
            drive_free: if old { 2 * GB } else { 88 * GB },
            uptime: 2 * 86_400 + 3 * 3600,
            uefi: Some(true),
            secure_boot: Some(true),
            startup_items: 14,
            backup_at: Some(0),
            refresh_rate: Some((60, 165)),
            utc_offset: Some(480),
            ..insight::PcFacts::default()
        })
    }
    fn announcements(&self) -> Vec<Announcement> {
        // PREVIEW_NOTICE：tip = 提示公告，popup = 弹窗公告（正文用到各种 Markdown 语法）
        match std::env::var("PREVIEW_NOTICE").as_deref() {
            Ok("tip") => vec![Announcement {
                id: "tip".into(),
                kind: AnnouncementKind::Tip,
                level: AnnouncementLevel::Info,
                title: "春节期间照常维护".into(),
                body: "回复可能会慢一些。".into(),
                link: Some(("查看详情".into(), "https://letrecovery.net".into())),
            }],
            Ok("popup") => {
                let text = include_str!("../../docs/examples/announcements.json");
                let feed: serde_json::Value = serde_json::from_str(text).expect("example json");
                let entry = &feed["announcements"][0];
                let field = |name: &str| entry[name].as_str().unwrap_or_default().to_string();
                vec![Announcement {
                    id: field("id"),
                    kind: AnnouncementKind::Popup,
                    level: AnnouncementLevel::Warning,
                    title: field("title"),
                    body: field("body"),
                    link: Some(("打开官方网站".into(), "https://letrecovery.net".into())),
                }]
            }
            _ => scripted_notice(),
        }
    }
    fn clean_scan(&self) -> Result<CleanScan, String> {
        const MB: u64 = 1 << 20;
        let item =
            |key: &str, group: usize, icon: char, title: &str, detail: &str, mb: u64| CleanItem {
                key: key.into(),
                group,
                icon,
                title: i18n::tr(title),
                detail: i18n::tr(detail),
                bytes: Some(mb * MB),
                recommended: group == 0,
                ..CleanItem::default()
            };
        Ok(CleanScan {
            drive: "C:".into(),
            total: 200 << 30,
            free: 2 << 30,
            groups: ["推荐清理", "按需清理", "深度清理"].map(i18n::tr).to_vec(),
            items: vec![
                item(
                    "user_temp",
                    0,
                    '\u{E8B7}',
                    "临时文件",
                    "程序产生的临时文件，仅清理一天以前的",
                    2_860,
                ),
                item(
                    "browser_cache",
                    0,
                    '\u{E774}',
                    "浏览器缓存",
                    "网页图片等缓存，不影响书签、密码和登录状态",
                    3_120,
                ),
                CleanItem {
                    warning: i18n::tr("其中的文件将被永久删除，无法还原"),
                    ..item(
                        "recycle_bin",
                        1,
                        '\u{E74D}',
                        "回收站",
                        "此磁盘上已删除的文件",
                        4_700,
                    )
                },
                CleanItem {
                    bytes: None,
                    ..item(
                        "compact_os",
                        2,
                        '\u{E73F}',
                        "压缩系统文件",
                        "以压缩方式保存系统文件，通常可释放 2 GB 以上，需要几分钟",
                        0,
                    )
                },
            ],
        })
    }
    fn large_files(&self) -> Result<Vec<LargeFile>, String> {
        Ok(Vec::new())
    }
    fn quick_action(&self, action: QuickAction) {
        match action {
            QuickAction::Plan(on) => PLANNING.store(on, Relaxed),
            QuickAction::Select(Some(i)) => PICKED.store(i, Relaxed),
            QuickAction::SelectDisk(i) => DISK.store(i, Relaxed),
            _ => {}
        }
    }
    fn quick_check(&self) -> Result<ToolConfirm, String> {
        Ok(ToolConfirm {
            title: "清空磁盘 1 并重新分区？".into(),
            content: "磁盘 1（Samsung T7，465.7 GB）上现有的分区和文件都会删除，不能恢复。".into(),
            primary: "清空并分区".into(),
        })
    }
    fn quick_start(&self) -> Result<Box<dyn Job>, String> {
        Err("preview".into())
    }
    fn quick_manage(&self, action: QuickManage) -> Result<ToolConfirm, String> {
        match action {
            QuickManage::Resize { .. } => {
                Err("后面紧挨着别的分区，这个大小要移动它才能做到。".into())
            }
            _ => Ok(ToolConfirm {
                title: "格式化 D: 资料？".into(),
                content: "D: 上的文件都会删除，不能恢复。格式化后是空的 NTFS 分区。".into(),
                primary: "格式化".into(),
            }),
        }
    }
    fn quick_manage_start(&self) -> Result<Box<dyn Job>, String> {
        Ok(Box::new(FormatJob(Mutex::new(vec![JobEvent::Progress {
            percent: Some(40),
            text: "正在格式化 D:".into(),
        }]))))
    }
    fn expand_analyze(&self) -> Result<ExpandInfo, String> {
        Ok(ExpandInfo {
            found: true,
            can_expand: true,
            current_mb: 120 * 1024,
            used_mb: 78 * 1024,
            min_mb: 120 * 1024,
            max_mb: 300 * 1024,
            no_move_max_mb: 160 * 1024,
            default_mb: 160 * 1024,
            ..ExpandInfo::default()
        })
    }
    fn expand_check(&self, _g: f64) -> Result<ToolConfirm, String> {
        Err("preview".into())
    }
    fn expand_start(&self) -> Result<Box<dyn Job>, String> {
        Err("preview".into())
    }
    fn needs_welcome(&self) -> bool {
        std::env::var_os("PREVIEW_WELCOME").is_some()
    }
    fn welcome_greeting(&self) -> String {
        "小明，欢迎使用 LetRecovery (Next)".into()
    }
    fn terms_text(&self) -> String {
        // 长条款：检查内容超出窗口时对话框能否滚动
        if std::env::var_os("PREVIEW_LONG_TERMS").is_some() {
            return (1..=40)
                .map(|i| format!("第 {i} 条　模拟条款文字，用来检查内容超出窗口高度时，对话框的内容区能否滚动、标题与按钮是否固定。"))
                .collect::<Vec<_>>()
                .join("\n");
        }
        "LetRecovery 用户协议……".into()
    }
    fn complete_welcome(&self, _m: usize) {}
    fn easy_mode(&self) -> bool {
        std::env::var_os("PREVIEW_EASY").is_some()
    }
    fn set_easy_mode(&self, _e: bool) {}
    fn easy_view(&self) -> EasyView {
        EasyView {
            systems: vec!["Windows 11 25H2".into(), "Windows 10 22H2".into()],
            selected_system: Some(0),
            volumes: vec!["Windows 11 专业版".into(), "Windows 11 家庭版".into()],
            selected_volume: Some(0),
            description: "微软官方原版镜像，适合大多数电脑。".into(),
            can_install: true,
            ..EasyView::default()
        }
    }
    fn easy_select(&self, _s: Option<usize>, _v: Option<usize>) {}
    fn easy_prepare(&self) -> Result<EasyPlan, String> {
        Ok(EasyPlan {
            keep_files_supported: true,
            system: "Windows 11 25H2".into(),
            target: "C:".into(),
            volume: 6,
        })
    }
    fn easy_start(&self, _k: bool) -> Result<Box<dyn Job>, String> {
        Err("preview".into())
    }
    fn hardware_report(&self) -> Result<Vec<InfoSection>, String> {
        // 读取中的样子：后台读取慢一点
        if std::env::var_os("PREVIEW_HW_SLOW").is_some() {
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        let sec = |t: &str, rows: &[(&str, &str)]| InfoSection {
            title: t.into(),
            rows: rows
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
        };
        Ok(vec![
            sec(
                "系统",
                &[
                    ("操作系统", "Windows 11 专业版 25H2 (26200.7462)"),
                    ("计算机名", "DESKTOP-LR"),
                    ("启动模式", "UEFI"),
                    ("安全启动", "已开启"),
                    ("TPM", "2.0"),
                ],
            ),
            sec(
                "处理器",
                &[
                    ("名称", "AMD Ryzen 7 7840HS w/ Radeon 780M Graphics"),
                    ("核心 / 线程", "8 / 16"),
                    ("基础频率", "3.80 GHz"),
                    ("指令集", "SSE4.2, AVX2, AVX-512"),
                ],
            ),
            sec(
                "主板",
                &[
                    ("制造商", "LENOVO"),
                    ("型号", "LNVNB161216"),
                    ("BIOS", "N3CN32WW (2025-10-11)"),
                ],
            ),
            sec(
                "内存",
                &[
                    ("总容量", "32 GB"),
                    ("插槽 1", "16 GB LPDDR5X 6400 MT/s"),
                    ("插槽 2", "16 GB LPDDR5X 6400 MT/s"),
                ],
            ),
            // 与正式版相同的结构：总的一组只有计数，各设备单独一组（标题按界面语言，英文里设备叫
            // “Graphics adapter 1”、总组叫“GPU”）
            sec(&i18n::tr("显卡"), &[(&i18n::tr("适配器数量"), "2")]),
            sec(
                &i18n::tr_args("显卡 {}", &["1".into()]),
                &[
                    (&i18n::tr("型号"), "NVIDIA GeForce RTX 4060 Laptop GPU"),
                    (&i18n::tr("驱动"), "32.0.15.6094"),
                ],
            ),
            sec(
                &i18n::tr_args("显卡 {}", &["2".into()]),
                &[
                    (&i18n::tr("型号"), "AMD Radeon 780M Graphics"),
                    (&i18n::tr("驱动"), "32.0.21013.1000"),
                ],
            ),
            sec(&i18n::tr("存储设备"), &[(&i18n::tr("物理磁盘数量"), "1")]),
            sec(
                &i18n::tr_args("磁盘 {}", &["1".into()]),
                &[
                    (&i18n::tr("型号"), "SAMSUNG MZVL21T0HCLR 1 TB NVMe"),
                    (&i18n::tr("分区表"), "GPT"),
                ],
            ),
        ])
    }
    fn update_available(&self) -> bool {
        true
    }
    fn update_check_enabled(&self) -> bool {
        true
    }
    fn set_update_check_enabled(&self, _e: bool) {}
    fn check_update(&self) -> Option<UpdateInfo> {
        Some(UpdateInfo {
            version: "1.0.0.2".into(),
            forced: false,
        })
    }
    fn set_custom_unattend(&self, _p: Option<&Path>) -> Result<(), String> {
        Ok(())
    }
    fn custom_unattend(&self) -> Option<String> {
        None
    }
    fn inspect_image(&self, path: &Path) -> Result<InstallImage, String> {
        Ok(InstallImage {
            path: path.display().to_string(),
            volumes: vec![
                "Windows 11 家庭版".into(),
                "Windows 11 专业版".into(),
                "Windows 11 专业工作站版".into(),
            ],
            note: String::new(),
            unattended_default: true,
        })
    }
    fn discover_image(&self) -> Option<PathBuf> {
        std::env::var_os("PREVIEW_NO_IMAGE")
            .is_none()
            .then(|| PathBuf::from("D:\\Images\\Win11_25H2_x64.iso"))
    }
    fn install_targets(&self) -> Result<Vec<InstallTargetRow>, String> {
        let row = |v: &str, l: &str, t: &str, f: &str, st: &str| InstallTargetRow {
            volume: v.into(),
            label: l.into(),
            total: t.into(),
            free: f.into(),
            bitlocker: i18n::tr("未加密"),
            status: i18n::tr(st),
        };
        Ok(vec![
            row("C:", "Windows", "237.9 GB", "119.5 GB", "当前系统"),
            row("D:", "Data", "931.5 GB", "528.8 GB", "空闲"),
        ])
    }
    fn install_options(&self) -> InstallOptions {
        InstallOptions {
            boot_pca: 0,
            format: true,
            add_boot: true,
            unattended: true,
            driver: 0,
            auto_reboot: false,
            boot_mode: 0,
        }
    }
    fn set_install_options(&self, _o: &InstallOptions) {}
    fn dual_boot_size(&self, _v: usize, target: Option<usize>) -> DualBootSize {
        // 和示例里的两个分区对应
        let (from, most) = match target {
            None => ("", 80),
            Some(0) => ("C:", 118),
            Some(_) => ("D:", 527),
        };
        DualBootSize {
            from: from.into(),
            suggested: 80,
            least: 20,
            most,
        }
    }
    fn check_install(&self, _f: &InstallForm) -> InstallCheck {
        InstallCheck::Ready(None)
    }
    fn precheck(&self, _f: &InstallForm) -> Precheck {
        // PREVIEW_DOUBT：1 = 空间不足多半是误报，2 = 按资源管理器的数字也可能不够，disk = 整块硬盘的容量是假的
        let Ok(kind) = std::env::var("PREVIEW_DOUBT") else {
            return Precheck::default();
        };
        Precheck {
            space: Some(SpaceDoubt {
                drive: "C:".into(),
                shown_total: if kind == "2" { 22 << 30 } else { 237 << 30 },
                shown_free: if kind == "2" { 3 << 30 } else { 86 << 30 },
                reported: 3 << 30,
                whole_disk: kind == "disk",
                enough: kind != "2",
            }),
            notes: vec![CheckNote {
                title: "12.4 GB 的个人文件将被清除".into(),
                detail: "这些文件位于桌面、文档、下载等文件夹中。如需保留，请在高级选项中开启“保留个人文件重装”，或先将文件复制到其他磁盘。".into(),
            }],
        }
    }
    fn notice_send(&self, _id: &str, data: &str) -> Result<(), String> {
        println!("提交 {data}");
        Ok(())
    }
    fn notice_results(&self, _id: &str) -> Option<String> {
        let counts = r#"{"1":3,"2":4,"3":21,"4":88,"5":236}"#;
        Some(format!(
            r#"{{"total":352,"fields":{{"rating":{{"average":4.5653,"counts":{counts}}}}}}}"#
        ))
    }
    /// 头两个马上有结果（装好、没装上），第三个一直在下载，后面的排队
    fn software_install(&self, _item: ItemRef) -> Result<Box<dyn Job>, String> {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let events = match COUNT.fetch_add(1, Relaxed) % 3 {
            0 => vec![JobEvent::Done(JobOutcome::Success {
                title: String::new(),
                detail: "安装在 D:\\软件\\火绒安全软件。".into(),
                report: None,
                restart: false,
            })],
            1 => vec![JobEvent::Done(JobOutcome::Cancelled {
                detail: "没有检测到安装完成。安装包在 D:\\LetRecovery\\downloads\\setup.exe。"
                    .into(),
            })],
            _ => vec![JobEvent::Progress {
                percent: Some(42),
                text: "正在下载 · 29.0 MB / 69.0 MB · 3.2 MB/s".into(),
            }],
        };
        Ok(Box::new(FakeJob {
            events: Mutex::new(events),
        }))
    }
    fn start_install(&self, _f: InstallForm) -> Result<Box<dyn Job>, String> {
        // PREVIEW_DONE：button = 等用户重启，auto = 自己重启。事件倒着放，后面的先发
        if let Ok(kind) = std::env::var("PREVIEW_DONE") {
            let steps: Vec<String> = ["准备", "复制文件", "准备重启", "重启后安装"]
                .iter()
                .map(|s| s.to_string())
                .collect();
            let mut events = vec![JobEvent::Done(JobOutcome::Success {
                title: i18n::tr("准备完成"),
                detail: i18n::tr("重启后会自动继续安装，请先保存正在编辑的文件。"),
                report: None,
                restart: true,
            })];
            if kind == "auto" {
                events.push(JobEvent::Restarting);
            }
            events.push(JobEvent::Steps(steps, 3));
            return Ok(Box::new(FakeJob {
                events: Mutex::new(events),
            }));
        }
        Ok(Box::new(FakeJob {
            events: Mutex::new(vec![JobEvent::Progress {
                percent: Some(37),
                text: i18n::tr("释放镜像"),
            }]),
        }))
    }
}

/// 软件自己的卸载程序：开着不到半秒就关了
struct WindowJob {
    started: std::time::Instant,
    told: std::sync::atomic::AtomicBool,
}
impl Job for WindowJob {
    fn try_event(&self) -> Option<JobEvent> {
        if !self.told.swap(true, Relaxed) {
            return Some(JobEvent::Progress {
                percent: None,
                text: i18n::tr("请在打开的窗口中完成操作"),
            });
        }
        (self.started.elapsed().as_millis() > 450).then(|| {
            JobEvent::Done(JobOutcome::Success {
                title: String::new(),
                detail: String::new(),
                report: None,
                restart: false,
            })
        })
    }
    fn cancellable(&self) -> bool {
        true
    }
}

struct FakeJob {
    events: Mutex<Vec<JobEvent>>,
}
impl Job for FakeJob {
    fn try_event(&self) -> Option<JobEvent> {
        let mut e = self.events.lock().unwrap();
        if e.is_empty() {
            None
        } else {
            Some(e.remove(0))
        }
    }
    fn cancellable(&self) -> bool {
        true
    }
}

fn config(region: &str, date: (i32, u8, u8), hour: u8, clock: Option<i64>) -> Config {
    Config {
        product_name: "LetRecovery".into(),
        version: "v1.0.0.1".into(),
        built_at: 1_796_997_600,
        description: i18n::tr("Windows 系统安装、备份和维护工具。"),
        copyright: "© 2026-present Cloud-PE Dev. (NORMAL-EX & hwyyds)".into(),
        preview: Some(Preview {
            built_at: 1_796_997_600,
            expires_at: 1_796_997_600 + 30 * 86_400,
        }),
        region: region.into(),
        april_fools: true,
        today_override: Some(LocalMoment {
            date: CivilDate::new(date.0, date.1, date.2),
            hour,
        }),
        clock_offset_override: clock,
        features: Features {
            download: true,
            backup: true,
            tools: true,
            hardware: true,
        },
        theme: ThemeChoice::System,
        links: Links {
            homepage: "https://letrecovery.cloud-pe.cn".into(),
            issues: "https://github.com/NORMAL-EX/LetRecovery/issues".into(),
            license: "https://github.com/NORMAL-EX/LetRecovery/blob/main/LICENSE".into(),
        },
        languages: vec![
            Language {
                code: "zh-CN".into(),
                name: "简体中文".into(),
            },
            Language {
                code: "en-US".into(),
                name: "English".into(),
            },
            Language {
                code: "ja-JP".into(),
                name: "日本語".into(),
            },
        ],
        hardware: vec![
            InfoSection {
                title: i18n::tr("系统"),
                rows: vec![
                    (i18n::tr("操作系统"), "Windows 11 专业版".into()),
                    (i18n::tr("版本"), "24H2".into()),
                    (i18n::tr("版本号"), "26100.4652".into()),
                ],
            },
            InfoSection {
                title: i18n::tr("处理器"),
                rows: vec![
                    (i18n::tr("型号"), "Intel(R) Core(TM) i7-12700H".into()),
                    (i18n::tr("核心"), "14 核 20 线程".into()),
                ],
            },
        ],
        open_tool: None,
        debug_panel: false,
    }
}

/// 分区页的模拟状态
static PLANNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static PICKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(2);
static DISK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 停在 40% 的格式化任务；点取消后结束
struct FormatJob(Mutex<Vec<JobEvent>>);
impl Job for FormatJob {
    fn cancellable(&self) -> bool {
        true
    }
    fn cancel(&self) {
        self.0
            .lock()
            .unwrap()
            .push(JobEvent::Done(JobOutcome::Success {
                title: "已格式化 D:".into(),
                detail: "现在是空的 NTFS 分区，可用 400.0 GB。".into(),
                report: None,
                restart: false,
            }));
    }
    fn try_event(&self) -> Option<JobEvent> {
        self.0.lock().unwrap().pop()
    }
}

struct Shot<'a> {
    name: &'a str,
    lang: &'a str,
    region: &'a str,
    date: (i32, u8, u8),
    hour: u8,
    clock: Option<i64>,
    page: usize,
    dark: bool,
    clock_failure: bool,
}

fn shoot(dir: &Path, fonts_dir: Option<&Path>, s: &Shot) -> Headless {
    set_language(s.lang);
    let backend = Arc::new(Mock {
        lang: Mutex::new(s.lang.into()),
        clock_failure: s.clock_failure,
    });
    let (app, state, _) = build(config(s.region, s.date, s.hour, s.clock), backend, None);
    let (cfg, b) = app.into_parts(state);
    let fonts = fluent::text::Fonts::load(fonts_dir);
    let mut h = Headless::new(
        cfg,
        b,
        1100.0,
        740.0,
        1.25,
        if s.dark { Theme::Dark } else { Theme::Light },
        fonts,
    );
    h.root.goto(s.page);
    h.settle(0.3);
    // 后台线程（模拟目录、时间）写完后再出一帧
    std::thread::sleep(std::time::Duration::from_millis(150));
    h.root.refresh();
    h.settle(1.5);
    h.save(&dir.join(format!("{}.png", s.name)));
    h
}

/// 打开工具箱里的一个工具，等它读完
/// 同 `shoot`，窗口大小自己定
fn small_shot(dir: &Path, fonts_dir: Option<&Path>, s: &Shot, w: f32, h: f32) {
    set_language(s.lang);
    let backend = Arc::new(Mock {
        lang: Mutex::new(s.lang.into()),
        clock_failure: false,
    });
    let (app, state, _) = build(config(s.region, s.date, s.hour, s.clock), backend, None);
    let (cfg, b) = app.into_parts(state);
    let fonts = fluent::text::Fonts::load(fonts_dir);
    let mut head = Headless::new(cfg, b, w, h, 1.25, Theme::Light, fonts);
    head.root.goto(s.page);
    head.settle(0.3);
    std::thread::sleep(std::time::Duration::from_millis(150));
    head.root.refresh();
    head.settle(1.0);
    head.save(&dir.join(format!("{}.png", s.name)));
    println!("{}", s.name);
}

fn open_tool(fd: Option<&Path>, tool: ToolId, dark: bool) -> Headless {
    set_language("zh-CN");
    let backend = Arc::new(Mock {
        lang: Mutex::new("zh-CN".into()),
        clock_failure: false,
    });
    let mut c = config("CN", (2026, 12, 11), 15, Some(0));
    c.open_tool = Some(tool);
    let (app, state, _) = build(c, backend, None);
    let (cfg, b) = app.into_parts(state);
    let theme = if dark { Theme::Dark } else { Theme::Light };
    let fonts = fluent::text::Fonts::load(fd);
    let mut h = Headless::new(cfg, b, 1100.0, 740.0, 1.25, theme, fonts);
    h.root.goto(4);
    h.settle(0.3);
    std::thread::sleep(std::time::Duration::from_millis(150));
    h.root.refresh();
    h.settle(1.0);
    h
}

/// 欢迎页关掉以后马上弹出公告：公告的正文要完整
fn first_run_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    std::env::set_var("PREVIEW_WELCOME", "1");
    std::env::set_var("PREVIEW_NOTICE", "popup");
    let mut h = shoot(
        dir,
        fd,
        &Shot {
            name: "first_run_1",
            ..*base
        },
    );
    h.click(311.0, 447.0);
    h.settle(0.3);
    h.click(423.0, 528.0);
    for _ in 0..90 {
        h.step(1.0 / 60.0);
    }
    h.save(&dir.join("first_run_2.png"));
    std::env::remove_var("PREVIEW_WELCOME");
    std::env::remove_var("PREVIEW_NOTICE");
}

/// 行很多的表格：窗口多大就显示多少行，不出页面的滚动条
fn table_shots(dir: &Path, fd: Option<&Path>) {
    std::env::set_var("PREVIEW_MANY", "1");
    for (name, tool) in [
        ("appx", ToolId::RemoveAppx),
        ("search", ToolId::FindFiles),
        ("format", ToolId::BatchFormat),
    ] {
        for (size, (w, height)) in [
            ("small", (900, 560)),
            ("normal", (1100, 740)),
            ("large", (1500, 1040)),
        ] {
            let mut h = open_tool(fd, tool, false);
            h.root.set_size(w * 5 / 4, height * 5 / 4, 1.25);
            h.settle(0.8);
            if tool == ToolId::FindFiles {
                let org = h.root.page_org;
                tap(&mut h, org.0 + 100.0, org.1 + 40.0);
                h.type_text("报告");
                // 停一会儿才开始找，在后台线程里
                for _ in 0..60 {
                    h.step(1.0 / 60.0);
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
                h.root.refresh();
                h.settle(1.0);
            }
            h.save(&dir.join(format!("table_{name}_{size}.png")));
            let (_, tall) = h.root.extent;
            println!(
                "{name} {size}: 内容 {tall:.0}，窗口 {:.0}",
                h.root.viewport.h
            );
        }
    }
    std::env::remove_var("PREVIEW_MANY");
}

/// 点一下再等后台线程，等界面停稳
fn tap(h: &mut Headless, x: f32, y: f32) {
    h.click(x, y);
    std::thread::sleep(std::time::Duration::from_millis(260));
    h.root.refresh();
    h.settle(0.8);
}

/// 安装页滚到底时“开始安装”的位置
const START_BUTTON: (f32, f32) = (1024.0, 645.0);

/// 主页的雪：刚打开、鼠标路过（什么都不留下）、不按键推出一个雪球、拖动滚大、落点提示、三个球堆成雪人、换帽子、
/// 搬走、第四个把它压垮
fn snow_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    let save = |h: &Headless, name: &str| {
        h.save(&dir.join(format!("{name}.png")));
        println!("{name}");
    };
    let drag = |h: &mut Headless, from: (f32, f32), to: (f32, f32), frames: u32| {
        for i in 0..=frames {
            let t = i as f32 / frames as f32;
            h.move_to(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            h.step(1.0 / 60.0);
        }
    };
    let open = |dark: bool| {
        shoot(
            dir,
            fd,
            &Shot {
                name: "home_open",
                page: 0,
                date: (2026, 12, 26),
                hour: 15,
                dark,
                ..*base
            },
        )
    };
    let press = |h: &mut Headless, x: f32, y: f32| {
        h.move_to(x, 500.0);
        h.move_to(x, y);
        h.input(fluent::ui::Input::Down(x, y, 1));
        h.frame();
    };
    for dark in [false, true] {
        let suffix = if dark { "_dark" } else { "" };
        let mut h = open(dark);
        h.settle(0.5);
        save(&h, &format!("home_snow{suffix}"));
        // 去任务栏再回来，又贴着底边甩过去：雪还是平的
        drag(&mut h, (300.0, 300.0), (420.0, 738.0), 14);
        h.input(fluent::ui::Input::Leave);
        drag(&mut h, (520.0, 738.0), (460.0, 400.0), 14);
        drag(&mut h, (300.0, 724.0), (900.0, 724.0), 16);
        drag(&mut h, (900.0, 724.0), (900.0, 300.0), 10);
        save(&h, &format!("home_pass{suffix}"));
        // 只移动，不按键：慢慢推，再来回推
        h.settle(1.0);
        drag(&mut h, (360.0, 500.0), (360.0, 724.0), 12);
        let mut at = 360.0_f32;
        for (i, to) in [440.0, 620.0, 420.0, 760.0].into_iter().enumerate() {
            let frames = ((to - at).abs() / 7.0) as u32;
            drag(&mut h, (at, 724.0), (to, 724.0), frames);
            save(&h, &format!("home_push_{}{suffix}", i + 1));
            at = to;
        }

        let mut h = open(dark);
        // 最大的滚三趟，中间的一趟，小的半趟
        for (from, to, passes, x, y, name) in [
            (380.0, 640.0, 3, 640.0, 560.0, "home_big"),
            (930.0, 830.0, 3, 660.0, 420.0, "home_two"),
            (930.0, 860.0, 2, 625.0, 330.0, "home_snowman"),
            (930.0, 880.0, 1, 640.0, 230.0, "home_crush"),
        ] {
            press(&mut h, from, 724.0);
            let mut at = from;
            for pass in 0..passes {
                let next = if pass % 2 == 0 { to } else { from };
                drag(&mut h, (at, 724.0), (next, 724.0), 45);
                at = next;
            }
            drag(&mut h, (at, 724.0), (at, y), 30);
            drag(&mut h, (at, y), (x, y), 40);
            h.settle(0.3);
            save(&h, &format!("{name}_held{suffix}"));
            h.input(fluent::ui::Input::Up(x, y));
            h.frame();
            if name != "home_crush" {
                h.settle(1.0);
                save(&h, &format!("{name}{suffix}"));
            }
            if name == "home_snowman" {
                // 点一下换一顶帽子；最后一次停在挥手的时候
                for look in 0..5 {
                    press(&mut h, 640.0, 640.0);
                    h.input(fluent::ui::Input::Up(640.0, 640.0));
                    for _ in 0..24 {
                        h.step(1.0 / 60.0);
                    }
                    save(&h, &format!("home_cheer_{look}{suffix}"));
                    h.settle(2.0);
                    drag(&mut h, (640.0, 640.0), (430.0, 470.0), 20);
                    h.settle(0.4);
                    save(&h, &format!("home_look_{look}{suffix}"));
                }
                // 整个搬走再搬回来
                press(&mut h, 640.0, 640.0);
                drag(&mut h, (640.0, 640.0), (500.0, 560.0), 30);
                save(&h, &format!("home_carry{suffix}"));
                drag(&mut h, (500.0, 560.0), (640.0, 640.0), 40);
                h.settle(0.3);
                h.input(fluent::ui::Input::Up(640.0, 640.0));
                h.settle(1.0);
            }
            if name == "home_crush" {
                // 压垮的过程，每 0.15 秒一张
                for i in 0..14 {
                    for _ in 0..9 {
                        h.step(1.0 / 60.0);
                    }
                    save(&h, &format!("{name}_{i:02}{suffix}"));
                }
            }
        }
    }
}

/// 在线下载的软件卡片：搜“文件”时没装的、旧了的、最新的都有；再点红色的“卸载”走一遍
fn software_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    let save = |h: &Headless, name: &str| {
        h.save(&dir.join(format!("{name}.png")));
        println!("{name}");
    };
    for (lang, dark) in [("zh-CN", false), ("zh-CN", true), ("de-DE", false)] {
        let suffix = match (lang, dark) {
            ("zh-CN", false) => "",
            ("zh-CN", true) => "_dark",
            _ => "_de",
        };
        let shot = Shot {
            name: "download_systems",
            page: 3,
            dark,
            lang,
            ..*base
        };
        let mut h = shoot(dir, fd, &shot);
        tap(&mut h, 700.0, 130.0);
        tap(&mut h, 690.0, 215.0);
        h.type_text(if lang == "zh-CN" { "文件" } else { "i" });
        h.settle(0.6);
        save(&h, &format!("software_cards{suffix}"));
        if lang != "zh-CN" {
            continue;
        }
        // 第二排左边是最新的：更多菜单、卸载、清理残留
        let buttons = danger_buttons(&mut h);
        let Some((x, y)) = buttons.first().copied() else {
            panic!("没有红色的卸载按钮");
        };
        h.click(x - 84.0, y);
        h.settle(0.6);
        save(&h, &format!("software_more{suffix}"));
        h.key(0x1B);
        h.settle(0.4);
        h.click(x, y);
        h.settle(0.4);
        save(&h, &format!("software_uninstalling{suffix}"));
        std::thread::sleep(std::time::Duration::from_millis(500));
        h.root.refresh();
        h.settle(0.3);
        std::thread::sleep(std::time::Duration::from_millis(200));
        h.root.refresh();
        h.settle(0.8);
        save(&h, &format!("software_traces{suffix}"));
    }
}

/// 页面上红色按钮的中心
fn danger_buttons(h: &mut Headless) -> Vec<(f32, f32)> {
    use fluent::app::widgets::{BtnKind, ButtonW};
    let origin = h.root.page_org;
    let mut found: Vec<(u32, (f32, f32))> = h
        .root
        .core
        .nodes
        .values()
        .filter_map(|node| {
            let button = node.w.as_any().downcast_ref::<ButtonW>()?;
            let r = button.b.rect;
            let at = (origin.0 + r.x + r.w / 2.0, origin.1 + r.y + r.h / 2.0);
            (button.kind == BtnKind::Danger).then_some((node.order, at))
        })
        .collect();
    found.sort_by_key(|(order, _)| *order);
    found.into_iter().map(|(_, at)| at).collect()
}

/// 在线下载的选择夹与分类、标题栏等：要操作几下才出现的画面
fn interact_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    let save = |h: &Headless, name: &str| {
        h.save(&dir.join(format!("{name}.png")));
        println!("{name}");
    };
    // 软件页：第二个标签；悬停在第一个标签上
    for dark in [false, true] {
        let suffix = if dark { "_dark" } else { "" };
        let mut h = shoot(
            dir,
            fd,
            &Shot {
                name: "download_systems",
                page: 3,
                dark,
                ..*base
            },
        );
        h.move_to(700.0, 130.0);
        h.settle(0.3);
        save(&h, &format!("download_systems_hover{suffix}"));
        h.click(700.0, 130.0);
        h.settle(0.5);
        save(&h, &format!("download_software{suffix}"));
    }
    // 一键分区：页面、右键菜单，以及对话框里的每一步
    for dark in [false, true] {
        let suffix = if dark { "_dark" } else { "" };
        let mut h = open_tool(fd, ToolId::QuickPartition, dark);
        save(&h, &format!("partition{suffix}"));
        h.right_click(939.0, 228.0);
        h.settle(0.5);
        save(&h, &format!("partition_menu{suffix}"));
        h.key(0x1B);
        h.settle(0.4);
        // 格式化：填写 → 确认 → 进度 → 结果
        tap(&mut h, 788.0, 424.0);
        save(&h, &format!("part_format_1{suffix}"));
        if dark {
            continue;
        }
        tap(&mut h, 423.0, 489.0);
        save(&h, "part_format_2");
        tap(&mut h, 381.0, 423.0);
        save(&h, "part_format_3");
        tap(&mut h, 640.0, 430.0);
        save(&h, "part_format_4");
        // 调整大小：正常端说做不到时，原因写在对话框里
        let mut h = open_tool(fd, ToolId::QuickPartition, false);
        tap(&mut h, 530.0, 424.0);
        save(&h, "part_resize_1");
        h.key(0x0D);
        h.settle(0.6);
        save(&h, "part_resize_2");
        // 重新划分整个磁盘
        DISK.store(1, Relaxed);
        let mut h = open_tool(fd, ToolId::QuickPartition, false);
        tap(&mut h, 1009.0, 502.0);
        save(&h, "part_plan");
        PLANNING.store(false, Relaxed);
        DISK.store(0, Relaxed);
        save(&open_tool(fd, ToolId::ExpandC, false), "part_expand");
    }
    snow_shots(dir, fd, base);
    // 软件有图标时的样子
    if std::env::var_os("PREVIEW_ICONS").is_some() {
        for dark in [false, true] {
            let mut h = shoot(
                dir,
                fd,
                &Shot {
                    name: "download_icons_base",
                    page: 3,
                    dark,
                    ..*base
                },
            );
            tap(&mut h, 700.0, 130.0);
            let suffix = if dark { "_dark" } else { "" };
            save(&h, &format!("download_icons{suffix}"));
            tap(&mut h, 430.0, 328.0);
            save(&h, &format!("download_icons_2{suffix}"));
        }
    }
    // 换分类：选中条从第一项移到第四项，每 0.05 秒一帧，看动画有没有跳
    let mut h = shoot(
        dir,
        fd,
        &Shot {
            name: "nav_move_base",
            page: 3,
            ..*base
        },
    );
    h.click(700.0, 130.0);
    h.settle(0.5);
    h.click(430.0, 400.0);
    for i in 0..14 {
        save(&h, &format!("nav_move_{i:02}"));
        for _ in 0..3 {
            h.step(1.0 / 60.0);
        }
    }
    // 点“开始安装”以后，先问空间不足是不是误报，再列出要留意的事
    for (kind, dark) in [("1", false), ("1", true), ("2", false), ("disk", false)] {
        let suffix = if dark { "_dark" } else { "" };
        std::env::set_var("PREVIEW_DOUBT", kind);
        let mut h = shoot(
            dir,
            fd,
            &Shot {
                name: "install_before_start",
                page: 1,
                dark,
                ..*base
            },
        );
        h.wheel(700.0, 500.0, -3000.0);
        h.settle(0.6);
        save(&h, "install_bottom");
        tap(&mut h, START_BUTTON.0, START_BUTTON.1);
        save(&h, &format!("install_doubt_{kind}{suffix}"));
        // 答应以后接着看其余要留意的事
        h.key(0x0D);
        h.settle(0.8);
        save(&h, &format!("install_doubt_{kind}_next{suffix}"));
        std::env::remove_var("PREVIEW_DOUBT");
    }
    // 选镜像的输入框：平时、点开（默认选中一项）
    std::env::set_var("PREVIEW_NO_IMAGE", "1");
    let mut h = shoot(
        dir,
        fd,
        &Shot {
            name: "image_box_rest",
            page: 1,
            ..*base
        },
    );
    h.click(600.0, 135.0);
    h.settle(0.5);
    save(&h, "image_box_open");
    h.key(0x28);
    h.settle(0.3);
    save(&h, "image_box_next");
    std::env::remove_var("PREVIEW_NO_IMAGE");
}

fn main() {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "next-ui-shots".into()),
    );
    std::fs::create_dir_all(&dir).ok();
    let fonts_dir = std::env::var_os("FLUENT_FONT_DIR").map(PathBuf::from);
    let fd = fonts_dir.as_deref();
    let base = Shot {
        name: "",
        lang: "zh-CN",
        region: "CN",
        date: (2026, 12, 11),
        hour: 15,
        clock: Some(0),
        page: 0,
        dark: false,
        clock_failure: false,
    };

    // PREVIEW_ONLY：只出一部分画面，改界面时不用等全部画完
    let only = std::env::var("PREVIEW_ONLY").unwrap_or_default();
    match only.as_str() {
        // 主页的雪
        "snow" => return snow_shots(&dir, fd, &base),
        // 安装与卸载程序
        "setup" => return setup_shots(&dir, fd),
        // 主窗口之外的小窗口：提示、使用密码
        "windows" => return window_shots(&dir, fd),
        // 第一次打开：欢迎页，点“开始使用”以后紧接着是弹窗公告
        "first-run" => return first_run_shots(&dir, fd, &base),
        // 行很多的表格在大小不同的窗口里
        "tables" => return table_shots(&dir, fd),
        // 选系统镜像的输入框：还没找到、找到很多
        "found" => return found_shots(&dir, fd, &base),
        // 首次进桌面时右下角的弹窗
        "first-logon" => return first_logon_shots(&dir, fd),
        // 能操作的公告
        "notice" | "notice-controls" => return notice_shots(&dir, fd, &base, &only),
        // 标题下面的信息栏
        "message" => return message_shots(&dir, fd, &base),
        // 右下角的任务列表
        "tasks" => return task_shots(&dir, fd, &base),
        // 窗口拖到最小时各页的样子；PREVIEW_SIZE=800x560 换别的大小，PREVIEW_LANG 换语言
        "small" => {
            let size = std::env::var("PREVIEW_SIZE").unwrap_or_else(|_| {
                format!(
                    "{}x{}",
                    next_ui::SMALLEST_WINDOW.0,
                    next_ui::SMALLEST_WINDOW.1
                )
            });
            let (w, h) = size.split_once('x').expect("PREVIEW_SIZE=宽x高");
            let (w, h): (f32, f32) = (w.parse().unwrap(), h.parse().unwrap());
            let lang = std::env::var("PREVIEW_LANG").unwrap_or_else(|_| "zh-CN".into());
            for page in 0..=7 {
                let shot = Shot {
                    name: &format!("small_{lang}_{size}_{page}"),
                    lang: &lang,
                    page,
                    ..base
                };
                small_shot(&dir, fd, &shot, w, h);
            }
            return;
        }
        // 随机乱点，找偶尔才出现的出错；不出图
        "monkey" => return monkey(fd),
        // 每种语言的主要页面：看有没有放不下的文字
        "languages" => {
            for lang in ["en-US", "de-DE", "fr-FR", "ja-JP", "ko-KR"] {
                for page in 1..=7 {
                    let shot = Shot {
                        name: &format!("{lang}_{page}"),
                        lang,
                        page,
                        ..base
                    };
                    shoot(&dir, fd, &shot);
                }
            }
            return;
        }
        // 在线下载的软件：没装的、旧了的、最新的，以及卸载的过程
        "software" => return software_shots(&dir, fd, &base),
        // 主页的春、夏、秋
        "seasons" => return season_shots(&dir, fd, &base),
        // 一键分区里的分区图
        "disk" => return disk_shots(&dir, fd),
        // PE 端的进度
        "pe" => return pe_shots(&dir, fd),
        // 准备完成、只差重启；还没选镜像时的高级选项；查找文件的右键菜单
        "states" => return state_shots(&dir, fd, &base),
        // 创建双系统：没选分区、选了 C:、选了 D:
        "dual" => return dual_shots(&dir, fd, &base),
        _ => {}
    }

    // 需要点几下、等几帧才看得到的画面；PREVIEW_ONLY=interact 时只出这些
    // rest 是除了它们以外的全部页面
    if only != "rest" {
        interact_shots(&dir, fd, &base);
    }
    if only == "interact" {
        return;
    }

    // 导航栏返回、ContentDialog、加载状态的截图；PREVIEW_QUICK=1 时只出这几张
    {
        let tool_shot = |name: &str, tool: ToolId| {
            set_language("zh-CN");
            let backend = Arc::new(Mock {
                lang: Mutex::new("zh-CN".into()),
                clock_failure: false,
            });
            let mut c = config("CN", (2026, 12, 11), 15, Some(0));
            c.open_tool = Some(tool);
            let (app, state, _) = build(c, backend, None);
            let (cfg, b) = app.into_parts(state);
            let mut h = Headless::new(
                cfg,
                b,
                1100.0,
                740.0,
                1.25,
                Theme::Light,
                fluent::text::Fonts::load(fd),
            );
            h.root.goto(4);
            h.settle(0.3);
            std::thread::sleep(std::time::Duration::from_millis(150));
            h.root.refresh();
            h.settle(1.0);
            h.save(&dir.join(format!("{name}.png")));
            println!("{name}");
            h
        };
        // 在单独页面打开的工具：导航栏返回按钮可用，大标题是工具名，页面里没有“返回”链接
        tool_shot("tool_page_back_zh", ToolId::QuickPartition);
        // 在对话框里完成的工具：ContentDialog 居中，选好源和目标之前主按钮不可用
        tool_shot("tool_dialog_zh", ToolId::PartitionCopy);
        // 硬件信息读取中：加载圈、提示和右侧按钮在同一行，按钮不会被挤出去
        std::env::set_var("PREVIEW_HW_SLOW", "1");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "hardware_loading_zh",
                page: 5,
                ..base
            },
        );
        std::env::remove_var("PREVIEW_HW_SLOW");
        // 首次运行：欢迎对话框 → Tab 到“查看”、回车 → 用户协议（内容高于窗口，可以滚动）
        std::env::set_var("PREVIEW_WELCOME", "1");
        std::env::set_var("PREVIEW_LONG_TERMS", "1");
        let mut h = shoot(
            &dir,
            fd,
            &Shot {
                name: "welcome_dialog_zh",
                ..base
            },
        );
        h.key(0x09);
        h.key(0x0D);
        h.settle(0.6);
        h.save(&dir.join("welcome_terms_zh.png"));
        h.wheel(550.0, 400.0, -6.0);
        h.settle(0.8);
        h.save(&dir.join("welcome_terms_scrolled_zh.png"));
        std::env::remove_var("PREVIEW_LONG_TERMS");
        std::env::remove_var("PREVIEW_WELCOME");
        // 紧凑布局与新控件：管理 BitLocker、高级选项（顶部选项卡 + 折叠卡片）、设置（使用模式）、
        // 小白模式（导航只剩四个页面）、在线下载加载失败（空状态）、硬件信息（折叠卡片）
        tool_shot("tool_bitlocker_zh", ToolId::ManageBitLocker);
        shoot(
            &dir,
            fd,
            &Shot {
                name: "tools_grid_zh",
                page: 4,
                ..base
            },
        );
        shoot(
            &dir,
            fd,
            &Shot {
                name: "install_main_zh",
                page: 1,
                ..base
            },
        );
        shoot(
            &dir,
            fd,
            &Shot {
                name: "about_zh",
                page: 7,
                ..base
            },
        );
        std::env::set_var("PREVIEW_ADVANCED", "1");
        std::env::set_var("PREVIEW_ADV_TAB", "3");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "install_tweaks_zh",
                page: 1,
                ..base
            },
        );
        std::env::remove_var("PREVIEW_ADV_TAB");
        std::env::remove_var("PREVIEW_ADVANCED");
        std::env::set_var("PREVIEW_ADVANCED", "1");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "install_advanced_tabs_zh",
                page: 1,
                ..base
            },
        );
        std::env::remove_var("PREVIEW_ADVANCED");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "settings_mode_zh",
                page: 6,
                ..base
            },
        );
        std::env::set_var("PREVIEW_EASY", "1");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "easy_mode_zh",
                page: 1,
                ..base
            },
        );
        std::env::remove_var("PREVIEW_EASY");
        shoot(
            &dir,
            fd,
            &Shot {
                name: "download_failed_zh",
                page: 3,
                clock_failure: true,
                ..base
            },
        );
        shoot(
            &dir,
            fd,
            &Shot {
                name: "hardware_expanders_zh",
                page: 5,
                ..base
            },
        );
        shoot(
            &dir,
            fd,
            &Shot {
                name: "hardware_expanders_en_dark",
                lang: "en-US",
                dark: true,
                page: 5,
                ..base
            },
        );
        // 性能：拖动改窗口大小时每帧用时（每页从 1100×740 拖到 820×600，30 步，1.5 倍缩放）
        if std::env::var_os("PREVIEW_RESIZE_TIMING").is_some() {
            for page in [0usize, 1, 2, 3, 4, 5, 6] {
                let mut h = shoot(
                    &dir,
                    fd,
                    &Shot {
                        name: "resize_base",
                        page,
                        ..base
                    },
                );
                let builds0 = h.with_ctx(|r, _| r.stats.builds);
                let mut times = Vec::new();
                for i in 0..30 {
                    let w = 1100.0 - (280.0 * i as f32 / 29.0);
                    let hh = 740.0 - (140.0 * i as f32 / 29.0);
                    let t = std::time::Instant::now();
                    h.with_ctx(|r, _| r.set_size((w * 1.5) as u32, (hh * 1.5) as u32, 1.5));
                    h.frame();
                    times.push(t.elapsed().as_secs_f64() * 1000.0);
                }
                let builds = h.with_ctx(|r, _| r.stats.builds) - builds0;
                // 细分：只排版（不改大小、强制重新排版）与只重画（同一大小、整页失效）各用多少
                let st0 = h.with_ctx(|r, _| r.stats);
                let t = std::time::Instant::now();
                for _ in 0..10 {
                    h.with_ctx(|r, _| r.invalidate_all());
                    h.frame();
                }
                let full = t.elapsed().as_secs_f64() * 100.0;
                let st1 = h.with_ctx(|r, _| r.stats);
                println!("  page {page}: full repaint (rebuild+layout+paint) {full:.1} ms/frame, page_px {} uo_px {} per frame", (st1.page_px - st0.page_px) / 10, (st1.uo_px - st0.uo_px) / 10);
                let avg = times.iter().sum::<f64>() / times.len() as f64;
                let max = times.iter().cloned().fold(0.0, f64::max);
                println!("RESIZE page {page}: avg {avg:.1} ms, max {max:.1} ms, builds during resize {builds}");
            }
        }
        // 性能：开合导航栏时每帧用时（与静止时比）
        if std::env::var_os("PREVIEW_PANE_TIMING").is_some() {
            let mut h = shoot(
                &dir,
                fd,
                &Shot {
                    name: "timing_base",
                    page: 1,
                    ..base
                },
            );
            let mut idle = Vec::new();
            for _ in 0..10 {
                let t = std::time::Instant::now();
                h.step(1.0 / 60.0);
                idle.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            h.click(24.0, 56.0);
            let mut anim = Vec::new();
            for _ in 0..20 {
                let t = std::time::Instant::now();
                h.step(1.0 / 60.0);
                anim.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            println!(
                "idle ms {:?}",
                idle.iter().map(|v| v.round() as i64).collect::<Vec<_>>()
            );
            println!(
                "anim ms {:?}",
                anim.iter().map(|v| v.round() as i64).collect::<Vec<_>>()
            );
            return;
        }
        // 抖动检查二：在各页停 30 秒（定时重读会触发重建），每 0.25 秒保存一帧，看内容有没有动
        if std::env::var_os("PREVIEW_JITTER2").is_some() {
            for page in [0usize, 1, 2, 4, 5] {
                let mut h = shoot(
                    &dir,
                    fd,
                    &Shot {
                        name: "jit2_base",
                        page,
                        ..base
                    },
                );
                // 只在内容变了的时候保存（省磁盘）：比较整帧像素
                let mut prev: Option<Vec<u8>> = None;
                for i in 0..120 {
                    h.step(0.25);
                    let path = dir.join("jit2_tmp.png");
                    h.save(&path);
                    let bytes = std::fs::read(&path).unwrap_or_default();
                    if prev.as_ref().is_some_and(|p| *p != bytes) {
                        let _ = std::fs::copy(&path, dir.join(format!("jit2_p{page}_{i:03}.png")));
                    }
                    prev = Some(bytes);
                }
            }
            return;
        }
        // 抖动检查：收起 / 展开导航栏时逐帧保存（看页面内容有没有上下或来回跳）
        if std::env::var_os("PREVIEW_JITTER").is_some() {
            let mut h = shoot(
                &dir,
                fd,
                &Shot {
                    name: "jit_base",
                    page: 1,
                    ..base
                },
            );
            h.click(24.0, 56.0);
            for i in 0..24 {
                h.step(1.0 / 60.0);
                h.save(&dir.join(format!("jit_close_{i:02}.png")));
            }
            h.settle(0.6);
            h.click(24.0, 56.0);
            for i in 0..24 {
                h.step(1.0 / 60.0);
                h.save(&dir.join(format!("jit_open_{i:02}.png")));
            }
            return;
        }
        if std::env::var_os("PREVIEW_QUICK").is_some() {
            return;
        }
    }
    let shots = [
        Shot {
            name: "home_afternoon_zh",
            ..base
        },
        Shot {
            name: "home_spring_festival_zh",
            date: (2026, 2, 17),
            hour: 9,
            ..base
        },
        Shot {
            name: "home_de_unity_ja",
            lang: "ja-JP",
            region: "DE",
            date: (2026, 10, 3),
            hour: 10,
            ..base
        },
        Shot {
            name: "home_thanksgiving_en_dark",
            lang: "en-US",
            region: "US",
            date: (2026, 11, 26),
            hour: 19,
            dark: true,
            ..base
        },
        Shot {
            name: "home_clock_tip_zh",
            clock: Some(3 * 86_400_000 + 7_200_000),
            ..base
        },
        Shot {
            name: "home_april_fools_zh",
            date: (2027, 4, 1),
            hour: 10,
            ..base
        },
        Shot {
            name: "download_zh",
            page: 3,
            ..base
        },
        Shot {
            name: "download_clock_fail_zh",
            page: 3,
            clock: Some(-5 * 86_400_000),
            clock_failure: true,
            ..base
        },
        Shot {
            name: "hardware_zh",
            page: 5,
            ..base
        },
        Shot {
            name: "settings_en",
            lang: "en-US",
            page: 6,
            ..base
        },
        Shot {
            name: "about_zh",
            page: 7,
            ..base
        },
        Shot {
            name: "about_ko_dark",
            lang: "ko-KR",
            page: 7,
            dark: true,
            ..base
        },
        Shot {
            name: "install_zh",
            page: 1,
            ..base
        },
        Shot {
            name: "install_en_dark",
            lang: "en-US",
            page: 1,
            dark: true,
            ..base
        },
        Shot {
            name: "backup_zh",
            page: 2,
            ..base
        },
        Shot {
            name: "backup_en",
            lang: "en-US",
            page: 2,
            ..base
        },
        Shot {
            name: "tools_zh",
            page: 4,
            ..base
        },
        Shot {
            name: "tools_en",
            lang: "en-US",
            page: 4,
            ..base
        },
        Shot {
            name: "home_christmas_eve_de",
            lang: "de-DE",
            region: "DE",
            date: (2026, 12, 24),
            hour: 18,
            ..base
        },
        Shot {
            name: "home_mid_autumn_fr",
            lang: "fr-FR",
            region: "CN",
            date: (2026, 9, 25),
            hour: 20,
            ..base
        },
        Shot {
            name: "home_clock_tip_ja",
            lang: "ja-JP",
            clock: Some(-2 * 3_600_000),
            ..base
        },
        Shot {
            name: "download_clock_fail_en",
            lang: "en-US",
            page: 3,
            clock: Some(-5 * 86_400_000),
            clock_failure: true,
            ..base
        },
    ];
    for s in &shots {
        shoot(&dir, fd, s);
        println!("{}", s.name);
    }

    // 愚人节：鼠标靠近后按钮跑开
    {
        let s = Shot {
            name: "home_april_fools_dodge_zh",
            date: (2027, 4, 1),
            hour: 10,
            ..base
        };
        let mut h = shoot(&dir, fd, &s);
        // 在页面中部来回移动指针，直到按钮开始躲
        for i in 0..20 {
            let x = 420.0 + i as f32 * 12.0;
            h.move_to(x, 560.0);
            h.step(0.05);
        }
        h.settle(0.5);
        h.save(&dir.join("home_april_fools_after_dodge_zh.png"));
        println!("home_april_fools_after_dodge_zh");
    }

    // 启动界面
    for (dark, name) in [(false, "splash_light"), (true, "splash_dark")] {
        set_language("zh-CN");
        let fonts = fluent::text::Fonts::load(fd);
        let mut p = splash::SplashPainter::new(
            fonts,
            dark,
            splash::SplashText {
                product: "LetRecovery".into(),
                suffix: "(Next)".into(),
                note: Some(i18n::tr("内部测试版")),
            },
        );
        let cv = p.paint(1.25, 0.6);
        let rgba = fluent::png::from_premul(cv.pm.data());
        std::fs::write(
            dir.join(format!("{name}.png")),
            fluent::png::encode(cv.pm.width(), cv.pm.height(), &rgba),
        )
        .unwrap();
        println!("{name}");
    }

    // 首次启动的欢迎对话框
    std::env::set_var("PREVIEW_WELCOME", "1");
    let mut h = shoot(
        &dir,
        fd,
        &Shot {
            name: "welcome_zh",
            page: 0,
            ..base
        },
    );
    h.settle(0.2);
    std::env::remove_var("PREVIEW_WELCOME");

    // 安装的高级选项页
    std::env::set_var("PREVIEW_ADVANCED", "1");
    let mut h = shoot(
        &dir,
        fd,
        &Shot {
            name: "install_advanced_zh",
            page: 1,
            ..base
        },
    );
    h.settle(0.2);
    std::env::remove_var("PREVIEW_ADVANCED");

    // BitLocker 解锁对话框（密码框）
    std::env::set_var("PREVIEW_UNLOCK", "1");
    {
        set_language("zh-CN");
        let backend = Arc::new(Mock {
            lang: Mutex::new("zh-CN".into()),
            clock_failure: false,
        });
        let mut c = config("CN", (2026, 12, 11), 15, Some(0));
        c.open_tool = Some(ToolId::ManageBitLocker);
        let (app, state, _) = build(c, backend, None);
        let (cfg, b) = app.into_parts(state);
        let mut h = Headless::new(
            cfg,
            b,
            1100.0,
            740.0,
            1.25,
            Theme::Light,
            fluent::text::Fonts::load(fd),
        );
        h.root.goto(4);
        h.settle(0.3);
        std::thread::sleep(std::time::Duration::from_millis(150));
        h.root.refresh();
        h.settle(1.0);
        h.save(&dir.join("tool_unlock_zh.png"));
        println!("tool_unlock_zh");
    }
    std::env::remove_var("PREVIEW_UNLOCK");

    // 小白模式的系统安装页
    std::env::set_var("PREVIEW_EASY", "1");
    let mut h = shoot(
        &dir,
        fd,
        &Shot {
            name: "install_easy_zh",
            page: 1,
            ..base
        },
    );
    h.settle(0.2);
    std::env::remove_var("PREVIEW_EASY");

    // 工具详情
    for (name, tool, lang) in [
        ("tool_drivers_zh", ToolId::DriverBackupRestore, "zh-CN"),
        ("tool_repair_boot_en", ToolId::RepairBoot, "en-US"),
        ("tool_password_zh", ToolId::ResetPassword, "zh-CN"),
        ("tool_format_zh", ToolId::BatchFormat, "zh-CN"),
        ("tool_bitlocker_en", ToolId::ManageBitLocker, "en-US"),
        ("tool_appx_zh", ToolId::RemoveAppx, "zh-CN"),
        ("tool_copy_zh", ToolId::PartitionCopy, "zh-CN"),
        ("tool_network_zh", ToolId::NetworkInfo, "zh-CN"),
        ("tool_software_en", ToolId::SoftwareList, "en-US"),
        ("tool_expand_zh", ToolId::ExpandC, "zh-CN"),
        ("tool_quick_zh", ToolId::QuickPartition, "zh-CN"),
    ] {
        set_language(lang);
        let backend = Arc::new(Mock {
            lang: Mutex::new(lang.into()),
            clock_failure: false,
        });
        let mut c = config("CN", (2026, 12, 11), 15, Some(0));
        c.open_tool = Some(tool);
        let (app, state, _) = build(c, backend, None);
        let (cfg, b) = app.into_parts(state);
        let mut h = Headless::new(
            cfg,
            b,
            1100.0,
            740.0,
            1.25,
            Theme::Light,
            fluent::text::Fonts::load(fd),
        );
        h.root.goto(4);
        h.settle(0.3);
        std::thread::sleep(std::time::Duration::from_millis(150));
        h.root.refresh();
        h.settle(1.0);
        h.save(&dir.join(format!("{name}.png")));
        println!("{name}");
    }

    // 主页：旧系统 + C 盘快满、本机时间比构建时间还早、纪念日的雪花
    for (name, date, clock, old, dark) in [
        ("home_old_pc_zh", (2026, 12, 16), Some(0), true, false),
        ("home_healthy_zh_dark", (2026, 12, 16), Some(0), false, true),
        ("home_first_line_zh", (2027, 1, 1), Some(0), false, false),
        ("home_first_commit_zh", (2027, 1, 25), Some(0), false, true),
        (
            "home_slow_clock_zh",
            (2026, 12, 16),
            Some(6 * 60_000),
            false,
            false,
        ),
    ] {
        if old {
            std::env::set_var("PREVIEW_OLD_PC", "1");
        }
        shoot(
            &dir,
            fd,
            &Shot {
                name,
                date,
                clock,
                dark,
                ..base
            },
        );
        std::env::remove_var("PREVIEW_OLD_PC");
        println!("{name}");
    }

    // 公告：提示条与弹窗
    for (name, kind, dark) in [
        ("notice_tip_zh", "tip", false),
        ("notice_popup_zh", "popup", false),
        ("notice_popup_zh_dark", "popup", true),
    ] {
        std::env::set_var("PREVIEW_NOTICE", kind);
        shoot(&dir, fd, &Shot { name, dark, ..base });
        println!("{name}");
    }
    std::env::remove_var("PREVIEW_NOTICE");

    // 清理 C 盘
    open_tool(fd, ToolId::CleanDisk, false).save(&dir.join("clean_disk_zh.png"));
    println!("clean_disk_zh");

    // 安装与卸载程序
    setup_shots(&dir, fd);

    // PE 端进度界面
    pe_shots(&dir, fd);
}

/// 随机数：同样的种子每次走同样的步骤
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n.saturating_sub(1))
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
    fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }
}

/// 出错之前的几步
static TRAIL: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// 随机乱点：每个种子开一个新窗口，乱点、拖、打字、改窗口大小、换主题、换页、卡顿。出错的位置只印一次，
/// 连同种子和之前的几步，用同样的种子能重现。`PREVIEW_SEEDS=1-40`，`PREVIEW_STEPS=400`
fn monkey(fd: Option<&Path>) {
    use std::collections::BTreeSet;
    static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    std::panic::set_hook(Box::new(|info| {
        let at = info.location().map(ToString::to_string).unwrap_or_default();
        if !SEEN.lock().unwrap().insert(at.clone()) {
            return;
        }
        let text = info
            .payload()
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| {
                info.payload()
                    .downcast_ref::<&str>()
                    .map(|t| (*t).to_owned())
            })
            .unwrap_or_default();
        let trail = TRAIL.lock().unwrap();
        println!("\n== 出错 {at}\n   {text}");
        for step in trail.iter().rev().take(14).rev() {
            println!("   {step}");
        }
        if std::env::var_os("PREVIEW_TRACE").is_some() {
            println!("{}", std::backtrace::Backtrace::force_capture());
        }
    }));
    let range = std::env::var("PREVIEW_SEEDS").unwrap_or_else(|_| "1-40".into());
    let (from, to) = range.split_once('-').unwrap_or((&range, &range));
    let (from, to): (u32, u32) = (from.parse().unwrap(), to.parse().unwrap());
    let steps: usize = std::env::var("PREVIEW_STEPS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(400);
    for seed in from..=to {
        let before = SEEN.lock().unwrap().len();
        // PREVIEW_STACK=512：在这么多 KB 的栈里跑，看界面要用多深的栈（Windows 主线程默认 1024）
        match std::env::var("PREVIEW_STACK")
            .ok()
            .and_then(|k| k.parse::<usize>().ok())
        {
            Some(kb) => {
                let fd = fd.map(Path::to_path_buf);
                let run = move || run_monkey(fd.as_deref(), seed, steps);
                let thread = std::thread::Builder::new().stack_size(kb << 10);
                let _ = thread.spawn(run).expect("开线程").join();
            }
            None => run_monkey(fd, seed, steps),
        }
        let found = SEEN.lock().unwrap().len() - before;
        println!("种子 {seed}：{steps} 步，新的出错 {found} 处");
    }
}

fn run_monkey(fd: Option<&Path>, seed: u32, steps: usize) {
    use fluent::ui::Input;
    use next_ui::debug_backend::{DataState, NoticeKind, Settings, Simulated};
    let mut dice = Dice(seed.wrapping_mul(2_654_435_761) | 1);
    TRAIL.lock().unwrap().clear();
    let log = |step: usize, text: String| {
        TRAIL
            .lock()
            .unwrap()
            .push(format!("种子 {seed} 第 {step} 步：{text}"))
    };
    let lang = dice.pick(&[
        "zh-CN", "zh-CN", "en-US", "ja-JP", "de-DE", "fr-FR", "ko-KR",
    ]);
    set_language(lang);
    let mock: Arc<dyn Backend> = Arc::new(Mock {
        lang: Mutex::new(lang.into()),
        clock_failure: dice.chance(0.1),
    });
    let simulated = Arc::new(Simulated::new(mock.clone()));
    let state = |dice: &mut Dice| Settings {
        data: dice.pick(&[
            DataState::Normal,
            DataState::Normal,
            DataState::Normal,
            DataState::Empty,
            DataState::Failed,
        ]),
        fail: dice.chance(0.4),
        ui_mode: dice.below(3),
        notice: dice.pick(&[None, None, Some(NoticeKind::Tip), Some(NoticeKind::Popup)]),
        problems: dice.chance(0.1),
        doubt: dice.chance(0.2),
        notes: dice.chance(0.2),
        old_pc: dice.chance(0.3),
        welcome: dice.chance(0.15),
        ..Settings::default()
    };
    let start = state(&mut dice);
    simulated.change(|s| *s = start);
    let backend: Arc<dyn Backend> = if dice.chance(0.5) {
        simulated.clone()
    } else {
        mock
    };
    let region = dice.pick(&["CN", "US", "JP", "AU", "DE"]);
    let date = (2026, 1 + dice.below(12) as u8, 1 + dice.below(28) as u8);
    let mut c = config(region, date, dice.below(24) as u8, Some(0));
    c.debug_panel = dice.chance(0.3);
    log(0, format!("{lang} {region} {date:?}"));
    let (app, model, _) = build(c, backend, None);
    let (cfg, b) = app.into_parts(model);
    let theme = if dice.chance(0.5) {
        Theme::Dark
    } else {
        Theme::Light
    };
    let fonts = fluent::text::Fonts::load(fd);
    let (mut w, mut hh, mut scale) = (1100.0_f32, 740.0_f32, dice.pick(&[1.0, 1.0, 1.25, 1.5]));
    let mut h = Headless::new(cfg, b, w, hh, scale, theme, fonts);
    h.settle(0.2);
    for step in 1..=steps {
        if h.root.quit {
            break;
        }
        let (x, y) = (dice.between(-8.0, w + 8.0), dice.between(-8.0, hh + 8.0));
        match dice.below(100) {
            // 点看得见、点得了的控件
            0..=27 => {
                let o = h.root.page_org;
                let mut spots: Vec<(f32, f32)> = h
                    .root
                    .core
                    .nodes
                    .values()
                    .filter(|n| n.w.focusable())
                    .map(|n| n.w.rect())
                    .map(|r| (o.0 + r.x + r.w * 0.5, o.1 + r.y + r.h * 0.5))
                    .filter(|p| p.0 > 0.0 && p.1 > 0.0 && p.0 < w && p.1 < hh)
                    .collect();
                spots.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if !spots.is_empty() {
                    let (x, y) = spots[dice.below(spots.len())];
                    log(step, format!("点控件 {x:.0},{y:.0}"));
                    h.click(x, y);
                }
            }
            // 对话框、菜单多半在中间
            28..=37 => {
                let (x, y) = (w * dice.between(0.25, 0.75), hh * dice.between(0.2, 0.95));
                log(step, format!("点中间 {x:.0},{y:.0}"));
                h.click(x, y);
            }
            38..=45 => {
                log(step, format!("点 {x:.0},{y:.0}"));
                h.click(x, y);
            }
            46..=49 => {
                log(step, format!("右键 {x:.0},{y:.0}"));
                h.right_click(x, y);
            }
            50..=55 => {
                let (tx, ty) = (dice.between(0.0, w), dice.between(0.0, hh));
                log(step, format!("拖 {x:.0},{y:.0} → {tx:.0},{ty:.0}"));
                h.input(Input::Move(x, y));
                h.input(Input::Down(x, y, 1 + dice.below(3) as u32));
                for i in 1..=6 {
                    let t = i as f32 / 6.0;
                    h.input(Input::Move(x + (tx - x) * t, y + (ty - y) * t));
                    h.step(1.0 / 60.0);
                }
                if dice.chance(0.85) {
                    h.input(Input::Up(tx, ty));
                }
                h.frame();
            }
            56..=61 => {
                let d = dice.between(-12.0, 12.0);
                log(step, format!("滚轮 {d:.1}"));
                h.wheel(x, y, d);
            }
            62..=72 => {
                let vk = dice.pick(&[
                    0x09, 0x09, 0x09, 0x0D, 0x0D, 0x20, 0x1B, 0x1B, 0x25, 0x26, 0x27, 0x28, 0x28,
                    0x24, 0x23, 0x21, 0x22, 0x08, 0x2E, 0x74,
                ]);
                let (shift, ctrl) = (dice.chance(0.2), dice.chance(0.1));
                log(step, format!("按键 {vk:#X} shift={shift} ctrl={ctrl}"));
                for down in [true, false] {
                    h.input(Input::Key {
                        vk,
                        down,
                        shift,
                        ctrl,
                    });
                }
                h.frame();
            }
            73..=77 => {
                let text = dice.pick(&[
                    "a",
                    "C:",
                    "文件",
                    "-1",
                    "99999999999999999999",
                    "0",
                    "é👨‍👩‍👧x",
                    "D:\\x.iso",
                    " ",
                    "1e9",
                    "\u{200b}",
                    "ｱ한",
                ]);
                log(step, format!("打字 {text:?}"));
                h.type_text(text);
            }
            78 => {
                log(step, "输入法".into());
                h.input(Input::ImeComp("ni'hao".into(), vec![0; 6], dice.below(8)));
                h.frame();
                h.input(Input::ImeComp(String::new(), Vec::new(), 0));
                h.input(Input::Ime("你好".into()));
                h.frame();
            }
            79..=82 => {
                w = dice.pick(&[1.0, 40.0, 320.0, 640.0, 1100.0, 1100.0, 1500.0]);
                hh = dice.pick(&[1.0, 30.0, 300.0, 740.0, 740.0, 900.0]);
                if dice.chance(0.3) {
                    scale = dice.pick(&[1.0, 1.25, 1.5, 2.0]);
                }
                log(step, format!("窗口 {w}x{hh} @{scale}"));
                h.scale = scale;
                h.root
                    .set_size((w * scale) as u32, (hh * scale) as u32, scale);
                h.frame();
            }
            83..=85 => {
                let page = dice.below(8);
                log(step, format!("换页 {page}"));
                h.root.goto(page);
                h.frame();
            }
            86..=87 => {
                let new = state(&mut dice);
                log(step, format!("数据 {:?} 失败 {}", new.data, new.fail));
                simulated.change(|s| *s = new);
                h.root.refresh();
            }
            88..=91 => {
                // 后台线程的结果
                log(step, "等一会儿".into());
                std::thread::sleep(std::time::Duration::from_millis(40));
                h.root.refresh();
                h.step(0.3);
            }
            92..=94 => {
                let dt = dice.pick(&[0.0, 0.016, 0.5, 3.0, 60.0, 3600.0]);
                log(step, format!("过了 {dt} 秒"));
                h.step(dt);
            }
            95 => {
                log(step, "离开".into());
                h.input(Input::Leave);
                h.input(Input::Blur);
                h.frame();
            }
            // 小窗口：任务列表、界面调试
            _ => {
                let count = h.windows().len();
                if count > 0 {
                    let at = dice.below(count);
                    let (x, y) = (dice.between(0.0, 420.0), dice.between(0.0, 500.0));
                    log(step, format!("小窗口 {at} 点 {x:.0},{y:.0}"));
                    if dice.chance(0.1) {
                        h.close_window(at);
                    } else {
                        h.window_click(at, x, y);
                    }
                }
            }
        }
        h.step(1.0 / 60.0);
    }
}

/// 带脚本的公告：就用仓库里的示例
fn scripted_notice() -> Vec<Announcement> {
    let only = std::env::var("PREVIEW_ONLY").unwrap_or_default();
    let text = match only.as_str() {
        "notice" => include_str!("../../announcements/_example-survey.md"),
        "notice-controls" => include_str!("notice_controls.md"),
        _ => return Vec::new(),
    };
    let mut parts = text.splitn(3, "---\n").skip(1);
    let title = parts
        .next()
        .unwrap_or("")
        .lines()
        .find_map(|l| l.strip_prefix("title: "));
    vec![Announcement {
        id: "example".into(),
        kind: AnnouncementKind::Popup,
        level: AnnouncementLevel::Info,
        title: title.unwrap_or("公告").to_owned(),
        body: parts.next().unwrap_or("").to_owned(),
        link: None,
    }]
}

fn first_logon_shots(dir: &Path, fd: Option<&Path>) {
    use next_ui::toast::{Mark, ToastPainter, ToastRow, ToastView};
    let row = |name: &str, detail: &str, progress, mark| ToastRow {
        name: name.into(),
        detail: detail.into(),
        progress,
        mark,
    };
    let list = |heading: &str, rows| ToastView {
        heading: heading.into(),
        rows,
        ..ToastView::default()
    };
    let one = |caption: &str, title: &str, progress, mark| ToastView {
        caption: caption.into(),
        title: title.into(),
        progress,
        mark,
        ..ToastView::default()
    };
    let views = [
        list(
            "正在安装软件",
            vec![
                row("7-Zip", "已安装", None, Mark::Done),
                row(
                    "某个名字很长很长很长很长很长很长的软件",
                    "安装失败",
                    None,
                    Mark::Failed,
                ),
                row("微信", "下载中 · 43%", Some(0.43), Mark::Busy),
                row("火绒安全软件", "等待中", None, Mark::Waiting),
            ],
        ),
        list(
            "正在安装软件",
            (0..9)
                .map(|i| match i {
                    0..=5 => row(&format!("软件 {i}"), "已安装", None, Mark::Done),
                    6 => row("火绒安全软件", "请在它的窗口里继续", None, Mark::Busy),
                    _ => row(&format!("软件 {i}"), "等待中", None, Mark::Waiting),
                })
                .collect(),
        ),
        one(
            "文件恢复中 · 62%",
            "正在恢复个人文件",
            Some(0.62),
            Mark::Busy,
        ),
        one("已安装", "微信", Some(1.0), Mark::Done),
    ];
    for dark in [false, true] {
        for (i, view) in views.iter().enumerate() {
            let mut painter = ToastPainter::new(fluent::text::Fonts::load(fd), dark);
            painter.set(view.clone(), 1.0);
            let mut shot = painter.paint(1.5, 1.05);
            for step in 0..60 {
                shot = painter.paint(1.5, 1.05 + f64::from(step) * 0.05);
            }
            let name = format!("first_logon_{i}{}.png", if dark { "_dark" } else { "" });
            shot.pm.save_png(dir.join(name)).unwrap();
        }
    }
}

fn notice_shots(dir: &Path, fd: Option<&Path>, base: &Shot, only: &str) {
    for dark in [false, true] {
        let suffix = if dark { "_dark" } else { "" };
        let shot = Shot {
            name: "notice_before",
            page: 0,
            dark,
            ..*base
        };
        let mut h = shoot(dir, fd, &shot);
        let wait = |h: &mut Headless| {
            for _ in 0..6 {
                std::thread::sleep(std::time::Duration::from_millis(60));
                h.settle(0.3);
            }
        };
        wait(&mut h);
        h.save(&dir.join(format!("{only}{suffix}.png")));
        if only == "notice-controls" {
            continue;
        }
        // 点位置写在环境变量里，方便一步步看：x,y;x,y…
        for (step, at) in std::env::var("PREVIEW_CLICKS")
            .unwrap_or_default()
            .split(';')
            .enumerate()
        {
            let Some((x, y)) = at.split_once(',') else {
                continue;
            };
            h.click(x.parse().unwrap(), y.parse().unwrap());
            wait(&mut h);
            h.save(&dir.join(format!("{only}{suffix}_{}.png", step + 1)));
        }
    }
}

fn message_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    for dark in [false, true] {
        let shot = Shot {
            name: "message_before",
            page: 3,
            dark,
            ..*base
        };
        let mut h = shoot(dir, fd, &shot);
        // 第一张卡片的“下载”
        h.click(602.0, 290.0);
        h.settle(0.5);
        let suffix = if dark { "_dark" } else { "" };
        h.save(&dir.join(format!("message{suffix}.png")));
    }
}

fn task_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    for dark in [false, true] {
        let suffix = if dark { "_dark" } else { "" };
        let mut h = shoot(
            dir,
            fd,
            &Shot {
                name: "download_before",
                page: 3,
                dark,
                ..*base
            },
        );
        // 切到“软件”，依次点四个“安装”
        h.click(700.0, 130.0);
        h.settle(0.6);
        h.save(&dir.join(format!("tasks_page{suffix}.png")));
        for (x, y) in [
            (661.0, 490.0),
            (1021.0, 490.0),
            // 换一个分类
            (506.0, 267.0),
            (661.0, 490.0),
            (1021.0, 490.0),
        ] {
            h.click(x, y);
            for _ in 0..4 {
                std::thread::sleep(std::time::Duration::from_millis(80));
                h.settle(0.2);
            }
        }
        h.save(&dir.join(format!("tasks_page_busy{suffix}.png")));
        if !h.windows().is_empty() {
            h.save_window(0, &dir.join(format!("tasks{suffix}.png")));
            // 关掉主窗口：只剩右下角的小窗口
            let _ = h.root.close_request();
            h.settle(0.4);
            h.save_window(0, &dir.join(format!("tasks_alone{suffix}.png")));
        }
        println!("tasks{suffix}: {} 个小窗口", h.windows().len());
    }
}

fn season_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    let sweep = |h: &mut Headless, from: (f32, f32), to: (f32, f32), frames: u32| {
        for i in 0..=frames {
            let t = i as f32 / frames as f32;
            h.move_to(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            h.step(1.0 / 60.0);
        }
    };
    for (name, date) in [
        ("spring", (2027, 4, 2)),
        ("summer", (2027, 7, 12)),
        ("autumn", (2027, 10, 20)),
    ] {
        for dark in [false, true] {
            let suffix = if dark { "_dark" } else { "" };
            let mut h = shoot(
                dir,
                fd,
                &Shot {
                    name: "home_season",
                    date,
                    page: 0,
                    dark,
                    ..*base
                },
            );
            for _ in 0..240 {
                h.step(1.0 / 60.0);
            }
            h.save(&dir.join(format!("home_{name}{suffix}.png")));
            // 贴着底边来回划几下
            for _ in 0..3 {
                sweep(&mut h, (330.0, 716.0), (720.0, 716.0), 50);
                sweep(&mut h, (720.0, 716.0), (330.0, 716.0), 50);
            }
            sweep(&mut h, (330.0, 716.0), (560.0, 712.0), 14);
            h.save(&dir.join(format!("home_{name}{suffix}_touched.png")));
            h.click(640.0, 715.0);
            for _ in 0..12 {
                h.step(1.0 / 60.0);
            }
            h.save(&dir.join(format!("home_{name}{suffix}_clicked.png")));
            println!("home_{name}{suffix}");
        }
    }
}

fn disk_shots(dir: &Path, fd: Option<&Path>) {
    for (kind, dark) in [("few", false), ("many", false), ("many", true)] {
        if kind == "many" {
            std::env::set_var("PREVIEW_DISK", "1");
        }
        let suffix = if dark { "_dark" } else { "" };
        let mut h = open_tool(fd, ToolId::QuickPartition, dark);
        h.save(&dir.join(format!("disk_{kind}{suffix}.png")));
        // 指着总览条中间：对应的卡片一起亮
        h.move_to(620.0, 178.0);
        h.settle(0.4);
        h.save(&dir.join(format!("disk_{kind}{suffix}_hover.png")));
        h.right_click(880.0, 230.0);
        h.settle(0.5);
        h.save(&dir.join(format!("disk_{kind}{suffix}_menu.png")));
        println!("disk_{kind}{suffix}");
    }
    std::env::remove_var("PREVIEW_DISK");
}

fn state_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    for (kind, dark) in [("button", false), ("auto", true)] {
        std::env::set_var("PREVIEW_DONE", kind);
        let mut h = shoot(
            dir,
            fd,
            &Shot {
                name: "install_before",
                page: 1,
                dark,
                ..*base
            },
        );
        // “开始安装”
        h.click(988.0, 629.0);
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(60));
            h.settle(0.2);
        }
        h.save(&dir.join(format!("install_waits_{kind}.png")));
    }
    std::env::remove_var("PREVIEW_DONE");
    std::env::set_var("PREVIEW_NO_IMAGE", "1");
    std::env::set_var("PREVIEW_ADVANCED", "1");
    shoot(
        dir,
        fd,
        &Shot {
            name: "advanced_without_image",
            page: 1,
            ..*base
        },
    );
    std::env::remove_var("PREVIEW_ADVANCED");
    std::env::remove_var("PREVIEW_NO_IMAGE");
}

fn found_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    std::env::set_var("PREVIEW_NO_IMAGE", "1");
    for (found, dark) in [("none", false), ("many", false), ("many", true)] {
        std::env::set_var("PREVIEW_FOUND", found);
        let name = format!("found_{found}{}", if dark { "_dark" } else { "" });
        let mut h = shoot(
            dir,
            fd,
            &Shot {
                name: &format!("{name}_rest"),
                page: 1,
                dark,
                ..*base
            },
        );
        h.click(600.0, 135.0);
        h.settle(0.5);
        h.save(&dir.join(format!("{name}_open.png")));
        // 指针移到第三项
        h.move_to(600.0, 255.0);
        h.settle(0.3);
        h.save(&dir.join(format!("{name}_hover.png")));
        h.wheel(600.0, 255.0, -3.0);
        h.settle(0.5);
        h.save(&dir.join(format!("{name}_scrolled.png")));
        println!("{name}");
    }
    std::env::remove_var("PREVIEW_FOUND");
    std::env::remove_var("PREVIEW_NO_IMAGE");
}

fn dual_shots(dir: &Path, fd: Option<&Path>, base: &Shot) {
    std::env::set_var("PREVIEW_INSTALL_MODE", "2");
    for (lang, suffix) in [("zh-CN", "zh"), ("de-DE", "de")] {
        set_language(lang);
        for (row, name) in [("", "none"), ("0", "c"), ("1", "d")] {
            std::env::set_var("PREVIEW_INSTALL_TARGET", row);
            let name = format!("install_dual_{name}_{suffix}");
            shoot(
                dir,
                fd,
                &Shot {
                    name: &name,
                    page: 1,
                    lang,
                    ..*base
                },
            );
            println!("{name}");
        }
    }
    std::env::remove_var("PREVIEW_INSTALL_MODE");
    std::env::remove_var("PREVIEW_INSTALL_TARGET");
}

/// 高度跟着内容走的小窗口
fn window_shots(dir: &Path, fd: Option<&Path>) {
    use next_ui::standalone::{crash_view, message_view, password_view, WINDOW};
    let shot = |name: &str, dark: bool, mut view: Box<dyn FnMut(&mut fluent::app::Ui)>| {
        let title = "LetRecovery".to_owned();
        let cfg = fluent::app::AppCfg {
            title: title.clone(),
            size: (WINDOW.0, 240.0),
            min: None,
            fit: Some(WINDOW.1),
            theme: fluent::app::ThemeMode::System,
            mica: true,
            title_bar: None,
            pages: vec![fluent::app::PageDef { title, icon: None }],
            footer: Vec::new(),
            nav: false,
        };
        let theme = if dark { Theme::Dark } else { Theme::Light };
        let fonts = fluent::text::Fonts::load(fd);
        let build = Box::new(move |ui: &mut fluent::app::Ui, _| view(ui));
        let mut h = Headless::new(cfg, build, WINDOW.0, 240.0, 1.25, theme, fonts);
        h.fit_window(WINDOW.1);
        h.save(&dir.join(format!("{name}.png")));
        println!("{name} {:.0}", h.root.viewport.h);
    };
    for (lang, suffix) in [("zh-CN", "zh"), ("en-US", "en"), ("de-DE", "de")] {
        set_language(lang);
        let messages = [
            ("window_personal", "本软件免费，仅供个人使用", "本软件为免费软件，仅供个人使用，严禁用于任何商业用途。\r\n严禁倒卖、出租或捆绑销售；如果你是花钱买到的，请立即退款并举报卖家。"),
            ("window_missing", "LetRecovery 无法启动", "程序文件不完整，无法正常运行。\n\n请重新下载完整安装包。"),
            ("window_broken_setup", "安装程序已损坏", "文件没有下载完整。请重新下载安装程序。"),
        ];
        for (at, (name, title, text)) in messages.into_iter().enumerate() {
            let (title, text) = (i18n::tr(title), i18n::tr(text));
            let view = Box::new(move |ui: &mut fluent::app::Ui| {
                message_view(ui, &title, &text);
            });
            shot(&format!("{name}_{suffix}"), at == 1, view);
        }
        for (name, dark, record) in [
            (
                "window_crash",
                false,
                r"D:\软件\LetRecovery\log\crash-20270102-101530.log",
            ),
            ("window_crash_dark", true, ""),
        ] {
            let view = Box::new(move |ui: &mut fluent::app::Ui| {
                crash_view(ui, record);
            });
            shot(&format!("{name}_{suffix}"), dark, view);
        }
        for (name, text, typed) in [
            ("window_password", "此版本需要密码，请输入后继续。", ""),
            (
                "window_password_wrong",
                "密码不正确，请重新输入。",
                "1234567",
            ),
        ] {
            let (title, text) = (i18n::tr("请输入使用密码"), i18n::tr(text));
            let mut typed = typed.to_owned();
            let view = Box::new(move |ui: &mut fluent::app::Ui| {
                password_view(ui, &title, &text, &mut typed);
            });
            shot(&format!("{name}_{suffix}"), suffix == "en", view);
        }
    }
}

fn setup_shots(dir: &Path, fd: Option<&Path>) {
    use next_ui::setup_view::{InUse, Relation, SetupPhase, SetupView, WINDOW};
    let ready = || SetupView {
        version: "v1.0.0.1".into(),
        needed: 812 << 20,
        launch: true,
        place: SmartPlace {
            directory: Some(PathBuf::from("D:\\LetRecovery")),
            automatic: true,
            note: [
                i18n::tr_args(
                    "{} 盘为固态硬盘，剩余 {}。",
                    &["D".into(), "320.0 GB".into()],
                ),
                i18n::tr("重新安装系统时不会被清除。"),
            ]
            .join(if i18n::language_code().starts_with(['z', 'j']) {
                ""
            } else {
                " "
            }),
        },
        ..SetupView::default()
    };
    let with = |phase: SetupPhase| SetupView { phase, ..ready() };
    let working = |percent| SetupPhase::Working {
        percent,
        file: "bin/pe/LetRecovery_PE.wim".into(),
        cancellable: percent < 100,
    };
    let done = || SetupPhase::Done {
        note: String::new(),
    };
    let update = || SetupView {
        installed: "1.0.0.0".into(),
        relation: Relation::Newer,
        ..ready()
    };
    let same = || SetupView {
        installed: "1.0.0.1".into(),
        relation: Relation::Same,
        ..ready()
    };
    let older = || SetupView {
        installed: "1.0.2.0".into(),
        relation: Relation::Older,
        ..ready()
    };
    let no_space = || SetupView {
        problem: i18n::tr_args(
            "空间不足：需要 {}，{} 盘仅剩 {}。",
            &["812.0 MB".into(), "D".into(), "300.0 MB".into()],
        ),
        place: SmartPlace {
            automatic: false,
            note: String::new(),
            ..ready().place
        },
        ..ready()
    };
    let failed = || {
        with(SetupPhase::Failed {
            message: i18n::tr("LetRecovery 正在运行。请先关闭，再单击“重试”。"),
        })
    };
    let uninstall = || SetupView {
        uninstall: true,
        everything: true,
        ..ready()
    };
    let locating = || SetupView {
        locating: true,
        place: SmartPlace::default(),
        ..ready()
    };
    type Make<'a> = &'a dyn Fn() -> SetupView;
    let busy = || SetupView {
        phase: SetupPhase::Running(InUse::Busy),
        ..update()
    };
    let removing = || SetupView {
        phase: SetupPhase::Running(InUse::Idle),
        ..uninstall()
    };
    let views: [(&str, Make, bool, (f32, f32)); 18] = [
        (
            "setup_close",
            &|| with(SetupPhase::Running(InUse::Idle)),
            false,
            WINDOW,
        ),
        (
            "setup_close_old",
            &|| with(SetupPhase::Running(InUse::Unknown)),
            true,
            WINDOW,
        ),
        ("setup_close_busy", &busy, false, WINDOW),
        ("setup_close_uninstall", &removing, false, WINDOW),
        ("setup_locating", &locating, false, WINDOW),
        ("setup_ready", &ready, false, WINDOW),
        ("setup_ready_dark", &ready, true, WINDOW),
        ("setup_update", &update, false, WINDOW),
        ("setup_same", &same, true, WINDOW),
        ("setup_older", &older, false, WINDOW),
        ("setup_no_space", &no_space, false, WINDOW),
        ("setup_working", &|| with(working(42)), false, WINDOW),
        ("setup_finishing", &|| with(working(100)), true, WINDOW),
        ("setup_done", &|| with(done()), false, WINDOW),
        ("setup_failed", &failed, false, WINDOW),
        ("setup_uninstall", &uninstall, false, WINDOW),
        ("setup_uninstall_dark", &uninstall, true, WINDOW),
        ("setup_large", &ready, false, (900.0, 600.0)),
    ];
    for (lang, suffix) in [
        ("zh-CN", "zh"),
        ("en-US", "en"),
        ("de-DE", "de"),
        ("ja-JP", "ja"),
    ] {
        set_language(lang);
        for (name, make, dark, size) in &views {
            let mut view = make();
            let title = i18n::tr("LetRecovery 安装程序");
            let cfg = fluent::app::AppCfg {
                title: title.clone(),
                size: *size,
                min: None,
                fit: None,
                theme: fluent::app::ThemeMode::System,
                mica: true,
                title_bar: None,
                pages: vec![fluent::app::PageDef { title, icon: None }],
                footer: Vec::new(),
                nav: false,
            };
            let mut h = Headless::new(
                cfg,
                Box::new(move |ui: &mut fluent::app::Ui, _| {
                    let _ = view.frame(ui);
                }),
                size.0,
                size.1,
                1.25,
                if *dark { Theme::Dark } else { Theme::Light },
                fluent::text::Fonts::load(fd),
            );
            h.settle(1.0);
            h.save(&dir.join(format!("{name}_{suffix}.png")));
            println!("{name}_{suffix}");
        }
    }
}

fn pe_shots(dir: &Path, fd: Option<&Path>) {
    use next_ui::pe_view::{self, Banner, PeDetail, PeProgress, WINDOW};
    set_language("zh-CN");
    let tr = |s: &str| i18n::tr(s);
    let steps: Vec<String> = ["准备", "安装系统", "配置系统", "完成"]
        .iter()
        .map(|s| tr(s))
        .collect();
    let title = tr("LetRecovery PE 安装助手").replace("LetRecovery", "LetRecovery (Next)");
    let running = PeProgress {
        status: tr("正在安装系统"),
        hint: tr("请不要关闭电源，完成后会自动重启。"),
        steps: Some((steps.clone(), 1)),
        failed: false,
        percent: Some(31),
        banner: None,
    };
    let preparing = PeProgress {
        status: tr("正在准备安装"),
        steps: Some((steps.clone(), 0)),
        percent: None,
        ..running.clone()
    };
    let failed = PeProgress {
        status: tr("操作失败"),
        hint: String::new(),
        failed: true,
        banner: Some(Banner::Error {
            title: String::new(),
            message: "DISM 返回错误 0x80070070：磁盘空间不足。".into(),
        }),
        ..running.clone()
    };
    let done = PeProgress {
        status: tr("安装完成，即将重启"),
        hint: String::new(),
        steps: Some((steps.clone(), steps.len())),
        percent: Some(100),
        banner: Some(Banner::Success(String::new())),
        ..running.clone()
    };
    let detail = PeDetail {
        title: tr("高级选项"),
        subtitle: String::new(),
        rows: vec![
            (tr("无人值守安装"), tr("已启用")),
            (tr("导入驱动"), tr("已启用")),
            (tr("修复引导"), "UEFI".into()),
        ],
        note: String::new(),
        next_label: tr("恢复信息"),
    };
    for (name, view, dark) in [
        ("pe_preparing_zh", preparing, true),
        ("pe_running_zh", running.clone(), false),
        ("pe_failed_zh", failed, false),
        ("pe_done_zh", done, true),
    ] {
        let v = view;
        let cfg = fluent::app::AppCfg {
            title: title.clone(),
            size: WINDOW,
            min: None,
            fit: None,
            theme: fluent::app::ThemeMode::System,
            mica: true,
            title_bar: None,
            pages: vec![fluent::app::PageDef {
                title: title.clone(),
                icon: None,
            }],
            footer: Vec::new(),
            nav: false,
        };
        let mut h = Headless::new(
            cfg,
            Box::new(move |ui: &mut fluent::app::Ui, _| {
                pe_view::progress(ui, &v);
            }),
            WINDOW.0,
            WINDOW.1,
            1.25,
            if dark { Theme::Dark } else { Theme::Light },
            fluent::text::Fonts::load(fd),
        );
        h.settle(1.0);
        h.save(&dir.join(format!("{name}.png")));
        println!("{name}");
    }
    let v = detail;
    let cfg = fluent::app::AppCfg {
        title: title.clone(),
        size: (680.0, 640.0),
        min: None,
        fit: None,
        theme: fluent::app::ThemeMode::System,
        mica: true,
        title_bar: None,
        pages: vec![fluent::app::PageDef { title, icon: None }],
        footer: Vec::new(),
        nav: false,
    };
    let mut h = Headless::new(
        cfg,
        Box::new(move |ui: &mut fluent::app::Ui, _| {
            let _ = pe_view::detail(ui, &v, "返回");
        }),
        680.0,
        480.0,
        1.25,
        Theme::Light,
        fluent::text::Fonts::load(fd),
    );
    h.settle(0.6);
    h.save(&dir.join("pe_detail_zh.png"));
    println!("pe_detail_zh");
}
