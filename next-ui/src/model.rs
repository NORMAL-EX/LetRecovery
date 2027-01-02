// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面与正常端之间的接口：启动时一次性给出的静态信息（[`Config`]），以及界面需要正常端代办的操作（[`Backend`]）。
//!
//! 界面只负责展示和收集操作；联网读取目录、下载、改系统时间、保存配置都由 [`Backend`] 在正常端完成。
//! 这样界面可以在没有 Windows 的环境里用模拟后端出截图（见 `examples/preview.rs`）。
use std::path::{Path, PathBuf};

/// 公历日期
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// 本地日期与时刻（用于问候语）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalMoment {
    pub date: CivilDate,
    pub hour: u8,
}

/// 内部测试版信息
#[derive(Clone, Debug)]
pub struct Preview {
    /// 构建时间（Unix 秒）
    pub built_at: i64,
    /// 到期时间（Unix 秒）
    pub expires_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// 可用的功能页（定制版可以关闭其中一些）
#[derive(Clone, Copy, Debug)]
pub struct Features {
    pub download: bool,
    pub backup: bool,
    pub tools: bool,
    pub hardware: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Links {
    pub homepage: String,
    pub issues: String,
    pub license: String,
}

#[derive(Clone, Debug)]
pub struct Language {
    pub code: String,
    pub name: String,
}

/// 硬件信息页的一组（已翻译）
/// 新版本的说明（新界面的升级对话框）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdatePrompt {
    pub version: String,
    pub current: String,
    /// 更新日志（已按界面语言选好，每行一条）
    pub changelog: String,
    /// 被修改过的随包 PE 镜像（继续升级会换回官方镜像）
    pub customized_images: Vec<String>,
    /// 强制升级（只能继续或退出程序，进行中不能取消）
    pub forced: bool,
    /// 能不能保留这些镜像，只更新里面的 LetRecovery（实验性功能）
    pub keep: KeepImages,
}

/// 能不能保留用户改过的 PE 镜像
#[derive(Clone, Debug, Default, PartialEq)]
pub enum KeepImages {
    /// 没有改过的镜像
    #[default]
    NotNeeded,
    Possible(Vec<KeptImage>),
    /// 不能，附原因
    Impossible(String),
}

/// 可以保留的镜像，以及检查出来的启动方式（文字均已翻译）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptImage {
    pub path: String,
    /// 从哪里启动，如 `PECMD 脚本 X:\Windows\System32\pecmd.ini`
    pub startup: String,
    /// LetRecovery 在 PE 里的位置
    pub program: String,
}

/// 用户对改过的 PE 镜像的决定
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PeImages {
    /// 没有改过的镜像，不用决定
    #[default]
    Unchanged,
    /// 换回官方镜像
    Official,
    /// 保留，只更新里面的 LetRecovery（实验性功能，二次确认过）
    Keep,
}

#[derive(Clone, Debug)]
pub struct InfoSection {
    pub title: String,
    pub rows: Vec<(String, String)>,
}

/// 启动时由正常端准备好的静态信息
#[derive(Clone, Debug)]
pub struct Config {
    /// 产品名（定制版可改）。界面上显示为“产品名 (Next)”。
    pub product_name: String,
    /// 用户可见的版本号，如 v1.0.0.1
    pub version: String,
    /// 程序的构建时间（Unix 秒，0 = 不知道）：本机时间比它还早，时间一定不对
    pub built_at: i64,
    pub description: String,
    pub copyright: String,
    /// 内部测试版：显示标注并在到期后停止使用；正式版为 None
    pub preview: Option<Preview>,
    /// 系统位置（ISO 3166-1 两位大写字母，如 CN、DE）；决定显示哪个国家或地区的节日
    pub region: String,
    /// 允许愚人节彩蛋（PE、自动化测试和未开启彩蛋的定制版为 false）
    pub april_fools: bool,
    /// 测试用：把“今天”当作这一天（问候语、愚人节）
    pub today_override: Option<LocalMoment>,
    /// 测试用：不联网测时间，直接当作本机时间偏差这么多毫秒（正数 = 本机慢）
    pub clock_offset_override: Option<i64>,
    pub features: Features,
    pub theme: ThemeChoice,
    pub links: Links,
    pub languages: Vec<Language>,
    pub hardware: Vec<InfoSection>,
    /// 启动后直接打开的工具（预览与从其他界面跳转用）
    pub open_tool: Option<ToolId>,
    /// “关于”页里有没有“界面调试”；只在内部测试版里有
    pub debug_panel: bool,
}

/// 在线资源目录中的一项（已翻译）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogueRow {
    pub name: String,
    /// 系统镜像：类型（Windows 11 等）；软件：版本号
    pub detail: String,
    /// 软件的一句话介绍；系统镜像为空
    pub description: String,
    /// 文件大小（服务器给出的文字，如“86 MB”）；不知道时为空
    pub size: String,
    /// 更新日期；不知道时为空
    pub date: String,
    /// 可以下载后直接安装
    pub installable: bool,
    /// 装的时候会弹出它自己的窗口，由软件替用户点完（厂商不支持静默安装）
    pub attended: bool,
    /// 目录给了图标地址：用 [`Backend::item_icon`] 取
    pub icon: bool,
}

#[derive(Clone, Debug)]
pub struct SoftwareGroup {
    /// 分类在目录里的标识（“browser”等），没有图标的软件按它选一个通用图标
    pub kind: String,
    pub name: String,
    pub rows: Vec<CatalogueRow>,
}

#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    pub systems: Vec<CatalogueRow>,
    pub software: Vec<SoftwareGroup>,
}

/// 读取在线资源目录失败的原因
#[derive(Clone, Debug)]
pub enum CatalogueError {
    /// HTTPS 证书不在有效期内：几乎总是本机时间不对
    Clock(String),
    /// 其他原因（网络、服务器）；页面上折叠在“详细信息”里，可以复制
    Other(String),
}

/// 要下载的目录项
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemRef {
    System(usize),
    Software { group: usize, index: usize },
}

