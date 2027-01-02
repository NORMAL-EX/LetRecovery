// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 一次写出一组文件的备份：SWM 分卷，和由 Ghost 写的镜像（可能带 .ghs 分卷）。
//!
//! WIM、ESD 只有一个文件，由 [`crate::backup_atomic_publish`] 发布。这里的备份是一组文件，做法是：
//!
//! 1. 全部先写进目标旁边的私有文件夹，写完核对；
//! 2. 记下清单（要放出哪些、要换下哪些旧文件），再逐个移到目标位置。第一个文件最后移：它不在，这组文件
//!    就不会被当成完整的备份；
//! 3. 中途断电后按清单接着移完。移不动时把已经移出来的收回去，换下的旧备份放回原处。
//!
//! 移动都用“目标不存在才成功”的方式，不会盖掉别人的文件。
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::backup_atomic_publish::SecurePublishSession;
use crate::backup_handoff::BackupBaseFileIdentity;
use crate::handoff_auth::SessionId;

/// 重启后由 PE 执行这两种备份。PE 里的 LetRecovery 认识它们时会写上这一条，没有就不能重启过去
pub const PE_CAPABILITY: &str = "backup-file-sets-v1";

const LIST: &str = "publish.list";
const OLD: &str = "previous";
/// 拆分之前的整个镜像
const WHOLE: &str = "whole.wim";
/// Ghost 用逗号和空格分隔参数，路径里不能有；先用这个名字写，移出去时再改名
const GHOST_NAME: &str = "backup.gho";

/// 正在做哪一步，以及这一步的进度（0–100）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Capture(u8),
    Split(u8),
    Check,
    Publish,
}

impl Step {
    /// 换算成整个备份的进度
    pub fn overall(self) -> u8 {
        let part = |from: u32, to: u32, p: u8| from + (to - from) * u32::from(p.min(100)) / 100;
        let value = match self {
            Self::Capture(p) => part(0, 78, p),
            Self::Split(p) => part(78, 90, p),
            Self::Check => 90,
            Self::Publish => 99,
        };
        u8::try_from(value).unwrap_or(99)
    }
}

/// 这次备份写到哪里
#[derive(Clone, Copy)]
pub struct Destination<'a> {
    pub target: &'a Path,
    pub session: &'a SessionId,
    /// 替换已有的备份时，旧备份第一个文件的大小和校验值；None = 只能新建
    pub base: Option<&'a BackupBaseFileIdentity>,
}

/// 一个文件：在私有文件夹里叫什么、放出去叫什么
#[derive(Clone, Debug, PartialEq, Eq)]
struct Member {
    work: String,
    name: String,
}

#[derive(Debug)]
enum Folder {
    /// NTFS：只有系统和管理员能进
    Secure(SecurePublishSession),
    /// exFAT 没有访问权限
    Plain(PathBuf),
}

impl Folder {
    fn path(&self) -> &Path {
        match self {
            Self::Secure(session) => session.path(),
            Self::Plain(path) => path,
        }
    }

    fn plain_path(parent: &Path, session: &SessionId) -> PathBuf {
        parent.join(format!("LetRecovery-BackupPublish-{}", session.as_str()))
    }

    fn create(parent: &Path, session: &SessionId) -> Result<Self> {
        if crate::backup_plain_publish::needs_plain_publish(parent) {
            let path = Self::plain_path(parent, session);
            std::fs::create_dir(&path).context("create the backup working folder")?;
            return Ok(Self::Plain(path));
        }
        SecurePublishSession::create(parent, session).map(Self::Secure)
    }

    /// 上次中断留下的
    fn reopen(parent: &Path, session: &SessionId) -> Result<Option<Self>> {
        if crate::backup_plain_publish::needs_plain_publish(parent) {
            let path = Self::plain_path(parent, session);
            return Ok(path.is_dir().then_some(Self::Plain(path)));
        }
        Ok(SecurePublishSession::open_if_present(parent, session)?.map(Self::Secure))
    }

    fn remove(self) -> Result<()> {
        match self {
            Self::Secure(session) => session.remove_empty(),
            Self::Plain(path) => {
                std::fs::remove_dir(&path).context("remove the backup working folder")
            }
        }
    }
}

/// 正在写的一组文件
#[derive(Debug)]
struct FileSet {
    folder: Folder,
    parent: PathBuf,
}

