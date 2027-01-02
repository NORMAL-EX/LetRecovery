// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 软件列表里的一张卡片：图标、名称、一行说明、占用空间，最右边是“更多”（三个点）按钮。右键点卡片打开同一个菜单。
//!
//! 一台电脑常有一两百个软件，所以整张卡片是一个控件，不用一堆小控件拼。
use crate::item_icon::{self, Face, ItemIcon};
use crate::Backend;
use fluent::app::draw;
use fluent::app::flyout::{ContextMenu, MenuItem};
use fluent::app::LayerSpec;
use fluent::canvas::{Canvas, Image};
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::prelude::*;
use fluent::ui::{Ctx, Host, Input};
use fluent::vis::V;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

const HEIGHT: f32 = 64.0;
const PAD: f32 = 12.0;
/// 图标占的方框。一行一个软件，比在线下载页（两列大卡片）的小一号
const ICON: f32 = 32.0;
const GAP: f32 = 12.0;
/// “更多”按钮与里面的图标
const MORE: f32 = 32.0;
const MORE_GLYPH: f32 = 16.0;
/// 没有图标的软件
const NO_ICON: char = '\u{E74C}';

/// 卡片上的文字
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardText {
    pub name: String,
    /// 版本、发布者、日期
    pub detail: String,
    pub size: String,
}

pub struct SoftwareCard {
    icon: ItemIcon,
    text: CardText,
    items: Vec<MenuItem>,
    menu: ContextMenu,
    rect: Rect,
    over_more: bool,
    pressed: bool,
    focused: bool,
    kbd: bool,
    picked: Option<usize>,
}

impl Default for SoftwareCard {
    fn default() -> Self {
        SoftwareCard {
            icon: ItemIcon::new(Face::Glyph(NO_ICON)),
            text: CardText::default(),
            items: Vec::new(),
            menu: ContextMenu::new(),
            rect: Rect::default(),
            over_more: false,
            pressed: false,
            focused: false,
            kbd: false,
            picked: None,
        }
    }
}

impl SoftwareCard {
    fn set(&mut self, picture: Option<Image>, text: &CardText, items: Vec<MenuItem>) {
        self.icon
            .set(picture.map_or(Face::Glyph(NO_ICON), Face::Picture));
        if self.text != *text {
            self.text = text.clone();
        }
        self.items = items;
    }

    fn more(&self) -> Rect {
        let r = self.rect;
        Rect::new(r.right() - PAD - MORE, r.y + (r.h - MORE) * 0.5, MORE, MORE)
    }

    fn open(&mut self, at: (f32, f32), kbd: bool, cx: &Ctx) -> bool {
        self.menu.open(&self.items, at, kbd, cx)
    }

    /// 从“更多”按钮打开：菜单在按钮下面
    fn open_from_button(&mut self, kbd: bool, cx: &Ctx) {
        let more = self.more();
        self.open((more.x, more.bottom() + 4.0), kbd, cx);
    }
}

