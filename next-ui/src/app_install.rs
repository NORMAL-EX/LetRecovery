// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 系统安装页：选择镜像与映像、安装模式、目标分区和选项后开始安装。
//! 校验、确认文字和执行都由后端完成（与经典界面相同的规则）；这里只负责收集选择和显示进度。
use super::{lock, S};
use crate::controls_ext::{fit_select, text_link, FitRows};
use crate::jobs::{self, JobAction, JobHandle};
use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec, ModalState};
use crate::model::*;
use crate::t;
use fluent::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
pub(super) struct InstallState {
    /// 安装分区下一次自动重读的时刻
    targets_next: f64,
    /// 预装软件、密码对话框的状态
    preinstall_ui: crate::modal::ModalState,
    secret_ui: crate::modal::ModalState,
    pub(super) image: Option<Result<InstallImage, String>>,
    image_loading: bool,
    /// 在线镜像：正在下载，下载完成后自动读取本地文件；期间不能开始安装
    pub(super) remote_pending: bool,
    image_slot: Slot<Result<InstallImage, String>>,
    discover_started: bool,
    discover_slot: Slot<Option<PathBuf>>,
    picking: bool,
    picked: Slot<Option<PathBuf>>,
    volume: usize,
    targets: Option<Result<Vec<InstallTargetRow>, String>>,
    targets_loading: bool,
    targets_slot: Slot<Result<Vec<InstallTargetRow>, String>>,
    table: TableState,
    mode: usize,
    dual_gb: f64,
    /// 上次自动填的大小：用户没改过，就跟着所选的分区和系统变
    dual_auto: f64,
    options: Option<InstallOptions>,
    unattended_touched: bool,
    confirm: Option<ToolConfirm>,
    confirm_open: bool,
    pending: Option<InstallForm>,
    /// 正在做重装前检查；检查完接着走原来的确认和开始
    checking: Option<(InstallForm, Option<ToolConfirm>)>,
    notes_slot: Slot<Precheck>,
    /// 检查出来的、等用户看过的几件事
    notes: Option<Precheck>,
    notes_ui: ModalState,
    doubt_ui: ModalState,
    job: Option<JobHandle>,
    report_table: TableState,
    /// 从其他页面转来要读取的镜像
    pending_image: Option<PathBuf>,
    /// 镜像路径输入框
    path_edit: String,
    /// 找完镜像后是否已经试过“只有一个就直接用”
    only_tried: bool,
    // 高级选项页
    advanced_open: bool,
    advanced_edit: std::collections::HashMap<String, String>,
    /// 正在选文件或文件夹；选好的是哪一项的（None = 应答文件）、选了什么
    asking: bool,
    asked: Slot<(Option<String>, Option<PathBuf>)>,
    preinstall_open: bool,
    /// 正在设置的密码项（高级选项里的 Administrator 密码）
    secret_for: Option<(String, String)>,
    preinstall_list: Vec<(String, String, bool)>,
    // 小白模式
    easy_plan: Option<EasyPlan>,
    /// 高级选项：当前分组、各折叠卡片是否展开
    adv_tab: usize,
    adv_open: std::collections::HashMap<String, bool>,
    /// 一键安装的“保留个人文件”已按默认值（勾选）初始化
    easy_keep_init: bool,
    /// 小白模式的“高级选项”折叠卡片是否展开
    easy_more_open: bool,
    easy_keep: bool,
    easy_confirm: bool,
}

/// 界面调试时可以直接摆出来的画面
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scene {
    Easy,
    Advanced,
    Doubt,
    Notes,
    Confirm(InstallMode),
    /// 进度和结果；值是装完要不要自动重启
    Running(bool),
}

/// 界面调试：摆出一种画面。后端这时是模拟的，不会真的安装
pub(super) fn show_scene(ui: &mut Ui, s: &mut S, scene: Scene) {
    let form = |mode| InstallForm {
        volume: 0,
        target: 0,
        mode,
        dual_size_gb: 80,
        options: InstallOptions {
            auto_reboot: scene == Scene::Running(true),
            ..s.be.install_options()
        },
    };
    match scene {
        Scene::Easy => {}
        Scene::Advanced => s.install.advanced_open = true,
        Scene::Doubt | Scene::Notes => {
            let form = form(InstallMode::Reinstall);
            s.install.notes = Some(s.be.precheck(&form));
            s.install.checking = Some((form, None));
        }
        Scene::Confirm(mode) => {
            let form = form(mode);
            if let InstallCheck::Ready(confirm) = s.be.check_install(&form) {
                s.install.confirm_open = confirm.is_some();
                s.install.confirm = confirm;
                s.install.pending = Some(form);
            }
        }
        Scene::Running(_) => {
            let form = form(InstallMode::Reinstall);
            begin(ui, s, form);
        }
    }
}

/// 扩展名是不是能用来安装的镜像
pub(super) fn is_image(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["iso", "wim", "esd", "swm", "gho"]
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

/// 从其他页面（例如下载完成后）打开镜像
pub(super) fn open_image(s: &mut S, path: PathBuf) {
    s.install.pending_image = Some(path);
    s.install.discover_started = true;
}

fn spawn<T: Send + 'static>(ui: &mut Ui, slot: &Slot<T>, f: impl FnOnce() -> T + Send + 'static) {
    let (slot, proxy) = (slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let r = f();
        *lock(&slot) = Some(r);
        proxy.refresh();
    });
}

pub(super) fn load_image(ui: &mut Ui, s: &mut S, path: PathBuf) {
    // 选了别的镜像（或在线镜像已下载完）：不再等在线下载完成后替换
    s.install_after_download = false;
    s.install.remote_pending = false;
    s.install.path_edit = path.display().to_string();
    s.install.image_loading = true;
    s.install.image = None;
    s.install.volume = 0;
    let be = s.be.clone();
    spawn(ui, &s.install.image_slot, move || be.inspect_image(&path));
}