/// 下载任务的事件
#[derive(Clone, Debug)]
pub enum DownloadEvent {
    Started,
    Progress {
        done: u64,
        total: u64,
        speed: u64,
        paused: bool,
    },
    Verifying,
    Completed(PathBuf),
    Cancelled,
    /// 原因，能直接显示给用户
    Failed(String),
}

/// 正在进行的下载
pub trait DownloadTask: Send + Sync {
    /// 取一条新事件（没有就返回 None，不阻塞）
    fn try_event(&self) -> Option<DownloadEvent>;
    fn pause(&self);
    fn resume(&self);
    fn cancel(&self);
}

/// 界面请正常端代办的操作
pub trait Backend: Send + Sync + 'static {
    /// 读取在线资源目录（在后台线程调用，可以阻塞）
    fn load_catalogue(&self) -> Result<Catalogue, CatalogueError>;
    /// 目录里一项的图标文件（PNG、SVG 或 ICO）；没有或下载不到时为 None。在后台线程调用
    fn item_icon(&self, _item: ItemRef) -> Option<Vec<u8>> {
        None
    }
    /// 开始下载（在界面线程调用，应很快返回）
    fn start_download(
        &self,
        item: ItemRef,
        directory: &Path,
    ) -> Result<Box<dyn DownloadTask>, String>;
    /// 当前的下载保存位置
    fn download_directory(&self) -> PathBuf;
    /// 记住新的下载保存位置
    fn set_download_directory(&self, directory: &Path);
    /// 下载位置和选它的原因
    fn download_place(&self) -> SmartPlace {
        SmartPlace {
            directory: Some(self.download_directory()),
            ..SmartPlace::default()
        }
    }
    /// 恢复自动选择下载位置
    fn reset_download_directory(&self) {}
    /// 选择文件夹（在后台线程调用，阻塞到用户关闭对话框）
    fn pick_folder(&self, initial: &Path) -> Option<PathBuf>;
    /// 在资源管理器中打开文件夹并选中文件
    fn reveal(&self, path: &Path);
    /// 把系统时间设为给定的 UTC 时刻（Unix 毫秒）
    fn set_system_time(&self, unix_ms: i64) -> Result<(), String>;
    /// 切换界面语言并保存（随后界面重新取所有文字）
    fn set_language(&self, code: &str);
    fn current_language(&self) -> String;
    /// 保存主题选择
    fn set_theme(&self, theme: ThemeChoice);
    fn open_url(&self, url: &str);
    fn copy_text(&self, text: &str) -> bool;

    /// 有会改动磁盘或系统的任务正在进行（同一时间只允许一个；进行中不能关闭窗口或切换界面）
    fn busy(&self) -> bool;
    /// 正在安装软件：不锁界面，但这时不能重装系统、备份或改分区
    fn installing_software(&self) -> bool {
        false
    }
    /// 等着：用户又打开一次软件时返回 true（要把窗口提到最前面）。不支持时返回 false。在后台线程里调用
    fn wait_for_show(&self) -> bool {
        false
    }

    // —— 工具箱
    /// 当前环境能用的工具（按显示顺序）
    fn tools(&self) -> Vec<ToolId>;
    /// 新界面已实现的工具；其余在经典界面中打开
    fn tool_is_native(&self, tool: ToolId) -> bool;
    /// 运行工具（在界面线程调用，应很快返回；耗时部分放进返回的任务）
    fn run_tool(&self, request: ToolRequest) -> Result<Box<dyn Job>, String>;
    /// 工具的目标列表（值, 显示名）：修复引导为可修复的 Windows 分区，驱动备份与恢复为其他 Windows 分区
    fn tool_targets(&self, tool: ToolId) -> Result<Vec<(String, String)>, String>;
    /// 所选系统里可移除的 APPX 应用（包名, 显示名）；在后台线程调用
    fn appx_packages(&self, target: &str) -> Result<Vec<(String, String)>, String>;
    /// BitLocker 管理列出的分区；在后台线程调用
    fn bitlocker_volumes(&self) -> Result<Vec<LockVolume>, String>;
    /// 用密码或 48 位恢复密钥解锁分区（密码不写进日志）
    fn bitlocker_unlock(
        &self,
        volume: &str,
        recovery_key: bool,
        secret: String,
    ) -> Result<Box<dyn Job>, String>;
    /// 读剪贴板文字（密码框里按 Ctrl+V）
    fn read_clipboard(&self) -> Option<String>;
    /// 可格式化的分区（批量格式化）；在后台线程调用
    fn format_volumes(&self) -> Result<Vec<FormatVolume>, String>;
    /// 所选系统里的本地账户（值, 显示名），用于重置系统密码；target 为空表示当前系统。在后台线程调用
    fn tool_accounts(&self, target: &str) -> Result<Vec<(String, String)>, String>;
    /// 执行前的确认文字；None 表示请求无效（例如目标已不可用）
    fn tool_confirmation(&self, request: &ToolRequest) -> Option<ToolConfirm>;
    /// 选择要打开的文件；filters 为 (说明, 扩展名列表)
    fn pick_file(&self, title: &str, filters: &[(String, Vec<String>)]) -> Option<PathBuf>;

    // —— 系统备份
    /// 重新读取可备份的分区
    fn backup_sources(&self) -> Result<Vec<VolumeRow>, String>;
    fn backup_defaults(&self) -> BackupDefaults;
    /// 选择备份文件的保存位置
    fn pick_save_file(
        &self,
        suggested: &Path,
        extension: &str,
        description: &str,
    ) -> Option<PathBuf>;
    /// 开始备份。备份当前系统时任务会先准备重启环境，完成后要求重启
    fn start_backup(&self, form: BackupForm) -> Result<Box<dyn Job>, String>;
    /// 立即重启（进入 PE 继续）
    fn restart(&self);

    /// 详细硬件信息（与“详细硬件检测”相同的数据，按分类分组）；在后台线程调用
    fn hardware_report(&self) -> Result<Vec<InfoSection>, String>;

    // —— 程序更新
    /// 本构建是否带更新功能
    fn update_available(&self) -> bool;
    fn update_check_enabled(&self) -> bool;
    fn set_update_check_enabled(&self, enabled: bool);
    /// 检查新版本（在后台线程调用）；关闭了自动检查或没有新版本时为 None
    fn check_update(&self) -> Option<UpdateInfo>;

    // —— 无损扩大 C 盘
    /// 分析 C 盘可扩大到多少（在后台线程调用）
    fn expand_analyze(&self) -> Result<ExpandInfo, String>;
    /// 检查目标大小并给出确认文字
    fn expand_check(&self, target_gb: f64) -> Result<ToolConfirm, String>;
    /// 按最近一次检查通过的目标开始：准备重启环境，完成后重启到 PE 执行
    fn expand_start(&self) -> Result<Box<dyn Job>, String>;

    // —— 一键分区
    /// 读取物理磁盘（在后台线程调用）
    fn quick_load(&self);
    fn quick_view(&self) -> QuickView;
    fn quick_action(&self, action: QuickAction);
    /// 检查规划并给出确认文字
    fn quick_check(&self) -> Result<ToolConfirm, String>;
    fn quick_start(&self) -> Result<Box<dyn Job>, String>;
    /// 对选中的已有分区操作：先给出确认文字，确认后 `quick_manage_start`
    fn quick_manage(&self, action: QuickManage) -> Result<ToolConfirm, String>;
    fn quick_manage_start(&self) -> Result<Box<dyn Job>, String>;

    // —— 主页
    /// 显示主页（设置里可以关闭）
    fn home_enabled(&self) -> bool {
        true
    }
    fn set_home_enabled(&self, _enabled: bool) {}
    /// 主页用的本机概况（在后台线程调用）
    fn pc_facts(&self) -> Option<crate::insight::PcFacts> {
        None
    }
    /// 刷新会变的几项：剩余空间、内存占用、电量、开机时长（在后台线程调用，要快）
    fn pc_pulse(&self, _facts: &mut crate::insight::PcFacts) {}
    /// 安装环境使用兼容显示模式
    fn pe_compatible_display(&self) -> bool {
        false
    }
    fn set_pe_compatible_display(&self, _enabled: bool) {}

    // —— 公告
    /// 从服务器读取还没看过的公告（在后台线程调用）；没有或读不到时为空
    fn announcements(&self) -> Vec<Announcement> {
        Vec::new()
    }
    /// 记为已读，以后不再显示
    fn mark_announcement_read(&self, _id: &str) {}
    /// 能操作的公告存在本机的内容（填过的变量、有没有提交过），没有时为空
    fn notice_memory(&self, _id: &str) -> String {
        String::new()
    }
    fn remember_notice(&self, _id: &str, _memory: &str) {}
    /// 过几天再显示这条公告
    fn postpone_notice(&self, _id: &str, _days: f64) {}
    /// 提交公告里填的内容（JSON）；会等网络，在后台线程里调用。失败时返回能直接显示的原因
    fn notice_send(&self, _id: &str, _data: &str) -> Result<(), String> {
        Err(crate::t!("无法连接服务器，请稍后再试。"))
    }
    /// 大家填的结果（JSON）；没有公布时返回 None。会等网络
    fn notice_results(&self, _id: &str) -> Option<String> {
        None
    }
    /// 公告里的脚本出错：记进日志
    fn notice_problem(&self, _id: &str, _problem: &str) {}
    /// Windows 的内部版本号，如 26200
    fn windows_build(&self) -> u32 {
        0
    }

    // —— 清理 C 盘
    /// 统计各项能清理多少（在后台线程调用）
    fn clean_scan(&self) -> Result<CleanScan, String> {
        Err(String::new())
    }
    fn clean_start(&self, _keys: &[String]) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }
    /// 找系统盘上的大文件（在后台线程调用）
    fn large_files(&self) -> Result<Vec<LargeFile>, String> {
        Err(String::new())
    }
    /// 把文件移到回收站
    fn recycle_file(&self, _path: &Path) -> Result<(), String> {
        Err(String::new())
    }
    /// 打开 Windows 自己的设置页面
    fn open_system_page(&self, _page: SystemPage) {}

    /// 可以做成启动盘的 U 盘
    fn usb_disks(&self) -> Result<Vec<UsbDisk>, String> {
        Ok(Vec::new())
    }
    /// 清空这个 U 盘并做成启动盘
    fn usb_start(&self, _disk: &UsbDisk) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }

    /// 启动后检查程序文件的结果：每行说明一个有问题的文件；还没检查完时返回 None
    fn file_problems(&self) -> Option<Vec<String>> {
        Some(Vec::new())
    }

    // —— 查找文件
    /// 在后台建立文件索引；已经有了就不重建，`force` = 重新建立
    fn search_prepare(&self, _force: bool) {}
    fn search_status(&self) -> SearchStatus {
        SearchStatus::default()
    }
    /// 查找；在后台线程调用。`cancel` 变为 true 时提前结束，返回 None
    fn search(
        &self,
        _text: &str,
        _kind: FileKind,
        _cancel: &std::sync::atomic::AtomicBool,
    ) -> Option<SearchResult> {
        None
    }
    /// 用默认程序打开文件或文件夹（以普通权限）
    fn open_file(&self, _path: &Path) {}

    // —— 找到的系统镜像
    /// 在后台找各个盘上可以安装的镜像；刚找过就不再找，`force` = 重新找
    fn find_images(&self, _force: bool) {}
    fn found_images(&self) -> FoundImages {
        FoundImages::default()
    }

    /// 帮用户找恢复密钥文件并解锁
    fn bitlocker_find_key(&self, _volume: &str) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }

    // —— 软件安装位置
    /// 软件默认装到哪里；directory 为 None = 用各软件自己的默认位置
    fn software_place(&self) -> SmartPlace {
        SmartPlace {
            automatic: true,
            ..SmartPlace::default()
        }
    }
    /// None = 恢复自动选择
    fn set_software_root(&self, _directory: Option<&Path>) -> Result<(), String> {
        Ok(())
    }
    fn software_location(&self, _item: ItemRef) -> SoftwareLocation {
        SoftwareLocation::default()
    }
    /// 单独指定一个软件的位置；None = 取消
    fn set_software_location(
        &self,
        _item: ItemRef,
        _directory: Option<&Path>,
    ) -> Result<(), String> {
        Ok(())
    }
    /// 目录里的软件，本机装着哪些（没列出的就是没装）。在后台线程调用
    fn software_present(&self) -> Vec<(ItemRef, Installed)> {
        Vec::new()
    }
    /// 下载并静默安装
    fn software_install(&self, _item: ItemRef) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }

    // —— 已安装的软件
    /// 列出这台电脑上已安装的软件（在后台线程调用）
    fn installed_apps(&self) -> Result<Vec<AppRow>, String> {
        Ok(Vec::new())
    }
    /// 一个软件的图标文件（ICO 或 PNG）；在后台线程调用
    fn app_icon(&self, _id: &str) -> Option<Vec<u8>> {
        None
    }
    /// 打开它的安装位置、注册表位置或官网
    fn app_open(&self, _id: &str, _place: AppPlace) -> Result<(), String> {
        Err(String::new())
    }
    /// 运行软件自己的卸载或修改程序，等它结束。没有卸载成时任务以失败结束
    fn app_run(&self, _id: &str, _step: AppStep) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }
    /// 找出它的文件和注册表项，卸载后用来清理残留，强制卸载时就是要删的东西（在后台线程调用）
    fn app_traces(&self, _id: &str) -> Vec<AppTrace> {
        Vec::new()
    }
    /// 删除 `app_traces` 列出的其中几个（序号）
    fn app_remove(&self, _id: &str, _picked: &[usize]) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }

    // —— 首次启动
    /// 需要显示欢迎页（还没同意当前版本的用户协议）
    fn needs_welcome(&self) -> bool;
    /// 欢迎语（带用户名时为“某某，欢迎使用 …”）
    fn welcome_greeting(&self) -> String;
    /// 用户协议全文
    fn terms_text(&self) -> String;
    /// 同意协议并选择使用模式：0 小白模式、1 正常模式、2 高级模式
    fn complete_welcome(&self, mode: usize);

    // —— 小白模式
    fn easy_mode(&self) -> bool;
    fn set_easy_mode(&self, enabled: bool);
    /// 使用模式：0 = 小白，1 = 正常，2 = 高级
    fn ui_mode(&self) -> usize {
        if self.easy_mode() {
            0
        } else {
            1
        }
    }
    /// 小白模式一键安装可以勾选的几项：(键, 名称, 是否勾选)，改动走 `set_advanced_toggle`
    fn easy_options(&self) -> Vec<(String, String, bool)> {
        Vec::new()
    }
    /// 设置页：日志记录
    fn log_enabled(&self) -> bool {
        false
    }
    fn set_log_enabled(&self, _on: bool) {}
    /// 去掉个人信息，把日志打成压缩包放到桌面；返回它的位置
    fn pack_logs(&self) -> Result<PathBuf, String> {
        Err(String::new())
    }
    /// 打开日志目录；还没有生成日志目录时返回说明
    fn open_log_directory(&self) -> Result<(), String> {
        Err(String::new())
    }
    /// 设置页：匿名统计与错误报告
    fn feedback_enabled(&self) -> bool {
        false
    }
    fn set_feedback_enabled(&self, _on: bool) {}
    /// 设置页：WIM 引擎（0 = libwim，1 = wimgapi）
    fn wim_engine(&self) -> usize {
        0
    }
    fn set_wim_engine(&self, _engine: usize) {}
    /// 设置页：下载线程数
    fn download_threads(&self) -> u8 {
        8
    }
    fn set_download_threads(&self, _threads: u8) {}
    /// 设置页（高级模式）：“显示‘生成自动化’按钮”开关是否提供（发行版功能开关）
    fn automation_setting_available(&self) -> bool {
        false
    }
    fn automation_enabled(&self) -> bool {
        false
    }
    fn set_automation_enabled(&self, _on: bool) {}
    /// 系统安装、系统备份页是否显示“生成自动化”按钮（高级模式并且打开了开关）
    fn automation_visible(&self) -> bool {
        false
    }
    /// 按当前安装设置生成 CLI 配置和启动脚本；返回所在目录
    fn export_install_automation(&self, _form: &InstallForm) -> Result<PathBuf, String> {
        Err(String::new())
    }
    /// 按当前备份设置生成 CLI 配置和启动脚本；返回所在目录
    fn export_backup_automation(&self, _form: &BackupForm) -> Result<PathBuf, String> {
        Err(String::new())
    }
    /// 启动签名“自动”这一项的文字：按固件的安全启动与证书情况显示“自动（PCA2011）”或“自动（PCA2023）”
    fn pca_auto_label(&self) -> String {
        crate::i18n::tr("自动（PCA2011）")
    }
    /// 是否在 PE 里运行（默认选中、使用模式等按 PE 的规则）
    fn in_pe(&self) -> bool {
        false
    }
    /// 发现的新版本（升级对话框用）；没有返回 None
    fn update_prompt(&self) -> Option<UpdatePrompt> {
        None
    }
    /// 开始升级（下载、校验、替换程序文件）；`images`：改过的 PE 镜像怎么处理
    fn start_update(&self, _images: PeImages) -> Result<Box<dyn Job>, String> {
        Err(String::new())
    }
    /// 升级成功后请求重启（由主程序启动新版本）
    fn finish_update(&self) {}
    /// 改使用模式（小白模式同时打开一键安装）
    fn set_ui_mode(&self, mode: usize) {
        self.set_easy_mode(mode == 0);
    }
    fn easy_view(&self) -> EasyView;
    fn easy_select(&self, system: Option<usize>, volume: Option<usize>);
    /// 检查能否一键安装，并给出要确认的内容
    fn easy_prepare(&self) -> Result<EasyPlan, String>;
    /// 下载所选系统并安装（在 easy_prepare 与用户确认之后调用）
    fn easy_start(&self, keep_files: bool) -> Result<Box<dyn Job>, String>;

    // —— 安装的高级选项（与经典界面共用同一份设置）
    /// 按所选映像列出可用的高级选项；还没选镜像时返回说明
    fn advanced_items(&self, volume: usize) -> Result<Vec<AdvItem>, String>;
    /// 打开或关闭某项；需要读取当前系统信息的项（如 Wi-Fi）可能失败
    fn set_advanced_toggle(&self, key: &str, on: bool) -> Result<(), String>;
    fn set_advanced_text(&self, key: &str, text: &str);
    /// 离开高级选项页时保存
    fn save_advanced(&self);
    /// 可预装的软件（标识, 显示名, 是否已选）；在线目录未加载时为空
    fn preinstall_options(&self) -> Vec<(String, String, bool)>;
    fn set_preinstall(&self, ids: &[String]);

    // —— 系统安装
    /// 选择自定义应答文件（XP/2003 为 winnt.sif）；返回路径与校验错误
    fn set_custom_unattend(&self, path: Option<&Path>) -> Result<(), String>;
    /// 已选的自定义应答文件
    fn custom_unattend(&self) -> Option<String>;
    /// 读取系统镜像（在后台线程调用，可能挂载 ISO）
    fn inspect_image(&self, path: &Path) -> Result<InstallImage, String>;
    /// 在线系统镜像：用 HTTP Range 只读取镜像里的映像信息（版本、版本号），不下载整个文件；
    /// 高级选项按读到的系统版本显示。在后台线程调用
    fn inspect_remote_image(&self, item: ItemRef) -> Result<InstallImage, String> {
        let _ = item;
        Err(crate::i18n::tr("下载完成后读取镜像信息。"))
    }
    /// 自动查找唯一的 Windows 安装镜像（例如从安装 U 盘或已挂载的 ISO 运行时）；在后台线程调用
    fn discover_image(&self) -> Option<PathBuf>;
    /// 重新读取可安装的目标分区（在后台线程调用）
    fn install_targets(&self) -> Result<Vec<InstallTargetRow>, String>;
    /// 已保存的安装选项
    fn install_options(&self) -> InstallOptions;
    /// 用户改了选项：保存
    fn set_install_options(&self, options: &InstallOptions);
    /// 双系统的新分区可以多大；`target` 是从哪个分区划，还没选时为 None
    fn dual_boot_size(&self, volume: usize, target: Option<usize>) -> DualBootSize;
    /// 开始安装之前要让用户留意的事；可能要几秒，在后台线程里调用
    fn precheck(&self, _form: &InstallForm) -> Precheck {
        Precheck::default()
    }
    /// 开始前检查；全盘重装与双系统会给出最后确认的文字
    fn check_install(&self, form: &InstallForm) -> InstallCheck;
    /// 开始安装（应在 check_install 返回 Ready 且用户确认之后调用）
    fn start_install(&self, form: InstallForm) -> Result<Box<dyn Job>, String>;
}

