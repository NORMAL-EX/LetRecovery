// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在线下载：系统镜像与软件都是卡片，用选择夹（`Ui::tab_view`）切换。
//!
//! - 系统镜像：“安装”边下载边进入安装页设置；“下载”只保存文件；
//! - 软件：上面一排分类按钮（`controls_ext::choices`），下面是卡片，可以搜索。能静默安装的可以直接“安装”，安装位置在上方统一设置，也可以在
//!   卡片的“更多”里单独指定（issue #29）；装过的软件更新时沿用原来的位置；
//! - 软件卡片的主按钮看本机的情况（[`main_button`]）：没装的是“安装”，目录里有新版的是“升级”，已经是最新的是红色的“卸载”。
//!
//! 点了以后的进度和结果都在右下角的任务列表里（[`tasks`]），这一页可以接着点别的。
use super::*;
use crate::item_icon::{self, Face, IconStore, ItemIcon};
use fluent::app::flyout::MenuItem;
use fluent::app::TabItem;
use std::collections::HashMap;

/// 停在这一页时隔多久静默重读一次装着的软件（秒）：在别处装上、卸掉的会自己更新
const RELOAD: f64 = 30.0;
/// 一张卡片至少这么宽，窗口更宽时一行多放几张
const CARD: f32 = 320.0;

/// 后台读到的：本机装着目录里的哪些软件
pub(super) type PresentSlot = Arc<Mutex<Option<Vec<(ItemRef, Installed)>>>>;

/// 选文件夹是为了什么
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PickFor {
    /// 下载位置
    Downloads,
    /// 软件的默认安装位置
    Root,
    Item(ItemRef),
}

#[derive(Default)]
pub(super) struct DownloadsState {
    filter: String,
    picking: bool,
    #[allow(clippy::type_complexity)]
    picked: Arc<Mutex<Option<(PickFor, Option<PathBuf>)>>>,
    /// 图标，以及它们属于哪一次加载的目录
    icons: IconStore,
    icons_of: usize,
    /// 本机装着的
    present: HashMap<ItemRef, Installed>,
    present_slot: PresentSlot,
    present_loading: bool,
    present_next: f64,
    /// 读的时候，任务结束了几个、卸载走完了几步；变了就要重读
    present_seen: (u64, u64),
}

impl DownloadsState {
    pub(super) fn present_slot(&self) -> PresentSlot {
        self.present_slot.clone()
    }

    /// 选文件夹的窗口正开着
    pub(super) fn picking(&self) -> bool {
        self.picking
    }
}

/// 卡片上点了什么
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Install(ItemRef),
    Uninstall(ItemRef),
    Download(ItemRef),
    Location(ItemRef),
    ResetLocation(ItemRef),
}

/// 正在下载系统镜像（或只下载不安装的文件）：同时只下载一个
fn occupied(s: &S) -> bool {
    s.dl_task.is_some()
        && matches!(
            lock(&s.shared.download).as_ref().map(|v| v.phase),
            Some(DlPhase::Running | DlPhase::Verifying)
        )
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    poll_folder(ui, s);
    let state = match &*lock(&s.shared.catalogue) {
        CatState::Loading => None,
        CatState::Ready(c) => Some(Ok(c.clone())),
        CatState::Failed(e) => Some(Err(e.clone())),
    };
    match state {
        None => {
            crate::controls_ext::loading_state(ui, &t!("正在加载在线资源"), "");
        }
        Some(Err(e)) => catalogue_error(ui, s, &e),
        Some(Ok(cat)) => {
            // 目录重新加载过：序号对应的软件可能变了，图标重新取
            let loaded = Arc::as_ptr(&cat) as usize;
            if s.downloads.icons_of != loaded {
                s.downloads.icons_of = loaded;
                s.downloads.icons = IconStore::default();
            }
            catalogue(ui, s, &cat)
        }
    }
}

