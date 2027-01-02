// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在各个盘上找可以用来安装系统的镜像。
//!
//! 先从文件表里挑出扩展名对的文件，再逐个确认里面真的有可安装的系统：WIM / ESD / SWM 读元数据，ISO 不挂载、
//! 直接读目录找到 `sources\\install.*` 再读它的元数据，GHO 看文件头。PE、启动盘、恢复环境等都会被排除。
//! 每个文件只读几十 KB 到几 MB，不改动它们。
//!
//! 要快，所以分几层：
//! 1. 上次找到的直接从缓存里拿出来显示（[`Memory::images`]），不访问磁盘；
//! 2. 几个盘各用一个线程，休眠的硬盘不耽误别的盘；
//! 3. 整张文件表读过一遍以后，以后只读变更日志里新增的那一点（[`file_index::changes`]）；
//! 4. 第一次要读整张文件表时，先看镜像通常放的那几级文件夹（[`likely`]）。
//!
//! 上次看过、之后没变过的文件不再打开。
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lr_core::file_index::{self, Mark};
use lr_core::image_meta::{
    decode_wim_xml, parse_image_info_from_xml, parse_wim_xml_resource, MAX_WIM_XML_BYTES,
    WIM_HEADER_SIZE,
};
use serde::{Deserialize, Serialize};

/// 比这还小的不会是系统镜像
const MIN_BYTES: u64 = 64 << 20;
const SECTOR: u64 = 2048;
/// 同时打开几个文件确认
const READERS: usize = 3;
/// Windows Vista 以后的系统释放出来都比这大得多；更小的要打开看看是不是 PE
const SMALL_SYSTEM: u64 = 5 << 30;
/// 只有 PE 里才有的文件
const PE_FILES: [&str; 4] = [
    r"\Windows\System32\winpeshl.exe",
    r"\Windows\System32\wpeutil.exe",
    r"\Windows\System32\wpeinit.exe",
    r"\Windows\System32\startnet.cmd",
];
/// 最多记住多少个看过的文件
const MAX_KNOWN: usize = 1000;
/// 靠变更日志最多撑这么久（秒），之后重新读一遍整张文件表：日志里看不出来的情况（例如从回收站还原整个文件夹）
const FULL_EVERY: u64 = 7 * 86_400;
/// 先看常见位置时最多往下几级、最多看多久
const LIKELY_DEPTH: usize = 3;
const LIKELY_TIME: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundImage {
    pub path: PathBuf,
    pub modified: Option<SystemTime>,
}

/// 找的过程中陆续报告的事
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Found(FoundImage),
    /// 上次还在，现在没有了（删掉、改名，或者不再是能安装的镜像）
    Gone(PathBuf),
}

/// 看过的一个文件。大小和修改时间都没变，就不用再打开
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Seen {
    path: String,
    bytes: u64,
    /// 修改时间（Unix 毫秒）
    modified: u64,
    /// 里面能安装的系统；空的就是不能用来安装
    systems: Vec<String>,
}

impl Seen {
    fn is_on(&self, letters: &[char]) -> bool {
        let letter = self.path.chars().next().map(|c| c.to_ascii_uppercase());
        letter.is_some_and(|letter| letters.contains(&letter))
    }
    fn image(&self) -> FoundImage {
        FoundImage {
            modified: UNIX_EPOCH.checked_add(Duration::from_millis(self.modified)),
            path: PathBuf::from(&self.path),
        }
    }
}

/// 一个盘读到哪里了
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Progress {
    letter: char,
    mark: Mark,
    /// 上次读整张文件表的时刻（Unix 秒）
    full_at: u64,
}

/// 上次看过的文件，存在缓存文件夹里。坏了、没有都没关系，重新看一遍就行
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Memory {
    files: Vec<Seen>,
    #[serde(default)]
    drives: Vec<Progress>,
}

impl Memory {
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, serde_json::to_vec(self)?)
    }

    /// 上次在这些盘上找到的镜像。没有核对过还在不在，但不用等
    pub fn images(&self, letters: &[char]) -> Vec<FoundImage> {
        self.files
            .iter()
            .filter(|seen| !seen.systems.is_empty() && seen.is_on(letters))
            .map(Seen::image)
            .collect()
    }

    /// 这个盘读过整张文件表，再找一遍只要看变更日志，很便宜
    pub fn covers(&self, letter: char) -> bool {
        self.drives.iter().any(|drive| drive.letter == letter)
    }
}