// ───────────────────────────── 后台任务（工具、备份） ─────────────────────────────

/// 任务结果里附带的报告（文字均已翻译）
#[derive(Clone, Debug)]
pub enum Report {
    /// 名称–值列表
    Pairs(Vec<(String, String)>),
    /// 表格
    Table {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

/// 任务结束的方式（文字均已翻译）
#[derive(Clone, Debug)]
pub enum JobOutcome {
    Success {
        title: String,
        detail: String,
        report: Option<Report>,
        restart: bool,
    },
    Failed {
        title: String,
        detail: String,
    },
    Cancelled {
        detail: String,
    },
}

/// 任务事件
#[derive(Clone, Debug)]
pub enum JobEvent {
    /// 进度（None = 不确定）与当前步骤
    Progress {
        percent: Option<u8>,
        text: String,
    },
    /// 进入不可取消的阶段
    Uncancellable(String),
    /// 电脑马上会自己重启（用户勾选了“完成后自动重启”），在 Done 之前发
    Restarting,
    /// 步骤条：各步骤名称与当前步骤（等于步骤数时表示全部完成）
    Steps(Vec<String>, usize),
    Done(JobOutcome),
}

/// 正在后台运行的任务
pub trait Job: Send + Sync {
    fn try_event(&self) -> Option<JobEvent>;
    fn cancellable(&self) -> bool {
        false
    }
    fn cancel(&self) {}
}

/// 已安装的一个软件
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppRow {
    /// 标识，操作时原样传回
    pub id: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    /// 占用空间（字节）；软件没有登记时为 None
    pub bytes: Option<u64>,
    /// 安装日期：排序用的数字（20260814）和显示的文字；没有登记时是 0 和空
    pub day: u32,
    pub date: String,
    pub can_uninstall: bool,
    pub can_modify: bool,
    /// 知道装在哪个文件夹
    pub has_folder: bool,
    pub has_link: bool,
}

/// 本机装着的一个目录软件
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Installed {
    pub app: AppRow,
    /// 目录里的比它新
    pub outdated: bool,
}

/// 可以打开的位置
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppPlace {
    Folder,
    Registry,
    Website,
    /// 在网上搜索这个软件
    Search,
}

/// 软件自己的程序
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppStep {
    Uninstall,
    Modify,
}

/// 软件留下的一处（文字已翻译）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppTrace {
    /// “文件夹”“快捷方式”“注册表项”等
    pub kind: String,
    pub path: String,
    /// 文件夹的大小；其余为 0
    pub bytes: u64,
    /// 可能有用户自己的设置：默认不勾选
    pub personal: bool,
}

/// 工具箱里的工具
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolId {
    // 系统维护
    RepairBoot,
    DriverBackupRestore,
    ImportStorageDriver,
    TimeSync,
    ResetNetwork,
    ResetPassword,
    RemoveNvidia,
    RemoveAppx,
    EnterPeMaintenance,
    /// 制作启动 U 盘
    MakeUsb,
    // 磁盘与分区
    /// 清理 C 盘
    CleanDisk,
    /// 按名称快速查找文件
    FindFiles,
    QuickPartition,
    PartitionCopy,
    BatchFormat,
    ExpandC,
    ManageBitLocker,
    DiskSpace,
    RunGhost,
    // 检测与校验
    HardwareInspector,
    NetworkInfo,
    SoftwareList,
    VerifyImage,
    FileHash,
    GhoPassword,
}

/// 一个 U 盘
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UsbDisk {
    pub number: u32,
    pub name: String,
    pub bytes: u64,
    /// 上面现有的盘符，如 `E:`
    pub letters: String,
}

/// 工具的运行请求
#[derive(Clone, Debug)]
pub enum ToolRequest {
    FileHash {
        path: PathBuf,
        expected: String,
    },
    GhoPassword {
        path: PathBuf,
    },
    VerifyImage {
        path: PathBuf,
    },
    NetworkInfo,
    ResetNetwork,
    RunGhost,
    DiskSpace,
    /// 修复所选 Windows 分区的引导
    RepairBoot {
        target: String,
    },
    /// 导出（export = true）或导入驱动；target 为 Windows 所在分区
    TransferDrivers {
        export: bool,
        target: String,
        directory: PathBuf,
    },
    /// 卸载 NVIDIA 驱动；target 为空表示当前系统
    RemoveNvidia {
        target: String,
    },
    /// 重启到维护环境（PE）
    EnterMaintenance,
    /// 无损扩大 C 盘（按最近一次检查通过的目标）
    ExpandC,
    /// 对一键分区里选中的已有分区操作（按最近一次确认的请求）
    QuickManage,
    /// 一键分区（按最近一次检查通过的规划）
    QuickPartition,
    /// 把随包的存储控制器驱动导入离线 Windows（target 为其系统分区）
    ImportStorageDriver {
        target: String,
    },
    /// 清空账户密码并启用账户；target 为空表示当前系统
    ResetPassword {
        target: String,
        account: String,
    },
    /// 格式化所选分区（会清除其中全部数据）
    BatchFormat {
        drives: Vec<String>,
        file_system: String,
        label: String,
    },
    /// 把源分区的全部文件复制到目标分区
    PartitionCopy {
        source: String,
        target: String,
    },
    /// BitLocker 管理（解锁需要输入密码，暂在经典界面中进行）
    BitLocker {
        volume: String,
        action: BitLockerAction,
    },
    /// 详细硬件检测（只读）
    HardwareInspector,
    /// 移除所选 APPX 应用；target 为目标列表里的值
    RemoveAppx {
        target: String,
        target_label: String,
        packages: Vec<String>,
    },
}

/// BitLocker 操作
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitLockerAction {
    ReadRecoveryKey,
    Suspend,
    Resume,
    Decrypt,
}

/// BitLocker 管理列出的分区（文字均已翻译）
#[derive(Clone, Debug)]
pub struct LockVolume {
    pub drive: String,
    pub label: String,
    pub total: String,
    pub status: String,
    pub protection: String,
}

/// 可格式化的分区（文字均已翻译）
#[derive(Clone, Debug)]
pub struct FormatVolume {
    pub drive: String,
    pub label: String,
    pub file_system: String,
    pub total: String,
    pub free: String,
}

/// 修改类工具执行前的确认（文字均已翻译）
#[derive(Clone, Debug)]
pub struct ToolConfirm {
    pub title: String,
    pub content: String,
    pub primary: String,
}

/// 可选作备份源的分区（文字均已翻译）
#[derive(Clone, Debug)]
pub struct VolumeRow {
    pub volume: String,
    pub label: String,
    pub total: String,
    pub used: String,
    pub bitlocker: String,
    pub status: String,
    pub has_windows: bool,
    pub is_system: bool,
}

/// 备份格式
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BackupFormat {
    #[default]
    Wim,
    Esd,
    Swm,
    Gho,
}

impl BackupFormat {
    pub const ALL: [BackupFormat; 4] = [
        BackupFormat::Wim,
        BackupFormat::Esd,
        BackupFormat::Swm,
        BackupFormat::Gho,
    ];
    pub fn extension(self) -> &'static str {
        match self {
            BackupFormat::Wim => "wim",
            BackupFormat::Esd => "esd",
            BackupFormat::Swm => "swm",
            BackupFormat::Gho => "gho",
        }
    }
}

