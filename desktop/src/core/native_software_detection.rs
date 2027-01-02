// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! Read-only installed-software detection for the system-install application picker.
//!
//! The live system is queried through HKLM. An offline target is inspected by temporarily loading
//! only its SOFTWARE hive through the shared Win32 registry boundary. Detection is advisory: the
//! caller may use the result for defaults, but a missing/corrupt hive must never block Windows
//! installation.

use anyhow::{Context, Result};
use lr_core::registry::OfflineRegistry;
use lr_core::software_install::{validate_selected_packages, SelectedSoftwarePackage};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::download::config::{OnlineSoftware, SoftwareCategory};

static OFFLINE_HIVE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

struct LoadedSoftwareHive {
    alias: String,
}

impl LoadedSoftwareHive {
    fn load(path: &std::path::Path) -> Result<Self> {
        let alias = format!(
            "lr-software-{}-{}",
            std::process::id(),
            OFFLINE_HIVE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        );
        OfflineRegistry::load_hive(
            &alias,
            path.to_str()
                .ok_or_else(|| anyhow::anyhow!("offline SOFTWARE hive path is not Unicode"))?,
        )
        .with_context(|| format!("load offline SOFTWARE hive {}", path.display()))?;
        Ok(Self { alias })
    }

    fn root(&self) -> String {
        format!("HKLM\\{}", self.alias)
    }

    fn unload(mut self) -> Result<()> {
        let alias = std::mem::take(&mut self.alias);
        OfflineRegistry::unload_hive(&alias)
            .with_context(|| format!("unload offline SOFTWARE hive {alias}"))
    }
}

impl Drop for LoadedSoftwareHive {
    fn drop(&mut self) {
        if !self.alias.is_empty() {
            if let Err(error) = OfflineRegistry::unload_hive(&self.alias) {
                log::error!(
                    "[SOFTWARE DETECTION] emergency unload of {} failed: {error:#}",
                    self.alias
                );
            }
        }
    }
}

/// Return machine-wide uninstall display names from the Windows installation on `target`.
pub fn detect_installed_display_names(target: &str) -> Result<Vec<String>> {
    let letter = normalized_drive_letter(target)?;
    let current = lr_core::windows_storage::current_windows_drive_letter()
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    if letter == current {
        return collect_uninstall_names("HKLM");
    }

    let hive_path =
        std::path::PathBuf::from(format!("{letter}:\\Windows\\System32\\config\\SOFTWARE"));
    if !hive_path.exists() {
        return Ok(Vec::new());
    }
    let hive = LoadedSoftwareHive::load(&hive_path)?;
    let result = collect_uninstall_names(&hive.root());
    let unload = hive.unload();
    match (result, unload) {
        (Ok(names), Ok(())) => Ok(names),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Err(read_error), Err(unload_error)) => Err(anyhow::anyhow!(
            "read offline uninstall inventory failed: {read_error:#}; additionally {unload_error:#}"
        )),
    }
}

/// Intersect a server-authorized catalogue with detected uninstall names.
pub fn default_packages_for_installed_names(
    categories: &[SoftwareCategory],
    installed_names: &[String],
) -> Result<Vec<SelectedSoftwarePackage>> {
    let mut selected = Vec::new();
    let mut ids = BTreeSet::new();
    for software in categories
        .iter()
        .flat_map(|category| category.items.iter())
        .filter(|software| !software.vm_tools)
    {
        let aliases = Aliases::of(software);
        if !installed_names.iter().any(|name| aliases.fit(name, "")) {
            continue;
        }
        let id = software.id.trim().to_ascii_lowercase();
        if !ids.insert(id) {
            continue;
        }
        if let Some(package) =
            super::native_download_controller::NativeDownloadController::selected_package(software)
        {
            selected.push(package);
        }
    }
    validate_selected_packages(&selected)
        .context("detected software defaults failed catalogue validation")?;
    Ok(selected)
}

