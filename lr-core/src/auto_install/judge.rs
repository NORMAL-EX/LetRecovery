// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 看着安装程序现在的窗口，决定下一步点什么。只管判断，不碰 Windows，所以能单独测试。
//!
//! 窗口上的东西（[`Item`]）可能是真的控件，也可能只是从画面里认出来的一行字、一块颜色。真控件知道有没有勾上、能不能点；
//! 认出来的不知道，只能点一下看有没有反应：没反应就换一种点法，再不行就去勾协议，然后重新点。
use std::collections::HashMap;

use super::{Area, Hints};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Button,
    /// 复选框；None = 不知道勾没勾上
    Check(Option<bool>),
    Radio(Option<bool>),
    Text,
}

/// 从哪里得来的，决定怎么点
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// 标准控件
    Control,
    /// 无障碍接口
    Automation,
    /// 从画面里读出来的字
    Reading,
    /// 按颜色找到的主按钮
    Picture,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub text: String,
    pub kind: Kind,
    pub enabled: bool,
    pub area: Area,
    pub source: Source,
    /// 控件的窗口句柄，或者在无障碍接口的结果里排第几
    pub handle: usize,
}

/// 一个窗口
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub id: usize,
    pub title: String,
    pub area: Area,
    /// 系统的消息框、对话框
    pub dialog: bool,
    pub items: Vec<Item>,
    /// 这个窗口翻到第几页了（[`Pages`]）：没变说明刚才那一下没有用
    pub look: u64,
}

/// 认出“翻页了没有”。真控件的文字有一点不同就是翻页了；从画面里读出来的字会读错，宣传图也会自己轮换，
/// 所以大半都不一样才算
#[derive(Default)]
pub struct Pages(HashMap<usize, (u64, Vec<Item>)>);

impl Pages {
    /// 记下这一次看到的，返回现在是第几页
    pub fn turn(&mut self, id: usize, items: &[Item]) -> u64 {
        let (page, before) = self.0.entry(id).or_insert_with(|| (0, items.to_vec()));
        if !same_page(before, items) {
            *page += 1;
        }
        *before = items.to_vec();
        *page
    }
}

fn same_page(a: &[Item], b: &[Item]) -> bool {
    let real = |items: &[Item]| -> Vec<(String, Kind, bool)> {
        items
            .iter()
            .filter(|i| matches!(i.source, Source::Control | Source::Automation))
            .map(|i| (clean(&i.text), i.kind, i.enabled))
            .collect()
    };
    if real(a) != real(b) {
        return false;
    }
    let read = |items: &[Item]| -> Vec<String> {
        items
            .iter()
            .filter(|i| i.source == Source::Reading)
            .map(|i| clean(&i.text))
            .collect()
    };
    let (a_read, b_read) = (read(a), read(b));
    let all = a_read.len().max(b_read.len());
    if all > 0 {
        let kept = a_read.iter().filter(|text| b_read.contains(text)).count();
        return kept * 2 >= all;
    }
    // 只有颜色块：看主按钮还在不在原来的地方
    let block = |items: &[Item]| {
        items
            .iter()
            .find(|i| i.source == Source::Picture && i.kind == Kind::Button)
            .map(|i| i.area)
    };
    match (block(a), block(b)) {
        (Some(a), Some(b)) => a.near(b, 12),
        (None, None) => true,
        _ => false,
    }
}

/// 点法，从最不打扰用户的开始
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// 控件自己的“点击”消息、无障碍接口的“调用”
    Native,
    /// 直接告诉上级窗口“这个按钮被点了”
    Command,
    /// 给窗口发鼠标消息，不动真的鼠标
    Posted,
    /// 真的移动鼠标去点
    Mouse,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    Press {
        screen: usize,
        item: Item,
        method: Method,
    },
    /// 安装程序说装不了，附上它说的话
    Refused(String),
    /// 没有要点的，等着
    Nothing,
    /// 该试的都试过了，窗口一点反应也没有
    Stuck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Installing,
    /// 已经查到装好了，只差把窗口关掉
    Finishing,
    /// 正在关窗口，问要不要退出时说要
    Leaving,
}

