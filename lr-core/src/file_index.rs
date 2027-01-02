// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 快速查找文件：先把每个盘上的文件名列出来，再在内存里查。
//!
//! NTFS 盘直接读文件表（`FSCTL_ENUM_USN_DATA`，与 Everything 的做法相同），上百万个文件几秒就能列完；固态硬盘分成几段
//! 同时读，机械硬盘从头到尾读一遍。其他格式的盘（U 盘常见的 exFAT、FAT32）逐个文件夹读。索引只有名称和所在文件夹，
//! 大小和时间在显示时再查。只找某一类文件时用 [`find_files`]：不建索引，读到一个报告一个。
//!
//! 整张文件表读过一遍以后，下次只要从变更日志（`FSCTL_READ_USN_JOURNAL`）里看这段时间多了什么，见 [`changes`]：
//! 读几十毫秒的记录，代替读几百 MB 的文件表。
//!
//! 只读，不改动任何东西，也不会替用户打开 NTFS 的变更日志。需要管理员权限。
use std::cmp::Reverse;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::data_staging::StorageMedia;

/// 上级就是磁盘根目录
const ROOT: u32 = u32::MAX;
/// 找不到上级（NTFS 自己的元数据文件等），不显示
const ORPHAN: u32 = u32::MAX - 1;
/// NTFS 根目录的文件号
const NTFS_ROOT: u64 = 5;
/// 文件号的低 48 位是记录号，高 16 位是序列号
const RECORD_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
/// 路径最多多少级，防止损坏的文件表绕圈
const MAX_DEPTH: usize = 256;
/// 文件号不会比这更大（2.7 亿个文件）
const MAX_RECORDS: u64 = 1 << 28;
/// 分段读时一段有多少条记录（一条 1 KB，一段约 64 MB）
const CHUNK: u64 = 1 << 16;
/// 一次读多大
const BLOCK: usize = 1 << 20;

#[derive(Clone, Copy)]
struct Entry {
    /// 名称在 `names` 里的位置和长度（字节）
    name: u32,
    length: u16,
    folder: bool,
    /// 上级文件夹在 `entries` 里的序号，或 [`ROOT`]、[`ORPHAN`]
    parent: u32,
}

/// 一个盘上的文件名
pub struct VolumeIndex {
    letter: char,
    names: String,
    entries: Vec<Entry>,
}

/// 边读边攒：文件夹全部要（拼路径用），文件只留 `keep` 认可的
struct Builder<'a> {
    keep: &'a (dyn Fn(&str) -> bool + Sync),
    names: String,
    entries: Vec<Entry>,
    parents: Vec<u64>,
    /// 文件夹：(文件号, 在 `entries` 里的序号)
    folders: Vec<(u64, u32)>,
}

impl<'a> Builder<'a> {
    fn new(keep: &'a (dyn Fn(&str) -> bool + Sync)) -> Self {
        Self {
            keep,
            names: String::new(),
            entries: Vec::new(),
            parents: Vec::new(),
            folders: Vec::new(),
        }
    }

    /// `write` 把名称接在后面。上百万个名称不值得每个都另外分配一次
    fn add_with(&mut self, id: u64, parent: u64, folder: bool, write: impl FnOnce(&mut String)) {
        let start = self.names.len();
        write(&mut self.names);
        let name = &self.names[start..];
        let index = self.entries.len() as u32;
        let (Ok(at), Ok(length)) = (u32::try_from(start), u16::try_from(name.len())) else {
            self.names.truncate(start);
            return;
        };
        if index >= ORPHAN || (!folder && !(self.keep)(name)) {
            self.names.truncate(start);
            return;
        }
        self.entries.push(Entry {
            name: at,
            length,
            folder,
            parent: ORPHAN,
        });
        self.parents.push(parent);
        if folder {
            self.folders.push((id, index));
        }
    }

    fn add(&mut self, id: u64, parent: u64, folder: bool, name: &str) {
        self.add_with(id, parent, folder, |names| names.push_str(name));
    }

    /// 接上另一段的内容
    fn append(&mut self, other: Builder) {
        let (Ok(names), entries) = (u32::try_from(self.names.len()), self.entries.len()) else {
            return;
        };
        // 名称总共超过 4 GB、条目超过 42 亿个时，后面的不要了
        if u32::try_from(self.names.len() + other.names.len()).is_err()
            || entries + other.entries.len() >= ORPHAN as usize
        {
            return;
        }
        self.names.push_str(&other.names);
        self.entries.extend(other.entries.iter().map(|entry| Entry {
            name: entry.name + names,
            ..*entry
        }));
        self.parents.extend(other.parents);
        self.folders.extend(
            other
                .folders
                .iter()
                .map(|(id, index)| (*id, index + entries as u32)),
        );
    }

    /// `root` 是根目录的编号
    fn finish(mut self, letter: char, root: u64) -> VolumeIndex {
        // 文件号是连着的，直接当下标用，比散列表快得多
        let most = self.folders.iter().map(|(id, _)| *id).max().unwrap_or(0);
        let mut place = vec![ORPHAN; (most.min(MAX_RECORDS) + 1) as usize];
        for (id, index) in &self.folders {
            if let Some(slot) = place.get_mut(*id as usize) {
                *slot = *index;
            }
        }
        for (entry, parent) in self.entries.iter_mut().zip(&self.parents) {
            entry.parent = if *parent == root {
                ROOT
            } else {
                usize::try_from(*parent)
                    .ok()
                    .and_then(|at| place.get(at))
                    .copied()
                    .unwrap_or(ORPHAN)
            };
        }
        self.names.shrink_to_fit();
        self.entries.shrink_to_fit();
        VolumeIndex {
            letter,
            names: self.names,
            entries: self.entries,
        }
    }
}

/// 读这种盘时同时用几个线程：固态硬盘同时读几处更快，机械硬盘来回移动磁头反而更慢
pub fn threads_for(media: StorageMedia) -> usize {
    match media {
        StorageMedia::SolidState => std::thread::available_parallelism()
            .map_or(4, usize::from)
            .clamp(2, 8),
        _ => 1,
    }
}

