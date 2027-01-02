// 自动生成（tools/lottie2rs.py）—— 请勿手改。
// 来源：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294 : controls/dev/ProgressRing/AnimatedVisuals/ProgressRingDeterminate.cpp（MIT 许可，LottieGen 生成的 AnimatedVisual）
// //       LottieGen version: | //           LottieGen -GenerateDependencyObject -Language Cppwinrt -InputFile ProgressRingDeterminate.json | //       Input file: | //           ProgressRingDeterminate.json (2627 bytes created 14:08-07:00 Feb 7 2022) | //       LottieGen source:
#![allow(clippy::all)]
use crate::lottie::*;
pub static PROGRESS_RING_DETERMINATE: AnimatedVisual = AnimatedVisual {
    size: [32.0, 32.0], duration_ticks: 20000000, root: &[0],
    markers: &[],
    easings: &[
        Easing::StepThenHold, // StepThenHoldEasingFunction @L306
        Easing::HoldThenStep, // HoldThenStepEasingFunction @L294
        Easing::Bezier([0.166999996, 0.166999996, 0.833000004, 0.833000004]), // CubicBezierEasingFunction_0 @L252
    ],
    anims: &[
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [9.99999975e-05, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.00833333377, v: [9.99999975e-05, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.25, v: [0.25, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.5, v: [0.5, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.75, v: [0.75, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.983333349, v: [0.96666666, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.991666675, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1 @L269
        Anim { kind: AK::Vector2, keys: &[K { p: 0.00833333377, v: [1.0, 1.0, 0.0], e: Some(1), x: None }] }, // ShapeVisibilityAnimation @L315
    ],
    exprs: &[
    ],
    paths: &[
        &[Fig { start: [0.0, -8.0], closed: true, segs: &[Seg::Cubic([4.4182779984, -8.0, 8.0, -4.4182779984, 8.0, 0.0]), Seg::Cubic([8.0, 4.4182779984, 4.4182779984, 8.0, 0.0, 8.0]), Seg::Cubic([-4.4182779984, 8.0, -8.0, 4.4182779984, -8.0, 0.0]), Seg::Cubic([-8.0, -4.4182779984, -4.4182779984, -8.0, 0.0, -8.0])] }], // Ellipse_7_0 @L168
        &[Fig { start: [0.0, -8.0], closed: true, segs: &[Seg::Cubic([4.4182779984, -8.0, 8.0, -4.4182779984, 8.0, 0.0]), Seg::Cubic([8.0, 4.4182779984, 4.4182779984, 8.0, 0.0, 8.0]), Seg::Cubic([-4.4182779984, 8.0, -8.0, 4.4182779984, -8.0, 0.0]), Seg::Cubic([-8.0, -4.4182779984, -4.4182779984, -8.0, 0.0, -8.0])] }], // Ellipse_7_1 @L179
        &[Fig { start: [0.0, -8.0], closed: true, segs: &[Seg::Cubic([4.4182779984, -8.0, 8.0, -4.4182779984, 8.0, 0.0]), Seg::Cubic([8.0, 4.4182779984, 4.4182779984, 8.0, 0.0, 8.0]), Seg::Cubic([-4.4182779984, 8.0, -8.0, 4.4182779984, -8.0, 0.0]), Seg::Cubic([-8.0, -4.4182779984, -4.4182779984, -8.0, 0.0, -8.0])] }], // Ellipse_7_2 @L191
    ],
    geoms: &[
        Geom { path: 0, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // Ellipse_7_0 @L168
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::S(0.5), trim_offset: P::S(0.0) }, // Ellipse_7_1 @L179
        Geom { path: 2, trim_start: P::S(0.0), trim_end: P::A(0), trim_offset: P::S(0.0) }, // Ellipse_7_2 @L191
    ],
    conts: &[
        Cont { matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], xf: Some(SpriteXf { scale: [0.0, 0.0], scale_anim: [None, None], scale_vec: Some(1), rot: P::S(0.0), offset: [0.0, 0.0], offset_anim: None, center: [0.0, 0.0] }), parent: None }, // ContainerShape @L152
    ],
    sprites: &[
        Sprite { geom: 0, matrix: [1.76999998, 0.0, 0.0, 1.76999998, 16.0, 16.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: None, bg: true, opacity: P::S(1.0) }, // SpriteShape_0 @L201
        Sprite { geom: 1, matrix: [1.76999998, 0.0, 0.0, 1.76999998, 16.0, 16.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Miter, miter: 1.0, xf: None, parent: Some(0), bg: false, opacity: P::S(0.0) }, // SpriteShape_1 @L214
        Sprite { geom: 2, matrix: [1.76999998, 0.0, 0.0, 1.76999998, 16.0, 16.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Miter, miter: 1.0, xf: None, parent: Some(0), bg: false, opacity: P::S(1.0) }, // SpriteShape_2 @L229
    ],
    visuals: &[
        Vis { shape: true, size: [32.0, 32.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[0, 1, 2] }, // ShapeVisual_0 @L282
    ],
};
