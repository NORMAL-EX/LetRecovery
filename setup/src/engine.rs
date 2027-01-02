// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 安装、更新、卸载的文件部分。快捷方式和注册表在 `integration.rs`，界面在 `ui.rs`。
//!
//! 安装分两步：先把全部文件解压到目标目录下的 `.setup-new` 并逐个核对，这一步可以随时取消，不影响原来的程序；
//! 然后用改名的方式换上去，换下来的旧文件先放进 `.setup-old`，中途出错就原样换回来。所以不会留下装了一半的程序。
use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{anyhow, Context};
use lr_core::update_manifest::{UpdateManifest, RELEASE_MANIFEST_PATH};
use next_ui::setup_view::Relation;

use crate::payload::{safe_path, Payload};

pub const PROGRAM: &str = "LetRecovery.exe";
pub const UNINSTALLER: &str = "Uninstall.exe";
/// 用户的设置：更新时保留
const CONFIG: &str = "config.json";
const NEW: &str = ".setup-new";
const OLD: &str = ".setup-old";
/// 解压之外多留的空间
const SPARE_BYTES: u64 = 100 << 20;

#[derive(Debug)]
pub enum SetupError {
    Cancelled,
    /// LetRecovery 正在这个目录里运行
    InUse,
    Failed(anyhow::Error),
}

impl From<anyhow::Error> for SetupError {
    fn from(error: anyhow::Error) -> Self {
        SetupError::Failed(error)
    }
}

type Outcome<T> = Result<T, SetupError>;

/// 进度：(已完成字节, 总字节, 正在处理的文件)
pub type Report<'a> = &'a mut dyn FnMut(u64, u64, &str);

/// 安装需要多少空间
pub fn required_bytes(payload: &Payload) -> u64 {
    payload
        .total_bytes()
        .saturating_add(payload.program_length)
        .saturating_add(SPARE_BYTES)
}

/// 用户选的文件夹 → 真正安装的目录：选了别的文件夹时在里面新建 `LetRecovery`，
/// 选的就是 LetRecovery 的目录时直接用它
pub fn target_directory(chosen: &Path) -> PathBuf {
    let named = chosen
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("LetRecovery"));
    if named || chosen.join(PROGRAM).is_file() {
        chosen.to_path_buf()
    } else {
        chosen.join("LetRecovery")
    }
}

/// 装在 `root` 的程序正在运行：正在运行的程序不能以写入方式打开
pub fn in_use(root: &Path) -> bool {
    const ERROR_SHARING_VIOLATION: i32 = 32;
    let program = &root.join(PROGRAM);
    program.is_file()
        && OpenOptions::new()
            .write(true)
            .open(program)
            .is_err_and(|error| error.raw_os_error() == Some(ERROR_SHARING_VIOLATION))
}

/// 改名；杀毒软件刚好在扫描这个文件时等一等再试
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    const BUSY: [i32; 2] = [5, 32];
    let mut attempt = 0;
    loop {
        match std::fs::rename(from, to) {
            Err(error)
                if attempt < 20
                    && error
                        .raw_os_error()
                        .is_some_and(|code| BUSY.contains(&code)) =>
            {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            result => return result,
        }
    }
}

fn create_parent(path: &Path) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("建立 {}", parent.display()))?;
    }
    Ok(())
}

/// 装着的那个版本的清单（增量更新会同步更新它）
pub fn installed_manifest(root: &Path) -> Option<UpdateManifest> {
    let path = root.join(RELEASE_MANIFEST_PATH);
    let bytes = std::fs::read(&path).ok()?;
    match UpdateManifest::parse(&bytes) {
        Ok(manifest) => Some(manifest),
        Err(error) => {
            log::warn!("[SETUP] {} 无效: {error}", path.display());
            None
        }
    }
}

/// 上一个版本装了哪些文件
fn installed_files(root: &Path) -> Vec<String> {
    installed_manifest(root).map_or_else(Vec::new, |manifest| {
        manifest.files.into_iter().map(|file| file.path).collect()
    })
}