/// 高级选项每一行左边的图标（按选项的键）
fn adv_item_icon(key: &str) -> char {
    match key {
        "preserve" => '\u{E8B7}',
        "sys0" => '\u{E71B}',
        "sys1" => '\u{E712}',
        "sys2" => '\u{E774}',
        "sys3" => '\u{E895}',
        "sys4" => '\u{EA18}',
        "sys5" => '\u{EDA2}',
        "sys6" => '\u{E7EF}',
        "sys7" => '\u{E72E}',
        "sys8" => '\u{E74D}',
        "sys9" => '\u{E701}',
        "sys10" => '\u{E968}',
        "vmware" => '\u{E7F4}',
        "bring_back" => '\u{E896}',
        "keep_program" => '\u{E8A7}',
        "storage" => '\u{EDA2}',
        "drivers" => '\u{E7B8}',
        "registry" | "deploy" | "first_login" => '\u{E943}',
        "files" => '\u{E8B7}',
        k if k.starts_with("user") || k.starts_with("name") || k.starts_with("pass") => '\u{E77B}',
        _ => '\u{E713}',
    }
}

/// 两次读到的分区是同一批（只是可用空间、BitLocker 状态这类数值变了）
fn same_target_keys(a: &[InstallTargetRow], b: &[InstallTargetRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.volume == y.volume)
}

fn same_targets(a: &[InstallTargetRow], b: &[InstallTargetRow]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (
                &x.volume,
                &x.label,
                &x.total,
                &x.free,
                &x.bitlocker,
                &x.status,
            ) == (
                &y.volume,
                &y.label,
                &y.total,
                &y.free,
                &y.bitlocker,
                &y.status,
            )
        })
}

/// 高级选项折叠卡片的图标（按标题；系统优化的各组有各自的图标）
fn adv_icon(label: &str) -> char {
    const MAP: [(&str, char); 4] = [
        ("外观与资源管理器", '\u{E790}'),
        ("开始菜单与任务栏", '\u{E71D}'),
        ("隐私与广告", '\u{E72E}'),
        ("系统与性能", '\u{E9D9}'),
    ];
    MAP.iter()
        .find(|(k, _)| t!(*k) == label)
        .map(|(_, g)| *g)
        .unwrap_or('\u{E713}')
}

/// 启动后在后台先读好安装分区：第一次切到系统安装时直接显示
pub(super) fn prefetch(ui: &mut Ui, s: &mut S) {
    if s.install.targets.is_none() {
        load_targets(ui, s);
    }
}

fn load_targets(ui: &mut Ui, s: &mut S) {
    if s.install.targets_loading {
        return;
    }
    s.install.targets_loading = true;
    let be = s.be.clone();
    spawn(ui, &s.install.targets_slot, move || be.install_targets());
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    // 预览：直接打开高级选项页
    if cfg!(debug_assertions)
        && std::env::var_os("PREVIEW_ADVANCED").is_some()
        && !s.install.advanced_open
    {
        s.install.advanced_open = true;
    }
    // 预览：直接选中某种安装模式（2 = 创建双系统）和某个分区
    if cfg!(debug_assertions) {
        let set = |name: &str| std::env::var(name).ok().and_then(|v| v.parse().ok());
        if let Some(mode) = set("PREVIEW_INSTALL_MODE") {
            s.install.mode = mode;
        }
        if let Some(row) = set("PREVIEW_INSTALL_TARGET") {
            s.install.table.selected = vec![row];
        }
    }
    // 预览：高级选项打开到指定的分组
    if cfg!(debug_assertions) {
        if let Some(tab) = std::env::var("PREVIEW_ADV_TAB")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            s.install.adv_tab = tab;
        }
    }
    // 后台结果
    if let Some(r) = lock(&s.install.image_slot).take() {
        s.install.image_loading = false;
        if let (Ok(img), Some(o)) = (&r, s.install.options.as_mut()) {
            if !s.install.unattended_touched {
                o.unattended = img.unattended_default;
            }
        }
        s.install.image = Some(r);
    }
    if let Some(r) = lock(&s.install.targets_slot).take() {
        s.install.targets_loading = false;
        s.install.targets_next = ui.now() + 10.0;
        // 内容没变就不动（保留选中项）；变了按盘符保留原来的选择，没有就默认选当前系统所在的分区（再没有选第一个）
        let changed =
            !matches!((&s.install.targets, &r), (Some(Ok(a)), Ok(b)) if same_targets(a, b));
        // 还是同一批（只是数值或状态变了）：只换数据，不重建表格，免得表格重新排版、页面跳一下
        if changed
            && matches!((&s.install.targets, &r), (Some(Ok(a)), Ok(b)) if same_target_keys(a, b))
        {
            s.install.targets = Some(r);
        } else if changed {
            let keep = s
                .install
                .table
                .first()
                .and_then(|i| match &s.install.targets {
                    Some(Ok(a)) => a.get(i).map(|v| v.volume.clone()),
                    _ => None,
                });
            // 默认选中：原来选的盘符 → 当前系统所在的分区 → 只有一个已装 Windows 的分区时选它（PE 里没有“当前系统”）；
            // 都不满足就不预选，免得在 PE 里默认选到别的分区（与经典界面备份页在 PE 里的规则相同）
            let pick = match &r {
                Ok(rows) => keep
                    .and_then(|v| rows.iter().position(|x| x.volume == v))
                    .or_else(|| rows.iter().position(|x| x.status == t!("当前系统")))
                    .or_else(|| {
                        let windows: Vec<usize> = rows
                            .iter()
                            .enumerate()
                            .filter(|(_, x)| x.status == t!("已有系统"))
                            .map(|(i, _)| i)
                            .collect();
                        (windows.len() == 1).then(|| windows[0])
                    }),
                _ => None,
            };
            s.install.table = TableState {
                selected: pick.into_iter().collect(),
                version: s.install.table.version + 1,
                ..TableState::default()
            };
            s.install.targets = Some(r);
        }
    }
    let picked = lock(&s.install.picked).take();
    if let Some(r) = picked {
        s.install.picking = false;
        if let Some(path) = r {
            load_image(ui, s, path);
        }
    }
    let found = lock(&s.install.discover_slot).take();
    if let Some(found) = found {
        if let (Some(path), None) = (found, &s.install.image) {
            if !s.install.image_loading {
                load_image(ui, s, path);
            }
        }
    }
    // 找各个盘上的镜像；只有一个、又还没有选时直接用它
    if !s.be.easy_mode() {
        s.be.find_images(false);
        let found = s.be.found_images();
        if !found.searching && !s.install.only_tried {
            s.install.only_tried = true;
            let unset = s.install.image.is_none()
                && !s.install.image_loading
                && s.install.pending_image.is_none()
                && s.install.path_edit.trim().is_empty();
            if let ([only], true) = (found.images.as_slice(), unset) {
                load_image(ui, s, only.path.clone());
            }
        }
    }
    if let Some(path) = s.install.pending_image.take() {
        if s.install.job.as_ref().is_none_or(|h| h.finished()) {
            load_image(ui, s, path);
        }
    }
    if s.install.options.is_none() {
        s.install.options = Some(s.be.install_options());
    }
    if !s.install.discover_started {
        s.install.discover_started = true;
        let be = s.be.clone();
        spawn(ui, &s.install.discover_slot, move || be.discover_image());
    }
    if s.install.targets.is_none() && !s.install.targets_loading {
        load_targets(ui, s);
    }

    // 进行中或刚结束的安装
    let mut dismiss = false;
    if let Some(h) = &s.install.job {
        match jobs::show(ui, &t!("正在安装系统"), h, &mut s.install.report_table) {
            JobAction::Restart => s.be.restart(),
            JobAction::Dismiss => dismiss = true,
            _ => {}
        }
        if !h.finished() || h.waits_for_restart() {
            return;
        }
    }
    if dismiss {
        s.install.job = None;
        s.install.targets = None;
        ui.rebuild();
        return;
    }

    if s.be.easy_mode() {
        easy_page(ui, s);
        return;
    }
    if s.install.advanced_open {
        advanced_page(ui, s);
        return;
    }
    image_card(ui, s);
    settings_card(ui, s);
    targets(ui, s);
    start_row(ui, s);
}

