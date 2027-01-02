// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 这台电脑上已经安装的软件：列出来、调用它自己的卸载或修改程序，以及卸载程序坏掉时强制移除。
//!
//! 列表的规则和 Windows“设置 › 应用”一样：读三处卸载登记，不显示系统组件、补丁和从属的组件。
//!
//! 强制移除会删文件和注册表项，所以：
//! - 删什么都先列出来给用户看（[`traces`]），只删用户勾选的；
//! - 文件夹只删能确定是这个软件自己的，系统目录、用户目录、装着别的软件的目录都不碰（[`Guard::allows`]）；
//! - 文件移到回收站，注册表项先导出备份。
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const UNINSTALL: [&str; 3] = [
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
];

/// 拿来当文件夹名、注册表名时，不能说明是哪个软件的词
const VAGUE: [&str; 30] = [
    "microsoft",
    "windows",
    "common files",
    "internet explorer",
    "google",
    "adobe",
    "intel",
    "nvidia",
    "nvidia corporation",
    "amd",
    "java",
    "update",
    "updates",
    "data",
    "bin",
    "app",
    "apps",
    "application",
    "client",
    "program",
    "programs",
    "package cache",
    "packages",
    "temp",
    "cache",
    "users",
    "public",
    "default",
    "classes",
    "policies",
];

/// 盘符下面第一层里，人们拿来放各种软件和文件的文件夹。有的软件把自己登记在这一层（`D:\Program Files`），
/// 整个删掉会连别的一起删。更深处叫 Application 的多半真是它自己的（Chrome），不在此列
const SHELVES: [&str; 40] = [
    "program files",
    "program files (x86)",
    "programs",
    "program",
    "software",
    "softwares",
    "soft",
    "application",
    "applications",
    "apps",
    "app",
    "tools",
    "tool",
    "games",
    "game",
    "portable",
    "install",
    "setup",
    "downloads",
    "download",
    "documents",
    "desktop",
    "pictures",
    "videos",
    "music",
    "backup",
    "软件",
    "应用",
    "应用程序",
    "程序",
    "工具",
    "游戏",
    "绿色软件",
    "常用软件",
    "安装",
    "下载",
    "文档",
    "桌面",
    "资料",
    "备份",
];

/// 一个已经安装的软件
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstalledApp {
    /// 登记在注册表的哪里
    pub id: String,
    /// 登记项的名字；MSI 软件是产品编号
    key: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub bytes: Option<u64>,
    /// 安装日期：年、月、日
    pub installed_on: Option<(i32, u8, u8)>,
    pub folder: Option<PathBuf>,
    icon: String,
    uninstall: String,
    modify: String,
    msi: bool,
    pub link: String,
    pub can_uninstall: bool,
    pub can_modify: bool,
}

impl InstalledApp {
    /// 登记在卸载信息里的键名是不是 `key`
    pub fn is_key(&self, key: &str) -> bool {
        self.key.eq_ignore_ascii_case(key)
    }
}

#[cfg(test)]
impl InstalledApp {
    /// 测试用的一条登记，键名和名称一样
    pub(crate) fn sample(name: &str, version: &str) -> InstalledApp {
        InstalledApp {
            id: format!(r"HKLM\{name}"),
            key: name.into(),
            name: name.into(),
            version: version.into(),
            ..InstalledApp::default()
        }
    }
}

/// 注册表里的一项
trait Values {
    fn text(&self, name: &str) -> Option<String>;
    fn number(&self, name: &str) -> Option<u32>;
}

/// 按登记的内容整理；不该显示的返回 None
fn describe(id: String, key: &str, values: &dyn Values) -> Option<InstalledApp> {
    let text = |name: &str| {
        values
            .text(name)
            .map(|value| expand(value.trim()))
            .filter(|value| !value.is_empty())
    };
    let on = |name: &str| values.number(name) == Some(1);
    let name = text("DisplayName")?;
    // 系统组件、某个软件的补丁、Windows 更新
    let kb = |text: &str| {
        text.strip_prefix("KB")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    };
    if on("SystemComponent")
        || text("ParentKeyName").is_some()
        || text("ReleaseType").is_some_and(|kind| kind.contains("Update") || kind == "Hotfix")
        || kb(&name)
        || kb(key)
    {
        return None;
    }
    let msi = on("WindowsInstaller") && is_guid(key);
    let uninstall = text("UninstallString").unwrap_or_default();
    let modify = text("ModifyPath").unwrap_or_default();
    let folder = text("InstallLocation").and_then(|place| clean_folder(&place));
    if !msi && uninstall.is_empty() && folder.is_none() {
        return None;
    }
    Some(InstalledApp {
        key: key.to_owned(),
        name,
        version: text("DisplayVersion").unwrap_or_default(),
        publisher: text("Publisher").unwrap_or_default(),
        bytes: values
            .number("EstimatedSize")
            .filter(|kb| *kb > 0)
            .map(|kb| u64::from(kb) * 1024),
        installed_on: text("InstallDate").and_then(|date| parse_date(&date)),
        folder,
        icon: text("DisplayIcon").unwrap_or_default(),
        msi,
        link: text("URLInfoAbout")
            .or_else(|| text("HelpLink"))
            .filter(|link| link.starts_with("http://") || link.starts_with("https://"))
            .unwrap_or_default(),
        can_uninstall: !on("NoRemove") && (msi || !uninstall.is_empty()),
        can_modify: !on("NoModify") && (msi || !modify.is_empty()),
        uninstall,
        modify,
        id,
    })
}