/// 在一个盘上找名称符合 `wanted` 的文件，读到一个报告一个（可能来自不同线程）。同一个文件偶尔会报告两次
pub fn find_files(
    letter: char,
    threads: usize,
    wanted: &(dyn Fn(&str) -> bool + Sync),
    cancel: &AtomicBool,
    found: &(dyn Fn(String) + Sync),
) {
    let missed = AtomicBool::new(false);
    let direct = table::Paths::open(letter).and_then(|paths| {
        let visit = |name: &mut String, record: Record| {
            if record.folder {
                return;
            }
            name.clear();
            push_utf16(name, record.name);
            if wanted(name) {
                match paths.get(record.reference) {
                    Some(path) => found(path),
                    None => missed.store(true, Ordering::Relaxed),
                }
            }
        };
        scan(
            &|| table::Volume::open(letter),
            threads,
            cancel,
            &String::new,
            &visit,
            &|_| {},
        )
    });
    if let Err(error) = &direct {
        log::info!("[INDEX] {letter}: 不能直接读文件表: {error}");
    }
    if cancel.load(Ordering::Relaxed) || (direct.is_ok() && !missed.into_inner()) {
        return;
    }
    // 不是 NTFS，或者有的文件问不出路径：建索引再拼
    if let Some(index) = VolumeIndex::read(letter, threads, wanted, cancel, &|_| {}) {
        for path in index.files().filter_map(|at| index.path(at)) {
            found(path);
        }
    }
}

// ───────────────────────────── 变更日志 ─────────────────────────────

/// 新建、改名、改内容。这几种以外的变化不会多出文件
const REASONS: u32 = REASON_CREATE | REASON_RENAME | 0x1 | 0x2 | 0x4;
const REASON_CREATE: u32 = 0x100;
/// `USN_REASON_RENAME_NEW_NAME`：改名或者挪到别的文件夹以后的新名字
const REASON_RENAME: u32 = 0x2000;

/// 变更日志读到哪里了，下次从这里接着读
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    /// 日志的编号；格式化、重建日志以后就不同
    pub journal: u64,
    /// 下一条记录的位置
    pub next: i64,
}

/// [`Mark`] 以来的变化
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// 新建、改名、改过内容，并且现在还在的文件
    pub files: Vec<String>,
    /// 有文件夹改过名或者挪过位置：里面文件的路径都跟着变了，日志里不会逐个列出来
    pub folders_moved: bool,
    pub mark: Mark,
}

/// 现在读到哪里；没有变更日志（不是 NTFS、日志没打开）时返回 None。
/// 要在读整张文件表之前取，这样读的过程里新增的文件下次也不会漏
pub fn mark(letter: char) -> Option<Mark> {
    let state = table::Volume::open(letter).ok()?.state()?;
    Some(Mark {
        journal: state.id,
        next: state.next,
    })
}

/// 从 `since` 接着读变更日志，找出名称符合 `wanted` 的文件。日志没打开、重建过，或者 `since` 之后的记录已经被新的盖掉时
/// 返回 None，这时只能重新读整张文件表
pub fn changes(
    letter: char,
    since: Mark,
    wanted: &dyn Fn(&str) -> bool,
    cancel: &AtomicBool,
) -> Option<Changes> {
    let volume = table::Volume::open(letter).ok()?;
    let (references, folders_moved, mark) = read_journal(&volume, since, wanted, cancel)?;
    let paths = table::Paths::open(letter).ok()?;
    Some(Changes {
        // 之后又被删掉的问不出路径，不用管
        files: references
            .into_iter()
            .filter_map(|reference| paths.get(reference))
            .collect(),
        folders_moved,
        mark,
    })
}

/// 变更日志的编号和范围
#[derive(Clone, Copy, Debug)]
struct JournalState {
    id: u64,
    first: i64,
    next: i64,
}

/// 变更日志：Windows 上是 `FSCTL_READ_USN_JOURNAL`，测试时在内存里造
trait Journal {
    fn state(&self) -> Option<JournalState>;
    /// 从 `start` 开始读一块（[`parse_block`] 的格式），返回字节数；没有新记录时只有开头的 8 字节
    fn read(&self, id: u64, start: i64, buffer: &mut [u8]) -> std::io::Result<usize>;
}

/// 返回 (文件号, 有没有文件夹改过名, 读到哪里)
fn read_journal(
    journal: &impl Journal,
    since: Mark,
    wanted: &dyn Fn(&str) -> bool,
    cancel: &AtomicBool,
) -> Option<(Vec<u64>, bool, Mark)> {
    let state = journal.state()?;
    if state.id != since.journal || since.next < state.first || since.next > state.next {
        return None;
    }
    let mut buffer = vec![0; BLOCK];
    let mut name = String::new();
    let mut found = Vec::new();
    let mut moved = false;
    let mut at = since.next;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let size = journal.read(state.id, at, &mut buffer).ok()?;
        let next = parse_block(&buffer[..size.min(BLOCK)], &mut |record| {
            if record.reason & REASONS == 0 {
                return;
            }
            if record.folder {
                moved |= record.reason & REASON_RENAME != 0;
                return;
            }
            name.clear();
            push_utf16(&mut name, record.name);
            if wanted(&name) {
                found.push(record.reference);
            }
        })?;
        let next = i64::try_from(next).ok()?;
        if size <= 8 || next <= at {
            break;
        }
        at = next;
    }
    // 下载、复制一个大文件会留下很多条记录
    found.sort_unstable();
    found.dedup();
    let mark = Mark {
        journal: state.id,
        next: at,
    };
    Some((found, moved, mark))
}

