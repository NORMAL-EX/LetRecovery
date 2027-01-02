// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 把读出来的字整理成一个个能点的东西。
//!
//! 文字识别按“行”给结果，同一高度上不相干的几处（左边的协议、右边的“安装目录”）会连成一行，所以按空隙重新分开。
//! 协议那几个字前面有个小方框，在画面里找到它，并看看勾上没有。
use super::judge::{clean, Item, Kind, Source};
use super::picture::Picture;
use super::Area;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub area: Area,
}

fn join(words: &[Word]) -> Word {
    let left = words.iter().map(|w| w.area.x).min().unwrap_or(0);
    let top = words.iter().map(|w| w.area.y).min().unwrap_or(0);
    let right = words.iter().map(|w| w.area.x + w.area.w).max().unwrap_or(0);
    let bottom = words.iter().map(|w| w.area.y + w.area.h).max().unwrap_or(0);
    Word {
        text: words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        area: Area::new(left, top, right - left, bottom - top),
    }
}

/// 一行里空隙比字还宽的地方断开
pub fn split(line: Vec<Word>) -> Vec<Vec<Word>> {
    let mut runs: Vec<Vec<Word>> = Vec::new();
    for word in line {
        let apart = runs.last().and_then(|run| run.last()).map(|last| {
            let gap = word.area.x - (last.area.x + last.area.w);
            gap * 5 > last.area.h.max(word.area.h) * 6
        });
        match (apart, runs.last_mut()) {
            (Some(false), Some(run)) => run.push(word),
            _ => runs.push(vec![word]),
        }
    }
    runs
}

/// 方框常常被认成这些字
fn boxlike(text: &str) -> bool {
    let mut chars = text.trim().chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => matches!(
            c,
            '口' | '囗'
                | '□'
                | '回'
                | '日'
                | '曰'
                | '目'
                | '图'
                | '囚'
                | '0'
                | 'O'
                | 'o'
                | '○'
                | '〇'
                | '√'
                | '✓'
                | '✔'
                | 'v'
                | 'V'
                | '☑'
                | '■'
                | '●'
                | '凶'
                | '因'
                | '困'
                | '园'
        ),
        _ => false,
    }
}

/// “点击安装即表示同意……”没有方框可勾
fn implied(text: &str) -> bool {
    [
        "即表示",
        "即代表",
        "视为",
        "表示您",
        "表示你",
        "byclicking",
        "byinstalling",
    ]
    .iter()
    .any(|word| text.contains(word))
}

fn agreement(text: &str, hinted: &[String]) -> bool {
    let known = [
        "同意",
        "接受",
        "已阅读",
        "阅读并",
        "agree",
        "accept",
        "ihaveread",
    ]
    .iter()
    .any(|word| text.contains(word));
    let own = hinted
        .iter()
        .map(|word| clean(word))
        .any(|word| !word.is_empty() && text.contains(word.as_str()));
    // 按钮上的“同意并安装”很短，协议那句话长
    (known || own) && !implied(text) && text.chars().count() >= 7
}

/// 整理成能判断的东西。坐标还是截图里的
pub fn items(lines: Vec<Vec<Word>>, picture: &Picture, scale: f32, hinted: &[String]) -> Vec<Item> {
    let mut items = Vec::new();
    for mut run in lines.into_iter().flat_map(split) {
        let whole = join(&run);
        let text = clean(&whole.text);
        if text.is_empty() {
            continue;
        }
        let mut item = Item {
            text: whole.text.clone(),
            kind: Kind::Text,
            enabled: true,
            area: whole.area,
            source: Source::Reading,
            handle: 0,
        };
        if agreement(&text, hinted) {
            // 方框被认成了第一个字：位置就是它
            let first = (run.len() > 1 && boxlike(&run[0].text)).then(|| run.remove(0));
            let words = join(&run);
            let h = words.area.h.max(1);
            let region = Area::new(
                words.area.x - h * 5 / 2,
                words.area.y - h / 2,
                h * 5 / 2,
                h * 2,
            );
            let (area, on) = match picture.checkbox_in(region, scale) {
                Some((area, on)) => (area, Some(on)),
                None => match first {
                    Some(word) => (word.area, None),
                    // 看不见方框：多半就在第一个字左边
                    None => (
                        Area::new(words.area.x - h * 3 / 2, words.area.y, h, h),
                        None,
                    ),
                },
            };
            item.text = words.text;
            item.kind = Kind::Check(on);
            item.area = area;
        }
        items.push(item);
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个字 14 像素宽、16 高，挨着排
    fn words(x: i32, y: i32, text: &str) -> Vec<Word> {
        text.chars()
            .enumerate()
            .map(|(k, c)| Word {
                text: c.to_string(),
                area: Area::new(x + k as i32 * 15, y, 14, 16),
            })
            .collect()
    }

    fn blank() -> Picture {
        Picture {
            w: 620,
            h: 420,
            px: vec![[255; 3]; 620 * 420],
        }
    }

    #[test]
    fn unrelated_words_on_one_line_are_kept_apart() {
        let mut line = words(54, 386, "阅读并接受许可协议");
        line.extend(words(520, 386, "安装目录"));
        let items = items(vec![line, words(270, 285, "极速安装")], &blank(), 1.0, &[]);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].kind, Kind::Check(None));
        // 看不见方框时点第一个字左边
        assert!(items[0].area.x < 54 && items[0].area.x > 20);
        assert_eq!(clean(&items[1].text), "安装目录");
        assert_eq!(clean(&items[2].text), "极速安装");
        assert_eq!(items[2].kind, Kind::Text);
        assert!(items[2].area.near(Area::new(270, 285, 59, 16), 1));
    }

    #[test]
    fn the_box_in_front_of_the_licence_is_used() {
        let mut picture = blank();
        for k in 0..=14 {
            for (x, y) in [(30 + k, 386), (30 + k, 400), (30, 386 + k), (44, 386 + k)] {
                picture.px[y * 620 + x] = [150; 3];
            }
        }
        let line = words(54, 386, "阅读并接受许可协议");
        let found = items(vec![line], &picture, 1.0, &[]);
        assert_eq!(found[0].kind, Kind::Check(Some(false)));
        assert!(found[0].area.near(Area::new(30, 386, 15, 15), 1));
        // 方框被认成“口”
        let line = words(30, 386, "口我已阅读并同意用户协议");
        let found = items(vec![line], &blank(), 1.0, &[]);
        assert_eq!(found[0].kind, Kind::Check(None));
        assert_eq!(found[0].area, Area::new(30, 386, 14, 16));
        assert!(!found[0].text.contains('口'));
    }

    #[test]
    fn buttons_and_notices_about_agreeing_are_not_checkboxes() {
        for text in ["同意并安装", "点击安装即表示同意用户协议"] {
            let found = items(vec![words(100, 100, text)], &blank(), 1.0, &[]);
            assert_eq!(found[0].kind, Kind::Text, "{text}");
        }
    }
}