impl FileSet {
    /// 准备私有文件夹。`home` 是它所在的目录，要和目标在同一个分区。上次中断的已经放出去了就返回 None
    fn prepare(to: Destination<'_>, home: &Path) -> Result<Option<Self>> {
        let parent = to
            .target
            .parent()
            .context("backup destination has no parent")?;
        if let Some(folder) = Folder::reopen(home, to.session)? {
            let set = Self {
                folder,
                parent: parent.to_path_buf(),
            };
            let list = set.folder.path().join(LIST);
            if list.is_file() {
                // 断电前已经核对完：接着移完就行
                let (new, old) = read_list(&list)?;
                set.move_out(&new, &old)?;
                set.close()?;
                return Ok(None);
            }
            set.close()?;
        }
        let existing = existing_members(to.target)?;
        match to.base {
            None => {
                if let Some(name) = existing.first() {
                    bail!("{name} already exists at the backup destination");
                }
            }
            Some(expected) => {
                let found = crate::backup_atomic_publish::inspect_existing_file(to.target)
                    .context("inspect the backup being replaced")?;
                if found.length != expected.length_bytes || found.sha256 != expected.sha256 {
                    bail!("the backup being replaced has changed since it was selected");
                }
            }
        }
        Ok(Some(Self {
            folder: Folder::create(home, to.session)?,
            parent: parent.to_path_buf(),
        }))
    }

    fn work(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// 核对完的一组文件放到目标位置，替换原来的那一组
    fn publish(&self, new: &[Member], old: &[String]) -> Result<()> {
        for member in new {
            let path = self.work(&member.work);
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .and_then(|file| file.sync_all())
                .with_context(|| format!("flush {}", member.work))?;
            if matches!(self.folder, Folder::Secure(_)) {
                crate::scoped_temp_file::restrict_to_system_and_administrators(&path)
                    .with_context(|| format!("protect {}", member.work))?;
            }
        }
        write_list(&self.work(LIST), new, old)?;
        if let Err(error) = self.move_out(new, old) {
            return match self.move_back(new, old) {
                Ok(()) => Err(error),
                Err(rollback) => {
                    Err(error.context(format!("returning the files also failed: {rollback:#}")))
                }
            };
        }
        Ok(())
    }

    /// 旧的换下来，新的放出去。每一步都看实际在哪，所以断电后再来一次会接着做
    fn move_out(&self, new: &[Member], old: &[String]) -> Result<()> {
        let held = self.work(OLD);
        if !old.is_empty() {
            match std::fs::create_dir(&held) {
                Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
                    return Err(error).context("create the folder for the previous backup");
                }
                _ => {}
            }
        }
        for name in old {
            // 同名的新文件还没放出去，说明那里现在是旧的
            let is_old = new
                .iter()
                .find(|member| member.name.eq_ignore_ascii_case(name))
                .is_none_or(|member| self.work(&member.work).exists());
            let (from, to) = (self.parent.join(name), held.join(name));
            if is_old && from.exists() && !to.exists() {
                move_new(&from, &to).with_context(|| format!("set {name} aside"))?;
            }
        }
        let (first, rest) = new.split_first().context("the backup has no files")?;
        for member in rest.iter().chain(std::iter::once(first)) {
            let from = self.work(&member.work);
            if from.exists() {
                move_new(&from, &self.parent.join(&member.name))
                    .with_context(|| format!("publish {}", member.name))?;
            }
        }
        Ok(())
    }

    /// 放到一半失败：收回新的，旧的放回去
    fn move_back(&self, new: &[Member], old: &[String]) -> Result<()> {
        for member in new {
            let (work, target) = (self.work(&member.work), self.parent.join(&member.name));
            if !work.exists() && target.exists() {
                move_new(&target, &work).with_context(|| format!("take back {}", member.name))?;
            }
        }
        for name in old {
            let (held, target) = (self.work(OLD).join(name), self.parent.join(name));
            if held.exists() && !target.exists() {
                move_new(&held, &target).with_context(|| format!("restore {name}"))?;
            }
        }
        Ok(())
    }

