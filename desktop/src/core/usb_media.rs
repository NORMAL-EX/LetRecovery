// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 制作启动 U 盘：电脑进不了系统时，用它进入 LetRecovery 的 PE 环境。
//!
//! U 盘会被清空：一个 FAT32 分区（MBR，活动），这样 BIOS 和 UEFI 都能启动。里面是 PE 镜像、Windows 自带的启动文件
//! 和 LetRecovery 程序。只接受 USB 接口、不含当前系统的磁盘，写之前会再核对一次。
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use lr_core::windows_storage as storage;

use super::quick_partition::{self, PresentPhysicalDisk};

const BUS_TYPE_USB: u32 = 7;
/// FAT32 用 Windows 自带的格式化最大只能到 32 GB；更大的 U 盘只用前面一部分
const MAX_PARTITION: u64 = 32_000 << 20;
/// 至少要这么大：PE 镜像、程序和启动文件，再留一点余量
const MARGIN: u64 = 300 << 20;
/// FAT32 单个文件的上限
const MAX_FILE: u64 = u32::MAX as u64;
const LABEL: &str = "LETRECOVERY";
/// 启动项的编号：固定的，不用从 bcdedit 的输出里找
const LOADER: &str = "{7619dcc9-fafe-11d9-b411-000476eba25f}";

#[derive(Clone, Debug, PartialEq)]
pub struct UsbDisk {
    pub number: u32,
    pub model: String,
    pub size: u64,
    /// 上面现有的盘符，用来让用户认出是哪一个
    pub letters: Vec<char>,
}

fn accept(disk: &PresentPhysicalDisk, system: char) -> Option<UsbDisk> {
    let letters: Vec<char> = disk
        .disk
        .partitions
        .iter()
        .filter_map(|partition| partition.drive_letter)
        .collect();
    let usable = disk.bus_type == BUS_TYPE_USB
        && disk.disk.size_bytes > 0
        && !letters
            .iter()
            .any(|letter| letter.eq_ignore_ascii_case(&system));
    usable.then(|| UsbDisk {
        number: disk.disk.disk_number,
        model: disk.disk.model.trim().to_owned(),
        size: disk.disk.size_bytes,
        letters,
    })
}

/// 可以用来制作的 USB 磁盘
pub fn list() -> Result<Vec<UsbDisk>> {
    let system = storage::current_windows_drive_letter().map_err(anyhow::Error::from)?;
    let mut disks: Vec<UsbDisk> = quick_partition::get_present_physical_disk_inventory()?
        .iter()
        .filter_map(|disk| accept(disk, system))
        .collect();
    disks.sort_by_key(|disk| disk.number);
    Ok(disks)
}

/// 现在做到哪里：(说明, 百分比)
pub type OnProgress<'a> = &'a mut dyn FnMut(Step, u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Preparing,
    CopyingImage,
    CopyingProgram,
    WritingBoot,
}

fn windows_directory() -> Result<PathBuf> {
    lr_core::windows_compat::system_directory()?
        .parent()
        .map(Path::to_path_buf)
        .context("System32 has no parent")
}

/// 从正在运行的 Windows 里取的启动文件：(来源, U 盘上的位置, 是不是必需)
fn boot_files(windows: &Path) -> Vec<(PathBuf, &'static str, bool)> {
    let sdi = [r"Boot\DVD\PCAT\boot.sdi", r"Boot\DVD\EFI\boot.sdi"]
        .into_iter()
        .map(|path| windows.join(path))
        .find(|path| path.is_file())
        .unwrap_or_else(|| windows.join(r"Boot\DVD\PCAT\boot.sdi"));
    vec![
        (sdi, r"Boot\boot.sdi", true),
        (windows.join(r"Boot\PCAT\bootmgr"), "bootmgr", true),
        (
            windows.join(r"Boot\EFI\bootmgfw.efi"),
            r"EFI\Boot\bootx64.efi",
            true,
        ),
        (
            windows.join(r"Boot\Fonts\wgl4_boot.ttf"),
            r"Boot\Fonts\wgl4_boot.ttf",
            false,
        ),
        (
            windows.join(r"Boot\Fonts\wgl4_boot.ttf"),
            r"EFI\Microsoft\Boot\Fonts\wgl4_boot.ttf",
            false,
        ),
    ]
}

