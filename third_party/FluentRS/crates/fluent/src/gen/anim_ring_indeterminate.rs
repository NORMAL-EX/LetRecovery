// 自动生成（tools/lottie2rs.py）—— 请勿手改。
// 来源：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294 : controls/dev/ProgressRing/AnimatedVisuals/ProgressRingIndeterminate.cpp（MIT 许可，LottieGen 生成的 AnimatedVisual）
// //       LottieGen version: | //       LottieGen source:
#![allow(clippy::all)]
use crate::lottie::*;
pub static PROGRESS_RING_INDETERMINATE: AnimatedVisual = AnimatedVisual {
    size: [80.0, 80.0], duration_ticks: 20000000, root: &[0],
    markers: &[],
    easings: &[
        Easing::StepThenHold, // StepThenHoldEasingFunction @L347
        Easing::HoldThenStep, // HoldThenStepEasingFunction @L335
        Easing::Bezier([0.166999996, 0.166999996, 0.833000004, 0.833000004]), // CubicBezierEasingFunction_0 @L258
    ],
    anims: &[
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.5, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 1.0, v: [0.5, 0.0, 0.0], e: Some(2), x: None }] }, // TrimStartScalarAnimation_0_to_0p5 @L314
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.5, v: [1.0, 0.0, 0.0], e: Some(1), x: None }] }, // Opacity0ScalarAnimation_0_to_1 @L271
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [9.99999975e-05, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.5, v: [0.5, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_0p5 @L302
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [1.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.5, v: [0.0, 0.0, 0.0], e: Some(1), x: None }] }, // Opacity0ScalarAnimation_1_to_0 @L279
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.5, v: [450.0, 0.0, 0.0], e: Some(2), x: None }, K { p: 1.0, v: [900.0, 0.0, 0.0], e: Some(2), x: None }] }, // RotationAngleInDegreesScalarAnimation_0_to_900 @L289
    ],
    exprs: &[
    ],
    paths: &[
        &[Fig { start: [0.0, -7.0], closed: true, segs: &[Seg::Cubic([3.8659932485999997, -7.0, 7.0, -3.8659932485999997, 7.0, 0.0]), Seg::Cubic([7.0, 3.8659932485999997, 3.8659932485999997, 7.0, 0.0, 7.0]), Seg::Cubic([-3.8659932485999997, 7.0, -7.0, 3.8659932485999997, -7.0, 0.0]), Seg::Cubic([-7.0, -3.8659932485999997, -3.8659932485999997, -7.0, 0.0, -7.0])] }], // Ellipse_7_0 @L175
        &[Fig { start: [0.0, -7.0], closed: true, segs: &[Seg::Cubic([3.8659932485999997, -7.0, 7.0, -3.8659932485999997, 7.0, 0.0]), Seg::Cubic([7.0, 3.8659932485999997, 3.8659932485999997, 7.0, 0.0, 7.0]), Seg::Cubic([-3.8659932485999997, 7.0, -7.0, 3.8659932485999997, -7.0, 0.0]), Seg::Cubic([-7.0, -3.8659932485999997, -3.8659932485999997, -7.0, 0.0, -7.0])] }], // Ellipse_7_1 @L186
        &[Fig { start: [0.0, -7.0], closed: true, segs: &[Seg::Cubic([3.8659932485999997, -7.0, 7.0, -3.8659932485999997, 7.0, 0.0]), Seg::Cubic([7.0, 3.8659932485999997, 3.8659932485999997, 7.0, 0.0, 7.0]), Seg::Cubic([-3.8659932485999997, 7.0, -7.0, 3.8659932485999997, -7.0, 0.0]), Seg::Cubic([-7.0, -3.8659932485999997, -3.8659932485999997, -7.0, 0.0, -7.0])] }], // Ellipse_7_2 @L199
    ],
    geoms: &[
        Geom { path: 0, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // Ellipse_7_0 @L175
        Geom { path: 1, trim_start: P::A(0), trim_end: P::S(0.5), trim_offset: P::S(0.0) }, // Ellipse_7_1 @L186
        Geom { path: 2, trim_start: P::S(0.0), trim_end: P::A(2), trim_offset: P::S(0.0) }, // Ellipse_7_2 @L199
    ],
    conts: &[
        Cont { matrix: [5.0, 0.0, 0.0, 5.0, 40.0, 40.0], xf: Some(SpriteXf { scale: [1.0, 1.0], scale_anim: [None, None], scale_vec: None, rot: P::A(4), offset: [0.0, 0.0], offset_anim: None, center: [0.0, 0.0] }), parent: None }, // ContainerShape @L158
    ],
    sprites: &[
        Sprite { geom: 0, matrix: [5.0, 0.0, 0.0, 5.0, 40.0, 40.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: None, bg: true, opacity: P::S(1.0) }, // SpriteShape_0 @L209
        Sprite { geom: 1, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Miter, miter: 1.0, xf: None, parent: Some(0), bg: false, opacity: P::A(1) }, // SpriteShape_1 @L222
        Sprite { geom: 2, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: true, fill: false, thickness: 1.5, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Miter, miter: 1.0, xf: None, parent: Some(0), bg: false, opacity: P::A(3) }, // SpriteShape_2 @L236
    ],
    visuals: &[
        Vis { shape: true, size: [80.0, 80.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[0, 1, 2] }, // ShapeVisual_0 @L323
    ],
};
