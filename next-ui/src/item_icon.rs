// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 在线下载里每一项左边的图标。
//!
//! 软件：目录给了图标地址（`icon_url`）就显示真正的图标，没有或下载不到时按分类显示一个单色图标。
//! 系统镜像：显示对应版本的 Windows 标志，深色主题里是纯白，浅色主题里用文字颜色；标志在构建时编进程序（见 build.rs），
//! 没有时显示一台写着版本号的显示器。都没有底色和外圈。
//!
//! 图标在后台下载，每次只下当前看得到的那一类；同一个图标只取一次，取不到的这次运行里不再重试。
use crate::model::{Backend, ItemRef};
use fluent::app::draw;
use fluent::app::Proxy;
use fluent::canvas::{Canvas, Image};
use fluent::ext::Control;
use fluent::geom::Rect;
use fluent::ui::Ctx;
use fluent::vis::V;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

/// 图标占的方框，以及放满方框时图片、标志、符号的边长。放进别的大小的格子里时按比例缩放
const BOX: f32 = 40.0;
const PICTURE: f32 = 36.0;
const LOGO: f32 = 28.0;
const GLYPH: f32 = 24.0;
/// 同时下载几个
const WORKERS: usize = 4;
/// 图标文件最大多少字节、图片边长最大多少像素
pub const MAX_BYTES: usize = 512 * 1024;
const MAX_SIDE: u32 = 1024;

// ───────────────────────────── 解码 ─────────────────────────────

/// 解码 PNG、SVG、ICO；返回正方形、边长 `side` 像素的图片，铺满的方块裁成圆角
pub fn decode(data: &[u8], side: u32) -> Option<Image> {
    let mut picture = decode_shape(data, side)?;
    round_full_corners(&mut picture);
    Image::from_premul(side, side, picture.take())
}

/// 同 [`decode`]，形状原样保留
fn decode_shape(data: &[u8], side: u32) -> Option<Pixmap> {
    if data.is_empty() || data.len() > MAX_BYTES {
        return None;
    }
    let picture = if data.starts_with(b"\x89PNG") {
        decode_png(data)?
    } else if data.starts_with(&[0, 0, 1, 0]) {
        decode_ico(data)?
    } else {
        crate::emoji::render_svg(data, side)?
    };
    fit(&picture, side)
}

/// 官网给手机桌面准备的图标是铺满的方块：四个角都不透明时裁成圆角，和其他软件的图标放在一起才协调
fn round_full_corners(picture: &mut Pixmap) {
    let side = picture.width() as usize;
    let last = side - 1;
    let full = [(0, 0), (last, 0), (0, last), (last, last)]
        .iter()
        .all(|(x, y)| picture.data()[(y * side + x) * 4 + 3] > 250);
    if !full {
        return;
    }
    let radius = side as f32 * 0.2;
    for (i, pixel) in picture.data_mut().chunks_exact_mut(4).enumerate() {
        // 离最近那个角的圆心有多远
        let from_edge = |v: usize| (radius - (v.min(last - v) as f32 + 0.5)).max(0.0);
        let distance = from_edge(i % side).hypot(from_edge(i / side));
        let cover = (radius - distance + 0.5).clamp(0.0, 1.0);
        if cover < 1.0 {
            for c in pixel {
                *c = (f32::from(*c) * cover + 0.5) as u8;
            }
        }
    }
}

fn decode_png(data: &[u8]) -> Option<Pixmap> {
    // 先看文件头里的尺寸，免得一张很小的文件解出一张巨大的图
    let size = |at: usize| -> Option<u32> {
        Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?))
    };
    if size(16)? > MAX_SIDE || size(20)? > MAX_SIDE {
        return None;
    }
    Pixmap::decode_png(data).ok()
}