/// 备份表单
#[derive(Clone, Debug)]
pub struct BackupForm {
    pub source: usize,
    pub format: BackupFormat,
    pub swm_split_mb: u32,
    pub save_path: PathBuf,
    pub name: String,
    pub description: String,
    pub incremental: bool,
}

/// 备份页的初始值
#[derive(Clone, Debug, Default)]
pub struct BackupDefaults {
    pub name: String,
    pub description: String,
    pub source: Option<usize>,
    /// 正在 PE 里运行（备份当前系统不必重启）
    pub in_pe: bool,
}

// ───────────────────────────── 系统安装 ─────────────────────────────

/// 读取好的系统镜像（文字均已翻译）
#[derive(Clone, Debug, Default)]
pub struct InstallImage {
    /// 用户选择的文件
    pub path: String,
    /// 可安装的映像（显示名）；Ghost 镜像与 XP/2003 安装源没有
    pub volumes: Vec<String>,
    /// 读取结果的说明，例如“Ghost 镜像已就绪。”
    pub note: String,
    /// 按镜像自带的应答文件决定的“无人值守”默认值（与经典界面相同）
    pub unattended_default: bool,
}

/// 可选的安装目标分区（文字均已翻译）
#[derive(Clone, Debug)]
pub struct InstallTargetRow {
    pub volume: String,
    pub label: String,
    pub total: String,
    pub free: String,
    pub bitlocker: String,
    pub status: String,
}