fn catalogue(ui: &mut Ui, s: &mut S, cat: &Catalogue) {
    let software: usize = cat.software.iter().map(|g| g.rows.len()).sum();
    let mut tabs = vec![TabItem::new(&t!("系统镜像"))
        .icon('\u{E958}')
        .count(cat.systems.len())];
    if software > 0 {
        tabs.push(TabItem::new(&t!("软件")).icon('\u{E71D}').count(software));
    }
    let mut tab = s.dl_tab;
    let busy = occupied(s);
    let pick = ui.tab_view(&mut tab, &tabs, |ui, tab| {
        if tab == 0 {
            systems(ui, s, cat, busy)
        } else {
            software_tab(ui, s, cat, busy)
        }
    });
    s.dl_tab = tab;
    match pick {
        Some(Pick::Install(item @ ItemRef::System(_))) => {
            let name = name_of(cat, item);
            start_download(ui, s, item, name.clone());
            if s.dl_task.is_some() {
                s.install_after_download = true;
                install::load_remote_image(ui, s, item, name);
                if let Some(p) = s.page(PageId::Install) {
                    ui.navigate(p);
                }
            }
        }
        Some(Pick::Install(item)) => {
            if let Some(row) = row_of(cat, item) {
                let face = face_of(ui, s, cat, item, row);
                tasks::add(s, item, row.name.clone(), face);
            }
            ui.rebuild();
        }
        Some(Pick::Uninstall(item)) => {
            if let Some(here) = s.downloads.present.get(&item) {
                let app = here.app.clone();
                uninstall::run(ui, s, app, AppStep::Uninstall);
            }
        }
        Some(Pick::Download(item)) => start_download(ui, s, item, name_of(cat, item)),
        Some(Pick::Location(item)) => pick_folder(ui, s, PickFor::Item(item)),
        Some(Pick::ResetLocation(item)) => {
            if let Err(e) = s.be.set_software_location(item, None) {
                ui.toast(&t!("无法使用此位置"), &e, Severity::Error);
            }
            ui.rebuild();
        }
        None => {}
    }
    uninstall::dialog(ui, s);
}

/// 本机装着哪些：装完、卸完马上重读，平时隔一会儿静默重读
fn poll_present(ui: &mut Ui, s: &mut S) {
    let seen = (tasks::ended(s), uninstall::steps(s));
    let now = ui.now();
    let state = &mut s.downloads;
    let found = lock(&state.present_slot).take();
    if let Some(found) = found {
        state.present = found.into_iter().collect();
        state.present_loading = false;
        state.present_next = now + RELOAD;
    }
    if state.present_loading {
        return;
    }
    let changed = state.present_seen != seen;
    if changed || crate::controls_ext::due(ui, &mut state.present_next, false, RELOAD) {
        state.present_seen = seen;
        state.present_loading = true;
        let (be, slot, proxy) = (s.be.clone(), state.present_slot.clone(), ui.proxy());
        std::thread::spawn(move || {
            let found = be.software_present();
            *lock(&slot) = Some(found);
            proxy.refresh();
        });
    }
}

fn row_of(cat: &Catalogue, item: ItemRef) -> Option<&CatalogueRow> {
    match item {
        ItemRef::System(i) => cat.systems.get(i),
        ItemRef::Software { group, index } => cat.software.get(group)?.rows.get(index),
    }
}

fn name_of(cat: &Catalogue, item: ItemRef) -> String {
    row_of(cat, item)
        .map(|r| r.name.clone())
        .unwrap_or_default()
}