fn image_card(ui: &mut Ui, s: &mut S) {
    let mut pick = false;
    let mut commit = false;
    let volumes: Vec<String> = match &s.install.image {
        Some(Ok(img)) => img.volumes.clone(),
        _ => Vec::new(),
    };
    let busy = s.install.picking || s.install.image_loading;
    let found = s.be.found_images();
    let paths: Vec<String> = found
        .images
        .iter()
        .map(|image| image.path.display().to_string())
        .collect();
    if found.searching {
        // 找到一个加一个，下拉列表跟着变
        ui.refresh_after(0.4);
    }
    let mut again = false;
    // 列表最下面说明还在不在找；一个都没找到时，点开输入框也有交代
    let footer = match (found.searching, found.images.is_empty()) {
        (true, _) => t!("正在查找可安装的镜像"),
        (false, true) => t!("未找到可安装的镜像"),
        (false, false) => String::new(),
    };
    let footer = (!footer.is_empty()).then_some((footer.as_str(), found.searching));
    ui.card(|ui| {
        ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
            ui.label(&t!("系统镜像"));
            // 选了一个、按回车或离开输入框时读取。列表里只写路径，放不下时省略中间，盘符和文件名都留着
            commit = ui
                .combo(&mut s.install.path_edit, &paths, &[])
                .placeholder(&t!("输入或选择 ISO、WIM、ESD、SWM、GHO 文件"))
                .footer(footer)
                .fill()
                .changed();
            pick = ui.button(&t!("浏览...")).enabled(!busy).clicked();
            if !volumes.is_empty() {
                ui.label(&t!("镜像卷"));
                let refs: Vec<&str> = volumes.iter().map(|v| v.as_str()).collect();
                ui.select(&mut s.install.volume, &refs).fill();
                ui.text("");
            } else if s.install.image_loading {
                // 读取中：放一行同样高度的占位（不可用的下拉框），读完换成真正的镜像卷，页面不会上下跳
                ui.label(&t!("镜像卷"));
                let mut none = 0usize;
                let loading = [t!("正在读取系统镜像卷...")];
                let refs: Vec<&str> = loading.iter().map(|v| v.as_str()).collect();
                ui.select(&mut none, &refs).enabled(false).fill();
                ui.text("");
            }
        });
        match &s.install.image {
            Some(Err(e)) => {
                ui.infobar(&t!("读取系统镜像失败"), e, Severity::Error);
            }
            Some(Ok(img)) if !img.note.is_empty() => {
                ui.hint(&img.note);
            }
            // 还没选：说一声找到了几个
            None if !s.install.image_loading => {
                again = found_line(ui, &found);
            }
            _ => {}
        }
    });
    if again {
        s.be.find_images(true);
        ui.rebuild();
    }
    if commit {
        let text = s.install.path_edit.trim().trim_matches('"').to_string();
        let loaded = matches!(&s.install.image, Some(Ok(img)) if img.path == text);
        if !text.is_empty() && !loaded && !s.install.image_loading {
            load_image(ui, s, PathBuf::from(text));
        }
    }
    if pick {
        s.install.picking = true;
        let be = s.be.clone();
        let filters = vec![(
            t!("系统镜像"),
            ["iso", "wim", "esd", "swm", "gho"]
                .iter()
                .map(|e| e.to_string())
                .collect(),
        )];
        let title = t!("选择系统镜像");
        let slot = s.install.picked.clone();
        let proxy = ui.proxy();
        std::thread::spawn(move || {
            let r = be.pick_file(&title, &filters);
            *lock(&slot) = Some(r);
            proxy.refresh();
        });
    }
}

/// 在电脑上找到了几个可以安装的镜像；返回是否点了“重新查找”
fn found_line(ui: &mut Ui, found: &FoundImages) -> bool {
    let text = match (found.searching, found.images.len()) {
        (true, 0) => t!("正在查找可安装的镜像"),
        (true, n) => t!("正在查找，已找到 {} 个可安装的镜像", n),
        (false, 0) => t!("未找到可安装的镜像，可以在“在线下载”中下载。"),
        (false, n) => t!("找到 {} 个可安装的镜像，单击输入框进行选择。", n),
    };
    ui.row_gap(8.0, |ui| {
        if found.searching {
            ui.spinner(None).width(16.0).height(16.0);
        }
        ui.caption(&text);
        !found.searching && ui.link(&t!("重新查找")).clicked()
    })
}

