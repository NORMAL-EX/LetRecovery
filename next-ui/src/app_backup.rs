// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 系统备份页：选择源分区、格式与保存位置后开始备份。备份当前系统时先准备重启环境，重启后自动完成。
use super::{lock, S};
use crate::controls_ext::{label_col, FitRows};
use crate::jobs::{self, JobAction, JobHandle};
use crate::model::*;
use crate::t;
use fluent::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
pub(super) struct BackupState {
    sources: Option<Result<Vec<VolumeRow>, String>>,
    loading: bool,
    loaded: Slot<Result<Vec<VolumeRow>, String>>,
    defaults: Option<BackupDefaults>,
    /// 换过语言，到页面时重新取默认名称与说明
    relocalized: bool,
    table: TableState,
    format: usize,
    swm_mb: f64,
    path: String,
    name: String,
    description: String,
    incremental: bool,
    picking: bool,
    picked: Slot<Option<PathBuf>>,
    job: Option<JobHandle>,
    report_table: TableState,
    confirm_restart: bool,
    /// 分区列表下一次自动重读的时刻
    next_reload: f64,
}

fn same_source_keys(a: &[VolumeRow], b: &[VolumeRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.volume == y.volume)
}

fn same_sources(a: &[VolumeRow], b: &[VolumeRow]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (
                &x.volume,
                &x.label,
                &x.total,
                &x.used,
                &x.bitlocker,
                &x.status,
            ) == (
                &y.volume,
                &y.label,
                &y.total,
                &y.used,
                &y.bitlocker,
                &y.status,
            )
        })
}

/// 启动后在后台先读好备份分区：第一次切到系统备份时直接显示
pub(super) fn prefetch(ui: &mut Ui, s: &mut S) {
    if s.backup.sources.is_none() && !s.backup.loading {
        reload(ui, s);
    }
}

