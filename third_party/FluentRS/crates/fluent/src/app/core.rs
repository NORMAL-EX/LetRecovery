//! 新框架的控件树：节点按 Id 保存（跨帧保留状态与动画），每次构建按调用顺序重排子节点；
//! 布局 = 测量（自顶向下传可用宽度）+ 排列；绘制按树序，容器先画装饰再画子节点。
use crate::canvas::Canvas;
use crate::ext::Control;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::text::FxMap;
use crate::ui::{lr, Ctx};
use crate::vis::V;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub struct Id(pub u64);
pub fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
pub fn hash_str(s: &str) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3); } h }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Align { #[default] Start, Center, End, Stretch }

/// 节点的布局属性（每次构建由 Ui 重新设置）
#[derive(Clone, Copy, Debug)]
pub struct Lp { pub w: Option<f32>, pub h: Option<f32>, /// 窗口还有空余时长高：(最矮, 最高)，见 Resp::stretch
    pub stretch: Option<(f32, f32)>, pub min_w: f32, pub max_w: f32, pub fill: bool, pub grow: f32, pub align: Option<Align>, pub margin: [f32; 4] }
impl Default for Lp { fn default() -> Lp { Lp { w: None, h: None, stretch: None, min_w: 0.0, max_w: f32::INFINITY, fill: false, grow: 0.0, align: None, margin: [0.0; 4] } } }

/// 网格列宽：Auto = 该列最宽子项；Px = 固定；Star = 按权重分剩余宽度
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Col { Auto, Px(f32), Star(f32) }

#[derive(Clone, Debug, PartialEq)]
pub enum Kind { Column, Row { wrap: bool }, Grid(Vec<Col>),
    /// 一样宽的若干列，一行放几个看有多宽：每个至少 `min`，最多 `most` 个（Ui::tiles）
    Tiles { min: f32, most: usize } }
impl Kind {
    /// 宽 `w` 时的列；别的排法不变
    fn at(&self, w: f32, gap: f32) -> Kind {
        let Kind::Tiles { min, most } = self else { return self.clone() };
        let n = ((w + gap) / (min + gap)).floor().max(1.0) as usize;
        Kind::Grid(vec![Col::Star(1.0); n.min((*most).max(1))])
    }
}

/// 节点上一次构建以来发生的事件（下一次构建时交给应用，读后清零）
#[derive(Clone, Copy, Debug, Default)]
pub struct Ev { pub changed: bool, pub clicked: bool, pub activated: bool, pub right_click: bool }

pub struct Node {
    pub w: Box<dyn Control>,
    pub cont: Option<Cont>,
    pub children: Vec<Id>,
    pub parent: Id,
    pub gen: u32,
    pub lp: Lp,
    pub tip: Option<String>,
    pub ev: Ev,
    pub size: (f32, f32),
    pub enabled: bool,
    /// 构建时的显示顺序（树序），用于 Tab 顺序与命中测试
    pub order: u32,
}

/// 容器：布局方式 + 装饰
#[derive(Clone, Debug, PartialEq)]
pub struct Cont { pub kind: Kind, pub gap: f32, pub row_gap: f32, pub pad: [f32; 4], pub align: Align, pub justify: Align }
impl Cont {
    pub fn column(gap: f32) -> Cont { Cont { kind: Kind::Column, gap, row_gap: gap, pad: [0.0; 4], align: Align::Start, justify: Align::Start } }
    pub fn row(gap: f32) -> Cont { Cont { kind: Kind::Row { wrap: false }, gap, row_gap: gap, pad: [0.0; 4], align: Align::Center, justify: Align::Start } }
}

/// 容器的装饰（Card / Group 标题 / 无）
#[derive(Clone, Debug, PartialEq)]
pub enum Deco { None, Card, Group(String), Section(String) }
pub struct Panel { pub rect: Rect, pub deco: Deco }
impl Panel {
    pub fn new(deco: Deco) -> Panel { Panel { rect: Rect::default(), deco } }
    /// 装饰占用的内边距（加在容器 pad 之外）
    pub fn inset(&self, cx: &Ctx) -> [f32; 4] {
        match &self.deco {
            Deco::Card => [16.0, 16.0, 16.0, 16.0],
            Deco::Group(t) | Deco::Section(t) => { if t.is_empty() { [0.0; 4] } else { let (_, _, lh) = cx.fonts.line(if matches!(self.deco, Deco::Section(_)) { 20.0 } else { 14.0 }, 600); [0.0, lh.ceil() + 8.0, 0.0, 0.0] } }
            Deco::None => [0.0; 4],
        }
    }
}
/// 卡片圆角：ControlCornerRadius（CornerRadius_themeresources.xaml:5 = 4），与 Expander（Expander_themeresources.xaml:26）、
/// Community Toolkit SettingsCard（upstream/ctk/SettingsCard.xaml:124）相同（LetRecovery 补丁 0003 第 6 项）
fn card_corner(cx: &Ctx) -> [f32; 4] { cx.res.get("ControlCornerRadius").and_then(|r| cx.res.v_corner(crate::res::Val::R(r))).unwrap_or([4.0; 4]) }
/// 卡片底与描边（CardBackgroundFillColorDefaultBrush + CardStrokeColorDefaultBrush，1 像素、ControlCornerRadius）。
/// `ui.card` 与表格（`ui.table`）共用，两者的圆角和边框完全一致
pub(crate) fn paint_card(cv: &mut Canvas, cx: &Ctx, rect: Rect) {
    let s = cx.scale;
    let r = Rect::new(lr(rect.x, s), lr(rect.y, s), lr(rect.w, s), lr(rect.h, s));
    let bg = cx.res.brush("CardBackgroundFillColorDefaultBrush");
    let br = cx.res.brush("CardStrokeColorDefaultBrush");
    paint_border(cv, &BorderSpec { rect: r, thickness: [lr(1.0, s).max(1.0 / s); 4], corner: card_corner(cx), background: bg.as_ref(), border: br.as_ref(), bg_outer: false });
}

impl Control for Panel {
    fn measure(&mut self, _cx: &Ctx) -> (f32, f32) { (0.0, 0.0) }
    fn rect(&self) -> Rect { self.rect }
    fn set_rect(&mut self, r: Rect) { self.rect = r; }
    fn interactive(&self) -> bool { false }
    fn bounds(&self) -> Rect { self.rect }
    fn inset(&self, cx: &Ctx) -> [f32; 4] { Panel::inset(self, cx) }
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx) {
        match &self.deco {
            Deco::Card => { let r = self.rect; paint_card(cv, cx, r); }
            Deco::Group(t) | Deco::Section(t) => {
                if t.is_empty() { return; }
                let (size, weight) = if matches!(self.deco, Deco::Section(_)) { (20.0, 600) } else { (14.0, 600) };
                let sh = cx.fonts.shape(t, size, weight);
                let (asc, _, _) = cx.fonts.line(size, weight);
                let c = cx.res.brush("TextFillColorPrimaryBrush").and_then(|b| b.solid()).unwrap_or(0xE4000000);
                cx.fonts.draw(cv, &sh, lr(self.rect.x, cx.scale), lr(self.rect.y + asc, cx.scale), c, None);
            }
            Deco::None => {}
        }
    }
    fn vis(&self, v: &mut V, _cx: &Ctx) {
        v.r(self.rect);
        match &self.deco { Deco::Card => { v.u(1); } Deco::Group(t) => { v.u(2).s(t); } Deco::Section(t) => { v.u(3).s(t); } Deco::None => { v.u(0); } }
    }
}

