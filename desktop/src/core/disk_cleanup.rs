// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 清理 C 盘：有哪些项目、各占多少空间、怎么清理。
//!
//! 每一项只碰下面写明的目录；统计和删除都走 [`lr_core::safe_tree`]，不跟随联接，正在使用的文件跳过。
//! 默认勾选的（`recommended`）只有清掉也不影响使用、需要时会自动重新生成的内容；会丢东西或改变系统设置的
//! 项目不默认勾选，并且写明后果。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use lr_core::safe_tree::{self, TreeFilter, TreeUsage};

/// 临时文件夹里一天以内的文件可能还在用
const TEMP_AGE: Duration = Duration::from_secs(24 * 3600);
/// 系统日志留一周，方便排查刚出的问题
const LOG_AGE: Duration = Duration::from_secs(7 * 24 * 3600);

/// 一个用户的几个目录
#[derive(Clone, Debug)]
pub struct Profile {
    pub home: PathBuf,
    pub local: PathBuf,
    pub roaming: PathBuf,
}

/// 清理要用到的目录
#[derive(Clone, Debug)]
pub struct CleanupEnv {
    /// 系统盘根目录，如 `C:\`
    pub drive: PathBuf,
    pub windows: PathBuf,
    pub program_data: PathBuf,
    pub profiles: Vec<Profile>,
}

impl CleanupEnv {
    /// 当前运行的 Windows
    pub fn current() -> Result<CleanupEnv, String> {
        let letter = lr_core::windows_storage::current_windows_drive_letter()
            .map_err(|error| error.to_string())?;
        let drive = PathBuf::from(format!("{letter}:\\"));
        let windows = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| drive.join("Windows"));
        let program_data = std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| drive.join("ProgramData"));
        let users = std::env::var_os("PUBLIC")
            .map(PathBuf::from)
            .and_then(|public| public.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| drive.join("Users"));
        Ok(CleanupEnv {
            profiles: profiles_in(&users),
            drive,
            windows,
            program_data,
        })
    }
}

/// `C:\Users` 下真正的用户目录（联接、公用目录、模板目录除外）
fn profiles_in(users: &Path) -> Vec<Profile> {
    let Ok(entries) = std::fs::read_dir(users) else {
        return Vec::new();
    };
    let mut profiles: Vec<Profile> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            !matches!(
                name.as_str(),
                "public" | "default" | "default user" | "all users" | "defaultapppool"
            )
        })
        .map(|entry| {
            let home = entry.path();
            Profile {
                local: home.join("AppData").join("Local"),
                roaming: home.join("AppData").join("Roaming"),
                home,
            }
        })
        .filter(|profile| profile.local.is_dir())
        .collect();
    profiles.sort_by(|a, b| a.home.cmp(&b.home));
    profiles
}

/// 要清理的一棵目录树
#[derive(Clone, Debug)]
struct Target {
    path: PathBuf,
    filter: TreeFilter,
    remove_root: bool,
}

impl Target {
    /// 清空目录，目录本身留着
    fn contents(path: PathBuf) -> Target {
        Target {
            path,
            filter: TreeFilter::default(),
            remove_root: false,
        }
    }
    /// 整个目录都不要了
    fn whole(path: PathBuf) -> Target {
        Target {
            remove_root: true,
            ..Target::contents(path)
        }
    }
    /// 只清理早于 `age` 的文件
    fn older(path: PathBuf, now: SystemTime, age: Duration) -> Target {
        Target {
            filter: TreeFilter {
                older_than: now.checked_sub(age),
                ..TreeFilter::default()
            },
            ..Target::contents(path)
        }
    }
    /// 只清理这一层里名字符合的文件
    fn files(path: PathBuf, matches: fn(&str) -> bool) -> Target {
        Target {
            filter: TreeFilter {
                file_name: Some(matches),
                top_level_only: true,
                ..TreeFilter::default()
            },
            ..Target::contents(path)
        }
    }
}

type Targets = fn(&CleanupEnv, SystemTime) -> Vec<Target>;

#[derive(Clone, Copy)]
enum Work {
    Trees(Targets),
    /// 先停掉 Windows 更新相关的服务，清完再恢复
    UpdateTrees(Targets),
    RecycleBin,
    Hibernation,
    ComponentStore,
    CompactOs,
}