/// 安装模式与选项：两列排布，少占纵向空间
fn settings_card(ui: &mut Ui, s: &mut S) {
    let Some(mut o) = s.install.options else {
        return;
    };
    let before = o;
    let modes = [t!("只重装所选分区"), t!("全盘重装"), t!("创建双系统")];
    let modes: Vec<&str> = modes.iter().map(|m| m.as_str()).collect();
    let drivers = [t!("自动导入"), t!("仅导出"), t!("跳过")];
    let drivers: Vec<&str> = drivers.iter().map(|d| d.as_str()).collect();
    let boots = [t!("自动"), "UEFI".to_string(), "Legacy".to_string()];
    let boots: Vec<&str> = boots.iter().map(|b| b.as_str()).collect();
    let pcas = [
        s.be.pca_auto_label(),
        "PCA2011".to_string(),
        "PCA2023".to_string(),
    ];
    let pcas: Vec<&str> = pcas.iter().map(|b| b.as_str()).collect();
    let dual = dual_boot_size(s);
    let mut advanced = false;
    // 左边几个下拉框的文字很长时（日语、法语）多分一点给左边，窗口小的时候才放得下；平时两边一样宽
    let longest = fit_select(ui, &[&modes[..], &drivers, &pcas].concat(), 0.0);
    let left = (longest / 200.0).clamp(1.0, 1.4);
    ui.card(|ui| {
        ui.grid(
            &[Col::Auto, Col::Star(left), Col::Auto, Col::Star(1.0)],
            |ui| {
                ui.label(&t!("安装模式"));
                ui.select(&mut s.install.mode, &modes).fill();
                ui.label(&t!("引导模式"));
                ui.select(&mut o.boot_mode, &boots).fill();
                ui.label(&t!("驱动"));
                ui.select(&mut o.driver, &drivers).fill();
                if let Some(size) = &dual {
                    ui.label(&t!("新系统大小（GB）"));
                    let (least, most) = (size.least as f64, size.most.max(size.least) as f64);
                    ui.number(&mut s.install.dual_gb, least, most)
                        .fill()
                        .enabled(size.fits());
                } else {
                    ui.text("");
                    ui.text("");
                }
                // 启动签名（与经典界面相同：自动 / PCA2011 / PCA2023；“自动”按固件情况显示用哪一个）
                ui.label(&t!("启动签名"));
                ui.select(&mut o.boot_pca, &pcas).fill();
                ui.text("");
                ui.text("");
            },
        );
        if let Some(size) = &dual {
            ui.caption(&dual_boot_note(size));
        }
        ui.wrap(|ui| {
            // 勾选框至少 120 宽，中文够分开；英语、德语的文字更长，不另外留空就和下一个方框挤在一起
            let apart = [0.0, 0.0, 8.0, 0.0];
            ui.checkbox(&mut o.format, &t!("格式化分区")).margin(apart);
            ui.checkbox(&mut o.add_boot, &t!("添加引导")).margin(apart);
            ui.checkbox(&mut o.unattended, &t!("无人值守"))
                .margin(apart);
            ui.checkbox(&mut o.auto_reboot, &t!("完成后自动重启"));
        });
        advanced = text_link(ui, &t!("高级选项"));
    });
    if advanced {
        s.install.advanced_open = true;
        s.install.advanced_edit.clear();
        ui.rebuild();
    }
    if o != before {
        if o.unattended != before.unattended {
            s.install.unattended_touched = true;
        }
        s.be.set_install_options(&o);
        s.install.options = Some(o);
    }
}

/// 选了“创建双系统”时，新系统可以多大。没改过的大小跟着所选的分区变，改过的只在放不下时收回来
fn dual_boot_size(s: &mut S) -> Option<DualBootSize> {
    if s.install.mode != 2 {
        s.install.dual_auto = 0.0;
        return None;
    }
    let target = s.install.table.first();
    let size = s.be.dual_boot_size(s.install.volume, target);
    let own = s.install.dual_auto > 0.0 && s.install.dual_gb != s.install.dual_auto;
    if !own {
        s.install.dual_gb = size.suggested as f64;
        s.install.dual_auto = s.install.dual_gb;
    } else if size.fits() {
        s.install.dual_gb = s.install.dual_gb.clamp(size.least as f64, size.most as f64);
    }
    Some(size)
}

fn dual_boot_note(size: &DualBootSize) -> String {
    if size.from.is_empty() {
        t!("请在下面选择从哪个分区划出空间。")
    } else if size.fits() {
        t!("从 {} 末尾划出空间，最多 {} GB。", size.from, size.most)
    } else {
        t!(
            "{} 最多只能划出 {} GB，放不下所选的系统，请选择其他分区。",
            size.from,
            size.most
        )
    }
}

fn targets(ui: &mut Ui, s: &mut S) {
    // 分区列表自动更新（插拔硬盘、解锁 BitLocker 后不用手动刷新）
    if s.install.targets.is_some()
        && crate::controls_ext::due(
            ui,
            &mut s.install.targets_next,
            s.install.targets_loading,
            10.0,
        )
    {
        load_targets(ui, s);
    }
    ui.strong(&t!("选择安装分区"));
    let rows: Vec<InstallTargetRow> = match &s.install.targets {
        None => {
            crate::controls_ext::loading_state(ui, &t!("正在读取分区"), "");
            return;
        }
        Some(Err(e)) => {
            ui.infobar(&t!("无法读取分区"), e, Severity::Error);
            return;
        }
        Some(Ok(rows)) => rows.clone(),
    };
    let fit = |ui: &Ui, h: &str, f: fn(&InstallTargetRow) -> &str, min: f32, max: f32| {
        crate::controls_ext::fit_col(ui, h, rows.iter().map(f), min, max)
    };
    let (h0, h2, h3, h5) = (t!("分区卷"), t!("总空间"), t!("可用空间"), t!("状态"));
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
            .fill(fit(ui, &h3, |v| &v.free, 80.0, 150.0))
            .right(),
        Column::new("BitLocker").fill(fit(ui, "BitLocker", |v| &v.bitlocker, 80.0, 170.0)),
        Column::new(&h5).fill(fit(ui, &h5, |v| &v.status, 80.0, 230.0)),
    ];
    ui.table(&mut s.install.table, &cols, rows.len(), |r, c| {
        let Some(v) = rows.get(r) else {
            return String::new();
        };
        match c {
            0 => v.volume.clone(),
            1 => v.label.clone(),
            2 => v.total.clone(),
            3 => v.free.clone(),
            4 => v.bitlocker.clone(),
            _ => v.status.clone(),
        }
    })
    .empty('\u{EDA2}', &t!("未找到分区"), &t!("连接磁盘后会自动显示。"))
    .fit_rows(rows.len(), 480.0);
}