/// 系统镜像卡片
fn systems(ui: &mut Ui, s: &mut S, cat: &Catalogue, busy: bool) -> Option<Pick> {
    if cat.systems.is_empty() {
        empty_state(ui, '\u{E958}', &t!("暂无数据"), "");
        return None;
    }
    let place = s.be.download_place();
    location_row(ui, s, &t!("下载位置"), &place, PickFor::Downloads);
    let mut pick = None;
    ui.tiles(CARD, 3, |ui| {
        for (i, row) in cat.systems.iter().enumerate() {
            ui.keyed(i, |ui| {
                ui.card_bottom(|ui| {
                    ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                        icon(ui, s, cat, ItemRef::System(i), row);
                        ui.column_gap(4.0, |ui| {
                            ui.strong(&row.name);
                            meta(ui, &[&row.detail, &row.size, &row.date]);
                        });
                    });
                    ui.right(|ui| {
                        let item = ItemRef::System(i);
                        if ui.button(&t!("下载")).enabled(!busy).clicked() {
                            pick = Some(Pick::Download(item));
                        }
                        if ui.primary(&t!("安装")).enabled(!busy).clicked() {
                            pick = Some(Pick::Install(item));
                        }
                    });
                });
            });
        }
    });
    pick
}

fn software_tab(ui: &mut Ui, s: &mut S, cat: &Catalogue, busy: bool) -> Option<Pick> {
    poll_present(ui, s);
    let place = s.be.software_place();
    location_row(ui, s, &t!("安装位置"), &place, PickFor::Root);
    ui.input(&mut s.downloads.filter)
        .placeholder(&t!("搜索软件"))
        .fill();
    let filter = s.downloads.filter.trim().to_lowercase();
    if !filter.is_empty() {
        // 搜索时不分类
        let found: Vec<ItemRef> = cat
            .software
            .iter()
            .enumerate()
            .flat_map(|(group, g)| {
                g.rows
                    .iter()
                    .enumerate()
                    .map(move |(index, row)| (ItemRef::Software { group, index }, row))
            })
            .filter(|(_, row)| matches_filter(row, &filter))
            .map(|(item, _)| item)
            .collect();
        if found.is_empty() {
            empty_state(
                ui,
                '\u{E721}',
                &t!("未找到结果"),
                &t!("请更换关键词后重试。"),
            );
            return None;
        }
        return cards(ui, s, cat, &found, busy);
    }
    s.dl_group = s.dl_group.min(cat.software.len().saturating_sub(1));
    let items = |group: usize| -> Vec<ItemRef> {
        let count = cat.software.get(group).map_or(0, |g| g.rows.len());
        (0..count)
            .map(|index| ItemRef::Software { group, index })
            .collect()
    };
    if cat.software.len() < 2 {
        return cards(ui, s, cat, &items(0), busy);
    }
    let names: Vec<String> = cat.software.iter().map(|g| g.name.clone()).collect();
    if crate::controls_ext::choices(ui, &mut s.dl_group, &names) {
        ui.rebuild();
    }
    cards(ui, s, cat, &items(s.dl_group), busy)
}

fn matches_filter(row: &CatalogueRow, filter: &str) -> bool {
    row.name.to_lowercase().contains(filter) || row.description.to_lowercase().contains(filter)
}

/// 软件卡片
fn cards(ui: &mut Ui, s: &S, cat: &Catalogue, items: &[ItemRef], busy: bool) -> Option<Pick> {
    if items.is_empty() {
        empty_state(ui, '\u{E71D}', &t!("暂无数据"), "");
        return None;
    }
    let mut pick = None;
    ui.tiles(CARD, 3, |ui| {
        for item in items.iter().copied() {
            let Some(row) = row_of(cat, item) else {
                continue;
            };
            ui.keyed(item, |ui| {
                ui.card_bottom(|ui| {
                    ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                        icon(ui, s, cat, item, row);
                        ui.column_gap(4.0, |ui| {
                            ui.strong(&row.name);
                            meta(ui, &[&row.detail, &row.size, &row.date]);
                        });
                    });
                    if !row.description.is_empty() {
                        ui.hint(&short(&row.description, 60));
                    }
                    if let Some(p) = software_actions(ui, s, row, item, busy) {
                        pick = Some(p);
                    }
                });
            });
        }
    });
    pick
}

/// 卡片上最主要的按钮
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Main {
    Install,
    Upgrade,
    /// 已经是最新的
    Uninstall,
    /// 装着、是最新的，但不让卸载（Microsoft Edge）
    Kept,
    /// 不知道怎么装，只能下载
    Download,
}

