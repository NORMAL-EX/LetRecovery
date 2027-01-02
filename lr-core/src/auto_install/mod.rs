// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 替用户点完安装窗口：有些软件不给静默安装的参数（火绒个人版等），只能打开它的窗口，一步步点下去。
//!
//! 安装程序的界面五花八门，按下面的顺序认，前面的认不出再用后面的：
//! 1. 标准控件：NSIS、Inno Setup、MSI、InstallShield；
//! 2. 无障碍接口：WPF、WinForms、Qt、Electron；
//! 3. 系统自带的文字识别（Windows 10 起）：自己画界面的，先截图再读上面的字；
//! 4. 颜色：连字都读不出时（Windows 7），找最显眼的按钮和旁边的小方框。
//!
//! 点了没反应就换一种点法（[`judge::Method`]）；都不行就停手，窗口留着让用户自己装完。有没有装好看卸载信息里有没有
//! 多出这个软件，不看退出代码——很多安装程序被关掉时也返回 0。
//!
//! 按钮叫什么、装好后登记的名字可以写在服务器的目录里（[`Hints`]），安装包改版时改目录就行，不用发新版。
pub mod judge;
pub mod picture;
pub mod reading;

#[cfg(windows)]
mod eyes;
#[cfg(windows)]
mod hands;
#[cfg(windows)]
mod ocr;
#[cfg(windows)]
mod run;
#[cfg(windows)]
pub use run::run;

/// 等一个程序和它启动的所有程序都结束：很多卸载程序先把自己复制到临时文件夹再运行，自己马上就退出了。
/// `stop` 返回 true 时不再等。返回是不是等到了都结束
#[cfg(windows)]
pub fn wait_for_family(root: u32, stop: &dyn Fn() -> bool) -> bool {
    let mut family = eyes::Family::new(root);
    while !stop() {
        family.refresh();
        if !family.alive() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    false
}

#[cfg(not(windows))]
pub fn wait_for_family(_: u32, _: &dyn Fn() -> bool) -> bool {
    true
}

use serde::{Deserialize, Serialize};

/// 屏幕上的一块地方，单位是像素
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Area {
        Area { x, y, w, h }
    }
    pub fn center(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    pub fn moved(self, dx: i32, dy: i32) -> Area {
        Area::new(self.x + dx, self.y + dy, self.w, self.h)
    }
    /// 四边都差不到 `by`
    pub fn near(self, other: Area, by: i32) -> bool {
        (self.x - other.x).abs() <= by
            && (self.y - other.y).abs() <= by
            && (self.w - other.w).abs() <= by
            && (self.h - other.h).abs() <= by
    }
}

/// 目录给的线索，都可以不写；不写时用通用的词
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hints {
    /// 先点这些按钮，按顺序
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub press: Vec<String>,
    /// 协议那一行里的字，用来找它前面的方框
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub agree: Vec<String>,
    /// 出现这些字就是装完了
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub finished: Vec<String>,
    /// 装好后在卸载信息里的键名或名称
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub installed: Vec<String>,
}

/// 现在到哪一步了，用来告诉用户
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// 安装窗口打开了，正在替用户点
    Working,
    /// 点不下去了，请用户自己装完
    YourTurn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    /// 窗口都关了，但没有查到装好
    NotInstalled,
    /// 安装程序说装不了，附上它说的话
    Refused(String),
}

/// 卸载信息里的一条
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub version: String,
}

/// 这个软件在不在里面。目录说清楚了登记的名字就只认它，没有说就用 `same` 比较名称
pub fn present(entries: &[Entry], hints: &Hints, same: impl Fn(&str) -> bool) -> bool {
    let hinted = |entry: &Entry| {
        hints.installed.iter().any(|word| {
            let word = word.to_lowercase();
            !word.is_empty()
                && (entry.key.to_lowercase() == word || entry.name.to_lowercase().contains(&word))
        })
    };
    entries.iter().any(|entry| {
        if hints.installed.is_empty() {
            same(&entry.name)
        } else {
            hinted(entry)
        }
    })
}

/// 装完以后多了这个软件没有。
///
/// 名称对不上时看有没有多出一个别的条目：目录里的名称和软件登记的不一定一样，比如“火绒安全软件”和 Huorong Sysdiag
pub fn arrived(
    before: &[Entry],
    after: &[Entry],
    hints: &Hints,
    same: impl Fn(&str) -> bool,
) -> bool {
    if present(after, hints, same) {
        return true;
    }
    // 装软件时常常顺带装运行库，它们多出来不算
    let runtime = |entry: &Entry| {
        let name = entry.name.to_lowercase();
        ["visual c++", "webview2", ".net", "directx", "vulkan"]
            .iter()
            .any(|word| name.contains(word))
    };
    hints.installed.is_empty() && after.iter().any(|e| !before.contains(e) && !runtime(e))
}

/// 本机卸载信息里的所有条目
pub fn inventory() -> Vec<Entry> {
    use crate::registry::OfflineRegistry as Registry;
    const ROOTS: [&str; 3] = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut entries = Vec::new();
    for root in ROOTS {
        for key in Registry::subkey_names(root).unwrap_or_default() {
            let path = format!("{root}\\{key}");
            let text = |name: &str| {
                Registry::query_string_optional(&path, name)
                    .ok()
                    .flatten()
                    .map(|value| value.trim().to_owned())
                    .unwrap_or_default()
            };
            let name = text("DisplayName");
            if !name.is_empty() {
                entries.push(Entry {
                    version: text("DisplayVersion"),
                    name,
                    key,
                });
            }
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str, name: &str, version: &str) -> Entry {
        Entry {
            key: key.into(),
            name: name.into(),
            version: version.into(),
        }
    }

    #[test]
    fn what_got_installed_is_noticed_even_under_another_name() {
        let old = entry("7-Zip", "7-Zip 24.08 (x64)", "24.08");
        let before = [old.clone()];
        let none = Hints::default();
        let huorong = entry("HuorongSysdiag", "火绒安全软件", "6.0.13.6");
        let other = |_: &str| false;
        assert!(arrived(
            &before,
            &[old.clone(), huorong.clone()],
            &none,
            other
        ));
        // 用户关掉了安装窗口
        assert!(!arrived(&before, &before, &none, other));
        // 装着别的软件，不等于装着这一个
        assert!(!present(&before, &none, other));
        assert!(present(&before, &none, |name| name.starts_with("7-Zip")));
        // 只多了一个运行库
        let runtime = entry("{1}", "Microsoft Visual C++ 2022 X64 Minimum Runtime", "14");
        assert!(!arrived(
            &before,
            &[old.clone(), runtime.clone()],
            &none,
            other
        ));
        // 覆盖安装：名称对得上
        assert!(arrived(&before, &before, &none, |name| name.starts_with("7-Zip")));
        // 目录写了登记的名字：只认它，不把别的软件当成它
        let hints = Hints {
            installed: vec!["HuorongSysdiag".into()],
            ..Hints::default()
        };
        assert!(!arrived(
            &before,
            &[old.clone(), entry("x", "别的软件", "1")],
            &hints,
            other
        ));
        assert!(arrived(&before, &[old, huorong], &hints, other));
    }

    #[test]
    fn hints_can_be_partial() {
        let hints: Hints = serde_json::from_str(r#"{"press":["极速安装"]}"#).unwrap();
        assert_eq!(hints.press, ["极速安装"]);
        assert!(hints.installed.is_empty());
        assert_eq!(
            serde_json::to_string(&hints).unwrap(),
            r#"{"press":["极速安装"]}"#
        );
    }
}
