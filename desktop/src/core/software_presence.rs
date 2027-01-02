// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 目录里的软件在这台电脑上装着没有、是不是旧了：在线下载页按它显示“安装”“升级”还是“卸载”。
//!
//! 名称怎么对上见 `native_software_detection`。版本号的写法各家不同，比较时**说不准就当作最新的**：让用户升级一个
//! 已经是最新的软件，比漏掉一次更新更烦人。目录没写版本号的、两边写法对不上的，靠 [`Records`]：LetRecovery 装的时候
//! 记下装的是目录里的哪一份、装完登记成了什么版本，两样都没变就是最新的。
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::installed_apps::InstalledApp;
use super::native_software_detection::Aliases;
use crate::download::config::{OnlineSoftware, SoftwareCategory};

/// 版本号里的几段数字
fn segments(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse().ok())
        .collect()
}

/// 名称里写着的版本号（“7-Zip 26.01 (x64)” → 26.01），至少要有两段
fn shown_version(name: &str) -> Vec<u64> {
    name.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .map(|part| part.trim_matches('.'))
        .find(|part| part.contains('.'))
        .map(segments)
        .unwrap_or_default()
}

/// 装着的是哪一版：登记的版本号，没登记时看名称里写的
pub(crate) fn installed_version(name: &str, registered: &str) -> Vec<u64> {
    let (version, shown) = (segments(registered), shown_version(name));
    match (&shown[..], &version[..]) {
        (_, []) => shown,
        // Python 登记的第三段是“小版本 × 1000 + 发布阶段”，3.14.5 写成 3.14.5150.0；名称里的才是平常说的版本
        ([a, b, c, ..], [x, y, z, ..]) if (a, b) == (x, y) && z / 1000 == *c && z % 1000 >= 100 => {
            shown
        }
        _ => version,
    }
}

/// `new` 比 `old` 新。只比两边都有的几段
fn is_newer(new: &[u64], old: &[u64]) -> bool {
    // 第四段是 0 的多半是补上去的：3.10.2.0 就是 3.10.2
    fn plain(version: &[u64]) -> &[u64] {
        match version {
            [a @ .., 0] if version.len() == 4 => a,
            _ => version,
        }
    }
    let (new, old) = (plain(new), plain(old));
    let both = new.len().min(old.len());
    new[..both] > old[..both]
}

/// 目录里的某一份安装包
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Package {
    /// 目录没写版本号时为空
    version: String,
    /// 大小和日期：没有版本号时靠它看出换过安装包
    file: String,
}

impl Package {
    fn of(software: &OnlineSoftware) -> Package {
        Package {
            version: software.version.clone().unwrap_or_default(),
            file: format!("{} {}", software.file_size, software.update_date)
                .trim()
                .to_owned(),
        }
    }

    fn is_newer_than(&self, old: &Package) -> bool {
        if self.version.is_empty() || old.version.is_empty() {
            !self.file.is_empty() && !old.file.is_empty() && self.file != old.file
        } else {
            is_newer(&segments(&self.version), &segments(&old.version))
        }
    }
}

/// LetRecovery 装过的一个软件
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    package: Package,
    /// 装完以后登记的版本号；和现在的不同，说明它自己更新过，不能再拿 `package` 比新旧
    registered: String,
    /// 装在哪里：有的软件自己不登记位置
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<PathBuf>,
}

/// 软件标识 → 装的是哪一份
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Records(HashMap<String, Record>);

impl Records {
    /// 读不出来时当作没有记录
    pub fn load(path: &Path) -> Records {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, serde_json::to_vec(self)?)
    }
}

/// 记录放在哪里
pub fn records_path() -> PathBuf {
    crate::utils::path::get_exe_dir()
        .join("cache")
        .join("installed-software.json")
}

/// 装着的一个目录软件
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub app: InstalledApp,
    /// 目录里的比它新
    pub outdated: bool,
    /// 装在哪里；再装时沿用，不会装成两份
    pub folder: Option<PathBuf>,
}

