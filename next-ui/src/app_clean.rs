// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱 - 清理 C 盘。
//!
//! 打开就开始扫描；推荐的项目已经勾好，点一次“清理”就能用。会丢东西或改变系统设置的项目不默认勾选，
//! 并且写明后果。下面还有大文件列表和几个 Windows 自带的设置入口。
use super::*;

type ScanSlot = Slot<Result<CleanScan, String>>;
type FilesSlot = Slot<Result<Vec<LargeFile>, String>>;
type RecycledSlot = Slot<(PathBuf, Result<(), String>)>;

#[derive(Default)]
pub(super) struct CleanState {
    scan: Option<Result<CleanScan, String>>,
    scan_slot: ScanSlot,
    scanning: bool,
    /// 勾选的项目
    checked: Vec<String>,
    /// 大文件：None = 还没找过
    files: Option<Result<Vec<LargeFile>, String>>,
    files_slot: FilesSlot,
    finding: bool,
    /// 等待确认移到回收站的文件
    recycle: Option<LargeFile>,
    recycle_open: bool,
    recycled: RecycledSlot,
    confirm_open: bool,
    /// 清理完成后重新扫描
    rescan: bool,
    job: Option<JobHandle>,
}

pub(super) fn open(ui: &mut Ui, s: &mut S) {
    // 上一次的清理还在进行：接着显示
    if s.tools
        .clean
        .job
        .as_ref()
        .is_some_and(|job| !job.finished())
    {
        return;
    }
    s.tools.clean = CleanState::default();
    scan(ui, s);
}

/// 清理还在进行：不能离开、不能关闭
pub(super) fn busy(s: &S) -> bool {
    s.tools
        .clean
        .job
        .as_ref()
        .is_some_and(|job| !job.finished())
}

