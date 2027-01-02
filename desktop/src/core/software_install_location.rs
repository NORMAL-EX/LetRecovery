// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在线软件的安装位置（issue #29）。
//!
//! 目录里的静默安装命令只有 `{installer}` 一个占位符，没有安装位置。各家安装程序指定目录的写法不同，所以
//! 下载完成后先认出是哪一种安装程序，再加上它自己的参数：
//! - Inno Setup：`/DIR="目录"`；
//! - NSIS：`/D=目录`，必须是最后一个参数，并且不能加引号（路径里有空格也一样）；
//! - 其他安装程序（包括 MSI，各包的属性名不统一）：不改命令，仍装到它自己的默认位置。
use std::path::{Path, PathBuf};

use lr_core::software_install::{parse_silent_install_template, SilentInstallerProgram};

use super::app_config::AppConfig;

/// 只在安装程序开头这么多字节里找特征：NSIS、Inno Setup 的标识都在可执行文件自己的资源里
const PROBE_BYTES: u64 = 16 * 1024 * 1024;
/// 安装后占用的空间没法预先知道，至少留出安装包大小的三倍，再加 200 MB
const MIN_FREE_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallerKind {
    Nsis,
    Inno,
    Other,
}

impl InstallerKind {
    pub fn supports_directory(self) -> bool {
        self != InstallerKind::Other
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// 按文件内容认出安装程序的种类
pub fn installer_kind_from_bytes(bytes: &[u8]) -> InstallerKind {
    if !bytes.starts_with(b"MZ") {
        return InstallerKind::Other;
    }
    if contains(bytes, b"JR.Inno.Setup") || contains(bytes, &utf16le("Inno Setup")) {
        InstallerKind::Inno
    } else if contains(bytes, b"NullsoftInst") || contains(bytes, b"Nullsoft.NSIS") {
        InstallerKind::Nsis
    } else {
        InstallerKind::Other
    }
}

pub fn installer_kind(path: &Path) -> InstallerKind {
    use std::io::Read;
    let mut bytes = Vec::new();
    let read =
        std::fs::File::open(path).and_then(|file| file.take(PROBE_BYTES).read_to_end(&mut bytes));
    match read {
        Ok(_) => installer_kind_from_bytes(&bytes),
        Err(error) => {
            log::warn!("[SOFTWARE] 无法识别安装程序 {}: {error}", path.display());
            InstallerKind::Other
        }
    }
}

/// 要执行的安装命令
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallCommand {
    pub program: PathBuf,
    pub arguments: Vec<String>,
    /// 原样接在命令行最后的一段（NSIS 的 `/D=` 不能加引号）
    pub raw_tail: Option<String>,
}

/// 由目录里的命令模板生成安装命令。返回 (命令, 是否带上了安装位置)
pub fn install_command(
    installer: &Path,
    template: &str,
    kind: InstallerKind,
    directory: Option<&Path>,
) -> Result<(InstallCommand, bool), String> {
    let parsed =
        parse_silent_install_template(template, installer).map_err(|error| error.to_string())?;
    let mut command = InstallCommand {
        program: match parsed.program {
            SilentInstallerProgram::DownloadedInstaller(path) => path,
            SilentInstallerProgram::WindowsInstaller => PathBuf::from("msiexec.exe"),
        },
        arguments: parsed.arguments,
        raw_tail: None,
    };
    let already_set = command.arguments.iter().any(|argument| {
        let upper = argument.to_ascii_uppercase();
        upper.starts_with("/DIR=") || upper.starts_with("/D=")
    });
    let Some(directory) = directory.filter(|_| !already_set) else {
        return Ok((command, false));
    };
    let directory = directory.display().to_string();
    let applied = match kind {
        InstallerKind::Inno => {
            command.arguments.push(format!("/DIR={directory}"));
            true
        }
        InstallerKind::Nsis => {
            command.raw_tail = Some(format!("/D={directory}"));
            true
        }
        InstallerKind::Other => false,
    };
    Ok((command, applied))
}

/// 软件名用作文件夹名：去掉 Windows 不允许的字符
pub fn folder_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = cleaned.trim_matches(['.', ' ']);
    if cleaned.is_empty() {
        "Software".to_owned()
    } else {
        cleaned.to_owned()
    }
}

/// 这个软件会装到哪里：单独指定过的最优先，其次是已经装过的原位置，再次是默认位置下的同名文件夹。
/// 用户没有指定默认位置时用自动选的 `automatic`；它也是 None 时返回 None（用安装程序自己的默认位置）
pub fn chosen_directory(
    config: &AppConfig,
    id: &str,
    name: &str,
    installed: Option<PathBuf>,
    automatic: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(directory) = config.software_install_dirs.get(id) {
        return Some(PathBuf::from(directory));
    }
    if installed.is_some() {
        return installed;
    }
    config
        .software_install_root
        .as_deref()
        .map(Path::new)
        .or(automatic)
        .map(|root| root.join(folder_name(name)))
}

/// 选择安装位置时的检查，返回可以直接显示的说明
pub fn check_path(directory: &Path) -> Result<(), String> {
    let text = directory
        .to_str()
        .ok_or_else(|| crate::tr!("安装位置包含无法识别的字符。"))?;
    let bytes = text.as_bytes();
    let has_root = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    if !has_root {
        return Err(crate::tr!("请选择本机磁盘上的文件夹，例如 D:\\软件。"));
    }
    if text[3..]
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
    {
        return Err(crate::tr!("安装位置包含无法识别的字符。"));
    }
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let lower = text.replace('/', "\\").to_ascii_lowercase();
    let windows = windows.trim_end_matches('\\').to_ascii_lowercase();
    if lower == windows || lower.starts_with(&format!("{windows}\\")) {
        return Err(crate::tr!("无法安装到 Windows 文件夹中。"));
    }
    if !Path::new(&text[..3]).is_dir() {
        return Err(crate::tr!("磁盘 {} 不存在或未就绪。", &text[..2]));
    }
    Ok(())
}

/// 安装前的检查：路径、剩余空间、能不能写。文件夹不存在时会建好
pub fn prepare_directory(directory: &Path, installer_bytes: u64) -> Result<(), String> {
    check_path(directory)?;
    let existed = directory.is_dir();
    std::fs::create_dir_all(directory).map_err(|error| {
        log::warn!(
            "[SOFTWARE] 无法建立安装目录 {}: {error}",
            directory.display()
        );
        crate::tr!(
            "无法在 {} 中创建文件夹，请选择其他位置。",
            directory.display()
        )
    })?;
    let undo = || {
        if !existed {
            let _ = std::fs::remove_dir(directory);
        }
    };
    let probe = directory.join(format!(".letrecovery-write-{}", std::process::id()));
    if let Err(error) = std::fs::write(&probe, b"") {
        log::warn!(
            "[SOFTWARE] 安装目录不能写入 {}: {error}",
            directory.display()
        );
        undo();
        return Err(crate::tr!(
            "{} 无法写入，请选择其他位置。",
            directory.display()
        ));
    }
    let _ = std::fs::remove_file(&probe);
    let needed = installer_bytes
        .saturating_mul(3)
        .saturating_add(MIN_FREE_BYTES);
    match super::disk::DiskManager::current_directory_free_bytes(directory) {
        Ok(free) if free < needed => {
            undo();
            Err(crate::tr!(
                "{} 的剩余空间不足，至少需要 {} MB。",
                directory.display(),
                needed / 1024 / 1024
            ))
        }
        // 读不到剩余空间时不拦，安装程序自己也会检查
        _ => Ok(()),
    }
}

/// 安装程序的退出代码
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    /// 装好了，重启后才完全生效（3010 / 1641）
    RestartNeeded,
    Failed(Option<i32>),
}