/// 分组（原文，翻译键）
pub const GROUPS: [&str; 3] = ["推荐清理", "按需清理", "深度清理"];

/// 一个清理项目
pub struct Category {
    pub key: &'static str,
    pub group: usize,
    /// Segoe Fluent Icons 码位
    pub icon: char,
    pub label: &'static str,
    pub detail: &'static str,
    /// 清理后有什么影响；没有就留空
    pub warning: &'static str,
    pub recommended: bool,
    work: Work,
}

pub const CATEGORIES: &[Category] = &[
    Category {
        key: "user_temp",
        group: 0,
        icon: '\u{E8B7}',
        label: "临时文件",
        detail: "程序产生的临时文件，仅清理一天以前的",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, now| {
            env.profiles
                .iter()
                .map(|p| Target::older(p.local.join("Temp"), now, TEMP_AGE))
                .collect()
        }),
    },
    Category {
        key: "windows_temp",
        group: 0,
        icon: '\u{E770}',
        label: "Windows 临时文件",
        detail: "系统和安装程序产生的临时文件，仅清理一天以前的",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, now| {
            vec![
                Target::older(env.windows.join("Temp"), now, TEMP_AGE),
                Target::older(env.windows.join("SystemTemp"), now, TEMP_AGE),
            ]
        }),
    },
    Category {
        key: "update_cache",
        group: 0,
        icon: '\u{E895}',
        label: "Windows 更新缓存",
        detail: "已安装更新的安装包，需要时会重新下载",
        warning: "",
        recommended: true,
        work: Work::UpdateTrees(|env, _| {
            let distribution = env.windows.join("SoftwareDistribution");
            vec![
                Target::contents(distribution.join("Download")),
                Target::contents(distribution.join("DeliveryOptimization")),
                Target::contents(
                    env.windows
                        .join("ServiceProfiles")
                        .join("NetworkService")
                        .join("AppData")
                        .join("Local")
                        .join("Microsoft")
                        .join("Windows")
                        .join("DeliveryOptimization")
                        .join("Cache"),
                ),
            ]
        }),
    },
    Category {
        key: "browser_cache",
        group: 0,
        icon: '\u{E774}',
        label: "浏览器缓存",
        detail: "网页图片等缓存，不影响书签、密码和登录状态",
        warning: "",
        recommended: true,
        work: Work::Trees(browser_targets),
    },
    Category {
        key: "thumbnails",
        group: 0,
        icon: '\u{E91B}',
        label: "缩略图缓存",
        detail: "文件夹中的图片预览，打开文件夹时会重新生成",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, _| {
            env.profiles
                .iter()
                .map(|p| {
                    Target::files(
                        p.local.join("Microsoft").join("Windows").join("Explorer"),
                        |name| {
                            let name = name.to_ascii_lowercase();
                            (name.starts_with("thumbcache_") || name.starts_with("iconcache_"))
                                && name.ends_with(".db")
                        },
                    )
                })
                .collect()
        }),
    },
    Category {
        key: "shader_cache",
        group: 0,
        icon: '\u{E7F4}',
        label: "显卡着色器缓存",
        detail: "游戏和软件会重新生成，第一次打开时可能稍慢",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, _| {
            env.profiles
                .iter()
                .flat_map(|p| {
                    let locallow = p.home.join("AppData").join("LocalLow");
                    [
                        p.local.join("D3DSCache"),
                        p.local.join("NVIDIA").join("DXCache"),
                        p.local.join("NVIDIA").join("GLCache"),
                        locallow
                            .join("NVIDIA")
                            .join("PerDriverVersion")
                            .join("DXCache"),
                        p.local.join("AMD").join("DxCache"),
                        p.local.join("AMD").join("DxcCache"),
                        p.local.join("AMD").join("VkCache"),
                        locallow.join("Intel").join("ShaderCache"),
                    ]
                })
                .map(Target::contents)
                .collect()
        }),
    },
    Category {
        key: "error_reports",
        group: 0,
        icon: '\u{E9D9}',
        label: "错误报告",
        detail: "程序崩溃时产生的记录",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, _| {
            let machine = env
                .program_data
                .join("Microsoft")
                .join("Windows")
                .join("WER");
            let mut targets = vec![
                Target::contents(machine.join("ReportArchive")),
                Target::contents(machine.join("ReportQueue")),
                Target::contents(machine.join("Temp")),
            ];
            for p in &env.profiles {
                let user = p.local.join("Microsoft").join("Windows").join("WER");
                targets.push(Target::contents(user.join("ReportArchive")));
                targets.push(Target::contents(user.join("ReportQueue")));
                targets.push(Target::contents(p.local.join("CrashDumps")));
            }
            targets
        }),
    },
    Category {
        key: "logs",
        group: 0,
        icon: '\u{E8A5}',
        label: "系统日志",
        detail: "更新和安装过程的旧日志，仅清理一周以前的",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, now| {
            let logs = env.windows.join("Logs");
            [
                "CBS",
                "DISM",
                "MoSetup",
                "WindowsUpdate",
                "waasmedic",
                "NetSetup",
            ]
            .iter()
            .map(|name| Target::older(logs.join(name), now, LOG_AGE))
            .collect()
        }),
    },
    Category {
        key: "store_apps",
        group: 0,
        icon: '\u{E719}',
        label: "应用商店应用的缓存",
        detail: "应用的临时文件，不影响应用中的数据",
        warning: "",
        recommended: true,
        work: Work::Trees(|env, _| {
            env.profiles
                .iter()
                .flat_map(|p| subdirectories(&p.local.join("Packages")))
                .flat_map(|package| {
                    [
                        package.join("TempState"),
                        package.join("AC").join("INetCache"),
                        package.join("AC").join("Temp"),
                    ]
                })
                .map(Target::contents)
                .collect()
        }),
    },
    Category {
        key: "recycle_bin",
        group: 1,
        icon: '\u{E74D}',
        label: "回收站",
        detail: "此磁盘上已删除的文件",
        warning: "其中的文件将被永久删除，无法还原",
        recommended: false,
        work: Work::RecycleBin,
    },
    Category {
        key: "old_windows",
        group: 1,
        icon: '\u{E777}',
        label: "以前的 Windows",
        detail: "升级或重新安装后保留的旧系统和升级文件",
        warning: "清理后无法回退到以前的版本，旧系统中的个人文件也会删除",
        recommended: false,
        work: Work::Trees(|env, _| {
            [
                "Windows.old",
                "$Windows.~BT",
                "$Windows.~WS",
                "$GetCurrent",
                "$SysReset",
                "Windows10Upgrade",
                "ESD",
            ]
            .iter()
            .map(|name| Target::whole(env.drive.join(name)))
            .collect()
        }),
    },
    Category {
        key: "memory_dumps",
        group: 1,
        icon: '\u{E950}',
        label: "蓝屏转储文件",
        detail: "蓝屏时保存的内存内容，仅用于排查问题",
        warning: "",
        recommended: false,
        work: Work::Trees(|env, _| {
            vec![
                Target::files(env.windows.clone(), |name| {
                    name.eq_ignore_ascii_case("MEMORY.DMP")
                }),
                Target::contents(env.windows.join("Minidump")),
                Target::contents(env.windows.join("LiveKernelReports")),
            ]
        }),
    },
    Category {
        key: "driver_packages",
        group: 1,
        icon: '\u{E7B8}',
        label: "显卡驱动安装包",
        detail: "安装显卡驱动时解压的文件，不影响已安装的驱动",
        warning: "",
        recommended: false,
        work: Work::Trees(|env, _| {
            let nvidia = env.program_data.join("NVIDIA Corporation");
            vec![
                Target::whole(env.drive.join("NVIDIA")),
                Target::whole(env.drive.join("AMD")),
                Target::contents(nvidia.join("Downloader")),
                Target::contents(nvidia.join("NetService")),
            ]
        }),
    },
    Category {
        key: "app_cache",
        group: 1,
        icon: '\u{E8F2}',
        label: "聊天与办公软件缓存",
        detail: "Discord、Slack、Teams、VS Code、Steam 的网页缓存，不含聊天记录",
        warning: "",
        recommended: false,
        work: Work::Trees(|env, _| {
            env.profiles
                .iter()
                .flat_map(|p| {
                    let mut paths = Vec::new();
                    for app in [
                        p.roaming.join("discord"),
                        p.roaming.join("Slack"),
                        p.roaming.join("Microsoft").join("Teams"),
                        p.roaming.join("Code"),
                    ] {
                        for name in ["Cache", "Code Cache", "GPUCache"] {
                            paths.push(app.join(name));
                        }
                    }
                    paths.push(p.roaming.join("Code").join("CachedData"));
                    paths.push(p.local.join("Steam").join("htmlcache"));
                    paths
                })
                .map(Target::contents)
                .collect()
        }),
    },
    Category {
        key: "dev_cache",
        group: 1,
        icon: '\u{E943}',
        label: "开发工具缓存",
        detail: "npm、pip、NuGet、Gradle、Cargo 下载的包，需要时会重新下载",
        warning: "",
        recommended: false,
        work: Work::Trees(|env, _| {
            env.profiles
                .iter()
                .flat_map(|p| {
                    [
                        p.local.join("npm-cache").join("_cacache"),
                        p.local.join("pip").join("Cache"),
                        p.local.join("Yarn").join("Cache"),
                        p.local.join("NuGet").join("v3-cache"),
                        p.local.join("go-build"),
                        p.home.join(".gradle").join("caches"),
                        p.home.join(".cargo").join("registry").join("cache"),
                    ]
                })
                .map(Target::contents)
                .collect()
        }),
    },
    Category {
        key: "hibernation",
        group: 2,
        icon: '\u{E708}',
        label: "关闭休眠",
        detail: "删除休眠文件，大小约为内存的四成",
        warning: "电脑将无法休眠，快速启动也会关闭",
        recommended: false,
        work: Work::Hibernation,
    },
    Category {
        key: "component_store",
        group: 2,
        icon: '\u{E9F5}',
        label: "清理组件存储",
        detail: "删除更新后不再使用的旧系统文件，需要几分钟到十几分钟",
        warning: "清理后无法卸载已安装的更新",
        recommended: false,
        work: Work::ComponentStore,
    },
    Category {
        key: "compact_os",
        group: 2,
        icon: '\u{E73F}',
        label: "压缩系统文件",
        detail: "以压缩方式保存系统文件，通常可释放 2 GB 以上，需要几分钟",
        warning: "",
        recommended: false,
        work: Work::CompactOs,
    },
];

