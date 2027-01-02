// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 运行 Ghost：把一个分区写成镜像，以及让它核对镜像。正常端和 PE 端共用。
//!
//! 和还原用的是同一个 ghost64.exe、同一套磁盘和分区编号，只是方向相反。Ghost 自己有进度窗口，但不向外报告
//! 进度，这里按已经写出多少估算。
use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{bail, Context, Result};

/// 快速压缩后大约是已用空间的几成，只用来估算进度
const EXPECTED_PERCENT: u64 = 60;
/// Ghost 出错时在工作目录里留下的说明。工作目录用临时文件夹：用镜像所在的文件夹会占着它，备份完删不掉
const ERROR_FILE: &str = "GHOSTERR.TXT";

/// 要备份的分区。磁盘从 1 数起，分区编号与 Windows 的相同（和还原时一样）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub ghost_disk: u32,
    pub partition: u32,
    /// 用掉的空间
    pub used_bytes: u64,
}

impl Source {
    /// 磁盘 `disk`（从 0 数起）上从 `offset` 开始的分区。`root` 是它的根目录，用来读用掉的空间
    #[cfg(windows)]
    pub fn locate(disk: u32, offset: u64, root: &Path) -> Result<Self> {
        let record = crate::windows_storage::partitions(disk)
            .context("read the partition table for Ghost")?
            .into_iter()
            .find(|record| record.offset_bytes == offset)
            .context("the partition to back up is not in the partition table")?;
        let used = used_bytes(root).context("read the used space of the partition")?;
        log::info!(
            "[GHOST] 磁盘 {disk} 分区 {}，共 {} 字节，已用 {used} 字节",
            record.partition_number,
            record.size_bytes
        );
        Ok(Self::new(disk, record.partition_number, used))
    }

    /// `disk` 是 Windows 的磁盘号，从 0 数起
    pub fn new(disk: u32, partition: u32, used_bytes: u64) -> Self {
        Self {
            ghost_disk: disk.saturating_add(1),
            partition,
            used_bytes,
        }
    }
}

#[cfg(windows)]
fn used_bytes(root: &Path) -> Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    let (mut total, mut free) = (0_u64, 0_u64);
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            None,
            Some(&mut total),
            Some(&mut free),
        )
    }?;
    Ok(total.saturating_sub(free))
}

/// 中途取消了
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the Ghost backup was cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// 把分区写成镜像的参数
pub fn dump_arguments(source: Source, image: &Path) -> Result<Vec<String>> {
    let image = readable(image)?;
    if source.ghost_disk == 0 || source.partition == 0 {
        bail!(
            "invalid Ghost source {}:{}",
            source.ghost_disk,
            source.partition
        );
    }
    Ok(vec![
        format!(
            "-clone,mode=pdump,src={}:{},dst={image}",
            source.ghost_disk, source.partition
        ),
        // 快速压缩；一个文件放不下时自己取分卷名，不停下来问；不用按键确认，做完就退出
        "-z1".into(),
        "-auto".into(),
        "-sure".into(),
        "-fx".into(),
        "-batch".into(),
    ])
}

/// Ghost 用逗号和空格分隔参数，路径里不能有
fn readable(image: &Path) -> Result<&str> {
    let text = image
        .to_str()
        .context("the Ghost image path is not valid Unicode")?;
    if text.contains([',', ' ', '"']) {
        bail!("the Ghost image path contains characters Ghost cannot read");
    }
    Ok(text)
}

