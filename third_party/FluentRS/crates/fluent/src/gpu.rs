//! GPU 合成与呈现：Direct2D 1.0 的 ID2D1HwndRenderTarget（d2d1.dll / dxgi.dll 运行期按 System32 全路径加载，Win7 SP1 起系统自带）。
//! 控件仍由 tiny-skia 在 CPU 上光栅（与 headless 校验是同一份像素）；GPU 只做三层位图的整像素合成：
//! 底层（背景、内容区、页眉）→ 页面缓存（按页面局部坐标；滚动只改偏移、裁剪到视口）→ 顶层（滚动条、导航窗格、浮层、对话框）。
//! 所以滚动、改窗口大小时不再逐帧重新光栅整页，也不再逐帧把整窗像素经 GDI 拷给系统。
//! 只用真正的硬件：第一个 DXGI 适配器是软件适配器（没装显卡驱动时的 Microsoft Basic Render Driver）、或 D2D 硬件渲染目标创建失败
//! → Gpu::new 返回 Err，平台层用 CPU 合成 + GDI 呈现。运行中设备丢失（D2DERR_RECREATE_TARGET）→ 重建并整窗重传；重建失败同样退回 CPU。
//! 位图按 512×512 分块（D2D 最大位图尺寸在低特性级别下可能只有 4096），只上传变化的块。
#![allow(non_snake_case)]
use crate::canvas::{rgba_to_bgra, Canvas};
use crate::sys::{load, sym, HRESULT, HWND};
use std::ffi::c_void;
use std::ptr::null_mut;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
/// IID_ID2D1Factory {06152247-6f50-465a-9245-118bfd3b6007}
const IID_ID2D1_FACTORY: Guid = Guid(0x0615_2247, 0x6f50, 0x465a, [0x92, 0x45, 0x11, 0x8b, 0xfd, 0x3b, 0x60, 0x07]);
/// IID_IDXGIFactory1 {770aae78-f26f-4dba-a829-253c83d1b387}
const IID_IDXGI_FACTORY1: Guid = Guid(0x770a_ae78, 0xf26f, 0x4dba, [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87]);
const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;
const D2D1_ALPHA_MODE_PREMULTIPLIED: u32 = 1;
const D2D1_RENDER_TARGET_TYPE_HARDWARE: u32 = 2;
/// 不等垂直同步：帧节奏仍由主循环（DwmFlush）控制
const D2D1_PRESENT_OPTIONS_IMMEDIATELY: u32 = 2;
const D2D1_ANTIALIAS_MODE_ALIASED: u32 = 1;
const D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR: u32 = 0;
const D2DERR_RECREATE_TARGET: HRESULT = 0x8899_000Cu32 as i32;
const TILE: u32 = 512;
// 虚函数表下标（d2d1.h / dxgi.h 的声明顺序，含 IUnknown 的 3 项）
const F_CREATE_HWND_RT: usize = 14;
const RT_CREATE_BITMAP: usize = 4;
const RT_DRAW_BITMAP: usize = 26;
const RT_CREATE_SOLID_BRUSH: usize = 8;
const RT_FILL_RECT: usize = 17;
const RT_PUSH_CLIP: usize = 45;
const RT_POP_CLIP: usize = 46;
const RT_CLEAR: usize = 47;
const RT_BEGIN_DRAW: usize = 48;
const RT_END_DRAW: usize = 49;
const RT_MAX_BITMAP: usize = 55;
const HRT_CHECK_WINDOW_STATE: usize = 57;
const HRT_RESIZE: usize = 58;
/// D2D1_WINDOW_STATE_OCCLUDED
const OCCLUDED: u32 = 1;
const BMP_COPY_FROM_MEMORY: usize = 10;
const DXGI_F1_ENUM_ADAPTERS1: usize = 12;
const DXGI_A1_GET_DESC1: usize = 10;

#[repr(C)] #[derive(Clone, Copy)] struct PixFmt { format: u32, alpha: u32 }
#[repr(C)] struct RtProps { ty: u32, pf: PixFmt, dpi_x: f32, dpi_y: f32, usage: u32, min_level: u32 }
#[repr(C)] struct HwndProps { hwnd: HWND, w: u32, h: u32, present: u32 }
#[repr(C)] struct BmpProps { pf: PixFmt, dpi_x: f32, dpi_y: f32 }
#[repr(C)] struct RectF { l: f32, t: f32, r: f32, b: f32 }
#[repr(C)] struct RectU { l: u32, t: u32, r: u32, b: u32 }
#[repr(C)] struct ColorF { r: f32, g: f32, b: f32, a: f32 }
#[repr(C)] #[derive(Clone, Copy)] struct SizeU { w: u32, h: u32 }
#[repr(C)] struct AdapterDesc1 { desc: [u16; 128], vendor: u32, device: u32, subsys: u32, rev: u32, vid_mem: usize, sys_mem: usize, shared_mem: usize, luid_lo: u32, luid_hi: i32, flags: u32 }