fn scan(ui: &mut Ui, s: &mut S) {
    if s.tools.clean.scanning {
        return;
    }
    s.tools.clean.scanning = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.clean.scan_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.clean_scan();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

fn find_files(ui: &mut Ui, s: &mut S) {
    if s.tools.clean.finding {
        return;
    }
    s.tools.clean.finding = true;
    let (be, slot, proxy) = (s.be.clone(), s.tools.clean.files_slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.large_files();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

fn poll(ui: &mut Ui, s: &mut S) {
    let scanned = lock(&s.tools.clean.scan_slot).take();
    if let Some(r) = scanned {
        let state = &mut s.tools.clean;
        state.scanning = false;
        if let Ok(scan) = &r {
            // 第一次按推荐勾选；重新扫描后保留用户的选择
            if state.scan.is_none() {
                state.checked = scan
                    .items
                    .iter()
                    .filter(|i| i.recommended)
                    .map(|i| i.key.clone())
                    .collect();
            }
        }
        state.scan = Some(r);
    }
    let found = lock(&s.tools.clean.files_slot).take();
    if let Some(r) = found {
        s.tools.clean.finding = false;
        s.tools.clean.files = Some(r);
    }
    let recycled = lock(&s.tools.clean.recycled).take();
    if let Some((path, result)) = recycled {
        match result {
            Ok(()) => {
                if let Some(Ok(files)) = s.tools.clean.files.as_mut() {
                    files.retain(|f| f.path != path);
                }
                ui.toast(&t!("已移动到回收站"), "", Severity::Success);
            }
            Err(e) => ui.toast(&t!("无法移动到回收站"), &e, Severity::Error),
        }
    }
    if s.tools.clean.rescan && !busy(s) {
        s.tools.clean.rescan = false;
        scan(ui, s);
    }
}

/// 在后台线程里移：回收站放不下时系统会弹窗问，不能占着界面线程
fn move_to_bin(ui: &mut Ui, s: &mut S, path: PathBuf) {
    let (be, slot, proxy) = (s.be.clone(), s.tools.clean.recycled.clone(), ui.proxy());
    std::thread::spawn(move || {
        let result = be.recycle_file(&path);
        *lock(&slot) = Some((path, result));
        proxy.refresh();
    });
}

pub(super) fn page(ui: &mut Ui, s: &mut S, locked: bool) {
    poll(ui, s);
    // 进度与结果
    let mut dismiss = false;
    if let Some(job) = &s.tools.clean.job {
        match jobs::show(ui, &t!("清理 C 盘"), job, &mut s.tools.table) {
            JobAction::Dismiss => dismiss = true,
            JobAction::Restart => s.be.restart(),
            JobAction::Copy | JobAction::None => {}
        }
    }
    if dismiss {
        s.tools.clean.job = None;
        ui.rebuild();
    }
    let running = busy(s);
    if running {
        return;
    }
    let scan_result = match &s.tools.clean.scan {
        None => {
            crate::controls_ext::loading_state(
                ui,
                &t!("正在扫描可清理的项目"),
                &t!("通常需要几秒钟，文件较多时耗时更长。"),
            );
            return;
        }
        Some(Err(e)) => {
            let detail = e.clone();
            crate::controls_ext::empty_state(ui, '\u{E7BA}', &t!("无法完成扫描"), &detail);
            if ui.center(|ui| ui.button(&t!("重试")).clicked()) {
                s.tools.clean.scan = None;
                scan(ui, s);
                ui.rebuild();
            }
            return;
        }
        Some(Ok(scan)) => scan.clone(),
    };
    summary(ui, s, &scan_result, locked);
    for (index, name) in scan_result.groups.iter().enumerate() {
        let items: Vec<&CleanItem> = scan_result
            .items
            .iter()
            .filter(|i| i.group == index)
            .collect();
        if !items.is_empty() {
            ui.keyed(index, |ui| group(ui, s, name, &items));
        }
    }
    large_files(ui, s);
    system_pages(ui, s);
    dialogs(ui, s, &scan_result);
}

/// 勾选的项目能腾出多少；`true` = 其中有的大小要做完才知道
fn selected_bytes(scan: &CleanScan, checked: &[String]) -> (u64, bool) {
    let mut total = 0;
    let mut unknown = false;
    for item in scan.items.iter().filter(|i| checked.contains(&i.key)) {
        match item.bytes {
            Some(bytes) => total += bytes,
            None => unknown = true,
        }
    }
    (total, unknown)
}

/// 顶部：现在的空间、清理后的空间、“清理”按钮
fn summary(ui: &mut Ui, s: &mut S, scan: &CleanScan, locked: bool) {
    let (bytes, unknown) = selected_bytes(scan, &s.tools.clean.checked);
    let any = !s.tools.clean.checked.is_empty();
    let mut clean = false;
    let mut again = false;
    ui.card(|ui| {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.column_gap(4.0, |ui| {
                ui.subtitle(&if bytes > 0 || !any {
                    t!("可释放 {}", i18n::format_bytes(bytes))
                } else {
                    t!("清理完成后显示释放的空间")
                });
                let after = (scan.free + bytes).min(scan.total);
                let mut line = t!(
                    "{} 剩余 {}，清理后约为 {}，共 {}。",
                    scan.drive,
                    i18n::format_bytes(scan.free),
                    i18n::format_bytes(after),
                    i18n::format_bytes(scan.total)
                );
                if unknown && bytes > 0 {
                    line.push_str(&t!("部分项目完成后才能得知大小。"));
                }
                ui.hint(&line);
            });
            ui.row(|ui| {
                again = ui
                    .button(&if s.tools.clean.scanning {
                        t!("正在扫描")
                    } else {
                        t!("重新扫描")
                    })
                    .enabled(!s.tools.clean.scanning && !locked)
                    .clicked();
                clean = ui
                    .primary(&t!("清理"))
                    .enabled(any && !locked && !s.tools.clean.scanning)
                    .clicked();
            });
        });
        if scan.total > 0 {
            let used = scan.total.saturating_sub(scan.free);
            ui.progress(Some(used as f64 / scan.total as f64));
        }
    });
    if again {
        scan_again(ui, s);
    }
    if clean {
        // 勾了有后果的项目：先说清楚
        let risky = scan
            .items
            .iter()
            .any(|i| !i.warning.is_empty() && s.tools.clean.checked.contains(&i.key));
        if risky {
            s.tools.clean.confirm_open = true;
            ui.rebuild();
        } else {
            start(ui, s);
        }
    }
}

fn scan_again(ui: &mut Ui, s: &mut S) {
    scan(ui, s);
    ui.rebuild();
}

fn start(ui: &mut Ui, s: &mut S) {
    let keys = s.tools.clean.checked.clone();
    match s.be.clean_start(&keys) {
        Ok(job) => {
            s.tools.clean.job = Some(JobHandle::spawn(job, ui.proxy()));
            s.tools.clean.rescan = true;
            // 大文件列表可能已经变了
            s.tools.clean.files = None;
            ui.rebuild();
        }
        Err(e) => ui.toast(&t!("无法开始清理"), &e, Severity::Error),
    }
}

/// 一组项目，标题右边可以全选
fn group(ui: &mut Ui, s: &mut S, name: &str, items: &[&CleanItem]) {
    let checked = &mut s.tools.clean.checked;
    let count = items.iter().filter(|i| checked.contains(&i.key)).count();
    let total: u64 = items.iter().filter_map(|i| i.bytes).sum();
    ui.section(name, |ui| {
        ui.card(|ui| {
            let mut all = match count {
                0 => Some(false),
                n if n == items.len() => Some(true),
                _ => None,
            };
            let label = if total > 0 {
                t!("全选，共 {}", i18n::format_bytes(total))
            } else {
                t!("全选")
            };
            if ui.checkbox3(&mut all, &label).changed() {
                let on = all == Some(true);
                for item in items {
                    checked.retain(|k| *k != item.key);
                    if on {
                        checked.push(item.key.clone());
                    }
                }
                ui.rebuild();
            }
            for item in items {
                ui.separator();
                ui.keyed(&item.key, |ui| row(ui, checked, item));
            }
        });
    });
}

fn row(ui: &mut Ui, checked: &mut Vec<String>, item: &CleanItem) {
    ui.grid(&[Col::Auto, Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
        let mut on = checked.contains(&item.key);
        if ui.checkbox(&mut on, "").tooltip(&item.title).changed() {
            checked.retain(|k| *k != item.key);
            if on {
                checked.push(item.key.clone());
            }
            ui.rebuild();
        }
        crate::controls_ext::icon(ui, item.icon);
        ui.column_gap(2.0, |ui| {
            ui.text(&item.title);
            ui.caption(&item.detail);
            if !item.warning.is_empty() {
                let color = if ui.is_dark() { 0xFFFCE100 } else { 0xFF9D5D00 };
                ui.colored(&item.warning, color);
            }
        });
        ui.label(&match item.bytes {
            Some(bytes) => i18n::format_bytes(bytes),
            None => t!("完成后显示"),
        });
    });
}

/// 占用空间大的文件
fn large_files(ui: &mut Ui, s: &mut S) {
    let mut find = false;
    let mut reveal = None;
    let mut recycle = None;
    ui.section(&t!("大文件"), |ui| {
        ui.card(|ui| {
            ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
                ui.hint(&t!("查找 C 盘中超过 200 MB 的文件，由你决定是否删除。"));
                find = ui
                    .button(&if s.tools.clean.finding {
                        t!("正在查找")
                    } else if s.tools.clean.files.is_some() {
                        t!("重新查找")
                    } else {
                        t!("开始查找")
                    })
                    .enabled(!s.tools.clean.finding)
                    .clicked();
            });
            if s.tools.clean.finding {
                ui.progress(None);
            }
            match &s.tools.clean.files {
                None => {}
                Some(Err(e)) => {
                    ui.infobar(&t!("无法查找大文件"), e, Severity::Error);
                }
                Some(Ok(files)) if files.is_empty() => {
                    ui.text(&t!("未找到超过 200 MB 的文件。"));
                }
                Some(Ok(files)) => {
                    for file in files {
                        ui.separator();
                        ui.keyed(&file.path, |ui| {
                            ui.grid(&[Col::Star(1.0), Col::Auto, Col::Auto], |ui| {
                                ui.column_gap(2.0, |ui| {
                                    let name = file
                                        .path
                                        .file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    ui.text(&name);
                                    let folder = file
                                        .path
                                        .parent()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_default();
                                    ui.caption(&format!("{folder} · {}", file.date));
                                });
                                ui.label(&i18n::format_bytes(file.bytes));
                                ui.row(|ui| {
                                    if ui
                                        .icon_button('\u{E838}')
                                        .tooltip(&t!("打开文件所在的文件夹"))
                                        .clicked()
                                    {
                                        reveal = Some(file.path.clone());
                                    }
                                    if ui
                                        .icon_button('\u{E74D}')
                                        .tooltip(&t!("移动到回收站"))
                                        .clicked()
                                    {
                                        recycle = Some(file.clone());
                                    }
                                });
                            });
                        });
                    }
                }
            }
        });
    });
    if find {
        find_files(ui, s);
        ui.rebuild();
    }
    if let Some(path) = reveal {
        s.be.reveal(&path);
    }
    if recycle.is_some() {
        s.tools.clean.recycle = recycle;
        s.tools.clean.recycle_open = true;
        ui.rebuild();
    }
}