pub fn outcome_of(code: Option<i32>) -> InstallOutcome {
    match code {
        Some(0) => InstallOutcome::Installed,
        Some(3010 | 1641) => InstallOutcome::RestartNeeded,
        other => InstallOutcome::Failed(other),
    }
}

/// 运行安装程序并等它结束
pub fn run(command: &InstallCommand) -> Result<InstallOutcome, String> {
    let mut process = lr_core::command::new_command(&command.program);
    process.args(&command.arguments);
    if let Some(tail) = &command.raw_tail {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            process.raw_arg(tail);
        }
        #[cfg(not(windows))]
        process.arg(tail);
    }
    let status = process.status().map_err(|error| {
        log::warn!(
            "[SOFTWARE] 无法启动安装程序 {}: {error}",
            command.program.display()
        );
        crate::tr!("无法启动安装程序，可能被安全软件拦截。")
    })?;
    Ok(outcome_of(status.code()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_installers_by_their_own_markers() {
        assert_eq!(
            installer_kind_from_bytes(b"MZ....name=\"JR.Inno.Setup\"...."),
            InstallerKind::Inno
        );
        let mut comments = b"MZ....".to_vec();
        comments.extend(utf16le("This installation was built with Inno Setup."));
        assert_eq!(installer_kind_from_bytes(&comments), InstallerKind::Inno);
        assert_eq!(
            installer_kind_from_bytes(b"MZ....\xEF\xBE\xAD\xDENullsoftInst...."),
            InstallerKind::Nsis
        );
        assert_eq!(
            installer_kind_from_bytes(b"MZ........"),
            InstallerKind::Other
        );
        // MSI 是复合文档，不是可执行文件
        assert_eq!(
            installer_kind_from_bytes(b"\xD0\xCF\x11\xE0NullsoftInst"),
            InstallerKind::Other
        );
    }

    #[test]
    fn each_installer_gets_its_own_directory_argument() {
        let installer = Path::new(r"D:\downloads\app.exe");
        let target = Path::new(r"D:\My Soft\App");
        let (inno, applied) = install_command(
            installer,
            "\"{installer}\" /VERYSILENT /NORESTART",
            InstallerKind::Inno,
            Some(target),
        )
        .unwrap();
        assert!(applied);
        assert_eq!(inno.arguments.last().unwrap(), r"/DIR=D:\My Soft\App");
        assert!(inno.raw_tail.is_none());

        // NSIS：最后一段原样传入，不加引号
        let (nsis, applied) = install_command(
            installer,
            "\"{installer}\" /S",
            InstallerKind::Nsis,
            Some(target),
        )
        .unwrap();
        assert!(applied);
        assert_eq!(nsis.arguments, ["/S"]);
        assert_eq!(nsis.raw_tail.as_deref(), Some(r"/D=D:\My Soft\App"));
    }

    #[test]
    fn unsupported_installers_keep_the_catalogue_command() {
        let installer = Path::new(r"D:\downloads\app.msi");
        let (command, applied) = install_command(
            installer,
            "msiexec.exe /i \"{installer}\" /qn",
            InstallerKind::Other,
            Some(Path::new(r"D:\Soft")),
        )
        .unwrap();
        assert!(!applied);
        assert_eq!(command.program, PathBuf::from("msiexec.exe"));
        assert_eq!(command.arguments.len(), 3);
        // 目录里已经写了安装位置的命令不再追加
        let (command, applied) = install_command(
            Path::new(r"D:\downloads\app.exe"),
            "\"{installer}\" /S /D=C:\\Tools",
            InstallerKind::Nsis,
            Some(Path::new(r"D:\Soft")),
        )
        .unwrap();
        assert!(!applied);
        assert!(command.raw_tail.is_none());
    }

    #[test]
    fn location_priority_is_override_then_installed_then_root() {
        let mut config = AppConfig::default();
        assert_eq!(chosen_directory(&config, "a", "App", None, None), None);
        // 没有指定时用自动选的位置
        let automatic = Path::new(r"D:\Program Files");
        assert_eq!(
            chosen_directory(&config, "a", "App", None, Some(automatic)),
            Some(automatic.join("App"))
        );
        config.software_install_root = Some(r"D:\Soft".into());
        assert_eq!(
            chosen_directory(&config, "a", "App: Pro", None, Some(automatic)),
            Some(Path::new(r"D:\Soft").join("App Pro"))
        );
        let old = PathBuf::from(r"E:\Old\App");
        assert_eq!(
            chosen_directory(&config, "a", "App", Some(old.clone()), Some(automatic)),
            Some(old)
        );
        config
            .software_install_dirs
            .insert("a".into(), r"F:\Only\This".into());
        assert_eq!(
            chosen_directory(
                &config,
                "a",
                "App",
                Some(PathBuf::from(r"E:\Old\App")),
                Some(automatic)
            ),
            Some(PathBuf::from(r"F:\Only\This"))
        );
    }

    #[test]
    fn folder_names_are_valid_on_windows() {
        assert_eq!(folder_name("A/B: C?"), "A B C");
        assert_eq!(folder_name(" .. "), "Software");
    }

    #[test]
    fn restart_codes_count_as_installed() {
        assert_eq!(outcome_of(Some(0)), InstallOutcome::Installed);
        assert_eq!(outcome_of(Some(3010)), InstallOutcome::RestartNeeded);
        assert_eq!(outcome_of(Some(2)), InstallOutcome::Failed(Some(2)));
        assert_eq!(outcome_of(None), InstallOutcome::Failed(None));
    }
}