/// 本机装着的是哪一个。键名对得上的最准；没有时看名称，登记了几个版本的取最新的
fn pick<'a>(software: &OnlineSoftware, apps: &'a [InstalledApp]) -> Option<&'a InstalledApp> {
    let aliases = Aliases::of(software);
    apps.iter()
        // 一样新的取前面的：先列的是给所有用户装的
        .rev()
        .filter(|app| is_same_product(software, app) || aliases.fit(&app.name, &app.version))
        .max_by_key(|app| {
            let version = installed_version(&app.name, &app.version);
            let same = is_same_product(software, app);
            (same, !is_per_user_edition(app), version)
        })
}

/// 键名和目录里写的一样。目录没写时都不算
fn is_same_product(software: &OnlineSoftware, app: &InstalledApp) -> bool {
    software
        .uninstall_key
        .as_deref()
        .is_some_and(|key| app.is_key(key))
}

/// 只装给当前用户的那一种（“Microsoft Visual Studio Code (User)”）。它和给所有用户装的是两份，可以并存，
/// 它自己会更新；目录里的是另一种，不能拿来升级它，也不能装进它的文件夹
fn is_per_user_edition(app: &InstalledApp) -> bool {
    app.name.to_lowercase().contains("(user)")
}

/// 登记成 `name`、版本 `version` 的，比目录里的旧
pub(crate) fn is_older(software: &OnlineSoftware, name: &str, version: &str) -> bool {
    let catalogue = segments(software.version.as_deref().unwrap_or_default());
    is_newer(&catalogue, &installed_version(name, version))
}

fn is_outdated(software: &OnlineSoftware, app: &InstalledApp, record: Option<&Record>) -> bool {
    if is_per_user_edition(app) {
        return false;
    }
    match record.filter(|record| record.registered == app.version) {
        Some(record) => Package::of(software).is_newer_than(&record.package),
        None => is_older(software, &app.name, &app.version),
    }
}

/// 目录里的软件，本机装着的：软件标识 → 是哪一个
pub fn find(
    categories: &[SoftwareCategory],
    apps: &[InstalledApp],
    records: &Records,
) -> HashMap<String, Found> {
    categories
        .iter()
        .flat_map(|category| category.items.iter())
        .filter_map(|software| {
            let app = pick(software, apps)?.clone();
            let record = records.0.get(&software.id);
            let found = Found {
                outdated: is_outdated(software, &app, record),
                folder: folder_of(software, &app, record),
                app,
            };
            Some((software.id.clone(), found))
        })
        .collect()
}

/// 软件登记的位置；没登记的用上次装的位置。装着的是上一代（微信 3.9 和 4.x 是两个产品）时不沿用：
/// 两代混在一个文件夹里，以后卸载旧的会连新的一起删掉
fn folder_of(
    software: &OnlineSoftware,
    app: &InstalledApp,
    record: Option<&Record>,
) -> Option<PathBuf> {
    let older_product = software.uninstall_key.is_some() && !is_same_product(software, app);
    if is_per_user_edition(app) || older_product {
        return None;
    }
    let recorded = || record.and_then(|record| record.folder.clone());
    let exists = |folder: &PathBuf| folder.is_absolute() && folder.is_dir();
    app.folder
        .clone()
        .filter(exists)
        .or_else(|| recorded().filter(exists))
}