fn form(s: &S) -> Option<InstallForm> {
    let target = s.install.table.first()?;
    let options = s.install.options?;
    Some(InstallForm {
        volume: s.install.volume,
        target,
        mode: match s.install.mode {
            1 => InstallMode::FullDisk,
            2 => InstallMode::DualBoot,
            _ => InstallMode::Reinstall,
        },
        dual_size_gb: s.install.dual_gb.round().max(0.0) as u64,
        options,
    })
}

fn start_row(ui: &mut Ui, s: &mut S) {
    if s.install.remote_pending {
        let pct = lock(&s.shared.download)
            .as_ref()
            .map(|v| {
                if v.total > 0 {
                    v.done * 100 / v.total
                } else {
                    0
                }
            })
            .unwrap_or(0);
        ui.caption(&format!(
            "{} {pct}%",
            t!("正在下载镜像，下载完成后可以开始安装。")
        ));
    }
    let image_ready = matches!(&s.install.image, Some(Ok(_)))
        && !s.install.image_loading
        && !s.install.remote_pending;
    let f = form(s);
    let ready = image_ready && f.is_some();
    let automation = s.be.automation_visible();
    let (export, start) = ui.right(|ui| {
        let export = automation && ui.button(&t!("生成自动化")).enabled(ready).clicked();
        let checking = s.install.checking.is_some();
        let text = if checking {
            t!("正在检查")
        } else {
            t!("开始安装")
        };
        let start = ui.primary(&text).enabled(ready && !checking).clicked();
        (export, start)
    });
    if export {
        if let Some(f) = &f {
            match s.be.export_install_automation(f) {
                Ok(dir) => s.automation_done = Some(dir),
                Err(e) => ui.toast(
                    &t!("无法生成自动化配置"),
                    &crate::i18n::tr_args("请检查当前页面设置后重试：{}", &[e]),
                    Severity::Error,
                ),
            }
        }
    }
    if start {
        if let Some(f) = f {
            match s.be.check_install(&f) {
                InstallCheck::Invalid(e) => ui.toast(&t!("无法开始安装"), &e, Severity::Error),
                InstallCheck::Ready(confirm) => {
                    let (be, form) = (s.be.clone(), f.clone());
                    spawn(ui, &s.install.notes_slot, move || be.precheck(&form));
                    s.install.checking = Some((f, confirm));
                    ui.rebuild();
                }
            }
        }
    }
    precheck_dialog(ui, s);
    if s.install.confirm_open {
        if let Some(c) = s.install.confirm.clone() {
            let r = ui.dialog(
                &mut s.install.confirm_open,
                &c.title,
                &c.content,
                &c.primary,
                "",
                &t!("返回检查"),
            );
            if r == Some(0) {
                if let Some(f) = s.install.pending.take() {
                    begin(ui, s, f);
                }
            }
        }
    }
}

/// 重装前检查：有要留意的先列出来，看过再继续；没有就直接往下走
fn precheck_dialog(ui: &mut Ui, s: &mut S) {
    let found = lock(&s.install.notes_slot).take();
    if let Some(found) = found {
        if found == Precheck::default() {
            proceed(ui, s);
        } else {
            s.install.notes = Some(found);
        }
    }
    // 先问空间是不是误报，答应了再看其余的
    let doubt = s
        .install
        .notes
        .as_ref()
        .and_then(|found| found.space.as_ref());
    let spec = doubt.map(space_doubt);
    if let Some(action) = modal::show(ui, &mut s.install.doubt_ui, spec.as_ref()) {
        let rest = s.install.notes.take().map(|found| found.notes);
        if action != ModalAction::Button(0) {
            s.install.checking = None;
        } else if let Some(notes) = rest.filter(|notes| !notes.is_empty()) {
            s.install.notes = Some(Precheck { space: None, notes });
        } else {
            proceed(ui, s);
        }
        ui.rebuild();
        return;
    }
    if spec.is_some() {
        return;
    }
    let spec = s.install.notes.as_ref().map(|Precheck { notes, .. }| {
        let mut parts = Vec::new();
        for note in notes {
            parts.push(ModalPart::Text(note.title.clone()));
            parts.push(ModalPart::Hint(note.detail.clone()));
        }
        ModalSpec {
            title: t!("开始之前请确认"),
            parts,
            buttons: vec![
                ModalButton::primary(&t!("继续安装"), true),
                ModalButton::normal(&t!("返回")),
            ],
        }
    });
    let Some(action) = modal::show(ui, &mut s.install.notes_ui, spec.as_ref()) else {
        return;
    };
    s.install.notes = None;
    if action == ModalAction::Button(0) {
        proceed(ui, s);
    } else {
        s.install.checking = None;
    }
    ui.rebuild();
}

/// 硬盘信息互相矛盾，又说空间不够：问一句是不是误报
fn space_doubt(doubt: &SpaceDoubt) -> ModalSpec {
    let size = |bytes: u64| crate::i18n::format_bytes(bytes);
    let what = if doubt.whole_disk {
        crate::i18n::tr_args(
            "硬盘报告的容量只有 {}，但资源管理器里光是 {} 就有 {}。",
            &[
                size(doubt.reported),
                doubt.drive.clone(),
                size(doubt.shown_total),
            ],
        )
    } else {
        crate::i18n::tr_args(
            "分区表里 {} 只有 {}，资源管理器却显示共 {}，可用 {}。",
            &[
                doubt.drive.clone(),
                size(doubt.reported),
                size(doubt.shown_total),
                size(doubt.shown_free),
            ],
        )
    };
    let judge = if doubt.enough {
        t!("修改机器码（解码）的软件会造成这种误报。资源管理器的数字通常是对的，按它计算空间足够。")
    } else {
        t!("修改机器码（解码）的软件会造成这种误报。不过按资源管理器的数字计算，空间也可能不够；重启后、格式化之前会再核对一次，真的不够就停止，现在的系统不受影响。")
    };
    ModalSpec {
        title: t!("空间不足可能是误报"),
        parts: vec![
            ModalPart::Text(what),
            ModalPart::Hint(judge),
            ModalPart::Text(t!("是否继续安装？")),
        ],
        buttons: vec![
            ModalButton::primary(&t!("继续安装"), true),
            ModalButton::normal(&t!("取消")),
        ],
    }
}

/// 检查过了：需要确认的先确认，不需要就开始
fn proceed(ui: &mut Ui, s: &mut S) {
    let Some((form, confirm)) = s.install.checking.take() else {
        return;
    };
    match confirm {
        Some(confirm) => {
            s.install.confirm = Some(confirm);
            s.install.pending = Some(form);
            s.install.confirm_open = true;
        }
        None => begin(ui, s, form),
    }
    ui.rebuild();
}