impl VolumeIndex {
    /// 读一个盘；`threads` 见 [`threads_for`]，`keep` 决定留下哪些文件，`progress` 收到目前为止看过多少个。
    /// 取消或读不了时返回 None
    pub fn read(
        letter: char,
        threads: usize,
        keep: &(dyn Fn(&str) -> bool + Sync),
        cancel: &AtomicBool,
        progress: &(dyn Fn(usize) + Sync),
    ) -> Option<VolumeIndex> {
        let parts = scan(
            &|| table::Volume::open(letter),
            threads,
            cancel,
            &|| Builder::new(keep),
            &|builder, record| {
                builder.add_with(record.id, record.parent, record.folder, |names| {
                    push_utf16(names, record.name);
                });
            },
            progress,
        );
        match parts {
            Ok(_) if cancel.load(Ordering::Relaxed) => return None,
            Ok(parts) => {
                let mut parts = parts.into_iter();
                let mut builder = parts.next()?;
                parts.for_each(|part| builder.append(part));
                return Some(builder.finish(letter, NTFS_ROOT));
            }
            Err(error) => {
                log::info!("[INDEX] {letter}: 不能直接读文件表，改为逐个文件夹读: {error}");
            }
        }
        let root = PathBuf::from(format!("{letter}:\\"));
        let mut builder = Builder::new(keep);
        walk(&root, cancel, &mut builder, progress);
        (!cancel.load(Ordering::Relaxed)).then(|| builder.finish(letter, 0))
    }

    pub fn letter(&self) -> char {
        self.letter
    }

    /// 文件和文件夹的总数
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn name_of(&self, entry: &Entry) -> &str {
        let start = entry.name as usize;
        &self.names[start..start + usize::from(entry.length)]
    }

    pub fn name(&self, index: u32) -> &str {
        self.name_of(&self.entries[index as usize])
    }

    pub fn is_folder(&self, index: u32) -> bool {
        self.entries[index as usize].folder
    }

    /// 完整路径；上级不全时返回 None
    pub fn path(&self, index: u32) -> Option<String> {
        let mut parts = Vec::new();
        let mut at = index;
        while at != ROOT {
            if at == ORPHAN || parts.len() >= MAX_DEPTH {
                return None;
            }
            let entry = &self.entries[at as usize];
            parts.push(self.name_of(entry));
            at = entry.parent;
        }
        let mut path = format!("{}:", self.letter);
        for part in parts.iter().rev() {
            path.push('\\');
            path.push_str(part);
        }
        Some(path)
    }

    /// 全部文件（不含文件夹）
    pub fn files(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.entries.len() as u32).filter(move |index| !self.is_folder(*index))
    }
}

// ───────────────────────────── 查找 ─────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    /// 名称里含有（已转成小写）
    Contains(String),
    /// 带 `*`、`?` 的整个名称
    Pattern(Vec<char>),
    /// 路径里含有：写了 `\` 的词
    Path(String),
}

/// 查什么。几个词用空格分开，都要满足；带空格的词用引号括起来；`*` `?` 是通配符；含 `\` 的词在整个路径里找
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    terms: Vec<Term>,
    /// 只要这些扩展名（小写，不带点）；空 = 不限
    extensions: Vec<String>,
    folders_only: bool,
}

impl Query {
    pub fn parse(text: &str) -> Query {
        let mut query = Query::default();
        for word in words(text) {
            let word = word.to_lowercase().replace('/', "\\");
            if let Some(list) = word.strip_prefix("ext:") {
                query.add_extensions(list.split([';', ',']));
            } else if let Some(extension) = word
                .strip_prefix("*.")
                .filter(|e| !e.is_empty() && !e.contains(['*', '?', '.', '\\']))
            {
                query.add_extensions([extension]);
            } else if word.contains('\\') {
                query.terms.push(Term::Path(word));
            } else if word.contains(['*', '?']) {
                query.terms.push(Term::Pattern(word.chars().collect()));
            } else {
                query.terms.push(Term::Contains(word));
            }
        }
        query
    }

    fn add_extensions<'a>(&mut self, list: impl IntoIterator<Item = &'a str>) {
        self.extensions.extend(
            list.into_iter()
                .map(|e| e.trim().trim_start_matches('.').to_lowercase())
                .filter(|e| !e.is_empty()),
        );
    }

    /// 只在这些扩展名里找（类别筛选）；用户自己写了扩展名时以用户的为准
    pub fn only(mut self, extensions: &[&str]) -> Query {
        if self.extensions.is_empty() {
            self.add_extensions(extensions.iter().copied());
        }
        self
    }

    pub fn folders(mut self) -> Query {
        self.folders_only = true;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty() && self.extensions.is_empty()
    }

    /// 符合时返回匹配的好坏（越小越好）：名称相同、以它开头、单词开头、其他
    fn rank(&self, index: &VolumeIndex, at: u32, entry: &Entry) -> Option<u8> {
        if self.folders_only && !entry.folder {
            return None;
        }
        let name = index.name_of(entry);
        if !self.extensions.is_empty() {
            let extension = name.rsplit_once('.').map(|(_, e)| e)?;
            if entry.folder || !self.extensions.iter().any(|e| same(extension, e)) {
                return None;
            }
        }
        let mut best = 3;
        let mut path = None;
        for term in &self.terms {
            match term {
                Term::Contains(word) => {
                    let position = find(name, word)?;
                    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
                    let rank = if position == 0
                        && (word.len() == name.len() || word.len() == stem.len())
                    {
                        0
                    } else if position == 0 {
                        1
                    } else if name
                        .get(..position)
                        .is_some_and(|before| before.ends_with(|c: char| !c.is_alphanumeric()))
                    {
                        2
                    } else {
                        3
                    };
                    best = best.min(rank);
                }
                Term::Pattern(pattern) => {
                    let lower: Vec<char> = name.to_lowercase().chars().collect();
                    if !matches_pattern(&lower, pattern) {
                        return None;
                    }
                }
                Term::Path(word) => {
                    if path.is_none() {
                        path = Some(index.path(at)?.to_lowercase());
                    }
                    if !path
                        .as_ref()
                        .is_some_and(|path| path.contains(word.as_str()))
                    {
                        return None;
                    }
                }
            }
        }
        Some(best)
    }
}

/// 按空格分词，引号里的空格保留
fn words(text: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => out.push(String::new()),
            c => out.last_mut().expect("word").push(c),
        }
    }
    out.retain(|word| !word.trim().is_empty());
    out
}

