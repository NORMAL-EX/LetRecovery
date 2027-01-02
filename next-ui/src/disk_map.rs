// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 分区图：上面一条总览，按大小分成几段；下面每个分区一张卡片，和资源管理器“此电脑”里的磁盘一样：图标、名称、用量条、
//! “15.1 GB 可用，共 299.0 GB”。
//!
//! - 颜色只用主题里的：用量条是强调色，快满时（剩余不到一成）和资源管理器一样变红；未分配的空间是虚线框；
//! - 单击选中；右键（或按住 Shift 再按 F10、菜单键）打开这个分区能做的操作；双击已有盘符的分区直接打开；
//! - 卡片一样宽，按窗口宽度排成几列。总览条里小分区有最小宽度，指到哪一段，对应的卡片也会亮。
//!
//! 操作只在这里选择，填写、确认与执行由页面的对话框处理：选好后 `Resp::clicked()` 为真，用 [`DiskMap::take`] 取出。
use crate::i18n::format_bytes;
use crate::model::{BlockAction, BlockRole, DiskBlock};
use crate::t;
use fluent::app::draw;
use fluent::app::flyout::{ContextMenu, MenuItem};
use fluent::app::LayerSpec;
use fluent::canvas::Canvas;
use fluent::ext::Control;
use fluent::geom::{rounded_corners_path, Rect};
use fluent::ui::{lr, paint_focus, Ctx, Host, Input};
use fluent::vis::V;

/// 总览条：高度、最小一段的宽度、段间距；它和卡片之间的距离
const BAR_H: f32 = 12.0;
const BAR_MIN: f32 = 6.0;
const BAR_GAP: f32 = 2.0;
const BAR_SPACE: f32 = 12.0;
/// 指针离总览条这么近也算指着它，不用瞄得很准
const BAR_REACH: f32 = 5.0;
/// 卡片：最小宽度、高度、间距、内边距、最多几列
const TILE_W: f32 = 196.0;
const TILE_H: f32 = 78.0;
const GAP: f32 = 8.0;
const PAD: f32 = 12.0;
const MOST_COLUMNS: usize = 4;
const ICON: f32 = 20.0;
/// ControlCornerRadius
const RADIUS: f32 = 4.0;
/// 用量条（ProgressBar 的粗细）
const TRACK: f32 = 4.0;
/// 剩余不到这个比例时用量条变红，和资源管理器相同
const NEARLY_FULL: f64 = 0.10;
/// 两次点击算双击的间隔（秒）
const DOUBLE_CLICK: f64 = 0.5;

/// 菜单里的文字与图标
pub fn action_label(action: BlockAction, block: &DiskBlock) -> (String, char) {
    match action {
        BlockAction::Open => (t!("打开"), '\u{E838}'),
        BlockAction::ExpandC => (t!("扩大 C 盘"), '\u{E740}'),
        BlockAction::Create => (t!("新建分区"), '\u{E710}'),
        BlockAction::Resize => (t!("调整大小"), '\u{E8AB}'),
        BlockAction::Letter if block.letter.is_none() => (t!("分配盘符"), '\u{E8AC}'),
        BlockAction::Letter => (t!("更改盘符"), '\u{E8AC}'),
        BlockAction::RemoveLetter => (t!("删除盘符"), '\u{E738}'),
        BlockAction::SetActive => (t!("设为活动分区"), '\u{E7C1}'),
        BlockAction::Format => (t!("格式化"), '\u{E75C}'),
        BlockAction::Delete => (t!("删除分区"), '\u{E74D}'),
    }
}

fn role_icon(role: BlockRole) -> char {
    match role {
        BlockRole::System => '\u{E770}',
        BlockRole::Data => '\u{EDA2}',
        BlockRole::Boot => '\u{E7E8}',
        BlockRole::Reserved => '\u{E72E}',
        BlockRole::Recovery => '\u{E777}',
        BlockRole::Free => '\u{E710}',
        BlockRole::New => '\u{E734}',
    }
}

pub struct DiskMap {
    blocks: Vec<DiskBlock>,
    selected: Option<usize>,
    rect: Rect,
    over: Option<usize>,
    pressed: Option<usize>,
    focused: bool,
    kbd: bool,
    menu: ContextMenu,
    /// 菜单对应的块与操作
    menu_for: usize,
    menu_actions: Vec<BlockAction>,
    chosen: Option<(usize, BlockAction)>,
    /// 用户刚选中的块（页面取走后告诉正常端）
    picked: Option<usize>,
    changed: bool,
    last_click: (usize, f64),
}