/// 刚由 LetRecovery 装好 `software`（装到了 `folder`，None = 软件自己的默认位置）：记下来。
/// `apps` 是装完以后重新列出来的
pub fn remember(
    software: &OnlineSoftware,
    folder: Option<&Path>,
    apps: &[InstalledApp],
    path: &Path,
) {
    let Some(app) = pick(software, apps) else {
        // 有的软件不登记（绿色版），没有什么可记的
        log::info!("[SOFTWARE] {} 装好以后没有找到登记信息", software.id);
        return;
    };
    let mut records = Records::load(path);
    records.0.insert(
        software.id.clone(),
        Record {
            package: Package::of(software),
            registered: app.version.clone(),
            folder: folder.map(Path::to_path_buf),
        },
    );
    if let Err(error) = records.save(path) {
        log::warn!("[SOFTWARE] 无法记录已安装的版本: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn software(name: &str, version: &str) -> OnlineSoftware {
        OnlineSoftware {
            id: name.to_lowercase(),
            name: name.into(),
            version: (!version.is_empty()).then(|| version.into()),
            file_size: "10 MB".into(),
            update_date: "2026-12-01".into(),
            ..OnlineSoftware::default()
        }
    }

    fn app(name: &str, version: &str) -> InstalledApp {
        InstalledApp::sample(name, version)
    }

    /// 左边目录里的版本，右边登记的名称和版本（真实的写法）
    #[test]
    fn versions_are_compared_however_they_are_written() {
        for (catalogue, name, version, older) in [
            (
                "1.4.1.1028",
                "Everything 1.4.1.1026 (x64)",
                "1.4.1.1026",
                true,
            ),
            (
                "1.4.1.1028",
                "Everything 1.4.1.1028 (x64)",
                "1.4.1.1028",
                false,
            ),
            // 装着的更新：测试版，或者目录还没跟上
            (
                "1.4.1.1028",
                "Everything 1.5.0.1383a (x64)",
                "1.5.0.1383a",
                false,
            ),
            ("26.02", "7-Zip 26.01 (x64)", "26.01", true),
            ("26.02", "7-Zip 26.02 (x64 edition)", "26.02.00.0", false),
            // 段数不同：只比两边都有的
            ("9.9.38", "QQ", "9.9.38.55173", false),
            ("4.0.2", "Audacity 4.0", "4.0.2.263060742", false),
            ("17.6", "PostgreSQL 17", "17.6-1", false),
            ("8.1.5.251113001", "钉钉", "8.1.5-Release.251010002", true),
            ("9.8.6", "AnyDesk", "ad 9.8.5", true),
            // 第四段的 0 是补上去的，不是真的旧
            ("3.10.2.90612", "JetBrains Toolbox", "3.10.2.0", false),
            ("3.10.3.90700", "JetBrains Toolbox", "3.10.2.0", true),
            // Python 登记的第三段乘过 1000
            ("3.14.11", "Python 3.14.5 (64-bit)", "3.14.5150.0", true),
            ("3.14.5", "Python 3.14.5 (64-bit)", "3.14.5150.0", false),
            ("3.14.1", "Python 3.14.0 (64-bit)", "3.14.150.0", true),
            // 没登记版本号，名称里有
            ("2.9.3", "WinDirStat 2.7.0", "", true),
            // 说不准的不算旧
            ("", "Google Chrome", "143.0.1.2", false),
            ("143.0", "Google Chrome", "", false),
        ] {
            let software = software("x", catalogue);
            assert_eq!(
                is_older(&software, name, version),
                older,
                "{catalogue} ← {name} {version}"
            );
        }
    }

    #[test]
    fn the_newest_edition_for_all_users_is_picked() {
        let python = software("Python", "3.14.6");
        let apps = [
            app("Python 3.9.13 (64-bit)", "3.9.13150.0"),
            app("Python 3.14.6 (64-bit)", "3.14.6150.0"),
            app("Python Launcher", "3.14.6150.0"),
        ];
        assert_eq!(pick(&python, &apps).unwrap().name, apps[1].name);
        // 只给自己装的那一种会自己更新，也不是同一种安装包：不提示升级，也不装进它的文件夹
        let code = software("Visual Studio Code", "1.152.0");
        let user = app("Microsoft Visual Studio Code (User)", "1.151.1");
        let machine = app("Microsoft Visual Studio Code", "1.140.0");
        let both = [user.clone(), machine];
        assert_eq!(pick(&code, &both).unwrap().version, "1.140.0");
        assert!(!is_outdated(&code, &user, None));
        assert!(pick(&code, &[]).is_none());
    }

    /// 微信 3.9 和 4.x 名称一样，是两个产品：旧的提示升级，但不装进它的文件夹；两个都在时看新的
    #[test]
    fn the_next_generation_gets_its_own_folder() {
        let mut wechat = software("微信 Windows 版", "4.2.2");
        wechat.installed_names = vec!["微信".into()];
        wechat.uninstall_key = Some("Weixin".into());
        let here = std::env::temp_dir();
        let app = |key: &str, version: &str| {
            let mut app = app(key, version);
            app.name = "微信".into();
            app.folder = Some(here.clone());
            app
        };
        let (old, new) = (app("WeChat", "3.9.12.57"), app("weixin", "4.2.2.16"));
        let categories = vec![SoftwareCategory {
            id: "a".into(),
            name: String::new(),
            description: String::new(),
            items: vec![wechat.clone()],
        }];
        let found = |apps: &[InstalledApp]| {
            find(&categories, apps, &Records::default())
                .remove(&wechat.id)
                .unwrap()
        };
        let only_old = found(&[old.clone()]);
        assert!(only_old.outdated && only_old.folder.is_none());
        let both = found(&[old, new.clone()]);
        assert!(!both.outdated && both.app.version == new.version);
        assert_eq!(both.folder.as_deref(), Some(here.as_path()));
        // 名称完全对不上，键名对得上也认得出
        let mut renamed = new;
        renamed.name = "Weixin Desktop".into();
        assert!(!found(&[renamed]).outdated);
    }

    /// 目录没写版本号、两边写法对不上的，靠 LetRecovery 自己的记录
    #[test]
    fn what_letrecovery_installed_is_remembered() {
        let folder = std::env::temp_dir().join(format!("lr-presence-{}", std::process::id()));
        let path = folder.join("cache").join("installed.json");
        let mut steam = software("Steam", "");
        let apps = [app("Steam", "2.10.91.91")];
        let categories = |software: &OnlineSoftware| {
            vec![SoftwareCategory {
                id: "game".into(),
                name: String::new(),
                description: String::new(),
                items: vec![software.clone()],
            }]
        };
        let outdated = |software: &OnlineSoftware, apps: &[InstalledApp]| {
            find(&categories(software), apps, &Records::load(&path))["steam"].outdated
        };
        assert!(!outdated(&steam, &apps));
        remember(&steam, Some(&folder), &apps, &path);
        assert!(!outdated(&steam, &apps));
        // 安装包换过了，它自己又没更新过
        steam.update_date = "2026-12-20".into();
        assert!(outdated(&steam, &apps));
        // 它自己更新过了：记录不作数
        assert!(!outdated(&steam, &[app("Steam", "2.10.95.1")]));
        // 登记的版本号和目录里的不是一回事：装完就是最新的，目录出了新版才要升级
        let mut player = software("PotPlayer", "261021");
        let apps = [app("PotPlayer-64 bit", "26.10.21")];
        assert!(is_outdated(&player, &apps[0], None));
        remember(&player, None, &apps, &path);
        let records = Records::load(&path);
        let now =
            |software: &OnlineSoftware| is_outdated(software, &apps[0], records.0.get("potplayer"));
        assert!(!now(&player));
        player.version = Some("261122".into());
        assert!(now(&player));
        // 软件没登记安装位置时用记下的；文件夹没了就不用
        assert!(
            find(&categories(&steam), &[app("Steam", "1")], &records)["steam"]
                .folder
                .is_some()
        );
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(
            find(&categories(&steam), &[app("Steam", "1")], &records)["steam"]
                .folder
                .is_none()
        );
        // 坏了的记录当作没有
        assert_eq!(Records::load(&path), Records::default());
    }
}