/// 控件树
pub struct Core {
    pub nodes: FxMap<Id, Node>,
    pub gen: u32,
    /// 本轮构建中各调用点的计数（同一容器、同一调用点第 n 次调用 → 不同 Id）
    pub counters: FxMap<u64, u32>,
    order: u32,
    /// 本轮构建删除的节点的旧边界（局部重绘用）
    pub removed: Vec<Rect>,
}
impl Default for Core { fn default() -> Core { Core::new() } }
impl Core {
    pub fn new() -> Core { Core { nodes: FxMap::default(), gen: 1, counters: FxMap::default(), order: 0, removed: Vec::new() } }
    pub fn begin(&mut self) { self.gen = self.gen.wrapping_add(1); self.counters.clear(); self.order = 0; }
    /// 结束一轮构建：删掉这轮没出现的节点
    pub fn end(&mut self) {
        let g = self.gen;
        let dead: Vec<Id> = self.nodes.iter().filter(|(_, n)| n.gen != g).map(|(k, _)| *k).collect();
        for k in dead { if let Some(n) = self.nodes.remove(&k) { self.removed.push(n.w.bounds()); } }
    }
    /// 取得 / 创建节点并挂到 parent 的子节点末尾
    pub fn ensure(&mut self, id: Id, parent: Id, make: &mut dyn FnMut() -> Box<dyn Control>, typecheck: &dyn Fn(&dyn Control) -> bool) -> (&mut Node, bool) {
        let gen = self.gen;
        self.order += 1;
        let order = self.order;
        let mut fresh = false;
        let replace = match self.nodes.get(&id) { Some(n) => !typecheck(n.w.as_ref()), None => true };
        if replace {
            if let Some(old) = self.nodes.remove(&id) { self.removed.push(old.w.bounds()); }
            self.nodes.insert(id, Node { w: make(), cont: None, children: Vec::new(), parent, gen, lp: Lp::default(), tip: None, ev: Ev::default(), size: (0.0, 0.0), enabled: true, order });
            fresh = true;
        }
        if let Some(p) = self.nodes.get_mut(&parent) { if p.gen == gen && parent != id { p.children.push(id); } }
        let n = self.nodes.get_mut(&id).expect("node");
        if n.gen != gen { n.children.clear(); }
        n.gen = gen; n.parent = parent; n.lp = Lp::default(); n.tip = None; n.order = order;
        (n, fresh)
    }
    pub fn get(&self, id: Id) -> Option<&Node> { self.nodes.get(&id) }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut Node> { self.nodes.get_mut(&id) }

