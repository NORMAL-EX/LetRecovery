// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 新界面的查找功能：文件索引、可以安装的镜像、BitLocker 恢复密钥。都在后台线程里读盘，界面只看结果。
#![cfg_attr(feature = "ui-demo", allow(dead_code))]
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::time::{Duration, Instant};

use lr_core::file_index::{self, Query, VolumeIndex};
use next_ui::i18n::format_bytes;
use next_ui::{FileKind, FileRow, FoundImage, FoundImages, JobEvent, JobOutcome, SearchResult};

use crate::core::{image_finder, recovery_key_finder};
use crate::next_backend::{done, failed, spawn_job};

/// 界面最多显示这么多条，再多也没人往下翻
const SHOWN: usize = 500;
/// 找过镜像之后，这么久以内再打开页面不重新找
const IMAGES_FRESH: Duration = Duration::from_secs(10 * 60);
/// 打开软件多久以后核对上次找到的镜像，再过多久开始读整个盘
const EARLY_AFTER: Duration = Duration::from_secs(1);
const WHOLE_AFTER: Duration = Duration::from_secs(2);
/// 找到的密钥最多试这么多个
const MAX_KEYS: usize = 50;

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

/// 可以读的盘，以及读它时用几个线程。会访问每个盘，只能在后台线程调用
fn drives() -> Vec<(char, usize)> {
    lr_core::drive_choice::drives()
        .into_iter()
        .map(|drive| (drive.letter, file_index::threads_for(drive.media)))
        .collect()
}

/// 记着上次看过哪些镜像的文件
fn image_memory() -> PathBuf {
    crate::utils::path::get_exe_dir()
        .join("cache")
        .join("found-images.json")
}

#[derive(Default)]
struct IndexState {
    started: bool,
    /// 还没弄清楚有哪些盘
    listing: bool,
    reading: BTreeSet<char>,
    /// 每个盘已经列出多少个
    files: BTreeMap<char, usize>,
    version: u64,
}

#[derive(Default)]
struct ImageState {
    images: Vec<image_finder::FoundImage>,
    running: bool,
    /// 上次把所有盘都找过一遍的时刻
    finished: Option<Instant>,
}

impl ImageState {
    /// 新的排在前面
    fn sort(&mut self) {
        self.images
            .sort_by_key(|image| std::cmp::Reverse(image.modified));
    }