unsafe fn vt(o: *mut c_void, i: usize) -> *const c_void { *(*(o as *const *const *const c_void)).add(i) }
unsafe fn release(o: *mut c_void) { if !o.is_null() { let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(o, 2)); f(o); } }

/// 第一个 DXGI 适配器（系统主显卡）：软件适配器 → Err（按“没有显卡驱动”处理）
fn adapter() -> Result<String, String> {
    let m = load("dxgi.dll").ok_or("dxgi.dll unavailable")?;
    unsafe {
        let create: unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HRESULT = sym(m, "CreateDXGIFactory1").ok_or("CreateDXGIFactory1 unavailable")?;
        let mut f = null_mut();
        let hr = create(&IID_IDXGI_FACTORY1, &mut f);
        if hr < 0 || f.is_null() { return Err(format!("CreateDXGIFactory1 0x{:08X}", hr as u32)); }
        let enum1: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(f, DXGI_F1_ENUM_ADAPTERS1));
        let mut a = null_mut();
        let hr = enum1(f, 0, &mut a);
        release(f);
        if hr < 0 || a.is_null() { return Err("no display adapter".into()); }
        let desc1: unsafe extern "system" fn(*mut c_void, *mut AdapterDesc1) -> HRESULT = std::mem::transmute(vt(a, DXGI_A1_GET_DESC1));
        let mut d: AdapterDesc1 = std::mem::zeroed();
        let hr = desc1(a, &mut d);
        release(a);
        if hr < 0 { return Err(format!("IDXGIAdapter1::GetDesc1 0x{:08X}", hr as u32)); }
        let n = d.desc.iter().position(|&c| c == 0).unwrap_or(d.desc.len());
        let name = String::from_utf16_lossy(&d.desc[..n]);
        // DXGI_ADAPTER_FLAG_SOFTWARE = 2；Microsoft Basic Render Driver = 1414:008C
        if d.flags & 2 != 0 || (d.vendor == 0x1414 && d.device == 0x8C) { return Err(format!("software adapter only ({name})")); }
        Ok(name)
    }
}

/// 一层位图（按 512×512 分块，块在第一次上传时创建）
struct Layer { bmps: Vec<*mut c_void>, cols: u32, rows: u32, w: u32, h: u32, tile: u32 }
impl Layer {
    fn new() -> Layer { Layer { bmps: Vec::new(), cols: 0, rows: 0, w: 0, h: 0, tile: TILE } }
    fn release(&mut self) { for b in self.bmps.iter_mut() { unsafe { release(*b); } *b = null_mut(); } }
    fn reset(&mut self, w: u32, h: u32) {
        self.release();
        self.w = w; self.h = h;
        self.cols = w.div_ceil(self.tile); self.rows = h.div_ceil(self.tile);
        self.bmps = vec![null_mut(); (self.cols * self.rows) as usize];
    }
    /// 层尺寸变了（窗口改大小）：分块位图都是整块 TILE×TILE，新网格里还在的块原样保留，只释放移出网格的块。
    /// 调用方随后整层上传，保留的位图内容会被覆盖，所以不会有旧像素
    fn resize_keep(&mut self, w: u32, h: u32) {
        let (cols, rows) = (w.div_ceil(self.tile), h.div_ceil(self.tile));
        if cols != self.cols || rows != self.rows {
            let mut nb = vec![null_mut(); (cols * rows) as usize];
            for ty in 0..self.rows {
                for tx in 0..self.cols {
                    let b = self.bmps[(ty * self.cols + tx) as usize];
                    if tx < cols && ty < rows { nb[(ty * cols + tx) as usize] = b; } else if !b.is_null() { unsafe { release(b); } }
                }
            }
            self.bmps = nb; self.cols = cols; self.rows = rows;
        }
        self.w = w; self.h = h;
    }
}
pub const UNDER: usize = 0;
pub const PAGE: usize = 1;
pub const OVER: usize = 2;