/// `{8 位-4-4-4-12}`
fn is_guid(text: &str) -> bool {
    text.len() == 38
        && text.starts_with('{')
        && text.ends_with('}')
        && text[1..37].chars().enumerate().all(|(at, c)| {
            if matches!(at, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

/// 20260814 → (2026, 8, 14)
fn parse_date(text: &str) -> Option<(i32, u8, u8)> {
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = text[..4].parse().ok()?;
    let (month, day) = (text[4..6].parse().ok()?, text[6..].parse().ok()?);
    ((1990..2200).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day))
        .then_some((year, month, day))
}

/// 有的登记时带引号、结尾带斜杠
fn clean_folder(text: &str) -> Option<PathBuf> {
    let text = text.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    let path = PathBuf::from(text);
    (path.is_absolute() && depth(&path) > 0).then_some(path)
}

fn depth(path: &Path) -> usize {
    path.components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .count()
}

/// 展开 `%ProgramFiles%` 这样的环境变量；不认识的原样留着
fn expand(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        let (before, after) = (&rest[..start], &rest[start + 1..]);
        out.push_str(before);
        match after
            .find('%')
            .map(|end| (&after[..end], &after[end + 1..]))
        {
            Some((name, tail)) if !name.is_empty() => {
                match std::env::var(name) {
                    Ok(value) => out.push_str(&value),
                    Err(_) => out.push_str(&format!("%{name}%")),
                }
                rest = tail;
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// 列出已安装的软件，按名称排序
pub fn list() -> Vec<InstalledApp> {
    let mut apps: Vec<InstalledApp> = Vec::new();
    for root in UNINSTALL {
        for key in registry::children(root) {
            let id = format!("{root}\\{key}");
            let Some(values) = registry::open(&id) else {
                continue;
            };
            let Some(app) = describe(id, &key, &values) else {
                continue;
            };
            // 有的软件在两处都登记
            let same = |other: &InstalledApp| {
                other.name == app.name
                    && other.version == app.version
                    && other.uninstall.eq_ignore_ascii_case(&app.uninstall)
            };
            if !apps.iter().any(same) {
                apps.push(app);
            }
        }
    }
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps
}

/// 还登记着
pub fn is_registered(app: &InstalledApp) -> bool {
    registry::open(&app.id).is_some()
}

/// 它的图标文件（ICO）；没有登记图标时看安装文件夹里的主程序
pub fn icon(app: &InstalledApp) -> Option<Vec<u8>> {
    let (path, index) = icon_place(&app.icon);
    let registered = (!path.as_os_str().is_empty())
        .then(|| lr_core::exe_icon::extract(&path, index))
        .flatten();
    registered.or_else(|| lr_core::exe_icon::extract(&main_program(app)?, 0))
}

/// `"C:\…\app.exe",-101` → (路径, 第几个)
fn icon_place(text: &str) -> (PathBuf, i32) {
    let text = text.trim();
    let split = text
        .rsplit_once(',')
        .and_then(|(path, index)| Some((path, index.trim().parse().ok()?)));
    let (path, index) = split.unwrap_or((text, 0));
    (PathBuf::from(path.trim().trim_matches('"')), index)
}

/// 安装文件夹里最大的程序，不算卸载、更新一类的辅助程序
fn main_program(app: &InstalledApp) -> Option<PathBuf> {
    const HELPERS: [&str; 7] = [
        "unins", "update", "setup", "crash", "helper", "report", "service",
    ];
    std::fs::read_dir(app.folder.as_ref()?)
        .ok()?
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            name.ends_with(".exe") && !HELPERS.iter().any(|helper| name.contains(helper))
        })
        .max_by_key(|entry| entry.metadata().map_or(0, |metadata| metadata.len()))
        .map(|entry| entry.path())
}

// ───────────────────────────── 卸载、修改 ─────────────────────────────

/// 要运行的程序，和后面原样传过去的参数
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    program: PathBuf,
    tail: String,
}

/// 卸载要运行什么
pub fn uninstall_command(app: &InstalledApp) -> Option<Launch> {
    if app.msi {
        return Some(msiexec("/X", &app.key));
    }
    split_command(&app.uninstall, &|path| path.is_file())
}

/// 修改要运行什么
pub fn modify_command(app: &InstalledApp) -> Option<Launch> {
    if app.msi {
        return Some(msiexec("/I", &app.key));
    }
    split_command(&app.modify, &|path| path.is_file())
}

fn msiexec(switch: &str, product: &str) -> Launch {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Launch {
        program: PathBuf::from(root).join("System32").join("msiexec.exe"),
        tail: format!("{switch}{product}"),
    }
}

/// 把登记的命令拆成程序和参数。很多软件的路径里有空格却没加引号，
/// 像 `C:\Program Files\App\uninst.exe /S`：从左往右找第一个真的存在的程序
fn split_command(text: &str, exists: &dyn Fn(&Path) -> bool) -> Option<Launch> {
    let text = text.trim();
    let launch = |program: &str, tail: &str| Launch {
        program: PathBuf::from(program),
        tail: tail.trim().to_owned(),
    };
    if let Some(rest) = text.strip_prefix('"') {
        let (program, tail) = rest.split_once('"')?;
        return (!program.trim().is_empty()).then(|| launch(program, tail));
    }
    let lower = text.to_ascii_lowercase();
    let ends: Vec<usize> = lower
        .match_indices(".exe")
        .map(|(at, found)| at + found.len())
        .filter(|end| text[*end..].is_empty() || text[*end..].starts_with([' ', '\t']))
        .collect();
    let end = ends
        .iter()
        .find(|end| exists(Path::new(&text[..**end])))
        .or(ends.first())
        .copied()
        // 没写扩展名的：`msiexec /x{…}`
        .or_else(|| text.find(' ').or((!text.is_empty()).then_some(text.len())))?;
    Some(launch(&text[..end], &text[end..]))
}

/// 运行软件自己的程序，等它和它启动的程序都结束
pub fn run(launch: &Launch, stop: &dyn Fn() -> bool) -> Result<(), String> {
    log::info!("[APPS] 运行 {} {}", launch.program.display(), launch.tail);
    let mut process = lr_core::command::new_command(&launch.program);
    if !launch.tail.is_empty() {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            process.raw_arg(&launch.tail);
        }
        #[cfg(not(windows))]
        process.arg(&launch.tail);
    }
    let mut child = process.spawn().map_err(|error| {
        log::warn!("[APPS] 无法启动 {}: {error}", launch.program.display());
        crate::tr!("无法启动此软件的卸载程序，文件可能已丢失。")
    })?;
    lr_core::auto_install::wait_for_family(child.id(), stop);
    // 已经结束的收一下，不留僵尸进程；还没结束的不管它
    let _ = child.try_wait();
    Ok(())
}

// ───────────────────────────── 残留 ─────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceKind {
    Folder,
    Shortcut,
    /// 注册表里的一整项
    Key,
    /// 注册表里的一个值（开机启动）
    Value,
    Service,
}

/// 一处残留
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub kind: TraceKind,
    /// 文件或注册表的位置
    pub path: String,
    /// `Value` 是值的名字，`Service` 是服务的名字
    name: String,
    pub bytes: u64,
    /// 可能有用户自己的设置和数据：默认不勾选
    pub personal: bool,
}