/// 忽略大小写比较；`lower` 已经是小写
fn same(text: &str, lower: &str) -> bool {
    text.len() == lower.len() && find(text, lower) == Some(0)
}

/// 在 `text` 里找 `lower`（已经是小写），忽略大小写。返回字节位置
fn find(text: &str, lower: &str) -> Option<usize> {
    // 除英文字母外还有大小写之分的文字（é、Д……）要整个转换；中日韩文字和数字没有大小写，按字节比较即可
    if lower
        .chars()
        .any(|c| !c.is_ascii() && c.is_alphabetic() && c.to_uppercase().next() != Some(c))
    {
        return text.to_lowercase().find(lower);
    }
    let (text, lower) = (text.as_bytes(), lower.as_bytes());
    let first = *lower.first()?;
    if text.len() < lower.len() {
        return None;
    }
    (0..=text.len() - lower.len()).find(|at| {
        text[*at].to_ascii_lowercase() == first
            && text[*at..*at + lower.len()]
                .iter()
                .zip(lower)
                .all(|(a, b)| a.to_ascii_lowercase() == *b)
    })
}

/// `*` 任意多个字符，`?` 任意一个
fn matches_pattern(text: &[char], pattern: &[char]) -> bool {
    let (mut t, mut p) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, t));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            t += 1;
            p += 1;
        } else if let Some((at, from)) = star {
            star = Some((at, from + 1));
            p = at + 1;
            t = from + 1;
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// 一条结果：第几个盘的第几项
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub volume: usize,
    pub entry: u32,
}

/// 查找；返回 (总数, 最相关的 `limit` 条)。`cancel` 变为 true 时提前结束，返回 None
pub fn search(
    volumes: &[VolumeIndex],
    query: &Query,
    limit: usize,
    cancel: &AtomicBool,
) -> Option<(usize, Vec<Hit>)> {
    const CHUNK: usize = 1 << 16;
    // 没有条件时不列出整块硬盘
    if query.is_empty() && !query.folders_only {
        return Some((0, Vec::new()));
    }
    type Found = (u8, u16, Reverse<u32>, Hit);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 8));
    let jobs: Vec<(usize, usize)> = volumes
        .iter()
        .enumerate()
        .flat_map(|(volume, index)| {
            (0..index.len())
                .step_by(CHUNK)
                .map(move |from| (volume, from))
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut found: Vec<Found> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut out: Vec<Found> = Vec::new();
                    while let Some((volume, from)) = jobs.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let index = &volumes[*volume];
                        let to = (from + CHUNK).min(index.len());
                        for at in *from..to {
                            let entry = &index.entries[at];
                            if entry.parent == ORPHAN {
                                continue;
                            }
                            if let Some(rank) = query.rank(index, at as u32, entry) {
                                let hit = Hit {
                                    volume: *volume,
                                    entry: at as u32,
                                };
                                // 名称越短越可能是要找的；其余的后建立的在前
                                out.push((rank, entry.length, Reverse(at as u32), hit));
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_default())
            .collect()
    });
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    let total = found.len();
    let key = |f: &Found| (f.0, f.1, f.2, f.3.volume);
    if found.len() > limit && limit > 0 {
        found.select_nth_unstable_by_key(limit - 1, key);
        found.truncate(limit);
    }
    found.sort_unstable_by_key(key);
    Some((total, found.into_iter().map(|f| f.3).collect()))
}

// ───────────────────────────── 读取 ─────────────────────────────

/// 逐个文件夹读；不跟随联接和符号链接
fn walk(
    root: &std::path::Path,
    cancel: &AtomicBool,
    builder: &mut Builder,
    progress: &(dyn Fn(usize) + Sync),
) {
    // 编号 0 是根目录，之后按发现的顺序编
    let mut stack = vec![(root.to_path_buf(), 0_u64)];
    let mut next = 1_u64;
    while let Some((folder, id)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name();
            let is_folder = kind.is_dir() && !is_link(&entry);
            builder.add(next, id, is_folder, &name.to_string_lossy());
            if is_folder {
                stack.push((entry.path(), next));
            }
            next += 1;
        }
        progress(next as usize);
    }
}

#[cfg(windows)]
fn is_link(entry: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    // DirEntry::metadata 不跟随链接
    entry.metadata().map_or(true, |m| {
        m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    })
}

#[cfg(not(windows))]
fn is_link(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().map_or(true, |kind| kind.is_symlink())
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

/// 文件表里的一条
struct Record<'a> {
    /// 记录号
    id: u64,
    /// 完整的文件号，打开文件时用
    reference: u64,
    parent: u64,
    folder: bool,
    /// 变更日志里是为什么记下这一条；读文件表时是 0
    reason: u32,
    /// 名称（UTF-16LE）
    name: &'a [u8],
}

/// 把 UTF-16LE 的名称接在后面。绝大多数名称只有英文，不用逐字转换
fn push_utf16(out: &mut String, name: &[u8]) {
    let pairs = name.chunks_exact(2);
    if pairs.clone().all(|pair| pair[1] == 0 && pair[0] < 0x80) {
        out.extend(pairs.map(|pair| char::from(pair[0])));
    } else {
        let units = pairs.map(|pair| u16::from_le_bytes([pair[0], pair[1]]));
        out.extend(char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)));
    }
}

/// 解析 `FSCTL_ENUM_USN_DATA` 返回的一块：开头 8 字节是下次的起点，后面是一条条 `USN_RECORD_V2`。
/// 返回下次的起点；内容不对时返回 None
fn parse_block(bytes: &[u8], visit: &mut dyn FnMut(Record)) -> Option<u64> {
    let next = u64_at(bytes, 0)?;
    let mut at = 8;
    while at + 60 <= bytes.len() {
        let record = &bytes[at..];
        let length = u32_at(record, 0)? as usize;
        if length < 60 || length > record.len() {
            return None;
        }
        if u16_at(record, 4)? == 2 {
            let reference = u64_at(record, 8)?;
            let size = usize::from(u16_at(record, 56)?);
            let offset = usize::from(u16_at(record, 58)?);
            let name = record.get(..length)?.get(offset..offset + size)?;
            let id = reference & RECORD_MASK;
            // 根目录自己不算
            if id != NTFS_ROOT {
                visit(Record {
                    id,
                    reference,
                    parent: u64_at(record, 16)? & RECORD_MASK,
                    folder: u32_at(record, 52)? & FILE_ATTRIBUTE_DIRECTORY != 0,
                    reason: u32_at(record, 40)?,
                    name,
                });
            }
        }
        at += length;
    }
    Some(next)
}

