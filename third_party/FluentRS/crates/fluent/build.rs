//! 把 app.manifest 写成 .res（RT_MANIFEST, ID 1）交给链接器 —— 纯 Rust 生成，不依赖 rc.exe / llvm-rc。
use std::{env, fs, path::PathBuf};
fn entry(buf: &mut Vec<u8>, ty: u16, id: u16, lang: u16, flags: u16, data: &[u8]) {
    buf.extend((data.len() as u32).to_le_bytes());
    buf.extend(32u32.to_le_bytes());
    buf.extend([0xFF, 0xFF]); buf.extend(ty.to_le_bytes());
    buf.extend([0xFF, 0xFF]); buf.extend(id.to_le_bytes());
    buf.extend(0u32.to_le_bytes());
    buf.extend(flags.to_le_bytes()); buf.extend(lang.to_le_bytes());
    buf.extend(0u32.to_le_bytes()); buf.extend(0u32.to_le_bytes());
    buf.extend(data);
    while buf.len() % 4 != 0 { buf.push(0); }
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=app.manifest");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let manifest = fs::read("app.manifest").expect("app.manifest");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // .res 由 MSVC 链接器直接接受（所有 exe 都带清单：PerMonitorV2 DPI、支持的系统版本）
        let out = out_dir.join("fluent-app.res");
        let mut res = Vec::new();
        entry(&mut res, 0, 0, 0, 0, &[]);
        entry(&mut res, 24, 1, 0x0409, 0x1030, &manifest);
        fs::write(&out, res).unwrap();
        println!("cargo:rustc-link-arg-bins={}", out.display());
        return;
    }
    // windows-gnu（MinGW）：用 windres 把清单编成 COFF 目标文件；找不到 windres 就跳过（程序仍能运行，只是按系统 DPI 缩放）
    let rc = out_dir.join("fluent-app.rc");
    let mpath = fs::canonicalize("app.manifest").unwrap();
    fs::write(&rc, format!("1 24 \"{}\"\n", mpath.display().to_string().replace('\\', "/"))).unwrap();
    let obj = out_dir.join("fluent-app-res.o");
    let tool = env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
    let ok = std::process::Command::new(&tool).arg(&rc).arg("-O").arg("coff").arg("-o").arg(&obj).status().map(|s| s.success()).unwrap_or(false);
    if ok { println!("cargo:rustc-link-arg-bins={}", obj.display()); } else { println!("cargo:warning=windres not found: exe built without manifest"); }
}