fn subdirectories(path: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(path)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default()
}

/// 各浏览器的缓存目录。只取纯缓存，不碰 Cookie、书签、密码和网站数据
fn browser_targets(env: &CleanupEnv, _now: SystemTime) -> Vec<Target> {
    const CHROMIUM: [&[&str]; 10] = [
        &["Google", "Chrome", "User Data"],
        &["Microsoft", "Edge", "User Data"],
        &["BraveSoftware", "Brave-Browser", "User Data"],
        &["Vivaldi", "User Data"],
        &["Chromium", "User Data"],
        &["360Chrome", "Chrome", "User Data"],
        &["360ChromeX", "Chrome", "User Data"],
        &["Tencent", "QQBrowser", "User Data"],
        &["Yandex", "YandexBrowser", "User Data"],
        &["CentBrowser", "User Data"],
    ];
    const PROFILE_CACHES: [&str; 6] = [
        "Cache",
        "Code Cache",
        "GPUCache",
        "DawnCache",
        "DawnGraphiteCache",
        "DawnWebGPUCache",
    ];
    let mut targets = Vec::new();
    for p in &env.profiles {
        for parts in CHROMIUM {
            let root = parts
                .iter()
                .fold(p.local.clone(), |path, part| path.join(part));
            if !root.is_dir() {
                continue;
            }
            for name in ["ShaderCache", "GrShaderCache", "GraphiteDawnCache"] {
                targets.push(Target::contents(root.join(name)));
            }
            for profile in subdirectories(&root) {
                let name = profile
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if name == "Default" || name == "Guest Profile" || name.starts_with("Profile ") {
                    targets.extend(
                        PROFILE_CACHES
                            .iter()
                            .map(|cache| Target::contents(profile.join(cache))),
                    );
                }
            }
        }
        for product in ["Opera Stable", "Opera GX Stable"] {
            let root = p.local.join("Opera Software").join(product);
            targets.push(Target::contents(root.join("Cache")));
            targets.push(Target::contents(root.join("Code Cache")));
        }
        let firefox = p.local.join("Mozilla").join("Firefox").join("Profiles");
        for profile in subdirectories(&firefox) {
            targets.push(Target::contents(profile.join("cache2")));
            targets.push(Target::contents(profile.join("startupCache")));
        }
        targets.push(Target::contents(
            p.local.join("Microsoft").join("Windows").join("INetCache"),
        ));
    }
    targets
}