/// 建立一份启动配置要运行的 bcdedit 参数。`efi`：UEFI 用的一份
fn boot_store_commands(store: &str, efi: bool) -> Vec<Vec<String>> {
    let loader = if efi {
        r"\windows\system32\boot\winload.efi"
    } else {
        r"\windows\system32\boot\winload.exe"
    };
    let image = r"ramdisk=[boot]\sources\boot.wim,{ramdiskoptions}";
    let mut commands: Vec<Vec<String>> = vec![vec!["/createstore".into(), store.into()]];
    let mut add = |arguments: &[&str]| {
        let mut command = vec!["/store".to_owned(), store.to_owned()];
        command.extend(arguments.iter().map(|argument| (*argument).to_owned()));
        commands.push(command);
    };
    add(&["/create", "{ramdiskoptions}", "/d", "LetRecovery"]);
    add(&["/set", "{ramdiskoptions}", "ramdisksdidevice", "boot"]);
    add(&[
        "/set",
        "{ramdiskoptions}",
        "ramdisksdipath",
        r"\Boot\boot.sdi",
    ]);
    add(&["/create", "{bootmgr}", "/d", "Windows Boot Manager"]);
    add(&["/set", "{bootmgr}", "timeout", "3"]);
    add(&[
        "/create",
        LOADER,
        "/d",
        "LetRecovery",
        "/application",
        "osloader",
    ]);
    for (name, value) in [
        ("device", image),
        ("osdevice", image),
        ("path", loader),
        ("systemroot", r"\windows"),
        ("detecthal", "yes"),
        ("winpe", "yes"),
    ] {
        add(&["/set", LOADER, name, value]);
    }
    add(&["/set", "{bootmgr}", "default", LOADER]);
    add(&["/set", "{bootmgr}", "displayorder", LOADER]);
    commands
}

fn run(program: &Path, arguments: &[String]) -> Result<()> {
    let mut command: Command = lr_core::command::new_command(program);
    let output = command
        .args(arguments)
        .output()
        .with_context(|| format!("start {}", program.display()))?;
    if !output.status.success() {
        bail!(
            "{} {} failed: {}",
            program.display(),
            arguments.join(" "),
            lr_core::encoding::gbk_to_utf8(&output.stdout).trim()
        );
    }
    Ok(())
}

/// 分块复制，回调已复制的字节；取消时返回错误
fn copy(source: &Path, target: &Path, on_copied: &mut dyn FnMut(u64) -> bool) -> Result<u64> {
    use std::io::{Read, Write};
    if let Some(folder) = target.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut input =
        std::fs::File::open(source).with_context(|| format!("open {}", source.display()))?;
    let mut output =
        std::fs::File::create(target).with_context(|| format!("create {}", target.display()))?;
    let mut buffer = vec![0; 1 << 20];
    let mut total = 0;
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        output.write_all(&buffer[..count])?;
        total += count as u64;
        if !on_copied(count as u64) {
            bail!("cancelled");
        }
    }
    output.sync_all()?;
    Ok(total)
}

/// 要带到 U 盘上的程序文件：不含下载的文件、日志和 PE 镜像（镜像已经在 `sources` 里）
fn program_files(root: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)?.flatten() {
            let (name, path) = (
                entry.file_name().to_string_lossy().to_lowercase(),
                entry.path(),
            );
            let kind = entry.file_type()?;
            if kind.is_dir() {
                let skipped = folder == *root
                    && ["downloads", "log", "logs", "update"].contains(&name.as_str());
                if !skipped {
                    folders.push(path);
                }
            } else if kind.is_file() && !name.ends_with(".wim") && name != "uninstall.exe" {
                files.push((path, entry.metadata()?.len()));
            }
        }
    }
    Ok(files)
}

