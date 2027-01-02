// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! WIM 子树合并的端到端测试：用真正的 wimlib-imagex 生成 WIM，用 lr-core 里同一份 wim_merge.rs 合并，
//! 再用 wimlib 校验、比对目录清单（含属性、安全描述符、各流摘要）与释放出来的文件内容。
#[path = "../../../lr-core/src/wim_merge.rs"]
#[allow(dead_code)]
mod wim_merge;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use wim_merge::*;

const SUB: &str = "Program Files/LetRecoveryPE";

fn run(cmd: &str, args: &[&str]) -> String {
    let out = Command::new(cmd).args(args).output().expect("run");
    if !out.status.success() {
        panic!(
            "{cmd} {:?} 失败:\n{}\n{}",
            args,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn try_run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(cmd).args(args).output().expect("run");
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn write(p: &Path, data: &[u8]) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, data).unwrap();
}

/// 伪随机内容（可重复）
fn bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (0..len)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            // 一半可压缩一半随机
            if (i / 4096) % 2 == 0 {
                (i % 251) as u8
            } else {
                x as u8
            }
        })
        .collect()
}

/// 基础树：PE 的其余部分 + 旧版程序目录
fn base_tree(root: &Path, with_program: bool) {
    write(
        &root.join("Windows/System32/config/SYSTEM"),
        &bytes(1, 300_000),
    );
    write(
        &root.join("Windows/System32/drivers/disk.sys"),
        &bytes(2, 70_000),
    );
    write(&root.join("Windows/System32/empty.dat"), b"");
    write(&root.join("Windows/explorer.exe"), &bytes(3, 2_100_000));
    fs::create_dir_all(root.join("Windows/Temp")).unwrap();
    write(
        &root.join("Program Files/Common Files/shared.dll"),
        &bytes(4, 90_000),
    );
    write(&root.join("Users/Default/NTUSER.DAT"), &bytes(5, 40_000));
    fs::hard_link(
        root.join("Windows/System32/drivers/disk.sys"),
        root.join("Windows/System32/disk-link.sys"),
    )
    .unwrap();
    symlink("../Windows/explorer.exe", root.join("Users/explorer-link")).unwrap();
    if with_program {
        let p = root.join("Program Files/LetRecoveryPE");
        write(&p.join("LetRecoveryPE.exe"), &bytes(10, 1_500_000));
        write(&p.join("libwim-15.dll"), &bytes(11, 600_000));
        write(&p.join("lang/zh-CN.json"), &bytes(12, 30_000));
        write(&p.join("lang/en-US.json"), &bytes(13, 30_000));
        write(&p.join("old-only.txt"), b"removed in new version");
        // 与 PE 其余部分相同内容的文件（共享数据块）
        write(&p.join("shared-copy.dll"), &bytes(4, 90_000));
        fs::hard_link(p.join("libwim-15.dll"), p.join("wimlib.dll")).unwrap();
    }
}

/// 新版程序目录：改了、加了、删了；目录嵌套、硬链接、符号链接、空文件、与外面相同的内容
fn new_program(root: &Path) {
    let p = root.join("Program Files/LetRecoveryPE");
    let _ = fs::remove_dir_all(&p);
    write(&p.join("LetRecoveryPE.exe"), &bytes(20, 1_700_000));
    write(&p.join("libwim-15.dll"), &bytes(11, 600_000));
    write(&p.join("lang/zh-CN.json"), &bytes(22, 31_000));
    write(&p.join("lang/en-US.json"), &bytes(13, 30_000));
    write(&p.join("lang/ja-JP.json"), &bytes(23, 29_000));
    write(&p.join("bin/tools/a/b/c/deep.bin"), &bytes(24, 5_000));
    write(&p.join("bin/empty.txt"), b"");
    fs::create_dir_all(p.join("bin/emptydir")).unwrap();
    write(&p.join("same-as-outside.dll"), &bytes(4, 90_000));
    write(&p.join("big.dat"), &bytes(25, 3_300_000));
    fs::hard_link(
        p.join("LetRecoveryPE.exe"),
        p.join("LetRecoveryPE-link.exe"),
    )
    .unwrap();
    fs::hard_link(p.join("lang/ja-JP.json"), p.join("bin/ja-copy.json")).unwrap();
    symlink("LetRecoveryPE.exe", p.join("current")).unwrap();
}

fn capture(src: &Path, wim: &Path, name: &str, extra: &[&str]) {
    let mut args = vec![
        "capture",
        src.to_str().unwrap(),
        wim.to_str().unwrap(),
        name,
    ];
    args.extend_from_slice(extra);
    run("wimlib-imagex", &args);
}

fn append(src: &Path, wim: &Path, name: &str, extra: &[&str]) {
    let mut args = vec!["append", src.to_str().unwrap(), wim.to_str().unwrap(), name];
    args.extend_from_slice(extra);
    run("wimlib-imagex", &args);
}