fn reload(ui: &mut Ui, s: &mut S) {
    if s.backup.loading {
        return;
    }
    s.backup.loading = true;
    let (be, slot, proxy) = (s.be.clone(), s.backup.loaded.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = be.backup_sources();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

/// 默认的源分区（与经典界面相同）：正常系统里选当前系统分区；PE 里只有一个 Windows 分区时才自动选
fn default_source(rows: &[VolumeRow], in_pe: bool) -> Option<usize> {
    if !in_pe {
        return rows.iter().position(|r| r.is_system);
    }
    let mut it = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.has_windows)
        .map(|(i, _)| i);
    let first = it.next()?;
    it.next().is_none().then_some(first)
}

/// 把保存路径的扩展名换成当前格式的
fn with_extension(path: &str, ext: &str) -> String {
    if path.trim().is_empty() {
        return String::new();
    }
    let p = PathBuf::from(path.trim());
    p.with_extension(ext).display().to_string()
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    // 换了语言：没改过的默认名称和说明换成新语言的
    if std::mem::take(&mut s.backup.relocalized) {
        if let Some(old) = s.backup.defaults.take() {
            let d = s.be.backup_defaults();
            if s.backup.name == old.name {
                s.backup.name = d.name.clone();
            }
            if s.backup.description == old.description {
                s.backup.description = d.description.clone();
            }
            s.backup.defaults = Some(d);
        }
    }
    if s.backup.defaults.is_none() {
        let d = s.be.backup_defaults();
        s.backup.name = d.name.clone();
        s.backup.description = d.description.clone();
        // 4000 MB 的分卷放得进 FAT32 的 U 盘（单个文件要小于 4 GB）
        s.backup.swm_mb = 4000.0;
        s.backup.defaults = Some(d);
    }
    if let Some(r) = lock(&s.backup.loaded).take() {
        s.backup.loading = false;
        s.backup.next_reload = ui.now() + 10.0;
        // 内容没变就不动（保留选中项）；变了按盘符保留原来的选择，没有就按默认规则选
        let changed =
            !matches!((&s.backup.sources, &r), (Some(Ok(a)), Ok(b)) if same_sources(a, b));
        // 还是同一批（只是数值或状态变了）：只换数据，不重建表格，免得表格重新排版、页面跳一下
        if changed
            && matches!((&s.backup.sources, &r), (Some(Ok(a)), Ok(b)) if same_source_keys(a, b))
        {
            s.backup.sources = Some(r);
        } else if changed {
            if let Ok(rows) = &r {
                let keep = s
                    .backup
                    .table
                    .first()
                    .and_then(|i| match &s.backup.sources {
                        Some(Ok(a)) => a.get(i).map(|v| v.volume.clone()),
                        _ => None,
                    });
                let in_pe = s.backup.defaults.as_ref().is_some_and(|d| d.in_pe);
                let pick = keep
                    .and_then(|v| rows.iter().position(|x| x.volume == v))
                    .or_else(|| default_source(rows, in_pe));
                s.backup.table = TableState {
                    selected: pick.into_iter().collect(),
                    version: s.backup.table.version + 1,
                    ..TableState::default()
                };
            }
            s.backup.sources = Some(r);
        }
    }
    if s.backup.sources.is_none() && !s.backup.loading {
        reload(ui, s);
    }
    if let Some(r) = lock(&s.backup.picked).take() {
        s.backup.picking = false;
        if let Some(p) = r {
            s.backup.path = p.display().to_string();
        }
    }

    // 进行中或刚结束的备份
    let mut dismiss = false;
    if let Some(h) = &s.backup.job {
        match jobs::show(ui, &t!("系统备份"), h, &mut s.backup.report_table) {
            JobAction::Restart => s.be.restart(),
            JobAction::Dismiss => dismiss = true,
            _ => {}
        }
        if !h.finished() || h.waits_for_restart() {
            return;
        }
    }
    if dismiss {
        s.backup.job = None;
        s.backup.sources = None;
        ui.rebuild();
        return;
    }
    // 分区列表自动更新（BitLocker 状态、空间变化后不用手动刷新）
    if matches!(s.backup.sources, Some(Ok(_)))
        && crate::controls_ext::due(ui, &mut s.backup.next_reload, s.backup.loading, 10.0)
    {
        reload(ui, s);
    }

    let rows: Vec<VolumeRow> = match &s.backup.sources {
        None => {
            crate::controls_ext::loading_state(ui, &t!("正在读取分区"), "");
            return;
        }
        Some(Err(e)) => {
            // 读不到分区：空状态，定时自动再读
            let e = e.clone();
            crate::controls_ext::empty_state(ui, '\u{E7BA}', &t!("无法读取分区"), &e);
            if crate::controls_ext::due(ui, &mut s.backup.next_reload, s.backup.loading, 10.0) {
                reload(ui, s);
            }
            return;
        }
        Some(Ok(rows)) => rows.clone(),
    };

    // 源分区
    let fit = |ui: &Ui, h: &str, f: fn(&VolumeRow) -> &str, min: f32, max: f32| {
        crate::controls_ext::fit_col(ui, h, rows.iter().map(f), min, max)
    };
    let (h0, h2, h3, h5) = (t!("分区卷"), t!("总空间"), t!("已用空间"), t!("状态"));
    // 列宽按比例分：各列想要的宽度（放得下表头和最长的内容）当作权重，窗口窄时各列一起缩，
    // 不会像固定列宽那样把“卷标”列挤没、或让最后一列超出表格
    let h1 = t!("卷标");
    let cols = [
        Column::new(&h0).fill(fit(ui, &h0, |v| &v.volume, 64.0, 170.0)),
        Column::new(&h1).fill(fit(ui, &h1, |v| &v.label, 80.0, 260.0)),
        Column::new(&h2)
            .fill(fit(ui, &h2, |v| &v.total, 80.0, 150.0))
            .right(),
        Column::new(&h3)
            .fill(fit(ui, &h3, |v| &v.used, 80.0, 150.0))
            .right(),
        Column::new("BitLocker").fill(fit(ui, "BitLocker", |v| &v.bitlocker, 80.0, 170.0)),
        Column::new(&h5).fill(fit(ui, &h5, |v| &v.status, 80.0, 230.0)),
    ];
    ui.strong(&t!("选择要备份的分区"));
    ui.table(&mut s.backup.table, &cols, rows.len(), |r, c| {
        let Some(v) = rows.get(r) else {
            return String::new();
        };
        match c {
            0 => v.volume.clone(),
            1 => v.label.clone(),
            2 => v.total.clone(),
            3 => v.used.clone(),
            4 => v.bitlocker.clone(),
            _ => v.status.clone(),
        }
    })
    .empty('\u{EDA2}', &t!("未找到分区"), &t!("连接磁盘后会自动显示。"))
    .fit_rows(rows.len(), 480.0);
    let selected = s
        .backup
        .table
        .first()
        .and_then(|i| rows.get(i).map(|r| (i, r.clone())));
    if let Some((_, v)) = &selected {
        if !v.has_windows {
            ui.hint(&t!("所选分区中未检测到 Windows 系统"));
        }
    }

    // 格式与保存位置
    let formats = [
        t!("WIM（推荐）"),
        t!("ESD（高压缩）"),
        t!("SWM（分卷）"),
        t!("Ghost 镜像"),
    ];
    let formats: Vec<&str> = formats.iter().map(|f| f.as_str()).collect();
    let format_before = s.backup.format;
    let mut browse = false;
    let names = [
        t!("备份格式"),
        t!("保存位置"),
        t!("备份名称"),
        t!("备份描述"),
    ];
    let name_col = label_col(ui, &names.each_ref().map(|name| name.as_str()));
    ui.card(|ui| {
        ui.grid(
            &[name_col, Col::Star(1.0), Col::Auto, Col::Star(1.0)],
            |ui| {
                ui.label(&names[0]);
                ui.select(&mut s.backup.format, &formats).fill();
                if s.backup.format == 2 {
                    ui.label(&t!("分卷大小（MB）"));
                    ui.number(&mut s.backup.swm_mb, 512.0, 8192.0).fill();
                } else {
                    ui.text("");
                    ui.text("");
                }
            },
        );
        ui.grid(&[name_col, Col::Star(1.0), Col::Auto], |ui| {
            ui.label(&names[1]);
            ui.input(&mut s.backup.path)
                .placeholder(&t!("选择或输入备份文件的保存路径"))
                .fill();
            browse = ui
                .button(&t!("浏览..."))
                .enabled(!s.backup.picking)
                .clicked();
        });
        ui.grid(&[name_col, Col::Star(1.0)], |ui| {
            ui.label(&names[2]);
            ui.input(&mut s.backup.name).fill();
            ui.label(&names[3]);
            ui.input(&mut s.backup.description).fill();
        });
        match s.backup.format {
            0 => {
                ui.checkbox(&mut s.backup.incremental, &t!("增量备份（追加到现有镜像）"));
            }
            2 => {
                ui.hint(&t!(
                    "备份完成后拆分为多个文件，过程中需要约两倍的空间。复制到 FAT32 格式的 U 盘时，分卷大小不要超过 4000 MB。"
                ));
            }
            3 => {
                ui.hint(&t!(
                    "由 Ghost 程序完成备份。过程中会显示 Ghost 窗口，请勿关闭。"
                ));
            }
            _ => {}
        }
    });
    let format = BackupFormat::ALL[s.backup.format.min(3)];
    if s.backup.format != format_before {
        s.backup.path = with_extension(&s.backup.path, format.extension());
        if format != BackupFormat::Wim {
            s.backup.incremental = false;
        }
    }
    if browse {
        s.backup.picking = true;
        let name = if s.backup.name.trim().is_empty() {
            "backup".to_string()
        } else {
            s.backup.name.trim().to_string()
        };
        let suggested = PathBuf::from(format!("{name}.{}", format.extension()));
        let (be, slot, proxy) = (s.be.clone(), s.backup.picked.clone(), ui.proxy());
        let description = formats[s.backup.format.min(3)].to_string();
        let ext = format.extension().to_string();
        std::thread::spawn(move || {
            let r = be.pick_save_file(&suggested, &ext, &description);
            *lock(&slot) = Some(r);
            proxy.refresh();
        });
    }

    // 开始
    let ready =
        selected.is_some() && !s.backup.path.trim().is_empty() && !s.backup.name.trim().is_empty();
    let automation = s.be.automation_visible();
    let (export, start) = ui.right(|ui| {
        let export = automation && ui.button(&t!("生成自动化")).enabled(ready).clicked();
        (export, ui.primary(&t!("开始备份")).enabled(ready).clicked())
    });
    if export {
        if let Some(form) = current_form(s, format) {
            match s.be.export_backup_automation(&form) {
                Ok(dir) => s.automation_done = Some(dir),
                Err(e) => ui.toast(
                    &t!("无法生成自动化配置"),
                    &crate::i18n::tr_args("请检查当前页面设置后重试：{}", &[e]),
                    Severity::Error,
                ),
            }
        }
    }
    let in_pe = s.backup.defaults.as_ref().is_some_and(|d| d.in_pe);
    if start {
        if let Some((_, v)) = &selected {
            if v.is_system && !in_pe {
                s.backup.confirm_restart = true;
            } else {
                start_backup(ui, s, format);
            }
        }
    }
    if s.backup.confirm_restart {
        let r = ui.dialog(
            &mut s.backup.confirm_restart,
            &t!("重启后完成备份"),
            &t!("备份当前系统需要重启，重启后自动开始。"),
            &t!("继续"),
            "",
            &t!("取消"),
        );
        if r == Some(0) {
            start_backup(ui, s, format);
        }
    }
}

/// 按页面上的设置组成备份表单（开始备份、生成自动化共用）
fn current_form(s: &S, format: BackupFormat) -> Option<BackupForm> {
    let source = s.backup.table.first()?;
    Some(BackupForm {
        source,
        format,
        swm_split_mb: s.backup.swm_mb.round().clamp(512.0, 8192.0) as u32,
        save_path: PathBuf::from(s.backup.path.trim()),
        name: s.backup.name.trim().to_string(),
        description: s.backup.description.clone(),
        incremental: s.backup.incremental && format == BackupFormat::Wim,
    })
}

fn start_backup(ui: &mut Ui, s: &mut S, format: BackupFormat) {
    let Some(source) = s.backup.table.first() else {
        return;
    };
    let form = BackupForm {
        source,
        format,
        swm_split_mb: s.backup.swm_mb.round().clamp(512.0, 8192.0) as u32,
        save_path: PathBuf::from(s.backup.path.trim()),
        name: s.backup.name.trim().to_string(),
        description: s.backup.description.clone(),
        incremental: s.backup.incremental && format == BackupFormat::Wim,
    };
    match s.be.start_backup(form) {
        Ok(job) => s.backup.job = Some(JobHandle::spawn(job, ui.proxy())),
        Err(e) => ui.toast(&t!("无法开始备份"), &e, Severity::Error),
    }
}

/// 换语言后：备份分区到页面时马上重新读（状态文字按新语言）
/// 界面调试：直接开始一个模拟的备份
pub(super) fn show_running(ui: &mut Ui, s: &mut S) {
    let form = BackupForm {
        source: 0,
        format: BackupFormat::Wim,
        swm_split_mb: 0,
        save_path: PathBuf::from(r"D:\Windows 11.wim"),
        name: String::new(),
        description: String::new(),
        incremental: false,
    };
    if let Ok(job) = s.be.start_backup(form) {
        s.backup.job = Some(JobHandle::spawn(job, ui.proxy()));
    }
}

pub(super) fn relocalize(s: &mut S) {
    s.backup.next_reload = 0.0;
    s.backup.relocalized = true;
}