pub struct Gpu { factory: *mut c_void, rt: *mut c_void, hwnd: HWND, size: (u32, u32), pub name: String, layers: [Layer; 3], stage: Vec<u8>, zero: Vec<u8>,
    /// 新框架的层（按键值）：浮层、阴影等；max_bmp：渲染目标支持的最大位图边长
    dyn_layers: std::collections::HashMap<u64, Layer>, max_bmp: u32,
    /// 设备重建或初次：下一帧整窗重画并上传
    pub need_full: bool,
    /// 渲染目标改了尺寸：后台缓冲内容未定义，下一帧必须呈现（层位图仍然有效，不用重传）
    pub need_present: bool }
impl Drop for Gpu {
    fn drop(&mut self) { for l in self.layers.iter_mut() { l.release(); } for l in self.dyn_layers.values_mut() { l.release(); } unsafe { release(self.rt); release(self.factory); } }
}
impl Gpu {
    pub fn new(hwnd: HWND, w: u32, h: u32) -> Result<Gpu, String> {
        let name = adapter()?;
        let m = load("d2d1.dll").ok_or("d2d1.dll unavailable")?;
        unsafe {
            let create: unsafe extern "system" fn(u32, *const Guid, *const u32, *mut *mut c_void) -> HRESULT = sym(m, "D2D1CreateFactory").ok_or("D2D1CreateFactory unavailable")?;
            let opts: u32 = 0; // D2D1_FACTORY_OPTIONS.debugLevel = NONE
            let mut f = null_mut();
            let hr = create(0, &IID_ID2D1_FACTORY, &opts, &mut f);
            if hr < 0 || f.is_null() { return Err(format!("D2D1CreateFactory 0x{:08X}", hr as u32)); }
            let mut g = Gpu { factory: f, rt: null_mut(), hwnd, size: (w.max(1), h.max(1)), name, layers: [Layer::new(), Layer::new(), Layer::new()], stage: Vec::new(), zero: Vec::new(), need_full: true, need_present: true, dyn_layers: std::collections::HashMap::new(), max_bmp: TILE };
            g.create_rt()?;
            Ok(g)
        }
    }
    fn create_rt(&mut self) -> Result<(), String> {
        unsafe {
            let pf = PixFmt { format: DXGI_FORMAT_B8G8R8A8_UNORM, alpha: D2D1_ALPHA_MODE_PREMULTIPLIED };
            // DPI 96：D2D 的 DIP 即物理像素（缩放已在光栅阶段完成）
            let props = RtProps { ty: D2D1_RENDER_TARGET_TYPE_HARDWARE, pf, dpi_x: 96.0, dpi_y: 96.0, usage: 0, min_level: 0 };
            let hp = HwndProps { hwnd: self.hwnd, w: self.size.0, h: self.size.1, present: D2D1_PRESENT_OPTIONS_IMMEDIATELY };
            let f: unsafe extern "system" fn(*mut c_void, *const RtProps, *const HwndProps, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(self.factory, F_CREATE_HWND_RT));
            let mut rt = null_mut();
            let hr = f(self.factory, &props, &hp, &mut rt);
            if hr < 0 || rt.is_null() { return Err(format!("CreateHwndRenderTarget(HARDWARE) 0x{:08X}", hr as u32)); }
            let mx: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(rt, RT_MAX_BITMAP));
            let m = mx(rt);
            if m < TILE { release(rt); return Err("maximum bitmap size < 512".into()); }
            self.max_bmp = m.min(4096);
            self.rt = rt;
        }
        // 位图属于旧渲染目标：全部重建（下次上传时）
        for l in self.layers.iter_mut() { let (w, h) = (l.w, l.h); l.reset(w, h); }
        for l in self.dyn_layers.values_mut() { let (w, h) = (l.w, l.h); l.reset(w, h); }
        self.need_full = true;
        Ok(())
    }
    pub fn size(&self) -> (u32, u32) { self.size }
    pub fn resize(&mut self, w: u32, h: u32) -> bool {
        let (w, h) = (w.max(1), h.max(1));
        if (w, h) == self.size { return true; }
        self.size = (w, h);
        // 位图属于渲染目标，Resize 后仍然有效：不整层重传，只要求下一帧呈现
        self.need_present = true;
        unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *const SizeU) -> HRESULT = std::mem::transmute(vt(self.rt, HRT_RESIZE));
            f(self.rt, &SizeU { w, h }) >= 0
        }
    }
    fn tile(&mut self, li: usize, tx: u32, ty: u32) -> Option<*mut c_void> {
        let rt = self.rt;
        let (l, zero) = (&mut self.layers[li], &mut self.zero);
        Self::tile_of(rt, l, zero, tx, ty)
    }
    fn tile_of(rt: *mut c_void, l: &mut Layer, zero: &mut Vec<u8>, tx: u32, ty: u32) -> Option<*mut c_void> {
        let (cols, lw, lh, t) = (l.cols, l.w, l.h, l.tile);
        let k = (ty * cols + tx) as usize;
        let b = l.bmps[k];
        if !b.is_null() { return Some(b); }
        // 分块层：边上的块也按整块分配，层尺寸变化时可以原样复用（resize_keep）；整层一张的层按实际尺寸
        let (tw, th) = if t == TILE { (TILE, TILE) } else { (t.min(lw - tx * t), t.min(lh - ty * t)) };
        let s_zero = zero;
        s_zero.clear();
        s_zero.resize((tw * th * 4) as usize, 0);
        let props = BmpProps { pf: PixFmt { format: DXGI_FORMAT_B8G8R8A8_UNORM, alpha: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpi_x: 96.0, dpi_y: 96.0 };
        let mut nb = null_mut();
        let hr = unsafe {
            let f: unsafe extern "system" fn(*mut c_void, SizeU, *const c_void, u32, *const BmpProps, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(rt, RT_CREATE_BITMAP));
            f(rt, SizeU { w: tw, h: th }, s_zero.as_ptr() as *const c_void, tw * 4, &props, &mut nb)
        };
        if hr < 0 || nb.is_null() { return None; }
        l.bmps[k] = nb;
        Some(nb)
    }
    /// 把画布 src（其像素 (0, 0) 位于本层像素 (ox, oy)）中、本层像素矩形 r = [x0, y0, x1, y1) 的部分上传到第 li 层（层尺寸 lw × lh）。
    pub fn upload(&mut self, li: usize, lw: u32, lh: u32, src: &Canvas, ox: i32, oy: i32, r: [i32; 4]) -> bool {
        if self.layers[li].w != lw || self.layers[li].h != lh { self.layers[li].resize_keep(lw, lh); }
        let (sw, sh) = (src.pm.width() as i32, src.pm.height() as i32);
        let r = [r[0].max(0).max(ox), r[1].max(0).max(oy), r[2].min(lw as i32).min(ox + sw), r[3].min(lh as i32).min(oy + sh)];
        if r[2] <= r[0] || r[3] <= r[1] { return true; }
        let data = src.pm.data();
        let (c0, c1, r0, r1) = (r[0] as u32 / TILE, (r[2] as u32 - 1) / TILE, r[1] as u32 / TILE, (r[3] as u32 - 1) / TILE);
        for ty in r0..=r1 {
            for tx in c0..=c1 {
                let (tx0, ty0) = ((tx * TILE) as i32, (ty * TILE) as i32);
                let (tw, th) = (TILE.min(lw - tx * TILE) as i32, TILE.min(lh - ty * TILE) as i32);
                let a = [r[0].max(tx0), r[1].max(ty0), r[2].min(tx0 + tw), r[3].min(ty0 + th)];
                if a[2] <= a[0] || a[3] <= a[1] { continue; }
                let Some(bmp) = self.tile(li, tx, ty) else { return false };
                let (w, h) = ((a[2] - a[0]) as usize, (a[3] - a[1]) as usize);
                self.stage.resize(w * h * 4, 0);
                for y in 0..h {
                    let so = (((a[1] - oy) as usize + y) * sw as usize + (a[0] - ox) as usize) * 4;
                    rgba_to_bgra(&data[so..so + w * 4], &mut self.stage[y * w * 4..(y + 1) * w * 4]);
                }
                let dst = RectU { l: (a[0] - tx0) as u32, t: (a[1] - ty0) as u32, r: (a[2] - tx0) as u32, b: (a[3] - ty0) as u32 };
                let hr = unsafe {
                    let f: unsafe extern "system" fn(*mut c_void, *const RectU, *const c_void, u32) -> HRESULT = std::mem::transmute(vt(bmp, BMP_COPY_FROM_MEMORY));
                    f(bmp, &dst, self.stage.as_ptr() as *const c_void, (w * 4) as u32)
                };
                if hr < 0 { return false; }
            }
        }
        true
    }
    unsafe fn draw_layer(&self, li: usize, dx: i32, dy: i32, clip: [i32; 4]) {
        let l = &self.layers[li];
        let draw: unsafe extern "system" fn(*mut c_void, *mut c_void, *const RectF, f32, u32, *const RectF) = std::mem::transmute(vt(self.rt, RT_DRAW_BITMAP));
        for ty in 0..l.rows {
            for tx in 0..l.cols {
                let b = l.bmps[(ty * l.cols + tx) as usize];
                if b.is_null() { continue; }
                let (tw, th) = (TILE.min(l.w - tx * TILE) as i32, TILE.min(l.h - ty * TILE) as i32);
                let (x0, y0) = ((tx * TILE) as i32 + dx, (ty * TILE) as i32 + dy);
                if x0 >= clip[2] || y0 >= clip[3] || x0 + tw <= clip[0] || y0 + th <= clip[1] { continue; }
                // 整数对齐、等大小、最近邻：逐像素原样（不重采样）
                let d = RectF { l: x0 as f32, t: y0 as f32, r: (x0 + tw) as f32, b: (y0 + th) as f32 };
                let s = RectF { l: 0.0, t: 0.0, r: tw as f32, b: th as f32 };
                draw(self.rt, b, &d, 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, &s);
            }
        }
    }
    /// 新框架：把像素图 src 的像素矩形 r（层坐标，src 与层同尺寸、同原点）上传到键为 key 的层（lw × lh）。
    /// single = true：整层用一张位图（缩放合成时不出现分块接缝；超过最大位图尺寸时仍分块）。
    pub fn upload_layer(&mut self, key: u64, lw: u32, lh: u32, src: &tiny_skia::Pixmap, r: [i32; 4], single: bool) -> bool {
        let want_tile = if single && lw <= self.max_bmp && lh <= self.max_bmp { lw.max(lh).max(1) } else { TILE };
        let rt = self.rt;
        let l = self.dyn_layers.entry(key).or_insert_with(Layer::new);
        if l.tile != want_tile || (want_tile != TILE && (l.w != lw || l.h != lh)) { l.tile = want_tile; l.reset(lw, lh); }
        else if l.w != lw || l.h != lh { l.resize_keep(lw, lh); }
        let t = l.tile;
        let (sw, sh) = (src.width() as i32, src.height() as i32);
        let r = [r[0].max(0), r[1].max(0), r[2].min(lw as i32).min(sw), r[3].min(lh as i32).min(sh)];
        if r[2] <= r[0] || r[3] <= r[1] { return true; }
        let data = src.data();
        let (c0, c1, r0, r1) = (r[0] as u32 / t, (r[2] as u32 - 1) / t, r[1] as u32 / t, (r[3] as u32 - 1) / t);
        for ty in r0..=r1 {
            for tx in c0..=c1 {
                let (tx0, ty0) = ((tx * t) as i32, (ty * t) as i32);
                let (tw, th) = (t.min(lw - tx * t) as i32, t.min(lh - ty * t) as i32);
                let a = [r[0].max(tx0), r[1].max(ty0), r[2].min(tx0 + tw), r[3].min(ty0 + th)];
                if a[2] <= a[0] || a[3] <= a[1] { continue; }
                let Some(bmp) = Self::tile_of(rt, l, &mut self.zero, tx, ty) else { return false };
                let (w, h) = ((a[2] - a[0]) as usize, (a[3] - a[1]) as usize);
                self.stage.resize(w * h * 4, 0);
                for y in 0..h {
                    let so = (((a[1] as usize) + y) * sw as usize + a[0] as usize) * 4;
                    rgba_to_bgra(&data[so..so + w * 4], &mut self.stage[y * w * 4..(y + 1) * w * 4]);
                }
                let dst = RectU { l: (a[0] - tx0) as u32, t: (a[1] - ty0) as u32, r: (a[2] - tx0) as u32, b: (a[3] - ty0) as u32 };
                let hr = unsafe {
                    let f: unsafe extern "system" fn(*mut c_void, *const RectU, *const c_void, u32) -> HRESULT = std::mem::transmute(vt(bmp, BMP_COPY_FROM_MEMORY));
                    f(bmp, &dst, self.stage.as_ptr() as *const c_void, (w * 4) as u32)
                };
                if hr < 0 { return false; }
            }
        }
        true
    }
    /// 层改了尺寸但只上传脏块（页面层：只画了视口附近）：建层或按新尺寸调整网格（保留还在网格里的分块位图），不上传
    pub fn ensure_layer(&mut self, key: u64, lw: u32, lh: u32) {
        let l = self.dyn_layers.entry(key).or_insert_with(Layer::new);
        if l.tile != TILE { l.tile = TILE; l.reset(lw, lh); } else if l.w != lw || l.h != lh { l.resize_keep(lw, lh); }
    }
    pub fn has_layer(&self, key: u64, w: u32, h: u32) -> bool { self.dyn_layers.get(&key).map(|l| l.w == w && l.h == h).unwrap_or(false) }
    /// 丢掉不再用的层
    pub fn retain_layers(&mut self, keep: &dyn Fn(u64) -> bool) {
        let dead: Vec<u64> = self.dyn_layers.keys().filter(|k| !keep(**k)).cloned().collect();
        for k in dead { if let Some(mut l) = self.dyn_layers.remove(&k) { l.release(); } }
    }
    /// 按绘制列表合成并呈现。每项：(层键或 None = 纯色填充, 源像素矩形, 目标窗口像素矩形, 不透明度, 裁剪, 填充色)
    pub fn present_list(&mut self, list: &[(Option<u64>, [i32; 4], [f32; 4], f32, Option<[f32; 4]>, u32)]) -> Result<(), bool> {
        let hr = unsafe {
            let rt = self.rt;
            let begin: unsafe extern "system" fn(*mut c_void) = std::mem::transmute(vt(rt, RT_BEGIN_DRAW));
            let clear: unsafe extern "system" fn(*mut c_void, *const ColorF) = std::mem::transmute(vt(rt, RT_CLEAR));
            let push: unsafe extern "system" fn(*mut c_void, *const RectF, u32) = std::mem::transmute(vt(rt, RT_PUSH_CLIP));
            let pop: unsafe extern "system" fn(*mut c_void) = std::mem::transmute(vt(rt, RT_POP_CLIP));
            let end: unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64) -> HRESULT = std::mem::transmute(vt(rt, RT_END_DRAW));
            let draw: unsafe extern "system" fn(*mut c_void, *mut c_void, *const RectF, f32, u32, *const RectF) = std::mem::transmute(vt(rt, RT_DRAW_BITMAP));
            let brush_new: unsafe extern "system" fn(*mut c_void, *const ColorF, *const c_void, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(rt, RT_CREATE_SOLID_BRUSH));
            let fill: unsafe extern "system" fn(*mut c_void, *const RectF, *mut c_void) = std::mem::transmute(vt(rt, RT_FILL_RECT));
            begin(rt);
            clear(rt, &ColorF { r: 0.0, g: 0.0, b: 0.0, a: 0.0 });
            for (key, src, dst, op, clip, col) in list {
                if *op <= 0.0 { continue; }
                if let Some(c) = clip { push(rt, &RectF { l: c[0], t: c[1], r: c[2], b: c[3] }, D2D1_ANTIALIAS_MODE_ALIASED); }
                match key {
                    None => {
                        let a = ((col >> 24) & 255) as f32 / 255.0 * op;
                        let cf = ColorF { r: ((col >> 16) & 255) as f32 / 255.0, g: ((col >> 8) & 255) as f32 / 255.0, b: (col & 255) as f32 / 255.0, a };
                        let mut br = null_mut();
                        if brush_new(rt, &cf, std::ptr::null(), &mut br) >= 0 && !br.is_null() { fill(rt, &RectF { l: dst[0], t: dst[1], r: dst[2], b: dst[3] }, br); release(br); }
                    }
                    Some(k) => {
                        let Some(l) = self.dyn_layers.get(k) else { if clip.is_some() { pop(rt); } continue };
                        let (sw, sh) = ((src[2] - src[0]).max(1) as f32, (src[3] - src[1]).max(1) as f32);
                        let (kx, ky) = ((dst[2] - dst[0]) / sw, (dst[3] - dst[1]) / sh);
                        let exact = (kx - 1.0).abs() < 1e-4 && (ky - 1.0).abs() < 1e-4 && (dst[0] - dst[0].round()).abs() < 1e-3 && (dst[1] - dst[1].round()).abs() < 1e-3;
                        let interp = if exact { D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { 1 };
                        let t = l.tile as i32;
                        for ty in 0..l.rows {
                            for tx in 0..l.cols {
                                let b = l.bmps[(ty * l.cols + tx) as usize];
                                if b.is_null() { continue; }
                                let (x0, y0) = (tx as i32 * t, ty as i32 * t);
                                let (tw, th) = ((l.w as i32 - x0).min(t), (l.h as i32 - y0).min(t));
                                let a = [src[0].max(x0), src[1].max(y0), src[2].min(x0 + tw), src[3].min(y0 + th)];
                                if a[2] <= a[0] || a[3] <= a[1] { continue; }
                                let d = RectF { l: dst[0] + (a[0] - src[0]) as f32 * kx, t: dst[1] + (a[1] - src[1]) as f32 * ky, r: dst[0] + (a[2] - src[0]) as f32 * kx, b: dst[1] + (a[3] - src[1]) as f32 * ky };
                                let s = RectF { l: (a[0] - x0) as f32, t: (a[1] - y0) as f32, r: (a[2] - x0) as f32, b: (a[3] - y0) as f32 };
                                draw(rt, b, &d, op.min(1.0), interp, &s);
                            }
                        }
                    }
                }
                if clip.is_some() { pop(rt); }
            }
            end(rt, null_mut(), null_mut())
        };
        if hr >= 0 {
            // 窗口被完全挡住（或锁屏、最小化）时 EndDraw 也返回成功，但这一帧没有显示出来，窗口露出来以后还是旧画面。
            // 记下“还要再呈现”，平台层过一会儿、以及窗口激活时重试
            let state: unsafe extern "system" fn(*mut c_void) -> u32 = unsafe { std::mem::transmute(vt(self.rt, HRT_CHECK_WINDOW_STATE)) };
            self.need_present = unsafe { state(self.rt) } & OCCLUDED != 0;
            self.need_full = false;
            return Ok(());
        }
        if hr == D2DERR_RECREATE_TARGET {
            for l in self.layers.iter_mut() { l.release(); }
            for l in self.dyn_layers.values_mut() { l.release(); }
            unsafe { release(self.rt); }
            self.rt = null_mut();
            return Err(self.create_rt().is_ok());
        }
        Err(false)
    }
    /// 合成并呈现：底层 → 页面（裁剪到视口像素矩形 v、页面局部像素原点在 org）→ 顶层。
    /// Err(true)：设备丢失，已重建（调用方整窗重传）；Err(false)：不可用（调用方退回 CPU）。
    pub fn present(&mut self, page: Option<([i32; 4], (i32, i32))>) -> Result<(), bool> {
        let win = [0, 0, self.size.0 as i32, self.size.1 as i32];
        let hr = unsafe {
            let rt = self.rt;
            let begin: unsafe extern "system" fn(*mut c_void) = std::mem::transmute(vt(rt, RT_BEGIN_DRAW));
            let clear: unsafe extern "system" fn(*mut c_void, *const ColorF) = std::mem::transmute(vt(rt, RT_CLEAR));
            let push: unsafe extern "system" fn(*mut c_void, *const RectF, u32) = std::mem::transmute(vt(rt, RT_PUSH_CLIP));
            let pop: unsafe extern "system" fn(*mut c_void) = std::mem::transmute(vt(rt, RT_POP_CLIP));
            let end: unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64) -> HRESULT = std::mem::transmute(vt(rt, RT_END_DRAW));
            begin(rt);
            // 透明清屏：Mica / 无背景时 DWM 透过 Alpha 显示系统背景（与 GDI 路径相同）
            clear(rt, &ColorF { r: 0.0, g: 0.0, b: 0.0, a: 0.0 });
            self.draw_layer(UNDER, 0, 0, win);
            if let Some((v, org)) = page {
                push(rt, &RectF { l: v[0] as f32, t: v[1] as f32, r: v[2] as f32, b: v[3] as f32 }, D2D1_ANTIALIAS_MODE_ALIASED);
                self.draw_layer(PAGE, org.0, org.1, v);
                pop(rt);
            }
            self.draw_layer(OVER, 0, 0, win);
            end(rt, null_mut(), null_mut())
        };
        if hr >= 0 { return Ok(()); }
        if hr == D2DERR_RECREATE_TARGET {
            for l in self.layers.iter_mut() { l.release(); }
            unsafe { release(self.rt); }
            self.rt = null_mut();
            return Err(self.create_rt().is_ok());
        }
        Err(false)
    }
}