fn main_button(installable: bool, here: Option<&Installed>) -> Main {
    match here {
        Some(here) if !here.outdated && here.app.can_uninstall => Main::Uninstall,
        Some(here) if !here.outdated => Main::Kept,
        _ if !installable => Main::Download,
        Some(_) => Main::Upgrade,
        None => Main::Install,
    }
}

/// “更多”里依次是什么
fn more(main: Main, installable: bool, here: Option<&Installed>, item: ItemRef) -> Vec<Pick> {
    let removable = here.is_some_and(|here| here.app.can_uninstall);
    let uninstall = removable.then_some(Pick::Uninstall(item));
    match main {
        Main::Uninstall | Main::Kept if installable => {
            vec![Pick::Install(item), Pick::Download(item)]
        }
        Main::Uninstall | Main::Kept => vec![Pick::Download(item)],
        // 和主按钮是同一件事，不用再列一遍
        Main::Download => uninstall.into_iter().collect(),
        Main::Install | Main::Upgrade => uninstall
            .into_iter()
            .chain([
                Pick::Download(item),
                Pick::Location(item),
                Pick::ResetLocation(item),
            ])
            .collect(),
    }
}

fn software_actions(
    ui: &mut Ui,
    s: &S,
    row: &CatalogueRow,
    item: ItemRef,
    busy: bool,
) -> Option<Pick> {
    let mut pick = None;
    let here = s.downloads.present.get(&item);
    let main = main_button(row.installable, here);
    let place = tasks::place(s, item);
    let location = s.be.software_location(item);
    // 说明放在按钮左边，不多占一行，并排的卡片才不会高矮不齐
    ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
        ui.column_gap(0.0, |ui| notes(ui, row, main, here, &location));
        ui.row(|ui| pick = buttons(ui, row, item, main, here, place, &location, busy));
    });
    pick
}