/// ICO 里最大的一张：PNG 或位图
fn decode_ico(data: &[u8]) -> Option<Pixmap> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let count = usize::from(u16_at(4)?).min(64);
    let mut entries: Vec<(u32, u16, usize, usize)> = (0..count)
        .filter_map(|i| {
            let at = 6 + i * 16;
            // 0 表示 256
            let side = match *data.get(at)? {
                0 => 256,
                n => u32::from(n),
            };
            let (length, offset) = (u32_at(at + 8)? as usize, u32_at(at + 12)? as usize);
            Some((side, u16_at(at + 6)?, offset, length))
        })
        .collect();
    entries.sort_by_key(|(side, bits, ..)| std::cmp::Reverse((*side, *bits)));
    entries.iter().find_map(|(_, _, offset, length)| {
        let image = data.get(*offset..offset.checked_add(*length)?)?;
        if image.starts_with(b"\x89PNG") {
            decode_png(image)
        } else {
            decode_dib(image)
        }
    })
}

/// ICO 里的位图：BITMAPINFOHEADER、调色板、颜色（从下往上存）、1 位的透明遮罩。老网站的图标常是 8 位或 24 位色
fn decode_dib(data: &[u8]) -> Option<Pixmap> {
    let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    // 高度写的是颜色加遮罩两份
    let (header, width, height) = (u32_at(0)? as usize, u32_at(4)?, u32_at(8)? / 2);
    let bits = usize::from(u16::from_le_bytes(data.get(14..16)?.try_into().ok()?));
    let known = matches!(bits, 1 | 4 | 8 | 24 | 32);
    if !known || header < 40 || width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    let (w, h) = (width as usize, height as usize);
    let palette_size = match (bits, u32_at(32)? as usize) {
        (24 | 32, _) => 0,
        (_, 0) => 1 << bits,
        (_, used) => used.min(1 << bits),
    };
    let palette = data.get(header..header.checked_add(palette_size * 4)?)?;
    // 每行按 4 字节对齐
    let row = |bits: usize| (w * bits).div_ceil(32) * 4;
    let colors_at = header + palette.len();
    let colors = data.get(colors_at..colors_at + row(bits) * h)?;
    let mask_at = colors_at + colors.len();
    let mask = data.get(mask_at..mask_at + row(1) * h);
    // 32 位的透明度在颜色里；全是 0 说明没用上，仍看遮罩
    let has_alpha = bits == 32 && colors.iter().skip(3).step_by(4).any(|a| *a > 0);

    let mut picture = Pixmap::new(width, height)?;
    let out = picture.data_mut();
    for y in 0..h {
        let line = &colors[y * row(bits)..][..row(bits)];
        let hidden = mask.map(|m| &m[y * row(1)..][..row(1)]);
        for x in 0..w {
            let bit = |line: &[u8], n: usize| {
                let at = x * n;
                usize::from(line[at / 8] >> (8 - n - at % 8)) & ((1 << n) - 1)
            };
            let (color, own_alpha) = match bits {
                32 => (&line[x * 4..x * 4 + 3], line[x * 4 + 3]),
                24 => (&line[x * 3..x * 3 + 3], 255),
                _ => {
                    let index = bit(line, bits) * 4;
                    (palette.get(index..index + 3)?, 255)
                }
            };
            let alpha = if has_alpha {
                own_alpha
            } else if hidden.is_some_and(|m| bit(m, 1) == 1) {
                0
            } else {
                255
            };
            let a = u32::from(alpha);
            let scaled = |c: u8| ((u32::from(c) * a + 127) / 255) as u8;
            let to = ((h - 1 - y) * w + x) * 4;
            out[to..to + 4].copy_from_slice(&[
                scaled(color[2]),
                scaled(color[1]),
                scaled(color[0]),
                alpha,
            ]);
        }
    }
    Some(picture)
}