    /// 删掉私有文件夹和里面剩下的。换下来的旧备份只有在新的已经就位时才删
    fn close(self) -> Result<()> {
        let list = self.work(LIST);
        if list.is_file() {
            let (new, old) = read_list(&list)?;
            let first = new.first().context("the backup list is empty")?;
            let published = !self.work(&first.work).exists();
            let held = self.work(OLD);
            for name in &old {
                let path = held.join(name);
                if path.exists() {
                    if !published {
                        bail!("{name} of the previous backup is still in the working folder");
                    }
                    remove(&path)?;
                }
            }
            if held.is_dir() {
                std::fs::remove_dir(&held).context("remove the folder of the previous backup")?;
            }
        }
        // 清单最后删：在那之前断电，下次还能认出已经放出去了
        for entry in std::fs::read_dir(self.folder.path())? {
            let path = entry?.path();
            if path.is_file() && path != list {
                remove(&path)?;
            }
        }
        remove(&list)?;
        self.folder.remove()
    }

    fn finish(self, written: Result<()>) -> Result<()> {
        match (written, self.close()) {
            (Ok(()), Ok(())) => Ok(()),
            // 备份已经好了，只是临时文件夹没删掉
            (Ok(()), Err(error)) => {
                log::warn!("[BACKUP] 备份已完成，临时文件夹没能删除: {error:#}");
                Ok(())
            }
            (Err(error), Ok(())) => Err(error),
            (Err(error), Err(cleanup)) => {
                log::warn!("[BACKUP] 临时文件夹没能删除: {cleanup:#}");
                Err(error)
            }
        }
    }
}

/// 要写的 SWM 备份
pub struct SwmBackup<'a> {
    pub to: Destination<'a>,
    /// 每个分卷最大多少 MB
    pub part_mb: u32,
    pub name: &'a str,
    pub description: &'a str,
}

/// 写一组 SWM 分卷：先用 `capture` 写出整个 WIM，再拆开、核对、放到目标位置
pub fn write_swm(
    backup: &SwmBackup<'_>,
    report: &(dyn Fn(Step) + Sync),
    capture: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let target = backup.to.target;
    let home = target
        .parent()
        .context("backup destination has no parent")?;
    let old = replaced(backup.to)?;
    let Some(set) = FileSet::prepare(backup.to, home)? else {
        return Ok(());
    };
    fill_swm(set, &old, backup, report, capture)
}

fn fill_swm(
    set: FileSet,
    old: &[String],
    backup: &SwmBackup<'_>,
    report: &(dyn Fn(Step) + Sync),
    capture: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let first = file_name(backup.to.target)?;
    let written = (|| {
        let whole = set.work(WHOLE);
        capture(&whole)?;
        let catalog = crate::wimlib::read_verified_backup_catalog(&whole)
            .map_err(anyhow::Error::msg)
            .context("verify the captured image")?;
        crate::backup_image_catalog::verify_fresh_catalog(
            &catalog,
            backup.name,
            backup.description,
        )?;
        let size = std::fs::metadata(&whole)?.len();
        require_space(set.folder.path(), size)?;
        let part = set.work(&first);
        split(&whole, &part, backup.part_mb, size, report)?;
        remove(&whole)?;
        report(Step::Check);
        let parts = members(&part)?;
        let split_catalog = crate::wimlib::read_verified_split_catalog(&parts)
            .map_err(anyhow::Error::msg)
            .context("verify the split image")?;
        crate::backup_image_catalog::verify_fresh_catalog(
            &split_catalog,
            backup.name,
            backup.description,
        )?;
        let new = parts
            .iter()
            .map(|path| {
                let name = file_name(path)?;
                Ok(Member {
                    work: name.clone(),
                    name,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        report(Step::Publish);
        set.publish(&new, old)
    })();
    set.finish(written)
}

/// 拆分时按已经写出多少来报进度：wimlib 的拆分没有单独的进度
fn split(
    whole: &Path,
    first: &Path,
    part_mb: u32,
    size: u64,
    report: &(dyn Fn(Step) + Sync),
) -> Result<()> {
    let folder = first.parent().context("split image has no folder")?;
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut last = u8::MAX;
            while !done.load(std::sync::atomic::Ordering::Acquire) {
                let written = folder_size(folder).saturating_sub(size);
                let percent = (written.saturating_mul(100) / size.max(1)).min(99) as u8;
                if percent != last {
                    last = percent;
                    report(Step::Split(percent));
                }
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        });
        let result = crate::wimlib::WimlibManager::new()
            .and_then(|engine| {
                engine.split_wim(
                    &whole.to_string_lossy(),
                    &first.to_string_lossy(),
                    u64::from(part_mb),
                )
            })
            .map_err(anyhow::Error::msg)
            .context("split the captured image");
        done.store(true, std::sync::atomic::Ordering::Release);
        result
    })
}

/// 要写的 Ghost 备份。`home` 是目标所在分区的根目录（带盘符），Ghost 只认盘符
pub struct GhostBackup<'a> {
    pub to: Destination<'a>,
    pub home: &'a Path,
    /// 源分区用掉的空间，用来核对写出来的镜像是不是小得不正常
    pub used_bytes: u64,
}

