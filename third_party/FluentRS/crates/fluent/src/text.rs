//! 文本与图标：字体只按文件路径读取（不读注册表、不用 Shell/用户目录）；rustybuzz 塑形；tiny-skia 光栅（基线对齐物理像素）。
//! 字体链：Segoe UI Variable（Win11 系统）→ Segoe UI（Win7–10 系统）→ Selawik（随包，OFL）；CJK：Microsoft YaHei UI → YaHei → SimSun。
//! 图标链：AnimatedVisual 矢量（源码）→ 系统 Segoe Fluent Icons 原字形 → 随包矢量（gen/icons_ext.rs，取自 LRICONS）。
//! Emoji：系统 Segoe UI Emoji（seguiemj.ttf，按文件路径读取、不随包分发）；有 COLR 表时按彩色图层绘制（colr.rs），否则按普通单色字形。
#![allow(dead_code)]
use crate::canvas::{color, Canvas};
use crate::dwrite::{Dw, DwFace};
use crate::geom::Rect;
use crate::gen::icons::{self, Icon};
use crate::lottie::build_path;
use rustybuzz::ttf_parser::{self, GlyphId, OutlineBuilder, Tag};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Transform};

#[derive(Default)]
pub struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for &x in b { self.0 = (self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95); } }
}
pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

static SELAWIK_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/selawk.ttf");
static SELAWIK_SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/selawksb.ttf");