/// 扫描结果里的一项
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScannedItem {
    pub key: &'static str,
    /// None：做完才知道能腾出多少
    pub bytes: Option<u64>,
    pub files: u64,
}

pub fn category(key: &str) -> Option<&'static Category> {
    CATEGORIES.iter().find(|category| category.key == key)
}

/// 统计各项占用的空间。没有东西可清理的项目不列出来
pub fn scan(env: &CleanupEnv, cancel: &AtomicBool) -> Vec<ScannedItem> {
    lr_core::personal_files::enable_deletion_privileges();
    let now = SystemTime::now();
    // 各项之间没有关系，同时统计：固态硬盘上快得多
    let measured: Vec<Option<ScannedItem>> = std::thread::scope(|scope| {
        let workers: Vec<_> = CATEGORIES
            .iter()
            .map(|category| scope.spawn(move || measure(env, category, now, cancel)))
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap_or(None))
            .collect()
    });
    measured.into_iter().flatten().collect()
}

fn measure(
    env: &CleanupEnv,
    category: &'static Category,
    now: SystemTime,
    cancel: &AtomicBool,
) -> Option<ScannedItem> {
    let known = |usage: TreeUsage| {
        (usage.files > 0).then_some(ScannedItem {
            key: category.key,
            bytes: Some(usage.bytes),
            files: usage.files,
        })
    };
    match category.work {
        Work::Trees(targets) | Work::UpdateTrees(targets) => {
            let mut usage = TreeUsage::default();
            for target in targets(env, now) {
                usage.add(safe_tree::measure(&target.path, &target.filter, cancel));
            }
            known(usage)
        }
        Work::RecycleBin => known(recycle_bin_usage(&env.drive)),
        Work::Hibernation => known(TreeUsage {
            files: 1,
            bytes: std::fs::metadata(env.drive.join("hiberfil.sys"))
                .ok()?
                .len(),
        }),
        Work::ComponentStore => Some(ScannedItem {
            key: category.key,
            bytes: None,
            files: 0,
        }),
        Work::CompactOs => compact_os_supported().then_some(ScannedItem {
            key: category.key,
            bytes: None,
            files: 0,
        }),
    }
}