/// 哪些文件夹不能删
struct Guard {
    /// 这些和它们的上级都不能删
    kept: Vec<PathBuf>,
    /// 这些里面的一律不能删
    sealed: Vec<PathBuf>,
}

/// `inner` 就是 `outer`，或者在它里面（不分大小写）
fn within(inner: &Path, outer: &Path) -> bool {
    let fold = |path: &Path| {
        let text = path.to_string_lossy().to_lowercase().replace('/', "\\");
        format!("{}\\", text.trim_end_matches('\\'))
    };
    fold(inner).starts_with(&fold(outer))
}

impl Guard {
    fn new(others: &[&InstalledApp]) -> Guard {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let mut kept: Vec<PathBuf> = [
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramW6432",
            "CommonProgramFiles",
            "CommonProgramFiles(x86)",
            "ProgramData",
            "PUBLIC",
            "APPDATA",
            "LOCALAPPDATA",
            "OneDrive",
            "TEMP",
        ]
        .iter()
        .filter_map(|name| var(name))
        .collect();
        if let Some(profile) = var("USERPROFILE") {
            for folder in [
                "Desktop",
                "Documents",
                "Downloads",
                "Pictures",
                "Music",
                "Videos",
                "Saved Games",
                r"AppData\LocalLow",
                r"AppData\Local\Programs",
                r"AppData\Local\Microsoft",
                r"AppData\Roaming\Microsoft",
            ] {
                kept.push(profile.join(folder));
            }
        }
        if let Some(data) = var("ProgramData") {
            kept.push(data.join("Microsoft"));
        }
        // 很多软件没有登记安装位置，要看它的卸载程序在哪里
        kept.extend(others.iter().filter_map(|app| app_folder(app)));
        let sealed = var("SystemRoot")
            .into_iter()
            .chain([crate::utils::path::get_exe_dir()])
            .collect();
        Guard { kept, sealed }
    }

