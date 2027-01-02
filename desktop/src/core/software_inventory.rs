// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 重装前这台电脑上装了哪些软件：在线目录里有的，装好系统后可以自动装回来；其余的列成清单提醒用户自己装。
use lr_core::software_install::SelectedSoftwarePackage;

use crate::download::config::SoftwareCategory;

/// 名称里带这些的不是用户自己装的软件：运行库、更新、驱动、系统组件
const SKIPPED: [&str; 14] = [
    "redistributable",
    "runtime",
    "update for",
    "security update",
    "hotfix",
    "language pack",
    "语言包",
    "运行库",
    "驱动",
    "driver",
    "chipset",
    "microsoft edge",
    "webview2",
    "letrecovery",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inventory {
    /// 目录里有、可以自动装回来的
    pub packages: Vec<SelectedSoftwarePackage>,
    /// 目录里没有的，按名称排序
    pub others: Vec<String>,
}

/// 读本机的软件；目录还没有加载时返回给用户看的说明
pub fn read(categories: &[SoftwareCategory]) -> Result<Inventory, String> {
    if categories.iter().all(|category| category.items.is_empty()) {
        return Err(crate::tr!("软件目录尚未加载，请连接网络后重试。"));
    }
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    let names = super::native_software_detection::detect_installed_display_names(&drive).map_err(
        |error| {
            log::warn!("[SOFTWARE] 读取已安装的软件失败: {error:#}");
            crate::tr!("无法读取此电脑已安装的软件。")
        },
    )?;
    Ok(classify(categories, &names))
}

fn classify(categories: &[SoftwareCategory], names: &[String]) -> Inventory {
    use super::native_software_detection::{default_packages_for_installed_names, Aliases};
    let packages =
        default_packages_for_installed_names(categories, names).unwrap_or_else(|error| {
            log::warn!("[SOFTWARE] 目录里的软件不能自动安装: {error:#}");
            Vec::new()
        });
    // 会自动装回来的，不用再提醒
    let covered: Vec<Aliases> = categories
        .iter()
        .flat_map(|category| category.items.iter())
        .filter(|software| packages.iter().any(|package| package.id == software.id))
        .map(Aliases::of)
        .collect();
    let mut others: Vec<String> = names
        .iter()
        .map(|name| name.trim().to_owned())
        .filter(|name| {
            let lower = name.to_lowercase();
            !name.is_empty()
                && !SKIPPED.iter().any(|word| lower.contains(word))
                && !covered.iter().any(|aliases| aliases.fit(name, ""))
        })
        .collect();
    others.sort_by_key(|name| name.to_lowercase());
    others.dedup();
    Inventory { packages, others }
}

impl Inventory {
    /// 放到新桌面上的清单
    pub fn list(&self) -> String {
        let mut text = crate::tr!(
            "重装前已安装的软件（{}）",
            crate::utils::local_time::now().format("%Y-%m-%d")
        );
        let mut group = |title: String, names: &mut dyn Iterator<Item = &str>| {
            let names: Vec<&str> = names.collect();
            if !names.is_empty() {
                text.push_str(&format!("\n\n{title}\n  {}", names.join("\n  ")));
            }
        };
        group(
            crate::tr!("将自动重新安装："),
            &mut self.packages.iter().map(|package| package.name.as_str()),
        );
        group(
            crate::tr!("需要手动重新安装："),
            &mut self.others.iter().map(String::as_str),
        );
        text.push('\n');
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_are_left_out_of_the_list() {
        let names = [
            "Contoso Editor",
            "Microsoft Visual C++ 2022 Redistributable (x64)",
            "NVIDIA Graphics Driver 560.1",
            "contoso editor",
            "Another App",
        ]
        .map(str::to_owned);
        let found = classify(&[], &names);
        assert!(found.packages.is_empty());
        assert_eq!(found.others.len(), 3, "{:?}", found.others);
        assert_eq!(found.others[0], "Another App");
        let list = found.list();
        assert!(list.contains("Contoso Editor") && !list.contains("Redistributable"));
        // 一个都没有时只有标题
        assert_eq!(Inventory::default().list().lines().count(), 1);
    }

    #[test]
    fn an_empty_catalogue_is_explained() {
        assert!(read(&[]).is_err());
    }
}