/// 文件表：Windows 上是 `FSCTL_ENUM_USN_DATA`，测试时在内存里造
trait Table {
    /// 记录号的上限；不知道时为 None，只能从头读到尾
    fn records(&self) -> Option<u64>;
    /// 从 `start` 号开始读一块（[`parse_block`] 的格式），返回字节数；后面没有了返回 0
    fn block(&self, start: u64, buffer: &mut [u8]) -> std::io::Result<usize>;
}

/// 读 `start..end` 号的记录，返回看过多少条
fn scan_range(
    table: &impl Table,
    (start, end): (u64, u64),
    buffer: &mut [u8],
    cancel: &AtomicBool,
    visit: &mut dyn FnMut(Record),
    progress: &dyn Fn(usize),
) -> std::io::Result<()> {
    let mut at = start;
    while !cancel.load(Ordering::Relaxed) {
        let size = table.block(at, buffer)?;
        if size <= 8 {
            return Ok(());
        }
        let mut seen = 0;
        let next = parse_block(&buffer[..size.min(buffer.len())], &mut |record| {
            // 一块可能越过这一段的末尾，后面的归下一段
            if (start..end).contains(&record.id) {
                seen += 1;
                visit(record);
            }
        })
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidData))?;
        progress(seen);
        let reached = next & RECORD_MASK;
        if reached <= at & RECORD_MASK || reached >= end {
            return Ok(());
        }
        at = next;
    }
    Ok(())
}

/// 读完整张表。`threads` 大于 1 时分成几段同时读；每一段用 `make` 建一份结果，按记录号的先后返回
fn scan<T: Table, S: Send>(
    open: &(dyn Fn() -> std::io::Result<T> + Sync),
    threads: usize,
    cancel: &AtomicBool,
    make: &(dyn Fn() -> S + Sync),
    visit: &(dyn Fn(&mut S, Record) + Sync),
    progress: &(dyn Fn(usize) + Sync),
) -> std::io::Result<Vec<S>> {
    let total = AtomicUsize::new(0);
    let count = |seen: usize| progress(total.fetch_add(seen, Ordering::Relaxed) + seen);
    let whole = open()?;
    let records = whole.records().filter(|_| threads > 1).unwrap_or(0);
    if records <= CHUNK {
        let mut out = make();
        let mut buffer = vec![0; BLOCK];
        scan_range(
            &whole,
            (0, u64::MAX),
            &mut buffer,
            cancel,
            &mut |record| visit(&mut out, record),
            &count,
        )?;
        return Ok(vec![out]);
    }
    drop(whole);
    let chunks = records.div_ceil(CHUNK);
    let next = AtomicU64::new(0);
    let parts: Mutex<Vec<(u64, S)>> = Mutex::new(Vec::new());
    let failure: Mutex<Option<std::io::Error>> = Mutex::new(None);
    let work = || -> std::io::Result<()> {
        // 同一个句柄上的请求会排队，每个线程各开一个才是真的同时读
        let table = open()?;
        let mut buffer = vec![0; BLOCK];
        while !cancel.load(Ordering::Relaxed) && lock(&failure).is_none() {
            let chunk = next.fetch_add(1, Ordering::Relaxed);
            if chunk >= chunks {
                break;
            }
            // 最后一段一直读到头：读的时候文件表可能又变长了
            let end = if chunk + 1 == chunks {
                u64::MAX
            } else {
                (chunk + 1) * CHUNK
            };
            let mut out = make();
            scan_range(
                &table,
                (chunk * CHUNK, end),
                &mut buffer,
                cancel,
                &mut |record| visit(&mut out, record),
                &count,
            )?;
            lock(&parts).push((chunk, out));
        }
        Ok(())
    };
    std::thread::scope(|scope| {
        for _ in 0..threads.min(chunks as usize) {
            scope.spawn(|| {
                if let Err(error) = work() {
                    lock(&failure).get_or_insert(error);
                }
            });
        }
    });
    if let Some(error) = lock(&failure).take() {
        return Err(error);
    }
    let mut parts = parts
        .into_inner()
        .unwrap_or_else(|error| error.into_inner());
    parts.sort_unstable_by_key(|(chunk, _)| *chunk);
    Ok(parts.into_iter().map(|(_, part)| part).collect())
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|error| error.into_inner())
}

#[cfg(windows)]
mod table {
    use std::ffi::c_void;

    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FileIdType, GetFinalPathNameByHandleW, OpenFileById,
        FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_DESCRIPTOR,
        FILE_ID_DESCRIPTOR_0, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        VOLUME_NAME_DOS,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    const FSCTL_GET_NTFS_VOLUME_DATA: u32 = 0x0009_0064;
    const FSCTL_ENUM_USN_DATA: u32 = 0x0009_00B3;
    const FSCTL_READ_USN_JOURNAL: u32 = 0x0009_00BB;
    const FSCTL_QUERY_USN_JOURNAL: u32 = 0x0009_00F4;
    const ERROR_HANDLE_EOF: i32 = 38;

    /// `MFT_ENUM_DATA_V0`
    #[repr(C)]
    struct Request {
        start: u64,
        low: i64,
        high: i64,
    }

    struct Owned(HANDLE);

    // SAFETY: a kernel handle may be used from any thread.
    unsafe impl Sync for Owned {}

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle was opened by this module and is closed once.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    fn open(path: &str, access: u32, flags: FILE_FLAGS_AND_ATTRIBUTES) -> std::io::Result<Owned> {
        let path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `path` is NUL-terminated and outlives the call.
        let handle = unsafe {
            CreateFileW(
                PCWSTR::from_raw(path.as_ptr()),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                flags,
                None,
            )
        }
        .map_err(|_| std::io::Error::last_os_error())?;
        if handle == INVALID_HANDLE_VALUE {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Owned(handle))
    }