/// 这个安装包比装着的新还是旧。
///
/// 版本号换过写法（2026.11.14 → 1.0.0.1），不能按大小比，看构建时间；版本号相同就是覆盖安装。
/// `new` 是安装包里的发布清单；`recorded` 是“已安装的应用”里记的版本号，读不到清单时用
pub fn relation(
    version: &str,
    new: Option<&UpdateManifest>,
    old: Option<&UpdateManifest>,
    recorded: &str,
) -> Relation {
    let plain = |version: &str| version.trim_start_matches(['v', 'V']).to_owned();
    let installed = old.map_or(recorded, |old| old.version.as_str());
    if plain(installed) == plain(version) {
        return Relation::Same;
    }
    match (new, old) {
        (Some(new), Some(old)) if old.build_epoch > new.build_epoch => Relation::Older,
        _ => Relation::Newer,
    }
}

/// 把文件换上去的过程，出错时可以全部换回来
struct Exchange<'a> {
    root: &'a Path,
    old: PathBuf,
    done: Vec<Change>,
}

struct Change {
    path: PathBuf,
    /// 换上了新文件（否则只是移走了旧文件）
    placed: bool,
    /// 有旧文件在 `.setup-old` 里
    kept: bool,
}

impl Exchange<'_> {
    /// 把现有文件移到 `.setup-old`；没有这个文件时返回 false
    fn put_aside(&self, relative: &Path) -> anyhow::Result<bool> {
        let current = self.root.join(relative);
        if std::fs::symlink_metadata(&current).is_err() {
            return Ok(false);
        }
        let old = self.old.join(relative);
        create_parent(&old)?;
        rename(&current, &old).with_context(|| format!("替换 {}", current.display()))?;
        Ok(true)
    }

    fn place(&mut self, staged: &Path, relative: &Path) -> anyhow::Result<()> {
        let target = self.root.join(relative);
        create_parent(&target)?;
        let kept = self.put_aside(relative)?;
        if let Err(error) = rename(staged, &target) {
            if kept {
                let _ = rename(&self.old.join(relative), &target);
            }
            return Err(error).with_context(|| format!("写入 {}", target.display()));
        }
        self.done.push(Change {
            path: relative.to_path_buf(),
            placed: true,
            kept,
        });
        Ok(())
    }

    fn remove(&mut self, relative: &Path) -> anyhow::Result<()> {
        if self.put_aside(relative)? {
            self.done.push(Change {
                path: relative.to_path_buf(),
                placed: false,
                kept: true,
            });
        }
        Ok(())
    }

    fn roll_back(self) {
        for change in self.done.into_iter().rev() {
            let target = self.root.join(&change.path);
            if change.placed {
                let _ = std::fs::remove_file(&target);
            }
            if change.kept {
                if let Err(error) = rename(&self.old.join(&change.path), &target) {
                    log::error!("[SETUP] 无法恢复 {}: {error}", target.display());
                }
            }
        }
    }
}

/// 安装或更新到 `root`。返回后 `root` 里要么是完整的新版本，要么和原来一样。
pub fn install(payload: &Payload, root: &Path, cancel: &AtomicBool, report: Report) -> Outcome<()> {
    if in_use(root) {
        return Err(SetupError::InUse);
    }
    let created = !root.exists();
    let new = root.join(NEW);
    let old = root.join(OLD);
    // 上次安装中途断电留下的
    remove_tree(&new);
    remove_tree(&old);
    let result = unpack(payload, &new, cancel, report)
        .and_then(|staged| replace_files(root, &new, &old, &staged).map_err(SetupError::Failed));
    remove_tree(&new);
    if result.is_ok() || !old.exists() {
        remove_tree(&old);
    } else {
        // 换回旧文件后这里应该是空的；还有东西就留着，不能删掉用户原来的程序
        remove_empty(&old);
    }
    if result.is_err() && created {
        remove_empty(root);
    }
    result
}

/// 把解压好的文件换上去；出错时全部换回来
fn replace_files(root: &Path, new: &Path, old: &Path, staged: &[PathBuf]) -> anyhow::Result<()> {
    let previous = installed_files(root);
    let mut exchange = Exchange {
        root,
        old: old.to_path_buf(),
        done: Vec::new(),
    };
    let result = exchange_all(&mut exchange, new, staged, &previous);
    if result.is_err() {
        exchange.roll_back();
    }
    result
}

