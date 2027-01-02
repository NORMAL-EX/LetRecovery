// 自动生成（tools/lottie2rs.py）—— 请勿手改。
// 来源：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294 : controls/dev/AnimatedIcon/AnimatedVisuals/AnimatedChevronDownSmallVisualSource.cpp（MIT 许可，LottieGen 生成的 AnimatedVisual）
// //       LottieGen version: | //           LottieGen -Language Cppwinrt -WinUIVersion 2.4 -InputFile AnimatedChevronDownSmallVisualSource.json | //       Input file: | //           AnimatedChevronDownSmallVisualSource.json (10093 bytes created 9:26-07:00 Jun 8 2021) | //       LottieGen source:
#![allow(clippy::all)]
use crate::lottie::*;
pub static CHEVRON_DOWN_SMALL: AnimatedVisual = AnimatedVisual {
    size: [48.0, 48.0], duration_ticks: 4833333, root: &[0, 2],
    markers: &[("NormalToPointerOver_Start", 0.0), ("NormalToPointerOver_End", 0.0), ("NormalToPressed_Start", 0.0), ("NormalToPressed_End", 0.312068965517241), ("PointerOverToNormal_Start", 0.0), ("PointerOverToNormal_End", 0.0), ("PointerOverToPressed_Start", 0.0), ("PointerOverToPressed_End", 0.312068965517241), ("PressedToNormal_Start", 0.346551724137931), ("PressedToNormal_End", 0.967241379310345), ("PressedToPointerOver_Start", 0.346551724137931), ("PressedToPointerOver_End", 0.967241379310345)],
    easings: &[
        Easing::HoldThenStep, // HoldThenStepEasingFunction @L313
        Easing::Bezier([0.166999996, 0.166999996, 0.0, 1.0]), // InlineCubicBezierEasingFunction_L324_17 @L324
        Easing::Bezier([0.550000012, 0.0, 0.75, 1.0]), // InlineCubicBezierEasingFunction_L324_18 @L324
        Easing::Bezier([0.349999994, 0.0, 0.0, 1.0]), // InlineCubicBezierEasingFunction_L324_19 @L324
        Easing::Bezier([0.166999996, 0.166999996, 0.833000004, 0.833000004]), // InlineCubicBezierEasingFunction_L341_20 @L341
        Easing::Bezier([0.166999996, 0.166999996, 0.649999976, 1.0]), // InlineCubicBezierEasingFunction_L341_21 @L341
    ],
    anims: &[
        Anim { kind: AK::Vector2, keys: &[K { p: 0.0, v: [24.0, 24.0, 0.0], e: Some(0), x: None }, K { p: 0.344827592, v: [24.0, 31.5, 0.0], e: Some(1), x: None }, K { p: 0.517241359, v: [24.0, 21.0, 0.0], e: Some(2), x: None }, K { p: 1.0, v: [24.0, 24.0, 0.0], e: Some(3), x: None }] }, // OffsetVector2Animation_0 @L324
        Anim { kind: AK::Boolean, keys: &[K { p: 0.344827592, v: [1.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_0 @L156
        Anim { kind: AK::Vector2, keys: &[K { p: 0.0, v: [24.0, 24.0, 0.0], e: Some(4), x: None }, K { p: 0.310344815, v: [24.0, 31.5, 0.0], e: Some(5), x: None }] }, // OffsetVector2Animation_1 @L341
        Anim { kind: AK::Boolean, keys: &[K { p: 0.344827592, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_1 @L164
    ],
    exprs: &[
    ],
    paths: &[
        &[Fig { start: [-3.85400009, -2.10400009], closed: true, segs: &[Seg::Cubic([-3.65899992, -2.29900002, -3.34100008, -2.29900002, -3.14599991, -2.10400009]), Seg::Line([0.0, 1.04299998]), Seg::Line([3.14599991, -2.10400009]), Seg::Cubic([3.34100008, -2.29900002, 3.65899992, -2.29900002, 3.85400009, -2.10400009]), Seg::Cubic([4.04899979, -1.90900004, 4.04899979, -1.59099996, 3.85400009, -1.39600003]), Seg::Line([0.354000002, 2.10400009]), Seg::Cubic([0.158999994, 2.29900002, -0.158999994, 2.29900002, -0.354000002, 2.10400009]), Seg::Line([-3.85400009, -1.39600003]), Seg::Cubic([-4.04899979, -1.59099996, -4.04899979, -1.90900004, -3.85400009, -2.10400009])] }], // Geometry @L171
    ],
    geoms: &[
        Geom { path: 0, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry @L202
    ],
    conts: &[
    ],
    sprites: &[
        Sprite { geom: 0, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: Some(SpriteXf { scale: [4.0, 4.0], scale_anim: [None, None], scale_vec: None, rot: P::S(0.0), offset: [0.0, 0.0], offset_anim: Some(0), center: [0.0, 0.0] }), parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_0 @L210
        Sprite { geom: 0, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: Some(SpriteXf { scale: [4.0, 4.0], scale_anim: [None, None], scale_vec: None, rot: P::S(0.0), offset: [0.0, 0.0], offset_anim: Some(2), center: [0.0, 0.0] }), parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_1 @L222
    ],
    visuals: &[
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: false, visible_anim: Some(1), opacity: 1.0, opacity_anim: None, children: &[1], sprites: &[] }, // ContainerVisual_0 @L232
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[0] }, // ShapeVisual_0 @L289
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: Some(3), opacity: 1.0, opacity_anim: None, children: &[3], sprites: &[] }, // ContainerVisual_1 @L247
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[1] }, // ShapeVisual_1 @L300
    ],
};
