// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱的“软件列表”：每个软件一张卡片，三个点里是卸载、修改、强制卸载等（过程在 [`uninstall`]）。
use super::super::{lock, uninstall, S};
use super::Slot;
use crate::controls_ext::{due, empty_state, fit_select, loading_state};
use crate::i18n::format_bytes;
use crate::model::*;
use crate::software_card::{software_card, AppIcons, CardText};
use crate::t;
use fluent::prelude::*;
use std::sync::Arc;

/// 停在这一页时隔多久静默重读一次（秒）：在别处装上、卸掉的软件会自己更新
const RELOAD: f64 = 30.0;

#[derive(Default)]
pub(super) struct SoftwareState {
    list: Option<Result<Arc<Vec<AppRow>>, String>>,
    slot: Slot<Result<Vec<AppRow>, String>>,
    loading: bool,
    next: f64,
    /// 读的时候，卸载走完了几步；变了就要重读
    seen: u64,
    icons: AppIcons,
    text: String,
    sort: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Run(AppStep),
    Force,
    Open(AppPlace),
}

pub(super) fn open(ui: &mut Ui, s: &mut S) {
    s.tools.software.text.clear();
    reload(ui, s);
}

fn reload(ui: &mut Ui, s: &mut S) {
    if s.tools.software.loading {
        return;
    }
    s.tools.software.loading = true;
    s.tools.software.seen = uninstall::steps(s);
    let (be, slot, proxy) = (s.be.clone(), s.tools.software.slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let rows = be.installed_apps();
        *lock(&slot) = Some(rows);
        proxy.refresh();
    });
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    let loaded = lock(&s.tools.software.slot).take();
    if let Some(rows) = loaded {
        let state = &mut s.tools.software;
        state.loading = false;
        state.next = ui.now() + RELOAD;
        // 自动重读失败时保留上次的内容
        if rows.is_ok() || state.list.is_none() {
            state.list = Some(rows.map(Arc::new));
        }
    }
    let changed = s.tools.software.seen != uninstall::steps(s);
    let state = &mut s.tools.software;
    if changed || (state.list.is_some() && due(ui, &mut state.next, state.loading, RELOAD)) {
        reload(ui, s);
    }
    let rows = match &s.tools.software.list {
        None => {
            loading_state(ui, &t!("正在读取已安装的软件"), "");
            return;
        }
        Some(Err(error)) => {
            empty_state(ui, '\u{E7BA}', &t!("无法读取此电脑已安装的软件。"), error);
            return;
        }
        Some(Ok(rows)) => rows.clone(),
    };
    let sorts = [t!("按名称排序"), t!("按大小排序"), t!("按安装日期排序")];
    let sorts: Vec<&str> = sorts.iter().map(String::as_str).collect();
    let width = fit_select(ui, &sorts, 180.0);
    ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
        let state = &mut s.tools.software;
        ui.input(&mut state.text)
            .placeholder(&t!("搜索软件名称或发布者"))
            .fill();
        ui.select(&mut state.sort, &sorts).width(width);
    });
    let shown = arrange(&rows, &s.tools.software.text, s.tools.software.sort);
    let bytes: u64 = shown.iter().filter_map(|at| rows[*at].bytes).sum();
    ui.caption(&t!(
        "共 {} 个软件，占用 {}",
        shown.len(),
        format_bytes(bytes)
    ));
    if shown.is_empty() {
        empty_state(
            ui,
            '\u{E721}',
            &t!("未找到结果"),
            &t!("请更换关键词后重试。"),
        );
    }
    let mut chosen = None;
    let (proxy, be) = (ui.proxy(), s.be.clone());
    let icons = s.tools.software.icons.clone();
    ui.column_gap(4.0, |ui| {
        for at in shown {
            let row = &rows[at];
            let actions = actions(row);
            let items = actions.iter().map(|action| item(*action)).collect();
            let picture = icons.get(&row.id, &be, &proxy);
            let picked = ui.keyed(&row.id, |ui| {
                software_card(ui, picture, &describe(row), items)
            });
            if let Some(action) = picked.and_then(|i| actions.get(i).copied().flatten()) {
                chosen = Some((row.clone(), action));
            }
        }
    });
    if let Some((row, action)) = chosen {
        start(ui, s, row, action);
    }
    uninstall::dialog(ui, s);
}

/// 筛选并排序，返回在 `rows` 里的序号
fn arrange(rows: &[AppRow], text: &str, sort: usize) -> Vec<usize> {
    let text = text.trim().to_lowercase();
    let mut shown: Vec<usize> = (0..rows.len())
        .filter(|at| {
            let row = &rows[*at];
            row.name.to_lowercase().contains(&text) || row.publisher.to_lowercase().contains(&text)
        })
        .collect();
    // 原来就是按名称排的；大小、日期从大到小，不知道的在最后
    match sort {
        1 => shown.sort_by_key(|at| std::cmp::Reverse(rows[*at].bytes)),
        2 => shown.sort_by_key(|at| std::cmp::Reverse(rows[*at].day)),
        _ => {}
    }
    shown
}