fn exchange_all(
    exchange: &mut Exchange,
    new: &Path,
    staged: &[PathBuf],
    previous: &[String],
) -> anyhow::Result<()> {
    for relative in staged {
        if relative == Path::new(CONFIG) && exchange.root.join(relative).exists() {
            continue;
        }
        exchange.place(&new.join(relative), relative)?;
    }
    // 新版本不再需要的文件
    let names: HashSet<String> = staged
        .iter()
        .map(|path| path.to_string_lossy().to_lowercase())
        .collect();
    for path in previous.iter().filter_map(|path| safe_path(path)) {
        let kept =
            path == Path::new(CONFIG) || names.contains(&path.to_string_lossy().to_lowercase());
        if !kept {
            exchange.remove(&path)?;
        }
    }
    Ok(())
}

/// 解压到 `new`，每个文件都核对。返回相对路径
fn unpack(
    payload: &Payload,
    new: &Path,
    cancel: &AtomicBool,
    report: Report,
) -> Outcome<Vec<PathBuf>> {
    let total = payload.total_bytes();
    let mut done = 0;
    let mut staged = Vec::new();
    for file in &payload.manifest.files {
        let relative = safe_path(&file.path).ok_or_else(|| anyhow!("路径无效: {}", file.path))?;
        let path = new.join(&relative);
        create_parent(&path)?;
        let mut output = File::create(&path).with_context(|| format!("建立 {}", path.display()))?;
        report(done, total, &file.path);
        let finished = payload.copy(file, &mut output, cancel, &mut |count| {
            done += count;
            report(done, total, &file.path);
        })?;
        if !finished {
            return Err(SetupError::Cancelled);
        }
        staged.push(relative);
    }
    let path = new.join(UNINSTALLER);
    let mut output = File::create(&path).with_context(|| format!("建立 {}", path.display()))?;
    payload.copy_program(&mut output)?;
    output.flush().map_err(anyhow::Error::from)?;
    staged.push(PathBuf::from(UNINSTALLER));
    // 最后检查一次：换文件开始以后就不能取消了
    if cancel.load(Ordering::Relaxed) {
        return Err(SetupError::Cancelled);
    }
    Ok(staged)
}

/// 上级目录换成真实路径，最后一级不变。`safe_tree` 只肯动与实际位置逐字相同的路径，而安装位置可能写成短文件名
/// （`C:\Users\ADMINI~1\…`），也可能在联接里
fn real_parent(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => std::fs::canonicalize(parent)
            .map_or_else(|_| path.to_path_buf(), |real| real.join(name)),
        _ => path.to_path_buf(),
    }
}

/// 删除整棵目录（不跟随联接）；删不掉的只记日志
fn remove_tree(path: &Path) {
    if std::fs::symlink_metadata(path).is_err() {
        return;
    }
    let path = &real_parent(path);
    let report = lr_core::safe_tree::clean(
        path,
        &lr_core::safe_tree::TreeFilter::default(),
        true,
        &AtomicBool::new(false),
        &mut |_| {},
    );
    if report.skipped > 0 {
        log::warn!(
            "[SETUP] {} 里有 {} 项没能删除",
            path.display(),
            report.skipped
        );
        crate::integration::delete_on_restart(path);
    }
}

/// 从里到外删除空文件夹；有文件的留下
pub fn remove_empty(path: &Path) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            remove_empty(&entry.path());
        }
    }
    let _ = std::fs::remove_dir(path);
}

/// `root` 是不是 LetRecovery 的安装目录：卸载前确认，免得删错地方
pub fn is_installation(root: &Path) -> bool {
    root.parent().is_some()
        && (root.join(PROGRAM).is_file() || root.join(RELEASE_MANIFEST_PATH).is_file())
}