fn collect_uninstall_names(root: &str) -> Result<Vec<String>> {
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    // Microsoft documents DisplayName under the machine-wide Uninstall key as the installed
    // product name. A 64-bit Windows installation has separate 64-bit and redirected 32-bit
    // registry views; an offline SOFTWARE hive mounted under a private alias cannot be opened via
    // KEY_WOW64_* as the normal HKLM\SOFTWARE root, so enumerate its on-disk WOW6432Node peer too.
    // RegLoadKey returns a Win32 status and the hive must be unloaded; LoadedSoftwareHive provides
    // that symmetric lifetime even when enumeration returns early.
    for suffix in [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ] {
        let path = format!("{root}\\{suffix}");
        if !OfflineRegistry::key_exists(&path)? {
            continue;
        }
        for child in OfflineRegistry::subkey_names(&path)? {
            let key = format!("{path}\\{child}");
            let Some(name) = OfflineRegistry::query_string_optional(&key, "DisplayName")? else {
                continue;
            };
            let name = name.trim();
            if name.is_empty() || name.starts_with("KB") {
                continue;
            }
            let folded = name.to_lowercase();
            if seen.insert(folded) {
                names.push(name.to_owned());
            }
        }
    }
    names.sort_by_key(|name| name.to_lowercase());
    Ok(names)
}

fn normalized_drive_letter(value: &str) -> Result<char> {
    let value = value.trim();
    let bytes = value.as_bytes();
    if bytes.len() != 2 || bytes[1] != b':' || !bytes[0].is_ascii_alphabetic() {
        anyhow::bail!("target partition must be a drive letter, got {value:?}");
    }
    let letter = (bytes[0] as char).to_ascii_uppercase();
    if !('C'..='Z').contains(&letter) {
        anyhow::bail!("target partition is outside the supported C:-Z: range");
    }
    Ok(letter)
}

/// 名称里的一个词，小写。中文和英文数字挨在一起也算两个词（“360安全卫士”和“360 安全卫士”一样）
#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    text: String,
    /// 写在括号里：位数、语言、“当前用户”一类的说明
    aside: bool,
}

fn words(name: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut depth = 0_usize;
    // 上一个字符是不是英文数字；None = 从下一个字符起是新的词
    let mut last = None;
    for c in name.chars().flat_map(char::to_lowercase) {
        if !c.is_alphanumeric() {
            match c {
                '(' | '（' | '[' => depth += 1,
                ')' | '）' | ']' => depth = depth.saturating_sub(1),
                _ => {}
            }
            last = None;
            continue;
        }
        let kind = Some(c.is_ascii());
        match words.last_mut().filter(|_| last == kind) {
            Some(word) => word.text.push(c),
            None => words.push(Word {
                text: c.to_string(),
                aside: depth > 0,
            }),
        }
        last = kind;
    }
    // 有的写“Microsoft Visual Studio Code”，有的不写公司名
    if words.len() > 1 && words[0].text == "microsoft" {
        words.remove(0);
    }
    words
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// 第 `at` 个词说的是多少位的程序
fn bits(words: &[Word], at: usize) -> Option<&'static str> {
    let next = words.get(at + 1).map(|word| word.text.as_str());
    match (words.get(at)?.text.as_str(), next) {
        ("64", Some("bit" | "位")) | ("x86", Some("64")) => Some("x64"),
        ("32", Some("bit" | "位")) => Some("x86"),
        ("x64" | "amd64" | "win64" | "64bit", _) => Some("x64"),
        ("x86" | "win32" | "i386" | "32bit", _) => Some("x86"),
        ("arm64" | "aarch64", _) => Some("arm64"),
        _ => None,
    }
}

/// 第 `at` 个词只是版本、位数一类的补充，不是另一个软件的名字
fn is_extra(words: &[Word], at: usize) -> bool {
    let text = words[at].text.as_str();
    // 版本号的最后一段可以带字母：1.5.0.1383a、2.0.0rc1。前面不是数字的不算（Paint 3D）
    let tail = || {
        at > 0
            && is_number(&words[at - 1].text)
            && text.len() <= 8
            && text.starts_with(|c: char| c.is_ascii_digit())
    };
    words[at].aside
        || is_number(text)
        || text.strip_prefix('v').is_some_and(is_number)
        || bits(words, at).is_some()
        || matches!(
            text,
            "bit" | "位" | "version" | "build" | "release" | "edition" | "ce" | "版本"
        )
        || tail()
}

