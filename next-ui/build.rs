// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把系统镜像用的 Windows 标志编进程序。
//!
//! 标志是微软的商标图形，仓库里不放，也不自己画：构建时从公开的图标库 dashboard-icons 取（固定版本，核对 SHA-256），
//! 取过一次就留在构建目录里。也可以自己把 `windows-11.svg`、`windows-10.svg` 放进 `assets/os`，优先用那里的。
//! 取不到（构建的电脑没有联网等）不影响编译：界面改为显示写着版本号的显示器，下次构建再取。
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Command;
use std::{env, fs};

const COMMIT: &str = "a3b1928ca23eb004d33577c7473474aeb0d58bef";
/// (编进程序的名字, 图标库里的路径, SHA-256)
const FILES: [(&str, &str, &str); 2] = [
    (
        "windows-11.svg",
        "svg/microsoft-windows.svg",
        "d778548786d06a8ddd87ff43375df55504ee55473b683cede178f3308f00257d",
    ),
    (
        "windows-10.svg",
        "svg/windows-10.svg",
        "b640ede613661e163f9d5d71f4af179bd1c9687dca4222df5b384fa6a5227752",
    ),
];
/// 同一个文件的几个入口：有的地区只打得开其中几个
const MIRRORS: [&str; 5] = [
    "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons@",
    "https://fastly.jsdelivr.net/gh/homarr-labs/dashboard-icons@",
    "https://gcore.jsdelivr.net/gh/homarr-labs/dashboard-icons@",
    "https://testingcf.jsdelivr.net/gh/homarr-labs/dashboard-icons@",
    "https://raw.githubusercontent.com/homarr-labs/dashboard-icons/",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/os");
    let out = env::var("OUT_DIR").expect("OUT_DIR");
    let mut mirrors = MIRRORS.to_vec();
    for (name, path, hash) in FILES {
        let target = Path::new(&out).join(name);
        let own = Path::new("assets/os").join(name);
        if let Ok(data) = fs::read(&own) {
            fs::write(&target, data).expect("写入 OUT_DIR");
            continue;
        }
        if fs::read(&target).is_ok_and(|data| matches(&data, hash)) {
            continue;
        }
        // 打不开的入口后面不再试，没有联网时不会等很久
        let mut found = None;
        while let Some(mirror) = mirrors.first() {
            found = download(&format!("{mirror}{COMMIT}/{path}")).filter(|d| matches(d, hash));
            if found.is_some() {
                break;
            }
            mirrors.remove(0);
        }
        if found.is_none() {
            println!(
                "cargo:warning=没有取到 {name}，系统镜像会显示写着版本号的显示器；联网后重新构建即可"
            );
            // 指向一个不存在的文件：下次构建会再运行一次
            println!("cargo:rerun-if-changed=assets/os/{name}");
        }
        fs::write(&target, found.unwrap_or_default()).expect("写入 OUT_DIR");
    }
}

fn matches(data: &[u8], hash: &str) -> bool {
    let digest = Sha256::digest(data);
    digest
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        == hash
}

/// 用系统自带的 curl（Windows 10 起自带）
fn download(url: &str) -> Option<Vec<u8>> {
    let limits = ["--connect-timeout", "5", "--max-time", "12"];
    let result = Command::new("curl")
        .args(["-fsSL"])
        .args(limits)
        .arg(url)
        .output()
        .ok()?;
    result.status.success().then_some(result.stdout)
}
