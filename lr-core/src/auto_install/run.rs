// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 从打开安装程序到装完的整个过程。
use std::path::Path;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::eyes::{Eyes, Family};
use super::hands;
use super::judge::{
    clean, decide, says_finished, Decision, Item, Kind, Screen, Source, Stage, Tried,
};
use super::picture::Picture;
use super::{arrived, inventory, present, Entry, Hints, Outcome, Step};

const TICK: Duration = Duration::from_millis(400);
/// 点完以后等多久看有没有反应
const PATIENCE: Duration = Duration::from_secs(4);
/// 没有窗口、画面不变、也没在干活：过这么久就请用户来
const IDLE: Duration = Duration::from_secs(45);
/// 点遍了还是没反应：再等这么久（可能在后台准备）
const STUCK: Duration = Duration::from_secs(12);
/// 装好以后，这么久没有再写文件就把窗口关掉
const SETTLED: Duration = Duration::from_secs(5);
/// 装好以后最多再等这么久
const FAREWELL: Duration = Duration::from_secs(300);
/// 用户自己装的时候：窗口都关了、进程还在，再等这么久
const LINGER: Duration = Duration::from_secs(20);

struct Session<'a> {
    before: Vec<Entry>,
    hints: &'a Hints,
    same: &'a dyn Fn(&str) -> bool,
    checked: Instant,
    found: bool,
}

impl Session<'_> {
    /// 装好没有。读注册表不便宜，隔一会儿才看一次
    fn installed(&mut self) -> bool {
        if !self.found && self.checked.elapsed() >= Duration::from_millis(1200) {
            self.checked = Instant::now();
            self.found = arrived(&self.before, &inventory(), self.hints, self.same);
        }
        self.found
    }
    fn installed_now(&mut self) -> bool {
        self.checked = Instant::now() - Duration::from_secs(10);
        self.installed()
    }
}

fn describe(screens: &[Screen]) -> String {
    let mut out = String::new();
    for screen in screens {
        out.push_str(&format!("\n  窗口 {:?} {:?}", screen.title, screen.area));
        for item in screen.items.iter().take(40) {
            let text: String = clean(&item.text).chars().take(40).collect();
            out.push_str(&format!(
                "\n    {:?} {:?} {text:?} {:?}{}",
                item.source,
                item.kind,
                item.area,
                if item.enabled { "" } else { " 不可用" }
            ));
        }
    }
    out
}

/// 存成位图：不用额外的库，哪里都能打开
fn save(picture: &Picture, path: &Path) -> std::io::Result<()> {
    let row = (picture.w * 3).div_ceil(4) * 4;
    let size = 54 + row * picture.h;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(picture.w as i32).to_le_bytes());
    out.extend_from_slice(&(picture.h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..picture.h).rev() {
        let start = out.len();
        for p in &picture.px[y * picture.w..(y + 1) * picture.w] {
            out.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        out.resize(start + row, 0);
    }
    std::fs::write(path, out)
}

/// 停手时把看到的记进日志、留一张截图：下次好知道该怎么认
fn keep_evidence(eyes: &Eyes, screens: &[Screen], folder: Option<&Path>) {
    log::warn!("[AUTO] 认不出下一步，窗口上看到的：{}", describe(screens));
    let Some(folder) = folder else { return };
    for (index, picture) in eyes.shots().take(3).enumerate() {
        let path = folder.join(format!("auto-install-{index}.bmp"));
        match save(picture, &path) {
            Ok(()) => log::warn!("[AUTO] 截图在 {}", path.display()),
            Err(error) => log::warn!("[AUTO] 截图没有存下来: {error}"),
        }
    }
}

fn start(installer: &Path) -> std::io::Result<std::process::Child> {
    let msi = installer
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("msi"));
    let mut command = if msi {
        let mut command = Command::new("msiexec.exe");
        command.arg("/i").arg(installer);
        command
    } else {
        Command::new(installer)
    };
    if let Some(folder) = installer.parent().filter(|f| f.is_dir()) {
        command.current_dir(folder);
    }
    command.spawn()
}