fn describe(row: &AppRow) -> CardText {
    let parts = [&row.version, &row.publisher, &row.date];
    let parts: Vec<&str> = parts
        .into_iter()
        .map(|part| part.as_str())
        .filter(|part| !part.is_empty())
        .collect();
    CardText {
        name: row.name.clone(),
        detail: parts.join("  |  "),
        size: row.bytes.map(format_bytes).unwrap_or_default(),
    }
}

/// 菜单里依次是什么；None 是分隔线
fn actions(row: &AppRow) -> Vec<Option<Action>> {
    let mut out = Vec::new();
    if row.can_uninstall {
        out.push(Some(Action::Run(AppStep::Uninstall)));
    }
    if row.can_modify {
        out.push(Some(Action::Run(AppStep::Modify)));
    }
    out.extend([Some(Action::Force), None]);
    if row.has_folder {
        out.push(Some(Action::Open(AppPlace::Folder)));
    }
    out.push(Some(Action::Open(AppPlace::Registry)));
    if row.has_link {
        out.push(Some(Action::Open(AppPlace::Website)));
    }
    out.push(Some(Action::Open(AppPlace::Search)));
    out
}

fn item(action: Option<Action>) -> MenuItem {
    let Some(action) = action else {
        return MenuItem::separator();
    };
    let (text, icon) = match action {
        Action::Run(AppStep::Uninstall) => (t!("卸载"), '\u{E74D}'),
        Action::Run(AppStep::Modify) => (t!("修改"), '\u{E70F}'),
        Action::Force => (t!("强制卸载"), '\u{E75C}'),
        Action::Open(AppPlace::Folder) => (t!("打开安装文件夹"), '\u{E838}'),
        Action::Open(AppPlace::Registry) => (t!("打开注册表位置"), '\u{E943}'),
        Action::Open(AppPlace::Website) => (t!("访问官方网站"), '\u{E774}'),
        Action::Open(AppPlace::Search) => (t!("在网上搜索"), '\u{E721}'),
    };
    MenuItem::new(&text).icon(icon)
}

fn start(ui: &mut Ui, s: &mut S, app: AppRow, action: Action) {
    match action {
        Action::Open(place) => {
            if let Err(error) = s.be.app_open(&app.id, place) {
                ui.toast(&t!("无法打开"), &error, Severity::Error);
            }
            ui.rebuild();
        }
        Action::Run(step) => uninstall::run(ui, s, app, step),
        Action::Force => uninstall::force(ui, s, app),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, bytes: Option<u64>, day: u32) -> AppRow {
        AppRow {
            name: name.into(),
            publisher: "Contoso".into(),
            bytes,
            day,
            can_uninstall: true,
            ..AppRow::default()
        }
    }

    #[test]
    fn the_list_is_filtered_and_sorted() {
        let rows = [
            app("A", Some(5), 20_260_101),
            app("B", None, 0),
            app("C", Some(9), 20_261_231),
        ];
        assert_eq!(arrange(&rows, "", 0), [0, 1, 2]);
        // 不知道大小、日期的排在最后
        assert_eq!(arrange(&rows, "", 1), [2, 0, 1]);
        assert_eq!(arrange(&rows, "", 2), [2, 0, 1]);
        assert_eq!(arrange(&rows, " b ", 0), [1]);
        assert_eq!(arrange(&rows, "contoso", 0).len(), 3);
        assert!(arrange(&rows, "zzz", 0).is_empty());
    }

    #[test]
    fn the_menu_only_offers_what_works() {
        let mut row = app("A", None, 0);
        let first = actions(&row);
        assert_eq!(first[0], Some(Action::Run(AppStep::Uninstall)));
        assert!(!first.contains(&Some(Action::Run(AppStep::Modify))));
        // 没有卸载程序的软件仍可以强制卸载
        row.can_uninstall = false;
        assert_eq!(actions(&row)[0], Some(Action::Force));
        row.can_modify = true;
        row.has_folder = true;
        assert!(actions(&row).contains(&Some(Action::Open(AppPlace::Folder))));
    }

    #[test]
    fn details_skip_what_is_unknown() {
        let row = AppRow {
            version: "1.0".into(),
            date: "2026-12-01".into(),
            ..AppRow::default()
        };
        assert_eq!(describe(&row).detail, "1.0  |  2026-12-01");
        assert_eq!(describe(&AppRow::default()).detail, "");
    }
}