/// 文件名是不是镜像（GHS 是 GHO 的后续分卷，不单独列出）
pub fn is_image_name(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        ["iso", "wim", "esd", "swm", "gho"]
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// 系统自己的目录、回收站和本程序的暂存文件不找
fn ignored(path: &str) -> bool {
    let lower = path.to_lowercase();
    [
        "\\$recycle.bin\\",
        "\\system volume information\\",
        "\\windows\\winsxs\\",
        "\\windows\\system32\\",
        "\\windows\\softwaredistribution\\",
        "\\windows.old\\",
        "\\$windows.~",
        "\\recovery\\windowsre\\",
        "\\letrecovery_data\\",
    ]
    .iter()
    .any(|part| lower.contains(part))
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

/// 找出这些盘上可以安装的镜像，陆续报告（可能来自不同线程）。`memory` 是上次看过的文件，`fresh` 为真时不信变更日志，
/// 重新读整张文件表。返回这次看过的，供下次使用
pub fn find(
    letters: &[char],
    memory: &Memory,
    fresh: bool,
    cancel: &AtomicBool,
    news: &(dyn Fn(News) + Sync),
) -> Memory {
    let known: HashMap<String, &Seen> = memory
        .files
        .iter()
        .map(|seen| (seen.path.to_lowercase(), seen))
        .collect();
    // 文件夹表偶尔会把同一个文件报告两次；先报告过的也不再报告
    let visited: Mutex<HashSet<String>> = Mutex::new(HashSet::new());
    let result: Mutex<Vec<Seen>> = Mutex::new(Vec::new());
    let progress: Mutex<Vec<Progress>> = Mutex::new(Vec::new());
    let check = |path: String| {
        let key = path.to_lowercase();
        if cancel.load(Ordering::Relaxed) || ignored(&path) || !lock(&visited).insert(key.clone()) {
            return;
        }
        let known = known.get(&key).copied();
        let listed = known.is_some_and(|seen| !seen.systems.is_empty());
        let seen = look(path.clone(), known);
        match &seen {
            Some(seen) if !seen.systems.is_empty() => news(News::Found(seen.image())),
            _ if listed => news(News::Gone(PathBuf::from(path))),
            _ => {}
        }
        if let Some(seen) = seen {
            lock(&result).push(seen);
        }
    };
    let (send, receive) = mpsc::channel::<String>();
    let receive = Mutex::new(receive);
    std::thread::scope(|scope| {
        for _ in 0..READERS {
            scope.spawn(|| loop {
                let next = lock(&receive).recv();
                match next {
                    Ok(path) => check(path),
                    Err(_) => return,
                }
            });
        }
        for letter in letters.iter().copied() {
            let (send, check, progress) = (send.clone(), &check, &progress);
            scope.spawn(move || {
                let done = search_drive(letter, memory, fresh, cancel, check, &|path| {
                    let _ = send.send(path);
                });
                lock(progress).extend(done);
            });
        }
        drop(send);
    });
    let mut files = result
        .into_inner()
        .unwrap_or_else(|error| error.into_inner());
    let mut drives = progress
        .into_inner()
        .unwrap_or_else(|error| error.into_inner());
    // 这次没看的盘（只找了一部分、移动硬盘没接上）照旧记着
    let others = memory.files.iter().filter(|seen| !seen.is_on(letters));
    files.extend(others.cloned());
    let others = memory.drives.iter();
    drives.extend(others.filter(|drive| !letters.contains(&drive.letter)));
    // 能安装的排在前面：只留一部分时不会把它们挤掉
    files.sort_by_key(|seen| seen.systems.is_empty());
    files.truncate(MAX_KNOWN);
    Memory { files, drives }
}

/// 找一个盘；返回下次从哪里接着读（没有变更日志时是 None）
fn search_drive(
    letter: char,
    memory: &Memory,
    fresh: bool,
    cancel: &AtomicBool,
    check: &dyn Fn(String),
    found: &(dyn Fn(String) + Sync),
) -> Option<Progress> {
    // 没接上的移动硬盘、读不了的盘：上次找到的由最后的清点去掉
    let drive = lr_core::drive_choice::drive(letter)?;
    let here = |seen: &&Seen| seen.is_on(&[letter]);
    // 先核对上次看过的：只问大小和修改时间，没变就不打开
    for seen in memory.files.iter().filter(here) {
        check(seen.path.clone());
    }
    let now = unix_now();
    let last = memory.drives.iter().find(|drive| drive.letter == letter);
    if let Some(last) = last.filter(|last| !fresh && now.abs_diff(last.full_at) < FULL_EVERY) {
        if let Some(changes) = file_index::changes(letter, last.mark, &is_image_name, cancel) {
            let images = memory.files.iter().filter(here);
            let lost = images
                .filter(|seen| !seen.systems.is_empty())
                .any(|seen| !Path::new(&seen.path).exists());
            // 文件夹改过名，又有镜像找不到了：多半是跟着挪走了，要重新找
            if !(changes.folders_moved && lost) {
                for path in changes.files {
                    found(path);
                }
                return Some(Progress {
                    mark: changes.mark,
                    ..*last
                });
            }
        }
    }
    // 位置要在开始读之前记下，读的时候新增的文件下次才不会漏
    let mark = file_index::mark(letter);
    likely(Path::new(&format!("{letter}:\\")), cancel, found);
    let threads = file_index::threads_for(drive.media);
    file_index::find_files(letter, threads, &is_image_name, cancel, found);
    mark.filter(|_| !cancel.load(Ordering::Relaxed))
        .map(|mark| Progress {
            letter,
            mark,
            full_at: now,
        })
}

/// 先看镜像通常放的地方：从根目录往下几级（包括各用户的“下载”和桌面），跳过系统和程序自己的文件夹。
/// 几十毫秒就有结果，整个盘随后再读
fn likely(root: &Path, cancel: &AtomicBool, found: &dyn Fn(String)) {
    let started = Instant::now();
    let mut queue = VecDeque::from([(root.to_path_buf(), 0)]);
    while let Some((folder, depth)) = queue.pop_front() {
        if cancel.load(Ordering::Relaxed) || started.elapsed() > LIKELY_TIME {
            return;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            if kind.is_dir() {
                if depth < LIKELY_DEPTH && !unlikely(&name) {
                    queue.push_back((entry.path(), depth + 1));
                }
            } else if is_image_name(&name) {
                found(entry.path().to_string_lossy().into_owned());
            }
        }
    }
}

/// 不会有人把镜像放进去的文件夹；里面东西很多，先跳过
fn unlikely(name: &str) -> bool {
    name.starts_with(['.', '$'])
        || [
            "windows",
            "program files",
            "program files (x86)",
            "programdata",
            "appdata",
            "system volume information",
            "node_modules",
            "perflogs",
        ]
        .iter()
        .any(|known| name.eq_ignore_ascii_case(known))
}

/// 确认一个文件；不值得记住的（太小、在云端、读不了）返回 None
fn look(path: String, known: Option<&Seen>) -> Option<Seen> {
    let metadata = std::fs::metadata(&path).ok()?;
    if metadata.len() < MIN_BYTES || is_cloud_only(&metadata) {
        return None;
    }
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |time| u64::try_from(time.as_millis()).unwrap_or(0));
    if let Some(known) = known {
        if known.bytes == metadata.len() && known.modified == modified {
            return Some(Seen {
                path,
                ..known.clone()
            });
        }
    }
    let systems = installable_systems(Path::new(&path)).unwrap_or_default();
    Some(Seen {
        path,
        bytes: metadata.len(),
        modified,
        systems,
    })
}

/// 只在云端、还没下载到本机的文件：读它会触发下载
#[cfg(windows)]
pub(crate) fn is_cloud_only(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    metadata.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(not(windows))]
pub(crate) fn is_cloud_only(_: &std::fs::Metadata) -> bool {
    false
}

/// 镜像里能安装的系统的名称；一个都没有（PE、启动盘、损坏、不认识）时返回 None
pub fn installable_systems(path: &Path) -> Option<Vec<String>> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let mut read = |offset: u64, size: usize| -> std::io::Result<Vec<u8>> {
        let mut bytes = vec![0; size];
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    };
    match extension.as_str() {
        "wim" | "esd" | "swm" => {
            let systems = systems_in_wim(length, &mut read)?;
            let names: Vec<String> = systems
                .into_iter()
                .filter(|system| !(system.small && is_pe(path, system.index)))
                .map(|system| system.name)
                .collect();
            (!names.is_empty()).then_some(names)
        }
        "iso" => systems_in_iso(length, &mut read),
        "gho" => {
            let head = read(0, 2).ok()?;
            (head == [0xFE, 0xEF]).then(|| vec![crate::tr!("Ghost 镜像")])
        }
        _ => None,
    }
}