/// Windows 自己的入口：卸载软件、存储感知、虚拟内存
fn system_pages(ui: &mut Ui, s: &mut S) {
    let pages = [
        (
            SystemPage::Apps,
            '\u{E71D}',
            t!("卸载不需要的软件"),
            t!("软件和游戏通常占用空间最多"),
        ),
        (
            SystemPage::Storage,
            '\u{EDA2}',
            t!("存储感知"),
            t!("由 Windows 定期自动清理"),
        ),
        (
            SystemPage::VirtualMemory,
            '\u{E950}',
            t!("移动虚拟内存"),
            t!("将虚拟内存文件移动到其他磁盘"),
        ),
    ];
    let mut open = None;
    ui.section(&t!("其他方法"), |ui| {
        ui.card(|ui| {
            for (index, (page, icon, title, detail)) in pages.iter().enumerate() {
                if index > 0 {
                    ui.separator();
                }
                ui.keyed(index, |ui| {
                    ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                        crate::controls_ext::icon(ui, *icon);
                        ui.column_gap(2.0, |ui| {
                            ui.text(title);
                            ui.caption(detail);
                        });
                        if ui.button(&t!("打开")).clicked() {
                            open = Some(*page);
                        }
                    });
                });
            }
        });
    });
    if let Some(page) = open {
        s.be.open_system_page(page);
    }
}