/// 写一份 Ghost 镜像：`dump` 让 Ghost 写到给它的路径，`check` 让 Ghost 自己核对一遍
pub fn write_ghost(
    backup: &GhostBackup<'_>,
    report: &(dyn Fn(Step) + Sync),
    dump: impl FnOnce(&Path) -> Result<()>,
    check: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let old = replaced(backup.to)?;
    let Some(set) = FileSet::prepare(backup.to, backup.home)? else {
        return Ok(());
    };
    fill_ghost(set, &old, backup, report, dump, check)
}

fn fill_ghost(
    set: FileSet,
    old: &[String],
    backup: &GhostBackup<'_>,
    report: &(dyn Fn(Step) + Sync),
    dump: impl FnOnce(&Path) -> Result<()>,
    check: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let first = file_name(backup.to.target)?;
    let written = (|| {
        let image = set.work(GHOST_NAME);
        dump(&image)?;
        let files = members(&image).context("Ghost did not write a complete image")?;
        let size = files
            .iter()
            .map(|path| std::fs::metadata(path).map(|data| data.len()))
            .sum::<std::io::Result<u64>>()?;
        if suspiciously_small(size, backup.used_bytes) {
            bail!(
                "the Ghost image holds {size} bytes for {} used bytes; Ghost may have read another partition",
                backup.used_bytes
            );
        }
        report(Step::Check);
        check(&image)?;
        let new = files
            .iter()
            .map(|path| {
                let work = file_name(path)?;
                let name = ghost_member_name(&first, &work)?;
                Ok(Member { work, name })
            })
            .collect::<Result<Vec<_>>>()?;
        report(Step::Publish);
        set.publish(&new, old)
    })();
    set.finish(written)
}

/// 写出来的镜像还不到已用空间的 3%：Ghost 多半读错了分区。分区里本来就没多少东西时不判断
fn suspiciously_small(size: u64, used: u64) -> bool {
    const GIB: u64 = 1024 * 1024 * 1024;
    size < 64 * 1024 || (used > 2 * GIB && size < used / 100 * 3)
}

/// 私有文件夹里的 `backup001.ghs` 放出去叫 `<目标名>001.ghs`
fn ghost_member_name(first: &str, work: &str) -> Result<String> {
    if work.eq_ignore_ascii_case(GHOST_NAME) {
        return Ok(first.to_owned());
    }
    let stem = GHOST_NAME.trim_end_matches(".gho");
    let suffix = work
        .get(stem.len()..)
        .filter(|_| work[..stem.len()].eq_ignore_ascii_case(stem))
        .context("Ghost wrote an unexpected span name")?;
    let target_stem = Path::new(first)
        .file_stem()
        .and_then(|value| value.to_str())
        .context("backup destination has no name")?;
    Ok(format!("{target_stem}{suffix}"))
}

/// 写出来的一组文件，第一个在最前；编号不能有缺。规则与安装时认分卷的相同（测试里对照），但不用把路径换成
/// 盘符形式：PE 里的分区可能没有盘符
fn members(first: &Path) -> Result<Vec<PathBuf>> {
    let names = existing_members(first)?;
    let head = file_name(first)?;
    let parent = first.parent().context("the image has no folder")?;
    let second = if head.to_ascii_lowercase().ends_with(".gho") {
        1
    } else {
        2
    };
    for (position, name) in names.iter().enumerate() {
        let expected = if position == 0 {
            0
        } else {
            position - 1 + second
        };
        if member_index(&head, name) != Some(expected) {
            bail!("part {} of the image is missing", position + 1);
        }
    }
    if names.is_empty() {
        bail!("the image was not written");
    }
    Ok(names.iter().map(|name| parent.join(name)).collect())
}

/// 替换时要换下来的旧文件：第一个和它的全部分卷
fn replaced(to: Destination<'_>) -> Result<Vec<String>> {
    if to.base.is_none() {
        return Ok(Vec::new());
    }
    existing_members(to.target)
}

