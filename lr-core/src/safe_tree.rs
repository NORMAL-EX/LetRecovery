// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 统计、清理一棵目录树，以及找大文件（“清理 C 盘”用）。
//!
//! 清理的多是普通用户能写的目录（临时文件夹、浏览器缓存），而程序以管理员身份运行。如果按路径逐级删除，
//! 低权限程序可以在途中把某一级换成指向系统目录的联接，借管理员的手删掉系统文件。所以 Windows 上：
//! - 根目录按句柄打开，核对它的真实路径就是要求的路径（上级目录里没有联接）；
//! - 之后每一级都相对上一级的句柄打开（`NtCreateFile` 的 `RootDirectory`），并且不跟随联接；
//! - 删除也按句柄进行，删掉的一定是刚才检查过的那个对象。
//!
//! 联接、符号链接、云端占位文件一律跳过。正在使用的文件删不掉时计入“跳过”，不算失败。
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 目录层数上限，防止异常的目录结构无限深入
const MAX_DEPTH: usize = 128;

/// 哪些文件算在内
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeFilter {
    /// 只算最后修改时间早于这个时刻的文件（临时文件夹里刚写的文件可能正在用）
    pub older_than: Option<SystemTime>,
    /// 只算文件名符合条件的文件
    pub file_name: Option<fn(&str) -> bool>,
    /// 不进入子目录
    pub top_level_only: bool,
}

