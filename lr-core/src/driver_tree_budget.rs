// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 交给 PE 之前整理驱动文件：去掉重复的驱动包；旧版 PE 有文件数上限时按重要程度取舍。
//!
//! 起因是 issue #31：用户同时打开“自动导入驱动”和“导入自定义驱动目录”，而自定义目录正是同一台电脑的
//! 驱动备份，153 个驱动包带了两遍，文件数超过清单上限，写入 PE 安装配置时失败。
//!
//! 一个“驱动包”是直接含有 `.inf` 的目录（DISM 导出的每个包都是这样）。两个包的相对路径、长度全部相同，
//! 并且 `.inf` 与 `.cat` 内容相同才算重复：`.cat` 里有包内各文件的摘要，不必读完几 GB 的驱动文件。
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

/// 目录层数上限：驱动备份里再套几层日期目录也够用
const MAX_DEPTH: usize = 12;
/// 参与内容比较的 `.inf` / `.cat` 大小上限
const MAX_COMPARED_BYTES: u64 = 32 * 1024 * 1024;

/// 一个驱动包
#[derive(Clone, Debug)]
pub struct DriverPackage {
    pub path: PathBuf,
    pub files: usize,
    /// `[Version]` 里的 Class（小写）；读不到时为空
    pub class: String,
    /// 内容标识；有文件读不出来时为 None（不参与去重）
    signature: Option<String>,
}

/// 数一棵目录树里的普通文件；目录不存在时为 0
pub fn count_files(root: &Path) -> usize {
    let mut total = 0;
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() && depth < 64 => {
                    pending.push((entry.path(), depth + 1));
                }
                Ok(kind) if kind.is_file() => total += 1,
                _ => {}
            }
        }
    }
    total
}

fn has_extension(name: &str, extension: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(extension))
}

/// 包内全部文件：小写相对路径 → 长度。有一项读不出来就返回 None
fn package_files(root: &Path) -> Option<BTreeMap<String, u64>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![(root.to_path_buf(), String::new(), 0usize)];
    while let Some((directory, prefix, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return None;
        }
        for entry in std::fs::read_dir(&directory).ok()? {
            let entry = entry.ok()?;
            let kind = entry.file_type().ok()?;
            let name = entry.file_name().to_str()?.to_lowercase();
            let relative = format!("{prefix}{name}");
            if kind.is_dir() {
                pending.push((entry.path(), format!("{relative}\\"), depth + 1));
            } else if kind.is_file() {
                files.insert(relative, entry.metadata().ok()?.len());
            } else {
                return None;
            }
        }
    }
    Some(files)
}

fn describe(path: PathBuf) -> DriverPackage {
    let files = package_files(&path);
    let mut class = String::new();
    let mut signature = files.as_ref().map(|files| {
        files
            .iter()
            .map(|(name, length)| format!("{name}|{length}\n"))
            .collect::<String>()
    });
    for (name, length) in files.iter().flatten() {
        let is_inf = has_extension(name, "inf");
        if !is_inf && !has_extension(name, "cat") {
            continue;
        }
        let content = if *length <= MAX_COMPARED_BYTES {
            std::fs::read(path.join(name)).ok()
        } else {
            None
        };
        let Some(bytes) = content else {
            signature = None;
            continue;
        };
        if is_inf && class.is_empty() && !name.contains('\\') {
            let text = crate::inf_class::decode_inf_text(&bytes);
            class = crate::inf_class::inf_text_class(&text).unwrap_or_default();
        }
        if let Some(text) = signature.as_mut() {
            text.push_str(&crate::hash::sha256_bytes(&bytes));
            text.push('\n');
        }
    }
    DriverPackage {
        files: files.map_or(0, |files| files.len()),
        path,
        class,
        signature,
    }
}