/// 打开安装程序，替用户一步步点完。`same` 比较目录里的名称和登记的名称；`tell` 告诉界面到哪一步了；
/// `evidence` 是停手时放截图的文件夹
pub fn run(
    installer: &Path,
    hints: &Hints,
    same: &dyn Fn(&str) -> bool,
    evidence: Option<&Path>,
    tell: &mut dyn FnMut(Step),
) -> std::io::Result<Outcome> {
    let mut session = Session {
        before: inventory(),
        hints,
        same,
        checked: Instant::now(),
        found: false,
    };
    // 本来就装着：名称对得上也不能说明这次装好了
    let already = present(&session.before, hints, same);
    let mut child = start(installer)?;
    log::info!("[AUTO] 打开 {}，进程 {}", installer.display(), child.id());
    tell(Step::Working);
    let mut family = Family::new(child.id());
    let mut eyes = Eyes::new(hints.agree.clone());
    let mut tried = Tried::default();
    let mut signs = Signs::default();
    // 刚点了什么：窗口、第几页、什么时候
    let mut pending: Option<(usize, u64, Instant)> = None;
    // 装好的时刻，和那时已经在运行的进程
    let mut finishing: Option<(Instant, Vec<u32>)> = None;
    loop {
        sleep(TICK);
        let _ = child.try_wait();
        family.refresh();
        if !family.alive() {
            return Ok(end(&mut session, already));
        }
        let own = finishing.as_ref().map(|(_, own)| own.as_slice());
        let screens = eyes.look(&family, own);
        signs.note(&screens, family.effort());
        let done = says_finished(&screens, hints);
        if finishing.is_none() {
            let found = !already && session.installed();
            if found || done {
                log::info!(
                    "[AUTO] 装好了（{}）",
                    if found {
                        "查到了"
                    } else {
                        "窗口上说的"
                    }
                );
                finishing = Some((Instant::now(), family.members()));
                pending = None;
            }
        }
        if let Some((window, page, when)) = pending {
            let same_page = screens.iter().any(|s| s.id == window && s.look == page);
            if same_page && when.elapsed() < PATIENCE {
                continue;
            }
            pending = None;
        }
        let stage = if finishing.is_some() {
            Stage::Finishing
        } else {
            Stage::Installing
        };
        match decide(&screens, stage, hints, &tried) {
            Decision::Press {
                screen,
                item,
                method,
            } => {
                let Some(on) = screens.iter().find(|s| s.id == screen) else {
                    continue;
                };
                // 按颜色找的按钮不知道上面写着什么，完成页上的“立即体验”也是一块颜色：点之前先查一次
                let blind = matches!(item.source, Source::Picture | Source::Reading);
                if blind && stage == Stage::Installing && !already && session.installed_now() {
                    log::info!("[AUTO] 装好了（查到了）");
                    finishing = Some((Instant::now(), family.members()));
                    continue;
                }
                let sent = hands::press(screen, &item, method, &mut eyes);
                log::info!(
                    "[AUTO] 点 {:?}（{:?} {:?}，{method:?}，第 {} 页）{}",
                    clean(&item.text),
                    item.source,
                    item.kind,
                    on.look,
                    if sent { "" } else { "没有发出去" }
                );
                tried.note(on, &item);
                signs.press();
                if sent {
                    pending = Some((screen, on.look, Instant::now()));
                }
            }
            Decision::Refused(text) => {
                log::warn!("[AUTO] 安装程序说：{text}");
                leave(&mut eyes, &mut family, None);
                return Ok(Outcome::Refused(text));
            }
            verdict => {
                if let Some((since, own)) = &finishing {
                    // 登记往往早于真正装完（火绒在进度 90% 左右就登记了）。窗口上说装完了，或者停在一个有按钮的
                    // 页面上不动了，才能关；只有进度条的页面还在装，不能动
                    let stopped = screens.iter().any(|s| {
                        let button = |i: &Item| i.kind == Kind::Button && i.enabled;
                        s.items.iter().any(button)
                    });
                    let settled = if done || screens.is_empty() {
                        signs.writes.elapsed() >= SETTLED
                    } else {
                        stopped && signs.still() >= SETTLED * 3
                    };
                    if settled {
                        leave(&mut eyes, &mut family, Some(own));
                        return Ok(Outcome::Installed);
                    }
                    if since.elapsed() >= FAREWELL {
                        // 一直看不出装没装完：软件已经登记了，窗口留给用户自己关
                        for window in eyes.windows(&family, Some(own)) {
                            hands::lower(window);
                        }
                        return Ok(Outcome::Installed);
                    }
                } else if signs.hopeless(&verdict) {
                    keep_evidence(&eyes, &screens, evidence);
                    for window in eyes.windows(&family, None) {
                        hands::lower(window);
                    }
                    tell(Step::YourTurn);
                    return Ok(watch(&mut session, &mut family, &eyes, already));
                }
            }
        }
    }
}