impl Default for DiskMap {
    fn default() -> Self {
        DiskMap::new()
    }
}

impl DiskMap {
    pub fn new() -> DiskMap {
        DiskMap {
            blocks: Vec::new(),
            selected: None,
            rect: Rect::default(),
            over: None,
            pressed: None,
            focused: false,
            kbd: false,
            menu: ContextMenu::new(),
            menu_for: 0,
            menu_actions: Vec::new(),
            chosen: None,
            picked: None,
            changed: false,
            last_click: (usize::MAX, -10.0),
        }
    }

    pub fn set(&mut self, blocks: &[DiskBlock], selected: Option<usize>) {
        if self.blocks != blocks {
            self.blocks = blocks.to_vec();
            self.over = None;
            self.pressed = None;
        }
        self.selected = selected.filter(|i| *i < self.blocks.len());
    }

    /// 用户刚选中的块（取一次）
    pub fn take_picked(&mut self) -> Option<usize> {
        self.picked.take()
    }

    /// 从菜单里选好的操作（取一次）
    pub fn take(&mut self) -> Option<(usize, BlockAction)> {
        self.chosen.take()
    }

    fn columns(&self, width: f32) -> usize {
        let fit = ((width + GAP) / (TILE_W + GAP)).floor() as usize;
        fit.clamp(1, MOST_COLUMNS).min(self.blocks.len().max(1))
    }

    fn height(&self, width: f32) -> f32 {
        let rows = self.blocks.len().div_ceil(self.columns(width)).max(1) as f32;
        BAR_H + BAR_SPACE + rows * TILE_H + (rows - 1.0) * GAP
    }

    /// 每张卡片的矩形
    fn tiles(&self) -> Vec<Rect> {
        let columns = self.columns(self.rect.w);
        let width = (self.rect.w - (columns - 1) as f32 * GAP) / columns as f32;
        let top = self.rect.y + BAR_H + BAR_SPACE;
        (0..self.blocks.len())
            .map(|i| {
                let (column, row) = ((i % columns) as f32, (i / columns) as f32);
                Rect::new(
                    self.rect.x + column * (width + GAP),
                    top + row * (TILE_H + GAP),
                    width,
                    TILE_H,
                )
            })
            .collect()
    }

    /// 总览条里每一段的矩形
    fn segments(&self) -> Vec<Rect> {
        let count = self.blocks.len();
        let gaps = count.saturating_sub(1) as f32 * BAR_GAP;
        let sizes: Vec<u64> = self.blocks.iter().map(|block| block.bytes).collect();
        let mut x = self.rect.x;
        shares(&sizes, (self.rect.w - gaps).max(1.0), BAR_MIN)
            .into_iter()
            .map(|w| {
                let r = Rect::new(x, self.rect.y, w, BAR_H);
                x += w + BAR_GAP;
                r
            })
            .collect()
    }

    fn at(&self, x: f32, y: f32) -> Option<usize> {
        self.tiles()
            .iter()
            .position(|c| c.contains(x, y))
            .or_else(|| {
                self.segments().iter().position(|r| {
                    // 段与段之间的缝也算，免得划过去时一闪一闪
                    Rect::new(
                        r.x - BAR_GAP * 0.5,
                        r.y - BAR_REACH,
                        r.w + BAR_GAP,
                        r.h + 2.0 * BAR_REACH,
                    )
                    .contains(x, y)
                })
            })
    }

    fn select(&mut self, index: Option<usize>) {
        if self.selected != index {
            self.selected = index;
            self.picked = index;
            self.changed = true;
        }
    }

    fn open_menu(&mut self, index: usize, at: (f32, f32), kbd: bool, cx: &Ctx) -> bool {
        let Some(block) = self.blocks.get(index) else {
            return false;
        };
        let mut items = Vec::new();
        let mut actions = Vec::new();
        for action in &block.actions {
            // 会清除数据的操作单独一组
            if matches!(action, BlockAction::Format | BlockAction::Delete)
                && !items.is_empty()
                && !actions.contains(&BlockAction::Format)
            {
                items.push(MenuItem::separator());
                actions.push(BlockAction::Open);
            }
            let (label, icon) = action_label(*action, block);
            items.push(MenuItem::new(&label).icon(icon));
            actions.push(*action);
        }
        self.menu_for = index;
        self.menu_actions = actions;
        self.menu.open(&items, at, kbd, cx)
    }