/// 安装模式
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InstallMode {
    /// 只重装所选分区
    #[default]
    Reinstall,
    /// 全盘重装
    FullDisk,
    /// 创建双系统
    DualBoot,
}

/// 双系统的新分区可以多大（GB）
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DualBootSize {
    /// 从哪个分区划（“C:”）；还没选时为空
    pub from: String,
    pub suggested: u64,
    /// 至少要这么大才放得下所选的系统
    pub least: u64,
    /// 所选分区最多能划出多少
    pub most: u64,
}

impl DualBootSize {
    /// 所选分区放得下新系统
    pub fn fits(&self) -> bool {
        self.most >= self.least
    }
}

/// 安装选项（与经典界面的安装页相同，保存在同一份配置里）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct InstallOptions {
    pub format: bool,
    pub add_boot: bool,
    pub unattended: bool,
    /// 0 自动导入，1 仅导出，2 跳过
    pub driver: usize,
    pub auto_reboot: bool,
    /// 0 自动，1 UEFI，2 Legacy
    pub boot_mode: usize,
    /// 启动签名：0 自动，1 PCA2011，2 PCA2023
    pub boot_pca: usize,
}

/// 安装表单
#[derive(Clone, Debug, PartialEq)]
pub struct InstallForm {
    pub volume: usize,
    pub target: usize,
    pub mode: InstallMode,
    pub dual_size_gb: u64,
    pub options: InstallOptions,
}