fn dialogs(ui: &mut Ui, s: &mut S, scan: &CleanScan) {
    if s.tools.clean.confirm_open {
        let lines: Vec<String> = scan
            .items
            .iter()
            .filter(|i| !i.warning.is_empty() && s.tools.clean.checked.contains(&i.key))
            .map(|i| t!("{}：{}。", i.title, i.warning))
            .collect();
        let r = ui.dialog(
            &mut s.tools.clean.confirm_open,
            &t!("确认清理"),
            &lines.join("\n"),
            &t!("清理"),
            "",
            &t!("取消"),
        );
        if r == Some(0) {
            start(ui, s);
        }
    }
    if s.tools.clean.recycle_open {
        let Some(file) = s.tools.clean.recycle.clone() else {
            s.tools.clean.recycle_open = false;
            return;
        };
        let r = ui.dialog(
            &mut s.tools.clean.recycle_open,
            &t!("移动到回收站"),
            &t!(
                "{}（{}）\n如果软件仍需要此文件，移动后可能无法运行。清空回收站后才会释放空间。",
                file.path.display(),
                i18n::format_bytes(file.bytes)
            ),
            &t!("移动到回收站"),
            "",
            &t!("取消"),
        );
        if r == Some(0) {
            move_to_bin(ui, s, file.path);
            s.tools.clean.recycle = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_sizes_are_not_counted_as_zero_silently() {
        let item = |key: &str, bytes: Option<u64>| CleanItem {
            key: key.into(),
            bytes,
            ..CleanItem::default()
        };
        let scan = CleanScan {
            items: vec![item("a", Some(10)), item("b", None), item("c", Some(5))],
            ..CleanScan::default()
        };
        let keys = |list: &[&str]| list.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert_eq!(selected_bytes(&scan, &keys(&["a", "c"])), (15, false));
        assert_eq!(selected_bytes(&scan, &keys(&["a", "b"])), (10, true));
        assert_eq!(selected_bytes(&scan, &[]), (0, false));
    }
}