/// 装着哪一版、装的时候会怎样
fn notes(
    ui: &mut Ui,
    row: &CatalogueRow,
    main: Main,
    here: Option<&Installed>,
    location: &SoftwareLocation,
) {
    // “已安装”按钮自己已经说了
    if let Some(here) = here.filter(|here| main != Main::Kept || !here.app.version.is_empty()) {
        let line = ui.caption(&if here.app.version.is_empty() {
            t!("已安装")
        } else {
            t!("已安装 {}", here.app.version)
        });
        if let Some(folder) = location.directory.as_ref().filter(|_| location.installed) {
            line.tooltip(&folder.display().to_string());
        }
    }
    if matches!(main, Main::Install | Main::Upgrade) {
        if row.attended {
            // 厂商不支持静默安装：先说清楚，免得窗口弹出来时吓一跳
            ui.caption(&t!("安装时会弹出它的窗口，并自动完成"));
        } else if let Some(directory) = location.directory.as_ref().filter(|_| !location.installed)
        {
            ui.caption(&t!("安装到 {}", directory.display().to_string()));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn buttons(
    ui: &mut Ui,
    row: &CatalogueRow,
    item: ItemRef,
    main: Main,
    here: Option<&Installed>,
    place: Option<tasks::Place>,
    location: &SoftwareLocation,
    busy: bool,
) -> Option<Pick> {
    let mut pick = None;
    let picks = more(main, row.installable, here, item);
    if !picks.is_empty() {
        let items: Vec<MenuItem> = picks
            .iter()
            .map(|pick| match pick {
                Pick::Install(_) => MenuItem::new(&t!("重新安装"))
                    .icon('\u{E72C}')
                    .enabled(place.is_none()),
                Pick::Uninstall(_) => MenuItem::new(&t!("卸载"))
                    .icon('\u{E74D}')
                    .enabled(place.is_none()),
                Pick::Download(_) => MenuItem::new(&t!("仅下载")).icon('\u{E896}').enabled(!busy),
                Pick::Location(_) => MenuItem::new(&t!("更改安装位置"))
                    .icon('\u{E8B7}')
                    .enabled(!row.attended),
                Pick::ResetLocation(_) => MenuItem::new(&t!("恢复默认位置"))
                    .icon('\u{E7A7}')
                    .enabled(location.custom),
            })
            .collect();
        let chosen = ui.dropdown_button(&t!("更多"), &items).chosen();
        pick = chosen.and_then(|at| picks.get(at).copied());
    }
    // 正在装、排着队的：不管原来是哪个按钮，都说现在在做什么
    let doing = place.map(|place| match place {
        tasks::Place::Waiting => t!("等待中"),
        tasks::Place::Running => t!("正在安装"),
    });
    if let Some(text) = doing {
        ui.primary(&text).enabled(false);
        return pick;
    }
    let (clicked, what) = match main {
        Main::Install => (ui.primary(&t!("安装")).clicked(), Pick::Install(item)),
        Main::Upgrade => (ui.primary(&t!("升级")).clicked(), Pick::Install(item)),
        Main::Uninstall => (ui.danger(&t!("卸载")).clicked(), Pick::Uninstall(item)),
        Main::Kept => {
            ui.button(&t!("已安装")).enabled(false);
            return pick;
        }
        Main::Download => (
            ui.primary(&t!("下载")).enabled(!busy).clicked(),
            Pick::Download(item),
        ),
    };
    if clicked {
        pick = Some(what);
    }
    pick
}

/// 现在用的路径与更改它的按钮；自动选的原因放在提示里，鼠标停在路径上才显示
fn location_row(ui: &mut Ui, s: &mut S, title: &str, place: &SmartPlace, target: PickFor) {
    let mut change = false;
    let mut reset = false;
    ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
        ui.label(title);
        let path = ui.text(&place_text(place));
        if !place.note.is_empty() {
            path.tooltip(&place.note);
        }
        ui.row(|ui| {
            if !place.automatic {
                reset = ui.button(&t!("自动选择")).clicked();
            }
            change = ui
                .button(&t!("更改"))
                .enabled(!s.downloads.picking)
                .clicked();
        });
    });
    if change {
        pick_folder(ui, s, target);
    }
    if reset {
        apply_folder(ui, s, target, None);
    }
}

/// 用选好的文件夹；None = 恢复自动选择
pub(super) fn apply_folder(
    ui: &mut Ui,
    s: &mut S,
    target: PickFor,
    folder: Option<&std::path::Path>,
) {
    let r = match (target, folder) {
        (PickFor::Downloads, Some(folder)) => {
            s.be.set_download_directory(folder);
            Ok(())
        }
        (PickFor::Downloads, None) => {
            s.be.reset_download_directory();
            Ok(())
        }
        (PickFor::Root, folder) => s.be.set_software_root(folder),
        (PickFor::Item(item), folder) => s.be.set_software_location(item, folder),
    };
    if let Err(e) = r {
        ui.toast(&t!("无法使用此位置"), &e, Severity::Error);
    }
    ui.rebuild();
}

/// 让用户选一个文件夹，选好了由 [`poll_folder`] 收下；设置页也用它。在后台线程里打开：系统的选择窗口自己转消息，
/// 在界面线程上打开的话，界面会在画到一半时又被叫起来
pub(super) fn pick_folder(ui: &mut Ui, s: &mut S, target: PickFor) {
    if s.downloads.picking {
        return;
    }
    s.downloads.picking = true;
    let initial = match target {
        PickFor::Downloads => s.be.download_place().directory,
        PickFor::Root => s.be.software_place().directory,
        PickFor::Item(item) => s.be.software_location(item).directory,
    }
    .unwrap_or_default();
    let (be, slot, proxy) = (s.be.clone(), s.downloads.picked.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.pick_folder(&initial);
        *lock(&slot) = Some((target, r));
        proxy.refresh();
    });
}

pub(super) fn poll_folder(ui: &mut Ui, s: &mut S) {
    let Some((target, folder)) = lock(&s.downloads.picked).take() else {
        return;
    };
    s.downloads.picking = false;
    let Some(folder) = folder else { return };
    apply_folder(ui, s, target, Some(&folder));
}