/// 每个画面上试过哪些点法
#[derive(Default)]
pub struct Tried(HashMap<(usize, u64, String), usize>);

impl Tried {
    fn key(screen: &Screen, item: &Item) -> (usize, u64, String) {
        // 没有文字的（按颜色找到的）用位置区分
        let name = if item.text.is_empty() {
            format!("{}x{}", item.area.x / 8, item.area.y / 8)
        } else {
            clean(&item.text)
        };
        (screen.id, screen.look, format!("{:?}{name}", item.source))
    }
    pub fn count(&self, screen: &Screen, item: &Item) -> usize {
        self.0.get(&Self::key(screen, item)).copied().unwrap_or(0)
    }
    pub fn note(&mut self, screen: &Screen, item: &Item) {
        *self.0.entry(Self::key(screen, item)).or_default() += 1;
    }
}

/// 开始安装。排在前面的先点
const INSTALL: &[&str] = &[
    "极速安装",
    "快速安装",
    "一键安装",
    "立即安装",
    "开始安装",
    "现在安装",
    "马上安装",
    "同意并安装",
    "同意协议并安装",
    "接受并安装",
    "默认安装",
    "推荐安装",
    "典型安装",
    "完整安装",
    "覆盖安装",
    "重新安装",
    "安装",
    "立即升级",
    "立即更新",
    "升级",
    "更新",
    "install",
    "installnow",
    "expressinstall",
    "quickinstall",
    "fastinstall",
    "agreeandinstall",
    "acceptandinstall",
    "typical",
    "upgrade",
    "update",
    "極速安裝",
    "快速安裝",
    "立即安裝",
    "開始安裝",
    "安裝",
];
/// 往下走
const NEXT: &[&str] = &[
    "下一步",
    "继续",
    "继续安装",
    "同意",
    "我同意",
    "同意并继续",
    "接受",
    "我接受",
    "确定",
    "是",
    "好",
    "好的",
    "知道了",
    "我知道了",
    "全部安装",
    "重试",
    "next",
    "continue",
    "agree",
    "iagree",
    "accept",
    "iaccept",
    "ok",
    "yes",
    "retry",
    "繼續",
    "確定",
];
/// 装好以后关掉窗口。不点“立即体验”“打开”一类的，免得替用户启动软件
const FINISH: &[&str] = &[
    "完成",
    "关闭",
    "结束",
    "退出",
    "稍后",
    "以后再说",
    "暂不",
    "跳过",
    "否",
    "稍后重启",
    "finish",
    "close",
    "done",
    "exit",
    "later",
    "notnow",
    "no",
    "完成安装",
    "關閉",
];
/// 画面上出现这些就是装完了
const FINISHED: &[&str] = &[
    "立即体验",
    "开始使用",
    "立即使用",
    "立即启动",
    "安装完成",
    "安装成功",
    "已安装完成",
    "已完成安装",
    "立即體驗",
    "安裝完成",
];
/// 协议
const AGREE: &[&str] = &[
    "同意",
    "接受",
    "已阅读",
    "阅读并",
    "已閱讀",
    "閱讀並",
    "iaccept",
    "iagree",
    "agreeto",
    "acceptthe",
    "ihaveread",
];
const REFUSE: &[&str] = &[
    "不同意",
    "不接受",
    "拒绝",
    "donot",
    "don't",
    "decline",
    "disagree",
];
/// 顺带装别的东西、改主页一类的勾选，能认出来就取消
const EXTRAS: &[&str] = &[
    "主页",
    "默认浏览器",
    "同时安装",
    "捆绑",
    "安全卫士",
    "homepage",
    "toolbar",
    "alsoinstall",
];
/// 装完时“运行某某”“查看说明”一类的勾选
const AFTERWARDS: &[&str] = &[
    "运行", "启动", "打开", "查看", "显示", "访问", "run", "launch", "start", "open", "view",
    "show", "visit",
];
/// 消息框里说装不了
const TROUBLE: &[&str] = &[
    "失败",
    "错误",
    "无法",
    "不支持",
    "不兼容",
    "不能安装",
    "损坏",
    "失敗",
    "無法",
    "error",
    "failed",
    "failure",
    "cannot",
    "can't",
    "unable",
    "notsupported",
    "corrupt",
    "invalid",
];
/// 问要不要退出安装：不退出
const QUITTING: &[&str] = &[
    "退出安装",
    "取消安装",
    "中止安装",
    "放弃安装",
    "确定要退出",
    "wanttoquit",
    "wanttocancel",
    "suretoexit",
    "cancelsetup",
    "exitsetup",
];
const NO: &[&str] = &["否", "no", "取消", "cancel", "继续安装"];

