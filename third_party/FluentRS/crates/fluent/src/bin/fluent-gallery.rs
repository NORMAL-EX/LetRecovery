//! FluentRS 新框架演示（Gallery）。每一页的代码就是该组件的用法示例。
//! Windows：正常运行窗口程序。Linux：`fluent-gallery --shots <目录>` 生成各页截图与校验报告（headless）。
#![cfg_attr(windows, windows_subsystem = "windows")]
use fluent::app::table::CellAlign;
use fluent::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

/// 演示用英文语言包（与 LetRecovery 语言包同格式）
const EN_US: &str = include_str!("../../lang/en-US.json");

struct Disk { letter: String, label: String, fs: String, size: String, free: String, kind: String }

/// 后台任务：工作线程只改这几个原子量，再调 proxy.refresh() 叫界面重建；界面线程从不等待它
#[derive(Default)]
struct Job { progress: Arc<AtomicU32>, done: Arc<AtomicBool>, cancel: Arc<AtomicBool> }
impl Job {
    fn start(proxy: Proxy) -> Job {
        let job = Job::default();
        let (p, d, c) = (job.progress.clone(), job.done.clone(), job.cancel.clone());
        std::thread::spawn(move || {
            for i in 1..=100 {
                if c.load(Ordering::Relaxed) { break; }
                std::thread::sleep(std::time::Duration::from_millis(40)); // 模拟耗时工作（实际项目里是 DISM / wimlib / 拷文件……）
                p.store(i, Ordering::Relaxed);
                proxy.refresh();
            }
            d.store(true, Ordering::Release);
            proxy.refresh();
        });
        job
    }
}

pub struct S {
    fmt: usize, fmt2: Option<usize>, fmt3: usize, long: usize, disabled_sel: usize,
    name: String, inc: bool, verify: bool, three: Option<bool>, toggle: bool, radio: usize, vol: f64, num: f64, rating: f64,
    job: Option<Job>,
    step: usize, step_err: bool, vstep: usize,
    tab: usize, page_no: usize,
    disks: Vec<Disk>, table: TableState, big: TableState, big_on: bool,
    confirm: bool, confirm2: bool, result: String,
    lang: usize, theme: usize,
    tags: Vec<String>,
    clicks: u32,
    pw: String, dlg3: bool, dlg_name: String, dlg_pw: String, dlg_agree: bool, dlg_kind: usize, closable: bool, dlg_tbl: TableState,
    win_open: bool, win_note: String, win_clicks: u32, win_toggle: bool, splash: Option<f64>, splash_open: bool,
    exp1: bool, exp2: bool, exp_verify: bool, exp_shutdown: bool, exp_level: usize, exp_split: f64,
    tb_bold: bool, tb_italic: bool, tb_dis: bool, menu_result: String, crumbs: Vec<String>,
    /// 页眉面包屑的层级（0 = 只有页面标题）、精简导航（隐藏三页）、长文字对话框
    sub: usize, compact_nav: bool, long_dlg: bool,
    /// 头部带开关的折叠卡片
    exp3: bool, auto_backup: bool, auto_verify: bool,
    /// 设置页：锁住导航（ui.set_nav_locked）；步骤条页：步骤条淡出的开始时刻（fade_out）
    nav_lock: bool, steps_fade: Option<f64>,
}
impl Default for S {
    fn default() -> S {
        let kinds = ["系统", "数据", "恢复", "EFI", "备份"];
        let fss = ["NTFS", "NTFS", "FAT32", "exFAT", "ReFS"];
        let disks = (0..1000).map(|i| {
            let letter = if i < 24 { format!("{}:", (b'C' + i as u8) as char) } else { format!("卷 {}", i + 1) };
            let size = 16 + (i * 37 % 1984);
            Disk { letter, label: format!("{} {}", kinds[i % 5], i + 1), fs: fss[(i * 7) % 5].into(), size: format!("{} GB", size), free: format!("{} GB", size * ((i * 13) % 90 + 5) / 100), kind: if i % 3 == 0 { "GPT".into() } else { "MBR".into() } }
        }).collect();
        S { fmt: 0, fmt2: None, fmt3: 2, long: 37, disabled_sel: 1, name: String::new(), inc: true, verify: false, three: None, toggle: true, radio: 1, vol: 40.0, num: 8.0, rating: 3.0,
            job: None, step: 1, step_err: false, vstep: 2, tab: 0, page_no: 3, disks, table: TableState::default(), big: TableState::default(), big_on: false,
            confirm: false, confirm2: false, result: String::new(), lang: 0, theme: 0, tags: vec!["Windows 11".into(), "WinPE".into(), "UEFI".into(), "NVMe".into()], clicks: 0,
            pw: String::new(), dlg3: false, dlg_name: String::new(), dlg_pw: String::new(), dlg_agree: false, dlg_kind: 0, closable: true, dlg_tbl: TableState::default(),
            win_open: false, win_note: String::new(), win_clicks: 0, win_toggle: true, splash: None, splash_open: false,
            exp1: false, exp2: false, exp_verify: true, exp_shutdown: false, exp_level: 1, exp_split: 0.0,
            tb_bold: true, tb_italic: false, tb_dis: true, menu_result: String::new(), crumbs: default_crumbs(), sub: 0, compact_nav: false, long_dlg: false, exp3: false, auto_backup: true, auto_verify: true, nav_lock: false, steps_fade: None }
    }
}

fn header(ui: &mut Ui, title: &str, desc: &str) { ui.hint(&fluent::i18n::tr(desc)); let _ = title; }

/// 多窗口演示（“对话框与通知”页的“多窗口”卡片打开）。每一页的构建都先调用它，所以切换页面时子窗口保持打开；
/// 即时模式：哪次构建不再调用 ui.window，窗口就关闭
fn windows(ui: &mut Ui, s: &mut S) {
    // 启动界面：主窗口隐藏，只显示无边框的启动窗口；进度走完（或用户 Alt+F4 关掉启动窗口）后主窗口重新出现
    if let Some(t0) = s.splash {
        let p = ((ui.now() - t0) / 2.5).clamp(0.0, 1.0);
        if p >= 1.0 || !s.splash_open {
            s.splash = None;
            s.splash_open = false;
            ui.set_window_visible(true);
        } else {
            ui.set_window_visible(false);
            ui.refresh_after(1.0 / 30.0);
            let cfg = WindowCfg::new("FluentRS Gallery").size(440.0, 240.0).frameless(true).owned(false).resizable(false);
            ui.window(&mut s.splash_open, &cfg, |ui| {
                ui.subtitle("FluentRS Gallery");
                ui.caption(&tr!("无边框窗口：保留系统阴影与 Win11 圆角，按住空白处可以拖动。"));
                ui.text(&tr!("正在加载…"));
                ui.progress(Some(p));
            });
        }
    }
    let cfg = WindowCfg::new(&tr!("子窗口示例")).size(460.0, 330.0);
    let (note, clicks, tog) = (&mut s.win_note, &mut s.win_clicks, &mut s.win_toggle);
    ui.window(&mut s.win_open, &cfg, |ui| {
        ui.text(&tr!("内容在主窗口构建时运行，直接读写应用状态。"));
        ui.input(note).header(&tr!("备注")).placeholder(&tr!("这里输入的文字同时显示在主窗口")).fill();
        ui.toggle(tog, "").labels(&tr!("开"), &tr!("关"));
        ui.row(|ui| {
            if ui.button(&tr!("点击计数")).clicked() { *clicks += 1; }
            if ui.button(&tr!("子窗口通知")).clicked() { ui.toast(&tr!("来自子窗口"), &tr!("通知显示在子窗口自己的右下角"), Severity::Info); }
        });
        ui.right(|ui| { if ui.button(&tr!("关闭")).clicked() { ui.close_window(); } });
    });
}
/// 页面函数前先声明子窗口
fn pg(f: fn(&mut Ui, &mut S)) -> impl FnMut(&mut Ui, &mut S) { move |ui, s| { windows(ui, s); f(ui, s); } }

fn page_home(ui: &mut Ui, s: &mut S) {
    header(ui, "开始", "FluentRS：Win11 风格的 Rust 原生界面库。下面这张卡片就是一个完整的小表单，代码见 fluent-gallery.rs 的 page_home。");
    ui.card(|ui| {
        ui.subtitle(&tr!("系统备份"));
        ui.grid(&[Col::Px(96.0), Col::Star(1.0)], |ui| {
            ui.label(&tr!("镜像格式"));
            ui.select(&mut s.fmt, &["WIM", "ESD", "SWM", "GHO"]).width(200.0).tooltip("WIM 支持增量；ESD 压缩率最高");
            ui.label(&tr!("备份名称"));
            ui.input(&mut s.name).placeholder("例如：系统_2026-12-11").width(320.0);
            ui.label(&tr!("选项"));
            ui.row(|ui| { ui.checkbox(&mut s.inc, &tr!("增量备份")); ui.checkbox(&mut s.verify, &tr!("备份后校验")); });
        });
        ui.separator();
        ui.right(|ui| {
            if ui.button(&tr!("取消")).clicked() { s.name.clear(); }
            if ui.primary(&tr!("开始备份")).enabled(!s.name.is_empty() && s.job.is_none()).tooltip("先填写备份名称").clicked() {
                s.job = Some(Job::start(ui.proxy()));
                ui.toast(&tr!("已开始备份"), &tr!("可以在“进度”区域查看"), Severity::Info);
            }
        });
    });
    // 后台任务结束：先收尾（改状态 + 通知），再决定画不画进度卡片
    if s.job.as_ref().map(|j| j.done.load(Ordering::Acquire)).unwrap_or(false) {
        let ok = s.job.take().map(|j| !j.cancel.load(Ordering::Relaxed)).unwrap_or(false);
        if ok { ui.toast(&tr!("备份完成"), "", Severity::Success); } else { ui.toast(&tr!("已取消"), "", Severity::Warning); }
    }
    if let Some(job) = &s.job {
        let p = job.progress.load(Ordering::Relaxed);
        ui.card(|ui| {
            ui.strong(&tr!("进度 {}%", p));
            ui.progress(Some(p as f64 / 100.0));
            if ui.button(&tr!("取消")).clicked() { job.cancel.store(true, Ordering::Relaxed); }
        });
    }
    ui.section("为什么不卡", |ui| {
        ui.text(&tr!("控件只在变化时重画；下拉展开、提示淡入、对话框缩放、通知滑入这些动画都是把已经画好的层交给显卡去移动、裁剪、改透明度，每帧几乎不占 CPU。帧时间按显示器的刷新时刻取，掉帧时也保持匀速。"));
        ui.text(&tr!("耗时的工作放到后台线程，完成后调用 ui.proxy().refresh() 通知界面刷新，界面线程永远不会被卡住。"));
    });
}

fn page_select(ui: &mut Ui, s: &mut S) {
    header(ui, "下拉选择", "Win11 原生外观：弹层盖在框上，选中项与框里的文字对齐，从这一行向上下展开；也可以改成在框下方弹出。关闭时按上下方向键直接改选，打字按首字母跳转。");
    ui.card(|ui| {
        ui.row_gap(24.0, |ui| {
            ui.select(&mut s.fmt, &["WIM", "ESD", "SWM", "GHO"]).header("默认（覆盖式）").width(200.0);
            ui.select_opt(&mut s.fmt2, &["NTFS", "FAT32", "exFAT", "ReFS"]).header("未选择时显示占位").placeholder("请选择文件系统").width(220.0);
            ui.select(&mut s.fmt3, &[tr!("自动"), "MBR".to_string(), "GPT".to_string()]).header("在下方弹出").below().width(200.0);
        });
        ui.row_gap(24.0, |ui| {
            let items: Vec<String> = (1..=120).map(|i| format!("{} {}", tr!("分区"), i)).collect();
            ui.select(&mut s.long, &items).header("长列表（可滚动）").width(200.0);
            ui.select(&mut s.disabled_sel, &[tr!("启用"), tr!("禁用")]).header("禁用状态").width(200.0).enabled(false);
        });
        ui.caption(&tr!("当前选择：{} / {} / {}", ["WIM", "ESD", "SWM", "GHO"][s.fmt], s.fmt2.map(|i| ["NTFS", "FAT32", "exFAT", "ReFS"][i]).unwrap_or("未选择"), ["自动", "MBR", "GPT"][s.fmt3]));
    });
}

fn page_table(ui: &mut Ui, s: &mut S) {
    header(ui, "表格", "点表头排序（再点一次降序、第三次取消），拖表头分隔线改列宽，Ctrl / Shift 多选，双击或回车确认。只画可见行，十万行也流畅。");
    let cols = [Column::new("盘符").width(90.0), Column::new("卷标").fill(1.0), Column::new("文件系统").width(110.0), Column::new("容量").width(110.0).right(), Column::new("可用").width(110.0).right(), Column::new("分区表").width(90.0).center()];
    let disks = &s.disks;
    let r = ui.table(&mut s.table, &cols, disks.len(), |i, c| { let d = &disks[i]; match c { 0 => d.letter.clone(), 1 => d.label.clone(), 2 => d.fs.clone(), 3 => d.size.clone(), 4 => d.free.clone(), _ => d.kind.clone() } }).checkboxes().height(360.0);
    let changed = r.changed();
    let _ = changed;
    if let Some(i) = s.table.take_activated() { ui.toast(&tr!("打开 {}", s.disks[i].letter), &s.disks[i].label, Severity::Info); }
    ui.row(|ui| {
        ui.caption(&tr!("已选 {} 项", s.table.selected.len()));
        if ui.link(&tr!("清除选择")).enabled(!s.table.selected.is_empty()).clicked() { s.table.selected.clear(); }
    });
    ui.section("十万行", |ui| {
        ui.toggle(&mut s.big_on, "显示 100,000 行的表格");
        if s.big_on {
            let cols = [Column::new("序号").width(100.0).right(), Column::new("名称").fill(2.0), Column::new("校验值").fill(1.0)];
            ui.table(&mut s.big, &cols, 100_000, |i, c| match c { 0 => (i + 1).to_string(), 1 => format!("file_{:06}.wim", i * 7919 % 100_000), _ => format!("{:08X}", (i as u64).wrapping_mul(2654435761) as u32) }).striped().height(320.0);
        }
    });
    let _ = CellAlign::Left;
}

fn page_steps(ui: &mut Ui, s: &mut S) {
    header(ui, "步骤条", "当前步变化时，连线的强调色会流到下一步。可设为可点击（点已完成的步骤回退）。");
    ui.card(|ui| {
        ui.steps(&mut s.step, &["选择镜像", "分区设置", "写入系统", "完成"]).descriptions(&["从本地或网络", "选择目标分区", "大约 5 分钟", ""]).error(s.step_err).clickable().fade_out(s.steps_fade);
        ui.row(|ui| {
            if ui.button(&tr!("上一步")).enabled(s.step > 0).clicked() { s.step -= 1; s.step_err = false; }
            if ui.primary(&tr!("下一步")).enabled(s.step < 4).clicked() { s.step += 1; s.step_err = false; }
            ui.checkbox(&mut s.step_err, &tr!("当前步出错"));
            // 步骤条淡出（fade_out）：0.167 秒淡完，之后不显示；再点恢复
            let faded = s.steps_fade.is_some();
            if ui.button(&if faded { tr!("恢复步骤条") } else { tr!("淡出步骤条") }).clicked() { s.steps_fade = if faded { None } else { Some(ui.now()) }; }
        });
    });
    ui.card(|ui| {
        ui.row_gap(48.0, |ui| {
            ui.steps(&mut s.vstep, &["下载", "解压", "校验", "安装"]).descriptions(&["1.2 GB", "约 30 秒", "SHA-256", ""]).vertical().width(220.0);
            ui.column(|ui| {
                ui.text(&tr!("纵向步骤条适合向导侧栏。"));
                ui.row(|ui| {
                    // 图标按钮用 Fluent 图标（不要用 ◀ ▶ 这类符号文字：Windows 会把它们回退成彩色 emoji）
                    if ui.icon_button('\u{E76B}').enabled(s.vstep > 0).tooltip("上一步").clicked() { s.vstep -= 1; }
                    if ui.icon_button('\u{E76C}').enabled(s.vstep < 4).tooltip("下一步").clicked() { s.vstep += 1; }
                });
            });
        });
    });
}

fn page_tooltip(ui: &mut Ui, s: &mut S) {
    header(ui, "提示", "任何控件都能加 .tooltip(\"文字\")。鼠标停 0.5 秒出现在指针上方（放不下就到下方），移开淡出；触屏长按出现。");
    ui.card(|ui| {
        ui.row(|ui| {
            if ui.button(&tr!("悬停我")).tooltip("这是一个简单的提示").clicked() { s.clicks += 1; }
            ui.button(&tr!("长文字提示")).tooltip("提示最宽 320，超出会自动换行。这里是一段比较长的说明文字，用来演示换行效果，以及中英文混排 Mixed English text 的情况。");
            ui.button(&tr!("禁用的按钮")).enabled(false).tooltip("禁用的控件也能显示提示");
            ui.tag(&tr!("标签也可以"), TagKind::Accent).tooltip("标签上的提示");
        });
        ui.caption(&tr!("按钮被点了 {} 次", s.clicks));
    });
}