/// 放进 `side` × `side` 的正方形并居中。缩小很多时先逐次减半（取平均），细节不会闪烁或断线
fn fit(picture: &Pixmap, side: u32) -> Option<Pixmap> {
    let mut current = picture.clone();
    while current.width() >= side * 2 && current.height() >= side * 2 {
        let (w, h) = (current.width() / 2, current.height() / 2);
        let mut half = Pixmap::new(w, h)?;
        let (from, stride) = (current.data(), current.width() as usize * 4);
        for (i, out) in half.data_mut().chunks_exact_mut(4).enumerate() {
            let (x, y) = (i % w as usize, i / w as usize);
            let at = y * 2 * stride + x * 8;
            for (c, value) in out.iter_mut().enumerate() {
                let sum: u32 = [at, at + 4, at + stride, at + stride + 4]
                    .iter()
                    .map(|p| u32::from(from[p + c]))
                    .sum();
                *value = ((sum + 2) / 4) as u8;
            }
        }
        current = half;
    }
    let k = side as f32 / current.width().max(current.height()) as f32;
    let (w, h) = (current.width() as f32 * k, current.height() as f32 * k);
    let mut out = Pixmap::new(side, side)?;
    out.draw_pixmap(
        0,
        0,
        current.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..PixmapPaint::default()
        },
        Transform::from_row(
            k,
            0.0,
            0.0,
            k,
            (side as f32 - w) * 0.5,
            (side as f32 - h) * 0.5,
        ),
        None,
    );
    Some(out)
}

// ───────────────────────────── 下载 ─────────────────────────────

/// 编进程序的 Windows 标志（见 build.rs）；构建时没有取到的是空文件
static WINDOWS_11: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/windows-11.svg"));
static WINDOWS_10: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/windows-10.svg"));

/// 这个版本（见 [`system_version`]）的标志。Windows 8 与 10 的形状相同，服务器版跟同代的桌面版
pub fn windows_logo(version: &str) -> Option<&'static [u8]> {
    let file = match version {
        "11" | "2025" => WINDOWS_11,
        "8" | "8.1" | "10" | "2012" | "2016" | "2019" | "2022" => WINDOWS_10,
        _ => return None,
    };
    (!file.is_empty()).then_some(file)
}

#[derive(Default)]
struct Shelf {
    /// None = 正在取，或取不到
    ready: HashMap<ItemRef, Option<Image>>,
    waiting: VecDeque<ItemRef>,
    working: usize,
}

/// 已经取到的图标。目录重新加载后换一个新的
#[derive(Clone, Default)]
pub struct IconStore {
    shelf: Arc<Mutex<Shelf>>,
}

/// 图片按这个边长保存：36 DIP 在 250% 缩放下也够用
const STORED_SIDE: u32 = 96;

impl IconStore {
    fn lock(&self) -> MutexGuard<'_, Shelf> {
        self.shelf.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 取得一项的图标；还没有时在后台取，取到后界面会刷新
    pub fn get(&self, item: ItemRef, backend: &Arc<dyn Backend>, proxy: &Proxy) -> Option<Image> {
        let mut shelf = self.lock();
        if let Some(known) = shelf.ready.get(&item) {
            return known.clone();
        }
        shelf.ready.insert(item, None);
        shelf.waiting.push_back(item);
        if shelf.working < WORKERS {
            shelf.working += 1;
            let (store, backend, proxy) = (self.clone(), backend.clone(), proxy.clone());
            std::thread::spawn(move || store.work(backend.as_ref(), &proxy));
        }
        None
    }

    fn work(&self, backend: &dyn Backend, proxy: &Proxy) {
        loop {
            let item = {
                let mut shelf = self.lock();
                match shelf.waiting.pop_front() {
                    Some(item) => item,
                    None => {
                        shelf.working -= 1;
                        return;
                    }
                }
            };
            let image = backend
                .item_icon(item)
                .and_then(|data| decode(&data, STORED_SIDE));
            if image.is_some() {
                self.lock().ready.insert(item, image);
                proxy.refresh();
            }
        }
    }
}

// ───────────────────────────── 没有图标时 ─────────────────────────────

/// 软件分类（目录里的标识）对应的图标
pub fn category_glyph(category: &str) -> char {
    match category {
        "security" => '\u{EA18}',
        "browser" => '\u{E774}',
        "communication" => '\u{E8BD}',
        "office" => '\u{E70B}',
        "document" => '\u{EA90}',
        "cloud" => '\u{E753}',
        "archive" => '\u{F012}',
        "development" => '\u{E943}',
        "runtime" => '\u{E950}',
        "network" => '\u{E968}',
        "remote" => '\u{E8AF}',
        "download" => '\u{E896}',
        "media" => '\u{E714}',
        "graphics" => '\u{E8B9}',
        "system" => '\u{E90F}',
        "input" => '\u{E765}',
        "game" => '\u{E7FC}',
        _ => '\u{E74C}',
    }
}

