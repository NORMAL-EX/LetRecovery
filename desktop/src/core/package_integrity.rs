// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 启动后检查程序自己的文件有没有被改动过。只提醒，不阻止使用。
//!
//! - 附带的微软运行库（vcruntime140.dll 等）要有微软的数字签名；所有构建都检查。
//! - GitHub Actions 发布的版本还会核对其余文件：构建时把每个文件的 SHA-256 编译进程序（见 `desktop/build.rs` 的
//!   `LR_PACKAGE_HASHES`），清单在程序里面，改了文件的人改不了它。自己编译的版本没有这份清单，不核对。
//!
//! PE 镜像不核对：用户可以换成自己做的。设置文件、更新用的清单和程序本身也不在清单里。
use std::collections::HashMap;
use std::path::Path;

use lr_core::file_trust;

/// 每行一个文件：`<sha256> <大小> <相对路径>`；不是发布流程构建的就是空的
static PACKAGE_HASHES: &str = include_str!(concat!(env!("OUT_DIR"), "/package-hashes.txt"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    /// 应该是微软的运行库，却没有微软的签名
    NotSigned,
    /// 与发布时不同
    Changed,
    Missing,
    /// 程序旁边多出来的 DLL：可能会被程序加载
    Unexpected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// 相对路径，用 `/` 分隔
    pub file: String,
    pub kind: ProblemKind,
}

struct Expected {
    size: u64,
    sha256: &'static str,
}

fn parse(list: &'static str) -> HashMap<&'static str, Expected> {
    list.lines()
        .filter_map(|line| {
            let mut parts = line.trim_end().splitn(3, ' ');
            let (sha256, size, path) = (parts.next()?, parts.next()?, parts.next()?);
            Some((
                path,
                Expected {
                    size: size.parse().ok()?,
                    sha256,
                },
            ))
        })
        .collect()
}

/// 程序运行时自己释放的文件，不在发布包里
fn is_extracted(name: &str) -> bool {
    name.eq_ignore_ascii_case("libwim-15.dll")
}

/// 检查 `root`（程序所在的文件夹）。要读全部文件，在后台线程调用
pub fn check(root: &Path) -> Vec<Problem> {
    check_with(
        root,
        &parse(PACKAGE_HASHES),
        &file_trust::has_microsoft_signature,
    )
}

fn check_with(
    root: &Path,
    expected: &HashMap<&'static str, Expected>,
    is_signed: &dyn Fn(&Path) -> bool,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (path, entry) in expected {
        if let Some(kind) = compare(&root.join(path), entry) {
            problems.push(Problem {
                file: (*path).to_owned(),
                kind,
            });
        }
    }
    for folder in ["", "bin"] {
        let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.to_ascii_lowercase().ends_with(".dll") {
                continue;
            }
            let file = if folder.is_empty() {
                name.clone()
            } else {
                format!("{folder}/{name}")
            };
            // 清单里有的上面已经核对过内容
            let listed = expected.keys().any(|path| path.eq_ignore_ascii_case(&file));
            if listed {
                continue;
            }
            let kind = if file_trust::is_microsoft_runtime(&name) {
                (!is_signed(&entry.path())).then_some(ProblemKind::NotSigned)
            } else {
                // 只有知道发布包里有什么，才说得出多了什么
                (folder.is_empty() && !expected.is_empty() && !is_extracted(&name))
                    .then_some(ProblemKind::Unexpected)
            };
            problems.extend(kind.map(|kind| Problem { file, kind }));
        }
    }
    problems.sort_by(|a, b| a.file.cmp(&b.file));
    problems
}

fn compare(path: &Path, expected: &Expected) -> Option<ProblemKind> {
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return Some(ProblemKind::Missing),
    };
    if metadata.len() != expected.size {
        return Some(ProblemKind::Changed);
    }
    match lr_core::hash::sha256_file(path, |_| {}) {
        Ok(hash) if hash.eq_ignore_ascii_case(expected.sha256) => None,
        Ok(_) => Some(ProblemKind::Changed),
        // 暂时读不了（被占用等）不能说它被改过
        Err(error) => {
            log::warn!("[INTEGRITY] 无法读取 {}: {error}", path.display());
            None
        }
    }
}

/// 给用户看的一行
pub fn describe(problem: &Problem) -> String {
    let file = problem.file.replace('/', "\\");
    match problem.kind {
        ProblemKind::NotSigned => crate::tr!("{}：没有微软的数字签名", file),
        ProblemKind::Changed => crate::tr!("{}：和发布时不一样", file),
        ProblemKind::Missing => crate::tr!("{}：未找到此文件", file),
        ProblemKind::Unexpected => crate::tr!("{}：官方版本中没有此文件", file),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("lr-integrity-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("bin")).unwrap();
        root
    }
    fn list(entries: &[(&str, &[u8])]) -> HashMap<&'static str, Expected> {
        let text: String = entries
            .iter()
            .map(|(path, data)| {
                format!(
                    "{} {} {path}\n",
                    lr_core::hash::sha256_bytes(data),
                    data.len()
                )
            })
            .collect();
        parse(Box::leak(text.into_boxed_str()))
    }

    #[test]
    fn changed_missing_and_extra_files_are_reported() {
        let root = folder("listed");
        std::fs::write(root.join("vcruntime140.dll"), b"original").unwrap();
        std::fs::write(root.join("bin/tool with space.exe"), b"chaNged").unwrap();
        std::fs::write(root.join("version.dll"), b"planted").unwrap();
        std::fs::write(root.join("libwim-15.dll"), b"extracted at run time").unwrap();
        let expected = list(&[
            ("vcruntime140.dll", b"original"),
            ("bin/tool with space.exe", b"changed"),
            ("bin/gone.exe", b"x"),
        ]);
        let found = check_with(&root, &expected, &|_| false);
        let found: Vec<(&str, ProblemKind)> =
            found.iter().map(|p| (p.file.as_str(), p.kind)).collect();
        assert_eq!(
            found,
            [
                ("bin/gone.exe", ProblemKind::Missing),
                ("bin/tool with space.exe", ProblemKind::Changed),
                ("version.dll", ProblemKind::Unexpected),
            ]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn other_builds_only_check_the_runtime_signature() {
        let root = folder("unlisted");
        std::fs::write(root.join("vcruntime140.dll"), b"?").unwrap();
        std::fs::write(root.join("anything.dll"), b"?").unwrap();
        std::fs::write(root.join("bin/msvcp140.dll"), b"?").unwrap();
        let none = HashMap::new();
        let found = check_with(&root, &none, &|path| !path.ends_with("msvcp140.dll"));
        assert_eq!(
            found,
            [Problem {
                file: "bin/msvcp140.dll".into(),
                kind: ProblemKind::NotSigned
            }]
        );
        assert!(check_with(&root, &none, &|_| true).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}