/// 卸载。默认保留设置、下载的文件和日志，`everything` 为 true 时一起删除。
pub fn uninstall(root: &Path, everything: bool, report: Report) -> Outcome<()> {
    if !is_installation(root) {
        return Err(anyhow!("{} 里没有 LetRecovery", root.display()).into());
    }
    if in_use(root) {
        return Err(SetupError::InUse);
    }
    let mut files: Vec<PathBuf> = installed_files(root)
        .iter()
        .filter_map(|path| safe_path(path))
        .filter(|path| path != Path::new(CONFIG))
        .collect();
    files.push(PathBuf::from(PROGRAM));
    files.push(PathBuf::from(UNINSTALLER));
    if everything {
        files.push(PathBuf::from(CONFIG));
    }
    // 增量更新的工作目录，以及更新时加进 bin 的文件
    let mut trees = vec!["bin", "update", NEW, OLD];
    if everything {
        trees.extend(["downloads", "log"]);
    }
    let total = (files.len() + trees.len()) as u64;
    let mut failed = Vec::new();
    for (index, relative) in files.iter().enumerate() {
        report(index as u64, total, &relative.to_string_lossy());
        if let Err(error) = delete_file(&root.join(relative)) {
            log::warn!("[SETUP] 无法删除 {}: {error}", relative.display());
            failed.push(relative.clone());
        }
    }
    for (index, name) in trees.iter().enumerate() {
        report((files.len() + index) as u64, total, name);
        remove_tree(&root.join(name));
    }
    // 语言文件等所在的文件夹，空了就删；用户自己放进来的文件会留下
    let mut folders: Vec<PathBuf> = files
        .iter()
        .flat_map(|file| file.ancestors().skip(1))
        .filter(|folder| !folder.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .collect();
    folders.sort_by_key(|folder| std::cmp::Reverse(folder.components().count()));
    folders.dedup();
    for folder in folders {
        let _ = std::fs::remove_dir(root.join(folder));
    }
    let _ = std::fs::remove_dir(root);
    report(total, total, "");
    if failed.iter().any(|path| path == Path::new(PROGRAM)) {
        return Err(anyhow!("无法删除 {PROGRAM}").into());
    }
    for path in failed {
        crate::integration::delete_on_restart(&root.join(path));
    }
    Ok(())
}

/// 删除文件；不存在也算成功。卸载程序刚从这里启动过，可能要等它退出
fn delete_file(path: &Path) -> std::io::Result<()> {
    let mut attempt = 0;
    loop {
        match std::fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) if attempt >= 30 => return Err(error),
            Err(_) => {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload::tests::{build, temporary};

    fn payload(root: &Path, files: &[(&str, &[u8])]) -> Payload {
        let file = root.join("setup.exe");
        std::fs::write(&file, build(b"MZ setup", files, b"")).unwrap();
        Payload::open(&file).unwrap().unwrap()
    }
    fn run(payload: &Payload, root: &Path) -> Outcome<()> {
        install(payload, root, &AtomicBool::new(false), &mut |_, _, _| {})
    }
    fn read(root: &Path, path: &str) -> Option<String> {
        std::fs::read_to_string(root.join(path)).ok()
    }
    fn manifest(files: &[&str]) -> String {
        let hash = lr_core::hash::sha256_bytes(b"x");
        let list: Vec<String> = files
            .iter()
            .map(|path| format!(r#"{{"path":"{path}","size":1,"sha256":"{hash}"}}"#))
            .collect();
        format!(
            r#"{{"schema_version":1,"product":"LetRecovery","version":"v1.0.0.1","build_epoch":1,"files":[{}]}}"#,
            list.join(",")
        )
    }

    #[test]
    fn the_same_version_is_installed_over_itself() {
        let release = |version: &str, epoch: u64| UpdateManifest {
            version: version.into(),
            build_epoch: epoch,
            ..UpdateManifest::parse(manifest(&[PROGRAM]).as_bytes()).unwrap()
        };
        let new = release("v1.0.0.1", 200);
        for (old, recorded, expected) in [
            // 装好以后再打开同一个安装包；自己重新编译过的也算
            (Some(release("v1.0.0.1", 200)), "", Relation::Same),
            (Some(release("1.0.0.1", 150)), "", Relation::Same),
            (None, "1.0.0.1", Relation::Same),
            // 旧的日期版本号数字更大，但更早
            (Some(release("v2026.11.14", 100)), "", Relation::Newer),
            (None, "2026.11.14", Relation::Newer),
            (None, "", Relation::Newer),
            (Some(release("v1.0.0.2", 300)), "", Relation::Older),
        ] {
            let result = relation(&new.version, Some(&new), old.as_ref(), recorded);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn installs_and_leaves_nothing_behind() {
        let work = temporary("install");
        let root = work.join("LetRecovery");
        let package = payload(&work, &[("LetRecovery.exe", b"new"), ("bin/a.dll", b"dll")]);
        run(&package, &root).unwrap();
        assert_eq!(read(&root, "LetRecovery.exe").as_deref(), Some("new"));
        assert_eq!(read(&root, "bin/a.dll").as_deref(), Some("dll"));
        assert_eq!(read(&root, UNINSTALLER).as_deref(), Some("MZ setup"));
        assert!(!root.join(NEW).exists() && !root.join(OLD).exists());
        std::fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn an_update_keeps_the_settings_and_removes_old_files() {
        let work = temporary("update");
        let root = work.join("LetRecovery");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::create_dir_all(root.join("downloads")).unwrap();
        for (path, text) in [
            ("LetRecovery.exe", "old"),
            ("config.json", "mine"),
            ("bin/gone.dll", "old"),
            ("downloads/windows.iso", "image"),
        ] {
            std::fs::write(root.join(path), text).unwrap();
        }
        let list = manifest(&["LetRecovery.exe", "bin/gone.dll"]);
        std::fs::write(root.join(RELEASE_MANIFEST_PATH), list).unwrap();
        let package = payload(
            &work,
            &[("LetRecovery.exe", b"new"), ("config.json", b"default")],
        );
        run(&package, &root).unwrap();
        assert_eq!(read(&root, "LetRecovery.exe").as_deref(), Some("new"));
        assert_eq!(read(&root, "config.json").as_deref(), Some("mine"));
        assert_eq!(
            read(&root, "downloads/windows.iso").as_deref(),
            Some("image")
        );
        assert!(!root.join("bin/gone.dll").exists());
        std::fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn a_failed_or_cancelled_install_changes_nothing() {
        let work = temporary("rollback");
        let root = work.join("LetRecovery");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("LetRecovery.exe"), "old").unwrap();
        // 同名的文件夹挡住了第二个文件：第一个已经换上去的要换回来
        std::fs::write(root.join("bin"), "a file, not a folder").unwrap();
        let package = payload(&work, &[("LetRecovery.exe", b"new"), ("bin/a.dll", b"dll")]);
        assert!(matches!(run(&package, &root), Err(SetupError::Failed(_))));
        assert_eq!(read(&root, "LetRecovery.exe").as_deref(), Some("old"));
        assert!(!root.join(NEW).exists());

        let cancelled = install(&package, &root, &AtomicBool::new(true), &mut |_, _, _| {});
        assert!(matches!(cancelled, Err(SetupError::Cancelled)));
        assert_eq!(read(&root, "LetRecovery.exe").as_deref(), Some("old"));
        // 新建的目录取消后不留下
        let fresh = work.join("Fresh");
        let _ = install(&package, &fresh, &AtomicBool::new(true), &mut |_, _, _| {});
        assert!(!fresh.exists());
        std::fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn uninstalling_keeps_downloads_unless_asked() {
        let work = temporary("uninstall");
        let root = work.join("LetRecovery");
        let list = manifest(&["LetRecovery.exe", "lang/en-US.json"]);
        let package = payload(
            &work,
            &[
                ("LetRecovery.exe", b"x"),
                ("lang/en-US.json", b"x"),
                (RELEASE_MANIFEST_PATH, list.as_bytes()),
                ("config.json", b"{}"),
            ],
        );
        assert_eq!(package.release().unwrap().build_epoch, 1);
        for everything in [false, true] {
            run(&package, &root).unwrap();
            std::fs::create_dir_all(root.join("downloads")).unwrap();
            std::fs::write(root.join("downloads/a.iso"), "image").unwrap();
            uninstall(&root, everything, &mut |_, _, _| {}).unwrap();
            assert_eq!(root.join("downloads/a.iso").exists(), !everything);
            assert_eq!(root.join("config.json").exists(), !everything);
            assert!(!root.join("LetRecovery.exe").exists());
            assert!(!root.join("lang").exists() && !root.join("bin").exists());
            assert_eq!(root.exists(), !everything);
        }
        // 不是 LetRecovery 的目录：什么都不删
        let other = work.join("Other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("mine.txt"), "x").unwrap();
        assert!(uninstall(&other, true, &mut |_, _, _| {}).is_err());
        assert!(other.join("mine.txt").exists());
        std::fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn a_chosen_folder_gets_its_own_subfolder() {
        let work = temporary("target");
        assert_eq!(target_directory(&work), work.join("LetRecovery"));
        let own = work.join("letrecovery");
        assert_eq!(target_directory(&own), own);
        std::fs::write(work.join(PROGRAM), "x").unwrap();
        assert_eq!(target_directory(&work), work);
        std::fs::remove_dir_all(work).unwrap();
    }
}