    /// 可以整个删掉
    fn allows(&self, folder: &Path) -> bool {
        folder.is_absolute()
            && depth(folder) > 0
            && !is_shelf(folder)
            && !folder
                .components()
                .any(|part| matches!(part, Component::ParentDir))
            && !self.kept.iter().any(|kept| within(kept, folder))
            && !self
                .sealed
                .iter()
                .any(|sealed| within(folder, sealed) || within(sealed, folder))
    }
}

/// 见 [`SHELVES`]
fn is_shelf(folder: &Path) -> bool {
    let name = folder.file_name().map(|name| name.to_string_lossy());
    depth(folder) == 1 && name.is_some_and(|name| SHELVES.contains(&name.to_lowercase().as_str()))
}

/// 软件的名字去掉版本号、位数、括号里的说明：“7-Zip 25.01 (x64)” → “7-Zip”
fn plain_name(name: &str) -> String {
    let mut out = String::new();
    let mut inside = 0;
    for c in name.chars() {
        match c {
            '(' | '（' | '[' => inside += 1,
            ')' | '）' | ']' => inside -= 1,
            c if inside <= 0 => out.push(c),
            _ => {}
        }
    }
    let is_version = |word: &str| {
        let word = word.trim_start_matches(['v', 'V']);
        word.starts_with(|c: char| c.is_ascii_digit())
            && word.chars().all(|c| c.is_ascii_digit() || c == '.')
    };
    let mut words: Vec<&str> = out.split_whitespace().collect();
    while words.len() > 1 {
        let last = words[words.len() - 1].to_lowercase();
        let extra = ["x64", "x86", "64-bit", "32-bit", "version", "版本", "-"];
        if is_version(&last) || extra.contains(&last.as_str()) {
            words.pop();
        } else {
            break;
        }
    }
    words.join(" ")
}

/// 名字够不够特别，可以拿去找同名的文件夹
fn telling(name: &str) -> bool {
    name.chars().count() >= 3
        && !name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
        && !VAGUE.iter().any(|word| name.eq_ignore_ascii_case(word))
}