/// 开始安装前要留意的一件事
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckNote {
    pub title: String,
    pub detail: String,
}

/// 硬盘报告的容量装不下这个系统，但和资源管理器显示的对不上：多半是修改机器码的软件造成的误报
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceDoubt {
    /// 目标分区，如 “C:”
    pub drive: String,
    /// 资源管理器显示的总容量、可用空间（字节）
    pub shown_total: u64,
    pub shown_free: u64,
    /// 硬盘（或分区表）报告的容量
    pub reported: u64,
    /// 对不上的是整块硬盘的容量，不是这个分区的
    pub whole_disk: bool,
    /// 按资源管理器的数字，放得下
    pub enough: bool,
}

/// 点了“开始安装”之后、真正开始之前查到的事
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Precheck {
    /// 先问这一件：空间不足是不是误报
    pub space: Option<SpaceDoubt>,
    pub notes: Vec<CheckNote>,
}

/// 开始安装前的检查结果
#[derive(Clone, Debug)]
pub enum InstallCheck {
    /// 不能开始，附原因
    Invalid(String),
    /// 可以开始；Some 时先请用户确认
    Ready(Option<ToolConfirm>),
}

// ───────────────────────────── 程序更新 ─────────────────────────────

/// 发现的新版本
#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    /// 强制升级：打开软件时不询问，直接下载并替换，完成后自动重启
    pub forced: bool,
}