impl TreeFilter {
    fn accepts(&self, name: &str, modified: SystemTime) -> bool {
        self.older_than.is_none_or(|limit| modified < limit)
            && self.file_name.is_none_or(|matches| matches(name))
    }
    /// 没有任何条件：整个目录都可以删
    fn takes_everything(&self) -> bool {
        self.older_than.is_none() && self.file_name.is_none() && !self.top_level_only
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeUsage {
    pub files: u64,
    pub bytes: u64,
}

impl TreeUsage {
    pub fn add(&mut self, other: TreeUsage) {
        self.files += other.files;
        self.bytes += other.bytes;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CleanReport {
    pub removed: TreeUsage,
    /// 正在使用或没有权限、没能删掉的文件和文件夹数
    pub skipped: u64,
}

/// 一个目录项（内容来自目录句柄的枚举结果）
struct Entry {
    name: imp::Name,
    text: String,
    directory: bool,
    /// 联接、符号链接、云端占位文件
    special: bool,
    size: u64,
    modified: SystemTime,
}

/// 统计 `root` 下符合条件的文件；目录不存在或打不开时为 0
pub fn measure(root: &Path, filter: &TreeFilter, cancel: &AtomicBool) -> TreeUsage {
    match imp::Directory::open_root(root, false) {
        Ok(directory) => measure_directory(&directory, filter, cancel, 0),
        Err(_) => TreeUsage::default(),
    }
}

fn measure_directory(
    directory: &imp::Directory,
    filter: &TreeFilter,
    cancel: &AtomicBool,
    depth: usize,
) -> TreeUsage {
    let mut usage = TreeUsage::default();
    let Ok(entries) = directory.entries() else {
        return usage;
    };
    for entry in entries {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if entry.special {
            continue;
        }
        if entry.directory {
            if !filter.top_level_only && depth < MAX_DEPTH {
                if let Ok(child) = directory.open_directory(&entry.name, false) {
                    usage.add(measure_directory(&child, filter, cancel, depth + 1));
                }
            }
        } else if filter.accepts(&entry.text, entry.modified) {
            usage.files += 1;
            usage.bytes += entry.size;
        }
    }
    usage
}

/// 删除 `root` 下符合条件的文件和因此变空的子目录。`remove_root`：最后把 `root` 自己也删掉
pub fn clean(
    root: &Path,
    filter: &TreeFilter,
    remove_root: bool,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(TreeUsage),
) -> CleanReport {
    let mut report = CleanReport::default();
    let directory = match imp::Directory::open_root(root, remove_root) {
        Ok(directory) => directory,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return report,
        Err(error) => {
            log::warn!("[CLEANUP] 跳过 {}: {error}", root.display());
            report.skipped += 1;
            return report;
        }
    };
    let emptied = clean_directory(&directory, filter, cancel, 0, &mut report, on_progress);
    if remove_root && emptied && filter.takes_everything() && directory.delete().is_err() {
        report.skipped += 1;
    }
    report
}

/// 返回这个目录现在是不是空的
fn clean_directory(
    directory: &imp::Directory,
    filter: &TreeFilter,
    cancel: &AtomicBool,
    depth: usize,
    report: &mut CleanReport,
    on_progress: &mut dyn FnMut(TreeUsage),
) -> bool {
    let Ok(entries) = directory.entries() else {
        report.skipped += 1;
        return false;
    };
    let mut empty = true;
    for entry in entries {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        if entry.special {
            empty = false;
            continue;
        }
        if entry.directory {
            if filter.top_level_only || depth >= MAX_DEPTH {
                empty = false;
                continue;
            }
            let Ok(child) = directory.open_directory(&entry.name, true) else {
                report.skipped += 1;
                empty = false;
                continue;
            };
            let child_empty =
                clean_directory(&child, filter, cancel, depth + 1, report, on_progress);
            // 有条件时只收走“早就没人用”的空目录：刚建好的空目录可能马上要写东西
            let old_enough = filter.older_than.is_none_or(|limit| entry.modified < limit);
            if !(child_empty && old_enough && child.delete().is_ok()) {
                empty = false;
            }
        } else if filter.accepts(&entry.text, entry.modified) {
            if directory.delete_file(&entry.name).is_ok() {
                report.removed.files += 1;
                report.removed.bytes += entry.size;
                if report.removed.files.is_multiple_of(64) {
                    on_progress(report.removed);
                }
            } else {
                report.skipped += 1;
                empty = false;
            }
        } else {
            empty = false;
        }
    }
    empty
}

/// 找到的大文件
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LargeFile {
    pub path: PathBuf,
    pub bytes: u64,
    /// 最后修改时间（Unix 秒）
    pub modified: i64,
}

/// 在 `root` 下找不小于 `min_bytes` 的文件，按大小取前 `limit` 个。`skip` 返回 true 的目录不进入；
/// `on_progress` 收到已经看过的文件数
pub fn largest_files(
    root: &Path,
    skip: &dyn Fn(&Path) -> bool,
    min_bytes: u64,
    limit: usize,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64),
) -> std::io::Result<Vec<LargeFile>> {
    let mut found: Vec<LargeFile> = Vec::new();
    let mut seen = 0_u64;
    let mut pending = vec![(
        imp::Directory::open_root(root, false)?,
        root.to_path_buf(),
        0,
    )];
    while let Some((directory, path, depth)) = pending.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(entries) = directory.entries() else {
            continue;
        };
        for entry in entries {
            if entry.special {
                continue;
            }
            let child_path = path.join(&entry.text);
            if entry.directory {
                if depth < MAX_DEPTH && !skip(&child_path) {
                    if let Ok(child) = directory.open_directory(&entry.name, false) {
                        pending.push((child, child_path, depth + 1));
                    }
                }
                continue;
            }
            seen += 1;
            if seen.is_multiple_of(4096) {
                on_progress(seen);
            }
            if entry.size >= min_bytes {
                found.push(LargeFile {
                    path: child_path,
                    bytes: entry.size,
                    modified: unix_seconds(entry.modified),
                });
                if found.len() > limit * 4 {
                    keep_largest(&mut found, limit);
                }
            }
        }
    }
    keep_largest(&mut found, limit);
    Ok(found)
}

fn keep_largest(files: &mut Vec<LargeFile>, limit: usize) {
    files.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.path.cmp(&b.path)));
    files.truncate(limit);
}

fn unix_seconds(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}

/// Windows FILETIME（1601 年起的 100 纳秒数）
#[cfg_attr(not(windows), allow(dead_code))]
fn system_time_from_filetime(value: i64) -> SystemTime {
    const EPOCH_DIFFERENCE_100NS: i64 = 116_444_736_000_000_000;
    let since_unix = value.saturating_sub(EPOCH_DIFFERENCE_100NS);
    let duration = Duration::from_nanos(since_unix.unsigned_abs().saturating_mul(100));
    if since_unix >= 0 {
        UNIX_EPOCH + duration
    } else {
        UNIX_EPOCH.checked_sub(duration).unwrap_or(UNIX_EPOCH)
    }
}