type ReadAt<'a> = &'a mut dyn FnMut(u64, usize) -> std::io::Result<Vec<u8>>;

#[derive(Debug, PartialEq, Eq)]
struct System {
    index: u32,
    name: String,
    /// 小得不像完整的系统
    small: bool,
}

/// 看看里面有没有只有 PE 才有的文件。自己做的 PE 元数据常常写成“Windows 10 企业版”，只看元数据认不出来
fn is_pe(path: &Path, index: u32) -> bool {
    lr_core::wimlib::WimlibManager::new()
        .and_then(|wim| wim.image_contains_any_path(&path.to_string_lossy(), index, &PE_FILES))
        .unwrap_or_else(|error| {
            log::warn!("[SEARCH] 没能确认 {} 是不是 PE: {error}", path.display());
            false
        })
}

fn systems_in_wim(length: u64, read: ReadAt) -> Option<Vec<System>> {
    let header = read(0, WIM_HEADER_SIZE).ok()?;
    // 分卷镜像只看第一卷，后面的卷没有完整信息
    if header.get(40..42)? != 1_u16.to_le_bytes() {
        return None;
    }
    // 标了“从这里启动”的是 PE：`bootmgr` 把它载入内存启动，要安装的系统不会这样标
    let bootable = u32::from_le_bytes(header.get(120..124)?.try_into().ok()?);
    let resource = parse_wim_xml_resource(&header, Some(length)).ok()?;
    if resource.stored_size == 0 || resource.stored_size > MAX_WIM_XML_BYTES {
        return None;
    }
    let xml = read(resource.offset, resource.stored_size as usize).ok()?;
    let xml = decode_wim_xml(&xml).ok()?;
    let systems: Vec<System> = parse_image_info_from_xml(&xml)
        .into_iter()
        .filter(|image| image.index != bootable)
        .map(|image| super::dism::ImageInfo {
            index: image.index,
            name: image.name,
            size_bytes: image.size_bytes,
            hard_link_bytes: image.hard_link_bytes,
            installation_type: image.installation_type,
            major_version: image.major_version,
            minor_version: image.minor_version,
            build: image.build,
            architecture: image.architecture,
            image_type: image.image_type,
            verified_installable: image.verified_installable,
        })
        // 与安装页用同一条规则，这里列出来的在安装页一定能选
        .filter(super::dism::is_installable_image)
        .map(|image| System {
            index: image.index,
            small: image.major_version.is_some_and(|major| major >= 6)
                && image.size_bytes < SMALL_SYSTEM,
            name: image.name,
        })
        .collect();
    (!systems.is_empty()).then_some(systems)
}