impl Control for SoftwareCard {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (320.0, HEIGHT)
    }
    fn measure_w(&mut self, _cx: &Ctx, avail: f32) -> (f32, f32) {
        (if avail.is_finite() { avail } else { 320.0 }, HEIGHT)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        let r = self.rect;
        draw::panel(
            cv,
            r,
            4.0,
            draw::col(cx, "CardBackgroundFillColorDefaultBrush", 0xB3FF_FFFF),
            draw::col(cx, "CardStrokeColorDefaultBrush", 0x0F00_0000),
        );
        self.icon.set_rect(Rect::new(
            r.x + PAD,
            r.y + (HEIGHT - ICON) * 0.5,
            ICON,
            ICON,
        ));
        self.icon.paint(cv, cx);
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let more = self.more();
        // 占用空间靠右，文字到它左边为止
        let size_w = draw::text_w(cx, &self.text.size, 12.0, 400);
        let size_x = more.x - GAP - size_w;
        draw::text_vc(
            cv,
            cx,
            &self.text.size,
            size_x,
            r.y,
            r.h,
            12.0,
            400,
            secondary,
        );
        let x = r.x + PAD + ICON + GAP;
        let room = (size_x - GAP - x).max(0.0);
        let (name_h, detail_h) = (draw::line_h(cx, 14.0, 400), draw::line_h(cx, 12.0, 400));
        let below = !self.text.detail.is_empty();
        let total = name_h + if below { 2.0 + detail_h } else { 0.0 };
        let y = r.y + (r.h - total) * 0.5;
        draw::text_ellipsis(
            cv,
            cx,
            &self.text.name,
            x,
            y,
            name_h,
            room,
            14.0,
            400,
            primary,
        );
        if below {
            draw::text_ellipsis(
                cv,
                cx,
                &self.text.detail,
                x,
                y + name_h + 2.0,
                detail_h,
                room,
                12.0,
                400,
                secondary,
            );
        }
        let button = draw::snap(more, cx.scale);
        let open = self.menu.is_open();
        let fill = match (self.pressed || open, self.over_more) {
            (true, _) => Some(("SubtleFillColorTertiaryBrush", 0x0600_0000)),
            (_, true) => Some(("SubtleFillColorSecondaryBrush", 0x0900_0000)),
            _ => None,
        };
        if let Some((key, color)) = fill {
            draw::fill_rrect(cv, button, 4.0, draw::col(cx, key, color));
        }
        let inset = (MORE - MORE_GLYPH) * 0.5;
        draw::glyph(
            cv,
            cx,
            '\u{E712}',
            button.x + inset,
            button.y + inset,
            MORE_GLYPH,
            primary,
        );
        if self.focused && self.kbd {
            fluent::ui::paint_focus(cv, cx, button, [-2.0; 4], [4.0; 4]);
        }
    }
    fn vis(&self, v: &mut V, cx: &Ctx) {
        v.r(self.rect)
            .s(&self.text.name)
            .s(&self.text.detail)
            .s(&self.text.size)
            .b(self.over_more)
            .b(self.pressed)
            .b(self.menu.is_open())
            .b(self.focused && self.kbd);
        self.icon.vis(v, cx);
    }
    fn animating(&self, now: f64) -> bool {
        self.menu.animating(now)
    }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        if self.menu.is_open() {
            if let Some(at) = self.menu.input(e, cx) {
                self.picked = Some(at);
                return true;
            }
            return false;
        }
        match *e {
            Input::Move(x, y) => self.over_more = self.more().contains(x, y),
            Input::Leave => {
                self.over_more = false;
                self.pressed = false;
            }
            Input::Down(x, y, _) => self.pressed = self.more().contains(x, y),
            Input::Up(x, y) => {
                if std::mem::take(&mut self.pressed) && self.more().contains(x, y) {
                    self.open_from_button(false, cx);
                }
            }
            Input::Key {
                vk: 0x0D | 0x20,
                down: true,
                ..
            } => self.open_from_button(true, cx),
            _ => {}
        }
        false
    }
    fn focusable(&self) -> bool {
        true
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, now: f64) {
        self.focused = focused;
        self.kbd = kbd;
        if !focused {
            self.pressed = false;
            self.menu.close(now);
        }
    }
    fn context_open(&mut self, at: Option<(f32, f32)>, cx: &Ctx) -> bool {
        match at {
            Some((x, y)) => self.rect.contains(x, y) && self.open((x, y), false, cx),
            None => {
                self.open_from_button(true, cx);
                true
            }
        }
    }
    fn set_viewport(&mut self, vp: Rect) {
        self.menu.set_viewport(vp);
    }
    fn escape(&mut self, now: f64) -> bool {
        self.menu.escape(now)
    }
    fn popup(&self) -> Option<Rect> {
        self.menu.popup()
    }
    fn layer(&self, cx: &Ctx) -> Option<LayerSpec> {
        self.menu.layer(cx)
    }
    fn paint_layer(&mut self, cv: &mut Canvas, cx: &Ctx) {
        self.menu.paint_layer(cv, cx)
    }
    fn layer_cap(&self, cx: &Ctx) -> Option<(f32, bool)> {
        self.menu.layer_cap(cx)
    }
}