/// 目标位置已有的同一组文件，第一个在最前。编号有缺的也算：留着会和新的混在一起
fn existing_members(target: &Path) -> Result<Vec<String>> {
    let parent = target
        .parent()
        .context("backup destination has no parent")?;
    let first = file_name(target)?;
    let mut found = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(parent).context("read the backup destination")? {
        let name = entry?.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(index) = member_index(&first, name) {
            found.insert(index, name.to_owned());
        }
    }
    Ok(found.into_values().collect())
}

/// `candidate` 是 `first` 这一组里的第几个；不是一组的返回 None。SWM 的第二个文件是 2，Ghost 的是 1（或 001）
fn member_index(first: &str, candidate: &str) -> Option<usize> {
    if candidate.eq_ignore_ascii_case(first) {
        return Some(0);
    }
    let (stem, extension) = first.rsplit_once('.')?;
    let (name, found) = candidate.rsplit_once('.')?;
    let ghost = extension.eq_ignore_ascii_case("gho");
    let span = if ghost { "ghs" } else { extension };
    if !found.eq_ignore_ascii_case(span) || !name.get(..stem.len())?.eq_ignore_ascii_case(stem) {
        return None;
    }
    let digits = name.get(stem.len()..)?;
    if digits.is_empty() {
        return ghost.then_some(1);
    }
    let index: usize = digits.parse().ok()?;
    let written_plainly = digits == index.to_string();
    let accepted = if ghost {
        index >= 1 && (written_plainly || digits == format!("{index:03}"))
    } else {
        index >= 2 && written_plainly
    };
    accepted.then_some(index)
}

fn file_name(path: &Path) -> Result<String> {
    path.file_name()
        .and_then(|value| value.to_str())
        .map(str::to_owned)
        .context("backup file name is not valid Unicode")
}

fn folder_size(folder: &Path) -> u64 {
    std::fs::read_dir(folder).map_or(0, |entries| {
        entries
            .flatten()
            .filter_map(|entry| entry.metadata().ok())
            .filter(|data| data.is_file())
            .map(|data| data.len())
            .sum()
    })
}

fn move_new(from: &Path, to: &Path) -> Result<()> {
    crate::scoped_temp_file::atomic_publish_new_path(from, to).map_err(anyhow::Error::from)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("remove {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// 拆分时整个镜像和分卷要同时放得下，不够就在拆之前停下来
fn require_space(folder: &Path, needed: u64) -> Result<()> {
    const SPARE: u64 = 64 * 1024 * 1024;
    let Some(free) = free_bytes(folder) else {
        return Ok(());
    };
    if free < needed.saturating_add(SPARE) {
        bail!(NotEnoughSpace {
            missing: needed.saturating_add(SPARE) - free
        });
    }
    Ok(())
}

/// 保存位置放不下拆分出来的分卷
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotEnoughSpace {
    pub missing: u64,
}

impl std::fmt::Display for NotEnoughSpace {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "splitting the image needs {} more bytes at the backup destination",
            self.missing
        )
    }
}

impl std::error::Error for NotEnoughSpace {}

#[cfg(windows)]
fn free_bytes(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = folder.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0_u64;
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut free), None, None) }.ok()?;
    Some(free)
}

#[cfg(not(windows))]
fn free_bytes(_folder: &Path) -> Option<u64> {
    None
}

/// 清单：一行一个文件，`new=私有文件夹里的名字|放出去的名字` 或 `old=名字`。文件名里不会有竖线
fn write_list(path: &Path, new: &[Member], old: &[String]) -> Result<()> {
    use std::io::Write;
    let mut text = String::new();
    for member in new {
        text.push_str(&format!("new={}|{}\n", member.work, member.name));
    }
    for name in old {
        text.push_str(&format!("old={name}\n"));
    }
    text.push_str("end\n");
    let mut file = std::fs::File::create(path).context("write the backup list")?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .context("write the backup list")
}