/// 找出这个软件留下的东西。`all` 是现在装着的全部软件，它们的文件夹不能动
pub fn traces(app: &InstalledApp, all: &[InstalledApp], cancel: &AtomicBool) -> Vec<Trace> {
    let others: Vec<&InstalledApp> = all.iter().filter(|other| other.id != app.id).collect();
    let guard = Guard::new(&others);
    let mut found: Vec<Trace> = Vec::new();
    let add = |found: &mut Vec<Trace>, kind, path: String, name: &str, personal| {
        let known = |t: &Trace| t.path.eq_ignore_ascii_case(&path) && t.name == name;
        if !found.iter().any(known) {
            found.push(Trace {
                kind,
                path,
                name: name.to_owned(),
                bytes: 0,
                personal,
            });
        }
    };
    let folder = app_folder(app).filter(|folder| guard.allows(folder));
    if let Some(folder) = folder.as_ref().filter(|folder| folder.is_dir()) {
        let path = folder.display().to_string();
        add(&mut found, TraceKind::Folder, path, "", false);
    }
    // 名字：软件名，和安装文件夹的名字
    let mut names = vec![plain_name(&app.name)];
    if let Some(leaf) = folder.as_ref().and_then(|folder| folder.file_name()) {
        names.push(leaf.to_string_lossy().into_owned());
    }
    // 还装着同名的另一个版本（Python 3.9 和 3.14）：同名的文件夹、注册表项是共用的，不算它留下的
    let shared = |name: &str| {
        others
            .iter()
            .any(|other| plain_name(&other.name).eq_ignore_ascii_case(name))
    };
    names.retain(|name| telling(name) && !shared(name));
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    let company = plain_name(&app.publisher);
    // 各处同名的文件夹，或者“公司\软件”
    for (variable, personal) in [
        ("ProgramFiles", false),
        ("ProgramFiles(x86)", false),
        ("ProgramData", true),
        ("APPDATA", true),
        ("LOCALAPPDATA", true),
    ] {
        let Some(root) = std::env::var_os(variable).map(PathBuf::from) else {
            continue;
        };
        for name in &names {
            let mut places = vec![root.join(name)];
            if !company.is_empty() {
                places.push(root.join(&company).join(name));
            }
            if variable == "LOCALAPPDATA" {
                places.push(root.join("Programs").join(name));
            }
            for place in places {
                if place.is_dir() && guard.allows(&place) {
                    let path = place.display().to_string();
                    add(&mut found, TraceKind::Folder, path, "", personal);
                }
            }
        }
    }
    for path in shortcuts(&names, folder.as_deref()) {
        let path = path.display().to_string();
        add(&mut found, TraceKind::Shortcut, path, "", false);
    }
    if is_registered(app) {
        add(&mut found, TraceKind::Key, app.id.clone(), "", false);
    }
    for root in [
        r"HKLM\SOFTWARE",
        r"HKLM\SOFTWARE\WOW6432Node",
        r"HKCU\SOFTWARE",
    ] {
        for name in &names {
            let own = format!(r"{root}\{name}");
            let under = format!(r"{root}\{company}\{name}");
            let company = (!company.is_empty()).then_some(under);
            for path in [Some(own), company].into_iter().flatten() {
                if registry::open(&path).is_some() {
                    let personal = root.starts_with("HKCU");
                    add(&mut found, TraceKind::Key, path, "", personal);
                }
            }
        }
    }
    if let Some(folder) = &folder {
        for (kind, path, name) in registry::pointing_into(folder) {
            add(&mut found, kind, path, &name, false);
        }
    }
    for trace in &mut found {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if trace.kind == TraceKind::Folder {
            let filter = lr_core::safe_tree::TreeFilter::default();
            trace.bytes =
                lr_core::safe_tree::measure(Path::new(&trace.path), &filter, cancel).bytes;
        }
    }
    found
}

/// 装在哪里：登记的安装位置；没登记时看卸载程序、图标在哪个文件夹
fn app_folder(app: &InstalledApp) -> Option<PathBuf> {
    if let Some(folder) = &app.folder {
        return Some(folder.clone());
    }
    let program = split_command(&app.uninstall, &|path| path.is_file())
        .filter(|_| !app.msi)
        .map(|launch| launch.program);
    program
        .into_iter()
        .chain([icon_place(&app.icon).0])
        .filter(|path| path.is_absolute())
        .find_map(|path| path.parent().map(Path::to_path_buf))
        // 直接放在盘符下面的不算
        .filter(|folder| depth(folder) > 0)
}

/// 开始菜单和桌面上，名字相同或者指向 `folder` 的快捷方式
fn shortcuts(names: &[String], folder: Option<&Path>) -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let menu = r"Microsoft\Windows\Start Menu\Programs";
    let roots = [
        var("ProgramData").map(|root| root.join(menu)),
        var("APPDATA").map(|root| root.join(menu)),
        var("PUBLIC").map(|root| root.join("Desktop")),
        var("USERPROFILE").map(|root| root.join("Desktop")),
    ];
    let mut found = Vec::new();
    for root in roots.into_iter().flatten() {
        let mut stack = vec![(root, 0)];
        while let Some((at, level)) = stack.pop() {
            for entry in std::fs::read_dir(&at).into_iter().flatten().flatten() {
                let path = entry.path();
                let stem = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let named = names.iter().any(|name| name.eq_ignore_ascii_case(&stem));
                let is_link = path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"));
                if is_link {
                    let points = folder.is_some_and(|folder| {
                        std::fs::read(&path).is_ok_and(|bytes| mentions(&bytes, folder))
                    });
                    if named || points {
                        found.push(path);
                    }
                } else if level < 2 && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    stack.push((path, level + 1));
                }
            }
        }
    }
    found
}

/// 快捷方式文件里有没有这个文件夹：单字节和 UTF-16 两种写法都看，英文字母不分大小写
fn mentions(link: &[u8], folder: &Path) -> bool {
    let text = format!("{}\\", folder.to_string_lossy().trim_end_matches('\\'));
    let wide: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let contains = |needle: &[u8]| {
        !needle.is_empty()
            && link
                .windows(needle.len())
                .any(|part| part.eq_ignore_ascii_case(needle))
    };
    contains(&wide) || (text.is_ascii() && contains(text.as_bytes()))
}

