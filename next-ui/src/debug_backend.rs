// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面调试用的模拟后端：数据是示例，任务只走进度，不读也不改这台电脑。
//!
//! 打开“界面调试”窗口后换上它（`app_debug.rs`），关掉窗口换回真的。语言、主题、剪贴板、打开网页仍交给真的后端。
//! 示例文字只给开发者看，不进语言文件。
use crate::model::*;
use crate::{i18n, insight, t};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// 读取数据的方法返回什么
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataState {
    #[default]
    Normal,
    Empty,
    Failed,
    /// 一直读不完，直到换成别的
    Loading,
}

/// 弹出哪种公告
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Tip,
    Popup,
}

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub data: DataState,
    /// 任务以失败结束
    pub fail: bool,
    pub ui_mode: usize,
    pub notice: Option<NoticeKind>,
    /// 程序文件被修改过
    pub problems: bool,
    /// 重装前检查：空间不足多半是误报、有要留意的事
    pub doubt: bool,
    pub notes: bool,
    pub old_pc: bool,
    pub welcome: bool,
    /// 拦下来没有真的做的事
    pub stopped: String,
}

pub struct Simulated {
    real: Arc<dyn Backend>,
    settings: Mutex<Settings>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

/// 一直读取时最多等多久，免得线程永远留着
const LONGEST: Duration = Duration::from_secs(600);

impl Simulated {
    pub fn new(real: Arc<dyn Backend>) -> Simulated {
        let settings = Settings {
            ui_mode: 2,
            ..Settings::default()
        };
        Simulated {
            real,
            settings: Mutex::new(settings),
        }
    }

