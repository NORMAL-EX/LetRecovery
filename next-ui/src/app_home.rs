// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 主页：左上角是问候语，本机情况、待办事项和新版本都写成问候语下面的正文；中间是大号 emoji，下面是常用功能。冬天整页
//! 飘雪（[`crate::snow`]），春、夏、秋各有各的样子（[`crate::meadow`]）。可以在“设置”里关闭主页。
//!
//! 正文的内容全部在 [`crate::insight`] 里决定；这里只负责读取本机概况、显示和执行附带的操作。
use super::*;
use crate::controls_ext::text_link;
use crate::insight::{self, Act, Insight, Level, PcFacts, Situation, SyncStage};
use crate::meadow::Season;
use crate::meadow_view::{Meadow, MeadowField};
use crate::snow::{Snow, SnowField};
use crate::solar_terms;
use crate::widgets::DodgeArena;

/// 本机概况里会变的几项每隔多久重读一次（秒）
const PULSE: f64 = 15.0;
/// 同步成功的提示显示多久（秒）
const SYNC_RESULT: f64 = 15.0;
/// 正文最多几行（不含新版本那一行）；必须处理的事在前
const LINES: usize = 2;
/// 中间的 emoji 有多大
const EMOJI: f32 = 168.0;
/// 页面最下面给积雪、草地、水面、落叶留的地方：窗口小、要滚动时，最后的内容不会被盖住
const SNOW_ROOM: f32 = 56.0;
/// 页面里上下两块之间的距离（框架的页面容器）
const PAGE_GAP: f32 = 12.0;

#[derive(Default)]
pub(super) struct HomeState {
    facts: Option<PcFacts>,
    slot: Arc<Mutex<Option<PcFacts>>>,
    loading: bool,
    next: f64,
    /// 同步之前的偏差（毫秒）
    offset_before: i64,
    /// 换过语言：概况里的文字要重新读
    stale: bool,
    /// 雪地：去别的页面再回来，堆的雪人还在
    snow: Option<Snow>,
    /// 春、夏、秋：去别的页面再回来，种的花、扫的叶子还在
    meadow: Option<Meadow>,
}

/// 换语言后重新读取（系统名称等文字随语言变化）
pub(super) fn relocalize(s: &mut S) {
    s.home.stale = true;
}

/// 主页是不是关掉了
pub(super) fn hidden(s: &S) -> bool {
    !s.be.home_enabled()
}

/// 后台读取本机概况；`full` = 全部重读，否则只刷新会变的几项
fn load(ui: &mut Ui, s: &mut S, full: bool) {
    if s.home.loading {
        return;
    }
    s.home.loading = true;
    let (be, slot, proxy) = (s.be.clone(), s.home.slot.clone(), ui.proxy());
    let known = s.home.facts.clone().filter(|_| !full);
    std::thread::spawn(move || {
        let facts = match known {
            Some(mut facts) => {
                be.pc_pulse(&mut facts);
                Some(facts)
            }
            None => be.pc_facts(),
        };
        *lock(&slot) = Some(facts.unwrap_or_default());
        proxy.refresh();
    });
}

fn poll(ui: &mut Ui, s: &mut S) {
    let arrived = lock(&s.home.slot).take();
    if let Some(facts) = arrived {
        s.home.loading = false;
        s.home.next = ui.now() + PULSE;
        s.home.facts = Some(facts);
    }
    let full = s.home.facts.is_none() || s.home.stale;
    if full {
        s.home.stale = false;
        load(ui, s, true);
    } else if crate::controls_ext::due(ui, &mut s.home.next, s.home.loading, PULSE) {
        load(ui, s, false);
    }
}

fn sync_stage(ui: &Ui, s: &S) -> SyncStage {
    match &*lock(&s.shared.sync) {
        SyncState::Syncing => SyncStage::Running,
        SyncState::Failed => SyncStage::Failed,
        SyncState::Done if s.sync_done.is_some_and(|at| ui.now() - at < SYNC_RESULT) => {
            SyncStage::Done
        }
        _ => SyncStage::Idle,
    }
}

/// 问候语下面的一行正文，后面可以跟一个链接
struct Line {
    text: String,
    link: String,
    act: Option<Act>,
}

pub(super) fn page(ui: &mut Ui, s: &mut S) {
    poll(ui, s);
    // 问候语就是标题，不再另写一个“主页”
    ui.hide_page_title();
    let milestone = festival::milestone(s.moment().date);
    scene(ui, s, milestone.is_some());
    notice::tips(ui, s);
    let act = greeting(ui, s, milestone);
    ui.space(12.0);
    let (today, _) = greeting_today(s);
    let picture = Picture::Emoji(if milestone.is_some() {
        Emoji::Snowflake
    } else {
        today.emoji
    });
    ui.center(|ui| {
        ui.custom(|| EmojiView::new(picture, EMOJI), |w| w.picture = picture);
    });
    ui.space(4.0);
    entries(ui, s);
    ui.space(SNOW_ROOM);
    if let Some(act) = act {
        perform(ui, s, act);
    }
}