    /// 已用的比例；不知道用了多少（引导、恢复）和没有分区的地方是 None
    fn usage(block: &DiskBlock) -> Option<f64> {
        let used = block.used.filter(|_| block.bytes > 0)?;
        Some((used as f64 / block.bytes as f64).clamp(0.0, 1.0))
    }

    /// 用量条的颜色：平时是强调色，快满时是红色
    fn level(cx: &Ctx, usage: f64) -> u32 {
        if 1.0 - usage < NEARLY_FULL {
            draw::col(cx, "SystemFillColorCriticalBrush", 0xFFC4_2B1C)
        } else {
            draw::accent(cx)
        }
    }

    fn paint_bar(&self, cv: &mut Canvas, cx: &Ctx) {
        let s = cx.scale;
        let last = self.blocks.len().saturating_sub(1);
        let track = draw::col(cx, "ControlStrongFillColorDefaultBrush", 0x7200_0000);
        for (i, cell) in self.segments().iter().enumerate() {
            let block = &self.blocks[i];
            let cell = draw::snap(*cell, s);
            let lit = self.over == Some(i) || self.selected == Some(i);
            // 整条的两头圆一点，中间各段只有一点点圆角
            let (left, right) = (
                if i == 0 { RADIUS } else { 1.0 },
                if i == last { RADIUS } else { 1.0 },
            );
            let corners = [left, right, right, left].map(|r: f32| r.min(cell.w * 0.5));
            if block.role == BlockRole::Free {
                dashed(cv, cell, corners, draw::alpha(track, 0.7), s);
                continue;
            }
            let base = match block.role {
                BlockRole::Boot | BlockRole::Reserved | BlockRole::Recovery => track,
                _ => draw::accent(cx),
            };
            let strength = |v: f32| if lit { (v + 0.18).min(1.0) } else { v };
            let usage = Self::usage(block);
            // 不知道用了多少的画成一种颜色；知道的，空闲部分淡一些
            // 快满时变红只在卡片上提醒，这里一大片红色太重
            let rest = if usage.is_some() { 0.26 } else { 0.62 };
            fill(cv, cell, corners, draw::alpha(base, strength(rest)));
            if let Some(usage) = usage {
                let w = lr(cell.w * usage as f32, s);
                if w > 0.5 {
                    let full = w > cell.w - 0.5;
                    let right = if full { corners[1] } else { 0.0 };
                    fill(
                        cv,
                        Rect::new(cell.x, cell.y, w, cell.h),
                        [corners[0], right, right, corners[3]],
                        draw::alpha(base, strength(0.82)),
                    );
                }
            }
        }
    }

    fn paint_tile(&self, cv: &mut Canvas, cx: &Ctx, index: usize, cell: Rect) {
        let s = cx.scale;
        let block = &self.blocks[index];
        let cell = draw::snap(cell, s);
        let corners = [RADIUS; 4];
        let (over, down) = (self.over == Some(index), self.pressed == Some(index));
        let selected = self.selected == Some(index);
        let hair = draw::hair(s);
        if block.role == BlockRole::Free {
            if over || selected {
                let color = draw::col(cx, "SubtleFillColorSecondaryBrush", 0x0900_0000);
                fill(cv, cell, corners, color);
            }
            if !selected {
                let color = draw::col(cx, "ControlStrongStrokeColorDefaultBrush", 0x7200_0000);
                dashed(cv, cell, corners, color, s);
            }
        } else {
            let (key, plain) = match (down && over, over) {
                (true, _) => ("ControlFillColorTertiaryBrush", 0x4DF9_F9F9),
                (_, true) => ("ControlFillColorSecondaryBrush", 0x80F9_F9F9),
                _ => ("ControlFillColorDefaultBrush", 0xB3FF_FFFF),
            };
            fill(cv, cell, corners, draw::col(cx, key, plain));
            let line = draw::col(cx, "ControlStrokeColorDefaultBrush", 0x0F00_0000);
            draw::ring(cv, cell, RADIUS, hair, line);
        }
        if selected {
            // 和 GridView 选中的一项一样：强调色的框，里面再衬一圈底色
            ring(cv, cell, 0.0, 2.0, RADIUS, draw::accent(cx));
            let inner = draw::col(cx, "ControlSolidFillColorDefaultBrush", 0xFFFF_FFFF);
            ring(cv, cell, 2.0, hair, RADIUS - 1.0, inner);
        }
        self.paint_content(cv, cx, block, cell);
        if selected && self.focused && self.kbd {
            paint_focus(cv, cx, cell, [-3.0; 4], [RADIUS; 4]);
        }
    }