/// 从系统镜像的名称里认出版本：“Windows 11 25H2 专业版” → “11”，“Win7” → “7”，“Windows Server 2025” → “2025”
pub fn system_version(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    let at = lower.find("win")?;
    // 跳过 windows、server、nt 这些单词，取后面第一个版本号
    for word in lower[at..].split(|c: char| c.is_whitespace() || c == '_' || c == '-') {
        let word = word
            .trim_start_matches("windows")
            .trim_start_matches("win")
            .trim_start_matches("server");
        if word == "xp" {
            return Some("XP".into());
        }
        let number: String = word
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let number = number.trim_end_matches('.');
        if number.starts_with(|c: char| c.is_ascii_digit()) && number.len() <= 4 {
            return Some(number.into());
        }
    }
    None
}

/// 一项左边显示什么
#[derive(Clone)]
pub enum Face {
    Picture(Image),
    /// Windows 标志（SVG）
    Logo(&'static [u8]),
    Glyph(char),
    /// 显示器，屏幕里写着版本号
    System(String),
}

pub struct ItemIcon {
    face: Face,
    rect: Rect,
    /// 按现在的像素大小缩好的图片：(来源, 像素大小, 颜色, 图片)
    scaled: Option<(u64, u32, u32, Image)>,
}

impl ItemIcon {
    pub fn new(face: Face) -> ItemIcon {
        ItemIcon {
            face,
            rect: Rect::default(),
            scaled: None,
        }
    }
    pub fn set(&mut self, face: Face) {
        self.face = face;
    }

    /// 现在的格子是标准大小的几倍
    fn zoom(&self) -> f32 {
        self.rect.w.min(self.rect.h) / BOX
    }

    fn paint_picture(&mut self, cv: &mut Canvas, cx: &Ctx, image: &Image) {
        let side = (PICTURE * self.zoom() * cx.scale).round().max(1.0) as u32;
        if !matches!(&self.scaled, Some((key, s, ..)) if *key == image.key && *s == side) {
            let source = Pixmap::from_vec(
                image.data.to_vec(),
                match tiny_skia::IntSize::from_wh(image.w, image.h) {
                    Some(size) => size,
                    None => return,
                },
            );
            let Some(fitted) = source.and_then(|p| fit(&p, side)) else {
                return;
            };
            let Some(fitted) = Image::from_premul(side, side, fitted.take()) else {
                return;
            };
            self.scaled = Some((image.key, side, 0, fitted));
        }
        self.place(cv, cx, side);
    }

    fn paint_logo(&mut self, cv: &mut Canvas, cx: &Ctx, file: &'static [u8]) {
        let side = logo_side(self.zoom() * cx.scale);
        // 深色主题里要纯白，不是略带透明的文字色；浅色主题里白色看不见，用文字颜色
        let color = if draw::is_dark(cx) {
            0xFFFF_FFFF
        } else {
            draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000)
        };
        let key = file.as_ptr() as usize as u64;
        let same = |s: &(u64, u32, u32, Image)| (s.0, s.1, s.2) == (key, side, color);
        if !self.scaled.as_ref().is_some_and(same) {
            self.scaled = tinted(file, side, color).map(|image| (key, side, color, image));
        }
        self.place(cv, cx, side);
    }

    /// 把准备好的图片放在方框正中，左上角对齐整像素
    fn place(&self, cv: &mut Canvas, cx: &Ctx, side: u32) {
        if let Some((.., fitted)) = &self.scaled {
            let edge = side as f32 / cx.scale;
            let x = fluent::ui::lr(self.rect.x + (self.rect.w - edge) * 0.5, cx.scale);
            let y = fluent::ui::lr(self.rect.y + (self.rect.h - edge) * 0.5, cx.scale);
            cv.draw_image(fitted, Rect::new(x, y, edge, edge), 1.0);
        }
    }
}