fn names(systems: Vec<System>) -> Vec<String> {
    systems.into_iter().map(|system| system.name).collect()
}

fn systems_in_iso(length: u64, read: ReadAt) -> Option<Vec<String>> {
    use super::remote_wim_metadata::{is_xp_setup_disc, locate_install_image};
    // 微软的镜像用 UDF；其他工具做的多是 ISO 9660
    for name in ["install.wim", "install.esd", "install.swm"] {
        match lr_core::udf::find_file(read, &["sources", name]) {
            Ok(Some(file)) => {
                return systems_in_wim(file.length, &mut |offset, size| {
                    read_extents(&file.extents, offset, size, read)
                })
                .map(names);
            }
            Ok(None) => {}
            // 不是 UDF：不用再试别的名字
            Err(_) => break,
        }
    }
    let descriptors = read(16 * SECTOR, 16 * SECTOR as usize).ok()?;
    let mut fetch = |start: u64, end: u64| -> anyhow::Result<Vec<u8>> {
        let size = usize::try_from(end.saturating_sub(start) + 1)?;
        Ok(read(start, size)?)
    };
    if let Ok((size, extents)) = locate_install_image(&descriptors, length, &mut fetch) {
        return systems_in_wim(size, &mut |offset, count| {
            read_extents(&extents, offset, count, read)
        })
        .map(names);
    }
    is_xp_setup_disc(&descriptors, length, &mut fetch).then(|| vec!["Windows XP / 2003".to_owned()])
}

