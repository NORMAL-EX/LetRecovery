// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 公告：启动后从服务器读取一次，看过的不再显示。
//!
//! - 提示公告：主页（主页关掉时在系统安装页）顶部的提示条，点关闭就算已读；
//! - 弹窗公告：对话框，正文是 Markdown，关掉就算已读。一次只弹一条，有任务在进行、或者别的对话框开着时先等着。
//!   正文里可以有脚本（[`notice_script`]），用来评分、投票、收集意见。
//!
//! 读不到（没有网络、服务器出错）时什么也不显示，也不打扰用户。
use super::*;
use crate::markdown;
use crate::modal::{self, ModalAction, ModalButton, ModalPart, ModalSpec, ModalState};
use crate::notice_script::{self, Act, Running};
use letscript::Value;

/// 提示条同时最多显示几条，其余的等前面的关掉
const MAX_TIPS: usize = 3;

#[derive(Default)]
pub(super) struct NoticeState {
    requested: bool,
    slot: Arc<Mutex<Option<Vec<Announcement>>>>,
    list: Vec<Announcement>,
    /// 正在弹出的公告
    popup: Option<Announcement>,
    popup_ui: ModalState,
    /// 弹出的公告里有脚本时
    running: Option<Running>,
    /// 换过语言：文字要按新语言重新选
    stale: bool,
}

/// 换语言后重新读取
pub(super) fn relocalize(s: &mut S) {
    s.notice.stale = true;
}

fn load(ui: &mut Ui, s: &mut S) {
    s.notice.requested = true;
    s.notice.stale = false;
    let (be, slot, proxy) = (s.be.clone(), s.notice.slot.clone(), ui.proxy());
    std::thread::spawn(move || {
        let list = be.announcements();
        *lock(&slot) = Some(list);
        proxy.refresh();
    });
}

/// 每次构建都调用：第一次时开始读取，读到后收下
pub(super) fn poll(ui: &mut Ui, s: &mut S) {
    let arrived = lock(&s.notice.slot).take();
    if let Some(list) = arrived {
        s.notice.list = list;
    }
    if !s.notice.requested || s.notice.stale {
        load(ui, s);
    }
}

/// 记为已读并从列表里去掉
fn read(s: &mut S, id: &str) {
    s.be.mark_announcement_read(id);
    s.notice.list.retain(|a| a.id != id);
}

fn tone(level: AnnouncementLevel) -> Tone {
    match level {
        AnnouncementLevel::Info => Tone::Info,
        AnnouncementLevel::Success => Tone::Success,
        AnnouncementLevel::Warning => Tone::Warning,
        AnnouncementLevel::Critical => Tone::Error,
    }
}

/// 提示公告
pub(super) fn tips(ui: &mut Ui, s: &mut S) {
    let tips: Vec<Announcement> = s
        .notice
        .list
        .iter()
        .filter(|a| a.kind == AnnouncementKind::Tip)
        .take(MAX_TIPS)
        .cloned()
        .collect();
    for tip in tips {
        let body = markdown::plain(&tip.body);
        let action = tip.link.as_ref().map(|(text, _)| text.as_str());
        let (clicked, closed) = ui.keyed(&tip.id, |ui| {
            let r = ui
                .custom(ActionInfoBar::new, |w| {
                    w.set(
                        &tip.title,
                        &body,
                        tone(tip.level),
                        action.unwrap_or(""),
                        true,
                    )
                })
                .fill();
            (r.clicked(), r.changed())
        });
        if clicked {
            if let Some((_, url)) = &tip.link {
                s.be.open_url(url);
            }
        }
        if clicked || closed {
            read(s, &tip.id);
            ui.rebuild();
        }
    }
}

/// 本地时间比世界时早多少秒
fn utc_offset() -> f64 {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
        // SAFETY: both functions only return a value.
        let (l, u) = unsafe { (GetLocalTime(), GetSystemTime()) };
        let minutes = |t: &windows::Win32::Foundation::SYSTEMTIME| {
            i32::from(t.wHour) * 60 + i32::from(t.wMinute)
        };
        let day = |t: &windows::Win32::Foundation::SYSTEMTIME| (t.wYear, t.wMonth, t.wDay);
        let days = match day(&l).cmp(&day(&u)) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
        f64::from((minutes(&l) - minutes(&u) + days * 1440) * 60)
    }
    #[cfg(not(windows))]
    {
        0.0
    }
}