    fn paint_content(&self, cv: &mut Canvas, cx: &Ctx, block: &DiskBlock, cell: Rect) {
        let s = cx.scale;
        let primary = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
        let secondary = draw::col(cx, "TextFillColorSecondaryBrush", 0x9E00_0000);
        let ordinary = matches!(
            block.role,
            BlockRole::System | BlockRole::Data | BlockRole::New
        );
        let tint = if ordinary {
            draw::accent(cx)
        } else {
            secondary
        };
        let left = lr(cell.x + PAD, s);
        let x = lr(left + ICON + 12.0, s);
        let room = (cell.right() - PAD - x).max(0.0);
        let usage = Self::usage(block);
        let size = format_bytes(block.bytes);
        let lines = if usage.is_some() {
            // 名称、用量条、可用空间
            let free = block.bytes.saturating_sub(block.used.unwrap_or(0));
            vec![t!("{} 可用，共 {}", format_bytes(free), size)]
        } else {
            let kind = block.file_system.clone();
            vec![if kind.is_empty() {
                size
            } else {
                format!("{size} · {kind}")
            }]
        };
        // 有用量条的三行、没有的两行，都在卡片里竖直居中
        let tall = 20.0 + if usage.is_some() { 12.0 } else { 2.0 } + 16.0;
        let top = cell.y + (cell.h - tall) * 0.5;
        let icon_y = if usage.is_some() {
            cell.y + (cell.h - ICON) * 0.5
        } else {
            top + (tall - ICON) * 0.5
        };
        draw::glyph(
            cv,
            cx,
            role_icon(block.role),
            left,
            lr(icon_y, s),
            ICON,
            tint,
        );
        draw::text_ellipsis(cv, cx, &block.title, x, top, 20.0, room, 14.0, 600, primary);
        let mut y = top + 22.0;
        if let Some(usage) = usage {
            let track = Rect::new(x, lr(y + 2.0, s), room, TRACK);
            let round = [TRACK * 0.5; 4];
            let rail = draw::col(cx, "ControlStrongFillColorDefaultBrush", 0x7200_0000);
            fill(cv, track, round, draw::alpha(rail, 0.45));
            let w = (track.w * usage as f32).max(if usage > 0.0 { TRACK } else { 0.0 });
            if w > 0.0 {
                let color = Self::level(cx, usage);
                fill(cv, Rect::new(track.x, track.y, w, track.h), round, color);
            }
            y += 10.0;
        }
        for text in lines {
            draw::text_ellipsis(cv, cx, &text, x, y, 16.0, room, 12.0, 400, secondary);
            y += 16.0;
        }
    }
}

fn paint(color: u32) -> tiny_skia::Paint<'static> {
    let mut p = tiny_skia::Paint::default();
    p.set_color(fluent::canvas::color(color));
    p.anti_alias = true;
    p
}

fn fill(cv: &mut Canvas, r: Rect, corners: [f32; 4], color: u32) {
    if let Some(path) = rounded_corners_path(r, corners, None, true) {
        let at = cv.xf();
        let rule = tiny_skia::FillRule::Winding;
        cv.pm.fill_path(&path, &paint(color), rule, at, None);
    }
}

/// 沿着矩形往里 `inset` 画一圈
fn ring(cv: &mut Canvas, r: Rect, inset: f32, width: f32, radius: f32, color: u32) {
    let r = r.deflate([inset + width * 0.5; 4]);
    let corners = [(radius - width * 0.5).max(0.0); 4];
    if let Some(path) = rounded_corners_path(r, corners, None, true) {
        let stroke = tiny_skia::Stroke {
            width,
            ..tiny_skia::Stroke::default()
        };
        let at = cv.xf();
        cv.pm.stroke_path(&path, &paint(color), &stroke, at, None);
    }
}

