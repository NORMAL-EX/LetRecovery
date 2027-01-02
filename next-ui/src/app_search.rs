// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 工具箱：查找文件。输入名称就立即列出结果，不用等逐个文件夹翻找。
//!
//! 索引由后端建立（`lr_core::file_index`）；这里在用户停下来的一瞬间开始查找，继续输入时上一次查找立即作废。
use super::*;
use crate::controls_ext::{fit_select, FitRows};
use std::sync::atomic::{AtomicBool, Ordering};

/// 停止输入多久后开始查找（秒）
const DELAY: f64 = 0.12;

/// 查找条件：文字、类别、索引版本
type Request = (String, FileKind, u64);

#[derive(Default)]
pub(super) struct SearchState {
    text: String,
    kind: usize,
    table: TableState,
    result: SearchResult,
    /// 现在显示的是哪个条件的结果
    shown: Option<Request>,
    /// 正在查找的条件
    running: Option<Request>,
    cancel: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<(Request, SearchResult)>>>,
    /// 等到这个时刻再开始查找
    due: Option<(Request, f64)>,
}

/// 打开工具时调用
pub(super) fn open(s: &mut S) {
    s.be.search_prepare(false);
}

fn kind_name(kind: FileKind) -> String {
    match kind {
        FileKind::All => t!("全部"),
        FileKind::Folder => t!("文件夹"),
        FileKind::Document => t!("文档"),
        FileKind::Picture => t!("图片"),
        FileKind::Video => t!("视频"),
        FileKind::Audio => t!("音乐"),
        FileKind::Archive => t!("压缩包"),
        FileKind::Program => t!("程序"),
        FileKind::Image => t!("系统镜像"),
    }
}

/// 条件变了就安排一次查找，到时间就开始
fn drive(ui: &mut Ui, s: &mut S, version: u64) {
    let state = &mut s.tools.search;
    if let Some((request, result)) = lock(&state.slot).take() {
        if state.running.as_ref() == Some(&request) {
            state.running = None;
            state.result = result;
            state.shown = Some(request);
            state.table = TableState {
                version: state.table.version + 1,
                ..TableState::default()
            };
        }
    }
    let kind = FileKind::ALL[state.kind.min(FileKind::ALL.len() - 1)];
    let wanted: Request = (state.text.trim().to_string(), kind, version);
    if state.shown.as_ref() == Some(&wanted) || state.running.as_ref() == Some(&wanted) {
        state.due = None;
        return;
    }
    let now = ui.now();
    match &state.due {
        Some((request, at)) if *request == wanted => {
            if now < *at {
                ui.refresh_after(*at - now);
                return;
            }
        }
        _ => {
            state.due = Some((wanted, now + DELAY));
            ui.refresh_after(DELAY);
            return;
        }
    }
    state.due = None;
    state.cancel.store(true, Ordering::Relaxed);
    state.cancel = Arc::new(AtomicBool::new(false));
    state.running = Some(wanted.clone());
    let (be, slot, cancel, proxy) = (
        s.be.clone(),
        state.slot.clone(),
        state.cancel.clone(),
        ui.proxy(),
    );
    std::thread::spawn(move || {
        if let Some(result) = be.search(&wanted.0, wanted.1, &cancel) {
            *lock(&slot) = Some((wanted, result));
            proxy.refresh();
        }
    });
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    let status = s.be.search_status();
    if !status.reading.is_empty() {
        ui.refresh_after(0.4);
    }
    drive(ui, s, status.version);
    let kinds: Vec<String> = FileKind::ALL.iter().map(|kind| kind_name(*kind)).collect();
    let refs: Vec<&str> = kinds.iter().map(String::as_str).collect();
    let width = fit_select(ui, &refs, 140.0);
    ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
        ui.input(&mut s.tools.search.text)
            .placeholder(&t!("输入文件名，例如：报告 2026、*.iso"))
            .fill();
        ui.select(&mut s.tools.search.kind, &refs).width(width);
    });
    status_line(ui, s, &status);
    let empty = s.tools.search.text.trim().is_empty() && s.tools.search.kind == 0;
    if empty {
        empty_state(
            ui,
            '\u{E721}',
            &t!("快速查找文件"),
            &t!("多个关键词以空格分隔；* 表示任意字符；包含 \\ 时按文件夹路径查找。"),
        );
        return;
    }
    if s.tools.search.shown.is_none() {
        return;
    }
    if s.tools.search.result.rows.is_empty() {
        if status.reading.is_empty() && s.tools.search.running.is_none() {
            empty_state(
                ui,
                '\u{E721}',
                &t!("未找到结果"),
                &t!("请更换关键词后重试。"),
            );
        }
        return;
    }
    results(ui, s);
}

