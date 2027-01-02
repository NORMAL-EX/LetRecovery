// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 用户自己改过的 PE 镜像：升级时可以保留它，只换里面的 LetRecovery（实验性功能）。
//!
//! 先看镜像是怎么启动的（`lr_core::pe_launch`），找到它真正运行的那份 LetRecovery。找不到、读不懂启动脚本时
//! 不提供这个选择，并说明原因。升级时写出一个新镜像，核对其余内容一项没变，再替换；原来的镜像留一份备份。
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use lr_core::pe_launch::{self, ImageFiles, Kind, Launch, Problem};
use lr_core::scoped_temp_file::ScopedTempDir;
use lr_core::update_manifest::{path_key, ImageEntry, ImageEntryKind};
use lr_core::wimlib::{Wimlib, WimlibManager};

/// 注册表文件和脚本都不会超过这么大
const MAX_READ: u64 = 128 << 20;

/// 可以保留的镜像
#[derive(Clone, Debug)]
pub struct KeepableImage {
    /// 包内路径，如 `bin/pe/LetRecovery_PE.wim`
    pub path: String,
    /// PE 启动时用的是哪一个映像
    pub image: u32,
    pub launch: Launch,
}

impl KeepableImage {
    /// “PECMD 脚本 X:\Windows\System32\pecmd.ini”
    pub fn startup(&self) -> String {
        let script = in_pe(&self.launch.script);
        match self.launch.kind {
            Kind::Pecmd => crate::tr!("PECMD 脚本 {}", script),
            Kind::Batch if !self.launch.script.is_empty() => crate::tr!("批处理 {}", script),
            Kind::Winpeshl => script,
            Kind::Batch | Kind::Command => crate::tr!("注册表中的启动命令"),
        }
    }

    /// `X:\Program Files\LetRecoveryPE\LetRecoveryPE.exe`
    pub fn program(&self) -> String {
        in_pe(&self.launch.program)
    }
}

/// 镜像里的路径换成 PE 启动后看到的样子
fn in_pe(path: &str) -> String {
    format!("X:\\{}", path.replace('/', "\\"))
}

/// 找出这个镜像里真正会运行的 LetRecovery。不能保留时返回给用户看的原因
pub fn inspect(package_path: &str, wim: &Path) -> Result<KeepableImage, String> {
    let opened = WimFiles::open(wim).map_err(|error| {
        log::warn!("[PE CUSTOM] 无法读取 {}: {error:#}", wim.display());
        crate::tr!("无法读取此镜像")
    })?;
    let command = opened.startup_command().map_err(|error| {
        log::warn!("[PE CUSTOM] 无法读取启动命令: {error:#}");
        crate::tr!("无法读取镜像的启动命令")
    })?;
    log::info!("[PE CUSTOM] {package_path} 的启动命令: {command:?}");
    let launch = pe_launch::find(&command, &opened).map_err(|problem| {
        log::warn!("[PE CUSTOM] {package_path} 不能保留: {problem:?}");
        explain(&problem)
    })?;
    log::info!("[PE CUSTOM] {package_path} 启动 LetRecovery 的方式: {launch:?}");
    if launch.directory().is_empty() {
        return Err(crate::tr!("LetRecovery 位于镜像的根目录中"));
    }
    Ok(KeepableImage {
        path: package_path.to_owned(),
        image: opened.image,
        launch,
    })
}

fn explain(problem: &Problem) -> String {
    match problem {
        Problem::NoCommand => crate::tr!("镜像里没有启动命令"),
        Problem::Unsupported(program) => crate::tr!("不支持用 {} 启动的镜像", program),
        Problem::Unreadable(script) => crate::tr!("读不懂启动脚本 {}", script),
        Problem::NotStarted => crate::tr!("启动脚本里没有运行 LetRecovery"),
        Problem::ProgramMissing(program) => {
            crate::tr!("启动脚本运行的 {} 不在镜像中", program)
        }
    }
}

/// 一个 WIM 里的文件。目录树一次读好，文件用到时才解压
struct WimFiles {
    manager: WimlibManager,
    wim: String,
    image: u32,
    entries: HashMap<String, (String, u64)>,
    folder: ScopedTempDir,
}