/// 文字统一成好比较的样子：去掉空格、快捷键标记、省略号和两头的符号，英文小写
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '&' => {}
            // “下一步(N)”“安装（I）”：括号里只有一个字母
            '(' | '（' => {
                let mut ahead = chars.clone().filter(|c| *c != '&');
                let letter = ahead.next();
                let close = ahead.next();
                if letter.is_some_and(|c| c.is_ascii_alphanumeric())
                    && close.is_some_and(|c| matches!(c, ')' | '）'))
                {
                    for c in chars.by_ref() {
                        if matches!(c, ')' | '）') {
                            break;
                        }
                    }
                } else {
                    out.push('(');
                }
            }
            c if c.is_whitespace() || c.is_control() => {}
            c => out.extend(c.to_lowercase()),
        }
    }
    out.trim_matches(|c: char| {
        matches!(
            c,
            '.' | '…'
                | '>'
                | '<'
                | '»'
                | '«'
                | ':'
                | '：'
                | '。'
                | '!'
                | '！'
                | '-'
                | '|'
                | '→'
                | '·'
        )
    })
    .to_owned()
}

fn has(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

fn rank(text: &str, words: &[&str]) -> Option<usize> {
    words.iter().position(|word| *word == text)
}

fn agrees(text: &str) -> bool {
    has(text, AGREE) && !has(text, REFUSE)
}

/// 能点的东西；读出来的字也算，因为自绘的按钮就是一块颜色上的几个字
fn pressable(item: &Item) -> bool {
    item.enabled
        && match item.source {
            Source::Control | Source::Automation => item.kind == Kind::Button,
            Source::Reading => item.kind == Kind::Text,
            Source::Picture => true,
        }
}

/// 自绘界面上点主按钮（真）和点协议方框（假）的顺序。
///
/// 发消息的点法有的程序不认，协议勾没勾有时也看不出来，两件事都不知道时只能按这个顺序试：先当作已经勾了、认消息；
/// 再勾上；再换成真鼠标。每一步之后都看有没有反应，有反应就不往下试
const DRAWN: &[(bool, Method)] = &[
    (true, Method::Posted),
    (false, Method::Posted),
    (true, Method::Posted),
    (true, Method::Mouse),
    (false, Method::Mouse),
    (true, Method::Posted),
    (true, Method::Mouse),
];

fn methods(source: Source) -> &'static [Method] {
    match source {
        Source::Control => &[
            Method::Native,
            Method::Command,
            Method::Posted,
            Method::Mouse,
        ],
        Source::Automation => &[Method::Native, Method::Posted, Method::Mouse],
        Source::Reading | Source::Picture => &[Method::Posted, Method::Mouse],
    }
}

struct Judge<'a> {
    hints: &'a Hints,
    tried: &'a Tried,
    /// 有东西可点，但都试过了
    spent: bool,
}

