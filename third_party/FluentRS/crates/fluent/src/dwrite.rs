//! DirectWrite 字形光栅（纯 CPU：IDWriteGlyphRunAnalysis::CreateAlphaTexture）——与 WinUI 使用同一套 DirectWrite 字形
//! hinting/抗锯齿。dwrite.dll 运行期按 System32 全路径加载；任何一步失败都返回 None，调用方回退到 tiny-skia 光栅。
//! 渲染模式 NATURAL_SYMMETRIC、度量模式 NATURAL、纹理 CLEARTYPE_3x1 三个子像素取平均得到灰度覆盖率（WinUI 文本为灰度抗锯齿）。
#![allow(non_snake_case, dead_code)]

#[cfg(windows)]
mod imp {
    use crate::sys::{load, sym, BOOL, HRESULT, RECT};
    use std::ffi::c_void;
    #[repr(C)]
    struct Guid { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }
    /// IID_IDWriteFactory {b859ee5a-d838-4b5b-a2e8-1adc7d93db48}
    const IID_IDWRITE_FACTORY: Guid = Guid { d1: 0xb859_ee5a, d2: 0xd838, d3: 0x4b5b, d4: [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48] };
    #[repr(C)]
    struct GlyphRun { face: *mut c_void, em: f32, count: u32, indices: *const u16, advances: *const f32, offsets: *const c_void, sideways: BOOL, bidi: u32 }
    unsafe fn vt(obj: *mut c_void, i: usize) -> *const c_void { *(*(obj as *const *const *const c_void)).add(i) }
    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() { let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(obj, 2)); f(obj); }
    }
    pub struct Dw { factory: *mut c_void, coll: *mut c_void }
    pub struct DwFace { ptr: *mut c_void }
    impl Drop for Dw { fn drop(&mut self) { unsafe { release(self.coll); release(self.factory); } } }
    impl Drop for DwFace { fn drop(&mut self) { unsafe { release(self.ptr) } } }
    impl Dw {
        pub fn new() -> Option<Dw> {
            let m = load("dwrite.dll")?;
            unsafe {
                let create: unsafe extern "system" fn(u32, *const Guid, *mut *mut c_void) -> HRESULT = sym(m, "DWriteCreateFactory")?;
                let mut f: *mut c_void = std::ptr::null_mut();
                if create(0, &IID_IDWRITE_FACTORY, &mut f) < 0 || f.is_null() { return None; }
                // IDWriteFactory::GetSystemFontCollection（vtable 3）
                let get_coll: unsafe extern "system" fn(*mut c_void, *mut *mut c_void, BOOL) -> HRESULT = std::mem::transmute(vt(f, 3));
                let mut c: *mut c_void = std::ptr::null_mut();
                if get_coll(f, &mut c, 0) < 0 || c.is_null() { release(f); return None; }
                Some(Dw { factory: f, coll: c })
            }
        }
        /// 系统字体集合：家族名 + 字重（必须精确匹配且无加粗/斜体模拟）→ IDWriteFontFace。
        pub fn face(&self, family: &str, weight: u32) -> Option<DwFace> {
            unsafe {
                let name: Vec<u16> = family.encode_utf16().chain(Some(0)).collect();
                let (mut idx, mut exists) = (0u32, 0 as BOOL);
                let find: unsafe extern "system" fn(*mut c_void, *const u16, *mut u32, *mut BOOL) -> HRESULT = std::mem::transmute(vt(self.coll, 5));
                if find(self.coll, name.as_ptr(), &mut idx, &mut exists) < 0 || exists == 0 { return None; }
                let get_fam: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(self.coll, 4));
                let mut fam: *mut c_void = std::ptr::null_mut();
                if get_fam(self.coll, idx, &mut fam) < 0 || fam.is_null() { return None; }
                // IDWriteFontFamily::GetFirstMatchingFont（vtable 7）：stretch NORMAL=5, style NORMAL=0
                let first: unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(fam, 7));
                let mut font: *mut c_void = std::ptr::null_mut();
                let hr = first(fam, weight, 5, 0, &mut font);
                release(fam);
                if hr < 0 || font.is_null() { return None; }
                let get_weight: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(font, 4));
                let get_style: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(font, 6));
                let get_sim: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(vt(font, 10));
                if get_weight(font) != weight || get_style(font) != 0 || get_sim(font) != 0 { release(font); return None; }
                let create: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(font, 13));
                let mut face: *mut c_void = std::ptr::null_mut();
                let hr = create(font, &mut face);
                release(font);
                if hr < 0 || face.is_null() { return None; }
                Some(DwFace { ptr: face })
            }
        }
        /// IDWriteFontFace::GetGlyphCount（vtable 9）—— 用于确认与 ttf-parser 打开的是同一字体（字形编号一致）。
        pub fn glyph_count(&self, f: &DwFace) -> u16 {
            unsafe { let g: unsafe extern "system" fn(*mut c_void) -> u16 = std::mem::transmute(vt(f.ptr, 9)); g(f.ptr) }
        }
        /// 单字形灰度覆盖率：返回 (left, top, w, h, a8)，left/top 为相对基线原点的像素偏移；ox 为原点的小数像素偏移。
        pub fn glyph_alpha(&self, f: &DwFace, gid: u16, em_px: f32, ox: f32) -> Option<(i32, i32, u32, u32, Vec<u8>)> {
            unsafe {
                let adv = 0.0f32;
                let run = GlyphRun { face: f.ptr, em: em_px, count: 1, indices: &gid, advances: &adv, offsets: std::ptr::null(), sideways: 0, bidi: 0 };
                // IDWriteFactory::CreateGlyphRunAnalysis（vtable 23）：pixelsPerDip=1，NATURAL_SYMMETRIC=5，MEASURING NATURAL=0
                let create: unsafe extern "system" fn(*mut c_void, *const GlyphRun, f32, *const c_void, u32, u32, f32, f32, *mut *mut c_void) -> HRESULT = std::mem::transmute(vt(self.factory, 23));
                let mut an: *mut c_void = std::ptr::null_mut();
                if create(self.factory, &run, 1.0, std::ptr::null(), 5, 0, ox, 0.0, &mut an) < 0 || an.is_null() { return None; }
                let mut r = RECT::default();
                let bounds: unsafe extern "system" fn(*mut c_void, u32, *mut RECT) -> HRESULT = std::mem::transmute(vt(an, 3));
                if bounds(an, 1, &mut r) < 0 { release(an); return None; }
                let (w, h) = ((r.right - r.left).max(0) as u32, (r.bottom - r.top).max(0) as u32);
                if w == 0 || h == 0 { release(an); return Some((0, 0, 0, 0, Vec::new())); }
                let mut buf = vec![0u8; (w * h * 3) as usize];
                let tex: unsafe extern "system" fn(*mut c_void, u32, *const RECT, *mut u8, u32) -> HRESULT = std::mem::transmute(vt(an, 4));
                let hr = tex(an, 1, &r, buf.as_mut_ptr(), buf.len() as u32);
                release(an);
                if hr < 0 { return None; }
                let a8 = buf.chunks_exact(3).map(|c| ((c[0] as u32 + c[1] as u32 + c[2] as u32 + 1) / 3) as u8).collect();
                Some((r.left, r.top, w, h, a8))
            }
        }
    }
}
#[cfg(not(windows))]
mod imp {
    pub struct Dw;
    pub struct DwFace;
    impl Dw {
        pub fn new() -> Option<Dw> { None }
        pub fn face(&self, _: &str, _: u32) -> Option<DwFace> { None }
        pub fn glyph_count(&self, _: &DwFace) -> u16 { 0 }
        pub fn glyph_alpha(&self, _: &DwFace, _: u16, _: f32, _: f32) -> Option<(i32, i32, u32, u32, Vec<u8>)> { None }
    }
}
pub use imp::{Dw, DwFace};