/// 清理一项的结果
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanedItem {
    pub key: &'static str,
    pub freed: u64,
    pub skipped: u64,
    /// 没能完成的原因（已翻译）；None = 完成
    pub error: Option<String>,
}

/// 清理进度：第几项、共几项、这一项已经删了多少
pub struct CleanProgress {
    pub index: usize,
    pub total: usize,
    pub category: &'static Category,
    pub removed: TreeUsage,
}

/// 依次清理所选的项目
pub fn clean(
    env: &CleanupEnv,
    keys: &[String],
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(CleanProgress),
) -> Vec<CleanedItem> {
    lr_core::personal_files::enable_deletion_privileges();
    let now = SystemTime::now();
    let selected: Vec<&'static Category> = CATEGORIES
        .iter()
        .filter(|category| keys.iter().any(|key| key == category.key))
        .collect();
    let total = selected.len();
    let mut results = Vec::with_capacity(total);
    for (index, category) in selected.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let mut report = |removed: TreeUsage| {
            on_progress(CleanProgress {
                index,
                total,
                category,
                removed,
            });
        };
        report(TreeUsage::default());
        let result = clean_one(env, category, now, cancel, &mut report);
        log::info!(
            "[CLEANUP] {}: 腾出 {} 字节，跳过 {} 个，错误 {:?}",
            result.key,
            result.freed,
            result.skipped,
            result.error
        );
        results.push(result);
    }
    results
}