impl Judge<'_> {
    /// 还有没试过的点法就点它
    fn press(&mut self, screen: &Screen, item: &Item) -> Option<Decision> {
        let methods = methods(item.source);
        let Some(method) = methods.get(self.tried.count(screen, item)) else {
            self.spent = true;
            return None;
        };
        Some(Decision::Press {
            screen: screen.id,
            item: item.clone(),
            method: *method,
        })
    }

    /// 自绘界面上的主按钮，和它旁边不知道勾没勾的协议
    fn press_drawn(
        &mut self,
        screen: &Screen,
        main: &Item,
        agree: Option<&Item>,
    ) -> Option<Decision> {
        // 走到第几步 = 两样一共点过几次
        let done =
            self.tried.count(screen, main) + agree.map_or(0, |item| self.tried.count(screen, item));
        let mut steps = DRAWN
            .iter()
            .filter(|(on_main, _)| *on_main || agree.is_some());
        // 没有协议时只剩两种点法，不用重复
        let step = if agree.is_some() {
            steps.nth(done)
        } else {
            [&DRAWN[0], &DRAWN[3]].into_iter().nth(done)
        };
        let Some((on_main, method)) = step else {
            self.spent = true;
            return None;
        };
        let item = if *on_main { main } else { agree? };
        Some(Decision::Press {
            screen: screen.id,
            item: item.clone(),
            method: *method,
        })
    }

    /// 按词表找按钮：先看目录给的线索，再看通用的词
    fn find<'s>(&self, screen: &'s Screen, words: &[&str]) -> Vec<&'s Item> {
        let mut found: Vec<(usize, &Item)> = screen
            .items
            .iter()
            .filter(|item| pressable(item) && !item.text.is_empty())
            .filter_map(|item| rank(&clean(&item.text), words).map(|at| (at, item)))
            .collect();
        found.sort_by_key(|(at, item)| (*at, item.source as usize));
        found.into_iter().map(|(_, item)| item).collect()
    }

    fn hinted<'s>(&self, screen: &'s Screen, words: &[String]) -> Vec<&'s Item> {
        words
            .iter()
            .map(|word| clean(word))
            .filter(|word| !word.is_empty())
            .flat_map(|word| {
                screen
                    .items
                    .iter()
                    .filter(move |item| pressable(item) && clean(&item.text) == word)
            })
            .collect()
    }

    /// 真控件里没勾上的协议；`unsure` 时连不知道勾没勾的也算
    fn agreement<'s>(&self, screen: &'s Screen, unsure: bool) -> Option<&'s Item> {
        let hinted: Vec<String> = self.hints.agree.iter().map(|word| clean(word)).collect();
        screen.items.iter().find(|item| {
            let text = clean(&item.text);
            let named = agrees(&text) || hinted.iter().any(|word| text.contains(word.as_str()));
            let off = match item.kind {
                Kind::Check(on) | Kind::Radio(on) => match on {
                    Some(on) => !on,
                    None => unsure,
                },
                _ => false,
            };
            item.enabled && named && off
        })
    }

    fn message_box(&mut self, screen: &Screen) -> Option<Decision> {
        let words: String = screen
            .items
            .iter()
            .filter(|item| item.kind == Kind::Text)
            .map(|item| item.text.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let buttons = screen.items.iter().filter(|i| i.kind == Kind::Button);
        if words.is_empty() || !(1..=3).contains(&buttons.clone().count()) {
            return None;
        }
        let text = clean(&words);
        if has(&text, QUITTING) {
            let no = self.find(screen, NO);
            return no.first().and_then(|item| self.press(screen, item));
        }
        // 只有一个“确定”的报错：装不了。有得选的（比如“无法写入，是否重试”）照常点下去
        if has(&text, TROUBLE) && buttons.count() == 1 {
            return Some(Decision::Refused(words));
        }
        None
    }

    fn installing(&mut self, screen: &Screen) -> Option<Decision> {
        if screen.dialog {
            if let Some(decision) = self.message_box(screen) {
                return Some(decision);
            }
        }
        // 顺带装的、改主页的，先取消
        let extra = screen.items.iter().find(|item| {
            item.enabled
                && matches!(item.kind, Kind::Check(Some(true)))
                && has(&clean(&item.text), EXTRAS)
        });
        if let Some(decision) = extra.and_then(|item| self.press(screen, item)) {
            return Some(decision);
        }
        if let Some(item) = self.agreement(screen, false) {
            if let Some(decision) = self.press(screen, item) {
                return Some(decision);
            }
        }
        let mut targets = self.hinted(screen, &self.hints.press);
        targets.extend(self.find(screen, INSTALL));
        targets.extend(self.find(screen, NEXT));
        let before = self.spent;
        for item in &targets {
            let decision = if item.source == Source::Reading {
                let agree = self.agreement(screen, true);
                self.press_drawn(screen, item, agree)
            } else {
                self.press(screen, item)
            };
            if decision.is_some() {
                return decision;
            }
        }
        // 一个字都认不出时才按颜色找
        if targets.is_empty() {
            self.spent = before;
            let picture = |item: &&Item| item.source == Source::Picture;
            let main = screen
                .items
                .iter()
                .filter(picture)
                .find(|item| item.kind == Kind::Button);
            // 不勾协议时按钮是灰的，按颜色找不到：先勾上
            let Some(main) = main else {
                let off = |item: &&Item| item.kind == Kind::Check(Some(false));
                let empty = screen.items.iter().filter(picture).find(off)?;
                return self.press(screen, empty);
            };
            // 不知道方框旁边写着什么，可能是顺带装别的：先不勾，点了没反应再说
            let agree = screen
                .items
                .iter()
                .filter(picture)
                .find(|item| matches!(item.kind, Kind::Check(_)));
            return self.press_drawn(screen, main, agree);
        }
        None
    }

    fn finishing(&mut self, screen: &Screen) -> Option<Decision> {
        // “是，立即重新启动 / 否，稍后重启”：选稍后。不能替用户重启
        let later = screen.items.iter().find(|item| {
            let text = clean(&item.text);
            matches!(item.kind, Kind::Radio(Some(false)))
                && has(&text, &["稍后", "以后", "手动", "later", "否"])
        });
        if let Some(decision) = later.and_then(|item| self.press(screen, item)) {
            return Some(decision);
        }
        let launch = screen.items.iter().find(|item| {
            item.enabled
                && matches!(item.kind, Kind::Check(Some(true)))
                && has(&clean(&item.text), AFTERWARDS)
        });
        if let Some(decision) = launch.and_then(|item| self.press(screen, item)) {
            return Some(decision);
        }
        let targets = self.find(screen, FINISH);
        for item in targets {
            if let Some(decision) = self.press(screen, item) {
                return Some(decision);
            }
        }
        None
    }
}