/// 虚线框：没有分区的空间
fn dashed(cv: &mut Canvas, r: Rect, corners: [f32; 4], color: u32, scale: f32) {
    let width = draw::hair(scale);
    let r = r.deflate([width * 0.5; 4]);
    if let Some(path) = rounded_corners_path(r, corners, None, true) {
        let stroke = tiny_skia::Stroke {
            width,
            dash: tiny_skia::StrokeDash::new(vec![4.0, 3.0], 0.0),
            ..tiny_skia::Stroke::default()
        };
        let at = cv.xf();
        cv.pm.stroke_path(&path, &paint(color), &stroke, at, None);
    }
}

/// 把 `total` 宽度按大小分给各块，每块不小于 `min`。大小相差悬殊时按平方根压缩，小分区不至于全是最小宽度
fn shares(sizes: &[u64], total: f32, min: f32) -> Vec<f32> {
    let n = sizes.len();
    if n == 0 {
        return Vec::new();
    }
    let min = min.min(total / n as f32);
    let weights: Vec<f64> = sizes.iter().map(|b| (*b as f64).sqrt().max(1.0)).collect();
    let mut widths = vec![0.0_f32; n];
    let mut fixed = vec![false; n];
    loop {
        let left = total - fixed.iter().filter(|f| **f).count() as f32 * min;
        let sum: f64 = weights
            .iter()
            .zip(&fixed)
            .filter(|(_, f)| !**f)
            .map(|(w, _)| w)
            .sum();
        let mut again = false;
        for i in 0..n {
            widths[i] = if fixed[i] {
                min
            } else {
                (left as f64 * weights[i] / sum) as f32
            };
            if !fixed[i] && widths[i] < min {
                fixed[i] = true;
                again = true;
            }
        }
        if !again {
            return widths;
        }
    }
}