/// 只取形状，涂成 `color`
fn tinted(file: &[u8], side: u32, color: u32) -> Option<Image> {
    let shape = decode_shape(file, side)?;
    let [a, r, g, b] = color.to_be_bytes().map(u32::from);
    let pixels = shape.data().chunks_exact(4).flat_map(|p| {
        let alpha = (a * u32::from(p[3]) + 127) / 255;
        let part = |c: u32| ((c * alpha + 127) / 255) as u8;
        [part(r), part(g), part(b), alpha as u8]
    });
    Image::from_premul(side, side, pixels.collect())
}

/// 标志用多少像素：在合适的大小附近，先要求中间的缝至少有一条完全干净的像素，再挑窗格边缘最接近整像素的。
/// 窗格占全宽的比例取自图标库里的文件（242.7 / 512）
fn logo_side(scale: f32) -> u32 {
    let want = LOGO * scale;
    let score = |side: &u32| {
        let pane = 242.7 / 512.0 * *side as f32;
        let clean = (*side as f32 - pane).floor() - pane.ceil() >= 1.0;
        let blur = (pane - pane.round()).abs() * 0.5;
        let far = (*side as f32 - want).abs() / want;
        ((f32::from(u8::from(!clean)) * 10.0 + blur + far) * 10_000.0) as u32
    };
    let range = (want * 0.86).ceil() as u32..=(want * 1.12).floor() as u32;
    range.min_by_key(score).unwrap_or(want as u32).max(1)
}

/// 一台显示器：圆角屏幕、支架和底座，屏幕正中是版本号。线条落在整像素上
fn paint_system(cv: &mut Canvas, cx: &Ctx, at: Rect, zoom: f32, version: &str) {
    let s = cx.scale;
    let line = draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000);
    // 1.5 DIP 的线，取整到物理像素
    let w = (1.5 * s).round().max(1.0) / s;
    let snap = |v: f32| (v * s).round() / s;
    let (width, height) = (snap(36.0 * zoom), snap(26.0 * zoom));
    let left = snap(at.x + (at.w - width) * 0.5);
    let top = snap(at.y + 3.0 * zoom);
    let screen = Rect::new(left, top, width, height);
    draw::stroke_rrect(cv, screen, 4.0 * zoom, w, line);
    // 支架与底座：宽度取与屏幕同奇偶的整像素，左右对称
    let centred = |target: f32| {
        let (full, mut px) = ((width * s).round() as i32, (target * s).round() as i32);
        if (full - px) % 2 != 0 {
            px += 1;
        }
        let edge = px as f32 / s;
        (left + (width - edge) * 0.5, edge)
    };
    let (neck_x, neck_w) = centred(6.0 * zoom);
    let neck_h = snap(4.0 * zoom);
    draw::fill_rect(cv, Rect::new(neck_x, top + height, neck_w, neck_h), line);
    let (foot_x, foot_w) = centred(16.0 * zoom);
    let foot = Rect::new(foot_x, top + height + neck_h, foot_w, w);
    draw::fill_rrect(cv, foot, w * 0.5, line);
    let size = match version.chars().count() {
        0..=2 => 14.0,
        3 => 12.0,
        _ => 10.0,
    };
    draw::text_center_ink(
        cv,
        cx,
        version,
        left + width * 0.5,
        top + height * 0.5,
        size * zoom,
        600,
        draw::accent(cx),
    );
}