    /// 按文件号问出完整路径
    pub struct Paths(Owned);

    impl Paths {
        pub fn open(letter: char) -> std::io::Result<Self> {
            open(&format!("{letter}:\\"), 0, FILE_FLAG_BACKUP_SEMANTICS).map(Self)
        }

        pub fn get(&self, reference: u64) -> Option<String> {
            let id = FILE_ID_DESCRIPTOR {
                dwSize: std::mem::size_of::<FILE_ID_DESCRIPTOR>() as u32,
                Type: FileIdType,
                Anonymous: FILE_ID_DESCRIPTOR_0 {
                    FileId: reference as i64,
                },
            };
            // SAFETY: the volume handle and the descriptor are live for the call.
            let file = unsafe {
                OpenFileById(
                    self.0 .0,
                    &id,
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    None,
                    FILE_FLAG_BACKUP_SEMANTICS,
                )
            }
            .ok()
            .filter(|handle| *handle != INVALID_HANDLE_VALUE)
            .map(Owned)?;
            let mut buffer = vec![0_u16; 1024];
            loop {
                // SAFETY: the buffer is live and its length is passed by the binding.
                let length =
                    unsafe { GetFinalPathNameByHandleW(file.0, &mut buffer, VOLUME_NAME_DOS) };
                let length = length as usize;
                if length == 0 {
                    return None;
                }
                if length < buffer.len() {
                    let path = String::from_utf16_lossy(&buffer[..length]);
                    return Some(path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned());
                }
                buffer.resize(length + 1, 0);
            }
        }
    }

    pub struct Volume(Owned);

    impl Volume {
        pub fn open(letter: char) -> std::io::Result<Self> {
            open(
                &format!("\\\\.\\{letter}:"),
                GENERIC_READ.0,
                Default::default(),
            )
            .map(Self)
        }

        fn control(&self, code: u32, input: &[u8], output: &mut [u8]) -> std::io::Result<usize> {
            let mut returned = 0_u32;
            // SAFETY: input and output buffers are live for the whole synchronous call and their
            // exact sizes are passed.
            let result = unsafe {
                DeviceIoControl(
                    self.0 .0,
                    code,
                    (!input.is_empty()).then_some(input.as_ptr() as *const c_void),
                    input.len() as u32,
                    Some(output.as_mut_ptr() as *mut c_void),
                    output.len() as u32,
                    Some(&mut returned),
                    None,
                )
            };
            match result {
                Ok(()) => Ok(returned as usize),
                Err(_) => Err(std::io::Error::last_os_error()),
            }
        }
    }

    impl super::Table for Volume {
        fn records(&self) -> Option<u64> {
            // `NTFS_VOLUME_DATA_BUFFER`：48 处是一条记录多大，56 处是文件表的有效长度
            let mut data = [0_u8; 96];
            let size = self
                .control(FSCTL_GET_NTFS_VOLUME_DATA, &[], &mut data)
                .ok()?;
            let record = u64::from(super::u32_at(&data[..size], 48)?);
            let length = super::u64_at(&data[..size], 56)?;
            (record > 0).then(|| length / record)
        }

        fn block(&self, start: u64, buffer: &mut [u8]) -> std::io::Result<usize> {
            let request = Request {
                start,
                low: 0,
                high: i64::MAX,
            };
            // SAFETY: `Request` is plain data without padding.
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    (&raw const request).cast::<u8>(),
                    std::mem::size_of::<Request>(),
                )
            };
            match self.control(FSCTL_ENUM_USN_DATA, bytes, buffer) {
                // 读完了
                Err(error) if error.raw_os_error() == Some(ERROR_HANDLE_EOF) => Ok(0),
                result => result,
            }
        }
    }

    impl super::Journal for Volume {
        fn state(&self) -> Option<super::JournalState> {
            // `USN_JOURNAL_DATA`：编号、第一条和下一条记录的位置，各 8 字节
            let mut data = [0_u8; 80];
            let size = self.control(FSCTL_QUERY_USN_JOURNAL, &[], &mut data).ok()?;
            let data = &data[..size.min(80)];
            Some(super::JournalState {
                id: super::u64_at(data, 0)?,
                first: super::u64_at(data, 8)? as i64,
                next: super::u64_at(data, 16)? as i64,
            })
        }

        fn read(&self, id: u64, start: i64, buffer: &mut [u8]) -> std::io::Result<usize> {
            // `READ_USN_JOURNAL_DATA_V0`：起点、只要哪些原因、是否只在关闭时返回、超时、等多少字节、日志编号
            let mut request = [0_u8; 40];
            request[..8].copy_from_slice(&start.to_le_bytes());
            request[8..12].copy_from_slice(&super::REASONS.to_le_bytes());
            request[32..].copy_from_slice(&id.to_le_bytes());
            self.control(FSCTL_READ_USN_JOURNAL, &request, buffer)
        }
    }
}

#[cfg(not(windows))]
mod table {
    pub struct Paths;

    impl Paths {
        pub fn open(_: char) -> std::io::Result<Self> {
            Err(std::io::ErrorKind::Unsupported.into())
        }
        pub fn get(&self, _: u64) -> Option<String> {
            None
        }
    }

    pub struct Volume;

    impl Volume {
        pub fn open(_: char) -> std::io::Result<Self> {
            Err(std::io::ErrorKind::Unsupported.into())
        }
    }

    impl super::Table for Volume {
        fn records(&self) -> Option<u64> {
            None
        }
        fn block(&self, _: u64, _: &mut [u8]) -> std::io::Result<usize> {
            Ok(0)
        }
    }

