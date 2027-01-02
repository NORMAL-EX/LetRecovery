// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面演示版（ui-demo）：新界面的所有操作都只做模拟，不读写磁盘、引导和系统设置。
//! 安装沿用经典演示版的做法：真实的阶段流程 + 只报告进度的演示后端。
use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::next_backend::{done, spawn_job, JobSender};
use next_ui::{
    BitLockerAction, FormatVolume, InstallCheck, InstallForm, InstallImage, InstallMode, Job,
    JobEvent, JobOutcome, LockVolume, Report, ToolConfirm, ToolId, ToolRequest,
};

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// 按步骤推进的模拟任务
fn simulate(steps: Vec<(String, u32)>, outcome: JobOutcome, cancellable: bool) -> Box<dyn Job> {
    spawn_job(cancellable, move |tx: JobSender, cancel| {
        let total: u32 = steps.iter().map(|(_, t)| *t).sum::<u32>().max(1);
        let mut done_ticks = 0u32;
        for (text, ticks) in steps {
            for _ in 0..ticks {
                if cancel.load(Ordering::SeqCst) {
                    return done(
                        &tx,
                        JobOutcome::Cancelled {
                            detail: crate::tr!("演示版不会进行任何更改。"),
                        },
                    );
                }
                done_ticks += 1;
                let _ = tx.send(JobEvent::Progress {
                    percent: Some((done_ticks * 100 / total).min(100) as u8),
                    text: text.clone(),
                });
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        done(&tx, outcome);
    })
}

fn demo_done(title: String) -> JobOutcome {
    JobOutcome::Success {
        title,
        detail: crate::tr!("演示版不会进行任何更改。"),
        report: None,
        restart: false,
    }
}

pub(crate) fn backup_job() -> Box<dyn Job> {
    // 与正式版的直接备份相同的步骤条：准备 → 备份分区 → 完成
    spawn_job(true, move |tx: JobSender, cancel| {
        let labels: Vec<String> = ["准备", "备份分区", "完成"]
            .iter()
            .map(|t| t.to_string())
            .collect();
        let _ = tx.send(JobEvent::Steps(labels.clone(), 0));
        std::thread::sleep(std::time::Duration::from_millis(600));
        let _ = tx.send(JobEvent::Steps(labels.clone(), 1));
        for tick in 1..=60u32 {
            if cancel.load(Ordering::SeqCst) {
                return done(
                    &tx,
                    JobOutcome::Cancelled {
                        detail: crate::tr!("演示版不会进行任何更改。"),
                    },
                );
            }
            let _ = tx.send(JobEvent::Progress {
                percent: Some((tick * 100 / 60) as u8),
                text: crate::tr!("正在备份"),
            });
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = tx.send(JobEvent::Steps(labels.clone(), labels.len()));
        done(&tx, demo_done(crate::tr!("系统备份已完成")));
    })
}

pub(crate) fn image(path: &std::path::Path) -> InstallImage {
    InstallImage {
        path: path.display().to_string(),
        volumes: [
            "Windows 11 家庭版",
            "Windows 11 专业版",
            "Windows 11 专业工作站版",
            "Windows 11 教育版",
        ]
        .iter()
        .map(|v| v.to_string())
        .collect(),
        note: String::new(),
        unattended_default: true,
    }
}

pub(crate) fn check_install(form: &InstallForm) -> InstallCheck {
    match form.mode {
        InstallMode::Reinstall => InstallCheck::Ready(None),
        InstallMode::FullDisk => InstallCheck::Ready(Some(ToolConfirm {
            title: crate::tr!("全盘重装前最后确认"),
            content: crate::tr!(
                "即将清空以下电脑内置硬盘：\r\n{}\r\n\r\n这些硬盘上现有的 Windows、分区和个人文件都会被删除，请先确认重要文件已经备份。\r\n\r\n新系统将安装到你选择的硬盘，程序会自动分配 Windows 分区和数据分区；其他内置硬盘会重新建立为数据盘。安装过程中请勿关机或拔出硬盘。",
                "• SAMSUNG MZVL21T0HCLR (1 TB)"
            ),
            primary: crate::tr!("我已备份，开始全盘重装"),
        })),
        InstallMode::DualBoot => InstallCheck::Ready(Some(ToolConfirm {
            title: crate::tr!("创建双系统前最后确认"),
            content: crate::tr!(
                "将在 {}: 分区末尾划出 {} GB 空间，新建一个 Windows 分区，并把新系统加入开机启动菜单。若没有其它空间足够的数据分区，程序会在同一次缩卷中额外建立一个数据分区，用于存放本次安装文件；其最低大小按实际文件总量加 2 GB 计算。\r\n\r\n原来的 Windows 和其他分区不会被格式化，但缩小分区和修改启动项仍有风险，请先备份重要文件。如果空间不足或磁盘布局不符合要求，程序会在正常 Windows 中停止，不会重启后才报错。",
                "D",
                form.dual_size_gb
            ),
            primary: crate::tr!("我已备份，开始创建双系统"),
        })),
    }
}

/// 演示安装：真实的阶段流程，后端只报告进度
pub(crate) fn install_job() -> Box<dyn Job> {
    spawn_job(
        true,
        move |tx: JobSender, cancel: Arc<std::sync::atomic::AtomicBool>| {
            use crate::core::native_install_executor::{
                InstallExecutionContext, InstallExecutionError, InstallExecutionOutcome,
                NativeInstallExecutor,
            };
            let intent = crate::core::ui_demo::install_intent(false);
            let context = InstallExecutionContext::default();
            let mut reporter = crate::next_install::progress_reporter(
                tx.clone(),
                crate::next_install::install_steps(
                    intent.mode == crate::core::native_install_controller::InstallMode::Direct,
                ),
            );
            let cancellation = || cancel.load(Ordering::SeqCst);
            let mut backend = crate::core::ui_demo::DemoInstallBackend;
            let outcome = match NativeInstallExecutor::execute_demo(
                &intent,
                &context,
                &mut backend,
                &mut reporter,
                &cancellation,
            ) {
                Ok(InstallExecutionOutcome::DirectInstallCompleted) => JobOutcome::Success {
                    title: crate::tr!("系统安装已完成"),
                    detail: crate::tr!("正式版将在此时重启电脑。演示版不会进行任何更改。"),
                    report: None,
                    restart: false,
                },
                Ok(InstallExecutionOutcome::ReadyToRebootIntoPe) => JobOutcome::Success {
                    title: crate::tr!("准备完成"),
                    detail: crate::tr!("正式版将在此时重启电脑。演示版不会进行任何更改。"),
                    report: None,
                    restart: false,
                },
                Err(InstallExecutionError::Cancelled) => JobOutcome::Cancelled {
                    detail: crate::tr!("演示版不会进行任何更改。"),
                },
                Err(error) => JobOutcome::Failed {
                    title: crate::tr!("安装失败"),
                    detail: error.user_message(),
                },
            };
            done(&tx, outcome);
        },
    )
}

pub(crate) fn tool_targets(tool: ToolId) -> Vec<(String, String)> {
    match tool {
        ToolId::PartitionCopy => pairs(&[
            ("D:", "D: Data（已用 402.7 GB / 共 931.5 GB）"),
            ("E:", "E: Backup（已用 12.0 GB / 共 465.8 GB）"),
        ]),
        ToolId::RemoveNvidia | ToolId::ResetPassword => {
            let mut v = vec![(String::new(), crate::tr!("当前系统（在线）"))];
            v.extend(pairs(&[("D:", "D: [Windows 10 专业版] [x64]")]));
            v
        }
        ToolId::RemoveAppx => {
            let mut v = vec![("当前系统".to_string(), crate::tr!("当前系统"))];
            v.extend(pairs(&[("D:", "D: [Windows 10 专业版] [x64]")]));
            v
        }
        ToolId::RepairBoot => pairs(&[
            ("C:", "C: [Windows 11 专业版] [x64]"),
            ("D:", "D: [Windows 10 专业版] [x64]"),
        ]),
        _ => pairs(&[("D:", "D: [Windows 10 专业版] [x64]")]),
    }
}

pub(crate) fn accounts() -> Vec<(String, String)> {
    vec![
        (
            "Administrator".to_string(),
            crate::tr!("{}（已禁用）", "Administrator"),
        ),
        ("Alice".to_string(), "Alice".to_string()),
    ]
}

pub(crate) fn format_volumes() -> Vec<FormatVolume> {
    let v = |d: &str, l: &str, f: &str, t: &str, r: &str| FormatVolume {
        drive: d.into(),
        label: l.into(),
        file_system: f.into(),
        total: t.into(),
        free: r.into(),
    };
    vec![
        v("D:", "Data", "NTFS", "931.5 GB", "528.8 GB"),
        v("E:", "USB", "exFAT", "57.6 GB", "41.2 GB"),
    ]
}

pub(crate) fn bitlocker_volumes() -> Vec<LockVolume> {
    vec![
        LockVolume {
            drive: "C:".into(),
            label: "Windows".into(),
            total: "237.9 GB".into(),
            status: crate::tr!("已加密"),
            protection: "TPM".into(),
        },
        LockVolume {
            drive: "D:".into(),
            label: "Data".into(),
            total: "931.5 GB".into(),
            status: crate::tr!("未加密"),
            protection: String::new(),
        },
    ]
}

/// 演示版的软件列表
pub(crate) fn installed_apps() -> Vec<next_ui::AppRow> {
    const MB: u64 = 1 << 20;
    let app = |name: &str, version: &str, publisher: &str, mb: u64, day: u8| next_ui::AppRow {
        id: name.into(),
        name: name.into(),
        version: version.into(),
        publisher: publisher.into(),
        bytes: (mb > 0).then_some(mb * MB),
        day: 20_261_200 + u32::from(day),
        date: next_ui::i18n::format_date(2026, 12, day),
        // 多数地区的 Windows 不让卸载 Edge
        can_uninstall: name != "Microsoft Edge",
        can_modify: mb % 2 == 1,
        has_folder: true,
        has_link: true,
    };
    vec![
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
        app("微信", "4.1.2.17", "腾讯科技(深圳)有限公司", 1_431, 21),
    ]
}

/// 目录里的软件在上面那张单子里有没有
pub(crate) fn installed(
    software: &crate::download::config::OnlineSoftware,
) -> Option<next_ui::Installed> {
    use crate::core::{native_software_detection::Aliases, software_presence};
    let aliases = Aliases::of(software);
    let mut apps = installed_apps().into_iter();
    let app = apps.find(|app| aliases.fit(&app.name, &app.version))?;
    Some(next_ui::Installed {
        outdated: software_presence::is_older(software, &app.name, &app.version),
        app,
    })
}

pub(crate) fn app_job(name: &str) -> Box<dyn Job> {
    simulate(
        vec![(crate::tr!("请在打开的窗口中完成操作"), 20)],
        demo_done(crate::tr!("已卸载 {}", name)),
        true,
    )
}

pub(crate) fn app_traces(name: &str) -> Vec<next_ui::AppTrace> {
    let trace = |kind: String, path: String, mb: u64, personal| next_ui::AppTrace {
        kind,
        path,
        bytes: mb << 20,
        personal,
    };
    vec![
        trace(
            crate::tr!("文件夹"),
            format!(r"C:\Program Files\{name}"),
            38,
            false,
        ),
        trace(
            crate::tr!("文件夹"),
            format!(r"C:\Users\demo\AppData\Roaming\{name}"),
            4,
            true,
        ),
        trace(
            crate::tr!("注册表项"),
            format!(r"HKCU\SOFTWARE\{name}"),
            0,
            true,
        ),
    ]
}

pub(crate) fn appx_packages() -> Vec<(String, String)> {
    pairs(&[
        ("Microsoft.BingWeather_8wekyb3d8bbwe", "MSN 天气"),
        ("Microsoft.ZuneMusic_8wekyb3d8bbwe", "媒体播放器"),
        ("Microsoft.GetHelp_8wekyb3d8bbwe", "获取帮助"),
        ("Microsoft.People_8wekyb3d8bbwe", "人脉"),
    ])
}

/// 演示版的工具运行：只读工具给出示例结果，其余模拟执行
pub(crate) fn run_tool(request: &ToolRequest) -> Box<dyn Job> {
    let report = |title: String, report: Report| JobOutcome::Success {
        title,
        detail: String::new(),
        report: Some(report),
        restart: false,
    };
    let (steps, outcome): (Vec<(String, u32)>, JobOutcome) = match request {
        ToolRequest::NetworkInfo => (
            vec![(crate::tr!("正在处理"), 5)],
            report(
                crate::tr!("共 {} 个网络适配器", 1),
                Report::Table {
                    columns: vec![
                        crate::tr!("名称"),
                        crate::tr!("IP 地址"),
                        crate::tr!("MAC 地址"),
                        crate::tr!("状态"),
                    ],
                    rows: vec![vec![
                        "以太网 (Intel(R) Ethernet Connection I219-V)".into(),
                        "192.168.1.23".into(),
                        "00-1A-2B-3C-4D-5E".into(),
                        crate::tr!("已连接"),
                    ]],
                },
            ),
        ),
        ToolRequest::FileHash { path, .. }
        | ToolRequest::GhoPassword { path }
        | ToolRequest::VerifyImage { path } => (
            vec![(crate::tr!("正在处理"), 20)],
            report(
                crate::tr!("校验完成"),
                Report::Pairs(vec![
                    (crate::tr!("文件"), path.display().to_string()),
                    (
                        "SHA-256".into(),
                        "9f8e7d6c5b4a39281706f5e4d3c2b1a09f8e7d6c5b4a39281706f5e4d3c2b1a0".into(),
                    ),
                ]),
            ),
        ),
        ToolRequest::HardwareInspector => (
            vec![(crate::tr!("正在读取硬件信息"), 5)],
            demo_done(crate::tr!("硬件信息读取完成。")),
        ),
        ToolRequest::BitLocker {
            action: BitLockerAction::ReadRecoveryKey,
            volume,
        } => (
            vec![(crate::tr!("正在处理"), 5)],
            report(
                crate::tr!("已读取恢复密钥"),
                Report::Pairs(vec![
                    (crate::tr!("分区卷"), volume.clone()),
                    (
                        crate::tr!("恢复密钥"),
                        "123456-234567-345678-456789-567890-678901-789012-890123".into(),
                    ),
                ]),
            ),
        ),
        ToolRequest::RunGhost | ToolRequest::DiskSpace => (
            vec![(crate::tr!("正在处理"), 3)],
            demo_done(crate::tr!("已启动")),
        ),
        _ => (
            vec![(crate::tr!("正在处理"), 30)],
            demo_done(crate::tr!("操作已完成")),
        ),
    };
    simulate(steps, outcome, false)
}

/// 演示版的主页概况：C 盘快满、系统较旧，能看到提示和操作
pub(crate) fn pc_facts() -> next_ui::insight::PcFacts {
    const GB: u64 = 1 << 30;
    next_ui::insight::PcFacts {
        os_name: "Windows 10 专业版".into(),
        os_version: "22H2".into(),
        build: 19045,
        installed_at: 1_640_000_000,
        computer: "微星 MS-7E16".into(),
        cpu: "AMD Ryzen 7 9800X3D".into(),
        cores: 8,
        threads: 16,
        memory_total: 32 * GB,
        memory_free: 18 * GB,
        memory_sticks: 2,
        memory_slots: 4,
        gpu: "AMD Radeon RX 7900 XTX".into(),
        disk_model: "CT2000T705SSD5".into(),
        disk_bytes: 1863 * GB,
        disk_ssd: Some(true),
        disk_nvme: true,
        drive: "C:".into(),
        drive_total: 240 * GB,
        drive_free: 5 * GB,
        uptime: 9 * 86_400 + 3600,
        uefi: Some(true),
        secure_boot: Some(true),
        firmware_year: Some(2024),
        startup_items: 14,
        backup_at: Some(0),
        refresh_rate: Some((60, 165)),
        utc_offset: Some(480),
        ..Default::default()
    }
}

pub(crate) fn clean_scan() -> next_ui::CleanScan {
    use crate::core::disk_cleanup::{CATEGORIES, GROUPS};
    const MB: u64 = 1 << 20;
    // 与 CATEGORIES 同序的示例大小（None = 做完才知道）
    let sizes: [Option<u64>; 18] = [
        Some(2_860),
        Some(740),
        Some(6_350),
        Some(3_120),
        Some(210),
        Some(1_480),
        Some(96),
        Some(330),
        Some(640),
        Some(4_700),
        Some(18_900),
        Some(1_024),
        Some(920),
        Some(1_760),
        Some(5_400),
        Some(12_800),
        None,
        None,
    ];
    next_ui::CleanScan {
        drive: "C:".into(),
        total: 240 << 30,
        free: 5 << 30,
        groups: GROUPS.iter().map(|name| crate::tr!(*name)).collect(),
        items: CATEGORIES
            .iter()
            .zip(sizes)
            .map(|(category, size)| next_ui::CleanItem {
                key: category.key.into(),
                group: category.group,
                icon: category.icon,
                title: crate::tr!(category.label),
                detail: crate::tr!(category.detail),
                warning: if category.warning.is_empty() {
                    String::new()
                } else {
                    crate::tr!(category.warning)
                },
                bytes: size.map(|mb| mb * MB),
                recommended: category.recommended,
            })
            .collect(),
    }
}

pub(crate) fn clean_job(keys: &[String]) -> Box<dyn Job> {
    let steps = crate::core::disk_cleanup::CATEGORIES
        .iter()
        .filter(|category| keys.iter().any(|key| key == category.key))
        .map(|category| {
            (
                crate::tr!("正在清理：{}", crate::tr!(category.label)),
                4_u32,
            )
        })
        .collect();
    simulate(steps, demo_done(crate::tr!("清理完成")), true)
}

pub(crate) fn large_files() -> Vec<next_ui::LargeFile> {
    [
        (r"C:\Users\demo\Downloads\Win11_25H2.iso", 6_900_u64),
        (r"C:\Users\demo\Videos\录屏 2026-08-14.mp4", 4_200),
        (r"C:\VMs\Ubuntu\disk.vmdk", 3_600),
        (r"C:\Users\demo\Desktop\照片备份.zip", 1_300),
    ]
    .into_iter()
    .map(|(path, mb)| next_ui::LargeFile {
        path: path.into(),
        bytes: mb << 20,
        date: next_ui::i18n::format_date(2026, 8, 14),
    })
    .collect()
}

pub(crate) fn software_job(name: &str) -> Box<dyn Job> {
    simulate(
        vec![
            (crate::tr!("正在下载 {}", name), 20),
            (crate::tr!("正在安装 {}", name), 15),
        ],
        demo_done(crate::tr!("{} 已安装", name)),
        true,
    )
}

/// 演示版的公告：就是文档里的示例，走真正的解析（起止时间按示例的日期算，不受本机时间影响）
pub(crate) fn announcements(read: &[String]) -> Vec<next_ui::Announcement> {
    use crate::core::announcements::{select, Audience};
    let language = crate::utils::i18n::current_language();
    let audience = Audience {
        now: 1_798_243_200,
        language: &language,
        version: env!("BUILD_VERSION"),
        read,
    };
    select(
        include_bytes!("../../docs/examples/announcements.json"),
        &audience,
    )
    .unwrap_or_default()
}

/// 演示版的磁盘：系统盘是固态硬盘，另有一个机械硬盘
pub(crate) fn drives() -> Vec<lr_core::drive_choice::DriveFacts> {
    use lr_core::drive_choice::{DriveFacts, StorageAttachment, StorageMedia, GIB};
    let drive = |letter: char, media, total: u64, free: u64| DriveFacts {
        letter,
        file_system: "NTFS".into(),
        total: total * GIB,
        free: free * GIB,
        media,
        attachment: StorageAttachment::Internal,
        system: letter == 'C',
    };
    vec![
        drive('C', StorageMedia::SolidState, 200, 88),
        drive('D', StorageMedia::SolidState, 400, 220),
        drive('E', StorageMedia::Rotational, 1863, 1204),
    ]
}

pub(crate) fn search_status() -> next_ui::SearchStatus {
    next_ui::SearchStatus {
        reading: String::new(),
        files: 1_284_306,
        version: 1,
    }
}

/// 演示版的文件：真的按输入的文字筛选
pub(crate) fn search(text: &str, kind: next_ui::FileKind) -> next_ui::SearchResult {
    const FILES: [(&str, &str, &str, &str); 9] = [
        (
            "年终总结.docx",
            r"C:\Users\小明\Documents",
            "48.2 KB",
            "2026-12-20 09:12",
        ),
        (
            "报告 2026.xlsx",
            r"C:\Users\小明\Documents\工作",
            "312.0 KB",
            "2026-12-18 17:40",
        ),
        (
            "Win11_25H2_x64.iso",
            r"D:\系统",
            "5.6 GB",
            "2026-10-03 20:15",
        ),
        (
            "Windows10_LTSC.iso",
            r"D:\系统",
            "4.6 GB",
            "2025-11-02 11:08",
        ),
        (
            "家庭合影.jpg",
            r"D:\照片\2026",
            "6.1 MB",
            "2026-02-17 20:31",
        ),
        ("会议录音.mp3", r"D:\录音", "38.4 MB", "2026-11-25 14:02"),
        ("旅行.mp4", r"E:\视频", "1.8 GB", "2026-05-02 08:55"),
        ("驱动备份.zip", r"E:\备份", "812.0 MB", "2026-09-09 22:19"),
        (
            "BitLocker 恢复密钥.TXT",
            r"E:\",
            "1.4 KB",
            "2025-06-30 10:00",
        ),
    ];
    let words: Vec<String> = text
        .to_lowercase()
        .split_whitespace()
        .map(|word| word.trim_start_matches('*').to_owned())
        .collect();
    let extensions = kind.extensions();
    let rows: Vec<next_ui::FileRow> = FILES
        .iter()
        .filter(|(name, ..)| {
            let name = name.to_lowercase();
            kind != next_ui::FileKind::Folder
                && words.iter().all(|word| name.contains(word.as_str()))
                && (extensions.is_empty()
                    || extensions.iter().any(|e| name.ends_with(&format!(".{e}"))))
        })
        .map(|(name, folder, size, modified)| next_ui::FileRow {
            path: std::path::Path::new(folder).join(name),
            name: (*name).to_owned(),
            folder: (*folder).to_owned(),
            size: (*size).to_owned(),
            modified: (*modified).to_owned(),
            is_folder: false,
        })
        .collect();
    next_ui::SearchResult {
        total: rows.len(),
        rows,
    }
}

pub(crate) fn found_images() -> next_ui::FoundImages {
    let image = |path: &str| next_ui::FoundImage { path: path.into() };
    next_ui::FoundImages {
        searching: false,
        images: vec![
            image(r"D:\系统\Win11_25H2_x64.iso"),
            image(r"D:\系统\Windows10_LTSC.iso"),
            image(r"E:\备份\我的系统.wim"),
        ],
    }
}

/// 演示版：装作在 U 盘上找到了密钥
pub(crate) fn key_job(volume: &str) -> Box<dyn next_ui::Job> {
    let volume = volume.to_owned();
    crate::next_backend::spawn_job(true, move |tx, _| {
        for letter in ['C', 'E'] {
            let _ = tx.send(next_ui::JobEvent::Progress {
                percent: None,
                text: crate::tr!("正在 {} 盘中查找恢复密钥文件", letter),
            });
            std::thread::sleep(std::time::Duration::from_millis(900));
        }
        let file = r"E:\BitLocker 恢复密钥.TXT";
        crate::next_backend::done(
            &tx,
            next_ui::JobOutcome::Success {
                title: crate::tr!("{} 已解锁", volume),
                detail: crate::tr!("使用的恢复密钥来自文件：{}", file),
                report: None,
                restart: false,
            },
        );
    })
}

pub(crate) fn usb_disks() -> Vec<next_ui::UsbDisk> {
    vec![next_ui::UsbDisk {
        number: 2,
        name: "Kingston DataTraveler 3.0".into(),
        bytes: 62_000_000_000,
        letters: "E:".into(),
    }]
}

pub(crate) fn precheck() -> next_ui::Precheck {
    // LETRECOVERY_SIMULATE_SPOOFED_STORAGE=1 时看看“空间不足可能是误报”
    let spoofed = std::env::var_os(lr_core::windows_storage::SIMULATE_SPOOFED_STORAGE_ENV)
        .is_some_and(|value| value == "1");
    next_ui::Precheck {
        space: spoofed.then(|| next_ui::SpaceDoubt {
            drive: "C:".into(),
            shown_total: 237 << 30,
            shown_free: 86 << 30,
            reported: 3 << 30,
            whole_disk: false,
            enough: true,
        }),
        notes: vec![next_ui::CheckNote {
            title: "12.4 GB 的个人文件将被清除".into(),
            detail: "这些文件位于桌面、文档、下载等文件夹中。如需保留，请在高级选项中开启“保留个人文件重装”，或先将文件复制到其他磁盘。".into(),
        }],
    }
}
