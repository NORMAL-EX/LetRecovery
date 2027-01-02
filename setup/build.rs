// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 版本信息、图标、管理员清单，以及从语言文件里挑出安装程序用到的文字。
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const LANGUAGES: [&str; 5] = ["en-US", "ja-JP", "ko-KR", "fr-FR", "de-DE"];

fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../next-ui/src/setup_view.rs");
    println!("cargo:rerun-if-changed=../VERSION");
    println!("cargo:rerun-if-changed=../installer/LICENSE.zh-CN.txt");
    println!("cargo:rerun-if-changed=../LICENSE");

    let release = std::env::var("PROFILE").as_deref() == Ok("release");
    if release && std::env::var_os("CARGO_FEATURE_UI_DEMO").is_some() {
        panic!("ui-demo must never be enabled for release builds");
    }
    let parts = read_version_file();
    let version = parts.map(|part| part.to_string()).join(".");
    println!("cargo:rustc-env=SETUP_VERSION={version}");
    write_strings();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        write_resources(parts, &version, release);
    }
}

/// 仓库根目录的 VERSION：四段数字
fn read_version_file() -> [u16; 4] {
    let text = std::fs::read_to_string("../VERSION").expect("read VERSION");
    let parts: Vec<u16> = text
        .trim()
        .split('.')
        .map(|part| part.parse().expect("VERSION must be four numbers"))
        .collect();
    parts.try_into().expect("VERSION must have four parts")
}

/// 源文件里 `t!("…")` 的原文
fn texts_in(path: &Path, texts: &mut BTreeSet<String>) {
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    for (at, marker) in source.match_indices("t!(") {
        // 跳过 format!( 这类以 t!( 结尾的名字
        let before = source[..at].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let rest = source[at + marker.len()..].trim_start();
        let Some(rest) = rest.strip_prefix('"') else {
            continue;
        };
        let mut text = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some(other) => text.push(other),
                    None => break,
                },
                c => text.push(c),
            }
        }
        texts.insert(text);
    }
}

/// OUT_DIR/strings.json：语言代码 → (原文 → 译文)
fn write_strings() {
    let mut texts = BTreeSet::new();
    texts_in(Path::new("../next-ui/src/setup_view.rs"), &mut texts);
    for entry in std::fs::read_dir("src").expect("read src").flatten() {
        if entry.path().extension().is_some_and(|e| e == "rs") {
            texts_in(&entry.path(), &mut texts);
        }
    }
    // 共用的提示窗口里的按钮，和界面库自己的出错说明（next-ui/src/i18n.rs 的 FLUENT_BUILTIN）
    for text in [
        "确定",
        "界面出错了",
        "原因已写进日志。正在进行的任务不受影响。",
        "重试",
    ] {
        texts.insert(text.to_owned());
    }
    let mut table: BTreeMap<&str, BTreeMap<&str, String>> = BTreeMap::new();
    for code in LANGUAGES {
        let path = format!("../assets/release/lang/{code}.json");
        println!("cargo:rerun-if-changed={path}");
        let json = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let json: serde_json::Value = serde_json::from_str(json.trim_start_matches('\u{feff}'))
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let entries = table.entry(code).or_default();
        for text in &texts {
            match json["data"][text.as_str()].as_str() {
                Some(translation) => {
                    entries.insert(text, translation.to_owned());
                }
                None => println!("cargo:warning={code} has no translation for {text:?}"),
            }
        }
    }
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("strings.json");
    let json = serde_json::to_string(&table).expect("serialize strings");
    std::fs::write(output, json).expect("write strings.json");
}

fn write_resources(parts: [u16; 4], version: &str, release: bool) {
    let mut res = winres::WindowsResource::new();
    res.set_icon("../desktop/assets/icon.ico");
    res.set("ProductName", "LetRecovery");
    res.set("FileDescription", "LetRecovery 安装程序");
    res.set("CompanyName", "NORMAL-EX");
    res.set(
        "LegalCopyright",
        "© 2026-present LetRecovery Team (Cloud-PE Dev.)",
    );
    res.set("ProductVersion", version);
    res.set("FileVersion", version);
    let numeric = parts
        .iter()
        .fold(0_u64, |value, part| (value << 16) | u64::from(*part));
    res.set_version_info(winres::VersionInfo::FILEVERSION, numeric);
    res.set_version_info(winres::VersionInfo::PRODUCTVERSION, numeric);
    // 测试和演示版不要管理员权限，测试程序才能直接运行
    let level = if release {
        "requireAdministrator"
    } else {
        "asInvoker"
    };
    res.set_manifest(&format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
    <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
        <security>
            <requestedPrivileges>
                <requestedExecutionLevel level="{level}" uiAccess="false"/>
            </requestedPrivileges>
        </security>
    </trustInfo>
    <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
        <application>
            <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
            <supportedOS Id="{{1f676c76-80e1-4239-95bb-83d0f6d0da78}}"/>
            <supportedOS Id="{{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}}"/>
            <supportedOS Id="{{35138b9a-5d96-4fbd-8e2d-a2440225f93a}}"/>
        </application>
    </compatibility>
    <application xmlns="urn:schemas-microsoft-com:asm.v3">
        <windowsSettings>
            <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
            <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
        </windowsSettings>
    </application>
    <dependency>
        <dependentAssembly>
            <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
                processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
        </dependentAssembly>
    </dependency>
</assembly>
"#
    ));

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    reserve_stack(&target_env);
    if !cfg!(windows) && target_env == "msvc" {
        // 非 Windows 主机上没有 MSVC 的 rc.exe（例如用 cargo-xwin 交叉编译），不嵌资源
        println!("cargo:warning=Windows resources skipped: no MSVC resource compiler on this host");
        return;
    }
    if !cfg!(windows) {
        let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
        res.set_windres_path(&format!("{arch}-w64-mingw32-windres"));
        res.set_ar_path(&format!("{arch}-w64-mingw32-ar"));
    }
    res.compile().expect("compile Windows resources");
    if target_env == "gnu" {
        // winres 把 GNU 资源打成静态库，链接器会整个丢掉它：直接交目标文件（与 pe/build.rs 相同）
        let object =
            PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("resource.o");
        println!("cargo:rustc-link-arg-bins={}", object.display());
    }
}

/// 主线程的栈留 8 MB（系统默认 1 MB）：界面一层套一层地排版，页面复杂时会很深，溢出就是闪退。
/// 只是预留地址，用到才占内存
fn reserve_stack(target_env: &str) {
    const BYTES: u32 = 8 << 20;
    if target_env == "msvc" {
        println!("cargo:rustc-link-arg-bins=/STACK:{BYTES}");
    } else {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,{BYTES}");
    }
}
