// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 界面调试：一个单独的小窗口，列出软件里所有的界面，点一下就在主窗口里打开。
//!
//! 打开它以后，数据换成示例，任务只走进度（[`Simulated`]），不读也不改这台电脑；关掉它就换回来。
//! 只在内部测试版里有，入口在“关于”页。这里的文字只给开发者看，不翻译。
use super::*;
use crate::debug_backend::{DataState, NoticeKind, Settings, Simulated};
use crate::pe_view::{self, Banner, PeProgress};
use crate::setup_view::{self, InUse, Relation, SetupAction, SetupPhase, SetupView};
use crate::standalone::{self, CrashAnswer};
use crate::toast::{Mark, ToastRow, ToastView};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct DebugState {
    open: bool,
    fake: Option<Arc<Simulated>>,
    /// 打开之前的日期设置
    today: Option<LocalMoment>,
    data: usize,
    fail: usize,
    date: usize,
    dark: usize,
    /// 主窗口以外的界面
    extra: Option<Extra>,
    extra_open: bool,
}

enum Extra {
    Pe(PeProgress),
    Setup(Box<SetupView>),
    Message,
    Password(String),
    /// 写好的记录在哪里；没写成时为空
    Crash(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Show {
    Page(PageId),
    Scene(install::Scene),
    Backup,
    Tool(ToolId),
    Welcome,
    Terms,
    Update { forced: bool, customized: bool },
    Updating,
    Expired,
    Problems,
    Automation,
    Unlock,
    Image,
    Software,
    Notice(NoticeKind),
    NewVersion,
    WrongTime,
    OldPc,
    Toast(Severity),
    Splash,
    FirstLogon,
    Pe(u8),
    Setup(u8),
    Message,
    Password,
    Crash(&'static str),
}

type Group = (&'static str, &'static [(&'static str, Show)]);

/// 分组和里面的界面；工具箱的工具另外按清单列出来
const GROUPS: &[Group] = &[
    (
        "页面",
        &[
            ("主页", Show::Page(PageId::Home)),
            ("系统安装", Show::Page(PageId::Install)),
            ("一键安装（小白模式）", Show::Scene(install::Scene::Easy)),
            ("高级选项", Show::Scene(install::Scene::Advanced)),
            ("系统备份", Show::Page(PageId::Backup)),
            ("在线下载", Show::Page(PageId::Download)),
            ("工具箱", Show::Page(PageId::Tools)),
            ("硬件信息", Show::Page(PageId::Hardware)),
            ("设置", Show::Page(PageId::Settings)),
            ("关于", Show::Page(PageId::About)),
        ],
    ),
    (
        "安装和备份",
        &[
            ("检查：空间不足误报", Show::Scene(install::Scene::Doubt)),
            ("检查：要留意的事", Show::Scene(install::Scene::Notes)),
            (
                "确认全盘重装",
                Show::Scene(install::Scene::Confirm(InstallMode::FullDisk)),
            ),
            (
                "确认双系统",
                Show::Scene(install::Scene::Confirm(InstallMode::DualBoot)),
            ),
            (
                "安装进度和结果",
                Show::Scene(install::Scene::Running(false)),
            ),
            ("安装完自动重启", Show::Scene(install::Scene::Running(true))),
            ("备份进度和结果", Show::Backup),
            ("自动化配置已生成", Show::Automation),
        ],
    ),
    (
        "对话框",
        &[
            ("欢迎", Show::Welcome),
            ("用户协议", Show::Terms),
            (
                "发现新版本",
                Show::Update {
                    forced: false,
                    customized: false,
                },
            ),
            (
                "新版本：PE 被改过",
                Show::Update {
                    forced: false,
                    customized: true,
                },
            ),
            (
                "强制升级",
                Show::Update {
                    forced: true,
                    customized: false,
                },
            ),
            ("升级进度和结果", Show::Updating),
            ("测试版到期", Show::Expired),
            ("程序文件被修改", Show::Problems),
            ("解锁 BitLocker", Show::Unlock),
        ],
    ),
    (
        "提示和任务",
        &[
            ("任务窗口：软件", Show::Software),
            ("任务窗口：镜像下载", Show::Image),
            ("公告提示条", Show::Notice(NoticeKind::Tip)),
            ("公告弹窗", Show::Notice(NoticeKind::Popup)),
            ("有新版本", Show::NewVersion),
            ("电脑时间不准", Show::WrongTime),
            ("旧电脑的提示", Show::OldPc),
            ("信息栏：成功", Show::Toast(Severity::Success)),
            ("信息栏：说明", Show::Toast(Severity::Info)),
            ("信息栏：警告", Show::Toast(Severity::Warning)),
            ("信息栏：错误", Show::Toast(Severity::Error)),
        ],
    ),
    (
        "别的窗口",
        &[
            ("启动界面", Show::Splash),
            ("首次进桌面的弹窗", Show::FirstLogon),
            ("PE：进行中", Show::Pe(0)),
            ("PE：完成", Show::Pe(1)),
            ("PE：失败", Show::Pe(2)),
            ("安装程序", Show::Setup(0)),
            ("安装程序：进行中", Show::Setup(1)),
            ("安装程序：完成", Show::Setup(2)),
            ("安装程序：失败", Show::Setup(3)),
            ("安装程序：卸载", Show::Setup(4)),
            ("安装程序：软件开着", Show::Setup(5)),
            ("安装程序：软件有任务", Show::Setup(6)),
            ("安装程序：旧版开着", Show::Setup(7)),
            ("启动前的提示", Show::Message),
            ("使用密码", Show::Password),
            (
                "意外退出",
                Show::Crash(r"D:\LetRecovery\log\crash-20270102-101530.log"),
            ),
            ("意外退出：没有记录", Show::Crash("")),
        ],
    ),
];

const DATA: [DataState; 4] = [
    DataState::Normal,
    DataState::Empty,
    DataState::Failed,
    DataState::Loading,
];
const DATA_NAMES: [&str; 4] = ["正常", "空的", "出错", "一直在读"];
/// 日期：换节日、季节和纪念日
const DATES: [(&str, i32, u8, u8); 11] = [
    ("今天", 0, 0, 0),
    ("元旦、第一行代码", 2027, 1, 1),
    ("第一次提交", 2027, 1, 25),
    ("春节", 2027, 2, 6),
    ("愚人节", 2027, 4, 1),
    ("春天", 2027, 4, 15),
    ("夏天", 2027, 7, 15),
    ("秋天", 2027, 10, 20),
    ("中秋", 2027, 9, 15),
    ("国庆", 2027, 10, 1),
    ("冬天", 2027, 12, 20),
];

/// 正在用示例数据
pub(super) fn active(s: &S) -> bool {
    s.debug.fake.is_some()
}

pub(super) fn open(ui: &mut Ui, s: &mut S) {
    if active(s) {
        return;
    }
    if s.be.busy() || tasks::active(s) {
        ui.toast("界面调试", "请等正在进行的任务完成。", Severity::Warning);
        return;
    }
    let fake = Arc::new(Simulated::new(s.be.clone()));
    s.debug = DebugState {
        open: true,
        today: s.cfg.today_override,
        fake: Some(fake.clone()),
        ..DebugState::default()
    };
    s.be = fake;
    reset(ui, s);
}

fn close(ui: &mut Ui, s: &mut S) {
    let state = std::mem::take(&mut s.debug);
    let Some(fake) = state.fake else { return };
    Arc::make_mut(&mut s.cfg).today_override = state.today;
    s.be = fake.real();
    reset(ui, s);
}

/// 各页已经读到的、正在进行的都作废，像刚打开软件一样重新来
fn reset(ui: &mut Ui, s: &mut S) {
    if let Some(task) = s.dl_task.take() {
        task.cancel();
    }
    *lock(&s.shared.download) = None;
    s.install_after_download = false;
    s.tools = tools::ToolsState::default();
    s.backup = backup::BackupState::default();
    s.install = install::InstallState::default();
    s.downloads = downloads::DownloadsState::default();
    s.tasks = tasks::TasksState::default();
    s.uninstall = uninstall::UninstallState::default();
    s.home = home::HomeState::default();
    s.notice = notice::NoticeState::default();
    s.risk = risk::RiskState::default();
    s.hw_report = None;
    s.hw_slot = Arc::default();
    s.hw_loading = false;
    s.update = None;
    s.update_modal = None;
    s.update_closed = false;
    s.welcome = Some(s.be.needs_welcome());
    s.welcome_terms = false;
    s.welcome_ui.reset();
    s.expired_shown = false;
    s.expired_dialog = false;
    s.automation_done = None;
    s.spawn_catalogue(ui.proxy(), false);
    ui.rebuild();
}

/// 用户在界面里点了“退出”。调试时不真的退出，把当时的对话框收起来就行
pub(super) fn exit(ui: &mut Ui, s: &mut S) {
    if !active(s) {
        ui.quit();
        return;
    }
    reset(ui, s);
    ui.toast(
        "界面调试",
        "到这一步软件会退出，调试时不退出。",
        Severity::Info,
    );
}

/// 画调试窗口；每次构建都调用
pub(super) fn frame(ui: &mut Ui, s: &mut S) {
    extra(ui, s);
    let Some(fake) = s.debug.fake.clone() else {
        return;
    };
    let mut chosen = None;
    let mut changed = false;
    let mut dated = false;
    let mut theme = None;
    let list = fake.tools();
    let cfg = WindowCfg::new("界面调试")
        .size(520.0, 720.0)
        .min_size(420.0, 400.0)
        .padding(20.0);
    let state = &mut s.debug;
    ui.window(&mut state.open, &cfg, |ui| {
        ui.hide_page_title();
        ui.infobar(
            "正在使用示例数据",
            "不会读取或改动这台电脑。关闭此窗口后恢复正常。",
            Severity::Info,
        );
        ui.grid(&[Col::Auto, Col::Star(1.0)], |ui| {
            ui.label("读到的数据");
            changed |= ui.select(&mut state.data, &DATA_NAMES).fill().changed();
            ui.label("任务的结果");
            changed |= ui
                .select(&mut state.fail, &["成功", "失败"])
                .fill()
                .changed();
            ui.label("日期");
            let dates = DATES.map(|(name, ..)| name);
            dated = ui.select(&mut state.date, &dates).fill().changed();
            ui.label("深浅色");
            if ui
                .select(&mut state.dark, &["跟随系统", "浅色", "深色"])
                .fill()
                .changed()
            {
                theme = Some(state.dark);
            }
        });
        let stopped = fake.settings().stopped;
        if !stopped.is_empty() {
            ui.hint(&format!("拦下了：{stopped}"));
        }
        for (name, items) in GROUPS {
            ui.keyed(*name, |ui| {
                ui.strong(name);
                ui.wrap(|ui| {
                    for (at, (label, show)) in items.iter().enumerate() {
                        ui.keyed(at, |ui| {
                            if ui.button(label).clicked() {
                                chosen = Some(*show);
                            }
                        });
                    }
                });
            });
        }
        ui.strong("工具");
        ui.wrap(|ui| {
            for tool in list {
                ui.keyed(tool, |ui| {
                    if ui.button(&i18n::tr(tools::title(tool))).clicked() {
                        chosen = Some(Show::Tool(tool));
                    }
                });
            }
        });
    });
    if !s.debug.open {
        close(ui, s);
        return;
    }
    if let Some(theme) = theme {
        ui.set_theme(match theme {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => ThemeMode::System,
        });
    }
    if dated {
        let (_, year, month, day) = DATES[s.debug.date];
        let date = LocalMoment {
            date: CivilDate { year, month, day },
            hour: 10,
        };
        let cfg = Arc::make_mut(&mut s.cfg);
        cfg.today_override = (year > 0).then_some(date).or(s.debug.today);
        cfg.april_fools = true;
        changed = true;
    }
    if changed {
        let (data, fail) = (DATA[s.debug.data], s.debug.fail == 1);
        fake.change(|settings| {
            settings.data = data;
            settings.fail = fail;
        });
        reset(ui, s);
    }
    if let Some(show) = chosen {
        present(ui, s, &fake, show);
    }
}

fn go(ui: &mut Ui, s: &S, page: PageId) {
    if let Some(at) = s.page(page) {
        ui.navigate(at);
    }
}

fn present(ui: &mut Ui, s: &mut S, fake: &Simulated, show: Show) {
    // 从头开始：上一个界面的对话框、任务都收掉，选好的数据状态留着
    fake.change(|settings| {
        *settings = Settings {
            data: settings.data,
            fail: settings.fail,
            ui_mode: if show == Show::Scene(install::Scene::Easy) {
                0
            } else {
                2
            },
            notice: match show {
                Show::Notice(kind) => Some(kind),
                _ => None,
            },
            problems: show == Show::Problems,
            doubt: show == Show::Scene(install::Scene::Doubt),
            notes: show == Show::Scene(install::Scene::Notes),
            old_pc: show == Show::OldPc,
            welcome: matches!(show, Show::Welcome | Show::Terms),
            stopped: String::new(),
        };
    });
    s.debug.extra_open = false;
    reset(ui, s);
    match show {
        Show::Page(page) => go(ui, s, page),
        Show::Scene(scene) => {
            go(ui, s, PageId::Install);
            install::show_scene(ui, s, scene);
        }
        Show::Backup => {
            go(ui, s, PageId::Backup);
            backup::show_running(ui, s);
        }
        Show::Tool(tool) => {
            go(ui, s, PageId::Tools);
            tools::request(s, tool);
        }
        Show::Unlock => {
            go(ui, s, PageId::Tools);
            tools::request(s, ToolId::ManageBitLocker);
            tools::show_unlock(s);
        }
        Show::Welcome => {}
        Show::Terms => s.welcome_terms = true,
        Show::Update { forced, customized } => {
            s.update_modal = Some(UpdateModal::new(prompt(forced, customized)));
        }
        Show::Updating => {
            s.update_modal = Some(UpdateModal::new(prompt(false, false)));
            begin_update(ui, s, PeImages::default());
        }
        Show::Expired => {
            s.expired_shown = true;
            s.expired_dialog = true;
        }
        Show::Problems | Show::OldPc | Show::Notice(_) => go(ui, s, PageId::Home),
        Show::Automation => s.automation_done = Some(r"D:\LetRecovery\automation".into()),
        Show::Image => {
            let name = "Windows 11 25H2".to_owned();
            start_download(ui, s, ItemRef::System(0), name);
        }
        Show::Software => {
            for (index, name) in ["火绒安全软件", "7-Zip", "OBS Studio"].iter().enumerate() {
                let item = ItemRef::Software { group: 0, index };
                let face = crate::item_icon::Face::Glyph('\u{E74C}');
                tasks::add(s, item, (*name).to_owned(), face);
            }
        }
        Show::NewVersion => {
            s.update = Some(UpdateInfo {
                version: "1.1.0".into(),
                forced: false,
            });
            go(ui, s, PageId::Home);
        }
        Show::WrongTime => {
            s.clock_tip_closed = false;
            *lock(&s.shared.clock) = ClockState::Known(clock::Reading {
                offset_ms: 7_200_000,
                measured_at_ms: clock::now_ms(),
                precise: true,
            });
            go(ui, s, PageId::Home);
        }
        Show::Toast(severity) => ui.toast(
            "这是标题",
            "这是一条示例说明，用来看信息栏在页面里的样子。",
            severity,
        ),
        Show::Splash => splash(ui, s),
        Show::FirstLogon => first_logon(ui),
        Show::Pe(kind) => window(s, Extra::Pe(pe(kind))),
        Show::Setup(kind) => window(s, Extra::Setup(Box::new(setup(kind)))),
        Show::Message => window(s, Extra::Message),
        Show::Password => window(s, Extra::Password(String::new())),
        Show::Crash(record) => window(s, Extra::Crash(record)),
    }
    ui.rebuild();
}

fn prompt(forced: bool, customized: bool) -> UpdatePrompt {
    UpdatePrompt {
        version: "1.1.0".into(),
        current: "1.0.0".into(),
        changelog: (1..=12)
            .map(|line| format!("第 {line} 条更新内容，用来看更新日志的样子。"))
            .collect::<Vec<_>>()
            .join("\n"),
        customized_images: if customized {
            vec![r"PE\LetRecovery-PE.wim".into()]
        } else {
            Vec::new()
        },
        forced,
        keep: if customized {
            KeepImages::Possible(vec![KeptImage {
                path: r"PE\LetRecovery-PE.wim".into(),
                startup: r"PECMD 脚本 X:\Windows\System32\pecmd.ini".into(),
                program: r"X:\LetRecovery\LetRecovery-PE.exe".into(),
            }])
        } else {
            KeepImages::NotNeeded
        },
    }
}

fn window(s: &mut S, extra: Extra) {
    s.debug.extra = Some(extra);
    s.debug.extra_open = true;
}

fn pe(kind: u8) -> PeProgress {
    let steps = ["检查", "释放系统", "设置系统", "完成"];
    let steps = steps.map(str::to_owned).to_vec();
    let (current, percent) = [(1, 43), (4, 100), (1, 43)][usize::from(kind.min(2))];
    PeProgress {
        status: ["正在安装系统", "系统安装完成", "系统没有安装成功"][usize::from(kind.min(2))]
            .to_owned(),
        hint: if kind == 0 {
            "请不要关闭电源。".into()
        } else {
            String::new()
        },
        steps: Some((steps, current)),
        failed: kind == 2,
        percent: Some(percent),
        banner: (kind == 2).then(|| Banner::Error {
            title: "没有释放成功".into(),
            message: "这是模拟的失败原因。".into(),
        }),
    }
}

fn setup(kind: u8) -> SetupView {
    SetupView {
        uninstall: kind == 4,
        version: "1.1.0".into(),
        installed: if kind == 4 {
            "1.0.0".into()
        } else {
            String::new()
        },
        relation: Relation::New,
        place: SmartPlace {
            directory: Some(r"D:\LetRecovery".into()),
            automatic: true,
            note: String::new(),
        },
        needed: 900 << 20,
        launch: true,
        license: "这里是许可证全文。".repeat(200),
        phase: match kind {
            1 => SetupPhase::Working {
                percent: 46,
                file: r"PE\LetRecovery-PE.wim".into(),
                cancellable: true,
            },
            2 => SetupPhase::Done {
                note: String::new(),
            },
            3 => SetupPhase::Failed {
                message: "这是模拟的失败原因。".into(),
            },
            5 => SetupPhase::Running(InUse::Idle),
            6 => SetupPhase::Running(InUse::Busy),
            7 => SetupPhase::Running(InUse::Unknown),
            _ => SetupPhase::Ready,
        },
        ..SetupView::default()
    }
}

/// 主窗口以外的界面：各放在一个子窗口里。大小和画法都用真的那一份，这里只给示例数据
fn extra(ui: &mut Ui, s: &mut S) {
    let Some(extra) = s.debug.extra.as_mut() else {
        return;
    };
    let (kind, title, (width, height)) = match extra {
        Extra::Pe(_) => (0, "LetRecovery PE", pe_view::WINDOW),
        Extra::Setup(_) => (1, "LetRecovery", setup_view::WINDOW),
        // 高度跟着内容走，这里是最多多高
        Extra::Message => (2, "LetRecovery", standalone::WINDOW),
        Extra::Password(_) => (3, "LetRecovery", standalone::WINDOW),
        Extra::Crash(_) => (4, "LetRecovery", standalone::WINDOW),
    };
    let cfg = WindowCfg::new(title);
    let cfg = if kind < 2 {
        cfg.size(width, height).min_size(width, height)
    } else {
        cfg.size(width, 240.0).resizable(false).fit_height(height)
    };
    let mut done = false;
    let opened = &mut s.debug.extra_open;
    // 每一种各用一个窗口，换一种时不沿用上一个的大小和标题
    ui.keyed(kind, |ui| {
        ui.window(opened, &cfg, |ui| match extra {
            Extra::Pe(view) => pe_view::progress(ui, view),
            Extra::Setup(view) => {
                let action = view.frame(ui);
                done = matches!(action, Some(SetupAction::Close | SetupAction::Back));
            }
            Extra::Message => {
                let text = "这里写着为什么不能启动，以及用户可以怎么做。";
                done = standalone::message_view(ui, "LetRecovery 无法启动", text);
            }
            Extra::Password(text) => {
                let message = "此版本需要密码，请输入后继续。";
                done = standalone::password_view(ui, "请输入使用密码", message, text).is_some();
            }
            Extra::Crash(record) => {
                let answer = standalone::crash_view(ui, record);
                done = answer.is_some_and(|answer| answer != CrashAnswer::Show);
            }
        })
    });
    if done {
        s.debug.extra_open = false;
    }
    if !s.debug.extra_open {
        s.debug.extra = None;
        ui.rebuild();
    }
}

/// 启动界面自己开一个窗口，三秒后收起
fn splash(ui: &Ui, s: &S) {
    let text = crate::splash::SplashText {
        product: s.cfg.product_name.clone(),
        suffix: "(Next)".into(),
        note: Some(t!("内部测试版")),
    };
    let dark = ui.is_dark();
    std::thread::spawn(move || {
        if let Some(window) = crate::splash::Splash::show(text, dark) {
            std::thread::sleep(Duration::from_secs(3));
            window.close();
        }
    });
}

/// 重装后第一次进桌面时的小弹窗：三个软件依次下载、安装
fn first_logon(ui: &Ui) {
    let dark = ui.is_dark();
    std::thread::spawn(move || {
        let started = Instant::now();
        crate::toast::show(dark, true, move || {
            let at = started.elapsed().as_secs_f32();
            (at < 12.0).then(|| first_logon_view(at))
        });
    });
}

fn first_logon_view(at: f32) -> ToastView {
    const EACH: f32 = 3.0;
    let names = ["7-Zip", "火绒安全软件", "Firefox"];
    let rows = names.iter().enumerate().map(|(index, name)| {
        let part = at / EACH - index as f32;
        let (detail, mark) = if part >= 1.0 {
            ("已安装".to_owned(), Mark::Done)
        } else if part >= 0.0 {
            (format!("正在下载 · {:.0}%", part * 100.0), Mark::Busy)
        } else {
            ("等待中".to_owned(), Mark::Waiting)
        };
        ToastRow {
            name: (*name).to_owned(),
            detail,
            progress: Some(part.clamp(0.0, 1.0)),
            mark,
        }
    });
    let finished = ((at / EACH) as usize).min(names.len());
    ToastView {
        caption: "正在安装软件".into(),
        title: names[finished.min(names.len() - 1)].into(),
        count: format!("{finished}/{}", names.len()),
        progress: Some((at / EACH / names.len() as f32).min(1.0)),
        mark: if finished == names.len() {
            Mark::Done
        } else {
            Mark::Busy
        },
        rows: rows.collect(),
        heading: "正在安装预装的软件".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_its_own_name_and_target() {
        let mut names = Vec::new();
        for (_, items) in GROUPS {
            assert!(!items.is_empty());
            names.extend(items.iter().map(|(name, _)| *name));
        }
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all);
        // 主导航的每一页都列出来了
        for page in [
            PageId::Home,
            PageId::Install,
            PageId::Backup,
            PageId::Download,
            PageId::Tools,
            PageId::Hardware,
            PageId::Settings,
            PageId::About,
        ] {
            let listed =
                |(_, items): &Group| items.iter().any(|(_, show)| *show == Show::Page(page));
            assert!(GROUPS.iter().any(listed), "{page:?}");
        }
    }

    #[test]
    fn the_first_logon_sample_ends_with_everything_installed() {
        let last = first_logon_view(11.9);
        assert!(last.rows.iter().all(|row| row.mark == Mark::Done));
        assert_eq!(first_logon_view(0.0).rows[1].mark, Mark::Waiting);
    }
}