/// 目录清单（含属性、安全描述符、时间、流的摘要 / 大小 / 引用计数、链接数），按文件分块；
/// 去掉文件里的位置与硬链接组号（合并后必然不同）。`keep` 决定留哪些路径
fn listing_where(wim: &Path, image: u32, keep: &dyn Fn(&str) -> bool) -> String {
    let out = run(
        "wimlib-imagex",
        &[
            "dir",
            wim.to_str().unwrap(),
            &image.to_string(),
            "--detailed",
        ],
    );
    let mut blocks = Vec::new();
    for block in
        out.split("----------------------------------------------------------------------------")
    {
        let path = block
            .lines()
            .find_map(|l| l.strip_prefix("Full Path           = "))
            .map(|p| p.trim_matches('"').to_string());
        let Some(path) = path else { continue };
        if !keep(&path) {
            continue;
        }
        let lines: Vec<&str> = block
            .lines()
            .filter(|l| {
                !l.starts_with("Offset in WIM")
                    && !l.starts_with("Link Group ID")
                    && !l.starts_with("Last Access Time")
            })
            .collect();
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n")
}

fn listing(wim: &Path, image: u32) -> String {
    listing_where(wim, image, &|_| true)
}

fn info_field(wim: &Path, image: u32, field: &str) -> String {
    let out = run(
        "wimlib-imagex",
        &["info", wim.to_str().unwrap(), &image.to_string()],
    );
    out.lines()
        .find(|l| l.trim_start().starts_with(field))
        .map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

fn header_field(wim: &Path, field: &str) -> String {
    let out = run(
        "wimlib-imagex",
        &["info", wim.to_str().unwrap(), "--header"],
    );
    out.lines()
        .find(|l| l.trim_start().starts_with(field))
        .map(|l| l.split('=').nth(1).unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

fn apply(wim: &Path, image: u32, dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    run(
        "wimlib-imagex",
        &[
            "apply",
            wim.to_str().unwrap(),
            &image.to_string(),
            dir.to_str().unwrap(),
        ],
    );
}

fn same_tree(a: &Path, b: &Path) {
    run(
        "diff",
        &[
            "-r",
            "--no-dereference",
            a.to_str().unwrap(),
            b.to_str().unwrap(),
        ],
    );
}

/// 一组情形：压缩方式、是否多镜像、旧版是否有程序目录、上级目录是否存在
struct Case {
    name: &'static str,
    compress: &'static str,
    chunk: Option<&'static str>,
    multi_image: bool,
    base_has_program: bool,
    base_has_parent: bool,
    boot: bool,
}

fn update_like_wimlib(base: &Path, image: u32, prog: &Path, out: &Path) {
    fs::copy(base, out).unwrap();
    run(
        "wimlib-imagex",
        &[
            "update",
            out.to_str().unwrap(),
            &image.to_string(),
            "--command=delete --force --recursive \"/Program Files/LetRecoveryPE\"",
        ],
    );
    run(
        "wimlib-imagex",
        &[
            "update",
            out.to_str().unwrap(),
            &image.to_string(),
            &format!(
                "--command=add \"{}\" \"/Program Files/LetRecoveryPE\"",
                prog.display()
            ),
        ],
    );
}

fn run_case(codec: &dyn Codec, work: &Path, c: &Case) {
    let dir = work.join(c.name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let base_src = dir.join("base_src");
    base_tree(&base_src, c.base_has_program);
    if !c.base_has_parent {
        fs::remove_dir_all(base_src.join("Program Files")).unwrap();
    }
    // 新版程序目录（单独的目录）
    let prog_root = dir.join("prog");
    new_program(&prog_root);
    let prog = prog_root.join("Program Files/LetRecoveryPE");
    let mut opts: Vec<&str> = vec![c.compress];
    if let Some(ch) = c.chunk {
        opts.push(ch);
    }
    let base = dir.join("base.wim");
    let other = dir.join("other_src");
    write(&other.join("setup/readme.txt"), b"second image");
    write(&other.join("setup/data.bin"), &bytes(40, 120_000));
    if c.multi_image {
        // 第 1 个镜像是别的内容，第 2 个是 PE；启动索引指向第 2 个
        capture(&other, &base, "Setup", &opts);
        append(&base_src, &base, "PE", &opts);
    } else {
        capture(&base_src, &base, "PE", &opts);
    }
    let image = if c.multi_image { 2 } else { 1 };
    if c.boot {
        run(
            "wimlib-imagex",
            &["info", base.to_str().unwrap(), &image.to_string(), "--boot"],
        );
    }
    // 官方新版：wimlib 在旧版上替换程序目录
    let full = dir.join("full_new.wim");
    update_like_wimlib(&base, image, &prog, &full);
    // 发布端：从官方新版取出程序目录
    let patch = dir.join("patch.wim");
    let ex = extract_subtree(&full, image, SUB, &patch, codec)
        .unwrap_or_else(|e| panic!("{}: 取出失败: {e}", c.name));
    run("wimlib-imagex", &["verify", patch.to_str().unwrap()]);
    // 客户端：合并
    let merged = dir.join("merged.wim");
    let rep = merge_subtree(&base, image, &patch, SUB, &merged, codec)
        .unwrap_or_else(|e| panic!("{}: 合并失败: {e}", c.name));
    check_wim(&merged, codec).unwrap_or_else(|e| panic!("{}: 自检失败: {e}", c.name));
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    // 目标镜像与官方新版完全相同（清单含属性、安全描述符、时间、流摘要、引用计数、链接数）
    let (lm, lf) = (listing(&merged, image), listing(&full, image));
    if lm != lf {
        fs::write(dir.join("merged.txt"), &lm).unwrap();
        fs::write(dir.join("full.txt"), &lf).unwrap();
        panic!(
            "{}: 目标镜像清单与官方新版不同（见 {}）",
            c.name,
            dir.display()
        );
    }
    // 释放出来的文件逐字节相同（含符号链接、空文件、空目录）
    apply(&merged, image, &dir.join("out_merged"));
    apply(&full, image, &dir.join("out_full"));
    same_tree(&dir.join("out_merged"), &dir.join("out_full"));
    // 硬链接仍是硬链接，且新旧两组没有串在一起
    use std::os::unix::fs::MetadataExt;
    let p = dir.join("out_merged/Program Files/LetRecoveryPE");
    let a = fs::metadata(p.join("LetRecoveryPE.exe")).unwrap();
    let b = fs::metadata(p.join("LetRecoveryPE-link.exe")).unwrap();
    assert_eq!(a.ino(), b.ino(), "{}: 新子树里的硬链接没保住", c.name);
    let a = fs::metadata(dir.join("out_merged/Windows/System32/drivers/disk.sys")).unwrap();
    let b = fs::metadata(dir.join("out_merged/Windows/System32/disk-link.sys")).unwrap();
    assert_eq!(a.ino(), b.ino(), "{}: 子树外的硬链接没保住", c.name);
    assert_ne!(
        fs::metadata(p.join("LetRecoveryPE.exe")).unwrap().ino(),
        fs::metadata(dir.join("out_merged/Windows/System32/drivers/disk.sys"))
            .unwrap()
            .ino(),
        "{}: 硬链接组号冲突",
        c.name
    );
    // 其他镜像原样
    if c.multi_image {
        assert_eq!(
            listing(&merged, 1),
            listing(&base, 1),
            "{}: 第 1 个镜像变了",
            c.name
        );
    }
    // XML 统计与官方新版一致；名称、启动索引、压缩方式、块大小不变
    // 目录数、文件数按官方新版的实际清单数（wimlib 自己 update 后的 XML 会漏数它自动补的上级目录）
    let detailed = run(
        "wimlib-imagex",
        &[
            "dir",
            full.to_str().unwrap(),
            &image.to_string(),
            "--detailed",
        ],
    );
    let dirs = detailed.matches("FILE_ATTRIBUTE_DIRECTORY is set").count();
    let entries = detailed.matches("Full Path").count();
    assert_eq!(
        info_field(&merged, image, "Directory Count"),
        dirs.to_string(),
        "{}: Directory Count 不一致",
        c.name
    );
    assert_eq!(
        info_field(&merged, image, "File Count"),
        (entries - dirs).to_string(),
        "{}: File Count 不一致",
        c.name
    );
    for field in ["Total Bytes", "Hard Link Bytes"] {
        assert_eq!(
            info_field(&merged, image, field),
            info_field(&full, image, field),
            "{}: {field} 不一致",
            c.name
        );
    }
    assert_eq!(info_field(&merged, image, "Name"), "PE");
    assert_eq!(
        header_field(&merged, "Boot Index"),
        header_field(&base, "Boot Index"),
        "{}: 启动索引变了",
        c.name
    );
    assert_eq!(
        header_field(&merged, "Compression"),
        header_field(&base, "Compression")
    );
    assert_eq!(
        header_field(&merged, "Chunk Size"),
        header_field(&base, "Chunk Size")
    );
    // 旧版独有的数据块不再留在文件里：与 wimlib 重新整理后的官方新版大小相近
    let optimized = dir.join("full_optimized.wim");
    fs::copy(&full, &optimized).unwrap();
    run("wimlib-imagex", &["optimize", optimized.to_str().unwrap()]);
    let (ms, fsz) = (
        fs::metadata(&merged).unwrap().len(),
        fs::metadata(&optimized).unwrap().len(),
    );
    assert!(
        ms <= fsz + fsz / 50 + 64 * 1024,
        "{}: 合并后 {ms} 字节，整理后的官方新版 {fsz} 字节，多出太多",
        c.name
    );
    // 再合并一次（幂等）：结果的清单不变
    let merged2 = dir.join("merged2.wim");
    merge_subtree(&merged, image, &patch, SUB, &merged2, codec).unwrap();
    run("wimlib-imagex", &["verify", merged2.to_str().unwrap()]);
    assert_eq!(listing(&merged2, image), lf, "{}: 再次合并后不同", c.name);
    println!(
        "PASS {:<22} 包 {:>8} 字节（{} 个文件 / {} 个数据块）  旧子树 {:>3} 项 → 新 {:>3} 项，从包里拷 {:>2} 块，结果 {:>9} 字节（官方整理后 {:>9}）",
        c.name,
        ex.size,
        ex.files,
        ex.blobs,
        rep.removed_entries,
        rep.added_entries,
        rep.blobs_from_patch,
        rep.size,
        fsz
    );
}

/// 在 NTFS 卷上走一遍（ntfs-3g）：捕获的 WIM 带 Windows 的安全描述符与 NTFS 属性
fn ntfs_case(codec: &dyn Codec, work: &Path) {
    let dir = work.join("ntfs");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (base_src, new_src) = (dir.join("base_src"), dir.join("new_src"));
    base_tree(&base_src, true);
    base_tree(&new_src, false);
    new_program(&new_src);
    let mut wims = Vec::new();
    for (name, src) in [("base", &base_src), ("full", &new_src)] {
        let unix_wim = dir.join(format!("{name}_unix.wim"));
        capture(src, &unix_wim, "x", &["--compress=none"]);
        let img = dir.join(format!("{name}.img"));
        run("truncate", &["-s", "64M", img.to_str().unwrap()]);
        run("mkntfs", &["-F", "-q", "-f", img.to_str().unwrap()]);
        run(
            "wimlib-imagex",
            &[
                "apply",
                unix_wim.to_str().unwrap(),
                "1",
                img.to_str().unwrap(),
            ],
        );
        if name == "full" {
            // 命名数据流（备用数据流）：合并时附加流项要原样带过去
            let ads = dir.join("ads.txt");
            fs::write(&ads, b"zone identifier / alternate data stream").unwrap();
            run(
                "ntfscp",
                &[
                    "-q",
                    "-N",
                    "Zone.Identifier",
                    img.to_str().unwrap(),
                    ads.to_str().unwrap(),
                    "/Program Files/LetRecoveryPE/LetRecoveryPE.exe",
                ],
            );
        }
        let wim = dir.join(format!("{name}.wim"));
        capture(&img, &wim, "PE", &["--compress=LZX"]);
        wims.push(wim);
    }
    let (base, full) = (&wims[0], &wims[1]);
    let sds = run(
        "wimlib-imagex",
        &["dir", full.to_str().unwrap(), "1", "--detailed"],
    );
    assert!(
        sds.contains("Security Descriptor"),
        "NTFS 捕获的 WIM 应带安全描述符"
    );
    assert!(
        sds.contains("Zone.Identifier"),
        "NTFS 捕获的 WIM 应带命名数据流"
    );
    let patch = dir.join("patch.wim");
    extract_subtree(full, 1, SUB, &patch, codec).unwrap();
    let merged = dir.join("merged.wim");
    let rep = merge_subtree(base, 1, &patch, SUB, &merged, codec).unwrap();
    check_wim(&merged, codec).unwrap();
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    let inside = |p: &str| p.starts_with("/Program Files/LetRecoveryPE");
    let ancestor = |p: &str| p == "/" || p == "/Program Files";
    let (sm, sf) = (
        listing_where(&merged, 1, &inside),
        listing_where(full, 1, &inside),
    );
    if sm != sf {
        fs::write(dir.join("merged.txt"), &sm).unwrap();
        fs::write(dir.join("full.txt"), &sf).unwrap();
        panic!("ntfs: 子树与官方新版不同（见 {}）", dir.display());
    }
    let outside = |p: &str| !inside(p) && !ancestor(p);
    assert_eq!(
        listing_where(&merged, 1, &outside),
        listing_where(base, 1, &outside),
        "ntfs: 子树外的内容变了"
    );
    assert_eq!(
        listing_where(&merged, 1, &ancestor),
        listing_where(full, 1, &ancestor),
        "ntfs: 路径上的目录没取官方新版的"
    );
    apply(&merged, 1, &dir.join("out_merged"));
    apply(full, 1, &dir.join("out_full"));
    run(
        "diff",
        &[
            "-r",
            "--no-dereference",
            dir.join("out_merged/Program Files").to_str().unwrap(),
            dir.join("out_full/Program Files").to_str().unwrap(),
        ],
    );
    let merged_detail = run(
        "wimlib-imagex",
        &["dir", merged.to_str().unwrap(), "1", "--detailed"],
    );
    assert!(
        merged_detail.contains("Zone.Identifier"),
        "ntfs: 命名数据流没带过去"
    );
    println!(
        "PASS {:<22} 带 Windows 安全描述符与命名数据流；旧子树 {} 项 → 新 {} 项",
        "ntfs-3g (LZX)", rep.removed_entries, rep.added_entries
    );
}

fn error_cases(codec: &dyn Codec, work: &Path) {
    let dir = work.join("errors");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("src");
    base_tree(&src, true);
    let lzx = dir.join("lzx.wim");
    capture(&src, &lzx, "PE", &["--compress=LZX"]);
    let xp = dir.join("xpress.wim");
    capture(&src, &xp, "PE", &["--compress=XPRESS"]);
    let patch_xp = dir.join("patch_xpress.wim");
    extract_subtree(&xp, 1, SUB, &patch_xp, codec).unwrap();
    let e = merge_subtree(&lzx, 1, &patch_xp, SUB, &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("压缩方式"), "压缩方式不同应拒绝: {e}");
    let lzx64 = dir.join("lzx64k.wim");
    capture(
        &src,
        &lzx64,
        "PE",
        &["--compress=LZX", "--chunk-size=65536"],
    );
    let patch64 = dir.join("patch64.wim");
    extract_subtree(&lzx64, 1, SUB, &patch64, codec).unwrap();
    let e = merge_subtree(&lzx, 1, &patch64, SUB, &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("块大小"), "块大小不同应拒绝: {e}");
    let solid = dir.join("solid.wim");
    capture(&src, &solid, "PE", &["--solid"]);
    let e = merge_subtree(&solid, 1, &patch64, SUB, &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("固实"), "固实 WIM 应拒绝: {e}");
    let e =
        extract_subtree(&lzx, 1, "Program Files/NotThere", &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("没有"), "{e}");
    let e = merge_subtree(&lzx, 2, &patch64, SUB, &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("镜像"), "{e}");
    // 损坏的元数据：改一个字节，SHA-1 校验应拒绝
    let mut bad = fs::read(&lzx).unwrap();
    let w = WimFile::open(&lzx).unwrap();
    drop(w);
    let hdr_off = u64::from_le_bytes(bad[48 + 8..48 + 16].try_into().unwrap()) as usize; // 数据块表位置
    let tbl_len = u64::from_le_bytes([
        bad[48], bad[49], bad[50], bad[51], bad[52], bad[53], bad[54], 0,
    ]) as usize;
    let mut meta_off = 0usize;
    for e in bad[hdr_off..hdr_off + tbl_len].chunks_exact(50) {
        if e[7] & 0x02 != 0 {
            meta_off = u64::from_le_bytes(e[8..16].try_into().unwrap()) as usize;
        }
    }
    bad[meta_off + 40] ^= 0xFF;
    let corrupt = dir.join("corrupt.wim");
    fs::write(&corrupt, &bad).unwrap();
    let patch_lzx = dir.join("patch_lzx.wim");
    extract_subtree(&lzx, 1, SUB, &patch_lzx, codec).unwrap();
    let e = merge_subtree(&corrupt, 1, &patch_lzx, SUB, &dir.join("x.wim"), codec).unwrap_err();
    assert!(e.contains("损坏") || e.contains("解压"), "{e}");
    assert!(try_run("wimlib-imagex", &["verify", corrupt.to_str().unwrap()]).is_err());
    println!(
        "PASS {:<22} 压缩方式 / 块大小不同、固实、路径不存在、镜像号越界、元数据损坏都拒绝",
        "errors"
    );
}

/// 原 WIM 带完整性表（--check）：合并后重新算一份，wimlib 用它校验能通过；改坏一个字节应被它查出来
fn integrity_case(codec: &dyn Codec, work: &Path) {
    let dir = work.join("integrity");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let base_src = dir.join("base_src");
    base_tree(&base_src, true);
    let prog_root = dir.join("prog");
    new_program(&prog_root);
    let base = dir.join("base.wim");
    capture(&base_src, &base, "PE", &["--compress=LZX", "--check"]);
    let full = dir.join("full.wim");
    update_like_wimlib(
        &base,
        1,
        &prog_root.join("Program Files/LetRecoveryPE"),
        &full,
    );
    let patch = dir.join("patch.wim");
    extract_subtree(&full, 1, SUB, &patch, codec).unwrap();
    let merged = dir.join("merged.wim");
    merge_subtree(&base, 1, &patch, SUB, &merged, codec).unwrap();
    let raw = fs::read(&merged).unwrap();
    let integrity_size = u64::from_le_bytes([
        raw[124], raw[125], raw[126], raw[127], raw[128], raw[129], raw[130], 0,
    ]);
    assert!(integrity_size > 12, "integrity: 合并后没有完整性表");
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    let info = run(
        "wimlib-imagex",
        &["info", merged.to_str().unwrap(), "--check"],
    );
    assert!(!info.is_empty());
    assert_eq!(
        listing(&merged, 1),
        listing(&full, 1),
        "integrity: 清单不同"
    );
    // 改坏数据区的一个字节：完整性表应查出来
    let mut bad = raw.clone();
    bad[300] ^= 0x55;
    let corrupt = dir.join("corrupt.wim");
    fs::write(&corrupt, &bad).unwrap();
    let r = try_run(
        "wimlib-imagex",
        &["info", corrupt.to_str().unwrap(), "--check"],
    );
    assert!(r.is_err(), "integrity: 完整性表没有查出损坏");
    println!(
        "PASS {:<22} 原 WIM 带完整性表：重新算一份，wimlib --check 通过，改坏一个字节会被查出",
        "integrity"
    );
}

/// UNIX 数据（--unix-data）：wimlib 把属主、权限、扩展属性存成目录项末尾的“标签项”，合并时要原样保留
fn unix_data_case(codec: &dyn Codec, work: &Path) {
    let dir = work.join("unix-data");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let base_src = dir.join("base_src");
    base_tree(&base_src, true);
    let prog_root = dir.join("prog");
    new_program(&prog_root);
    use std::os::unix::fs::PermissionsExt;
    let exe = prog_root.join("Program Files/LetRecoveryPE/LetRecoveryPE.exe");
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o751)).unwrap();
    let base = dir.join("base.wim");
    capture(&base_src, &base, "PE", &["--compress=LZX", "--unix-data"]);
    let full = dir.join("full.wim");
    fs::copy(&base, &full).unwrap();
    run(
        "wimlib-imagex",
        &[
            "update",
            full.to_str().unwrap(),
            "1",
            "--command=delete --force --recursive \"/Program Files/LetRecoveryPE\"",
        ],
    );
    run(
        "wimlib-imagex",
        &[
            "update",
            full.to_str().unwrap(),
            "1",
            &format!(
                "--command=add --unix-data \"{}\" \"/Program Files/LetRecoveryPE\"",
                prog_root.join("Program Files/LetRecoveryPE").display()
            ),
        ],
    );
    let detailed = run(
        "wimlib-imagex",
        &["dir", full.to_str().unwrap(), "1", "--detailed"],
    );
    assert!(
        detailed.contains("UNIX"),
        "unix-data: 官方新版应带 UNIX 数据"
    );
    let patch = dir.join("patch.wim");
    extract_subtree(&full, 1, SUB, &patch, codec).unwrap();
    let merged = dir.join("merged.wim");
    merge_subtree(&base, 1, &patch, SUB, &merged, codec).unwrap();
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    assert_eq!(
        listing(&merged, 1),
        listing(&full, 1),
        "unix-data: 清单不同（标签项没保住）"
    );
    let out = dir.join("out");
    run(
        "wimlib-imagex",
        &[
            "apply",
            merged.to_str().unwrap(),
            "1",
            out.to_str().unwrap(),
            "--unix-data",
        ],
    );
    let mode = fs::metadata(out.join("Program Files/LetRecoveryPE/LetRecoveryPE.exe"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o751, "unix-data: 权限没保住");
    println!(
        "PASS {:<22} 目录项末尾的标签项（UNIX 属主 / 权限）原样保留",
        "unix-data"
    );
}

/// 给 `path` 下（含它自己）的每个目录项加上短文件名（模仿 DISM 捕获的镜像：长名字都有 8.3 名称）
fn add_short_names(wim: &Path, out: &Path, path: &str, codec: &dyn Codec) {
    rewrite_image(wim, 1, out, codec, |img| {
        let mut counter = 0u32;
        fn walk(n: &mut Node, counter: &mut u32) {
            *counter += 1;
            let name = n.name();
            if !name.is_empty() {
                let stem: String = name
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .take(6)
                    .collect::<String>()
                    .to_uppercase();
                n.set_short_name(&format!(
                    "{}~{}",
                    if stem.is_empty() { "X".into() } else { stem },
                    *counter % 9 + 1
                ));
            }
            for c in n.children_mut() {
                walk(c, counter);
            }
        }
        let comps: Vec<&str> = path.split('/').filter(|c| !c.is_empty()).collect();
        let mut cur = &mut img.root;
        for comp in comps {
            let i = cur
                .children
                .iter()
                .position(|c| c.name().eq_ignore_ascii_case(comp))
                .ok_or("路径不存在")?;
            cur = &mut cur.children_mut()[i];
        }
        walk(cur, &mut counter);
        Ok(())
    })
    .unwrap();
}

/// 短文件名（8.3）：DISM 捕获的 PE 镜像里每个长名字都有，合并时要原样带过去
fn short_names_case(codec: &dyn Codec, work: &Path) {
    let dir = work.join("short-names");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let base_src = dir.join("base_src");
    base_tree(&base_src, true);
    let prog_root = dir.join("prog");
    new_program(&prog_root);
    let plain = dir.join("plain.wim");
    capture(&base_src, &plain, "PE", &["--compress=LZX"]);
    run(
        "wimlib-imagex",
        &["info", plain.to_str().unwrap(), "1", "--boot"],
    );
    // 旧版：整个镜像都有短文件名
    let base = dir.join("base.wim");
    add_short_names(&plain, &base, "/", codec);
    // 官方新版：wimlib 替换程序目录后，再给新程序目录加上短文件名
    let full0 = dir.join("full0.wim");
    update_like_wimlib(
        &base,
        1,
        &prog_root.join("Program Files/LetRecoveryPE"),
        &full0,
    );
    let full = dir.join("full.wim");
    add_short_names(&full0, &full, SUB, codec);
    let detailed = run(
        "wimlib-imagex",
        &["dir", full.to_str().unwrap(), "1", "--detailed"],
    );
    assert!(
        detailed.contains("Short Name          = \"LETREC~"),
        "short-names: 官方新版应带短文件名"
    );
    run("wimlib-imagex", &["verify", base.to_str().unwrap()]);
    run("wimlib-imagex", &["verify", full.to_str().unwrap()]);
    let patch = dir.join("patch.wim");
    extract_subtree(&full, 1, SUB, &patch, codec).unwrap();
    let merged = dir.join("merged.wim");
    merge_subtree(&base, 1, &patch, SUB, &merged, codec).unwrap();
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    assert_eq!(
        listing(&merged, 1),
        listing(&full, 1),
        "short-names: 清单不同（短文件名没保住）"
    );
    println!(
        "PASS {:<22} 新旧两边都带 8.3 短文件名（模仿 DISM 捕获的镜像），原样保留",
        "short-names"
    );
}

/// 规模：几千个文件、几百个目录，元数据跨很多个压缩块
fn scale_case(codec: &dyn Codec, work: &Path) {
    let dir = work.join("scale");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let base_src = dir.join("base_src");
    for d in 0..300 {
        for f in 0..12 {
            let len = (d * 37 + f * 101) % 9000;
            write(
                &base_src.join(format!(
                    "Windows/WinSxS/dir{d:04}/file_with_a_rather_long_name_{f:03}.dll"
                )),
                &bytes((d * 100 + f) as u64, len),
            );
        }
    }
    for f in 0..1500 {
        write(
            &base_src.join(format!(
                "Program Files/LetRecoveryPE/old/sub{}/f{f:05}.txt",
                f % 40
            )),
            &bytes(f as u64 + 900_000, f % 700),
        );
    }
    let prog_root = dir.join("prog");
    for f in 0..2500 {
        write(
            &prog_root.join(format!("p/new/sub{}/g{f:05}.txt", f % 60)),
            &bytes(f as u64 + 1_900_000, f % 900),
        );
    }
    let base = dir.join("base.wim");
    capture(&base_src, &base, "PE", &["--compress=LZX"]);
    run(
        "wimlib-imagex",
        &["info", base.to_str().unwrap(), "1", "--boot"],
    );
    let full = dir.join("full.wim");
    update_like_wimlib(&base, 1, &prog_root.join("p"), &full);
    let patch = dir.join("patch.wim");
    let t = std::time::Instant::now();
    extract_subtree(&full, 1, SUB, &patch, codec).unwrap();
    let merged = dir.join("merged.wim");
    let rep = merge_subtree(&base, 1, &patch, SUB, &merged, codec).unwrap();
    let took = t.elapsed();
    run("wimlib-imagex", &["verify", merged.to_str().unwrap()]);
    assert_eq!(listing(&merged, 1), listing(&full, 1), "scale: 清单不同");
    let mut w = WimFile::open(&merged).unwrap();
    let img = w.load_image(1, codec).unwrap();
    let mut n = 0u64;
    let mut stack = vec![&img.root];
    while let Some(x) = stack.pop() {
        n += 1;
        stack.extend(x.children.iter());
    }
    println!(
        "PASS {:<22} {} 个目录项；旧子树 {} 项 → 新 {} 项；取出 + 合并共 {:.2} 秒",
        "scale",
        n,
        rep.removed_entries,
        rep.added_entries,
        took.as_secs_f64()
    );
}

/// wimlib 自带的异常样本（tests/wims，见 README）：解析和合并都不能崩溃或卡死；该拒绝的要拒绝
fn fixture_cases(codec: &dyn Codec, work: &Path) {
    let Ok(dir) = std::env::var("WIM_FIXTURES") else {
        println!(
            "SKIP {:<22} 没有设置 WIM_FIXTURES（wimlib 仓库 tests/wims 目录）",
            "fixtures"
        );
        return;
    };
    let dir = PathBuf::from(dir);
    let out_dir = work.join("fixtures");
    let _ = fs::remove_dir_all(&out_dir);
    fs::create_dir_all(&out_dir).unwrap();
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".wim"))
        .collect();
    names.sort();
    for name in names {
        let path = dir.join(&name);
        let out = out_dir.join(&name);
        let (tx, rx) = std::sync::mpsc::channel();
        let (p2, o2) = (path.clone(), out.clone());
        // 在单独的线程里跑并限时：卡死就是失败
        let lib = std::env::var("WIMLIB_PATH").unwrap_or_else(|_| "libwim.so.15".into());
        std::thread::spawn(move || {
            let codec = WimlibCodec::load(&lib).unwrap();
            let r = (|| -> Result<String, String> {
                let mut w = WimFile::open(&p2)?;
                let img = w.load_image(1, &codec)?;
                check_wim(&p2, &codec)?;
                // 取第一个子目录做一次“取出 + 合并回自己”
                let Some(first) = img.root.children.iter().find(|c| c.is_dir()) else {
                    return Ok("没有子目录，只解析".into());
                };
                let sub = first.name();
                let patch = o2.with_extension("patch.wim");
                extract_subtree(&p2, 1, &sub, &patch, &codec)?;
                merge_subtree(&p2, 1, &patch, &sub, &o2, &codec)?;
                Ok(format!("取出并合并回 {sub}"))
            })();
            let _ = tx.send(r);
        });
        let r = rx
            .recv_timeout(std::time::Duration::from_secs(20))
            .unwrap_or_else(|_| panic!("fixtures: {name} 卡死"));
        match (name.as_str(), &r) {
            ("cyclic.wim", Ok(_)) => panic!("fixtures: cyclic.wim 应当被拒绝"),
            (_, Ok(how)) => {
                // 能处理的：结果要能通过 wimlib 自己的解析，且目录清单与原文件一致
                if out.exists() {
                    let verify = try_run("wimlib-imagex", &["verify", out.to_str().unwrap()]);
                    let original = try_run("wimlib-imagex", &["verify", path.to_str().unwrap()]);
                    assert_eq!(
                        verify.is_ok(),
                        original.is_ok(),
                        "fixtures: {name} 合并后 verify 结果与原文件不同"
                    );
                    if original.is_ok() {
                        assert_eq!(
                            listing(&out, 1),
                            listing(&path, 1),
                            "fixtures: {name} 合并回自己后清单不同"
                        );
                    }
                }
                println!("ok   {:<22} {how}", name);
            }
            (_, Err(e)) => println!("ok   {:<22} 拒绝：{e}", name),
        }
    }
    let _ = codec;
    println!(
        "PASS {:<22} 异常样本都没有崩溃或卡死，循环目录被拒绝",
        "fixtures"
    );
}

fn main() {
    // 压缩器：默认用系统里的 libwim.so.15（Ubuntu 的 wimtools / libwim15），可用 WIMLIB_PATH 指定
    let lib = std::env::var("WIMLIB_PATH").unwrap_or_else(|_| "libwim.so.15".into());
    let codec = WimlibCodec::load(&lib).expect("load wimlib");
    let work = std::env::var("WIM_E2E_WORK")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("lr-wim-merge-e2e"));
    fs::create_dir_all(&work).unwrap();
    let cases = [
        Case {
            name: "lzx",
            compress: "--compress=LZX",
            chunk: None,
            multi_image: false,
            base_has_program: true,
            base_has_parent: true,
            boot: true,
        },
        Case {
            name: "xpress",
            compress: "--compress=XPRESS",
            chunk: None,
            multi_image: false,
            base_has_program: true,
            base_has_parent: true,
            boot: true,
        },
        Case {
            name: "lzms-nonsolid",
            compress: "--compress=LZMS",
            chunk: None,
            multi_image: false,
            base_has_program: true,
            base_has_parent: true,
            boot: false,
        },
        Case {
            name: "none",
            compress: "--compress=none",
            chunk: None,
            multi_image: false,
            base_has_program: true,
            base_has_parent: true,
            boot: false,
        },
        Case {
            name: "lzx-chunk64k",
            compress: "--compress=LZX",
            chunk: Some("--chunk-size=65536"),
            multi_image: false,
            base_has_program: true,
            base_has_parent: true,
            boot: true,
        },
        Case {
            name: "multi-image-boot2",
            compress: "--compress=LZX",
            chunk: None,
            multi_image: true,
            base_has_program: true,
            base_has_parent: true,
            boot: true,
        },
        Case {
            name: "insert-new-dir",
            compress: "--compress=LZX",
            chunk: None,
            multi_image: false,
            base_has_program: false,
            base_has_parent: true,
            boot: true,
        },
        Case {
            name: "insert-missing-parent",
            compress: "--compress=LZX",
            chunk: None,
            multi_image: false,
            base_has_program: false,
            base_has_parent: false,
            boot: true,
        },
    ];
    for c in &cases {
        run_case(&codec, &work, c);
    }
    scale_case(&codec, &work);
    integrity_case(&codec, &work);
    short_names_case(&codec, &work);
    unix_data_case(&codec, &work);
    ntfs_case(&codec, &work);
    error_cases(&codec, &work);
    fixture_cases(&codec, &work);
    println!("ALL PASS");
}