impl WimFiles {
    fn open(wim: &Path) -> Result<WimFiles> {
        let text = wim.to_str().context("path is not valid Unicode")?;
        let image = boot_image(text)?;
        let manager = WimlibManager::new().map_err(|error| anyhow!(error))?;
        let listing = manager
            .list_image_entries(text, image as i32)
            .map_err(|error| anyhow!(error))?;
        let entries = listing.entries.iter().filter_map(file_entry).collect();
        Ok(WimFiles {
            manager,
            wim: text.to_owned(),
            image,
            entries,
            folder: ScopedTempDir::create_in(&std::env::temp_dir(), "pe-custom")?,
        })
    }

    fn extract(&self, path: &str) -> Result<Vec<u8>> {
        let (name, size) = self
            .entries
            .get(&path_key(path))
            .with_context(|| format!("{path} is not in the image"))?;
        if *size > MAX_READ {
            bail!("{name} is too large");
        }
        self.manager
            .extract_to_read(
                &self.wim,
                self.image,
                self.folder.path().to_string_lossy().as_ref(),
                &[format!("\\{}", name.replace('/', "\\")).as_str()],
            )
            .map_err(|error| anyhow!(error))?;
        let file: PathBuf = name
            .split('/')
            .fold(self.folder.path().to_path_buf(), |path, part| {
                path.join(part)
            });
        std::fs::read(&file).with_context(|| format!("read {}", file.display()))
    }

    /// PE 启动后第一个运行的命令：`HKLM\SYSTEM\Setup\CmdLine`
    fn startup_command(&self) -> Result<String> {
        let hive = self.extract("Windows/System32/config/SYSTEM")?;
        lr_core::regf::read_string(&hive, &["Setup"], "CmdLine")
            .context("the SYSTEM hive has no Setup\\CmdLine")
    }
}

impl ImageFiles for WimFiles {
    fn find(&self, path: &str) -> Option<String> {
        self.entries
            .get(&path_key(path))
            .map(|(name, _)| name.clone())
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.extract(path)
            .inspect_err(|error| log::warn!("[PE CUSTOM] 无法读取 {path}: {error:#}"))
            .ok()
    }
}

fn file_entry(entry: &ImageEntry) -> Option<(String, (String, u64))> {
    match &entry.kind {
        ImageEntryKind::File { size, .. } => {
            Some((path_key(&entry.path), (entry.path.clone(), *size)))
        }
        _ => None,
    }
}

/// 从 WIM 启动时用的是哪一个映像
fn boot_image(wim: &str) -> Result<u32> {
    let library = Wimlib::new().map_err(|error| anyhow!(error))?;
    let opened = library.open_wim(wim).map_err(|error| anyhow!(error))?;
    let info = opened.get_info().context("read the image information")?;
    match (info.boot_index, info.image_count) {
        (0, 1) => Ok(1),
        (index, count) if index > 0 && index <= count => Ok(index),
        (index, count) => bail!("invalid boot index {index} for {count} images"),
    }
}

/// 原来的镜像留的备份：和镜像放在一起，扩展名不是 `.wim`，不会被当成可用的 PE
pub fn backup_path(image: &Path) -> PathBuf {
    let mut name = image.file_name().unwrap_or_default().to_owned();
    name.push(".bak");
    image.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_shown_as_the_running_pe_sees_them() {
        let image = KeepableImage {
            path: "bin/pe/LetRecovery_PE.wim".into(),
            image: 1,
            launch: Launch {
                kind: Kind::Pecmd,
                script: "Windows/System32/pecmd.ini".into(),
                program: "Program Files/LetRecoveryPE/LetRecoveryPE.exe".into(),
            },
        };
        assert_eq!(
            image.program(),
            r"X:\Program Files\LetRecoveryPE\LetRecoveryPE.exe"
        );
        assert!(image.startup().contains(r"X:\Windows\System32\pecmd.ini"));
    }

    #[test]
    fn the_backup_is_not_offered_as_an_image() {
        let backup = backup_path(Path::new("bin/pe/LetRecovery_PE.wim"));
        assert_eq!(backup, Path::new("bin/pe/LetRecovery_PE.wim.bak"));
        assert_ne!(backup.extension().unwrap(), "wim");
    }
}