fn clean_one(
    env: &CleanupEnv,
    category: &'static Category,
    now: SystemTime,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(TreeUsage),
) -> CleanedItem {
    let mut result = CleanedItem {
        key: category.key,
        freed: 0,
        skipped: 0,
        error: None,
    };
    match category.work {
        Work::Trees(targets) => {
            clean_trees(targets(env, now), cancel, report, &mut result);
        }
        Work::UpdateTrees(targets) => {
            let stopped = stop_update_services();
            clean_trees(targets(env, now), cancel, report, &mut result);
            start_services(&stopped);
        }
        Work::RecycleBin => {
            let before = recycle_bin_usage(&env.drive);
            match empty_recycle_bin(&env.drive) {
                Ok(()) => result.freed = before.bytes,
                Err(error) => {
                    log::warn!("[CLEANUP] 清空回收站失败: {error}");
                    result.error = Some(crate::tr!("无法清空回收站"));
                }
            }
        }
        Work::Hibernation => {
            let size = std::fs::metadata(env.drive.join("hiberfil.sys"))
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            match run_quietly("powercfg.exe", &["/hibernate", "off"]) {
                Ok(()) => result.freed = size,
                Err(error) => {
                    log::warn!("[CLEANUP] 关闭休眠失败: {error}");
                    result.error = Some(crate::tr!("无法关闭休眠"));
                }
            }
        }
        Work::ComponentStore => {
            let run = || {
                run_quietly(
                    "dism.exe",
                    &["/Online", "/Cleanup-Image", "/StartComponentCleanup"],
                )
            };
            measured_by_free_space(env, &mut result, run, || {
                crate::tr!("无法清理组件存储，请重启电脑后重试")
            });
        }
        Work::CompactOs => {
            let run = || run_quietly("compact.exe", &["/CompactOS:always"]);
            measured_by_free_space(env, &mut result, run, || crate::tr!("无法压缩系统文件"));
        }
    }
    result
}

fn clean_trees(
    targets: Vec<Target>,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(TreeUsage),
    result: &mut CleanedItem,
) {
    let mut finished = TreeUsage::default();
    for target in targets {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let cleaned = safe_tree::clean(
            &target.path,
            &target.filter,
            target.remove_root,
            cancel,
            &mut |current| {
                let mut so_far = finished;
                so_far.add(current);
                report(so_far);
            },
        );
        finished.add(cleaned.removed);
        result.skipped += cleaned.skipped;
        report(finished);
    }
    result.freed = finished.bytes;
}

/// 系统工具不告诉腾出了多少：比较前后的剩余空间
fn measured_by_free_space(
    env: &CleanupEnv,
    result: &mut CleanedItem,
    run: impl FnOnce() -> Result<(), String>,
    message: impl FnOnce() -> String,
) {
    let before = free_bytes(&env.drive);
    match run() {
        Ok(()) => result.freed = free_bytes(&env.drive).saturating_sub(before),
        Err(error) => {
            log::warn!("[CLEANUP] {}: {error}", result.key);
            result.error = Some(message());
        }
    }
}

pub fn free_bytes(drive: &Path) -> u64 {
    super::disk::DiskManager::current_directory_free_bytes(drive).unwrap_or(0)
}

/// 运行系统自带的工具，只看退出代码
fn run_quietly(program: &str, arguments: &[&str]) -> Result<(), String> {
    let status = lr_core::command::new_command(program)
        .args(arguments)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|error| format!("{program}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} 退出代码 {:?}", status.code()))
    }
}

/// 停掉正在使用更新缓存的服务，返回这次真正停掉的（清理后恢复）
fn stop_update_services() -> Vec<&'static str> {
    ["wuauserv", "bits", "dosvc"]
        .into_iter()
        .filter(
            |service| match run_quietly("net.exe", &["stop", service, "/y"]) {
                Ok(()) => true,
                Err(error) => {
                    // 本来就没有运行时退出代码是 2，不是问题
                    log::info!("[CLEANUP] 服务 {service} 没有停止: {error}");
                    false
                }
            },
        )
        .collect()
}