fn read_list(path: &Path) -> Result<(Vec<Member>, Vec<String>)> {
    let text = std::fs::read_to_string(path).context("read the backup list")?;
    let (mut new, mut old, mut complete) = (Vec::new(), Vec::new(), false);
    let plain = |name: &str| !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "..";
    for line in text.lines() {
        if complete {
            bail!("the backup list has extra lines");
        }
        if line == "end" {
            complete = true;
        } else if let Some((work, name)) = line
            .strip_prefix("new=")
            .and_then(|value| value.split_once('|'))
            .filter(|(work, name)| plain(work) && plain(name))
        {
            new.push(Member {
                work: work.into(),
                name: name.into(),
            });
        } else if let Some(name) = line.strip_prefix("old=").filter(|name| plain(name)) {
            old.push(name.to_owned());
        } else {
            bail!("the backup list is damaged");
        }
    }
    if !complete || new.is_empty() {
        bail!("the backup list is incomplete");
    }
    Ok((new, old))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "0123456789abcdef0123456789abcdef";

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lr-set-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn session() -> SessionId {
        SessionId::parse(SESSION).unwrap()
    }

    /// 不依赖访问权限的私有文件夹：测试环境不一定是管理员
    fn plain_set(root: &Path) -> FileSet {
        let path = root.join("working");
        std::fs::create_dir(&path).unwrap();
        FileSet {
            folder: Folder::Plain(path),
            parent: root.to_path_buf(),
        }
    }

    fn write_members(set: &FileSet, files: &[(&str, &str)]) -> Vec<Member> {
        files
            .iter()
            .map(|(name, text)| {
                std::fs::write(set.work(name), text).unwrap();
                Member {
                    work: (*name).into(),
                    name: (*name).into(),
                }
            })
            .collect()
    }

    fn listing(root: &Path) -> Vec<(String, String)> {
        let mut found: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .flatten()
            .filter(|entry| entry.path().is_file())
            .map(|entry| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(entry.path()).unwrap(),
                )
            })
            .collect();
        found.sort();
        found
    }

    fn pairs(files: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut found: Vec<_> = files
            .iter()
            .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
            .collect();
        found.sort();
        found
    }

    #[test]
    fn a_new_set_appears_complete_and_the_working_folder_goes_away() {
        let root = root("create");
        let set = plain_set(&root);
        let files = [("s.swm", "1"), ("s2.swm", "2"), ("s3.swm", "3")];
        let new = write_members(&set, &files);
        let published = set.publish(&new, &[]);
        set.finish(published).unwrap();
        assert_eq!(listing(&root), pairs(&files));
        assert!(!root.join("working").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// 旧的有四个分卷，新的只有两个：旧的一个都不能剩下
    #[test]
    fn replacing_removes_every_old_part() {
        let root = root("replace");
        for name in ["s.swm", "s2.swm", "s3.swm", "s4.swm"] {
            std::fs::write(root.join(name), "old").unwrap();
        }
        std::fs::write(root.join("s2x.swm"), "other").unwrap();
        let old = existing_members(&root.join("s.swm")).unwrap();
        assert_eq!(old, ["s.swm", "s2.swm", "s3.swm", "s4.swm"]);
        let set = plain_set(&root);
        let new = write_members(&set, &[("s.swm", "new"), ("s2.swm", "new")]);
        let published = set.publish(&new, &old);
        set.finish(published).unwrap();
        assert_eq!(
            listing(&root),
            pairs(&[("s.swm", "new"), ("s2.swm", "new"), ("s2x.swm", "other")])
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    /// 移到一半有人占了名字：新的全部收回，旧的原样放回，别人的文件不动
    #[test]
    fn a_failure_halfway_puts_the_old_backup_back() {
        let root = root("rollback");
        let old_files = [("s.swm", "old one"), ("s2.swm", "old two")];
        for (name, text) in old_files {
            std::fs::write(root.join(name), text).unwrap();
        }
        let old = existing_members(&root.join("s.swm")).unwrap();
        let set = plain_set(&root);
        let new = write_members(&set, &[("s.swm", "a"), ("s2.swm", "b"), ("s3.swm", "c")]);
        std::fs::write(root.join("s3.swm"), "somebody else").unwrap();
        let published = set.publish(&new, &old);
        assert!(published.is_err());
        assert!(set.finish(published).is_err());
        assert_eq!(
            listing(&root),
            pairs(&[
                ("s.swm", "old one"),
                ("s2.swm", "old two"),
                ("s3.swm", "somebody else")
            ])
        );
        assert!(!root.join("working").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// 在每一步之后断电，重新来一次都能接着做完
    #[test]
    fn a_power_cut_at_any_point_is_finished_next_time() {
        for cut in 0..=6 {
            let root = root(&format!("cut{cut}"));
            for name in ["s.swm", "s2.swm", "s3.swm"] {
                std::fs::write(root.join(name), "old").unwrap();
            }
            let old = existing_members(&root.join("s.swm")).unwrap();
            let set = plain_set(&root);
            let files = [("s.swm", "new 1"), ("s2.swm", "new 2")];
            let new = write_members(&set, &files);
            write_list(&set.work(LIST), &new, &old).unwrap();
            // 依次是：建文件夹、换下三个旧的、放出第二个、放出第一个
            let held = set.work(OLD);
            let moves = [
                (root.join("s.swm"), held.join("s.swm")),
                (root.join("s2.swm"), held.join("s2.swm")),
                (root.join("s3.swm"), held.join("s3.swm")),
                (set.work("s2.swm"), root.join("s2.swm")),
                (set.work("s.swm"), root.join("s.swm")),
            ];
            if cut > 0 {
                std::fs::create_dir(&held).unwrap();
                for (from, to) in moves.iter().take(cut - 1) {
                    std::fs::rename(from, to).unwrap();
                }
            }
            let (new, old) = read_list(&set.work(LIST)).unwrap();
            set.move_out(&new, &old).unwrap();
            set.close().unwrap();
            assert_eq!(listing(&root), pairs(&files), "在第 {cut} 步断电");
            assert!(!root.join("working").exists());
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn a_damaged_list_is_refused_and_nothing_is_deleted() {
        let root = root("list");
        let path = root.join(LIST);
        for text in [
            "",
            "end\n",
            "new=a.swm|a.swm\n",
            "new=..\\a|b\nend\n",
            "new=a|b\nold=c:d\nend\n",
            "what\nend\n",
        ] {
            std::fs::write(&path, text).unwrap();
            assert!(read_list(&path).is_err(), "{text:?}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn parts_are_recognized_like_the_installer_does() {
        let swm = |name| member_index("系统 备份.swm", name);
        assert_eq!(swm("系统 备份.SWM"), Some(0));
        assert_eq!(swm("系统 备份2.swm"), Some(2));
        assert_eq!(swm("系统 备份12.swm"), Some(12));
        assert_eq!(swm("系统 备份a.swm"), None);
        assert_eq!(swm("系统 备份2.wim"), None);
        assert_eq!(swm("系统.swm"), None);
        let gho = |name| member_index("c.gho", name);
        assert_eq!(gho("C001.GHS"), Some(1));
        assert_eq!(gho("c2.gho"), None);
    }

    /// 这里数出来的，和安装时认出来的必须是同一组
    #[test]
    fn the_set_matches_what_the_installer_will_read() {
        for (index, names) in [
            vec!["a.swm", "a2.swm", "a3.swm"],
            vec!["a.swm", "a2.swm", "a02.swm", "ab.swm", "a2.wim"],
            vec!["a.swm", "a3.swm"],
            vec!["a.gho", "a001.ghs", "a002.ghs"],
            vec!["a.gho", "a.ghs"],
            vec!["a.gho", "a002.ghs"],
            vec!["a.gho", "b001.ghs"],
        ]
        .into_iter()
        .enumerate()
        {
            let root = root(&format!("rule{index}"));
            for name in &names {
                std::fs::write(root.join(name), "x").unwrap();
            }
            let first = root.join(names[0]);
            let base = |paths: Vec<PathBuf>| -> Vec<String> {
                paths.iter().map(|path| file_name(path).unwrap()).collect()
            };
            let ours = members(&first).map(base).ok();
            let installer = crate::install_source_lock::enumerate_install_image_set(&first)
                .map(base)
                .ok();
            assert_eq!(ours, installer, "{names:?}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn ghost_writes_a_safe_name_and_the_set_gets_the_chosen_one() {
        assert_eq!(
            ghost_member_name("我的 备份.gho", "backup.gho").unwrap(),
            "我的 备份.gho"
        );
        assert_eq!(
            ghost_member_name("我的 备份.gho", "BACKUP001.GHS").unwrap(),
            "我的 备份001.GHS"
        );
        assert!(ghost_member_name("a.gho", "other.ghs").is_err());
    }

    /// 读错分区（比如只有 100 MB 的 EFI 分区）写出来的镜像会小得离谱
    #[test]
    fn an_image_of_the_wrong_partition_is_noticed() {
        const GIB: u64 = 1024 * 1024 * 1024;
        assert!(suspiciously_small(40 * 1024 * 1024, 40 * GIB));
        assert!(!suspiciously_small(18 * GIB, 40 * GIB));
        assert!(!suspiciously_small(200 * 1024 * 1024, GIB));
        assert!(suspiciously_small(512, 0));
    }

    /// 真的抓取、拆分、核对、放到位，再用安装时的还原代码恢复，逐个文件比较
    #[test]
    fn a_split_backup_restores_every_byte() {
        let root = root("wimlib");
        let source = root.join("source");
        std::fs::create_dir_all(source.join("文件夹")).unwrap();
        // 压不小的内容：每个 400 KB，共 6 MB，按 1 MB 拆至少有六个分卷
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut noise = |length: usize| -> Vec<u8> {
            (0..length)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                })
                .collect()
        };
        for index in 0..15 {
            std::fs::write(
                source.join(format!("文件夹/{index}.bin")),
                noise(400 * 1024),
            )
            .unwrap();
        }
        let session = session();
        let target = root.join("我的 系统.swm");
        let seen = std::sync::Mutex::new(Vec::new());
        fill_swm(
            plain_set(&root),
            &[],
            &SwmBackup {
                to: Destination {
                    target: &target,
                    session: &session,
                    base: None,
                },
                part_mb: 1,
                name: "测试",
                description: "",
            },
            &|step| seen.lock().unwrap().push(step.overall()),
            |whole| {
                crate::wimlib::WimlibManager::new()
                    .and_then(|engine| {
                        engine.capture_image(
                            &source.to_string_lossy(),
                            &whole.to_string_lossy(),
                            "测试",
                            "",
                            2,
                            None,
                        )
                    })
                    .map_err(anyhow::Error::msg)
            },
        )
        .unwrap();
        assert!(!root.join("working").exists());
        let parts = members(&target).unwrap();
        assert!(parts.len() >= 6, "{parts:?}");
        for part in &parts {
            assert!(std::fs::metadata(part).unwrap().len() <= 1536 * 1024);
        }
        let seen = seen.into_inner().unwrap();
        assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]), "{seen:?}");

        let restored = root.join("restored");
        std::fs::create_dir(&restored).unwrap();
        crate::wimlib::WimlibManager::new()
            .unwrap()
            .apply_image(
                &target.to_string_lossy(),
                &restored.to_string_lossy(),
                1,
                None,
            )
            .unwrap();
        for index in 0..15 {
            let name = format!("文件夹/{index}.bin");
            assert!(
                std::fs::read(source.join(&name)).unwrap()
                    == std::fs::read(restored.join(&name)).unwrap(),
                "{name}"
            );
        }

        // 少一个分卷、或者一个分卷坏了，都要认得出来
        let damaged = &parts[2];
        let good = std::fs::read(damaged).unwrap();
        let mut bad = good.clone();
        let middle = bad.len() / 2;
        bad[middle] ^= 0xff;
        std::fs::write(damaged, &bad).unwrap();
        assert!(crate::wimlib::read_verified_split_catalog(&parts).is_err());
        std::fs::write(damaged, &good).unwrap();
        assert!(crate::wimlib::read_verified_split_catalog(&parts).is_ok());
        assert!(crate::wimlib::read_verified_split_catalog(&parts[..3]).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Ghost 写了两个文件：核对以后按选好的名字放出去；核对不过就什么都不留下
    #[test]
    fn a_ghost_backup_is_checked_before_it_appears() {
        for good in [true, false] {
            let root = root(if good { "ghost" } else { "ghostbad" });
            let session = session();
            let target = root.join("我的 系统.gho");
            let result = fill_ghost(
                plain_set(&root),
                &[],
                &GhostBackup {
                    to: Destination {
                        target: &target,
                        session: &session,
                        base: None,
                    },
                    home: &root,
                    used_bytes: 1024,
                },
                &|_| {},
                |image| {
                    assert!(image.ends_with(GHOST_NAME));
                    std::fs::write(image, vec![1_u8; 70_000])?;
                    std::fs::write(image.with_file_name("backup001.ghs"), b"two")?;
                    Ok(())
                },
                |_| {
                    if good {
                        Ok(())
                    } else {
                        bail!("damaged")
                    }
                },
            );
            assert_eq!(result.is_ok(), good);
            assert_eq!(target.exists(), good);
            assert_eq!(root.join("我的 系统001.ghs").exists(), good);
            assert!(!root.join("working").exists());
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn progress_only_moves_forward() {
        let steps = [
            Step::Capture(0),
            Step::Capture(50),
            Step::Capture(100),
            Step::Split(0),
            Step::Split(99),
            Step::Check,
            Step::Publish,
        ];
        let overall: Vec<u8> = steps.iter().map(|step| step.overall()).collect();
        assert!(
            overall.windows(2).all(|pair| pair[0] <= pair[1]),
            "{overall:?}"
        );
    }
}