/// 雪季里下雪，纪念日当天不管什么季节都下；别的日子是春天的草地、夏天的水面或秋天的落叶。
/// 放在页面最前面，别的控件都先于它响应鼠标
fn scene(ui: &mut Ui, s: &mut S, special: bool) {
    let seed = s.seed;
    let below = [0.0, 0.0, 0.0, -PAGE_GAP];
    let moment = s.moment();
    let depth = crate::snow::season(moment.date, &s.cfg.region).or(special.then_some(0.8));
    if let Some(depth) = depth {
        s.home.meadow = None;
        let snow = s
            .home
            .snow
            .get_or_insert_with(|| Snow::new(depth, seed))
            .clone();
        snow.set_season(depth);
        ui.custom(|| SnowField::new(snow), |_| {}).margin(below);
        return;
    }
    s.home.snow = None;
    let season = Season::of(moment.date, &s.cfg.region);
    if s.home.meadow.as_ref().is_none_or(|m| m.season() != season) {
        s.home.meadow = Some(Meadow::new(season, seed));
    }
    let Some(meadow) = s.home.meadow.clone() else {
        return;
    };
    // 深色主题下总是夜里：萤火虫在浅色页面上看不清
    meadow.set_night(ui.is_dark() || !(6..19).contains(&moment.hour));
    let same = meadow.clone();
    ui.custom(|| MeadowField::new(meadow), |w| w.set(same))
        .margin(below);
}

/// 现在能说的提示，最要紧的在前
fn tips(ui: &mut Ui, s: &mut S, facts: &PcFacts, stage: SyncStage) -> Vec<Insight> {
    if stage == SyncStage::Done {
        ui.refresh_after(1.0);
    }
    let offset = s.clock_offset();
    if stage == SyncStage::Idle {
        if let Some(offset) = offset.filter(|o| o.abs() >= clock::THRESHOLD_MS) {
            s.home.offset_before = offset;
        }
    }
    insight::insights(&Situation {
        facts,
        // 正在同步时继续显示原来的提示，按钮变成“正在同步”
        offset_ms: if stage == SyncStage::Running {
            Some(s.home.offset_before)
        } else {
            offset
        },
        offset_before_ms: s.home.offset_before,
        sync: if stage == SyncStage::Running {
            SyncStage::Idle
        } else {
            stage
        },
        now: clock::now_ms().div_euclid(1000),
        built_at: s.cfg.built_at,
        moment: s.moment(),
        easy: s.be.ui_mode() == 0,
        region: &s.cfg.region,
    })
}

/// 问候语与正文：节日、纪念日或按时段的问候；下面写这台电脑现在的情况
fn greeting(ui: &mut Ui, s: &mut S, milestone: Option<festival::Milestone>) -> Option<Act> {
    let (today, _) = greeting_today(s);
    let mut title = t!(today.title);
    let mut lines = Vec::new();
    if let Some((heading, text)) = milestone.map(|m| m.text()) {
        title = heading;
        lines.push(Line {
            text,
            link: String::new(),
            act: None,
        });
    } else if let Some(term) = solar_terms::on(s.moment().date)
        .filter(|_| solar_terms::observed_in(&s.cfg.region))
        .map(solar_terms::name)
    {
        // 节气当天跟在问候语后面
        title = t!("{}，今天是{}", title, term);
    }
    let stage = sync_stage(ui, s);
    if let Some(facts) = s.home.facts.clone() {
        let (urgent, others): (Vec<Insight>, Vec<Insight>) = tips(ui, s, &facts, stage)
            .into_iter()
            .partition(|tip| tip.level == Level::Alert);
        // 没有必须处理的事时说一条别的：取剩下的里面最要紧的一级，同一级有几条时每天换一条
        let level = others.first().map(|tip| tip.level);
        let same = others.iter().filter(|tip| Some(tip.level) == level).count();
        let day = s.moment().date.days().unsigned_abs() as usize;
        let spare = others.into_iter().nth(day.checked_rem(same).unwrap_or(0));
        let quiet = urgent.is_empty() && lines.is_empty();
        let shown = urgent.into_iter().chain(spare.filter(|_| quiet));
        for tip in shown.take(LINES) {
            let syncing = tip.act == Some(Act::SyncTime) && stage == SyncStage::Running;
            let link = match tip.act {
                Some(Act::SyncTime) if syncing => t!("正在同步"),
                Some(Act::SyncTime) if stage == SyncStage::Failed => t!("重试"),
                Some(a) => act_label(a),
                None => String::new(),
            };
            lines.push(Line {
                text: sentence(&tip.title, &tip.body),
                link,
                act: tip.act.filter(|_| !syncing),
            });
        }
    }
    let update = update_offer(s);
    let mut act = None;
    let mut open_update = false;
    ui.column_gap(6.0, |ui| {
        ui.title(&title);
        for (i, line) in lines.iter().enumerate() {
            ui.keyed(i, |ui| {
                ui.wrap(|ui| {
                    ui.hint(&line.text);
                    if !line.link.is_empty() && text_link(ui, &line.link) {
                        act = line.act;
                    }
                });
            });
        }
        if let Some((text, link)) = &update {
            ui.wrap(|ui| {
                ui.hint(text);
                open_update = text_link(ui, link);
            });
        }
        // 本机情况读完之前先占住位置，免得下面的内容往下跳
        for _ in lines.len() + usize::from(update.is_some())..1 {
            ui.hint(" ");
        }
    });
    if open_update {
        start_update(ui, s);
    }
    act
}