impl Control for ItemIcon {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) {
        (BOX, BOX)
    }
    fn rect(&self) -> Rect {
        self.rect
    }
    fn set_rect(&mut self, r: Rect) {
        self.rect = r;
    }
    fn interactive(&self) -> bool {
        false
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect);
        match &self.face {
            Face::Picture(image) => v.u(1).u(image.key),
            Face::Logo(file) => v.u(4).u(file.as_ptr() as usize as u64),
            Face::Glyph(glyph) => v.u(2).u(u64::from(*glyph)),
            Face::System(version) => v.u(3).s(version),
        };
    }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        match self.face.clone() {
            Face::Picture(image) => self.paint_picture(cv, cx, &image),
            Face::Logo(file) => self.paint_logo(cv, cx, file),
            Face::Glyph(glyph) => {
                // 符号按偶数大小画，线条才清楚
                let side = (GLYPH * self.zoom() * 0.5).ceil() * 2.0;
                draw::glyph(
                    cv,
                    cx,
                    glyph,
                    fluent::ui::lr(self.rect.x + (self.rect.w - side) * 0.5, cx.scale),
                    fluent::ui::lr(self.rect.y + (self.rect.h - side) * 0.5, cx.scale),
                    side,
                    draw::col(cx, "TextFillColorPrimaryBrush", 0xE400_0000),
                );
            }
            Face::System(version) => paint_system(cv, cx, self.rect, self.zoom(), &version),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_from_everyday_image_names() {
        for (name, version) in [
            ("Windows 11 25H2 专业版", Some("11")),
            ("Windows 10 LTSC 2021", Some("10")),
            ("Win7 旗舰版 SP1", Some("7")),
            ("Windows 8.1", Some("8.1")),
            ("Windows XP SP3", Some("XP")),
            ("Windows Server 2025", Some("2025")),
            ("微软官方 Windows11_24H2", Some("11")),
            ("Ubuntu 24.04", None),
            ("Windows", None),
        ] {
            assert_eq!(system_version(name).as_deref(), version, "{name}");
        }
    }

    fn png(side: u32) -> Vec<u8> {
        let mut picture = Pixmap::new(side, side).unwrap();
        picture.fill(tiny_skia::Color::from_rgba8(0, 120, 212, 255));
        picture.encode_png().unwrap()
    }

    #[test]
    fn pictures_become_squares_of_the_asked_size() {
        for side in [16, 96, 256] {
            let image = decode(&png(side), 48).unwrap();
            assert_eq!((image.w, image.h), (48, 48));
            // 正中间还是原来的颜色
            let middle = (24 * 48 + 24) * 4;
            let pixel = &image.data[middle..middle + 4];
            assert!(pixel[2] > 200 && pixel[3] == 255, "{side}: {pixel:?}");
        }
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M0 0h8v8H0z"/></svg>"#;
        assert!(decode(svg, 48).is_some());
    }

    /// 任务列表（28）、软件列表（32）、下载页（40）的格子里都不画出格，而且居中
    #[test]
    fn the_icon_stays_inside_its_cell() {
        use fluent::app::headless::Headless;
        use fluent::app::App;
        let picture = decode(&png(180), STORED_SIDE).unwrap();
        let faces = [
            Face::Picture(picture),
            Face::Glyph('\u{E774}'),
            Face::System("11".into()),
        ];
        for (at, face) in faces.into_iter().enumerate() {
            for cell in [28.0_f32, 32.0, 40.0] {
                let face = face.clone();
                let app = App::new("t").page("t", '\0', move |ui, _: &mut ()| {
                    let first = face.clone();
                    ui.custom(|| ItemIcon::new(first), |w| w.set(face.clone()))
                        .width(cell)
                        .height(cell);
                });
                let (cfg, build) = app.into_parts(());
                let theme = fluent::res::Theme::Light;
                let fonts = fluent::text::Fonts::load(None);
                let mut h = Headless::new(cfg, build, 900.0, 600.0, 1.0, theme, fonts);
                h.settle(0.3);
                let nodes = h.root.core.nodes.values();
                let mut icons = nodes.filter_map(|n| n.w.as_any().downcast_ref::<ItemIcon>());
                let (rect, org) = (icons.next().expect("icon").rect, h.root.page_org);
                let (left, top) = (org.0 + rect.x, org.1 + rect.y);
                let paper = h.back.pixel(left as u32 + 200, top as u32).unwrap();
                // 格子往外 30 像素里，和底色不同的像素占了哪一块
                let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
                for y in -10..cell as i32 + 30 {
                    for x in -10..cell as i32 + 30 {
                        let (px, py) = (left as i32 + x, top as i32 + y);
                        if h.back.pixel(px as u32, py as u32) != Some(paper) {
                            low = (low.0.min(x as f32), low.1.min(y as f32));
                            high = (high.0.max(x as f32 + 1.0), high.1.max(y as f32 + 1.0));
                        }
                    }
                }
                let inside = low.0 >= 0.0 && low.1 >= 0.0 && high.0 <= cell && high.1 <= cell;
                assert!(inside, "{at} {cell}: {low:?} {high:?}");
                assert!(high.0 - low.0 >= cell * 0.45, "{at} {cell}: 太小了");
                assert!(
                    (low.0 - (cell - high.0)).abs() <= 2.0,
                    "{at} {cell}: 没居中"
                );
            }
        }
    }

    #[test]
    fn the_largest_entry_of_an_ico_is_used() {
        // 一张 16 像素的 32 位位图，加一张 64 像素的 PNG
        let mut dib = Vec::new();
        for v in [40u32, 16, 32] {
            dib.extend(v.to_le_bytes());
        }
        dib.extend(1u16.to_le_bytes());
        dib.extend(32u16.to_le_bytes());
        dib.resize(40, 0);
        dib.extend([10, 20, 30, 255].repeat(16 * 16));
        let picture = png(64);
        let mut ico = vec![0, 0, 1, 0, 2, 0];
        let first = 6 + 32;
        for (side, data, offset) in [(16u8, &dib, first), (64, &picture, first + dib.len())] {
            ico.extend([side, side, 0, 0, 1, 0, 32, 0]);
            ico.extend((data.len() as u32).to_le_bytes());
            ico.extend((offset as u32).to_le_bytes());
        }
        ico.extend(&dib);
        ico.extend(&picture);
        assert_eq!(decode_ico(&ico).unwrap().width(), 64);
        assert_eq!(decode_dib(&dib).unwrap().data()[..4], [30, 20, 10, 255]);
    }

    /// `side` 像素见方、`bits` 位色的 ICO 位图：左上角一个像素透明
    fn dib(side: u32, bits: u16, palette: &[[u8; 4]], colors: &[u8]) -> Vec<u8> {
        let mut data = vec![0u8; 40];
        data[0] = 40;
        data[4..8].copy_from_slice(&side.to_le_bytes());
        data[8..12].copy_from_slice(&(side * 2).to_le_bytes());
        data[14..16].copy_from_slice(&bits.to_le_bytes());
        data[32..36].copy_from_slice(&(palette.len() as u32).to_le_bytes());
        data.extend(palette.concat());
        data.extend(colors);
        // 遮罩也是从下往上：最后一行是图的第一行
        let mut mask = vec![0u8; side as usize * 4];
        mask[(side as usize - 1) * 4] = 0b1000_0000;
        data.extend(mask);
        data
    }

    #[test]
    fn old_style_icons_with_few_colours_work() {
        let blue_and_red = [[200, 0, 0, 0], [0, 0, 200, 0]];
        // 2 × 2：下面一行红红，上面一行蓝红；每行补齐到 4 字节
        let eight = [1, 1, 0, 0, 0, 1, 0, 0];
        let one = [0b1100_0000, 0, 0, 0, 0b0100_0000, 0, 0, 0];
        let four = [0x11, 0, 0, 0, 0x01, 0, 0, 0];
        let (b, r) = ([200, 0, 0], [0, 0, 200]);
        let full = [[r, r].concat(), vec![0, 0], [b, r].concat(), vec![0, 0]].concat();
        for data in [
            dib(2, 8, &blue_and_red, &eight),
            dib(2, 1, &blue_and_red, &one),
            dib(2, 4, &blue_and_red, &four),
            dib(2, 24, &[], &full),
        ] {
            let picture = decode_dib(&data).unwrap();
            let pixel = |x, y| {
                let p = picture.pixel(x, y).unwrap();
                (p.red(), p.blue(), p.alpha())
            };
            assert_eq!(pixel(0, 0), (0, 0, 0), "左上角透明");
            assert_eq!(pixel(1, 0), (200, 0, 255));
            assert_eq!((pixel(0, 1), pixel(1, 1)), ((200, 0, 255), (200, 0, 255)));
        }
        // 调色板不够长、数据不全都不能崩
        assert!(decode_dib(&dib(2, 8, &blue_and_red[..1], &eight)).is_none());
        assert!(decode_dib(&dib(2, 24, &[], &full)[..50]).is_none());
    }

    #[test]
    fn full_squares_get_round_corners_but_shapes_stay() {
        let image = decode(&png(180), 96).unwrap();
        let alpha = |x: usize, y: usize| image.data[(y * 96 + x) * 4 + 3];
        assert_eq!((alpha(0, 0), alpha(95, 95)), (0, 0));
        assert_eq!((alpha(48, 0), alpha(0, 48), alpha(48, 48)), (255, 255, 255));
        // 本来就有透明角的不动
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M1 0h7v8H0V1z"/></svg>"#;
        let image = decode(svg, 96).unwrap();
        assert_eq!(image.data[95 * 4 + 3], 255);
    }

    /// 构建时取到了标志的话：深色下必须是纯白、能解码
    #[test]
    fn embedded_logos_are_usable() {
        for version in ["11", "10", "8.1", "2025", "2019"] {
            if let Some(file) = windows_logo(version) {
                let image = tinted(file, 42, 0xFFFF_FFFF).expect("标志解码");
                let white = image
                    .data
                    .chunks_exact(4)
                    .filter(|p| *p == [255; 4])
                    .count();
                assert!(white > 42 * 42 / 2, "{version}");
            }
        }
        assert!(windows_logo("7").is_none() && windows_logo("Ubuntu").is_none());
    }

    /// 四个窗格要一样大、中间的缝看得清，各种缩放下都是
    #[test]
    fn the_four_panes_stay_equal_with_a_clear_gap_at_every_scale() {
        let file = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><path d="M0 0h242.7v242.7H0zM269.3 0H512v242.7H269.3zM0 269.3h242.7V512H0zM269.3 269.3H512V512H269.3z"/></svg>"#;
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0] {
            let side = logo_side(scale);
            let dip = side as f32 / scale;
            assert!((24.0..=32.0).contains(&dip), "{scale}：{dip}");
            let image = tinted(file, side, 0xFFFF_FFFF).unwrap();
            let n = side as usize;
            let row: Vec<u32> = (0..n)
                .map(|x| u32::from(image.data[(n / 4 * n + x) * 4 + 3]))
                .collect();
            // 左右对称，两个窗格一样宽
            let mirrored: Vec<u32> = row.iter().rev().copied().collect();
            let uneven = row.iter().zip(&mirrored).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(uneven.unwrap() <= 6, "{scale}：{row:?}");
            // 缝里有一条完全干净的线
            assert!(
                row[n / 4..n * 3 / 4].iter().min().unwrap() < &6,
                "{scale}：{row:?}"
            );
            // 外角是方的，不磨圆
            assert_eq!(image.data[3], 255, "{scale}");
            // 颜色换成要的颜色
            assert_eq!(image.data[(n / 4 * n + n / 4) * 4..][..4], [255; 4]);
        }
    }

    #[test]
    fn broken_or_huge_files_are_refused() {
        assert!(decode(b"", 48).is_none());
        assert!(decode(b"<html>404</html>", 48).is_none());
        assert!(decode(&vec![0u8; MAX_BYTES + 1], 48).is_none());
        // 文件头写着 60000 × 60000
        let mut bomb = png(8);
        bomb[16..20].copy_from_slice(&60_000u32.to_be_bytes());
        assert!(decode(&bomb, 48).is_none());
        // ICO 的偏移指到文件外面
        let mut ico = vec![0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0];
        ico.extend(u32::MAX.to_le_bytes());
        ico.extend(u32::MAX.to_le_bytes());
        assert!(decode(&ico, 48).is_none());
    }
}