fn page_tabs(ui: &mut Ui, s: &mut S) {
    header(ui, "选项卡 · 标签 · 分页", "选项卡切换时指示条“拉伸滑动”到新位置。");
    ui.card(|ui| {
        ui.tabs(&mut s.tab, &["常规", "高级", "日志", "关于"]);
        match s.tab {
            0 => { ui.text(&tr!("常规设置的内容。")); ui.checkbox(&mut s.inc, &tr!("启动时检查更新")); }
            1 => { ui.text(&tr!("高级设置的内容。")); ui.slider(&mut s.vol, 0.0, 100.0).width(240.0).header("压缩等级"); }
            2 => { ui.text(&tr!("这里可以放日志。")); }
            _ => { ui.text("FluentRS v17"); }
        }
    });
    ui.card(|ui| {
        ui.strong(&tr!("标签"));
        ui.wrap(|ui| {
            ui.tag(&tr!("默认"), TagKind::Neutral); ui.tag(&tr!("强调"), TagKind::Accent); ui.tag(&tr!("成功"), TagKind::Success); ui.tag(&tr!("警告"), TagKind::Warning); ui.tag(&tr!("错误"), TagKind::Error);
            let mut remove = None;
            for (i, t) in s.tags.iter().enumerate() { ui.keyed(t.clone(), |ui| { if ui.tag_closable(t, TagKind::Neutral).changed() { remove = Some(i); } }); }
            if let Some(i) = remove { s.tags.remove(i); }
        });
        ui.strong(&tr!("徽标"));
        ui.row(|ui| { ui.label(&tr!("通知")); ui.badge(Some(5)); ui.label(&tr!("更新")); ui.badge(Some(128)); ui.label(&tr!("在线")); ui.badge(None).severity(Severity::Success); });
        ui.strong(&tr!("分页"));
        ui.pagination(&mut s.page_no, 20);
        ui.caption(&tr!("第 {} 页", s.page_no + 1));
    });
}

fn page_basic(ui: &mut Ui, s: &mut S) {
    header(ui, "基础控件", "原有的 WinUI 复刻控件全部可以用一行代码放进新框架。");
    ui.card(|ui| {
        ui.wrap(|ui| { ui.button(&tr!("按钮")); ui.primary(&tr!("主按钮")); ui.button(&tr!("禁用")).enabled(false); ui.link(&tr!("超链接")); });
        ui.row_gap(24.0, |ui| { ui.checkbox(&mut s.inc, &tr!("复选框")); ui.checkbox3(&mut s.three, &tr!("三态复选框")); ui.toggle(&mut s.toggle, ""); });
        ui.radio(&mut s.radio, &[tr!("快速格式化"), tr!("完全格式化"), tr!("不格式化")]).header("格式化方式");
        ui.row_gap(24.0, |ui| { ui.slider(&mut s.vol, 0.0, 100.0).width(240.0).header("音量"); ui.number(&mut s.num, 1.0, 64.0).header("线程数").width(160.0); ui.rating(&mut s.rating); });
        ui.input(&mut s.name).header("输入框").placeholder("请输入").width(320.0);
        ui.input(&mut s.pw).header("密码").placeholder("请输入密码").width(320.0).password();
        ui.row(|ui| { ui.spinner(None); ui.progress(None).width(240.0); });
        ui.infobar(&tr!("提示"), &tr!("这是一个信息栏，可以关闭。"), Severity::Info);
        ui.infobar(&tr!("成功"), &tr!("操作已完成。"), Severity::Success);
    });
    // 折叠卡片（Expander）：默认是 WinUI Expander；加了说明或图标，头部就是 Win11 设置里那种卡片（SettingsExpander）
    ui.expander(&mut s.exp1, &tr!("高级选项"), |ui| {
        ui.checkbox(&mut s.exp_verify, &tr!("备份后校验"));
        ui.checkbox(&mut s.exp_shutdown, &tr!("完成后关机"));
    });
    ui.expander(&mut s.exp2, &tr!("备份设置"), |ui| {
        ui.select(&mut s.exp_level, &[tr!("快速"), tr!("标准"), tr!("最大")]).header(&tr!("压缩级别")).width(200.0);
        ui.number(&mut s.exp_split, 0.0, 65536.0).header(&tr!("分卷大小（MB，0 = 不分卷）")).width(200.0);
    }).description(&tr!("压缩级别与分卷大小")).icon('\u{E713}');
    // 头部右侧放开关（SettingsExpander 的 Content）：点开关只切换开关，点头部其余地方展开
    let on = s.auto_backup;
    ui.expander(&mut s.exp3, &tr!("自动备份"), |ui| {
        ui.checkbox(&mut s.auto_verify, &tr!("备份后校验")).enabled(on);
    }).description(&tr!("每天凌晨备份系统盘")).icon('\u{E823}').header_toggle(&mut s.auto_backup);
}

fn default_crumbs() -> Vec<String> { ["此电脑", "本地磁盘 (C:)", "Windows", "System32", "drivers", "etc"].iter().map(|s| s.to_string()).collect() }

fn page_menus(ui: &mut Ui, s: &mut S) {
    // 页眉面包屑（ui.page_breadcrumb）：子页面的层级画在页面标题的位置，点前面一级返回
    let levels: Vec<String> = ["按钮与菜单", "页眉面包屑", "第三级"].iter().take(s.sub + 1).map(|t| t.to_string()).collect();
    if let Some(i) = ui.page_breadcrumb(&levels) { s.sub = i; }
    header(ui, "按钮与菜单", "开关按钮、下拉按钮、拆分按钮与面包屑。菜单打开时边框从一半高度展开、内容滑出（MenuPopupThemeTransition）。");
    ui.card(|ui| {
        ui.subtitle(&tr!("开关按钮"));
        ui.row(|ui| {
            ui.toggle_button(&mut s.tb_bold, &tr!("加粗"));
            ui.toggle_button(&mut s.tb_italic, &tr!("倾斜"));
            ui.toggle_button(&mut s.tb_dis, &tr!("禁用")).enabled(false);
        });
        ui.caption(&tr!("加粗：{}，倾斜：{}", if s.tb_bold { tr!("开") } else { tr!("关") }, if s.tb_italic { tr!("开") } else { tr!("关") }));
    });
    ui.card(|ui| {
        ui.subtitle(&tr!("下拉按钮与拆分按钮"));
        let file = [
            MenuItem::new("新建备份").icon('\u{E710}').accel("Ctrl+N"),
            MenuItem::new("镜像管理").icon('\u{E7B8}'),
            MenuItem::new("下载驱动").icon('\u{E896}'),
            MenuItem::separator(),
            MenuItem::new("修复引导").icon('\u{E90F}').accel("Ctrl+R"),
            MenuItem::new("导出日志").enabled(false),
            MenuItem::new("设置").icon('\u{E713}'),
        ];
        let kinds = [MenuItem::new("完整备份"), MenuItem::new("增量备份"), MenuItem::new("差异备份")];
        ui.row(|ui| {
            if let Some(i) = ui.dropdown_button(&tr!("文件"), &file).chosen() { s.menu_result = tr!("菜单：{}", file[i].text); }
            let mut r = ui.split_button(&tr!("开始备份"), &kinds);
            if r.clicked() { s.menu_result = tr!("拆分按钮：主按钮"); }
            if let Some(i) = r.chosen() { s.menu_result = tr!("拆分按钮：{}", kinds[i].text); }
            ui.dropdown_button(&tr!("禁用"), &kinds).enabled(false);
        });
        if !s.menu_result.is_empty() { ui.caption(&tr!("结果：{}", s.menu_result)); }
    });
    ui.card(|ui| {
        ui.subtitle(&tr!("面包屑"));
        if let Some(i) = ui.breadcrumb(&s.crumbs).chosen() { s.crumbs.truncate(i + 1); }
        // 放不下时前面的段收进开头的“…”下拉（倒序列出）
        let narrow = default_crumbs();
        if let Some(i) = ui.breadcrumb(&narrow).width(300.0).chosen() { s.menu_result = tr!("面包屑：{}", narrow[i]); }
        if ui.button(&tr!("重置路径")).clicked() { s.crumbs = default_crumbs(); }
    });
    ui.card(|ui| {
        ui.subtitle(&tr!("带完成动画的按钮"));
        ui.text(&tr!("照 WinUI Gallery 的复制按钮：点击后图标缩小淡出、对勾弹出，约 1.4 秒后复原。"));
        ui.row(|ui| {
            if ui.feedback_button('\u{E8C8}', "").tooltip(&tr!("复制")).clicked() { s.menu_result = tr!("已复制"); }
            if ui.feedback_button('\u{E8C8}', &tr!("复制日志")).clicked() { s.menu_result = tr!("已复制日志"); }
        });
    });
    ui.card(|ui| {
        ui.subtitle(&tr!("页眉面包屑"));
        ui.text(&tr!("ui.page_breadcrumb 把子页面的层级画在页面标题的位置，前面各级可以点；外观照官方 BreadcrumbBar。"));
        ui.row(|ui| {
            if ui.button(&tr!("进入下一级")).enabled(s.sub < 2).clicked() { s.sub += 1; }
            if ui.button(&tr!("返回上一级")).enabled(s.sub > 0).clicked() { s.sub -= 1; }
        });
        ui.caption(&tr!("页眉层级：{}", s.sub + 1));
    });
}

fn page_dialog(ui: &mut Ui, s: &mut S) {
    header(ui, "对话框与通知", "对话框弹出时只做缩放与淡入的合成；通知从右下角滑入，几秒后自动消失（鼠标停在上面时不消失）。");
    ui.card(|ui| {
        ui.row(|ui| {
            if ui.button(&tr!("确认对话框")).clicked() { s.confirm = true; }
            if ui.button(&tr!("三个按钮")).clicked() { s.confirm2 = true; }
            if ui.button(&tr!("自定义内容")).clicked() { s.dlg3 = true; }
            if ui.button(&tr!("长文字对话框")).clicked() { s.long_dlg = true; }
        });
        // 纯文字内容放不下时：内容区滚动（滚轮、滚动条、触屏拖动），按钮行固定在底部
        let long: String = (1..=24).map(|i| tr!("第 {} 条：本软件按“现状”提供，不附带任何明示或暗示的保证。使用前请备份重要数据；因使用本软件造成的数据丢失，作者不承担责任。", i)).collect::<Vec<_>>().join("\n");
        if let Some(r) = ui.dialog(&mut s.long_dlg, &tr!("使用条款"), &long, &tr!("同意"), "", &tr!("取消")) {
            s.result = if r == 0 { tr!("已同意") } else { tr!("已取消") };
        }
        // 自定义内容的对话框：名称为空时“创建”不可用；内容里的输入框按 Enter = 按“创建”
        let can_ok = !s.dlg_name.trim().is_empty() && s.dlg_agree;
        let ok = tr!("创建");
        let (name, pw, agree, kind, tbl) = (&mut s.dlg_name, &mut s.dlg_pw, &mut s.dlg_agree, &mut s.dlg_kind, &mut s.dlg_tbl);
        let parts = [("C:", "Windows", "237 GB"), ("D:", "数据", "931 GB"), ("E:", "备份", "1.82 TB"), ("F:", "工具", "64 GB")];
        if let Some(r) = ui.dialog_with(&mut s.dlg3, &tr!("新建备份任务"), |ui| {
            ui.text(&tr!("填写任务名称，选择备份方式。"));
            ui.input(name).header(&tr!("任务名称")).placeholder(&tr!("例如：系统盘每周备份")).fill();
            ui.input(pw).header(&tr!("加密密码（可选）")).fill().password();
            ui.select(kind, &[tr!("完整备份"), tr!("增量备份"), tr!("差异备份")]).width(200.0).tooltip(&tr!("完整备份整个分区；增量 / 差异只备份变化的部分"));
            // 表格也能放进对话框（表体在控件自带的合成层里）
            ui.table(tbl, &[Column::new("分区").width(72.0), Column::new("卷标").fill(1.0), Column::new("大小").width(96.0)], parts.len(), |i, c| { let p = parts[i]; match c { 0 => p.0.into(), 1 => tr!(p.1), _ => p.2.into() } }).checkboxes().height(176.0);
            ui.checkbox(agree, &tr!("我已了解备份期间不能关机"));
            // 勾上后多一段说明：内容变高，对话框在 0.25 秒内平滑移到新的居中位置
            if *agree { ui.caption(&tr!("备份期间请保持电源连接；笔记本电脑电量低于 20% 时会暂停备份，接上电源后自动继续。")); }
        }, (ok.as_str(), can_ok), "", &tr!("取消")) {
            s.result = if r == 0 { tr!("已创建：{}", s.dlg_name) } else { tr!("已取消") };
        }
        if let Some(r) = ui.dialog(&mut s.confirm, &tr!("格式化分区？"), &tr!("分区 D: 上的所有数据都会被删除，此操作无法撤销。"), &tr!("格式化"), "", &tr!("取消")) {
            s.result = if r == 0 { tr!("已确认格式化") } else { tr!("已取消") };
        }
        if let Some(r) = ui.dialog(&mut s.confirm2, &tr!("保存更改？"), &tr!("关闭前要保存对设置的更改吗？"), &tr!("保存"), &tr!("不保存"), &tr!("取消")) {
            s.result = [tr!("保存"), tr!("不保存"), tr!("取消")][r as usize].clone();
        }
        if !s.result.is_empty() { ui.caption(&tr!("结果：{}", s.result)); }
    });
    ui.card(|ui| {
        ui.subtitle(&tr!("多窗口"));
        ui.text(&tr!("ui.window 打开同一进程里的子窗口；ui.set_window_visible 隐藏 / 显示主窗口（例如先只显示启动界面）。"));
        ui.row(|ui| {
            if ui.button(&tr!("打开子窗口")).clicked() { s.win_open = true; }
            if ui.button(&tr!("启动界面演示")).clicked() { s.splash = Some(ui.now()); s.splash_open = true; }
        });
        if s.win_open || s.win_clicks > 0 || !s.win_note.is_empty() { ui.caption(&tr!("子窗口：备注“{}”，点击 {} 次", s.win_note, s.win_clicks)); }
    });
    ui.card(|ui| {
        // 禁止关窗：标题栏关闭按钮与系统菜单“关闭”置灰，Alt+F4 无效（ui.quit() 不受影响）
        ui.toggle(&mut s.closable, "").labels(&tr!("允许关闭窗口"), &tr!("禁止关闭窗口"));
        ui.set_closable(s.closable);
    });
    ui.card(|ui| {
        ui.wrap(|ui| {
            if ui.button(&tr!("信息通知")).clicked() { ui.toast(&tr!("下载完成"), &tr!("Windows 11 24H2 镜像已保存"), Severity::Info); }
            if ui.button(&tr!("成功通知")).clicked() { ui.toast(&tr!("安装成功"), "", Severity::Success); }
            if ui.button(&tr!("警告通知")).clicked() { ui.toast(&tr!("磁盘空间不足"), &tr!("C: 剩余 2.1 GB"), Severity::Warning); }
            if ui.button(&tr!("错误通知")).clicked() { ui.toast(&tr!("写入失败"), &tr!("拒绝访问 (0x80070005)"), Severity::Error); }
        });
    });
}

fn page_settings(ui: &mut Ui, s: &mut S) {
    // 与 WinUI-Gallery 设置页相同的写法：左边标题 + 说明，右边下拉（App theme / Select which app theme to display）
    ui.card(|ui| {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.column_gap(2.0, |ui| { ui.text(&tr!("应用主题")); ui.caption(&tr!("选择要显示的应用主题")); });
            if ui.select(&mut s.theme, &[tr!("跟随系统"), tr!("浅色模式"), tr!("深色模式")]).width(200.0).changed() { ui.set_theme([ThemeMode::System, ThemeMode::Light, ThemeMode::Dark][s.theme]); }
        });
    });
    // 设置卡片里的紧凑开关（toggle(..).compact()：开关贴右、开 / 关文字在左）；打开后隐藏三页（ui.set_hidden_pages）
    ui.card(|ui| {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.column_gap(2.0, |ui| { ui.text(&tr!("精简导航")); ui.caption(&tr!("隐藏“表格”“步骤条”“提示”三页")); });
            ui.toggle(&mut s.compact_nav, "").compact();
        });
    });
    ui.set_hidden_pages(if s.compact_nav { &[2, 3, 4] } else { &[] });
    // 锁住导航（ui.set_nav_locked）：除当前页外的导航项与返回按钮不可用，窗格开合仍可用
    ui.card(|ui| {
        ui.grid(&[Col::Star(1.0), Col::Auto], |ui| {
            ui.column_gap(2.0, |ui| { ui.text(&tr!("锁住导航")); ui.caption(&tr!("正在执行操作时不能切到别的页面")); });
            ui.toggle(&mut s.nav_lock, "").compact();
        });
    });
    ui.set_nav_locked(s.nav_lock);
    ui.card(|ui| {
        ui.strong(&tr!("语言"));
        let langs = fluent::i18n::languages();
        let names: Vec<String> = langs.iter().map(|l| l.name.clone()).collect();
        if ui.select(&mut s.lang, &names).width(240.0).changed() { if let Some(l) = langs.get(s.lang) { fluent::i18n::set_language(&l.code); } }
        ui.caption(&tr!("语言包与 LetRecovery 同格式：{\"language\", \"author\", \"data\": {原文: 译文}}"));
    });
}

fn app() -> App<S> {
    let _ = fluent::i18n::add("en-US", EN_US);
    App::new("FluentRS Gallery").size(1180.0, 760.0)
        .page("开始", '\u{E80F}', pg(page_home))
        .page("下拉选择", '\u{E70D}', pg(page_select))
        .page("表格", '\u{E80A}', pg(page_table))
        .page("步骤条", '\u{E8FB}', pg(page_steps))
        .page("提示", '\u{E946}', pg(page_tooltip))
        .page("选项卡 · 标签 · 分页", '\u{E8EC}', pg(page_tabs))
        .page("基础控件", '\u{E713}', pg(page_basic))
        .page("对话框与通知", '\u{E8BD}', pg(page_dialog))
        .page("按钮与菜单", '\u{E712}', pg(page_menus))
        .footer_page("设置", '\u{E713}', pg(page_settings))
}

#[cfg(windows)]
fn main() { std::process::exit(app().run(S::default())); }