/// 找出一棵树里的全部驱动包（含有 `.inf` 的目录不再往下找）
pub fn packages(root: &Path) -> Vec<DriverPackage> {
    let mut found = Vec::new();
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        let mut children = Vec::new();
        let mut has_inf = false;
        for entry in entries.flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => children.push(entry.path()),
                Ok(kind) if kind.is_file() => {
                    has_inf |= entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| has_extension(name, "inf"));
                }
                _ => {}
            }
        }
        if has_inf && depth > 0 {
            found.push(describe(directory));
        } else if depth < MAX_DEPTH {
            pending.extend(children.into_iter().map(|child| (child, depth + 1)));
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// `candidates` 里与 `reference` 完全相同的驱动包
pub fn duplicates(reference: &[DriverPackage], candidates: &[DriverPackage]) -> Vec<DriverPackage> {
    let known: HashSet<&str> = reference
        .iter()
        .filter_map(|package| package.signature.as_deref())
        .collect();
    candidates
        .iter()
        .filter(|package| {
            package
                .signature
                .as_deref()
                .is_some_and(|signature| known.contains(signature))
        })
        .cloned()
        .collect()
}

/// 数字越小越先舍弃：打印机、扫描仪可以装好系统后再装；硬盘控制器和网卡最重要
fn importance(class: &str) -> u8 {
    match class {
        "printer" | "printqueue" | "printupg" | "dot4print" | "dot4" => 0,
        "image" => 1,
        "display" => 2,
        "media" | "audioendpoint" | "audioprocessingobject" => 3,
        "softwarecomponent" | "extension" => 4,
        "usb" | "system" | "hidclass" | "keyboard" | "mouse" | "bluetooth" => 6,
        "net" => 8,
        "scsiadapter" | "hdc" | "diskdrive" | "volume" => 9,
        _ => 5,
    }
}

/// 要舍弃哪些包才能让文件总数不超过 `max_files`。每一组（导出的驱动、自定义目录）至少留下一个包；
/// 做不到时返回 None
pub fn choose_dropped(
    groups: &[Vec<DriverPackage>],
    max_files: usize,
) -> Option<Vec<DriverPackage>> {
    let mut left: Vec<usize> = groups.iter().map(|group| group.len()).collect();
    let mut order: Vec<(usize, &DriverPackage)> = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        order.extend(group.iter().map(|package| (index, package)));
    }
    let mut total: usize = order.iter().map(|(_, package)| package.files).sum();
    // 同样重要时先去掉文件多的，尽量少丢几个包
    order.sort_by(|(_, a), (_, b)| {
        importance(&a.class)
            .cmp(&importance(&b.class))
            .then(b.files.cmp(&a.files))
            .then(a.path.cmp(&b.path))
    });
    let mut dropped = Vec::new();
    for (group, package) in order {
        if total <= max_files {
            break;
        }
        if left[group] <= 1 {
            continue;
        }
        left[group] -= 1;
        total -= package.files;
        dropped.push(package.clone());
    }
    (total <= max_files).then_some(dropped)
}

/// 删除选中的包目录，返回实际删掉的文件数。删不掉的留着（只影响清单大小，不影响安装）
pub fn remove(packages: &[DriverPackage]) -> usize {
    let mut removed = 0;
    for package in packages {
        match std::fs::remove_dir_all(&package.path) {
            Ok(()) => removed += package.files,
            Err(error) => log::warn!(
                "[DRIVER BUDGET] 无法删除 {}: {error}",
                package.path.display()
            ),
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "lr-driver-budget-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn package(root: &Path, name: &str, class: &str, payload: &str, extra: usize) {
        let directory = root.join(name);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("driver.inf"),
            format!("[Version]\r\nClass={class}\r\n"),
        )
        .unwrap();
        std::fs::write(directory.join("driver.cat"), payload).unwrap();
        for index in 0..extra {
            std::fs::write(directory.join(format!("file{index}.dll")), payload).unwrap();
        }
    }

    #[test]
    fn identical_backup_packages_are_found_below_date_directories() {
        let root = unique_root("duplicates");
        let exported = root.join("drivers");
        let custom = root.join("custom");
        package(&exported, "net.inf_amd64_1", "Net", "aa", 2);
        package(&exported, "disk.inf_amd64_2", "SCSIAdapter", "bb", 1);
        package(
            &custom.join("2026-12-20"),
            "net.inf_amd64_1",
            "Net",
            "aa",
            2,
        );
        // 名称、长度相同但目录文件不同：不是同一个包
        package(
            &custom.join("2026-12-20"),
            "disk.inf_amd64_2",
            "SCSIAdapter",
            "cc",
            1,
        );
        let reference = packages(&exported);
        assert_eq!(reference.len(), 2);
        let candidates = packages(&custom);
        assert_eq!(candidates.len(), 2);
        let same = duplicates(&reference, &candidates);
        assert_eq!(same.len(), 1);
        assert!(same[0].path.ends_with("net.inf_amd64_1"));
        assert_eq!(remove(&same), 4);
        assert_eq!(count_files(&custom), 3);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn printers_go_first_and_storage_stays() {
        let root = unique_root("importance");
        package(&root, "a_disk", "SCSIAdapter", "1", 3);
        package(&root, "b_printer", "Printer", "2", 8);
        package(&root, "c_display", "Display", "3", 6);
        let all = packages(&root);
        assert_eq!(all.iter().map(|p| p.files).sum::<usize>(), 23);
        let groups = [all];
        assert!(choose_dropped(&groups, 23).unwrap().is_empty());
        let one = choose_dropped(&groups, 13).unwrap();
        assert_eq!(one.len(), 1);
        assert!(one[0].path.ends_with("b_printer"));
        let two = choose_dropped(&groups, 5).unwrap();
        assert_eq!(two.len(), 2);
        assert!(two.iter().all(|p| !p.path.ends_with("a_disk")));
        // 连最重要的一个都放不下
        assert!(choose_dropped(&groups, 2).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn every_group_keeps_at_least_one_package() {
        let root = unique_root("groups");
        package(&root.join("drivers"), "printer", "Printer", "1", 4);
        package(&root.join("custom"), "disk", "SCSIAdapter", "2", 1);
        package(&root.join("custom"), "net", "Net", "3", 1);
        let groups = [
            packages(&root.join("drivers")),
            packages(&root.join("custom")),
        ];
        // 导出的那组只有打印机：PE 要求它不能变空，所以改为去掉另一组里的网卡
        let dropped = choose_dropped(&groups, 9).unwrap();
        assert_eq!(dropped.len(), 1);
        assert!(dropped[0].path.ends_with("net"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
