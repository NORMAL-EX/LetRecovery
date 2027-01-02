// 自动生成（tools/lottie2rs.py）—— 请勿手改。
// 来源：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294 : controls/dev/AnimatedIcon/AnimatedVisuals/AnimatedBackVisualSource.cpp（MIT 许可，LottieGen 生成的 AnimatedVisual）
// //       LottieGen version: | //           LottieGen -Language Cppwinrt -WinUIVersion 2.4 -InputFile AnimatedBackVisualSource.json | //       Input file: | //           AnimatedBackVisualSource.json (21751 bytes created 23:37-07:00 Oct 5 2021) | //       LottieGen source:
#![allow(clippy::all)]
use crate::lottie::*;
pub static BACK: AnimatedVisual = AnimatedVisual {
    size: [48.0, 48.0], duration_ticks: 13333333, root: &[0, 2],
    markers: &[("NormalToPointerOver_Start", 0.0), ("NormalToPointerOver_End", 0.113125), ("NormalToPressed_Start", 0.125625), ("NormalToPressed_End", 0.238125), ("PointerOverToNormal_Start", 0.250625), ("PointerOverToNormal_End", 0.363125), ("PointerOverToPressed_Start", 0.375625), ("PointerOverToPressed_End", 0.488125), ("PressedToNormal_Start", 0.500625), ("PressedToNormal_End", 0.738125), ("PressedToPointerOver_Start", 0.750625), ("PressedToPointerOver_End", 0.988125)],
    easings: &[
        Easing::StepThenHold, // StepThenHoldEasingFunction @L646
        Easing::HoldThenStep, // HoldThenStepEasingFunction @L639
        Easing::Bezier([0.166999996, 0.166999996, 0.0, 1.0]), // CubicBezierEasingFunction_0 @L451
        Easing::Bezier([0.550000012, 0.0, 0.75, 1.0]), // CubicBezierEasingFunction_1 @L456
        Easing::Bezier([0.349999994, 0.0, 0.0, 1.0]), // CubicBezierEasingFunction_2 @L461
        Easing::Bezier([0.166999996, 0.0, 0.0, 1.0]), // CubicBezierEasingFunction_3 @L466
        Easing::Bezier([0.850000024, 0.0, 0.75, 1.0]), // CubicBezierEasingFunction_4 @L471
    ],
    anims: &[
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [2.25, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.125, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.237499997, v: [1.62211001, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.375, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.487500012, v: [1.62211001, 0.0, 0.0], e: Some(2), x: None }, K { p: 0.5, v: [1.62211001, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.625, v: [2.26947999, 0.0, 0.0], e: Some(3), x: None }, K { p: 0.737500012, v: [2.25, 0.0, 0.0], e: Some(4), x: None }, K { p: 0.75, v: [1.62211001, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.875, v: [2.26947999, 0.0, 0.0], e: Some(3), x: None }, K { p: 0.987500012, v: [2.25, 0.0, 0.0], e: Some(4), x: None }] }, // ScaleXScalarAnimation_2p25_to_2p25 @L529
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [2.25, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.125, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.237499997, v: [2.25, 0.0, 0.0], e: Some(5), x: None }, K { p: 0.375, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.487500012, v: [2.25, 0.0, 0.0], e: Some(5), x: None }, K { p: 0.5, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.625, v: [2.25, 0.0, 0.0], e: Some(3), x: None }, K { p: 0.737500012, v: [2.25, 0.0, 0.0], e: Some(4), x: None }, K { p: 0.75, v: [2.25, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.875, v: [2.25, 0.0, 0.0], e: Some(3), x: None }, K { p: 0.987500012, v: [2.25, 0.0, 0.0], e: Some(4), x: None }] }, // ScaleYScalarAnimation_2p25_to_2p25 @L565
        Anim { kind: AK::Vector2, keys: &[K { p: 0.0, v: [24.0, 24.0, 0.0], e: Some(0), x: None }, K { p: 0.125, v: [24.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.237499997, v: [24.9379997, 24.0, 0.0], e: Some(2), x: None }, K { p: 0.375, v: [24.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.487500012, v: [24.9379997, 24.0, 0.0], e: Some(2), x: None }, K { p: 0.5, v: [24.9379997, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.625, v: [20.25, 24.0, 0.0], e: Some(3), x: None }, K { p: 0.737499952, v: [0.0, 0.0, 0.0], e: Some(0), x: Some(0) }, K { p: 0.737500012, v: [24.0, 24.0, 0.0], e: Some(0), x: None }, K { p: 0.75, v: [24.9379997, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.875, v: [20.25, 24.0, 0.0], e: Some(3), x: None }, K { p: 0.987499952, v: [0.0, 0.0, 0.0], e: Some(0), x: Some(1) }, K { p: 0.987500012, v: [24.0, 24.0, 0.0], e: Some(0), x: None }] }, // OffsetVector2Animation_0 @L661
        Anim { kind: AK::Vector2, keys: &[K { p: 0.0, v: [24.0, 24.0, 0.0], e: Some(0), x: None }, K { p: 0.125, v: [24.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.237499997, v: [33.0, 24.0, 0.0], e: Some(2), x: None }, K { p: 0.375, v: [24.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.487500012, v: [33.0, 24.0, 0.0], e: Some(2), x: None }, K { p: 0.5, v: [33.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.625, v: [19.9839993, 24.0, 0.0], e: Some(6), x: None }, K { p: 0.737500012, v: [24.0, 24.0, 0.0], e: Some(4), x: None }, K { p: 0.75, v: [33.0, 24.0, 0.0], e: Some(1), x: None }, K { p: 0.875, v: [19.9839993, 24.0, 0.0], e: Some(6), x: None }, K { p: 0.987500012, v: [24.0, 24.0, 0.0], e: Some(4), x: None }] }, // OffsetVector2Animation_1 @L701
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [1.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.125, v: [1.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.25, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.375, v: [1.0, 0.0, 0.0], e: Some(1), x: None }] }, // OpacityScalarAnimation_1_to_1_0 @L493
        Anim { kind: AK::Boolean, keys: &[K { p: 0.125, v: [1.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_0 @L183
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [1.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.125, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.25, v: [1.0, 0.0, 0.0], e: Some(1), x: None }] }, // OpacityScalarAnimation_1_to_1_1 @L509
        Anim { kind: AK::Boolean, keys: &[K { p: 0.375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_1 @L192
        Anim { kind: AK::Scalar, keys: &[K { p: 0.62500006, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.737499952, v: [1.0, 0.0, 0.0], e: Some(4), x: None }, K { p: 0.87500006, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.987499952, v: [1.0, 0.0, 0.0], e: Some(4), x: None }] }, // t0ScalarAnimation_0_to_1 @L592
    ],
    exprs: &[
        Expr { var: 8, pts: [20.25, 24.0, 20.094, 24.0, 23.375, 24.0, 24.0, 24.0] }, // 三次贝塞尔(_.t0) @L661
        Expr { var: 8, pts: [20.25, 24.0, 20.094, 24.0, 23.375, 24.0, 24.0, 24.0] }, // 三次贝塞尔(_.t0) @L661
    ],
    paths: &[
        &[Fig { start: [7.5, 0.499000013], closed: true, segs: &[Seg::Cubic([7.77600002, 0.499000013, 8.0, 0.275000006, 8.0, -0.00100000005]), Seg::Cubic([8.0, -0.27700001, 7.77600002, -0.500999987, 7.5, -0.500999987]), Seg::Line([7.5, 0.499000013])] }], // Geometry_0 @L199
        &[Fig { start: [-5.33400011, 0.495000005], closed: true, segs: &[Seg::Line([7.5, 0.499000013]), Seg::Line([7.5, -0.500999987]), Seg::Line([-5.33099985, -0.504999995]), Seg::Line([-5.33400011, 0.495000005])] }], // Geometry_1 @L216
        &[Fig { start: [-0.837000012, 6.86800003], closed: true, segs: &[Seg::Cubic([-0.633000016, 7.0539999, -0.317000002, 7.03999996, -0.130999997, 6.83599997]), Seg::Cubic([0.0549999997, 6.63199997, 0.0410000011, 6.31500006, -0.163000003, 6.12900019]), Seg::Line([-6.33099985, 0.499000013]), Seg::Line([-5.32800007, 0.488999993]), Seg::Line([-5.32800007, -0.510999978]), Seg::Line([-6.32800007, -0.500999987]), Seg::Line([-0.163000003, -6.12900019]), Seg::Cubic([0.0410000011, -6.31500006, 0.0549999997, -6.63199997, -0.130999997, -6.83599997]), Seg::Cubic([-0.317000002, -7.03999996, -0.633000016, -7.0539999, -0.837000012, -6.86800003]), Seg::Line([-7.75299978, -0.55400002]), Seg::Cubic([-7.89300013, -0.425999999, -7.97300005, -0.257999986, -7.99300003, -0.0850000009]), Seg::Cubic([-7.99800014, -0.0579999983, -8.0, -0.0299999993, -8.0, -0.00100000005]), Seg::Cubic([-8.0, 0.0260000005, -7.99800014, 0.0520000011, -7.99399996, 0.0780000016]), Seg::Cubic([-7.97599983, 0.254000008, -7.89499998, 0.423999995, -7.75299978, 0.55400002]), Seg::Line([-0.837000012, 6.86800003])] }], // Geometry_2 @L234
    ],
    geoms: &[
        Geom { path: 0, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_0 @L290
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_1 @L295
        Geom { path: 2, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_2 @L300
    ],
    conts: &[
        Cont { matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], xf: Some(SpriteXf { scale: [1.0, 1.0], scale_anim: [None, None], scale_vec: None, rot: P::S(0.0), offset: [0.0, 0.0], offset_anim: Some(2), center: [0.0, 0.0] }), parent: None }, // ContainerShape @L278
    ],
    sprites: &[
        Sprite { geom: 0, matrix: [2.25, 0.0, 0.0, 2.25, 0.0, 0.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: Some(0), bg: false, opacity: P::S(1.0) }, // SpriteShape_0 @L313
        Sprite { geom: 1, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: Some(SpriteXf { scale: [1.0, 1.0], scale_anim: [Some(0), Some(1)], scale_vec: None, rot: P::S(0.0), offset: [9.375, -0.00400000019], offset_anim: None, center: [7.5, -0.00300000003] }), parent: Some(0), bg: false, opacity: P::S(1.0) }, // SpriteShape_1 @L329
        Sprite { geom: 2, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: Some(SpriteXf { scale: [2.25, 2.25], scale_anim: [None, None], scale_vec: None, rot: P::S(0.0), offset: [0.0, 0.0], offset_anim: Some(3), center: [0.0, 0.0] }), parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_2 @L347
        Sprite { geom: 0, matrix: [2.25, 0.0, 0.0, 2.25, 24.0, 24.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_3 @L361
        Sprite { geom: 1, matrix: [2.25, 0.0, 0.0, 2.25, 24.0, 23.9997501], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_4 @L374
        Sprite { geom: 2, matrix: [2.25, 0.0, 0.0, 2.25, 24.0, 24.0], stroke: false, fill: true, thickness: 1.0, start_cap: Cap::Flat, end_cap: Cap::Flat, join: Join::Miter, miter: 1.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_5 @L387
    ],
    visuals: &[
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: false, visible_anim: Some(5), opacity: 1.0, opacity_anim: Some(4), children: &[1], sprites: &[] }, // ContainerVisual_0 @L398
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[0, 1, 2] }, // ShapeVisual_0 @L610
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: Some(7), opacity: 1.0, opacity_anim: Some(6), children: &[3], sprites: &[] }, // ContainerVisual_1 @L417
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[3, 4, 5] }, // ShapeVisual_1 @L625
    ],
};
