//! 布局取整、输入事件、宿主回调、系统焦点视觉。
use crate::canvas::Canvas;
use crate::geom::{paint_border, BorderSpec, Rect};
use crate::res::Res;
use crate::text::Fonts;

pub struct Ctx<'a> { pub res: &'a Res, pub fonts: &'a Fonts, pub scale: f32, pub now: f64, pub anim: bool, pub blink_ms: u32 }

/// CUIElement::LayoutRound = XcpRound(v×scale)/scale（uielement.cpp:4886-4920）。
pub fn lr(v: f32, s: f32) -> f32 { (v * s).round() / s }
/// TextBlock 期望尺寸 = Ceiling(v×scale)/scale（TextBlock.cpp:1730-1737）；减去极小量以免浮点误差多进一像素。
pub fn lr_ceil(v: f32, s: f32) -> f32 { (v * s - 1e-3).ceil().max(0.0) / s }
/// CBorder::GetLayoutRoundedThickness（Border.cpp:392）。
pub fn lr_thick(t: [f32; 4], s: f32) -> [f32; 4] { [lr(t[0], s), lr(t[1], s), lr(t[2], s), lr(t[3], s)] }

#[derive(Clone, Debug)]
/// Wheel(x, y, 格数（向前为正）, 横向)
pub enum Input { Move(f32, f32), Down(f32, f32, u32), Up(f32, f32), Leave, Wheel(f32, f32, f32, bool),
    /// 输入法组字中：(组字串, 每个字符的 IMM 组字属性, 组字串内光标的字符序号)；空串 = 组字结束
    ImeComp(String, Vec<u8>, usize), Key { vk: u32, down: bool, shift: bool, ctrl: bool }, Char(char), Ime(String), Blur }

pub struct Host { pub clip_get: Box<dyn Fn() -> Option<String>>, pub clip_set: Box<dyn Fn(&str)> }
impl Host { pub fn none() -> Host { Host { clip_get: Box::new(|| None), clip_set: Box::new(|_| {}) } } }

/// FocusVisualPrimaryThickness / SecondaryThickness：FocusRectManager.cpp:383-384 高可见焦点框配置值。
pub const FOCUS_PRIMARY: f32 = 2.0;
pub const FOCUS_SECONDARY: f32 = 1.0;
/// AdjustCornerRadius（FocusRectManager.cpp:68-88）。
pub fn adjust_corner(cr: &mut [f32; 4], a: [f32; 4]) {
    let f = |r: f32, d: f32| if r != 0.0 { (r - d * 0.5).max(0.0) } else { 0.0 };
    cr[0] = f(cr[0], a[1] + a[0]);
    cr[1] = f(cr[1], a[1] + a[2]);
    cr[2] = f(cr[2], a[3] + a[2]);
    cr[3] = f(cr[3], a[3] + a[0]);
}
/// 系统焦点视觉：外框 = 控件边界按 FocusVisualMargin 收缩（负值即外扩）；外圈主色 2、内圈次色 1（ConfigureFocusElement，L430-487）。
pub fn paint_focus(cv: &mut Canvas, cx: &Ctx, bounds: Rect, margin: [f32; 4], corner: [f32; 4]) {
    let s = cx.scale;
    let o = bounds.deflate(margin);
    let outer = Rect::new(lr(o.x, s), lr(o.y, s), lr(o.w, s), lr(o.h, s));
    let mut cr = corner;
    adjust_corner(&mut cr, margin);
    let prim = [FOCUS_PRIMARY; 4];
    let pb = cx.res.brush("SystemControlFocusVisualPrimaryBrush");
    let sb = cx.res.brush("SystemControlFocusVisualSecondaryBrush");
    paint_border(cv, &BorderSpec { rect: outer, thickness: lr_thick(prim, s), corner: cr, background: None, border: pb.as_ref(), bg_outer: false });
    let inner = outer.deflate(prim);
    let mut cr2 = cr;
    adjust_corner(&mut cr2, prim);
    paint_border(cv, &BorderSpec { rect: inner, thickness: lr_thick([FOCUS_SECONDARY; 4], s), corner: cr2, background: None, border: sb.as_ref(), bg_outer: false });
}