/// 删除选中的残留；`progress` 收到正在删第几个。返回没删掉的
pub fn remove(
    picked: &[Trace],
    backup: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(usize, &Trace),
) -> Vec<Trace> {
    let mut left = Vec::new();
    // 先停服务，再删文件，最后动注册表：中途失败时登记还在，可以再来一次
    let order = |trace: &Trace| match trace.kind {
        TraceKind::Service => 0,
        TraceKind::Value => 1,
        TraceKind::Shortcut => 2,
        TraceKind::Folder => 3,
        TraceKind::Key => 4,
    };
    let mut sorted: Vec<&Trace> = picked.iter().collect();
    sorted.sort_by_key(|trace| order(trace));
    for (at, trace) in sorted.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            left.push(trace.clone());
            continue;
        }
        progress(at, trace);
        let result = match trace.kind {
            TraceKind::Folder | TraceKind::Shortcut => {
                super::disk_cleanup::move_to_recycle_bin(Path::new(&trace.path))
            }
            TraceKind::Key => registry::export(&trace.path, backup, at)
                .and_then(|()| registry::delete_key(&trace.path)),
            TraceKind::Value => registry::delete_value(&trace.path, &trace.name),
            TraceKind::Service => remove_service(&trace.name),
        };
        match result {
            Ok(()) => log::info!("[APPS] 已删除 {:?} {}", trace.kind, trace.path),
            Err(error) => {
                log::warn!("[APPS] 没能删除 {:?} {}: {error}", trace.kind, trace.path);
                left.push(trace.clone());
            }
        }
    }
    left
}

fn remove_service(name: &str) -> Result<(), String> {
    let sc = |verb: &str| {
        lr_core::command::new_command("sc.exe")
            .arg(verb)
            .arg(name)
            .status()
            .map_err(|error| error.to_string())
    };
    // 没在运行时停止会报错，不影响删除
    sc("stop")?;
    let status = sc("delete")?;
    // 1072：已经标记为删除，重启后消失
    if status.success() || status.code() == Some(1072) {
        Ok(())
    } else {
        Err(format!("sc delete 返回 {:?}", status.code()))
    }
}

#[cfg(windows)]
mod registry {
    use super::{within, TraceKind, Values};
    use std::path::Path;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE};
    use winreg::RegKey;

    fn split(path: &str) -> Option<(RegKey, &str)> {
        let (root, rest) = path.split_once('\\')?;
        let root = match root {
            "HKLM" => HKEY_LOCAL_MACHINE,
            "HKCU" => HKEY_CURRENT_USER,
            _ => return None,
        };
        Some((RegKey::predef(root), rest))
    }

    pub struct Key(RegKey);

    pub fn open(path: &str) -> Option<Key> {
        let (root, rest) = split(path)?;
        root.open_subkey_with_flags(rest, KEY_READ).ok().map(Key)
    }

    pub fn children(path: &str) -> Vec<String> {
        open(path).map_or_else(Vec::new, |key| key.0.enum_keys().flatten().collect())
    }

    impl Values for Key {
        fn text(&self, name: &str) -> Option<String> {
            self.0.get_value::<String, _>(name).ok()
        }
        fn number(&self, name: &str) -> Option<u32> {
            self.0.get_value::<u32, _>(name).ok()
        }
    }

    /// 命令行里程序的位置在不在 `folder` 里
    fn runs_from(command: &str, folder: &Path) -> bool {
        let command = super::expand(command.trim());
        let command = command.trim_start_matches(r"\??\").trim_start_matches('"');
        within(
            Path::new(command.split('"').next().unwrap_or_default()),
            folder,
        )
    }

    /// 开机启动、App Paths、服务里指向 `folder` 的：(种类, 位置, 名字)
    pub fn pointing_into(folder: &Path) -> Vec<(TraceKind, String, String)> {
        let mut found = Vec::new();
        for path in [
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        ] {
            let Some(key) = open(path) else { continue };
            for (name, _) in key.0.enum_values().flatten() {
                if key.text(&name).is_some_and(|text| runs_from(&text, folder)) {
                    found.push((TraceKind::Value, path.to_owned(), name));
                }
            }
        }
        for root in [
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths",
            r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
        ] {
            for name in children(root) {
                let path = format!(r"{root}\{name}");
                let target = open(&path).and_then(|key| key.text(""));
                if target.is_some_and(|text| runs_from(&text, folder)) {
                    found.push((TraceKind::Key, path, String::new()));
                }
            }
        }
        let root = r"HKLM\SYSTEM\CurrentControlSet\Services";
        for name in children(root) {
            let path = format!(r"{root}\{name}");
            let program = open(&path).and_then(|key| key.text("ImagePath"));
            if program.is_some_and(|text| runs_from(&text, folder)) {
                found.push((TraceKind::Service, path, name));
            }
        }
        found
    }

    /// 删之前导出一份，双击就能还原
    pub fn export(path: &str, backup: &Path, number: usize) -> Result<(), String> {
        std::fs::create_dir_all(backup).map_err(|error| error.to_string())?;
        let file = backup.join(format!("{:02}.reg", number + 1));
        let status = lr_core::command::new_command("reg.exe")
            .arg("export")
            .arg(path)
            .arg(&file)
            .arg("/y")
            .status()
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("reg export 返回 {:?}", status.code()))
        }
    }

    pub fn delete_key(path: &str) -> Result<(), String> {
        let (root, rest) = split(path).ok_or("无效的位置")?;
        root.delete_subkey_all(rest)
            .map_err(|error| error.to_string())
    }

    pub fn delete_value(path: &str, name: &str) -> Result<(), String> {
        let (root, rest) = split(path).ok_or("无效的位置")?;
        root.open_subkey_with_flags(rest, KEY_SET_VALUE)
            .and_then(|key| key.delete_value(name))
            .map_err(|error| error.to_string())
    }
}