/// 放一张卡片；选了菜单里的一项时返回它的序号（分隔线也占一个）
#[track_caller]
pub fn software_card(
    ui: &mut Ui,
    picture: Option<Image>,
    text: &CardText,
    items: Vec<MenuItem>,
) -> Option<usize> {
    let mut picked = None;
    ui.custom(SoftwareCard::default, |card| {
        picked = card.picked.take();
        card.set(picture, text, items);
    })
    .fill();
    picked
}

// ───────────────────────────── 图标 ─────────────────────────────

/// 同时读几个软件的图标
const WORKERS: usize = 3;
/// 图片按这个边长保存：36 DIP 在 250% 缩放下也够用
const STORED: u32 = 96;

#[derive(Default)]
struct Shelf {
    /// None = 正在取，或没有图标
    ready: HashMap<String, Option<Image>>,
    waiting: VecDeque<String>,
    working: usize,
}

/// 已经取到的软件图标
#[derive(Clone, Default)]
pub struct AppIcons {
    shelf: Arc<Mutex<Shelf>>,
}

impl AppIcons {
    fn lock(&self) -> MutexGuard<'_, Shelf> {
        self.shelf.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 取得一个软件的图标；还没有时在后台读，读到后界面会刷新
    pub fn get(&self, id: &str, backend: &Arc<dyn Backend>, proxy: &Proxy) -> Option<Image> {
        let mut shelf = self.lock();
        if let Some(known) = shelf.ready.get(id) {
            return known.clone();
        }
        shelf.ready.insert(id.to_owned(), None);
        shelf.waiting.push_back(id.to_owned());
        if shelf.working < WORKERS {
            shelf.working += 1;
            let (icons, backend, proxy) = (self.clone(), backend.clone(), proxy.clone());
            std::thread::spawn(move || icons.work(backend.as_ref(), &proxy));
        }
        None
    }

    fn work(&self, backend: &dyn Backend, proxy: &Proxy) {
        loop {
            let id = {
                let mut shelf = self.lock();
                match shelf.waiting.pop_front() {
                    Some(id) => id,
                    None => {
                        shelf.working -= 1;
                        break;
                    }
                }
            };
            let image = backend
                .app_icon(&id)
                .and_then(|data| item_icon::decode(&data, STORED));
            if image.is_some() {
                self.lock().ready.insert(id, image);
                proxy.refresh();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent::app::headless::Headless;
    use fluent::app::App;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// 点三个点、右键、键盘都打开同一个菜单；点卡片别处什么也不发生
    #[test]
    fn the_three_dots_and_a_right_click_open_the_same_menu() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let seen = log.clone();
        let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
            let text = CardText {
                name: "7-Zip".into(),
                detail: "26.01".into(),
                size: "5.8 MB".into(),
            };
            let items = vec![MenuItem::new("卸载"), MenuItem::new("修改")];
            if let Some(at) = software_card(ui, None, &text, items) {
                seen.borrow_mut().push(at);
            }
        });
        let (cfg, build) = app.into_parts(());
        let fonts = fluent::text::Fonts::load(None);
        let theme = fluent::res::Theme::Light;
        let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, theme, fonts);
        h.settle(0.3);
        let card = |h: &mut Headless| {
            let nodes = h.root.core.nodes.values();
            let mut cards = nodes.filter_map(|n| n.w.as_any().downcast_ref::<SoftwareCard>());
            let card = cards.next().expect("card");
            (card.rect, card.more(), card.menu.popup())
        };
        let org = h.root.page_org;
        let (rect, more, _) = card(&mut h);
        h.click(org.0 + rect.x + 200.0, org.1 + rect.y + 20.0);
        h.settle(0.3);
        assert!(card(&mut h).2.is_none());
        h.click(org.0 + more.x + 16.0, org.1 + more.y + 16.0);
        h.settle(0.5);
        let menu = card(&mut h).2.expect("menu");
        h.click(org.0 + menu.x + 30.0, org.1 + menu.y + 20.0);
        h.settle(0.3);
        assert_eq!(log.borrow().as_slice(), [0]);
        h.right_click(org.0 + rect.x + 200.0, org.1 + rect.y + 20.0);
        h.settle(0.5);
        assert!(card(&mut h).2.is_some());
    }
}