// ───────────────────────────── 小白模式 ─────────────────────────────

/// 小白模式的一键安装（文字均已翻译）
#[derive(Clone, Debug, Default)]
pub struct EasyView {
    pub loading: bool,
    pub error: Option<String>,
    pub systems: Vec<String>,
    pub selected_system: Option<usize>,
    pub volumes: Vec<String>,
    pub selected_volume: Option<usize>,
    pub description: String,
    pub can_install: bool,
}

/// 一键安装前要向用户确认的内容
#[derive(Clone, Debug)]
pub struct EasyPlan {
    /// 可以选择保留个人文件
    pub keep_files_supported: bool,
    pub system: String,
    pub target: String,
    pub volume: u32,
}

// ───────────────────────────── 无损扩大 C 盘 ─────────────────────────────

/// 扩容分析结果（文字均已翻译）
#[derive(Clone, Debug, Default)]
pub struct ExpandInfo {
    pub found: bool,
    pub can_expand: bool,
    /// 不能扩容时的原因
    pub message: String,
    pub current_mb: u64,
    pub used_mb: u64,
    pub min_mb: u64,
    pub max_mb: u64,
    /// 只用相邻未分配空间时的最大值；超过它需要移动后方分区
    pub no_move_max_mb: u64,
    pub default_mb: u64,
}

// ───────────────────────────── 一键分区 ─────────────────────────────

/// 分区图里一块的性质（决定颜色和图标）
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockRole {
    /// 正在运行的 Windows
    System,
    #[default]
    Data,
    /// EFI 系统分区、MBR 活动分区
    Boot,
    /// 微软保留分区
    Reserved,
    Recovery,
    /// 未分配的空间
    Free,
    /// 重新分区的规划里新建的
    New,
}

/// 对分区图里一块能做的操作；顺序就是右键菜单里的顺序
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockAction {
    /// 在资源管理器中打开
    Open,
    /// 扩大 C 盘
    ExpandC,
    /// 在未分配的空间里新建
    Create,
    Resize,
    /// 更改盘符；没有盘符时是分配盘符
    Letter,
    RemoveLetter,
    SetActive,
    Format,
    Delete,
}

/// 分区图里的一块
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiskBlock {
    pub role: BlockRole,
    /// 盘符与卷标，或“EFI 系统分区”“未分配”
    pub title: String,
    /// 文件系统（没有时为空）
    pub file_system: String,
    pub bytes: u64,
    /// 已用空间；不知道时为 None
    pub used: Option<u64>,
    pub letter: Option<char>,
    pub label: String,
    pub actions: Vec<BlockAction>,
    /// 不能删除、格式化的原因；可以时为空
    pub note: String,
    /// 不移动其他分区时可以调整到的大小（GB）
    pub resize: Option<(f64, f64)>,
}

/// 磁盘选择里的一项
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiskChoice {
    /// 磁盘 0 · 型号
    pub title: String,
    /// 容量、分区表
    pub detail: String,
    /// 正在运行的 Windows 在这个磁盘上
    pub system: bool,
}

/// 一键分区的当前状态
#[derive(Clone, Debug, Default)]
pub struct QuickView {
    pub loading: bool,
    pub message: String,
    pub disks: Vec<DiskChoice>,
    pub selected_disk: Option<usize>,
    pub gpt: bool,
    /// 现有的分区；`planning` 时是重新分区的规划
    pub blocks: Vec<DiskBlock>,
    pub selected: Option<usize>,
    /// 正在规划“清空整个磁盘重新分区”
    pub planning: bool,
    /// 不能整盘重新分区的原因；可以时为空
    pub plan_blocked: String,
    /// 选中的新分区：大小（GB）、盘符、卷标、文件系统
    pub editing: Option<(f64, Option<char>, String, String)>,
    /// 可以分配的盘符
    pub letters: Vec<char>,
    pub can_add_esp: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuickAction {
    SelectDisk(usize),
    SetGpt(bool),
    Select(Option<usize>),
    /// 开始 / 放弃规划整盘重新分区
    Plan(bool),
    AddData,
    AddEsp,
    /// 从规划里去掉选中的新分区
    RemovePlanned,
    /// 修改选中的新分区
    Edit {
        size_gb: f64,
        letter: Option<char>,
        label: String,
        file_system: String,
    },
}

// ───────────────────────────── 安装的高级选项 ─────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub enum AdvKind {
    Toggle,
    Text,
    Password,
    Folder,
    /// 文件；括号里是允许的扩展名
    File(Vec<String>),
    /// 分组：折叠卡片的标题，下面是 parent 指向它的各项（没有自己的开关）
    Group,
}

