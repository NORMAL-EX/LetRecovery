// 自动生成（tools/lottie2rs.py）—— 请勿手改。
// 来源：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294 : controls/dev/AnimatedIcon/AnimatedVisuals/AnimatedAcceptVisualSource.cpp（MIT 许可，LottieGen 生成的 AnimatedVisual）
// //       LottieGen version: | //           LottieGen -Language Cppwinrt -WinUIVersion 2.4 -InputFile AnimatedAcceptVisualSource.json | //       Input file: | //           AnimatedAcceptVisualSource.json (22496 bytes created 11:36-07:00 May 14 2021) | //       LottieGen source:
#![allow(clippy::all)]
use crate::lottie::*;
pub static ACCEPT: AnimatedVisual = AnimatedVisual {
    size: [48.0, 48.0], duration_ticks: 26666666, root: &[0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48, 51, 54],
    markers: &[("NormalOnToNormalOff_Start", 0.0), ("NormalOnToNormalOff_End", 0.0253125), ("NormalOnToPointerOverOn_Start", 0.0315625), ("NormalOnToPointerOverOn_End", 0.0565625), ("NormalOnToPressedOn_Start", 0.0628125), ("NormalOnToPressedOn_End", 0.0878125), ("NormalOffToNormalOn_Start", 0.0940625), ("NormalOffToNormalOn_End", 0.2128125), ("NormalOffToPointerOverOff_Start", 0.2190625), ("NormalOffToPointerOverOff_End", 0.2440625), ("NormalOffToPressedOff_Start", 0.2503125), ("NormalOffToPressedOff_End", 0.2753125), ("PointerOverOnToPointerOverOff_Start", 0.2815625), ("PointerOverOnToPointerOverOff_End", 0.3065625), ("PointerOverOnToNormalOn_Start", 0.3128125), ("PointerOverOnToNormalOn_End", 0.3378125), ("PointerOverOnToPressedOn_Start", 0.3440625), ("PointerOverOnToPressedOn_End", 0.3690625), ("PointerOverOffToPointerOverOn_Start", 0.3753125), ("PointerOverOffToPointerOverOn_End", 0.4940625), ("PointerOverOffToNormalOff_Start", 0.5003125), ("PointerOverOffToNormalOff_End", 0.5253125), ("PointerOverOffToPressedOff_Start", 0.5315625), ("PointerOverOffToPressedOff_End", 0.5565625), ("PressedOnToPressedOff_Start", 0.5628125), ("PressedOnToPressedOff_End", 0.5878125), ("PressedOnToPointerOverOff_Start", 0.5940625), ("PressedOnToPointerOverOff_End", 0.6190625), ("PressedOnToNormalOff_Start", 0.6253125), ("PressedOnToNormalOff_End", 0.6503125), ("PressedOffToPressedOn_Start", 0.6565625), ("PressedOffToPressedOn_End", 0.7128125), ("PressedOffToPointerOverOn_Start", 0.7190625), ("PressedOffToPointerOverOn_End", 0.8378125), ("PressedOffToNormalOn_Start", 0.8440625), ("PressedOffToNormalOn_End", 0.9628125), ("NormalIndeterminate", 0.9690625), ("PointerOverIndeterminate", 0.9815625), ("PressedIndeterminate", 0.9940625)],
    easings: &[
        Easing::StepThenHold, // StepThenHoldEasingFunction @L1813
        Easing::HoldThenStep, // HoldThenStepEasingFunction @L1806
        Easing::Bezier([0.550000012, 0.0, 0.0, 1.0]), // CubicBezierEasingFunction_0 @L1441
        Easing::Bezier([0.166999996, 0.166999996, 0.833000004, 0.833000004]), // CubicBezierEasingFunction_1 @L1446
    ],
    anims: &[
        Anim { kind: AK::Boolean, keys: &[K { p: 0.96875, v: [1.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_00 @L169
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.84375, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.962499976, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1_0 @L1469
        Anim { kind: AK::Boolean, keys: &[K { p: 0.84375, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.96875, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_01 @L177
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.71875, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.837499976, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1_1 @L1486
        Anim { kind: AK::Boolean, keys: &[K { p: 0.71875, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.84375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_02 @L187
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.65625, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.712499976, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1_2 @L1502
        Anim { kind: AK::Boolean, keys: &[K { p: 0.65625, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.71875, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_03 @L197
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.625, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.649999976, v: [1.0, 0.0, 0.0], e: Some(3), x: None }] }, // TrimStartScalarAnimation_0_to_1_0 @L1551
        Anim { kind: AK::Boolean, keys: &[K { p: 0.625, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.65625, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_04 @L207
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.59375, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.618749976, v: [1.0, 0.0, 0.0], e: Some(3), x: None }] }, // TrimStartScalarAnimation_0_to_1_1 @L1568
        Anim { kind: AK::Boolean, keys: &[K { p: 0.59375, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.625, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_05 @L217
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.5625, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.587499976, v: [1.0, 0.0, 0.0], e: Some(3), x: None }] }, // TrimStartScalarAnimation_0_to_1_2 @L1584
        Anim { kind: AK::Boolean, keys: &[K { p: 0.5625, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.59375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_06 @L227
        Anim { kind: AK::Boolean, keys: &[K { p: 0.53125, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.5625, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_07 @L237
        Anim { kind: AK::Boolean, keys: &[K { p: 0.5, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.53125, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_08 @L247
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.375, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.493750006, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1_3 @L1519
        Anim { kind: AK::Boolean, keys: &[K { p: 0.375, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.5, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_09 @L257
        Anim { kind: AK::Boolean, keys: &[K { p: 0.34375, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_10 @L267
        Anim { kind: AK::Boolean, keys: &[K { p: 0.3125, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.34375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_11 @L277
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.28125, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.306250006, v: [1.0, 0.0, 0.0], e: Some(3), x: None }] }, // TrimStartScalarAnimation_0_to_1_3 @L1601
        Anim { kind: AK::Boolean, keys: &[K { p: 0.28125, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.3125, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_12 @L287
        Anim { kind: AK::Boolean, keys: &[K { p: 0.25, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.28125, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_13 @L297
        Anim { kind: AK::Boolean, keys: &[K { p: 0.21875, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.25, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_14 @L307
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(0), x: None }, K { p: 0.09375, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.212500006, v: [1.0, 0.0, 0.0], e: Some(2), x: None }] }, // TrimEndScalarAnimation_0_to_1_4 @L1535
        Anim { kind: AK::Boolean, keys: &[K { p: 0.09375, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.21875, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_15 @L317
        Anim { kind: AK::Boolean, keys: &[K { p: 0.0625, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.09375, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_16 @L327
        Anim { kind: AK::Boolean, keys: &[K { p: 0.03125, v: [1.0, 0.0, 0.0], e: None, x: None }, K { p: 0.0625, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_17 @L337
        Anim { kind: AK::Scalar, keys: &[K { p: 0.0, v: [0.0, 0.0, 0.0], e: Some(1), x: None }, K { p: 0.0250000004, v: [1.0, 0.0, 0.0], e: Some(3), x: None }] }, // TrimStartScalarAnimation_0_to_1_4 @L1617
        Anim { kind: AK::Boolean, keys: &[K { p: 0.03125, v: [0.0, 0.0, 0.0], e: None, x: None }] }, // IsVisibleBooleanAnimation_18 @L347
    ],
    exprs: &[
    ],
    paths: &[
        &[Fig { start: [-11.75, -0.125], closed: false, segs: &[Seg::Line([11.875, -0.125])] }], // Geometry_0 @L358
        &[Fig { start: [-15.1719999, 0.0160000008], closed: false, segs: &[Seg::Line([-5.0, 10.1879997]), Seg::Line([15.3369999, -10.3369999])] }], // Geometry_1 @L372
        &[Fig { start: [-15.1719999, 0.0160000008], closed: false, segs: &[Seg::Line([-5.0, 10.1879997]), Seg::Line([15.3369999, -10.2810001])] }], // Geometry_2 @L392
    ],
    geoms: &[
        Geom { path: 0, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_00 @L425
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::A(1), trim_offset: P::S(0.0) }, // PathGeometry_01 @L434
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::A(3), trim_offset: P::S(0.0) }, // PathGeometry_02 @L445
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::A(5), trim_offset: P::S(0.0) }, // PathGeometry_03 @L456
        Geom { path: 1, trim_start: P::A(7), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_04 @L467
        Geom { path: 1, trim_start: P::A(9), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_05 @L478
        Geom { path: 1, trim_start: P::A(11), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_06 @L489
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::A(15), trim_offset: P::S(0.0) }, // PathGeometry_07 @L501
        Geom { path: 2, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_08 @L512
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_09 @L517
        Geom { path: 1, trim_start: P::A(19), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_10 @L527
        Geom { path: 1, trim_start: P::S(0.0), trim_end: P::A(23), trim_offset: P::S(0.0) }, // PathGeometry_11 @L538
        Geom { path: 1, trim_start: P::A(27), trim_end: P::S(1.0), trim_offset: P::S(0.0) }, // PathGeometry_12 @L549
    ],
    conts: &[
    ],
    sprites: &[
        Sprite { geom: 0, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 24.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Miter, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_00 @L560
        Sprite { geom: 1, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_01 @L577
        Sprite { geom: 2, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_02 @L595
        Sprite { geom: 3, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_03 @L613
        Sprite { geom: 4, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_04 @L631
        Sprite { geom: 5, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_05 @L649
        Sprite { geom: 6, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_06 @L667
        Sprite { geom: 7, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_07 @L686
        Sprite { geom: 8, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_08 @L704
        Sprite { geom: 9, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_09 @L722
        Sprite { geom: 10, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_10 @L741
        Sprite { geom: 11, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_11 @L759
        Sprite { geom: 9, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_12 @L777
        Sprite { geom: 9, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_13 @L795
        Sprite { geom: 12, matrix: [0.699999988, 0.0, 0.0, 0.699999988, 24.0, 23.0], stroke: true, fill: false, thickness: 4.0, start_cap: Cap::Round, end_cap: Cap::Round, join: Join::Round, miter: 2.0, xf: None, parent: None, bg: false, opacity: P::S(1.0) }, // SpriteShape_14 @L813
    ],
    visuals: &[
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(0), opacity: 1.0, opacity_anim: None, children: &[1], sprites: &[] }, // ContainerVisual_00 @L828
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[2], sprites: &[] }, // ContainerVisual_01 @L842
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[0] }, // ShapeVisual_00 @L1629
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(2), opacity: 1.0, opacity_anim: None, children: &[4], sprites: &[] }, // ContainerVisual_02 @L855
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[5], sprites: &[] }, // ContainerVisual_03 @L870
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[1] }, // ShapeVisual_01 @L1641
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(4), opacity: 1.0, opacity_anim: None, children: &[7], sprites: &[] }, // ContainerVisual_04 @L883
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[8], sprites: &[] }, // ContainerVisual_05 @L898
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[2] }, // ShapeVisual_02 @L1653
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(6), opacity: 1.0, opacity_anim: None, children: &[10], sprites: &[] }, // ContainerVisual_06 @L911
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[11], sprites: &[] }, // ContainerVisual_07 @L926
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[3] }, // ShapeVisual_03 @L1665
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(8), opacity: 1.0, opacity_anim: None, children: &[13], sprites: &[] }, // ContainerVisual_08 @L939
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[14], sprites: &[] }, // ContainerVisual_09 @L954
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[4] }, // ShapeVisual_04 @L1677
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(10), opacity: 1.0, opacity_anim: None, children: &[16], sprites: &[] }, // ContainerVisual_10 @L967
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[17], sprites: &[] }, // ContainerVisual_11 @L982
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[5] }, // ShapeVisual_05 @L1689
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(12), opacity: 1.0, opacity_anim: None, children: &[19], sprites: &[] }, // ContainerVisual_12 @L995
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[20], sprites: &[] }, // ContainerVisual_13 @L1010
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[6] }, // ShapeVisual_06 @L1701
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(13), opacity: 1.0, opacity_anim: None, children: &[22], sprites: &[] }, // ContainerVisual_14 @L1023
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[23], sprites: &[] }, // ContainerVisual_15 @L1038
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[] }, // ContainerVisual_16 @L1051
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(14), opacity: 1.0, opacity_anim: None, children: &[25], sprites: &[] }, // ContainerVisual_17 @L1060
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[26], sprites: &[] }, // ContainerVisual_18 @L1075
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[] }, // ContainerVisual_19 @L1088
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(16), opacity: 1.0, opacity_anim: None, children: &[28], sprites: &[] }, // ContainerVisual_20 @L1097
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[29], sprites: &[] }, // ContainerVisual_21 @L1112
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[7] }, // ShapeVisual_07 @L1713
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(17), opacity: 1.0, opacity_anim: None, children: &[31], sprites: &[] }, // ContainerVisual_22 @L1125
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[32], sprites: &[] }, // ContainerVisual_23 @L1140
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[8] }, // ShapeVisual_08 @L1725
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(18), opacity: 1.0, opacity_anim: None, children: &[34], sprites: &[] }, // ContainerVisual_24 @L1153
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[35], sprites: &[] }, // ContainerVisual_25 @L1168
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[9] }, // ShapeVisual_09 @L1737
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(20), opacity: 1.0, opacity_anim: None, children: &[37], sprites: &[] }, // ContainerVisual_26 @L1181
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[38], sprites: &[] }, // ContainerVisual_27 @L1196
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[10] }, // ShapeVisual_10 @L1749
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(21), opacity: 1.0, opacity_anim: None, children: &[40], sprites: &[] }, // ContainerVisual_28 @L1209
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[41], sprites: &[] }, // ContainerVisual_29 @L1224
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[] }, // ContainerVisual_30 @L1237
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(22), opacity: 1.0, opacity_anim: None, children: &[43], sprites: &[] }, // ContainerVisual_31 @L1246
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[44], sprites: &[] }, // ContainerVisual_32 @L1261
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[] }, // ContainerVisual_33 @L1274
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(24), opacity: 1.0, opacity_anim: None, children: &[46], sprites: &[] }, // ContainerVisual_34 @L1283
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[47], sprites: &[] }, // ContainerVisual_35 @L1298
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[11] }, // ShapeVisual_11 @L1761
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(25), opacity: 1.0, opacity_anim: None, children: &[49], sprites: &[] }, // ContainerVisual_36 @L1311
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[50], sprites: &[] }, // ContainerVisual_37 @L1326
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[12] }, // ShapeVisual_12 @L1773
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: false, visible_anim: Some(26), opacity: 1.0, opacity_anim: None, children: &[52], sprites: &[] }, // ContainerVisual_38 @L1339
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[53], sprites: &[] }, // ContainerVisual_39 @L1354
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[13] }, // ShapeVisual_13 @L1785
        Vis { shape: false, size: [0.0, 0.0], clip: false, matrix: [1.04999995, 0.0, 0.0, 1.04999995, 24.0, 24.0], visible: true, visible_anim: Some(28), opacity: 1.0, opacity_anim: None, children: &[55], sprites: &[] }, // ContainerVisual_40 @L1367
        Vis { shape: false, size: [48.0, 48.0], clip: true, matrix: [1.0, 0.0, 0.0, 1.0, -24.0, -24.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[56], sprites: &[] }, // ContainerVisual_41 @L1381
        Vis { shape: true, size: [48.0, 48.0], clip: false, matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], visible: true, visible_anim: None, opacity: 1.0, opacity_anim: None, children: &[], sprites: &[14] }, // ShapeVisual_14 @L1797
    ],
};
