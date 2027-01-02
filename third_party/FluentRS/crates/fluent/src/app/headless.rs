//! 无窗口运行：与 Windows 版同一套 Root / 合成列表，用 CPU 合成到内存像素图。用于出图、逐帧校验（局部合成 = 整帧合成）与性能统计。
use super::compose::{compose_cpu, FrameOut, LayerId};
use super::{AppCfg, Id, Root, Ui};
use crate::res::{Palette, Theme};
use crate::text::Fonts;
use crate::ui::{Ctx, Input};
use tiny_skia::Pixmap;

pub const PALETTE_DEFAULT: Palette = Palette { name: "Default", base: 0xFF00_78D4, light: [0xFF00_9CE5, 0xFF4C_C2FF, 0xFF99_EBFF], dark: [0xFF00_5FB8, 0xFF00_3E92, 0xFF00_1A68] };

pub struct Headless {
    pub root: Root,
    pub fonts: Fonts,
    pub scale: f32,
    pub now: f64,
    pub back: Pixmap,
    pub last: FrameOut,
    /// 每帧耗时（毫秒）：(root.frame, 合成)
    pub times: Vec<(f64, f64)>,
    /// 逐帧校验：局部合成结果与整帧重新合成不一致的帧数
    pub mismatches: u32,
    pub verify: bool,
    /// 模拟 GPU 端的层缓存：只按“新层 / 尺寸变了 → 整层上传，其余只传 dirty 块”更新（与 win.rs 的 Direct2D 路径同一规则）。
    /// 用它合成的结果和用真实层合成的结果必须一致，否则 GPU 上会显示陈旧内容
    pub mirror: std::collections::HashMap<LayerId, Pixmap>,
    pub gpu_mismatches: u32,
    /// 显卡镜像累计上传像素（模拟 win.rs：层尺寸变了整层上传，否则只传脏块）
    pub mirror_px: u64,
    /// FLUENT_VERIFY_PAGE：每帧检查页面画布看得见的部分和重画结果一致（页面只画视口附近，段外滚动露出时补画）
    pub page_stale: u32,
    /// 子窗口（ui.window）的画面：每个开着的子窗口一张，按它的配置尺寸 × 缩放，与主窗口同样局部合成、同样校验
    pub kid_backs: Vec<(Id, Pixmap)>,
}
impl Headless {
    pub fn new(cfg: AppCfg, build: Box<dyn FnMut(&mut Ui, usize)>, w: f32, h: f32, scale: f32, theme: Theme, fonts: Fonts) -> Headless {
        let mut root = Root::new(cfg, build, theme, PALETTE_DEFAULT, false);
        // 后台线程的 proxy.refresh() 在无头模式下同样有效（下一帧重建）
        root.proxy = Some(super::Proxy { hwnd: 0, flag: Default::default(), raise: Default::default() });
        let (pw, ph) = ((w * scale).round() as u32, (h * scale).round() as u32);
        root.set_size(pw, ph, scale);
        Headless { root, fonts, scale, now: 1.0, back: Pixmap::new(pw, ph).expect("pixmap"), last: FrameOut::default(), times: Vec::new(), mismatches: 0, verify: false, mirror: Default::default(), gpu_mismatches: 0, mirror_px: 0, page_stale: 0, kid_backs: Vec::new() }
    }
    pub fn with_ctx<R>(&mut self, f: impl FnOnce(&mut Root, &Ctx) -> R) -> R {
        let res = self.root.res();
        let cx = Ctx { res: &res, fonts: &self.fonts, scale: self.scale, now: self.now, anim: true, blink_ms: 530 };
        f(&mut self.root, &cx)
    }
    /// 出一帧（含局部合成到 back；有子窗口时子窗口也出帧）
    pub fn frame(&mut self) -> bool {
        let presented = self.frame_main();
        self.frame_kids();
        // 子窗口出帧时又要求构建（控件的帧前检查）：与 win.rs 一样紧接着再来一轮
        if self.root.kids.want_build() { self.frame_main(); self.frame_kids(); }
        presented
    }
    fn frame_main(&mut self) -> bool {
        let t0 = std::time::Instant::now();
        let out = self.with_ctx(|r, cx| r.frame(cx));
        let t1 = std::time::Instant::now();
        let bg = self.with_ctx(|r, cx| r.bg(cx));
        let root = &self.root;
        let get = |l: LayerId| root.layer(l).map(|c| &c.pm);
        // 和 win.rs 的 CPU 路径一样：窗口尺寸变了，缓冲重新分配、整窗合成；否则只合成损坏区域
        let (pw, ph) = root.px;
        if self.back.width() != pw || self.back.height() != ph {
            self.back = Pixmap::new(pw, ph).expect("pixmap");
            compose_cpu(&mut self.back, (0, 0), [0, 0, pw as i32, ph as i32], bg, &out.draws, &get);
        } else {
            for r in &out.damage { compose_cpu(&mut self.back, (0, 0), *r, bg, &out.draws, &get); }
        }
        let t2 = std::time::Instant::now();
        self.times.push(((t1 - t0).as_secs_f64() * 1000.0, (t2 - t1).as_secs_f64() * 1000.0));
        if self.verify {
            let full = self.compose_full(&out);
            if full.data() != self.back.data() { self.mismatches += 1; }
            self.mirror_upload(&out);
            let mut pm = Pixmap::new(self.back.width(), self.back.height()).expect("pixmap");
            let mirror = &self.mirror;
            let get = |l: LayerId| mirror.get(&l);
            let all = [0, 0, pm.width() as i32, pm.height() as i32];
            compose_cpu(&mut pm, (0, 0), all, bg, &out.draws, &get);
            if pm.data() != full.data() {
                self.gpu_mismatches += 1;
                if std::env::var_os("FLUENT_DEBUG_GPU").is_some() {
                    for d in &out.draws {
                        if d.fill.is_some() { continue; }
                        if let (Some(a), Some(b)) = (self.root.layer(d.layer), self.mirror.get(&d.layer)) { if a.pm.data() != b.data() { eprintln!("stale GPU layer {:?}", d.layer); } }
                    }
                }
            }
        }
        if self.verify && std::env::var_os("FLUENT_VERIFY_PAGE").is_some() {
            let d = self.with_ctx(|r, cx| r.debug_page_diff(cx));
            if d > 16 { self.page_stale += 1; if self.page_stale <= 5 { eprintln!("page canvas stale: {d} px at t={:.3}", self.now); } }
        }
        let presented = out.present;
        self.last = out;
        presented
    }
    /// 子窗口出帧（主窗口这一帧已经构建过，子窗口的内容是新的）：跟随主窗口主题，按配置尺寸排版，局部合成到各自的画面
    fn frame_kids(&mut self) {
        let (mode, theme, palette) = (self.root.theme_mode, self.root.theme(), self.root.palette);
        let ids: Vec<Id> = self.root.kids.list.iter().filter(|k| !k.closed_by_user && k.root.is_some()).map(|k| k.id).collect();
        self.kid_backs.retain(|(id, _)| ids.contains(id));
        let (scale, now, verify) = (self.scale, self.now, self.verify);
        for id in ids {
            let Some(k) = self.root.kids.get_mut(id) else { continue };
            let size = k.cfg.size;
            let Some(r) = k.root.as_mut() else { continue };
            r.follow_theme(mode, theme, palette);
            let (pw, ph) = (((size.0 * scale).round() as u32).max(1), ((size.1 * scale).round() as u32).max(1));
            r.set_size(pw, ph, scale);
            let res = r.res();
            let cx = Ctx { res: &res, fonts: &self.fonts, scale, now, anim: true, blink_ms: 530 };
            let out = r.frame(&cx);
            let bg = r.bg(&cx);
            let i = match self.kid_backs.iter().position(|(k, b)| *k == id && b.width() == pw && b.height() == ph) {
                Some(i) => i,
                None => { self.kid_backs.retain(|(k, _)| *k != id); self.kid_backs.push((id, Pixmap::new(pw, ph).expect("pixmap"))); self.kid_backs.len() - 1 }
            };
            let r: &Root = r;
            let get = |l: LayerId| r.layer(l).map(|c| &c.pm);
            let back = &mut self.kid_backs[i].1;
            let fresh = back.data().iter().all(|b| *b == 0);
            if fresh { compose_cpu(back, (0, 0), [0, 0, pw as i32, ph as i32], bg, &out.draws, &get); }
            else { for d in &out.damage { compose_cpu(back, (0, 0), *d, bg, &out.draws, &get); } }
            if verify {
                let mut full = Pixmap::new(pw, ph).expect("pixmap");
                compose_cpu(&mut full, (0, 0), [0, 0, pw as i32, ph as i32], bg, &out.draws, &get);
                if full.data() != back.data() { self.mismatches += 1; }
            }
        }
    }
    /// 开着的子窗口：(标识, 标题)，按打开顺序
    pub fn windows(&self) -> Vec<(Id, String)> { self.root.kids.list.iter().filter(|k| !k.closed_by_user && k.root.is_some()).map(|k| (k.id, k.cfg.title.clone())).collect() }
    /// 第 i 个子窗口的 Root
    pub fn window_root(&mut self, i: usize) -> Option<&mut Root> {
        let id = self.windows().get(i)?.0;
        self.root.kids.get_mut(id)?.root.as_deref_mut()
    }
    /// 给第 i 个子窗口一个输入（坐标是子窗口自己的 DIP）
    pub fn window_input(&mut self, i: usize, e: Input) {
        let (fonts, scale, now) = (&self.fonts, self.scale, self.now);
        let Some(id) = self.root.kids.list.iter().filter(|k| !k.closed_by_user && k.root.is_some()).nth(i).map(|k| k.id) else { return };
        let Some(r) = self.root.kids.get_mut(id).and_then(|k| k.root.as_deref_mut()) else { return };
        let res = r.res();
        let cx = Ctx { res: &res, fonts, scale, now, anim: true, blink_ms: 530 };
        r.input(e, &cx);
    }
    pub fn window_click(&mut self, i: usize, x: f32, y: f32) {
        self.window_input(i, Input::Move(x, y)); self.window_input(i, Input::Down(x, y, 1)); self.frame();
        self.now += 0.05; self.window_input(i, Input::Up(x, y)); self.frame();
    }
    pub fn window_key(&mut self, i: usize, vk: u32) { self.window_input(i, Input::Key { vk, down: true, shift: false, ctrl: false }); self.window_input(i, Input::Key { vk, down: false, shift: false, ctrl: false }); self.frame(); }
    pub fn window_type(&mut self, i: usize, s: &str) { for c in s.chars() { self.window_input(i, Input::Char(c)); } self.frame(); }
    /// 模拟用户关掉第 i 个子窗口（标题栏 ×）：下一次构建把应用的 open 置为 false
    pub fn close_window(&mut self, i: usize) {
        if let Some(id) = self.windows().get(i).map(|w| w.0) { self.root.kids.mark_closed(id); }
        self.frame();
    }
    /// 第 i 个子窗口的画面存成 PNG
    pub fn save_window(&self, i: usize, path: &std::path::Path) {
        let Some(id) = self.windows().get(i).map(|w| w.0) else { return };
        let Some((_, b)) = self.kid_backs.iter().find(|(k, _)| *k == id) else { return };
        let rgba = crate::png::from_premul(b.data());
        let _ = std::fs::write(path, crate::png::encode(b.width(), b.height(), &rgba));
    }
    /// 主窗口是否显示（ui.set_window_visible）
    pub fn main_visible(&self) -> bool { self.root.visible }
    /// 主窗口或任一子窗口在动画中
    fn any_animating(&mut self) -> bool {
        if self.with_ctx(|r, cx| r.animating(cx)) || self.root.kids.want_build() { return true; }
        let (fonts, scale, now) = (&self.fonts, self.scale, self.now);
        self.root.kids.list.iter().filter_map(|k| k.root.as_deref()).any(|r| { let res = r.res(); let cx = Ctx { res: &res, fonts, scale, now, anim: true, blink_ms: 530 }; r.animating(&cx) })
    }
    fn mirror_upload(&mut self, out: &FrameOut) {
        let mut keys: Vec<LayerId> = Vec::new();
        for d in &out.draws { if d.fill.is_none() && !keys.contains(&d.layer) { keys.push(d.layer); } }
        // 和 win.rs 一样：层尺寸变了（或新层）整层上传一次；这一帧整层传过的层不再传脏块
        let mut whole: Vec<LayerId> = Vec::new();
        for &l in &keys {
            let Some(cv) = self.root.layer(l) else { continue };
            let fresh = self.mirror.get(&l).map(|m| m.width() != cv.pm.width() || m.height() != cv.pm.height()).unwrap_or(true);
            // 页面层：和 win.rs 一样只建层不整层上传（内容只来自这一帧的脏块）
            if fresh && l == LayerId::Page { self.mirror.insert(l, Pixmap::new(cv.pm.width(), cv.pm.height()).expect("pixmap")); continue; }
            if fresh { self.mirror_px += cv.pm.width() as u64 * cv.pm.height() as u64; self.mirror.insert(l, cv.pm.clone()); whole.push(l); }
        }
        for (l, r) in &out.dirty {
            if !keys.contains(l) || whole.contains(l) { continue; }
            let (Some(cv), Some(m)) = (self.root.layer(*l), self.mirror.get_mut(l)) else { continue };
            let (w, h) = (cv.pm.width() as i32, cv.pm.height() as i32);
            let r = [r[0].max(0), r[1].max(0), r[2].min(w), r[3].min(h)];
            if r[2] > r[0] && r[3] > r[1] { self.mirror_px += ((r[2] - r[0]) * (r[3] - r[1])) as u64; crate::canvas::xfer(&cv.pm, r[0], r[1], m, r[0], r[1], r[2] - r[0], r[3] - r[1], false); }
        }
        self.mirror.retain(|k, _| keys.contains(k));
    }
    pub fn compose_full(&self, out: &FrameOut) -> Pixmap {
        let mut pm = Pixmap::new(self.back.width(), self.back.height()).expect("pixmap");
        let res = self.root.res();
        let cx = Ctx { res: &res, fonts: &self.fonts, scale: self.scale, now: self.now, anim: true, blink_ms: 530 };
        let bg = self.root.bg(&cx);
        let get = |l: LayerId| self.root.layer(l).map(|c| &c.pm);
        let full = [0, 0, pm.width() as i32, pm.height() as i32];
        compose_cpu(&mut pm, (0, 0), full, bg, &out.draws, &get);
        pm
    }
    /// 高度跟着内容走的窗口（run_fit）：和 win.rs 一样，内容多高就把窗口改成多高，最多 `most`
    pub fn fit_window(&mut self, most: f32) {
        self.settle(0.3);
        let tall = self.root.fit_h.ceil().min(most).max(24.0);
        let px = self.root.px.0;
        self.root.set_size(px, (tall * self.scale).round() as u32, self.scale);
        self.settle(0.3);
    }
    pub fn step(&mut self, dt: f64) { self.now += dt; self.frame(); }
    /// 推进时间直到没有动画（最多 secs 秒），每 1/60 秒一帧
    pub fn settle(&mut self, secs: f64) {
        let n = (secs * 60.0).ceil() as usize;
        self.frame();
        for _ in 0..n {
            let busy = self.any_animating();
            if !busy { break; }
            self.step(1.0 / 60.0);
        }
    }
    pub fn input(&mut self, e: Input) { self.with_ctx(|r, cx| r.input(e, cx)); }
    pub fn move_to(&mut self, x: f32, y: f32) { self.input(Input::Move(x, y)); self.frame(); }
    pub fn click(&mut self, x: f32, y: f32) { self.input(Input::Move(x, y)); self.input(Input::Down(x, y, 1)); self.frame(); self.now += 0.05; self.input(Input::Up(x, y)); self.frame(); }
    /// 右键单击：按下时收起已有菜单，抬起时打开这个位置的右键菜单（与窗口里的顺序相同）
    pub fn right_click(&mut self, x: f32, y: f32) { self.input(Input::Move(x, y)); self.with_ctx(|r, cx| { r.right_down(cx); r.context_menu(Some((x, y)), cx); }); self.frame(); }
    pub fn key(&mut self, vk: u32) { self.input(Input::Key { vk, down: true, shift: false, ctrl: false }); self.input(Input::Key { vk, down: false, shift: false, ctrl: false }); self.frame(); }
    pub fn type_text(&mut self, s: &str) { for c in s.chars() { self.input(Input::Char(c)); } self.frame(); }
    pub fn wheel(&mut self, x: f32, y: f32, d: f32) { self.input(Input::Wheel(x, y, d, false)); self.frame(); }
    pub fn touch(&mut self, phase: u8, x: f32, y: f32) { self.with_ctx(|r, cx| r.touch(phase, x, y, cx)); self.frame(); }
    pub fn save(&self, path: &std::path::Path) {
        let rgba = crate::png::from_premul(self.back.data());
        let _ = std::fs::write(path, crate::png::encode(self.back.width(), self.back.height(), &rgba));
    }
}

/// 非 Windows 平台的 run：渲染第一页到 fluent_offscreen.png 后退出（用于在 Linux 上快速看效果）
pub fn run_offscreen(cfg: AppCfg, build: Box<dyn FnMut(&mut Ui, usize)>) -> i32 {
    let (w, h) = cfg.size;
    let fonts = Fonts::load(std::env::var("FLUENT_FONT_DIR").ok().map(std::path::PathBuf::from).as_deref());
    let mut hl = Headless::new(cfg, build, w, h, 1.0, Theme::Light, fonts);
    hl.settle(2.0);
    hl.save(std::path::Path::new("fluent_offscreen.png"));
    0
}