fn start_services(services: &[&'static str]) {
    for service in services {
        if let Err(error) = run_quietly("net.exe", &["start", service]) {
            log::warn!("[CLEANUP] 服务 {service} 没能重新启动: {error}");
        }
    }
}

/// CompactOS 从 Windows 10 开始提供
fn compact_os_supported() -> bool {
    lr_core::registry::OfflineRegistry::query_string_optional(
        r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .ok()
    .flatten()
    .and_then(|build| build.trim().parse::<u32>().ok())
    .is_some_and(|build| build >= 10240)
}

/// 系统盘的回收站有多大
pub fn recycle_bin_bytes() -> u64 {
    std::env::var_os("SystemDrive").map_or(0, |drive| {
        let mut root = std::path::PathBuf::from(drive);
        root.push("\\");
        recycle_bin_usage(&root).bytes
    })
}

#[cfg(windows)]
fn recycle_bin_usage(drive: &Path) -> TreeUsage {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let root = wide(drive);
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    match unsafe { SHQueryRecycleBinW(PCWSTR(root.as_ptr()), &mut info) } {
        Ok(()) => {
            // 结构体按 4 字节对齐时字段不能直接取引用，先复制出来
            let (bytes, files) = (info.i64Size, info.i64NumItems);
            TreeUsage {
                files: u64::try_from(files).unwrap_or(0),
                bytes: u64::try_from(bytes).unwrap_or(0),
            }
        }
        Err(_) => TreeUsage::default(),
    }
}

#[cfg(not(windows))]
fn recycle_bin_usage(_drive: &Path) -> TreeUsage {
    TreeUsage::default()
}

#[cfg(windows)]
fn empty_recycle_bin(drive: &Path) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::SHEmptyRecycleBinW;
    /// SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND
    const QUIET: u32 = 0x1 | 0x2 | 0x4;
    let root = wide(drive);
    unsafe { SHEmptyRecycleBinW(HWND::default(), PCWSTR(root.as_ptr()), QUIET) }
        .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
fn empty_recycle_bin(_drive: &Path) -> Result<(), String> {
    Err("unsupported".into())
}

#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// 找系统盘上的大文件。Windows 自己的目录不看：里面的大文件不能手动删
pub fn large_files(
    env: &CleanupEnv,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64),
) -> std::io::Result<Vec<safe_tree::LargeFile>> {
    const MIN_BYTES: u64 = 200 * 1024 * 1024;
    const LIMIT: usize = 60;
    let excluded: Vec<PathBuf> = [
        env.windows.clone(),
        env.drive.join("$Recycle.Bin"),
        env.drive.join("System Volume Information"),
        env.drive.join("Recovery"),
        env.drive.join(lr_core::branding::PE_DIR_NAME),
    ]
    .to_vec();
    let mut files = safe_tree::largest_files(
        &env.drive,
        &|path| excluded.iter().any(|skip| same_path(skip, path)),
        MIN_BYTES,
        LIMIT + 4,
        cancel,
        on_progress,
    )?;
    // 休眠、虚拟内存文件由系统管理
    files.retain(|file| {
        !(file.path.parent() == Some(env.drive.as_path())
            && file
                .path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("sys")))
    });
    files.truncate(LIMIT);
    Ok(files)
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(b.to_string_lossy().as_ref())
}

/// 把一个文件或文件夹移到回收站。回收站放不下、或者那个盘没有回收站时，系统会先问是不是永久删除，
/// 不同意就留在原处。它会弹窗、自己转消息，所以在后台线程里调用
#[cfg(windows)]
pub fn move_to_recycle_bin(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHFileOperationW, SHFILEOPSTRUCTW};
    const FO_DELETE: u32 = 3;
    /// FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_WANTNUKEWARNING。
    /// 没有最后一个的话，放不进回收站的会不声不响地永久删除
    const FLAGS: u16 = 0x0040 | 0x0010 | 0x0400 | 0x0004 | 0x4000;
    // 路径列表以两个 0 结尾
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: FLAGS,
        ..Default::default()
    };
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code == 0 && !path.exists() {
        Ok(())
    } else {
        Err(format!("SHFileOperationW 返回 {code}"))
    }
}