/// 脚本里的 `app`
fn app_info(ui: &Ui, s: &S) -> Value {
    let version = s.cfg.version.trim_start_matches('v');
    Value::map(vec![
        ("version".into(), Value::text(version)),
        ("language".into(), Value::text(i18n::language_code())),
        ("dark".into(), Value::Bool(ui.is_dark())),
        (
            "windows".into(),
            Value::Number(f64::from(s.be.windows_build())),
        ),
        ("now".into(), Value::Number((clock::now_ms() / 1000) as f64)),
        ("utc_offset".into(), Value::Number(utc_offset())),
    ])
}

/// 弹窗公告；`quiet` = 现在不适合弹出（有任务在进行，或别的对话框开着）
pub(super) fn popup(ui: &mut Ui, s: &mut S, quiet: bool) {
    if s.notice.popup.is_none() && !quiet {
        let next = s
            .notice
            .list
            .iter()
            .find(|a| a.kind == AnnouncementKind::Popup)
            .cloned();
        s.notice.running = next
            .as_ref()
            .filter(|a| notice_script::scripted(&a.body))
            .map(|a| Running::open(&a.id, &a.body, &s.be.notice_memory(&a.id)));
        s.notice.popup = next;
    }
    let current = s.notice.popup.clone();
    let scripted = s.notice.running.is_some();
    let spec = current.as_ref().map(|a| {
        let mut buttons = Vec::new();
        if let Some((text, _)) = &a.link {
            buttons.push(ModalButton::primary(text, true));
        }
        buttons.push(if scripted {
            ModalButton::normal(&t!("关闭")).plain()
        } else {
            ModalButton::normal(&t!("确定"))
        });
        ModalSpec {
            title: a.title.clone(),
            // 有脚本时整个正文由它画：文字和控件要按写的顺序排
            parts: if scripted {
                Vec::new()
            } else {
                vec![ModalPart::Markdown(a.body.clone())]
            },
            buttons,
        }
    });
    let app = app_info(ui, s);
    let mut acts = Vec::new();
    let (be, running) = (&s.be, &mut s.notice.running);
    let action = modal::show_with(ui, &mut s.notice.popup_ui, spec.as_ref(), |ui| {
        if let Some(running) = running {
            acts = running.show(ui, be, app);
        }
    });
    let Some(current) = current else { return };
    let (mut done, mut later) = (false, None);
    for act in acts {
        match act {
            Act::Open(url) => s.be.open_url(&url),
            Act::Copy(text) => {
                s.be.copy_text(&text);
            }
            Act::Close => done = true,
            Act::Later(days) => later = Some(days),
            Act::Go(page) => {
                if let Some(page) = s.page(PAGES[page]) {
                    ui.navigate(page);
                }
                done = true;
            }
        }
    }
    match action {
        None => {}
        // 正文里的链接：在浏览器里打开，公告继续开着
        Some(ModalAction::Link(url)) => s.be.open_url(&url),
        Some(action) => {
            // 第一个按钮是附带的链接
            if let (ModalAction::Button(0), Some((_, url))) = (action, &current.link) {
                s.be.open_url(url);
            }
            done = true;
        }
    }
    if let Some(days) = later {
        s.be.postpone_notice(&current.id, days);
        s.notice.list.retain(|a| a.id != current.id);
    } else if done {
        read(s, &current.id);
    } else {
        return;
    }
    s.notice.popup = None;
    s.notice.running = None;
    ui.rebuild();
}

/// 和 `letscript::check::PAGES` 的顺序一样
const PAGES: [PageId; 8] = [
    PageId::Home,
    PageId::Install,
    PageId::Backup,
    PageId::Download,
    PageId::Tools,
    PageId::Hardware,
    PageId::Settings,
    PageId::About,
];