/// 标题和说明连成一句话；标题自己有句末标点时不再加
fn sentence(title: &str, body: &str) -> String {
    if body.is_empty() {
        title.to_owned()
    } else if title.ends_with(['。', '！', '？']) {
        format!("{title}{body}")
    } else if title.ends_with(['.', '!', '?']) {
        format!("{title} {body}")
    } else {
        t!("{}。{}", title, body)
    }
}

fn act_label(act: Act) -> String {
    match act {
        Act::SyncTime => t!("同步时间"),
        Act::CleanDisk => t!("清理"),
        Act::ExpandC => t!("扩容"),
        Act::Install => t!("安装系统"),
        Act::Backup => t!("备份系统"),
        Act::Hardware => t!("查看硬件"),
        Act::Unlock => t!("解锁"),
        Act::Settings(_) => t!("打开设置"),
    }
}

/// 常用入口；愚人节时“安装系统”会躲开鼠标
fn entries(ui: &mut Ui, s: &mut S) {
    let install = t!("安装系统");
    let mut go: Option<PageId> = None;
    let (_, prank) = greeting_today(s);
    if prank {
        ui.center(|ui| {
            if ui.button(&t!("投降")).clicked() {
                s.surrendered = true;
                ui.rebuild();
            }
        });
        let now = ui.now();
        let seed = s.seed;
        let mut next = None;
        let clicked = ui
            .custom(
                || DodgeArena::new(&install, 196.0, seed),
                |w| {
                    w.set_text(&install);
                    w.tick(now);
                    next = w.next_hop();
                },
            )
            .fill()
            .clicked();
        if clicked {
            go = Some(PageId::Install);
        }
        if let Some(t) = next {
            ui.refresh_after((t - now).max(0.02));
        }
        ui.center(|ui| secondary_actions(ui, s, &mut go));
    } else {
        ui.center(|ui| {
            if ui.primary(&install).clicked() {
                go = Some(PageId::Install);
            }
            secondary_actions(ui, s, &mut go);
        });
    }
    if let Some(p) = go.and_then(|p| s.page(p)) {
        ui.navigate(p);
    }
}

fn secondary_actions(ui: &mut Ui, s: &S, go: &mut Option<PageId>) {
    // 小白模式里这几个页面不显示
    if s.be.ui_mode() == 0 {
        return;
    }
    if s.cfg.features.backup && ui.button(&t!("备份系统")).clicked() {
        *go = Some(PageId::Backup);
    }
    if s.cfg.features.download && ui.button(&t!("下载镜像")).clicked() {
        *go = Some(PageId::Download);
    }
    if s.cfg.features.tools && ui.button(&t!("工具箱")).clicked() {
        *go = Some(PageId::Tools);
    }
}

fn perform(ui: &mut Ui, s: &mut S, act: Act) {
    let page = match act {
        Act::SyncTime => {
            s.start_sync(ui.proxy());
            ui.rebuild();
            return;
        }
        Act::CleanDisk => {
            tools::request(s, ToolId::CleanDisk);
            PageId::Tools
        }
        Act::ExpandC => {
            tools::request(s, ToolId::ExpandC);
            PageId::Tools
        }
        Act::Install => PageId::Install,
        Act::Backup => PageId::Backup,
        Act::Hardware => PageId::Hardware,
        Act::Unlock => {
            tools::request(s, ToolId::ManageBitLocker);
            PageId::Tools
        }
        Act::Settings(page) => {
            s.be.open_system_page(page);
            return;
        }
    };
    if let Some(p) = s.page(page) {
        ui.navigate(p);
    }
}