impl Judge<'_> {
    /// 关窗口时问“确定要退出吗”：是
    fn leaving(&mut self, screen: &Screen) -> Option<Decision> {
        if !screen.dialog {
            return None;
        }
        let yes = self.find(screen, &["是", "确定", "退出", "yes", "ok", "exit", "quit"]);
        yes.first().and_then(|item| self.press(screen, item))
    }
}

/// 下一步点什么。`screens` 按从上到下的顺序，最上面的（刚弹出来的）先看
pub fn decide(screens: &[Screen], stage: Stage, hints: &Hints, tried: &Tried) -> Decision {
    let mut judge = Judge {
        hints,
        tried,
        spent: false,
    };
    for screen in screens {
        let decision = match stage {
            Stage::Installing => judge.installing(screen),
            Stage::Finishing => judge.finishing(screen),
            Stage::Leaving => judge.leaving(screen),
        };
        if let Some(decision) = decision {
            return decision;
        }
    }
    if judge.spent {
        Decision::Stuck
    } else {
        Decision::Nothing
    }
}

/// 向导的最后一页：能点的只有“完成”或“关闭”
fn last_page(screen: &Screen) -> bool {
    let ready = |words: &[&str]| {
        screen.items.iter().any(|item| {
            item.kind == Kind::Button && item.enabled && rank(&clean(&item.text), words).is_some()
        })
    };
    ready(&[
        "完成",
        "完成安装",
        "关闭",
        "關閉",
        "finish",
        "close",
        "done",
    ]) && !ready(INSTALL)
        && !ready(NEXT)
}