/// 目录里的一个软件在 Windows 里会登记成的名称；拆好了，可以和很多个比
pub(crate) struct Aliases {
    /// 名称，和它要求的位数
    names: Vec<(Vec<Word>, Option<&'static str>)>,
    /// 名称最后写着的主版本号（“PowerShell 7”“AutoHotkey v2”）：别的主版本是另一个软件，可以并存
    series: Option<u64>,
}

impl Aliases {
    pub(crate) fn of(software: &OnlineSoftware) -> Aliases {
        let names = software.installed_names.iter().chain([&software.name]);
        Aliases {
            series: series(&without_bits(&software.name).0),
            names: names.map(|name| without_bits(name)).collect(),
        }
    }

    /// 是不是登记成了 `name`、版本 `version`（不知道时为空）
    pub(crate) fn fit(&self, name: &str, version: &str) -> bool {
        let found = words(name);
        let other_series = || {
            let installed = super::software_presence::installed_version(name, version);
            self.series
                .zip(installed.first().copied())
                .is_some_and(|(wanted, found)| wanted != found)
        };
        let named = |(wanted, bits): &(Vec<Word>, Option<&str>)| names_fit(wanted, *bits, &found);
        self.names.iter().any(named) && !other_series()
    }
}

/// 名称拆成的词，结尾要求的位数单独拿出来（“…Redistributable x64”）
fn without_bits(name: &str) -> (Vec<Word>, Option<&'static str>) {
    let mut words = words(name);
    let last = words.len().wrapping_sub(1);
    let wanted = bits(&words, last).filter(|_| words.len() > 1);
    if wanted.is_some() {
        words.pop();
    }
    (words, wanted)
}

fn series(words: &[Word]) -> Option<u64> {
    let last = words.get(1..)?.last()?.text.as_str();
    let number = last.strip_prefix('v').unwrap_or(last);
    // 两位以内才是主版本号，“Office 2021”是年份
    (number.len() <= 2 && is_number(number))
        .then(|| number.parse().ok())
        .flatten()
}

fn names_fit(wanted: &[Word], wanted_bits: Option<&str>, found: &[Word]) -> bool {
    if wanted.is_empty() || found.len() < wanted.len() {
        return false;
    }
    let (name, rest) = found.split_at(wanted.len());
    let same = name.iter().zip(wanted).all(|(a, b)| a.text == b.text);
    if !same || !(0..rest.len()).all(|at| is_extra(rest, at)) {
        return false;
    }
    // 目录写明了位数的（运行库），另一种位数的不算
    let mut found_bits = (0..rest.len()).filter_map(|at| bits(rest, at)).peekable();
    wanted_bits.is_none_or(|wanted| found_bits.peek().is_none() || found_bits.any(|b| b == wanted))
}

/// 目录里的软件 `software` 是不是登记成了 `installed`
pub(crate) fn is_software(software: &OnlineSoftware, installed: &str) -> bool {
    Aliases::of(software).fit(installed, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn software(id: &str, name: &str) -> OnlineSoftware {
        OnlineSoftware {
            id: id.to_owned(),
            name: name.to_owned(),
            download_url: format!("https://example.test/{id}.exe"),
            filename: format!("{id}.exe"),
            silent_command: Some("\"{installer}\" /S".to_owned()),
            ..OnlineSoftware::default()
        }
    }

    /// 目录里的名称和登记名称对不对得上
    fn fits(name: &str, aliases: &[&str], installed: &str) -> bool {
        let mut software = software("a", name);
        software.installed_names = aliases.iter().map(|name| (*name).to_owned()).collect();
        is_software(&software, installed)
    }

    /// 左边是目录里的名称和 `installed_names`，右边是真实的登记名称（取自微软 winget 仓库的 `DisplayName`）
    #[test]
    fn real_registered_names_are_recognised() {
        let table: &[(&str, &[&str], &[&str])] = &[
            (
                "7-Zip",
                &[],
                &["7-Zip 26.01 (x64)", "7-Zip 16.04 (x64 edition)"],
            ),
            (
                "VLC media player",
                &[],
                &["VLC media player", "VLC media player 3.0.17 (64-bit)"],
            ),
            (
                "Mozilla Firefox",
                &[],
                &["Mozilla Firefox (x64 zh-CN)", "Mozilla Firefox (x64 en-US)"],
            ),
            (
                "Visual Studio Code",
                &[],
                &[
                    "Microsoft Visual Studio Code",
                    "Microsoft Visual Studio Code (User)",
                ],
            ),
            ("Git for Windows", &["Git"], &["Git", "Git version 2.51.0"]),
            ("Node.js LTS", &["Node.js"], &["Node.js"]),
            (
                "Python",
                &[],
                &["Python 3.14.5 (64-bit)", "Python 3.14.0 (32-bit)"],
            ),
            ("Notepad++", &[], &["Notepad++ (64-bit x64)"]),
            (
                "Microsoft PowerToys",
                &[],
                &["PowerToys (Preview)", "PowerToys (Preview) x64"],
            ),
            (
                "Everything",
                &[],
                &[
                    "Everything 1.4.1.1018 (x64)",
                    "Everything 1.5.0.1383a (x64)",
                ],
            ),
            ("PotPlayer", &[], &["PotPlayer-64 bit"]),
            (
                "Zoom Workplace",
                &["Zoom"],
                &["Zoom(64bit)", "Zoom Workplace (64-bit)"],
            ),
            ("腾讯 QQ", &["QQ"], &["QQ", "腾讯QQ"]),
            (
                "微信 Windows 版",
                &["微信", "WeChat", "Weixin"],
                &["微信", "WeChat"],
            ),
            ("360 安全卫士极速版", &[], &["360安全卫士极速版"]),
            (
                "Google Chrome 企业版",
                &["Google Chrome"],
                &["Google Chrome"],
            ),
            (
                "WinRAR 简体中文版",
                &["WinRAR"],
                &["WinRAR 7.13 (64-位)", "WinRAR 7.30 (64-bit)"],
            ),
            ("WPS Office", &[], &["WPS Office (12.1.0.24034)"]),
            (
                "Opera Browser",
                &["Opera Stable"],
                &["Opera Stable 142.0.6098.63"],
            ),
            (
                "Postman",
                &[],
                &["Postman x64 12.42.3", "Postman x86_64 11.73.5"],
            ),
            (
                "DBeaver Community",
                &["DBeaver"],
                &["DBeaver 26.3.1", "DBeaver 26.3.1 (current user)"],
            ),
            ("WinSCP", &[], &["WinSCP 5.17.3"]),
            ("PuTTY", &[], &["PuTTY release 0.85 (64-bit)"]),
            ("MPC-HC", &[], &["MPC-HC 2.5.6 (64-bit)", "MPC-HC 2.5.6"]),
            (
                "HWiNFO64",
                &["HWiNFO"],
                &["HWiNFO® 64", "HWiNFO64 Version 7.42"],
            ),
            (
                "Wireshark",
                &[],
                &["Wireshark 4.6.9 x64", "Wireshark 4.0.3 64-bit"],
            ),
            ("WizTree", &[], &["WizTree v4.08"]),
            (
                "TreeSize Free",
                &[],
                &["TreeSize Free V4.8.1", "TreeSize Free V4.7.1 (64 bit)"],
            ),
            ("CPU-Z", &["CPUID CPU-Z"], &["CPUID CPU-Z 3.02.1"]),
            (
                "MySQL Workbench",
                &[],
                &["MySQL Workbench 8.0 CE", "MySQL Workbench"],
            ),
            (
                "FileZilla Client",
                &["FileZilla"],
                &["FileZilla 3.69.3", "FileZilla Client 3.53.0"],
            ),
            ("Krita", &[], &["Krita (x64) 5.2.9"]),
            ("Blender", &[], &["blender"]),
            (
                "PowerShell 7",
                &[],
                &["PowerShell 7-x64", "PowerShell 7.5.4.0-x64"],
            ),
            (
                ".NET Desktop Runtime 9 x64",
                &["Microsoft Windows Desktop Runtime 9 x64"],
                &["Microsoft Windows Desktop Runtime - 9.0.23 (x64)"],
            ),
            (
                "Microsoft Visual C++ 2015-2022 Redistributable x64",
                &[],
                &["Microsoft Visual C++ 2015-2022 Redistributable (x64) - 14.40.33807"],
            ),
        ];
        for (name, aliases, installed) in table {
            for installed in *installed {
                assert!(fits(name, aliases, installed), "{name} ← {installed}");
            }
        }
    }

    /// 名字开头一样的是别的软件；位数、主版本不同的也不是
    #[test]
    fn similar_names_are_told_apart() {
        for (name, aliases, installed) in [
            ("Zip", &[][..], "7-Zip 26.00 (x64)"),
            ("ToDesk", &[], "ToDesk Helper"),
            ("Visual Studio", &[], "Visual Studio Code"),
            ("腾讯 QQ", &["QQ"], "QQ音乐"),
            ("腾讯 QQ", &["QQ"], "QQ浏览器"),
            ("微信 Windows 版", &["微信"], "微信开发者工具"),
            ("Git for Windows", &["Git"], "Git Extensions 4.2"),
            ("Git for Windows", &["Git"], "GitHub Desktop"),
            (
                "Microsoft Edge 企业版",
                &["Microsoft Edge"],
                "Microsoft Edge WebView2 Runtime",
            ),
            (
                "Google Chrome 企业版",
                &["Google Chrome"],
                "Google Chrome Beta",
            ),
            ("TeamViewer", &[], "TeamViewer Host"),
            ("Python", &[], "Python Launcher"),
            ("FileZilla Client", &["FileZilla"], "FileZilla Server 1.9.4"),
            ("Paint", &[], "Paint 3D"),
            ("PowerShell 7", &[], "PowerShell 6-x64"),
            ("AutoHotkey v2", &["AutoHotkey"], "AutoHotkey 1.1.37.02"),
            (
                ".NET Desktop Runtime 9 x64",
                &["Microsoft Windows Desktop Runtime 9 x64"],
                "Microsoft Windows Desktop Runtime - 8.0.34 (x64)",
            ),
            (
                ".NET Desktop Runtime 9 x64",
                &["Microsoft Windows Desktop Runtime 9 x64"],
                "Microsoft Windows Desktop Runtime - 9.0.23 (x86)",
            ),
            (
                "Microsoft Visual C++ 2015-2022 Redistributable x64",
                &[],
                "Microsoft Visual C++ 2015-2022 Redistributable (x86) - 14.40.33807",
            ),
        ] {
            assert!(!fits(name, aliases, installed), "{name} ← {installed}");
        }
        // 登记的版本号也能说明是哪个主版本
        let mut hotkey = software("a", "AutoHotkey v2");
        hotkey.installed_names = vec!["AutoHotkey".into()];
        assert!(Aliases::of(&hotkey).fit("AutoHotkey", "2.0.36"));
        assert!(!Aliases::of(&hotkey).fit("AutoHotkey", "1.1.37.02"));
    }

    #[test]
    fn catalogue_intersection_returns_stable_selected_packages_only() {
        let categories = vec![SoftwareCategory {
            id: "tools".to_owned(),
            name: "Tools".to_owned(),
            description: String::new(),
            items: vec![
                software("7zip-x64", "7-Zip"),
                software("bandizip-x64", "Bandizip"),
                software("todesk", "ToDesk"),
            ],
        }];
        let selected = default_packages_for_installed_names(
            &categories,
            &["7-Zip 26.00 (x64)".to_owned(), "ToDesk Helper".to_owned()],
        )
        .unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].id, "7zip-x64");
    }

    #[test]
    fn drive_letter_validation_rejects_paths_and_unsupported_letters() {
        assert_eq!(normalized_drive_letter("c:").unwrap(), 'C');
        assert!(normalized_drive_letter(r"C:\Windows").is_err());
        assert!(normalized_drive_letter("A:").is_err());
    }
}