fn begin(ui: &mut Ui, s: &mut S, f: InstallForm) {
    match s.be.start_install(f) {
        Ok(job) => s.install.job = Some(JobHandle::spawn(job, ui.proxy())),
        Err(e) => ui.toast(&t!("无法开始安装"), &e, Severity::Error),
    }
}

/// 小白模式：选系统和版本后一键安装（下载、校验、安装都自动完成）
fn easy_page(ui: &mut Ui, s: &mut S) {
    // “保留个人文件”默认勾选
    if !s.install.easy_keep_init {
        s.install.easy_keep_init = true;
        s.install.easy_keep = true;
    }
    let v = s.be.easy_view();
    let mut install = false;
    let mut system = v.selected_system.unwrap_or(0);
    let mut volume = v.selected_volume.unwrap_or(0);
    let (mut sys_changed, mut vol_changed) = (false, false);
    let mut easy_changes: Vec<(String, bool)> = Vec::new();
    ui.card(|ui| {
        if v.loading {
            crate::controls_ext::loading_state(ui, &t!("正在加载系统列表..."), "");
        }
        if let Some(e) = &v.error {
            ui.infobar(&t!("无法加载系统列表"), e, Severity::Error);
        }
        if !v.systems.is_empty() {
            ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
                ui.label(&t!("选择系统"));
                let refs: Vec<&str> = v.systems.iter().map(|x| x.as_str()).collect();
                sys_changed = ui.select(&mut system, &refs).fill().changed();
                if !v.volumes.is_empty() {
                    ui.label(&t!("选择版本"));
                    let refs: Vec<&str> = v.volumes.iter().map(|x| x.as_str()).collect();
                    vol_changed = ui.select(&mut volume, &refs).fill().changed();
                }
            });
        }
        // 重装后把桌面、文档、下载、图片、音乐和视频里的文件放回原处
        ui.checkbox(
            &mut s.install.easy_keep,
            &t!("保留个人文件重装（桌面、文档、下载、图片、音乐、视频）"),
        );
        // 新手也看得懂的几项：移除快捷方式箭头、跳过联网要求、常用的系统优化（与高级选项里的同一套设置）
        let options = s.be.easy_options();
        if !options.is_empty() {
            let mut open = s.install.easy_more_open;
            let on_count = options.iter().filter(|(_, _, on)| *on).count();
            ui.expander(&mut open, &t!("高级选项"), |ui| {
                for (key, label, on) in &options {
                    let mut v = *on;
                    if ui.keyed(key, |ui| ui.checkbox(&mut v, label).changed()) {
                        easy_changes.push((key.clone(), v));
                    }
                }
            })
            .description(&crate::i18n::tr_args("已选 {} 项", &[on_count.to_string()]))
            .icon('\u{E713}');
            s.install.easy_more_open = open;
        }
        install = ui.right(|ui| ui.primary(&t!("一键安装")).enabled(v.can_install).clicked());
    });
    ui.caption(&t!("可在“设置”中关闭小白模式，使用完整的安装选项。"));
    for (key, on) in easy_changes {
        if let Err(e) = s.be.set_advanced_toggle(&key, on) {
            ui.toast(&t!("无法开启此选项"), &e, Severity::Warning);
        }
        ui.rebuild();
    }
    if sys_changed {
        s.be.easy_select(Some(system), None);
        ui.rebuild();
    }
    if vol_changed {
        s.be.easy_select(None, Some(volume));
        ui.rebuild();
    }
    if install {
        match s.be.easy_prepare() {
            Ok(plan) => {
                // 保留个人文件按页面上的勾选；这台电脑不能保留时按不保留处理
                if !plan.keep_files_supported {
                    s.install.easy_keep = false;
                }
                s.install.easy_confirm = true;
                s.install.easy_plan = Some(plan);
            }
            Err(e) => ui.toast(&t!("无法开始一键安装"), &e, Severity::Error),
        }
    }
    if s.install.easy_confirm {
        if let Some(plan) = s.install.easy_plan.clone() {
            let args = [
                plan.system.clone(),
                plan.target.clone(),
                plan.volume.to_string(),
            ];
            let content = if s.install.easy_keep {
                crate::i18n::tr_args("系统：{}\r\n目标分区：{}\r\n镜像卷：{}\r\n\r\n继续后将先下载并校验镜像，随后进入安装流程。个人文件会保留，目标分区的其他数据会被清除。", &args)
            } else {
                crate::i18n::tr_args("系统：{}\r\n目标分区：{}\r\n镜像卷：{}\r\n\r\n继续后将先下载并校验镜像，随后进入安装流程。目标分区的数据可能被清除。", &args)
            };
            let r = ui.dialog(
                &mut s.install.easy_confirm,
                &t!("确认重装系统"),
                &content,
                &t!("确认安装"),
                "",
                &t!("取消"),
            );
            if r == Some(0) {
                match s.be.easy_start(s.install.easy_keep) {
                    Ok(job) => s.install.job = Some(JobHandle::spawn(job, ui.proxy())),
                    Err(e) => ui.toast(&t!("无法开始一键安装"), &e, Severity::Error),
                }
            }
        }
    }
}

/// 离开系统安装页：收起高级选项（先保存）
pub(super) fn leave(s: &mut S) {
    if s.install.advanced_open {
        s.be.save_advanced();
        s.install.advanced_open = false;
    }
}

/// 高级选项里的一个子设置：名称、开关 / 密码 / 输入框（文件夹、文件带“浏览...”）
fn child_row(
    ui: &mut Ui,
    s: &mut S,
    c: &AdvItem,
    toggles: &mut Vec<(String, bool)>,
    texts: &mut Vec<(String, String)>,
    browse: &mut Option<AdvItem>,
) {
    ui.hint(&c.label);
    match &c.kind {
        AdvKind::Toggle => {
            let mut v = c.on;
            ui.toggle(&mut v, "").compact();
            if v != c.on {
                toggles.push((c.key.clone(), v));
            }
            ui.text("");
        }
        AdvKind::Password => {
            ui.hint(&t!(if c.text.is_empty() {
                "未设置"
            } else {
                "已设置"
            }));
            if ui.button(&t!("设置...")).clicked() {
                s.install.secret_for = Some((c.key.clone(), c.label.clone()));
            }
        }
        kind => {
            let buf = s
                .install
                .advanced_edit
                .entry(c.key.clone())
                .or_insert_with(|| c.text.clone());
            let r = ui.input(buf).fill();
            if r.changed() {
                texts.push((c.key.clone(), buf.clone()));
            }
            if matches!(kind, AdvKind::Folder | AdvKind::File(_)) {
                if ui.button(&t!("浏览...")).clicked() {
                    *browse = Some(c.clone());
                }
            } else {
                ui.text("");
            }
        }
    }
}