/// 有没有在往前走的各种迹象，记的是最后一次出现的时刻
struct Signs {
    pages: Vec<(usize, u64)>,
    effort: (u64, u64),
    /// 翻页，或者刚点过
    turned: Instant,
    /// 在写文件
    writes: Instant,
    /// 处理器在忙
    busy: Instant,
}

impl Default for Signs {
    fn default() -> Self {
        let now = Instant::now();
        Signs {
            pages: Vec::new(),
            effort: (0, 0),
            turned: now,
            writes: now,
            busy: now,
        }
    }
}

impl Signs {
    fn note(&mut self, screens: &[Screen], effort: (u64, u64)) {
        let now = Instant::now();
        // 只能看颜色的窗口，动画会让“主按钮”忽有忽无，它翻页不算动静
        let pages: Vec<(usize, u64)> = screens
            .iter()
            .map(|s| {
                let readable = s.items.iter().any(|item| item.source != Source::Picture);
                (s.id, if readable { s.look } else { 0 })
            })
            .collect();
        if pages != self.pages {
            self.turned = now;
        }
        // 每个周期用掉 2% 以上的处理器、写了 64 KB 以上
        if effort.0.saturating_sub(self.effort.0) > TICK.as_nanos() as u64 / 100 / 50 {
            self.busy = now;
        }
        if effort.1.saturating_sub(self.effort.1) > 64 * 1024 {
            self.writes = now;
        }
        self.pages = pages;
        self.effort = effort;
    }
    fn press(&mut self) {
        self.turned = Instant::now();
    }
    /// 画面和文件都多久没有动静了
    fn still(&self) -> Duration {
        self.turned.elapsed().min(self.writes.elapsed())
    }
    /// 该请用户来了
    fn hopeless(&self, verdict: &Decision) -> bool {
        match verdict {
            // 有能点的，但都试过了
            Decision::Stuck => self.still() >= STUCK,
            // 没有认识的按钮：处理器还在忙时多等一会儿，但界面上的动画也会让它一直忙
            _ => self.still() >= IDLE && (self.busy.elapsed() >= IDLE || self.still() >= IDLE * 2),
        }
    }
}

/// 把窗口关掉，问要不要退出时说要
fn leave(eyes: &mut Eyes, family: &mut Family, own: Option<&[u32]>) {
    for window in eyes.windows(family, own) {
        hands::close(window);
    }
    let mut tried = Tried::default();
    for _ in 0..10 {
        sleep(TICK);
        family.refresh();
        let screens = eyes.look(family, own);
        if screens.is_empty() {
            return;
        }
        let step = decide(&screens, Stage::Leaving, &Hints::default(), &tried);
        if let Decision::Press {
            screen,
            item,
            method,
        } = step
        {
            hands::press(screen, &item, method, eyes);
            if let Some(on) = screens.iter().find(|s| s.id == screen) {
                tried.note(on, &item);
            }
        }
    }
}

/// 用户自己在装：只等结果
fn watch(session: &mut Session, family: &mut Family, eyes: &Eyes, already: bool) -> Outcome {
    let own = family.members();
    let mut empty_since: Option<Instant> = None;
    loop {
        sleep(TICK);
        family.refresh();
        if !family.alive() {
            return end(session, already);
        }
        if eyes.windows(family, Some(&own)).is_empty() {
            // 安装窗口关了，但还有进程没退出：可能是装好的软件自己启动了，也可能还在后台收尾
            let since = *empty_since.get_or_insert_with(Instant::now);
            if !already && session.installed() || since.elapsed() >= LINGER {
                return end(session, already);
            }
        } else {
            empty_since = None;
        }
    }
}

/// 安装程序都退出了：装好没有。有的条目写得晚一点，多等几秒
fn end(session: &mut Session, already: bool) -> Outcome {
    for _ in 0..8 {
        // 本来就有的，重装一遍看不出区别，算装好
        if already || session.installed_now() {
            return Outcome::Installed;
        }
        sleep(Duration::from_millis(500));
    }
    Outcome::NotInstalled
}