    // ── 布局 ──────────────────────────────────────────────
    /// 测量：返回含外边距的期望尺寸
    pub fn measure(&mut self, id: Id, avail_w: f32, cx: &Ctx) -> (f32, f32) {
        let Some(n) = self.nodes.get(&id) else { return (0.0, 0.0) };
        let lp = n.lp;
        let m = lp.margin;
        let inner_avail = (avail_w - m[0] - m[2]).max(0.0);
        let target = clampw(lp.w.unwrap_or(inner_avail), lp);
        let size = if let Some(c) = n.cont.clone() {
            let inset = n.w.inset(cx);
            let pad = [c.pad[0] + inset[0], c.pad[1] + inset[1], c.pad[2] + inset[2], c.pad[3] + inset[3]];
            let kids = n.children.clone();
            let cw = (target - pad[0] - pad[2]).max(0.0);
            let (w, h) = self.measure_children(&c, &kids, cw, cx);
            let w = if lp.fill || lp.w.is_some() { target } else { clampw(w + pad[0] + pad[2], lp) };
            let mh = self.nodes.get(&id).map(|n| n.w.min_h(cx)).unwrap_or(0.0);
            (w, lp.h.unwrap_or((h + pad[1] + pad[3]).max(mh)))
        } else {
            let n = self.nodes.get_mut(&id).expect("node");
            let (nw, nh) = n.w.measure_w(cx, target);
            let w = if lp.fill || lp.w.is_some() { target } else { clampw(nw, lp).min(inner_avail.max(nw.min(inner_avail))) };
            // 宽度被约束（换行文本等）：按最终宽度再量一次高度
            let h = if (w - nw).abs() > 0.5 && n.w.wraps() { n.w.measure_w(cx, w).1 } else { nh };
            (w, lp.h.unwrap_or(h))
        };
        let n = self.nodes.get_mut(&id).expect("node");
        n.size = size;
        (size.0 + m[0] + m[2], size.1 + m[1] + m[3])
    }
    fn measure_children(&mut self, c: &Cont, kids: &[Id], cw: f32, cx: &Ctx) -> (f32, f32) {
        match &c.kind.at(cw, c.gap) {
            Kind::Column => {
                let (mut w, mut h) = (0.0f32, 0.0f32);
                for (i, k) in kids.iter().enumerate() { let s = self.measure(*k, cw, cx); w = w.max(s.0); h += s.1 + if i > 0 { c.gap } else { 0.0 }; }
                (w, h)
            }
            Kind::Row { wrap } => {
                // 不换行的横排：伸展项（fill）先按自然宽度测量，剩余宽度在排列时再分给它（排列时按最终宽度重新测量）。
                // 以前伸展项一开始就按整行宽测量，前面还有子项时会被挤出行外（如 row 里先放文字再放 right(...)：按钮被推到右边界外）
                let sizes: Vec<(f32, f32)> = kids.iter().map(|k| if *wrap { self.measure(*k, cw, cx) } else { self.measure_natural(*k, cw, cx) }).collect();
                if *wrap {
                    let (mut x, mut lh, mut h, mut w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                    for s in &sizes {
                        if x > 0.0 && x + s.0 > cw + 0.5 { h += lh + c.row_gap; w = w.max(x - c.gap); x = 0.0; lh = 0.0; }
                        x += s.0 + c.gap; lh = lh.max(s.1);
                    }
                    w = w.max(x - c.gap);
                    (w.max(0.0), h + lh)
                } else {
                    let w: f32 = sizes.iter().map(|s| s.0).sum::<f32>() + c.gap * (sizes.len().saturating_sub(1)) as f32;
                    let h = sizes.iter().map(|s| s.1).fold(0.0, f32::max);
                    // 有可伸展项：行占满
                    let grow = kids.iter().any(|k| self.nodes.get(k).map(|n| n.lp.fill || n.lp.grow > 0.0).unwrap_or(false));
                    (if grow { cw.max(w) } else { w }, h)
                }
            }
            // `at` 已经换成了 Grid
            Kind::Tiles { .. } => (0.0, 0.0),
            Kind::Grid(cols) => {
                let widths = self.grid_cols(cols, c.gap, kids, cw, cx);
                let nc = cols.len().max(1);
                let mut h = 0.0f32;
                for (r, chunk) in kids.chunks(nc).enumerate() {
                    let mut rh = 0.0f32;
                    for (j, k) in chunk.iter().enumerate() { rh = rh.max(self.measure(*k, widths[j], cx).1); }
                    h += rh + if r > 0 { c.row_gap } else { 0.0 };
                }
                (widths.iter().sum::<f32>() + c.gap * (nc - 1) as f32, h)
            }
        }
    }
    /// 按自然宽度测量：fill 暂时视为不伸展（固定宽度、非伸展项与 measure 相同）。横排据此先排自然宽度，再把剩余宽度分给伸展项
    fn measure_natural(&mut self, id: Id, avail_w: f32, cx: &Ctx) -> (f32, f32) {
        let fill = self.nodes.get(&id).map(|n| n.lp.fill && n.lp.w.is_none()).unwrap_or(false);
        if !fill { return self.measure(id, avail_w, cx); }
        if let Some(n) = self.nodes.get_mut(&id) { n.lp.fill = false; }
        let r = self.measure(id, avail_w, cx);
        if let Some(n) = self.nodes.get_mut(&id) { n.lp.fill = true; }
        r
    }
    fn grid_cols(&mut self, cols: &[Col], gap: f32, kids: &[Id], cw: f32, cx: &Ctx) -> Vec<f32> {
        let nc = cols.len().max(1);
        let mut widths = vec![0.0f32; nc];
        let avail = (cw - gap * (nc - 1) as f32).max(0.0);
        for (j, col) in cols.iter().enumerate() {
            match col {
                Col::Px(p) => widths[j] = *p,
                Col::Auto => { for k in kids.iter().skip(j).step_by(nc) { widths[j] = widths[j].max(self.measure(*k, avail, cx).0); } }
                Col::Star(_) => {}
            }
        }
        let used: f32 = widths.iter().sum();
        let stars: f32 = cols.iter().map(|c| if let Col::Star(s) = c { *s } else { 0.0 }).sum();
        if stars > 0.0 { for (j, col) in cols.iter().enumerate() { if let Col::Star(s) = col { widths[j] = ((avail - used).max(0.0) * s / stars).floor(); } } }
        widths
    }
    /// 排列：r 为节点的分配区域（含外边距）
    pub fn arrange(&mut self, id: Id, r: Rect, cx: &Ctx) {
        let s = cx.scale;
        let Some(n) = self.nodes.get_mut(&id) else { return };
        let m = n.lp.margin;
        let inner = Rect::new(r.x + m[0], r.y + m[1], (r.w - m[0] - m[2]).max(0.0), (r.h - m[1] - m[3]).max(0.0));
        let rr = Rect::new(lr(inner.x, s), lr(inner.y, s), lr(inner.w, s), lr(inner.h, s));
        n.w.set_rect(rr);
        let Some(c) = n.cont.clone() else { return };
        let inset = n.w.inset(cx);
        let pad = [c.pad[0] + inset[0], c.pad[1] + inset[1], c.pad[2] + inset[2], c.pad[3] + inset[3]];
        let kids = n.children.clone();
        let area = Rect::new(inner.x + pad[0], inner.y + pad[1], (inner.w - pad[0] - pad[2]).max(0.0), (inner.h - pad[1] - pad[3]).max(0.0));
        match &c.kind.at(area.w, c.gap) {
            Kind::Column => {
                let mut y = area.y;
                // 只有一项、又被拉得比它高时放在正中（Ui::card_middle）
                if c.justify == Align::Center {
                    if let [only] = kids[..] { let h = self.measure(only, area.w, cx).1; y += ((area.h - h) * 0.5).max(0.0); }
                }
                let last = kids.len().wrapping_sub(1);
                for (i, k) in kids.into_iter().enumerate() {
                    let (sz, lp) = { let n = &self.nodes[&k]; (n.size, n.lp) };
                    let full = (sz.0 + lp.margin[0] + lp.margin[2], sz.1 + lp.margin[1] + lp.margin[3]);
                    let al = lp.align.unwrap_or(c.align);
                    let (x, w) = if lp.fill || al == Align::Stretch { (area.x, area.w) } else {
                        match al { Align::Center => (area.x + ((area.w - full.0) * 0.5).max(0.0), full.0), Align::End => (area.x + (area.w - full.0).max(0.0), full.0), _ => (area.x, full.0) }
                    };
                    // 伸展到整列宽时：内容宽度跟着变，按新宽度重新测量（换行文本、卡片等）
                    let h = if (w - full.0).abs() > 0.5 { self.measure(k, w, cx).1 } else { full.1 };
                    // 被拉得比内容高时，最后一项贴着底边（Ui::card_bottom）
                    if i == last && c.justify == Align::End { y = y.max(area.bottom() - h); }
                    self.arrange(k, Rect::new(x, y, w, h), cx);
                    y += h + c.gap;
                }
            }
            Kind::Row { wrap } => {
                let sizes: Vec<(f32, f32, Lp)> = kids.iter().map(|k| { let n = &self.nodes[k]; (n.size.0 + n.lp.margin[0] + n.lp.margin[2], n.size.1 + n.lp.margin[1] + n.lp.margin[3], n.lp) }).collect();
                // 按行分组
                let mut lines: Vec<(usize, usize)> = Vec::new();
                if *wrap {
                    let (mut x, mut st) = (0.0f32, 0usize);
                    for (i, sz) in sizes.iter().enumerate() {
                        if i > st && x + sz.0 > area.w + 0.5 { lines.push((st, i)); st = i; x = 0.0; }
                        x += sz.0 + c.gap;
                    }
                    lines.push((st, sizes.len()));
                } else { lines.push((0, sizes.len())); }
                let mut y = area.y;
                for (a, b) in lines {
                    if a >= b { continue; }
                    let mut widths: Vec<f32> = sizes[a..b].iter().map(|s| s.0).collect();
                    let total: f32 = widths.iter().sum::<f32>() + c.gap * (b - a - 1) as f32;
                    let free = area.w - total;
                    let grow: f32 = sizes[a..b].iter().map(|s| if s.2.grow > 0.0 { s.2.grow } else if s.2.fill { 1.0 } else { 0.0 }).sum();
                    if grow > 0.0 && free > 0.0 {
                        for (i, s) in sizes[a..b].iter().enumerate() { let g = if s.2.grow > 0.0 { s.2.grow } else if s.2.fill { 1.0 } else { 0.0 }; widths[i] += (free * g / grow).floor(); }
                    }
                    let used: f32 = widths.iter().sum::<f32>() + c.gap * (b - a - 1) as f32;
                    let mut x = area.x + match c.justify { Align::Center if grow == 0.0 => ((area.w - used) * 0.5).max(0.0), Align::End if grow == 0.0 => (area.w - used).max(0.0), _ => 0.0 };
                    let lh = sizes[a..b].iter().map(|s| s.1).fold(0.0, f32::max);
                    for (i, k) in kids[a..b].iter().enumerate() {
                        let (_, h, lp) = sizes[a + i];
                        let w = widths[i];
                        let h = if (w - sizes[a + i].0).abs() > 0.5 { self.measure(*k, w, cx).1 } else { h };
                        let al = lp.align.unwrap_or(c.align);
                        let yy = match al { Align::Center => y + ((lh - h) * 0.5).max(0.0), Align::End => y + (lh - h).max(0.0), _ => y };
                        let hh = if al == Align::Stretch { lh } else { h };
                        self.arrange(*k, Rect::new(x, yy, w, hh), cx);
                        x += w + c.gap;
                    }
                    y += lh + c.row_gap;
                }
            }
            Kind::Tiles { .. } => {}
            Kind::Grid(cols) => {
                let widths = self.grid_cols(cols, c.gap, &kids, area.w, cx);
                let nc = cols.len().max(1);
                let mut y = area.y;
                for chunk in kids.chunks(nc) {
                    let hs: Vec<f32> = chunk.iter().enumerate().map(|(j, k)| self.measure(*k, widths[j], cx).1).collect();
                    let rh = hs.iter().cloned().fold(0.0, f32::max);
                    let mut x = area.x;
                    for (j, k) in chunk.iter().enumerate() {
                        let lp = self.nodes[k].lp;
                        // 网格行内的竖直对齐：子项自己的 align，否则容器的（grid = 居中，grid_top = 顶端）
                        let al = lp.align.unwrap_or(c.align);
                        let h = hs[j];
                        let yy = match al { Align::Center => y + ((rh - h) * 0.5).max(0.0), Align::End => y + (rh - h).max(0.0), _ => y };
                        let w = if lp.fill || lp.w.is_none() && matches!(cols[j], Col::Star(_)) { widths[j] } else { self.nodes[k].size.0.min(widths[j]) + lp.margin[0] + lp.margin[2] };
                        self.arrange(*k, Rect::new(x, yy, w, if al == Align::Stretch { rh } else { h }), cx);
                        x += widths[j] + c.gap;
                    }
                    y += rh + c.row_gap;
                }
            }
        }
    }
    /// 树序遍历（先父后子）
    pub fn walk(&self, root: Id, out: &mut Vec<Id>) {
        let Some(n) = self.nodes.get(&root) else { return };
        out.push(root);
        for c in &n.children { self.walk(*c, out); }
    }
    /// 绘制 root 子树中与 reg（页面坐标）相交的节点
    pub fn paint(&mut self, root: Id, cv: &mut Canvas, cx: &Ctx, reg: Rect) {
        let kids = {
            let Some(n) = self.nodes.get_mut(&root) else { return };
            let b = n.w.bounds();
            let hit = crate::vis::intersects(b, reg);
            if hit { n.w.paint(cv, cx); }
            if !hit && n.cont.is_none() { return; }
            // 子节点在容器自带的合成层里（Expander 动画期间）：页面上不画
            if n.w.child_layer().is_some() { return; }
            n.children.clone()
        };
        for k in kids { self.paint(k, cv, cx, reg); }
    }
}
fn clampw(w: f32, lp: Lp) -> f32 { w.max(lp.min_w).min(lp.max_w).max(0.0) }