pub struct FontFace { pub face: rustybuzz::Face<'static>, pub upem: f32, pub asc: f32, pub desc: f32, pub gap: f32, pub label: String, dw: Option<DwFace>, pub color: bool }
type Alpha = Option<(i32, i32, u32, u32, Vec<u8>)>;
pub struct Fonts { pub faces: Vec<FontFace>, pub ui: [usize; 2],
    /// 按家族名取的字体（演示页的 FontFamily，见 Fonts::family）
    pub families: Vec<(&'static str, usize)>, pub cjk: Option<usize>,
    /// 雅黑之后的后备字体（韩文、日文、繁体中文；按顺序取存在的系统字体）
    pub extra: Vec<usize>, pub sym: Option<usize>, pub mdl2: Option<usize>, pub emoji: Option<usize>, pub summary: String, dw: Option<Dw>, cache: RefCell<FxMap<(usize, u16, u32), Option<Path>>>, acache: RefCell<FxMap<(usize, u16, u32, u8), Alpha>>,
    /// 排版缓存：(文字, 字号, 字重) → 塑形结果（测量每帧都会调用，缓存后近乎零开销）
    scache: RefCell<FxMap<u64, (String, f32, u16, Shaped)>>,
    /// 彩色字形缓存：(字体, 字形, 字号×64, 前景色) → 光栅结果
    ccache: RefCell<FxMap<(usize, u16, u32, u32), Option<crate::colr::ColorGlyph>>> }

/// 字体文件的字节：Windows 上只读映射（sys::map_file：共享页、按需调入，不算私有内存）；其他平台（无头测试）读进内存后常驻
#[cfg(windows)]
fn font_bytes(p: &std::path::Path) -> Option<&'static [u8]> { crate::sys::map_file(p) }
#[cfg(not(windows))]
fn font_bytes(p: &std::path::Path) -> Option<&'static [u8]> { std::fs::read(p).ok().map(|v| &*Box::leak(v.into_boxed_slice())) }
fn make(data: &'static [u8], index: u32, wght: Option<f32>, label: &str) -> Option<FontFace> {
    let mut face = rustybuzz::Face::from_slice(data, index)?;
    if let Some(w) = wght { if face.is_variable() { face.set_variations(&[rustybuzz::Variation { tag: Tag::from_bytes(b"wght"), value: w }]); } }
    let upem = face.units_per_em() as f32;
    let (asc, desc) = match face.tables().os2 {
        Some(os2) if os2.windows_ascender() != 0 => (os2.windows_ascender() as f32, (os2.windows_descender() as f32).abs()),
        _ => (face.ascender() as f32, (face.descender() as f32).abs()),
    };
    let gap = face.line_gap() as f32;
    let color = face.tables().colr.is_some();
    Some(FontFace { face, upem, asc, desc, gap, label: label.to_string(), dw: None, color })
}
fn family(f: &ttf_parser::Face) -> Option<String> {
    f.names().into_iter().filter(|n| n.name_id == ttf_parser::name_id::FAMILY && n.is_unicode()).find_map(|n| n.to_string())
}

#[derive(Clone, Debug)]
pub struct G { pub face: usize, pub gid: u16, pub x: f32, pub y: f32, pub adv: f32, pub cluster: usize }
#[derive(Clone, Debug, Default)]
pub struct Shaped { pub glyphs: Vec<G>, pub width: f32, pub size: f32 }
pub enum IconSrc { Glyph(Shaped, usize), Vector(&'static Icon) }

impl Fonts {
    pub fn load(dir: Option<&std::path::Path>) -> Fonts {
        let mut faces: Vec<FontFace> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        // Windows：字体文件只读映射（不占私有内存，见 sys::map_file）；其他平台（无头测试）照旧读进内存
        let read = |name: &str| -> Option<&'static [u8]> { let d = dir?; font_bytes(&d.join(name)) };
        let mut ui = None;
        if let Some(d) = read("SegUIVar.ttf") {
            if let (Some(a), Some(b)) = (make(d, 0, Some(400.0), "Segoe UI Variable"), make(d, 0, Some(600.0), "Segoe UI Variable Semibold")) {
                let n = faces.len(); faces.push(a); faces.push(b); ui = Some([n, n + 1]); notes.push("UI=Segoe UI Variable (system)".into());
            }
        }
        if ui.is_none() {
            if let (Some(r), Some(s)) = (read("segoeui.ttf"), read("seguisb.ttf")) {
                if let (Some(a), Some(b)) = (make(r, 0, None, "Segoe UI"), make(s, 0, None, "Segoe UI Semibold")) {
                    let n = faces.len(); faces.push(a); faces.push(b); ui = Some([n, n + 1]); notes.push("UI=Segoe UI (system)".into());
                }
            }
        }
        let ui = match ui {
            Some(u) => u,
            None => {
                let n = faces.len();
                faces.push(make(SELAWIK_REGULAR, 0, None, "Selawik").expect("bundled font"));
                faces.push(make(SELAWIK_SEMIBOLD, 0, None, "Selawik Semibold").expect("bundled font"));
                notes.push("UI=Selawik (bundled fallback, OFL)".into());
                [n, n + 1]
            }
        };
        let mut cjk = None;
        if let Some(d) = read("msyh.ttc") {
            let n = ttf_parser::fonts_in_collection(d).unwrap_or(1);
            let pick = (0..n).find(|&i| ttf_parser::Face::parse(d, i).ok().and_then(|f| family(&f)).map(|s| s == "Microsoft YaHei UI").unwrap_or(false)).unwrap_or(0);
            if let Some(f) = make(d, pick, None, "Microsoft YaHei UI") { cjk = Some(faces.len()); faces.push(f); }
        }
        if cjk.is_none() {
            for (file, label) in [("msyh.ttf", "Microsoft YaHei"), ("simsun.ttc", "SimSun")] {
                if let Some(d) = read(file) { if let Some(f) = make(d, 0, None, label) { cjk = Some(faces.len()); faces.push(f); break; } }
            }
        }
        notes.push(format!("CJK={}", cjk.map(|i| faces[i].label.clone()).unwrap_or_else(|| "none".into())));
        // 雅黑不含韩文，日文假名的字形也不理想：按顺序补上系统自带的韩文、日文、繁体中文字体作后备（只读取存在的文件）
        let mut extra = Vec::new();
        for (file, label) in [("malgun.ttf", "Malgun Gothic"), ("YuGothM.ttc", "Yu Gothic UI"), ("meiryo.ttc", "Meiryo UI"), ("msgothic.ttc", "MS UI Gothic"), ("msjh.ttc", "Microsoft JhengHei UI"), ("gulim.ttc", "Gulim")] {
            if let Some(d) = read(file) {
                let n = ttf_parser::fonts_in_collection(d).unwrap_or(1);
                let pick = (0..n).find(|&i| ttf_parser::Face::parse(d, i).ok().and_then(|f| family(&f)).map(|s| s == label).unwrap_or(false)).unwrap_or(0);
                if let Some(f) = make(d, pick, None, label) { extra.push(faces.len()); faces.push(f); notes.push(format!("Fallback={label}")); }
            }
        }
        let mut sym = None;
        if let Some(d) = read("SegoeIcons.ttf") { if let Some(f) = make(d, 0, None, "Segoe Fluent Icons") { sym = Some(faces.len()); faces.push(f); } }
        notes.push(if sym.is_some() { "Icons=Segoe Fluent Icons (system)".into() } else { "Icons=bundled vectors (LRICONS)".into() });
        // Win10 没有 Segoe Fluent Icons：随包矢量没有登记的码位，再用系统自带的 Segoe MDL2 Assets（码位相同，Win10 风格字形）
        let mut mdl2 = None;
        if sym.is_none() { if let Some(d) = read("segmdl2.ttf") { if let Some(f) = make(d, 0, None, "Segoe MDL2 Assets") { mdl2 = Some(faces.len()); faces.push(f); notes.push("Icons fallback=Segoe MDL2 Assets (system)".into()); } } }
        // Emoji：DirectWrite 的系统字体回退把 emoji 交给 Segoe UI Emoji；不随包分发，没有就保持原样（显示为缺字方框）
        let mut emoji = None;
        if let Some(d) = read("seguiemj.ttf") { if let Some(f) = make(d, 0, None, "Segoe UI Emoji") { emoji = Some(faces.len()); faces.push(f); } }
        if let Some(e) = emoji { notes.push(format!("Emoji=Segoe UI Emoji ({})", if faces[e].color { "COLR color layers" } else { "monochrome" })); }
        // 演示用字体（WinUI-Gallery FontHelper.Fonts：Arial / Comic Sans MS / Courier New / Segoe UI / Times New Roman）：按文件名从系统字体目录读取，没有就跳过
        let mut families = Vec::new();
        for (fam, file) in [("Arial", "arial.ttf"), ("Comic Sans MS", "comic.ttf"), ("Courier New", "cour.ttf"), ("Segoe UI", "segoeui.ttf"), ("Times New Roman", "times.ttf")] {
            if let Some(d) = read(file) { if let Some(f) = make(d, 0, None, fam) { families.push((fam, faces.len())); faces.push(f); } }
        }
        // DirectWrite：按系统字体集合的家族名 + 字重取同一字体（字形数一致才启用），WinUI 同款字形光栅
        let dw = Dw::new();
        let mut dw_used = 0;
        if let Some(d) = &dw {
            for f in faces.iter_mut() {
                let (fam, w): (&str, u32) = match f.label.as_str() {
                    "Segoe UI Variable" => ("Segoe UI Variable Text", 400), "Segoe UI Variable Semibold" => ("Segoe UI Variable Text", 600),
                    "Segoe UI" => ("Segoe UI", 400), "Segoe UI Semibold" => ("Segoe UI", 600),
                    "Microsoft YaHei UI" => ("Microsoft YaHei UI", 400), "Microsoft YaHei" => ("Microsoft YaHei", 400), "SimSun" => ("SimSun", 400),
                    "Segoe Fluent Icons" => ("Segoe Fluent Icons", 400), _ => continue,
                };
                let mut df = d.face(fam, w);
                if df.is_none() && w == 600 { df = d.face(&format!("{fam} Semibold"), 600); }
                if let Some(x) = df { if d.glyph_count(&x) == f.face.number_of_glyphs() { f.dw = Some(x); dw_used += 1; } }
            }
        }
        notes.push(if dw_used > 0 { format!("Raster=DirectWrite({dw_used} faces)") } else { "Raster=tiny-skia".to_string() });
        Fonts { faces, ui, families, cjk, extra, sym, mdl2, emoji, summary: notes.join(" · "), dw, cache: RefCell::new(FxMap::default()), acache: RefCell::new(FxMap::default()), ccache: RefCell::new(FxMap::default()), scache: RefCell::new(FxMap::default()) }
    }
    /// 按家族名取已加载的字体下标
    pub fn family(&self, name: &str) -> Option<usize> { self.families.iter().find(|f| f.0.eq_ignore_ascii_case(name)).map(|f| f.1) }
    /// 用指定字体塑形（不做字体回退；演示页的 FontFamily）
    pub fn shape_in(&self, text: &str, size: f32, face: usize) -> Shaped {
        let mut o = Shaped { size, ..Default::default() };
        o.width = self.shape_run(&mut o, face, text, 0, size, 0.0);
        o
    }
    pub fn primary(&self, weight: u16) -> usize { if weight >= 600 { self.ui[1] } else { self.ui[0] } }
    fn has(&self, fi: usize, ch: char) -> bool { self.faces[fi].face.glyph_index(ch).is_some() }
    fn pick(&self, ch: char, weight: u16) -> usize {
        let p = self.primary(weight);
        // 默认以 emoji 呈现的字符（Emoji_Presentation）优先用 emoji 字体
        if let Some(e) = self.emoji { if emoji_presentation(ch) && self.has(e, ch) { return e; } }
        if self.has(p, ch) { return p; }
        if let Some(c) = self.cjk { if self.has(c, ch) { return c; } }
        for &x in &self.extra { if self.has(x, ch) { return x; } }
        if let Some(e) = self.emoji { if self.has(e, ch) { return e; } }
        p
    }
    pub fn shape(&self, text: &str, size: f32, weight: u16) -> Shaped {
        let mut h = Fx::default();
        h.write(text.as_bytes()); h.write_u32(size.to_bits()); h.write_u16(weight);
        let k = h.finish();
        if let Some((t, sz, w, sh)) = self.scache.borrow().get(&k) { if t == text && *sz == size && *w == weight { return sh.clone(); } }
        let sh = self.shape_raw(text, size, weight);
        let mut c = self.scache.borrow_mut();
        if c.len() > 4096 { c.clear(); }
        c.insert(k, (text.to_string(), size, weight, sh.clone()));
        sh
    }
    fn shape_raw(&self, text: &str, size: f32, weight: u16) -> Shaped {
        let mut runs: Vec<(usize, usize, usize)> = Vec::new();
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        for (k, &(i, ch)) in chars.iter().enumerate() {
            let prev = if k > 0 { chars[k - 1].1 } else { '\0' };
            let next = chars.get(k + 1).map(|x| x.1);
            // emoji 序列（ZWJ 连接、变体选择符、肤色修饰符、键帽、标签字符）整段交给 emoji 字体塑形，由其 GSUB 合成单个字形
            let f = match (self.emoji, runs.last()) {
                (Some(e), Some(r)) if r.0 == e && (emoji_extend(ch) || prev == '\u{200D}') => e,
                (Some(e), _) if next == Some('\u{FE0F}') && self.has(e, ch) => e,
                _ => self.pick(ch, weight),
            };
            let e = i + ch.len_utf8();
            match runs.last_mut() { Some(r) if r.0 == f => r.2 = e, _ => runs.push((f, i, e)) }
        }
        let mut out = Shaped { size, ..Default::default() };
        let mut x = 0.0f32;
        for (fi, s, e) in runs { x = self.shape_run(&mut out, fi, &text[s..e], s, size, x); }
        out.width = x;
        out
    }
    fn shape_run(&self, out: &mut Shaped, fi: usize, t: &str, base: usize, size: f32, mut x: f32) -> f32 {
        let ff = &self.faces[fi];
        let k = size / ff.upem;
        let mut buf = rustybuzz::UnicodeBuffer::new();
        buf.push_str(t);
        buf.guess_segment_properties();
        let gb = rustybuzz::shape(&ff.face, &[], buf);
        for (info, pos) in gb.glyph_infos().iter().zip(gb.glyph_positions()) {
            out.glyphs.push(G { face: fi, gid: info.glyph_id as u16, x: x + pos.x_offset as f32 * k, y: -(pos.y_offset as f32) * k, adv: pos.x_advance as f32 * k, cluster: base + info.cluster as usize });
            x += pos.x_advance as f32 * k;
        }
        x
    }
    /// Segoe Fluent Icons 码位 → 系统原字形；系统无此字体 → 随包矢量（gen/icons_ext.rs）。
    pub fn icon(&self, segoe: char, size: f32) -> Option<IconSrc> {
        if let Some(s) = self.sym {
            if self.has(s, segoe) {
                let mut o = Shaped { size, ..Default::default() };
                o.width = self.shape_run(&mut o, s, &segoe.to_string(), 0, size, 0.0);
                return Some(IconSrc::Glyph(o, s));
            }
        }
        if let Some(v) = icons::find(segoe, size) { return Some(IconSrc::Vector(v)); }
        if let Some(s) = self.mdl2 {
            if self.has(s, segoe) {
                let mut o = Shaped { size, ..Default::default() };
                o.width = self.shape_run(&mut o, s, &segoe.to_string(), 0, size, 0.0);
                return Some(IconSrc::Glyph(o, s));
            }
        }
        None
    }
    /// 随包矢量图标：(x, y) 为 em 方框左上角（DIP），size 为字号（= em 方框边长）。
    pub fn draw_vector_icon(&self, cv: &mut Canvas, ic: &Icon, x: f32, y: f32, size: f32, argb: u32) { self.draw_vector_icon_clip(cv, ic, x, y, size, argb, None) }
    /// 同 draw_vector_icon，clip 为布局裁剪矩形（DIP）。
    pub fn draw_vector_icon_clip(&self, cv: &mut Canvas, ic: &Icon, x: f32, y: f32, size: f32, argb: u32, clip: Option<Rect>) {
        let mask = clip.and_then(|r| cv.clip_mask(r));
        let k = size / ic.size;
        let mut paint = Paint::default();
        paint.set_color(color(argb));
        paint.anti_alias = true;
        let t = cv.xf();
        for p in ic.paths {
            if let Some(path) = build_path(p.figs, k, x, y) {
                cv.pm.fill_path(&path, &paint, if p.evenodd { FillRule::EvenOdd } else { FillRule::Winding }, t, mask.as_ref());
            }
        }
    }
    /// TextWrapping=WrapWholeWords（DirectWrite 按 Unicode 换行规则断行，这里实现其中与演示文字相关的子集）：
    /// 断点在空白之后、表意文字前后（避头标点之前与避尾标点之后不断）；"\n" 强制换行；单词宽于行宽时整词溢出，不在词内断开。
    /// 返回每行（去掉行尾空白）的塑形结果；行宽不计行尾空白（与 DWRITE_TEXT_METRICS.width 一致）。
    pub fn wrap(&self, text: &str, size: f32, weight: u16, max_w: f32) -> Vec<Shaped> {
        let mut out = Vec::new();
        for para in text.split('\n') {
            let n = para.len();
            if n == 0 { out.push(Shaped { size, ..Default::default() }); continue; }
            let sh = self.shape(para, size, weight);
            let mut per = vec![0f32; n + 1];
            for g in &sh.glyphs { if g.cluster < n { per[g.cluster] += g.adv; } }
            let mut acc = vec![0f32; n + 1];
            for i in 0..n { acc[i + 1] = acc[i] + per[i]; }
            let chars: Vec<(usize, char)> = para.char_indices().collect();
            let mut brk: Vec<usize> = Vec::new();
            for k in 1..chars.len() {
                let (i, c) = chars[k];
                let p = chars[k - 1].1;
                let ws = p.is_whitespace() && !c.is_whitespace();
                let cjk = (is_ideo(p) || is_ideo(c)) && !p.is_whitespace() && !c.is_whitespace() && !no_break_before(c) && !no_break_after(p);
                if ws || cjk { brk.push(i); }
            }
            brk.push(n);
            let trim = |a: usize, b: usize| -> usize { a + para[a..b].trim_end().len() };
            let width = |a: usize, b: usize| acc[trim(a, b)] - acc[a];
            let (mut st, mut k) = (0usize, 0usize);
            while st < n && k < brk.len() {
                let mut e = None;
                while k < brk.len() && width(st, brk[k]) <= max_w + 1e-3 { e = Some(brk[k]); k += 1; }
                let e = match e {
                    Some(e) => e,
                    None => {
                        // 到下一个断点的一段比整行还宽（长路径、哈希值等没有空格的串）：在行宽处按字符折行。
                        // XAML TextWrapping=Wrap 在没有断行机会时也会折行（WrapWholeWords 才不折）；以前整段放在一行里伸出去
                        let end = brk[k];
                        let (mut cut, mut after) = (None, None);
                        for &(ci, _) in chars.iter().filter(|(ci, _)| *ci > st && *ci < end) {
                            if acc[ci] - acc[st] <= max_w + 1e-3 {
                                cut = Some(ci);
                                // 路径和网址断在分隔符后面更好认；前面放不满四成时宁可从中间断开
                                if para[..ci].ends_with(['\\', '/']) && acc[ci] - acc[st] >= max_w * 0.4 { after = cut; }
                            } else { if cut.is_none() { cut = Some(ci); } break; }
                        }
                        match after.or(cut) { Some(c) => c, None => { k += 1; end } }
                    }
                };
                let te = trim(st, e);
                out.push(self.shape(&para[st..te], size, weight));
                st = e;
            }
        }
        out
    }
    /// (ascent, descent, 行高)，单位 DIP。度量取 OS/2 usWinAscent/usWinDescent（缺失时 hhea），行高含 lineGap。
    pub fn line(&self, size: f32, weight: u16) -> (f32, f32, f32) { self.line_of(self.primary(weight), size) }
    /// 字形墨迹的竖直范围（相对基线，向上为正）：(顶, 底)，DIP。用于把数字之类的短文字按实际字形居中
    ///（按行盒 ascent + descent 居中时，数字的视觉中心会偏下约 0.05 em）。没有轮廓（空格等）返回 None
    pub fn ink_y(&self, sh: &Shaped) -> Option<(f32, f32)> {
        let (mut top, mut bot) = (f32::NEG_INFINITY, f32::INFINITY);
        for g in &sh.glyphs {
            let Some(f) = self.faces.get(g.face) else { continue };
            if let Some(b) = f.face.glyph_bounding_box(GlyphId(g.gid)) {
                let k = sh.size / f.upem;
                top = top.max(b.y_max as f32 * k - g.y);
                bot = bot.min(b.y_min as f32 * k - g.y);
            }
        }
        if top > bot { Some((top, bot)) } else { None }
    }
    pub fn line_of(&self, fi: usize, size: f32) -> (f32, f32, f32) {
        let f = &self.faces[fi];
        let k = size / f.upem;
        (f.asc * k, f.desc * k, (f.asc + f.desc + f.gap) * k)
    }
    pub fn draw(&self, cv: &mut Canvas, sh: &Shaped, x: f32, baseline: f32, argb: u32, clip: Option<Rect>) {
        self.draw_sel(cv, sh, x, baseline, argb, argb, (0, 0), clip)
    }
    /// sel = [a, b) 字节区间内的字形用 sel_argb（选中文字前景）绘制。clip 为 DIP 矩形。
    pub fn draw_sel(&self, cv: &mut Canvas, sh: &Shaped, x: f32, baseline: f32, argb: u32, sel_argb: u32, sel: (usize, usize), clip: Option<Rect>) {
        let s = cv.scale;
        let px = sh.size * s;
        let by = (baseline * s).round() - cv.off.1;
        let dclip = clip.map(|r| [(r.x * s - cv.off.0).round() as i32, (r.y * s - cv.off.1).round() as i32, ((r.x + r.w) * s - cv.off.0).round() as i32, ((r.y + r.h) * s - cv.off.1).round() as i32]);
        let mut mask: Option<Option<tiny_skia::Mask>> = None;
        // 局部重绘：与区域不相交的字形整个跳过（按"前进宽 ± 一个字号、基线上 1.5 / 下 1 个字号"的保守范围判断；
        // 可能落进区域的字形照常完整绘制，所以区域内像素与整帧绘制相同）
        let reg_px = cv.region.map(|r| (r.x * s - cv.off.0, r.y * s - cv.off.1, (r.x + r.w) * s - cv.off.0, (r.y + r.h) * s - cv.off.1));
        if let Some((_, ry0, _, ry1)) = reg_px { if by + px < ry0 || by - 1.5 * px > ry1 { return; } }
        for g in &sh.glyphs {
            let c = if g.cluster >= sel.0 && g.cluster < sel.1 { sel_argb } else { argb };
            if c >> 24 == 0 { continue; }
            let gx = (x + g.x) * s - cv.off.0;
            let gy = by + (g.y * s).round();
            if let Some((rx0, ry0, rx1, ry1)) = reg_px {
                if gx + g.adv * s + px < rx0 || gx - px > rx1 || gy + px < ry0 || gy - 1.5 * px > ry1 { continue; }
            }
            // 彩色字形（COLR）：调色板颜色逐层绘制，只有调色板索引 0xFFFF 的图层用文字颜色
            if self.faces[g.face].color && crate::colr::is_color(&self.faces[g.face].face, g.gid) {
                let key = (g.face, g.gid, (px * 64.0).round() as u32, c);
                if !self.ccache.borrow().contains_key(&key) {
                    let ff = &self.faces[g.face];
                    let r = crate::colr::render(&ff.face, g.gid, px, ff.asc, ff.desc, c);
                    self.ccache.borrow_mut().insert(key, r);
                }
                let cache = self.ccache.borrow();
                if let Some(Some(cg)) = cache.get(&key) {
                    let m = mask.get_or_insert_with(|| clip.and_then(|r| cv.clip_mask(r)));
                    cv.pm.draw_pixmap(gx.round() as i32 + cg.left, gy as i32 + cg.top, cg.pm.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), m.as_ref());
                    continue;
                }
            }
            if let (Some(d), Some(df)) = (&self.dw, &self.faces[g.face].dw) {
                // 子像素定位量化到 1/4 像素
                let fl = gx.floor();
                let mut q = ((gx - fl) * 4.0).round() as i32;
                let mut ix = fl as i32;
                if q == 4 { q = 0; ix += 1; }
                let key = (g.face, g.gid, (px * 64.0).round() as u32, q as u8);
                if !self.acache.borrow().contains_key(&key) {
                    let a = d.glyph_alpha(df, g.gid, px, q as f32 / 4.0);
                    self.acache.borrow_mut().insert(key, a);
                }
                let cache = self.acache.borrow();
                if let Some(Some((l, t, w, h, a8))) = cache.get(&key) {
                    blit(cv, ix + l, gy as i32 + t, *w, *h, a8, c, dclip);
                    continue;
                }
            }
            // 没有 DirectWrite（Linux 无头、部分 PE）：同样按 1/4 像素量化、把字形光栅成 alpha 缓存起来再贴（与 DirectWrite 路径同一套缓存与贴图），
            // 不再每次画都重新填充轮廓；裁剪按矩形做，不再为裁剪生成整张画布大小的遮罩
            {
                let fl = gx.floor();
                let mut q = ((gx - fl) * 4.0).round() as i32;
                let mut ix = fl as i32;
                if q == 4 { q = 0; ix += 1; }
                let key = (g.face, g.gid, (px * 64.0).round() as u32, q as u8);
                if !self.acache.borrow().contains_key(&key) {
                    let a = self.raster_alpha(g.face, g.gid, px, q as f32 / 4.0);
                    self.acache.borrow_mut().insert(key, a);
                }
                let cache = self.acache.borrow();
                if let Some(Some((l, t, w, h, a8))) = cache.get(&key) { blit(cv, ix + l, gy as i32 + t, *w, *h, a8, c, dclip); }
                let _ = &mut mask;
            }
        }
    }
    /// 合成斜体：界面字体没有斜体字形，按 12° 倾斜轮廓（与浏览器的合成斜体相同）。彩色字形不倾斜
    pub fn draw_oblique(&self, cv: &mut Canvas, sh: &Shaped, x: f32, baseline: f32, argb: u32) {
        /// tan 12°
        const SLANT: f32 = 0.2126;
        let s = cv.scale;
        let px = sh.size * s;
        let by = (baseline * s).round() - cv.off.1;
        let mut paint = Paint::default();
        paint.set_color(color(argb));
        paint.anti_alias = true;
        for g in &sh.glyphs {
            if self.faces[g.face].color && crate::colr::is_color(&self.faces[g.face].face, g.gid) {
                let one = Shaped { glyphs: vec![g.clone()], width: g.adv, size: sh.size };
                self.draw(cv, &one, x, baseline, argb, None);
                continue;
            }
            let Some(path) = self.glyph_path(g.face, g.gid, px) else { continue };
            let gx = (x + g.x) * s - cv.off.0;
            let gy = by + (g.y * s).round();
            // 轮廓的 y 向下为正，基线以上是负数：越往上越向右移
            cv.pm.fill_path(&path, &paint, FillRule::Winding, Transform::from_row(1.0, 0.0, -SLANT, 1.0, gx, gy), None);
        }
    }
    /// 字形轮廓光栅成 8 位覆盖率：(左, 上, 宽, 高, alpha)，原点为基线上的笔位置，ox 为 0..1 的水平子像素偏移
    fn raster_alpha(&self, fi: usize, gid: u16, px: f32, ox: f32) -> Option<(i32, i32, u32, u32, Vec<u8>)> {
        let path = self.glyph_path(fi, gid, px)?;
        let b = path.bounds();
        let (l, t) = ((b.left() + ox).floor() as i32, b.top().floor() as i32);
        let (r, btm) = ((b.right() + ox).ceil() as i32, b.bottom().ceil() as i32);
        let (w, h) = ((r - l).max(1) as u32 + 1, (btm - t).max(1) as u32 + 1);
        let mut m = tiny_skia::Mask::new(w, h)?;
        m.fill_path(&path, FillRule::Winding, true, Transform::from_translate(ox - l as f32, -(t as f32)));
        Some((l, t, w, h, m.data().to_vec()))
    }
    fn glyph_path(&self, fi: usize, gid: u16, px: f32) -> Option<Path> {
        let key = (fi, gid, (px * 64.0).round() as u32);
        if let Some(p) = self.cache.borrow().get(&key) { return p.clone(); }
        struct B { pb: PathBuilder, k: f32 }
        impl OutlineBuilder for B {
            fn move_to(&mut self, x: f32, y: f32) { self.pb.move_to(x * self.k, -y * self.k) }
            fn line_to(&mut self, x: f32, y: f32) { self.pb.line_to(x * self.k, -y * self.k) }
            fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) { self.pb.quad_to(x1 * self.k, -y1 * self.k, x * self.k, -y * self.k) }
            fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) { self.pb.cubic_to(x1 * self.k, -y1 * self.k, x2 * self.k, -y2 * self.k, x * self.k, -y * self.k) }
            fn close(&mut self) { self.pb.close() }
        }
        let ff = &self.faces[fi];
        let mut b = B { pb: PathBuilder::new(), k: px / ff.upem };
        let p = ff.face.outline_glyph(GlyphId(gid), &mut b).and_then(|_| b.pb.finish());
        self.cache.borrow_mut().insert(key, p.clone());
        p
    }
}

/// 把灰度覆盖率以 src-over 合成到预乘 RGBA 画布（DirectWrite 路径）。
fn blit(cv: &mut Canvas, x0: i32, y0: i32, w: u32, h: u32, a8: &[u8], argb: u32, clip: Option<[i32; 4]>) {
    let (pw, ph) = (cv.pm.width() as i32, cv.pm.height() as i32);
    let (mut cx0, mut cy0, mut cx1, mut cy1) = (0, 0, pw, ph);
    if let Some(c) = clip { cx0 = cx0.max(c[0]); cy0 = cy0.max(c[1]); cx1 = cx1.min(c[2]); cy1 = cy1.min(c[3]); }
    let ca = (argb >> 24) & 0xFF;
    let (cr, cg, cb) = ((argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF);
    let data = cv.pm.data_mut();
    for yy in 0..h as i32 {
        let y = y0 + yy;
        if y < cy0 || y >= cy1 { continue; }
        for xx in 0..w as i32 {
            let x = x0 + xx;
            if x < cx0 || x >= cx1 { continue; }
            let cov = a8[(yy as u32 * w + xx as u32) as usize] as u32;
            if cov == 0 { continue; }
            let a = (ca * cov + 127) / 255;
            if a == 0 { continue; }
            let inv = 255 - a;
            let i = ((y * pw + x) * 4) as usize;
            data[i] = ((cr * a + data[i] as u32 * inv + 127) / 255) as u8;
            data[i + 1] = ((cg * a + data[i + 1] as u32 * inv + 127) / 255) as u8;
            data[i + 2] = ((cb * a + data[i + 2] as u32 * inv + 127) / 255) as u8;
            data[i + 3] = ((255 * a + data[i + 3] as u32 * inv + 127) / 255) as u8;
        }
    }
}

/// 表意文字（CJK 统一表意文字、假名、谚文、全角形式）：其前后都可断行（UAX #14 的 ID 类，取常用区段）。
fn is_ideo(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x2FFF | 0x3000..=0x303F | 0x3040..=0x30FF | 0x3100..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF | 0x20000..=0x2FFFF)
}
/// 不可在其前断行的标点（UAX #14 CL/EX/IS/NS 中的常用全角与半角标点）。
fn no_break_before(c: char) -> bool { "，。、；：？！）」』】》〉…—～·,.;:?!)]}%".contains(c) }
/// 不可在其后断行的标点（UAX #14 OP 类的常用者）。
fn no_break_after(c: char) -> bool { "（「『【《〈([{".contains(c) }

/// Emoji_Presentation=Yes（Unicode emoji-data.txt）的常用区段：这些字符默认按 emoji 呈现，DirectWrite 回退到 emoji 字体。
pub fn emoji_presentation(c: char) -> bool {
    let v = c as u32;
    matches!(v, 0x1F004 | 0x1F0CF | 0x1F18E | 0x1F191..=0x1F19A | 0x1F1E6..=0x1F1FF | 0x1F201 | 0x1F21A | 0x1F22F | 0x1F232..=0x1F236 | 0x1F238..=0x1F23A
        | 0x1F250..=0x1F251 | 0x1F300..=0x1F320 | 0x1F32D..=0x1F335 | 0x1F337..=0x1F37C | 0x1F37E..=0x1F393 | 0x1F3A0..=0x1F3CA | 0x1F3CF..=0x1F3D3
        | 0x1F3E0..=0x1F3F0 | 0x1F3F4 | 0x1F3F8..=0x1F43E | 0x1F440 | 0x1F442..=0x1F4FC | 0x1F4FF..=0x1F53D | 0x1F54B..=0x1F54E | 0x1F550..=0x1F567
        | 0x1F57A | 0x1F595..=0x1F596 | 0x1F5A4 | 0x1F5FB..=0x1F64F | 0x1F680..=0x1F6C5 | 0x1F6CC | 0x1F6D0..=0x1F6D2 | 0x1F6D5..=0x1F6D7 | 0x1F6DC..=0x1F6DF
        | 0x1F6EB..=0x1F6EC | 0x1F6F4..=0x1F6FC | 0x1F7E0..=0x1F7EB | 0x1F7F0 | 0x1F90C..=0x1F93A | 0x1F93C..=0x1F945 | 0x1F947..=0x1F9FF | 0x1FA70..=0x1FAFF
        | 0x231A..=0x231B | 0x23E9..=0x23EC | 0x23F0 | 0x23F3 | 0x25FD..=0x25FE | 0x2614..=0x2615 | 0x2648..=0x2653 | 0x267F | 0x2693 | 0x26A1 | 0x26AA..=0x26AB
        | 0x26BD..=0x26BE | 0x26C4..=0x26C5 | 0x26CE | 0x26D4 | 0x26EA | 0x26F2..=0x26F3 | 0x26F5 | 0x26FA | 0x26FD | 0x2705 | 0x270A..=0x270B | 0x2728 | 0x274C
        | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27B0 | 0x27BF | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55)
}
/// 附着在前一个 emoji 上、属于同一序列的字符：ZWJ、变体选择符、键帽、肤色修饰符、标签字符。
pub fn emoji_extend(c: char) -> bool { matches!(c as u32, 0x200D | 0xFE0E | 0xFE0F | 0x20E3 | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F) }
/// 光标 / 删除的移动单位：扩展字素簇的常用子集——emoji 序列（含 ZWJ 连接、修饰符、成对的区域指示符）与组合附加符号作为一个单位。
pub fn next_cluster(t: &str, i: usize) -> usize {
    let mut it = t[i..].chars();
    let Some(c0) = it.next() else { return i };
    let mut j = i + c0.len_utf8();
    let mut prev = c0;
    let ri = |c: char| (0x1F1E6..=0x1F1FF).contains(&(c as u32));
    if ri(c0) { if let Some(c) = t[j..].chars().next() { if ri(c) { j += c.len_utf8(); prev = c; } } }
    while let Some(c) = t[j..].chars().next() {
        let comb = (0x0300..=0x036F).contains(&(c as u32));
        if emoji_extend(c) || comb || prev == '\u{200D}' { j += c.len_utf8(); prev = c; } else { break; }
    }
    j
}
pub fn prev_cluster(t: &str, i: usize) -> usize {
    let (mut b, mut last) = (0usize, 0usize);
    while b < i { last = b; let n = next_cluster(t, b); if n == b { break; } b = n; }
    last
}
