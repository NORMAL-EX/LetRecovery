// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 主窗口之外的小窗口（新界面）：启动前的提示（定制版说明、无法启动的原因）与使用密码。
//! 窗口宽度固定，高度正好放下内容（`fluent::app::run_fit`），不留空白。建不起来时返回“没显示”，由调用方改用系统消息框。
use crate::controls_ext::{icon_sized, text_link};
use crate::i18n::tr;
use crate::t;
use fluent::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// 窗口的宽度，和内容再多也不超过的高度（超过时滚动）。两种窗口一样
pub const WINDOW: (f32, f32) = (480.0, 640.0);
const BUTTON: f32 = 96.0;

/// 左边图标，右边标题和说明
fn words(ui: &mut Ui, glyph: char, title: &str, message: &str) {
    ui.grid_top(&[Col::Auto, Col::Star(1.0)], |ui| {
        icon_sized(ui, glyph, 32.0);
        ui.column_gap(8.0, |ui| {
            ui.subtitle(title);
            ui.text(message);
        });
    });
}

/// 提示窗口的内容；点了“确定”返回 true
pub fn message_view(ui: &mut Ui, title: &str, message: &str) -> bool {
    words(ui, '\u{E946}', title, message);
    ui.space(8.0);
    ui.right(|ui| ui.primary(&tr("确定")).min_width(BUTTON).clicked())
}

/// 提示窗口：图标、标题、说明与“确定”。显示过返回 true
pub fn message(window_title: &str, title: &str, message: &str) -> bool {
    let (title, message) = (title.to_string(), message.to_string());
    let code = fluent::app::run_fit(window_title, WINDOW.0, WINDOW.1, move |ui| {
        if message_view(ui, &title, &message) {
            ui.quit();
        }
    });
    code == 0
}

/// 意外退出的提示里点了什么
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashAnswer {
    Reopen,
    Close,
    /// 在文件夹里看记录，窗口不关
    Show,
}

/// 意外退出的提示；`record` 是写好的记录，没写成时为空
pub fn crash_view(ui: &mut Ui, record: &str) -> Option<CrashAnswer> {
    let text = if record.is_empty() {
        t!("软件遇到了问题。可以重新打开后继续使用。")
    } else {
        t!("原因已记录下来。如果反复出现，请在反馈时附上这个文件：")
    };
    let mut answer = None;
    ui.grid_top(&[Col::Auto, Col::Star(1.0)], |ui| {
        icon_sized(ui, '\u{E7BA}', 32.0);
        ui.column_gap(8.0, |ui| {
            ui.subtitle(&t!("LetRecovery 意外退出"));
            ui.text(&text);
            if !record.is_empty() && text_link(ui, &middle(record, 52)) {
                answer = Some(CrashAnswer::Show);
            }
        });
    });
    ui.space(8.0);
    ui.right(|ui| {
        if ui.primary(&t!("重新打开")).min_width(BUTTON).clicked() {
            answer = Some(CrashAnswer::Reopen);
        }
        if ui.button(&t!("关闭")).min_width(BUTTON).clicked() {
            answer = Some(CrashAnswer::Close);
        }
    });
    answer
}