impl Control for DiskMap {
    fn measure(&mut self, cx: &Ctx) -> (f32, f32) {
        self.measure_w(cx, 640.0)
    }
    fn measure_w(&mut self, _cx: &Ctx, avail_w: f32) -> (f32, f32) {
        (avail_w, self.height(avail_w))
    }
    fn wraps(&self) -> bool {
        true
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        if self.blocks.is_empty() {
            return;
        }
        self.paint_bar(cv, cx);
        for (i, cell) in self.tiles().into_iter().enumerate() {
            self.paint_tile(cv, cx, i, cell);
        }
    }
    fn bounds(&self) -> Rect {
        // 焦点框伸出卡片一点
        fluent::vis::inflate(self.rect, 4.0)
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        let index = |i: Option<usize>| i.map(|i| i as u64 + 1).unwrap_or(0);
        v.r(self.rect)
            .u(index(self.selected))
            .u(index(self.over))
            .u(index(self.pressed))
            .b(self.focused && self.kbd);
        for b in &self.blocks {
            v.s(&b.title)
                .s(&b.file_system)
                .u(b.bytes)
                .u(b.used.map(|u| u + 1).unwrap_or(0))
                .u(b.role as u64);
        }
    }
    fn animating(&self, now: f64) -> bool {
        self.menu.animating(now)
    }
    fn input(&mut self, e: &Input, cx: &Ctx, _host: &Host) -> bool {
        if self.menu.is_open() {
            if let Some(i) = self.menu.input(e, cx) {
                if let Some(action) = self.menu_actions.get(i) {
                    self.chosen = Some((self.menu_for, *action));
                    return true;
                }
            }
            return false;
        }
        match *e {
            Input::Move(x, y) => self.over = self.at(x, y),
            Input::Leave => {
                self.over = None;
                self.pressed = None;
            }
            Input::Down(x, y, _) => self.pressed = self.at(x, y),
            Input::Up(x, y) => {
                let hit = self.at(x, y);
                if let Some(i) = self.pressed.take().filter(|i| hit == Some(*i)) {
                    let double =
                        self.last_click.0 == i && cx.now - self.last_click.1 < DOUBLE_CLICK;
                    self.last_click = (i, cx.now);
                    self.select(Some(i));
                    if double && self.blocks[i].actions.contains(&BlockAction::Open) {
                        self.last_click = (usize::MAX, -10.0);
                        self.chosen = Some((i, BlockAction::Open));
                        return true;
                    }
                }
            }
            Input::Key { vk, down: true, .. } if !self.blocks.is_empty() => {
                let last = self.blocks.len() - 1;
                let current = self.selected.unwrap_or(0);
                let columns = self.columns(self.rect.w);
                match vk {
                    0x25 => self.select(Some(current.saturating_sub(1))),
                    0x27 => self.select(Some((current + 1).min(last))),
                    0x26 if current >= columns => self.select(Some(current - columns)),
                    0x28 if current + columns <= last => self.select(Some(current + columns)),
                    0x24 => self.select(Some(0)),
                    0x23 => self.select(Some(last)),
                    // Enter / 空格：打开这一块的操作菜单
                    0x0D | 0x20 => {
                        let cell = self.tiles()[current];
                        self.select(Some(current));
                        self.open_menu(current, (cell.x + PAD, cell.bottom() - 12.0), true, cx);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        // 选中项变了也要让页面重新构建（下面的操作按钮跟着换）
        self.changed
    }
    fn context_open(&mut self, at: Option<(f32, f32)>, cx: &Ctx) -> bool {
        let (index, point) = match at {
            Some((x, y)) => match self.at(x, y) {
                Some(i) => (i, (x, y)),
                None => return false,
            },
            None => {
                let i = self.selected.unwrap_or(0);
                match self.tiles().get(i) {
                    Some(c) => (i, (c.x + PAD, c.bottom() - 12.0)),
                    None => return false,
                }
            }
        };
        self.select(Some(index));
        self.open_menu(index, point, at.is_none(), cx)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn set_focus(&mut self, focused: bool, kbd: bool, now: f64) {
        self.focused = focused;
        self.kbd = kbd;
        if focused && kbd && self.selected.is_none() && !self.blocks.is_empty() {
            self.select(Some(0));
        }
        if !focused {
            self.menu.close(now);
        }
    }
    fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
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

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn widths_fill_the_row_and_keep_small_partitions_clickable() {
        let widths = shares(&[GB / 10, 200 * GB, 700 * GB, GB / 64], 900.0, 100.0);
        assert!((widths.iter().sum::<f32>() - 900.0).abs() < 0.5);
        assert!(widths.iter().all(|w| *w >= 99.9));
        assert!(widths[2] > widths[1] && widths[1] > widths[0]);
    }

    fn map(count: usize, width: f32) -> DiskMap {
        let mut map = DiskMap::new();
        let block = DiskBlock {
            bytes: GB,
            ..DiskBlock::default()
        };
        map.set(&vec![block; count], None);
        map.rect = Rect::new(0.0, 0.0, width, map.height(width));
        map
    }

    #[test]
    fn tiles_line_up_in_columns_and_can_all_be_reached() {
        let map = map(9, 676.0);
        let tiles = map.tiles();
        assert_eq!(map.columns(676.0), 3);
        assert!(tiles.iter().all(|t| t.w >= TILE_W && t.w == tiles[0].w));
        assert_eq!((tiles[3].x, tiles[8].x), (tiles[0].x, tiles[2].x));
        assert!((tiles[2].right() - 676.0).abs() < 0.1);
        assert!((tiles[8].bottom() - map.rect.h).abs() < 0.1);
        let segments = map.segments();
        assert!((segments[8].right() - 676.0).abs() < 0.5);
        for i in 0..9 {
            let (tile, segment) = (tiles[i], segments[i]);
            assert_eq!(map.at(tile.x + 5.0, tile.y + 5.0), Some(i));
            assert_eq!(
                map.at(segment.x + segment.w * 0.5, segment.y + 1.0),
                Some(i)
            );
        }
        // 卡片之间的空隙不属于谁
        assert_eq!(map.at(tiles[0].right() + GAP * 0.5, tiles[0].y + 5.0), None);
    }

    #[test]
    fn few_partitions_fill_the_row_and_a_small_window_uses_one_column() {
        let two = map(2, 900.0);
        assert_eq!(two.columns(900.0), 2);
        assert!((two.tiles()[1].right() - 900.0).abs() < 0.1);
        let narrow = map(3, 180.0);
        assert_eq!(narrow.columns(180.0), 1);
        assert!(narrow.tiles().iter().all(|t| t.w == 180.0));
        assert_eq!(map(0, 600.0).tiles().len(), 0);
    }

    #[test]
    fn a_narrow_window_never_breaks_the_layout() {
        let widths = shares(&[GB, GB, GB], 90.0, 104.0);
        assert!((widths.iter().sum::<f32>() - 90.0).abs() < 0.5);
    }
}