/// 高级选项的“无人值守”分组：应答文件、预装软件（安装页勾选了“无人值守”才可用）
fn unattended_tab(ui: &mut Ui, s: &mut S) {
    let unattended = s.install.options.is_some_and(|o| o.unattended);
    let custom = s.be.custom_unattend();
    let list = s.be.preinstall_options();
    let count = list.iter().filter(|(_, _, on)| *on).count();
    let (mut pick, mut clear, mut open) = (false, false, false);
    ui.enabled(unattended, |ui| {
        ui.card(|ui| {
            ui.grid(&[Col::Auto, Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                crate::controls_ext::icon(ui, '\u{E8A5}');
                ui.label(&t!("应答文件"));
                match &custom {
                    Some(path) => ui.text(path),
                    None => ui.hint(&t!("未选择则使用内置生成的无人值守配置")),
                };
                ui.row(|ui| {
                    pick = ui.button(&t!("浏览...")).clicked();
                    if custom.is_some() {
                        clear = ui.button(&t!("清除")).clicked();
                    }
                });
            });
            ui.separator();
            ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                crate::controls_ext::icon(ui, '\u{E71D}');
                ui.column_gap(2.0, |ui| {
                    ui.text(&t!("新系统首次登录后自动安装所选软件"));
                    ui.caption(&crate::i18n::tr_args("已选 {} 项", &[count.to_string()]));
                });
                open = ui
                    .button(&t!("选择..."))
                    .enabled(!list.is_empty())
                    .clicked();
            });
        });
    });
    if open {
        s.install.preinstall_list = list;
        s.install.preinstall_open = true;
    }
    if clear {
        let _ = s.be.set_custom_unattend(None);
        ui.rebuild();
    }
    if pick {
        let filters = vec![(
            t!("无人值守文件"),
            vec!["xml".to_string(), "sif".to_string()],
        )];
        let title = t!("选择无人值守文件...");
        ask(ui, s, None, move |be| be.pick_file(&title, &filters));
    }
}

/// 高级选项里选文件、文件夹：`key` 是哪一项，None = 应答文件。在后台线程里打开系统的选择窗口，
/// 它自己转消息，不能占着界面线程；选好了由 [`take_asked`] 收下
fn ask(
    ui: &mut Ui,
    s: &mut S,
    key: Option<String>,
    choose: impl FnOnce(&dyn Backend) -> Option<PathBuf> + Send + 'static,
) {
    if s.install.asking {
        return;
    }
    s.install.asking = true;
    let (be, slot, proxy) = (s.be.clone(), s.install.asked.clone(), ui.proxy());
    std::thread::spawn(move || {
        let path = choose(&*be);
        *lock(&slot) = Some((key, path));
        proxy.refresh();
    });
}

fn take_asked(ui: &mut Ui, s: &mut S) {
    let Some((key, path)) = lock(&s.install.asked).take() else {
        return;
    };
    s.install.asking = false;
    let Some(path) = path else { return };
    match key {
        Some(key) => {
            let text = path.display().to_string();
            s.be.set_advanced_text(&key, &text);
            s.install.advanced_edit.insert(key, text);
        }
        None => {
            if let Err(e) = s.be.set_custom_unattend(Some(&path)) {
                ui.toast(&t!("无人值守文件无效"), &e, Severity::Error);
            }
        }
    }
    ui.rebuild();
}

/// 高级选项：最上面一排按钮切换分组。没有子设置的开关排在一张卡片里（开关靠右）；
/// 有子设置的是折叠卡片（标题 + 当前状态，展开后是开关与它的路径、名称等设置）。最后一组是应答文件与预装软件
fn advanced_page(ui: &mut Ui, s: &mut S) {
    // 页眉换成面包屑“系统安装 › 高级选项”：导航栏的返回按钮、点“系统安装”都回到安装页
    let crumb = ui.page_breadcrumb(&[t!("系统安装"), t!("高级选项")]);
    if ui.page_back(true) || crumb == Some(0) {
        leave(s);
        ui.rebuild();
        return;
    }
    take_asked(ui, s);
    let items = match s.be.advanced_items(s.install.volume) {
        Ok(items) => items,
        Err(e) => {
            ui.hint(&e);
            return;
        }
    };
    let mut sections: Vec<String> = Vec::new();
    for it in &items {
        if !sections.contains(&it.section) {
            sections.push(it.section.clone());
        }
    }
    let unattended = t!("无人值守");
    let mut groups: Vec<&str> = sections.iter().map(|x| x.as_str()).collect();
    groups.push(&unattended);
    s.install.adv_tab = s.install.adv_tab.min(groups.len() - 1);
    if crate::controls_ext::choices(ui, &mut s.install.adv_tab, &groups) {
        ui.rebuild();
    }
    // 有些选项要知道装的是哪个系统才能给出来
    if !matches!(s.install.image, Some(Ok(_))) {
        ui.infobar(
            "",
            &t!("选择系统镜像后，会显示更多适用于该系统的选项。"),
            Severity::Info,
        );
    }
    let mut toggles: Vec<(String, bool)> = Vec::new();
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut browse: Option<AdvItem> = None;
    match sections.get(s.install.adv_tab).cloned() {
        Some(section) => {
            let children = |key: &str| -> Vec<AdvItem> {
                items
                    .iter()
                    .filter(|c| c.parent.as_deref() == Some(key))
                    .cloned()
                    .collect()
            };
            let (simple, nested): (Vec<AdvItem>, Vec<AdvItem>) = items
                .iter()
                .filter(|it| it.section == section && it.parent.is_none())
                .cloned()
                .partition(|it| children(&it.key).is_empty());
            if !simple.is_empty() {
                ui.card(|ui| {
                    for (i, it) in simple.iter().enumerate() {
                        ui.keyed(&it.key, |ui| {
                            if i > 0 {
                                ui.separator();
                            }
                            let mut on = it.on;
                            ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                                crate::controls_ext::icon(ui, adv_item_icon(&it.key));
                                ui.text(&it.label);
                                ui.toggle(&mut on, "").compact();
                            });
                            if on != it.on {
                                toggles.push((it.key.clone(), on));
                            }
                        });
                    }
                });
            }
            for it in &nested {
                let kids = children(&it.key);
                let mut open = s.install.adv_open.get(&it.key).copied().unwrap_or(false);
                // 分组（系统优化）：显示已选几项；其他：显示开 / 关
                let group = matches!(it.kind, AdvKind::Group);
                let status = if group {
                    crate::i18n::tr_args(
                        "已选 {} 项",
                        &[kids.iter().filter(|c| c.on).count().to_string()],
                    )
                } else {
                    t!(if it.on { "已开启" } else { "已关闭" })
                };
                ui.keyed(&it.key, |ui| {
                    ui.expander(&mut open, &it.label, |ui| {
                        if !group {
                            let mut on = it.on;
                            ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
                                ui.hint(&it.label);
                                ui.toggle(&mut on, "").compact();
                            });
                            if on != it.on {
                                toggles.push((it.key.clone(), on));
                            }
                        }
                        ui.enabled(group || it.on, |ui| {
                            ui.grid(&[Col::Auto, Col::Star(1.0), Col::Auto], |ui| {
                                for c in &kids {
                                    child_row(ui, s, c, &mut toggles, &mut texts, &mut browse);
                                }
                            });
                        });
                    })
                    .description(&status)
                    .icon(adv_icon(&it.label));
                });
                s.install.adv_open.insert(it.key.clone(), open);
            }
        }
        None => unattended_tab(ui, s),
    }
    preinstall_modal(ui, s);
    secret_modal(ui, s);
    for (key, on) in toggles {
        if let Err(e) = s.be.set_advanced_toggle(&key, on) {
            ui.toast(&t!("无法开启此选项"), &e, Severity::Warning);
        }
        ui.rebuild();
    }
    for (key, text) in texts {
        s.be.set_advanced_text(&key, &text);
    }
    if let Some(c) = browse {
        ask(ui, s, Some(c.key), move |be| match c.kind {
            AdvKind::File(extensions) => be.pick_file(&c.label, &[(c.label.clone(), extensions)]),
            _ => be.pick_folder(std::path::Path::new("")),
        });
    }
}