#[cfg(not(windows))]
pub fn move_to_recycle_bin(_path: &Path) -> Result<(), String> {
    Err("unsupported".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> (PathBuf, CleanupEnv) {
        let root = std::env::temp_dir().join(format!("lr-cleanup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let real = std::fs::canonicalize(&root).unwrap();
        let root = PathBuf::from(real.to_string_lossy().trim_start_matches(r"\\?\"));
        for user in ["Alice", "Public", "Default"] {
            std::fs::create_dir_all(root.join("Users").join(user).join("AppData").join("Local"))
                .unwrap();
        }
        let env = CleanupEnv {
            drive: root.clone(),
            windows: root.join("Windows"),
            program_data: root.join("ProgramData"),
            profiles: profiles_in(&root.join("Users")),
        };
        (root, env)
    }

    fn write(path: &Path, bytes: usize) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![1_u8; bytes]).unwrap();
    }

    fn targets_of(env: &CleanupEnv, key: &str) -> Vec<Target> {
        match category(key).unwrap().work {
            Work::Trees(targets) | Work::UpdateTrees(targets) => targets(env, SystemTime::now()),
            _ => Vec::new(),
        }
    }

    #[test]
    fn keys_are_unique_and_groups_exist() {
        let mut keys: Vec<&str> = CATEGORIES.iter().map(|c| c.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CATEGORIES.len());
        assert!(CATEGORIES.iter().all(|c| c.group < GROUPS.len()));
        // 会丢东西或改设置的项目不能默认勾选
        assert!(CATEGORIES
            .iter()
            .all(|c| !c.recommended || (c.warning.is_empty() && c.group == 0)));
    }

    #[test]
    fn only_real_profiles_are_cleaned() {
        let (root, env) = fixture("profiles");
        assert_eq!(env.profiles.len(), 1);
        assert!(env.profiles[0].home.ends_with("Alice"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn browser_cleaning_never_touches_user_data() {
        let (root, env) = fixture("browser");
        let profile = env.profiles[0]
            .local
            .join("Google")
            .join("Chrome")
            .join("User Data")
            .join("Default");
        write(&profile.join("Cache").join("Cache_Data").join("f_1"), 100);
        write(&profile.join("Login Data"), 10);
        write(&profile.join("Bookmarks"), 10);
        write(&profile.join("Network").join("Cookies"), 10);
        let cancel = AtomicBool::new(false);
        let mut result = CleanedItem {
            key: "browser_cache",
            freed: 0,
            skipped: 0,
            error: None,
        };
        clean_trees(
            targets_of(&env, "browser_cache"),
            &cancel,
            &mut |_| {},
            &mut result,
        );
        assert_eq!(result.freed, 100);
        for kept in ["Login Data", "Bookmarks"] {
            assert!(profile.join(kept).exists(), "{kept}");
        }
        assert!(profile.join("Network").join("Cookies").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn every_target_stays_below_the_known_roots() {
        let (root, env) = fixture("roots");
        write(
            &env.profiles[0]
                .local
                .join("Packages")
                .join("App_1")
                .join("TempState")
                .join("a"),
            1,
        );
        for item in CATEGORIES {
            for target in targets_of(&env, item.key) {
                assert!(target.path.starts_with(&root), "{}", item.key);
                assert_ne!(target.path, root, "{}", item.key);
                // 整个删除的只有系统盘根目录下那几个已知名字
                if target.remove_root {
                    assert_eq!(target.path.parent(), Some(root.as_path()), "{}", item.key);
                }
                // Windows 目录本身只能按文件名挑
                if target.path == env.windows {
                    assert!(target.filter.file_name.is_some() && target.filter.top_level_only);
                }
            }
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cleaning_reports_every_selected_item_once() {
        let (root, env) = fixture("report");
        write(&env.windows.join("Minidump").join("a.dmp"), 40);
        write(&env.windows.join("MEMORY.DMP"), 60);
        write(&env.windows.join("explorer.exe"), 5);
        let cancel = AtomicBool::new(false);
        let mut seen = Vec::new();
        let results = clean(
            &env,
            &["memory_dumps".to_string()],
            &cancel,
            &mut |progress| seen.push((progress.index, progress.total)),
        );
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].freed, 100);
        assert!(env.windows.join("explorer.exe").exists());
        assert!(seen.iter().all(|value| *value == (0, 1)));
        std::fs::remove_dir_all(root).unwrap();
    }
}