/// 清空 `expected` 这块 U 盘并做成启动盘；`cancelled` 返回 true 时在复制的间隙停下
pub fn create(
    expected: &UsbDisk,
    image: &Path,
    program: &Path,
    on_progress: OnProgress,
    cancelled: &dyn Fn() -> bool,
) -> Result<char> {
    on_progress(Step::Preparing, 0);
    let windows = windows_directory()?;
    let files = boot_files(&windows);
    for (source, _, required) in &files {
        if *required && !source.is_file() {
            bail!("missing boot file {}", source.display());
        }
    }
    let bcdedit = windows.join(r"System32\bcdedit.exe");
    let image_size = std::fs::metadata(image)
        .with_context(|| format!("inspect {}", image.display()))?
        .len();
    if image_size > MAX_FILE {
        bail!("the PE image is larger than 4 GB");
    }
    let programs = program_files(program)?;
    let program_size: u64 = programs.iter().map(|(_, size)| size).sum();
    if expected.size < image_size + program_size + MARGIN {
        bail!("the USB drive is too small");
    }
    // 清空之前再看一次：还是同一块 USB 磁盘
    let current = list()?
        .into_iter()
        .find(|disk| disk.number == expected.number)
        .context("the USB drive is gone")?;
    if (&current.model, current.size) != (&expected.model, expected.size) {
        bail!("a different drive is connected now");
    }

    storage::clean_and_initialize(expected.number, storage::DiskStyle::Mbr)
        .context("clean the USB drive")?;
    let used = storage::assigned_drive_letter_mask().map_err(anyhow::Error::from)?;
    let letter = (b'D'..=b'Z')
        .rev()
        .map(char::from)
        .find(|letter| used & (1 << (*letter as u32 - 'A' as u32)) == 0)
        .context("no free drive letter")?;
    const ALIGNMENT: u64 = 1 << 20;
    storage::create_partition(&storage::CreatePartitionRequest {
        disk_number: expected.number,
        offset_bytes: ALIGNMENT,
        size_bytes: (expected.size - 2 * ALIGNMENT).min(MAX_PARTITION) / ALIGNMENT * ALIGNMENT,
        kind: storage::PartitionKind::BasicData,
        file_system: Some(storage::FileSystem::Fat32),
        label: LABEL.to_owned(),
        drive_letter: Some(letter),
        active: true,
        preserve_gpt_metadata: None,
    })
    .context("create the USB partition")?;
    let root = PathBuf::from(format!("{letter}:\\"));

    // 复制：镜像和程序按总字节数算进度，占 5%–95%
    let total = (image_size + program_size).max(1);
    let mut done = 0_u64;
    let mut step = Step::CopyingImage;
    let mut report = |step: Step, count: u64| {
        done += count;
        on_progress(step, 5 + (done * 90 / total) as u8);
        !cancelled()
    };
    let copied = copy(image, &root.join(r"sources\boot.wim"), &mut |count| {
        report(step, count)
    })?;
    if copied != image_size {
        bail!("the PE image changed while it was being copied");
    }
    step = Step::CopyingProgram;
    let folder = root.join(lr_core::usb_media::PROGRAM_FOLDER);
    for (source, _) in &programs {
        let relative = source.strip_prefix(program)?;
        copy(source, &folder.join(relative), &mut |count| {
            report(step, count)
        })?;
    }
    // PE 端靠它认出这是启动 U 盘，启动后直接打开上面的程序
    std::fs::write(
        folder.join(lr_core::usb_media::MARKER),
        env!("BUILD_VERSION"),
    )?;

    on_progress(Step::WritingBoot, 96);
    for (source, target, required) in &files {
        if *required || source.is_file() {
            copy(source, &root.join(target), &mut |_| true)?;
        }
    }
    std::fs::create_dir_all(root.join(r"EFI\Microsoft\Boot"))?;
    for (store, efi) in [(r"Boot\BCD", false), (r"EFI\Microsoft\Boot\BCD", true)] {
        for arguments in boot_store_commands(&root.join(store).to_string_lossy(), efi) {
            run(&bcdedit, &arguments)?;
        }
    }
    // BIOS 启动要用的引导代码；失败时 UEFI 仍然能启动
    let bootsect = crate::utils::path::get_bin_dir().join("bootsect.exe");
    if bootsect.is_file() {
        let arguments = ["/nt60", &format!("{letter}:"), "/mbr", "/force"].map(str::to_owned);
        if let Err(error) = run(&bootsect, &arguments) {
            log::warn!("[USB] 写入 BIOS 引导代码失败，U 盘只能用 UEFI 方式启动: {error:#}");
        }
    }
    on_progress(Step::WritingBoot, 100);
    Ok(letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_boot_stores_point_at_the_same_image() {
        for efi in [false, true] {
            let commands = boot_store_commands(r"U:\Boot\BCD", efi);
            assert_eq!(commands[0], ["/createstore", r"U:\Boot\BCD"]);
            assert!(commands[1..]
                .iter()
                .all(|command| command[0] == "/store" && command[1] == r"U:\Boot\BCD"));
            let text = commands
                .iter()
                .map(|c| c.join(" "))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(text.matches(r"[boot]\sources\boot.wim").count(), 2);
            assert_eq!(text.contains("winload.efi"), efi);
            assert!(text.contains("default {7619dcc9") && text.contains("winpe yes"));
        }
    }

    #[test]
    fn program_files_leave_out_downloads_and_images() {
        let root = std::env::temp_dir().join(format!("lr-usb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["bin/pe", "downloads", "bin/downloads"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        for file in [
            "LetRecovery.exe",
            "bin/pe/a.WIM",
            "downloads/x.iso",
            "bin/downloads/keep",
        ] {
            std::fs::write(root.join(file), b"12345").unwrap();
        }
        let mut names: Vec<String> = program_files(&root)
            .unwrap()
            .iter()
            .map(|(path, size)| {
                assert_eq!(*size, 5);
                path.file_name().unwrap().to_string_lossy().into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["LetRecovery.exe", "keep"]);
        std::fs::remove_dir_all(root).unwrap();
    }
}