/// 目录给了图标就用它。没有时系统镜像用 Windows 标志（认不出版本就用显示器），软件用分类的图标
fn face_of(ui: &Ui, s: &S, cat: &Catalogue, item: ItemRef, row: &CatalogueRow) -> Face {
    let picture = if row.icon {
        s.downloads.icons.get(item, &s.be, &ui.proxy())
    } else {
        None
    };
    match (picture, item) {
        (Some(picture), _) => Face::Picture(picture),
        (None, ItemRef::System(_)) => item_icon::system_version(&row.name)
            .or_else(|| item_icon::system_version(&row.detail))
            .map_or(Face::Glyph('\u{E958}'), |version| {
                item_icon::windows_logo(&version).map_or(Face::System(version), Face::Logo)
            }),
        (None, ItemRef::Software { group, .. }) => Face::Glyph(item_icon::category_glyph(
            cat.software.get(group).map_or("", |g| g.kind.as_str()),
        )),
    }
}

fn icon(ui: &mut Ui, s: &S, cat: &Catalogue, item: ItemRef, row: &CatalogueRow) {
    let face = face_of(ui, s, cat, item, row);
    let first = face.clone();
    ui.custom(|| ItemIcon::new(first), |w| w.set(face));
}

/// 一行次要信息，空的不显示
fn meta(ui: &mut Ui, parts: &[&String]) {
    let line = parts
        .iter()
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.trim())
        .collect::<Vec<_>>()
        .join(" · ");
    if !line.is_empty() {
        ui.caption(&line);
    }
}

/// 说明太长时截短，卡片高低不至于差太多
fn short(text: &str, limit: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(limit).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_descriptions_are_cut_at_character_boundaries() {
        assert_eq!(short(" 简介 ", 10), "简介");
        let cut = short(&"字".repeat(80), 60);
        assert_eq!(cut.chars().count(), 61);
        assert!(cut.ends_with('…'));
    }

    /// 没装的安装，旧了的升级，最新的卸载；“更多”里总有另一件能做的事
    #[test]
    fn the_main_button_follows_what_is_installed() {
        let here = |outdated, can_uninstall| Installed {
            app: AppRow {
                can_uninstall,
                ..AppRow::default()
            },
            outdated,
        };
        assert_eq!(main_button(true, None), Main::Install);
        assert_eq!(main_button(false, None), Main::Download);
        let (old, new, fixed) = (here(true, true), here(false, true), here(false, false));
        assert_eq!(main_button(true, Some(&old)), Main::Upgrade);
        assert_eq!(main_button(true, Some(&new)), Main::Uninstall);
        assert_eq!(main_button(true, Some(&fixed)), Main::Kept);
        // 不知道怎么装的，旧了也只能自己下载
        assert_eq!(main_button(false, Some(&old)), Main::Download);
        assert_eq!(main_button(false, Some(&new)), Main::Uninstall);

        let item = ItemRef::Software { group: 0, index: 0 };
        let first = |installable, here: Option<&Installed>| {
            more(main_button(installable, here), installable, here, item)
                .first()
                .copied()
        };
        assert_eq!(first(true, None), Some(Pick::Download(item)));
        assert_eq!(first(true, Some(&old)), Some(Pick::Uninstall(item)));
        assert_eq!(first(true, Some(&new)), Some(Pick::Install(item)));
        assert_eq!(first(true, Some(&fixed)), Some(Pick::Install(item)));
        assert_eq!(first(false, None), None);
        assert_eq!(first(false, Some(&old)), Some(Pick::Uninstall(item)));
    }

    #[test]
    fn search_looks_at_names_and_descriptions() {
        let row = CatalogueRow {
            name: "Everything".into(),
            description: "文件搜索".into(),
            ..CatalogueRow::default()
        };
        assert!(matches_filter(&row, "every"));
        assert!(matches_filter(&row, "搜索"));
        assert!(!matches_filter(&row, "浏览器"));
    }
}