/// 高级选项里的一项（文字均已翻译）。字段（parent 为某个开关）只在那个开关打开时显示
#[derive(Clone, Debug, PartialEq)]
pub struct AdvItem {
    pub key: String,
    pub section: String,
    pub label: String,
    pub kind: AdvKind,
    pub on: bool,
    pub text: String,
    pub parent: Option<String>,
}

/// 对一键分区里选中的已有分区做的操作
#[derive(Clone, Debug, PartialEq)]
pub enum QuickManage {
    /// 调整大小（只支持不移动其他分区的调整，与经典界面相同）
    Resize {
        size_gb: f64,
    },
    Delete,
    Format {
        file_system: String,
        label: String,
        /// 分配单元大小（字节，0 = 默认）
        allocation_unit: u32,
        /// 快速格式化
        quick: bool,
    },
    /// 更改盘符（没有盘符时是分配）
    AssignLetter(char),
    RemoveLetter,
    SetActive,
    /// 在选中的未分配空间里新建一个 NTFS 分区
    Create {
        size_gb: f64,
        letter: char,
        label: String,
    },
}

/// 清理 C 盘：一个项目（文字都已翻译）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CleanItem {
    pub key: String,
    /// 在 `CleanScan::groups` 里的序号
    pub group: usize,
    pub icon: char,
    pub title: String,
    pub detail: String,
    /// 清理后有什么影响；没有就为空
    pub warning: String,
    /// None = 做完才知道能腾出多少
    pub bytes: Option<u64>,
    pub recommended: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CleanScan {
    /// 盘符，如 `C:`
    pub drive: String,
    pub total: u64,
    pub free: u64,
    pub groups: Vec<String>,
    pub items: Vec<CleanItem>,
}

/// 占用空间大的文件
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LargeFile {
    pub path: PathBuf,
    pub bytes: u64,
    /// 最后修改日期（已按界面语言排好）
    pub date: String,
}

/// Windows 自己的设置页面
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemPage {
    /// 应用和功能（卸载软件）
    Apps,
    /// 存储感知
    Storage,
    /// 虚拟内存（系统属性 - 高级）
    VirtualMemory,
    /// Windows 更新
    Update,
    /// 日期和时间（时区）
    DateTime,
    /// 开机启动的应用
    Startup,
    /// 显示器的刷新率
    Display,
}

/// 一个软件会装到哪里
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoftwareLocation {
    /// None = 安装程序自己的默认位置
    pub directory: Option<PathBuf>,
    /// 单独指定过（可以取消）
    pub custom: bool,
    /// 本机已经装过，沿用原来的位置
    pub installed: bool,
}

/// 公告的显示方式
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnnouncementKind {
    /// 页面顶部的提示条
    #[default]
    Tip,
    /// 对话框，正文是 Markdown
    Popup,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnnouncementLevel {
    #[default]
    Info,
    Success,
    Warning,
    Critical,
}

/// 一条公告（已按界面语言选好文字）
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Announcement {
    pub id: String,
    pub kind: AnnouncementKind,
    pub level: AnnouncementLevel,
    pub title: String,
    /// Markdown；提示条只取文字
    pub body: String,
    /// 附带的链接：(按钮文字, 地址)
    pub link: Option<(String, String)>,
}

/// 会自动选择的位置（下载、软件安装）
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SmartPlace {
    pub directory: Option<PathBuf>,
    /// 用户没有指定，由程序按剩余空间和磁盘类型选的
    pub automatic: bool,
    /// 为什么选这里；用户自己指定时为空
    pub note: String,
}

/// 文件索引的情况
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchStatus {
    /// 正在读的盘，如“C、D”；空 = 读完了
    pub reading: String,
    /// 已经列出多少个文件和文件夹
    pub files: usize,
    /// 每次索引有变化就加一：界面据此重新查找
    pub version: u64,
}

/// 只找哪一类
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileKind {
    #[default]
    All,
    Folder,
    Document,
    Picture,
    Video,
    Audio,
    Archive,
    Program,
    Image,
}

impl FileKind {
    pub const ALL: [FileKind; 9] = [
        FileKind::All,
        FileKind::Folder,
        FileKind::Document,
        FileKind::Picture,
        FileKind::Video,
        FileKind::Audio,
        FileKind::Archive,
        FileKind::Program,
        FileKind::Image,
    ];

    /// 这一类的扩展名；“全部”和“文件夹”为空
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            FileKind::All | FileKind::Folder => &[],
            FileKind::Document => &[
                "doc", "docx", "wps", "xls", "xlsx", "et", "csv", "ppt", "pptx", "dps", "pdf",
                "txt", "md", "rtf", "odt", "ods", "odp", "epub",
            ],
            FileKind::Picture => &[
                "jpg", "jpeg", "png", "gif", "bmp", "webp", "heic", "tif", "tiff", "svg", "psd",
                "raw", "cr2", "nef", "arw", "dng", "ico",
            ],
            FileKind::Video => &[
                "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "ts", "rmvb", "mpg",
                "mpeg", "3gp",
            ],
            FileKind::Audio => &[
                "mp3", "flac", "wav", "m4a", "aac", "ogg", "wma", "ape", "opus", "mid",
            ],
            FileKind::Archive => &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "cab", "zst"],
            FileKind::Program => &["exe", "msi", "bat", "cmd", "ps1", "msix", "appx", "lnk"],
            FileKind::Image => &["iso", "wim", "esd", "swm", "gho", "vhd", "vhdx", "img"],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileRow {
    pub path: PathBuf,
    pub name: String,
    pub folder: String,
    /// 文件夹没有大小
    pub size: String,
    pub modified: String,
    pub is_folder: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchResult {
    /// 一共有多少个；`rows` 只有最相关的一部分
    pub total: usize,
    pub rows: Vec<FileRow>,
}

/// 可以用来安装的镜像
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundImage {
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundImages {
    /// 还在找
    pub searching: bool,
    pub images: Vec<FoundImage>,
}