    fn apply(&mut self, news: image_finder::News) {
        let path = match &news {
            image_finder::News::Found(image) => &image.path,
            image_finder::News::Gone(path) => path,
        };
        self.images.retain(|image| image.path != *path);
        if let image_finder::News::Found(image) = news {
            self.images.push(image);
            self.sort();
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Finder {
    index: Arc<Mutex<IndexState>>,
    volumes: Arc<RwLock<Vec<VolumeIndex>>>,
    images: Arc<Mutex<ImageState>>,
}

impl Finder {
    /// 建立文件索引；已经有了就不重建
    pub fn prepare(&self, force: bool) {
        {
            let mut state = lock(&self.index);
            let busy = state.listing || !state.reading.is_empty();
            if busy || (state.started && !force) {
                return;
            }
            state.started = true;
            state.listing = true;
            state.files.clear();
        }
        let this = self.clone();
        std::thread::spawn(move || {
            let drives = drives();
            {
                let mut state = lock(&this.index);
                state.listing = false;
                state.reading = drives.iter().map(|(letter, _)| *letter).collect();
            }
            this.volumes
                .write()
                .unwrap_or_else(|error| error.into_inner())
                .clear();
            let started = Instant::now();
            std::thread::scope(|scope| {
                for (letter, threads) in drives {
                    let this = &this;
                    scope.spawn(move || this.read_volume(letter, threads));
                }
            });
            log::info!("[SEARCH] 文件索引建好，用时 {:.1?}", started.elapsed());
        });
    }

    fn read_volume(&self, letter: char, threads: usize) {
        let never = AtomicBool::new(false);
        let index = VolumeIndex::read(letter, threads, &|_: &str| true, &never, &|count| {
            let mut state = lock(&self.index);
            let files = state.files.entry(letter).or_default();
            // 几个线程同时报告，先后不一定
            *files = count.max(*files);
        });
        let mut count = 0;
        if let Some(index) = index {
            count = index.len();
            self.volumes
                .write()
                .unwrap_or_else(|error| error.into_inner())
                .push(index);
        }
        let mut state = lock(&self.index);
        state.files.insert(letter, count);
        state.reading.remove(&letter);
        state.version += 1;
    }

    pub fn status(&self) -> next_ui::SearchStatus {
        let state = lock(&self.index);
        let reading: Vec<String> = state.reading.iter().map(char::to_string).collect();
        next_ui::SearchStatus {
            reading: if state.listing {
                "…".to_owned()
            } else {
                reading.join(" ")
            },
            files: state.files.values().sum(),
            version: state.version,
        }
    }

    pub fn search(&self, text: &str, kind: FileKind, cancel: &AtomicBool) -> Option<SearchResult> {
        let query = Query::parse(text);
        let query = match kind {
            FileKind::Folder => query.folders(),
            kind => query.only(kind.extensions()),
        };
        let (total, found) = {
            let volumes = self
                .volumes
                .read()
                .unwrap_or_else(|error| error.into_inner());
            let (total, hits) = file_index::search(&volumes, &query, SHOWN, cancel)?;
            let found: Vec<(String, bool)> = hits
                .iter()
                .filter_map(|hit| {
                    let volume = &volumes[hit.volume];
                    Some((volume.path(hit.entry)?, volume.is_folder(hit.entry)))
                })
                .collect();
            (total, found)
        };
        let mut rows = Vec::with_capacity(found.len());
        for (path, is_folder) in found {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            // 建好索引以后又被删掉的不显示
            if let Some(row) = row(PathBuf::from(path), is_folder) {
                rows.push(row);
            }
        }
        Some(SearchResult { total, rows })
    }

    /// 打开软件后先准备好：上次找到的马上列出来（只读一个小文件，不访问别的盘），过一会儿再核对。
    /// 从来没读过的盘要读整张文件表，有机械硬盘时等用户打开“系统安装”再读，免得拖慢开机后的电脑
    pub fn find_images_early(&self) {
        let this = self.clone();
        std::thread::spawn(move || {
            let memory = image_finder::Memory::load(&image_memory());
            let letters = lr_core::drive_choice::letters();
            {
                let mut state = lock(&this.images);
                if !state.running && state.images.is_empty() {
                    state.images = memory.images(&letters);
                    state.sort();
                }
            }
            std::thread::sleep(EARLY_AFTER);
            let known = letters.iter().filter(|letter| memory.covers(**letter));
            let known: Vec<char> = known.copied().collect();
            if known.len() < letters.len() {
                if !known.is_empty() && this.claim(false) {
                    this.search_images(&known, false, false);
                }
                std::thread::sleep(WHOLE_AFTER);
                if !drives().iter().all(|(_, threads)| *threads > 1) {
                    return;
                }
            }
            this.find_images(false);
        });
    }

    /// 轮到自己找了；别人正在找，或者刚找过时返回 false
    fn claim(&self, force: bool) -> bool {
        let mut state = lock(&self.images);
        let fresh = state.finished.is_some_and(|at| at.elapsed() < IMAGES_FRESH);
        if state.running || (fresh && !force) {
            return false;
        }
        state.running = true;
        true
    }

    /// 找可以安装的镜像；上次找到的一直列着，找到一个加一个，没有了的去掉。`force` = 用户点了“重新查找”，
    /// 不看变更日志，重新读整个盘
    pub fn find_images(&self, force: bool) {
        if !self.claim(force) {
            return;
        }
        let this = self.clone();
        std::thread::spawn(move || {
            this.search_images(&lr_core::drive_choice::letters(), force, true);
        });
    }

    /// `whole` = 这些就是全部的盘
    fn search_images(&self, letters: &[char], fresh: bool, whole: bool) {
        let started = Instant::now();
        let file = image_memory();
        let memory = image_finder::Memory::load(&file);
        let never = AtomicBool::new(false);
        let memory = image_finder::find(letters, &memory, fresh, &never, &|news| {
            lock(&self.images).apply(news);
        });
        if let Err(error) = memory.save(&file) {
            log::info!("[SEARCH] 没能记下看过的镜像: {error}");
        }
        let mut state = lock(&self.images);
        state.running = false;
        if whole {
            // 以这次核对过的为准：移动硬盘拔掉了的也要去掉
            state.images = memory.images(letters);
            state.sort();
            state.finished = Some(Instant::now());
        }
        log::info!(
            "[SEARCH] 找到 {} 个可以安装的镜像，盘: {}，用时 {:.1?}",
            state.images.len(),
            letters.iter().collect::<String>(),
            started.elapsed()
        );
    }

    pub fn found_images(&self) -> FoundImages {
        let state = lock(&self.images);
        FoundImages {
            searching: state.running,
            images: state
                .images
                .iter()
                .map(|image| FoundImage {
                    path: image.path.clone(),
                })
                .collect(),
        }
    }
}

fn row(path: PathBuf, is_folder: bool) -> Option<FileRow> {
    let (size, modified) = match std::fs::symlink_metadata(&path) {
        Ok(metadata) => (
            if is_folder {
                String::new()
            } else {
                format_bytes(metadata.len())
            },
            metadata.modified().map(local_time).unwrap_or_default(),
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        // 没有权限读属性：名称和位置照样有用
        Err(_) => (String::new(), String::new()),
    };
    let text = |part: Option<&std::ffi::OsStr>| {
        part.map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    Some(FileRow {
        name: text(path.file_name()),
        folder: text(path.parent().map(Path::as_os_str)),
        size,
        modified,
        is_folder,
        path,
    })
}

fn local_time(time: std::time::SystemTime) -> String {
    crate::utils::local_time::at(time)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// 找恢复密钥文件，找到能用的就直接解锁 `volume`
pub(crate) fn key_job(volume: String, guard: impl Send + 'static) -> Box<dyn next_ui::Job> {
    spawn_job(true, move |tx, cancel| {
        let _guard = guard;
        let _ = tx.send(JobEvent::Progress {
            percent: None,
            text: crate::tr!("正在查找恢复密钥文件"),
        });
        // 盘很多时说一下正在看哪个
        let progress = Mutex::new(tx.clone());
        let found = recovery_key_finder::find(&drives(), &cancel, &|letter| {
            let _ = lock(&progress).send(JobEvent::Progress {
                percent: None,
                text: crate::tr!("正在 {} 盘中查找恢复密钥文件", letter),
            });
        });
        if cancel.load(Ordering::Relaxed) {
            return done(
                &tx,
                JobOutcome::Cancelled {
                    detail: String::new(),
                },
            );
        }
        log::info!("[BITLOCKER] 找到 {} 个恢复密钥", found.len());
        done(&tx, try_keys(&volume, &found));
    })
}

fn try_keys(volume: &str, found: &[recovery_key_finder::FoundKey]) -> JobOutcome {
    if found.is_empty() {
        return failed(
            crate::tr!("未找到恢复密钥文件"),
            crate::tr!("可以插入保存恢复密钥的 U 盘后重新查找。如果曾使用微软账户登录此电脑，也可以在手机上访问 aka.ms/myrecoverykey 查看。"),
        );
    }
    let manager = crate::core::bitlocker::BitLockerManager::new();
    for key in found.iter().take(MAX_KEYS) {
        if manager.unlock_with_recovery_key(volume, &key.key).success {
            log::info!("[BITLOCKER] {volume} 用找到的恢复密钥解锁成功");
            return JobOutcome::Success {
                title: crate::tr!("{} 已解锁", volume),
                detail: crate::tr!("使用的恢复密钥来自文件：{}", key.file.display()),
                report: None,
                restart: false,
            };
        }
    }
    failed(
        crate::tr!("找到的恢复密钥不适用于此分区"),
        crate::tr!(
            "已尝试 {} 个恢复密钥，均无法解锁 {}。可以插入其他 U 盘后重新查找。",
            found.len().min(MAX_KEYS),
            volume
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 上次找到的一直列着；同一个文件再报告一次不会重复，没有了的去掉
    #[test]
    fn the_list_keeps_what_was_found_last_time() {
        use crate::core::image_finder::News;
        let image = |name: &str, seconds: u64| image_finder::FoundImage {
            path: name.into(),
            modified: std::time::UNIX_EPOCH.checked_add(Duration::from_secs(seconds)),
        };
        let mut state = ImageState {
            images: vec![image("a.iso", 1), image("b.iso", 2)],
            ..ImageState::default()
        };
        state.apply(News::Found(image("a.iso", 1)));
        state.apply(News::Found(image("c.iso", 3)));
        state.apply(News::Gone("b.iso".into()));
        let names: Vec<_> = state.images.iter().map(|i| i.path.display()).collect();
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        assert_eq!(names, ["c.iso", "a.iso"]);
    }

    #[test]
    fn rows_show_where_a_file_is() {
        let root = std::env::temp_dir().join(format!("lr-search-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("a.txt");
        std::fs::write(&file, b"12345").unwrap();
        let shown = row(file.clone(), false).unwrap();
        assert_eq!(shown.name, "a.txt");
        assert_eq!(shown.folder, root.display().to_string());
        assert_eq!(shown.size, "5 B");
        assert_eq!(shown.modified.len(), 16);
        std::fs::remove_dir_all(&root).unwrap();
        // 已经删掉的文件
        assert_eq!(row(file, false), None);
    }

    #[test]
    fn missing_keys_explain_what_to_do_next() {
        assert!(matches!(
            try_keys("D:", &[]),
            JobOutcome::Failed { detail, .. } if detail.contains("aka.ms/myrecoverykey")
        ));
    }
}