#[cfg(windows)]
mod imp {
    use super::{system_time_from_filetime, Entry};
    use std::ffi::c_void;
    use std::fs::File;
    use std::io;
    use std::mem::size_of;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};
    use std::path::Path;

    pub(super) type Name = Vec<u16>;

    const FILE_LIST_DIRECTORY: u32 = 0x0001;
    const FILE_READ_ATTRIBUTES: u32 = 0x0080;
    const FILE_WRITE_ATTRIBUTES: u32 = 0x0100;
    const DELETE: u32 = 0x0001_0000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const SHARE_ALL: u32 = 0x7;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_READONLY: u32 = 0x0001;
    const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0010;
    const FILE_ATTRIBUTE_NORMAL: u32 = 0x0080;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
    /// 云端占位文件：读取会触发下载
    const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
    const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

    const FILE_OPEN: u32 = 1;
    const FILE_DIRECTORY_FILE: u32 = 0x0001;
    const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0020;
    const FILE_NON_DIRECTORY_FILE: u32 = 0x0040;
    const FILE_OPEN_FOR_BACKUP_INTENT: u32 = 0x4000;
    const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const OBJ_CASE_INSENSITIVE: u32 = 0x0040;

    /// FILE_INFO_BY_HANDLE_CLASS
    const FILE_BASIC_INFO_CLASS: i32 = 0;
    const FILE_DISPOSITION_INFO_CLASS: i32 = 4;
    const FILE_ID_BOTH_DIRECTORY_INFO_CLASS: i32 = 10;
    const FILE_ID_BOTH_DIRECTORY_RESTART_INFO_CLASS: i32 = 11;
    const ERROR_NO_MORE_FILES: i32 = 18;

    #[repr(C)]
    struct UnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *const u16,
    }
    #[repr(C)]
    struct ObjectAttributes {
        length: u32,
        root_directory: RawHandle,
        object_name: *const UnicodeString,
        attributes: u32,
        security_descriptor: *const c_void,
        security_quality_of_service: *const c_void,
    }
    #[repr(C)]
    struct IoStatusBlock {
        status: isize,
        information: usize,
    }
    #[repr(C)]
    struct FileBasicInfo {
        creation_time: i64,
        last_access_time: i64,
        last_write_time: i64,
        change_time: i64,
        file_attributes: u32,
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtCreateFile(
            file_handle: *mut RawHandle,
            desired_access: u32,
            object_attributes: *const ObjectAttributes,
            io_status_block: *mut IoStatusBlock,
            allocation_size: *const i64,
            file_attributes: u32,
            share_access: u32,
            create_disposition: u32,
            create_options: u32,
            ea_buffer: *const c_void,
            ea_length: u32,
        ) -> i32;
        fn RtlNtStatusToDosError(status: i32) -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetFileInformationByHandleEx(
            file: RawHandle,
            class: i32,
            information: *mut c_void,
            size: u32,
        ) -> i32;
        fn SetFileInformationByHandle(
            file: RawHandle,
            class: i32,
            information: *const c_void,
            size: u32,
        ) -> i32;
        fn GetFinalPathNameByHandleW(
            file: RawHandle,
            path: *mut u16,
            length: u32,
            flags: u32,
        ) -> u32;
    }

    pub(super) struct Directory {
        file: File,
    }

    fn final_path(file: &File) -> io::Result<String> {
        let mut buffer = vec![0_u16; 1024];
        loop {
            let length = unsafe {
                GetFinalPathNameByHandleW(
                    file.as_raw_handle(),
                    buffer.as_mut_ptr(),
                    buffer.len() as u32,
                    0,
                )
            } as usize;
            if length == 0 {
                return Err(io::Error::last_os_error());
            }
            if length < buffer.len() {
                return Ok(String::from_utf16_lossy(&buffer[..length]));
            }
            buffer.resize(length + 1, 0);
        }
    }

    fn comparable(path: &str) -> String {
        path.trim_start_matches(r"\\?\")
            .trim_end_matches('\\')
            .to_lowercase()
    }

    fn set_information<T>(file: &File, class: i32, value: &T) -> io::Result<()> {
        let done = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                class,
                (value as *const T).cast(),
                size_of::<T>() as u32,
            )
        };
        if done == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// 按句柄删除：关闭句柄后对象消失。只读文件先去掉只读属性
    fn delete_handle(file: &File) -> io::Result<()> {
        let delete: u8 = 1;
        let first = set_information(file, FILE_DISPOSITION_INFO_CLASS, &delete);
        if first.is_ok() {
            return Ok(());
        }
        let attributes = file.metadata()?.file_attributes();
        if attributes & FILE_ATTRIBUTE_READONLY == 0 {
            return first;
        }
        let writable = match attributes & !FILE_ATTRIBUTE_READONLY {
            0 => FILE_ATTRIBUTE_NORMAL,
            other => other,
        };
        set_information(
            file,
            FILE_BASIC_INFO_CLASS,
            &FileBasicInfo {
                creation_time: 0,
                last_access_time: 0,
                last_write_time: 0,
                change_time: 0,
                file_attributes: writable,
            },
        )?;
        set_information(file, FILE_DISPOSITION_INFO_CLASS, &delete)
    }

    impl Directory {
        /// 按路径打开根目录，并核对打开的就是这个路径本身（上级目录里没有联接）
        pub(super) fn open_root(path: &Path, delete: bool) -> io::Result<Directory> {
            let file = std::fs::OpenOptions::new()
                .access_mode(
                    FILE_LIST_DIRECTORY
                        | FILE_READ_ATTRIBUTES
                        | SYNCHRONIZE
                        | if delete { DELETE } else { 0 },
                )
                .share_mode(SHARE_ALL)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)?;
            let attributes = file.metadata()?.file_attributes();
            if attributes & FILE_ATTRIBUTE_DIRECTORY == 0
                || attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "not an ordinary directory",
                ));
            }
            let actual = final_path(&file)?;
            if comparable(&actual) != comparable(&path.to_string_lossy()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("the path leads to {actual}"),
                ));
            }
            Ok(Directory { file })
        }

        fn open_relative(&self, name: &[u16], access: u32, options: u32) -> io::Result<File> {
            let bytes = u16::try_from(name.len() * 2)
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
            let object_name = UnicodeString {
                length: bytes,
                maximum_length: bytes,
                buffer: name.as_ptr(),
            };
            let attributes = ObjectAttributes {
                length: size_of::<ObjectAttributes>() as u32,
                root_directory: self.file.as_raw_handle(),
                object_name: &object_name,
                attributes: OBJ_CASE_INSENSITIVE,
                security_descriptor: std::ptr::null(),
                security_quality_of_service: std::ptr::null(),
            };
            let mut handle: RawHandle = std::ptr::null_mut();
            let mut status_block = IoStatusBlock {
                status: 0,
                information: 0,
            };
            let status = unsafe {
                NtCreateFile(
                    &mut handle,
                    access | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
                    &attributes,
                    &mut status_block,
                    std::ptr::null(),
                    0,
                    SHARE_ALL,
                    FILE_OPEN,
                    options
                        | FILE_SYNCHRONOUS_IO_NONALERT
                        | FILE_OPEN_FOR_BACKUP_INTENT
                        | FILE_OPEN_REPARSE_POINT,
                    std::ptr::null(),
                    0,
                )
            };
            if status < 0 {
                let code = unsafe { RtlNtStatusToDosError(status) };
                return Err(io::Error::from_raw_os_error(code as i32));
            }
            let file = unsafe { File::from_raw_handle(handle) };
            // 枚举之后可能被换成联接：以句柄上的属性为准
            if file.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(io::Error::from(io::ErrorKind::InvalidInput));
            }
            Ok(file)
        }

        pub(super) fn open_directory(&self, name: &Name, delete: bool) -> io::Result<Directory> {
            let access = if delete {
                FILE_LIST_DIRECTORY | DELETE | FILE_WRITE_ATTRIBUTES
            } else {
                FILE_LIST_DIRECTORY
            };
            self.open_relative(name, access, FILE_DIRECTORY_FILE)
                .map(|file| Directory { file })
        }

        pub(super) fn delete_file(&self, name: &Name) -> io::Result<()> {
            let file = self.open_relative(
                name,
                DELETE | FILE_WRITE_ATTRIBUTES,
                FILE_NON_DIRECTORY_FILE,
            )?;
            delete_handle(&file)
        }

        pub(super) fn delete(&self) -> io::Result<()> {
            delete_handle(&self.file)
        }

        pub(super) fn entries(&self) -> io::Result<Vec<Entry>> {
            // FILE_ID_BOTH_DIR_INFO 各字段的偏移（winbase.h）
            const LAST_WRITE_TIME: usize = 24;
            const END_OF_FILE: usize = 40;
            const FILE_ATTRIBUTES: usize = 56;
            const FILE_NAME_LENGTH: usize = 60;
            const FILE_NAME: usize = 104;

            let mut buffer = vec![0_u64; 8 * 1024];
            let size = buffer.len() * size_of::<u64>();
            let mut entries = Vec::new();
            let mut class = FILE_ID_BOTH_DIRECTORY_RESTART_INFO_CLASS;
            loop {
                let done = unsafe {
                    GetFileInformationByHandleEx(
                        self.file.as_raw_handle(),
                        class,
                        buffer.as_mut_ptr().cast(),
                        size as u32,
                    )
                };
                if done == 0 {
                    let error = io::Error::last_os_error();
                    if error.raw_os_error() == Some(ERROR_NO_MORE_FILES) {
                        return Ok(entries);
                    }
                    return Err(error);
                }
                class = FILE_ID_BOTH_DIRECTORY_INFO_CLASS;
                let bytes =
                    unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size) };
                let u32_at = |offset: usize| -> Option<u32> {
                    let raw = bytes.get(offset..offset + 4)?;
                    Some(u32::from_le_bytes(raw.try_into().ok()?))
                };
                let i64_at = |offset: usize| -> Option<i64> {
                    let raw = bytes.get(offset..offset + 8)?;
                    Some(i64::from_le_bytes(raw.try_into().ok()?))
                };
                let mut offset = 0_usize;
                loop {
                    let truncated = || io::Error::from(io::ErrorKind::InvalidData);
                    let next = u32_at(offset).ok_or_else(truncated)? as usize;
                    let attributes = u32_at(offset + FILE_ATTRIBUTES).ok_or_else(truncated)?;
                    let name_length =
                        u32_at(offset + FILE_NAME_LENGTH).ok_or_else(truncated)? as usize;
                    let start = offset + FILE_NAME;
                    let name: Name = bytes
                        .get(start..start + name_length)
                        .ok_or_else(truncated)?
                        .chunks_exact(2)
                        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                        .collect();
                    let text = String::from_utf16_lossy(&name);
                    if text != "." && text != ".." {
                        let size = i64_at(offset + END_OF_FILE).ok_or_else(truncated)?;
                        let written = i64_at(offset + LAST_WRITE_TIME).ok_or_else(truncated)?;
                        entries.push(Entry {
                            name,
                            text,
                            directory: attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
                            special: attributes
                                & (FILE_ATTRIBUTE_REPARSE_POINT
                                    | FILE_ATTRIBUTE_OFFLINE
                                    | FILE_ATTRIBUTE_RECALL_ON_OPEN
                                    | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
                                != 0,
                            size: u64::try_from(size).unwrap_or(0),
                            modified: system_time_from_filetime(written),
                        });
                    }
                    if next == 0 {
                        break;
                    }
                    offset += next;
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Entry;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::time::UNIX_EPOCH;

    pub(super) type Name = std::ffi::OsString;

    pub(super) struct Directory {
        path: PathBuf,
    }

    fn ordinary(path: &Path) -> io::Result<()> {
        if std::fs::symlink_metadata(path)?.file_type().is_dir() {
            Ok(())
        } else {
            Err(io::Error::from(io::ErrorKind::InvalidInput))
        }
    }

    impl Directory {
        pub(super) fn open_root(path: &Path, _delete: bool) -> io::Result<Directory> {
            ordinary(path)?;
            Ok(Directory {
                path: path.to_path_buf(),
            })
        }
        pub(super) fn open_directory(&self, name: &Name, delete: bool) -> io::Result<Directory> {
            Directory::open_root(&self.path.join(name), delete)
        }
        pub(super) fn delete_file(&self, name: &Name) -> io::Result<()> {
            std::fs::remove_file(self.path.join(name))
        }
        pub(super) fn delete(&self) -> io::Result<()> {
            std::fs::remove_dir(&self.path)
        }
        pub(super) fn entries(&self) -> io::Result<Vec<Entry>> {
            let mut entries = Vec::new();
            for entry in std::fs::read_dir(&self.path)? {
                let entry = entry?;
                let metadata = entry.metadata()?;
                let kind = metadata.file_type();
                entries.push(Entry {
                    text: entry.file_name().to_string_lossy().into_owned(),
                    name: entry.file_name(),
                    directory: kind.is_dir(),
                    special: kind.is_symlink(),
                    size: metadata.len(),
                    modified: metadata.modified().unwrap_or(UNIX_EPOCH),
                });
            }
            Ok(entries)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lr-safe-tree-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // 临时目录可能是短文件名：换成真实路径，与核对根目录时看到的一致
        let real = std::fs::canonicalize(&root).unwrap();
        PathBuf::from(real.to_string_lossy().trim_start_matches(r"\\?\"))
    }

    fn write(path: &Path, bytes: usize) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![0_u8; bytes]).unwrap();
    }

    #[test]
    fn measures_and_cleans_a_tree() {
        let root = root("clean");
        write(&root.join("a.tmp"), 10);
        write(&root.join("sub").join("b.tmp"), 20);
        write(&root.join("sub").join("deep").join("c.tmp"), 30);
        let cancel = AtomicBool::new(false);
        let filter = TreeFilter::default();
        assert_eq!(
            measure(&root, &filter, &cancel),
            TreeUsage {
                files: 3,
                bytes: 60
            }
        );
        let report = clean(&root, &filter, false, &cancel, &mut |_| {});
        assert_eq!(
            report.removed,
            TreeUsage {
                files: 3,
                bytes: 60
            }
        );
        assert_eq!(report.skipped, 0);
        assert!(root.is_dir());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
        // 连根目录一起删
        let report = clean(&root, &filter, true, &cancel, &mut |_| {});
        assert_eq!(report.skipped, 0);
        assert!(!root.exists());
        // 目录不存在不是错误
        assert_eq!(
            clean(&root, &filter, true, &cancel, &mut |_| {}),
            CleanReport::default()
        );
    }

    #[test]
    fn recent_files_and_unmatched_names_stay() {
        let root = root("filter");
        write(&root.join("new.tmp"), 5);
        write(&root.join("thumbcache_32.db"), 7);
        let cancel = AtomicBool::new(false);
        let recent = TreeFilter {
            older_than: Some(SystemTime::now() - Duration::from_secs(3600)),
            ..TreeFilter::default()
        };
        assert_eq!(measure(&root, &recent, &cancel), TreeUsage::default());
        let named = TreeFilter {
            file_name: Some(|name| name.starts_with("thumbcache_")),
            top_level_only: true,
            ..TreeFilter::default()
        };
        let report = clean(&root, &named, false, &cancel, &mut |_| {});
        assert_eq!(report.removed, TreeUsage { files: 1, bytes: 7 });
        assert!(root.join("new.tmp").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_are_never_followed() {
        let root = root("links");
        let outside = root.join("outside");
        write(&outside.join("keep.txt"), 9);
        let tree = root.join("tree");
        write(&tree.join("x.tmp"), 1);
        std::os::unix::fs::symlink(&outside, tree.join("link")).unwrap();
        let cancel = AtomicBool::new(false);
        let report = clean(&tree, &TreeFilter::default(), false, &cancel, &mut |_| {});
        assert_eq!(report.removed.files, 1);
        assert!(outside.join("keep.txt").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn largest_files_are_sorted_and_limited() {
        let root = root("large");
        for (name, size) in [("a", 100), ("b", 300), ("c", 200), ("d", 10)] {
            write(&root.join("dir").join(name), size);
        }
        write(&root.join("skipped").join("huge"), 900);
        let cancel = AtomicBool::new(false);
        let skipped = root.join("skipped");
        let files =
            largest_files(&root, &|path| path == skipped, 50, 2, &cancel, &mut |_| {}).unwrap();
        let sizes: Vec<u64> = files.iter().map(|file| file.bytes).collect();
        assert_eq!(sizes, [300, 200]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn filetime_conversion_matches_the_unix_epoch() {
        assert_eq!(
            system_time_from_filetime(116_444_736_000_000_000),
            UNIX_EPOCH
        );
        assert_eq!(
            unix_seconds(system_time_from_filetime(116_444_736_010_000_000)),
            1
        );
    }
}