#[cfg(not(windows))]
mod registry {
    use super::{TraceKind, Values};
    use std::path::Path;

    pub struct Key;

    impl Values for Key {
        fn text(&self, _: &str) -> Option<String> {
            None
        }
        fn number(&self, _: &str) -> Option<u32> {
            None
        }
    }

    pub fn open(_: &str) -> Option<Key> {
        None
    }
    pub fn children(_: &str) -> Vec<String> {
        Vec::new()
    }
    pub fn pointing_into(_: &Path) -> Vec<(TraceKind, String, String)> {
        Vec::new()
    }
    pub fn export(_: &str, _: &Path, _: usize) -> Result<(), String> {
        Err("unsupported".into())
    }
    pub fn delete_key(_: &str) -> Result<(), String> {
        Err("unsupported".into())
    }
    pub fn delete_value(_: &str, _: &str) -> Result<(), String> {
        Err("unsupported".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Fake(HashMap<&'static str, &'static str>);

    impl Values for Fake {
        fn text(&self, name: &str) -> Option<String> {
            self.0.get(name).map(|value| (*value).to_owned())
        }
        fn number(&self, name: &str) -> Option<u32> {
            self.0.get(name)?.parse().ok()
        }
    }

    fn entry(key: &str, values: &[(&'static str, &'static str)]) -> Option<InstalledApp> {
        describe(
            format!(r"HKLM\…\{key}"),
            key,
            &Fake(values.iter().copied().collect()),
        )
    }

    const GUID: &str = "{23170F69-40C1-2702-2601-000001000000}";

    #[test]
    fn only_real_programs_are_listed() {
        let app = entry(
            "7-Zip",
            &[
                ("DisplayName", "7-Zip 26.01 (x64)"),
                ("DisplayVersion", "26.01"),
                (
                    "UninstallString",
                    r#""C:\Program Files\7-Zip\Uninstall.exe""#,
                ),
                ("EstimatedSize", "5800"),
                ("InstallDate", "20260814"),
                ("NoModify", "1"),
                ("ModifyPath", "x.exe"),
                ("URLInfoAbout", "javascript:alert(1)"),
            ],
        )
        .unwrap();
        assert_eq!(app.bytes, Some(5800 * 1024));
        assert_eq!(app.installed_on, Some((2026, 8, 14)));
        assert!(app.can_uninstall && !app.can_modify && app.link.is_empty());
        // 系统组件、补丁、没有名字的、什么都没登记的
        let name = ("DisplayName", "A");
        let run = ("UninstallString", "a.exe");
        assert_eq!(entry("a", &[name, run, ("SystemComponent", "1")]), None);
        assert_eq!(entry("a", &[name, run, ("ParentKeyName", "b")]), None);
        assert_eq!(entry("KB5012170", &[name, run]), None);
        assert_eq!(entry("a", &[run]), None);
        assert_eq!(entry("a", &[name]), None);
        // MSI：不看登记的命令，用产品编号
        let app = entry(GUID, &[name, ("WindowsInstaller", "1")]).unwrap();
        assert!(app.can_uninstall && app.can_modify);
        assert_eq!(uninstall_command(&app).unwrap().tail, format!("/X{GUID}"));
        assert_eq!(modify_command(&app).unwrap().tail, format!("/I{GUID}"));
    }

    #[test]
    fn commands_with_unquoted_spaces_are_understood() {
        let real = Path::new(r"C:\Program Files\My App\uninst.exe");
        let split = |text: &str| {
            let launch = split_command(text, &|path| path == real).unwrap();
            (launch.program.display().to_string(), launch.tail)
        };
        let real = real.display().to_string();
        assert_eq!(
            split(r#""C:\Program Files\My App\uninst.exe" /S"#),
            (real.clone(), "/S".into())
        );
        assert_eq!(
            split(r"C:\Program Files\My App\uninst.exe /S /D=C:\x.exe"),
            (real.clone(), r"/S /D=C:\x.exe".into())
        );
        // 文件夹名里带 .exe 的
        assert_eq!(split(r"C:\a.exe b\run.exe -u").0, r"C:\a.exe");
        assert_eq!(
            split("MsiExec.exe /X{1}"),
            ("MsiExec.exe".into(), "/X{1}".into())
        );
        assert_eq!(split("msiexec /x{1}"), ("msiexec".into(), "/x{1}".into()));
        assert_eq!(split_command("  ", &|_| false), None);
    }

    #[test]
    fn names_lose_versions_but_stay_recognizable() {
        for (name, plain) in [
            ("7-Zip 26.01 (x64)", "7-Zip"),
            ("Mozilla Firefox (x64 zh-CN)", "Mozilla Firefox"),
            ("Git version 2.51.0", "Git"),
            ("微信 4.1.2", "微信"),
            ("Office 2021", "Office"),
            ("2345", "2345"),
        ] {
            assert_eq!(plain_name(name), plain, "{name}");
        }
        assert!(telling("7-Zip") && !telling("Microsoft") && !telling("QQ") && !telling(r"a\b"));
    }

    #[test]
    fn icons_are_located() {
        assert_eq!(
            icon_place(r#""C:\A\a.exe",-101"#),
            (r"C:\A\a.exe".into(), -101)
        );
        assert_eq!(icon_place(r"C:\A\a,b.ico"), (r"C:\A\a,b.ico".into(), 0));
    }

    /// 系统目录、用户目录、装着别的软件的文件夹，登记成“安装位置”也不能删
    #[cfg(windows)]
    #[test]
    fn shared_folders_are_never_removed() {
        let other = InstalledApp {
            folder: Some(r"D:\Software\Other".into()),
            ..InstalledApp::default()
        };
        let guard = Guard {
            kept: vec![
                r"C:\Program Files".into(),
                r"C:\Users\me\Documents".into(),
                other.folder.clone().unwrap(),
            ],
            sealed: vec![r"C:\Windows".into()],
        };
        for folder in [
            r"C:\",
            r"C:\Program Files",
            r"c:\program files\",
            r"C:\Users",
            r"C:\Users\me",
            r"C:\Windows",
            r"C:\Windows\System32\App",
            r"D:\Software",
            r"D:\Software\Other",
            r"C:\Program Files\App\..",
            r"App",
            // 放各种软件的文件夹，没有别的软件登记在里面也不能删
            r"E:\Program Files",
            r"E:\Games",
            r"E:\软件",
        ] {
            assert!(!guard.allows(Path::new(folder)), "{folder}");
        }
        for folder in [
            r"C:\Program Files\App",
            r"D:\Software\App",
            r"D:\Contoso",
            r"C:\Program Files\Google\Chrome\Application",
        ] {
            assert!(guard.allows(Path::new(folder)), "{folder}");
        }
        // 名字开头相同的不是同一个文件夹
        assert!(!within(
            Path::new(r"C:\Program Files (x86)"),
            Path::new(r"C:\Program Files")
        ));
    }

    /// 没登记安装位置的软件，看它的卸载程序在哪里，照样护着
    #[cfg(windows)]
    #[test]
    fn apps_without_a_registered_folder_are_protected_too() {
        let other = InstalledApp {
            uninstall: r#""D:\Soft 1\Other\unins000.exe" /SILENT"#.into(),
            ..InstalledApp::default()
        };
        let guard = Guard::new(&[&other]);
        assert!(!guard.allows(Path::new(r"D:\Soft 1")));
        assert!(!guard.allows(Path::new(r"D:\Soft 1\Other")));
        assert!(guard.allows(Path::new(r"D:\Soft 1\Mine")));
    }

    #[test]
    fn shortcuts_are_matched_by_their_target() {
        let folder = Path::new(r"C:\Program Files\App");
        let wide =
            |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        assert!(mentions(br"xx c:\PROGRAM files\app\a.exe", folder));
        assert!(mentions(&wide(r"C:\Program Files\App\a.exe"), folder));
        // 另一个名字开头相同的文件夹
        assert!(!mentions(br"C:\Program Files\App2\a.exe", folder));
    }
}