    impl super::Journal for Volume {
        fn state(&self) -> Option<super::JournalState> {
            None
        }
        fn read(&self, _: u64, _: i64, _: &mut [u8]) -> std::io::Result<usize> {
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(letter: char, items: &[(u64, u64, bool, &str)]) -> VolumeIndex {
        let keep = |_: &str| true;
        let mut builder = Builder::new(&keep);
        for (id, parent, folder, name) in items {
            builder.add(*id, *parent, *folder, name);
        }
        builder.finish(letter, NTFS_ROOT)
    }
    fn sample() -> Vec<VolumeIndex> {
        vec![
            volume(
                'C',
                &[
                    (100, 5, true, "Users"),
                    (101, 100, true, "小明"),
                    (102, 101, false, "年终总结.docx"),
                    (103, 101, false, "Report 2026.docx"),
                    (104, 101, false, "myreport.txt"),
                    // 上级排在后面也能找到
                    (105, 200, false, "report"),
                    (200, 5, true, "Data"),
                    (300, 9999, false, "report.orphan"),
                ],
            ),
            volume(
                'D',
                &[(50, 5, false, "Win11.ISO"), (51, 5, false, "notes.iso.txt")],
            ),
        ]
    }
    fn names(text: &str) -> Vec<String> {
        let volumes = sample();
        let (_, hits) =
            search(&volumes, &Query::parse(text), 100, &AtomicBool::new(false)).unwrap();
        hits.iter()
            .map(|hit| volumes[hit.volume].path(hit.entry).unwrap())
            .collect()
    }

    #[test]
    fn better_matches_come_first_and_orphans_are_hidden() {
        assert_eq!(
            names("REPORT"),
            [
                r"C:\Data\report",
                r"C:\Users\小明\Report 2026.docx",
                r"C:\Users\小明\myreport.txt",
            ]
        );
        assert_eq!(names("总结"), [r"C:\Users\小明\年终总结.docx"]);
        assert!(names("没有这个文件").is_empty());
    }

    #[test]
    fn words_patterns_extensions_and_paths() {
        assert_eq!(names("report 2026"), [r"C:\Users\小明\Report 2026.docx"]);
        assert_eq!(
            names("\"report 2026\""),
            [r"C:\Users\小明\Report 2026.docx"]
        );
        assert_eq!(names("*.iso"), [r"D:\Win11.ISO"]);
        assert_eq!(names("ext:iso;docx win"), [r"D:\Win11.ISO"]);
        assert_eq!(names("my*.t?t"), [r"C:\Users\小明\myreport.txt"]);
        assert_eq!(names(r"data\ report"), [r"C:\Data\report"]);
        assert_eq!(names(r"d:\ iso").len(), 2);
    }

    #[test]
    fn categories_limit_the_result_and_empty_queries_list_nothing() {
        let volumes = sample();
        let never = AtomicBool::new(false);
        let documents = Query::parse("").only(&["docx", "txt"]);
        assert_eq!(search(&volumes, &documents, 2, &never).unwrap().0, 4);
        assert_eq!(search(&volumes, &documents, 2, &never).unwrap().1.len(), 2);
        let folders = Query::parse("a").folders();
        let (_, hits) = search(&volumes, &folders, 10, &never).unwrap();
        assert!(hits
            .iter()
            .all(|hit| volumes[hit.volume].is_folder(hit.entry)));
        assert_eq!(
            search(&volumes, &Query::parse("  "), 10, &never),
            Some((0, Vec::new()))
        );
        assert_eq!(
            search(&volumes, &documents, 2, &AtomicBool::new(true)),
            None
        );
    }

    #[test]
    fn case_is_ignored_beyond_ascii() {
        assert_eq!(find("Été.txt", "été"), Some(0));
        assert_eq!(find("ABC中文", "c中"), Some(2));
        assert_eq!(find("ab", "abc"), None);
        assert!(same("ISO", "iso") && !same("isox", "iso"));
    }

    /// `USN_RECORD_V2`；高 16 位的序列号不参与比较
    fn record(id: u64, parent: u64, folder: bool, name: &str) -> Vec<u8> {
        let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let length = (60 + name.len()).div_ceil(8) * 8;
        let attributes = if folder {
            FILE_ATTRIBUTE_DIRECTORY
        } else {
            0x20
        };
        let mut out = Vec::new();
        out.extend_from_slice(&(length as u32).to_le_bytes());
        out.extend_from_slice(&2_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&(id | 7 << 48).to_le_bytes());
        out.extend_from_slice(&(parent | 9 << 48).to_le_bytes());
        out.extend_from_slice(&[0; 28]);
        out.extend_from_slice(&attributes.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&60_u16.to_le_bytes());
        out.extend_from_slice(&name);
        out.resize(length, 0);
        out
    }

    #[test]
    fn a_table_block_is_parsed_and_damage_is_rejected() {
        let mut block = 1234_u64.to_le_bytes().to_vec();
        block.extend(record(40, 5, true, "文件夹"));
        block.extend(record(41, 40, false, "a.iso"));
        let mut seen = Vec::new();
        let next = parse_block(&block, &mut |r| {
            let mut name = String::new();
            push_utf16(&mut name, r.name);
            seen.push((r.id, r.reference >> 48, r.parent, r.folder, name));
        });
        assert_eq!(next, Some(1234));
        assert_eq!(
            seen,
            [
                (40, 7, 5, true, "文件夹".to_owned()),
                (41, 7, 40, false, "a.iso".to_owned())
            ]
        );
        // 记录长度超出范围
        block[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse_block(&block, &mut |_| {}), None);
    }

    /// 变更日志里的一条
    fn change(reason: u32, id: u64, folder: bool, name: &str) -> Vec<u8> {
        let mut out = record(id, 5, folder, name);
        out[40..44].copy_from_slice(&reason.to_le_bytes());
        out
    }

    /// 内存里的变更日志：记录的位置是 0、10、20……，每次只给两条
    struct FakeJournal {
        rows: Vec<Vec<u8>>,
    }

    impl Journal for FakeJournal {
        fn state(&self) -> Option<JournalState> {
            Some(JournalState {
                id: 7,
                first: 0,
                next: self.rows.len() as i64 * 10,
            })
        }
        fn read(&self, id: u64, start: i64, buffer: &mut [u8]) -> std::io::Result<usize> {
            assert_eq!(id, 7);
            let from = (start / 10) as usize;
            let rows = &self.rows[from..self.rows.len().min(from + 2)];
            let mut out = (start + rows.len() as i64 * 10).to_le_bytes().to_vec();
            rows.iter().for_each(|row| out.extend_from_slice(row));
            buffer[..out.len()].copy_from_slice(&out);
            Ok(out.len())
        }
    }

    #[test]
    fn the_journal_tells_what_is_new_since_last_time() {
        let journal = FakeJournal {
            rows: vec![
                change(REASON_CREATE, 30, false, "old.iso"),
                change(REASON_CREATE, 40, false, "a.iso"),
                change(0x2, 40, false, "a.iso"),
                change(REASON_CREATE, 41, false, "a.txt"),
                change(REASON_RENAME, 42, true, "镜像"),
                change(REASON_RENAME, 43, false, "b.wim"),
                // 只改了属性：不算
                change(0x8000, 44, false, "c.iso"),
            ],
        };
        let never = AtomicBool::new(false);
        let wanted = |name: &str| name.ends_with(".iso") || name.ends_with(".wim");
        let since = Mark {
            journal: 7,
            next: 10,
        };
        let (found, moved, mark) = read_journal(&journal, since, &wanted, &never).unwrap();
        // 同一个文件的几条记录只算一次；上次已经读过的不再算
        let ids: Vec<u64> = found.iter().map(|r| r & RECORD_MASK).collect();
        assert_eq!(ids, [40, 43]);
        assert!(moved);
        assert_eq!(mark.next, 70);
        // 接着读：没有新的
        let (found, moved, again) = read_journal(&journal, mark, &wanted, &never).unwrap();
        assert!(found.is_empty() && !moved);
        assert_eq!(again, mark);
        // 日志重建过，或者位置对不上：只能重新读整个盘
        for (journal_id, next) in [(8, 10), (7, -5), (7, 100)] {
            let since = Mark {
                journal: journal_id,
                next,
            };
            assert!(read_journal(&journal, since, &wanted, &never).is_none());
        }
    }

    /// 内存里的文件表：每次只给几条，和 Windows 一样可以从中间开始读
    struct Fake<'a> {
        rows: &'a [(u64, u64, bool, String)],
        records: Option<u64>,
        broken_from: u64,
    }