fn status_line(ui: &mut Ui, s: &mut S, status: &SearchStatus) {
    let search = &s.tools.search;
    let text = if !status.reading.is_empty() {
        t!(
            "正在读取 {} 盘的文件名，已有 {} 个",
            status.reading,
            status.files
        )
    } else if search.shown.is_some() && !(search.text.trim().is_empty() && search.kind == 0) {
        let shown = search.result.rows.len();
        if search.result.total > shown {
            t!("找到 {} 个，显示最相关的 {} 个", search.result.total, shown)
        } else {
            t!("找到 {} 个", search.result.total)
        }
    } else {
        t!("共 {} 个文件和文件夹", status.files)
    };
    let ready = status.reading.is_empty();
    let again = ui.row_gap(8.0, |ui| {
        if !ready {
            ui.spinner(None).width(16.0).height(16.0);
        }
        ui.caption(&text);
        ready && ui.link(&t!("重新读取")).clicked()
    });
    if again {
        s.be.search_prepare(true);
        ui.rebuild();
    }
}

fn results(ui: &mut Ui, s: &mut S) {
    let columns = [
        Column::new(&t!("名称")).fill(2.0).no_sort(),
        Column::new(&t!("所在文件夹")).fill(3.0).no_sort(),
        Column::new(&t!("大小")).width(100.0).right().no_sort(),
        Column::new(&t!("修改时间")).width(150.0).no_sort(),
    ];
    let state = &mut s.tools.search;
    let rows = &state.result.rows;
    let picked = ui
        .table(&mut state.table, &columns, rows.len(), |row, column| {
            let Some(row) = rows.get(row) else {
                return String::new();
            };
            match column {
                0 => row.name.clone(),
                1 => row.folder.clone(),
                2 => row.size.clone(),
                _ => row.modified.clone(),
            }
        })
        .fit_rows(rows.len(), 300.0)
        .fill()
        .context_menu(|row| rows.get(row).map(menu).unwrap_or_default());
    ui.caption(&t!("双击打开，单击右键可以查看更多操作。"));
    // 双击、回车和 Ctrl+C 与资源管理器相同
    let todo = picked
        .and_then(|(row, item)| Some((row, *actions(rows.get(row)?).get(item)?.as_ref()?)))
        .or_else(|| Some((state.table.take_activated()?, Action::Open)))
        .or_else(|| Some((state.table.take_copied()?, Action::Copy)));
    let Some((row, action)) = todo else {
        return;
    };
    let Some(row) = rows.get(row).cloned() else {
        return;
    };
    match action {
        Action::Open => s.be.open_file(&row.path),
        Action::Reveal => s.be.reveal(&row.path),
        Action::Copy => {
            s.be.copy_text(&row.path.display().to_string());
            ui.toast(&t!("已复制"), "", Severity::Success);
        }
        Action::Install => {
            crate::app::install::open_image(s, row.path);
            if let Some(page) = s.page(crate::app::PageId::Install) {
                ui.navigate(page);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Open,
    Reveal,
    Copy,
    Install,
}

/// 右键菜单里依次是什么；None 是分隔线
fn actions(row: &FileRow) -> Vec<Option<Action>> {
    let mut out = vec![Some(Action::Open), Some(Action::Reveal), Some(Action::Copy)];
    if !row.is_folder && crate::app::install::is_image(&row.path) {
        out.extend([None, Some(Action::Install)]);
    }
    out
}

fn menu(row: &FileRow) -> Vec<MenuItem> {
    let item = |action: Option<Action>| match action {
        Some(Action::Open) if row.is_folder => MenuItem::new(&t!("打开")).icon('\u{E838}'),
        Some(Action::Open) => MenuItem::new(&t!("打开")).icon('\u{E8A5}'),
        Some(Action::Reveal) => MenuItem::new(&t!("打开所在的文件夹")).icon('\u{E838}'),
        Some(Action::Copy) => MenuItem::new(&t!("复制路径"))
            .icon('\u{E8C8}')
            .accel("Ctrl+C"),
        Some(Action::Install) => MenuItem::new(&t!("使用此镜像安装系统")).icon('\u{E770}'),
        None => MenuItem::separator(),
    };
    actions(row).into_iter().map(item).collect()
}