/// 写镜像。`command` 指向 ghost64.exe；`progress` 收到 0–99
pub fn dump(
    mut command: Command,
    source: Source,
    image: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(u8),
) -> Result<()> {
    let arguments = dump_arguments(source, image)?;
    let folder = image.parent().context("the Ghost image has no folder")?;
    log::info!("[GHOST] 备份分区: {}", arguments.join(" "));
    let mut child = command
        .args(&arguments)
        .current_dir(fresh_working_folder())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("start Ghost")?;
    let expected = (source.used_bytes / 100 * EXPECTED_PERCENT).max(1);
    let mut last = u8::MAX;
    let status = loop {
        if cancel.load(Ordering::SeqCst) {
            log::info!("[GHOST] 收到取消请求，终止进程");
            let _ = child.kill();
            let _ = child.wait();
            return Err(Cancelled.into());
        }
        if let Some(status) = child.try_wait().context("wait for Ghost")? {
            break status;
        }
        let percent = (written(folder).saturating_mul(100) / expected).min(99) as u8;
        if percent != last {
            last = percent;
            progress(percent);
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    require_success("backup", status)
}

/// 让 Ghost 把整个镜像（连同分卷）读一遍，核对内容
pub fn check(mut command: Command, image: &Path) -> Result<()> {
    let status = command
        .args([
            format!("-chkimg,{}", readable(image)?).as_str(),
            "-batch",
            "-blind",
        ])
        .current_dir(fresh_working_folder())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("start the Ghost image check")?;
    require_success("image check", status)
}

/// 工作目录，先删掉上次留下的出错说明
fn fresh_working_folder() -> std::path::PathBuf {
    let folder = std::env::temp_dir();
    let _ = std::fs::remove_file(folder.join(ERROR_FILE));
    folder
}

fn require_success(what: &str, status: ExitStatus) -> Result<()> {
    log::info!("[GHOST] {what} 退出代码 {:?}", status.code());
    if status.success() {
        return Ok(());
    }
    if let Some(detail) = error_detail(&std::env::temp_dir()) {
        log::error!("[GHOST] {ERROR_FILE}: {detail}");
    }
    match status.code() {
        Some(code) => bail!("Ghost {what} failed with exit code {code}"),
        None => bail!("Ghost {what} was terminated"),
    }
}

/// 出错说明的开头，写进日志
fn error_detail(folder: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(folder.join(ERROR_FILE))
        .ok()?
        .take(4096)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = crate::encoding::decode_windows_console_output(&bytes);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    (!lines.is_empty()).then(|| lines.join(" | "))
}

fn written(folder: &Path) -> u64 {
    std::fs::read_dir(folder).map_or(0, |entries| {
        entries
            .flatten()
            .filter_map(|entry| entry.metadata().ok())
            .map(|data| data.len())
            .sum()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn source() -> Source {
        Source::new(0, 3, 1024 * 1024)
    }

    #[test]
    fn arguments_mirror_the_restore_command() {
        let image = Path::new("D:\\LR\\backup.gho");
        let arguments = dump_arguments(source(), image).unwrap();
        assert_eq!(
            arguments[0],
            "-clone,mode=pdump,src=1:3,dst=D:\\LR\\backup.gho"
        );
        for wanted in ["-sure", "-fx", "-batch"] {
            assert!(arguments.iter().any(|argument| argument == wanted));
        }
        assert!(dump_arguments(source(), Path::new("D:\\a b\\x.gho")).is_err());
        assert!(dump_arguments(source(), Path::new("D:\\a,b\\x.gho")).is_err());
        assert!(dump_arguments(Source::new(0, 0, 1), image).is_err());
    }

    /// 用一段批处理冒充 Ghost：检查工作目录、退出代码、出错说明和取消
    #[cfg(windows)]
    fn stand_in(name: &str, script: &str) -> (PathBuf, impl Fn() -> Command) {
        let folder = std::env::temp_dir().join(format!("lr-ghost-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("ghost.cmd");
        std::fs::write(&path, script.replace('\n', "\r\n")).unwrap();
        (folder, move || {
            let mut command = crate::command::new_command("cmd.exe");
            command.args(["/d", "/c"]).arg(&path);
            command
        })
    }

    #[cfg(windows)]
    #[test]
    fn the_image_is_written_next_to_the_working_folder_and_checked() {
        let (folder, command) = stand_in(
            "good",
            "@echo off\nif %1==-clone for /L %%i in (1,1,200) do echo 0123456789012345678901234567890123456789>>%7\nexit /b 0\n",
        );
        let image = folder.join("backup.gho");
        let cancel = AtomicBool::new(false);
        dump(command(), source(), &image, &cancel, &|percent| {
            assert!(percent <= 99);
        })
        .unwrap();
        assert!(std::fs::metadata(&image).unwrap().len() > 8000);
        check(command(), &image).unwrap();
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_failure_reports_the_exit_code_and_a_cancel_stops_it() {
        let (folder, command) = stand_in(
            "bad",
            "@echo off\necho Error Number: (11000)>GHOSTERR.TXT\nexit /b 7\n",
        );
        let image = folder.join("backup.gho");
        let cancel = AtomicBool::new(false);
        let error = dump(command(), source(), &image, &cancel, &|_| {}).unwrap_err();
        assert!(error.to_string().contains("exit code 7"), "{error}");
        assert_eq!(
            error_detail(&std::env::temp_dir()).as_deref(),
            Some("Error Number: (11000)")
        );
        let _ = std::fs::remove_file(std::env::temp_dir().join(ERROR_FILE));
        std::fs::remove_dir_all(folder).unwrap();

        let (folder, command) = stand_in("endless", "@echo off\n:again\ngoto again\n");
        let image = folder.join("backup.gho");
        let started = std::time::Instant::now();
        let error = std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(700));
                cancel.store(true, Ordering::SeqCst);
            });
            dump(command(), source(), &image, &cancel, &|_| {}).unwrap_err()
        });
        assert!(error.is::<Cancelled>(), "{error:#}");
        assert!(started.elapsed() < Duration::from_secs(20));
        let _ = std::fs::remove_dir_all(folder);
    }
}