    pub fn real(&self) -> Arc<dyn Backend> {
        self.real.clone()
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn change(&self, edit: impl FnOnce(&mut Settings)) {
        edit(&mut lock(&self.settings));
    }

    fn samples(&self) -> Samples {
        Samples(self.settings().old_pc)
    }

    /// 按选择的状态返回数据；只在后台线程里调用
    fn data<T>(&self, normal: Result<T, String>, empty: T) -> Result<T, String> {
        let started = Instant::now();
        loop {
            match self.settings().data {
                DataState::Normal => {
                    std::thread::sleep(Duration::from_millis(300));
                    return normal;
                }
                DataState::Empty => return Ok(empty),
                DataState::Failed => {
                    return Err("这是模拟的错误说明，用来查看出错时的界面。".into())
                }
                DataState::Loading if started.elapsed() > LONGEST => return normal,
                DataState::Loading => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }

    /// 走完几个阶段的假任务
    fn job(&self, texts: &[&str], seconds: f64, done: JobOutcome) -> Result<Box<dyn Job>, String> {
        const STEPS: usize = 50;
        let mut events: VecDeque<(f64, JobEvent)> = (0..STEPS)
            .map(|step| {
                let text = texts.get(step * texts.len() / STEPS).copied();
                let event = JobEvent::Progress {
                    percent: Some((step * 100 / STEPS) as u8),
                    text: text.unwrap_or_default().to_owned(),
                };
                (seconds * step as f64 / STEPS as f64, event)
            })
            .collect();
        let end = if self.settings().fail {
            JobOutcome::Failed {
                title: "没有完成".into(),
                detail: String::from("这是模拟的失败原因，用来查看失败时的界面。"),
            }
        } else {
            done
        };
        events.push_back((seconds, JobEvent::Done(end)));
        Ok(Box::new(Script {
            started: Instant::now(),
            events: Mutex::new(events),
            cancelled: AtomicBool::new(false),
        }))
    }

    fn simple(&self, text: &str, title: &str) -> Result<Box<dyn Job>, String> {
        self.job(&[text], 4.0, success(title, None, false))
    }

    fn stop(&self, what: &str) {
        self.change(|settings| settings.stopped = what.to_owned());
    }
}

fn success(title: &str, report: Option<Report>, restart: bool) -> JobOutcome {
    JobOutcome::Success {
        title: title.to_owned(),
        detail: String::from("这是模拟的结果，没有改动这台电脑。"),
        report,
        restart,
    }
}

/// 到时间就放出下一件事
struct Script {
    started: Instant,
    events: Mutex<VecDeque<(f64, JobEvent)>>,
    cancelled: AtomicBool,
}

impl Job for Script {
    fn try_event(&self) -> Option<JobEvent> {
        let mut events = lock(&self.events);
        if self.cancelled.swap(false, Ordering::Relaxed) {
            events.clear();
            let detail = String::from("模拟的任务已取消。");
            return Some(JobEvent::Done(JobOutcome::Cancelled { detail }));
        }
        if events.front()?.0 > self.started.elapsed().as_secs_f64() {
            return None;
        }
        events.pop_front().map(|(_, event)| event)
    }
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    fn cancellable(&self) -> bool {
        true
    }
}

/// 假的镜像下载
struct Fetch {
    state: Mutex<FetchState>,
    fail: bool,
}

struct FetchState {
    done: f64,
    last: Instant,
    paused: bool,
    stopped: bool,
    ended: bool,
}

const IMAGE: f64 = 5_640_000_000.0;
const SPEED: f64 = 420_000_000.0;

impl DownloadTask for Fetch {
    fn try_event(&self) -> Option<DownloadEvent> {
        let mut state = lock(&self.state);
        if state.ended {
            return None;
        }
        if state.stopped {
            state.ended = true;
            return Some(DownloadEvent::Cancelled);
        }
        let passed = state.last.elapsed().as_secs_f64();
        if passed < 0.2 {
            return None;
        }
        state.last = Instant::now();
        if !state.paused {
            state.done += passed * SPEED;
        }
        if self.fail && state.done > IMAGE * 0.6 {
            state.ended = true;
            return Some(DownloadEvent::Failed("模拟的下载失败".into()));
        }
        if state.done >= IMAGE {
            state.ended = true;
            return Some(DownloadEvent::Completed(SAMPLE_IMAGE.into()));
        }
        Some(DownloadEvent::Progress {
            done: state.done as u64,
            total: IMAGE as u64,
            speed: if state.paused { 0 } else { SPEED as u64 },
            paused: state.paused,
        })
    }
    fn pause(&self) {
        lock(&self.state).paused = true;
    }
    fn resume(&self) {
        lock(&self.state).paused = false;
    }
    fn cancel(&self) {
        lock(&self.state).stopped = true;
    }
}

const SAMPLE_IMAGE: &str = r"D:\系统\Win11_25H2_x64.iso";
/// 一键分区：正在规划整个磁盘、选中了哪个分区、哪个磁盘
static PLANNING: AtomicBool = AtomicBool::new(false);
static PICKED: AtomicUsize = AtomicUsize::new(2);
static DISK: AtomicUsize = AtomicUsize::new(0);

impl Backend for Simulated {
    fn load_catalogue(&self) -> Result<Catalogue, CatalogueError> {
        let normal = self.samples().load_catalogue();
        let normal = normal.map_err(|_| String::new());
        self.data(normal, Catalogue::default())
            .map_err(CatalogueError::Other)
    }
    fn start_download(&self, _: ItemRef, _: &Path) -> Result<Box<dyn DownloadTask>, String> {
        Ok(Box::new(Fetch {
            state: Mutex::new(FetchState {
                done: 0.0,
                last: Instant::now(),
                paused: false,
                stopped: false,
                ended: false,
            }),
            fail: self.settings().fail,
        }))
    }
    fn download_directory(&self) -> PathBuf {
        r"D:\LetRecovery\downloads".into()
    }
    fn set_download_directory(&self, _: &Path) {}
    fn pick_folder(&self, _: &Path) -> Option<PathBuf> {
        Some(r"D:\备份\驱动".into())
    }
    fn reveal(&self, path: &Path) {
        self.stop(&format!("打开文件夹 {}", path.display()));
    }
    fn set_system_time(&self, _: i64) -> Result<(), String> {
        self.stop("同步系统时间");
        Ok(())
    }
    fn set_language(&self, code: &str) {
        self.real.set_language(code);
    }
    fn current_language(&self) -> String {
        self.real.current_language()
    }
    fn set_theme(&self, theme: ThemeChoice) {
        self.real.set_theme(theme);
    }
    fn open_url(&self, url: &str) {
        self.real.open_url(url);
    }
    fn copy_text(&self, text: &str) -> bool {
        self.real.copy_text(text)
    }
    fn busy(&self) -> bool {
        false
    }
    fn tools(&self) -> Vec<ToolId> {
        self.samples().tools()
    }
    fn tool_is_native(&self, tool: ToolId) -> bool {
        self.samples().tool_is_native(tool)
    }
    fn run_tool(&self, request: ToolRequest) -> Result<Box<dyn Job>, String> {
        let pair = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        let report = match &request {
            ToolRequest::FileHash { .. } => Some(Report::Pairs(vec![
                pair("文件", SAMPLE_IMAGE),
                pair("大小", "5.64 GB"),
                pair("SHA-256", &"9f86d081884c7d65".repeat(4)),
            ])),
            ToolRequest::GhoPassword { .. } => Some(Report::Pairs(vec![
                pair("文件", r"D:\备份\WIN7.GHO"),
                pair("密码", "letrecovery"),
            ])),
            // 结果很长，用来看对话框怎么滚动
            ToolRequest::VerifyImage { .. } => Some(Report::Pairs(
                (1..=30)
                    .map(|part| (format!("第 {part} 部分"), "校验通过".to_owned()))
                    .collect(),
            )),
            ToolRequest::NetworkInfo => Some(Report::Table {
                columns: ["名称", "IP 地址", "状态"].map(str::to_owned).to_vec(),
                rows: vec![
                    ["以太网", "192.168.1.23", "已连接"]
                        .map(str::to_owned)
                        .to_vec(),
                    ["WLAN", "", "未连接"].map(str::to_owned).to_vec(),
                ],
            }),
            _ => None,
        };
        let restart = matches!(
            request,
            ToolRequest::EnterMaintenance | ToolRequest::ResetPassword { .. }
        );
        let done = success("操作完成", report, restart);
        self.job(&["正在准备", "正在处理", "正在收尾"], 5.0, done)
    }
    fn tool_targets(&self, tool: ToolId) -> Result<Vec<(String, String)>, String> {
        self.data(self.samples().tool_targets(tool), Vec::new())
    }
    fn appx_packages(&self, target: &str) -> Result<Vec<(String, String)>, String> {
        self.data(self.samples().appx_packages(target), Vec::new())
    }
    fn bitlocker_volumes(&self) -> Result<Vec<LockVolume>, String> {
        self.data(self.samples().bitlocker_volumes(), Vec::new())
    }
    fn bitlocker_unlock(&self, _: &str, _: bool, _: String) -> Result<Box<dyn Job>, String> {
        self.simple("正在解锁", "已解锁")
    }
    fn bitlocker_find_key(&self, _: &str) -> Result<Box<dyn Job>, String> {
        self.simple("正在查找恢复密钥", "找到了恢复密钥")
    }
    fn read_clipboard(&self) -> Option<String> {
        self.real.read_clipboard()
    }
    fn format_volumes(&self) -> Result<Vec<FormatVolume>, String> {
        self.data(self.samples().format_volumes(), Vec::new())
    }
    fn tool_accounts(&self, target: &str) -> Result<Vec<(String, String)>, String> {
        self.data(self.samples().tool_accounts(target), Vec::new())
    }
    fn tool_confirmation(&self, request: &ToolRequest) -> Option<ToolConfirm> {
        (!matches!(
            request,
            ToolRequest::FileHash { .. }
                | ToolRequest::GhoPassword { .. }
                | ToolRequest::VerifyImage { .. }
                | ToolRequest::NetworkInfo
        ))
        .then(|| ToolConfirm {
            title: "确认继续？".into(),
            content:
                "这是模拟的确认内容：将处理所选分区。\n点继续以后只走一遍进度，不会改动这台电脑。"
                    .into(),
            primary: t!("继续"),
        })
    }
    fn pick_file(&self, _: &str, _: &[(String, Vec<String>)]) -> Option<PathBuf> {
        Some(SAMPLE_IMAGE.into())
    }
    fn backup_sources(&self) -> Result<Vec<VolumeRow>, String> {
        self.data(self.samples().backup_sources(), Vec::new())
    }
    fn backup_defaults(&self) -> BackupDefaults {
        self.samples().backup_defaults()
    }
    fn pick_save_file(&self, _: &Path, _: &str, _: &str) -> Option<PathBuf> {
        Some(r"D:\备份\Windows 11.wim".into())
    }
    fn start_backup(&self, _: BackupForm) -> Result<Box<dyn Job>, String> {
        let done = success("备份完成", None, false);
        self.job(&["正在读取文件", "正在压缩", "正在校验"], 8.0, done)
    }
    fn restart(&self) {
        self.stop("重启电脑");
    }
    fn hardware_report(&self) -> Result<Vec<InfoSection>, String> {
        self.data(self.samples().hardware_report(), Vec::new())
    }
    fn pc_facts(&self) -> Option<insight::PcFacts> {
        self.samples().pc_facts()
    }
    fn announcements(&self) -> Vec<Announcement> {
        let Some(kind) = self.settings().notice else {
            return Vec::new();
        };
        let (kind, body) = match kind {
            NoticeKind::Tip => (AnnouncementKind::Tip, "回复可能会慢一些。".to_owned()),
            NoticeKind::Popup => (AnnouncementKind::Popup, SAMPLE_NOTICE.to_owned()),
        };
        vec![Announcement {
            id: "debug".into(),
            kind,
            level: AnnouncementLevel::Info,
            title: "示例公告".into(),
            body,
            link: Some(("查看详情".into(), "https://letrecovery.net".into())),
        }]
    }
    fn file_problems(&self) -> Option<Vec<String>> {
        let files = ["LetRecovery.exe", r"bin\libwim-15.dll"];
        let files = files.map(str::to_owned).to_vec();
        Some(if self.settings().problems {
            files
        } else {
            Vec::new()
        })
    }
    fn clean_scan(&self) -> Result<CleanScan, String> {
        self.data(self.samples().clean_scan(), CleanScan::default())
    }
    fn clean_start(&self, _: &[String]) -> Result<Box<dyn Job>, String> {
        self.simple("正在清理", "已清理")
    }
    fn large_files(&self) -> Result<Vec<LargeFile>, String> {
        let file = |path: &str, gb: u64| LargeFile {
            path: path.into(),
            bytes: gb << 30,
            date: i18n::format_date(2026, 11, 20),
        };
        let files = vec![
            file(r"C:\Users\demo\Videos\录像 2026-11-20.mkv", 14),
            file(r"C:\Users\demo\Downloads\Win11_25H2_x64.iso", 5),
        ];
        self.data(Ok(files), Vec::new())
    }
    fn usb_disks(&self) -> Result<Vec<UsbDisk>, String> {
        let disk = UsbDisk {
            number: 2,
            name: "Kingston DataTraveler".into(),
            bytes: 62 << 30,
            letters: "F:".into(),
        };
        self.data(Ok(vec![disk]), Vec::new())
    }
    fn usb_start(&self, _: &UsbDisk) -> Result<Box<dyn Job>, String> {
        self.simple("正在写入", "启动 U 盘已做好")
    }
    fn search_status(&self) -> SearchStatus {
        SearchStatus {
            reading: if self.settings().data == DataState::Loading {
                "D".into()
            } else {
                String::new()
            },
            files: 1_284_563,
            version: 1,
        }
    }
    fn search(&self, text: &str, kind: FileKind, cancel: &AtomicBool) -> Option<SearchResult> {
        let found = self.samples().search(text, kind, cancel);
        let empty = self.settings().data == DataState::Empty;
        found.map(|found| {
            if empty {
                SearchResult::default()
            } else {
                found
            }
        })
    }
    fn found_images(&self) -> FoundImages {
        let state = self.settings().data;
        let image = |path: &str| FoundImage { path: path.into() };
        let images = vec![
            image(SAMPLE_IMAGE),
            image(
                r"D:\系统\Windows 10 LTSC 2021\zh-cn_windows_10_enterprise_ltsc_2021_x64_dvd_033b7312.iso",
            ),
            image(r"E:\备份\2026\12 月\我的系统.wim"),
        ];
        FoundImages {
            searching: state == DataState::Loading,
            images: if state == DataState::Empty {
                Vec::new()
            } else {
                images
            },
        }
    }
    fn software_install(&self, _: ItemRef) -> Result<Box<dyn Job>, String> {
        let done = JobOutcome::Success {
            title: String::new(),
            detail: String::from(r"安装在 D:\软件。"),
            report: None,
            restart: false,
        };
        let texts = ["正在下载 · 29.0 MB / 69.1 MB · 3.2 MB/s", "正在安装"];
        self.job(&texts, 8.0, done)
    }
    /// 三种都有：没装的、旧了的、最新的（其中 Edge 一类不让卸载的用 Firefox 代替）
    fn software_present(&self) -> Vec<(ItemRef, Installed)> {
        let here = |group, index, name: &str, version: &str, outdated, can_uninstall| {
            let app = AppRow {
                id: name.into(),
                name: name.into(),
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
            here(0, 1, "Mozilla Firefox (x64 zh-CN)", "146.0", false, false),
            here(1, 0, "微信", "4.1.2.17", true, true),
            here(2, 0, "7-Zip 26.02 (x64)", "26.02", false, true),
            here(3, 0, "Everything 1.4.0 (x64)", "1.4.0", true, true),
            here(4, 0, "Snappy Driver Installer", "1.25", false, true),
        ]
    }
    fn installed_apps(&self) -> Result<Vec<AppRow>, String> {
        let app = |name: &str, version: &str, publisher: &str, mb: u64, day: u8| AppRow {
            id: name.into(),
            name: name.into(),
            version: version.into(),
            publisher: publisher.into(),
            bytes: (mb > 0).then_some(mb << 20),
            day: u32::from(day),
            date: i18n::format_date(2026, 12, day),
            can_uninstall: true,
            can_modify: mb % 2 == 1,
            has_folder: true,
            has_link: true,
        };
        let apps = vec![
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
        ];
        self.data(Ok(apps), Vec::new())
    }
    fn app_open(&self, id: &str, _: AppPlace) -> Result<(), String> {
        self.stop(&format!("打开 {id} 的位置"));
        Ok(())
    }
    fn app_run(&self, _: &str, _: AppStep) -> Result<Box<dyn Job>, String> {
        self.simple("请在打开的窗口中完成操作", "已卸载")
    }
    fn app_traces(&self, id: &str) -> Vec<AppTrace> {
        let trace = |kind: &str, path: String, mb: u64, personal| AppTrace {
            kind: kind.into(),
            path,
            bytes: mb << 20,
            personal,
        };
        let found = vec![
            trace("文件夹", format!(r"C:\Program Files\{id}"), 38, false),
            trace(
                "快捷方式",
                format!(r"C:\Users\demo\Desktop\{id}.lnk"),
                0,
                false,
            ),
            trace("注册表项", format!(r"HKCU\SOFTWARE\{id}"), 0, true),
        ];
        self.data(Ok(found), Vec::new()).unwrap_or_default()
    }
    fn app_remove(&self, _: &str, _: &[usize]) -> Result<Box<dyn Job>, String> {
        self.simple("正在删除", "清理完成")
    }
    fn update_available(&self) -> bool {
        true
    }
    fn update_check_enabled(&self) -> bool {
        true
    }
    fn set_update_check_enabled(&self, _: bool) {}
    fn check_update(&self) -> Option<UpdateInfo> {
        None
    }
    fn start_update(&self, _: PeImages) -> Result<Box<dyn Job>, String> {
        let done = success("升级完成", None, false);
        self.job(&["正在下载", "正在校验", "正在替换文件"], 6.0, done)
    }
    fn expand_analyze(&self) -> Result<ExpandInfo, String> {
        self.data(self.samples().expand_analyze(), ExpandInfo::default())
    }
    fn expand_check(&self, _: f64) -> Result<ToolConfirm, String> {
        self.confirm("扩大 C 盘")
    }
    fn expand_start(&self) -> Result<Box<dyn Job>, String> {
        self.simple("正在移动分区", "准备完成")
    }
    fn quick_load(&self) {}
    fn quick_view(&self) -> QuickView {
        if self.settings().data == DataState::Empty {
            return QuickView::default();
        }
        self.samples().quick_view()
    }
    fn quick_action(&self, action: QuickAction) {
        match action {
            QuickAction::SelectDisk(disk) => DISK.store(disk, Ordering::Relaxed),
            QuickAction::Select(Some(block)) => PICKED.store(block, Ordering::Relaxed),
            QuickAction::Plan(on) => PLANNING.store(on, Ordering::Relaxed),
            _ => {}
        }
    }
    fn quick_check(&self) -> Result<ToolConfirm, String> {
        self.confirm("重新分区整个磁盘")
    }
    fn quick_start(&self) -> Result<Box<dyn Job>, String> {
        PLANNING.store(false, Ordering::Relaxed);
        self.simple("正在分区", "分区完成")
    }
    fn quick_manage(&self, action: QuickManage) -> Result<ToolConfirm, String> {
        self.samples().quick_manage(action)
    }
    fn quick_manage_start(&self) -> Result<Box<dyn Job>, String> {
        self.simple("正在处理分区", "分区已更改")
    }
    fn needs_welcome(&self) -> bool {
        self.settings().welcome
    }
    fn welcome_greeting(&self) -> String {
        self.real.welcome_greeting()
    }
    fn terms_text(&self) -> String {
        self.real.terms_text()
    }
    fn complete_welcome(&self, _: usize) {
        self.change(|settings| settings.welcome = false);
    }
    fn easy_mode(&self) -> bool {
        self.settings().ui_mode == 0
    }
    fn set_easy_mode(&self, enabled: bool) {
        self.set_ui_mode(if enabled { 0 } else { 1 });
    }
    fn ui_mode(&self) -> usize {
        self.settings().ui_mode
    }
    fn set_ui_mode(&self, mode: usize) {
        self.change(|settings| settings.ui_mode = mode);
    }
    fn easy_view(&self) -> EasyView {
        self.samples().easy_view()
    }
    fn easy_select(&self, _: Option<usize>, _: Option<usize>) {}
    fn easy_prepare(&self) -> Result<EasyPlan, String> {
        Ok(EasyPlan {
            keep_files_supported: true,
            system: "Windows 11 25H2".into(),
            target: "C:".into(),
            volume: 1,
        })
    }
    fn easy_start(&self, _: bool) -> Result<Box<dyn Job>, String> {
        self.install(false)
    }
    fn automation_visible(&self) -> bool {
        true
    }
    fn export_install_automation(&self, _: &InstallForm) -> Result<PathBuf, String> {
        Ok(r"D:\LetRecovery\automation".into())
    }
    fn export_backup_automation(&self, _: &BackupForm) -> Result<PathBuf, String> {
        Ok(r"D:\LetRecovery\automation".into())
    }
    fn advanced_items(&self, volume: usize) -> Result<Vec<AdvItem>, String> {
        self.samples().advanced_items(volume)
    }
    fn set_advanced_toggle(&self, _: &str, _: bool) -> Result<(), String> {
        Ok(())
    }
    fn set_advanced_text(&self, _: &str, _: &str) {}
    fn save_advanced(&self) {}
    fn preinstall_options(&self) -> Vec<(String, String, bool)> {
        self.samples().preinstall_options()
    }
    fn set_preinstall(&self, _: &[String]) {}
    fn set_custom_unattend(&self, _: Option<&Path>) -> Result<(), String> {
        Ok(())
    }
    fn custom_unattend(&self) -> Option<String> {
        None
    }
    fn inspect_image(&self, path: &Path) -> Result<InstallImage, String> {
        let image = InstallImage {
            path: path.display().to_string(),
            volumes: [
                "Windows 11 专业版",
                "Windows 11 家庭版",
                "Windows 11 企业版",
            ]
            .map(str::to_owned)
            .to_vec(),
            note: String::new(),
            unattended_default: true,
        };
        self.data(Ok(image), InstallImage::default())
    }
    fn inspect_remote_image(&self, _: ItemRef) -> Result<InstallImage, String> {
        self.inspect_image(Path::new(SAMPLE_IMAGE))
    }
    fn discover_image(&self) -> Option<PathBuf> {
        (self.settings().data != DataState::Empty).then(|| SAMPLE_IMAGE.into())
    }
    fn install_targets(&self) -> Result<Vec<InstallTargetRow>, String> {
        self.data(self.samples().install_targets(), Vec::new())
    }
    fn install_options(&self) -> InstallOptions {
        self.samples().install_options()
    }
    fn set_install_options(&self, _: &InstallOptions) {}
    fn dual_boot_size(&self, volume: usize, target: Option<usize>) -> DualBootSize {
        self.samples().dual_boot_size(volume, target)
    }
    fn precheck(&self, _: &InstallForm) -> Precheck {
        let settings = self.settings();
        let note = CheckNote {
            title: "12.4 GB 的个人文件将被清除".into(),
            detail: String::from(
                "这些文件位于桌面、文档、下载等文件夹中。如需保留，请先将文件复制到其他磁盘。",
            ),
        };
        Precheck {
            space: settings.doubt.then(|| SpaceDoubt {
                drive: "C:".into(),
                shown_total: 237 << 30,
                shown_free: 86 << 30,
                reported: 3 << 30,
                whole_disk: false,
                enough: true,
            }),
            notes: if settings.notes {
                vec![note]
            } else {
                Vec::new()
            },
        }
    }
    fn check_install(&self, form: &InstallForm) -> InstallCheck {
        let confirm = match form.mode {
            InstallMode::Reinstall => return InstallCheck::Ready(None),
            InstallMode::FullDisk => self.confirm("全盘重装"),
            InstallMode::DualBoot => self.confirm("创建双系统"),
        };
        InstallCheck::Ready(confirm.ok())
    }
    fn start_install(&self, form: InstallForm) -> Result<Box<dyn Job>, String> {
        self.install(form.options.auto_reboot)
    }
}

impl Simulated {
    fn confirm(&self, what: &str) -> Result<ToolConfirm, String> {
        Ok(ToolConfirm {
            title: format!("确认{what}？"),
            content: "这是模拟的确认内容：磁盘 0 · WD Blue SN580 · 931.5 GB。\n点继续以后只走一遍进度，不会改动这台电脑。"
                .into(),
            primary: t!("继续"),
        })
    }

    /// 安装：走完准备阶段，停在“重启后继续”
    fn install(&self, reboot: bool) -> Result<Box<dyn Job>, String> {
        let steps = ["准备", "复制文件", "准备重启", "重启后安装"];
        let steps = steps.map(str::to_owned).to_vec();
        let texts = ["正在检查镜像", "正在复制镜像", "正在写入启动项"];
        let mut events: VecDeque<(f64, JobEvent)> = VecDeque::new();
        for (step, text) in texts.into_iter().enumerate() {
            let start = step as f64 * 4.0;
            events.push_back((start, JobEvent::Steps(steps.clone(), step)));
            for part in 0..20_u8 {
                let event = JobEvent::Progress {
                    percent: Some(part * 5),
                    text: text.to_owned(),
                };
                events.push_back((start + f64::from(part) * 0.2, event));
            }
        }
        if self.settings().fail {
            let done = JobOutcome::Failed {
                title: "没有安装成功".into(),
                detail: String::from("这是模拟的失败原因，用来查看失败时的界面。"),
            };
            events.truncate(30);
            events.push_back((7.0, JobEvent::Done(done)));
        } else {
            events.push_back((12.0, JobEvent::Steps(steps, 3)));
            if reboot {
                events.push_back((12.0, JobEvent::Restarting));
            }
            let done = JobOutcome::Success {
                title: t!("准备完成"),
                detail: t!("重启后会自动继续安装，请先保存正在编辑的文件。"),
                report: None,
                restart: true,
            };
            events.push_back((12.1, JobEvent::Done(done)));
        }
        Ok(Box::new(Script {
            started: Instant::now(),
            events: Mutex::new(events),
            cancelled: AtomicBool::new(false),
        }))
    }
}

const SAMPLE_NOTICE: &str = "## 示例公告\n\n正文支持 **Markdown**：\n\n- 列表\n- [链接](https://letrecovery.net)\n\n> [!NOTE]\n> 这是一条说明。\n\n| 版本 | 日期 |\n| --- | --- |\n| 1.0.0 | 2027-01-01 |\n\n```\ncargo run\n```\n";

/// 示例数据；里面的值表示是不是旧电脑
struct Samples(bool);

impl Samples {
    fn load_catalogue(&self) -> Result<Catalogue, CatalogueError> {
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
            icon: false,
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
    fn tool_targets(&self, _tool: ToolId) -> Result<Vec<(String, String)>, String> {
        Ok(vec![
            ("C:".into(), "C: [Windows 11 专业版] [x64]".into()),
            ("D:".into(), "D: [Windows 10 专业版] [x64]".into()),
        ])
    }
    fn appx_packages(&self, _t: &str) -> Result<Vec<(String, String)>, String> {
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
    fn bitlocker_volumes(&self) -> Result<Vec<LockVolume>, String> {
        Ok(vec![LockVolume {
            drive: "C:".into(),
            label: String::from("Windows"),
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
    fn preinstall_options(&self) -> Vec<(String, String, bool)> {
        vec![
            ("7zip".into(), "压缩 · 7-Zip".into(), true),
            ("vscode".into(), "开发 · Visual Studio Code".into(), false),
        ]
    }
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
        let planning = PLANNING.load(Ordering::Relaxed);
        let blocks = if planning {
            vec![
                DiskBlock {
                    file_system: "FAT32".into(),
                    ..block(BlockRole::Boot, "EFI 系统分区", GB / 2, None)
                },
                DiskBlock {
                    file_system: "NTFS".into(),
                    letter: Some('E'),
                    label: String::from("Data"),
                    actions: vec![A::Delete],
                    ..block(BlockRole::New, "E: Data", 300 * GB, None)
                },
                DiskBlock {
                    actions: vec![A::Create],
                    ..block(BlockRole::Free, "未分配", 165 * GB, None)
                },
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
                    label: String::from("资料"),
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
            selected_disk: Some(DISK.load(Ordering::Relaxed)),
            gpt: true,
            selected: Some(if planning {
                1
            } else {
                PICKED.load(Ordering::Relaxed)
            }),
            blocks,
            planning,
            plan_blocked: if DISK.load(Ordering::Relaxed) == 0 {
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
        let old = self.0;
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
    fn hardware_report(&self) -> Result<Vec<InfoSection>, String> {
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
        Some(SearchResult {
            total: 1840,
            rows: vec![
                row("报告 2026.docx", "C:\\Users\\小明\\Documents", "48.2 KB"),
                row("季度报告.xlsx", "D:\\工作\\2026", "312.0 KB"),
                row("Win11_25H2_x64.iso", "D:\\系统", "5.6 GB"),
            ],
        })
    }
}