/// 选择预装软件的对话框（多选）
fn preinstall_modal(ui: &mut Ui, s: &mut S) {
    use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec};
    if s.install.preinstall_open && !s.install.preinstall_ui.has_checks(0) {
        let initial: Vec<usize> = s
            .install
            .preinstall_list
            .iter()
            .enumerate()
            .filter(|(_, (_, _, on))| *on)
            .map(|(i, _)| i)
            .collect();
        s.install.preinstall_ui.set_checked(0, &initial);
    }
    let spec = s.install.preinstall_open.then(|| ModalSpec {
        title: t!("选择预装软件"),
        // 名称是“分类 · 软件名”：按分类分组，左边侧向导航选分类
        parts: vec![ModalPart::GroupedChecks {
            id: 0,
            groups: {
                let mut groups: Vec<(String, Vec<(usize, String)>)> = Vec::new();
                for (i, (_, label, _)) in s.install.preinstall_list.iter().enumerate() {
                    let (group, name) = match label.split_once(" · ") {
                        Some((g, n)) => (g.to_string(), n.to_string()),
                        None => (t!("其他"), label.clone()),
                    };
                    match groups.iter_mut().find(|(g, _)| *g == group) {
                        Some((_, items)) => items.push((i, name)),
                        None => groups.push((group, vec![(i, name)])),
                    }
                }
                groups
            },
        }],
        buttons: vec![
            ModalButton::primary(&t!("确定"), true),
            ModalButton::normal(&t!("取消")),
        ],
    });
    match modal::show(ui, &mut s.install.preinstall_ui, spec.as_ref()) {
        Some(ModalAction::Button(0)) => {
            let ids: Vec<String> = s
                .install
                .preinstall_ui
                .checked(0)
                .iter()
                .filter_map(|i| {
                    s.install
                        .preinstall_list
                        .get(*i)
                        .map(|(id, _, _)| id.clone())
                })
                .collect();
            s.be.set_preinstall(&ids);
            s.install.preinstall_open = false;
            ui.rebuild();
        }
        Some(_) => {
            s.install.preinstall_open = false;
            ui.rebuild();
        }
        None => {}
    }
}

/// 设置密码（FluentRS 的密码框：圆点显示，可按住查看，不能复制）
fn secret_modal(ui: &mut Ui, s: &mut S) {
    use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec};
    let spec = s.install.secret_for.as_ref().map(|(_, label)| ModalSpec {
        title: label.clone(),
        parts: vec![ModalPart::Secret {
            id: 0,
            label: t!("密码"),
            placeholder: t!("输入密码"),
        }],
        buttons: vec![
            ModalButton::primary(&t!("确定"), true),
            ModalButton::normal(&t!("取消")),
        ],
    });
    match modal::show(ui, &mut s.install.secret_ui, spec.as_ref()) {
        Some(ModalAction::Button(0)) => {
            let secret = s.install.secret_ui.secret(0);
            if let Some((key, _)) = s.install.secret_for.take() {
                s.be.set_advanced_text(&key, &secret);
            }
            ui.rebuild();
        }
        Some(_) => {
            s.install.secret_for = None;
            ui.rebuild();
        }
        None => {}
    }
}

/// 换语言后：安装分区到页面时马上重新读（状态文字按新语言）
pub(super) fn relocalize(s: &mut S) {
    s.install.targets_next = 0.0;
}

/// 在线下载页的“安装”：先用 HTTP Range 读出镜像里的映像（版本），安装页马上可以选映像、设高级选项；
/// 下载完成后自动改用本地文件，然后才能开始安装
pub(super) fn load_remote_image(ui: &mut Ui, s: &mut S, item: crate::model::ItemRef, name: String) {
    s.install.remote_pending = true;
    s.install.path_edit = name;
    s.install.image_loading = true;
    s.install.image = None;
    s.install.volume = 0;
    let be = s.be.clone();
    spawn(ui, &s.install.image_slot, move || {
        be.inspect_remote_image(item)
    });
}