#[cfg(not(windows))]
fn main() { shots::run(); }

#[cfg(not(windows))]
mod shots {
    use super::*;
    use fluent::app::headless::Headless;
    /// 设置页（页脚）序号：主页面 9 个之后
    const SETTINGS_PAGE: usize = 9;
    use fluent::res::Theme;
    pub fn run() {
        let args: Vec<String> = std::env::args().collect();
        let dir = args.iter().position(|a| a == "--shots").and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| "shots".into());
        std::fs::create_dir_all(&dir).ok();
        let fdir = std::env::var("FLUENT_FONT_DIR").ok().map(std::path::PathBuf::from);
        let p = |n: &str| std::path::Path::new(&dir).join(n);
        let mut report = String::new();
        // 单独跑一个场景（调试用）：FLUENT_SCENARIO=<名字>
        if let Ok(sc) = std::env::var("FLUENT_SCENARIO") { scenario(&sc, fdir.as_deref(), &p); return; }
        for (theme, tn) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            let (cfg, build) = app().into_parts(S::default());
            let fonts = fluent::text::Fonts::load(fdir.as_deref());
            let mut h = Headless::new(cfg, build, 1180.0, 760.0, 1.5, theme, fonts);
            h.verify = true;
            for page in 0..10 {
                h.with_ctx(|r, cx| { let _ = cx; r.refresh(); });
                nav_to(&mut h, page);
                h.settle(1.5);
                h.save(&p(&format!("page{}_{}.png", page, tn)));
            }
            report.push_str(&format!("{tn}: verify mismatches {} (gpu-cache {}) over {} frames\n", h.mismatches, h.gpu_mismatches, h.times.len()));
        }
        // 交互场景（浅色 150%）
        let (cfg, build) = app().into_parts(S::default());
        let fonts = fluent::text::Fonts::load(fdir.as_deref());
        let mut h = Headless::new(cfg, build, 1180.0, 760.0, 1.5, Theme::Light, fonts);
        h.verify = true;
        nav_to(&mut h, 1); h.settle(1.0);
        // 第一个下拉：框在页面上的位置由布局决定，找到它
        let boxes = find_selects(&mut h);
        report.push_str(&format!("select boxes: {:?}\n", boxes));
        if let Some(b) = boxes.first() {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h - 16.0);
            h.move_to(x, y); h.settle(0.3); h.save(&p("select_hover.png"));
            h.click(x, y);
            for (i, t) in [0.016, 0.05, 0.1, 0.25].iter().enumerate() { let _ = i; h.now += 0.0; h.step(*t - if i == 0 { 0.0 } else { [0.016, 0.05, 0.1, 0.25][i - 1] }); h.save(&p(&format!("select_open_{:03}ms.png", (t * 1000.0) as i32))); }
            h.settle(0.5); h.save(&p("select_open.png"));
            h.move_to(x, y + 36.0); h.settle(0.3); h.save(&p("select_open_hover.png"));
            h.key(0x1B); h.step(0.08); h.save(&p("select_closing.png")); h.settle(0.5);
        }
        if let Some(b) = boxes.get(2) {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h - 16.0);
            h.click(x, y); h.step(0.08); h.save(&p("select_below_080ms.png")); h.settle(0.5); h.save(&p("select_below.png")); h.key(0x1B); h.settle(0.5);
        }
        if let Some(b) = boxes.get(3) {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h - 16.0);
            h.click(x, y); h.settle(0.5); h.save(&p("select_long.png"));
            h.wheel(x, y, -2.0); h.settle(0.5); h.save(&p("select_long_scrolled.png"));
            h.key(0x28); h.key(0x28); h.settle(0.3); h.save(&p("select_long_kbd.png"));
            h.key(0x0D); h.settle(0.5);
        }
        // 表格
        nav_to(&mut h, 2); h.settle(1.0);
        h.move_to(700.0, 300.0); h.settle(0.3); h.save(&p("table_hover.png"));
        h.click(700.0, 300.0); h.settle(0.3); h.save(&p("table_click.png"));
        h.wheel(700.0, 300.0, -3.0); h.step(0.1); h.save(&p("table_scroll_mid.png")); h.settle(0.5); h.save(&p("table_scrolled.png"));
        // 表头：悬停底色过渡（83 ms）、点一下排序（E74A / E74B 图标），再点两次回到原顺序
        if let Some((tr, _)) = find_tables(&h).first().copied() {
            let (hx, hy) = (tr.x + 300.0, tr.y + 18.0);
            h.move_to(hx, hy); h.step(0.04); h.save(&p("table_head_hover_040ms.png")); h.settle(0.3); h.save(&p("table_head_hover.png"));
            h.click(hx, hy); h.settle(0.3); h.save(&p("table_sorted.png"));
            h.click(hx, hy); h.settle(0.3); h.save(&p("table_sorted_desc.png"));
            h.click(hx, hy); h.settle(0.3);
        }
        // 十万行表（单选 + 斑马纹）：选中指示条的出现动画、按住已选中行时的收缩
        let tg = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::Track<fluent::toggle::ToggleSwitch>>()).map(|t| fluent::ext::Control::rect(t)).fold(None::<fluent::geom::Rect>, |a, r| match a { Some(b) if b.y > r.y => Some(b), _ => Some(r) });
        if let Some(t) = tg {
            let org = h.root.page_org;
            h.click(t.x + org.0 + 20.0, t.y + org.1 + t.h * 0.5); h.settle(0.6);
            for _ in 0..4 { h.wheel(1150.0, 500.0, -3.0); } h.settle(0.8);
            if let Some((r2, _)) = find_tables(&h).get(1).copied() {
                let (x, y) = (r2.x + 260.0, r2.y + 36.0 + 4.0 + 40.0 * 1.5);
                h.move_to(x, y); h.settle(0.3);
                h.click(x, y);
                let mut t_prev = 0.0;
                for t in [0.016, 0.040, 0.083, 0.120, 0.167] { h.step(t - t_prev); t_prev = t; h.save(&p(&format!("table_ind_{:03}ms.png", (t * 1000.0).round() as i32))); }
                h.settle(0.3); h.save(&p("table_ind.png"));
                h.input(fluent::ui::Input::Down(x, y, 1)); h.frame();
                h.step(0.040); h.save(&p("table_ind_press_040ms.png"));
                h.settle(0.3); h.save(&p("table_ind_pressed.png"));
                h.input(fluent::ui::Input::Up(x, y)); h.frame(); h.settle(0.4);
                h.key(0x28); h.step(0.04); h.save(&p("table_ind_key_040ms.png")); h.settle(0.4); h.save(&p("table_ind_key.png"));
            }
        }
        // 步骤条
        nav_to(&mut h, 3); h.settle(1.0);
        h.save(&p("steps.png"));
        // 提示
        nav_to(&mut h, 4); h.settle(1.0);
        if let Some(b) = find_button(&mut h, &tr!("悬停我")) {
            h.move_to(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.2);
            for _ in 0..40 { h.step(1.0 / 60.0); }
            h.save(&p("tooltip.png"));
        }
        if let Some(b) = find_button(&mut h, &tr!("长文字提示")) {
            h.move_to(b.x + b.w * 0.5, b.y + b.h * 0.5);
            for _ in 0..45 { h.step(1.0 / 60.0); }
            h.save(&p("tooltip_long.png"));
        }
        // 对话框
        nav_to(&mut h, 7); h.settle(1.0);
        if let Some(b) = find_button(&mut h, &tr!("确认对话框")) {
            perf(&mut h, &mut report, "dialog open (12 frames)", |h| { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); for _ in 0..12 { h.step(1.0 / 60.0); } });
            h.save(&p("dialog_200ms.png")); h.settle(1.0); h.save(&p("dialog.png")); if std::env::var_os("DBG").is_some() { for d in &h.last.draws { eprintln!("{:?}", d); } }
            h.key(0x1B); h.settle(1.0);
        }
        // 通知
        if let Some(b) = find_button(&mut h, &tr!("警告通知")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.step(0.016); }
        if let Some(b) = find_button(&mut h, &tr!("信息通知")) {
            perf(&mut h, &mut report, "toast slide-in (12 frames)", |h| { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); for _ in 0..12 { h.step(1.0 / 60.0); } });
            h.save(&p("toast_200ms.png")); h.settle(0.6); h.save(&p("toast.png"));
        }
        // 只有一行文字的通知（标题、无正文）：图标与文字竖直居中
        if let Some(b) = find_button(&mut h, &tr!("成功通知")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.6); h.save(&p("toast_single.png")); }
        // 性能：悬停按钮（底色过渡）、下拉展开、表格滚动
        nav_to(&mut h, 0); h.settle(1.0);
        if let Some(b) = find_button(&mut h, &tr!("取消")) {
            perf(&mut h, &mut report, "button hover fade (10 frames)", |h| { h.move_to(b.x + b.w * 0.5, b.y + b.h * 0.5); for _ in 0..10 { h.step(1.0 / 60.0); } });
        }
        nav_to(&mut h, 1); h.settle(1.0);
        let boxes = find_selects(&mut h);
        if let Some(b) = boxes.first() {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h - 16.0);
            h.move_to(1100.0, 700.0); h.settle(0.5);
            perf(&mut h, &mut report, "select open (16 frames)", |h| { h.click(x, y); for _ in 0..16 { h.step(1.0 / 60.0); } });
            perf(&mut h, &mut report, "select close (12 frames)", |h| { h.key(0x1B); for _ in 0..12 { h.step(1.0 / 60.0); } });
        }
        nav_to(&mut h, 2); h.settle(1.0);
        perf(&mut h, &mut report, "table wheel scroll (16 frames)", |h| { h.wheel(800.0, 400.0, -3.0); for _ in 0..16 { h.step(1.0 / 60.0); } });
        perf(&mut h, &mut report, "table row hover x3 (18 frames)", |h| { for k in 0..3 { h.move_to(800.0, 300.0 + 40.0 * k as f32); for _ in 0..5 { h.step(1.0 / 60.0); } } });
        perf(&mut h, &mut report, "table row click (16 frames)", |h| { h.click(800.0, 380.0); for _ in 0..15 { h.step(1.0 / 60.0); } });
        perf(&mut h, &mut report, "page wheel scroll (16 frames)", |h| { h.wheel(800.0, 700.0, -3.0); for _ in 0..16 { h.step(1.0 / 60.0); } });
        perf(&mut h, &mut report, "idle (30 frames)", |h| { for _ in 0..30 { h.step(1.0 / 60.0); } });
        // 导航栏折叠 / 展开（展开模式 ≥ 1008：栏宽立即变化，内容区 TranslateX + 窗格裁剪动画）
        {
            nav_to(&mut h, 2); h.settle(1.0);
            let tg = h.root.nav.as_ref().map(|n| n.toggle_rect()).unwrap_or_default();
            let (tx, ty) = (tg.x + tg.w * 0.5, tg.y + tg.h * 0.5);
            h.move_to(tx, ty); h.settle(0.5);
            perf(&mut h, &mut report, "nav collapse expanded (30 frames)", |h| { h.click(tx, ty); for _ in 0..30 { h.step(1.0 / 60.0); } });
            h.save(&p("nav_collapsed.png"));
            perf(&mut h, &mut report, "nav expand expanded (30 frames)", |h| { h.click(tx, ty); for _ in 0..30 { h.step(1.0 / 60.0); } });
        }
        // 紧凑模式（窗口 900 宽）：窗格浮起打开 / 关闭（裁剪动画 + 阴影）
        {
            let (cfg, build) = app().into_parts(S::default());
            let fonts = fluent::text::Fonts::load(fdir.as_deref());
            let mut hc = Headless::new(cfg, build, 900.0, 640.0, 1.5, Theme::Light, fonts);
            hc.verify = true;
            nav_to(&mut hc, 2); hc.settle(1.0);
            let tg = hc.root.nav.as_ref().map(|n| n.toggle_rect()).unwrap_or_default();
            let (tx, ty) = (tg.x + tg.w * 0.5, tg.y + tg.h * 0.5);
            hc.move_to(tx, ty); hc.settle(0.5);
            perf(&mut hc, &mut report, "nav open compact (30 frames)", |h| { h.click(tx, ty); for _ in 0..30 { h.step(1.0 / 60.0); } });
            hc.save(&p("nav_compact_open.png"));
            perf(&mut hc, &mut report, "nav close compact (30 frames)", |h| { h.click(tx, ty); for _ in 0..30 { h.step(1.0 / 60.0); } });
            report.push_str(&format!("compact: verify mismatches {} (gpu-cache {}) over {} frames\n", hc.mismatches, hc.gpu_mismatches, hc.times.len()));
        }
        report.push_str(&format!("interactive: verify mismatches {} (gpu-cache {}) over {} frames\n", h.mismatches, h.gpu_mismatches, h.times.len()));
        // ── 触屏（小窗口，页面可滚动）──────────────────────
        let (cfg, build) = app().into_parts(S::default());
        let fonts = fluent::text::Fonts::load(fdir.as_deref());
        let mut h = Headless::new(cfg, build, 1000.0, 560.0, 1.5, Theme::Light, fonts);
        h.verify = true;
        let ok = |rep: &mut String, name: &str, pass: bool, info: String| { rep.push_str(&format!("touch {:28} {}  {}\n", name, if pass { "PASS" } else { "FAIL" }, info)); };
        // 1. 轻点按钮 = 点击
        nav_to(&mut h, 4); h.settle(1.0);
        if let Some(b) = find_button(&mut h, &tr!("悬停我")) {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h * 0.5);
            h.touch(0, x, y); h.step(0.06); h.touch(2, x, y); h.settle(0.5);
            let t = find_text(&h, &tr!("按钮被点了 {} 次", 1));
            ok(&mut report, "tap clicks button", t, String::new());
            // 2. 从按钮上开始拖动 = 平移，不算点击
            h.touch(0, x, y); for k in 1..=8 { h.now += 1.0 / 60.0; h.touch(1, x, y - k as f32 * 12.0); } h.touch(2, x, y - 96.0); h.settle(1.0);
            let t = find_text(&h, &tr!("按钮被点了 {} 次", 1));
            ok(&mut report, "drag from button no click", t, String::new());
            // 3. 长按 = 显示提示（不需要悬停）
            h.touch(0, x, y); for _ in 0..50 { h.step(1.0 / 60.0); }
            h.save(&p("touch_longpress.png"));
            let shown = h.root.tip_visible();
            h.touch(2, x, y); h.settle(1.5);
            ok(&mut report, "long press shows tooltip", shown, String::new());
        }
        // 4. 页面快速滑动后惯性继续
        nav_to(&mut h, 6); h.settle(1.0);
        let max = h.root.max_scroll();
        let (x, y0) = (900.0, 480.0);
        h.touch(0, x, y0); for k in 1..=6 { h.now += 1.0 / 60.0; h.touch(1, x, y0 - k as f32 * 25.0); } let s_rel = h.root.scroll; h.touch(2, x, y0 - 150.0);
        for _ in 0..90 { h.step(1.0 / 60.0); }
        let s_end = h.root.scroll;
        ok(&mut report, "fling continues (inertia)", s_end > s_rel + 20.0 || (max - s_end).abs() < 1.0, format!("scroll at release {:.0} → {:.0} (max {:.0})", s_rel, s_end, max));
        h.save(&p("touch_fling.png"));
        // 5. 拖滑块改值，页面不动
        h.with_ctx(|r, _| { r.scroll = 0.0; }); h.with_ctx(|r, _| r.refresh()); h.settle(1.0);
        if let Some((th, v0)) = find_slider(&h) {
            let s0 = h.root.scroll;
            h.touch(0, th.0, th.1); for k in 1..=6 { h.now += 1.0 / 60.0; h.touch(1, th.0 + k as f32 * 10.0, th.1 + 2.0); } h.touch(2, th.0 + 60.0, th.1 + 2.0); h.settle(0.5);
            let v1 = find_slider(&h).map(|s| s.1).unwrap_or(v0);
            ok(&mut report, "slider drag changes value", v1 > v0 + 1.0 && (h.root.scroll - s0).abs() < 0.5, format!("value {:.1} → {:.1}, page scroll {:.0} → {:.0}", v0, v1, s0, h.root.scroll));
        }
        // 6. 表格内拖动滚表格，不滚页面
        nav_to(&mut h, 2); h.settle(1.0);
        if let Some(t) = find_table(&h) {
            let (x, y) = (t.0.x + t.0.w * 0.5, t.0.y + t.0.h * 0.6);
            let s0 = h.root.scroll;
            h.touch(0, x, y); for k in 1..=8 { h.now += 1.0 / 60.0; h.touch(1, x, y - k as f32 * 15.0); } h.touch(2, x, y - 120.0); h.settle(2.0);
            let t1 = find_table(&h).map(|t| t.1).unwrap_or(0.0);
            ok(&mut report, "pan inside table scrolls table", t1 > 100.0 && (h.root.scroll - s0).abs() < 0.5, format!("table scroll {:.0} → {:.0}, page scroll {:.0} → {:.0}", t.1, t1, s0, h.root.scroll));
            h.save(&p("touch_table.png"));
        }
        // 7. 下拉：轻点打开（触屏行高 48），在弹层里滑动，再轻点一项
        nav_to(&mut h, 1); h.settle(1.0);
        let boxes = find_selects(&mut h);
        if let Some(b) = boxes.get(3) {
            let (x, y) = (b.x + b.w * 0.5, b.y + b.h - 16.0);
            h.touch(0, x, y); h.step(0.05); h.touch(2, x, y); h.settle(0.6);
            let open = sel_state(&h, 3).map(|s| s.0).unwrap_or(false);
            h.save(&p("touch_select_open.png"));
            let sc0 = sel_state(&h, 3).map(|s| s.1).unwrap_or(0.0);
            h.touch(0, x, y + 60.0); for k in 1..=6 { h.now += 1.0 / 60.0; h.touch(1, x, y + 60.0 - k as f32 * 20.0); } h.touch(2, x, y - 60.0); h.settle(1.5);
            let (still_open, sc1, sel0) = sel_state(&h, 3).map(|s| (s.0, s.1, s.2)).unwrap_or((false, 0.0, None));
            h.save(&p("touch_select_scrolled.png"));
            h.touch(0, x, y + 20.0); h.step(0.05); h.touch(2, x, y + 20.0); h.settle(0.8);
            let (closed, sel1) = sel_state(&h, 3).map(|s| (!s.0, s.2)).unwrap_or((false, None));
            ok(&mut report, "tap opens select", open, String::new());
            ok(&mut report, "swipe scrolls select list", still_open && sc1 > sc0 + 30.0, format!("list scroll {:.0} → {:.0}", sc0, sc1));
            ok(&mut report, "tap item selects + closes", closed && sel1 != sel0, format!("selected {:?} → {:?}", sel0, sel1));
        }
        // ── 后台任务 + 键盘 + 通知期间点导航（Wine 实测时发现过一次导航没反应，这里复现同样的步骤）──
        {
            let (cfg, build) = app().into_parts(S::default());
            let fonts = fluent::text::Fonts::load(fdir.as_deref());
            let mut h = Headless::new(cfg, build, 1180.0, 760.0, 1.0, Theme::Light, fonts);
            h.verify = true;
            h.settle(1.0);
            let inp = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().map(|i| i.t.rect)).map(|r| (r.x + h.root.page_org.0 + 20.0, r.y + h.root.page_org.1 + r.h * 0.5));
            if let Some((x, y)) = inp { h.click(x, y); h.type_text("backup01"); h.settle(0.3); }
            let typed = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().map(|i| i.t.text.clone()));
            let btn = find_button(&mut h, &tr!("开始备份"));
            report.push_str(&format!("job: input at {:?} typed {:?}, button {:?}\n", inp, typed, btn));
            if let Some(b) = btn { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); }
            let t0 = std::time::Instant::now();
            let mut saw_progress = false;
            let mut saved_mid = false;
            while t0.elapsed().as_secs_f64() < 8.0 {
                h.step(1.0 / 60.0);
                std::thread::sleep(std::time::Duration::from_millis(10));
                if find_text_prefix(&h, "进度 ") { saw_progress = true; }
                // 进度过半时存一张（确定进度条两端的圆角）
                if saw_progress && !saved_mid && t0.elapsed().as_secs_f64() > 1.5 { h.save(&p("job_progress.png")); saved_mid = true; }
                if saw_progress && !find_text_prefix(&h, "进度 ") { break; }
            }
            let card_gone = !find_text_prefix(&h, "进度 ");
            report.push_str(&format!("job: progress shown {} / card removed after done {} ({:.1}s)\n", saw_progress, card_gone, t0.elapsed().as_secs_f64()));
            h.save(&p("job_done.png"));
            h.key(0x09); h.key(0x09); h.settle(0.3);
            // 点导航第 8 项（对话框与通知）
            let before = h.root.page;
            let item_y = nav_item_y(&h, 7);
            h.click(90.0, item_y); h.settle(1.0);
            report.push_str(&format!("nav click after job+tab: page {} -> {} (expect 7) {}\n", before, h.root.page, if h.root.page == 7 { "PASS" } else { "FAIL" }));
            for _ in 0..300 { h.step(1.0 / 60.0); }
            h.click(90.0, nav_item_y(&h, 0)); h.settle(1.0);
            report.push_str(&format!("nav click after toast expiry: page {} (expect 0) {}\n", h.root.page, if h.root.page == 0 { "PASS" } else { "FAIL" }));
            report.push_str(&format!("job: verify mismatches {} (gpu-cache {}) over {} frames\n", h.mismatches, h.gpu_mismatches, h.times.len()));
        }
        report.push_str(&format!("touch: verify mismatches {} (gpu-cache {}) over {} frames\n", h.mismatches, h.gpu_mismatches, h.times.len()));
        let n = h.times.len().max(1) as f64;
        let (a, b): (f64, f64) = h.times.iter().fold((0.0, 0.0), |s, t| (s.0 + t.0, s.1 + t.1));
        let mx = h.times.iter().map(|t| t.0 + t.1).fold(0.0, f64::max);
        report.push_str(&format!("frame: root {:.2} ms + compose {:.2} ms avg, max {:.2} ms; stats {:?}\n", a / n, b / n, mx, h.root.stats));
        std::fs::write(p("report.txt"), &report).ok();
        print!("{report}");
    }
    pub fn nav_to(h: &mut Headless, page: usize) {
        h.with_ctx(|r, cx| { if let Some(nv) = r.nav.as_mut() { nv.select(page, cx.now, false); } });
        // 通过点击导航项切换太依赖坐标；这里直接让根切页
        h.with_ctx(|r, _| { r.goto(page); });
        h.frame();
    }
    pub fn find_button(h: &mut Headless, text: &str) -> Option<fluent::geom::Rect> {
        let org = h.root.page_org;
        h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::ButtonW>().filter(|b| b.b.text == text).map(|b| b.b.rect)).map(|r| fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h))
    }
    /// 对一段操作计时：root.frame 平均 / 最大耗时与重画像素数
    pub fn perf(h: &mut Headless, rep: &mut String, label: &str, f: impl FnOnce(&mut Headless)) {
        let (n0, s0) = (h.times.len(), h.root.stats);
        f(h);
        let t = &h.times[n0..];
        let n = t.len().max(1) as f64;
        let avg = t.iter().map(|x| x.0).sum::<f64>() / n;
        let mx = t.iter().map(|x| x.0).fold(0.0, f64::max);
        let comp = t.iter().map(|x| x.1).sum::<f64>() / n;
        let s1 = h.root.stats;
        rep.push_str(&format!("{label:34} frames {:3}  root.frame avg {:6.3} ms max {:6.3} ms  cpu-compose avg {:6.3} ms  repaint px: page {} under/over {} layers {}\n", t.len(), avg, mx, comp, s1.page_px - s0.page_px, s1.uo_px - s0.uo_px, s1.pop_px - s0.pop_px));
    }
    pub fn find_text(h: &Headless, text: &str) -> bool {
        h.root.core.nodes.values().any(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::TextW>().map(|t| t.text == text).unwrap_or(false))
    }
    /// 第一个滑块：拇指中心（窗口 DIP）与当前值
    pub fn find_slider(h: &Headless) -> Option<((f32, f32), f64)> {
        let org = h.root.page_org;
        h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::Track<fluent::ext_b::slider::Slider>>().map(|t| {
            let s = &t.c;
            let f = ((s.value - s.minimum) / (s.maximum - s.minimum).max(1e-9)) as f32;
            let r = s.rect;
            ((r.x + org.0 + 10.0 + (r.w - 20.0) * f, r.y + org.1 + r.h * 0.5), s.value)
        }))
    }
    /// 页面上所有表格（窗口 DIP，按 y 排序）
    pub fn find_tables(h: &Headless) -> Vec<(fluent::geom::Rect, f32)> {
        let org = h.root.page_org;
        let mut v: Vec<(fluent::geom::Rect, f32)> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::table::TableW>().map(|t| (fluent::geom::Rect::new(t.rect.x + org.0, t.rect.y + org.1, t.rect.w, t.rect.h), t.scroll_pos()))).collect();
        v.sort_by(|a, b| a.0.y.partial_cmp(&b.0.y).unwrap_or(std::cmp::Ordering::Equal));
        v
    }
    pub fn find_table(h: &Headless) -> Option<(fluent::geom::Rect, f32)> {
        let org = h.root.page_org;
        h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::table::TableW>().map(|t| (fluent::geom::Rect::new(t.rect.x + org.0, t.rect.y + org.1, t.rect.w, t.rect.h), t.scroll_pos())))
    }
    /// 第 k 个下拉（按位置排序）的 (是否打开, 列表滚动, 选中项)
    pub fn sel_state(h: &Headless, k: usize) -> Option<(bool, f32, Option<usize>)> {
        let mut v: Vec<&fluent::app::select::SelectW> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::select::SelectW>()).collect();
        v.sort_by(|a, b| (a.rect().y as i32, a.rect().x as i32).cmp(&(b.rect().y as i32, b.rect().x as i32)));
        v.get(k).map(|s| (s.is_open(), s.scroll_pos(), s.selected()))
    }
    /// 以 prefix 开头的第一段文字
    pub fn text_like(h: &Headless, prefix: &str) -> String {
        h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::TextW>().filter(|t| t.text.starts_with(prefix)).map(|t| t.text.clone())).unwrap_or_default()
    }
    pub fn find_text_prefix(h: &Headless, prefix: &str) -> bool {
        h.root.core.nodes.values().any(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::TextW>().map(|t| t.text.starts_with(prefix)).unwrap_or(false))
    }
    /// 导航第 i 项的窗口 y（DIP）
    /// 页面上的紧凑开关（设置卡片里的），按从上到下排（页面坐标）
    pub fn compact_toggles(h: &Headless) -> Vec<fluent::geom::Rect> {
        let mut v: Vec<fluent::geom::Rect> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::Track<fluent::toggle::ToggleSwitch>>().filter(|t| t.c.compact).map(|t| t.c.rect)).collect();
        v.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
        v
    }
    pub fn nav_item_y(h: &Headless, i: usize) -> f32 { h.root.nav.as_ref().map(|n| { let r = n.item_rect(i); r.y + r.h * 0.5 }).unwrap_or(0.0) }
    /// 调试场景
    pub fn scenario(name: &str, fdir: Option<&std::path::Path>, p: &dyn Fn(&str) -> std::path::PathBuf) {
        use fluent::ui::Input;
        let theme = if name.ends_with("_light") { Theme::Light } else { Theme::Dark };
        let scale: f32 = std::env::var("FLUENT_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let (cfg, build) = app().into_parts(S::default());
        let fonts = fluent::text::Fonts::load(fdir);
        let mut h = Headless::new(cfg, build, 1180.0, 760.0, scale, theme, fonts);
        h.verify = true;
        match name.trim_end_matches("_light").trim_end_matches("_dark") {
            "lang" => {
                nav_to(&mut h, SETTINGS_PAGE); h.settle(1.0);
                let boxes = find_selects(&mut h);
                if let Some(b) = boxes.get(1) {
                    let (x, y) = (b.x + b.w * 0.5, b.y + b.h * 0.5);
                    h.click(x, y);
                    for (i, t) in [0.016f64, 0.05, 0.1, 0.25, 0.6].iter().enumerate() { let prev = if i == 0 { 0.0 } else { [0.016, 0.05, 0.1, 0.25, 0.6][i - 1] }; h.step(t - prev); h.save(&p(&format!("lang_open_{:03}ms.png", (t * 1000.0) as i32))); }
                    h.settle(0.5); h.save(&p("lang_open.png"));
                }
            }
            "theme" => {
                // 设置页：用主题下拉切换浅色 / 深色，量每一帧的耗时
                nav_to(&mut h, SETTINGS_PAGE); h.settle(1.0);
                for (k, label) in [(2usize, "dark"), (1, "light"), (2, "dark")] {
                    let boxes = find_selects(&mut h);
                    let Some(b) = boxes.first().copied() else { break };
                    h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.5);
                    // 弹层里第 k 项：用键盘选（Home + k 次 ↓ + 回车），与鼠标点同一路径（改选 → 关闭 → 应用写回）
                    h.key(0x24); for _ in 0..k { h.key(0x28); }
                    let n0 = h.times.len();
                    let t0 = std::time::Instant::now();
                    h.key(0x0D);
                    for _ in 0..6 { h.step(1.0 / 60.0); }
                    let ms: Vec<String> = h.times[n0..].iter().map(|t| format!("{:.1}+{:.1}", t.0, t.1)).collect();
                    eprintln!("theme -> {label}: frames {:?} wall {:.1} ms", ms, t0.elapsed().as_secs_f64() * 1000.0);
                    h.settle(0.5); h.save(&p(&format!("theme_{label}.png")));
                }
            }
            "toast" => {
                nav_to(&mut h, 7); h.settle(1.0);
                for b in ["警告通知", "信息通知", "成功通知"] {
                    if let Some(r) = find_button(&mut h, &tr!(b)) { h.click(r.x + r.w * 0.5, r.y + r.h * 0.5); h.step(0.05); }
                }
                h.settle(0.6); h.save(&p("toasts.png"));
            }
            "tip" => {
                // “提示”页的“悬停我”
                nav_to(&mut h, 4); h.settle(1.0);
                if let Some(r) = find_button(&mut h, &tr!("悬停我")) {
                    h.move_to(r.x + r.w * 0.5, r.y + r.h * 0.5);
                    h.step(0.55); h.step(0.016); h.save(&p("tip_016ms.png"));
                    h.step(0.1); h.save(&p("tip_120ms.png"));
                    h.settle(0.4); h.save(&p("tip.png"));
                }
            }
            "tabs" => {
                nav_to(&mut h, 5); h.settle(1.0);
                let org = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::tabs::TabsW>().map(|t| t.rect));
                if let Some(r) = r {
                    let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                    eprintln!("tabs rect {} {} {} {}", r.x, r.y, r.w, r.h);
                    h.save(&p("tabs_0.png"));
                    let iw = r.w / 4.0;
                    h.click(r.x + iw * 3.5, r.y + r.h * 0.5);
                    let mut t = 0.0;
                    for k in [0.05f64, 0.15, 0.25, 0.35, 0.45, 0.7] { h.step(k - t); t = k; h.save(&p(&format!("tabs_to3_{:03}ms.png", (k * 1000.0) as i32))); }
                    h.move_to(r.x + iw * 1.5, r.y + r.h * 0.5); h.step(0.05); h.save(&p("tabs_hover1.png"));
                    h.click(r.x + iw * 1.5, r.y + r.h * 0.5);
                    t = 0.0;
                    for k in [0.05f64, 0.15, 0.25, 0.35, 0.7] { h.step(k - t); t = k; h.save(&p(&format!("tabs_to1_{:03}ms.png", (k * 1000.0) as i32))); }
                }
            }
            "pager" => {
                nav_to(&mut h, 5); h.settle(1.0);
                let org = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::misc::PagerW>().map(|t| t.rect));
                if let Some(r) = r {
                    let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                    eprintln!("pager rect {} {} {} {}", r.x, r.y, r.w, r.h);
                    h.save(&p("pager_0.png"));
                    // 点“3”：指示条从 1 滑到 3
                    h.click(r.x + 80.0 + 2.0 * 37.0 + 16.0, r.y + 20.0);
                    let mut t = 0.0;
                    for k in [0.03f64, 0.1, 0.2, 0.4] { h.step(k - t); t = k; h.save(&p(&format!("pager_to3_{:03}ms.png", (k * 1000.0) as i32))); }
                    // 悬停“2”
                    h.move_to(r.x + 80.0 + 37.0 + 16.0, r.y + 20.0); h.step(0.05); h.save(&p("pager_hover2.png"));
                    // 下一页两次 → 第 5 页（居中样式）
                    let r2 = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::misc::PagerW>().map(|t| t.rect)).unwrap_or(r);
                    let r2 = fluent::geom::Rect::new(r2.x + org.0, r2.y + org.1, r2.w, r2.h);
                    h.click(r2.right() - 60.0, r2.y + 20.0); h.settle(0.5);
                    let r3 = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::misc::PagerW>().map(|t| t.rect)).unwrap_or(r);
                    let r3 = fluent::geom::Rect::new(r3.x + org.0, r3.y + org.1, r3.w, r3.h);
                    h.click(r3.right() - 60.0, r3.y + 20.0); h.settle(0.5); h.save(&p("pager_p5.png"));
                    // 末页
                    let r4 = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::misc::PagerW>().map(|t| t.rect)).unwrap_or(r);
                    let r4 = fluent::geom::Rect::new(r4.x + org.0, r4.y + org.1, r4.w, r4.h);
                    h.click(r4.right() - 20.0, r4.y + 20.0); h.settle(0.6); h.save(&p("pager_last.png"));
                }
            }
            "ctxmenu" => {
                // 基础控件页的输入框：点进去、Ctrl+A 全选，剪贴板里放点文字 → 右键 → 菜单有 剪切 / 复制 / 粘贴 / 全选
                h.root.host = fluent::ui::Host { clip_get: Box::new(|| Some("剪贴板".to_string())), clip_set: Box::new(|_| {}) };
                nav_to(&mut h, 6); h.settle(1.0);
                let org = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().map(|t| t.t.rect));
                if let Some(r) = r {
                    let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                    eprintln!("input rect {} {} {} {}", r.x, r.y, r.w, r.h);
                    let (x, y) = (r.x + 40.0, r.y + r.h * 0.5);
                    h.click(x, y);
                    for c in "FluentRS".chars() { h.input(fluent::ui::Input::Char(c)); }
                    h.input(fluent::ui::Input::Key { vk: 0x41, down: true, shift: false, ctrl: true });
                    h.input(fluent::ui::Input::Key { vk: 0x41, down: false, shift: false, ctrl: true });
                    h.settle(0.3);
                    h.with_ctx(|r, cx| r.right_down(cx));
                    let ok = h.with_ctx(|r, cx| r.context_menu(Some((x, y)), cx));
                    eprintln!("context menu opened: {ok}");
                    let mut t = 0.0;
                    for k in [0.016f64, 0.05, 0.2] { h.step(k - t); t = k; h.save(&p(&format!("ctx_{:03}ms.png", (k * 1000.0) as i32))); }
                    // 悬停第二项（复制）
                    h.move_to(x + 40.0, y + 3.0 + 36.0 * 1.5); h.step(0.1); h.save(&p("ctx_hover.png"));
                    // 键盘 ↓ 再 Esc 关闭
                    h.key(0x28); h.step(0.1); h.save(&p("ctx_key.png"));
                    h.key(0x1B); h.step(0.04); h.save(&p("ctx_closing.png")); h.settle(0.3); h.save(&p("ctx_closed.png"));
                    // 键盘打开（Shift+F10 的路径）后执行“剪切”
                    let ok2 = h.with_ctx(|r, cx| r.context_menu(None, cx));
                    h.settle(0.3); h.save(&p("ctx_kbd.png"));
                    h.key(0x28); h.key(0x0D); h.settle(0.4); h.save(&p("ctx_after_cut.png"));
                    eprintln!("kbd menu opened: {ok2}; open now: {}", h.root.context_open());
                }
            }
            "tablescroll" => {
                // 表格内滚轮滚动 vs 页面滚轮滚动：逐帧耗时（root.frame + CPU 合成）与页面层重画像素
                h.verify = std::env::var_os("FLUENT_VERIFY").is_some();
                nav_to(&mut h, 2); h.settle(1.0);
                let org = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::table::TableW>().map(|t| t.rect)).unwrap_or_default();
                let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                eprintln!("table rect {} {} {} {}", r.x, r.y, r.w, r.h);
                h.save(&p("table.png"));
                let run = |h: &mut Headless, x: f32, y: f32, label: &str| {
                    h.move_to(x, y); h.settle(0.6);
                    let n0 = h.times.len();
                    let px0 = h.root.stats.page_px;
                    h.input(fluent::ui::Input::Wheel(x, y, -1.0, false));
                    for _ in 0..20 { h.step(1.0 / 60.0); }
                    let t = &h.times[n0..];
                    let avg = |f: &dyn Fn(&(f64, f64)) -> f64| t.iter().map(|x| f(x)).sum::<f64>() / t.len().max(1) as f64;
                    let mx = t.iter().map(|x| x.0 + x.1).fold(0.0, f64::max);
                    eprintln!("{label}: frames {} avg frame {:.2} ms + compose {:.2} ms, max total {:.2} ms, page px repainted {}", t.len(), avg(&|x| x.0), avg(&|x| x.1), mx, h.root.stats.page_px - px0);
                    h.save(&p(&format!("{}.png", label.replace(' ', "_"))));
                };
                run(&mut h, r.x + r.w * 0.5, r.y + r.h * 0.6, "table wheel");
                for k in 0..6 { run(&mut h, r.x + r.w * 0.5, r.y + r.h * 0.6, &format!("table wheel {}", k + 2)); }
                for k in 0..3 { h.move_to(r.x + r.w * 0.5, r.y + r.h * 0.6); h.input(fluent::ui::Input::Wheel(r.x + r.w * 0.5, r.y + r.h * 0.6, 2.0, false)); for _ in 0..20 { h.step(1.0 / 60.0); } h.save(&p(&format!("table_up{}.png", k))); }
                // 悬停 / 点选一行（表体层只重画那一行）
                h.move_to(r.x + r.w * 0.5, r.y + 36.0 + 4.0 + 40.0 * 2.5); h.step(0.05); h.save(&p("table_hover.png"));
                h.click(r.x + r.w * 0.5, r.y + 36.0 + 4.0 + 40.0 * 2.5); h.settle(0.4); h.save(&p("table_click.png"));
                run(&mut h, r.x + r.w * 0.5, r.y - 30.0, "page wheel");
                h.save(&p("table_after.png"));
            }
            "tablehead" => {
                nav_to(&mut h, 2); h.settle(1.0);
                let org = h.root.page_org;
                let r = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::table::TableW>().map(|t| t.rect)).unwrap_or_default();
                let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                h.save(&p("head_0.png"));
                // 点“容量”排序（升序），再悬停“文件系统”、列宽拖动柄；列位置取 TableW::col_bounds
                let xs: Vec<(f32, f32)> = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::table::TableW>().map(|t| t.col_bounds())).unwrap_or_default();
                let xs: Vec<(f32, f32)> = xs.iter().map(|(x, w)| (x + org.0, *w)).collect();
                if xs.len() >= 4 {
                    let y = r.y + 18.0;
                    h.click(xs[3].0 + xs[3].1 * 0.5, y); h.settle(0.4);
                    h.move_to(xs[2].0 + xs[2].1 * 0.5, y); h.settle(0.3); h.save(&p("head_sorted_hover.png"));
                    h.move_to(xs[1].0 + xs[1].1, y); h.settle(0.3); h.save(&p("head_sizer_hover.png"));
                }
            }
            "mem" => {
                // 各页、各缩放下的像素缓冲内存（不含字体与显卡）
                h.verify = false;
                for page in 0..10 {
                    nav_to(&mut h, page); h.settle(0.8);
                    let st = h.root.mem_stats();
                    let total: usize = st.iter().map(|x| x.1).sum();
                    let detail: Vec<String> = st.iter().filter(|x| x.1 > 0).map(|(k, v)| format!("{k} {:.1}", *v as f64 / 1048576.0)).collect();
                    eprintln!("page {page}: total {:.1} MB  [{}]  extent {:.0}", total as f64 / 1048576.0, detail.join(", "), h.root.extent.1);
                }
            }
            "themetoast" => {
                // 先弹两条通知，再到设置页切主题：页面、按钮、通知都要跟着变
                nav_to(&mut h, 7); h.settle(0.6);
                for b in ["信息通知", "成功通知"] { if let Some(r) = find_button(&mut h, &tr!(b)) { h.click(r.x + r.w * 0.5, r.y + r.h * 0.5); h.step(0.05); } }
                nav_to(&mut h, SETTINGS_PAGE); h.settle(0.4);
                h.save(&p("before.png"));
                let boxes = find_selects(&mut h);
                if let Some(b) = boxes.first().copied() {
                    let k = if theme == Theme::Light { 2 } else { 1 };
                    h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.4);
                    h.key(0x24); for _ in 0..k { h.key(0x28); }
                    h.key(0x0D); h.step(1.0 / 60.0); h.save(&p("after_1frame.png"));
                    h.settle(0.5); h.save(&p("after.png"));
                }
            }
            "tipstuck" => {
                // 像真实消息循环一样：只在 root.animating() 为真时出帧（60 Hz），看提示最后画出来的不透明度
                nav_to(&mut h, 4); h.settle(1.0);
                if let Some(r) = find_button(&mut h, &tr!("悬停我")) {
                    h.move_to(r.x + r.w * 0.5, r.y + r.h * 0.5);
                    // 悬停 0.5 s 后出现：先按 0.5 s 一步唤醒（真实循环靠定时器 next_wake）
                    h.step(0.51);
                    let mut frames = 0;
                    loop {
                        let busy = h.with_ctx(|r, cx| r.animating(cx));
                        if !busy || frames > 200 { break; }
                        h.step(1.0 / 60.0); frames += 1;
                    }
                    let op = h.last.draws.iter().filter(|d| matches!(d.layer, fluent::app::compose::LayerId::Pop(l) if l == 0x7100_0001)).map(|d| d.opacity).fold(-1.0f32, f32::max);
                    eprintln!("tooltip: loop stopped after {frames} frames; last drawn opacity {op:.3}");
                    h.save(&p("tip_after_loop.png"));
                }
            }
            "lricons" => {
                // v20 随包矢量：E770 System / E7B8 Package / E896 Download / E90F Repair / E772 Devices，16 / 20 / 24 三个字号
                h.verify = false;
                let dark = theme == Theme::Dark;
                h.with_ctx(|_, cx| {
                    let s = cx.scale;
                    let mut cv = fluent::canvas::Canvas::new((260.0 * s) as u32, (110.0 * s) as u32, s);
                    cv.clear(if dark { 0xFF20_2020 } else { 0xFFF3_F3F3 });
                    let fg = if dark { 0xFFFF_FFFF } else { 0xE400_0000 };
                    for (k, g) in ['\u{E770}', '\u{E7B8}', '\u{E896}', '\u{E90F}', '\u{E772}'].iter().enumerate() {
                        for (j, sz) in [16.0f32, 20.0, 24.0].iter().enumerate() {
                            let (x, y) = (12.0 + k as f32 * 48.0, 10.0 + j as f32 * 32.0);
                            match cx.fonts.icon(*g, *sz) {
                                Some(fluent::text::IconSrc::Vector(vi)) => cx.fonts.draw_vector_icon(&mut cv, vi, x, y, *sz, fg),
                                Some(fluent::text::IconSrc::Glyph(gs, fi)) => { let (asc, _, _) = cx.fonts.line_of(fi, *sz); cx.fonts.draw(&mut cv, &gs, x, y + asc, fg, None); }
                                None => eprintln!("U+{:04X} {sz}: 没有图标", *g as u32),
                            }
                        }
                    }
                    fluent::png::save(&cv, &p("lr_icons.png"));
                });
            }
            "password" => {
                // 密码框：圆点、按住显示密码按钮显示明文、Ctrl+C / Ctrl+X 不进剪贴板、右键菜单只有粘贴 / 全选、输入法关闭、双击全选
                use std::{cell::RefCell, rc::Rc};
                let copied: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
                let c2 = copied.clone();
                h.root.host = fluent::ui::Host { clip_get: Box::new(|| Some("粘贴的文字".into())), clip_set: Box::new(move |t: &str| c2.borrow_mut().push(t.to_string())) };
                nav_to(&mut h, 6); h.settle(0.6);
                let org = h.root.page_org;
                let pw = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().filter(|w| w.t.password).map(|w| w.t.rect));
                let Some(r) = pw else { eprintln!("没有找到密码框"); return };
                let r = fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h);
                h.click(r.x + 40.0, r.bottom() - 16.0);
                h.type_text("Secret123"); h.settle(0.3);
                eprintln!("ime_allowed（焦点在密码框）= {}", h.root.ime_allowed());
                h.save(&p("pw_typed.png"));
                // 显示密码按钮：框右端、与框等高的方块
                let (bx, by) = (r.right() - 16.0, r.bottom() - 16.0);
                h.move_to(bx, by); h.input(Input::Down(bx, by, 1)); h.frame(); h.settle(0.1);
                h.save(&p("pw_reveal_pressed.png"));
                h.input(Input::Up(bx, by)); h.frame(); h.settle(0.1);
                h.save(&p("pw_released.png"));
                // Alt+F8：按下显示明文、F8 抬起恢复（平台层收到 WM_SYSKEYDOWN / WM_SYSKEYUP 后调用的就是这两个方法）
                let peek_on = h.with_ctx(|root, _| root.password_peek(true)); h.frame(); h.settle(0.1);
                h.save(&p("pw_alt_f8.png"));
                let shown = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().filter(|w| w.t.password).map(|w| w.t.revealed));
                let peek_off = h.with_ctx(|root, _| root.password_peek(false)); h.frame(); h.settle(0.1);
                let hidden = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().filter(|w| w.t.password).map(|w| !w.t.revealed));
                eprintln!("Alt+F8：按下处理 {peek_on} 显示明文 {:?}；抬起处理 {peek_off} 恢复圆点 {:?}", shown, hidden);
                // Ctrl+A、Ctrl+C、Ctrl+X
                for vk in [0x41u32, 0x43, 0x58] { h.input(Input::Key { vk, down: true, shift: false, ctrl: true }); h.input(Input::Key { vk, down: false, shift: false, ctrl: true }); h.frame(); }
                eprintln!("Ctrl+C / Ctrl+X 写进剪贴板的内容：{:?}", copied.borrow());
                let opened = h.with_ctx(|root, cx| root.context_menu(Some((r.x + 40.0, r.bottom() - 16.0)), cx));
                eprintln!("右键菜单 {opened}：{}", h.root.ctx_diag);
                h.settle(0.4); h.save(&p("pw_ctxmenu.png"));
                h.key(0x1B); h.settle(0.3);
                // 双击：全选（不按词）
                h.input(Input::Down(r.x + 40.0, r.bottom() - 16.0, 2)); h.input(Input::Up(r.x + 40.0, r.bottom() - 16.0)); h.frame();
                let sel = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().filter(|w| w.t.password).map(|w| (w.t.anchor, w.t.caret, w.t.text.len())));
                eprintln!("双击后 (anchor, caret, len) = {:?}", sel);
            }
            "dlgwith" => {
                // 自定义内容对话框：初始焦点、按钮禁用、Tab 顺序、提示、表格、内容里的下拉、Enter 触发默认按钮、Esc 关闭
                nav_to(&mut h, 7); h.settle(0.6);
                let open = |h: &mut Headless| { if let Some(b) = find_button(h, &tr!("自定义内容")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); } h.settle(0.6); };
                let report = |h: &Headless, tag: &str| {
                    let nodes = h.root.dialog_nodes();
                    let foc = h.root.focus.map(|f| if nodes.contains(&f) { format!("内容第 {} 个节点", nodes.iter().position(|x| *x == f).unwrap_or(0)) } else { "页面".into() }).unwrap_or_else(|| "无".into());
                    eprintln!("[{tag}] 面板 {:?} 焦点 {foc} 按钮 {:?}", h.root.dialog_panel(), h.root.dialog_buttons().iter().map(|b| (b.0, b.2, b.3)).collect::<Vec<_>>());
                };
                // 内容里第 k 个某类控件的窗口矩形
                fn body_rect<T: 'static>(h: &Headless, k: usize, pick: impl Fn(&T) -> fluent::geom::Rect) -> Option<fluent::geom::Rect> {
                    let pn = h.root.dialog_panel()?;
                    let r = h.root.dialog_nodes().iter().filter_map(|i| h.root.core.get(*i).and_then(|n| n.w.as_any().downcast_ref::<T>()).map(&pick)).nth(k)?;
                    Some(fluent::geom::Rect::new(r.x + pn.x, r.y + pn.y, r.w, r.h))
                }
                let center = |r: fluent::geom::Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);
                open(&mut h);
                report(&h, "打开");
                h.save(&p("dlg_open.png"));
                h.type_text("系统盘周备份");
                if let Some(r) = body_rect::<fluent::app::widgets::InputW>(&h, 1, |w| w.t.rect) { h.click(r.x + 40.0, r.bottom() - 16.0); h.type_text("pw"); }
                if let Some(r) = body_rect::<fluent::app::widgets::CheckW>(&h, 0, |w| fluent::ext::Control::rect(w)) { let (x, y) = (r.x + 10.0, r.y + r.h * 0.5); h.click(x, y); }
                h.settle(0.4);
                report(&h, "填好");
                // 提示：悬停在下拉上 0.6 秒
                if let Some(r) = body_rect::<fluent::app::select::SelectW>(&h, 0, |w| fluent::ext::Control::rect(w)) { let (x, y) = center(r); h.move_to(x, y); for _ in 0..50 { h.step(1.0 / 60.0); } eprintln!("下拉上的提示可见：{}", h.root.tip_visible()); }
                h.save(&p("dlg_tooltip.png"));
                // 表格：点第 2 行，看选中与重画
                if let Some(r) = body_rect::<fluent::app::table::TableW>(&h, 0, |w| fluent::ext::Control::rect(w)) { h.click(r.x + r.w * 0.5, r.y + 40.0 + 36.0 + 16.0); h.settle(0.3); }
                h.save(&p("dlg_filled.png"));
                // 内容里的下拉：点开（浮层画在对话框之上）
                if let Some(r) = body_rect::<fluent::app::select::SelectW>(&h, 0, |w| fluent::ext::Control::rect(w)) {
                    let (x, y) = center(r); h.click(x, y); h.settle(0.5);
                    h.save(&p("dlg_select_open.png"));
                    h.key(0x28); h.key(0x0D); h.settle(0.4);
                }
                // 回到名称框按 Enter：触发“创建”
                if let Some(r) = body_rect::<fluent::app::widgets::InputW>(&h, 0, |w| w.t.rect) { h.click(r.x + 60.0, r.bottom() - 16.0); }
                report(&h, "点回名称框");
                h.key(0x0D); h.settle(0.6);
                eprintln!("Enter 后对话框 {:?}，结果文字：{}", h.root.dialog_panel(), if find_text_prefix(&h, &tr!("结果：{}", tr!("已创建：{}", "系统盘周备份"))) { "已创建" } else { "（没有找到）" });
                h.save(&p("dlg_after_enter.png"));
                // 再开，按 Esc 关闭
                open(&mut h);
                report(&h, "再次打开");
                h.key(0x1B); h.settle(0.6);
                eprintln!("Esc 后对话框 {:?}，结果“已取消”：{}", h.root.dialog_panel(), find_text_prefix(&h, &tr!("结果：{}", tr!("已取消"))));
                // 禁用的“创建”：清空名称后按 Enter 不关
                open(&mut h);
                h.input(Input::Key { vk: 0x41, down: true, shift: false, ctrl: true }); h.frame(); h.key(0x08); h.settle(0.3);
                report(&h, "清空名称");
                h.save(&p("dlg_disabled.png"));
                h.key(0x0D); h.settle(0.5);
                eprintln!("名称为空时 Enter 后对话框仍打开：{}", h.root.dialog_panel().is_some());
                h.key(0x1B); h.settle(0.6);
            }
            "lrapi" => {
                // LetRecovery Next 的 P1 接口：页面标题改写 / 隐藏、row_top / grid_top、信息栏操作按钮、图片、外部翻译函数
                struct T { acted: u32 }
                let img = {
                    let (w, hh) = (96u32, 64u32);
                    let mut d = vec![0u8; (w * hh * 4) as usize];
                    for y in 0..hh { for x in 0..w { let i = ((y * w + x) * 4) as usize; d[i] = (x * 255 / w) as u8; d[i + 1] = (y * 255 / hh) as u8; d[i + 2] = 200; d[i + 3] = if (x / 8 + y / 8) % 2 == 0 { 255 } else { 140 }; } }
                    fluent::canvas::Image::from_rgba(w, hh, d).expect("image")
                };
                let app = App::new("LR API").size(900.0, 640.0)
                    .page("标题改写", '\u{E770}', move |ui, s: &mut T| {
                        ui.set_page_title("自定义页面标题");
                        ui.card(|ui| {
                            ui.row_top(|ui| { ui.column(|ui| { ui.strong("row_top：多行说明"); ui.caption("第二行"); ui.caption("第三行"); }); ui.button("顶端对齐"); });
                            ui.row(|ui| { ui.column(|ui| { ui.strong("row：多行说明"); ui.caption("第二行"); ui.caption("第三行"); }); ui.button("居中（原样）"); });
                            ui.grid_top(&[Col::Auto, Col::Star(1.0)], |ui| { ui.column(|ui| { ui.text("grid_top 左 1"); ui.text("左 2"); ui.text("左 3"); }); ui.button("网格顶端"); });
                            ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| { ui.column(|ui| { ui.text("grid 左 1"); ui.text("左 2"); ui.text("左 3"); }); ui.button("网格居中（原样）"); });
                        });
                        if ui.infobar("有可用更新", "新版本已发布，建议现在更新。", Severity::Info).action("立即更新").action_clicked() { s.acted += 1; }
                        ui.row(|ui| { ui.image(&img); ui.image(&img).size(48.0, 48.0); ui.caption(&format!("操作按钮点击 {} 次", s.acted)); });
                    })
                    .page("隐藏标题", '\u{E7B8}', |ui, _s: &mut T| { ui.hide_page_title(); ui.card(|ui| { ui.text("这一页不显示页面标题，内容从标题的位置开始。"); }); });
                let (cfg, build) = app.into_parts(T { acted: 0 });
                let mut h2 = Headless::new(cfg, build, 900.0, 640.0, scale, theme, fluent::text::Fonts::load(fdir));
                h2.verify = true;
                h2.settle(0.6);
                h2.save(&p("lr_title_align_image.png"));
                eprintln!("页面标题：{:?}", h2.root.nav.as_ref().map(|n| n.header.clone()));
                // 点信息栏的操作按钮
                let org = h2.root.page_org;
                let act = h2.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InfoW>().and_then(|w| w.b.action_rect));
                if let Some(r) = act {
                    let (x, y) = (r.x + org.0 + r.w * 0.5, r.y + org.1 + r.h * 0.5);
                    h2.click(x, y); h2.settle(0.3); h2.click(x, y); h2.settle(0.3);
                    eprintln!("操作按钮 {:?}；点两次后：{}", r, if find_text(&h2, "操作按钮点击 2 次") { "计数 2" } else { "计数不对" });
                    h2.save(&p("lr_infobar_action.png"));
                } else { eprintln!("没有找到操作按钮"); }
                h2.with_ctx(|r, cx| { if let Some(nv) = r.nav.as_mut() { nv.select(1, cx.now, false); } r.goto(1); });
                h2.frame(); h2.settle(0.6);
                eprintln!("隐藏标题页：header {:?}，页面原点 {:?}", h2.root.nav.as_ref().map(|n| n.header.clone()), h2.root.page_org);
                h2.save(&p("lr_hidden_title.png"));
                // 外部翻译函数：右键菜单标签与 tr! 都经过它
                fluent::i18n::set_translator(Some(Box::new(|t: &str| match t { "剪切" => Some("Ausschneiden".into()), "全选" => Some("Alles auswählen".into()), "粘贴" => Some("Einfügen".into()), _ => None })));
                let m = fluent::menu::Menu::new(&[fluent::menu::Cmd::Cut, fluent::menu::Cmd::Paste, fluent::menu::Cmd::SelectAll, fluent::menu::Cmd::Copy], true);
                eprintln!("翻译钩子：tr(剪切)={}，菜单标签 {:?}", fluent::i18n::tr("剪切"), m.items.iter().map(|i| i.label.clone()).collect::<Vec<_>>());
                fluent::i18n::set_translator(None);
                eprintln!("取消后：tr(剪切)={}", fluent::i18n::tr("剪切"));
                eprintln!("lrapi verify mismatches {} (gpu-cache {})", h2.mismatches, h2.gpu_mismatches);
                // 内容比窗口还高的对话框：面板不超过窗口高度，按钮行照常显示，内容在第 0 行里裁掉（ContentScrollViewer 不滚动）
                struct L { open: bool, text: String }
                let tall = App::new("长对话框").size(720.0, 420.0).page("长对话框", '\u{E770}', |ui, s: &mut L| {
                    if let Some(_r) = ui.dialog_with(&mut s.open, "很长的内容", |ui| {
                        ui.input(&mut s.text).header("名称").fill();
                        for i in 0..30 { ui.text(&format!("第 {} 行说明文字", i + 1)); }
                    }, "确定", "", "取消") {}
                });
                let (cfg, build) = tall.into_parts(L { open: true, text: String::new() });
                let mut h3 = Headless::new(cfg, build, 720.0, 420.0, scale, theme, fluent::text::Fonts::load(fdir));
                h3.verify = true;
                h3.settle(0.8);
                let pn = h3.root.dialog_panel();
                let btns = h3.root.dialog_buttons();
                eprintln!("长对话框：窗口 720×420，面板 {:?}，按钮 {:?}，滚动 {:?}", pn, btns.iter().map(|b| (b.0, b.1)).collect::<Vec<_>>(), h3.root.dialog_scroll());
                h3.save(&p("lr_tall_dialog.png"));
                // 滚轮滚动内容（与页面相同的步长与 0.25 s 缓动），滚动条拖动后位置立即生效
                if let Some(pn) = pn {
                    let (cx0, cy0) = (pn.x + pn.w * 0.5, pn.y + pn.h * 0.45);
                    h3.move_to(cx0, cy0);
                    for _ in 0..4 { h3.wheel(cx0, cy0, -1.0); }
                    h3.settle(0.6);
                    eprintln!("滚轮 4 格后：滚动 {:?}", h3.root.dialog_scroll());
                    h3.save(&p("lr_tall_dialog_scrolled.png"));
                    for _ in 0..40 { h3.wheel(cx0, cy0, -1.0); }
                    h3.settle(0.6);
                    let sc = h3.root.dialog_scroll();
                    eprintln!("滚到底：{:?} —— {}", sc, if sc.map(|(a, b)| b > 0.0 && (a - b).abs() < 0.5).unwrap_or(false) { "PASS" } else { "FAIL" });
                    h3.save(&p("lr_tall_dialog_bottom.png"));
                }
                eprintln!("tall verify mismatches {} (gpu-cache {})", h3.mismatches, h3.gpu_mismatches);
            }
            "expander" => {
                // 折叠卡片：展开 / 折叠动画逐帧截图；动画期间不重排（layouts 只在开始 / 结束各 +1）、页面只重画头部（page_px）
                nav_to(&mut h, 6); h.settle(0.8);
                let page_y = h.root.page_org.1;
                let exps = |h: &Headless| -> Vec<(fluent::geom::Rect, bool, bool)> {
                    let org = h.root.page_org;
                    let mut v: Vec<(fluent::geom::Rect, bool, bool)> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::expander::ExpanderW>().map(|w| { let r = w.e.rect; (fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h), w.e.expanded, w.content_on) })).collect();
                    v.sort_by(|a, b| a.0.y.partial_cmp(&b.0.y).unwrap_or(std::cmp::Ordering::Equal));
                    v
                };
                // 滚到底，两个折叠卡片都在视口里
                for _ in 0..20 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.8);
                let e0 = exps(&h);
                eprintln!("折叠卡片：{:?}（页面原点 y {page_y}）", e0.iter().map(|e| (e.0.y, e.0.h, e.1)).collect::<Vec<_>>());
                h.save(&p("expander_collapsed.png"));
                if let Some(&(r, _, _)) = e0.first() {
                    let (x, y) = (r.x + 60.0, r.y + 24.0);
                    // 基线：页面上本来就有一直转的加载圈 / 进度条，先量它每帧重画多少
                    let mut base: Vec<u64> = Vec::new();
                    for _ in 0..6 { let a = h.root.stats.page_px; h.step(1.0 / 60.0); base.push(h.root.stats.page_px - a); }
                    eprintln!("基线（无折叠动画）每帧页面重画像素：{:?}", base);
                    let (l0, px0) = (h.root.stats.layouts, h.root.stats.page_px);
                    h.click(x, y);
                    let (l1, px1) = (h.root.stats.layouts, h.root.stats.page_px);
                    let mut t = 0.05;
                    let mut per: Vec<u64> = Vec::new();
                    for ms in [60, 120, 200, 333] { while t < ms as f64 / 1000.0 { let a = h.root.stats.page_px; h.step(1.0 / 60.0); per.push(h.root.stats.page_px - a); t += 1.0 / 60.0; } h.save(&p(&format!("expander_open_{ms:03}ms.png"))); }
                    for _ in 0..30 { let a = h.root.stats.page_px; let busy = h.with_ctx(|r, cx| r.animating(cx)); if !busy { break; } h.step(1.0 / 60.0); per.push(h.root.stats.page_px - a); }
                    eprintln!("展开动画每帧页面重画像素：{:?}", per);
                    h.settle(0.6);
                    let (l2, px2) = (h.root.stats.layouts, h.root.stats.page_px);
                    let e1 = exps(&h);
                    eprintln!("展开：开始那一帧 layouts +{} page_px +{}；动画其余帧 layouts +{} page_px +{}（整页 {} px）；之后 {:?}",
                        l1 - l0, px1 - px0, l2 - l1, px2 - px1, (1180.0 - 48.0) as u64 * 760, e1.iter().map(|e| (e.0.y, e.0.h, e.1, e.2)).collect::<Vec<_>>());
                    h.save(&p("expander_open.png"));
                    // 折叠：CollapseUp 0.167 s 后内容消失、重新排版
                    let (l3, px3) = (h.root.stats.layouts, h.root.stats.page_px);
                    h.click(x, y);
                    h.step(1.0 / 60.0); h.step(1.0 / 60.0); h.step(1.0 / 60.0); h.step(1.0 / 60.0);
                    h.save(&p("expander_close_mid.png"));
                    let mid = exps(&h);
                    h.settle(0.6);
                    let (l4, px4) = (h.root.stats.layouts, h.root.stats.page_px);
                    let e2 = exps(&h);
                    eprintln!("折叠：中途 {:?}，结束 {:?}；layouts +{} page_px +{} —— {}", mid.first().map(|e| (e.0.h, e.1, e.2)), e2.first().map(|e| (e.0.h, e.1, e.2)), l4 - l3, px4 - px3,
                        if e2.first().map(|e| !e.1 && !e.2 && (e.0.h - e0[0].0.h).abs() < 0.5).unwrap_or(false) { "PASS" } else { "FAIL" });
                    // 键盘：头部有焦点时空格切换
                    h.key(0x20); h.settle(0.6);
                    eprintln!("空格后展开：{:?}", exps(&h).first().map(|e| e.1));
                    h.key(0x20); h.settle(0.6);
                }
                // SettingsExpander 样式（图标 + 标题 + 说明）
                let e3 = exps(&h);
                if let Some(&(r, _, _)) = e3.get(1) {
                    h.click(r.x + 120.0, r.y + 34.0); h.settle(0.8);
                    for _ in 0..20 { h.wheel(700.0, 400.0, -1.0); }
                    h.settle(0.8);
                    eprintln!("设置样式展开后：{:?}", exps(&h).iter().map(|e| (e.0.y, e.0.h, e.1)).collect::<Vec<_>>());
                    h.save(&p("expander_settings_open.png"));
                }
            }
            "windows" => {
                // 多窗口：子窗口（共享状态、子窗口里的点击 / 输入让主窗口重建、通知、主题跟随、切页保持、内容里关闭、用户关闭）、
                // 无边框启动窗口 + 隐藏主窗口；最后一个小应用在第一次构建里隐藏主窗口
                use fluent::app::Root;
                let btn_in = |r: &Root, text: &str| -> Option<fluent::geom::Rect> {
                    let org = r.page_org;
                    r.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::ButtonW>().filter(|b| b.b.text == text).map(|b| b.b.rect)).map(|r| fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h))
                };
                let input_in = |r: &Root| -> Option<fluent::geom::Rect> {
                    let org = r.page_org;
                    r.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InputW>().map(|w| fluent::ext::Control::rect(w))).map(|r| fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h))
                };
                let text_prefix = |r: &Root, p: &str| -> Option<String> { r.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::TextW>().filter(|t| t.text.starts_with(p)).map(|t| t.text.clone())) };
                let center = |r: fluent::geom::Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);
                nav_to(&mut h, 7); h.settle(0.8);
                let Some(b) = find_button(&mut h, &tr!("打开子窗口")) else { eprintln!("没有“打开子窗口”按钮 FAIL"); return; };
                let (x, y) = center(b);
                h.click(x, y); h.settle(0.6);
                eprintln!("打开后子窗口：{:?}", h.windows().iter().map(|w| w.1.clone()).collect::<Vec<_>>());
                h.save_window(0, &p("win_child.png"));
                // 子窗口里输入：主窗口的说明文字同步变化
                if let Some(r) = h.window_root(0).and_then(|r| input_in(r)) { let (ix, iy) = center(r); h.window_click(0, ix, iy); h.window_type(0, "abc"); h.settle(0.3); }
                for _ in 0..2 { if let Some(r) = h.window_root(0).and_then(|r| btn_in(r, &tr!("点击计数"))) { let (bx, by) = center(r); h.window_click(0, bx, by); h.settle(0.3); } }
                let cap = text_prefix(&h.root, &tr!("子窗口：")).unwrap_or_default();
                eprintln!("主窗口说明：{cap} —— {}", if cap.contains("abc") && cap.contains('2') { "PASS" } else { "FAIL" });
                if let Some(r) = h.window_root(0).and_then(|r| btn_in(r, &tr!("子窗口通知"))) { let (bx, by) = center(r); h.window_click(0, bx, by); h.settle(0.8); }
                eprintln!("子窗口通知数：{:?}，主窗口通知数：{}", h.window_root(0).map(|r| r.toast_count()), h.root.toast_count());
                h.save_window(0, &p("win_child_toast.png"));
                // 主题跟随主窗口
                h.root.theme_mode = fluent::app::ThemeMode::Dark; h.root.invalidate_all(); h.frame(); h.settle(0.5);
                eprintln!("主窗口改深色后子窗口主题：{:?}", h.window_root(0).map(|r| r.theme()));
                h.save_window(0, &p("win_child_dark.png"));
                h.root.theme_mode = fluent::app::ThemeMode::Light; h.root.invalidate_all(); h.frame(); h.settle(0.5);
                // 切到别的页面：每一页的构建都声明子窗口，窗口保持
                nav_to(&mut h, 0); h.settle(0.5);
                eprintln!("切到首页后子窗口数：{}", h.windows().len());
                // 内容里的“关闭”（ui.close_window）
                if let Some(r) = h.window_root(0).and_then(|r| btn_in(r, &tr!("关闭"))) { let (bx, by) = center(r); h.window_click(0, bx, by); h.settle(0.3); }
                eprintln!("点子窗口里的“关闭”后子窗口数：{} —— {}", h.windows().len(), if h.windows().is_empty() { "PASS" } else { "FAIL" });
                // 重新打开，再模拟用户点 ×
                nav_to(&mut h, 7); h.settle(0.5);
                if let Some(b) = find_button(&mut h, &tr!("打开子窗口")) { let (x, y) = center(b); h.click(x, y); h.settle(0.5); }
                let n1 = h.windows().len();
                h.close_window(0); h.settle(0.3);
                for _ in 0..3 { h.step(1.0 / 60.0); }
                eprintln!("用户关闭：之前 {n1} 个，之后 {} 个 —— {}", h.windows().len(), if n1 == 1 && h.windows().is_empty() { "PASS" } else { "FAIL" });
                // 启动界面：主窗口隐藏，只显示无边框窗口；2.5 秒后主窗口回来
                if let Some(b) = find_button(&mut h, &tr!("启动界面演示")) { let (x, y) = center(b); h.click(x, y); h.frame(); }
                eprintln!("启动界面：主窗口显示 {}，子窗口 {:?}", h.main_visible(), h.windows().iter().map(|w| w.1.clone()).collect::<Vec<_>>());
                for _ in 0..72 { h.step(1.0 / 60.0); }
                h.save_window(0, &p("win_splash.png"));
                for _ in 0..90 { h.step(1.0 / 60.0); }
                eprintln!("2.7 秒后：主窗口显示 {}，子窗口 {} 个 —— {}", h.main_visible(), h.windows().len(), if h.main_visible() && h.windows().is_empty() { "PASS" } else { "FAIL" });
                // 第一次构建就隐藏主窗口的小应用
                struct V0 { shown: bool }
                let app0 = App::new("隐藏启动").size(640.0, 420.0).page("主页", '\u{E80F}', |ui, s: &mut V0| { ui.set_window_visible(s.shown); ui.text("主窗口"); });
                let (cfg, build) = app0.into_parts(V0 { shown: false });
                let mut h0 = Headless::new(cfg, build, 640.0, 420.0, scale, theme, fluent::text::Fonts::load(fdir));
                h0.frame();
                eprintln!("第一次构建里 set_window_visible(false)：主窗口显示 {} —— {}", h0.main_visible(), if !h0.main_visible() { "PASS" } else { "FAIL" });
            }
            "navswitch" => {
                // 导航项往下 / 往上切换：逐帧耗时与重画面积（排查“往上切换卡顿”）
                nav_to(&mut h, 0); h.settle(1.0);
                for (from, to) in [(0usize, 6usize), (6, 0), (2, 7), (7, 2), (1, 8), (8, 1)] {
                    nav_to(&mut h, from); h.settle(1.0);
                    let y = nav_item_y(&h, to);
                    let (n0, s0) = (h.times.len(), h.root.stats);
                    h.click(90.0, y);
                    let mut per: Vec<String> = Vec::new();
                    let mut last = h.root.stats;
                    for _ in 0..50 { h.step(1.0 / 60.0); let st = h.root.stats; per.push(format!("{}/{}/{}", st.page_px - last.page_px, st.uo_px - last.uo_px, st.layouts - last.layouts)); last = st; }
                    let t = &h.times[n0..];
                    let mx = t.iter().map(|x| x.0).fold(0.0, f64::max);
                    let avg = t.iter().map(|x| x.0).sum::<f64>() / t.len().max(1) as f64;
                    let cmx = t.iter().map(|x| x.1).fold(0.0, f64::max);
                    let s1 = h.root.stats;
                    eprintln!("{from}->{to}: frames {} root avg {avg:.3} max {mx:.3} ms, compose max {cmx:.3} ms, page {} uo {} builds {} layouts {}", t.len(), s1.page_px - s0.page_px, s1.uo_px - s0.uo_px, s1.builds - s0.builds, s1.layouts - s0.layouts);
                    eprintln!("   first frames (root+compose ms): {}", t.iter().take(4).map(|x| format!("{:.1}+{:.1}", x.0, x.1)).collect::<Vec<_>>().join(" "));
                }
            }
            "resizeperf" => {
                // 拖动改窗口大小：每步像 WM_SIZE 那样出一帧（排版 + 重画 + 整窗合成），统计逐步耗时与重画面积
                let scale = h.scale;
                let pages: Vec<usize> = std::env::var("FLUENT_RESIZE_PAGES").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![0, 1, 2, 6, 7, 8, 9]);
                for page in pages {
                    nav_to(&mut h, page); h.settle(1.0);
                    let mut sizes: Vec<(f32, f32)> = Vec::new();
                    for k in 0..48 { sizes.push((1180.0 - 10.0 * k as f32, 760.0 - 5.0 * k as f32)); }
                    for k in 0..48 { sizes.push((700.0 + 10.0 * k as f32, 520.0 + 5.0 * k as f32)); }
                    let (n0, s0) = (h.times.len(), h.root.stats);
                    let m0 = h.mirror_px;
                    let pc = h.root.layer(fluent::app::compose::LayerId::Page).map(|c| (c.pm.width(), c.pm.height())).unwrap_or((0, 0));
                    let mut worst = (0.0f64, 0usize, 0usize);
                    let (mut under_bad, mut pane_bad, mut page_bad) = (0u32, 0u32, 0u32);
                    for (i, (w, hh)) in sizes.iter().enumerate() {
                        let (pw, ph) = ((w * scale).round() as u32, (hh * scale).round() as u32);
                        h.root.set_size(pw, ph, scale);
                        let k0 = h.times.len();
                        h.step(1.0 / 60.0);
                        let d = h.with_ctx(|r, cx| r.debug_under_diff(cx));
                        if d > 0 { under_bad += 1; if under_bad <= 3 { eprintln!("   STALE under page {page} step {i} {pw}x{ph}: {d} px"); } }
                        let d = h.with_ctx(|r, cx| r.debug_pane_diff(cx));
                        if d > 0 { pane_bad += 1; if pane_bad <= 3 { eprintln!("   STALE pane page {page} step {i} {pw}x{ph}: {d} px"); } }
                        let d = h.with_ctx(|r, cx| r.debug_page_diff(cx));
                        if d > 0 { page_bad += 1; if page_bad <= 3 { eprintln!("   STALE page page {page} step {i} {pw}x{ph}: {d} px"); } }
                        let c: f64 = h.times[k0..].iter().map(|x| x.0 + x.1).sum();
                        if c > worst.0 { worst = (c, i, h.times.len() - k0); }
                    }
                    let t = &h.times[n0..];
                    let n = sizes.len() as f64;
                    let ravg = t.iter().map(|x| x.0).sum::<f64>() / n;
                    let rmax = t.iter().map(|x| x.0).fold(0.0, f64::max);
                    let cavg = t.iter().map(|x| x.1).sum::<f64>() / n;
                    let s1 = h.root.stats;
                    eprintln!("page {page} @{scale}: steps {} | root avg {ravg:.2} max {rmax:.2} ms | compose avg {cavg:.2} ms | builds {:.2}/step | repaint page {:.0} uo {:.0} px/step | GPU upload {:.0} px/step | page canvas {}x{} | worst step {} {:.2} ms",
                        sizes.len(), (s1.builds - s0.builds) as f64 / n, (s1.page_px - s0.page_px) as f64 / n, (s1.uo_px - s0.uo_px) as f64 / n, (h.mirror_px - m0) as f64 / n, pc.0, pc.1, worst.1, worst.0);
                    // 改完大小后往下滚到底、再滚回顶：段外的部分露出时要补画上
                    let (mut sc_frames, mut sc_bad, mut sc_px) = (0u32, 0u32, 0u64);
                    for dir in [-1.0f32, 1.0] {
                        for _ in 0..40 {
                            let st0 = h.root.stats;
                            h.wheel(700.0, 400.0, dir);
                            for _ in 0..3 { h.step(1.0 / 60.0); }
                            sc_frames += 1;
                            sc_px += h.root.stats.page_px - st0.page_px;
                            let d = h.with_ctx(|r, cx| r.debug_page_diff(cx));
                            if d > 0 { sc_bad += 1; if sc_bad <= 3 { eprintln!("   STALE page after scroll page {page}: {d} px"); } }
                        }
                        h.settle(0.6);
                    }
                    eprintln!("   under check: {} stale steps, pane check: {} stale steps, page check: {} stale steps; scroll check: {} of {} stale, page paint {:.0} px/wheel", under_bad, pane_bad, page_bad, sc_bad, sc_frames, sc_px as f64 / sc_frames.max(1) as f64);
                    h.root.set_size((1180.0 * scale) as u32, (760.0 * scale) as u32, scale);
                    h.settle(0.5);
                }
            }
            "lr4" => {
                // LetRecovery 补丁 0003 第 15–19 项：锁住导航、步骤条淡出（合成层）、对话框内容变高后平滑居中、面包屑悬停离开窗口清掉、设置样式折叠卡片同色
                let pass = |ok: bool| if ok { "PASS" } else { "FAIL" };
                // 17 锁住导航
                nav_to(&mut h, SETTINGS_PAGE); h.settle(0.8);
                let tg = compact_toggles(&h);
                if let Some(r) = tg.get(1).copied() {
                    let org = h.root.page_org;
                    h.click(r.right() - 20.0 + org.0, r.y + r.h * 0.5 + org.1); h.settle(0.6);
                    let en: Vec<bool> = h.root.nav.as_ref().map(|n| (0..n.items.len()).map(|i| n.items[i].enabled).collect()).unwrap_or_default();
                    let back = h.root.nav.as_ref().map(|n| n.back_enabled).unwrap_or(true);
                    eprintln!("锁住后菜单项可用：{:?}，返回按钮可用：{back} —— {}", en, pass(en.iter().all(|e| !*e) && !back));
                    h.save(&p("nav_locked.png"));
                    let y = nav_item_y(&h, 1); h.click(90.0, y); h.settle(0.6);
                    eprintln!("锁住时点“下拉选择”：仍在设置页 —— {}", pass(h.root.page == SETTINGS_PAGE));
                    let org = h.root.page_org;
                    h.click(r.right() - 20.0 + org.0, r.y + r.h * 0.5 + org.1); h.settle(0.6);
                    let en: Vec<bool> = h.root.nav.as_ref().map(|n| (0..n.items.len()).map(|i| n.items[i].enabled).collect()).unwrap_or_default();
                    eprintln!("解锁后菜单项都可用 —— {}", pass(en.iter().all(|e| *e)));
                }
                // 18 步骤条淡出：只在开始那一帧擦掉页面上的一块，之后每帧只改合成透明度
                nav_to(&mut h, 3); h.settle(0.8);
                if let Some(b) = find_button(&mut h, &tr!("淡出步骤条")) {
                    h.click(b.x + b.w * 0.5, b.y + b.h * 0.5);
                    let (s0, n0) = (h.root.stats, h.times.len());
                    let mut px: Vec<u64> = Vec::new();
                    let mut last = h.root.stats;
                    for k in 0..14 {
                        if k == 2 || k == 5 || k == 8 { h.save(&p(&format!("steps_fade_{k}.png"))); }
                        h.step(1.0 / 60.0);
                        let st = h.root.stats; px.push(st.page_px - last.page_px); last = st;
                    }
                    h.settle(0.3); h.save(&p("steps_faded.png"));
                    let s1 = h.root.stats;
                    // 之后各帧只允许点过的按钮自己的状态过渡（按钮范围 = 矩形外扩 4），步骤条（宽约 700）不应再重画
                    let sc = h.scale;
                    let ba = find_button(&mut h, &tr!("恢复步骤条")).map(|b| ((b.w + 8.0) * sc).ceil() as u64 * ((b.h + 8.0) * sc).ceil() as u64).unwrap_or(0);
                    let ok = px.iter().skip(1).all(|v| *v <= ba);
                    eprintln!("步骤条淡出：{} 帧，页面重画 {} 像素（之后各帧 {:?}，按钮范围 {ba}），排版 {} 次 —— {}", h.times.len() - n0, s1.page_px - s0.page_px, &px[1..], s1.layouts - s0.layouts, pass(ok));
                    if let Some(b) = find_button(&mut h, &tr!("恢复步骤条")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.4); h.save(&p("steps_restored.png")); }
                }
                // 19 对话框：勾上“我已了解”后内容变高，0.25 秒内平滑移到新的居中位置；移动中页面不重画
                nav_to(&mut h, 7); h.settle(0.6);
                if let Some(b) = find_button(&mut h, &tr!("自定义内容")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); }
                h.settle(0.6);
                let p0 = h.root.dialog_panel();
                let ck = h.root.dialog_nodes().iter().filter_map(|i| h.root.core.get(*i).and_then(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::CheckW>()).map(|w| fluent::ext::Control::rect(w))).next();
                if let (Some(pn), Some(r)) = (p0, ck) {
                    h.click(pn.x + r.x + 10.0, pn.y + r.y + r.h * 0.5);
                    let s0 = h.root.stats;
                    let mut ys: Vec<f32> = Vec::new();
                    let mut per: Vec<String> = Vec::new();
                    let mut last = h.root.stats;
                    for k in 0..20 { if k == 3 { h.save(&p("dlg_moving.png")); } h.step(1.0 / 60.0); if let Some(q) = h.root.dialog_panel() { ys.push(q.y); } let st = h.root.stats; per.push(format!("{}/{}/{}", st.page_px - last.page_px, st.uo_px - last.uo_px, st.pop_px - last.pop_px)); last = st; }
                    eprintln!("   移动中各帧 页面/外壳/浮层 重画像素：{}", per.join(" "));
                    h.settle(0.3);
                    let s1 = h.root.stats;
                    let pn2 = h.root.dialog_panel().unwrap_or(pn);
                    let win_h = h.root.px.1 as f32 / h.scale;
                    let centered = ((win_h - pn2.h) * 0.5 - pn2.y).abs() < 1.0;
                    let mono = ys.windows(2).all(|w| w[1] <= w[0] + 0.01);
                    eprintln!("对话框高 {:.0} → {:.0}，上边 {:.1} → {:.1}（各帧 {:?}），移完居中 {centered}、单调 {mono}，移动中外壳重画 {} 像素 —— {}", pn.h, pn2.h, pn.y, pn2.y, ys.iter().map(|y| (y * 10.0).round() / 10.0).collect::<Vec<_>>(), s1.uo_px - s0.uo_px, pass(centered && mono && pn2.h > pn.h && s1.uo_px == s0.uo_px));
                    h.save(&p("dlg_moved.png"));
                    h.key(0x1B); h.settle(0.6);
                }
                // 15 面包屑：悬停前一级后指针离开窗口，悬停清掉
                nav_to(&mut h, 8); h.settle(0.6);
                for _ in 0..12 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.6);
                if let Some(b) = find_button(&mut h, &tr!("进入下一级")) { h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.6); }
                let hr = h.with_ctx(|r, cx| r.nav.as_ref().map(|n| n.header_rect(cx)));
                if let Some(hr) = hr {
                    h.move_to(hr.x + 12.0, hr.y + 14.0); h.settle(0.2);
                    let before = h.root.nav.as_ref().and_then(|n| n.crumb_hover());
                    h.input(fluent::ui::Input::Leave); h.frame(); h.settle(0.2);
                    let after = h.root.nav.as_ref().and_then(|n| n.crumb_hover());
                    eprintln!("面包屑悬停 {:?} → 指针离开窗口后 {:?} —— {}", before, after, pass(before == Some(0) && after.is_none()));
                }
                // 16 设置样式折叠卡片：展开后内容区与头部同色（截图）
                nav_to(&mut h, 6); h.settle(0.6);
                h.save(&p("settings_expander.png"));
            }
            "navfilm" => {
                // 指示条动画逐帧截图：往下 2→4、往上 4→2
                for (from, to, tag) in [(2usize, 4usize, "down"), (4, 2, "up")] {
                    nav_to(&mut h, from); h.settle(1.0);
                    let y = nav_item_y(&h, to);
                    h.click(90.0, y);
                    // 模拟切页那一帧很慢（100 ms）：指示条动画应该从头开始，不跳过开头
                    if std::env::var_os("FLUENT_SLOW_FRAME").is_some() { h.step(0.1); }
                    for k in 0..40 { h.save(&p(&format!("film_{tag}_{k:02}.png"))); h.step(1.0 / 60.0); }
                    h.settle(0.5);
                }
            }
            "infofade" => {
                // InfoBar 关闭淡出 + 超链接悬停范围（基础控件页）
                nav_to(&mut h, 6); h.settle(1.0);
                let org = h.root.page_org;
                let link = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::LinkW>().map(|l| l.rect));
                if let Some(r) = link {
                    eprintln!("超链接矩形 {:.0}×{:.0}（文字左右各 4、上下各 2）", r.w, r.h);
                    h.move_to(r.x + org.0 + r.w * 0.5, r.y + org.1 + r.h * 0.5); h.settle(0.3);
                    h.save(&p("link_hover.png"));
                    h.move_to(5.0, 700.0); h.settle(0.3);
                }
                let close = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InfoW>().filter(|w| w.b.open).map(|w| (w.b.close.rect, w.b.rect))).min_by(|a, b| a.1.y.partial_cmp(&b.1.y).unwrap_or(std::cmp::Ordering::Equal));
                if let Some((c, bar)) = close {
                    let (l0, pg0) = (h.root.stats.layouts, h.root.stats.page_px);
                    h.click(c.x + org.0 + c.w * 0.5, c.y + org.1 + c.h * 0.5);
                    let mut t = 0.0;
                    let mut per = Vec::new();
                    let mut last = h.root.stats.page_px;
                    for ms in [40, 90, 140] { while t < ms as f64 / 1000.0 { h.step(1.0 / 60.0); t += 1.0 / 60.0; per.push(h.root.stats.page_px - last); last = h.root.stats.page_px; } h.save(&p(&format!("info_fade_{ms:03}ms.png"))); }
                    let mid_layouts = h.root.stats.layouts - l0;
                    h.settle(0.4);
                    h.save(&p("info_closed.png"));
                    let still = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::widgets::InfoW>()).filter(|w| w.b.open).count();
                    eprintln!("信息栏 {:.0}×{:.0}：淡出期间排版 {} 次、每帧页面重画 {:?}；结束后排版共 {} 次、页面重画共 {}；仍打开的信息栏 {} 个", bar.w, bar.h, mid_layouts, per, h.root.stats.layouts - l0, h.root.stats.page_px - pg0, still);
                }
            }
            "exptoggle" => {
                // 折叠卡片头部的开关：点开关只切换开关（不展开）；点头部其余地方展开
                nav_to(&mut h, 6); h.settle(1.0);
                for _ in 0..20 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.8);
                let org = h.root.page_org;
                let find = |h: &Headless| h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::expander::ExpanderW>().filter(|w| w.head_toggle.is_some()).map(|w| (w.e.rect, w.head_toggle.as_ref().map(|t| (t.rect, t.on)).unwrap(), w.e.expanded)));
                if let Some((er, (tr0, on0), ex0)) = find(&h) {
                    h.save(&p("exp_toggle.png"));
                    h.click(tr0.x + org.0 + tr0.w - 20.0, tr0.y + org.1 + tr0.h * 0.5); h.settle(0.5);
                    let (_, (_, on1), ex1) = find(&h).unwrap();
                    eprintln!("点头部开关：开关 {on0} → {on1}，展开 {ex0} → {ex1} —— {}", if on1 != on0 && ex1 == ex0 { "PASS" } else { "FAIL" });
                    h.save(&p("exp_toggle_off.png"));
                    // 点开关后焦点移到折叠卡片上，页面可能滚动了：重新取页面原点
                    let org = h.root.page_org;
                    h.click(er.x + org.0 + 120.0, er.y + org.1 + 30.0); h.settle(0.8);
                    let (_, (_, on2), ex2) = find(&h).unwrap();
                    eprintln!("点头部标题：展开 {ex1} → {ex2}，开关不变 {on1} → {on2} —— {}", if ex2 != ex1 && on2 == on1 { "PASS" } else { "FAIL" });
                    h.save(&p("exp_toggle_open.png"));
                    // 键盘：焦点在头部时 Tab 先到头部开关（单独的停靠点），空格切换开关、不展开；再 Tab 离开；Shift+Tab 回来先到开关，再到头部
                    let st = |h: &Headless| h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::expander::ExpanderW>().filter(|w| w.head_toggle.is_some()).map(|w| (w.e.focused, w.head_toggle.as_ref().map(|t| (t.focused, t.on)).unwrap_or((false, false)), w.e.expanded))).unwrap();
                    let shift_tab = |h: &mut Headless| { h.input(fluent::ui::Input::Key { vk: 0x09, down: true, shift: true, ctrl: false }); h.input(fluent::ui::Input::Key { vk: 0x09, down: false, shift: true, ctrl: false }); h.frame(); h.settle(0.2); };
                    let (hf0, (tf0, on_a), ex_a) = st(&h);
                    h.key(0x09); h.settle(0.2);
                    let (hf1, (tf1, _), _) = st(&h);
                    h.save(&p("exp_toggle_kbd_focus.png"));
                    h.key(0x20); h.settle(0.4);
                    let (_, (_, on_b), ex_b) = st(&h);
                    h.key(0x09); h.settle(0.2);
                    let (hf2, (tf2, _), _) = st(&h);
                    shift_tab(&mut h);
                    let (hf3, (tf3, _), _) = st(&h);
                    shift_tab(&mut h);
                    let (hf4, (tf4, _), _) = st(&h);
                    eprintln!("键盘：头部焦点 {hf0}/{tf0} → Tab 后头部 {hf1} 开关 {tf1}；空格：开关 {on_a} → {on_b}、展开不变 {}；Tab 离开 {hf2}/{tf2}；Shift+Tab 回到开关 {hf3}/{tf3}；再 Shift+Tab 到头部 {hf4}/{tf4} —— {}",
                        ex_a == ex_b, if hf0 && !tf0 && !hf1 && tf1 && on_b != on_a && ex_a == ex_b && !hf2 && !tf2 && !hf3 && tf3 && hf4 && !tf4 { "PASS" } else { "FAIL" });
                }
            }
            "lr3" => {
                // LetRecovery 补丁 0003：紧凑开关 + 隐藏页面（设置页）、纯文字长对话框滚动、页眉面包屑
                nav_to(&mut h, SETTINGS_PAGE); h.settle(0.8);
                let tog = compact_toggles(&h).first().copied();
                if let Some(r) = tog {
                    let org = h.root.page_org;
                    eprintln!("紧凑开关：宽 {:.0}（不再占 154 的 MinWidth）、高 {:.0}（CTK Height 36）", r.w, r.h);
                    h.save(&p("compact_toggle.png"));
                    h.click(r.right() - 20.0 + org.0, r.y + r.h * 0.5 + org.1); h.settle(0.6);
                    let hid: Vec<usize> = h.root.nav.as_ref().map(|n| n.items.iter().enumerate().filter(|(_, it)| it.hidden).map(|(i, _)| i).collect()).unwrap_or_default();
                    eprintln!("打开后隐藏的导航项：{:?} —— {}", hid, if hid == vec![2, 3, 4] { "PASS" } else { "FAIL" });
                    h.save(&p("hidden_pages.png"));
                    // 隐藏的页切不过去
                    let before = h.root.page;
                    h.with_ctx(|r, _| { r.goto(3); });
                    h.settle(0.3);
                    eprintln!("切到隐藏的第 3 页：{} —— {}", h.root.page, if h.root.page == before { "PASS" } else { "FAIL" });
                    h.click(r.right() - 20.0 + org.0, r.y + r.h * 0.5 + org.1); h.settle(0.6);
                    let hid2 = h.root.nav.as_ref().map(|n| n.items.iter().filter(|it| it.hidden).count()).unwrap_or(9);
                    eprintln!("关闭后隐藏的导航项：{hid2} —— {}", if hid2 == 0 { "PASS" } else { "FAIL" });
                }
                // 纯文字长对话框：内容放不下时滚动
                nav_to(&mut h, 7); h.settle(0.8);
                if let Some(b) = find_button(&mut h, &tr!("长文字对话框")) {
                    h.click(b.x + b.w * 0.5, b.y + b.h * 0.5); h.settle(0.8);
                    let s0 = h.root.dialog_scroll();
                    h.save(&p("long_dialog.png"));
                    if let Some(pn) = h.root.dialog_panel() { for _ in 0..3 { h.wheel(pn.x + pn.w * 0.5, pn.y + pn.h * 0.4, -1.0); } }
                    h.settle(0.5);
                    let s1 = h.root.dialog_scroll();
                    h.save(&p("long_dialog_scrolled.png"));
                    eprintln!("长文字对话框滚动：{:?} → {:?} —— {}", s0, s1, if s0.map(|v| v.1 > 0.0 && v.0 == 0.0).unwrap_or(false) && s1.map(|v| v.0 > 0.0).unwrap_or(false) { "PASS" } else { "FAIL" });
                    h.key(0x1B); h.settle(0.6);
                }
                // 页眉面包屑：进入两级（动画中间帧）、点第一级返回（演示卡片在页面下方，先滚下去）
                nav_to(&mut h, 8); h.settle(0.8);
                for _ in 0..12 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.6);
                for k in 0..2 {
                    if let Some(b) = find_button(&mut h, &tr!("进入下一级")) {
                        h.click(b.x + b.w * 0.5, b.y + b.h * 0.5);
                        if k == 1 { for f in 0..8 { h.save(&p(&format!("crumb_in_{f}.png"))); h.step(1.0 / 30.0); } }
                        h.settle(0.5);
                    }
                }
                h.save(&p("page_crumbs.png"));
                eprintln!("进入两级后：{}", text_like(&h, &tr!("页眉层级：")));
                let hr = h.with_ctx(|r, cx| r.nav.as_ref().map(|n| n.header_rect(cx)));
                if let Some(hr) = hr {
                    h.move_to(hr.x + 12.0, hr.y + 14.0); h.settle(0.2);
                    h.save(&p("page_crumbs_hover.png"));
                    // 先退一级（点第二级）看返回动画，再点第一级
                    let w1 = h.with_ctx(|r, cx| r.nav.as_ref().map(|n| n.crumb_hit_x(cx, 1))).flatten();
                    if let Some(x1) = w1 {
                        h.click(x1, hr.y + 14.0);
                        for f in 0..8 { h.save(&p(&format!("crumb_out_{f}.png"))); h.step(1.0 / 30.0); }
                        h.settle(0.5);
                    }
                    h.click(hr.x + 12.0, hr.y + 14.0); h.settle(0.6);
                    h.save(&p("page_crumbs_back.png"));
                    let t = text_like(&h, &tr!("页眉层级："));
                    eprintln!("点页眉第一级后：{t} —— {}", if t.ends_with('1') { "PASS" } else { "FAIL" });
                }
            }
            "menus" => {
                // 按钮与菜单：ToggleButton 切换；DropDownButton 菜单开合动画逐帧、悬停、键盘选择；SplitButton 主按钮 / 菜单；面包屑点击与“…”下拉
                nav_to(&mut h, 8); h.settle(0.8);
                h.save(&p("menus_page.png"));
                let btn = |h: &Headless, kind: u8, text: &str| -> Option<fluent::geom::Rect> {
                    let org = h.root.page_org;
                    h.root.core.nodes.values().find_map(|n| {
                        let a = n.w.as_any();
                        let r = match kind {
                            0 => a.downcast_ref::<fluent::app::buttons::ToggleBtnW>().filter(|w| w.b.text == text).map(|w| w.b.rect),
                            1 => a.downcast_ref::<fluent::app::buttons::DropDownW>().filter(|w| w.b.text == text).map(|w| w.b.rect),
                            2 => a.downcast_ref::<fluent::app::buttons::SplitW>().filter(|w| w.text == text).map(|w| w.rect),
                            _ => None,
                        };
                        r.map(|r| fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h))
                    })
                };
                let center = |r: fluent::geom::Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);
                if let Some(r) = btn(&h, 0, &tr!("倾斜")) { let (x, y) = center(r); h.click(x, y); h.settle(0.4); }
                eprintln!("ToggleButton：{}", find_text_prefix(&h, &tr!("加粗：开，倾斜：开")));
                if let Some(r) = btn(&h, 1, &tr!("文件")) {
                    let (x, y) = center(r);
                    // 指针先停到按钮上（离开“倾斜”的过渡放在计数之前）
                    h.move_to(x, y); h.settle(0.5);
                    let (px0, pop0) = (h.root.stats.page_px, h.root.stats.pop_px);
                    h.click(x, y);
                    let (mut t, mut fmax, mut fpx) = (0.05, 0u64, 0u32);
                    let mut last = h.root.stats.page_px;
                    for ms in [60, 120, 250] {
                        while t < ms as f64 / 1000.0 { h.step(1.0 / 60.0); t += 1.0 / 60.0; let d = h.root.stats.page_px - last; last = h.root.stats.page_px; fmax = fmax.max(d); if d > 0 { fpx += 1; } }
                        h.save(&p(&format!("menu_open_{ms:03}ms.png")));
                    }
                    h.settle(0.5);
                    let sc = h.root.scale;
                    let bw = btn(&h, 1, &tr!("文件")).map(|r| ((r.w + 8.0) * sc).ceil() as u64 * ((r.h + 8.0) * sc).ceil() as u64).unwrap_or(0);
                    eprintln!("菜单打开：页面重画 {} 像素（{} 帧有重画，单帧最多 {}，按钮自身 {}——{}）；菜单层重画 {} 像素",
                        h.root.stats.page_px - px0, fpx, fmax, bw, if fmax <= bw + bw / 2 { "只有按钮自己 PASS" } else { "FAIL" }, h.root.stats.pop_px - pop0);
                    // 悬停第 2 项、再按 ↓ 两次（跳过分隔线）+ Enter
                    let menu = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::DropDownW>().filter(|w| w.is_open()).map(|w| fluent::ext::Control::popup(w))).flatten();
                    if let Some(m) = menu {
                        let org = h.root.page_org;
                        let (pg0, pp0) = (h.root.stats.page_px, h.root.stats.pop_px);
                        h.move_to(m.x + org.0 + 40.0, m.y + org.1 + 3.0 + 2.0 + 14.0 + 33.0);
                        h.settle(0.2);
                        eprintln!("菜单悬停：页面重画 {} 像素，菜单层重画 {} 像素（菜单层 {:.0}×{:.0}）", h.root.stats.page_px - pg0, h.root.stats.pop_px - pp0, m.w * h.root.scale, m.h * h.root.scale);
                        h.save(&p("menu_hover.png"));
                    }
                    h.key(0x28); h.key(0x28); h.settle(0.2);
                    h.save(&p("menu_keyboard.png"));
                    h.key(0x0D); h.settle(0.4);
                    eprintln!("键盘选中后：{}", text_like(&h, &tr!("结果：")));
                }
                if let Some(r) = btn(&h, 2, &tr!("开始备份")) {
                    h.click(r.x + 20.0, r.y + r.h * 0.5); h.settle(0.3);
                    eprintln!("拆分按钮主按钮：{}", text_like(&h, &tr!("结果：")));
                    h.click(r.right() - 10.0, r.y + r.h * 0.5); h.settle(0.5);
                    h.save(&p("split_open.png"));
                    let open = h.root.core.nodes.values().any(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::SplitW>().map(|w| w.is_open()).unwrap_or(false));
                    h.key(0x26); h.key(0x0D); h.settle(0.4);
                    eprintln!("拆分按钮菜单打开 {open}；选最后一项后：{}", text_like(&h, &tr!("结果：")));
                    // 点外面关闭（轻触关闭）
                    h.click(r.right() - 10.0, r.y + r.h * 0.5); h.settle(0.5);
                    h.click(r.x - 200.0, r.y - 60.0); h.settle(0.5);
                    let still = h.root.core.nodes.values().any(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::SplitW>().map(|w| w.is_open()).unwrap_or(false));
                    eprintln!("点外面后菜单仍打开：{still} —— {}", if !still { "PASS" } else { "FAIL" });
                }
                // 带完成动画的按钮：点击后逐帧截图，页面只重画这个按钮
                for _ in 0..6 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.6);
                let fb = h.root.core.nodes.values().find_map(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::FeedbackW>().filter(|w| w.text.is_empty()).map(|w| w.b.rect));
                if let Some(r) = fb {
                    let org = h.root.page_org;
                    let (cx0, cy0) = (r.x + org.0 + r.w * 0.5, r.y + org.1 + r.h * 0.5);
                    h.move_to(cx0, cy0); h.settle(0.3);
                    let px0 = h.root.stats.page_px;
                    let mut fmax = 0u64; let mut last = px0;
                    h.click(cx0, cy0);
                    let mut t = 0.05;
                    for ms in [70, 200, 600, 1250, 1500] {
                        // 头两帧里还有“结果：已复制”那行字的更新（不是按钮），从 0.1 s 起统计
                        while t < ms as f64 / 1000.0 { h.step(1.0 / 60.0); t += 1.0 / 60.0; let d = h.root.stats.page_px - last; last = h.root.stats.page_px; if t > 0.1 { fmax = fmax.max(d); } }
                        h.save(&p(&format!("feedback_{ms:04}ms.png")));
                    }
                    let bw = ((r.w + 8.0) * h.root.scale).ceil() as u64 * ((r.h + 8.0) * h.root.scale).ceil() as u64;
                    eprintln!("完成动画按钮 {:.0}×{:.0}：动画期间单帧页面重画最多 {} 像素（按钮自身 {}）—— {}", r.w, r.h, fmax, bw, if fmax <= bw { "PASS" } else { "FAIL" });
                }
                // 面包屑：第一条点“Windows”→ 路径截到 Windows；第二条（300 宽）有“…”，打开下拉
                for _ in 0..10 { h.wheel(700.0, 400.0, -1.0); }
                h.settle(0.6);
                let crumbs: Vec<(fluent::geom::Rect, usize)> = {
                    let org = h.root.page_org;
                    let mut v: Vec<(fluent::geom::Rect, usize)> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::BreadcrumbW>().map(|w| { let r = w.rect; (fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h), w.items.len()) })).collect();
                    v.sort_by(|a, b| a.0.y.partial_cmp(&b.0.y).unwrap_or(std::cmp::Ordering::Equal));
                    v
                };
                h.save(&p("breadcrumb.png"));
                if let Some(&(r, _)) = crumbs.get(1) {
                    h.click(r.x + 8.0, r.y + r.h * 0.5); h.settle(0.6);
                    h.save(&p("breadcrumb_ellipsis.png"));
                    h.key(0x28); h.key(0x0D); h.settle(0.4);
                    eprintln!("“…”下拉选第一项（倒序 = 最靠近的段）后：{}", text_like(&h, &tr!("结果：")));
                }
                if let Some(&(r, _)) = crumbs.first() {
                    // 悬停在第一段上：只重画涉及的条目
                    let pg0 = h.root.stats.page_px;
                    h.move_to(r.x + 10.0, r.y + r.h * 0.5); h.settle(0.2);
                    h.move_to(r.x + 80.0, r.y + r.h * 0.5); h.settle(0.2);
                    eprintln!("面包屑悬停换了两次条目：页面重画 {} 像素（整条 {:.0}×{:.0} = {:.0}）", h.root.stats.page_px - pg0, r.w, r.h + 8.0, r.w * (r.h + 8.0));
                    // “此电脑”宽约 44，后面的分隔 16，“本地磁盘 (C:)”……直接点第三段的大致位置：用宽度推算
                    h.click(r.x + 200.0, r.y + r.h * 0.5); h.settle(0.4);
                    let n = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::buttons::BreadcrumbW>()).map(|w| w.items.len()).min();
                    eprintln!("点第一条面包屑中段后，最短的路径段数：{:?}", n);
                }
            }
            "navlang" => {
                // 切换语言时导航栏状态保留：先手动收起窗格（展开模式下），再切到英文，窗格应仍然收起、选中项不变
                nav_to(&mut h, 3); h.settle(0.5);
                h.with_ctx(|r, cx| { if let Some(nv) = r.nav.as_mut() { nv.toggle_pane(cx.now, false); } });
                h.frame(); h.settle(1.0);
                let before = h.root.nav.as_ref().map(|n| (n.open, n.selected, n.mode));
                let src = fluent::i18n::current();
                fluent::i18n::set_language("en-US"); h.frame(); h.settle(1.0);
                let after = h.root.nav.as_ref().map(|n| (n.open, n.selected, n.mode));
                let label = h.root.nav.as_ref().map(|n| n.items[0].label.clone()).unwrap_or_default();
                eprintln!("切换语言：前 {:?} 后 {:?}，第一项 {:?} —— {}", before, after, label, if before == after && label == "Home" { "PASS" } else { "FAIL" });
                h.save(&p("navlang_en.png"));
                fluent::i18n::set_language(&src); h.frame(); h.settle(1.0);
                eprintln!("切回 {src}：{:?}", h.root.nav.as_ref().map(|n| (n.open, n.selected, n.items[0].label.clone())));
            }
            _ => eprintln!("unknown scenario {name}"),
        }
        eprintln!("verify mismatches {} (gpu-cache {}) over {} frames", h.mismatches, h.gpu_mismatches, h.times.len());
        if std::env::var_os("FLUENT_VERIFY_PAGE").is_some() { eprintln!("page canvas stale frames {}", h.page_stale); }
    }
    pub fn find_selects(h: &mut Headless) -> Vec<fluent::geom::Rect> {
        let org = h.root.page_org;
        let mut v: Vec<fluent::geom::Rect> = h.root.core.nodes.values().filter_map(|n| n.w.as_any().downcast_ref::<fluent::app::select::SelectW>().map(|s| s.rect())).map(|r| fluent::geom::Rect::new(r.x + org.0, r.y + org.1, r.w, r.h)).collect();
        v.sort_by(|a, b| (a.y as i32, a.x as i32).cmp(&(b.y as i32, b.x as i32)));
        v
    }
}