/// 读分成几段存放的文件
fn read_extents(
    extents: &[(u64, u64)],
    offset: u64,
    size: usize,
    read: ReadAt,
) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(size);
    let mut skip = offset;
    for (start, length) in extents {
        if skip >= *length {
            skip -= length;
            continue;
        }
        let count = (length - skip).min((size - out.len()) as u64);
        out.extend(read(start + skip, count as usize)?);
        skip = 0;
        if out.len() == size {
            return Ok(out);
        }
    }
    Err(std::io::ErrorKind::UnexpectedEof.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 只有文件头和元数据的 WIM
    fn wim(images: &[(&str, &str)]) -> Vec<u8> {
        let list: String = images
            .iter()
            .enumerate()
            .map(|(at, (name, kind))| {
                format!(
                    "<IMAGE INDEX=\"{}\"><NAME>{name}</NAME><WINDOWS><ARCH>9</ARCH>\
                     <EDITIONID>Professional</EDITIONID><INSTALLATIONTYPE>{kind}</INSTALLATIONTYPE>\
                     <VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>26100</BUILD></VERSION></WINDOWS>\
                     <TOTALBYTES>9000000000</TOTALBYTES></IMAGE>",
                    at + 1
                )
            })
            .collect();
        let mut xml = vec![0xFF, 0xFE];
        xml.extend(
            format!("<WIM>{list}</WIM>")
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        let mut header = vec![0; WIM_HEADER_SIZE];
        header[..8].copy_from_slice(b"MSWIM\0\0\0");
        header[8..12].copy_from_slice(&(WIM_HEADER_SIZE as u32).to_le_bytes());
        header[12..16].copy_from_slice(&0x0001_0D00_u32.to_le_bytes());
        header[40..42].copy_from_slice(&1_u16.to_le_bytes());
        header[42..44].copy_from_slice(&1_u16.to_le_bytes());
        header[44..48].copy_from_slice(&(images.len() as u32).to_le_bytes());
        // XML 资源：7 字节大小 + 标志、偏移、原始大小
        let size = xml.len() as u64;
        header[72..80].copy_from_slice(&(size | 2 << 56).to_le_bytes());
        header[80..88].copy_from_slice(&(WIM_HEADER_SIZE as u64).to_le_bytes());
        header[88..96].copy_from_slice(&size.to_le_bytes());
        header.extend(xml);
        header
    }
    fn systems(bytes: &[u8]) -> Option<Vec<String>> {
        look_inside(bytes).map(super::names)
    }
    fn look_inside(bytes: &[u8]) -> Option<Vec<System>> {
        systems_in_wim(bytes.len() as u64, &mut |offset, size| {
            bytes
                .get(offset as usize..offset as usize + size)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| std::io::ErrorKind::UnexpectedEof.into())
        })
    }

    #[test]
    fn only_installable_systems_count() {
        let install = wim(&[
            ("Windows Setup Media", "WindowsPE"),
            ("Windows 11 专业版", "Client"),
            ("Windows 11 家庭版", "Client"),
        ]);
        let names = systems(&install).unwrap();
        assert_eq!(names, ["Windows 11 专业版", "Windows 11 家庭版"]);
        // PE 镜像不显示
        assert_eq!(
            systems(&wim(&[("Microsoft Windows PE (x64)", "WindowsPE")])),
            None
        );
        // 自己做的 PE：元数据写成普通的 Windows，但标了从第 1 个映像启动
        let mut custom = wim(&[("LetRecovery", "Client"), ("Windows 11 专业版", "Client")]);
        custom[120..124].copy_from_slice(&1_u32.to_le_bytes());
        assert_eq!(systems(&custom).unwrap(), ["Windows 11 专业版"]);
        // 分卷的第二卷、不是 WIM 的文件
        let mut second = install.clone();
        second[40] = 2;
        assert_eq!(systems(&second), None);
        assert_eq!(systems(&[0; 4096]), None);
    }

    #[test]
    fn a_system_that_is_too_small_is_checked_again() {
        let full = wim(&[("Windows 11 专业版", "Client")]);
        assert!(!look_inside(&full).unwrap()[0].small);
        // 没标启动的 PE，和精简过的系统一样小：要打开看里面的文件
        let slim: Vec<u8> = {
            let from: Vec<u8> = "9000000000"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect();
            let to: Vec<u8> = "0900000000"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect();
            let at = full.windows(from.len()).position(|w| w == from).unwrap();
            let mut out = full.clone();
            out[at..at + to.len()].copy_from_slice(&to);
            out
        };
        assert!(look_inside(&slim).unwrap()[0].small);
    }

    #[test]
    fn files_seen_before_are_not_opened_again() {
        let folder = std::env::temp_dir().join(format!("lr-found-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("a.wim");
        // 稀疏文件：够大，但不是 WIM
        File::create(&file).unwrap().set_len(MIN_BYTES).unwrap();
        let path = file.to_string_lossy().into_owned();
        let first = look(path.clone(), None).unwrap();
        assert!(first.systems.is_empty());
        let known = Seen {
            systems: vec!["Windows 11".into()],
            ..first
        };
        assert_eq!(look(path.clone(), Some(&known)).unwrap(), known);
        // 变过大小就重新看
        File::create(&file).unwrap().set_len(MIN_BYTES * 2).unwrap();
        assert!(look(path.clone(), Some(&known)).unwrap().systems.is_empty());
        let memory = Memory {
            files: vec![known],
            drives: vec![Progress {
                letter: 'D',
                mark: Mark {
                    journal: 7,
                    next: 42,
                },
                full_at: 1,
            }],
        };
        let saved = folder.join("cache").join("images.json");
        memory.save(&saved).unwrap();
        let loaded = Memory::load(&saved);
        assert_eq!(loaded.files, memory.files);
        assert_eq!(loaded.drives, memory.drives);
        // 缓存里的直接就能显示；只有读过的盘才能靠变更日志
        let letter = path.chars().next().unwrap().to_ascii_uppercase();
        assert_eq!(loaded.images(&[letter]).len(), 1);
        assert!(loaded.images(&['!']).is_empty());
        assert!(loaded.covers('D') && !loaded.covers('C'));
        // 旧版的缓存没有盘的进度
        std::fs::write(&saved, br#"{"files":[]}"#).unwrap();
        assert!(Memory::load(&saved).drives.is_empty());
        assert!(Memory::load(&folder.join("none")).files.is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_usual_places_are_looked_at_first() {
        let root = std::env::temp_dir().join(format!("lr-likely-{}", std::process::id()));
        for folder in [
            "系统/Win11",
            "Users/小明/Downloads",
            "Windows/Temp",
            "a/b/c/d",
        ] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        for file in [
            "a.iso",
            "系统/Win11/b.wim",
            "Users/小明/Downloads/c.esd",
            "Users/小明/Downloads/c.txt",
            "Windows/Temp/d.iso",
            "a/b/c/d/e.iso",
        ] {
            std::fs::write(root.join(file), b"").unwrap();
        }
        let found = Mutex::new(Vec::new());
        likely(&root, &AtomicBool::new(false), &|path| {
            let name = Path::new(&path).file_name().unwrap().to_os_string();
            lock(&found).push(name.to_string_lossy().into_owned());
        });
        let mut found = found.into_inner().unwrap();
        found.sort();
        // 系统文件夹和太深的留给后面读整个盘
        assert_eq!(found, ["a.iso", "b.wim", "c.esd"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn names_and_folders_are_filtered() {
        for name in ["a.iso", "INSTALL.WIM", "x.Esd", "b.gho", "c.swm"] {
            assert!(is_image_name(name), "{name}");
        }
        for name in ["a.iso.txt", "iso", "b.ghs", "c.vhd"] {
            assert!(!is_image_name(name), "{name}");
        }
        assert!(ignored(r"C:\Windows\System32\Recovery\Winre.wim"));
        assert!(ignored(r"D:\$RECYCLE.BIN\S-1-5\$R1.iso"));
        assert!(ignored(r"C:\$WINDOWS.~BT\Sources\Install.esd"));
        assert!(!ignored(r"D:\系统\Win11.iso"));
    }

    #[test]
    fn files_in_several_pieces_read_as_one() {
        let data: Vec<u8> = (0..100).collect();
        let mut read = |offset: u64, size: usize| -> std::io::Result<Vec<u8>> {
            Ok(data[offset as usize..offset as usize + size].to_vec())
        };
        let extents = [(10, 5), (50, 5)];
        assert_eq!(
            read_extents(&extents, 3, 4, &mut read).unwrap(),
            [13, 14, 50, 51]
        );
        assert_eq!(read_extents(&extents, 6, 2, &mut read).unwrap(), [51, 52]);
        assert!(read_extents(&extents, 8, 5, &mut read).is_err());
    }
}