/// 装完了：画面上这么写着，或者已经到了向导的最后一页
pub fn says_finished(screens: &[Screen], hints: &Hints) -> bool {
    if screens.iter().any(last_page) {
        return true;
    }
    let own: Vec<String> = hints.finished.iter().map(|word| clean(word)).collect();
    screens.iter().flat_map(|s| &s.items).any(|item| {
        let text = clean(&item.text);
        own.iter().any(|word| !word.is_empty() && text.contains(word.as_str()))
            // “安装完成后运行”这类说明文字不算，要整行就是它
            || rank(&text, FINISHED).is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(text: &str, kind: Kind, source: Source) -> Item {
        Item {
            text: text.into(),
            kind,
            enabled: true,
            area: Area::new(10, 10, 80, 30),
            source,
            handle: 1,
        }
    }
    fn button(text: &str) -> Item {
        item(text, Kind::Button, Source::Control)
    }
    fn label(text: &str) -> Item {
        item(text, Kind::Text, Source::Control)
    }
    fn read(text: &str) -> Item {
        item(text, Kind::Text, Source::Reading)
    }
    fn screen(items: Vec<Item>) -> Screen {
        Screen {
            id: 1,
            items,
            look: 7,
            ..Screen::default()
        }
    }
    fn next(items: Vec<Item>) -> Decision {
        decide(
            &[screen(items)],
            Stage::Installing,
            &Hints::default(),
            &Tried::default(),
        )
    }
    fn pressed(decision: Decision) -> (String, Method) {
        match decision {
            Decision::Press { item, method, .. } => (item.text, method),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn button_texts_are_compared_without_decoration() {
        assert_eq!(clean("下一步(&N) >"), "下一步");
        assert_eq!(clean("安装（I）"), "安装");
        assert_eq!(clean("&Next >"), "next");
        assert_eq!(clean("I &Agree"), "iagree");
        assert_eq!(clean("极 速 安 装"), "极速安装");
        // 括号里不是快捷键的留着
        assert_eq!(clean("安装(推荐)"), "安装(推荐)");
    }

    #[test]
    fn an_ordinary_wizard_is_walked_through() {
        assert_eq!(
            pressed(next(vec![
                button("< 上一步(&P)"),
                button("下一步(&N) >"),
                button("取消(&C)")
            ]))
            .0,
            "下一步(&N) >"
        );
        // 有“安装”时先点它
        assert_eq!(
            pressed(next(vec![
                button("下一步"),
                button("自定义安装"),
                button("安装(&I)")
            ]))
            .0,
            "安装(&I)"
        );
        // 只有取消、浏览时什么都不点
        assert_eq!(
            next(vec![
                button("取消"),
                button("浏览(&B)..."),
                button("上一步")
            ]),
            Decision::Nothing
        );
        // 灰着的不点（正在复制文件）
        let mut grey = button("下一步(&N) >");
        grey.enabled = false;
        assert_eq!(next(vec![grey, button("取消")]), Decision::Nothing);
    }

    #[test]
    fn the_licence_is_accepted_before_going_on() {
        let radio = |text: &str, on| item(text, Kind::Radio(Some(on)), Source::Control);
        let step = next(vec![
            radio("我不同意此协议(&D)", true),
            radio("我同意此协议(&A)", false),
            button("下一步(&N) >"),
        ]);
        assert_eq!(pressed(step).0, "我同意此协议(&A)");
        let step = next(vec![
            item(
                "I do not accept the agreement",
                Kind::Radio(Some(true)),
                Source::Control,
            ),
            item(
                "I accept the agreement",
                Kind::Radio(Some(false)),
                Source::Control,
            ),
            button("Next >"),
        ]);
        assert_eq!(pressed(step).0, "I accept the agreement");
        // 已经勾上的不再点
        let step = next(vec![
            item(
                "我已阅读并同意用户协议",
                Kind::Check(Some(true)),
                Source::Control,
            ),
            button("立即安装"),
        ]);
        assert_eq!(pressed(step).0, "立即安装");
    }

    #[test]
    fn a_click_without_effect_is_tried_another_way() {
        let page = screen(vec![button("安装")]);
        let hints = Hints::default();
        let mut tried = Tried::default();
        let mut seen = Vec::new();
        loop {
            match decide(
                std::slice::from_ref(&page),
                Stage::Installing,
                &hints,
                &tried,
            ) {
                Decision::Press { item, method, .. } => {
                    seen.push(method);
                    tried.note(&page, &item);
                }
                Decision::Stuck => break,
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(
            seen,
            [
                Method::Native,
                Method::Command,
                Method::Posted,
                Method::Mouse
            ]
        );
        // 画面变了就重新算
        let mut other = page;
        other.look = 8;
        assert_eq!(
            pressed(decide(&[other], Stage::Installing, &hints, &tried)).1,
            Method::Native
        );
    }

    /// 火绒这类自绘界面：只能读到字，不知道协议勾没勾
    #[test]
    fn a_drawn_installer_is_pressed_then_agreed_to_then_pressed_again() {
        let agree = item(
            "阅读并接受许可协议&隐私政策",
            Kind::Check(None),
            Source::Reading,
        );
        let page = screen(vec![agree, read("安装目录"), read("极速安装")]);
        let hints = Hints::default();
        let mut tried = Tried::default();
        let mut seen = Vec::new();
        loop {
            let step = decide(
                std::slice::from_ref(&page),
                Stage::Installing,
                &hints,
                &tried,
            );
            let Decision::Press { item, method, .. } = step else {
                assert_eq!(step, Decision::Stuck);
                break;
            };
            seen.push((item.kind == Kind::Text, method));
            tried.note(&page, &item);
        }
        assert_eq!(seen, DRAWN);
        // 没有协议的页面只试两种点法
        let page = screen(vec![read("下一步")]);
        let mut seen = Vec::new();
        while let Decision::Press { item, method, .. } = decide(
            std::slice::from_ref(&page),
            Stage::Installing,
            &hints,
            &tried,
        ) {
            seen.push(method);
            tried.note(&page, &item);
        }
        assert_eq!(seen, [Method::Posted, Method::Mouse]);
        // 看得出没勾上时先勾
        let page = screen(vec![
            item(
                "阅读并接受许可协议",
                Kind::Check(Some(false)),
                Source::Reading,
            ),
            read("极速安装"),
        ]);
        let step = decide(&[page], Stage::Installing, &hints, &Tried::default());
        assert_eq!(pressed(step).0, "阅读并接受许可协议");
    }

    #[test]
    fn a_coloured_block_is_only_used_when_nothing_can_be_read() {
        let block = item("", Kind::Button, Source::Picture);
        assert_eq!(pressed(next(vec![block.clone()])).1, Method::Posted);
        assert_eq!(pressed(next(vec![block, read("立即安装")])).0, "立即安装");
    }

    #[test]
    fn an_error_box_ends_it_and_a_question_does_not() {
        let mut page = screen(vec![label("本软件不支持当前系统。"), button("确定")]);
        page.dialog = true;
        let hints = Hints::default();
        let tried = Tried::default();
        assert_eq!(
            decide(&[page], Stage::Installing, &hints, &tried),
            Decision::Refused("本软件不支持当前系统。".into())
        );
        let mut page = screen(vec![
            label("无法打开要写入的文件。"),
            button("重试(&R)"),
            button("是(&Y)"),
            button("取消"),
        ]);
        page.dialog = true;
        assert_eq!(
            pressed(decide(&[page], Stage::Installing, &hints, &tried)).0,
            "是(&Y)"
        );
        // 不小心触发了退出：选否
        let mut page = screen(vec![
            label("你确定要退出安装吗？"),
            button("是(&Y)"),
            button("否(&N)"),
        ]);
        page.dialog = true;
        assert_eq!(
            pressed(decide(&[page], Stage::Installing, &hints, &tried)).0,
            "否(&N)"
        );
    }

    #[test]
    fn finishing_never_restarts_or_launches() {
        let hints = Hints::default();
        let tried = Tried::default();
        let done = |items| decide(&[screen(items)], Stage::Finishing, &hints, &tried);
        // Inno：默认选着“立即重启”
        let step = done(vec![
            item(
                "是，立即重新启动电脑(&Y)",
                Kind::Radio(Some(true)),
                Source::Control,
            ),
            item(
                "否，稍后重新启动电脑(&N)",
                Kind::Radio(Some(false)),
                Source::Control,
            ),
            button("完成(&F)"),
        ]);
        assert_eq!(pressed(step).0, "否，稍后重新启动电脑(&N)");
        // NSIS：默认勾着“运行 xxx”
        let step = done(vec![
            item(
                "运行 Notepad++ (&R)",
                Kind::Check(Some(true)),
                Source::Control,
            ),
            button("完成(&F)"),
        ]);
        assert_eq!(pressed(step).0, "运行 Notepad++ (&R)");
        // 关窗口时问要不要退出
        let mut ask = screen(vec![
            label("确定要退出吗？"),
            button("是(&Y)"),
            button("否(&N)"),
        ]);
        ask.dialog = true;
        assert_eq!(
            pressed(decide(&[ask], Stage::Leaving, &hints, &tried)).0,
            "是(&Y)"
        );
        // 自绘的完成页只有“立即体验”：不点，交给外面去关窗口
        assert_eq!(done(vec![read("立即体验")]), Decision::Nothing);
        assert!(says_finished(&[screen(vec![read("立即体验")])], &hints));
        assert!(!says_finished(
            &[screen(vec![label("安装完成后运行")])],
            &hints
        ));
        // 向导的最后一页；还有“下一步”的不是
        let mut back = button("< 上一步(&P)");
        back.enabled = false;
        assert!(says_finished(
            &[screen(vec![back, button("完成(&F)")])],
            &hints
        ));
        assert!(!says_finished(
            &[screen(vec![button("下一步"), button("关闭")])],
            &hints
        ));
    }

    #[test]
    fn pages_turn_only_when_most_of_what_can_be_read_changes() {
        let mut pages = Pages::default();
        let page = |banner: &str| {
            vec![
                read(banner),
                read("极速安装"),
                read("安装目录"),
                read("已阅读并同意"),
            ]
        };
        assert_eq!(pages.turn(1, &page("安静防护")), 0);
        // 宣传图换了一张
        assert_eq!(pages.turn(1, &page("全面拦截")), 0);
        assert_eq!(pages.turn(1, &[read("正在安装"), read("35%")]), 1);
        // 真控件差一个字也是翻页
        assert_eq!(pages.turn(2, &[label("欢迎"), button("下一步")]), 0);
        assert_eq!(pages.turn(2, &[label("许可协议"), button("下一步")]), 1);
        assert_eq!(pages.turn(2, &[label("许可协议"), button("下一步")]), 1);
    }

    #[test]
    fn the_catalogue_can_name_the_button() {
        let hints = Hints {
            press: vec!["马上开始".into()],
            ..Hints::default()
        };
        let page = screen(vec![button("下一步"), button("马上开始")]);
        let step = decide(&[page], Stage::Installing, &hints, &Tried::default());
        assert_eq!(pressed(step).0, "马上开始");
    }

    #[test]
    fn bundled_offers_are_turned_off() {
        let step = next(vec![
            item(
                "将毒霸网址大全设为主页",
                Kind::Check(Some(true)),
                Source::Control,
            ),
            button("立即安装"),
        ]);
        assert_eq!(pressed(step).0, "将毒霸网址大全设为主页");
    }
}