    impl Table for Fake<'_> {
        fn records(&self) -> Option<u64> {
            self.records
        }
        fn block(&self, start: u64, buffer: &mut [u8]) -> std::io::Result<usize> {
            if start >= self.broken_from {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            let from = self.rows.partition_point(|row| row.0 < start);
            let some = &self.rows[from..(from + 700).min(self.rows.len())];
            let Some(last) = some.last() else {
                return Ok(0);
            };
            let mut out = (last.0 + 1).to_le_bytes().to_vec();
            for (id, parent, folder, name) in some {
                out.extend(record(*id, *parent, *folder, name));
            }
            buffer[..out.len()].copy_from_slice(&out);
            Ok(out.len())
        }
    }

    #[test]
    fn reading_in_pieces_gives_the_same_index() {
        // 二十万条，中间有空号；文件夹有的排在里面的文件后面
        let rows: Vec<(u64, u64, bool, String)> = (0..200_000_u64)
            .map(|n| {
                let id = 16 + n + n / 1000 * 50;
                let folder = n % 10 == 9;
                let parent = if n < 20 {
                    NTFS_ROOT
                } else {
                    // 指向前面或后面的一个文件夹
                    let other = (n * 7919) % 200_000 / 10 * 10 + 9;
                    16 + other + other / 1000 * 50
                };
                let name = match n % 3 {
                    0 => format!("文件{n}.iso"),
                    1 => format!("file{n}.txt"),
                    _ => format!("Été{n}"),
                };
                (id, parent, folder, name)
            })
            .collect();
        let read = |threads: usize, records: Option<u64>, broken_from: u64| {
            let seen = AtomicUsize::new(0);
            let keep = |name: &str| !name.ends_with(".txt");
            let parts = scan(
                &|| {
                    Ok(Fake {
                        rows: &rows,
                        records,
                        broken_from,
                    })
                },
                threads,
                &AtomicBool::new(false),
                &|| Builder::new(&keep),
                &|builder, r| {
                    builder.add_with(r.id, r.parent, r.folder, |names| push_utf16(names, r.name));
                },
                &|count| {
                    seen.fetch_max(count, Ordering::Relaxed);
                },
            )?;
            let pieces = parts.len();
            let mut parts = parts.into_iter();
            let mut builder = parts.next().unwrap();
            parts.for_each(|part| builder.append(part));
            let index = builder.finish('C', NTFS_ROOT);
            let paths: Vec<Option<String>> =
                (0..index.len() as u32).map(|at| index.path(at)).collect();
            std::io::Result::Ok((pieces, seen.into_inner(), paths))
        };
        let last = rows.last().unwrap().0;
        let (one, count, expected) = read(1, Some(last + 1), u64::MAX).unwrap();
        assert_eq!((one, count), (1, 200_000));
        // 读的时候又多了一些：最后一段一直读到头
        let (pieces, count, paths) = read(4, Some(last - 100), u64::MAX).unwrap();
        assert_eq!((pieces, count), (4, 200_000));
        assert!(paths == expected);
        // 不知道有多少条时只能从头读
        assert_eq!(read(4, None, u64::MAX).unwrap().0, 1);
        assert!(read(4, Some(last + 1), 100_000).is_err());
    }

    #[test]
    fn folders_are_walked_when_there_is_no_table() {
        let root = std::env::temp_dir().join(format!("lr-index-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::write(root.join("a/b/x.iso"), b"").unwrap();
        std::fs::write(root.join("a/skip.txt"), b"").unwrap();
        let keep = |name: &str| name.ends_with(".iso");
        let mut builder = Builder::new(&keep);
        walk(&root, &AtomicBool::new(false), &mut builder, &|_| {});
        let index = builder.finish('Z', 0);
        let files: Vec<String> = index.files().filter_map(|at| index.path(at)).collect();
        assert_eq!(files, [r"Z:\a\b\x.iso"]);
        std::fs::remove_dir_all(root).unwrap();
    }
}