/// 太长的路径省略中间，两头都留着
fn middle(text: &str, most: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= most {
        return text.to_owned();
    }
    let (head, tail) = (most / 3, most - most / 3 - 1);
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

/// 显示意外退出的提示，`show` 在文件夹里选中记录。要重新打开返回 Some(true)，窗口建不起来返回 None
pub fn crash(window_title: &str, record: &str, show: impl Fn() + 'static) -> Option<bool> {
    let reopen = Rc::new(std::cell::Cell::new(false));
    let (out, record) = (reopen.clone(), record.to_string());
    let code = fluent::app::run_fit(
        window_title,
        WINDOW.0,
        WINDOW.1,
        move |ui| match crash_view(ui, &record) {
            Some(CrashAnswer::Show) => show(),
            Some(answer) => {
                out.set(answer == CrashAnswer::Reopen);
                ui.quit();
            }
            None => {}
        },
    );
    (code == 0).then(|| reopen.get())
}

/// 使用密码窗口的内容。点了“确定”或按回车返回 Some(true)，取消返回 Some(false)
pub fn password_view(ui: &mut Ui, title: &str, message: &str, text: &mut String) -> Option<bool> {
    let mut answer = None;
    words(ui, '\u{E72E}', title, message);
    let entered = ui.input(text).password().fill().activated();
    ui.space(8.0);
    ui.right(|ui| {
        let ok = ui
            .primary(&tr("确定"))
            .min_width(BUTTON)
            .enabled(!text.is_empty())
            .clicked();
        if (ok || entered) && !text.is_empty() {
            answer = Some(true);
        }
        if ui.button(&tr("取消")).min_width(BUTTON).clicked() {
            answer = Some(false);
        }
    });
    answer
}

/// 使用密码：Some(Some(输入)) 点了确定，Some(None) 取消或关窗，None 窗口建不起来
pub fn password(window_title: &str, title: &str, message: &str) -> Option<Option<String>> {
    let result: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let (title, message) = (title.to_string(), message.to_string());
    let out = result.clone();
    let mut text = String::new();
    let code = fluent::app::run_fit(window_title, WINDOW.0, WINDOW.1, move |ui| {
        match password_view(ui, &title, &message, &mut text) {
            Some(true) => *out.borrow_mut() = Some(text.clone()),
            Some(false) => {}
            None => return,
        }
        ui.quit();
    });
    if code != 0 {
        return None;
    }
    let value = result.borrow_mut().take();
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent::app::headless::Headless;
    use fluent::app::{AppCfg, PageDef, ThemeMode};

    fn window(f: impl FnMut(&mut Ui) + 'static) -> Headless {
        let mut f = f;
        let cfg = AppCfg {
            title: "t".into(),
            size: (WINDOW.0, 240.0),
            min: None,
            fit: Some(WINDOW.1),
            theme: ThemeMode::System,
            mica: true,
            title_bar: None,
            pages: vec![PageDef {
                title: "t".into(),
                icon: None,
            }],
            footer: Vec::new(),
            nav: false,
        };
        let fonts = fluent::text::Fonts::load(None);
        let theme = fluent::res::Theme::Light;
        let build = Box::new(move |ui: &mut Ui, _| f(ui));
        let mut h = Headless::new(cfg, build, WINDOW.0, 240.0, 1.0, theme, fonts);
        h.fit_window(WINDOW.1);
        h
    }

    /// 窗口正好放下内容：不留空白，也不出滚动条；内容多了最高到上限
    #[test]
    fn the_window_is_as_tall_as_its_content() {
        let short = window(|ui| {
            message_view(ui, "标题", "一行说明");
        });
        assert!((short.root.extent.1 - short.root.viewport.h).abs() <= 1.0);
        assert!(short.root.viewport.h < 200.0, "{}", short.root.viewport.h);
        let long = window(|ui| {
            message_view(ui, "标题", &"很长的说明。\n".repeat(60));
        });
        assert_eq!(long.root.viewport.h, WINDOW.1);
    }

    #[test]
    fn long_record_paths_keep_both_ends() {
        let path = format!(
            r"C:\{}\log\crash-20270102-101530.log",
            "很长的文件夹".repeat(20)
        );
        let short = middle(&path, 52);
        assert_eq!(short.chars().count(), 52);
        assert!(short.starts_with(r"C:\") && short.ends_with("crash-20270102-101530.log"));
        assert_eq!(middle("a.log", 52), "a.log");
    }

    /// 打开就能输入，按回车就是“确定”；没输入时回车不算
    #[test]
    fn the_password_can_be_typed_right_away() {
        let answers = Rc::new(RefCell::new(Vec::new()));
        let (log, mut text) = (answers.clone(), String::new());
        let mut h = window(move |ui| {
            if let Some(answer) = password_view(ui, "请输入使用密码", "", &mut text) {
                log.borrow_mut().push((answer, text.clone()));
            }
        });
        h.key(0x0D);
        h.settle(0.2);
        assert!(answers.borrow().is_empty());
        h.type_text("秘密");
        h.key(0x0D);
        h.settle(0.2);
        assert_eq!(answers.borrow().as_slice(), [(true, "秘密".to_owned())]);
    }
}
