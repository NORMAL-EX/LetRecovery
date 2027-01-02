// 此文件由 tools/extract_tokens.py 自动生成 —— 请勿手改。
// 唯一依据：microsoft-ui-xaml @ 1ca29b7d1c7ccc527ede3d458315ee70afb5f294
// 每条资源后的注释是解析链（文件:行），即该值的出处。
#![allow(dead_code, clippy::all)]
use crate::res::*;
pub const UPSTREAM_COMMIT: &str = "1ca29b7d1c7ccc527ede3d458315ee70afb5f294";
pub static RES_LIGHT: &[(&str, R)] = &[
    ("AccentAcrylicBackgroundFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Light3), tint_opacity: 0.8, luminosity: Some(0.9), fallback: C::Accent(Acc::Light3), always_fallback: false })), // AcrylicBrush_themeresources.xaml:103
    ("AccentAcrylicBackgroundFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Light3), tint_opacity: 0.8, luminosity: Some(0.9), fallback: C::Accent(Acc::Light3), always_fallback: false })), // AcrylicBrush_themeresources.xaml:101
    ("AccentAcrylicInAppFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Light3), tint_opacity: 0.8, luminosity: Some(0.9), fallback: C::Accent(Acc::Light3), always_fallback: false })), // AcrylicBrush_themeresources.xaml:104
    ("AccentAcrylicInAppFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Light3), tint_opacity: 0.8, luminosity: Some(0.9), fallback: C::Accent(Acc::Light3), always_fallback: false })), // AcrylicBrush_themeresources.xaml:102
    ("AccentButtonBackground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // Button_themeresources.xaml:103 -> Common_themeresources_any.xaml:329
    ("AccentButtonBackgroundDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // Button_themeresources.xaml:106 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("AccentButtonBackgroundPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // Button_themeresources.xaml:104 -> Common_themeresources_any.xaml:330
    ("AccentButtonBackgroundPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // Button_themeresources.xaml:105 -> Common_themeresources_any.xaml:331
    ("AccentButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Button_themeresources.xaml:111 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("AccentButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:114 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AccentButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Button_themeresources.xaml:112 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("AccentButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:113 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AccentButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:107 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("AccentButtonForegroundDisabled", R::Color(C::Lit(0xFFFFFFFF))), // Button_themeresources.xaml:110 -> Common_themeresources_any.xaml:218
    ("AccentButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:108 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("AccentButtonForegroundPressed", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Button_themeresources.xaml:109 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("AccentControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("AccentFillColorDefaultBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // Common_themeresources_any.xaml:329
    ("AccentFillColorDisabled", R::Color(C::Lit(0x37000000))), // Common_themeresources_any.xaml:242
    ("AccentFillColorDisabledBrush", R::Solid(C::Lit(0x37000000), 1.0)), // Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("AccentFillColorSecondaryBrush", R::Solid(C::Accent(Acc::Dark1), 0.9)), // Common_themeresources_any.xaml:330
    ("AccentFillColorSelectedTextBackgroundBrush", R::Solid(C::Accent(Acc::Base), 1.0)), // Common_themeresources_any.xaml:328
    ("AccentFillColorTertiaryBrush", R::Solid(C::Accent(Acc::Dark1), 0.8)), // Common_themeresources_any.xaml:331
    ("AccentTextFillColorDisabled", R::Color(C::Lit(0x5C000000))), // Common_themeresources_any.xaml:214
    ("AccentTextFillColorDisabledBrush", R::Solid(C::Lit(0x5C000000), 1.0)), // Common_themeresources_any.xaml:300 -> Common_themeresources_any.xaml:214
    ("AccentTextFillColorPrimaryBrush", R::Solid(C::Accent(Acc::Dark2), 1.0)), // Common_themeresources_any.xaml:297
    ("AccentTextFillColorSecondaryBrush", R::Solid(C::Accent(Acc::Dark3), 1.0)), // Common_themeresources_any.xaml:298
    ("AccentTextFillColorTertiaryBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // Common_themeresources_any.xaml:299
    ("AcrylicBackgroundFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFF3F3F3), tint_opacity: 0.0, luminosity: Some(0.9), fallback: C::Lit(0xFFEEEEEE), always_fallback: false })), // AcrylicBrush_themeresources.xaml:99
    ("AcrylicBackgroundFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // AcrylicBrush_themeresources.xaml:95
    ("AcrylicBackgroundFillColorDefaultInverseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:97
    ("AcrylicInAppFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFF3F3F3), tint_opacity: 0.0, luminosity: Some(0.9), fallback: C::Lit(0xFFEEEEEE), always_fallback: false })), // AcrylicBrush_themeresources.xaml:100
    ("AcrylicInAppFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // AcrylicBrush_themeresources.xaml:96
    ("AcrylicInAppFillColorDefaultInverseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:98
    ("AppBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:77 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("AppBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:80 -> Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("AppBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // AppBarButton_themeresources.xaml:78 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("AppBarButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // AppBarButton_themeresources.xaml:79 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("AppBarButtonBackgroundSubMenuOpened", R::Solid(C::Lit(0x09000000), 1.0)), // AppBarButton_themeresources.xaml:93 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("AppBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:85 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AppBarButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:88 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AppBarButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:86 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AppBarButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:87 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AppBarButtonBorderBrushSubMenuOpened", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:96 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("AppBarButtonContentViewboxCollapsedMargin", R::Thick([0.0, 16.0, 0.0, 2.0])), // AppBarButton_themeresources.xaml:115
    ("AppBarButtonContentViewboxCompactMargin", R::Thick([0.0, 12.0, 0.0, 12.0])), // AppBarButton_themeresources.xaml:114
    ("AppBarButtonContentViewboxMargin", R::Thick([12.0, 16.0, 0.0, 10.0])), // AppBarButton_themeresources.xaml:113
    ("AppBarButtonFlyoutGlyph", R::Str("\u{e974}")), // AppBarButton_themeresources.xaml:103
    ("AppBarButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // AppBarButton_themeresources.xaml:81 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("AppBarButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // AppBarButton_themeresources.xaml:84 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("AppBarButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // AppBarButton_themeresources.xaml:82 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("AppBarButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:83 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonForegroundSubMenuOpened", R::Solid(C::Lit(0xE4000000), 1.0)), // AppBarButton_themeresources.xaml:94 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("AppBarButtonInnerBorderCompactMargin", R::Thick([2.0, 6.0, 2.0, 22.0])), // AppBarButton_themeresources.xaml:121
    ("AppBarButtonInnerBorderMargin", R::Thick([2.0, 6.0, 2.0, 6.0])), // AppBarButton_themeresources.xaml:120
    ("AppBarButtonInnerBorderOverflowMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // AppBarButton_themeresources.xaml:122
    ("AppBarButtonKeyboardAcceleratorTextForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:89 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonKeyboardAcceleratorTextForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // AppBarButton_themeresources.xaml:92 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("AppBarButtonKeyboardAcceleratorTextForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:90 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonKeyboardAcceleratorTextForegroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // AppBarButton_themeresources.xaml:91 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("AppBarButtonKeyboardAcceleratorTextForegroundSubMenuOpened", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:95 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonLabelFontSize", R::Num(12.0)), // AppBarButton_themeresources.xaml:105
    ("AppBarButtonOverflowFlyoutGlyph", R::Str("\u{e974}")), // AppBarButton_themeresources.xaml:104
    ("AppBarButtonOverflowTextLabelPadding", R::Thick([0.0, 5.0, 0.0, 8.0])), // AppBarButton_themeresources.xaml:117
    ("AppBarButtonOverflowTextTouchMargin", R::Thick([0.0, 9.0, 0.0, 12.0])), // AppBarButton_themeresources.xaml:116
    ("AppBarButtonSecondarySubItemChevronFontSize", R::Num(12.0)), // AppBarButton_themeresources.xaml:107
    ("AppBarButtonSecondarySubItemChevronMargin", R::Thick([0.0, 0.0, 16.0, 0.0])), // AppBarButton_themeresources.xaml:110
    ("AppBarButtonSubItemChevronFontSize", R::Num(8.0)), // AppBarButton_themeresources.xaml:106
    ("AppBarButtonSubItemChevronForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:97 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonSubItemChevronForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // AppBarButton_themeresources.xaml:101 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("AppBarButtonSubItemChevronForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:98 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonSubItemChevronForegroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // AppBarButton_themeresources.xaml:99 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("AppBarButtonSubItemChevronForegroundSubMenuOpened", R::Solid(C::Lit(0x9E000000), 1.0)), // AppBarButton_themeresources.xaml:100 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("AppBarButtonSubItemChevronLabelOnRightMargin", R::Thick([-7.0, 20.0, 12.0, 0.0])), // AppBarButton_themeresources.xaml:109
    ("AppBarButtonSubItemChevronMargin", R::Thick([-23.0, 20.0, 12.0, 0.0])), // AppBarButton_themeresources.xaml:108
    ("AppBarButtonTextLabelMargin", R::Thick([2.0, 0.0, 2.0, 8.0])), // AppBarButton_themeresources.xaml:118
    ("AppBarButtonTextLabelOnRightMargin", R::Thick([8.0, 16.0, 12.0, 10.0])), // AppBarButton_themeresources.xaml:119
    ("ApplicationPageBackgroundThemeBrush", R::Solid(C::Lit(0xFFF3F3F3), 1.0)), // Common_themeresources.xaml:27 -> Common_themeresources_any.xaml:272
    ("BodyLargeTextBlockFontSize", R::Num(18.0)), // TextBlock_themeresources.xaml:5
    ("BodyTextBlockFontSize", R::Num(14.0)), // TextBlock_themeresources.xaml:4
    ("ButtonBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Button_themeresources.xaml:128 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ButtonBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // Button_themeresources.xaml:131 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("ButtonBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // Button_themeresources.xaml:129 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("ButtonBackgroundPressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // Button_themeresources.xaml:130 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ButtonBackgroundThemeBrush", R::Solid(C::Lit(0xB3B6B6B6), 1.0)), // Button_themeresources.xaml:140
    ("ButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // Button_themeresources.xaml:136 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ButtonBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // Button_themeresources.xaml:139 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // Button_themeresources.xaml:137 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ButtonBorderBrushPressed", R::Solid(C::Lit(0x0F000000), 1.0)), // Button_themeresources.xaml:138 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ButtonBorderThemeBrush", R::Solid(C::Lit(0x33000000), 1.0)), // Button_themeresources.xaml:141
    ("ButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Button_themeresources.xaml:127
    ("ButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // Button_themeresources.xaml:142
    ("ButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x1A000000), 1.0)), // Button_themeresources.xaml:143
    ("ButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // Button_themeresources.xaml:144
    ("ButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Button_themeresources.xaml:132 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // Button_themeresources.xaml:135 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // Button_themeresources.xaml:133 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // Button_themeresources.xaml:134 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ButtonForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:145
    ("ButtonPadding", R::Thick([11.0, 5.0, 11.0, 6.0])), // Button_themeresources.xaml:152
    ("ButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xD1CDCDCD), 1.0)), // Button_themeresources.xaml:146
    ("ButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:147
    ("ButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:148
    ("ButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:149
    ("CaptionTextBlockFontSize", R::Num(12.0)), // TextBlock_themeresources.xaml:3
    ("CardBackgroundFillColorDefault", R::Color(C::Lit(0xB3FFFFFF))), // Common_themeresources_any.xaml:260
    ("CardBackgroundFillColorDefaultBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources_any.xaml:350 -> Common_themeresources_any.xaml:260
    ("CardBackgroundFillColorSecondary", R::Color(C::Lit(0x80F6F6F6))), // Common_themeresources_any.xaml:261
    ("CardBackgroundFillColorSecondaryBrush", R::Solid(C::Lit(0x80F6F6F6), 1.0)), // Common_themeresources_any.xaml:351 -> Common_themeresources_any.xaml:261
    ("CardBackgroundFillColorTertiary", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:262
    ("CardBackgroundFillColorTertiaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:352 -> Common_themeresources_any.xaml:262
    ("CardStrokeColorDefault", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:250
    ("CardStrokeColorDefaultBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("CardStrokeColorDefaultSolid", R::Color(C::Lit(0xFFEBEBEB))), // Common_themeresources_any.xaml:251
    ("CardStrokeColorDefaultSolidBrush", R::Solid(C::Lit(0xFFEBEBEB), 1.0)), // Common_themeresources_any.xaml:341 -> Common_themeresources_any.xaml:251
    ("CheckBoxBackgroundChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:197 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:200 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:198 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:199 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundIndeterminate", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:201 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundIndeterminateDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:204 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundIndeterminatePointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:202 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundIndeterminatePressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:203 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // CheckBox_themeresources.xaml:253
    ("CheckBoxBackgroundUnchecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:193 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:196 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundUncheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:194 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBackgroundUncheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:195 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:209 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:212 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:210 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:211 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushIndeterminate", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:213 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushIndeterminateDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:216 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushIndeterminatePointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:214 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushIndeterminatePressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:215 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushUnchecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:205 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:208 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushUncheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:206 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderBrushUncheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:207 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CheckBoxBorderThemeBrush", R::Solid(C::Lit(0x45000000), 1.0)), // CheckBox_themeresources.xaml:254
    ("CheckBoxBorderThickness", R::Num(1.0)), // CheckBox_themeresources.xaml:269
    ("CheckBoxCheckBackgroundFillChecked", R::Solid(C::Accent(Acc::Dark1), 1.0)), // CheckBox_themeresources.xaml:233 -> Common_themeresources_any.xaml:329
    ("CheckBoxCheckBackgroundFillCheckedDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:236 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("CheckBoxCheckBackgroundFillCheckedPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // CheckBox_themeresources.xaml:234 -> Common_themeresources_any.xaml:330
    ("CheckBoxCheckBackgroundFillCheckedPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // CheckBox_themeresources.xaml:235 -> Common_themeresources_any.xaml:331
    ("CheckBoxCheckBackgroundFillIndeterminate", R::Solid(C::Accent(Acc::Dark1), 1.0)), // CheckBox_themeresources.xaml:237 -> Common_themeresources_any.xaml:329
    ("CheckBoxCheckBackgroundFillIndeterminateDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:240 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("CheckBoxCheckBackgroundFillIndeterminatePointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // CheckBox_themeresources.xaml:238 -> Common_themeresources_any.xaml:330
    ("CheckBoxCheckBackgroundFillIndeterminatePressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // CheckBox_themeresources.xaml:239 -> Common_themeresources_any.xaml:331
    ("CheckBoxCheckBackgroundFillUnchecked", R::Solid(C::Lit(0x06000000), 1.0)), // CheckBox_themeresources.xaml:229 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("CheckBoxCheckBackgroundFillUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:232 -> Common_themeresources_any.xaml:323 -> Common_themeresources_any.xaml:237
    ("CheckBoxCheckBackgroundFillUncheckedPointerOver", R::Solid(C::Lit(0x0F000000), 1.0)), // CheckBox_themeresources.xaml:230 -> Common_themeresources_any.xaml:321 -> Common_themeresources_any.xaml:235
    ("CheckBoxCheckBackgroundFillUncheckedPressed", R::Solid(C::Lit(0x18000000), 1.0)), // CheckBox_themeresources.xaml:231 -> Common_themeresources_any.xaml:322 -> Common_themeresources_any.xaml:236
    ("CheckBoxCheckBackgroundStrokeChecked", R::Solid(C::Accent(Acc::Dark1), 1.0)), // CheckBox_themeresources.xaml:221 -> Common_themeresources_any.xaml:329
    ("CheckBoxCheckBackgroundStrokeCheckedDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:224 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("CheckBoxCheckBackgroundStrokeCheckedPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // CheckBox_themeresources.xaml:222 -> Common_themeresources_any.xaml:330
    ("CheckBoxCheckBackgroundStrokeCheckedPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // CheckBox_themeresources.xaml:223 -> Common_themeresources_any.xaml:331
    ("CheckBoxCheckBackgroundStrokeIndeterminate", R::Solid(C::Accent(Acc::Dark1), 1.0)), // CheckBox_themeresources.xaml:225 -> Common_themeresources_any.xaml:329
    ("CheckBoxCheckBackgroundStrokeIndeterminateDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:228 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("CheckBoxCheckBackgroundStrokeIndeterminatePointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // CheckBox_themeresources.xaml:226 -> Common_themeresources_any.xaml:330
    ("CheckBoxCheckBackgroundStrokeIndeterminatePressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // CheckBox_themeresources.xaml:227 -> Common_themeresources_any.xaml:331
    ("CheckBoxCheckBackgroundStrokeUnchecked", R::Solid(C::Lit(0x72000000), 1.0)), // CheckBox_themeresources.xaml:217 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("CheckBoxCheckBackgroundStrokeUncheckedDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:220 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("CheckBoxCheckBackgroundStrokeUncheckedPointerOver", R::Solid(C::Lit(0x72000000), 1.0)), // CheckBox_themeresources.xaml:218 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("CheckBoxCheckBackgroundStrokeUncheckedPressed", R::Solid(C::Lit(0x37000000), 1.0)), // CheckBox_themeresources.xaml:219 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("CheckBoxCheckGlyphForegroundChecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:245 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundCheckedDisabled", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:248 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("CheckBoxCheckGlyphForegroundCheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:246 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundCheckedPressed", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // CheckBox_themeresources.xaml:247 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("CheckBoxCheckGlyphForegroundIndeterminate", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:249 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundIndeterminateDisabled", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:252 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("CheckBoxCheckGlyphForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:250 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundIndeterminatePressed", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // CheckBox_themeresources.xaml:251 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("CheckBoxCheckGlyphForegroundUnchecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:241 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundUncheckedDisabled", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:244 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("CheckBoxCheckGlyphForegroundUncheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:242 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckGlyphForegroundUncheckedPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:243 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CheckBoxCheckedGlyph", R::Str("\u{e73e}")), // CheckBox_themeresources.xaml:276
    ("CheckBoxContentDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // CheckBox_themeresources.xaml:255
    ("CheckBoxContentForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:256
    ("CheckBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // CheckBox_themeresources.xaml:257
    ("CheckBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x26000000), 1.0)), // CheckBox_themeresources.xaml:258
    ("CheckBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // CheckBox_themeresources.xaml:259
    ("CheckBoxFocusVisualMargin", R::Thick([-7.0, -3.0, -7.0, -3.0])), // CheckBox_themeresources.xaml:275
    ("CheckBoxForegroundChecked", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:185 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundCheckedDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // CheckBox_themeresources.xaml:188 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("CheckBoxForegroundCheckedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:186 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundCheckedPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:187 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundIndeterminate", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:189 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundIndeterminateDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // CheckBox_themeresources.xaml:192 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("CheckBoxForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:190 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundIndeterminatePressed", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:191 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:260
    ("CheckBoxForegroundUnchecked", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:181 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundUncheckedDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // CheckBox_themeresources.xaml:184 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("CheckBoxForegroundUncheckedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:182 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxForegroundUncheckedPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // CheckBox_themeresources.xaml:183 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CheckBoxGlyphSize", R::Num(12.0)), // CheckBox_themeresources.xaml:271
    ("CheckBoxHeight", R::Num(32.0)), // CheckBox_themeresources.xaml:272
    ("CheckBoxIndeterminateGlyph", R::Str("\u{e9ae}")), // CheckBox_themeresources.xaml:277
    ("CheckBoxMinWidth", R::Num(120.0)), // CheckBox_themeresources.xaml:273
    ("CheckBoxPadding", R::Thick([8.0, 5.0, 0.0, 0.0])), // CheckBox_themeresources.xaml:274
    ("CheckBoxPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // CheckBox_themeresources.xaml:261
    ("CheckBoxPointerOverBorderThemeBrush", R::Solid(C::Lit(0x70000000), 1.0)), // CheckBox_themeresources.xaml:263
    ("CheckBoxPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:262
    ("CheckBoxPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:264
    ("CheckBoxPressedBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:265
    ("CheckBoxPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:266
    ("CheckBoxSize", R::Num(20.0)), // CheckBox_themeresources.xaml:270
    ("CircleElevationBorderBrush", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("ClickableSettingsExpanderItemPadding", R::Thick([58.0, 8.0, 16.0, 8.0])), // SettingsExpander.xaml:18
    ("ComboBoxArrowDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ComboBox_themeresources.xaml:276
    ("ComboBoxArrowForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:277
    ("ComboBoxArrowPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:278
    ("ComboBoxArrowThemeFontSize", R::Num(21.0)), // ComboBox_themeresources.xaml:320
    ("ComboBoxBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ComboBox_themeresources.xaml:242 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ComboBoxBackgroundBorderBrushFocused", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:248 -> Common_themeresources_any.xaml:348 -> Common_themeresources_any.xaml:258
    ("ComboBoxBackgroundBorderBrushUnfocused", R::Solid(C::Lit(0x0F000000), 1.0)), // ComboBox_themeresources.xaml:249 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ComboBoxBackgroundBorderThicknessFocused", R::Thick([2.0, 2.0, 2.0, 2.0])), // ComboBox_themeresources.xaml:338
    ("ComboBoxBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ComboBox_themeresources.xaml:245 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("ComboBoxBackgroundFocused", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ComboBox_themeresources.xaml:247 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ComboBoxBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // ComboBox_themeresources.xaml:243 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("ComboBoxBackgroundPressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ComboBox_themeresources.xaml:244 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ComboBoxBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // ComboBox_themeresources.xaml:279
    ("ComboBoxBackgroundUnfocused", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ComboBox_themeresources.xaml:246 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ComboBoxBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ComboBox_themeresources.xaml:264 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ComboBoxBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // ComboBox_themeresources.xaml:267 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ComboBoxBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ComboBox_themeresources.xaml:265 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ComboBoxBorderBrushPressed", R::Solid(C::Lit(0x0F000000), 1.0)), // ComboBox_themeresources.xaml:266 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ComboBoxBorderThemeBrush", R::Solid(C::Lit(0x45000000), 1.0)), // ComboBox_themeresources.xaml:280
    ("ComboBoxBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ComboBox_themeresources.xaml:331
    ("ComboBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // ComboBox_themeresources.xaml:281
    ("ComboBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x26000000), 1.0)), // ComboBox_themeresources.xaml:282
    ("ComboBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ComboBox_themeresources.xaml:283
    ("ComboBoxDropDownBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ComboBox_themeresources.xaml:273 -> AcrylicBrush_themeresources.xaml:96
    ("ComboBoxDropDownBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:311 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxDropDownBackgroundPointerPressed", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:312 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxDropDownBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // ComboBox_themeresources.xaml:274 -> Common_themeresources_any.xaml:345 -> Common_themeresources_any.xaml:255
    ("ComboBoxDropDownButtonBackgroundCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // ComboBox_themeresources.xaml:344
    ("ComboBoxDropDownForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:272 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxDropDownGlyphForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:268 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxDropDownGlyphForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:269 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxDropDownGlyphForegroundFocused", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:270 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxDropDownGlyphForegroundFocusedPressed", R::Solid(C::Lit(0xCC000000), 1.0)), // ComboBox_themeresources.xaml:271 -> generic.xaml:4210 -> generic.xaml:4135
    ("ComboBoxDropdownBorderPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // ComboBox_themeresources.xaml:317
    ("ComboBoxDropdownBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ComboBox_themeresources.xaml:332
    ("ComboBoxDropdownContentMargin", R::Thick([0.0, 4.0, 0.0, 4.0])), // ComboBox_themeresources.xaml:339
    ("ComboBoxEditableDropDownGlyphForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:315 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxEditableTextPadding", R::Thick([11.0, 5.0, 38.0, 6.0])), // ComboBox_themeresources.xaml:342
    ("ComboBoxFocusedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:284
    ("ComboBoxFocusedBorderThemeBrush", R::Solid(C::Lit(0x70000000), 1.0)), // ComboBox_themeresources.xaml:285
    ("ComboBoxFocusedDropDownBackgroundPointerOver", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ComboBox_themeresources.xaml:313 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ComboBoxFocusedDropDownBackgroundPointerPressed", R::Solid(C::Lit(0x18000000), 1.0)), // ComboBox_themeresources.xaml:314 -> Common_themeresources_any.xaml:322 -> Common_themeresources_any.xaml:236
    ("ComboBoxFocusedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:286
    ("ComboBoxForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:250 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:253 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxForegroundFocused", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:254 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxForegroundFocusedPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:255 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:251 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:252 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:287
    ("ComboBoxHeaderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:256 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxHeaderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:257 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:288
    ("ComboBoxHeaderThemeFontWeight", R::Str("Normal")), // ComboBox_themeresources.xaml:347
    ("ComboBoxHeaderThemeMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ComboBox_themeresources.xaml:333
    ("ComboBoxHiglightBorderCornerRadius", R::Corner([7.0, 7.0, 7.0, 7.0])), // ComboBox_themeresources.xaml:343
    ("ComboBoxItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:224 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ComboBoxItemBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:227 -> Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("ComboBoxItemBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:226 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:225 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxItemBackgroundSelected", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:228 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:232 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:231 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxItemBackgroundSelectedPressed", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:230 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBackgroundSelectedUnfocused", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:229 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxItemBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:233 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ComboBoxItemBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:236 -> Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("ComboBoxItemBorderBrushPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:235 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBorderBrushPressed", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:234 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxItemBorderBrushSelected", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:237 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBorderBrushSelectedDisabled", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:241 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBorderBrushSelectedPointerOver", R::Solid(C::Lit(0x06000000), 1.0)), // ComboBox_themeresources.xaml:240 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ComboBoxItemBorderBrushSelectedPressed", R::Solid(C::Lit(0x09000000), 1.0)), // ComboBox_themeresources.xaml:239 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ComboBoxItemBorderBrushSelectedUnfocused", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:238 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ComboBoxItemCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ComboBox_themeresources.xaml:345
    ("ComboBoxItemDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ComboBox_themeresources.xaml:289
    ("ComboBoxItemForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:215 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxItemForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:218 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxItemForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:217 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxItemForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:216 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxItemForegroundSelected", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:219 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxItemForegroundSelectedDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:223 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:222 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxItemForegroundSelectedPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:221 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxItemForegroundSelectedUnfocused", R::Solid(C::Lit(0xE4000000), 1.0)), // ComboBox_themeresources.xaml:220 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ComboBoxItemPillCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ComboBox_themeresources.xaml:346
    ("ComboBoxItemPillFillBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ComboBox_themeresources.xaml:316 -> Common_themeresources_any.xaml:329
    ("ComboBoxItemPillHeight", R::Num(16.0)), // ComboBox_themeresources.xaml:324
    ("ComboBoxItemPillMinScale", R::Num(0.625)), // ComboBox_themeresources.xaml:326
    ("ComboBoxItemPillWidth", R::Num(3.0)), // ComboBox_themeresources.xaml:325
    ("ComboBoxItemPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21000000), 1.0)), // ComboBox_themeresources.xaml:290
    ("ComboBoxItemPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:291
    ("ComboBoxItemPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFD3D3D3), 1.0)), // ComboBox_themeresources.xaml:292
    ("ComboBoxItemPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:293
    ("ComboBoxItemScaleAnimationDuration", R::Str("00:00:00.167")), // ComboBox_themeresources.xaml:330
    ("ComboBoxItemSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ComboBox_themeresources.xaml:294
    ("ComboBoxItemSelectedDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x8C000000), 1.0)), // ComboBox_themeresources.xaml:296
    ("ComboBoxItemSelectedDisabledForegroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ComboBox_themeresources.xaml:297
    ("ComboBoxItemSelectedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:295
    ("ComboBoxItemSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ComboBox_themeresources.xaml:298
    ("ComboBoxItemThemeGameControllerPadding", R::Thick([11.0, 11.0, 11.0, 13.0])), // ComboBox_themeresources.xaml:337
    ("ComboBoxItemThemePadding", R::Thick([11.0, 5.0, 11.0, 7.0])), // ComboBox_themeresources.xaml:335
    ("ComboBoxItemThemeTouchPadding", R::Thick([11.0, 11.0, 11.0, 13.0])), // ComboBox_themeresources.xaml:336
    ("ComboBoxLightDismissOverlayBackground", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ComboBox_themeresources.xaml:275 -> generic.xaml:4238 -> generic.xaml:4129
    ("ComboBoxMinHeight", R::Num(32.0)), // ComboBox_themeresources.xaml:327
    ("ComboBoxPadding", R::Thick([12.0, 5.0, 0.0, 7.0])), // ComboBox_themeresources.xaml:341
    ("ComboBoxPlaceHolderForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:258 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxPlaceHolderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ComboBox_themeresources.xaml:261 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ComboBoxPlaceHolderForegroundFocused", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:262 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxPlaceHolderForegroundFocusedPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:263 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxPlaceHolderForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // ComboBox_themeresources.xaml:259 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ComboBoxPlaceHolderForegroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // ComboBox_themeresources.xaml:260 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("ComboBoxPlaceholderTextForegroundThemeBrush", R::Solid(C::Lit(0x88000000), 1.0)), // ComboBox_themeresources.xaml:299
    ("ComboBoxPlaceholderTextThemeFontWeight", R::Str("SemiLight")), // ComboBox_themeresources.xaml:348
    ("ComboBoxPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // ComboBox_themeresources.xaml:300
    ("ComboBoxPointerOverBorderThemeBrush", R::Solid(C::Lit(0x70000000), 1.0)), // ComboBox_themeresources.xaml:301
    ("ComboBoxPopupBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:302
    ("ComboBoxPopupBorderThemeBrush", R::Solid(C::Lit(0xFF212121), 1.0)), // ComboBox_themeresources.xaml:303
    ("ComboBoxPopupBorderThemeThickness", R::Thick([2.0, 2.0, 2.0, 2.0])), // ComboBox_themeresources.xaml:334
    ("ComboBoxPopupForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:304
    ("ComboBoxPopupMaxNumberOfItems", R::Num(15.0)), // ComboBox_themeresources.xaml:328
    ("ComboBoxPopupMaxNumberOfItemsThatCanBeShownOnOneSide", R::Num(7.0)), // ComboBox_themeresources.xaml:329
    ("ComboBoxPopupThemeMinWidth", R::Num(80.0)), // ComboBox_themeresources.xaml:322
    ("ComboBoxPopupThemeTouchMinWidth", R::Num(240.0)), // ComboBox_themeresources.xaml:323
    ("ComboBoxPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:305
    ("ComboBoxPressedBorderThemeBrush", R::Solid(C::Lit(0xA3000000), 1.0)), // ComboBox_themeresources.xaml:306
    ("ComboBoxPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:308
    ("ComboBoxPressedHighlightThemeBrush", R::Solid(C::Lit(0xFFD3D3D3), 1.0)), // ComboBox_themeresources.xaml:307
    ("ComboBoxSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ComboBox_themeresources.xaml:309
    ("ComboBoxSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ComboBox_themeresources.xaml:310
    ("ComboBoxThemeMinWidth", R::Num(64.0)), // ComboBox_themeresources.xaml:321
    ("ComboBoxTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // ComboBox_themeresources.xaml:340
    ("CommandBarFlyoutAppBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:42 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CommandBarFlyoutAppBarButtonBackgroundChecked", R::Solid(C::Accent(Acc::Dark1), 1.0)), // CommandBarFlyout_themeresources.xaml:58 -> Common_themeresources_any.xaml:329
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // CommandBarFlyout_themeresources.xaml:61 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // CommandBarFlyout_themeresources.xaml:59 -> Common_themeresources_any.xaml:330
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // CommandBarFlyout_themeresources.xaml:60 -> Common_themeresources_any.xaml:331
    ("CommandBarFlyoutAppBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:45 -> Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("CommandBarFlyoutAppBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // CommandBarFlyout_themeresources.xaml:43 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("CommandBarFlyoutAppBarButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // CommandBarFlyout_themeresources.xaml:44 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("CommandBarFlyoutAppBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:66 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("CommandBarFlyoutAppBarButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // CommandBarFlyout_themeresources.xaml:46 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CommandBarFlyoutAppBarButtonForegroundChecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:62 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CommandBarFlyoutAppBarButtonForegroundCheckedDisabled", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:65 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("CommandBarFlyoutAppBarButtonForegroundCheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:63 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("CommandBarFlyoutAppBarButtonForegroundCheckedPressed", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:64 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("CommandBarFlyoutAppBarButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // CommandBarFlyout_themeresources.xaml:49 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("CommandBarFlyoutAppBarButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // CommandBarFlyout_themeresources.xaml:47 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("CommandBarFlyoutAppBarButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:48 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarButtonInnerBorderMargin", R::Thick([2.0, 2.0, 2.0, 2.0])), // CommandBarFlyout_themeresources.xaml:107
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:50 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:51 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // CommandBarFlyout_themeresources.xaml:52 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("CommandBarFlyoutAppBarButtonSubItemChevronDisabledForeground", R::Solid(C::Lit(0x5C000000), 1.0)), // CommandBarFlyout_themeresources.xaml:57 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("CommandBarFlyoutAppBarButtonSubItemChevronForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:53 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarButtonSubItemChevronPointerOverForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:54 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarButtonSubItemChevronPressedForeground", R::Solid(C::Lit(0x72000000), 1.0)), // CommandBarFlyout_themeresources.xaml:55 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("CommandBarFlyoutAppBarButtonSubItemChevronSubMenuOpenedForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // CommandBarFlyout_themeresources.xaml:56 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("CommandBarFlyoutAppBarEllipsisButtonInnerBorderMargin", R::Thick([2.0, 2.0, 6.0, 2.0])), // CommandBarFlyout_themeresources.xaml:108
    ("CommandBarFlyoutBackground", R::Solid(C::Lit(0x00000000), 1.0)), // CommandBarFlyout_themeresources.xaml:39 -> AcrylicBrush_themeresources.xaml:105
    ("CommandBarFlyoutBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // CommandBarFlyout_themeresources.xaml:41 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("CommandBarFlyoutBorderDownThemeThickness", R::Thick([1.0, 0.0, 1.0, 1.0])), // CommandBarFlyout_themeresources.xaml:69
    ("CommandBarFlyoutBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // CommandBarFlyout_themeresources.xaml:67
    ("CommandBarFlyoutBorderUpThemeThickness", R::Thick([1.0, 1.0, 1.0, 0.0])), // CommandBarFlyout_themeresources.xaml:68
    ("CommandBarFlyoutButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:70 -> Common_themeresources.xaml:20
    ("CommandBarFlyoutForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // CommandBarFlyout_themeresources.xaml:40 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ContentControlThemeFontFamily", R::Str("XamlAutoFontFamily")), // generic.xaml:3939
    ("ContentDialogBackground", R::Solid(C::Lit(0xFFF3F3F3), 1.0)), // ContentDialog_themeresources.xaml:40 -> Common_themeresources_any.xaml:362 -> Common_themeresources_any.xaml:272
    ("ContentDialogBorderBrush", R::Solid(C::Lit(0x66757575), 1.0)), // ContentDialog_themeresources.xaml:43 -> Common_themeresources_any.xaml:344 -> Common_themeresources_any.xaml:254
    ("ContentDialogBorderWidth", R::Thick([1.0, 1.0, 1.0, 1.0])), // ContentDialog_themeresources.xaml:45
    ("ContentDialogButtonSpacing", R::Num(8.0)), // ContentDialog_themeresources.xaml:50
    ("ContentDialogForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ContentDialog_themeresources.xaml:39 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ContentDialogMaxHeight", R::Num(756.0)), // ContentDialog_themeresources.xaml:49
    ("ContentDialogMaxWidth", R::Num(548.0)), // ContentDialog_themeresources.xaml:47
    ("ContentDialogMinHeight", R::Num(184.0)), // ContentDialog_themeresources.xaml:48
    ("ContentDialogMinWidth", R::Num(320.0)), // ContentDialog_themeresources.xaml:46
    ("ContentDialogPadding", R::Thick([24.0, 24.0, 24.0, 24.0])), // ContentDialog_themeresources.xaml:52
    ("ContentDialogSeparatorBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // ContentDialog_themeresources.xaml:44 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ContentDialogSeparatorThickness", R::Thick([0.0, 0.0, 0.0, 1.0])), // ContentDialog_themeresources.xaml:53
    ("ContentDialogSmokeFill", R::Solid(C::Lit(0x4D000000), 1.0)), // ContentDialog_themeresources.xaml:41 -> Common_themeresources_any.xaml:353 -> Common_themeresources_any.xaml:263
    ("ContentDialogTitleMargin", R::Thick([0.0, 0.0, 0.0, 12.0])), // ContentDialog_themeresources.xaml:51
    ("ContentDialogTopOverlay", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ContentDialog_themeresources.xaml:42 -> Common_themeresources_any.xaml:355 -> Common_themeresources_any.xaml:265
    ("ControlAltFillColorDisabled", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:237
    ("ControlAltFillColorDisabledBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:323 -> Common_themeresources_any.xaml:237
    ("ControlAltFillColorQuarternary", R::Color(C::Lit(0x18000000))), // Common_themeresources_any.xaml:236
    ("ControlAltFillColorQuarternaryBrush", R::Solid(C::Lit(0x18000000), 1.0)), // Common_themeresources_any.xaml:322 -> Common_themeresources_any.xaml:236
    ("ControlAltFillColorSecondary", R::Color(C::Lit(0x06000000))), // Common_themeresources_any.xaml:234
    ("ControlAltFillColorSecondaryBrush", R::Solid(C::Lit(0x06000000), 1.0)), // Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ControlAltFillColorTertiary", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:235
    ("ControlAltFillColorTertiaryBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:321 -> Common_themeresources_any.xaml:235
    ("ControlAltFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:233
    ("ControlAltFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:319 -> Common_themeresources_any.xaml:233
    ("ControlContentThemeFontSize", R::Num(14.0)), // generic.xaml:3961
    ("ControlCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // CornerRadius_themeresources.xaml:13
    ("ControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ControlFastAnimationAfterDuration", R::Str("00:00:00.168")), // Common_themeresources_any.xaml:605
    ("ControlFastAnimationDuration", R::Str("00:00:00.167")), // Common_themeresources_any.xaml:604
    ("ControlFastOutSlowInKeySpline", R::Str("0,0,0,1")), // Common_themeresources_any.xaml:602
    ("ControlFasterAnimationDuration", R::Str("00:00:00.083")), // Common_themeresources_any.xaml:606
    ("ControlFillColorDefault", R::Color(C::Lit(0xB3FFFFFF))), // Common_themeresources_any.xaml:219
    ("ControlFillColorDefaultBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ControlFillColorDisabled", R::Color(C::Lit(0x4DF9F9F9))), // Common_themeresources_any.xaml:223
    ("ControlFillColorDisabledBrush", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("ControlFillColorInputActive", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:225
    ("ControlFillColorInputActiveBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:311 -> Common_themeresources_any.xaml:225
    ("ControlFillColorQuarternary", R::Color(C::Lit(0xC2F3F3F3))), // Common_themeresources_any.xaml:222
    ("ControlFillColorQuarternaryBrush", R::Solid(C::Lit(0xC2F3F3F3), 1.0)), // Common_themeresources_any.xaml:308 -> Common_themeresources_any.xaml:222
    ("ControlFillColorSecondary", R::Color(C::Lit(0x80F9F9F9))), // Common_themeresources_any.xaml:220
    ("ControlFillColorSecondaryBrush", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("ControlFillColorTertiary", R::Color(C::Lit(0x4DF9F9F9))), // Common_themeresources_any.xaml:221
    ("ControlFillColorTertiaryBrush", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ControlFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:224
    ("ControlFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ControlNormalAnimationDuration", R::Str("00:00:00.250")), // Common_themeresources_any.xaml:603
    ("ControlOnImageFillColorDefault", R::Color(C::Lit(0xC9FFFFFF))), // Common_themeresources_any.xaml:238
    ("ControlOnImageFillColorDefaultBrush", R::Solid(C::Lit(0xC9FFFFFF), 1.0)), // Common_themeresources_any.xaml:324 -> Common_themeresources_any.xaml:238
    ("ControlOnImageFillColorDisabled", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:241
    ("ControlOnImageFillColorDisabledBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:327 -> Common_themeresources_any.xaml:241
    ("ControlOnImageFillColorSecondary", R::Color(C::Lit(0xFFF3F3F3))), // Common_themeresources_any.xaml:239
    ("ControlOnImageFillColorSecondaryBrush", R::Solid(C::Lit(0xFFF3F3F3), 1.0)), // Common_themeresources_any.xaml:325 -> Common_themeresources_any.xaml:239
    ("ControlOnImageFillColorTertiary", R::Color(C::Lit(0xFFEBEBEB))), // Common_themeresources_any.xaml:240
    ("ControlOnImageFillColorTertiaryBrush", R::Solid(C::Lit(0xFFEBEBEB), 1.0)), // Common_themeresources_any.xaml:326 -> Common_themeresources_any.xaml:240
    ("ControlSolidFillColorDefault", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:228
    ("ControlSolidFillColorDefaultBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:314 -> Common_themeresources_any.xaml:228
    ("ControlStrokeColorDefault", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:243
    ("ControlStrokeColorDefaultBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ControlStrokeColorForStrongFillWhenOnImage", R::Color(C::Lit(0x59FFFFFF))), // Common_themeresources_any.xaml:249
    ("ControlStrokeColorForStrongFillWhenOnImageBrush", R::Solid(C::Lit(0x59FFFFFF), 1.0)), // Common_themeresources_any.xaml:339 -> Common_themeresources_any.xaml:249
    ("ControlStrokeColorOnAccentDefault", R::Color(C::Lit(0x14FFFFFF))), // Common_themeresources_any.xaml:245
    ("ControlStrokeColorOnAccentDefaultBrush", R::Solid(C::Lit(0x14FFFFFF), 1.0)), // Common_themeresources_any.xaml:335 -> Common_themeresources_any.xaml:245
    ("ControlStrokeColorOnAccentDisabled", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:248
    ("ControlStrokeColorOnAccentDisabledBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:338 -> Common_themeresources_any.xaml:248
    ("ControlStrokeColorOnAccentSecondary", R::Color(C::Lit(0x66000000))), // Common_themeresources_any.xaml:246
    ("ControlStrokeColorOnAccentSecondaryBrush", R::Solid(C::Lit(0x66000000), 1.0)), // Common_themeresources_any.xaml:336 -> Common_themeresources_any.xaml:246
    ("ControlStrokeColorOnAccentTertiary", R::Color(C::Lit(0x37000000))), // Common_themeresources_any.xaml:247
    ("ControlStrokeColorOnAccentTertiaryBrush", R::Solid(C::Lit(0x37000000), 1.0)), // Common_themeresources_any.xaml:337 -> Common_themeresources_any.xaml:247
    ("ControlStrokeColorSecondary", R::Color(C::Lit(0x29000000))), // Common_themeresources_any.xaml:244
    ("ControlStrokeColorSecondaryBrush", R::Solid(C::Lit(0x29000000), 1.0)), // Common_themeresources_any.xaml:334 -> Common_themeresources_any.xaml:244
    ("ControlStrongFillColorDefault", R::Color(C::Lit(0x72000000))), // Common_themeresources_any.xaml:226
    ("ControlStrongFillColorDefaultBrush", R::Solid(C::Lit(0x72000000), 1.0)), // Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ControlStrongFillColorDisabled", R::Color(C::Lit(0x51000000))), // Common_themeresources_any.xaml:227
    ("ControlStrongFillColorDisabledBrush", R::Solid(C::Lit(0x51000000), 1.0)), // Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("ControlStrongStrokeColorDefault", R::Color(C::Lit(0x72000000))), // Common_themeresources_any.xaml:252
    ("ControlStrongStrokeColorDefaultBrush", R::Solid(C::Lit(0x72000000), 1.0)), // Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("ControlStrongStrokeColorDisabled", R::Color(C::Lit(0x37000000))), // Common_themeresources_any.xaml:253
    ("ControlStrongStrokeColorDisabledBrush", R::Solid(C::Lit(0x37000000), 1.0)), // Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("DateTimeFlyoutBorderPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // Common_themeresources.xaml:47
    ("DefaultTextForegroundThemeBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // Common_themeresources.xaml:28 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("DeleteButtonStyle", R::Ext("DeleteButtonStyle")), // external
    ("DesktopAcrylicTransparentBrush", R::Solid(C::Lit(0x00000000), 1.0)), // AcrylicBrush_themeresources.xaml:105
    ("DisplayTextBlockFontSize", R::Num(68.0)), // TextBlock_themeresources.xaml:9
    ("DividerStrokeColorDefault", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:257
    ("DividerStrokeColorDefaultBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:347 -> Common_themeresources_any.xaml:257
    ("ExpanderChevronBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:39 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ExpanderChevronBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:45 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ExpanderChevronBorderPointerOverBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:46 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ExpanderChevronBorderPressedBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:47 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ExpanderChevronBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // Expander_themeresources.xaml:48
    ("ExpanderChevronButtonSize", R::Num(32.0)), // Expander_themeresources.xaml:84
    ("ExpanderChevronDownGlyph", R::Str("\u{e70d}")), // Expander_themeresources.xaml:83
    ("ExpanderChevronForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:42 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderChevronGlyphSize", R::Num(12.0)), // Expander_themeresources.xaml:85
    ("ExpanderChevronMargin", R::Thick([20.0, 0.0, 8.0, 0.0])), // Expander_themeresources.xaml:81
    ("ExpanderChevronPointerOverBackground", R::Solid(C::Lit(0x09000000), 1.0)), // Expander_themeresources.xaml:40 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ExpanderChevronPointerOverForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:43 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderChevronPressedBackground", R::Solid(C::Lit(0x06000000), 1.0)), // Expander_themeresources.xaml:41 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ExpanderChevronPressedForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:44 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderChevronUpGlyph", R::Str("\u{e70e}")), // Expander_themeresources.xaml:82
    ("ExpanderContentBackground", R::Solid(C::Lit(0x80F6F6F6), 1.0)), // Expander_themeresources.xaml:49 -> Common_themeresources_any.xaml:351 -> Common_themeresources_any.xaml:261
    ("ExpanderContentBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Expander_themeresources.xaml:50 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ExpanderContentDownBorderThickness", R::Thick([1.0, 0.0, 1.0, 1.0])), // Expander_themeresources.xaml:87
    ("ExpanderContentPadding", R::Thick([16.0, 16.0, 16.0, 16.0])), // Expander_themeresources.xaml:86
    ("ExpanderContentUpBorderThickness", R::Thick([1.0, 1.0, 1.0, 0.0])), // Expander_themeresources.xaml:88
    ("ExpanderHeaderBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Expander_themeresources.xaml:29 -> Common_themeresources_any.xaml:350 -> Common_themeresources_any.xaml:260
    ("ExpanderHeaderBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Expander_themeresources.xaml:33 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ExpanderHeaderBorderPointerOverBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Expander_themeresources.xaml:34 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ExpanderHeaderBorderPressedBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Expander_themeresources.xaml:35 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ExpanderHeaderBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Expander_themeresources.xaml:38
    ("ExpanderHeaderDisabledBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Expander_themeresources.xaml:37 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("ExpanderHeaderDisabledForeground", R::Solid(C::Lit(0x5C000000), 1.0)), // Expander_themeresources.xaml:36 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ExpanderHeaderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:30 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderHeaderForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:31 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderHeaderForegroundPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // Expander_themeresources.xaml:32 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ExpanderHeaderPadding", R::Thick([16.0, 0.0, 0.0, 0.0])), // Expander_themeresources.xaml:80
    ("ExpanderMinHeight", R::Num(48.0)), // Expander_themeresources.xaml:77
    ("FlyoutThemeMinWidth", R::Num(96.0)), // generic.xaml:3978
    ("FocusStrokeColorInner", R::Color(C::Lit(0xB3FFFFFF))), // Common_themeresources_any.xaml:259
    ("FocusStrokeColorInnerBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources_any.xaml:349 -> Common_themeresources_any.xaml:259
    ("FocusStrokeColorOuter", R::Color(C::Lit(0xE4000000))), // Common_themeresources_any.xaml:258
    ("FocusStrokeColorOuterBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // Common_themeresources_any.xaml:348 -> Common_themeresources_any.xaml:258
    ("HelperButtonThemePadding", R::Thick([0.0, 0.0, -2.0, 0.0])), // generic.xaml:4101
    ("HorizontalDecrementTemplate", R::Ext("HorizontalDecrementTemplate")), // external
    ("HorizontalIncrementTemplate", R::Ext("HorizontalIncrementTemplate")), // external
    ("HorizontalThumbTemplate", R::Ext("HorizontalThumbTemplate")), // external
    ("HyperlinkButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:24 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("HyperlinkButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:27 -> Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("HyperlinkButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // HyperlinkButton_themeresources.xaml:25 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("HyperlinkButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // HyperlinkButton_themeresources.xaml:26 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("HyperlinkButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:28 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("HyperlinkButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:31 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("HyperlinkButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:29 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("HyperlinkButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:30 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("HyperlinkButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // HyperlinkButton_themeresources.xaml:32
    ("HyperlinkButtonForeground", R::Solid(C::Accent(Acc::Dark2), 1.0)), // HyperlinkButton_themeresources.xaml:20 -> Common_themeresources_any.xaml:297
    ("HyperlinkButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // HyperlinkButton_themeresources.xaml:23 -> Common_themeresources_any.xaml:300 -> Common_themeresources_any.xaml:214
    ("HyperlinkButtonForegroundPointerOver", R::Solid(C::Accent(Acc::Dark3), 1.0)), // HyperlinkButton_themeresources.xaml:21 -> Common_themeresources_any.xaml:298
    ("HyperlinkButtonForegroundPressed", R::Solid(C::Accent(Acc::Dark1), 1.0)), // HyperlinkButton_themeresources.xaml:22 -> Common_themeresources_any.xaml:299
    ("InfoBarActionHorizontalOrientationMargin", R::Thick([16.0, 8.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:85
    ("InfoBarActionVerticalOrientationMargin", R::Thick([0.0, 12.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:86
    ("InfoBarBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // InfoBar_themeresources.xaml:20 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("InfoBarBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // InfoBar_themeresources.xaml:21
    ("InfoBarCloseButtonGlyphSize", R::Num(16.0)), // InfoBar_themeresources.xaml:68
    ("InfoBarCloseButtonSize", R::Num(38.0)), // InfoBar_themeresources.xaml:67
    ("InfoBarCloseButtonSymbol", R::Str("Cancel")), // InfoBar_themeresources.xaml:87
    ("InfoBarContentRootPadding", R::Thick([16.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:75
    ("InfoBarErrorIconGlyph", R::Str("\u{f13d}")), // InfoBar_themeresources.xaml:72
    ("InfoBarErrorSeverityBackgroundBrush", R::Solid(C::Lit(0xFFFDE7E9), 1.0)), // InfoBar_themeresources.xaml:5 -> Common_themeresources_any.xaml:378 -> Common_themeresources_any.xaml:288
    ("InfoBarErrorSeverityIconBackground", R::Solid(C::Lit(0xFFC42B1C), 1.0)), // InfoBar_themeresources.xaml:9 -> Common_themeresources_any.xaml:372 -> Common_themeresources_any.xaml:282
    ("InfoBarErrorSeverityIconForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:13 -> Common_themeresources_any.xaml:296 -> Common_themeresources_any.xaml:213
    ("InfoBarHyperlinkButtonForeground", R::Solid(C::Accent(Acc::Dark2), 1.0)), // InfoBar_themeresources.xaml:19 -> Common_themeresources_any.xaml:297
    ("InfoBarHyperlinkButtonMargin", R::Thick([-12.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:69
    ("InfoBarIconBackgroundGlyph", R::Str("\u{f136}")), // InfoBar_themeresources.xaml:70
    ("InfoBarIconFontSize", R::Num(16.0)), // InfoBar_themeresources.xaml:77
    ("InfoBarIconMargin", R::Thick([0.0, 16.0, 14.0, 16.0])), // InfoBar_themeresources.xaml:76
    ("InfoBarInformationalIconGlyph", R::Str("\u{f13f}")), // InfoBar_themeresources.xaml:71
    ("InfoBarInformationalSeverityBackgroundBrush", R::Solid(C::Lit(0x80F6F6F6), 1.0)), // InfoBar_themeresources.xaml:8 -> Common_themeresources_any.xaml:375 -> Common_themeresources_any.xaml:285
    ("InfoBarInformationalSeverityIconBackground", R::Solid(C::Accent(Acc::Base), 1.0)), // InfoBar_themeresources.xaml:12 -> Common_themeresources_any.xaml:369
    ("InfoBarInformationalSeverityIconForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:16 -> Common_themeresources_any.xaml:296 -> Common_themeresources_any.xaml:213
    ("InfoBarMessageFontSize", R::Num(14.0)), // InfoBar_themeresources.xaml:64
    ("InfoBarMessageFontWeight", R::Str("Normal")), // InfoBar_themeresources.xaml:65
    ("InfoBarMessageForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:18 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("InfoBarMessageHorizontalOrientationMargin", R::Thick([12.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:83
    ("InfoBarMessageVerticalOrientationMargin", R::Thick([0.0, 4.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:84
    ("InfoBarMinHeight", R::Num(48.0)), // InfoBar_themeresources.xaml:66
    ("InfoBarPanelHorizontalOrientationPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:79
    ("InfoBarPanelMargin", R::Thick([0.0, 0.0, 16.0, 0.0])), // InfoBar_themeresources.xaml:78
    ("InfoBarPanelVerticalOrientationPadding", R::Thick([0.0, 14.0, 0.0, 18.0])), // InfoBar_themeresources.xaml:80
    ("InfoBarSuccessIconGlyph", R::Str("\u{f13e}")), // InfoBar_themeresources.xaml:74
    ("InfoBarSuccessSeverityBackgroundBrush", R::Solid(C::Lit(0xFFDFF6DD), 1.0)), // InfoBar_themeresources.xaml:7 -> Common_themeresources_any.xaml:376 -> Common_themeresources_any.xaml:286
    ("InfoBarSuccessSeverityIconBackground", R::Solid(C::Lit(0xFF0F7B0F), 1.0)), // InfoBar_themeresources.xaml:11 -> Common_themeresources_any.xaml:370 -> Common_themeresources_any.xaml:280
    ("InfoBarSuccessSeverityIconForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:15 -> Common_themeresources_any.xaml:296 -> Common_themeresources_any.xaml:213
    ("InfoBarTitleFontSize", R::Num(14.0)), // InfoBar_themeresources.xaml:62
    ("InfoBarTitleFontWeight", R::Str("SemiBold")), // InfoBar_themeresources.xaml:63
    ("InfoBarTitleForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:17 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("InfoBarTitleHorizontalOrientationMargin", R::Thick([0.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:81
    ("InfoBarTitleVerticalOrientationMargin", R::Thick([0.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:82
    ("InfoBarWarningIconGlyph", R::Str("\u{f13c}")), // InfoBar_themeresources.xaml:73
    ("InfoBarWarningSeverityBackgroundBrush", R::Solid(C::Lit(0xFFFFF4CE), 1.0)), // InfoBar_themeresources.xaml:6 -> Common_themeresources_any.xaml:377 -> Common_themeresources_any.xaml:287
    ("InfoBarWarningSeverityIconBackground", R::Solid(C::Lit(0xFF9D5D00), 1.0)), // InfoBar_themeresources.xaml:10 -> Common_themeresources_any.xaml:371 -> Common_themeresources_any.xaml:281
    ("InfoBarWarningSeverityIconForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:14 -> Common_themeresources_any.xaml:296 -> Common_themeresources_any.xaml:213
    ("IsApplicationFocusVisualKindReveal", R::Bool(false)), // generic.xaml:4253
    ("LayerFillColorAlt", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:265
    ("LayerFillColorAltBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:355 -> Common_themeresources_any.xaml:265
    ("LayerFillColorDefault", R::Color(C::Lit(0x80FFFFFF))), // Common_themeresources_any.xaml:264
    ("LayerFillColorDefaultBrush", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // Common_themeresources_any.xaml:354 -> Common_themeresources_any.xaml:264
    ("LayerOnAccentAcrylicFillColorDefault", R::Color(C::Lit(0x40FFFFFF))), // Common_themeresources_any.xaml:267
    ("LayerOnAccentAcrylicFillColorDefaultBrush", R::Solid(C::Lit(0x40FFFFFF), 1.0)), // Common_themeresources_any.xaml:357 -> Common_themeresources_any.xaml:267
    ("LayerOnAcrylicFillColorDefault", R::Color(C::Lit(0x40FFFFFF))), // Common_themeresources_any.xaml:266
    ("LayerOnAcrylicFillColorDefaultBrush", R::Solid(C::Lit(0x40FFFFFF), 1.0)), // Common_themeresources_any.xaml:356 -> Common_themeresources_any.xaml:266
    ("LayerOnMicaBaseAltFillColorDefault", R::Color(C::Lit(0xB3FFFFFF))), // Common_themeresources_any.xaml:268
    ("LayerOnMicaBaseAltFillColorDefaultBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources_any.xaml:358 -> Common_themeresources_any.xaml:268
    ("LayerOnMicaBaseAltFillColorSecondary", R::Color(C::Lit(0x0A000000))), // Common_themeresources_any.xaml:269
    ("LayerOnMicaBaseAltFillColorSecondaryBrush", R::Solid(C::Lit(0x0A000000), 1.0)), // Common_themeresources_any.xaml:359 -> Common_themeresources_any.xaml:269
    ("LayerOnMicaBaseAltFillColorTertiary", R::Color(C::Lit(0xFFF9F9F9))), // Common_themeresources_any.xaml:270
    ("LayerOnMicaBaseAltFillColorTertiaryBrush", R::Solid(C::Lit(0xFFF9F9F9), 1.0)), // Common_themeresources_any.xaml:360 -> Common_themeresources_any.xaml:270
    ("LayerOnMicaBaseAltFillColorTransparent", R::Color(C::Lit(0x00000000))), // Common_themeresources_any.xaml:271
    ("LayerOnMicaBaseAltFillColorTransparentBrush", R::Solid(C::Lit(0x00000000), 1.0)), // Common_themeresources_any.xaml:361 -> Common_themeresources_any.xaml:271
    ("ListViewBaseItemRoundedChromeEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:698
    ("ListViewItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:169 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ListViewItemBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // ListViewItem_themeresources.xaml:170 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ListViewItemBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:171 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ListViewItemBackgroundSelected", R::Solid(C::Lit(0x09000000), 1.0)), // ListViewItem_themeresources.xaml:172 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ListViewItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x09000000), 1.0)), // ListViewItem_themeresources.xaml:226 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ListViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:173 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ListViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x09000000), 1.0)), // ListViewItem_themeresources.xaml:174 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ListViewItemBorderBackground", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:168 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("ListViewItemCheckBoxBorderBrush", R::Solid(C::Lit(0x72000000), 1.0)), // ListViewItem_themeresources.xaml:222 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("ListViewItemCheckBoxBrush", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:186 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ListViewItemCheckBoxCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ListViewItem_themeresources.xaml:211
    ("ListViewItemCheckBoxDisabledBorderBrush", R::Solid(C::Lit(0x37000000), 1.0)), // ListViewItem_themeresources.xaml:225 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("ListViewItemCheckBoxDisabledBrush", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:217 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ListViewItemCheckBoxPointerOverBorderBrush", R::Solid(C::Lit(0x72000000), 1.0)), // ListViewItem_themeresources.xaml:223 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("ListViewItemCheckBoxPointerOverBrush", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:215 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ListViewItemCheckBoxPressedBorderBrush", R::Solid(C::Lit(0x72000000), 1.0)), // ListViewItem_themeresources.xaml:224 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("ListViewItemCheckBoxPressedBrush", R::Solid(C::Lit(0x06000000), 1.0)), // ListViewItem_themeresources.xaml:216 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ListViewItemCheckBoxSelectedBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ListViewItem_themeresources.xaml:218 -> Common_themeresources_any.xaml:329
    ("ListViewItemCheckBoxSelectedDisabledBrush", R::Solid(C::Lit(0x37000000), 1.0)), // ListViewItem_themeresources.xaml:221 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("ListViewItemCheckBoxSelectedPointerOverBrush", R::Solid(C::Accent(Acc::Dark1), 0.9)), // ListViewItem_themeresources.xaml:219 -> Common_themeresources_any.xaml:330
    ("ListViewItemCheckBoxSelectedPressedBrush", R::Solid(C::Accent(Acc::Dark1), 0.8)), // ListViewItem_themeresources.xaml:220 -> Common_themeresources_any.xaml:331
    ("ListViewItemCheckBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:185 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ListViewItemCheckDisabledBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:214 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("ListViewItemCheckHintThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ListViewItem_themeresources.xaml:194
    ("ListViewItemCheckPressedBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:213 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("ListViewItemCheckSelectingThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ListViewItem_themeresources.xaml:195
    ("ListViewItemCheckThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:196
    ("ListViewItemCompactSelectedBorderThemeThickness", R::Thick([4.0, 4.0, 4.0, 4.0])), // ListViewItem_themeresources.xaml:167
    ("ListViewItemContentOffsetX", R::Num(-40.5)), // ListViewItem_themeresources.xaml:157
    ("ListViewItemCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // ListViewItem_themeresources.xaml:210
    ("ListViewItemDisabledThemeOpacity", R::Num(0.3)), // ListViewItem_themeresources.xaml:158
    ("ListViewItemDragBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:187 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ListViewItemDragBackgroundThemeBrush", R::Solid(C::Lit(0x994617B4), 1.0)), // ListViewItem_themeresources.xaml:197
    ("ListViewItemDragForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:188 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ListViewItemDragForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:198
    ("ListViewItemDragThemeOpacity", R::Num(0.8)), // ListViewItem_themeresources.xaml:159
    ("ListViewItemFocusBorderBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:183 -> Common_themeresources_any.xaml:348 -> Common_themeresources_any.xaml:258
    ("ListViewItemFocusBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ListViewItem_themeresources.xaml:199
    ("ListViewItemFocusSecondaryBorderBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:184 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemFocusVisualPrimaryBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:181 -> Common_themeresources_any.xaml:348 -> Common_themeresources_any.xaml:258
    ("ListViewItemFocusVisualSecondaryBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:182 -> Common_themeresources_any.xaml:349 -> Common_themeresources_any.xaml:259
    ("ListViewItemForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:175 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:176 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemForegroundPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:177 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemForegroundSelected", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:178 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:179 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemForegroundSelectedPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // ListViewItem_themeresources.xaml:180 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ListViewItemMinHeight", R::Num(40.0)), // ListViewItem_themeresources.xaml:166
    ("ListViewItemMinWidth", R::Num(88.0)), // ListViewItem_themeresources.xaml:165
    ("ListViewItemMultiArrangeOverlayTextBackground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ListViewItem_themeresources.xaml:191 -> Common_themeresources_any.xaml:329
    ("ListViewItemMultiArrangeOverlayTextBorder", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:190 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ListViewItemOverlayBackgroundThemeBrush", R::Solid(C::Lit(0xA6000000), 1.0)), // ListViewItem_themeresources.xaml:200
    ("ListViewItemOverlayForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:202
    ("ListViewItemOverlaySecondaryForegroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:201
    ("ListViewItemPlaceholderBackground", R::Solid(C::Lit(0x51000000), 1.0)), // ListViewItem_themeresources.xaml:189 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("ListViewItemPlaceholderBackgroundThemeBrush", R::Solid(C::Lit(0xFF3D3D3D), 1.0)), // ListViewItem_themeresources.xaml:203
    ("ListViewItemPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x4D000000), 1.0)), // ListViewItem_themeresources.xaml:204
    ("ListViewItemReorderHintThemeOffset", R::Num(10.0)), // ListViewItem_themeresources.xaml:163
    ("ListViewItemReorderTargetThemeOpacity", R::Num(0.5)), // ListViewItem_themeresources.xaml:161
    ("ListViewItemReorderTargetThemeScale", R::Num(0.95)), // ListViewItem_themeresources.xaml:162
    ("ListViewItemReorderThemeOpacity", R::Num(0.8)), // ListViewItem_themeresources.xaml:160
    ("ListViewItemSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ListViewItem_themeresources.xaml:205
    ("ListViewItemSelectedBorderThemeThickness", R::Num(4.0)), // ListViewItem_themeresources.xaml:164
    ("ListViewItemSelectedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ListViewItem_themeresources.xaml:206
    ("ListViewItemSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ListViewItem_themeresources.xaml:207
    ("ListViewItemSelectedPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ListViewItem_themeresources.xaml:208
    ("ListViewItemSelectionCheckMarkVisualEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:192
    ("ListViewItemSelectionIndicatorBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ListViewItem_themeresources.xaml:227 -> Common_themeresources_any.xaml:329
    ("ListViewItemSelectionIndicatorCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ListViewItem_themeresources.xaml:212
    ("ListViewItemSelectionIndicatorDisabledBrush", R::Solid(C::Lit(0x37000000), 1.0)), // ListViewItem_themeresources.xaml:230 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("ListViewItemSelectionIndicatorPointerOverBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ListViewItem_themeresources.xaml:228 -> Common_themeresources_any.xaml:329
    ("ListViewItemSelectionIndicatorPressedBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ListViewItem_themeresources.xaml:229 -> Common_themeresources_any.xaml:329
    ("ListViewItemSelectionIndicatorVisualEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:209
    ("NavigationBackButtonHeight", R::Num(36.0)), // NavigationBackButton_themeresources.xaml:15
    ("NavigationBackButtonWidth", R::Num(40.0)), // NavigationBackButton_themeresources.xaml:14
    ("NavigationViewAutoSuggestAreaHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:211
    ("NavigationViewAutoSuggestBoxMargin", R::Thick([16.0, 0.0, 16.0, 0.0])), // NavigationView_themeresources.xaml:203
    ("NavigationViewBackButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationBackButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NavigationView_themeresources.xaml:238
    ("NavigationViewButtonBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // NavigationView_themeresources.xaml:131 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("NavigationViewButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:129 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // NavigationView_themeresources.xaml:130 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("NavigationViewButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // NavigationView_themeresources.xaml:134 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("NavigationViewButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:132 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:133 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NavigationViewButtonHolderGridMargin", R::Thick([0.0, 4.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:232
    ("NavigationViewCompactItemContentPresenterMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:252
    ("NavigationViewCompactItemSeparatorMargin", R::Thick([0.0, 3.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:248
    ("NavigationViewCompactPaneLength", R::Num(48.0)), // NavigationView_themeresources.xaml:208
    ("NavigationViewContentBackground", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // NavigationView_themeresources.xaml:74 -> Common_themeresources_any.xaml:354 -> Common_themeresources_any.xaml:264
    ("NavigationViewContentGridBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // NavigationView_themeresources.xaml:115 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("NavigationViewContentGridBorderThickness", R::Thick([1.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:234
    ("NavigationViewContentGridCornerRadius", R::Corner([8.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:263
    ("NavigationViewContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:241
    ("NavigationViewContentPresenterMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:240
    ("NavigationViewDefaultPaneBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // NavigationView_themeresources.xaml:71 -> AcrylicBrush_themeresources.xaml:96
    ("NavigationViewExpandedPaneBackground", R::Color(C::Lit(0x00F3F3F3))), // NavigationView_themeresources.xaml:72 -> Common_themeresources_any.xaml:278
    ("NavigationViewHeaderMargin", R::Thick([56.0, 44.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:239
    ("NavigationViewIconBoxWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:209
    ("NavigationViewItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:75 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBackgroundChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:79 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBackgroundCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:82 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBackgroundCheckedPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:80 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewItemBackgroundCheckedPressed", R::Solid(C::Lit(0x06000000), 1.0)), // NavigationView_themeresources.xaml:81 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("NavigationViewItemBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:78 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:76 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewItemBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // NavigationView_themeresources.xaml:77 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("NavigationViewItemBackgroundSelected", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:83 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:86 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x06000000), 1.0)), // NavigationView_themeresources.xaml:84 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("NavigationViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:85 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("NavigationViewItemBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:99 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:103 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:106 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:104 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:105 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:102 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:100 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:101 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushSelected", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:107 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushSelectedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:110 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushSelectedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:108 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderBrushSelectedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:109 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NavigationViewItemBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NavigationView_themeresources.xaml:226
    ("NavigationViewItemButtonMargin", R::Thick([4.0, 2.0, 4.0, 2.0])), // NavigationView_themeresources.xaml:228
    ("NavigationViewItemChildrenMenuFlyoutPadding", R::Thick([0.0, 2.0, 0.0, 2.0])), // NavigationView_themeresources.xaml:267
    ("NavigationViewItemContentPresenterMargin", R::Thick([4.0, -1.0, 8.0, -1.0])), // NavigationView_themeresources.xaml:251
    ("NavigationViewItemExpandChevronMargin", R::Thick([0.0, 0.0, -14.0, 0.0])), // NavigationView_themeresources.xaml:255
    ("NavigationViewItemExpandedGlyph", R::Str("\u{e70d}")), // NavigationView_themeresources.xaml:269
    ("NavigationViewItemExpandedGlyphFontSize", R::Num(8.0)), // NavigationView_themeresources.xaml:268
    ("NavigationViewItemForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:87 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundChecked", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:91 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundCheckedDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // NavigationView_themeresources.xaml:94 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("NavigationViewItemForegroundCheckedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:92 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundCheckedPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:93 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NavigationViewItemForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // NavigationView_themeresources.xaml:90 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("NavigationViewItemForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:88 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:89 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NavigationViewItemForegroundSelected", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:95 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundSelectedDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // NavigationView_themeresources.xaml:98 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("NavigationViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:96 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("NavigationViewItemForegroundSelectedPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:97 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NavigationViewItemHeaderForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:113 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NavigationViewItemIconBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:111 -> Common_themeresources.xaml:20
    ("NavigationViewItemInnerHeaderMargin", R::Thick([16.0, 0.0, 16.0, 0.0])), // NavigationView_themeresources.xaml:229
    ("NavigationViewItemMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:245
    ("NavigationViewItemOnLeftIconBoxHeight", R::Num(16.0)), // NavigationView_themeresources.xaml:219
    ("NavigationViewItemOnLeftIconBoxMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:227
    ("NavigationViewItemOnLeftMinHeight", R::Num(36.0)), // NavigationView_themeresources.xaml:217
    ("NavigationViewItemSeparatorForeground", R::Solid(C::Lit(0x0F000000), 1.0)), // NavigationView_themeresources.xaml:112 -> Common_themeresources_any.xaml:347 -> Common_themeresources_any.xaml:257
    ("NavigationViewItemSeparatorHeight", R::Num(1.0)), // NavigationView_themeresources.xaml:223
    ("NavigationViewItemSeparatorMargin", R::Thick([0.0, 3.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:247
    ("NavigationViewMinimalContentGridBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:235
    ("NavigationViewMinimalContentGridCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:265
    ("NavigationViewMinimalContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:242
    ("NavigationViewMinimalHeaderMargin", R::Thick([-24.0, 44.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:231
    ("NavigationViewPaneContentGridMargin", R::Thick([-1.0, 3.0, -1.0, 3.0])), // NavigationView_themeresources.xaml:233
    ("NavigationViewPaneHeaderRowMinHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:218
    ("NavigationViewPaneTitlePresenterMargin", R::Thick([8.0, 4.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:244
    ("NavigationViewSelectionIndicatorForeground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // NavigationView_themeresources.xaml:114 -> Common_themeresources_any.xaml:329
    ("NavigationViewSelectionIndicatorHeight", R::Num(16.0)), // NavigationView_themeresources.xaml:221
    ("NavigationViewSelectionIndicatorRadius", R::Num(2.0)), // NavigationView_themeresources.xaml:222
    ("NavigationViewSelectionIndicatorWidth", R::Num(3.0)), // NavigationView_themeresources.xaml:220
    ("NavigationViewToggleBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:225
    ("NavigationViewTopPaneBackground", R::Color(C::Lit(0x00F3F3F3))), // NavigationView_themeresources.xaml:73 -> Common_themeresources_any.xaml:278
    ("NavigationViewTopPaneHeight", R::Num(48.0)), // NavigationView_themeresources.xaml:210
    ("NumberBoxIconMargin", R::Thick([10.0, 0.0, 0.0, 0.0])), // NumberBox_themeresources.xaml:30
    ("NumberBoxMinWidth", R::Num(120.0)), // NumberBox_themeresources.xaml:34
    ("NumberBoxPopupBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // NumberBox_themeresources.xaml:6 -> AcrylicBrush_themeresources.xaml:95
    ("NumberBoxPopupBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // NumberBox_themeresources.xaml:7 -> Common_themeresources_any.xaml:345 -> Common_themeresources_any.xaml:255
    ("NumberBoxPopupBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NumberBox_themeresources.xaml:8
    ("NumberBoxPopupHorizonalOffset", R::Num(-21.0)), // NumberBox_themeresources.xaml:31
    ("NumberBoxPopupIndicatorForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // NumberBox_themeresources.xaml:5 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("NumberBoxPopupIndicatorMargin", R::Thick([0.0, 0.0, 8.0, 0.0])), // NumberBox_themeresources.xaml:35
    ("NumberBoxPopupShadowDepth", R::Num(16.0)), // NumberBox_themeresources.xaml:33
    ("NumberBoxPopupSpinButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NumberBox_themeresources.xaml:9 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("NumberBoxPopupSpinButtonBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // NumberBox_themeresources.xaml:10
    ("NumberBoxPopupSpinButtonStyle", R::Ext("NumberBoxPopupSpinButtonStyle")), // external
    ("NumberBoxPopupVerticalOffset", R::Num(-27.0)), // NumberBox_themeresources.xaml:32
    ("NumberBoxSpinButtonBorderThickness", R::Thick([0.0, 1.0, 1.0, 1.0])), // NumberBox_themeresources.xaml:29
    ("NumberBoxSpinButtonStyle", R::Ext("NumberBoxSpinButtonStyle")), // external
    ("OverlayCornerRadius", R::Corner([8.0, 8.0, 8.0, 8.0])), // CornerRadius_themeresources.xaml:14
    ("PaneOverlayShadowDepth", R::Num(16.0)), // NavigationView_themeresources.xaml:207
    ("PaneToggleButtonHeight", R::Num(36.0)), // NavigationView_themeresources.xaml:205
    ("PaneToggleButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:206
    ("ProgressBarBackground", R::Color(C::Lit(0x72000000))), // ProgressBar_themeresources.xaml:23 -> Common_themeresources_any.xaml:252
    ("ProgressBarBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // ProgressBar_themeresources.xaml:24 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ProgressBarBorderThemeThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // ProgressBar_themeresources.xaml:21
    ("ProgressBarCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ProgressBar_themeresources.xaml:31
    ("ProgressBarErrorForegroundColor", R::Color(C::Lit(0xFFC42B1C))), // ProgressBar_themeresources.xaml:26 -> Common_themeresources_any.xaml:282
    ("ProgressBarForeground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ProgressBar_themeresources.xaml:22 -> Common_themeresources_any.xaml:329
    ("ProgressBarMinHeight", R::Num(3.0)), // ProgressBar_themeresources.xaml:29
    ("ProgressBarPausedForegroundColor", R::Color(C::Lit(0xFF9D5D00))), // ProgressBar_themeresources.xaml:25 -> Common_themeresources_any.xaml:281
    ("ProgressBarTrackCornerRadius", R::Corner([0.5, 0.5, 0.5, 0.5])), // ProgressBar_themeresources.xaml:32
    ("ProgressBarTrackHeight", R::Num(1.0)), // ProgressBar_themeresources.xaml:30
    ("ProgressRingBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ProgressRing_themeresources.xaml:6 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ProgressRingForegroundThemeBrush", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ProgressRing_themeresources.xaml:5 -> Common_themeresources_any.xaml:329
    ("ProgressRingStrokeThickness", R::Num(4.0)), // ProgressRing_themeresources.xaml:17
    ("RadioButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:126 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:129 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:127 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBackgroundPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:128 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // RadioButton_themeresources.xaml:162
    ("RadioButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:130 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:133 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:131 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:132 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("RadioButtonBorderThemeBrush", R::Solid(C::Lit(0x45000000), 1.0)), // RadioButton_themeresources.xaml:163
    ("RadioButtonBorderThemeThickness", R::Num(1.0)), // RadioButton_themeresources.xaml:121
    ("RadioButtonCheckGlyphFill", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:150 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("RadioButtonCheckGlyphFillDisabled", R::Color(C::Lit(0xFFFFFFFF))), // RadioButton_themeresources.xaml:153 -> Common_themeresources_any.xaml:216
    ("RadioButtonCheckGlyphFillPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:151 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("RadioButtonCheckGlyphFillPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:152 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("RadioButtonCheckGlyphPointerOverSize", R::Num(14.0)), // RadioButton_themeresources.xaml:180
    ("RadioButtonCheckGlyphPressedOverSize", R::Num(10.0)), // RadioButton_themeresources.xaml:181
    ("RadioButtonCheckGlyphSize", R::Num(12.0)), // RadioButton_themeresources.xaml:179
    ("RadioButtonCheckGlyphStroke", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // RadioButton_themeresources.xaml:154 -> Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("RadioButtonCheckGlyphStrokeChecked", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:158 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("RadioButtonCheckGlyphStrokeCheckedDisabled", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // RadioButton_themeresources.xaml:161 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("RadioButtonCheckGlyphStrokeCheckedPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:159 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("RadioButtonCheckGlyphStrokeCheckedPressed", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:160 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("RadioButtonCheckGlyphStrokeDisabled", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // RadioButton_themeresources.xaml:157 -> Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("RadioButtonCheckGlyphStrokePointerOver", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // RadioButton_themeresources.xaml:155 -> Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("RadioButtonCheckGlyphStrokePressed", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // RadioButton_themeresources.xaml:156 -> Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("RadioButtonContentDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // RadioButton_themeresources.xaml:164
    ("RadioButtonContentForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:165
    ("RadioButtonContentPointerOverForegroundThemeBrush", R::Solid(C::Sys("SystemColorHighlightTextColor"), 1.0)), // RadioButton_themeresources.xaml:176
    ("RadioButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // RadioButton_themeresources.xaml:166
    ("RadioButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x26000000), 1.0)), // RadioButton_themeresources.xaml:167
    ("RadioButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // RadioButton_themeresources.xaml:168
    ("RadioButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // RadioButton_themeresources.xaml:122 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RadioButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // RadioButton_themeresources.xaml:125 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("RadioButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // RadioButton_themeresources.xaml:123 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RadioButtonForegroundPressed", R::Solid(C::Lit(0xE4000000), 1.0)), // RadioButton_themeresources.xaml:124 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RadioButtonForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:169
    ("RadioButtonOuterEllipseCheckedFill", R::Solid(C::Accent(Acc::Dark1), 1.0)), // RadioButton_themeresources.xaml:146 -> Common_themeresources_any.xaml:329
    ("RadioButtonOuterEllipseCheckedFillDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // RadioButton_themeresources.xaml:149 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("RadioButtonOuterEllipseCheckedFillPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // RadioButton_themeresources.xaml:147 -> Common_themeresources_any.xaml:330
    ("RadioButtonOuterEllipseCheckedFillPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // RadioButton_themeresources.xaml:148 -> Common_themeresources_any.xaml:331
    ("RadioButtonOuterEllipseCheckedStroke", R::Solid(C::Accent(Acc::Dark1), 1.0)), // RadioButton_themeresources.xaml:142 -> Common_themeresources_any.xaml:329
    ("RadioButtonOuterEllipseCheckedStrokeDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // RadioButton_themeresources.xaml:145 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("RadioButtonOuterEllipseCheckedStrokePointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // RadioButton_themeresources.xaml:143 -> Common_themeresources_any.xaml:330
    ("RadioButtonOuterEllipseCheckedStrokePressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // RadioButton_themeresources.xaml:144 -> Common_themeresources_any.xaml:331
    ("RadioButtonOuterEllipseFill", R::Solid(C::Lit(0x06000000), 1.0)), // RadioButton_themeresources.xaml:138 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("RadioButtonOuterEllipseFillDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:141 -> Common_themeresources_any.xaml:323 -> Common_themeresources_any.xaml:237
    ("RadioButtonOuterEllipseFillPointerOver", R::Solid(C::Lit(0x0F000000), 1.0)), // RadioButton_themeresources.xaml:139 -> Common_themeresources_any.xaml:321 -> Common_themeresources_any.xaml:235
    ("RadioButtonOuterEllipseFillPressed", R::Solid(C::Lit(0x18000000), 1.0)), // RadioButton_themeresources.xaml:140 -> Common_themeresources_any.xaml:322 -> Common_themeresources_any.xaml:236
    ("RadioButtonOuterEllipseStroke", R::Solid(C::Lit(0x72000000), 1.0)), // RadioButton_themeresources.xaml:134 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("RadioButtonOuterEllipseStrokeDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // RadioButton_themeresources.xaml:137 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("RadioButtonOuterEllipseStrokePointerOver", R::Solid(C::Lit(0x72000000), 1.0)), // RadioButton_themeresources.xaml:135 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("RadioButtonOuterEllipseStrokePressed", R::Solid(C::Lit(0x37000000), 1.0)), // RadioButton_themeresources.xaml:136 -> Common_themeresources_any.xaml:343 -> Common_themeresources_any.xaml:253
    ("RadioButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // RadioButton_themeresources.xaml:170
    ("RadioButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0x70000000), 1.0)), // RadioButton_themeresources.xaml:171
    ("RadioButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:172
    ("RadioButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:173
    ("RadioButtonPressedBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:174
    ("RadioButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:175
    ("RadioButtonsColumnSpacing", R::Num(7.0)), // RadioButtons_themeresources.xaml:17
    ("RadioButtonsHeaderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // RadioButtons_themeresources.xaml:5 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RadioButtonsHeaderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // RadioButtons_themeresources.xaml:6 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("RadioButtonsRowSpacing", R::Num(8.0)), // RadioButtons_themeresources.xaml:18
    ("RadioButtonsTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // RadioButtons_themeresources.xaml:19
    ("RatingControlCaptionForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // RatingControl_themeresources.xaml:23 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("RatingControlCaptionTopMargin", R::Num(-12.5)), // RatingControl_themeresources.xaml:41
    ("RatingControlDisabledSelectedForeground", R::Solid(C::Lit(0x5C000000), 1.0)), // RatingControl_themeresources.xaml:22 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("RatingControlFontSizeForRendering", R::Num(32.0)), // RatingControl_themeresources.xaml:39
    ("RatingControlItemSpacing", R::Num(8.0)), // RatingControl_themeresources.xaml:40
    ("RatingControlPlaceholderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // RatingControl_themeresources.xaml:18 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RatingControlPointerOverPlaceholderForeground", R::Solid(C::Lit(0x0F000000), 1.0)), // RatingControl_themeresources.xaml:19 -> Common_themeresources_any.xaml:321 -> Common_themeresources_any.xaml:235
    ("RatingControlPointerOverSelectedForeground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // RatingControl_themeresources.xaml:21 -> Common_themeresources_any.xaml:329
    ("RatingControlPointerOverUnselectedForeground", R::Solid(C::Lit(0x0F000000), 1.0)), // RatingControl_themeresources.xaml:20 -> Common_themeresources_any.xaml:321 -> Common_themeresources_any.xaml:235
    ("RatingControlSelectedForeground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // RatingControl_themeresources.xaml:17 -> Common_themeresources_any.xaml:329
    ("RatingControlUnselectedForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // RatingControl_themeresources.xaml:16 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("RepeatButtonBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:54 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("RepeatButtonBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // RepeatButton_themeresources.xaml:57 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("RepeatButtonBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // RepeatButton_themeresources.xaml:55 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("RepeatButtonBackgroundPressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // RepeatButton_themeresources.xaml:56 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("RepeatButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // RepeatButton_themeresources.xaml:62 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("RepeatButtonBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // RepeatButton_themeresources.xaml:65 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("RepeatButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // RepeatButton_themeresources.xaml:63 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("RepeatButtonBorderBrushPressed", R::Solid(C::Lit(0x0F000000), 1.0)), // RepeatButton_themeresources.xaml:64 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("RepeatButtonBorderThemeBrush", R::Solid(C::Lit(0x33000000), 1.0)), // RepeatButton_themeresources.xaml:66
    ("RepeatButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // RepeatButton_themeresources.xaml:53
    ("RepeatButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // RepeatButton_themeresources.xaml:67
    ("RepeatButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x1A000000), 1.0)), // RepeatButton_themeresources.xaml:68
    ("RepeatButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // RepeatButton_themeresources.xaml:69
    ("RepeatButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // RepeatButton_themeresources.xaml:58 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RepeatButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // RepeatButton_themeresources.xaml:61 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("RepeatButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // RepeatButton_themeresources.xaml:59 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("RepeatButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // RepeatButton_themeresources.xaml:60 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("RepeatButtonForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RepeatButton_themeresources.xaml:70
    ("RepeatButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xD1CDCDCD), 1.0)), // RepeatButton_themeresources.xaml:71
    ("RepeatButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RepeatButton_themeresources.xaml:72
    ("RepeatButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RepeatButton_themeresources.xaml:73
    ("RepeatButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:74
    ("RepeatButtonTemplate", R::Ext("RepeatButtonTemplate")), // external
    ("ScrollBarBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:119 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:121 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:120 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:123 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:125 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:124 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonArrowForeground", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:134 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarButtonArrowForegroundDisabled", R::Solid(C::Lit(0x51000000), 1.0)), // ScrollBar_themeresources.xaml:137 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("ScrollBarButtonArrowForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // ScrollBar_themeresources.xaml:135 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ScrollBarButtonArrowForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ScrollBar_themeresources.xaml:136 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ScrollBarButtonArrowIconFontSize", R::Num(8.0)), // ScrollBar_themeresources.xaml:186
    ("ScrollBarButtonArrowScalePressed", R::Num(0.875)), // ScrollBar_themeresources.xaml:187
    ("ScrollBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:126 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:129 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // ScrollBar_themeresources.xaml:127 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("ScrollBarButtonBackgroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:128 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:130 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:133 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:131 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:132 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarButtonForegroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:152
    ("ScrollBarButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:153
    ("ScrollBarButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:154
    ("ScrollBarButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ScrollBar_themeresources.xaml:155
    ("ScrollBarButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:156
    ("ScrollBarButtonPressedBorderThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:157
    ("ScrollBarButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:158
    ("ScrollBarColorChangeDuration", R::Str("00:00:00.083")), // ScrollBar_themeresources.xaml:175
    ("ScrollBarContractBeginTime", R::Str("00:00:00.50")), // ScrollBar_themeresources.xaml:189
    ("ScrollBarContractDelay", R::Str("00:00:02")), // ScrollBar_themeresources.xaml:178
    ("ScrollBarContractDuration", R::Str("00:00:00.167")), // ScrollBar_themeresources.xaml:176
    ("ScrollBarContractFinalKeyframe", R::Str("00:00:02.1")), // ScrollBar_themeresources.xaml:179
    ("ScrollBarCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ScrollBar_themeresources.xaml:190
    ("ScrollBarExpandBeginTime", R::Str("00:00:00.40")), // ScrollBar_themeresources.xaml:188
    ("ScrollBarExpandDuration", R::Str("00:00:00.167")), // ScrollBar_themeresources.xaml:173
    ("ScrollBarForeground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:122 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ScrollBarHorizontalDecreaseMargin", R::Thick([4.0, 0.0, 0.0, 0.0])), // ScrollBar_themeresources.xaml:195
    ("ScrollBarHorizontalIncreaseMargin", R::Thick([0.0, 0.0, 4.0, 0.0])), // ScrollBar_themeresources.xaml:196
    ("ScrollBarHorizontalThumbMinHeight", R::Num(8.0)), // ScrollBar_themeresources.xaml:184
    ("ScrollBarHorizontalThumbMinWidth", R::Num(30.0)), // ScrollBar_themeresources.xaml:183
    ("ScrollBarOpacityChangeDuration", R::Str("00:00:00.083")), // ScrollBar_themeresources.xaml:174
    ("ScrollBarPanningBackgroundThemeBrush", R::Solid(C::Lit(0xFFCDCDCD), 1.0)), // ScrollBar_themeresources.xaml:159
    ("ScrollBarPanningBorderThemeBrush", R::Solid(C::Lit(0x7D9A9A9A), 1.0)), // ScrollBar_themeresources.xaml:160
    ("ScrollBarPanningBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ScrollBar_themeresources.xaml:118
    ("ScrollBarPanningThumbBackground", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:150 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarPanningThumbBackgroundColor", R::Color(C::Lit(0x72000000))), // ScrollBar_themeresources.xaml:170 -> Common_themeresources_any.xaml:226
    ("ScrollBarPanningThumbBackgroundDisabled", R::Solid(C::Lit(0x51000000), 1.0)), // ScrollBar_themeresources.xaml:151 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("ScrollBarSize", R::Num(12.0)), // ScrollBar_themeresources.xaml:180
    ("ScrollBarThumbBackground", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:149 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarThumbBackgroundColor", R::Color(C::Lit(0x72000000))), // ScrollBar_themeresources.xaml:169 -> Common_themeresources_any.xaml:226
    ("ScrollBarThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFFCDCDCD), 1.0)), // ScrollBar_themeresources.xaml:161
    ("ScrollBarThumbBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:142 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ScrollBarThumbBorderThemeBrush", R::Solid(C::Lit(0x3B555555), 1.0)), // ScrollBar_themeresources.xaml:162
    ("ScrollBarThumbFill", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:138 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarThumbFillDisabled", R::Solid(C::Lit(0x51000000), 1.0)), // ScrollBar_themeresources.xaml:141 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("ScrollBarThumbFillPointerOver", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:139 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarThumbFillPressed", R::Solid(C::Lit(0x72000000), 1.0)), // ScrollBar_themeresources.xaml:140 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("ScrollBarThumbOffset", R::Num(2.0)), // ScrollBar_themeresources.xaml:177
    ("ScrollBarThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:163
    ("ScrollBarThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0x6BB7B7B7), 1.0)), // ScrollBar_themeresources.xaml:164
    ("ScrollBarThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:165
    ("ScrollBarThumbPressedBorderThemeBrush", R::Solid(C::Lit(0xED555555), 1.0)), // ScrollBar_themeresources.xaml:166
    ("ScrollBarThumbStrokeThickness", R::Num(6.0)), // ScrollBar_themeresources.xaml:185
    ("ScrollBarTrackBackgroundThemeBrush", R::Solid(C::Lit(0x59D5D5D5), 1.0)), // ScrollBar_themeresources.xaml:167
    ("ScrollBarTrackBorderThemeBrush", R::Solid(C::Lit(0x59D5D5D5), 1.0)), // ScrollBar_themeresources.xaml:168
    ("ScrollBarTrackBorderThemeThickness", R::Num(0.0)), // ScrollBar_themeresources.xaml:117
    ("ScrollBarTrackFill", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:143 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarTrackFillDisabled", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:145 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarTrackFillPointerOver", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:144 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarTrackStroke", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:146 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarTrackStrokeDisabled", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:148 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarTrackStrokePointerOver", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ScrollBar_themeresources.xaml:147 -> AcrylicBrush_themeresources.xaml:96
    ("ScrollBarVerticalDecreaseMargin", R::Thick([0.0, 4.0, 0.0, 0.0])), // ScrollBar_themeresources.xaml:197
    ("ScrollBarVerticalIncreaseMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ScrollBar_themeresources.xaml:198
    ("ScrollBarVerticalThumbMinHeight", R::Num(30.0)), // ScrollBar_themeresources.xaml:181
    ("ScrollBarVerticalThumbMinWidth", R::Num(8.0)), // ScrollBar_themeresources.xaml:182
    ("ScrollViewerScrollBarMargin", R::Thick([1.0, 1.0, 1.0, 1.0])), // ScrollViewer_themeresources.xaml:14
    ("ScrollViewerScrollBarSeparatorBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollViewer_themeresources.xaml:11 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ScrollViewerSeparatorContractBeginTime", R::Str("00:00:02.00")), // ScrollViewer_themeresources.xaml:17
    ("ScrollViewerSeparatorContractDelay", R::Str("00:00:02")), // ScrollViewer_themeresources.xaml:18
    ("ScrollViewerSeparatorContractDuration", R::Str("00:00:00.1")), // ScrollViewer_themeresources.xaml:19
    ("ScrollViewerSeparatorContractFinalKeyframe", R::Str("00:00:02.1")), // ScrollViewer_themeresources.xaml:20
    ("ScrollViewerSeparatorExpandBeginTime", R::Str("00:00:00.40")), // ScrollViewer_themeresources.xaml:15
    ("ScrollViewerSeparatorExpandDuration", R::Str("00:00:00.1")), // ScrollViewer_themeresources.xaml:16
    ("SettingsCardActionIconMargin", R::Thick([14.0, 0.0, 0.0, 0.0])), // SettingsCard.xaml:107
    ("SettingsCardActionIconMaxSize", R::Num(13.0)), // SettingsCard.xaml:108
    ("SettingsCardBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // SettingsCard.xaml:40 -> Common_themeresources_any.xaml:350 -> Common_themeresources_any.xaml:260
    ("SettingsCardBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // SettingsCard.xaml:46 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("SettingsCardBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // SettingsCard.xaml:42 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("SettingsCardBackgroundPressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // SettingsCard.xaml:44 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("SettingsCardBitmapIconDisabledOpacity", R::Num(0.4)), // SettingsCard.xaml:112
    ("SettingsCardBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // SettingsCard.xaml:58 -> Common_themeresources_any.xaml:340 -> Common_themeresources_any.xaml:250
    ("SettingsCardBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // SettingsCard.xaml:64 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("SettingsCardBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // SettingsCard.xaml:60 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("SettingsCardBorderBrushPressed", R::Solid(C::Lit(0x0F000000), 1.0)), // SettingsCard.xaml:62 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("SettingsCardBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // SettingsCard.xaml:98
    ("SettingsCardContentMinWidth", R::Num(120.0)), // SettingsCard.xaml:105
    ("SettingsCardDescriptionFontSize", R::Num(12.0)), // SettingsCard.xaml:102
    ("SettingsCardForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // SettingsCard.xaml:49 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("SettingsCardForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // SettingsCard.xaml:55 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("SettingsCardForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // SettingsCard.xaml:51 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("SettingsCardForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // SettingsCard.xaml:53 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("SettingsCardHeaderIconMargin", R::Thick([2.0, 0.0, 20.0, 0.0])), // SettingsCard.xaml:106
    ("SettingsCardHeaderIconMaxSize", R::Num(20.0)), // SettingsCard.xaml:103
    ("SettingsCardLeftIndention", R::Num(0.0)), // SettingsCard.xaml:104
    ("SettingsCardMinHeight", R::Num(68.0)), // SettingsCard.xaml:101
    ("SettingsCardMinWidth", R::Num(148.0)), // SettingsCard.xaml:100
    ("SettingsCardPadding", R::Thick([16.0, 16.0, 16.0, 16.0])), // SettingsCard.xaml:99
    ("SettingsCardVerticalHeaderContentSpacing", R::Num(8.0)), // SettingsCard.xaml:109
    ("SettingsCardWrapNoIconThreshold", R::Num(286.0)), // SettingsCard.xaml:111
    ("SettingsCardWrapThreshold", R::Num(476.0)), // SettingsCard.xaml:110
    ("SettingsExpanderChevronButtonHeight", R::Num(32.0)), // SettingsExpander.xaml:21
    ("SettingsExpanderChevronButtonWidth", R::Num(32.0)), // SettingsExpander.xaml:20
    ("SettingsExpanderChevronToolTip", R::Str("Show all settings")), // SettingsExpander.xaml:14
    ("SettingsExpanderContentMinHeight", R::Num(16.0)), // SettingsExpander.xaml:19
    ("SettingsExpanderHeaderPadding", R::Thick([16.0, 16.0, 4.0, 16.0])), // SettingsExpander.xaml:15
    ("SettingsExpanderItemBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // SettingsExpander.xaml:17
    ("SettingsExpanderItemPadding", R::Thick([58.0, 8.0, 44.0, 8.0])), // SettingsExpander.xaml:16
    ("SliderBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:137
    ("SliderBorderThemeThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // Slider_themeresources.xaml:111
    ("SliderContainerBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:114 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("SliderContainerBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:117 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("SliderContainerBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:115 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("SliderContainerBackgroundPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:116 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("SliderDisabledBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:138
    ("SliderHeaderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Slider_themeresources.xaml:132 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("SliderHeaderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // Slider_themeresources.xaml:133 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("SliderHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:158
    ("SliderHeaderThemeFontWeight", R::Str("Normal")), // Slider_themeresources.xaml:113
    ("SliderHeaderThemeMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // Slider_themeresources.xaml:112
    ("SliderHorizontalHeight", R::Num(32.0)), // Slider_themeresources.xaml:167
    ("SliderHorizontalThumbHeight", R::Num(18.0)), // Slider_themeresources.xaml:170
    ("SliderHorizontalThumbWidth", R::Num(18.0)), // Slider_themeresources.xaml:169
    ("SliderInlineTickBarFill", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:136 -> Common_themeresources_any.xaml:311 -> Common_themeresources_any.xaml:225
    ("SliderInnerThumbHeight", R::Num(12.0)), // Slider_themeresources.xaml:166
    ("SliderInnerThumbWidth", R::Num(12.0)), // Slider_themeresources.xaml:173
    ("SliderOuterThumbBackground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:123 -> Common_themeresources_any.xaml:314 -> Common_themeresources_any.xaml:228
    ("SliderOutsideTickBarThemeHeight", R::Num(4.0)), // Slider_themeresources.xaml:109
    ("SliderPostContentMargin", R::Num(14.0)), // Slider_themeresources.xaml:165
    ("SliderPreContentMargin", R::Num(14.0)), // Slider_themeresources.xaml:164
    ("SliderThumbBackground", R::Solid(C::Accent(Acc::Dark1), 1.0)), // Slider_themeresources.xaml:118 -> Common_themeresources_any.xaml:329
    ("SliderThumbBackgroundDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // Slider_themeresources.xaml:121 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("SliderThumbBackgroundPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // Slider_themeresources.xaml:119 -> Common_themeresources_any.xaml:330
    ("SliderThumbBackgroundPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // Slider_themeresources.xaml:120 -> Common_themeresources_any.xaml:331
    ("SliderThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:139
    ("SliderThumbBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // Slider_themeresources.xaml:122 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("SliderThumbBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:140
    ("SliderThumbCornerRadius", R::Corner([10.0, 10.0, 10.0, 10.0])), // Slider_themeresources.xaml:163
    ("SliderThumbDisabledBackgroundThemeBrush", R::Solid(C::Lit(0xFF7E7E7E), 1.0)), // Slider_themeresources.xaml:141
    ("SliderThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:142
    ("SliderThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:143
    ("SliderThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:144
    ("SliderThumbPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:145
    ("SliderThumbStyle", R::Ext("SliderThumbStyle")), // external
    ("SliderTickBarFill", R::Solid(C::Lit(0x72000000), 1.0)), // Slider_themeresources.xaml:134 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("SliderTickBarFillDisabled", R::Solid(C::Lit(0x51000000), 1.0)), // Slider_themeresources.xaml:135 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("SliderTickMarkInlineBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Slider_themeresources.xaml:146
    ("SliderTickMarkInlineDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Slider_themeresources.xaml:147
    ("SliderTickMarkOutsideDisabledForegroundThemeBrush", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // Slider_themeresources.xaml:149
    ("SliderTickmarkOutsideBackgroundThemeBrush", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // Slider_themeresources.xaml:148
    ("SliderTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // Slider_themeresources.xaml:161
    ("SliderTrackBackgroundThemeBrush", R::Solid(C::Lit(0x29FFFFFF), 1.0)), // Slider_themeresources.xaml:150
    ("SliderTrackCornerRadius", R::Corner([2.0, 2.0, 2.0, 2.0])), // Slider_themeresources.xaml:162
    ("SliderTrackDecreaseBackgroundThemeBrush", R::Solid(C::Lit(0xFF5B2EC5), 1.0)), // Slider_themeresources.xaml:151
    ("SliderTrackDecreaseDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x1FFFFFFF), 1.0)), // Slider_themeresources.xaml:152
    ("SliderTrackDecreasePointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF724BCD), 1.0)), // Slider_themeresources.xaml:153
    ("SliderTrackDecreasePressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF8152EF), 1.0)), // Slider_themeresources.xaml:154
    ("SliderTrackDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x29FFFFFF), 1.0)), // Slider_themeresources.xaml:155
    ("SliderTrackFill", R::Solid(C::Lit(0x72000000), 1.0)), // Slider_themeresources.xaml:124 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("SliderTrackFillDisabled", R::Solid(C::Lit(0x51000000), 1.0)), // Slider_themeresources.xaml:127 -> Common_themeresources_any.xaml:313 -> Common_themeresources_any.xaml:227
    ("SliderTrackFillPointerOver", R::Solid(C::Lit(0x72000000), 1.0)), // Slider_themeresources.xaml:125 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("SliderTrackFillPressed", R::Solid(C::Lit(0x72000000), 1.0)), // Slider_themeresources.xaml:126 -> Common_themeresources_any.xaml:312 -> Common_themeresources_any.xaml:226
    ("SliderTrackPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x46FFFFFF), 1.0)), // Slider_themeresources.xaml:156
    ("SliderTrackPressedBackgroundThemeBrush", R::Solid(C::Lit(0x59FFFFFF), 1.0)), // Slider_themeresources.xaml:157
    ("SliderTrackThemeHeight", R::Num(4.0)), // Slider_themeresources.xaml:110
    ("SliderTrackValueFill", R::Solid(C::Accent(Acc::Dark1), 1.0)), // Slider_themeresources.xaml:128 -> Common_themeresources_any.xaml:329
    ("SliderTrackValueFillDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // Slider_themeresources.xaml:131 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("SliderTrackValueFillPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // Slider_themeresources.xaml:129 -> Common_themeresources_any.xaml:330
    ("SliderTrackValueFillPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // Slider_themeresources.xaml:130 -> Common_themeresources_any.xaml:331
    ("SliderVerticalThumbHeight", R::Num(18.0)), // Slider_themeresources.xaml:172
    ("SliderVerticalThumbWidth", R::Num(18.0)), // Slider_themeresources.xaml:171
    ("SliderVerticalWidth", R::Num(32.0)), // Slider_themeresources.xaml:168
    ("SmokeFillColorDefault", R::Color(C::Lit(0x4D000000))), // Common_themeresources_any.xaml:263
    ("SmokeFillColorDefaultBrush", R::Solid(C::Lit(0x4D000000), 1.0)), // Common_themeresources_any.xaml:353 -> Common_themeresources_any.xaml:263
    ("SolidBackgroundFillColorBase", R::Color(C::Lit(0xFFF3F3F3))), // Common_themeresources_any.xaml:272
    ("SolidBackgroundFillColorBaseAlt", R::Color(C::Lit(0xFFDADADA))), // Common_themeresources_any.xaml:279
    ("SolidBackgroundFillColorBaseAltBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // Common_themeresources_any.xaml:368 -> Common_themeresources_any.xaml:279
    ("SolidBackgroundFillColorBaseBrush", R::Solid(C::Lit(0xFFF3F3F3), 1.0)), // Common_themeresources_any.xaml:362 -> Common_themeresources_any.xaml:272
    ("SolidBackgroundFillColorQuarternary", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:275
    ("SolidBackgroundFillColorQuarternaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:365 -> Common_themeresources_any.xaml:275
    ("SolidBackgroundFillColorQuinary", R::Color(C::Lit(0xFFFDFDFD))), // Common_themeresources_any.xaml:276
    ("SolidBackgroundFillColorQuinaryBrush", R::Solid(C::Lit(0xFFFDFDFD), 1.0)), // Common_themeresources_any.xaml:366 -> Common_themeresources_any.xaml:276
    ("SolidBackgroundFillColorSecondary", R::Color(C::Lit(0xFFEEEEEE))), // Common_themeresources_any.xaml:273
    ("SolidBackgroundFillColorSecondaryBrush", R::Solid(C::Lit(0xFFEEEEEE), 1.0)), // Common_themeresources_any.xaml:363 -> Common_themeresources_any.xaml:273
    ("SolidBackgroundFillColorSenary", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:277
    ("SolidBackgroundFillColorSenaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:367 -> Common_themeresources_any.xaml:277
    ("SolidBackgroundFillColorTertiary", R::Color(C::Lit(0xFFF9F9F9))), // Common_themeresources_any.xaml:274
    ("SolidBackgroundFillColorTertiaryBrush", R::Solid(C::Lit(0xFFF9F9F9), 1.0)), // Common_themeresources_any.xaml:364 -> Common_themeresources_any.xaml:274
    ("SolidBackgroundFillColorTransparent", R::Color(C::Lit(0x00F3F3F3))), // Common_themeresources_any.xaml:278
    ("SplitViewCompactPaneThemeLength", R::Num(48.0)), // SplitView_themeresources.xaml:28
    ("SplitViewLeftBorderThemeThickness", R::Thick([0.0, 0.0, 1.0, 0.0])), // SplitView_themeresources.xaml:29
    ("SplitViewLightDismissOverlayBackground", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // SplitView_themeresources.xaml:31 -> generic.xaml:4238 -> generic.xaml:4129
    ("SplitViewOpenPaneThemeLength", R::Num(320.0)), // SplitView_themeresources.xaml:27
    ("SplitViewPaneAnimationCloseDuration", R::Str("00:00:00.1")), // SplitView_themeresources.xaml:34
    ("SplitViewPaneAnimationOpenDuration", R::Str("00:00:00.2")), // SplitView_themeresources.xaml:32
    ("SplitViewPaneAnimationOpenPreDuration", R::Str("00:00:00.19999")), // SplitView_themeresources.xaml:33
    ("SplitViewPaneRootCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // SplitView_themeresources.xaml:35
    ("SplitViewRightBorderThemeThickness", R::Thick([1.0, 0.0, 0.0, 0.0])), // SplitView_themeresources.xaml:30
    ("SubtitleTextBlockFontSize", R::Num(20.0)), // TextBlock_themeresources.xaml:6
    ("SubtleButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:115 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("SubtleButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:118 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("SubtleButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // Button_themeresources.xaml:116 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("SubtleButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // Button_themeresources.xaml:117 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("SubtleButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:123 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("SubtleButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:126 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("SubtleButtonBorderBrushPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // Button_themeresources.xaml:124 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("SubtleButtonBorderBrushPressed", R::Solid(C::Lit(0x06000000), 1.0)), // Button_themeresources.xaml:125 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("SubtleButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // Button_themeresources.xaml:119 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("SubtleButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // Button_themeresources.xaml:122 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("SubtleButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // Button_themeresources.xaml:120 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("SubtleButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // Button_themeresources.xaml:121 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("SubtleFillColorDisabled", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:232
    ("SubtleFillColorDisabledBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:318 -> Common_themeresources_any.xaml:232
    ("SubtleFillColorSecondary", R::Color(C::Lit(0x09000000))), // Common_themeresources_any.xaml:230
    ("SubtleFillColorSecondaryBrush", R::Solid(C::Lit(0x09000000), 1.0)), // Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("SubtleFillColorTertiary", R::Color(C::Lit(0x06000000))), // Common_themeresources_any.xaml:231
    ("SubtleFillColorTertiaryBrush", R::Solid(C::Lit(0x06000000), 1.0)), // Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("SubtleFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:229
    ("SubtleFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("SurfaceStrokeColorDefault", R::Color(C::Lit(0x66757575))), // Common_themeresources_any.xaml:254
    ("SurfaceStrokeColorDefaultBrush", R::Solid(C::Lit(0x66757575), 1.0)), // Common_themeresources_any.xaml:344 -> Common_themeresources_any.xaml:254
    ("SurfaceStrokeColorFlyout", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:255
    ("SurfaceStrokeColorFlyoutBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:345 -> Common_themeresources_any.xaml:255
    ("SurfaceStrokeColorInverse", R::Color(C::Lit(0x15FFFFFF))), // Common_themeresources_any.xaml:256
    ("SurfaceStrokeColorInverseBrush", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // Common_themeresources_any.xaml:346 -> Common_themeresources_any.xaml:256
    ("SymbolThemeFontFamily", R::Str("Segoe Fluent Icons,Segoe MDL2 Assets")), // generic.xaml:3945
    ("SystemChromeAltHighColor", R::Color(C::Lit(0xFFFFFFFF))), // AcrylicBrush_themeresources.xaml:59
    ("SystemChromeAltMediumHighColor", R::Color(C::Lit(0xCCFFFFFF))), // AcrylicBrush_themeresources.xaml:58
    ("SystemChromeMediumHighColor", R::Color(C::Lit(0xFFE6E6E6))), // AcrylicBrush_themeresources.xaml:57
    ("SystemColorButtonFaceColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:408
    ("SystemColorButtonTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:409
    ("SystemColorGrayTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:413
    ("SystemColorHighlightColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:410
    ("SystemColorHighlightTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:411
    ("SystemColorHotlightColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:412
    ("SystemColorWindowColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:407
    ("SystemColorWindowTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:406
    ("SystemControlAccentAcrylicElementAccentMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Base), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Base), always_fallback: false })), // AcrylicBrush_themeresources.xaml:63
    ("SystemControlAccentAcrylicWindowAccentMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Base), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Base), always_fallback: false })), // AcrylicBrush_themeresources.xaml:62
    ("SystemControlAccentDark1AcrylicElementAccentDark1Brush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: None, fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:65
    ("SystemControlAccentDark1AcrylicWindowAccentDark1Brush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: None, fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:64
    ("SystemControlAccentDark2AcrylicElementAccentDark2MediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:67
    ("SystemControlAccentDark2AcrylicWindowAccentDark2MediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:66
    ("SystemControlAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:61 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlAcrylicElementMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:69 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:60 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlAcrylicWindowMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:68 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlAltHighAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:93 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4127
    ("SystemControlAltHighAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:92 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4127
    ("SystemControlAltLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:89 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4128
    ("SystemControlAltLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:88 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4128
    ("SystemControlAltMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:91 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4131
    ("SystemControlAltMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:90 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4131
    ("SystemControlBaseHighAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:73 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseHighAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:77 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseHighAcrylicElementMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:75 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseHighAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:72 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseHighAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:76 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseHighAcrylicWindowMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:74 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4132
    ("SystemControlBaseLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:85 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4133
    ("SystemControlBaseLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:84 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4133
    ("SystemControlBaseMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:87 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4136
    ("SystemControlBaseMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:86 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4136
    ("SystemControlChromeHighAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFCCCCCC), always_fallback: false })), // AcrylicBrush_themeresources.xaml:83 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4144
    ("SystemControlChromeHighAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFCCCCCC), always_fallback: false })), // AcrylicBrush_themeresources.xaml:82 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4144
    ("SystemControlChromeLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFF2F2F2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:79 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4145
    ("SystemControlChromeLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFF2F2F2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:78 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4145
    ("SystemControlChromeMediumAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:81 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlChromeMediumAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFE6E6E6), always_fallback: false })), // AcrylicBrush_themeresources.xaml:80 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4146
    ("SystemControlChromeMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFF2F2F2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:71 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4147
    ("SystemControlChromeMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFFFFFF), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFF2F2F2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:70 -> AcrylicBrush_themeresources.xaml:59 -> generic.xaml:4147
    ("SystemControlDescriptionTextForegroundBrush", R::Solid(C::Lit(0x99000000), 1.0)), // generic.xaml:4252 -> generic.xaml:4246 -> generic.xaml:4134
    ("SystemControlFocusVisualPrimaryBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // Common_themeresources.xaml:29 -> Common_themeresources_any.xaml:348 -> Common_themeresources_any.xaml:258
    ("SystemControlFocusVisualSecondaryBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources.xaml:30 -> Common_themeresources_any.xaml:349 -> Common_themeresources_any.xaml:259
    ("SystemControlForegroundAccentBrush", R::Solid(C::Accent(Acc::Base), 1.0)), // generic.xaml:4185
    ("SystemControlForegroundTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // generic.xaml:4203
    ("SystemControlHighlightListAccentMediumLowBrush", R::Solid(C::Accent(Acc::Base), 0.75)), // Common_themeresources.xaml:22
    ("SystemControlHighlightListAccentVeryHighBrush", R::Solid(C::Accent(Acc::Base), 0.9)), // Common_themeresources.xaml:21
    ("SystemControlPageBackgroundChromeLowBrush", R::Solid(C::Lit(0xFFF2F2F2), 1.0)), // generic.xaml:4242 -> generic.xaml:4145
    ("SystemControlTransientBorderBrush", R::Solid(C::Lit(0xFF000000), 0.14)), // AcrylicBrush_themeresources.xaml:94
    ("SystemControlTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources.xaml:20
    ("SystemControlTransparentColor", R::Color(C::Lit(0x00000000))), // Common_themeresources.xaml:19
    ("SystemFillColorAttentionBackground", R::Color(C::Lit(0x80F6F6F6))), // Common_themeresources_any.xaml:285
    ("SystemFillColorAttentionBackgroundBrush", R::Solid(C::Lit(0x80F6F6F6), 1.0)), // Common_themeresources_any.xaml:375 -> Common_themeresources_any.xaml:285
    ("SystemFillColorAttentionBrush", R::Solid(C::Accent(Acc::Base), 1.0)), // Common_themeresources_any.xaml:369
    ("SystemFillColorCaution", R::Color(C::Lit(0xFF9D5D00))), // Common_themeresources_any.xaml:281
    ("SystemFillColorCautionBackground", R::Color(C::Lit(0xFFFFF4CE))), // Common_themeresources_any.xaml:287
    ("SystemFillColorCautionBackgroundBrush", R::Solid(C::Lit(0xFFFFF4CE), 1.0)), // Common_themeresources_any.xaml:377 -> Common_themeresources_any.xaml:287
    ("SystemFillColorCautionBrush", R::Solid(C::Lit(0xFF9D5D00), 1.0)), // Common_themeresources_any.xaml:371 -> Common_themeresources_any.xaml:281
    ("SystemFillColorCritical", R::Color(C::Lit(0xFFC42B1C))), // Common_themeresources_any.xaml:282
    ("SystemFillColorCriticalBackground", R::Color(C::Lit(0xFFFDE7E9))), // Common_themeresources_any.xaml:288
    ("SystemFillColorCriticalBackgroundBrush", R::Solid(C::Lit(0xFFFDE7E9), 1.0)), // Common_themeresources_any.xaml:378 -> Common_themeresources_any.xaml:288
    ("SystemFillColorCriticalBrush", R::Solid(C::Lit(0xFFC42B1C), 1.0)), // Common_themeresources_any.xaml:372 -> Common_themeresources_any.xaml:282
    ("SystemFillColorNeutral", R::Color(C::Lit(0x72000000))), // Common_themeresources_any.xaml:283
    ("SystemFillColorNeutralBackground", R::Color(C::Lit(0x06000000))), // Common_themeresources_any.xaml:289
    ("SystemFillColorNeutralBackgroundBrush", R::Solid(C::Lit(0x06000000), 1.0)), // Common_themeresources_any.xaml:379 -> Common_themeresources_any.xaml:289
    ("SystemFillColorNeutralBrush", R::Solid(C::Lit(0x72000000), 1.0)), // Common_themeresources_any.xaml:373 -> Common_themeresources_any.xaml:283
    ("SystemFillColorSolidAttentionBackground", R::Color(C::Lit(0xFFF7F7F7))), // Common_themeresources_any.xaml:290
    ("SystemFillColorSolidAttentionBackgroundBrush", R::Solid(C::Lit(0xFFF7F7F7), 1.0)), // Common_themeresources_any.xaml:380 -> Common_themeresources_any.xaml:290
    ("SystemFillColorSolidNeutral", R::Color(C::Lit(0xFF8A8A8A))), // Common_themeresources_any.xaml:284
    ("SystemFillColorSolidNeutralBackground", R::Color(C::Lit(0xFFF3F3F3))), // Common_themeresources_any.xaml:291
    ("SystemFillColorSolidNeutralBackgroundBrush", R::Solid(C::Lit(0xFFF3F3F3), 1.0)), // Common_themeresources_any.xaml:381 -> Common_themeresources_any.xaml:291
    ("SystemFillColorSolidNeutralBrush", R::Solid(C::Lit(0xFF8A8A8A), 1.0)), // Common_themeresources_any.xaml:374 -> Common_themeresources_any.xaml:284
    ("SystemFillColorSuccess", R::Color(C::Lit(0xFF0F7B0F))), // Common_themeresources_any.xaml:280
    ("SystemFillColorSuccessBackground", R::Color(C::Lit(0xFFDFF6DD))), // Common_themeresources_any.xaml:286
    ("SystemFillColorSuccessBackgroundBrush", R::Solid(C::Lit(0xFFDFF6DD), 1.0)), // Common_themeresources_any.xaml:376 -> Common_themeresources_any.xaml:286
    ("SystemFillColorSuccessBrush", R::Solid(C::Lit(0xFF0F7B0F), 1.0)), // Common_themeresources_any.xaml:370 -> Common_themeresources_any.xaml:280
    ("TemporaryTextFillColorDisabled", R::Color(C::Lit(0x5C010101))), // TextBox_themeresources.xaml:129
    ("TextBoxBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:114
    ("TextBoxBorderThemeBrush", R::Solid(C::Lit(0xA3000000), 1.0)), // TextBox_themeresources.xaml:115
    ("TextBoxButtonBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:116
    ("TextBoxButtonBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:117
    ("TextBoxButtonForegroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // TextBox_themeresources.xaml:118
    ("TextBoxButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDEDEDE), 1.0)), // TextBox_themeresources.xaml:119
    ("TextBoxButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:120
    ("TextBoxButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:121
    ("TextBoxButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:122
    ("TextBoxButtonPressedBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:123
    ("TextBoxButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:124
    ("TextBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66CACACA), 1.0)), // TextBox_themeresources.xaml:125
    ("TextBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x26000000), 1.0)), // TextBox_themeresources.xaml:126
    ("TextBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFF666666), 1.0)), // TextBox_themeresources.xaml:127
    ("TextBoxForegroundHeaderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:112
    ("TextBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:128
    ("TextBoxIconFontSize", R::Num(12.0)), // TextBox_themeresources.xaml:177
    ("TextBoxInnerButtonMargin", R::Thick([0.0, 4.0, 4.0, 4.0])), // TextBox_themeresources.xaml:176
    ("TextBoxPlaceholderTextThemeBrush", R::Solid(C::Lit(0xAB000000), 1.0)), // TextBox_themeresources.xaml:113
    ("TextBoxTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // TextBox_themeresources.xaml:175
    ("TextControlBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // TextBox_themeresources.xaml:130 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("TextControlBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // TextBox_themeresources.xaml:133 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("TextControlBackgroundFocused", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:132 -> Common_themeresources_any.xaml:311 -> Common_themeresources_any.xaml:225
    ("TextControlBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // TextBox_themeresources.xaml:131 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("TextControlBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x72000000)), (1.0, C::Lit(0x0F000000))] })), // TextBox_themeresources.xaml:134 -> TextBox_themeresources.xaml:155 -> Common_themeresources_any.xaml:252 -> Common_themeresources_any.xaml:243
    ("TextControlBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // TextBox_themeresources.xaml:137 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("TextControlBorderBrushFocused", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(1.0, C::Accent(Acc::Dark1)), (1.0, C::Lit(0x0F000000))] })), // TextBox_themeresources.xaml:136 -> TextBox_themeresources.xaml:164 -> Common_themeresources_any.xaml:243
    ("TextControlBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x72000000)), (1.0, C::Lit(0x0F000000))] })), // TextBox_themeresources.xaml:135 -> TextBox_themeresources.xaml:155 -> Common_themeresources_any.xaml:252 -> Common_themeresources_any.xaml:243
    ("TextControlBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Common_themeresources.xaml:24
    ("TextControlBorderThemeThicknessFocused", R::Thick([1.0, 1.0, 1.0, 2.0])), // Common_themeresources.xaml:25
    ("TextControlButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // generic.xaml:4815 -> Common_themeresources.xaml:20
    ("TextControlButtonBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // TextBox_themeresources.xaml:147 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("TextControlButtonBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // TextBox_themeresources.xaml:148 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("TextControlButtonBorderBrush", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:149 -> Common_themeresources_any.xaml:224
    ("TextControlButtonBorderBrushPointerOver", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:150 -> Common_themeresources_any.xaml:224
    ("TextControlButtonBorderBrushPressed", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:151 -> Common_themeresources_any.xaml:224
    ("TextControlButtonForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // TextBox_themeresources.xaml:152 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextControlButtonForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // TextBox_themeresources.xaml:153 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextControlButtonForegroundPressed", R::Solid(C::Lit(0x72000000), 1.0)), // TextBox_themeresources.xaml:154 -> Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("TextControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x72000000)), (1.0, C::Lit(0x0F000000))] })), // TextBox_themeresources.xaml:155 -> Common_themeresources_any.xaml:252 -> Common_themeresources_any.xaml:243
    ("TextControlElevationBorderFocusedBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(1.0, C::Accent(Acc::Dark1)), (1.0, C::Lit(0x0F000000))] })), // TextBox_themeresources.xaml:164 -> Common_themeresources_any.xaml:243
    ("TextControlForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // TextBox_themeresources.xaml:138 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TextControlForegroundDisabled", R::Color(C::Lit(0x5C010101))), // TextBox_themeresources.xaml:141 -> TextBox_themeresources.xaml:129
    ("TextControlForegroundFocused", R::Solid(C::Lit(0xE4000000), 1.0)), // TextBox_themeresources.xaml:140 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TextControlForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // TextBox_themeresources.xaml:139 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TextControlHeaderForeground", R::Solid(C::Lit(0xFF000000), 1.0)), // generic.xaml:4812 -> generic.xaml:4188 -> generic.xaml:4132
    ("TextControlHeaderForegroundDisabled", R::Solid(C::Lit(0x66000000), 1.0)), // generic.xaml:4813 -> generic.xaml:4175 -> generic.xaml:4136
    ("TextControlPlaceholderForeground", R::Solid(C::Lit(0x9E000000), 1.0)), // TextBox_themeresources.xaml:142 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextControlPlaceholderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // TextBox_themeresources.xaml:145 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("TextControlPlaceholderForegroundFocused", R::Solid(C::Lit(0x9E000000), 1.0)), // TextBox_themeresources.xaml:144 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextControlPlaceholderForegroundPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // TextBox_themeresources.xaml:143 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextControlSelectionHighlightColor", R::Solid(C::Accent(Acc::Base), 1.0)), // TextBox_themeresources.xaml:146 -> Common_themeresources_any.xaml:328
    ("TextControlThemeMinHeight", R::Num(32.0)), // generic.xaml:4021
    ("TextControlThemeMinWidth", R::Num(64.0)), // generic.xaml:4022
    ("TextControlThemePadding", R::Thick([10.0, 5.0, 6.0, 6.0])), // Common_themeresources.xaml:26
    ("TextFillColorDisabled", R::Color(C::Lit(0x5C000000))), // Common_themeresources_any.xaml:212
    ("TextFillColorDisabledBrush", R::Solid(C::Lit(0x5C000000), 1.0)), // Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("TextFillColorInverse", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:213
    ("TextFillColorInverseBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:296 -> Common_themeresources_any.xaml:213
    ("TextFillColorPrimary", R::Color(C::Lit(0xE4000000))), // Common_themeresources_any.xaml:209
    ("TextFillColorPrimaryBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TextFillColorSecondary", R::Color(C::Lit(0x9E000000))), // Common_themeresources_any.xaml:210
    ("TextFillColorSecondaryBrush", R::Solid(C::Lit(0x9E000000), 1.0)), // Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TextFillColorTertiary", R::Color(C::Lit(0x72000000))), // Common_themeresources_any.xaml:211
    ("TextFillColorTertiaryBrush", R::Solid(C::Lit(0x72000000), 1.0)), // Common_themeresources_any.xaml:294 -> Common_themeresources_any.xaml:211
    ("TextOnAccentFillColorDisabled", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:218
    ("TextOnAccentFillColorDisabledBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("TextOnAccentFillColorPrimary", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:216
    ("TextOnAccentFillColorPrimaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("TextOnAccentFillColorSecondary", R::Color(C::Lit(0xB3FFFFFF))), // Common_themeresources_any.xaml:217
    ("TextOnAccentFillColorSecondaryBrush", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("TextOnAccentFillColorSelectedText", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:215
    ("TextOnAccentFillColorSelectedTextBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:301 -> Common_themeresources_any.xaml:215
    ("ThemeShadowIsUsingDropShadows", R::Bool(true)), // Common_themeresources.xaml:48
    ("TitleLargeTextBlockFontSize", R::Num(40.0)), // TextBlock_themeresources.xaml:8
    ("TitleTextBlockFontSize", R::Num(28.0)), // TextBlock_themeresources.xaml:7
    ("ToggleButtonBackground", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:123 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ToggleButtonBackgroundChecked", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ToggleButton_themeresources.xaml:127 -> Common_themeresources_any.xaml:329
    ("ToggleButtonBackgroundCheckedDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // ToggleButton_themeresources.xaml:130 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("ToggleButtonBackgroundCheckedPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // ToggleButton_themeresources.xaml:128 -> Common_themeresources_any.xaml:330
    ("ToggleButtonBackgroundCheckedPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // ToggleButton_themeresources.xaml:129 -> Common_themeresources_any.xaml:331
    ("ToggleButtonBackgroundDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ToggleButton_themeresources.xaml:126 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("ToggleButtonBackgroundIndeterminate", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:131 -> Common_themeresources_any.xaml:305 -> Common_themeresources_any.xaml:219
    ("ToggleButtonBackgroundIndeterminateDisabled", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ToggleButton_themeresources.xaml:134 -> Common_themeresources_any.xaml:309 -> Common_themeresources_any.xaml:223
    ("ToggleButtonBackgroundIndeterminatePointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // ToggleButton_themeresources.xaml:132 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("ToggleButtonBackgroundIndeterminatePressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ToggleButton_themeresources.xaml:133 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ToggleButtonBackgroundPointerOver", R::Solid(C::Lit(0x80F9F9F9), 1.0)), // ToggleButton_themeresources.xaml:124 -> Common_themeresources_any.xaml:306 -> Common_themeresources_any.xaml:220
    ("ToggleButtonBackgroundPressed", R::Solid(C::Lit(0x4DF9F9F9), 1.0)), // ToggleButton_themeresources.xaml:125 -> Common_themeresources_any.xaml:307 -> Common_themeresources_any.xaml:221
    ("ToggleButtonBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:159
    ("ToggleButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ToggleButton_themeresources.xaml:147 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushChecked", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // ToggleButton_themeresources.xaml:151 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("ToggleButtonBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:154 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ToggleButtonBorderBrushCheckedPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x66000000)), (1.0, C::Lit(0x14FFFFFF))] })), // ToggleButton_themeresources.xaml:152 -> Common_themeresources_any.xaml:397 -> Common_themeresources_any.xaml:246 -> Common_themeresources_any.xaml:245
    ("ToggleButtonBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:153 -> Common_themeresources_any.xaml:310 -> Common_themeresources_any.xaml:224
    ("ToggleButtonBorderBrushDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // ToggleButton_themeresources.xaml:150 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushIndeterminate", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ToggleButton_themeresources.xaml:155 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushIndeterminateDisabled", R::Solid(C::Lit(0x0F000000), 1.0)), // ToggleButton_themeresources.xaml:158 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushIndeterminatePointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ToggleButton_themeresources.xaml:156 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushIndeterminatePressed", R::Solid(C::Lit(0x0F000000), 1.0)), // ToggleButton_themeresources.xaml:157 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x29000000)), (1.0, C::Lit(0x0F000000))] })), // ToggleButton_themeresources.xaml:148 -> Common_themeresources_any.xaml:382 -> Common_themeresources_any.xaml:244 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderBrushPressed", R::Solid(C::Lit(0x0F000000), 1.0)), // ToggleButton_themeresources.xaml:149 -> Common_themeresources_any.xaml:333 -> Common_themeresources_any.xaml:243
    ("ToggleButtonBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:160
    ("ToggleButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ToggleButton_themeresources.xaml:121
    ("ToggleButtonCheckedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:161
    ("ToggleButtonCheckedBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:162
    ("ToggleButtonCheckedDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ToggleButton_themeresources.xaml:163
    ("ToggleButtonCheckedDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:164
    ("ToggleButtonCheckedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:165
    ("ToggleButtonCheckedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ToggleButton_themeresources.xaml:166
    ("ToggleButtonCheckedPointerOverBorderThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ToggleButton_themeresources.xaml:167
    ("ToggleButtonCheckedPressedBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:168
    ("ToggleButtonCheckedPressedBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:169
    ("ToggleButtonCheckedPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:170
    ("ToggleButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ToggleButton_themeresources.xaml:171
    ("ToggleButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ToggleButton_themeresources.xaml:172
    ("ToggleButtonForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleButton_themeresources.xaml:135 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleButtonForegroundChecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:139 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ToggleButtonForegroundCheckedDisabled", R::Color(C::Lit(0xFFFFFFFF))), // ToggleButton_themeresources.xaml:142 -> Common_themeresources_any.xaml:218
    ("ToggleButtonForegroundCheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:140 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ToggleButtonForegroundCheckedPressed", R::Solid(C::Lit(0xB3FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:141 -> Common_themeresources_any.xaml:303 -> Common_themeresources_any.xaml:217
    ("ToggleButtonForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ToggleButton_themeresources.xaml:138 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ToggleButtonForegroundIndeterminate", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleButton_themeresources.xaml:143 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleButtonForegroundIndeterminateDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ToggleButton_themeresources.xaml:146 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ToggleButtonForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleButton_themeresources.xaml:144 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleButtonForegroundIndeterminatePressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ToggleButton_themeresources.xaml:145 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ToggleButtonForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleButton_themeresources.xaml:136 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleButtonForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ToggleButton_themeresources.xaml:137 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ToggleButtonForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:173
    ("ToggleButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21000000), 1.0)), // ToggleButton_themeresources.xaml:174
    ("ToggleButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:175
    ("ToggleButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:176
    ("ToggleSwitchContainerBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:131 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("ToggleSwitchContainerBackgroundDisabled", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:134 -> Common_themeresources_any.xaml:229
    ("ToggleSwitchContainerBackgroundPointerOver", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:132 -> Common_themeresources_any.xaml:229
    ("ToggleSwitchContainerBackgroundPressed", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:133 -> Common_themeresources_any.xaml:229
    ("ToggleSwitchContentForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleSwitch_themeresources.xaml:127 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleSwitchContentForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ToggleSwitch_themeresources.xaml:128 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ToggleSwitchCurtainBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ToggleSwitch_themeresources.xaml:160
    ("ToggleSwitchCurtainDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:161
    ("ToggleSwitchCurtainPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ToggleSwitch_themeresources.xaml:162
    ("ToggleSwitchCurtainPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF7241E4), 1.0)), // ToggleSwitch_themeresources.xaml:163
    ("ToggleSwitchDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ToggleSwitch_themeresources.xaml:164
    ("ToggleSwitchFillOff", R::Solid(C::Lit(0x06000000), 1.0)), // ToggleSwitch_themeresources.xaml:135 -> Common_themeresources_any.xaml:320 -> Common_themeresources_any.xaml:234
    ("ToggleSwitchFillOffDisabled", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:138 -> Common_themeresources_any.xaml:237
    ("ToggleSwitchFillOffPointerOver", R::Color(C::Lit(0x0F000000))), // ToggleSwitch_themeresources.xaml:136 -> Common_themeresources_any.xaml:235
    ("ToggleSwitchFillOffPressed", R::Color(C::Lit(0x18000000))), // ToggleSwitch_themeresources.xaml:137 -> Common_themeresources_any.xaml:236
    ("ToggleSwitchFillOn", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ToggleSwitch_themeresources.xaml:143 -> Common_themeresources_any.xaml:329
    ("ToggleSwitchFillOnDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // ToggleSwitch_themeresources.xaml:146 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("ToggleSwitchFillOnPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // ToggleSwitch_themeresources.xaml:144 -> Common_themeresources_any.xaml:330
    ("ToggleSwitchFillOnPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // ToggleSwitch_themeresources.xaml:145 -> Common_themeresources_any.xaml:331
    ("ToggleSwitchForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:165
    ("ToggleSwitchHeaderDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ToggleSwitch_themeresources.xaml:166
    ("ToggleSwitchHeaderForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ToggleSwitch_themeresources.xaml:129 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToggleSwitchHeaderForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ToggleSwitch_themeresources.xaml:130 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ToggleSwitchHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:167
    ("ToggleSwitchKnobFillOff", R::Solid(C::Lit(0x9E000000), 1.0)), // ToggleSwitch_themeresources.xaml:151 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ToggleSwitchKnobFillOffDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // ToggleSwitch_themeresources.xaml:154 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("ToggleSwitchKnobFillOffPointerOver", R::Solid(C::Lit(0x9E000000), 1.0)), // ToggleSwitch_themeresources.xaml:152 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ToggleSwitchKnobFillOffPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // ToggleSwitch_themeresources.xaml:153 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("ToggleSwitchKnobFillOn", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:155 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ToggleSwitchKnobFillOnDisabled", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:158 -> Common_themeresources_any.xaml:304 -> Common_themeresources_any.xaml:218
    ("ToggleSwitchKnobFillOnPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:156 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ToggleSwitchKnobFillOnPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:157 -> Common_themeresources_any.xaml:302 -> Common_themeresources_any.xaml:216
    ("ToggleSwitchKnobStrokeOn", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.5, C::Lit(0x0F000000)), (0.7, C::Lit(0x29000000))] })), // ToggleSwitch_themeresources.xaml:159 -> Common_themeresources_any.xaml:391 -> Common_themeresources_any.xaml:243 -> Common_themeresources_any.xaml:244
    ("ToggleSwitchOnStrokeThickness", R::Num(0.0)), // ToggleSwitch_themeresources.xaml:125
    ("ToggleSwitchOuterBorderBorderThemeBrush", R::Solid(C::Lit(0x59000000), 1.0)), // ToggleSwitch_themeresources.xaml:168
    ("ToggleSwitchOuterBorderDisabledBorderThemeBrush", R::Solid(C::Lit(0x33000000), 1.0)), // ToggleSwitch_themeresources.xaml:169
    ("ToggleSwitchOuterBorderStrokeThickness", R::Num(1.0)), // ToggleSwitch_themeresources.xaml:126
    ("ToggleSwitchPostContentMargin", R::Num(10.0)), // ToggleSwitch_themeresources.xaml:187
    ("ToggleSwitchPreContentMargin", R::Num(10.0)), // ToggleSwitch_themeresources.xaml:186
    ("ToggleSwitchStrokeOff", R::Solid(C::Lit(0x72000000), 1.0)), // ToggleSwitch_themeresources.xaml:139 -> Common_themeresources_any.xaml:342 -> Common_themeresources_any.xaml:252
    ("ToggleSwitchStrokeOffDisabled", R::Color(C::Lit(0x37000000))), // ToggleSwitch_themeresources.xaml:142 -> Common_themeresources_any.xaml:253
    ("ToggleSwitchStrokeOffPointerOver", R::Color(C::Lit(0x72000000))), // ToggleSwitch_themeresources.xaml:140 -> Common_themeresources_any.xaml:252
    ("ToggleSwitchStrokeOffPressed", R::Color(C::Lit(0x72000000))), // ToggleSwitch_themeresources.xaml:141 -> Common_themeresources_any.xaml:252
    ("ToggleSwitchStrokeOn", R::Solid(C::Accent(Acc::Dark1), 1.0)), // ToggleSwitch_themeresources.xaml:147 -> Common_themeresources_any.xaml:329
    ("ToggleSwitchStrokeOnDisabled", R::Solid(C::Lit(0x37000000), 1.0)), // ToggleSwitch_themeresources.xaml:150 -> Common_themeresources_any.xaml:332 -> Common_themeresources_any.xaml:242
    ("ToggleSwitchStrokeOnPointerOver", R::Solid(C::Accent(Acc::Dark1), 0.9)), // ToggleSwitch_themeresources.xaml:148 -> Common_themeresources_any.xaml:330
    ("ToggleSwitchStrokeOnPressed", R::Solid(C::Accent(Acc::Dark1), 0.8)), // ToggleSwitch_themeresources.xaml:149 -> Common_themeresources_any.xaml:331
    ("ToggleSwitchThemeMinWidth", R::Num(154.0)), // ToggleSwitch_themeresources.xaml:188
    ("ToggleSwitchThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:170
    ("ToggleSwitchThumbBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:171
    ("ToggleSwitchThumbDisabledBackgroundThemeBrush", R::Solid(C::Lit(0xFF929292), 1.0)), // ToggleSwitch_themeresources.xaml:172
    ("ToggleSwitchThumbDisabledBorderThemeBrush", R::Solid(C::Lit(0xFF929292), 1.0)), // ToggleSwitch_themeresources.xaml:173
    ("ToggleSwitchThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:174
    ("ToggleSwitchThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:175
    ("ToggleSwitchThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:176
    ("ToggleSwitchThumbPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:177
    ("ToggleSwitchTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ToggleSwitch_themeresources.xaml:185
    ("ToggleSwitchTrackBackgroundThemeBrush", R::Solid(C::Lit(0x59000000), 1.0)), // ToggleSwitch_themeresources.xaml:178
    ("ToggleSwitchTrackBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:179
    ("ToggleSwitchTrackDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x1F000000), 1.0)), // ToggleSwitch_themeresources.xaml:180
    ("ToggleSwitchTrackPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x4A000000), 1.0)), // ToggleSwitch_themeresources.xaml:181
    ("ToggleSwitchTrackPressedBackgroundThemeBrush", R::Solid(C::Lit(0x42000000), 1.0)), // ToggleSwitch_themeresources.xaml:182
    ("ToolTipBackground", R::Solid(C::Lit(0xFFF2F2F2), 1.0)), // ToolTip_themeresources.xaml:32 -> generic.xaml:4168 -> generic.xaml:4147
    ("ToolTipBackgroundBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // ToolTip_themeresources.xaml:38 -> AcrylicBrush_themeresources.xaml:96
    ("ToolTipBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToolTip_themeresources.xaml:34
    ("ToolTipBorderBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // ToolTip_themeresources.xaml:33 -> Common_themeresources_any.xaml:345 -> Common_themeresources_any.xaml:255
    ("ToolTipBorderPadding", R::Thick([9.0, 6.0, 9.0, 8.0])), // ToolTip_themeresources.xaml:76
    ("ToolTipBorderThemeBrush", R::Solid(C::Lit(0xFF808080), 1.0)), // ToolTip_themeresources.xaml:35
    ("ToolTipBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ToolTip_themeresources.xaml:30
    ("ToolTipContentThemeFontSize", R::Num(12.0)), // ToolTip_themeresources.xaml:29
    ("ToolTipForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // ToolTip_themeresources.xaml:31 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToolTipForegroundBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // ToolTip_themeresources.xaml:37 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("ToolTipForegroundThemeBrush", R::Solid(C::Lit(0xFF666666), 1.0)), // ToolTip_themeresources.xaml:36
    ("ToolTipMaxWidth", R::Num(320.0)), // ToolTip_themeresources.xaml:77
    ("TopNavigationViewAutoSuggestBoxMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:204
    ("TopNavigationViewContentGridBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:236
    ("TopNavigationViewContentGridCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:264
    ("TopNavigationViewContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:243
    ("TopNavigationViewItemBackgroundPointerOver", R::Solid(C::Lit(0x09000000), 1.0)), // NavigationView_themeresources.xaml:123 -> Common_themeresources_any.xaml:316 -> Common_themeresources_any.xaml:230
    ("TopNavigationViewItemBackgroundPressed", R::Solid(C::Lit(0x06000000), 1.0)), // NavigationView_themeresources.xaml:124 -> Common_themeresources_any.xaml:317 -> Common_themeresources_any.xaml:231
    ("TopNavigationViewItemBackgroundSelected", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:125 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("TopNavigationViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:126 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("TopNavigationViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:127 -> Common_themeresources_any.xaml:315 -> Common_themeresources_any.xaml:229
    ("TopNavigationViewItemContentOnlyContentPresenterMargin", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:254
    ("TopNavigationViewItemContentOnlyExpandChevronMargin", R::Thick([-12.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:258
    ("TopNavigationViewItemContentPresenterMargin", R::Thick([8.0, -1.0, 12.0, -1.0])), // NavigationView_themeresources.xaml:253
    ("TopNavigationViewItemExpandChevronMargin", R::Thick([-16.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:256
    ("TopNavigationViewItemForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:116 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TopNavigationViewItemForegroundDisabled", R::Solid(C::Lit(0x5C000000), 1.0)), // NavigationView_themeresources.xaml:119 -> Common_themeresources_any.xaml:295 -> Common_themeresources_any.xaml:212
    ("TopNavigationViewItemForegroundPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:117 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TopNavigationViewItemForegroundPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:118 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TopNavigationViewItemForegroundSelected", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:120 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TopNavigationViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xE4000000), 1.0)), // NavigationView_themeresources.xaml:121 -> Common_themeresources_any.xaml:292 -> Common_themeresources_any.xaml:209
    ("TopNavigationViewItemForegroundSelectedPressed", R::Solid(C::Lit(0x9E000000), 1.0)), // NavigationView_themeresources.xaml:122 -> Common_themeresources_any.xaml:293 -> Common_themeresources_any.xaml:210
    ("TopNavigationViewItemIconOnlyExpandChevronMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:257
    ("TopNavigationViewItemInnerHeaderMargin", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:230
    ("TopNavigationViewItemMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:246
    ("TopNavigationViewItemOnOverflowContentPresenterMargin", R::Thick([12.0, 0.0, 20.0, 0.0])), // NavigationView_themeresources.xaml:259
    ("TopNavigationViewItemOnOverflowExpandChevronMargin", R::Thick([-4.0, 0.0, -8.0, 0.0])), // NavigationView_themeresources.xaml:261
    ("TopNavigationViewItemOnOverflowExpandChevronPadding", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:262
    ("TopNavigationViewItemOnOverflowNoIconContentPresenterMargin", R::Thick([16.0, 0.0, 20.0, 0.0])), // NavigationView_themeresources.xaml:260
    ("TopNavigationViewItemSeparatorForeground", R::Solid(C::Lit(0x0F000000), 1.0)), // NavigationView_themeresources.xaml:128 -> Common_themeresources_any.xaml:347 -> Common_themeresources_any.xaml:257
    ("TopNavigationViewItemSeparatorMargin", R::Thick([3.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:249
    ("TopNavigationViewItemSeparatorWidth", R::Num(1.0)), // NavigationView_themeresources.xaml:224
    ("TopNavigationViewOverflowButtonHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:214
    ("TopNavigationViewOverflowButtonMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:250
    ("TopNavigationViewOverflowButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:213
    ("TopNavigationViewOverflowMenuPadding", R::Thick([0.0, 2.0, 0.0, 2.0])), // NavigationView_themeresources.xaml:266
    ("TopNavigationViewPaneCustomContentMinWidth", R::Num(48.0)), // NavigationView_themeresources.xaml:212
    ("TopNavigationViewSettingsButtonHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:216
    ("TopNavigationViewSettingsButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:215
    ("TopNavigationViewTopNavGridMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:237
    ("UseSystemFocusVisuals", R::Bool(true)), // Common_themeresources.xaml:23
    ("VerticalDecrementTemplate", R::Ext("VerticalDecrementTemplate")), // external
    ("VerticalIncrementTemplate", R::Ext("VerticalIncrementTemplate")), // external
    ("VerticalThumbTemplate", R::Ext("VerticalThumbTemplate")), // external
];
pub static RES_DARK: &[(&str, R)] = &[
    ("AccentAcrylicBackgroundFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.8, luminosity: Some(0.8), fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:51
    ("AccentAcrylicBackgroundFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: Some(0.8), fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:49
    ("AccentAcrylicInAppFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.8, luminosity: Some(0.8), fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:52
    ("AccentAcrylicInAppFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: Some(0.8), fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:50
    ("AccentButtonBackground", R::Solid(C::Accent(Acc::Light2), 1.0)), // Button_themeresources.xaml:5 -> Common_themeresources_any.xaml:125
    ("AccentButtonBackgroundDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // Button_themeresources.xaml:8 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("AccentButtonBackgroundPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // Button_themeresources.xaml:6 -> Common_themeresources_any.xaml:126
    ("AccentButtonBackgroundPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // Button_themeresources.xaml:7 -> Common_themeresources_any.xaml:127
    ("AccentButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Button_themeresources.xaml:13 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("AccentButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:16 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AccentButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Button_themeresources.xaml:14 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("AccentButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:15 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AccentButtonForeground", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:9 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("AccentButtonForegroundDisabled", R::Color(C::Lit(0x87FFFFFF))), // Button_themeresources.xaml:12 -> Common_themeresources_any.xaml:14
    ("AccentButtonForegroundPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:10 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("AccentButtonForegroundPressed", R::Solid(C::Lit(0x80000000), 1.0)), // Button_themeresources.xaml:11 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("AccentControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("AccentFillColorDefaultBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // Common_themeresources_any.xaml:125
    ("AccentFillColorDisabled", R::Color(C::Lit(0x28FFFFFF))), // Common_themeresources_any.xaml:38
    ("AccentFillColorDisabledBrush", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("AccentFillColorSecondaryBrush", R::Solid(C::Accent(Acc::Light2), 0.9)), // Common_themeresources_any.xaml:126
    ("AccentFillColorSelectedTextBackgroundBrush", R::Solid(C::Accent(Acc::Base), 1.0)), // Common_themeresources_any.xaml:124
    ("AccentFillColorTertiaryBrush", R::Solid(C::Accent(Acc::Light2), 0.8)), // Common_themeresources_any.xaml:127
    ("AccentTextFillColorDisabled", R::Color(C::Lit(0x5DFFFFFF))), // Common_themeresources_any.xaml:10
    ("AccentTextFillColorDisabledBrush", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Common_themeresources_any.xaml:96 -> Common_themeresources_any.xaml:10
    ("AccentTextFillColorPrimaryBrush", R::Solid(C::Accent(Acc::Light3), 1.0)), // Common_themeresources_any.xaml:93
    ("AccentTextFillColorSecondaryBrush", R::Solid(C::Accent(Acc::Light3), 1.0)), // Common_themeresources_any.xaml:94
    ("AccentTextFillColorTertiaryBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // Common_themeresources_any.xaml:95
    ("AcrylicBackgroundFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF202020), tint_opacity: 0.5, luminosity: Some(0.96), fallback: C::Lit(0xFF1C1C1C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:47
    ("AcrylicBackgroundFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:43
    ("AcrylicBackgroundFillColorDefaultInverseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // AcrylicBrush_themeresources.xaml:45
    ("AcrylicInAppFillColorBaseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF202020), tint_opacity: 0.5, luminosity: Some(0.96), fallback: C::Lit(0xFF1C1C1C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:48
    ("AcrylicInAppFillColorDefaultBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // AcrylicBrush_themeresources.xaml:44
    ("AcrylicInAppFillColorDefaultInverseBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFFFCFCFC), tint_opacity: 0.0, luminosity: Some(0.85), fallback: C::Lit(0xFFF9F9F9), always_fallback: false })), // AcrylicBrush_themeresources.xaml:46
    ("AppBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:5 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("AppBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("AppBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:6 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("AppBarButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:7 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("AppBarButtonBackgroundSubMenuOpened", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:21 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("AppBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:13 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AppBarButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:16 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AppBarButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:14 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AppBarButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:15 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AppBarButtonBorderBrushSubMenuOpened", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:24 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("AppBarButtonContentViewboxCollapsedMargin", R::Thick([0.0, 16.0, 0.0, 2.0])), // AppBarButton_themeresources.xaml:115
    ("AppBarButtonContentViewboxCompactMargin", R::Thick([0.0, 12.0, 0.0, 12.0])), // AppBarButton_themeresources.xaml:114
    ("AppBarButtonContentViewboxMargin", R::Thick([12.0, 16.0, 0.0, 10.0])), // AppBarButton_themeresources.xaml:113
    ("AppBarButtonFlyoutGlyph", R::Str("\u{e974}")), // AppBarButton_themeresources.xaml:31
    ("AppBarButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:9 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("AppBarButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:12 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("AppBarButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:10 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("AppBarButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:11 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonForegroundSubMenuOpened", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:22 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("AppBarButtonInnerBorderCompactMargin", R::Thick([2.0, 6.0, 2.0, 22.0])), // AppBarButton_themeresources.xaml:121
    ("AppBarButtonInnerBorderMargin", R::Thick([2.0, 6.0, 2.0, 6.0])), // AppBarButton_themeresources.xaml:120
    ("AppBarButtonInnerBorderOverflowMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // AppBarButton_themeresources.xaml:122
    ("AppBarButtonKeyboardAcceleratorTextForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:17 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonKeyboardAcceleratorTextForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:20 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("AppBarButtonKeyboardAcceleratorTextForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:18 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonKeyboardAcceleratorTextForegroundPressed", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:19 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("AppBarButtonKeyboardAcceleratorTextForegroundSubMenuOpened", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:23 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonLabelFontSize", R::Num(12.0)), // AppBarButton_themeresources.xaml:33
    ("AppBarButtonOverflowFlyoutGlyph", R::Str("\u{e974}")), // AppBarButton_themeresources.xaml:32
    ("AppBarButtonOverflowTextLabelPadding", R::Thick([0.0, 5.0, 0.0, 8.0])), // AppBarButton_themeresources.xaml:117
    ("AppBarButtonOverflowTextTouchMargin", R::Thick([0.0, 9.0, 0.0, 12.0])), // AppBarButton_themeresources.xaml:116
    ("AppBarButtonSecondarySubItemChevronFontSize", R::Num(12.0)), // AppBarButton_themeresources.xaml:35
    ("AppBarButtonSecondarySubItemChevronMargin", R::Thick([0.0, 0.0, 16.0, 0.0])), // AppBarButton_themeresources.xaml:38
    ("AppBarButtonSubItemChevronFontSize", R::Num(8.0)), // AppBarButton_themeresources.xaml:34
    ("AppBarButtonSubItemChevronForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:25 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonSubItemChevronForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // AppBarButton_themeresources.xaml:29 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("AppBarButtonSubItemChevronForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:26 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonSubItemChevronForegroundPressed", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:27 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("AppBarButtonSubItemChevronForegroundSubMenuOpened", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // AppBarButton_themeresources.xaml:28 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("AppBarButtonSubItemChevronLabelOnRightMargin", R::Thick([-7.0, 20.0, 12.0, 0.0])), // AppBarButton_themeresources.xaml:37
    ("AppBarButtonSubItemChevronMargin", R::Thick([-23.0, 20.0, 12.0, 0.0])), // AppBarButton_themeresources.xaml:36
    ("AppBarButtonTextLabelMargin", R::Thick([2.0, 0.0, 2.0, 8.0])), // AppBarButton_themeresources.xaml:118
    ("AppBarButtonTextLabelOnRightMargin", R::Thick([8.0, 16.0, 12.0, 10.0])), // AppBarButton_themeresources.xaml:119
    ("ApplicationPageBackgroundThemeBrush", R::Solid(C::Lit(0xFF202020), 1.0)), // Common_themeresources.xaml:13 -> Common_themeresources_any.xaml:68
    ("BodyLargeTextBlockFontSize", R::Num(18.0)), // TextBlock_themeresources.xaml:5
    ("BodyTextBlockFontSize", R::Num(14.0)), // TextBlock_themeresources.xaml:4
    ("ButtonBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Button_themeresources.xaml:30 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ButtonBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // Button_themeresources.xaml:33 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("ButtonBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // Button_themeresources.xaml:31 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("ButtonBackgroundPressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Button_themeresources.xaml:32 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ButtonBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:42
    ("ButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // Button_themeresources.xaml:38 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ButtonBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // Button_themeresources.xaml:41 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // Button_themeresources.xaml:39 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ButtonBorderBrushPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // Button_themeresources.xaml:40 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ButtonBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:43
    ("ButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Button_themeresources.xaml:29
    ("ButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:44
    ("ButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // Button_themeresources.xaml:45
    ("ButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // Button_themeresources.xaml:46
    ("ButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:34 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Button_themeresources.xaml:37 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:35 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // Button_themeresources.xaml:36 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ButtonForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:47
    ("ButtonPadding", R::Thick([11.0, 5.0, 11.0, 6.0])), // Button_themeresources.xaml:152
    ("ButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21FFFFFF), 1.0)), // Button_themeresources.xaml:48
    ("ButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:49
    ("ButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:50
    ("ButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Button_themeresources.xaml:51
    ("CaptionTextBlockFontSize", R::Num(12.0)), // TextBlock_themeresources.xaml:3
    ("CardBackgroundFillColorDefault", R::Color(C::Lit(0x0DFFFFFF))), // Common_themeresources_any.xaml:56
    ("CardBackgroundFillColorDefaultBrush", R::Solid(C::Lit(0x0DFFFFFF), 1.0)), // Common_themeresources_any.xaml:146 -> Common_themeresources_any.xaml:56
    ("CardBackgroundFillColorSecondary", R::Color(C::Lit(0x08FFFFFF))), // Common_themeresources_any.xaml:57
    ("CardBackgroundFillColorSecondaryBrush", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Common_themeresources_any.xaml:147 -> Common_themeresources_any.xaml:57
    ("CardBackgroundFillColorTertiary", R::Color(C::Lit(0x12FFFFFF))), // Common_themeresources_any.xaml:58
    ("CardBackgroundFillColorTertiaryBrush", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // Common_themeresources_any.xaml:148 -> Common_themeresources_any.xaml:58
    ("CardStrokeColorDefault", R::Color(C::Lit(0x19000000))), // Common_themeresources_any.xaml:46
    ("CardStrokeColorDefaultBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("CardStrokeColorDefaultSolid", R::Color(C::Lit(0xFF1C1C1C))), // Common_themeresources_any.xaml:47
    ("CardStrokeColorDefaultSolidBrush", R::Solid(C::Lit(0xFF1C1C1C), 1.0)), // Common_themeresources_any.xaml:137 -> Common_themeresources_any.xaml:47
    ("CheckBoxBackgroundChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:21 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:24 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:22 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:23 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundIndeterminate", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:25 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundIndeterminateDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:28 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundIndeterminatePointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:26 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundIndeterminatePressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:27 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // CheckBox_themeresources.xaml:77
    ("CheckBoxBackgroundUnchecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:17 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:20 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundUncheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:18 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBackgroundUncheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:19 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:33 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:36 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:34 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:35 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushIndeterminate", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:37 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushIndeterminateDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:40 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushIndeterminatePointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:38 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushIndeterminatePressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:39 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushUnchecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:29 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:32 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushUncheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:30 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderBrushUncheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:31 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CheckBoxBorderThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // CheckBox_themeresources.xaml:78
    ("CheckBoxBorderThickness", R::Num(1.0)), // CheckBox_themeresources.xaml:269
    ("CheckBoxCheckBackgroundFillChecked", R::Solid(C::Accent(Acc::Light2), 1.0)), // CheckBox_themeresources.xaml:57 -> Common_themeresources_any.xaml:125
    ("CheckBoxCheckBackgroundFillCheckedDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:60 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("CheckBoxCheckBackgroundFillCheckedPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // CheckBox_themeresources.xaml:58 -> Common_themeresources_any.xaml:126
    ("CheckBoxCheckBackgroundFillCheckedPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // CheckBox_themeresources.xaml:59 -> Common_themeresources_any.xaml:127
    ("CheckBoxCheckBackgroundFillIndeterminate", R::Solid(C::Accent(Acc::Light2), 1.0)), // CheckBox_themeresources.xaml:61 -> Common_themeresources_any.xaml:125
    ("CheckBoxCheckBackgroundFillIndeterminateDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:64 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("CheckBoxCheckBackgroundFillIndeterminatePointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // CheckBox_themeresources.xaml:62 -> Common_themeresources_any.xaml:126
    ("CheckBoxCheckBackgroundFillIndeterminatePressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // CheckBox_themeresources.xaml:63 -> Common_themeresources_any.xaml:127
    ("CheckBoxCheckBackgroundFillUnchecked", R::Solid(C::Lit(0x19000000), 1.0)), // CheckBox_themeresources.xaml:53 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("CheckBoxCheckBackgroundFillUncheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CheckBox_themeresources.xaml:56 -> Common_themeresources_any.xaml:119 -> Common_themeresources_any.xaml:33
    ("CheckBoxCheckBackgroundFillUncheckedPointerOver", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // CheckBox_themeresources.xaml:54 -> Common_themeresources_any.xaml:117 -> Common_themeresources_any.xaml:31
    ("CheckBoxCheckBackgroundFillUncheckedPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // CheckBox_themeresources.xaml:55 -> Common_themeresources_any.xaml:118 -> Common_themeresources_any.xaml:32
    ("CheckBoxCheckBackgroundStrokeChecked", R::Solid(C::Accent(Acc::Light2), 1.0)), // CheckBox_themeresources.xaml:45 -> Common_themeresources_any.xaml:125
    ("CheckBoxCheckBackgroundStrokeCheckedDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:48 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("CheckBoxCheckBackgroundStrokeCheckedPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // CheckBox_themeresources.xaml:46 -> Common_themeresources_any.xaml:126
    ("CheckBoxCheckBackgroundStrokeCheckedPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // CheckBox_themeresources.xaml:47 -> Common_themeresources_any.xaml:127
    ("CheckBoxCheckBackgroundStrokeIndeterminate", R::Solid(C::Accent(Acc::Light2), 1.0)), // CheckBox_themeresources.xaml:49 -> Common_themeresources_any.xaml:125
    ("CheckBoxCheckBackgroundStrokeIndeterminateDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:52 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("CheckBoxCheckBackgroundStrokeIndeterminatePointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // CheckBox_themeresources.xaml:50 -> Common_themeresources_any.xaml:126
    ("CheckBoxCheckBackgroundStrokeIndeterminatePressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // CheckBox_themeresources.xaml:51 -> Common_themeresources_any.xaml:127
    ("CheckBoxCheckBackgroundStrokeUnchecked", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // CheckBox_themeresources.xaml:41 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("CheckBoxCheckBackgroundStrokeUncheckedDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:44 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("CheckBoxCheckBackgroundStrokeUncheckedPointerOver", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // CheckBox_themeresources.xaml:42 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("CheckBoxCheckBackgroundStrokeUncheckedPressed", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CheckBox_themeresources.xaml:43 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("CheckBoxCheckGlyphForegroundChecked", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:69 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundCheckedDisabled", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CheckBox_themeresources.xaml:72 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("CheckBoxCheckGlyphForegroundCheckedPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:70 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundCheckedPressed", R::Solid(C::Lit(0x80000000), 1.0)), // CheckBox_themeresources.xaml:71 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("CheckBoxCheckGlyphForegroundIndeterminate", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:73 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundIndeterminateDisabled", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CheckBox_themeresources.xaml:76 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("CheckBoxCheckGlyphForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:74 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundIndeterminatePressed", R::Solid(C::Lit(0x80000000), 1.0)), // CheckBox_themeresources.xaml:75 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("CheckBoxCheckGlyphForegroundUnchecked", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:65 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundUncheckedDisabled", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CheckBox_themeresources.xaml:68 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("CheckBoxCheckGlyphForegroundUncheckedPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:66 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckGlyphForegroundUncheckedPressed", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:67 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CheckBoxCheckedGlyph", R::Str("\u{e73e}")), // CheckBox_themeresources.xaml:276
    ("CheckBoxContentDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // CheckBox_themeresources.xaml:79
    ("CheckBoxContentForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:80
    ("CheckBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // CheckBox_themeresources.xaml:81
    ("CheckBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // CheckBox_themeresources.xaml:82
    ("CheckBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // CheckBox_themeresources.xaml:83
    ("CheckBoxFocusVisualMargin", R::Thick([-7.0, -3.0, -7.0, -3.0])), // CheckBox_themeresources.xaml:275
    ("CheckBoxForegroundChecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:9 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundCheckedDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // CheckBox_themeresources.xaml:12 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("CheckBoxForegroundCheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:10 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundCheckedPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:11 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundIndeterminate", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:13 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundIndeterminateDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // CheckBox_themeresources.xaml:16 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("CheckBoxForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:14 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundIndeterminatePressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:15 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:84
    ("CheckBoxForegroundUnchecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:5 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundUncheckedDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // CheckBox_themeresources.xaml:8 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("CheckBoxForegroundUncheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:6 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxForegroundUncheckedPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CheckBoxGlyphSize", R::Num(12.0)), // CheckBox_themeresources.xaml:271
    ("CheckBoxHeight", R::Num(32.0)), // CheckBox_themeresources.xaml:272
    ("CheckBoxIndeterminateGlyph", R::Str("\u{e9ae}")), // CheckBox_themeresources.xaml:277
    ("CheckBoxMinWidth", R::Num(120.0)), // CheckBox_themeresources.xaml:273
    ("CheckBoxPadding", R::Thick([8.0, 5.0, 0.0, 0.0])), // CheckBox_themeresources.xaml:274
    ("CheckBoxPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // CheckBox_themeresources.xaml:85
    ("CheckBoxPointerOverBorderThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // CheckBox_themeresources.xaml:86
    ("CheckBoxPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:87
    ("CheckBoxPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:88
    ("CheckBoxPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CheckBox_themeresources.xaml:89
    ("CheckBoxPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // CheckBox_themeresources.xaml:90
    ("CheckBoxSize", R::Num(20.0)), // CheckBox_themeresources.xaml:270
    ("CircleElevationBorderBrush", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ClickableSettingsExpanderItemPadding", R::Thick([58.0, 8.0, 16.0, 8.0])), // SettingsExpander.xaml:18
    ("ComboBoxArrowDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ComboBox_themeresources.xaml:66
    ("ComboBoxArrowForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:67
    ("ComboBoxArrowPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:68
    ("ComboBoxArrowThemeFontSize", R::Num(21.0)), // ComboBox_themeresources.xaml:320
    ("ComboBoxBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:32 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ComboBoxBackgroundBorderBrushFocused", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:38 -> Common_themeresources_any.xaml:144 -> Common_themeresources_any.xaml:54
    ("ComboBoxBackgroundBorderBrushUnfocused", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ComboBox_themeresources.xaml:39 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ComboBoxBackgroundBorderThicknessFocused", R::Thick([2.0, 2.0, 2.0, 2.0])), // ComboBox_themeresources.xaml:338
    ("ComboBoxBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // ComboBox_themeresources.xaml:35 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("ComboBoxBackgroundFocused", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:37 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ComboBoxBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // ComboBox_themeresources.xaml:33 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("ComboBoxBackgroundPressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // ComboBox_themeresources.xaml:34 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ComboBoxBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // ComboBox_themeresources.xaml:69
    ("ComboBoxBackgroundUnfocused", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:36 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ComboBoxBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ComboBox_themeresources.xaml:54 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ComboBoxBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ComboBox_themeresources.xaml:57 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ComboBoxBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ComboBox_themeresources.xaml:55 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ComboBoxBorderBrushPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ComboBox_themeresources.xaml:56 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ComboBoxBorderThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // ComboBox_themeresources.xaml:70
    ("ComboBoxBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ComboBox_themeresources.xaml:331
    ("ComboBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:71
    ("ComboBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ComboBox_themeresources.xaml:72
    ("ComboBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ComboBox_themeresources.xaml:73
    ("ComboBoxDropDownBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ComboBox_themeresources.xaml:63 -> AcrylicBrush_themeresources.xaml:44
    ("ComboBoxDropDownBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:101 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxDropDownBackgroundPointerPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:102 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxDropDownBorderBrush", R::Solid(C::Lit(0x33000000), 1.0)), // ComboBox_themeresources.xaml:64 -> Common_themeresources_any.xaml:141 -> Common_themeresources_any.xaml:51
    ("ComboBoxDropDownButtonBackgroundCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // ComboBox_themeresources.xaml:344
    ("ComboBoxDropDownForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:62 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxDropDownGlyphForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:58 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxDropDownGlyphForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:59 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxDropDownGlyphForegroundFocused", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:60 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxDropDownGlyphForegroundFocusedPressed", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // ComboBox_themeresources.xaml:61 -> generic.xaml:285 -> generic.xaml:210
    ("ComboBoxDropdownBorderPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // ComboBox_themeresources.xaml:107
    ("ComboBoxDropdownBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ComboBox_themeresources.xaml:332
    ("ComboBoxDropdownContentMargin", R::Thick([0.0, 4.0, 0.0, 4.0])), // ComboBox_themeresources.xaml:339
    ("ComboBoxEditableDropDownGlyphForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:105 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxEditableTextPadding", R::Thick([11.0, 5.0, 38.0, 6.0])), // ComboBox_themeresources.xaml:342
    ("ComboBoxFocusedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:74
    ("ComboBoxFocusedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:75
    ("ComboBoxFocusedDropDownBackgroundPointerOver", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // ComboBox_themeresources.xaml:103 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ComboBoxFocusedDropDownBackgroundPointerPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ComboBox_themeresources.xaml:104 -> Common_themeresources_any.xaml:118 -> Common_themeresources_any.xaml:32
    ("ComboBoxFocusedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:76
    ("ComboBoxForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:40 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:43 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxForegroundFocused", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:44 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxForegroundFocusedPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:45 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:41 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:42 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:77
    ("ComboBoxHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:46 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxHeaderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:47 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:78
    ("ComboBoxHeaderThemeFontWeight", R::Str("Normal")), // ComboBox_themeresources.xaml:347
    ("ComboBoxHeaderThemeMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ComboBox_themeresources.xaml:333
    ("ComboBoxHiglightBorderCornerRadius", R::Corner([7.0, 7.0, 7.0, 7.0])), // ComboBox_themeresources.xaml:343
    ("ComboBoxItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:14 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ComboBoxItemBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:17 -> Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("ComboBoxItemBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:16 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:15 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxItemBackgroundSelected", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:18 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:22 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:21 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxItemBackgroundSelectedPressed", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:20 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBackgroundSelectedUnfocused", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:19 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxItemBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:23 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ComboBoxItemBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:26 -> Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("ComboBoxItemBorderBrushPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:25 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBorderBrushPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:24 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxItemBorderBrushSelected", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:27 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBorderBrushSelectedDisabled", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:31 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBorderBrushSelectedPointerOver", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ComboBox_themeresources.xaml:30 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ComboBoxItemBorderBrushSelectedPressed", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ComboBox_themeresources.xaml:29 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ComboBoxItemBorderBrushSelectedUnfocused", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ComboBox_themeresources.xaml:28 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ComboBoxItemCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ComboBox_themeresources.xaml:345
    ("ComboBoxItemDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // ComboBox_themeresources.xaml:79
    ("ComboBoxItemForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:5 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxItemForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:8 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxItemForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxItemForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:6 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxItemForegroundSelected", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:9 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxItemForegroundSelectedDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:13 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:12 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxItemForegroundSelectedPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:11 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxItemForegroundSelectedUnfocused", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:10 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ComboBoxItemPillCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ComboBox_themeresources.xaml:346
    ("ComboBoxItemPillFillBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ComboBox_themeresources.xaml:106 -> Common_themeresources_any.xaml:125
    ("ComboBoxItemPillHeight", R::Num(16.0)), // ComboBox_themeresources.xaml:324
    ("ComboBoxItemPillMinScale", R::Num(0.625)), // ComboBox_themeresources.xaml:326
    ("ComboBoxItemPillWidth", R::Num(3.0)), // ComboBox_themeresources.xaml:325
    ("ComboBoxItemPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21000000), 1.0)), // ComboBox_themeresources.xaml:80
    ("ComboBoxItemPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:81
    ("ComboBoxItemPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFD3D3D3), 1.0)), // ComboBox_themeresources.xaml:82
    ("ComboBoxItemPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:83
    ("ComboBoxItemScaleAnimationDuration", R::Str("00:00:00.167")), // ComboBox_themeresources.xaml:330
    ("ComboBoxItemSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ComboBox_themeresources.xaml:84
    ("ComboBoxItemSelectedDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x8C000000), 1.0)), // ComboBox_themeresources.xaml:85
    ("ComboBoxItemSelectedDisabledForegroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ComboBox_themeresources.xaml:86
    ("ComboBoxItemSelectedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:87
    ("ComboBoxItemSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ComboBox_themeresources.xaml:88
    ("ComboBoxItemThemeGameControllerPadding", R::Thick([11.0, 11.0, 11.0, 13.0])), // ComboBox_themeresources.xaml:337
    ("ComboBoxItemThemePadding", R::Thick([11.0, 5.0, 11.0, 7.0])), // ComboBox_themeresources.xaml:335
    ("ComboBoxItemThemeTouchPadding", R::Thick([11.0, 11.0, 11.0, 13.0])), // ComboBox_themeresources.xaml:336
    ("ComboBoxLightDismissOverlayBackground", R::Solid(C::Lit(0x99000000), 1.0)), // ComboBox_themeresources.xaml:65 -> generic.xaml:313 -> generic.xaml:204
    ("ComboBoxMinHeight", R::Num(32.0)), // ComboBox_themeresources.xaml:327
    ("ComboBoxPadding", R::Thick([12.0, 5.0, 0.0, 7.0])), // ComboBox_themeresources.xaml:341
    ("ComboBoxPlaceHolderForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:48 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxPlaceHolderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ComboBox_themeresources.xaml:51 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ComboBoxPlaceHolderForegroundFocused", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:52 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxPlaceHolderForegroundFocusedPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:53 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxPlaceHolderForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ComboBox_themeresources.xaml:49 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ComboBoxPlaceHolderForegroundPressed", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // ComboBox_themeresources.xaml:50 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("ComboBoxPlaceholderTextForegroundThemeBrush", R::Solid(C::Lit(0x88000000), 1.0)), // ComboBox_themeresources.xaml:89
    ("ComboBoxPlaceholderTextThemeFontWeight", R::Str("SemiLight")), // ComboBox_themeresources.xaml:348
    ("ComboBoxPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // ComboBox_themeresources.xaml:90
    ("ComboBoxPointerOverBorderThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // ComboBox_themeresources.xaml:91
    ("ComboBoxPopupBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:92
    ("ComboBoxPopupBorderThemeBrush", R::Solid(C::Lit(0xFF212121), 1.0)), // ComboBox_themeresources.xaml:93
    ("ComboBoxPopupBorderThemeThickness", R::Thick([2.0, 2.0, 2.0, 2.0])), // ComboBox_themeresources.xaml:334
    ("ComboBoxPopupForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:94
    ("ComboBoxPopupMaxNumberOfItems", R::Num(15.0)), // ComboBox_themeresources.xaml:328
    ("ComboBoxPopupMaxNumberOfItemsThatCanBeShownOnOneSide", R::Num(7.0)), // ComboBox_themeresources.xaml:329
    ("ComboBoxPopupThemeMinWidth", R::Num(80.0)), // ComboBox_themeresources.xaml:322
    ("ComboBoxPopupThemeTouchMinWidth", R::Num(240.0)), // ComboBox_themeresources.xaml:323
    ("ComboBoxPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:95
    ("ComboBoxPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ComboBox_themeresources.xaml:96
    ("ComboBoxPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ComboBox_themeresources.xaml:98
    ("ComboBoxPressedHighlightThemeBrush", R::Solid(C::Lit(0xFFD3D3D3), 1.0)), // ComboBox_themeresources.xaml:97
    ("ComboBoxSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ComboBox_themeresources.xaml:99
    ("ComboBoxSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ComboBox_themeresources.xaml:100
    ("ComboBoxThemeMinWidth", R::Num(64.0)), // ComboBox_themeresources.xaml:321
    ("ComboBoxTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // ComboBox_themeresources.xaml:340
    ("CommandBarFlyoutAppBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:8 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CommandBarFlyoutAppBarButtonBackgroundChecked", R::Solid(C::Accent(Acc::Light2), 1.0)), // CommandBarFlyout_themeresources.xaml:24 -> Common_themeresources_any.xaml:125
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:27 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // CommandBarFlyout_themeresources.xaml:25 -> Common_themeresources_any.xaml:126
    ("CommandBarFlyoutAppBarButtonBackgroundCheckedPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // CommandBarFlyout_themeresources.xaml:26 -> Common_themeresources_any.xaml:127
    ("CommandBarFlyoutAppBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:11 -> Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("CommandBarFlyoutAppBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:9 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("CommandBarFlyoutAppBarButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:10 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("CommandBarFlyoutAppBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:32 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("CommandBarFlyoutAppBarButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:12 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CommandBarFlyoutAppBarButtonForegroundChecked", R::Solid(C::Lit(0xFF000000), 1.0)), // CommandBarFlyout_themeresources.xaml:28 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CommandBarFlyoutAppBarButtonForegroundCheckedDisabled", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:31 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("CommandBarFlyoutAppBarButtonForegroundCheckedPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // CommandBarFlyout_themeresources.xaml:29 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("CommandBarFlyoutAppBarButtonForegroundCheckedPressed", R::Solid(C::Lit(0x80000000), 1.0)), // CommandBarFlyout_themeresources.xaml:30 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("CommandBarFlyoutAppBarButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:15 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("CommandBarFlyoutAppBarButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:13 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("CommandBarFlyoutAppBarButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:14 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarButtonInnerBorderMargin", R::Thick([2.0, 2.0, 2.0, 2.0])), // CommandBarFlyout_themeresources.xaml:107
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:16 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:17 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPressed", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:18 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("CommandBarFlyoutAppBarButtonSubItemChevronDisabledForeground", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:23 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("CommandBarFlyoutAppBarButtonSubItemChevronForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:19 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarButtonSubItemChevronPointerOverForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:20 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarButtonSubItemChevronPressedForeground", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:21 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("CommandBarFlyoutAppBarButtonSubItemChevronSubMenuOpenedForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:22 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("CommandBarFlyoutAppBarEllipsisButtonInnerBorderMargin", R::Thick([2.0, 2.0, 6.0, 2.0])), // CommandBarFlyout_themeresources.xaml:108
    ("CommandBarFlyoutBackground", R::Solid(C::Lit(0x00000000), 1.0)), // CommandBarFlyout_themeresources.xaml:5 -> AcrylicBrush_themeresources.xaml:53
    ("CommandBarFlyoutBorderBrush", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:7 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("CommandBarFlyoutBorderDownThemeThickness", R::Thick([1.0, 0.0, 1.0, 1.0])), // CommandBarFlyout_themeresources.xaml:35
    ("CommandBarFlyoutBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // CommandBarFlyout_themeresources.xaml:33
    ("CommandBarFlyoutBorderUpThemeThickness", R::Thick([1.0, 1.0, 1.0, 0.0])), // CommandBarFlyout_themeresources.xaml:34
    ("CommandBarFlyoutButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:36 -> Common_themeresources.xaml:6
    ("CommandBarFlyoutForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // CommandBarFlyout_themeresources.xaml:6 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ContentControlThemeFontFamily", R::Str("XamlAutoFontFamily")), // generic.xaml:14
    ("ContentDialogBackground", R::Solid(C::Lit(0xFF202020), 1.0)), // ContentDialog_themeresources.xaml:6 -> Common_themeresources_any.xaml:158 -> Common_themeresources_any.xaml:68
    ("ContentDialogBorderBrush", R::Solid(C::Lit(0x66757575), 1.0)), // ContentDialog_themeresources.xaml:9 -> Common_themeresources_any.xaml:140 -> Common_themeresources_any.xaml:50
    ("ContentDialogBorderWidth", R::Thick([1.0, 1.0, 1.0, 1.0])), // ContentDialog_themeresources.xaml:11
    ("ContentDialogButtonSpacing", R::Num(8.0)), // ContentDialog_themeresources.xaml:16
    ("ContentDialogForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ContentDialog_themeresources.xaml:5 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ContentDialogMaxHeight", R::Num(756.0)), // ContentDialog_themeresources.xaml:15
    ("ContentDialogMaxWidth", R::Num(548.0)), // ContentDialog_themeresources.xaml:13
    ("ContentDialogMinHeight", R::Num(184.0)), // ContentDialog_themeresources.xaml:14
    ("ContentDialogMinWidth", R::Num(320.0)), // ContentDialog_themeresources.xaml:12
    ("ContentDialogPadding", R::Thick([24.0, 24.0, 24.0, 24.0])), // ContentDialog_themeresources.xaml:18
    ("ContentDialogSeparatorBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // ContentDialog_themeresources.xaml:10 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ContentDialogSeparatorThickness", R::Thick([0.0, 0.0, 0.0, 1.0])), // ContentDialog_themeresources.xaml:19
    ("ContentDialogSmokeFill", R::Solid(C::Lit(0x4D000000), 1.0)), // ContentDialog_themeresources.xaml:7 -> Common_themeresources_any.xaml:149 -> Common_themeresources_any.xaml:59
    ("ContentDialogTitleMargin", R::Thick([0.0, 0.0, 0.0, 12.0])), // ContentDialog_themeresources.xaml:17
    ("ContentDialogTopOverlay", R::Solid(C::Lit(0x0DFFFFFF), 1.0)), // ContentDialog_themeresources.xaml:8 -> Common_themeresources_any.xaml:151 -> Common_themeresources_any.xaml:61
    ("ControlAltFillColorDisabled", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:33
    ("ControlAltFillColorDisabledBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:119 -> Common_themeresources_any.xaml:33
    ("ControlAltFillColorQuarternary", R::Color(C::Lit(0x12FFFFFF))), // Common_themeresources_any.xaml:32
    ("ControlAltFillColorQuarternaryBrush", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // Common_themeresources_any.xaml:118 -> Common_themeresources_any.xaml:32
    ("ControlAltFillColorSecondary", R::Color(C::Lit(0x19000000))), // Common_themeresources_any.xaml:30
    ("ControlAltFillColorSecondaryBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ControlAltFillColorTertiary", R::Color(C::Lit(0x0BFFFFFF))), // Common_themeresources_any.xaml:31
    ("ControlAltFillColorTertiaryBrush", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // Common_themeresources_any.xaml:117 -> Common_themeresources_any.xaml:31
    ("ControlAltFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:29
    ("ControlAltFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:115 -> Common_themeresources_any.xaml:29
    ("ControlContentThemeFontSize", R::Num(14.0)), // generic.xaml:36
    ("ControlCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // CornerRadius_themeresources.xaml:5
    ("ControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ControlFastAnimationAfterDuration", R::Str("00:00:00.168")), // Common_themeresources_any.xaml:605
    ("ControlFastAnimationDuration", R::Str("00:00:00.167")), // Common_themeresources_any.xaml:604
    ("ControlFastOutSlowInKeySpline", R::Str("0,0,0,1")), // Common_themeresources_any.xaml:602
    ("ControlFasterAnimationDuration", R::Str("00:00:00.083")), // Common_themeresources_any.xaml:606
    ("ControlFillColorDefault", R::Color(C::Lit(0x0FFFFFFF))), // Common_themeresources_any.xaml:15
    ("ControlFillColorDefaultBrush", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ControlFillColorDisabled", R::Color(C::Lit(0x0BFFFFFF))), // Common_themeresources_any.xaml:19
    ("ControlFillColorDisabledBrush", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("ControlFillColorInputActive", R::Color(C::Lit(0xB31E1E1E))), // Common_themeresources_any.xaml:21
    ("ControlFillColorInputActiveBrush", R::Solid(C::Lit(0xB31E1E1E), 1.0)), // Common_themeresources_any.xaml:107 -> Common_themeresources_any.xaml:21
    ("ControlFillColorQuarternary", R::Color(C::Lit(0x0FFFFFFF))), // Common_themeresources_any.xaml:18
    ("ControlFillColorQuarternaryBrush", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Common_themeresources_any.xaml:104 -> Common_themeresources_any.xaml:18
    ("ControlFillColorSecondary", R::Color(C::Lit(0x15FFFFFF))), // Common_themeresources_any.xaml:16
    ("ControlFillColorSecondaryBrush", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("ControlFillColorTertiary", R::Color(C::Lit(0x08FFFFFF))), // Common_themeresources_any.xaml:17
    ("ControlFillColorTertiaryBrush", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ControlFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:20
    ("ControlFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ControlNormalAnimationDuration", R::Str("00:00:00.250")), // Common_themeresources_any.xaml:603
    ("ControlOnImageFillColorDefault", R::Color(C::Lit(0xB31C1C1C))), // Common_themeresources_any.xaml:34
    ("ControlOnImageFillColorDefaultBrush", R::Solid(C::Lit(0xB31C1C1C), 1.0)), // Common_themeresources_any.xaml:120 -> Common_themeresources_any.xaml:34
    ("ControlOnImageFillColorDisabled", R::Color(C::Lit(0xFF1E1E1E))), // Common_themeresources_any.xaml:37
    ("ControlOnImageFillColorDisabledBrush", R::Solid(C::Lit(0xFF1E1E1E), 1.0)), // Common_themeresources_any.xaml:123 -> Common_themeresources_any.xaml:37
    ("ControlOnImageFillColorSecondary", R::Color(C::Lit(0xFF1A1A1A))), // Common_themeresources_any.xaml:35
    ("ControlOnImageFillColorSecondaryBrush", R::Solid(C::Lit(0xFF1A1A1A), 1.0)), // Common_themeresources_any.xaml:121 -> Common_themeresources_any.xaml:35
    ("ControlOnImageFillColorTertiary", R::Color(C::Lit(0xFF131313))), // Common_themeresources_any.xaml:36
    ("ControlOnImageFillColorTertiaryBrush", R::Solid(C::Lit(0xFF131313), 1.0)), // Common_themeresources_any.xaml:122 -> Common_themeresources_any.xaml:36
    ("ControlSolidFillColorDefault", R::Color(C::Lit(0xFF454545))), // Common_themeresources_any.xaml:24
    ("ControlSolidFillColorDefaultBrush", R::Solid(C::Lit(0xFF454545), 1.0)), // Common_themeresources_any.xaml:110 -> Common_themeresources_any.xaml:24
    ("ControlStrokeColorDefault", R::Color(C::Lit(0x12FFFFFF))), // Common_themeresources_any.xaml:39
    ("ControlStrokeColorDefaultBrush", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ControlStrokeColorForStrongFillWhenOnImage", R::Color(C::Lit(0x6B000000))), // Common_themeresources_any.xaml:45
    ("ControlStrokeColorForStrongFillWhenOnImageBrush", R::Solid(C::Lit(0x6B000000), 1.0)), // Common_themeresources_any.xaml:135 -> Common_themeresources_any.xaml:45
    ("ControlStrokeColorOnAccentDefault", R::Color(C::Lit(0x14FFFFFF))), // Common_themeresources_any.xaml:41
    ("ControlStrokeColorOnAccentDefaultBrush", R::Solid(C::Lit(0x14FFFFFF), 1.0)), // Common_themeresources_any.xaml:131 -> Common_themeresources_any.xaml:41
    ("ControlStrokeColorOnAccentDisabled", R::Color(C::Lit(0x33000000))), // Common_themeresources_any.xaml:44
    ("ControlStrokeColorOnAccentDisabledBrush", R::Solid(C::Lit(0x33000000), 1.0)), // Common_themeresources_any.xaml:134 -> Common_themeresources_any.xaml:44
    ("ControlStrokeColorOnAccentSecondary", R::Color(C::Lit(0x23000000))), // Common_themeresources_any.xaml:42
    ("ControlStrokeColorOnAccentSecondaryBrush", R::Solid(C::Lit(0x23000000), 1.0)), // Common_themeresources_any.xaml:132 -> Common_themeresources_any.xaml:42
    ("ControlStrokeColorOnAccentTertiary", R::Color(C::Lit(0x37000000))), // Common_themeresources_any.xaml:43
    ("ControlStrokeColorOnAccentTertiaryBrush", R::Solid(C::Lit(0x37000000), 1.0)), // Common_themeresources_any.xaml:133 -> Common_themeresources_any.xaml:43
    ("ControlStrokeColorSecondary", R::Color(C::Lit(0x18FFFFFF))), // Common_themeresources_any.xaml:40
    ("ControlStrokeColorSecondaryBrush", R::Solid(C::Lit(0x18FFFFFF), 1.0)), // Common_themeresources_any.xaml:130 -> Common_themeresources_any.xaml:40
    ("ControlStrongFillColorDefault", R::Color(C::Lit(0x8BFFFFFF))), // Common_themeresources_any.xaml:22
    ("ControlStrongFillColorDefaultBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ControlStrongFillColorDisabled", R::Color(C::Lit(0x3FFFFFFF))), // Common_themeresources_any.xaml:23
    ("ControlStrongFillColorDisabledBrush", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("ControlStrongStrokeColorDefault", R::Color(C::Lit(0x8BFFFFFF))), // Common_themeresources_any.xaml:48
    ("ControlStrongStrokeColorDefaultBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("ControlStrongStrokeColorDisabled", R::Color(C::Lit(0x28FFFFFF))), // Common_themeresources_any.xaml:49
    ("ControlStrongStrokeColorDisabledBrush", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("DateTimeFlyoutBorderPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // Common_themeresources.xaml:47
    ("DefaultTextForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources.xaml:14 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("DeleteButtonStyle", R::Ext("DeleteButtonStyle")), // external
    ("DesktopAcrylicTransparentBrush", R::Solid(C::Lit(0x00000000), 1.0)), // AcrylicBrush_themeresources.xaml:53
    ("DisplayTextBlockFontSize", R::Num(68.0)), // TextBlock_themeresources.xaml:9
    ("DividerStrokeColorDefault", R::Color(C::Lit(0x15FFFFFF))), // Common_themeresources_any.xaml:53
    ("DividerStrokeColorDefaultBrush", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // Common_themeresources_any.xaml:143 -> Common_themeresources_any.xaml:53
    ("ExpanderChevronBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:15 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ExpanderChevronBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:21 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ExpanderChevronBorderPointerOverBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:22 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ExpanderChevronBorderPressedBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Expander_themeresources.xaml:23 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ExpanderChevronBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // Expander_themeresources.xaml:24
    ("ExpanderChevronButtonSize", R::Num(32.0)), // Expander_themeresources.xaml:84
    ("ExpanderChevronDownGlyph", R::Str("\u{e70d}")), // Expander_themeresources.xaml:83
    ("ExpanderChevronForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:18 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderChevronGlyphSize", R::Num(12.0)), // Expander_themeresources.xaml:85
    ("ExpanderChevronMargin", R::Thick([20.0, 0.0, 8.0, 0.0])), // Expander_themeresources.xaml:81
    ("ExpanderChevronPointerOverBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Expander_themeresources.xaml:16 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ExpanderChevronPointerOverForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:19 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderChevronPressedBackground", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // Expander_themeresources.xaml:17 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ExpanderChevronPressedForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:20 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderChevronUpGlyph", R::Str("\u{e70e}")), // Expander_themeresources.xaml:82
    ("ExpanderContentBackground", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Expander_themeresources.xaml:25 -> Common_themeresources_any.xaml:147 -> Common_themeresources_any.xaml:57
    ("ExpanderContentBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Expander_themeresources.xaml:26 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ExpanderContentDownBorderThickness", R::Thick([1.0, 0.0, 1.0, 1.0])), // Expander_themeresources.xaml:87
    ("ExpanderContentPadding", R::Thick([16.0, 16.0, 16.0, 16.0])), // Expander_themeresources.xaml:86
    ("ExpanderContentUpBorderThickness", R::Thick([1.0, 1.0, 1.0, 0.0])), // Expander_themeresources.xaml:88
    ("ExpanderHeaderBackground", R::Solid(C::Lit(0x0DFFFFFF), 1.0)), // Expander_themeresources.xaml:5 -> Common_themeresources_any.xaml:146 -> Common_themeresources_any.xaml:56
    ("ExpanderHeaderBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Expander_themeresources.xaml:9 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ExpanderHeaderBorderPointerOverBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Expander_themeresources.xaml:10 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ExpanderHeaderBorderPressedBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Expander_themeresources.xaml:11 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ExpanderHeaderBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Expander_themeresources.xaml:14
    ("ExpanderHeaderDisabledBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // Expander_themeresources.xaml:13 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("ExpanderHeaderDisabledForeground", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Expander_themeresources.xaml:12 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ExpanderHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:6 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderHeaderForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderHeaderForegroundPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Expander_themeresources.xaml:8 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ExpanderHeaderPadding", R::Thick([16.0, 0.0, 0.0, 0.0])), // Expander_themeresources.xaml:80
    ("ExpanderMinHeight", R::Num(48.0)), // Expander_themeresources.xaml:77
    ("FlyoutThemeMinWidth", R::Num(96.0)), // generic.xaml:53
    ("FocusStrokeColorInner", R::Color(C::Lit(0xB3000000))), // Common_themeresources_any.xaml:55
    ("FocusStrokeColorInnerBrush", R::Solid(C::Lit(0xB3000000), 1.0)), // Common_themeresources_any.xaml:145 -> Common_themeresources_any.xaml:55
    ("FocusStrokeColorOuter", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:54
    ("FocusStrokeColorOuterBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:144 -> Common_themeresources_any.xaml:54
    ("HelperButtonThemePadding", R::Thick([0.0, 0.0, -2.0, 0.0])), // generic.xaml:176
    ("HorizontalDecrementTemplate", R::Ext("HorizontalDecrementTemplate")), // external
    ("HorizontalIncrementTemplate", R::Ext("HorizontalIncrementTemplate")), // external
    ("HorizontalThumbTemplate", R::Ext("HorizontalThumbTemplate")), // external
    ("HyperlinkButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:9 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("HyperlinkButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:12 -> Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("HyperlinkButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:10 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("HyperlinkButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:11 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("HyperlinkButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:13 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("HyperlinkButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:16 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("HyperlinkButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:14 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("HyperlinkButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:15 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("HyperlinkButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // HyperlinkButton_themeresources.xaml:17
    ("HyperlinkButtonForeground", R::Solid(C::Accent(Acc::Light3), 1.0)), // HyperlinkButton_themeresources.xaml:5 -> Common_themeresources_any.xaml:93
    ("HyperlinkButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // HyperlinkButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:96 -> Common_themeresources_any.xaml:10
    ("HyperlinkButtonForegroundPointerOver", R::Solid(C::Accent(Acc::Light3), 1.0)), // HyperlinkButton_themeresources.xaml:6 -> Common_themeresources_any.xaml:94
    ("HyperlinkButtonForegroundPressed", R::Solid(C::Accent(Acc::Light2), 1.0)), // HyperlinkButton_themeresources.xaml:7 -> Common_themeresources_any.xaml:95
    ("InfoBarActionHorizontalOrientationMargin", R::Thick([16.0, 8.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:85
    ("InfoBarActionVerticalOrientationMargin", R::Thick([0.0, 12.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:86
    ("InfoBarBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // InfoBar_themeresources.xaml:39 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("InfoBarBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // InfoBar_themeresources.xaml:40
    ("InfoBarCloseButtonGlyphSize", R::Num(16.0)), // InfoBar_themeresources.xaml:68
    ("InfoBarCloseButtonSize", R::Num(38.0)), // InfoBar_themeresources.xaml:67
    ("InfoBarCloseButtonSymbol", R::Str("Cancel")), // InfoBar_themeresources.xaml:87
    ("InfoBarContentRootPadding", R::Thick([16.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:75
    ("InfoBarErrorIconGlyph", R::Str("\u{f13d}")), // InfoBar_themeresources.xaml:72
    ("InfoBarErrorSeverityBackgroundBrush", R::Solid(C::Lit(0xFF442726), 1.0)), // InfoBar_themeresources.xaml:24 -> Common_themeresources_any.xaml:174 -> Common_themeresources_any.xaml:84
    ("InfoBarErrorSeverityIconBackground", R::Solid(C::Lit(0xFFFF99A4), 1.0)), // InfoBar_themeresources.xaml:28 -> Common_themeresources_any.xaml:168 -> Common_themeresources_any.xaml:78
    ("InfoBarErrorSeverityIconForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:32 -> Common_themeresources_any.xaml:92 -> Common_themeresources_any.xaml:9
    ("InfoBarHyperlinkButtonForeground", R::Solid(C::Accent(Acc::Light3), 1.0)), // InfoBar_themeresources.xaml:38 -> Common_themeresources_any.xaml:93
    ("InfoBarHyperlinkButtonMargin", R::Thick([-12.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:69
    ("InfoBarIconBackgroundGlyph", R::Str("\u{f136}")), // InfoBar_themeresources.xaml:70
    ("InfoBarIconFontSize", R::Num(16.0)), // InfoBar_themeresources.xaml:77
    ("InfoBarIconMargin", R::Thick([0.0, 16.0, 14.0, 16.0])), // InfoBar_themeresources.xaml:76
    ("InfoBarInformationalIconGlyph", R::Str("\u{f13f}")), // InfoBar_themeresources.xaml:71
    ("InfoBarInformationalSeverityBackgroundBrush", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // InfoBar_themeresources.xaml:27 -> Common_themeresources_any.xaml:171 -> Common_themeresources_any.xaml:81
    ("InfoBarInformationalSeverityIconBackground", R::Solid(C::Accent(Acc::Light2), 1.0)), // InfoBar_themeresources.xaml:31 -> Common_themeresources_any.xaml:165
    ("InfoBarInformationalSeverityIconForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:35 -> Common_themeresources_any.xaml:92 -> Common_themeresources_any.xaml:9
    ("InfoBarMessageFontSize", R::Num(14.0)), // InfoBar_themeresources.xaml:64
    ("InfoBarMessageFontWeight", R::Str("Normal")), // InfoBar_themeresources.xaml:65
    ("InfoBarMessageForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:37 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("InfoBarMessageHorizontalOrientationMargin", R::Thick([12.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:83
    ("InfoBarMessageVerticalOrientationMargin", R::Thick([0.0, 4.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:84
    ("InfoBarMinHeight", R::Num(48.0)), // InfoBar_themeresources.xaml:66
    ("InfoBarPanelHorizontalOrientationPadding", R::Thick([0.0, 0.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:79
    ("InfoBarPanelMargin", R::Thick([0.0, 0.0, 16.0, 0.0])), // InfoBar_themeresources.xaml:78
    ("InfoBarPanelVerticalOrientationPadding", R::Thick([0.0, 14.0, 0.0, 18.0])), // InfoBar_themeresources.xaml:80
    ("InfoBarSuccessIconGlyph", R::Str("\u{f13e}")), // InfoBar_themeresources.xaml:74
    ("InfoBarSuccessSeverityBackgroundBrush", R::Solid(C::Lit(0xFF393D1B), 1.0)), // InfoBar_themeresources.xaml:26 -> Common_themeresources_any.xaml:172 -> Common_themeresources_any.xaml:82
    ("InfoBarSuccessSeverityIconBackground", R::Solid(C::Lit(0xFF6CCB5F), 1.0)), // InfoBar_themeresources.xaml:30 -> Common_themeresources_any.xaml:166 -> Common_themeresources_any.xaml:76
    ("InfoBarSuccessSeverityIconForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:34 -> Common_themeresources_any.xaml:92 -> Common_themeresources_any.xaml:9
    ("InfoBarTitleFontSize", R::Num(14.0)), // InfoBar_themeresources.xaml:62
    ("InfoBarTitleFontWeight", R::Str("SemiBold")), // InfoBar_themeresources.xaml:63
    ("InfoBarTitleForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // InfoBar_themeresources.xaml:36 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("InfoBarTitleHorizontalOrientationMargin", R::Thick([0.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:81
    ("InfoBarTitleVerticalOrientationMargin", R::Thick([0.0, 14.0, 0.0, 0.0])), // InfoBar_themeresources.xaml:82
    ("InfoBarWarningIconGlyph", R::Str("\u{f13c}")), // InfoBar_themeresources.xaml:73
    ("InfoBarWarningSeverityBackgroundBrush", R::Solid(C::Lit(0xFF433519), 1.0)), // InfoBar_themeresources.xaml:25 -> Common_themeresources_any.xaml:173 -> Common_themeresources_any.xaml:83
    ("InfoBarWarningSeverityIconBackground", R::Solid(C::Lit(0xFFFCE100), 1.0)), // InfoBar_themeresources.xaml:29 -> Common_themeresources_any.xaml:167 -> Common_themeresources_any.xaml:77
    ("InfoBarWarningSeverityIconForeground", R::Solid(C::Lit(0xE4000000), 1.0)), // InfoBar_themeresources.xaml:33 -> Common_themeresources_any.xaml:92 -> Common_themeresources_any.xaml:9
    ("IsApplicationFocusVisualKindReveal", R::Bool(false)), // generic.xaml:328
    ("LayerFillColorAlt", R::Color(C::Lit(0x0DFFFFFF))), // Common_themeresources_any.xaml:61
    ("LayerFillColorAltBrush", R::Solid(C::Lit(0x0DFFFFFF), 1.0)), // Common_themeresources_any.xaml:151 -> Common_themeresources_any.xaml:61
    ("LayerFillColorDefault", R::Color(C::Lit(0x4C3A3A3A))), // Common_themeresources_any.xaml:60
    ("LayerFillColorDefaultBrush", R::Solid(C::Lit(0x4C3A3A3A), 1.0)), // Common_themeresources_any.xaml:150 -> Common_themeresources_any.xaml:60
    ("LayerOnAccentAcrylicFillColorDefault", R::Color(C::Lit(0x09FFFFFF))), // Common_themeresources_any.xaml:63
    ("LayerOnAccentAcrylicFillColorDefaultBrush", R::Solid(C::Lit(0x09FFFFFF), 1.0)), // Common_themeresources_any.xaml:153 -> Common_themeresources_any.xaml:63
    ("LayerOnAcrylicFillColorDefault", R::Color(C::Lit(0x09FFFFFF))), // Common_themeresources_any.xaml:62
    ("LayerOnAcrylicFillColorDefaultBrush", R::Solid(C::Lit(0x09FFFFFF), 1.0)), // Common_themeresources_any.xaml:152 -> Common_themeresources_any.xaml:62
    ("LayerOnMicaBaseAltFillColorDefault", R::Color(C::Lit(0x733A3A3A))), // Common_themeresources_any.xaml:64
    ("LayerOnMicaBaseAltFillColorDefaultBrush", R::Solid(C::Lit(0x733A3A3A), 1.0)), // Common_themeresources_any.xaml:154 -> Common_themeresources_any.xaml:64
    ("LayerOnMicaBaseAltFillColorSecondary", R::Color(C::Lit(0x0FFFFFFF))), // Common_themeresources_any.xaml:65
    ("LayerOnMicaBaseAltFillColorSecondaryBrush", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Common_themeresources_any.xaml:155 -> Common_themeresources_any.xaml:65
    ("LayerOnMicaBaseAltFillColorTertiary", R::Color(C::Lit(0xFF2C2C2C))), // Common_themeresources_any.xaml:66
    ("LayerOnMicaBaseAltFillColorTertiaryBrush", R::Solid(C::Lit(0xFF2C2C2C), 1.0)), // Common_themeresources_any.xaml:156 -> Common_themeresources_any.xaml:66
    ("LayerOnMicaBaseAltFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:67
    ("LayerOnMicaBaseAltFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:157 -> Common_themeresources_any.xaml:67
    ("ListViewBaseItemRoundedChromeEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:698
    ("ListViewItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:17 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ListViewItemBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:18 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ListViewItemBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:19 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ListViewItemBackgroundSelected", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:20 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ListViewItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:74 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ListViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:21 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ListViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:22 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ListViewItemBorderBackground", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:16 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("ListViewItemCheckBoxBorderBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:70 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("ListViewItemCheckBoxBrush", R::Solid(C::Lit(0x19000000), 1.0)), // ListViewItem_themeresources.xaml:34 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ListViewItemCheckBoxCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ListViewItem_themeresources.xaml:59
    ("ListViewItemCheckBoxDisabledBorderBrush", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:73 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("ListViewItemCheckBoxDisabledBrush", R::Solid(C::Lit(0x19000000), 1.0)), // ListViewItem_themeresources.xaml:65 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ListViewItemCheckBoxPointerOverBorderBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:71 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("ListViewItemCheckBoxPointerOverBrush", R::Solid(C::Lit(0x19000000), 1.0)), // ListViewItem_themeresources.xaml:63 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ListViewItemCheckBoxPressedBorderBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:72 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("ListViewItemCheckBoxPressedBrush", R::Solid(C::Lit(0x19000000), 1.0)), // ListViewItem_themeresources.xaml:64 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ListViewItemCheckBoxSelectedBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ListViewItem_themeresources.xaml:66 -> Common_themeresources_any.xaml:125
    ("ListViewItemCheckBoxSelectedDisabledBrush", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:69 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("ListViewItemCheckBoxSelectedPointerOverBrush", R::Solid(C::Accent(Acc::Light2), 0.9)), // ListViewItem_themeresources.xaml:67 -> Common_themeresources_any.xaml:126
    ("ListViewItemCheckBoxSelectedPressedBrush", R::Solid(C::Accent(Acc::Light2), 0.8)), // ListViewItem_themeresources.xaml:68 -> Common_themeresources_any.xaml:127
    ("ListViewItemCheckBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ListViewItem_themeresources.xaml:33 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ListViewItemCheckDisabledBrush", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:62 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("ListViewItemCheckHintThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:42
    ("ListViewItemCheckPressedBrush", R::Solid(C::Lit(0x80000000), 1.0)), // ListViewItem_themeresources.xaml:61 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("ListViewItemCheckSelectingThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:43
    ("ListViewItemCheckThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:44
    ("ListViewItemCompactSelectedBorderThemeThickness", R::Thick([4.0, 4.0, 4.0, 4.0])), // ListViewItem_themeresources.xaml:15
    ("ListViewItemContentOffsetX", R::Num(-40.5)), // ListViewItem_themeresources.xaml:5
    ("ListViewItemCornerRadius", R::Corner([4.0, 4.0, 4.0, 4.0])), // ListViewItem_themeresources.xaml:58
    ("ListViewItemDisabledThemeOpacity", R::Num(0.3)), // ListViewItem_themeresources.xaml:6
    ("ListViewItemDragBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:35 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ListViewItemDragBackgroundThemeBrush", R::Solid(C::Lit(0x994617B4), 1.0)), // ListViewItem_themeresources.xaml:45
    ("ListViewItemDragForeground", R::Solid(C::Lit(0xFF000000), 1.0)), // ListViewItem_themeresources.xaml:36 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ListViewItemDragForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:46
    ("ListViewItemDragThemeOpacity", R::Num(0.8)), // ListViewItem_themeresources.xaml:7
    ("ListViewItemFocusBorderBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:31 -> Common_themeresources_any.xaml:144 -> Common_themeresources_any.xaml:54
    ("ListViewItemFocusBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:47
    ("ListViewItemFocusSecondaryBorderBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:32 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemFocusVisualPrimaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:29 -> Common_themeresources_any.xaml:144 -> Common_themeresources_any.xaml:54
    ("ListViewItemFocusVisualSecondaryBrush", R::Solid(C::Lit(0xB3000000), 1.0)), // ListViewItem_themeresources.xaml:30 -> Common_themeresources_any.xaml:145 -> Common_themeresources_any.xaml:55
    ("ListViewItemForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:23 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:24 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemForegroundPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:25 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemForegroundSelected", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:26 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:27 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemForegroundSelectedPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:28 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ListViewItemMinHeight", R::Num(40.0)), // ListViewItem_themeresources.xaml:14
    ("ListViewItemMinWidth", R::Num(88.0)), // ListViewItem_themeresources.xaml:13
    ("ListViewItemMultiArrangeOverlayTextBackground", R::Solid(C::Accent(Acc::Light2), 1.0)), // ListViewItem_themeresources.xaml:39 -> Common_themeresources_any.xaml:125
    ("ListViewItemMultiArrangeOverlayTextBorder", R::Solid(C::Lit(0xFF000000), 1.0)), // ListViewItem_themeresources.xaml:38 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ListViewItemOverlayBackgroundThemeBrush", R::Solid(C::Lit(0xA6000000), 1.0)), // ListViewItem_themeresources.xaml:48
    ("ListViewItemOverlayForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:49
    ("ListViewItemOverlaySecondaryForegroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:50
    ("ListViewItemPlaceholderBackground", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:37 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("ListViewItemPlaceholderBackgroundThemeBrush", R::Solid(C::Lit(0xFF3D3D3D), 1.0)), // ListViewItem_themeresources.xaml:51
    ("ListViewItemPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x4DFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:52
    ("ListViewItemReorderHintThemeOffset", R::Num(10.0)), // ListViewItem_themeresources.xaml:11
    ("ListViewItemReorderTargetThemeOpacity", R::Num(0.5)), // ListViewItem_themeresources.xaml:9
    ("ListViewItemReorderTargetThemeScale", R::Num(0.95)), // ListViewItem_themeresources.xaml:10
    ("ListViewItemReorderThemeOpacity", R::Num(0.8)), // ListViewItem_themeresources.xaml:8
    ("ListViewItemSelectedBackgroundThemeBrush", R::Solid(C::Lit(0xFF4617B4), 1.0)), // ListViewItem_themeresources.xaml:53
    ("ListViewItemSelectedBorderThemeThickness", R::Num(4.0)), // ListViewItem_themeresources.xaml:12
    ("ListViewItemSelectedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ListViewItem_themeresources.xaml:54
    ("ListViewItemSelectedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ListViewItem_themeresources.xaml:55
    ("ListViewItemSelectedPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFF5F37BE), 1.0)), // ListViewItem_themeresources.xaml:56
    ("ListViewItemSelectionCheckMarkVisualEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:40
    ("ListViewItemSelectionIndicatorBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ListViewItem_themeresources.xaml:75 -> Common_themeresources_any.xaml:125
    ("ListViewItemSelectionIndicatorCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ListViewItem_themeresources.xaml:60
    ("ListViewItemSelectionIndicatorDisabledBrush", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ListViewItem_themeresources.xaml:78 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("ListViewItemSelectionIndicatorPointerOverBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ListViewItem_themeresources.xaml:76 -> Common_themeresources_any.xaml:125
    ("ListViewItemSelectionIndicatorPressedBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ListViewItem_themeresources.xaml:77 -> Common_themeresources_any.xaml:125
    ("ListViewItemSelectionIndicatorVisualEnabled", R::Bool(true)), // ListViewItem_themeresources.xaml:57
    ("NavigationBackButtonHeight", R::Num(36.0)), // NavigationBackButton_themeresources.xaml:15
    ("NavigationBackButtonWidth", R::Num(40.0)), // NavigationBackButton_themeresources.xaml:14
    ("NavigationViewAutoSuggestAreaHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:211
    ("NavigationViewAutoSuggestBoxMargin", R::Thick([16.0, 0.0, 16.0, 0.0])), // NavigationView_themeresources.xaml:203
    ("NavigationViewBackButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationBackButton_themeresources.xaml:5 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NavigationView_themeresources.xaml:238
    ("NavigationViewButtonBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // NavigationView_themeresources.xaml:65 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("NavigationViewButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:63 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // NavigationView_themeresources.xaml:64 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("NavigationViewButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // NavigationView_themeresources.xaml:68 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("NavigationViewButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:66 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:67 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NavigationViewButtonHolderGridMargin", R::Thick([0.0, 4.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:232
    ("NavigationViewCompactItemContentPresenterMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:252
    ("NavigationViewCompactItemSeparatorMargin", R::Thick([0.0, 3.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:248
    ("NavigationViewCompactPaneLength", R::Num(48.0)), // NavigationView_themeresources.xaml:208
    ("NavigationViewContentBackground", R::Solid(C::Lit(0x4C3A3A3A), 1.0)), // NavigationView_themeresources.xaml:8 -> Common_themeresources_any.xaml:150 -> Common_themeresources_any.xaml:60
    ("NavigationViewContentGridBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // NavigationView_themeresources.xaml:49 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("NavigationViewContentGridBorderThickness", R::Thick([1.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:234
    ("NavigationViewContentGridCornerRadius", R::Corner([8.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:263
    ("NavigationViewContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:241
    ("NavigationViewContentPresenterMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:240
    ("NavigationViewDefaultPaneBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // NavigationView_themeresources.xaml:5 -> AcrylicBrush_themeresources.xaml:44
    ("NavigationViewExpandedPaneBackground", R::Color(C::Lit(0x00202020))), // NavigationView_themeresources.xaml:6 -> Common_themeresources_any.xaml:74
    ("NavigationViewHeaderMargin", R::Thick([56.0, 44.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:239
    ("NavigationViewIconBoxWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:209
    ("NavigationViewItemBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:9 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBackgroundChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:13 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBackgroundCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:16 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBackgroundCheckedPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:14 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewItemBackgroundCheckedPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // NavigationView_themeresources.xaml:15 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("NavigationViewItemBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:12 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:10 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewItemBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // NavigationView_themeresources.xaml:11 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("NavigationViewItemBackgroundSelected", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:17 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewItemBackgroundSelectedDisabled", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:20 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // NavigationView_themeresources.xaml:18 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("NavigationViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:19 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("NavigationViewItemBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:33 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushChecked", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:37 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:40 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushCheckedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:38 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:39 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:36 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:34 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:35 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushSelected", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:41 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushSelectedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:44 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushSelectedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:42 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderBrushSelectedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:43 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NavigationViewItemBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NavigationView_themeresources.xaml:226
    ("NavigationViewItemButtonMargin", R::Thick([4.0, 2.0, 4.0, 2.0])), // NavigationView_themeresources.xaml:228
    ("NavigationViewItemChildrenMenuFlyoutPadding", R::Thick([0.0, 2.0, 0.0, 2.0])), // NavigationView_themeresources.xaml:267
    ("NavigationViewItemContentPresenterMargin", R::Thick([4.0, -1.0, 8.0, -1.0])), // NavigationView_themeresources.xaml:251
    ("NavigationViewItemExpandChevronMargin", R::Thick([0.0, 0.0, -14.0, 0.0])), // NavigationView_themeresources.xaml:255
    ("NavigationViewItemExpandedGlyph", R::Str("\u{e70d}")), // NavigationView_themeresources.xaml:269
    ("NavigationViewItemExpandedGlyphFontSize", R::Num(8.0)), // NavigationView_themeresources.xaml:268
    ("NavigationViewItemForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:21 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundChecked", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:25 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundCheckedDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // NavigationView_themeresources.xaml:28 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("NavigationViewItemForegroundCheckedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:26 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundCheckedPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:27 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NavigationViewItemForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // NavigationView_themeresources.xaml:24 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("NavigationViewItemForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:22 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:23 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NavigationViewItemForegroundSelected", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:29 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundSelectedDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // NavigationView_themeresources.xaml:32 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("NavigationViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:30 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("NavigationViewItemForegroundSelectedPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:31 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NavigationViewItemHeaderForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:47 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NavigationViewItemIconBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:45 -> Common_themeresources.xaml:6
    ("NavigationViewItemInnerHeaderMargin", R::Thick([16.0, 0.0, 16.0, 0.0])), // NavigationView_themeresources.xaml:229
    ("NavigationViewItemMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:245
    ("NavigationViewItemOnLeftIconBoxHeight", R::Num(16.0)), // NavigationView_themeresources.xaml:219
    ("NavigationViewItemOnLeftIconBoxMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:227
    ("NavigationViewItemOnLeftMinHeight", R::Num(36.0)), // NavigationView_themeresources.xaml:217
    ("NavigationViewItemSeparatorForeground", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // NavigationView_themeresources.xaml:46 -> Common_themeresources_any.xaml:143 -> Common_themeresources_any.xaml:53
    ("NavigationViewItemSeparatorHeight", R::Num(1.0)), // NavigationView_themeresources.xaml:223
    ("NavigationViewItemSeparatorMargin", R::Thick([0.0, 3.0, 0.0, 4.0])), // NavigationView_themeresources.xaml:247
    ("NavigationViewMinimalContentGridBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:235
    ("NavigationViewMinimalContentGridCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:265
    ("NavigationViewMinimalContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:242
    ("NavigationViewMinimalHeaderMargin", R::Thick([-24.0, 44.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:231
    ("NavigationViewPaneContentGridMargin", R::Thick([-1.0, 3.0, -1.0, 3.0])), // NavigationView_themeresources.xaml:233
    ("NavigationViewPaneHeaderRowMinHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:218
    ("NavigationViewPaneTitlePresenterMargin", R::Thick([8.0, 4.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:244
    ("NavigationViewSelectionIndicatorForeground", R::Solid(C::Accent(Acc::Light2), 1.0)), // NavigationView_themeresources.xaml:48 -> Common_themeresources_any.xaml:125
    ("NavigationViewSelectionIndicatorHeight", R::Num(16.0)), // NavigationView_themeresources.xaml:221
    ("NavigationViewSelectionIndicatorRadius", R::Num(2.0)), // NavigationView_themeresources.xaml:222
    ("NavigationViewSelectionIndicatorWidth", R::Num(3.0)), // NavigationView_themeresources.xaml:220
    ("NavigationViewToggleBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:225
    ("NavigationViewTopPaneBackground", R::Color(C::Lit(0x00202020))), // NavigationView_themeresources.xaml:7 -> Common_themeresources_any.xaml:74
    ("NavigationViewTopPaneHeight", R::Num(48.0)), // NavigationView_themeresources.xaml:210
    ("NumberBoxIconMargin", R::Thick([10.0, 0.0, 0.0, 0.0])), // NumberBox_themeresources.xaml:30
    ("NumberBoxMinWidth", R::Num(120.0)), // NumberBox_themeresources.xaml:34
    ("NumberBoxPopupBackground", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // NumberBox_themeresources.xaml:14 -> AcrylicBrush_themeresources.xaml:43
    ("NumberBoxPopupBorderBrush", R::Solid(C::Lit(0x33000000), 1.0)), // NumberBox_themeresources.xaml:15 -> Common_themeresources_any.xaml:141 -> Common_themeresources_any.xaml:51
    ("NumberBoxPopupBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // NumberBox_themeresources.xaml:16
    ("NumberBoxPopupHorizonalOffset", R::Num(-21.0)), // NumberBox_themeresources.xaml:31
    ("NumberBoxPopupIndicatorForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NumberBox_themeresources.xaml:13 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("NumberBoxPopupIndicatorMargin", R::Thick([0.0, 0.0, 8.0, 0.0])), // NumberBox_themeresources.xaml:35
    ("NumberBoxPopupShadowDepth", R::Num(16.0)), // NumberBox_themeresources.xaml:33
    ("NumberBoxPopupSpinButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NumberBox_themeresources.xaml:17 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("NumberBoxPopupSpinButtonBorderThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // NumberBox_themeresources.xaml:18
    ("NumberBoxPopupSpinButtonStyle", R::Ext("NumberBoxPopupSpinButtonStyle")), // external
    ("NumberBoxPopupVerticalOffset", R::Num(-27.0)), // NumberBox_themeresources.xaml:32
    ("NumberBoxSpinButtonBorderThickness", R::Thick([0.0, 1.0, 1.0, 1.0])), // NumberBox_themeresources.xaml:29
    ("NumberBoxSpinButtonStyle", R::Ext("NumberBoxSpinButtonStyle")), // external
    ("OverlayCornerRadius", R::Corner([8.0, 8.0, 8.0, 8.0])), // CornerRadius_themeresources.xaml:6
    ("PaneOverlayShadowDepth", R::Num(16.0)), // NavigationView_themeresources.xaml:207
    ("PaneToggleButtonHeight", R::Num(36.0)), // NavigationView_themeresources.xaml:205
    ("PaneToggleButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:206
    ("ProgressBarBackground", R::Color(C::Lit(0x8BFFFFFF))), // ProgressBar_themeresources.xaml:7 -> Common_themeresources_any.xaml:48
    ("ProgressBarBorderBrush", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ProgressBar_themeresources.xaml:8 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ProgressBarBorderThemeThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // ProgressBar_themeresources.xaml:5
    ("ProgressBarCornerRadius", R::Corner([1.5, 1.5, 1.5, 1.5])), // ProgressBar_themeresources.xaml:31
    ("ProgressBarErrorForegroundColor", R::Color(C::Lit(0xFFFF99A4))), // ProgressBar_themeresources.xaml:10 -> Common_themeresources_any.xaml:78
    ("ProgressBarForeground", R::Solid(C::Accent(Acc::Light2), 1.0)), // ProgressBar_themeresources.xaml:6 -> Common_themeresources_any.xaml:125
    ("ProgressBarMinHeight", R::Num(3.0)), // ProgressBar_themeresources.xaml:29
    ("ProgressBarPausedForegroundColor", R::Color(C::Lit(0xFFFCE100))), // ProgressBar_themeresources.xaml:9 -> Common_themeresources_any.xaml:77
    ("ProgressBarTrackCornerRadius", R::Corner([0.5, 0.5, 0.5, 0.5])), // ProgressBar_themeresources.xaml:32
    ("ProgressBarTrackHeight", R::Num(1.0)), // ProgressBar_themeresources.xaml:30
    ("ProgressRingBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ProgressRing_themeresources.xaml:10 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ProgressRingForegroundThemeBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // ProgressRing_themeresources.xaml:9 -> Common_themeresources_any.xaml:125
    ("ProgressRingStrokeThickness", R::Num(4.0)), // ProgressRing_themeresources.xaml:17
    ("RadioButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:10 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:13 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:11 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBackgroundPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:12 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBackgroundThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // RadioButton_themeresources.xaml:46
    ("RadioButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:14 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:17 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:15 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:16 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("RadioButtonBorderThemeBrush", R::Solid(C::Lit(0xCCFFFFFF), 1.0)), // RadioButton_themeresources.xaml:47
    ("RadioButtonBorderThemeThickness", R::Num(1.0)), // RadioButton_themeresources.xaml:5
    ("RadioButtonCheckGlyphFill", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:34 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("RadioButtonCheckGlyphFillDisabled", R::Color(C::Lit(0xFF000000))), // RadioButton_themeresources.xaml:37 -> Common_themeresources_any.xaml:12
    ("RadioButtonCheckGlyphFillPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:35 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("RadioButtonCheckGlyphFillPressed", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:36 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("RadioButtonCheckGlyphPointerOverSize", R::Num(14.0)), // RadioButton_themeresources.xaml:180
    ("RadioButtonCheckGlyphPressedOverSize", R::Num(10.0)), // RadioButton_themeresources.xaml:181
    ("RadioButtonCheckGlyphSize", R::Num(12.0)), // RadioButton_themeresources.xaml:179
    ("RadioButtonCheckGlyphStroke", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // RadioButton_themeresources.xaml:38 -> Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RadioButtonCheckGlyphStrokeChecked", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:42 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("RadioButtonCheckGlyphStrokeCheckedDisabled", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // RadioButton_themeresources.xaml:45 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RadioButtonCheckGlyphStrokeCheckedPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:43 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("RadioButtonCheckGlyphStrokeCheckedPressed", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // RadioButton_themeresources.xaml:44 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("RadioButtonCheckGlyphStrokeDisabled", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // RadioButton_themeresources.xaml:41 -> Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RadioButtonCheckGlyphStrokePointerOver", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // RadioButton_themeresources.xaml:39 -> Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RadioButtonCheckGlyphStrokePressed", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // RadioButton_themeresources.xaml:40 -> Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RadioButtonContentDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // RadioButton_themeresources.xaml:48
    ("RadioButtonContentForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:49
    ("RadioButtonContentPointerOverForegroundThemeBrush", R::Solid(C::Sys("SystemColorHighlightTextColor"), 1.0)), // RadioButton_themeresources.xaml:60
    ("RadioButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // RadioButton_themeresources.xaml:50
    ("RadioButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // RadioButton_themeresources.xaml:51
    ("RadioButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66000000), 1.0)), // RadioButton_themeresources.xaml:52
    ("RadioButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:6 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RadioButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // RadioButton_themeresources.xaml:9 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("RadioButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RadioButtonForegroundPressed", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RadioButtonForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:53
    ("RadioButtonOuterEllipseCheckedFill", R::Solid(C::Accent(Acc::Light2), 1.0)), // RadioButton_themeresources.xaml:30 -> Common_themeresources_any.xaml:125
    ("RadioButtonOuterEllipseCheckedFillDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // RadioButton_themeresources.xaml:33 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("RadioButtonOuterEllipseCheckedFillPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // RadioButton_themeresources.xaml:31 -> Common_themeresources_any.xaml:126
    ("RadioButtonOuterEllipseCheckedFillPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // RadioButton_themeresources.xaml:32 -> Common_themeresources_any.xaml:127
    ("RadioButtonOuterEllipseCheckedStroke", R::Solid(C::Accent(Acc::Light2), 1.0)), // RadioButton_themeresources.xaml:26 -> Common_themeresources_any.xaml:125
    ("RadioButtonOuterEllipseCheckedStrokeDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // RadioButton_themeresources.xaml:29 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("RadioButtonOuterEllipseCheckedStrokePointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // RadioButton_themeresources.xaml:27 -> Common_themeresources_any.xaml:126
    ("RadioButtonOuterEllipseCheckedStrokePressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // RadioButton_themeresources.xaml:28 -> Common_themeresources_any.xaml:127
    ("RadioButtonOuterEllipseFill", R::Solid(C::Lit(0x19000000), 1.0)), // RadioButton_themeresources.xaml:22 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("RadioButtonOuterEllipseFillDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RadioButton_themeresources.xaml:25 -> Common_themeresources_any.xaml:119 -> Common_themeresources_any.xaml:33
    ("RadioButtonOuterEllipseFillPointerOver", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // RadioButton_themeresources.xaml:23 -> Common_themeresources_any.xaml:117 -> Common_themeresources_any.xaml:31
    ("RadioButtonOuterEllipseFillPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // RadioButton_themeresources.xaml:24 -> Common_themeresources_any.xaml:118 -> Common_themeresources_any.xaml:32
    ("RadioButtonOuterEllipseStroke", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // RadioButton_themeresources.xaml:18 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("RadioButtonOuterEllipseStrokeDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // RadioButton_themeresources.xaml:21 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("RadioButtonOuterEllipseStrokePointerOver", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // RadioButton_themeresources.xaml:19 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("RadioButtonOuterEllipseStrokePressed", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // RadioButton_themeresources.xaml:20 -> Common_themeresources_any.xaml:139 -> Common_themeresources_any.xaml:49
    ("RadioButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // RadioButton_themeresources.xaml:54
    ("RadioButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0xDEFFFFFF), 1.0)), // RadioButton_themeresources.xaml:55
    ("RadioButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:56
    ("RadioButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:57
    ("RadioButtonPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButton_themeresources.xaml:58
    ("RadioButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RadioButton_themeresources.xaml:59
    ("RadioButtonsColumnSpacing", R::Num(7.0)), // RadioButtons_themeresources.xaml:17
    ("RadioButtonsHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RadioButtons_themeresources.xaml:9 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RadioButtonsHeaderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // RadioButtons_themeresources.xaml:10 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("RadioButtonsRowSpacing", R::Num(8.0)), // RadioButtons_themeresources.xaml:18
    ("RadioButtonsTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // RadioButtons_themeresources.xaml:19
    ("RatingControlCaptionForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // RatingControl_themeresources.xaml:12 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("RatingControlCaptionTopMargin", R::Num(-12.5)), // RatingControl_themeresources.xaml:41
    ("RatingControlDisabledSelectedForeground", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // RatingControl_themeresources.xaml:11 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("RatingControlFontSizeForRendering", R::Num(32.0)), // RatingControl_themeresources.xaml:39
    ("RatingControlItemSpacing", R::Num(8.0)), // RatingControl_themeresources.xaml:40
    ("RatingControlPlaceholderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RatingControl_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RatingControlPointerOverPlaceholderForeground", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // RatingControl_themeresources.xaml:8 -> Common_themeresources_any.xaml:117 -> Common_themeresources_any.xaml:31
    ("RatingControlPointerOverSelectedForeground", R::Solid(C::Accent(Acc::Light2), 1.0)), // RatingControl_themeresources.xaml:10 -> Common_themeresources_any.xaml:125
    ("RatingControlPointerOverUnselectedForeground", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // RatingControl_themeresources.xaml:9 -> Common_themeresources_any.xaml:117 -> Common_themeresources_any.xaml:31
    ("RatingControlSelectedForeground", R::Solid(C::Accent(Acc::Light2), 1.0)), // RatingControl_themeresources.xaml:6 -> Common_themeresources_any.xaml:125
    ("RatingControlUnselectedForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // RatingControl_themeresources.xaml:5 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("RepeatButtonBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:6 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("RepeatButtonBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:9 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("RepeatButtonBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:7 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("RepeatButtonBackgroundPressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("RepeatButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // RepeatButton_themeresources.xaml:14 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RepeatButtonBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:17 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("RepeatButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // RepeatButton_themeresources.xaml:15 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("RepeatButtonBorderBrushPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:16 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("RepeatButtonBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:18
    ("RepeatButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // RepeatButton_themeresources.xaml:5
    ("RepeatButtonDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:19
    ("RepeatButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:20
    ("RepeatButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:21
    ("RepeatButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:10 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RepeatButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:13 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("RepeatButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:11 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("RepeatButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:12 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("RepeatButtonForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:22
    ("RepeatButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21FFFFFF), 1.0)), // RepeatButton_themeresources.xaml:23
    ("RepeatButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:24
    ("RepeatButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // RepeatButton_themeresources.xaml:25
    ("RepeatButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // RepeatButton_themeresources.xaml:26
    ("RepeatButtonTemplate", R::Ext("RepeatButtonTemplate")), // external
    ("ScrollBarBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:7 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:9 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:8 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:11 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:13 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:12 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonArrowForeground", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:22 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarButtonArrowForegroundDisabled", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:25 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("ScrollBarButtonArrowForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:23 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ScrollBarButtonArrowForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:24 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ScrollBarButtonArrowIconFontSize", R::Num(8.0)), // ScrollBar_themeresources.xaml:186
    ("ScrollBarButtonArrowScalePressed", R::Num(0.875)), // ScrollBar_themeresources.xaml:187
    ("ScrollBarButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:14 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:17 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:15 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("ScrollBarButtonBackgroundPressed", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:16 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:18 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:21 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonBorderBrushPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:19 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonBorderBrushPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:20 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarButtonForegroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:40
    ("ScrollBarButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:41
    ("ScrollBarButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:42
    ("ScrollBarButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ScrollBar_themeresources.xaml:43
    ("ScrollBarButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:44
    ("ScrollBarButtonPressedBorderThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:45
    ("ScrollBarButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:46
    ("ScrollBarColorChangeDuration", R::Str("00:00:00.083")), // ScrollBar_themeresources.xaml:175
    ("ScrollBarContractBeginTime", R::Str("00:00:00.50")), // ScrollBar_themeresources.xaml:189
    ("ScrollBarContractDelay", R::Str("00:00:02")), // ScrollBar_themeresources.xaml:178
    ("ScrollBarContractDuration", R::Str("00:00:00.167")), // ScrollBar_themeresources.xaml:176
    ("ScrollBarContractFinalKeyframe", R::Str("00:00:02.1")), // ScrollBar_themeresources.xaml:179
    ("ScrollBarCornerRadius", R::Corner([3.0, 3.0, 3.0, 3.0])), // ScrollBar_themeresources.xaml:190
    ("ScrollBarExpandBeginTime", R::Str("00:00:00.40")), // ScrollBar_themeresources.xaml:188
    ("ScrollBarExpandDuration", R::Str("00:00:00.167")), // ScrollBar_themeresources.xaml:173
    ("ScrollBarForeground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:10 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ScrollBarHorizontalDecreaseMargin", R::Thick([4.0, 0.0, 0.0, 0.0])), // ScrollBar_themeresources.xaml:195
    ("ScrollBarHorizontalIncreaseMargin", R::Thick([0.0, 0.0, 4.0, 0.0])), // ScrollBar_themeresources.xaml:196
    ("ScrollBarHorizontalThumbMinHeight", R::Num(8.0)), // ScrollBar_themeresources.xaml:184
    ("ScrollBarHorizontalThumbMinWidth", R::Num(30.0)), // ScrollBar_themeresources.xaml:183
    ("ScrollBarOpacityChangeDuration", R::Str("00:00:00.083")), // ScrollBar_themeresources.xaml:174
    ("ScrollBarPanningBackgroundThemeBrush", R::Solid(C::Lit(0xFFCDCDCD), 1.0)), // ScrollBar_themeresources.xaml:47
    ("ScrollBarPanningBorderThemeBrush", R::Solid(C::Lit(0x7D9A9A9A), 1.0)), // ScrollBar_themeresources.xaml:48
    ("ScrollBarPanningBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ScrollBar_themeresources.xaml:6
    ("ScrollBarPanningThumbBackground", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:38 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarPanningThumbBackgroundColor", R::Color(C::Lit(0x8BFFFFFF))), // ScrollBar_themeresources.xaml:58 -> Common_themeresources_any.xaml:22
    ("ScrollBarPanningThumbBackgroundDisabled", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:39 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("ScrollBarSize", R::Num(12.0)), // ScrollBar_themeresources.xaml:180
    ("ScrollBarThumbBackground", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:37 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarThumbBackgroundColor", R::Color(C::Lit(0x8BFFFFFF))), // ScrollBar_themeresources.xaml:57 -> Common_themeresources_any.xaml:22
    ("ScrollBarThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFFCDCDCD), 1.0)), // ScrollBar_themeresources.xaml:49
    ("ScrollBarThumbBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollBar_themeresources.xaml:30 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ScrollBarThumbBorderThemeBrush", R::Solid(C::Lit(0x3B555555), 1.0)), // ScrollBar_themeresources.xaml:50
    ("ScrollBarThumbFill", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:26 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarThumbFillDisabled", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:29 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("ScrollBarThumbFillPointerOver", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:27 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarThumbFillPressed", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ScrollBar_themeresources.xaml:28 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("ScrollBarThumbOffset", R::Num(2.0)), // ScrollBar_themeresources.xaml:177
    ("ScrollBarThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDADADA), 1.0)), // ScrollBar_themeresources.xaml:51
    ("ScrollBarThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0x6BB7B7B7), 1.0)), // ScrollBar_themeresources.xaml:52
    ("ScrollBarThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0x99000000), 1.0)), // ScrollBar_themeresources.xaml:53
    ("ScrollBarThumbPressedBorderThemeBrush", R::Solid(C::Lit(0xED555555), 1.0)), // ScrollBar_themeresources.xaml:54
    ("ScrollBarThumbStrokeThickness", R::Num(6.0)), // ScrollBar_themeresources.xaml:185
    ("ScrollBarTrackBackgroundThemeBrush", R::Solid(C::Lit(0x59D5D5D5), 1.0)), // ScrollBar_themeresources.xaml:55
    ("ScrollBarTrackBorderThemeBrush", R::Solid(C::Lit(0x59D5D5D5), 1.0)), // ScrollBar_themeresources.xaml:56
    ("ScrollBarTrackBorderThemeThickness", R::Num(0.0)), // ScrollBar_themeresources.xaml:5
    ("ScrollBarTrackFill", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:31 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarTrackFillDisabled", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:33 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarTrackFillPointerOver", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:32 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarTrackStroke", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:34 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarTrackStrokeDisabled", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:36 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarTrackStrokePointerOver", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ScrollBar_themeresources.xaml:35 -> AcrylicBrush_themeresources.xaml:44
    ("ScrollBarVerticalDecreaseMargin", R::Thick([0.0, 4.0, 0.0, 0.0])), // ScrollBar_themeresources.xaml:197
    ("ScrollBarVerticalIncreaseMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ScrollBar_themeresources.xaml:198
    ("ScrollBarVerticalThumbMinHeight", R::Num(30.0)), // ScrollBar_themeresources.xaml:181
    ("ScrollBarVerticalThumbMinWidth", R::Num(8.0)), // ScrollBar_themeresources.xaml:182
    ("ScrollViewerScrollBarMargin", R::Thick([1.0, 1.0, 1.0, 1.0])), // ScrollViewer_themeresources.xaml:14
    ("ScrollViewerScrollBarSeparatorBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ScrollViewer_themeresources.xaml:5 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ScrollViewerSeparatorContractBeginTime", R::Str("00:00:02.00")), // ScrollViewer_themeresources.xaml:17
    ("ScrollViewerSeparatorContractDelay", R::Str("00:00:02")), // ScrollViewer_themeresources.xaml:18
    ("ScrollViewerSeparatorContractDuration", R::Str("00:00:00.1")), // ScrollViewer_themeresources.xaml:19
    ("ScrollViewerSeparatorContractFinalKeyframe", R::Str("00:00:02.1")), // ScrollViewer_themeresources.xaml:20
    ("ScrollViewerSeparatorExpandBeginTime", R::Str("00:00:00.40")), // ScrollViewer_themeresources.xaml:15
    ("ScrollViewerSeparatorExpandDuration", R::Str("00:00:00.1")), // ScrollViewer_themeresources.xaml:16
    ("SettingsCardActionIconMargin", R::Thick([14.0, 0.0, 0.0, 0.0])), // SettingsCard.xaml:107
    ("SettingsCardActionIconMaxSize", R::Num(13.0)), // SettingsCard.xaml:108
    ("SettingsCardBackground", R::Solid(C::Lit(0x0DFFFFFF), 1.0)), // SettingsCard.xaml:11 -> Common_themeresources_any.xaml:146 -> Common_themeresources_any.xaml:56
    ("SettingsCardBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // SettingsCard.xaml:17 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("SettingsCardBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // SettingsCard.xaml:13 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("SettingsCardBackgroundPressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // SettingsCard.xaml:15 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("SettingsCardBitmapIconDisabledOpacity", R::Num(0.4)), // SettingsCard.xaml:112
    ("SettingsCardBorderBrush", R::Solid(C::Lit(0x19000000), 1.0)), // SettingsCard.xaml:29 -> Common_themeresources_any.xaml:136 -> Common_themeresources_any.xaml:46
    ("SettingsCardBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // SettingsCard.xaml:35 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("SettingsCardBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // SettingsCard.xaml:31 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("SettingsCardBorderBrushPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // SettingsCard.xaml:33 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("SettingsCardBorderThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // SettingsCard.xaml:98
    ("SettingsCardContentMinWidth", R::Num(120.0)), // SettingsCard.xaml:105
    ("SettingsCardDescriptionFontSize", R::Num(12.0)), // SettingsCard.xaml:102
    ("SettingsCardForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // SettingsCard.xaml:20 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("SettingsCardForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // SettingsCard.xaml:26 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("SettingsCardForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // SettingsCard.xaml:22 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("SettingsCardForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // SettingsCard.xaml:24 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("SettingsCardHeaderIconMargin", R::Thick([2.0, 0.0, 20.0, 0.0])), // SettingsCard.xaml:106
    ("SettingsCardHeaderIconMaxSize", R::Num(20.0)), // SettingsCard.xaml:103
    ("SettingsCardLeftIndention", R::Num(0.0)), // SettingsCard.xaml:104
    ("SettingsCardMinHeight", R::Num(68.0)), // SettingsCard.xaml:101
    ("SettingsCardMinWidth", R::Num(148.0)), // SettingsCard.xaml:100
    ("SettingsCardPadding", R::Thick([16.0, 16.0, 16.0, 16.0])), // SettingsCard.xaml:99
    ("SettingsCardVerticalHeaderContentSpacing", R::Num(8.0)), // SettingsCard.xaml:109
    ("SettingsCardWrapNoIconThreshold", R::Num(286.0)), // SettingsCard.xaml:111
    ("SettingsCardWrapThreshold", R::Num(476.0)), // SettingsCard.xaml:110
    ("SettingsExpanderChevronButtonHeight", R::Num(32.0)), // SettingsExpander.xaml:21
    ("SettingsExpanderChevronButtonWidth", R::Num(32.0)), // SettingsExpander.xaml:20
    ("SettingsExpanderChevronToolTip", R::Str("Show all settings")), // SettingsExpander.xaml:14
    ("SettingsExpanderContentMinHeight", R::Num(16.0)), // SettingsExpander.xaml:19
    ("SettingsExpanderHeaderPadding", R::Thick([16.0, 16.0, 4.0, 16.0])), // SettingsExpander.xaml:15
    ("SettingsExpanderItemBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // SettingsExpander.xaml:17
    ("SettingsExpanderItemPadding", R::Thick([58.0, 8.0, 44.0, 8.0])), // SettingsExpander.xaml:16
    ("SliderBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:33
    ("SliderBorderThemeThickness", R::Thick([0.0, 0.0, 0.0, 0.0])), // Slider_themeresources.xaml:7
    ("SliderContainerBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // generic.xaml:330 -> Common_themeresources.xaml:6
    ("SliderContainerBackgroundDisabled", R::Color(C::Lit(0x00FFFFFF))), // Slider_themeresources.xaml:13 -> Common_themeresources_any.xaml:20
    ("SliderContainerBackgroundPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:10 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("SliderContainerBackgroundPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:11 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("SliderDisabledBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Slider_themeresources.xaml:34
    ("SliderHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:28 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("SliderHeaderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Slider_themeresources.xaml:29 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("SliderHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:54
    ("SliderHeaderThemeFontWeight", R::Str("Normal")), // Slider_themeresources.xaml:9
    ("SliderHeaderThemeMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // Slider_themeresources.xaml:8
    ("SliderHorizontalHeight", R::Num(32.0)), // Slider_themeresources.xaml:167
    ("SliderHorizontalThumbHeight", R::Num(18.0)), // Slider_themeresources.xaml:170
    ("SliderHorizontalThumbWidth", R::Num(18.0)), // Slider_themeresources.xaml:169
    ("SliderInlineTickBarFill", R::Solid(C::Lit(0xB31E1E1E), 1.0)), // Slider_themeresources.xaml:32 -> Common_themeresources_any.xaml:107 -> Common_themeresources_any.xaml:21
    ("SliderInnerThumbHeight", R::Num(12.0)), // Slider_themeresources.xaml:166
    ("SliderInnerThumbWidth", R::Num(12.0)), // Slider_themeresources.xaml:173
    ("SliderOuterThumbBackground", R::Solid(C::Lit(0xFF454545), 1.0)), // Slider_themeresources.xaml:19 -> Common_themeresources_any.xaml:110 -> Common_themeresources_any.xaml:24
    ("SliderOutsideTickBarThemeHeight", R::Num(4.0)), // Slider_themeresources.xaml:5
    ("SliderPostContentMargin", R::Num(14.0)), // Slider_themeresources.xaml:165
    ("SliderPreContentMargin", R::Num(14.0)), // Slider_themeresources.xaml:164
    ("SliderThumbBackground", R::Solid(C::Accent(Acc::Light2), 1.0)), // Slider_themeresources.xaml:14 -> Common_themeresources_any.xaml:125
    ("SliderThumbBackgroundDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // Slider_themeresources.xaml:17 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("SliderThumbBackgroundPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // Slider_themeresources.xaml:15 -> Common_themeresources_any.xaml:126
    ("SliderThumbBackgroundPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // Slider_themeresources.xaml:16 -> Common_themeresources_any.xaml:127
    ("SliderThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:35
    ("SliderThumbBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // Slider_themeresources.xaml:18 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("SliderThumbBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:36
    ("SliderThumbCornerRadius", R::Corner([10.0, 10.0, 10.0, 10.0])), // Slider_themeresources.xaml:163
    ("SliderThumbDisabledBackgroundThemeBrush", R::Solid(C::Lit(0xFF7E7E7E), 1.0)), // Slider_themeresources.xaml:37
    ("SliderThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:38
    ("SliderThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:39
    ("SliderThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:40
    ("SliderThumbPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Slider_themeresources.xaml:41
    ("SliderThumbStyle", R::Ext("SliderThumbStyle")), // external
    ("SliderTickBarFill", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Slider_themeresources.xaml:30 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("SliderTickBarFillDisabled", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // Slider_themeresources.xaml:31 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("SliderTickMarkInlineBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Slider_themeresources.xaml:42
    ("SliderTickMarkInlineDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Slider_themeresources.xaml:43
    ("SliderTickMarkOutsideDisabledForegroundThemeBrush", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // Slider_themeresources.xaml:45
    ("SliderTickmarkOutsideBackgroundThemeBrush", R::Solid(C::Lit(0x80FFFFFF), 1.0)), // Slider_themeresources.xaml:44
    ("SliderTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // Slider_themeresources.xaml:161
    ("SliderTrackBackgroundThemeBrush", R::Solid(C::Lit(0x29FFFFFF), 1.0)), // Slider_themeresources.xaml:46
    ("SliderTrackCornerRadius", R::Corner([2.0, 2.0, 2.0, 2.0])), // Slider_themeresources.xaml:162
    ("SliderTrackDecreaseBackgroundThemeBrush", R::Solid(C::Lit(0xFF5B2EC5), 1.0)), // Slider_themeresources.xaml:47
    ("SliderTrackDecreaseDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x1FFFFFFF), 1.0)), // Slider_themeresources.xaml:48
    ("SliderTrackDecreasePointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF724BCD), 1.0)), // Slider_themeresources.xaml:49
    ("SliderTrackDecreasePressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF8152EF), 1.0)), // Slider_themeresources.xaml:50
    ("SliderTrackDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x29FFFFFF), 1.0)), // Slider_themeresources.xaml:51
    ("SliderTrackFill", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Slider_themeresources.xaml:20 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("SliderTrackFillDisabled", R::Solid(C::Lit(0x3FFFFFFF), 1.0)), // Slider_themeresources.xaml:23 -> Common_themeresources_any.xaml:109 -> Common_themeresources_any.xaml:23
    ("SliderTrackFillPointerOver", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Slider_themeresources.xaml:21 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("SliderTrackFillPressed", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Slider_themeresources.xaml:22 -> Common_themeresources_any.xaml:108 -> Common_themeresources_any.xaml:22
    ("SliderTrackPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x46FFFFFF), 1.0)), // Slider_themeresources.xaml:52
    ("SliderTrackPressedBackgroundThemeBrush", R::Solid(C::Lit(0x59FFFFFF), 1.0)), // Slider_themeresources.xaml:53
    ("SliderTrackThemeHeight", R::Num(4.0)), // Slider_themeresources.xaml:6
    ("SliderTrackValueFill", R::Solid(C::Accent(Acc::Light2), 1.0)), // Slider_themeresources.xaml:24 -> Common_themeresources_any.xaml:125
    ("SliderTrackValueFillDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // Slider_themeresources.xaml:27 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("SliderTrackValueFillPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // Slider_themeresources.xaml:25 -> Common_themeresources_any.xaml:126
    ("SliderTrackValueFillPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // Slider_themeresources.xaml:26 -> Common_themeresources_any.xaml:127
    ("SliderVerticalThumbHeight", R::Num(18.0)), // Slider_themeresources.xaml:172
    ("SliderVerticalThumbWidth", R::Num(18.0)), // Slider_themeresources.xaml:171
    ("SliderVerticalWidth", R::Num(32.0)), // Slider_themeresources.xaml:168
    ("SmokeFillColorDefault", R::Color(C::Lit(0x4D000000))), // Common_themeresources_any.xaml:59
    ("SmokeFillColorDefaultBrush", R::Solid(C::Lit(0x4D000000), 1.0)), // Common_themeresources_any.xaml:149 -> Common_themeresources_any.xaml:59
    ("SolidBackgroundFillColorBase", R::Color(C::Lit(0xFF202020))), // Common_themeresources_any.xaml:68
    ("SolidBackgroundFillColorBaseAlt", R::Color(C::Lit(0xFF0A0A0A))), // Common_themeresources_any.xaml:75
    ("SolidBackgroundFillColorBaseAltBrush", R::Solid(C::Lit(0xFF0A0A0A), 1.0)), // Common_themeresources_any.xaml:164 -> Common_themeresources_any.xaml:75
    ("SolidBackgroundFillColorBaseBrush", R::Solid(C::Lit(0xFF202020), 1.0)), // Common_themeresources_any.xaml:158 -> Common_themeresources_any.xaml:68
    ("SolidBackgroundFillColorQuarternary", R::Color(C::Lit(0xFF2C2C2C))), // Common_themeresources_any.xaml:71
    ("SolidBackgroundFillColorQuarternaryBrush", R::Solid(C::Lit(0xFF2C2C2C), 1.0)), // Common_themeresources_any.xaml:161 -> Common_themeresources_any.xaml:71
    ("SolidBackgroundFillColorQuinary", R::Color(C::Lit(0xFF333333))), // Common_themeresources_any.xaml:72
    ("SolidBackgroundFillColorQuinaryBrush", R::Solid(C::Lit(0xFF333333), 1.0)), // Common_themeresources_any.xaml:162 -> Common_themeresources_any.xaml:72
    ("SolidBackgroundFillColorSecondary", R::Color(C::Lit(0xFF1C1C1C))), // Common_themeresources_any.xaml:69
    ("SolidBackgroundFillColorSecondaryBrush", R::Solid(C::Lit(0xFF1C1C1C), 1.0)), // Common_themeresources_any.xaml:159 -> Common_themeresources_any.xaml:69
    ("SolidBackgroundFillColorSenary", R::Color(C::Lit(0xFF373737))), // Common_themeresources_any.xaml:73
    ("SolidBackgroundFillColorSenaryBrush", R::Solid(C::Lit(0xFF373737), 1.0)), // Common_themeresources_any.xaml:163 -> Common_themeresources_any.xaml:73
    ("SolidBackgroundFillColorTertiary", R::Color(C::Lit(0xFF282828))), // Common_themeresources_any.xaml:70
    ("SolidBackgroundFillColorTertiaryBrush", R::Solid(C::Lit(0xFF282828), 1.0)), // Common_themeresources_any.xaml:160 -> Common_themeresources_any.xaml:70
    ("SolidBackgroundFillColorTransparent", R::Color(C::Lit(0x00202020))), // Common_themeresources_any.xaml:74
    ("SplitViewCompactPaneThemeLength", R::Num(48.0)), // SplitView_themeresources.xaml:6
    ("SplitViewLeftBorderThemeThickness", R::Thick([0.0, 0.0, 1.0, 0.0])), // SplitView_themeresources.xaml:7
    ("SplitViewLightDismissOverlayBackground", R::Solid(C::Lit(0x99000000), 1.0)), // SplitView_themeresources.xaml:9 -> generic.xaml:313 -> generic.xaml:204
    ("SplitViewOpenPaneThemeLength", R::Num(320.0)), // SplitView_themeresources.xaml:5
    ("SplitViewPaneAnimationCloseDuration", R::Str("00:00:00.1")), // SplitView_themeresources.xaml:12
    ("SplitViewPaneAnimationOpenDuration", R::Str("00:00:00.2")), // SplitView_themeresources.xaml:10
    ("SplitViewPaneAnimationOpenPreDuration", R::Str("00:00:00.19999")), // SplitView_themeresources.xaml:11
    ("SplitViewPaneRootCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // SplitView_themeresources.xaml:13
    ("SplitViewRightBorderThemeThickness", R::Thick([1.0, 0.0, 0.0, 0.0])), // SplitView_themeresources.xaml:8
    ("SubtitleTextBlockFontSize", R::Num(20.0)), // TextBlock_themeresources.xaml:6
    ("SubtleButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:17 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("SubtleButtonBackgroundDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:20 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("SubtleButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Button_themeresources.xaml:18 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("SubtleButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // Button_themeresources.xaml:19 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("SubtleButtonBorderBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:25 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("SubtleButtonBorderBrushDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Button_themeresources.xaml:28 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("SubtleButtonBorderBrushPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Button_themeresources.xaml:26 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("SubtleButtonBorderBrushPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // Button_themeresources.xaml:27 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("SubtleButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:21 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("SubtleButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Button_themeresources.xaml:24 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("SubtleButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Button_themeresources.xaml:22 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("SubtleButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // Button_themeresources.xaml:23 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("SubtleFillColorDisabled", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:28
    ("SubtleFillColorDisabledBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:114 -> Common_themeresources_any.xaml:28
    ("SubtleFillColorSecondary", R::Color(C::Lit(0x0FFFFFFF))), // Common_themeresources_any.xaml:26
    ("SubtleFillColorSecondaryBrush", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("SubtleFillColorTertiary", R::Color(C::Lit(0x0AFFFFFF))), // Common_themeresources_any.xaml:27
    ("SubtleFillColorTertiaryBrush", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("SubtleFillColorTransparent", R::Color(C::Lit(0x00FFFFFF))), // Common_themeresources_any.xaml:25
    ("SubtleFillColorTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("SurfaceStrokeColorDefault", R::Color(C::Lit(0x66757575))), // Common_themeresources_any.xaml:50
    ("SurfaceStrokeColorDefaultBrush", R::Solid(C::Lit(0x66757575), 1.0)), // Common_themeresources_any.xaml:140 -> Common_themeresources_any.xaml:50
    ("SurfaceStrokeColorFlyout", R::Color(C::Lit(0x33000000))), // Common_themeresources_any.xaml:51
    ("SurfaceStrokeColorFlyoutBrush", R::Solid(C::Lit(0x33000000), 1.0)), // Common_themeresources_any.xaml:141 -> Common_themeresources_any.xaml:51
    ("SurfaceStrokeColorInverse", R::Color(C::Lit(0x0F000000))), // Common_themeresources_any.xaml:52
    ("SurfaceStrokeColorInverseBrush", R::Solid(C::Lit(0x0F000000), 1.0)), // Common_themeresources_any.xaml:142 -> Common_themeresources_any.xaml:52
    ("SymbolThemeFontFamily", R::Str("Segoe Fluent Icons,Segoe MDL2 Assets")), // generic.xaml:20
    ("SystemChromeAltHighColor", R::Color(C::Lit(0xFF1C1C1C))), // AcrylicBrush_themeresources.xaml:7
    ("SystemChromeAltMediumHighColor", R::Color(C::Lit(0xCC1F1F1F))), // AcrylicBrush_themeresources.xaml:6
    ("SystemChromeMediumHighColor", R::Color(C::Lit(0xFF323232))), // AcrylicBrush_themeresources.xaml:5
    ("SystemColorButtonFaceColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:180
    ("SystemColorButtonTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:181
    ("SystemColorGrayTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:185
    ("SystemColorHighlightColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:182
    ("SystemColorHighlightTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:183
    ("SystemColorHotlightColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:184
    ("SystemColorWindowColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:179
    ("SystemColorWindowTextColorBrush", R::Solid(C::Lit(0xFFFF00FF), 1.0)), // Common_themeresources_any.xaml:178
    ("SystemControlAccentAcrylicElementAccentMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Base), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Base), always_fallback: false })), // AcrylicBrush_themeresources.xaml:11
    ("SystemControlAccentAcrylicWindowAccentMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Base), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Base), always_fallback: false })), // AcrylicBrush_themeresources.xaml:10
    ("SystemControlAccentDark1AcrylicElementAccentDark1Brush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: None, fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:13
    ("SystemControlAccentDark1AcrylicWindowAccentDark1Brush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark1), tint_opacity: 0.8, luminosity: None, fallback: C::Accent(Acc::Dark1), always_fallback: false })), // AcrylicBrush_themeresources.xaml:12
    ("SystemControlAccentDark2AcrylicElementAccentDark2MediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:15
    ("SystemControlAccentDark2AcrylicWindowAccentDark2MediumHighBrush", R::Acrylic(&Acrylic { tint: C::Accent(Acc::Dark2), tint_opacity: 0.7, luminosity: None, fallback: C::Accent(Acc::Dark2), always_fallback: false })), // AcrylicBrush_themeresources.xaml:14
    ("SystemControlAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:9 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlAcrylicElementMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:17 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:8 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlAcrylicWindowMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:16 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlAltHighAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:41 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:202
    ("SystemControlAltHighAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:40 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:202
    ("SystemControlAltLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:37 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:203
    ("SystemControlAltLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:36 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:203
    ("SystemControlAltMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:39 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:206
    ("SystemControlAltMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66000000), always_fallback: false })), // AcrylicBrush_themeresources.xaml:38 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:206
    ("SystemControlBaseHighAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:21 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseHighAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:25 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseHighAcrylicElementMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:23 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseHighAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:20 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseHighAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:24 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseHighAcrylicWindowMediumHighBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.7, luminosity: None, fallback: C::Lit(0xFFFFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:22 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:207
    ("SystemControlBaseLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:33 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:208
    ("SystemControlBaseLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0x33FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:32 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:208
    ("SystemControlBaseMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:35 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:211
    ("SystemControlBaseMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0x66FFFFFF), always_fallback: false })), // AcrylicBrush_themeresources.xaml:34 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:211
    ("SystemControlChromeHighAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF767676), always_fallback: false })), // AcrylicBrush_themeresources.xaml:31 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:219
    ("SystemControlChromeHighAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF767676), always_fallback: false })), // AcrylicBrush_themeresources.xaml:30 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:219
    ("SystemControlChromeLowAcrylicElementBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF171717), always_fallback: false })), // AcrylicBrush_themeresources.xaml:27 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:220
    ("SystemControlChromeLowAcrylicWindowBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.8, luminosity: None, fallback: C::Lit(0xFF171717), always_fallback: false })), // AcrylicBrush_themeresources.xaml:26 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:220
    ("SystemControlChromeMediumAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:29 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlChromeMediumAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF1F1F1F), always_fallback: false })), // AcrylicBrush_themeresources.xaml:28 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:221
    ("SystemControlChromeMediumLowAcrylicElementMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF2B2B2B), always_fallback: false })), // AcrylicBrush_themeresources.xaml:19 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:222
    ("SystemControlChromeMediumLowAcrylicWindowMediumBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF1C1C1C), tint_opacity: 0.6, luminosity: None, fallback: C::Lit(0xFF2B2B2B), always_fallback: false })), // AcrylicBrush_themeresources.xaml:18 -> AcrylicBrush_themeresources.xaml:7 -> generic.xaml:222
    ("SystemControlDescriptionTextForegroundBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // generic.xaml:327 -> generic.xaml:321 -> generic.xaml:209
    ("SystemControlFocusVisualPrimaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources.xaml:15 -> Common_themeresources_any.xaml:144 -> Common_themeresources_any.xaml:54
    ("SystemControlFocusVisualSecondaryBrush", R::Solid(C::Lit(0xB3000000), 1.0)), // Common_themeresources.xaml:16 -> Common_themeresources_any.xaml:145 -> Common_themeresources_any.xaml:55
    ("SystemControlForegroundAccentBrush", R::Solid(C::Accent(Acc::Base), 1.0)), // generic.xaml:260
    ("SystemControlForegroundTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // generic.xaml:276
    ("SystemControlHighlightListAccentMediumLowBrush", R::Solid(C::Accent(Acc::Base), 0.75)), // Common_themeresources.xaml:8
    ("SystemControlHighlightListAccentVeryHighBrush", R::Solid(C::Accent(Acc::Base), 0.9)), // Common_themeresources.xaml:7
    ("SystemControlPageBackgroundChromeLowBrush", R::Solid(C::Lit(0xFF171717), 1.0)), // generic.xaml:317 -> generic.xaml:220
    ("SystemControlTransientBorderBrush", R::Solid(C::Lit(0xFF000000), 0.36)), // AcrylicBrush_themeresources.xaml:42
    ("SystemControlTransparentBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // Common_themeresources.xaml:6
    ("SystemControlTransparentColor", R::Color(C::Lit(0x00000000))), // Common_themeresources.xaml:5
    ("SystemFillColorAttentionBackground", R::Color(C::Lit(0x08FFFFFF))), // Common_themeresources_any.xaml:81
    ("SystemFillColorAttentionBackgroundBrush", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Common_themeresources_any.xaml:171 -> Common_themeresources_any.xaml:81
    ("SystemFillColorAttentionBrush", R::Solid(C::Accent(Acc::Light2), 1.0)), // Common_themeresources_any.xaml:165
    ("SystemFillColorCaution", R::Color(C::Lit(0xFFFCE100))), // Common_themeresources_any.xaml:77
    ("SystemFillColorCautionBackground", R::Color(C::Lit(0xFF433519))), // Common_themeresources_any.xaml:83
    ("SystemFillColorCautionBackgroundBrush", R::Solid(C::Lit(0xFF433519), 1.0)), // Common_themeresources_any.xaml:173 -> Common_themeresources_any.xaml:83
    ("SystemFillColorCautionBrush", R::Solid(C::Lit(0xFFFCE100), 1.0)), // Common_themeresources_any.xaml:167 -> Common_themeresources_any.xaml:77
    ("SystemFillColorCritical", R::Color(C::Lit(0xFFFF99A4))), // Common_themeresources_any.xaml:78
    ("SystemFillColorCriticalBackground", R::Color(C::Lit(0xFF442726))), // Common_themeresources_any.xaml:84
    ("SystemFillColorCriticalBackgroundBrush", R::Solid(C::Lit(0xFF442726), 1.0)), // Common_themeresources_any.xaml:174 -> Common_themeresources_any.xaml:84
    ("SystemFillColorCriticalBrush", R::Solid(C::Lit(0xFFFF99A4), 1.0)), // Common_themeresources_any.xaml:168 -> Common_themeresources_any.xaml:78
    ("SystemFillColorNeutral", R::Color(C::Lit(0x8BFFFFFF))), // Common_themeresources_any.xaml:79
    ("SystemFillColorNeutralBackground", R::Color(C::Lit(0x08FFFFFF))), // Common_themeresources_any.xaml:85
    ("SystemFillColorNeutralBackgroundBrush", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // Common_themeresources_any.xaml:175 -> Common_themeresources_any.xaml:85
    ("SystemFillColorNeutralBrush", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // Common_themeresources_any.xaml:169 -> Common_themeresources_any.xaml:79
    ("SystemFillColorSolidAttentionBackground", R::Color(C::Lit(0xFF2E2E2E))), // Common_themeresources_any.xaml:86
    ("SystemFillColorSolidAttentionBackgroundBrush", R::Solid(C::Lit(0xFF2E2E2E), 1.0)), // Common_themeresources_any.xaml:176 -> Common_themeresources_any.xaml:86
    ("SystemFillColorSolidNeutral", R::Color(C::Lit(0xFF9D9D9D))), // Common_themeresources_any.xaml:80
    ("SystemFillColorSolidNeutralBackground", R::Color(C::Lit(0xFF2E2E2E))), // Common_themeresources_any.xaml:87
    ("SystemFillColorSolidNeutralBackgroundBrush", R::Solid(C::Lit(0xFF2E2E2E), 1.0)), // Common_themeresources_any.xaml:177 -> Common_themeresources_any.xaml:87
    ("SystemFillColorSolidNeutralBrush", R::Solid(C::Lit(0xFF9D9D9D), 1.0)), // Common_themeresources_any.xaml:170 -> Common_themeresources_any.xaml:80
    ("SystemFillColorSuccess", R::Color(C::Lit(0xFF6CCB5F))), // Common_themeresources_any.xaml:76
    ("SystemFillColorSuccessBackground", R::Color(C::Lit(0xFF393D1B))), // Common_themeresources_any.xaml:82
    ("SystemFillColorSuccessBackgroundBrush", R::Solid(C::Lit(0xFF393D1B), 1.0)), // Common_themeresources_any.xaml:172 -> Common_themeresources_any.xaml:82
    ("SystemFillColorSuccessBrush", R::Solid(C::Lit(0xFF6CCB5F), 1.0)), // Common_themeresources_any.xaml:166 -> Common_themeresources_any.xaml:76
    ("TemporaryTextFillColorDisabled", R::Color(C::Lit(0x5DFEFEFE))), // TextBox_themeresources.xaml:22
    ("TextBoxBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:7
    ("TextBoxBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:8
    ("TextBoxButtonBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:9
    ("TextBoxButtonBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:10
    ("TextBoxButtonForegroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // TextBox_themeresources.xaml:11
    ("TextBoxButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFDEDEDE), 1.0)), // TextBox_themeresources.xaml:12
    ("TextBoxButtonPointerOverBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:13
    ("TextBoxButtonPointerOverForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:14
    ("TextBoxButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:15
    ("TextBoxButtonPressedBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:16
    ("TextBoxButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:17
    ("TextBoxDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // TextBox_themeresources.xaml:18
    ("TextBoxDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // TextBox_themeresources.xaml:19
    ("TextBoxDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFF666666), 1.0)), // TextBox_themeresources.xaml:20
    ("TextBoxForegroundHeaderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:5
    ("TextBoxForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // TextBox_themeresources.xaml:21
    ("TextBoxIconFontSize", R::Num(12.0)), // TextBox_themeresources.xaml:177
    ("TextBoxInnerButtonMargin", R::Thick([0.0, 4.0, 4.0, 4.0])), // TextBox_themeresources.xaml:176
    ("TextBoxPlaceholderTextThemeBrush", R::Solid(C::Lit(0xAB000000), 1.0)), // TextBox_themeresources.xaml:6
    ("TextBoxTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 8.0])), // TextBox_themeresources.xaml:175
    ("TextControlBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // TextBox_themeresources.xaml:23 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("TextControlBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // TextBox_themeresources.xaml:26 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("TextControlBackgroundFocused", R::Solid(C::Lit(0xB31E1E1E), 1.0)), // TextBox_themeresources.xaml:25 -> Common_themeresources_any.xaml:107 -> Common_themeresources_any.xaml:21
    ("TextControlBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // TextBox_themeresources.xaml:24 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("TextControlBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x8BFFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // TextBox_themeresources.xaml:27 -> TextBox_themeresources.xaml:48 -> Common_themeresources_any.xaml:48 -> Common_themeresources_any.xaml:39
    ("TextControlBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // TextBox_themeresources.xaml:30 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("TextControlBorderBrushFocused", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(1.0, C::Accent(Acc::Light2)), (1.0, C::Lit(0x12FFFFFF))] })), // TextBox_themeresources.xaml:29 -> TextBox_themeresources.xaml:57 -> Common_themeresources_any.xaml:39
    ("TextControlBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x8BFFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // TextBox_themeresources.xaml:28 -> TextBox_themeresources.xaml:48 -> Common_themeresources_any.xaml:48 -> Common_themeresources_any.xaml:39
    ("TextControlBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // Common_themeresources.xaml:10
    ("TextControlBorderThemeThicknessFocused", R::Thick([1.0, 1.0, 1.0, 2.0])), // Common_themeresources.xaml:11
    ("TextControlButtonBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // generic.xaml:889 -> Common_themeresources.xaml:6
    ("TextControlButtonBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // TextBox_themeresources.xaml:40 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("TextControlButtonBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // TextBox_themeresources.xaml:41 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("TextControlButtonBorderBrush", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:42 -> Common_themeresources_any.xaml:20
    ("TextControlButtonBorderBrushPointerOver", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:43 -> Common_themeresources_any.xaml:20
    ("TextControlButtonBorderBrushPressed", R::Color(C::Lit(0x00FFFFFF))), // TextBox_themeresources.xaml:44 -> Common_themeresources_any.xaml:20
    ("TextControlButtonForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // TextBox_themeresources.xaml:45 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextControlButtonForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // TextBox_themeresources.xaml:46 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextControlButtonForegroundPressed", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // TextBox_themeresources.xaml:47 -> Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("TextControlElevationBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.5, C::Lit(0x8BFFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // TextBox_themeresources.xaml:48 -> Common_themeresources_any.xaml:48 -> Common_themeresources_any.xaml:39
    ("TextControlElevationBorderFocusedBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 2.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(1.0, C::Accent(Acc::Light2)), (1.0, C::Lit(0x12FFFFFF))] })), // TextBox_themeresources.xaml:57 -> Common_themeresources_any.xaml:39
    ("TextControlForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:31 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TextControlForegroundDisabled", R::Color(C::Lit(0x5DFEFEFE))), // TextBox_themeresources.xaml:34 -> TextBox_themeresources.xaml:22
    ("TextControlForegroundFocused", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:33 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TextControlForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // TextBox_themeresources.xaml:32 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TextControlHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // generic.xaml:886 -> generic.xaml:263 -> generic.xaml:207
    ("TextControlHeaderForegroundDisabled", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // generic.xaml:887 -> generic.xaml:250 -> generic.xaml:211
    ("TextControlPlaceholderForeground", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // TextBox_themeresources.xaml:35 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextControlPlaceholderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // TextBox_themeresources.xaml:38 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("TextControlPlaceholderForegroundFocused", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // TextBox_themeresources.xaml:37 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextControlPlaceholderForegroundPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // TextBox_themeresources.xaml:36 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextControlSelectionHighlightColor", R::Solid(C::Accent(Acc::Base), 1.0)), // TextBox_themeresources.xaml:39 -> Common_themeresources_any.xaml:124
    ("TextControlThemeMinHeight", R::Num(32.0)), // generic.xaml:96
    ("TextControlThemeMinWidth", R::Num(64.0)), // generic.xaml:97
    ("TextControlThemePadding", R::Thick([10.0, 5.0, 6.0, 6.0])), // Common_themeresources.xaml:12
    ("TextFillColorDisabled", R::Color(C::Lit(0x5DFFFFFF))), // Common_themeresources_any.xaml:8
    ("TextFillColorDisabledBrush", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("TextFillColorInverse", R::Color(C::Lit(0xE4000000))), // Common_themeresources_any.xaml:9
    ("TextFillColorInverseBrush", R::Solid(C::Lit(0xE4000000), 1.0)), // Common_themeresources_any.xaml:92 -> Common_themeresources_any.xaml:9
    ("TextFillColorPrimary", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:5
    ("TextFillColorPrimaryBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TextFillColorSecondary", R::Color(C::Lit(0xC5FFFFFF))), // Common_themeresources_any.xaml:6
    ("TextFillColorSecondaryBrush", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TextFillColorTertiary", R::Color(C::Lit(0x87FFFFFF))), // Common_themeresources_any.xaml:7
    ("TextFillColorTertiaryBrush", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // Common_themeresources_any.xaml:90 -> Common_themeresources_any.xaml:7
    ("TextOnAccentFillColorDisabled", R::Color(C::Lit(0x87FFFFFF))), // Common_themeresources_any.xaml:14
    ("TextOnAccentFillColorDisabledBrush", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("TextOnAccentFillColorPrimary", R::Color(C::Lit(0xFF000000))), // Common_themeresources_any.xaml:12
    ("TextOnAccentFillColorPrimaryBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("TextOnAccentFillColorSecondary", R::Color(C::Lit(0x80000000))), // Common_themeresources_any.xaml:13
    ("TextOnAccentFillColorSecondaryBrush", R::Solid(C::Lit(0x80000000), 1.0)), // Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("TextOnAccentFillColorSelectedText", R::Color(C::Lit(0xFFFFFFFF))), // Common_themeresources_any.xaml:11
    ("TextOnAccentFillColorSelectedTextBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // Common_themeresources_any.xaml:97 -> Common_themeresources_any.xaml:11
    ("ThemeShadowIsUsingDropShadows", R::Bool(true)), // Common_themeresources.xaml:48
    ("TitleLargeTextBlockFontSize", R::Num(40.0)), // TextBlock_themeresources.xaml:8
    ("TitleTextBlockFontSize", R::Num(28.0)), // TextBlock_themeresources.xaml:7
    ("ToggleButtonBackground", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:7 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ToggleButtonBackgroundChecked", R::Solid(C::Accent(Acc::Light2), 1.0)), // ToggleButton_themeresources.xaml:11 -> Common_themeresources_any.xaml:125
    ("ToggleButtonBackgroundCheckedDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:14 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("ToggleButtonBackgroundCheckedPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // ToggleButton_themeresources.xaml:12 -> Common_themeresources_any.xaml:126
    ("ToggleButtonBackgroundCheckedPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // ToggleButton_themeresources.xaml:13 -> Common_themeresources_any.xaml:127
    ("ToggleButtonBackgroundDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:10 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("ToggleButtonBackgroundIndeterminate", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:15 -> Common_themeresources_any.xaml:101 -> Common_themeresources_any.xaml:15
    ("ToggleButtonBackgroundIndeterminateDisabled", R::Solid(C::Lit(0x0BFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:18 -> Common_themeresources_any.xaml:105 -> Common_themeresources_any.xaml:19
    ("ToggleButtonBackgroundIndeterminatePointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:16 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("ToggleButtonBackgroundIndeterminatePressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:17 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ToggleButtonBackgroundPointerOver", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:8 -> Common_themeresources_any.xaml:102 -> Common_themeresources_any.xaml:16
    ("ToggleButtonBackgroundPressed", R::Solid(C::Lit(0x08FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:9 -> Common_themeresources_any.xaml:103 -> Common_themeresources_any.xaml:17
    ("ToggleButtonBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:43
    ("ToggleButtonBorderBrush", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ToggleButton_themeresources.xaml:31 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushChecked", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // ToggleButton_themeresources.xaml:35 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("ToggleButtonBorderBrushCheckedDisabled", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:38 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ToggleButtonBorderBrushCheckedPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: Some([1.0, -1.0, 0.0, 0.5]), stops: &[(0.33, C::Lit(0x23000000)), (1.0, C::Lit(0x14FFFFFF))] })), // ToggleButton_themeresources.xaml:36 -> Common_themeresources_any.xaml:198 -> Common_themeresources_any.xaml:42 -> Common_themeresources_any.xaml:41
    ("ToggleButtonBorderBrushCheckedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:37 -> Common_themeresources_any.xaml:106 -> Common_themeresources_any.xaml:20
    ("ToggleButtonBorderBrushDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:34 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushIndeterminate", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ToggleButton_themeresources.xaml:39 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushIndeterminateDisabled", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:42 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushIndeterminatePointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ToggleButton_themeresources.xaml:40 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushIndeterminatePressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:41 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushPointerOver", R::Grad(&Grad { absolute: true, start: [0.0, 0.0], end: [0.0, 3.0], opacity: 1.0, rel: None, stops: &[(0.33, C::Lit(0x18FFFFFF)), (1.0, C::Lit(0x12FFFFFF))] })), // ToggleButton_themeresources.xaml:32 -> Common_themeresources_any.xaml:186 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderBrushPressed", R::Solid(C::Lit(0x12FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:33 -> Common_themeresources_any.xaml:129 -> Common_themeresources_any.xaml:39
    ("ToggleButtonBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:44
    ("ToggleButtonBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ToggleButton_themeresources.xaml:5
    ("ToggleButtonCheckedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:45
    ("ToggleButtonCheckedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:46
    ("ToggleButtonCheckedDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:47
    ("ToggleButtonCheckedDisabledForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:48
    ("ToggleButtonCheckedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:49
    ("ToggleButtonCheckedPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:50
    ("ToggleButtonCheckedPointerOverBorderThemeBrush", R::Solid(C::Lit(0x99FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:51
    ("ToggleButtonCheckedPressedBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:52
    ("ToggleButtonCheckedPressedBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:53
    ("ToggleButtonCheckedPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:54
    ("ToggleButtonDisabledBorderThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:55
    ("ToggleButtonDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:56
    ("ToggleButtonForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:19 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleButtonForegroundChecked", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:23 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ToggleButtonForegroundCheckedDisabled", R::Color(C::Lit(0x87FFFFFF))), // ToggleButton_themeresources.xaml:26 -> Common_themeresources_any.xaml:14
    ("ToggleButtonForegroundCheckedPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:24 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ToggleButtonForegroundCheckedPressed", R::Solid(C::Lit(0x80000000), 1.0)), // ToggleButton_themeresources.xaml:25 -> Common_themeresources_any.xaml:99 -> Common_themeresources_any.xaml:13
    ("ToggleButtonForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:22 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ToggleButtonForegroundIndeterminate", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:27 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleButtonForegroundIndeterminateDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:30 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ToggleButtonForegroundIndeterminatePointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:28 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleButtonForegroundIndeterminatePressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:29 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ToggleButtonForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:20 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleButtonForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:21 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ToggleButtonForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:57
    ("ToggleButtonPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x21FFFFFF), 1.0)), // ToggleButton_themeresources.xaml:58
    ("ToggleButtonPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleButton_themeresources.xaml:59
    ("ToggleButtonPressedForegroundThemeBrush", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleButton_themeresources.xaml:60
    ("ToggleSwitchContainerBackground", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:11 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("ToggleSwitchContainerBackgroundDisabled", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:14 -> Common_themeresources_any.xaml:25
    ("ToggleSwitchContainerBackgroundPointerOver", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:12 -> Common_themeresources_any.xaml:25
    ("ToggleSwitchContainerBackgroundPressed", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:13 -> Common_themeresources_any.xaml:25
    ("ToggleSwitchContentForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleSwitchContentForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:8 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ToggleSwitchCurtainBackgroundThemeBrush", R::Solid(C::Lit(0xFF5729C1), 1.0)), // ToggleSwitch_themeresources.xaml:40
    ("ToggleSwitchCurtainDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:41
    ("ToggleSwitchCurtainPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFF6E46CA), 1.0)), // ToggleSwitch_themeresources.xaml:42
    ("ToggleSwitchCurtainPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFF7E4FEC), 1.0)), // ToggleSwitch_themeresources.xaml:43
    ("ToggleSwitchDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:44
    ("ToggleSwitchFillOff", R::Solid(C::Lit(0x19000000), 1.0)), // ToggleSwitch_themeresources.xaml:15 -> Common_themeresources_any.xaml:116 -> Common_themeresources_any.xaml:30
    ("ToggleSwitchFillOffDisabled", R::Color(C::Lit(0x00FFFFFF))), // ToggleSwitch_themeresources.xaml:18 -> Common_themeresources_any.xaml:33
    ("ToggleSwitchFillOffPointerOver", R::Color(C::Lit(0x0BFFFFFF))), // ToggleSwitch_themeresources.xaml:16 -> Common_themeresources_any.xaml:31
    ("ToggleSwitchFillOffPressed", R::Color(C::Lit(0x12FFFFFF))), // ToggleSwitch_themeresources.xaml:17 -> Common_themeresources_any.xaml:32
    ("ToggleSwitchFillOn", R::Solid(C::Accent(Acc::Light2), 1.0)), // ToggleSwitch_themeresources.xaml:23 -> Common_themeresources_any.xaml:125
    ("ToggleSwitchFillOnDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:26 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("ToggleSwitchFillOnPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // ToggleSwitch_themeresources.xaml:24 -> Common_themeresources_any.xaml:126
    ("ToggleSwitchFillOnPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // ToggleSwitch_themeresources.xaml:25 -> Common_themeresources_any.xaml:127
    ("ToggleSwitchForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:45
    ("ToggleSwitchHeaderDisabledForegroundThemeBrush", R::Solid(C::Lit(0x66FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:46
    ("ToggleSwitchHeaderForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:9 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToggleSwitchHeaderForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:10 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ToggleSwitchHeaderForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:47
    ("ToggleSwitchKnobFillOff", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:31 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ToggleSwitchKnobFillOffDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:34 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("ToggleSwitchKnobFillOffPointerOver", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:32 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ToggleSwitchKnobFillOffPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:33 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("ToggleSwitchKnobFillOn", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:35 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ToggleSwitchKnobFillOnDisabled", R::Solid(C::Lit(0x87FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:38 -> Common_themeresources_any.xaml:100 -> Common_themeresources_any.xaml:14
    ("ToggleSwitchKnobFillOnPointerOver", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:36 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ToggleSwitchKnobFillOnPressed", R::Solid(C::Lit(0xFF000000), 1.0)), // ToggleSwitch_themeresources.xaml:37 -> Common_themeresources_any.xaml:98 -> Common_themeresources_any.xaml:12
    ("ToggleSwitchKnobStrokeOn", R::Grad(&Grad { absolute: false, start: [0.0, 0.0], end: [0.0, 1.0], opacity: 1.0, rel: None, stops: &[(0.7, C::Lit(0x18FFFFFF)), (0.5, C::Lit(0x12FFFFFF))] })), // ToggleSwitch_themeresources.xaml:39 -> Common_themeresources_any.xaml:192 -> Common_themeresources_any.xaml:40 -> Common_themeresources_any.xaml:39
    ("ToggleSwitchOnStrokeThickness", R::Num(0.0)), // ToggleSwitch_themeresources.xaml:5
    ("ToggleSwitchOuterBorderBorderThemeBrush", R::Solid(C::Lit(0x59FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:48
    ("ToggleSwitchOuterBorderDisabledBorderThemeBrush", R::Solid(C::Lit(0x33FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:49
    ("ToggleSwitchOuterBorderStrokeThickness", R::Num(1.0)), // ToggleSwitch_themeresources.xaml:6
    ("ToggleSwitchPostContentMargin", R::Num(10.0)), // ToggleSwitch_themeresources.xaml:187
    ("ToggleSwitchPreContentMargin", R::Num(10.0)), // ToggleSwitch_themeresources.xaml:186
    ("ToggleSwitchStrokeOff", R::Solid(C::Lit(0x8BFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:19 -> Common_themeresources_any.xaml:138 -> Common_themeresources_any.xaml:48
    ("ToggleSwitchStrokeOffDisabled", R::Color(C::Lit(0x28FFFFFF))), // ToggleSwitch_themeresources.xaml:22 -> Common_themeresources_any.xaml:49
    ("ToggleSwitchStrokeOffPointerOver", R::Color(C::Lit(0x8BFFFFFF))), // ToggleSwitch_themeresources.xaml:20 -> Common_themeresources_any.xaml:48
    ("ToggleSwitchStrokeOffPressed", R::Color(C::Lit(0x8BFFFFFF))), // ToggleSwitch_themeresources.xaml:21 -> Common_themeresources_any.xaml:48
    ("ToggleSwitchStrokeOn", R::Solid(C::Accent(Acc::Light2), 1.0)), // ToggleSwitch_themeresources.xaml:27 -> Common_themeresources_any.xaml:125
    ("ToggleSwitchStrokeOnDisabled", R::Solid(C::Lit(0x28FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:30 -> Common_themeresources_any.xaml:128 -> Common_themeresources_any.xaml:38
    ("ToggleSwitchStrokeOnPointerOver", R::Solid(C::Accent(Acc::Light2), 0.9)), // ToggleSwitch_themeresources.xaml:28 -> Common_themeresources_any.xaml:126
    ("ToggleSwitchStrokeOnPressed", R::Solid(C::Accent(Acc::Light2), 0.8)), // ToggleSwitch_themeresources.xaml:29 -> Common_themeresources_any.xaml:127
    ("ToggleSwitchThemeMinWidth", R::Num(154.0)), // ToggleSwitch_themeresources.xaml:188
    ("ToggleSwitchThumbBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:50
    ("ToggleSwitchThumbBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:51
    ("ToggleSwitchThumbDisabledBackgroundThemeBrush", R::Solid(C::Lit(0xFF7E7E7E), 1.0)), // ToggleSwitch_themeresources.xaml:52
    ("ToggleSwitchThumbDisabledBorderThemeBrush", R::Solid(C::Lit(0xFF7E7E7E), 1.0)), // ToggleSwitch_themeresources.xaml:53
    ("ToggleSwitchThumbPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:54
    ("ToggleSwitchThumbPointerOverBorderThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:55
    ("ToggleSwitchThumbPressedBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:56
    ("ToggleSwitchThumbPressedForegroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:57
    ("ToggleSwitchTopHeaderMargin", R::Thick([0.0, 0.0, 0.0, 4.0])), // ToggleSwitch_themeresources.xaml:185
    ("ToggleSwitchTrackBackgroundThemeBrush", R::Solid(C::Lit(0x42FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:58
    ("ToggleSwitchTrackBorderThemeBrush", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:59
    ("ToggleSwitchTrackDisabledBackgroundThemeBrush", R::Solid(C::Lit(0x1FFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:60
    ("ToggleSwitchTrackPointerOverBackgroundThemeBrush", R::Solid(C::Lit(0x4AFFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:61
    ("ToggleSwitchTrackPressedBackgroundThemeBrush", R::Solid(C::Lit(0x59FFFFFF), 1.0)), // ToggleSwitch_themeresources.xaml:62
    ("ToolTipBackground", R::Solid(C::Lit(0xFF2B2B2B), 1.0)), // ToolTip_themeresources.xaml:8 -> generic.xaml:243 -> generic.xaml:222
    ("ToolTipBackgroundBrush", R::Acrylic(&Acrylic { tint: C::Lit(0xFF2C2C2C), tint_opacity: 0.15, luminosity: Some(0.96), fallback: C::Lit(0xFF2C2C2C), always_fallback: false })), // ToolTip_themeresources.xaml:14 -> AcrylicBrush_themeresources.xaml:44
    ("ToolTipBackgroundThemeBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToolTip_themeresources.xaml:10
    ("ToolTipBorderBrush", R::Solid(C::Lit(0x33000000), 1.0)), // ToolTip_themeresources.xaml:9 -> Common_themeresources_any.xaml:141 -> Common_themeresources_any.xaml:51
    ("ToolTipBorderPadding", R::Thick([9.0, 6.0, 9.0, 8.0])), // ToolTip_themeresources.xaml:76
    ("ToolTipBorderThemeBrush", R::Solid(C::Lit(0xFF808080), 1.0)), // ToolTip_themeresources.xaml:11
    ("ToolTipBorderThemeThickness", R::Thick([1.0, 1.0, 1.0, 1.0])), // ToolTip_themeresources.xaml:6
    ("ToolTipContentThemeFontSize", R::Num(12.0)), // ToolTip_themeresources.xaml:5
    ("ToolTipForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToolTip_themeresources.xaml:7 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToolTipForegroundBrush", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // ToolTip_themeresources.xaml:13 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("ToolTipForegroundThemeBrush", R::Solid(C::Lit(0xFF666666), 1.0)), // ToolTip_themeresources.xaml:12
    ("ToolTipMaxWidth", R::Num(320.0)), // ToolTip_themeresources.xaml:77
    ("TopNavigationViewAutoSuggestBoxMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:204
    ("TopNavigationViewContentGridBorderThickness", R::Thick([0.0, 1.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:236
    ("TopNavigationViewContentGridCornerRadius", R::Corner([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:264
    ("TopNavigationViewContentMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:243
    ("TopNavigationViewItemBackgroundPointerOver", R::Solid(C::Lit(0x0FFFFFFF), 1.0)), // NavigationView_themeresources.xaml:54 -> Common_themeresources_any.xaml:112 -> Common_themeresources_any.xaml:26
    ("TopNavigationViewItemBackgroundPressed", R::Solid(C::Lit(0x0AFFFFFF), 1.0)), // NavigationView_themeresources.xaml:55 -> Common_themeresources_any.xaml:113 -> Common_themeresources_any.xaml:27
    ("TopNavigationViewItemBackgroundSelected", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:56 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("TopNavigationViewItemBackgroundSelectedPointerOver", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:60 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("TopNavigationViewItemBackgroundSelectedPressed", R::Solid(C::Lit(0x00FFFFFF), 1.0)), // NavigationView_themeresources.xaml:61 -> Common_themeresources_any.xaml:111 -> Common_themeresources_any.xaml:25
    ("TopNavigationViewItemContentOnlyContentPresenterMargin", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:254
    ("TopNavigationViewItemContentOnlyExpandChevronMargin", R::Thick([-12.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:258
    ("TopNavigationViewItemContentPresenterMargin", R::Thick([8.0, -1.0, 12.0, -1.0])), // NavigationView_themeresources.xaml:253
    ("TopNavigationViewItemExpandChevronMargin", R::Thick([-16.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:256
    ("TopNavigationViewItemForeground", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:50 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TopNavigationViewItemForegroundDisabled", R::Solid(C::Lit(0x5DFFFFFF), 1.0)), // NavigationView_themeresources.xaml:53 -> Common_themeresources_any.xaml:91 -> Common_themeresources_any.xaml:8
    ("TopNavigationViewItemForegroundPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:51 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TopNavigationViewItemForegroundPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:52 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TopNavigationViewItemForegroundSelected", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:57 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TopNavigationViewItemForegroundSelectedPointerOver", R::Solid(C::Lit(0xFFFFFFFF), 1.0)), // NavigationView_themeresources.xaml:58 -> Common_themeresources_any.xaml:88 -> Common_themeresources_any.xaml:5
    ("TopNavigationViewItemForegroundSelectedPressed", R::Solid(C::Lit(0xC5FFFFFF), 1.0)), // NavigationView_themeresources.xaml:59 -> Common_themeresources_any.xaml:89 -> Common_themeresources_any.xaml:6
    ("TopNavigationViewItemIconOnlyExpandChevronMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:257
    ("TopNavigationViewItemInnerHeaderMargin", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:230
    ("TopNavigationViewItemMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:246
    ("TopNavigationViewItemOnOverflowContentPresenterMargin", R::Thick([12.0, 0.0, 20.0, 0.0])), // NavigationView_themeresources.xaml:259
    ("TopNavigationViewItemOnOverflowExpandChevronMargin", R::Thick([-4.0, 0.0, -8.0, 0.0])), // NavigationView_themeresources.xaml:261
    ("TopNavigationViewItemOnOverflowExpandChevronPadding", R::Thick([12.0, 0.0, 12.0, 0.0])), // NavigationView_themeresources.xaml:262
    ("TopNavigationViewItemOnOverflowNoIconContentPresenterMargin", R::Thick([16.0, 0.0, 20.0, 0.0])), // NavigationView_themeresources.xaml:260
    ("TopNavigationViewItemSeparatorForeground", R::Solid(C::Lit(0x15FFFFFF), 1.0)), // NavigationView_themeresources.xaml:62 -> Common_themeresources_any.xaml:143 -> Common_themeresources_any.xaml:53
    ("TopNavigationViewItemSeparatorMargin", R::Thick([3.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:249
    ("TopNavigationViewItemSeparatorWidth", R::Num(1.0)), // NavigationView_themeresources.xaml:224
    ("TopNavigationViewOverflowButtonHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:214
    ("TopNavigationViewOverflowButtonMargin", R::Thick([0.0, 0.0, 0.0, 0.0])), // NavigationView_themeresources.xaml:250
    ("TopNavigationViewOverflowButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:213
    ("TopNavigationViewOverflowMenuPadding", R::Thick([0.0, 2.0, 0.0, 2.0])), // NavigationView_themeresources.xaml:266
    ("TopNavigationViewPaneCustomContentMinWidth", R::Num(48.0)), // NavigationView_themeresources.xaml:212
    ("TopNavigationViewSettingsButtonHeight", R::Num(40.0)), // NavigationView_themeresources.xaml:216
    ("TopNavigationViewSettingsButtonWidth", R::Num(40.0)), // NavigationView_themeresources.xaml:215
    ("TopNavigationViewTopNavGridMargin", R::Thick([4.0, 0.0, 4.0, 0.0])), // NavigationView_themeresources.xaml:237
    ("UseSystemFocusVisuals", R::Bool(true)), // Common_themeresources.xaml:9
    ("VerticalDecrementTemplate", R::Ext("VerticalDecrementTemplate")), // external
    ("VerticalIncrementTemplate", R::Ext("VerticalIncrementTemplate")), // external
    ("VerticalThumbTemplate", R::Ext("VerticalThumbTemplate")), // external
];
/// Style `DefaultButtonStyle` — controls/dev/CommonStyles/Button_themeresources.xaml:154
pub static STYLE_BUTTON_DEFAULT: StyleDef = StyleDef {
    key: "DefaultButtonStyle", file: "controls/dev/CommonStyles/Button_themeresources.xaml", line: 154, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource ButtonBackground}", line: 155 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 156 }, Setter { prop: "Foreground", value: "{ThemeResource ButtonForeground}", line: 157 }, Setter { prop: "BorderBrush", value: "{ThemeResource ButtonBorderBrush}", line: 158 }, Setter { prop: "BorderThickness", value: "{ThemeResource ButtonBorderThemeThickness}", line: 159 }, Setter { prop: "Padding", value: "{StaticResource ButtonPadding}", line: 160 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 161 }, Setter { prop: "VerticalAlignment", value: "Center", line: 162 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 163 }, Setter { prop: "FontWeight", value: "Normal", line: 164 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 165 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 166 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 167 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 168 }, Setter { prop: "Template", value: "<element>", line: 169 }],
    named: &[
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 172, attrs: &[("Background", "{TemplateBinding Background}"), ("Foreground", "{TemplateBinding Foreground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("local:AnimatedIcon.State", "Normal"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 178, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 179, setters: &[("ContentPresenter.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 181, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 184, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 187, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 195, setters: &[("ContentPresenter.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 197, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 200, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 203, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 211, setters: &[("ContentPresenter.(controls:AnimatedIcon.State)", "Normal")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 213, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 216, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 219, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ButtonForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `AccentButtonStyle` — controls/dev/CommonStyles/Button_themeresources.xaml:235
pub static STYLE_BUTTON_ACCENT: StyleDef = StyleDef {
    key: "AccentButtonStyle", file: "controls/dev/CommonStyles/Button_themeresources.xaml", line: 235, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource AccentButtonForeground}", line: 236 }, Setter { prop: "Background", value: "{ThemeResource AccentButtonBackground}", line: 237 }, Setter { prop: "BackgroundSizing", value: "OuterBorderEdge", line: 238 }, Setter { prop: "BorderBrush", value: "{ThemeResource AccentButtonBorderBrush}", line: 239 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 240 }, Setter { prop: "Template", value: "<element>", line: 241 }],
    named: &[
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 244, attrs: &[("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("Foreground", "{TemplateBinding Foreground}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 250, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 251, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 253, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 256, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 259, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 264, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 266, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 269, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 272, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 277, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 279, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 282, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 285, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource AccentButtonForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultContentDialogStyle` — controls/dev/CommonStyles/ContentDialog_themeresources.xaml:57
pub static STYLE_CONTENT_DIALOG: StyleDef = StyleDef {
    key: "DefaultContentDialogStyle", file: "controls/dev/CommonStyles/ContentDialog_themeresources.xaml", line: 57, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ContentDialogForeground}", line: 58 }, Setter { prop: "Background", value: "{ThemeResource ContentDialogBackground}", line: 59 }, Setter { prop: "BorderThickness", value: "{ThemeResource ContentDialogBorderWidth}", line: 60 }, Setter { prop: "BorderBrush", value: "{ThemeResource ContentDialogBorderBrush}", line: 61 }, Setter { prop: "IsTabStop", value: "False", line: 62 }, Setter { prop: "PrimaryButtonStyle", value: "{ThemeResource DefaultButtonStyle}", line: 63 }, Setter { prop: "SecondaryButtonStyle", value: "{ThemeResource DefaultButtonStyle}", line: 64 }, Setter { prop: "CloseButtonStyle", value: "{ThemeResource DefaultButtonStyle}", line: 65 }, Setter { prop: "CornerRadius", value: "{ThemeResource OverlayCornerRadius}", line: 66 }, Setter { prop: "Template", value: "<element>", line: 67 }],
    named: &[
        Named { name: "Container", tag: "Border", line: 70, attrs: &[] },
        Named { name: "LayoutRoot", tag: "Grid", line: 221, attrs: &[("Visibility", "Collapsed")] },
        Named { name: "SmokeLayerBackground", tag: "Rectangle", line: 222, attrs: &[("Fill", "{ThemeResource ContentDialogSmokeFill}")] },
        Named { name: "BackgroundElement", tag: "Border", line: 223, attrs: &[("Background", "{TemplateBinding Background}"), ("FlowDirection", "{TemplateBinding FlowDirection}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BackgroundSizing", "InnerBorderEdge"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("MinWidth", "{ThemeResource ContentDialogMinWidth}"), ("MaxWidth", "{ThemeResource ContentDialogMaxWidth}"), ("MinHeight", "{ThemeResource ContentDialogMinHeight}"), ("MaxHeight", "{ThemeResource ContentDialogMaxHeight}"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("RenderTransformOrigin", "0.5,0.5"), ("RenderTransform", "ScaleTransform:x:Name=ScaleTransform")] },
        Named { name: "ScaleTransform", tag: "ScaleTransform", line: 225, attrs: &[] },
        Named { name: "DialogSpace", tag: "Grid", line: 227, attrs: &[("CornerRadius", "{ThemeResource OverlayCornerRadius}")] },
        Named { name: "ContentScrollViewer", tag: "ScrollViewer", line: 232, attrs: &[("HorizontalScrollBarVisibility", "Disabled"), ("VerticalScrollBarVisibility", "Disabled"), ("ZoomMode", "Disabled"), ("IsTabStop", "False")] },
        Named { name: "Title", tag: "ContentControl", line: 238, attrs: &[("Margin", "{ThemeResource ContentDialogTitleMargin}"), ("Content", "{TemplateBinding Title}"), ("ContentTemplate", "{TemplateBinding TitleTemplate}"), ("FontSize", "20"), ("FontFamily", "{StaticResource ContentControlThemeFontFamily}"), ("FontWeight", "SemiBold"), ("Foreground", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "Left"), ("VerticalAlignment", "Top"), ("IsTabStop", "False"), ("Template", "ControlTemplate:TargetType=ContentControl")] },
        Named { name: "Content", tag: "ContentPresenter", line: 245, attrs: &[("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Content", "{TemplateBinding Content}"), ("FontSize", "{StaticResource ControlContentThemeFontSize}"), ("FontFamily", "{StaticResource ContentControlThemeFontFamily}"), ("Foreground", "{TemplateBinding Foreground}"), ("Grid.Row", "1"), ("TextWrapping", "Wrap")] },
        Named { name: "CommandSpace", tag: "Grid", line: 248, attrs: &[("Grid.Row", "1"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Bottom"), ("XYFocusKeyboardNavigation", "Enabled"), ("Padding", "{ThemeResource ContentDialogPadding}"), ("Background", "{TemplateBinding Background}")] },
        Named { name: "PrimaryColumn", tag: "ColumnDefinition", line: 250, attrs: &[("Width", "*")] },
        Named { name: "FirstSpacer", tag: "ColumnDefinition", line: 251, attrs: &[("Width", "0")] },
        Named { name: "SecondaryColumn", tag: "ColumnDefinition", line: 252, attrs: &[("Width", "0")] },
        Named { name: "SecondSpacer", tag: "ColumnDefinition", line: 253, attrs: &[("Width", "{ThemeResource ContentDialogButtonSpacing}")] },
        Named { name: "CloseColumn", tag: "ColumnDefinition", line: 254, attrs: &[("Width", "*")] },
        Named { name: "PrimaryButton", tag: "Button", line: 256, attrs: &[("IsTabStop", "False"), ("Content", "{TemplateBinding PrimaryButtonText}"), ("IsEnabled", "{TemplateBinding IsPrimaryButtonEnabled}"), ("Style", "{TemplateBinding PrimaryButtonStyle}"), ("ElementSoundMode", "FocusOnly"), ("HorizontalAlignment", "Stretch")] },
        Named { name: "SecondaryButton", tag: "Button", line: 257, attrs: &[("IsTabStop", "False"), ("Content", "{TemplateBinding SecondaryButtonText}"), ("IsEnabled", "{TemplateBinding IsSecondaryButtonEnabled}"), ("Style", "{TemplateBinding SecondaryButtonStyle}"), ("ElementSoundMode", "FocusOnly"), ("HorizontalAlignment", "Stretch")] },
        Named { name: "CloseButton", tag: "Button", line: 258, attrs: &[("IsTabStop", "False"), ("Grid.Column", "4"), ("Content", "{TemplateBinding CloseButtonText}"), ("Style", "{TemplateBinding CloseButtonStyle}"), ("ElementSoundMode", "FocusOnly"), ("HorizontalAlignment", "Stretch")] },
    ],
    groups: &[
        Group { name: "DialogShowingStates", states: &[
            State { name: "DialogHidden", line: 116, setters: &[], anims: &[
            ] },
            State { name: "DialogShowing", line: 117, setters: &[("PrimaryButton.IsTabStop", "True"), ("SecondaryButton.IsTabStop", "True"), ("CloseButton.IsTabStop", "True"), ("LayoutRoot.Visibility", "Visible"), ("BackgroundElement.TabFocusNavigation", "Cycle")], anims: &[
            ] },
            State { name: "DialogShowingWithoutSmokeLayer", line: 126, setters: &[("PrimaryButton.IsTabStop", "True"), ("SecondaryButton.IsTabStop", "True"), ("CloseButton.IsTabStop", "True"), ("LayoutRoot.Visibility", "Visible"), ("LayoutRoot.Background", "{x:Null}")], anims: &[
            ] },
        ] },
        Group { name: "DialogSizingStates", states: &[
            State { name: "DefaultDialogSizing", line: 137, setters: &[], anims: &[
            ] },
            State { name: "FullDialogSizing", line: 138, setters: &[("BackgroundElement.VerticalAlignment", "Stretch")], anims: &[
            ] },
        ] },
        Group { name: "ButtonsVisibilityStates", states: &[
            State { name: "AllVisible", line: 145, setters: &[("FirstSpacer.Width", "{ThemeResource ContentDialogButtonSpacing}"), ("SecondaryColumn.Width", "*"), ("SecondaryButton.(Grid.Column)", "2")], anims: &[
            ] },
            State { name: "NoneVisible", line: 152, setters: &[("CommandSpace.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "PrimaryVisible", line: 157, setters: &[("PrimaryButton.(Grid.Column)", "4"), ("SecondaryButton.Visibility", "Collapsed"), ("CloseButton.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "SecondaryVisible", line: 164, setters: &[("SecondaryButton.(Grid.Column)", "4"), ("PrimaryButton.Visibility", "Collapsed"), ("CloseButton.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "CloseVisible", line: 171, setters: &[("PrimaryButton.Visibility", "Collapsed"), ("SecondaryButton.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "PrimaryAndSecondaryVisible", line: 177, setters: &[("SecondaryButton.(Grid.Column)", "4"), ("CloseButton.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "PrimaryAndCloseVisible", line: 183, setters: &[("SecondaryButton.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "SecondaryAndCloseVisible", line: 188, setters: &[("PrimaryButton.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "DefaultButtonStates", states: &[
            State { name: "NoDefaultButton", line: 195, setters: &[], anims: &[
            ] },
            State { name: "PrimaryAsDefaultButton", line: 196, setters: &[("PrimaryButton.Style", "{StaticResource AccentButtonStyle}")], anims: &[
            ] },
            State { name: "SecondaryAsDefaultButton", line: 201, setters: &[("SecondaryButton.Style", "{StaticResource AccentButtonStyle}")], anims: &[
            ] },
            State { name: "CloseAsDefaultButton", line: 206, setters: &[("CloseButton.Style", "{StaticResource AccentButtonStyle}")], anims: &[
            ] },
        ] },
        Group { name: "DialogBorderStates", states: &[
            State { name: "NoBorder", line: 213, setters: &[], anims: &[
            ] },
            State { name: "AccentColorBorder", line: 214, setters: &[("BackgroundElement.BorderBrush", "{ThemeResource SystemControlForegroundAccentBrush}")], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultSettingsCardStyle` — upstream/ctk/SettingsCard.xaml:117
pub static STYLE_SETTINGS_CARD: StyleDef = StyleDef {
    key: "DefaultSettingsCardStyle", file: "upstream/ctk/SettingsCard.xaml", line: 117, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource SettingsCardBackground}", line: 120 }, Setter { prop: "Foreground", value: "{ThemeResource SettingsCardForeground}", line: 121 }, Setter { prop: "BorderBrush", value: "{ThemeResource SettingsCardBorderBrush}", line: 122 }, Setter { prop: "BorderThickness", value: "{ThemeResource SettingsCardBorderThickness}", line: 123 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 124 }, Setter { prop: "MinHeight", value: "{ThemeResource SettingsCardMinHeight}", line: 125 }, Setter { prop: "MinWidth", value: "{ThemeResource SettingsCardMinWidth}", line: 128 }, Setter { prop: "IsTabStop", value: "False", line: 129 }, Setter { prop: "HorizontalAlignment", value: "Stretch", line: 130 }, Setter { prop: "HorizontalContentAlignment", value: "Right", line: 131 }, Setter { prop: "VerticalAlignment", value: "Center", line: 132 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 133 }, Setter { prop: "Padding", value: "{ThemeResource SettingsCardPadding}", line: 134 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 135 }, Setter { prop: "FontWeight", value: "Normal", line: 136 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 137 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 138 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 139 }, Setter { prop: "local:StyleExtensions.Resources", value: "<element>", line: 140 }, Setter { prop: "Template", value: "<element>", line: 176 }],
    named: &[
        Named { name: "PART_RootGrid", tag: "Grid", line: 179, attrs: &[("MinWidth", "{TemplateBinding MinWidth}"), ("MinHeight", "{TemplateBinding MinHeight}"), ("MaxWidth", "{TemplateBinding MaxWidth}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalAlignment}"), ("muxc:AnimatedIcon.State", "Normal"), ("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
        Named { name: "PART_HeaderIconPresenterHolder", tag: "Viewbox", line: 398, attrs: &[("Grid.RowSpan", "1"), ("MaxWidth", "{ThemeResource SettingsCardHeaderIconMaxSize}"), ("MaxHeight", "{ThemeResource SettingsCardHeaderIconMaxSize}"), ("Margin", "{ThemeResource SettingsCardHeaderIconMargin}")] },
        Named { name: "PART_HeaderIconPresenter", tag: "ContentPresenter", line: 403, attrs: &[("win:AutomationProperties.AccessibilityView", "Raw"), ("win:HighContrastAdjustment", "None"), ("Content", "{TemplateBinding HeaderIcon}")] },
        Named { name: "HeaderPanel", tag: "StackPanel", line: 409, attrs: &[("Grid.Column", "1"), ("Margin", "0,0,24,0"), ("VerticalAlignment", "Center"), ("Orientation", "Vertical")] },
        Named { name: "PART_HeaderPresenter", tag: "ContentPresenter", line: 414, attrs: &[("Grid.Column", "1"), ("HorizontalAlignment", "Left"), ("win:HighContrastAdjustment", "None"), ("Content", "{TemplateBinding Header}"), ("TextWrapping", "Wrap")] },
        Named { name: "PART_DescriptionPresenter", tag: "ContentPresenter", line: 421, attrs: &[("Content", "{TemplateBinding Description}"), ("FontSize", "{ThemeResource SettingsCardDescriptionFontSize}"), ("Foreground", "{ThemeResource TextFillColorSecondaryBrush}"), ("TextWrapping", "Wrap")] },
        Named { name: "PART_ContentPresenter", tag: "ContentPresenter", line: 452, attrs: &[("Grid.Column", "2"), ("HorizontalAlignment", "Right"), ("VerticalAlignment", "Center"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("Content", "{TemplateBinding Content}")] },
        Named { name: "PART_ActionIconPresenterHolder", tag: "Viewbox", line: 459, attrs: &[("Grid.RowSpan", "2"), ("Grid.Column", "3"), ("MaxWidth", "{ThemeResource SettingsCardActionIconMaxSize}"), ("MaxHeight", "{ThemeResource SettingsCardActionIconMaxSize}"), ("Margin", "{ThemeResource SettingsCardActionIconMargin}"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("win:HighContrastAdjustment", "None"), ("Visibility", "Collapsed")] },
        Named { name: "PART_ActionIconPresenter", tag: "ContentPresenter", line: 469, attrs: &[("win:AutomationProperties.AccessibilityView", "Raw"), ("win:HighContrastAdjustment", "None"), ("Content", "{TemplateBinding ActionIcon}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("ToolTipService.ToolTip", "{TemplateBinding ActionIconToolTip}")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 208, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 209, setters: &[("PART_RootGrid.(muxc:AnimatedIcon.State)", "PointerOver")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_RootGrid", prop: "Background", line: 211, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_RootGrid", prop: "BorderBrush", line: 216, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderPresenter", prop: "Foreground", line: 221, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderIconPresenter", prop: "Foreground", line: 226, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 236, setters: &[("PART_RootGrid.(muxc:AnimatedIcon.State)", "Pressed")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_RootGrid", prop: "Background", line: 238, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_RootGrid", prop: "BorderBrush", line: 243, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderIconPresenter", prop: "Foreground", line: 248, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderPresenter", prop: "Foreground", line: 253, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_DescriptionPresenter", prop: "Foreground", line: 258, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 268, setters: &[("PART_RootGrid.(muxc:AnimatedIcon.State)", "Normal")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_ActionIconPresenter", prop: "Foreground", line: 270, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderIconPresenter", prop: "Foreground", line: 275, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_HeaderPresenter", prop: "Foreground", line: 280, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PART_DescriptionPresenter", prop: "Foreground", line: 285, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "BitmapHeaderIconStates", states: &[
            State { name: "BitmapHeaderIconEnabled", line: 300, setters: &[], anims: &[
            ] },
            State { name: "BitmapHeaderIconDisabled", line: 301, setters: &[("PART_HeaderIconPresenterHolder.Opacity", "{StaticResource SettingsCardBitmapIconDisabledOpacity}")], anims: &[
            ] },
        ] },
        Group { name: "ContentAlignmentStates", states: &[
            State { name: "Right", line: 310, setters: &[], anims: &[
            ] },
            State { name: "RightWrapped", line: 313, setters: &[("PART_ContentPresenter.(Grid.Row)", "1"), ("PART_ContentPresenter.(Grid.Column)", "1"), ("PART_ContentPresenter.HorizontalAlignment", "Stretch"), ("PART_ContentPresenter.HorizontalContentAlignment", "Left"), ("HeaderPanel.Margin", "0")], anims: &[
            ] },
            State { name: "RightWrappedNoIcon", line: 329, setters: &[("PART_HeaderIconPresenterHolder.Visibility", "Collapsed"), ("PART_ContentPresenter.(Grid.Row)", "1"), ("PART_ContentPresenter.(Grid.Column)", "1"), ("PART_ContentPresenter.HorizontalAlignment", "Stretch"), ("PART_ContentPresenter.HorizontalContentAlignment", "Left"), ("HeaderPanel.Margin", "0")], anims: &[
            ] },
            State { name: "Left", line: 345, setters: &[("PART_HeaderIconPresenterHolder.Visibility", "Collapsed"), ("PART_DescriptionPresenter.Visibility", "Collapsed"), ("PART_HeaderPresenter.Visibility", "Collapsed"), ("PART_ContentPresenter.(Grid.Row)", "1"), ("PART_ContentPresenter.(Grid.Column)", "1"), ("PART_ContentPresenter.HorizontalAlignment", "Left")], anims: &[
            ] },
            State { name: "Vertical", line: 361, setters: &[("PART_ContentPresenter.(Grid.Row)", "1"), ("PART_ContentPresenter.(Grid.Column)", "1"), ("PART_ContentPresenter.HorizontalAlignment", "Stretch"), ("PART_ContentPresenter.HorizontalContentAlignment", "{Binding HorizontalContentAlignment, RelativeSource={RelativeSource TemplatedParent}}")], anims: &[
            ] },
        ] },
        Group { name: "ContentVisibilityStates", states: &[
            State { name: "Visible", line: 377, setters: &[], anims: &[
            ] },
            State { name: "Collapsed", line: 378, setters: &[("PART_ContentPresenter.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "ContentSpacingStates", states: &[
            State { name: "NoContentSpacing", line: 389, setters: &[], anims: &[
            ] },
            State { name: "ContentSpacing", line: 390, setters: &[("PART_RootGrid.RowSpacing", "{ThemeResource SettingsCardVerticalHeaderContentSpacing}")], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultExpanderStyle` — controls/dev/Expander/Expander.xaml:4
pub static STYLE_EXPANDER: StyleDef = StyleDef {
    key: "DefaultExpanderStyle", file: "controls/dev/Expander/Expander.xaml", line: 4, based_on: None,
    setters: &[Setter { prop: "IsTabStop", value: "False", line: 16 }, Setter { prop: "Background", value: "{ThemeResource ExpanderContentBackground}", line: 17 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 18 }, Setter { prop: "MinWidth", value: "{ThemeResource FlyoutThemeMinWidth}", line: 19 }, Setter { prop: "MinHeight", value: "{StaticResource ExpanderMinHeight}", line: 20 }, Setter { prop: "BorderThickness", value: "{ThemeResource ExpanderContentDownBorderThickness}", line: 21 }, Setter { prop: "BorderBrush", value: "{ThemeResource ExpanderContentBorderBrush}", line: 22 }, Setter { prop: "Padding", value: "{StaticResource ExpanderContentPadding}", line: 23 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 24 }, Setter { prop: "VerticalAlignment", value: "Center", line: 25 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 26 }, Setter { prop: "Template", value: "<element>", line: 27 }],
    named: &[
        Named { name: "Row0", tag: "RowDefinition", line: 108, attrs: &[("Height", "Auto")] },
        Named { name: "Row1", tag: "RowDefinition", line: 109, attrs: &[("Height", "*")] },
        Named { name: "ExpanderHeader", tag: "ToggleButton", line: 111, attrs: &[("AutomationProperties.AutomationId", "ExpanderToggleButton"), ("Background", "{ThemeResource ExpanderHeaderBackground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{ThemeResource ExpanderHeaderBorderBrush}"), ("BorderThickness", "{ThemeResource ExpanderHeaderBorderThickness}"), ("MinHeight", "{TemplateBinding MinHeight}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("IsEnabled", "{TemplateBinding IsEnabled}"), ("Padding", "{StaticResource ExpanderHeaderPadding}"), ("Style", "{StaticResource ExpanderHeaderDownStyle}"), ("HorizontalAlignment", "Stretch"), ("HorizontalContentAlignment", "{StaticResource ExpanderHeaderHorizontalContentAlignment}"), ("VerticalContentAlignment", "{StaticResource ExpanderHeaderVerticalContentAlignment}"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("ContentTemplateSelector", "{TemplateBinding HeaderTemplateSelector}"), ("IsChecked", "{Binding Path=IsExpanded, Mode=TwoWay, RelativeSource={RelativeSource TemplatedParent}}")] },
        Named { name: "ExpanderContentClip", tag: "Border", line: 113, attrs: &[("Grid.Row", "1")] },
        Named { name: "ExpanderContent", tag: "Border", line: 114, attrs: &[("Visibility", "Collapsed"), ("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomCornerRadiusFilterConverter}}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{StaticResource ExpanderContentDownBorderThickness}"), ("MinHeight", "{TemplateBinding MinHeight}"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("Padding", "{TemplateBinding Padding}")] },
    ],
    groups: &[
        Group { name: "ExpandStates", states: &[
            State { name: "ExpandUp", line: 33, setters: &[("ExpanderHeader.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomCornerRadiusFilterConverter}}")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 39, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "Visible", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 42, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContentHeight}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.333", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
            State { name: "CollapseDown", line: 49, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 52, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0.2", value: "Collapsed", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 55, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "0", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContentHeight}", key_spline: "1.0, 1.0, 0.0, 1.0" }] },
            ] },
            State { name: "ExpandDown", line: 62, setters: &[("ExpanderHeader.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopCornerRadiusFilterConverter}}")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 68, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "Visible", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 71, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.NegativeContentHeight}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.333", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
            State { name: "CollapseUp", line: 78, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 81, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0.167", value: "Collapsed", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 84, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "0", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.NegativeContentHeight}", key_spline: "1.0, 1.0, 0.0, 1.0" }] },
            ] },
        ] },
        Group { name: "ExpandDirectionStates", states: &[
            State { name: "Down", line: 93, setters: &[], anims: &[
            ] },
            State { name: "Up", line: 94, setters: &[("ExpanderHeader.Style", "{StaticResource ExpanderHeaderUpStyle}"), ("ExpanderContent.BorderThickness", "{StaticResource ExpanderContentUpBorderThickness}"), ("ExpanderContent.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopCornerRadiusFilterConverter}}"), ("ExpanderHeader.(Grid.Row)", "1"), ("ExpanderContentClip.(Grid.Row)", "0"), ("Row0.Height", "*"), ("Row1.Height", "Auto")], anims: &[
            ] },
        ] },
    ],
};
/// Style `ExpanderHeaderDownStyle` — controls/dev/Expander/Expander_themeresources.xaml:89
pub static STYLE_EXPANDER_HEADER_DOWN: StyleDef = StyleDef {
    key: "ExpanderHeaderDownStyle", file: "controls/dev/Expander/Expander_themeresources.xaml", line: 89, based_on: None,
    setters: &[Setter { prop: "Padding", value: "{StaticResource ExpanderHeaderPadding}", line: 90 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 91 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 92 }, Setter { prop: "Template", value: "<element>", line: 93 }],
    named: &[
        Named { name: "ToggleButtonGrid", tag: "Grid", line: 96, attrs: &[("CornerRadius", "{TemplateBinding CornerRadius}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("Background", "{TemplateBinding Background}"), ("MinHeight", "{TemplateBinding MinHeight}"), ("MinWidth", "{TemplateBinding MinWidth}"), ("MaxWidth", "{TemplateBinding MaxWidth}"), ("Width", "{TemplateBinding Width}"), ("HorizontalAlignment", "{TemplateBinding HorizontalAlignment}"), ("BorderBrush", "{ThemeResource ExpanderHeaderBorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 279, attrs: &[("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("Foreground", "{TemplateBinding Foreground}")] },
        Named { name: "ExpandCollapseChevronBorder", tag: "Border", line: 280, attrs: &[("Grid.Column", "1"), ("Width", "{ThemeResource ExpanderChevronButtonSize}"), ("Height", "{ThemeResource ExpanderChevronButtonSize}"), ("Margin", "{ThemeResource ExpanderChevronMargin}"), ("CornerRadius", "{ThemeResource ControlCornerRadius}"), ("BorderBrush", "{ThemeResource ExpanderChevronBorderBrush}"), ("BorderThickness", "{ThemeResource ExpanderChevronBorderThickness}"), ("Background", "{ThemeResource ExpanderChevronBackground}")] },
        Named { name: "ExpandCollapseChevron", tag: "controls:AnimatedIcon", line: 281, attrs: &[("Width", "{StaticResource ExpanderChevronGlyphSize}"), ("Height", "{StaticResource ExpanderChevronGlyphSize}"), ("RenderTransformOrigin", "0.5, 0.5"), ("Foreground", "{ThemeResource ExpanderChevronForeground}"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("AutomationProperties.AccessibilityView", "Raw"), ("local:AnimatedIcon.State", "NormalOff"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls"), ("FallbackIconSource", "controls:FontIconSource:Glyph={StaticResource ExpanderChevronDownGlyph};FontFamily={StaticResource SymbolThemeFontFamily};FontSize=12;IsTextScaleFactorEnabled=False")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 103, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 105, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 108, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 111, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 114, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 117, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBackground}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 122, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PointerOverOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 124, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 127, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderPointerOverBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 130, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 133, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderPointerOverBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 136, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverBackground}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 144, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PressedOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 146, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 149, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderPressedBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 152, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 155, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderPressedBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 158, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedBackground}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 166, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 168, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 171, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 174, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 177, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 180, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBackground}", key_spline: "" }] },
            ] },
            State { name: "Checked", line: 185, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 187, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 190, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 193, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 196, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 199, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBackground}", key_spline: "" }] },
            ] },
            State { name: "CheckedPointerOver", line: 207, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PointerOverOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 209, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 212, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderPointerOverBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 215, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 218, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderPointerOverBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 221, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverBackground}", key_spline: "" }] },
            ] },
            State { name: "CheckedPressed", line: 229, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PressedOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 231, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 234, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderBorderPressedBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 237, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 240, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderPressedBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 243, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedBackground}", key_spline: "" }] },
            ] },
            State { name: "CheckedDisabled", line: 251, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 253, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 256, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 259, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 262, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 265, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBackground}", key_spline: "" }] },
            ] },
            State { name: "Indeterminate", line: 273, setters: &[], anims: &[
            ] },
            State { name: "IndeterminatePointerOver", line: 274, setters: &[], anims: &[
            ] },
            State { name: "IndeterminatePressed", line: 275, setters: &[], anims: &[
            ] },
            State { name: "IndeterminateDisabled", line: 276, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultToggleButtonStyle` — controls/dev/CommonStyles/ToggleButton_themeresources.xaml:180
pub static STYLE_TOGGLEBUTTON_DEFAULT: StyleDef = StyleDef {
    key: "DefaultToggleButtonStyle", file: "controls/dev/CommonStyles/ToggleButton_themeresources.xaml", line: 180, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource ToggleButtonBackground}", line: 181 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 182 }, Setter { prop: "Foreground", value: "{ThemeResource ToggleButtonForeground}", line: 183 }, Setter { prop: "BorderBrush", value: "{ThemeResource ToggleButtonBorderBrush}", line: 184 }, Setter { prop: "BorderThickness", value: "{ThemeResource ToggleButtonBorderThemeThickness}", line: 185 }, Setter { prop: "Padding", value: "{StaticResource ButtonPadding}", line: 186 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 187 }, Setter { prop: "VerticalAlignment", value: "Center", line: 188 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 189 }, Setter { prop: "FontWeight", value: "Normal", line: 190 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 191 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 192 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 193 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 194 }, Setter { prop: "Template", value: "<element>", line: 195 }],
    named: &[
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 198, attrs: &[("Background", "{TemplateBinding Background}"), ("Foreground", "{TemplateBinding Foreground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 204, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 205, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 207, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 210, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 213, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 218, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 220, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 223, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 226, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 231, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 233, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 236, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 239, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushDisabled}", key_spline: "" }] },
            ] },
            State { name: "Checked", line: 244, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 246, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 249, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 252, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BackgroundSizing", line: 255, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonCheckedStateBackgroundSizing}", key_spline: "" }] },
            ] },
            State { name: "CheckedPointerOver", line: 260, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 262, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 265, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 268, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BackgroundSizing", line: 271, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonCheckedStateBackgroundSizing}", key_spline: "" }] },
            ] },
            State { name: "CheckedPressed", line: 276, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 278, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 281, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 284, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BackgroundSizing", line: 287, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonCheckedStateBackgroundSizing}", key_spline: "" }] },
            ] },
            State { name: "CheckedDisabled", line: 292, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 294, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 297, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 300, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushCheckedDisabled}", key_spline: "" }] },
            ] },
            State { name: "Indeterminate", line: 305, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 307, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 310, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 313, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushIndeterminate}", key_spline: "" }] },
            ] },
            State { name: "IndeterminatePointerOver", line: 318, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 320, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 323, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 326, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundIndeterminatePointerOver}", key_spline: "" }] },
            ] },
            State { name: "IndeterminatePressed", line: 331, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 333, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 336, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 339, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundIndeterminatePressed}", key_spline: "" }] },
            ] },
            State { name: "IndeterminateDisabled", line: 344, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 346, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBackgroundIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 349, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonForegroundIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 352, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleButtonBorderBrushIndeterminateDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultSettingsExpanderStyle` — upstream/ctk/SettingsExpander.xaml:52
pub static STYLE_SETTINGS_EXPANDER: StyleDef = StyleDef {
    key: "DefaultSettingsExpanderStyle", file: "upstream/ctk/SettingsExpander.xaml", line: 52, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource SettingsCardBackground}", line: 55 }, Setter { prop: "Foreground", value: "{ThemeResource SettingsCardForeground}", line: 56 }, Setter { prop: "BorderBrush", value: "{ThemeResource SettingsCardBorderBrush}", line: 57 }, Setter { prop: "BorderThickness", value: "{ThemeResource SettingsCardBorderThickness}", line: 58 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 59 }, Setter { prop: "MinHeight", value: "{ThemeResource SettingsCardMinHeight}", line: 60 }, Setter { prop: "MinWidth", value: "{ThemeResource SettingsCardMinWidth}", line: 61 }, Setter { prop: "IsTabStop", value: "False", line: 62 }, Setter { prop: "HorizontalAlignment", value: "Stretch", line: 63 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 64 }, Setter { prop: "VerticalAlignment", value: "Center", line: 65 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 66 }, Setter { prop: "Padding", value: "{ThemeResource SettingsExpanderHeaderPadding}", line: 67 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 68 }, Setter { prop: "FontWeight", value: "Normal", line: 69 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 70 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 71 }, Setter { prop: "ItemContainerStyleSelector", value: "{StaticResource SettingsExpanderItemStyleSelector}", line: 72 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 73 }, Setter { prop: "Template", value: "<element>", line: 74 }],
    named: &[
        Named { name: "PART_ItemsRepeater", tag: "muxc:ItemsRepeater", line: 106, attrs: &[("Grid.Row", "1"), ("ItemTemplate", "{Binding ItemTemplate, Mode=OneWay, RelativeSource={RelativeSource TemplatedParent}}"), ("TabFocusNavigation", "Local"), ("Layout", "muxc:StackLayout:Orientation=Vertical")] },
    ],
    groups: &[
    ],
};
/// Style `DefaultSettingsExpanderItemStyle` — upstream/ctk/SettingsExpander.xaml:25
pub static STYLE_SETTINGS_EXPANDER_ITEM: StyleDef = StyleDef {
    key: "DefaultSettingsExpanderItemStyle", file: "upstream/ctk/SettingsExpander.xaml", line: 25, based_on: Some("DefaultSettingsCardStyle"),
    setters: &[Setter { prop: "BorderThickness", value: "{ThemeResource SettingsExpanderItemBorderThickness}", line: 29 }, Setter { prop: "MinHeight", value: "52", line: 30 }, Setter { prop: "Padding", value: "{ThemeResource SettingsExpanderItemPadding}", line: 31 }, Setter { prop: "CornerRadius", value: "0", line: 32 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `ClickableSettingsExpanderItemStyle` — upstream/ctk/SettingsExpander.xaml:36
pub static STYLE_SETTINGS_EXPANDER_ITEM_CLICKABLE: StyleDef = StyleDef {
    key: "ClickableSettingsExpanderItemStyle", file: "upstream/ctk/SettingsExpander.xaml", line: 36, based_on: Some("DefaultSettingsExpanderItemStyle"),
    setters: &[Setter { prop: "Padding", value: "{ThemeResource ClickableSettingsExpanderItemPadding}", line: 40 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `SettingsExpanderExpanderStyle` — upstream/ctk/SettingsExpander.xaml:125
pub static STYLE_SETTINGS_EXPANDER_EXPANDER: StyleDef = StyleDef {
    key: "SettingsExpanderExpanderStyle", file: "upstream/ctk/SettingsExpander.xaml", line: 125, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource ExpanderContentBackground}", line: 127 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 128 }, Setter { prop: "MinWidth", value: "{ThemeResource FlyoutThemeMinWidth}", line: 129 }, Setter { prop: "MinHeight", value: "{StaticResource ExpanderMinHeight}", line: 130 }, Setter { prop: "BorderThickness", value: "{ThemeResource ExpanderContentDownBorderThickness}", line: 131 }, Setter { prop: "BorderBrush", value: "{ThemeResource ExpanderContentBorderBrush}", line: 132 }, Setter { prop: "Padding", value: "0", line: 133 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 134 }, Setter { prop: "VerticalAlignment", value: "Center", line: 135 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 136 }, Setter { prop: "Template", value: "<element>", line: 137 }],
    named: &[
        Named { name: "Row0", tag: "RowDefinition", line: 143, attrs: &[("Height", "Auto")] },
        Named { name: "Row1", tag: "RowDefinition", line: 145, attrs: &[("Height", "*")] },
        Named { name: "ExpanderHeader", tag: "ToggleButton", line: 248, attrs: &[("MinHeight", "{TemplateBinding MinHeight}"), ("Padding", "{StaticResource ExpanderHeaderPadding}"), ("HorizontalAlignment", "Stretch"), ("HorizontalContentAlignment", "{StaticResource ExpanderHeaderHorizontalContentAlignment}"), ("VerticalContentAlignment", "{StaticResource ExpanderHeaderVerticalContentAlignment}"), ("win:AutomationProperties.AutomationId", "ExpanderToggleButton"), ("win:AutomationProperties.Name", "{TemplateBinding AutomationProperties.Name}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{ThemeResource ExpanderHeaderBorderBrush}"), ("BorderThickness", "{ThemeResource ExpanderHeaderBorderThickness}"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("ContentTemplateSelector", "{TemplateBinding HeaderTemplateSelector}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("IsChecked", "{Binding Path=IsExpanded, Mode=TwoWay, RelativeSource={RelativeSource TemplatedParent}}"), ("IsEnabled", "{TemplateBinding IsEnabled}"), ("IsTabStop", "True"), ("Style", "{StaticResource SettingsExpanderHeaderDownStyle}")] },
        Named { name: "ExpanderContentClip", tag: "Border", line: 268, attrs: &[("Grid.Row", "1")] },
        Named { name: "ExpanderContent", tag: "Border", line: 270, attrs: &[("MinHeight", "{ThemeResource SettingsExpanderContentMinHeight}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{StaticResource ExpanderContentDownBorderThickness}"), ("CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomCornerRadiusFilterConverter}}"), ("Visibility", "Collapsed")] },
    ],
    groups: &[
        Group { name: "ExpandStates", states: &[
            State { name: "ExpandUp", line: 150, setters: &[("ExpanderHeader.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomCornerRadiusFilterConverter}}")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 156, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "Visible", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 161, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContentHeight}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.333", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
            State { name: "CollapseDown", line: 172, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 175, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0.2", value: "Collapsed", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 180, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "0", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContentHeight}", key_spline: "1.0, 1.0, 0.0, 1.0" }] },
            ] },
            State { name: "ExpandDown", line: 191, setters: &[("ExpanderHeader.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopCornerRadiusFilterConverter}}")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 197, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "Visible", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 202, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.NegativeContentHeight}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.333", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
            State { name: "CollapseUp", line: 213, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpanderContent", prop: "Visibility", line: 216, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0.167", value: "Collapsed", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ExpanderContent", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateY)", line: 221, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "0", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.NegativeContentHeight}", key_spline: "1.0, 1.0, 0.0, 1.0" }] },
            ] },
        ] },
        Group { name: "ExpandDirectionStates", states: &[
            State { name: "Down", line: 234, setters: &[], anims: &[
            ] },
            State { name: "Up", line: 235, setters: &[("ExpanderHeader.Style", "{StaticResource ExpanderHeaderUpStyle}"), ("ExpanderContent.BorderThickness", "{StaticResource ExpanderContentUpBorderThickness}"), ("ExpanderContent.CornerRadius", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopCornerRadiusFilterConverter}}"), ("ExpanderHeader.(Grid.Row)", "1"), ("ExpanderContentClip.(Grid.Row)", "0"), ("Row0.Height", "*"), ("Row1.Height", "Auto")], anims: &[
            ] },
        ] },
    ],
};
/// Style `SettingsExpanderHeaderDownStyle` — upstream/ctk/SettingsExpander.xaml:297
pub static STYLE_SETTINGS_EXPANDER_HEADER_DOWN: StyleDef = StyleDef {
    key: "SettingsExpanderHeaderDownStyle", file: "upstream/ctk/SettingsExpander.xaml", line: 297, based_on: None,
    setters: &[Setter { prop: "Padding", value: "0", line: 299 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 300 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 301 }, Setter { prop: "Template", value: "<element>", line: 302 }],
    named: &[
        Named { name: "ToggleButtonGrid", tag: "Grid", line: 305, attrs: &[("Width", "{TemplateBinding Width}"), ("MinWidth", "{TemplateBinding MinWidth}"), ("MinHeight", "{TemplateBinding MinHeight}"), ("MaxWidth", "{TemplateBinding MaxWidth}"), ("HorizontalAlignment", "{TemplateBinding HorizontalAlignment}"), ("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{ThemeResource ExpanderHeaderBorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 531, attrs: &[("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("win:AutomationProperties.AccessibilityView", "Raw"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("Foreground", "{TemplateBinding Foreground}")] },
        Named { name: "ExpandCollapseChevronBorder", tag: "ContentControl", line: 540, attrs: &[("Grid.Column", "1"), ("Width", "{StaticResource SettingsExpanderChevronButtonWidth}"), ("Height", "{StaticResource SettingsExpanderChevronButtonHeight}"), ("Margin", "0,0,8,0"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("HorizontalContentAlignment", "Center"), ("VerticalContentAlignment", "Center"), ("Background", "{ThemeResource ExpanderChevronBackground}"), ("BorderBrush", "{ThemeResource ExpanderChevronBorderBrush}"), ("BorderThickness", "{ThemeResource ExpanderChevronBorderThickness}"), ("CornerRadius", "{ThemeResource ControlCornerRadius}"), ("FocusVisualMargin", "-3"), ("IsTabStop", "False"), ("ToolTipService.ToolTip", "{StaticResource SettingsExpanderChevronToolTip}"), ("UseSystemFocusVisuals", "True")] },
        Named { name: "ExpandCollapseChevron", tag: "muxc:AnimatedIcon", line: 557, attrs: &[("Width", "16"), ("Height", "16"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("muxc:AnimatedIcon.State", "NormalOff"), ("win:AutomationProperties.AccessibilityView", "Raw"), ("Foreground", "{ThemeResource ExpanderChevronForeground}"), ("RenderTransformOrigin", "0.5, 0.5"), ("FallbackIconSource", "muxc:FontIconSource:FontFamily={StaticResource SymbolThemeFontFamily};FontSize=16;Glyph={StaticResource ExpanderChevronDownGlyph};IsTextScaleFactorEnabled=False")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 323, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 325, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 330, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 335, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "Background", line: 340, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackground}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 347, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "PointerOverOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 349, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 354, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 359, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "Background", line: 364, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 374, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "PressedOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 376, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 381, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 386, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "Background", line: 391, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 401, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 403, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 408, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 413, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
            ] },
            State { name: "Checked", line: 420, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 422, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 427, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "BorderBrush", line: 432, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBorderBrush}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevronBorder", prop: "Background", line: 437, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronBackground}", key_spline: "" }] },
            ] },
            State { name: "CheckedPointerOver", line: 447, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "PointerOverOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 449, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 454, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPointerOverForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 459, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "Background", line: 464, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "CheckedPressed", line: 474, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "PressedOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 476, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 481, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderChevronPressedForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 486, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "Background", line: 491, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBackgroundPressed}", key_spline: "" }] },
            ] },
            State { name: "CheckedDisabled", line: 502, setters: &[("ExpandCollapseChevron.(muxc:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 504, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ExpandCollapseChevron", prop: "Foreground", line: 509, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ExpanderHeaderDisabledForeground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ToggleButtonGrid", prop: "BorderBrush", line: 514, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SettingsCardBorderBrushDisabled}", key_spline: "" }] },
            ] },
            State { name: "Indeterminate", line: 524, setters: &[], anims: &[
            ] },
            State { name: "IndeterminatePointerOver", line: 525, setters: &[], anims: &[
            ] },
            State { name: "IndeterminatePressed", line: 526, setters: &[], anims: &[
            ] },
            State { name: "IndeterminateDisabled", line: 527, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// 模板内局部资源（controls/dev/NavigationView/NavigationView.xaml 中元素的 <X.Resources> 主题字典别名），按 (元素, 主题字典, 键) 查找
pub static LOCALRES_NAVVIEW: &[LocalRes] = &[
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBackgroundPointerOver", value: "{StaticResource NavigationViewItemBackgroundPointerOver}", line: 322 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBackgroundPressed", value: "{StaticResource NavigationViewItemBackgroundPressed}", line: 323 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBackgroundDisabled", value: "{StaticResource NavigationViewItemBackgroundDisabled}", line: 324 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonForegroundPointerOver", value: "{StaticResource NavigationViewItemForegroundPointerOver}", line: 325 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonForegroundPressed", value: "{StaticResource NavigationViewItemForegroundPressed}", line: 326 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonForegroundDisabled", value: "{StaticResource NavigationViewItemForegroundDisabled}", line: 327 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBorderBrushPointerOver", value: "{StaticResource NavigationViewItemBorderBrushPointerOver}", line: 328 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBorderBrushPressed", value: "{StaticResource NavigationViewItemBorderBrushPressed}", line: 329 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Default", key: "ButtonBorderBrushDisabled", value: "{StaticResource NavigationViewItemBorderBrushDisabled}", line: 330 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBackgroundPointerOver", value: "{StaticResource NavigationViewItemBackgroundPointerOver}", line: 333 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBackgroundPressed", value: "{StaticResource NavigationViewItemBackgroundPressed}", line: 334 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBackgroundDisabled", value: "{StaticResource NavigationViewItemBackgroundDisabled}", line: 335 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonForegroundPointerOver", value: "{StaticResource NavigationViewItemForegroundPointerOver}", line: 336 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonForegroundPressed", value: "{StaticResource NavigationViewItemForegroundPressed}", line: 337 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonForegroundDisabled", value: "{StaticResource NavigationViewItemForegroundDisabled}", line: 338 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBorderBrushPointerOver", value: "{StaticResource NavigationViewItemBorderBrushPointerOver}", line: 339 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBorderBrushPressed", value: "{StaticResource NavigationViewItemBorderBrushPressed}", line: 340 },
    LocalRes { owner: "PaneAutoSuggestButton", theme: "Light", key: "ButtonBorderBrushDisabled", value: "{StaticResource NavigationViewItemBorderBrushDisabled}", line: 341 },
];
/// Style `@controls:NavigationView` — controls/dev/NavigationView/NavigationView.xaml:3
pub static STYLE_NAVVIEW: StyleDef = StyleDef {
    key: "@controls:NavigationView", file: "controls/dev/NavigationView/NavigationView.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "PaneToggleButtonStyle", value: "{StaticResource PaneToggleButtonStyle}", line: 4 }, Setter { prop: "IsTabStop", value: "False", line: 5 }, Setter { prop: "CompactPaneLength", value: "{ThemeResource NavigationViewCompactPaneLength}", line: 6 }, Setter { prop: "CornerRadius", value: "{ThemeResource OverlayCornerRadius}", line: 7 }, Setter { prop: "Template", value: "<element>", line: 8 }],
    named: &[
        Named { name: "RootGrid", tag: "Grid", line: 11, attrs: &[] },
        Named { name: "ShadowCasterEaseOutStoryboard", tag: "Storyboard", line: 110, attrs: &[] },
        Named { name: "PaneToggleButtonGrid", tag: "Grid", line: 180, attrs: &[("HorizontalAlignment", "Left"), ("VerticalAlignment", "Top"), ("Canvas.ZIndex", "100")] },
        Named { name: "TogglePaneTopPadding", tag: "Grid", line: 185, attrs: &[("Height", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPadding}")] },
        Named { name: "ButtonHolderGrid", tag: "Grid", line: 186, attrs: &[("Grid.Row", "1"), ("Margin", "{ThemeResource NavigationViewButtonHolderGridMargin}")] },
        Named { name: "NavigationViewBackButton", tag: "Button", line: 187, attrs: &[("Style", "{StaticResource NavigationBackButtonNormalStyle}"), ("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.SmallerPaneToggleButtonWidth}"), ("VerticalAlignment", "Top"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.BackButtonVisibility}"), ("IsEnabled", "{TemplateBinding IsBackEnabled}")] },
        Named { name: "NavigationViewBackButtonToolTip", tag: "ToolTip", line: 189, attrs: &[] },
        Named { name: "NavigationViewCloseButton", tag: "Button", line: 192, attrs: &[("Style", "{StaticResource NavigationBackButtonNormalStyle}"), ("VerticalAlignment", "Top")] },
        Named { name: "NavigationViewCloseButtonToolTip", tag: "ToolTip", line: 194, attrs: &[] },
        Named { name: "TogglePaneButton", tag: "Button", line: 197, attrs: &[("Style", "{TemplateBinding PaneToggleButtonStyle}"), ("AutomationProperties.LandmarkType", "Navigation"), ("HorizontalAlignment", "Center"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.PaneToggleButtonVisibility}"), ("VerticalAlignment", "Top"), ("MinWidth", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.SmallerPaneToggleButtonWidth}"), ("FocusVisualMargin", "0")] },
        Named { name: "PaneTitleTextBlock", tag: "TextBlock", line: 198, attrs: &[("Grid.Column", "0"), ("Margin", "0,-2,0,0"), ("Text", "{TemplateBinding PaneTitle}"), ("HorizontalAlignment", "Left"), ("VerticalAlignment", "Center"), ("Style", "{StaticResource NavigationViewItemHeaderTextStyle}")] },
        Named { name: "PaneTitleHolder", tag: "Grid", line: 200, attrs: &[("Height", "40"), ("Visibility", "Collapsed")] },
        Named { name: "PaneTitlePresenter", tag: "ContentControl", line: 201, attrs: &[("Margin", "{ThemeResource NavigationViewPaneTitlePresenterMargin}"), ("IsTabStop", "False"), ("HorizontalContentAlignment", "Stretch"), ("VerticalContentAlignment", "Stretch")] },
        Named { name: "TopNavArea", tag: "StackPanel", line: 212, attrs: &[("Background", "{ThemeResource NavigationViewTopPaneBackground}"), ("Grid.Row", "0"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Top"), ("Canvas.ZIndex", "1"), ("XYFocusKeyboardNavigation", "Enabled")] },
        Named { name: "TopNavTopPadding", tag: "Grid", line: 213, attrs: &[("Height", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPadding}"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPaneVisibility}")] },
        Named { name: "TopNavGrid", tag: "Grid", line: 214, attrs: &[("Height", "{ThemeResource NavigationViewTopPaneHeight}"), ("Margin", "{ThemeResource TopNavigationViewTopNavGridMargin}"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPaneVisibility}"), ("BorderBrush", "{ThemeResource NavigationViewItemSeparatorForeground}")] },
        Named { name: "BackButtonPlaceholderOnTopNav", tag: "ColumnDefinition", line: 216, attrs: &[("Width", "{ThemeResource NavigationBackButtonWidth}")] },
        Named { name: "TopNavLeftPadding", tag: "Grid", line: 226, attrs: &[("Grid.Column", "1"), ("Width", "0")] },
        Named { name: "PaneHeaderOnTopPane", tag: "ContentControl", line: 227, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Grid.Column", "2")] },
        Named { name: "PaneTitleOnTopPane", tag: "ContentControl", line: 228, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Margin", "{ThemeResource NavigationViewItemInnerHeaderMargin}"), ("Grid.Column", "2")] },
        Named { name: "TopNavMenuItemsHost", tag: "controls:ItemsRepeater", line: 232, attrs: &[("AutomationProperties.LandmarkType", "Navigation"), ("AutomationProperties.Name", "{TemplateBinding AutomationProperties.Name}"), ("AutomationProperties.AccessibilityView", "Content"), ("Layout", "controls:StackLayout:Orientation=Horizontal")] },
        Named { name: "TopNavOverflowButton", tag: "Button", line: 239, attrs: &[("Grid.Column", "4"), ("Content", "More"), ("Margin", "{ThemeResource TopNavigationViewOverflowButtonMargin}"), ("Style", "{StaticResource NavigationViewOverflowButtonStyleWhenPaneOnTop}"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OverflowButtonVisibility}"), ("Flyout", "Flyout:Placement=BottomEdgeAlignedRight;ElementSoundMode={Binding RelativeSource={RelativeSource TemplatedParent}, Path=ElementSoundMode}")] },
        Named { name: "ScrollViewer", tag: "ScrollViewer", line: 254, attrs: &[("ZoomMode", "{TemplateBinding ScrollViewer.ZoomMode}"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 255, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "TopNavMenuItemsOverflowHost", tag: "controls:ItemsRepeater", line: 264, attrs: &[("AutomationProperties.AccessibilityView", "Content")] },
        Named { name: "PaneCustomContentOnTopPane", tag: "ContentControl", line: 274, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Grid.Column", "5")] },
        Named { name: "TopPaneAutoSuggestArea", tag: "Grid", line: 275, attrs: &[("Height", "{ThemeResource NavigationViewTopPaneHeight}"), ("Grid.Column", "6")] },
        Named { name: "TopPaneAutoSuggestBoxPresenter", tag: "ContentControl", line: 276, attrs: &[("Margin", "{ThemeResource TopNavigationViewAutoSuggestBoxMargin}"), ("MinWidth", "216"), ("IsTabStop", "False"), ("HorizontalContentAlignment", "Stretch"), ("VerticalContentAlignment", "Center")] },
        Named { name: "PaneFooterOnTopPane", tag: "ContentControl", line: 278, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Grid.Column", "7")] },
        Named { name: "TopFooterMenuItemsHost", tag: "controls:ItemsRepeater", line: 280, attrs: &[("Grid.Column", "8"), ("AutomationProperties.LandmarkType", "Navigation"), ("AutomationProperties.AccessibilityView", "Content"), ("Layout", "controls:StackLayout:Orientation=Horizontal")] },
        Named { name: "TopNavContentOverlayAreaGrid", tag: "Border", line: 286, attrs: &[("Child", "{TemplateBinding ContentOverlay}")] },
        Named { name: "RootSplitView", tag: "SplitView", line: 289, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{ThemeResource NavigationViewItemSeparatorForeground}"), ("BorderThickness", "{ThemeResource NavigationViewBorderThickness}"), ("CompactPaneLength", "{TemplateBinding CompactPaneLength}"), ("DisplayMode", "Inline"), ("IsPaneOpen", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=IsPaneOpen, Mode=TwoWay}"), ("IsTabStop", "False"), ("OpenPaneLength", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneLength}"), ("PaneBackground", "{ThemeResource NavigationViewDefaultPaneBackground}"), ("Grid.Row", "1"), ("CornerRadius", "{Binding Source={ThemeResource OverlayCornerRadius}, Converter={StaticResource RightCornerRadiusFilterConverter}}"), ("Pane", "Grid:x:Name=PaneContentGrid;BorderBrush={ThemeResource NavigationViewItemSeparatorForeground};Margin={ThemeResource NavigationViewPaneContentGridMargin};Visibility={Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.LeftPaneVisibility}"), ("Content", "Grid:x:Name=ContentGrid;BorderBrush={ThemeResource NavigationViewContentGridBorderBrush};BorderThickness={ThemeResource NavigationViewContentGridBorderThickness};Background={ThemeResource NavigationViewContentBackground};Margin={ThemeResource NavigationViewContentMargin};CornerRadius={ThemeResource NavigationViewContentGridCornerRadius}")] },
        Named { name: "PaneContentGrid", tag: "Grid", line: 291, attrs: &[("BorderBrush", "{ThemeResource NavigationViewItemSeparatorForeground}"), ("Margin", "{ThemeResource NavigationViewPaneContentGridMargin}"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.LeftPaneVisibility}")] },
        Named { name: "PaneContentGridToggleButtonRow", tag: "RowDefinition", line: 296, attrs: &[("Height", "Auto")] },
        Named { name: "ItemsContainerRow", tag: "RowDefinition", line: 301, attrs: &[("Height", "*")] },
        Named { name: "ContentPaneTopPadding", tag: "Grid", line: 303, attrs: &[("Height", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPadding}")] },
        Named { name: "PaneHeaderContentBorderRow", tag: "RowDefinition", line: 306, attrs: &[] },
        Named { name: "PaneHeaderCloseButtonColumn", tag: "ColumnDefinition", line: 309, attrs: &[] },
        Named { name: "PaneHeaderToggleButtonColumn", tag: "ColumnDefinition", line: 310, attrs: &[] },
        Named { name: "PaneHeaderContentBorder", tag: "ContentControl", line: 313, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Grid.Column", "2")] },
        Named { name: "AutoSuggestArea", tag: "Grid", line: 315, attrs: &[("Grid.Row", "3"), ("MinHeight", "{ThemeResource NavigationViewAutoSuggestAreaHeight}"), ("Margin", "0,0,0,8"), ("VerticalAlignment", "Center")] },
        Named { name: "PaneAutoSuggestBoxPresenter", tag: "ContentControl", line: 316, attrs: &[("Margin", "{ThemeResource NavigationViewAutoSuggestBoxMargin}"), ("IsTabStop", "False"), ("HorizontalContentAlignment", "Stretch"), ("VerticalContentAlignment", "Center")] },
        Named { name: "PaneAutoSuggestButton", tag: "Button", line: 317, attrs: &[("Visibility", "Collapsed"), ("Style", "{ThemeResource NavigationViewPaneSearchButtonStyle}"), ("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.SmallerPaneToggleButtonWidth}")] },
        Named { name: "PaneCustomContentBorder", tag: "ContentControl", line: 348, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Grid.Row", "4")] },
        Named { name: "ItemsContainerGrid", tag: "Grid", line: 350, attrs: &[("Grid.Row", "6")] },
        Named { name: "MenuItemsScrollViewer", tag: "ScrollViewer", line: 363, attrs: &[("TabNavigation", "Local"), ("VerticalScrollBarVisibility", "Auto")] },
        Named { name: "MenuItemsHost", tag: "controls:ItemsRepeater", line: 365, attrs: &[("AutomationProperties.Name", "{TemplateBinding AutomationProperties.Name}"), ("AutomationProperties.AccessibilityView", "Content")] },
        Named { name: "VisualItemsSeparator", tag: "controls:NavigationViewItemSeparator", line: 375, attrs: &[("Grid.Row", "1"), ("Margin", "0,0,0,2"), ("Visibility", "Collapsed"), ("VerticalAlignment", "Center"), ("HorizontalAlignment", "Stretch")] },
        Named { name: "FooterContentBorder", tag: "ContentControl", line: 377, attrs: &[("IsTabStop", "False"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Margin", "0,0,0,4"), ("Grid.Row", "2")] },
        Named { name: "FooterItemsScrollViewer", tag: "ScrollViewer", line: 380, attrs: &[("VerticalScrollBarVisibility", "Auto"), ("VerticalAnchorRatio", "1")] },
        Named { name: "FooterMenuItemsHost", tag: "controls:ItemsRepeater", line: 381, attrs: &[("AutomationProperties.AccessibilityView", "Content")] },
        Named { name: "ContentGrid", tag: "Grid", line: 392, attrs: &[("BorderBrush", "{ThemeResource NavigationViewContentGridBorderBrush}"), ("BorderThickness", "{ThemeResource NavigationViewContentGridBorderThickness}"), ("Background", "{ThemeResource NavigationViewContentBackground}"), ("Margin", "{ThemeResource NavigationViewContentMargin}"), ("CornerRadius", "{ThemeResource NavigationViewContentGridCornerRadius}")] },
        Named { name: "ContentTopPadding", tag: "Grid", line: 402, attrs: &[("Grid.ColumnSpan", "2"), ("Height", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.TopPadding}"), ("Visibility", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.LeftPaneVisibility}")] },
        Named { name: "ContentLeftPadding", tag: "Grid", line: 403, attrs: &[("Grid.Row", "1")] },
        Named { name: "HeaderContent", tag: "ContentControl", line: 404, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("MinHeight", "{StaticResource PaneToggleButtonHeight}"), ("IsTabStop", "False"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("VerticalContentAlignment", "Stretch"), ("HorizontalContentAlignment", "Stretch"), ("Style", "{StaticResource NavigationViewTitleHeaderContentControlTextStyle}")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 405, attrs: &[("AutomationProperties.LandmarkType", "Main"), ("Grid.Row", "2"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Content}"), ("Margin", "{ThemeResource NavigationViewContentPresenterMargin}")] },
        Named { name: "ShadowCaster", tag: "Grid", line: 409, attrs: &[("Grid.RowSpan", "2"), ("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneLength}"), ("HorizontalAlignment", "Left"), ("RenderTransform", "CompositeTransform:x:Name=ShadowCasterTransform")] },
        Named { name: "ShadowCasterTransform", tag: "CompositeTransform", line: 411, attrs: &[] },
    ],
    groups: &[
        Group { name: "DisplayModeGroup", states: &[
            State { name: "Compact", line: 14, setters: &[], anims: &[
            ] },
            State { name: "Expanded", line: 15, setters: &[], anims: &[
            ] },
            State { name: "Minimal", line: 16, setters: &[("HeaderContent.Margin", "{ThemeResource NavigationViewMinimalHeaderMargin}"), ("NavigationViewBackButton.Style", "{ThemeResource NavigationBackButtonSmallStyle}"), ("ContentGrid.BorderThickness", "{ThemeResource NavigationViewMinimalContentGridBorderThickness}"), ("ContentGrid.CornerRadius", "{ThemeResource NavigationViewMinimalContentGridCornerRadius}"), ("ContentGrid.Margin", "{ThemeResource NavigationViewMinimalContentMargin}")], anims: &[
            ] },
            State { name: "TopNavigationMinimal", line: 25, setters: &[("ContentGrid.BorderThickness", "{ThemeResource TopNavigationViewContentGridBorderThickness}"), ("ContentGrid.CornerRadius", "{ThemeResource TopNavigationViewContentGridCornerRadius}"), ("ContentGrid.Margin", "{ThemeResource TopNavigationViewContentMargin}")], anims: &[
            ] },
            State { name: "MinimalWithBackButton", line: 32, setters: &[("HeaderContent.Margin", "{ThemeResource NavigationViewMinimalHeaderMargin}"), ("NavigationViewBackButton.Style", "{ThemeResource NavigationBackButtonSmallStyle}"), ("ContentGrid.BorderThickness", "{ThemeResource NavigationViewMinimalContentGridBorderThickness}"), ("ContentGrid.CornerRadius", "{ThemeResource NavigationViewMinimalContentGridCornerRadius}"), ("ContentGrid.Margin", "{ThemeResource NavigationViewMinimalContentMargin}")], anims: &[
            ] },
        ] },
        Group { name: "TogglePaneGroup", states: &[
            State { name: "TogglePaneButtonCollapsed", line: 43, setters: &[], anims: &[
            ] },
            State { name: "TogglePaneButtonVisible", line: 44, setters: &[("PaneContentGridToggleButtonRow.MinHeight", "{StaticResource NavigationViewPaneHeaderRowMinHeight}"), ("PaneTitlePresenter.Margin", "{ThemeResource NavigationViewItemInnerHeaderMargin}")], anims: &[
            ] },
        ] },
        Group { name: "HeaderGroup", states: &[
            State { name: "HeaderVisible", line: 54, setters: &[], anims: &[
            ] },
            State { name: "HeaderCollapsed", line: 55, setters: &[("HeaderContent.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "AutoSuggestGroup", states: &[
            State { name: "AutoSuggestBoxVisible", line: 62, setters: &[], anims: &[
            ] },
            State { name: "AutoSuggestBoxCollapsed", line: 63, setters: &[("AutoSuggestArea.Visibility", "Collapsed"), ("TopPaneAutoSuggestArea.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "PaneStateGroup", states: &[
            State { name: "NotClosedCompact", line: 71, setters: &[], anims: &[
            ] },
            State { name: "ClosedCompact", line: 72, setters: &[("PaneAutoSuggestBoxPresenter.Visibility", "Collapsed"), ("PaneAutoSuggestButton.Visibility", "Visible")], anims: &[
            ] },
        ] },
        Group { name: "PaneStateListSizeGroup", states: &[
            State { name: "ListSizeFull", line: 80, setters: &[], anims: &[
            ] },
            State { name: "ListSizeCompact", line: 81, setters: &[("PaneContentGrid.Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=CompactPaneLength}"), ("ShadowCaster.Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=CompactPaneLength}"), ("PaneTitleTextBlock.Visibility", "Collapsed"), ("PaneHeaderContentBorder.Visibility", "Collapsed"), ("PaneContentGrid.HorizontalAlignment", "Left"), ("PaneCustomContentBorder.HorizontalAlignment", "Left"), ("FooterContentBorder.HorizontalAlignment", "Left")], anims: &[
            ] },
        ] },
        Group { name: "PaneOverlayGroup", states: &[
            State { name: "PaneOverlaying", line: 124, setters: &[], anims: &[
            ] },
            State { name: "PaneNotOverlaying", line: 125, setters: &[("RootSplitView.BorderBrush", "Transparent"), ("ShadowCaster.Opacity", "0"), ("RootSplitView.PaneBackground", "{ThemeResource NavigationViewExpandedPaneBackground}")], anims: &[
            ] },
        ] },
        Group { name: "TitleBarVisibilityGroup", states: &[
            State { name: "TitleBarVisible", line: 134, setters: &[], anims: &[
            ] },
            State { name: "TitleBarCollapsed", line: 135, setters: &[("PaneContentGrid.Margin", "0,32,0,0")], anims: &[
            ] },
        ] },
        Group { name: "OverflowLabelGroup", states: &[
            State { name: "OverflowButtonWithLabel", line: 142, setters: &[], anims: &[
            ] },
            State { name: "OverflowButtonNoLabel", line: 143, setters: &[("TopNavOverflowButton.Style", "{ThemeResource NavigationViewOverflowButtonNoLabelStyleWhenPaneOnTop}")], anims: &[
            ] },
        ] },
        Group { name: "BackButtonGroup", states: &[
            State { name: "BackButtonVisible", line: 150, setters: &[], anims: &[
            ] },
            State { name: "BackButtonCollapsed", line: 151, setters: &[("BackButtonPlaceholderOnTopNav.Width", "0")], anims: &[
            ] },
        ] },
        Group { name: "PaneVisibilityGroup", states: &[
            State { name: "PaneVisible", line: 158, setters: &[], anims: &[
            ] },
            State { name: "PaneCollapsed", line: 159, setters: &[("RootSplitView.CompactPaneLength", "0"), ("ShadowCaster.Width", "0"), ("PaneToggleButtonGrid.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "PaneSeparatorStates", states: &[
            State { name: "SeparatorCollapsed", line: 171, setters: &[], anims: &[
            ] },
            State { name: "SeparatorVisible", line: 172, setters: &[("VisualItemsSeparator.Visibility", "Visible")], anims: &[
            ] },
        ] },
    ],
};
/// Style `@controls:NavigationViewItem` — controls/dev/NavigationView/NavigationView.xaml:420
pub static STYLE_NAVVIEW_ITEM: StyleDef = StyleDef {
    key: "@controls:NavigationViewItem", file: "controls/dev/NavigationView/NavigationView.xaml", line: 420, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource NavigationViewItemForeground}", line: 421 }, Setter { prop: "Background", value: "{ThemeResource NavigationViewItemBackground}", line: 422 }, Setter { prop: "BorderBrush", value: "{ThemeResource NavigationViewItemBorderBrush}", line: 423 }, Setter { prop: "BorderThickness", value: "{StaticResource NavigationViewItemBorderThickness}", line: 424 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 425 }, Setter { prop: "FontWeight", value: "Normal", line: 426 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 427 }, Setter { prop: "Margin", value: "{ThemeResource NavigationViewItemMargin}", line: 428 }, Setter { prop: "UseSystemFocusVisuals", value: "True", line: 429 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 430 }, Setter { prop: "TabNavigation", value: "Once", line: 431 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 432 }, Setter { prop: "Template", value: "<element>", line: 433 }],
    named: &[
        Named { name: "NVIRootGrid", tag: "Grid", line: 436, attrs: &[] },
        Named { name: "NavigationViewItemPresenter", tag: "primitives:NavigationViewItemPresenter", line: 462, attrs: &[("Icon", "{TemplateBinding Icon}"), ("InfoBadge", "{TemplateBinding InfoBadge}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Padding", "{TemplateBinding Padding}"), ("Foreground", "{TemplateBinding Foreground}"), ("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("UseSystemFocusVisuals", "{TemplateBinding UseSystemFocusVisuals}"), ("VerticalAlignment", "{TemplateBinding VerticalAlignment}"), ("HorizontalAlignment", "{TemplateBinding HorizontalAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("ContentTemplateSelector", "{TemplateBinding ContentTemplateSelector}"), ("Content", "{TemplateBinding Content}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("IsTabStop", "false"), ("Control.IsTemplateFocusTarget", "True")] },
        Named { name: "NavigationViewItemMenuItemsHost", tag: "controls:ItemsRepeater", line: 463, attrs: &[("x:Load", "False"), ("Grid.Row", "1"), ("Visibility", "Collapsed"), ("Layout", "controls:StackLayout:Orientation=Vertical")] },
        Named { name: "ChildrenFlyout", tag: "Flyout", line: 469, attrs: &[("Placement", "RightEdgeAlignedTop"), ("FlyoutPresenterStyle", "Style:TargetType=FlyoutPresenter")] },
        Named { name: "ScrollViewer", tag: "ScrollViewer", line: 484, attrs: &[("ZoomMode", "{TemplateBinding ScrollViewer.ZoomMode}"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 485, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "FlyoutRootGrid", tag: "Grid", line: 492, attrs: &[] },
        Named { name: "FlyoutContentGrid", tag: "Grid", line: 493, attrs: &[] },
    ],
    groups: &[
        Group { name: "ItemOnNavigationViewListPositionStates", states: &[
            State { name: "OnLeftNavigation", line: 443, setters: &[("NavigationViewItemPresenter.Style", "{StaticResource MUX_NavigationViewItemPresenterStyleWhenOnLeftPane}")], anims: &[
            ] },
            State { name: "OnTopNavigationPrimary", line: 448, setters: &[("NavigationViewItemPresenter.Margin", "{ThemeResource TopNavigationViewItemMargin}"), ("NavigationViewItemPresenter.Style", "{StaticResource MUX_NavigationViewItemPresenterStyleWhenOnTopPane}"), ("ChildrenFlyout.Placement", "BottomEdgeAlignedLeft")], anims: &[
            ] },
            State { name: "OnTopNavigationOverflow", line: 455, setters: &[("NavigationViewItemPresenter.Style", "{StaticResource MUX_NavigationViewItemPresenterStyleWhenOnTopPaneOverflow}")], anims: &[
            ] },
        ] },
    ],
};
/// Style `MUX_NavigationViewItemPresenterStyleWhenOnLeftPane` — controls/dev/NavigationView/NavigationView_themeresources.xaml:440
pub static STYLE_NAV_ITEM_PRESENTER_LEFT: StyleDef = StyleDef {
    key: "MUX_NavigationViewItemPresenterStyleWhenOnLeftPane", file: "controls/dev/NavigationView/NavigationView_themeresources.xaml", line: 440, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource NavigationViewItemForeground}", line: 441 }, Setter { prop: "Background", value: "{ThemeResource NavigationViewItemBackground}", line: 442 }, Setter { prop: "BorderBrush", value: "{ThemeResource NavigationViewItemBorderBrush}", line: 443 }, Setter { prop: "BorderThickness", value: "{StaticResource NavigationViewItemBorderThickness}", line: 444 }, Setter { prop: "UseSystemFocusVisuals", value: "True", line: 445 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 446 }, Setter { prop: "CornerRadius", value: "{ThemeResource OverlayCornerRadius}", line: 447 }, Setter { prop: "Template", value: "<element>", line: 448 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 451, attrs: &[("MinHeight", "{ThemeResource NavigationViewItemOnLeftMinHeight}"), ("Background", "{TemplateBinding Background}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Margin", "{ThemeResource NavigationViewItemButtonMargin}"), ("Control.IsTemplateFocusTarget", "True")] },
        Named { name: "PresenterContentRootGrid", tag: "Grid", line: 599, attrs: &[] },
        Named { name: "SelectionIndicator", tag: "Rectangle", line: 602, attrs: &[("Width", "{ThemeResource NavigationViewSelectionIndicatorWidth}"), ("Height", "{ThemeResource NavigationViewSelectionIndicatorHeight}"), ("Fill", "{ThemeResource NavigationViewSelectionIndicatorForeground}"), ("Opacity", "0.0"), ("RadiusX", "{ThemeResource NavigationViewSelectionIndicatorRadius}"), ("RadiusY", "{ThemeResource NavigationViewSelectionIndicatorRadius}")] },
        Named { name: "ContentGrid", tag: "Grid", line: 604, attrs: &[("MinHeight", "{ThemeResource NavigationViewItemOnLeftMinHeight}"), ("Margin", "0,0,14,0"), ("HorizontalAlignment", "Stretch")] },
        Named { name: "IconColumn", tag: "Border", line: 611, attrs: &[("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.SmallerIconWidth}")] },
        Named { name: "IconBox", tag: "Viewbox", line: 612, attrs: &[("Height", "{ThemeResource NavigationViewItemOnLeftIconBoxHeight}"), ("HorizontalAlignment", "Center"), ("Margin", "{ThemeResource NavigationViewItemOnLeftIconBoxMargin}")] },
        Named { name: "Icon", tag: "ContentPresenter", line: 613, attrs: &[("Content", "{TemplateBinding Icon}"), ("Foreground", "{TemplateBinding Foreground}"), ("Background", "{ThemeResource NavigationViewItemIconBackground}"), ("local:AnimatedIcon.State", "Normal"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 616, attrs: &[("Grid.Column", "1"), ("Margin", "{ThemeResource NavigationViewItemContentPresenterMargin}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Content", "{TemplateBinding Content}"), ("Foreground", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("ContentTemplateSelector", "{TemplateBinding ContentTemplateSelector}"), ("Padding", "{TemplateBinding Padding}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "ExpandCollapseChevron", tag: "Grid", line: 617, attrs: &[("x:Load", "False"), ("Grid.Column", "3"), ("Visibility", "Collapsed"), ("HorizontalAlignment", "Right"), ("Width", "40"), ("Margin", "{ThemeResource NavigationViewItemExpandChevronMargin}"), ("Background", "Transparent"), ("local:AnimatedIcon.State", "NormalOff"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls")] },
        Named { name: "ExpandCollapseChevronIcon", tag: "controls:AnimatedIcon", line: 618, attrs: &[("Width", "12"), ("Height", "12"), ("RenderTransformOrigin", "0.5, 0.5"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "Center"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw"), ("x:DeferLoadStrategy", "Lazy"), ("FallbackIconSource", "controls:FontIconSource:Foreground={ThemeResource NavigationViewItemForeground};FontSize={ThemeResource NavigationViewItemExpandedGlyphFontSize};Glyph={StaticResource NavigationViewItemExpandedGlyph};FontFamily={StaticResource SymbolThemeFontFamily}")] },
        Named { name: "InfoBadgePresenter", tag: "ContentPresenter", line: 627, attrs: &[("Grid.Column", "2"), ("VerticalAlignment", "Center"), ("Content", "{TemplateBinding InfoBadge}")] },
    ],
    groups: &[
        Group { name: "PointerStates", states: &[
            State { name: "Normal", line: 456, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 457, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewItemBackgroundPointerOver}"), ("Icon.Foreground", "{ThemeResource NavigationViewItemForegroundPointerOver}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewItemForegroundPointerOver}"), ("Icon.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
            ] },
            State { name: "Pressed", line: 465, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewItemBackgroundPressed}"), ("Icon.Foreground", "{ThemeResource NavigationViewItemForegroundPressed}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewItemForegroundPressed}"), ("Icon.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
            ] },
            State { name: "Selected", line: 473, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewItemBackgroundSelected}"), ("Icon.Foreground", "{ThemeResource NavigationViewItemForegroundSelected}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewItemForegroundSelected}")], anims: &[
            ] },
            State { name: "PointerOverSelected", line: 480, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewItemBackgroundSelectedPointerOver}"), ("Icon.Foreground", "{ThemeResource NavigationViewItemForegroundSelectedPointerOver}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewItemForegroundSelectedPointerOver}"), ("Icon.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
            ] },
            State { name: "PressedSelected", line: 488, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewItemBackgroundSelectedPressed}"), ("Icon.Foreground", "{ThemeResource NavigationViewItemForegroundSelectedPressed}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewItemForegroundSelectedPressed}"), ("Icon.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
            ] },
        ] },
        Group { name: "DisabledStates", states: &[
            State { name: "Enabled", line: 498, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 499, setters: &[("LayoutRoot.Opacity", "{ThemeResource ListViewItemDisabledThemeOpacity}")], anims: &[
            ] },
        ] },
        Group { name: "IconStates", states: &[
            State { name: "IconVisible", line: 506, setters: &[], anims: &[
            ] },
            State { name: "IconCollapsed", line: 507, setters: &[("IconBox.Visibility", "Collapsed"), ("IconColumn.Width", "8")], anims: &[
            ] },
        ] },
        Group { name: "InfoBadgeStates", states: &[
            State { name: "InfoBadgeVisible", line: 515, setters: &[], anims: &[
            ] },
            State { name: "InfoBadgeCollapsed", line: 516, setters: &[("InfoBadgePresenter.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "ChevronStates", states: &[
            State { name: "ChevronHidden", line: 523, setters: &[], anims: &[
            ] },
            State { name: "ChevronVisibleOpen", line: 524, setters: &[("ExpandCollapseChevron.Visibility", "Visible"), ("ExpandCollapseChevronIcon.Visibility", "Visible")], anims: &[
            ] },
            State { name: "ChevronVisibleClosed", line: 530, setters: &[("ExpandCollapseChevron.Visibility", "Visible"), ("ExpandCollapseChevronIcon.Visibility", "Visible")], anims: &[
            ] },
        ] },
        Group { name: "PointerChevronStates", states: &[
            State { name: "NormalChevronHidden", line: 538, setters: &[], anims: &[
            ] },
            State { name: "NormalChevronVisibleOpen", line: 539, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "NormalOn")], anims: &[
            ] },
            State { name: "NormalChevronVisibleClosed", line: 544, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "NormalOff")], anims: &[
            ] },
            State { name: "PointerOverChevronHidden", line: 549, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PointerOverOff")], anims: &[
            ] },
            State { name: "PointerOverChevronVisibleOpen", line: 554, setters: &[("ExpandCollapseChevronIcon.Foreground", "{ThemeResource NavigationViewItemForegroundPointerOver}"), ("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PointerOverOn")], anims: &[
            ] },
            State { name: "PointerOverChevronVisibleClosed", line: 560, setters: &[("ExpandCollapseChevronIcon.Foreground", "{ThemeResource NavigationViewItemForegroundPointerOver}"), ("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PointerOverOff")], anims: &[
            ] },
            State { name: "PressedChevronHidden", line: 566, setters: &[("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PressedOff")], anims: &[
            ] },
            State { name: "PressedChevronVisibleOpen", line: 571, setters: &[("ExpandCollapseChevronIcon.Foreground", "{ThemeResource NavigationViewItemForegroundPressed}"), ("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PressedOn")], anims: &[
            ] },
            State { name: "PressedChevronVisibleClosed", line: 577, setters: &[("ExpandCollapseChevronIcon.Foreground", "{ThemeResource NavigationViewItemForegroundPressed}"), ("ExpandCollapseChevron.(controls:AnimatedIcon.State)", "PressedOff")], anims: &[
            ] },
        ] },
        Group { name: "PaneAndTopLevelItemStates", states: &[
            State { name: "NotClosedCompactAndTopLevelItem", line: 585, setters: &[], anims: &[
            ] },
            State { name: "ClosedCompactAndTopLevelItem", line: 586, setters: &[("ContentPresenter.Margin", "{ThemeResource NavigationViewCompactItemContentPresenterMargin}"), ("ContentGrid.Margin", "0,0,0,0"), ("InfoBadgePresenter.(Grid.Column)", "0"), ("InfoBadgePresenter.(Grid.ColumnSpan)", "4"), ("InfoBadgePresenter.VerticalAlignment", "Top"), ("InfoBadgePresenter.HorizontalAlignment", "Right"), ("InfoBadgePresenter.Margin", "0,2,2,0")], anims: &[
            ] },
        ] },
    ],
};
/// Style `PaneToggleButtonStyle` — controls/dev/NavigationView/NavigationView_themeresources.xaml:270
pub static STYLE_NAV_PANE_TOGGLE: StyleDef = StyleDef {
    key: "PaneToggleButtonStyle", file: "controls/dev/NavigationView/NavigationView_themeresources.xaml", line: 270, based_on: None,
    setters: &[Setter { prop: "FontSize", value: "16", line: 271 }, Setter { prop: "FontFamily", value: "{StaticResource SymbolThemeFontFamily}", line: 272 }, Setter { prop: "MinHeight", value: "{StaticResource PaneToggleButtonHeight}", line: 273 }, Setter { prop: "MinWidth", value: "{StaticResource PaneToggleButtonWidth}", line: 274 }, Setter { prop: "HorizontalAlignment", value: "Center", line: 275 }, Setter { prop: "VerticalAlignment", value: "Top", line: 276 }, Setter { prop: "HorizontalContentAlignment", value: "Center", line: 277 }, Setter { prop: "VerticalContentAlignment", value: "Center", line: 278 }, Setter { prop: "Background", value: "{ThemeResource NavigationViewItemBackground}", line: 279 }, Setter { prop: "Foreground", value: "{ThemeResource NavigationViewItemForeground}", line: 280 }, Setter { prop: "BorderThickness", value: "{ThemeResource NavigationViewToggleBorderThickness}", line: 281 }, Setter { prop: "Padding", value: "{ThemeResource NavigationViewItemButtonMargin}", line: 282 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 283 }, Setter { prop: "Template", value: "<element>", line: 284 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 287, attrs: &[("Height", "{TemplateBinding MinHeight}"), ("Margin", "{TemplateBinding Padding}"), ("Background", "{TemplateBinding Background}"), ("HorizontalAlignment", "Stretch"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("RowDefinitions", "RowDefinition:Height={ThemeResource PaneToggleButtonHeight}")] },
        Named { name: "Icon", tag: "controls:AnimatedIcon", line: 323, attrs: &[("Width", "16"), ("Height", "16"), ("Foreground", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "Center"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("local:AnimatedIcon.State", "Normal"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls"), ("FallbackIconSource", "controls:FontIconSource:Glyph=\u{e700};FontSize={Binding RelativeSource={RelativeSource TemplatedParent}, Path=FontSize }")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 330, attrs: &[("VerticalContentAlignment", "Center"), ("Content", "{TemplateBinding Content}"), ("FontSize", "{TemplateBinding FontSize}"), ("Padding", "4,0,0,0"), ("Grid.Column", "1")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 297, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 298, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewButtonBackgroundPointerOver}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewButtonForegroundPointerOver}"), ("Icon.Foreground", "{ThemeResource NavigationViewButtonForegroundPointerOver}"), ("Icon.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
            ] },
            State { name: "Pressed", line: 306, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewButtonBackgroundPressed}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewButtonForegroundPressed}"), ("Icon.Foreground", "{ThemeResource NavigationViewButtonForegroundPressed}"), ("Icon.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
            ] },
            State { name: "Disabled", line: 314, setters: &[("LayoutRoot.Background", "{ThemeResource NavigationViewButtonBackgroundDisabled}"), ("ContentPresenter.Foreground", "{ThemeResource NavigationViewButtonForegroundDisabled}")], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultSplitViewStyle` — controls/dev/SplitView/SplitView_themeresources.xaml:39
pub static STYLE_SPLITVIEW: StyleDef = StyleDef {
    key: "DefaultSplitViewStyle", file: "controls/dev/SplitView/SplitView_themeresources.xaml", line: 39, based_on: None,
    setters: &[Setter { prop: "BorderBrush", value: "{ThemeResource SystemControlForegroundTransparentBrush}", line: 40 }, Setter { prop: "BorderThickness", value: "{ThemeResource SplitViewLeftBorderThemeThickness}", line: 41 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 42 }, Setter { prop: "VerticalContentAlignment", value: "Stretch", line: 43 }, Setter { prop: "OpenPaneLength", value: "{ThemeResource SplitViewOpenPaneThemeLength}", line: 44 }, Setter { prop: "CompactPaneLength", value: "{ThemeResource SplitViewCompactPaneThemeLength}", line: 45 }, Setter { prop: "PaneBackground", value: "{ThemeResource SystemControlPageBackgroundChromeLowBrush}", line: 46 }, Setter { prop: "CornerRadius", value: "{ThemeResource SplitViewPaneRootCornerRadius}", line: 47 }, Setter { prop: "Template", value: "<element>", line: 48 }],
    named: &[
        Named { name: "ColumnDefinition1", tag: "ColumnDefinition", line: 696, attrs: &[("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneGridLength, FallbackValue=0}")] },
        Named { name: "ColumnDefinition2", tag: "ColumnDefinition", line: 697, attrs: &[("Width", "*")] },
        Named { name: "PaneRoot", tag: "Grid", line: 700, attrs: &[("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Grid.ColumnSpan", "2"), ("HorizontalAlignment", "Left"), ("Visibility", "Collapsed"), ("Background", "{TemplateBinding PaneBackground}"), ("Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneLength}"), ("Canvas.ZIndex", "1"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Clip", "RectangleGeometry:x:Name=PaneClipRectangle"), ("RenderTransform", "CompositeTransform:x:Name=PaneTransform")] },
        Named { name: "PaneClipRectangle", tag: "RectangleGeometry", line: 705, attrs: &[("Transform", "CompositeTransform:x:Name=PaneClipRectangleTransform")] },
        Named { name: "PaneClipRectangleTransform", tag: "CompositeTransform", line: 707, attrs: &[] },
        Named { name: "PaneTransform", tag: "CompositeTransform", line: 712, attrs: &[] },
        Named { name: "HCPaneBorder", tag: "Rectangle", line: 715, attrs: &[("x:DeferLoadStrategy", "Lazy"), ("Visibility", "Collapsed"), ("Fill", "{ThemeResource SystemControlForegroundTransparentBrush}"), ("Width", "1"), ("HorizontalAlignment", "Right")] },
        Named { name: "ContentRoot", tag: "Grid", line: 718, attrs: &[("Grid.ColumnSpan", "2"), ("RenderTransform", "CompositeTransform:x:Name=ContentTransform")] },
        Named { name: "ContentTransform", tag: "CompositeTransform", line: 720, attrs: &[] },
        Named { name: "LightDismissLayer", tag: "Rectangle", line: 723, attrs: &[("Fill", "Transparent"), ("Visibility", "Collapsed")] },
    ],
    groups: &[
        Group { name: "DisplayModeStates", states: &[
            State { name: "Closed", line: 542, setters: &[], anims: &[
            ] },
            State { name: "ClosedCompactLeft", line: 543, setters: &[("ColumnDefinition1.Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.CompactPaneGridLength, FallbackValue=0}"), ("ContentRoot.Grid.Column", "1"), ("ContentRoot.Grid.ColumnSpan", "1"), ("PaneRoot.Visibility", "Visible"), ("PaneClipRectangleTransform.TranslateX", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.NegativeOpenPaneLengthMinusCompactLength}")], anims: &[
            ] },
            State { name: "ClosedCompactRight", line: 552, setters: &[("ColumnDefinition1.Width", "*"), ("ColumnDefinition2.Width", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.CompactPaneGridLength, FallbackValue=0}"), ("ContentRoot.Grid.ColumnSpan", "1"), ("PaneRoot.Visibility", "Visible"), ("PaneRoot.Grid.ColumnSpan", "2"), ("PaneRoot.HorizontalAlignment", "Right"), ("PaneClipRectangleTransform.TranslateX", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneLengthMinusCompactLength}")], anims: &[
            ] },
            State { name: "OpenOverlayLeft", line: 563, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "Visibility", line: 565, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "Visibility", line: 568, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LightDismissLayer", prop: "Visibility", line: 571, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
            ] },
            State { name: "OpenOverlayRight", line: 576, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "Visibility", line: 578, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "HorizontalAlignment", line: 581, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Right", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "Visibility", line: 584, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "HorizontalAlignment", line: 587, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Left", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LightDismissLayer", prop: "Visibility", line: 590, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
            ] },
            State { name: "OpenInlineLeft", line: 595, setters: &[("PaneRoot.Visibility", "Visible"), ("HCPaneBorder.Visibility", "Visible"), ("ContentRoot.Grid.ColumnSpan", "1"), ("ContentRoot.Grid.Column", "1"), ("PaneRoot.Grid.ColumnSpan", "1"), ("PaneTransform.TranslateX", "0"), ("ContentTransform.TranslateX", "0"), ("PaneClipRectangleTransform.TranslateX", "0")], anims: &[
            ] },
            State { name: "OpenInlineRight", line: 607, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ColumnDefinition1", prop: "Width", line: 609, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "*", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ColumnDefinition2", prop: "Width", line: 612, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.OpenPaneGridLength, FallbackValue=0}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentRoot", prop: "(Grid.ColumnSpan)", line: 615, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "Visibility", line: 618, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "(Grid.Column)", line: 621, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "(Grid.ColumnSpan)", line: 624, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "HorizontalAlignment", line: 627, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Left", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "Visibility", line: 630, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
            ] },
            State { name: "OpenCompactOverlayLeft", line: 635, setters: &[("ContentRoot.Grid.ColumnSpan", "1"), ("ContentRoot.Grid.Column", "1")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ColumnDefinition1", prop: "Width", line: 641, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.CompactPaneGridLength, FallbackValue=0}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "Visibility", line: 644, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "Visibility", line: 647, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LightDismissLayer", prop: "Visibility", line: 650, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
            ] },
            State { name: "OpenCompactOverlayRight", line: 655, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ColumnDefinition1", prop: "Width", line: 657, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "*", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ColumnDefinition2", prop: "Width", line: 660, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.CompactPaneGridLength, FallbackValue=0}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentRoot", prop: "(Grid.ColumnSpan)", line: 663, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "Visibility", line: 666, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PaneRoot", prop: "HorizontalAlignment", line: 669, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Right", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "HorizontalAlignment", line: 672, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Left", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HCPaneBorder", prop: "Visibility", line: 675, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LightDismissLayer", prop: "Visibility", line: 678, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "Visible", key_spline: "" }] },
            ] },
        ] },
        Group { name: "OverlayVisibilityStates", states: &[
            State { name: "OverlayNotVisible", line: 685, setters: &[], anims: &[
            ] },
            State { name: "OverlayVisible", line: 686, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LightDismissLayer", prop: "Fill", line: 688, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0:0:0", value: "{ThemeResource SplitViewLightDismissOverlayBackground}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `NavigationBackButtonNormalStyle` — controls/dev/NavigationView/NavigationBackButton.xaml:6
pub static STYLE_NAV_BACK_BUTTON: StyleDef = StyleDef {
    key: "NavigationBackButtonNormalStyle", file: "controls/dev/NavigationView/NavigationBackButton.xaml", line: 6, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource NavigationViewBackButtonBackground}", line: 7 }, Setter { prop: "Foreground", value: "{ThemeResource NavigationViewItemForeground}", line: 8 }, Setter { prop: "FontFamily", value: "{ThemeResource SymbolThemeFontFamily}", line: 9 }, Setter { prop: "FontSize", value: "16", line: 10 }, Setter { prop: "Height", value: "{ThemeResource NavigationBackButtonHeight}", line: 11 }, Setter { prop: "Width", value: "{ThemeResource NavigationBackButtonWidth}", line: 12 }, Setter { prop: "HorizontalContentAlignment", value: "Center", line: 13 }, Setter { prop: "VerticalContentAlignment", value: "Center", line: 14 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 15 }, Setter { prop: "Content", value: "\u{e72b}", line: 16 }, Setter { prop: "Margin", value: "4,2", line: 17 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 18 }, Setter { prop: "Template", value: "<element>", line: 19 }],
    named: &[
        Named { name: "RootGrid", tag: "Grid", line: 22, attrs: &[("Background", "{TemplateBinding Background}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "Content", tag: "controls:AnimatedIcon", line: 61, attrs: &[("Height", "16"), ("Width", "16"), ("local:AnimatedIcon.State", "Normal"), ("MirroredWhenRightToLeft", "True"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("xmlns:local", "using:Microsoft.UI.Xaml.Controls"), ("FallbackIconSource", "controls:FontIconSource:FontSize={Binding RelativeSource={RelativeSource TemplatedParent}, Path=FontSize};FontFamily={Binding RelativeSource={RelativeSource TemplatedParent}, Path=FontFamily};Glyph={Binding RelativeSource={RelativeSource TemplatedParent}, Path=Content};MirroredWhenRightToLeft=True")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 25, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 26, setters: &[("Content.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 28, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource NavigationViewButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Content", prop: "Foreground", line: 31, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource NavigationViewButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 39, setters: &[("Content.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 41, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource NavigationViewButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Content", prop: "Foreground", line: 44, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource NavigationViewButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 52, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Content", prop: "Foreground", line: 54, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource NavigationViewButtonForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `NavigationViewTitleHeaderContentControlTextStyle` — controls/dev/NavigationView/NavigationView_themeresources.xaml:1086
pub static STYLE_NAV_HEADER: StyleDef = StyleDef {
    key: "NavigationViewTitleHeaderContentControlTextStyle", file: "controls/dev/NavigationView/NavigationView_themeresources.xaml", line: 1086, based_on: None,
    setters: &[Setter { prop: "FontWeight", value: "SemiBold", line: 1087 }, Setter { prop: "FontSize", value: "28", line: 1088 }, Setter { prop: "FontFamily", value: "XamlAutoFontFamily", line: 1089 }, Setter { prop: "Margin", value: "{ThemeResource NavigationViewHeaderMargin}", line: 1090 }, Setter { prop: "VerticalAlignment", value: "Stretch", line: 1091 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `DefaultHyperlinkButtonStyle` — controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml:51
pub static STYLE_HYPERLINK_BUTTON: StyleDef = StyleDef {
    key: "DefaultHyperlinkButtonStyle", file: "controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml", line: 51, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource HyperlinkButtonBackground}", line: 52 }, Setter { prop: "BackgroundSizing", value: "OuterBorderEdge", line: 53 }, Setter { prop: "Foreground", value: "{ThemeResource HyperlinkButtonForeground}", line: 54 }, Setter { prop: "BorderBrush", value: "{ThemeResource HyperlinkButtonBorderBrush}", line: 55 }, Setter { prop: "BorderThickness", value: "{ThemeResource HyperlinkButtonBorderThemeThickness}", line: 56 }, Setter { prop: "Padding", value: "{ThemeResource ButtonPadding}", line: 57 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 58 }, Setter { prop: "VerticalAlignment", value: "Center", line: 59 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 60 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 61 }, Setter { prop: "UseSystemFocusVisuals", value: "True", line: 62 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 63 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 64 }, Setter { prop: "Template", value: "<element>", line: 65 }],
    named: &[
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 68, attrs: &[("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Padding", "{TemplateBinding Padding}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 74, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 75, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 77, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 80, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 83, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBorderBrushPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 88, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 90, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 93, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 96, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBorderBrushPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 101, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 103, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 106, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 109, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource HyperlinkButtonBorderBrushDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultScrollBarStyle` — controls/dev/CommonStyles/ScrollBar_themeresources.xaml:200
pub static STYLE_SCROLLBAR: StyleDef = StyleDef {
    key: "DefaultScrollBarStyle", file: "controls/dev/CommonStyles/ScrollBar_themeresources.xaml", line: 200, based_on: None,
    setters: &[Setter { prop: "MinWidth", value: "{StaticResource ScrollBarSize}", line: 201 }, Setter { prop: "MinHeight", value: "{StaticResource ScrollBarSize}", line: 202 }, Setter { prop: "Background", value: "{ThemeResource ScrollBarBackground}", line: 203 }, Setter { prop: "Foreground", value: "{ThemeResource ScrollBarForeground}", line: 204 }, Setter { prop: "BorderBrush", value: "{ThemeResource ScrollBarBorderBrush}", line: 205 }, Setter { prop: "IsTabStop", value: "False", line: 206 }, Setter { prop: "CornerRadius", value: "{ThemeResource ScrollBarCornerRadius}", line: 207 }, Setter { prop: "Template", value: "<element>", line: 208 }],
    named: &[
        Named { name: "Root", tag: "Grid", line: 211, attrs: &[] },
        Named { name: "Root", tag: "Grid", line: 214, attrs: &[("Background", "Transparent")] },
        Named { name: "Root", tag: "Grid", line: 223, attrs: &[("Background", "{ThemeResource ScrollBarButtonBackground}"), ("BorderBrush", "{ThemeResource ScrollBarButtonBorderBrush}"), ("Padding", "{ThemeResource ScrollBarHorizontalIncreaseMargin}")] },
        Named { name: "Arrow", tag: "FontIcon", line: 258, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("Glyph", "\u{edda}"), ("Foreground", "{ThemeResource ScrollBarButtonArrowForeground}"), ("FontSize", "{StaticResource ScrollBarButtonArrowIconFontSize}"), ("MirroredWhenRightToLeft", "True"), ("RenderTransform", "ScaleTransform:x:Name=ScaleTransform;ScaleY=1;ScaleX=1")] },
        Named { name: "ScaleTransform", tag: "ScaleTransform", line: 260, attrs: &[("ScaleY", "1"), ("ScaleX", "1")] },
        Named { name: "Root", tag: "Grid", line: 266, attrs: &[("Background", "{ThemeResource ScrollBarButtonBackground}"), ("BorderBrush", "{ThemeResource ScrollBarButtonBorderBrush}"), ("Padding", "{ThemeResource ScrollBarHorizontalDecreaseMargin}")] },
        Named { name: "Arrow", tag: "FontIcon", line: 301, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("Glyph", "\u{edd9}"), ("Foreground", "{ThemeResource ScrollBarButtonArrowForeground}"), ("FontSize", "{StaticResource ScrollBarButtonArrowIconFontSize}"), ("MirroredWhenRightToLeft", "True"), ("RenderTransform", "ScaleTransform:x:Name=ScaleTransform;ScaleY=1;ScaleX=1")] },
        Named { name: "ScaleTransform", tag: "ScaleTransform", line: 303, attrs: &[("ScaleY", "1"), ("ScaleX", "1")] },
        Named { name: "Root", tag: "Grid", line: 309, attrs: &[("Background", "{ThemeResource ScrollBarButtonBackground}"), ("BorderBrush", "{ThemeResource ScrollBarButtonBorderBrush}"), ("Padding", "{ThemeResource ScrollBarVerticalIncreaseMargin}")] },
        Named { name: "Arrow", tag: "FontIcon", line: 344, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("Glyph", "\u{eddc}"), ("Foreground", "{ThemeResource ScrollBarButtonArrowForeground}"), ("FontSize", "{StaticResource ScrollBarButtonArrowIconFontSize}"), ("RenderTransform", "ScaleTransform:x:Name=ScaleTransform;ScaleY=1;ScaleX=1")] },
        Named { name: "ScaleTransform", tag: "ScaleTransform", line: 346, attrs: &[("ScaleY", "1"), ("ScaleX", "1")] },
        Named { name: "Root", tag: "Grid", line: 352, attrs: &[("Background", "{ThemeResource ScrollBarButtonBackground}"), ("BorderBrush", "{ThemeResource ScrollBarButtonBorderBrush}"), ("Padding", "{ThemeResource ScrollBarVerticalDecreaseMargin}")] },
        Named { name: "Arrow", tag: "FontIcon", line: 387, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("Glyph", "\u{eddb}"), ("Foreground", "{ThemeResource ScrollBarButtonArrowForeground}"), ("FontSize", "{StaticResource ScrollBarButtonArrowIconFontSize}"), ("RenderTransform", "ScaleTransform:x:Name=ScaleTransform;ScaleY=1;ScaleX=1")] },
        Named { name: "ScaleTransform", tag: "ScaleTransform", line: 389, attrs: &[("ScaleY", "1"), ("ScaleX", "1")] },
        Named { name: "ThumbVisual", tag: "Rectangle", line: 395, attrs: &[("Fill", "{TemplateBinding Background}"), ("Stroke", "{TemplateBinding BorderBrush}"), ("StrokeThickness", "{ThemeResource ScrollBarThumbStrokeThickness}"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "ThumbVisual", tag: "Rectangle", line: 412, attrs: &[("Fill", "{TemplateBinding Background}"), ("Stroke", "{TemplateBinding BorderBrush}"), ("StrokeThickness", "{ThemeResource ScrollBarThumbStrokeThickness}"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "HorizontalRoot", tag: "Grid", line: 672, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("IsHitTestVisible", "False"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "HorizontalTrackRect", tag: "Rectangle", line: 680, attrs: &[("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter2x}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter2x}}"), ("Opacity", "0"), ("Grid.ColumnSpan", "5"), ("Margin", "0"), ("StrokeThickness", "{ThemeResource ScrollBarTrackBorderThemeThickness}"), ("Fill", "{ThemeResource ScrollBarTrackFill}"), ("Stroke", "{ThemeResource ScrollBarTrackStroke}")] },
        Named { name: "HorizontalSmallDecrease", tag: "RepeatButton", line: 681, attrs: &[("Grid.Column", "0"), ("Opacity", "0"), ("MinHeight", "{StaticResource ScrollBarSize}"), ("IsTabStop", "False"), ("Interval", "50"), ("Padding", "{ThemeResource ScrollBarHorizontalDecreaseMargin}"), ("Template", "{StaticResource HorizontalDecrementTemplate}"), ("Width", "{StaticResource ScrollBarSize}"), ("AllowFocusOnInteraction", "False"), ("VerticalAlignment", "Center")] },
        Named { name: "HorizontalLargeDecrease", tag: "RepeatButton", line: 682, attrs: &[("Opacity", "0"), ("Grid.Column", "1"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("IsTabStop", "False"), ("Interval", "50"), ("Template", "{StaticResource RepeatButtonTemplate}"), ("Width", "0"), ("AllowFocusOnInteraction", "False")] },
        Named { name: "HorizontalThumb", tag: "Thumb", line: 683, attrs: &[("Opacity", "0"), ("Grid.Column", "2"), ("Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("BorderBrush", "{ThemeResource ScrollBarThumbBorderBrush}"), ("Template", "{StaticResource HorizontalThumbTemplate}"), ("Height", "{ThemeResource ScrollBarHorizontalThumbMinHeight}"), ("MinWidth", "{StaticResource ScrollBarHorizontalThumbMinWidth}"), ("AutomationProperties.AccessibilityView", "Raw"), ("RenderTransformOrigin", "0.5,1"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("RenderTransform", "TranslateTransform:x:Name=HorizontalThumbTransform;Y={StaticResource ScrollBarThumbOffset}")] },
        Named { name: "HorizontalThumbTransform", tag: "TranslateTransform", line: 685, attrs: &[("Y", "{StaticResource ScrollBarThumbOffset}")] },
        Named { name: "HorizontalLargeIncrease", tag: "RepeatButton", line: 688, attrs: &[("Opacity", "0"), ("Grid.Column", "3"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("IsTabStop", "False"), ("Interval", "50"), ("AllowFocusOnInteraction", "False"), ("Template", "{StaticResource RepeatButtonTemplate}")] },
        Named { name: "HorizontalSmallIncrease", tag: "RepeatButton", line: 689, attrs: &[("Grid.Column", "4"), ("Opacity", "0"), ("MinHeight", "{StaticResource ScrollBarSize}"), ("IsTabStop", "False"), ("Interval", "50"), ("Padding", "{ThemeResource ScrollBarHorizontalIncreaseMargin}"), ("Template", "{StaticResource HorizontalIncrementTemplate}"), ("Width", "{StaticResource ScrollBarSize}"), ("AllowFocusOnInteraction", "False"), ("VerticalAlignment", "Center")] },
        Named { name: "HorizontalPanningRoot", tag: "Grid", line: 691, attrs: &[("MinWidth", "24"), ("Visibility", "Collapsed"), ("Opacity", "0"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "HorizontalPanningThumb", tag: "Border", line: 692, attrs: &[("VerticalAlignment", "Bottom"), ("HorizontalAlignment", "Left"), ("Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("BorderThickness", "0"), ("Height", "2"), ("MinWidth", "32"), ("Margin", "0,2,0,2")] },
        Named { name: "VerticalRoot", tag: "Grid", line: 694, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("IsHitTestVisible", "False")] },
        Named { name: "VerticalTrackRect", tag: "Rectangle", line: 702, attrs: &[("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter2x}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter2x}}"), ("Opacity", "0"), ("Grid.RowSpan", "5"), ("Margin", "0"), ("StrokeThickness", "{ThemeResource ScrollBarTrackBorderThemeThickness}"), ("Fill", "{ThemeResource ScrollBarTrackFill}"), ("Stroke", "{ThemeResource ScrollBarTrackStroke}")] },
        Named { name: "VerticalSmallDecrease", tag: "RepeatButton", line: 703, attrs: &[("Grid.Row", "0"), ("Opacity", "0"), ("Height", "{StaticResource ScrollBarSize}"), ("MinWidth", "{StaticResource ScrollBarSize}"), ("IsTabStop", "False"), ("Interval", "50"), ("Padding", "{ThemeResource ScrollBarVerticalDecreaseMargin}"), ("Template", "{StaticResource VerticalDecrementTemplate}"), ("HorizontalAlignment", "Center")] },
        Named { name: "VerticalLargeDecrease", tag: "RepeatButton", line: 704, attrs: &[("Opacity", "0"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("Height", "0"), ("IsTabStop", "False"), ("Interval", "50"), ("Grid.Row", "1"), ("AllowFocusOnInteraction", "False"), ("Template", "{StaticResource RepeatButtonTemplate}")] },
        Named { name: "VerticalThumb", tag: "Thumb", line: 705, attrs: &[("Opacity", "0"), ("Grid.Row", "2"), ("Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("BorderBrush", "{ThemeResource ScrollBarThumbBorderBrush}"), ("Template", "{StaticResource VerticalThumbTemplate}"), ("Width", "{ThemeResource ScrollBarVerticalThumbMinWidth}"), ("MinHeight", "{StaticResource ScrollBarVerticalThumbMinHeight}"), ("AutomationProperties.AccessibilityView", "Raw"), ("RenderTransformOrigin", "1,0.5"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("RenderTransform", "TranslateTransform:x:Name=VerticalThumbTransform;X={StaticResource ScrollBarThumbOffset}")] },
        Named { name: "VerticalThumbTransform", tag: "TranslateTransform", line: 707, attrs: &[("X", "{StaticResource ScrollBarThumbOffset}")] },
        Named { name: "VerticalLargeIncrease", tag: "RepeatButton", line: 710, attrs: &[("Opacity", "0"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("IsTabStop", "False"), ("Interval", "50"), ("Grid.Row", "3"), ("AllowFocusOnInteraction", "False"), ("Template", "{StaticResource RepeatButtonTemplate}")] },
        Named { name: "VerticalSmallIncrease", tag: "RepeatButton", line: 711, attrs: &[("Grid.Row", "4"), ("Opacity", "0"), ("Height", "{StaticResource ScrollBarSize}"), ("MinWidth", "{StaticResource ScrollBarSize}"), ("IsTabStop", "False"), ("Interval", "50"), ("Padding", "{ThemeResource ScrollBarVerticalIncreaseMargin}"), ("Template", "{StaticResource VerticalIncrementTemplate}"), ("HorizontalAlignment", "Center")] },
        Named { name: "VerticalPanningRoot", tag: "Grid", line: 713, attrs: &[("MinHeight", "24"), ("Visibility", "Collapsed"), ("Opacity", "0"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "VerticalPanningThumb", tag: "Border", line: 714, attrs: &[("VerticalAlignment", "Top"), ("HorizontalAlignment", "Right"), ("Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("BorderThickness", "0"), ("Width", "2"), ("MinHeight", "32"), ("Margin", "2,0,2,0")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 217, setters: &[], anims: &[
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 226, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 227, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 229, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 234, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 236, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleX)", line: 239, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleY)", line: 243, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 249, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 251, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 269, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 270, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 272, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 277, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 279, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleX)", line: 282, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleY)", line: 286, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 292, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 294, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 312, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 313, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 315, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 320, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 322, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleX)", line: 325, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleY)", line: 329, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 335, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 337, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 355, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 356, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 358, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 363, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 365, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundPressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleX)", line: 368, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "Arrow", prop: "(UIElement.RenderTransform).(ScaleTransform.ScaleY)", line: 372, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.016", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:30", value: "{ThemeResource ScrollBarButtonArrowScalePressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 378, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Arrow", prop: "Foreground", line: 380, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ScrollBarButtonArrowForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 398, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 399, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ThumbVisual", prop: "Fill", line: 401, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarColorChangeDuration}", value: "{ThemeResource ScrollBarThumbFillDisabled}", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "ThumbVisual", prop: "Opacity", line: 404, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 415, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 416, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ThumbVisual", prop: "Fill", line: 418, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarColorChangeDuration}", value: "{ThemeResource ScrollBarThumbFillDisabled}", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "ThumbVisual", prop: "Opacity", line: 421, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 431, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 432, setters: &[("Root.Background", "{ThemeResource ScrollBarBackgroundDisabled}"), ("Root.BorderBrush", "{ThemeResource ScrollBarBorderBrushDisabled}"), ("Root.Opacity", "0.5"), ("HorizontalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokeDisabled}"), ("VerticalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokeDisabled}"), ("HorizontalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillDisabled}"), ("VerticalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillDisabled}"), ("HorizontalPanningThumb.Background", "{ThemeResource ScrollBarPanningThumbBackgroundDisabled}"), ("VerticalPanningThumb.Background", "{ThemeResource ScrollBarPanningThumbBackgroundDisabled}")], anims: &[
            ] },
        ] },
        Group { name: "ScrollingIndicatorStates", states: &[
            State { name: "TouchIndicator", line: 447, setters: &[("HorizontalRoot.Visibility", "Collapsed"), ("VerticalRoot.Visibility", "Collapsed"), ("HorizontalPanningRoot.Opacity", "1"), ("VerticalPanningRoot.Opacity", "1")], anims: &[
            ] },
            State { name: "MouseIndicator", line: 455, setters: &[("HorizontalPanningRoot.Visibility", "Collapsed"), ("VerticalPanningRoot.Visibility", "Collapsed"), ("HorizontalRoot.IsHitTestVisible", "True"), ("VerticalRoot.IsHitTestVisible", "True"), ("HorizontalThumb.Opacity", "1"), ("VerticalThumb.Opacity", "1")], anims: &[
            ] },
            State { name: "NoIndicator", line: 465, setters: &[("HorizontalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("VerticalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}")], anims: &[
                Anim { kind: "DoubleAnimation", target: "VerticalSmallIncrease", prop: "Opacity", line: 471, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeIncrease", prop: "Opacity", line: 472, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeDecrease", prop: "Opacity", line: 473, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalThumb", prop: "Opacity", line: 474, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalSmallDecrease", prop: "Opacity", line: 475, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalTrackRect", prop: "Opacity", line: 476, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallIncrease", prop: "Opacity", line: 477, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeIncrease", prop: "Opacity", line: 478, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeDecrease", prop: "Opacity", line: 479, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalThumb", prop: "Opacity", line: 480, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallDecrease", prop: "Opacity", line: 481, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalTrackRect", prop: "Opacity", line: 482, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Width", line: 483, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "{StaticResource ScrollBarVerticalThumbMinWidth}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumbTransform", prop: "X", line: 486, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "{StaticResource ScrollBarThumbOffset}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Height", line: 489, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "{StaticResource ScrollBarHorizontalThumbMinHeight}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumbTransform", prop: "Y", line: 492, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "{StaticResource ScrollBarThumbOffset}", key_spline: "0,0,0,1" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalRoot", prop: "Visibility", line: 495, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalRoot", prop: "Visibility", line: 502, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalPanningRoot", prop: "Opacity", line: 509, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalPanningRoot", prop: "Opacity", line: 510, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalPanningRoot", prop: "Visibility", line: 511, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalPanningRoot", prop: "Visibility", line: 518, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "{StaticResource ScrollBarContractDuration}", value: "", key_spline: "" }] },
            ] },
        ] },
        Group { name: "ConsciousStates", states: &[
            State { name: "Collapsed", line: 557, setters: &[("HorizontalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("VerticalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}")], anims: &[
            ] },
            State { name: "Expanded", line: 563, setters: &[("Root.Background", "{ThemeResource ScrollBarBackgroundPointerOver}"), ("Root.BorderBrush", "{ThemeResource ScrollBarBorderBrushPointerOver}"), ("HorizontalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokePointerOver}"), ("VerticalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokePointerOver}"), ("HorizontalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillPointerOver}"), ("VerticalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillPointerOver}"), ("HorizontalThumb.Background", "{ThemeResource ScrollBarThumbBackground}"), ("VerticalThumb.Background", "{ThemeResource ScrollBarThumbBackground}")], anims: &[
                Anim { kind: "DoubleAnimation", target: "VerticalSmallIncrease", prop: "Opacity", line: 575, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeIncrease", prop: "Opacity", line: 576, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeDecrease", prop: "Opacity", line: 577, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalSmallDecrease", prop: "Opacity", line: 578, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalTrackRect", prop: "Opacity", line: 579, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallIncrease", prop: "Opacity", line: 580, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeIncrease", prop: "Opacity", line: 581, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeDecrease", prop: "Opacity", line: 582, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallDecrease", prop: "Opacity", line: 583, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalTrackRect", prop: "Opacity", line: 584, frames: &[Frame { kind: "To", key_time: "{StaticResource ScrollBarOpacityChangeDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Width", line: 586, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarExpandDuration}", value: "{StaticResource ScrollBarSize}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumbTransform", prop: "X", line: 589, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarExpandDuration}", value: "0", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Height", line: 592, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarExpandDuration}", value: "{StaticResource ScrollBarSize}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumbTransform", prop: "Y", line: 595, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ScrollBarExpandDuration}", value: "0", key_spline: "0,0,0,1" }] },
            ] },
            State { name: "ExpandedWithoutAnimation", line: 600, setters: &[("Root.Background", "{ThemeResource ScrollBarBackgroundPointerOver}"), ("Root.BorderBrush", "{ThemeResource ScrollBarBorderBrushPointerOver}"), ("HorizontalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokePointerOver}"), ("VerticalTrackRect.Stroke", "{ThemeResource ScrollBarTrackStrokePointerOver}"), ("HorizontalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillPointerOver}"), ("VerticalTrackRect.Fill", "{ThemeResource ScrollBarTrackFillPointerOver}"), ("HorizontalThumb.Background", "{ThemeResource ScrollBarThumbBackground}"), ("VerticalThumb.Background", "{ThemeResource ScrollBarThumbBackground}")], anims: &[
                Anim { kind: "DoubleAnimation", target: "VerticalSmallIncrease", prop: "Opacity", line: 614, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeIncrease", prop: "Opacity", line: 615, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeDecrease", prop: "Opacity", line: 616, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalSmallDecrease", prop: "Opacity", line: 617, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalTrackRect", prop: "Opacity", line: 618, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallIncrease", prop: "Opacity", line: 619, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeIncrease", prop: "Opacity", line: 620, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeDecrease", prop: "Opacity", line: 621, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallDecrease", prop: "Opacity", line: 622, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalTrackRect", prop: "Opacity", line: 623, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Width", line: 624, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarSize}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumbTransform", prop: "X", line: 627, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "0", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Height", line: 630, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarSize}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumbTransform", prop: "Y", line: 633, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "0", key_spline: "0,0,0,1" }] },
            ] },
            State { name: "CollapsedWithoutAnimation", line: 638, setters: &[("HorizontalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}"), ("VerticalThumb.Background", "{ThemeResource ScrollBarPanningThumbBackground}")], anims: &[
                Anim { kind: "DoubleAnimation", target: "VerticalSmallIncrease", prop: "Opacity", line: 646, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeIncrease", prop: "Opacity", line: 647, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalLargeDecrease", prop: "Opacity", line: 648, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalSmallDecrease", prop: "Opacity", line: 649, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "VerticalTrackRect", prop: "Opacity", line: 650, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallIncrease", prop: "Opacity", line: 651, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeIncrease", prop: "Opacity", line: 652, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalLargeDecrease", prop: "Opacity", line: 653, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalSmallDecrease", prop: "Opacity", line: 654, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "HorizontalTrackRect", prop: "Opacity", line: 655, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Width", line: 656, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarVerticalThumbMinWidth}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "VerticalThumbTransform", prop: "X", line: 659, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarThumbOffset}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Height", line: 662, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarHorizontalThumbMinHeight}", key_spline: "0,0,0,1" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "HorizontalThumbTransform", prop: "Y", line: 665, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0", value: "{StaticResource ScrollBarThumbOffset}", key_spline: "0,0,0,1" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultScrollViewerStyle` — controls/dev/CommonStyles/ScrollViewer_themeresources.xaml:22
pub static STYLE_SCROLLVIEWER: StyleDef = StyleDef {
    key: "DefaultScrollViewerStyle", file: "controls/dev/CommonStyles/ScrollViewer_themeresources.xaml", line: 22, based_on: None,
    setters: &[Setter { prop: "HorizontalScrollMode", value: "Auto", line: 23 }, Setter { prop: "VerticalScrollMode", value: "Auto", line: 24 }, Setter { prop: "IsHorizontalRailEnabled", value: "True", line: 25 }, Setter { prop: "IsVerticalRailEnabled", value: "True", line: 26 }, Setter { prop: "IsTabStop", value: "False", line: 27 }, Setter { prop: "ZoomMode", value: "Disabled", line: 28 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 29 }, Setter { prop: "VerticalContentAlignment", value: "Top", line: 30 }, Setter { prop: "VerticalScrollBarVisibility", value: "Visible", line: 31 }, Setter { prop: "Padding", value: "0", line: 32 }, Setter { prop: "BorderThickness", value: "0", line: 33 }, Setter { prop: "BorderBrush", value: "Transparent", line: 34 }, Setter { prop: "Background", value: "Transparent", line: 35 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 36 }, Setter { prop: "Template", value: "<element>", line: 37 }],
    named: &[
        Named { name: "Root", tag: "Border", line: 40, attrs: &[("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "ScrollContentPresenter", tag: "ScrollContentPresenter", line: 208, attrs: &[("Grid.RowSpan", "2"), ("Grid.ColumnSpan", "2"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Margin", "{TemplateBinding Padding}")] },
        Named { name: "VerticalScrollBar", tag: "ScrollBar", line: 211, attrs: &[("IsTabStop", "False"), ("Maximum", "{TemplateBinding ScrollableHeight}"), ("Orientation", "Vertical"), ("Value", "{TemplateBinding VerticalOffset}"), ("ViewportSize", "{TemplateBinding ViewportHeight}"), ("HorizontalAlignment", "Right")] },
        Named { name: "HorizontalScrollBar", tag: "ScrollBar", line: 214, attrs: &[("IsTabStop", "False"), ("Maximum", "{TemplateBinding ScrollableWidth}"), ("Orientation", "Horizontal"), ("Value", "{TemplateBinding HorizontalOffset}"), ("ViewportSize", "{TemplateBinding ViewportWidth}")] },
        Named { name: "ScrollBarSeparator", tag: "Border", line: 216, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Opacity", "0"), ("Background", "{ThemeResource ScrollViewerScrollBarSeparatorBackground}")] },
    ],
    groups: &[
        Group { name: "ScrollingIndicatorStates", states: &[
            State { name: "NoIndicator", line: 117, setters: &[], anims: &[
            ] },
            State { name: "TouchIndicator", line: 118, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalScrollBar", prop: "IndicatorMode", line: 120, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalScrollBar", prop: "IndicatorMode", line: 127, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
            State { name: "MouseIndicator", line: 136, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalScrollBar", prop: "IndicatorMode", line: 138, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalScrollBar", prop: "IndicatorMode", line: 145, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
            State { name: "MouseIndicatorFull", line: 154, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalScrollBar", prop: "IndicatorMode", line: 156, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalScrollBar", prop: "IndicatorMode", line: 163, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
        ] },
        Group { name: "ScrollBarSeparatorStates", states: &[
            State { name: "ScrollBarSeparatorCollapsed", line: 181, setters: &[], anims: &[
            ] },
            State { name: "ScrollBarSeparatorExpanded", line: 182, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ScrollBarSeparator", prop: "Opacity", line: 184, frames: &[Frame { kind: "To", key_time: "{ThemeResource ScrollViewerSeparatorExpandDuration}", value: "1", key_spline: "" }] },
            ] },
            State { name: "ScrollBarSeparatorExpandedWithoutAnimation", line: 187, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ScrollBarSeparator", prop: "Opacity", line: 189, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
            ] },
            State { name: "ScrollBarSeparatorCollapsedWithoutAnimation", line: 192, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ScrollBarSeparator", prop: "Opacity", line: 194, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `@controls:ProgressRing` — controls/dev/ProgressRing/ProgressRing.xaml:3
pub static STYLE_PROGRESS_RING: StyleDef = StyleDef {
    key: "@controls:ProgressRing", file: "controls/dev/ProgressRing/ProgressRing.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ProgressRingForegroundThemeBrush}", line: 4 }, Setter { prop: "Background", value: "{ThemeResource ProgressRingBackgroundThemeBrush}", line: 5 }, Setter { prop: "IsHitTestVisible", value: "False", line: 6 }, Setter { prop: "HorizontalAlignment", value: "Center", line: 7 }, Setter { prop: "VerticalAlignment", value: "Center", line: 8 }, Setter { prop: "MinHeight", value: "16", line: 9 }, Setter { prop: "MinWidth", value: "16", line: 10 }, Setter { prop: "IsTabStop", value: "False", line: 11 }, Setter { prop: "Width", value: "32", line: 12 }, Setter { prop: "Height", value: "32", line: 13 }, Setter { prop: "Maximum", value: "100", line: 14 }, Setter { prop: "Template", value: "<element>", line: 15 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 18, attrs: &[("Background", "Transparent")] },
        Named { name: "LottiePlayer", tag: "controls:AnimatedVisualPlayer", line: 32, attrs: &[("AutoPlay", "false"), ("Stretch", "fill"), ("Opacity", "1")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Inactive", line: 21, setters: &[("LayoutRoot.Opacity", "0"), ("LottiePlayer.(AutomationProperties.AccessibilityView)", "Raw")], anims: &[
            ] },
            State { name: "DeterminateActive", line: 27, setters: &[], anims: &[
            ] },
            State { name: "Active", line: 28, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// 模板内局部资源（controls/dev/InfoBar/InfoBar.xaml 中元素的 <X.Resources> 主题字典别名），按 (元素, 主题字典, 键) 查找
pub static LOCALRES_INFOBAR: &[LocalRes] = &[
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBackground", value: "{StaticResource AppBarButtonBackground}", line: 132 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBackgroundPointerOver", value: "{StaticResource AppBarButtonBackgroundPointerOver}", line: 133 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBackgroundPressed", value: "{StaticResource AppBarButtonBackgroundPressed}", line: 134 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBackgroundDisabled", value: "{StaticResource AppBarButtonBackgroundDisabled}", line: 135 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonForeground", value: "{StaticResource AppBarButtonForeground}", line: 136 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonForegroundPointerOver", value: "{StaticResource AppBarButtonForegroundPointerOver}", line: 137 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonForegroundPressed", value: "{StaticResource AppBarButtonForegroundPressed}", line: 138 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonForegroundDisabled", value: "{StaticResource AppBarButtonForegroundDisabled}", line: 139 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBorderBrush", value: "{StaticResource AppBarButtonBorderBrush}", line: 140 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBorderBrushPointerOver", value: "{StaticResource AppBarButtonBorderBrushPointerOver}", line: 141 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBorderBrushPressed", value: "{StaticResource AppBarButtonBorderBrushPressed}", line: 142 },
    LocalRes { owner: "CloseButton", theme: "Default", key: "ButtonBorderBrushDisabled", value: "{StaticResource AppBarButtonBorderBrushDisabled}", line: 143 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBackground", value: "{StaticResource AppBarButtonBackground}", line: 146 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBackgroundPointerOver", value: "{StaticResource AppBarButtonBackgroundPointerOver}", line: 147 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBackgroundPressed", value: "{StaticResource AppBarButtonBackgroundPressed}", line: 148 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBackgroundDisabled", value: "{StaticResource AppBarButtonBackgroundDisabled}", line: 149 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonForeground", value: "{StaticResource AppBarButtonForeground}", line: 150 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonForegroundPointerOver", value: "{StaticResource AppBarButtonForegroundPointerOver}", line: 151 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonForegroundPressed", value: "{StaticResource AppBarButtonForegroundPressed}", line: 152 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonForegroundDisabled", value: "{StaticResource AppBarButtonForegroundDisabled}", line: 153 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBorderBrush", value: "{StaticResource AppBarButtonBorderBrush}", line: 154 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBorderBrushPointerOver", value: "{StaticResource AppBarButtonBorderBrushPointerOver}", line: 155 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBorderBrushPressed", value: "{StaticResource AppBarButtonBorderBrushPressed}", line: 156 },
    LocalRes { owner: "CloseButton", theme: "HighContrast", key: "ButtonBorderBrushDisabled", value: "{StaticResource AppBarButtonBorderBrushDisabled}", line: 157 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBackground", value: "{StaticResource AppBarButtonBackground}", line: 160 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBackgroundPointerOver", value: "{StaticResource AppBarButtonBackgroundPointerOver}", line: 161 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBackgroundPressed", value: "{StaticResource AppBarButtonBackgroundPressed}", line: 162 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBackgroundDisabled", value: "{StaticResource AppBarButtonBackgroundDisabled}", line: 163 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonForeground", value: "{StaticResource AppBarButtonForeground}", line: 164 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonForegroundPointerOver", value: "{StaticResource AppBarButtonForegroundPointerOver}", line: 165 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonForegroundPressed", value: "{StaticResource AppBarButtonForegroundPressed}", line: 166 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonForegroundDisabled", value: "{StaticResource AppBarButtonForegroundDisabled}", line: 167 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBorderBrush", value: "{StaticResource AppBarButtonBorderBrush}", line: 168 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBorderBrushPointerOver", value: "{StaticResource AppBarButtonBorderBrushPointerOver}", line: 169 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBorderBrushPressed", value: "{StaticResource AppBarButtonBorderBrushPressed}", line: 170 },
    LocalRes { owner: "CloseButton", theme: "Light", key: "ButtonBorderBrushDisabled", value: "{StaticResource AppBarButtonBorderBrushDisabled}", line: 171 },
];
/// Style `@controls:InfoBar` — controls/dev/InfoBar/InfoBar.xaml:3
pub static STYLE_INFOBAR: StyleDef = StyleDef {
    key: "@controls:InfoBar", file: "controls/dev/InfoBar/InfoBar.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "IsTabStop", value: "False", line: 4 }, Setter { prop: "CloseButtonStyle", value: "{StaticResource InfoBarCloseButtonStyle}", line: 5 }, Setter { prop: "Background", value: "Transparent", line: 6 }, Setter { prop: "BorderBrush", value: "{ThemeResource InfoBarBorderBrush}", line: 7 }, Setter { prop: "BorderThickness", value: "{ThemeResource InfoBarBorderThickness}", line: 8 }, Setter { prop: "AutomationProperties.LandmarkType", value: "Custom", line: 9 }, Setter { prop: "AutomationProperties.IsDialog", value: "True", line: 10 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 11 }, Setter { prop: "Template", value: "<element>", line: 12 }],
    named: &[
        Named { name: "ContentRoot", tag: "Border", line: 15, attrs: &[("VerticalAlignment", "Top"), ("Background", "{ThemeResource InfoBarInformationalSeverityBackgroundBrush}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "StandardIconArea", tag: "Grid", line: 107, attrs: &[("Visibility", "Collapsed")] },
        Named { name: "IconBackground", tag: "TextBlock", line: 108, attrs: &[("Grid.Column", "0"), ("VerticalAlignment", "Top"), ("Margin", "{StaticResource InfoBarIconMargin}"), ("FontSize", "{StaticResource InfoBarIconFontSize}"), ("Text", "{StaticResource InfoBarIconBackgroundGlyph}"), ("Foreground", "{ThemeResource InfoBarInformationalSeverityIconBackground}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "StandardIcon", tag: "TextBlock", line: 109, attrs: &[("Grid.Column", "0"), ("VerticalAlignment", "Top"), ("Margin", "{StaticResource InfoBarIconMargin}"), ("FontSize", "{StaticResource InfoBarIconFontSize}"), ("Text", "{StaticResource InfoBarInformationalIconGlyph}"), ("Foreground", "{ThemeResource InfoBarInformationalSeverityIconForeground}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}")] },
        Named { name: "UserIconBox", tag: "Viewbox", line: 111, attrs: &[("Grid.Column", "0"), ("Visibility", "Collapsed"), ("VerticalAlignment", "Top"), ("MaxWidth", "{ThemeResource InfoBarIconFontSize}"), ("MaxHeight", "{ThemeResource InfoBarIconFontSize}"), ("Margin", "{ThemeResource InfoBarIconMargin}"), ("Child", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.IconElement}")] },
        Named { name: "Title", tag: "TextBlock", line: 113, attrs: &[("Text", "{TemplateBinding Title}"), ("Foreground", "{ThemeResource InfoBarTitleForeground}"), ("primitives:InfoBarPanel.HorizontalOrientationMargin", "{StaticResource InfoBarTitleHorizontalOrientationMargin}"), ("primitives:InfoBarPanel.VerticalOrientationMargin", "{StaticResource InfoBarTitleVerticalOrientationMargin}"), ("TextWrapping", "WrapWholeWords"), ("FontWeight", "{StaticResource InfoBarTitleFontWeight}"), ("FontSize", "{StaticResource InfoBarTitleFontSize}")] },
        Named { name: "Message", tag: "TextBlock", line: 114, attrs: &[("Text", "{TemplateBinding Message}"), ("Foreground", "{ThemeResource InfoBarMessageForeground}"), ("primitives:InfoBarPanel.HorizontalOrientationMargin", "{StaticResource InfoBarMessageHorizontalOrientationMargin}"), ("primitives:InfoBarPanel.VerticalOrientationMargin", "{StaticResource InfoBarMessageVerticalOrientationMargin}"), ("TextWrapping", "WrapWholeWords"), ("FontWeight", "{StaticResource InfoBarMessageFontWeight}"), ("FontSize", "{StaticResource InfoBarMessageFontSize}")] },
        Named { name: "ContentArea", tag: "ContentPresenter", line: 126, attrs: &[("Grid.Column", "1"), ("Grid.Row", "1"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("VerticalAlignment", "Center")] },
        Named { name: "CloseButton", tag: "Button", line: 127, attrs: &[("Grid.Column", "2"), ("Command", "{TemplateBinding CloseButtonCommand}"), ("CommandParameter", "{TemplateBinding CloseButtonCommandParameter}"), ("Style", "{TemplateBinding CloseButtonStyle}")] },
    ],
    groups: &[
        Group { name: "SeverityLevels", states: &[
            State { name: "Informational", line: 18, setters: &[], anims: &[
            ] },
            State { name: "Error", line: 19, setters: &[("ContentRoot.Background", "{ThemeResource InfoBarErrorSeverityBackgroundBrush}"), ("IconBackground.Foreground", "{ThemeResource InfoBarErrorSeverityIconBackground}"), ("StandardIcon.Text", "{StaticResource InfoBarErrorIconGlyph}"), ("StandardIcon.Foreground", "{ThemeResource InfoBarErrorSeverityIconForeground}")], anims: &[
            ] },
            State { name: "Warning", line: 27, setters: &[("ContentRoot.Background", "{ThemeResource InfoBarWarningSeverityBackgroundBrush}"), ("IconBackground.Foreground", "{ThemeResource InfoBarWarningSeverityIconBackground}"), ("StandardIcon.Text", "{StaticResource InfoBarWarningIconGlyph}"), ("StandardIcon.Foreground", "{ThemeResource InfoBarWarningSeverityIconForeground}")], anims: &[
            ] },
            State { name: "Success", line: 35, setters: &[("ContentRoot.Background", "{ThemeResource InfoBarSuccessSeverityBackgroundBrush}"), ("IconBackground.Foreground", "{ThemeResource InfoBarSuccessSeverityIconBackground}"), ("StandardIcon.Text", "{StaticResource InfoBarSuccessIconGlyph}"), ("StandardIcon.Foreground", "{ThemeResource InfoBarSuccessSeverityIconForeground}")], anims: &[
            ] },
        ] },
        Group { name: "IconStates", states: &[
            State { name: "StandardIconVisible", line: 45, setters: &[("UserIconBox.Visibility", "Collapsed"), ("StandardIconArea.Visibility", "Visible")], anims: &[
            ] },
            State { name: "UserIconVisible", line: 51, setters: &[("UserIconBox.Visibility", "Visible"), ("StandardIconArea.Visibility", "Collapsed")], anims: &[
            ] },
            State { name: "NoIconVisible", line: 57, setters: &[], anims: &[
            ] },
        ] },
        Group { name: "", states: &[
            State { name: "CloseButtonVisible", line: 60, setters: &[], anims: &[
            ] },
            State { name: "CloseButtonCollapsed", line: 61, setters: &[("CloseButton.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "InfoBarVisibility", states: &[
            State { name: "InfoBarVisible", line: 68, setters: &[], anims: &[
            ] },
            State { name: "InfoBarCollapsed", line: 69, setters: &[("ContentRoot.Visibility", "Collapsed")], anims: &[
            ] },
        ] },
        Group { name: "", states: &[
            State { name: "ForegroundNotSet", line: 76, setters: &[], anims: &[
            ] },
            State { name: "ForegroundSet", line: 77, setters: &[("Title.Foreground", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=Foreground}"), ("Message.Foreground", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=Foreground}")], anims: &[
            ] },
        ] },
        Group { name: "", states: &[
            State { name: "BannerContent", line: 85, setters: &[], anims: &[
            ] },
            State { name: "NoBannerContent", line: 86, setters: &[("ContentArea.(Grid.Row)", "0")], anims: &[
            ] },
        ] },
    ],
};
/// Style `InfoBarCloseButtonStyle` — controls/dev/InfoBar/InfoBar_themeresources.xaml:88
pub static STYLE_INFOBAR_CLOSE_BUTTON: StyleDef = StyleDef {
    key: "InfoBarCloseButtonStyle", file: "controls/dev/InfoBar/InfoBar_themeresources.xaml", line: 88, based_on: Some("DefaultButtonStyle"),
    setters: &[Setter { prop: "Width", value: "{StaticResource InfoBarCloseButtonSize}", line: 90 }, Setter { prop: "Height", value: "{StaticResource InfoBarCloseButtonSize}", line: 91 }, Setter { prop: "VerticalAlignment", value: "Top", line: 92 }, Setter { prop: "Margin", value: "5", line: 93 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `DefaultToggleSwitchStyle` — controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml:190
pub static STYLE_TOGGLESWITCH: StyleDef = StyleDef {
    key: "DefaultToggleSwitchStyle", file: "controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml", line: 190, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ToggleSwitchContentForeground}", line: 191 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 192 }, Setter { prop: "VerticalAlignment", value: "Center", line: 193 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 194 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 195 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 196 }, Setter { prop: "ManipulationMode", value: "System,TranslateX", line: 197 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 198 }, Setter { prop: "MinWidth", value: "{StaticResource ToggleSwitchThemeMinWidth}", line: 199 }, Setter { prop: "FocusVisualMargin", value: "-7,-3,-7,-3", line: 200 }, Setter { prop: "CornerRadius", value: "{StaticResource ControlCornerRadius}", line: 201 }, Setter { prop: "Template", value: "<element>", line: 202 }],
    named: &[
        Named { name: "DraggingToOnTransition", tag: "VisualTransition", line: 374, attrs: &[("From", "Dragging"), ("To", "On"), ("GeneratedDuration", "0")] },
        Named { name: "OnToDraggingTransition", tag: "VisualTransition", line: 391, attrs: &[("From", "On"), ("To", "Dragging"), ("GeneratedDuration", "0")] },
        Named { name: "DraggingToOffTransition", tag: "VisualTransition", line: 404, attrs: &[("From", "Dragging"), ("To", "Off"), ("GeneratedDuration", "0")] },
        Named { name: "OnToOffTransition", tag: "VisualTransition", line: 418, attrs: &[("From", "On"), ("To", "Off"), ("GeneratedDuration", "0")] },
        Named { name: "OffToOnTransition", tag: "VisualTransition", line: 423, attrs: &[("From", "Off"), ("To", "On"), ("GeneratedDuration", "0")] },
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 492, attrs: &[("x:DeferLoadStrategy", "Lazy"), ("Grid.Row", "0"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("Foreground", "{ThemeResource ToggleSwitchHeaderForeground}"), ("IsHitTestVisible", "False"), ("Margin", "{ThemeResource ToggleSwitchTopHeaderMargin}"), ("TextWrapping", "Wrap"), ("VerticalAlignment", "Top"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "SwitchAreaGrid", tag: "Grid", line: 504, attrs: &[("Grid.RowSpan", "3"), ("Grid.ColumnSpan", "3"), ("Margin", "0,5"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Control.IsTemplateFocusTarget", "True"), ("Background", "{ThemeResource ToggleSwitchContainerBackground}")] },
        Named { name: "OffContentPresenter", tag: "ContentPresenter", line: 505, attrs: &[("Grid.RowSpan", "3"), ("Grid.Column", "2"), ("Opacity", "0"), ("Foreground", "{TemplateBinding Foreground}"), ("IsHitTestVisible", "False"), ("Content", "{TemplateBinding OffContent}"), ("ContentTemplate", "{TemplateBinding OffContentTemplate}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "OnContentPresenter", tag: "ContentPresenter", line: 506, attrs: &[("Grid.RowSpan", "3"), ("Grid.Column", "2"), ("Opacity", "0"), ("Foreground", "{TemplateBinding Foreground}"), ("IsHitTestVisible", "False"), ("Content", "{TemplateBinding OnContent}"), ("ContentTemplate", "{TemplateBinding OnContentTemplate}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "OuterBorder", tag: "Rectangle", line: 507, attrs: &[("Grid.Row", "1"), ("Height", "20"), ("Width", "40"), ("RadiusX", "10"), ("RadiusY", "10"), ("Fill", "{ThemeResource ToggleSwitchFillOff}"), ("Stroke", "{ThemeResource ToggleSwitchStrokeOff}"), ("StrokeThickness", "{ThemeResource ToggleSwitchOuterBorderStrokeThickness}")] },
        Named { name: "SwitchKnobBounds", tag: "Rectangle", line: 508, attrs: &[("Grid.Row", "1"), ("Height", "20"), ("Width", "40"), ("RadiusX", "10"), ("RadiusY", "10"), ("Fill", "{ThemeResource ToggleSwitchFillOn}"), ("Stroke", "{ThemeResource ToggleSwitchStrokeOn}"), ("StrokeThickness", "{ThemeResource ToggleSwitchOnStrokeThickness}"), ("Opacity", "0")] },
        Named { name: "SwitchKnob", tag: "Grid", line: 509, attrs: &[("Grid.Row", "1"), ("HorizontalAlignment", "Left"), ("Width", "20"), ("Height", "20"), ("RenderTransform", "TranslateTransform:x:Name=KnobTranslateTransform")] },
        Named { name: "SwitchKnobOn", tag: "Border", line: 510, attrs: &[("Background", "{ThemeResource ToggleSwitchKnobFillOn}"), ("BorderBrush", "{ThemeResource ToggleSwitchKnobStrokeOn}"), ("BackgroundSizing", "OuterBorderEdge"), ("Width", "12"), ("Height", "12"), ("CornerRadius", "7"), ("Opacity", "0"), ("HorizontalAlignment", "Center"), ("Margin", "0,0,1,0"), ("RenderTransformOrigin", "0.5, 0.5")] },
        Named { name: "SwitchKnobOff", tag: "Rectangle", line: 515, attrs: &[("Fill", "{ThemeResource ToggleSwitchKnobFillOff}"), ("Width", "12"), ("Height", "12"), ("RadiusX", "7"), ("RadiusY", "7"), ("HorizontalAlignment", "Center"), ("Margin", "-1,0,0,0"), ("RenderTransformOrigin", "0.5, 0.5")] },
        Named { name: "KnobTranslateTransform", tag: "TranslateTransform", line: 521, attrs: &[] },
        Named { name: "SwitchThumb", tag: "Thumb", line: 524, attrs: &[("AutomationProperties.AccessibilityView", "Raw"), ("Grid.RowSpan", "3"), ("Grid.ColumnSpan", "3"), ("Template", "ControlTemplate:TargetType=Thumb")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 208, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterBorder", prop: "Stroke", line: 210, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchStrokeOff}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterBorder", prop: "Fill", line: 213, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchFillOff}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Fill", line: 216, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOff}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Background", line: 219, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOn}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Fill", line: 222, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchFillOn}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Stroke", line: 225, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchStrokeOn}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchAreaGrid", prop: "Background", line: 228, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchContainerBackground}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Width", line: 231, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Height", line: 234, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Width", line: 237, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Height", line: 240, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "PointerOver", line: 245, setters: &[], anims: &[
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Stroke).(SolidColorBrush.Color)", line: 247, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchStrokeOffPointerOver}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 250, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchFillOffPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Fill", line: 253, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOffPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Background", line: 256, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOnPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Fill", line: 259, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchFillOnPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Stroke", line: 262, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchStrokeOnPointerOver}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "SwitchAreaGrid", prop: "(Panel.Background).(SolidColorBrush.Color)", line: 265, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchContainerBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Width", line: 268, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Height", line: 271, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Width", line: 274, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Height", line: 277, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Pressed", line: 282, setters: &[("SwitchKnobOn.HorizontalAlignment", "Right"), ("SwitchKnobOn.Margin", "0,0,3,0"), ("SwitchKnobOff.HorizontalAlignment", "Left"), ("SwitchKnobOff.Margin", "3,0,0,0")], anims: &[
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Stroke).(SolidColorBrush.Color)", line: 290, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchStrokeOffPressed}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 293, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchFillOffPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Fill", line: 296, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchFillOnPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Stroke", line: 299, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchStrokeOnPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Fill", line: 302, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOffPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Background", line: 305, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOnPressed}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "SwitchAreaGrid", prop: "(Panel.Background).(SolidColorBrush.Color)", line: 308, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchContainerBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Width", line: 311, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "17", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Height", line: 314, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Width", line: 317, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "17", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Height", line: 320, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Disabled", line: 325, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HeaderContentPresenter", prop: "Foreground", line: 327, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchHeaderForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OffContentPresenter", prop: "Foreground", line: 330, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchContentForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OnContentPresenter", prop: "Foreground", line: 333, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchContentForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Stroke).(SolidColorBrush.Color)", line: 336, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchStrokeOffDisabled}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "OuterBorder", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 339, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchFillOffDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Fill", line: 342, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchFillOnDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Stroke", line: 345, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchStrokeOnDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Fill", line: 348, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOffDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Background", line: 351, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ToggleSwitchKnobFillOnDisabled}", key_spline: "" }] },
                Anim { kind: "ColorAnimationUsingKeyFrames", target: "SwitchAreaGrid", prop: "(Panel.Background).(SolidColorBrush.Color)", line: 354, frames: &[Frame { kind: "LinearColorKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "{ThemeResource ToggleSwitchContainerBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Width", line: 357, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Height", line: 360, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Width", line: 363, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Height", line: 366, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "12", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
        ] },
        Group { name: "ToggleStates", states: &[
            State { name: "Dragging", line: 441, setters: &[], anims: &[
            ] },
            State { name: "Off", line: 442, setters: &[], anims: &[
            ] },
            State { name: "On", line: 443, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "KnobTranslateTransform", prop: "X", line: 445, frames: &[Frame { kind: "To", key_time: "0", value: "20", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobBounds", prop: "Opacity", line: 446, frames: &[Frame { kind: "LinearDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "OuterBorder", prop: "Opacity", line: 449, frames: &[Frame { kind: "LinearDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOn", prop: "Opacity", line: 452, frames: &[Frame { kind: "LinearDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SwitchKnobOff", prop: "Opacity", line: 455, frames: &[Frame { kind: "LinearDoubleKeyFrame", key_time: "{StaticResource ControlFasterAnimationDuration}", value: "0", key_spline: "" }] },
            ] },
        ] },
        Group { name: "ContentStates", states: &[
            State { name: "OffContent", line: 462, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "OffContentPresenter", prop: "Opacity", line: 464, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OffContentPresenter", prop: "IsHitTestVisible", line: 465, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
            State { name: "OnContent", line: 474, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "OnContentPresenter", prop: "Opacity", line: 476, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OnContentPresenter", prop: "IsHitTestVisible", line: 477, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `CommandBarFlyoutAppBarButtonStyleBase` — controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml:111
pub static STYLE_CBF_APPBARBUTTON_BASE: StyleDef = StyleDef {
    key: "CommandBarFlyoutAppBarButtonStyleBase", file: "controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml", line: 111, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource CommandBarFlyoutAppBarButtonBackground}", line: 112 }, Setter { prop: "Foreground", value: "{ThemeResource CommandBarFlyoutAppBarButtonForeground}", line: 113 }, Setter { prop: "BorderBrush", value: "{ThemeResource CommandBarFlyoutAppBarButtonBorderBrush}", line: 114 }, Setter { prop: "BorderThickness", value: "0", line: 115 }, Setter { prop: "HorizontalAlignment", value: "Stretch", line: 116 }, Setter { prop: "VerticalAlignment", value: "Stretch", line: 117 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 118 }, Setter { prop: "FontWeight", value: "Normal", line: 119 }, Setter { prop: "Width", value: "NaN", line: 120 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 121 }, Setter { prop: "AllowFocusOnInteraction", value: "False", line: 122 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 123 }, Setter { prop: "primitives:CommandBarFlyoutCommandBarAutomationProperties.ControlType", value: "MenuItem", line: 124 }, Setter { prop: "Template", value: "<element>", line: 125 }],
    named: &[
        Named { name: "Root", tag: "Grid", line: 128, attrs: &[("MinWidth", "{TemplateBinding MinWidth}"), ("MaxWidth", "{TemplateBinding MaxWidth}")] },
        Named { name: "AppBarButtonInnerBorder", tag: "Border", line: 280, attrs: &[("Margin", "{StaticResource CommandBarFlyoutAppBarButtonInnerBorderMargin}"), ("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("Control.IsTemplateFocusTarget", "True"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
        Named { name: "ContentRoot", tag: "Grid", line: 285, attrs: &[("MinWidth", "40")] },
        Named { name: "IconAndLabelPanel", tag: "Grid", line: 291, attrs: &[("VerticalAlignment", "Center")] },
        Named { name: "ContentViewbox", tag: "Viewbox", line: 296, attrs: &[("Height", "16"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "Content", tag: "ContentPresenter", line: 297, attrs: &[("Content", "{TemplateBinding Icon}"), ("Foreground", "{TemplateBinding Foreground}")] },
        Named { name: "TextLabel", tag: "TextBlock", line: 299, attrs: &[("Grid.Row", "1"), ("Text", "{TemplateBinding Label}"), ("Style", "{ThemeResource CaptionTextBlockStyle}"), ("Foreground", "{TemplateBinding Foreground}"), ("FontFamily", "{TemplateBinding FontFamily}"), ("TextAlignment", "Center"), ("TextTrimming", "Clip"), ("TextWrapping", "Wrap"), ("HorizontalAlignment", "Center"), ("Margin", "0,6,0,2"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "OverflowTextLabel", tag: "TextBlock", line: 301, attrs: &[("Text", "{TemplateBinding Label}"), ("Style", "{ThemeResource BodyTextBlockStyle}"), ("Foreground", "{TemplateBinding Foreground}"), ("FontFamily", "{TemplateBinding FontFamily}"), ("TextAlignment", "Left"), ("TextTrimming", "Clip"), ("TextWrapping", "NoWrap"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Center"), ("Margin", "12,0,12,0"), ("Padding", "0,6,0,7"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "KeyboardAcceleratorTextLabel", tag: "TextBlock", line: 302, attrs: &[("Grid.Column", "1"), ("Style", "{ThemeResource CaptionTextBlockStyle}"), ("Text", "{TemplateBinding KeyboardAcceleratorTextOverride}"), ("MinWidth", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.KeyboardAcceleratorTextMinWidth}"), ("Margin", "24,0,12,0"), ("Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonKeyboardTextLabelForeground}"), ("HorizontalAlignment", "Right"), ("VerticalAlignment", "Center"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "SubItemChevron", tag: "FontIcon", line: 303, attrs: &[("Grid.Column", "2"), ("Glyph", "\u{e76c}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("FontSize", "12"), ("AutomationProperties.AccessibilityView", "Raw"), ("Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonSubItemChevronForeground}"), ("Margin", "12,0,12,0"), ("MirroredWhenRightToLeft", "True"), ("VerticalAlignment", "Center"), ("Visibility", "Collapsed")] },
    ],
    groups: &[
        Group { name: "ApplicationViewStates", states: &[
            State { name: "FullSize", line: 131, setters: &[], anims: &[
            ] },
            State { name: "Compact", line: 132, setters: &[], anims: &[
            ] },
            State { name: "LabelOnRight", line: 133, setters: &[], anims: &[
            ] },
            State { name: "LabelCollapsed", line: 134, setters: &[], anims: &[
            ] },
            State { name: "Overflow", line: 135, setters: &[("ContentRoot.MinHeight", "0"), ("ContentRoot.Width", "NaN"), ("ContentViewbox.Visibility", "Collapsed"), ("ContentViewbox.Margin", "12,0,12,0"), ("TextLabel.Visibility", "Collapsed"), ("OverflowTextLabel.Visibility", "Visible")], anims: &[
            ] },
            State { name: "OverflowWithToggleButtons", line: 145, setters: &[("ContentRoot.MinHeight", "0"), ("ContentRoot.Width", "NaN"), ("ContentViewbox.Visibility", "Collapsed"), ("TextLabel.Visibility", "Collapsed"), ("OverflowTextLabel.Visibility", "Visible"), ("OverflowTextLabel.Margin", "39,0,12,0")], anims: &[
            ] },
            State { name: "OverflowWithMenuIcons", line: 155, setters: &[("ContentRoot.MinHeight", "0"), ("ContentRoot.Width", "NaN"), ("ContentViewbox.HorizontalAlignment", "Left"), ("ContentViewbox.VerticalAlignment", "Center"), ("ContentViewbox.Width", "16"), ("ContentViewbox.Height", "16"), ("ContentViewbox.Margin", "12,0,12,0"), ("TextLabel.Visibility", "Collapsed"), ("OverflowTextLabel.Visibility", "Visible"), ("OverflowTextLabel.Margin", "39,0,12,0")], anims: &[
            ] },
            State { name: "OverflowWithToggleButtonsAndMenuIcons", line: 169, setters: &[("ContentRoot.MinHeight", "0"), ("ContentRoot.Width", "NaN"), ("ContentViewbox.HorizontalAlignment", "Left"), ("ContentViewbox.VerticalAlignment", "Center"), ("ContentViewbox.Width", "16"), ("ContentViewbox.Height", "16"), ("ContentViewbox.Margin", "39,0,12,0"), ("TextLabel.Visibility", "Collapsed"), ("OverflowTextLabel.Visibility", "Visible"), ("OverflowTextLabel.Margin", "67,0,12,0")], anims: &[
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 185, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 186, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundPointerOver}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}"), ("TextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}")], anims: &[
            ] },
            State { name: "Pressed", line: 193, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundPressed}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPressed}"), ("TextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPressed}")], anims: &[
            ] },
            State { name: "Disabled", line: 200, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundDisabled}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundDisabled}"), ("TextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundDisabled}"), ("OverflowTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundDisabled}"), ("KeyboardAcceleratorTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundDisabled}"), ("SubItemChevron.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonSubItemChevronDisabledForeground}")], anims: &[
            ] },
            State { name: "OverflowNormal", line: 210, setters: &[], anims: &[
            ] },
            State { name: "OverflowPointerOver", line: 211, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundPointerOver}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}"), ("OverflowTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}"), ("KeyboardAcceleratorTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPointerOver}"), ("SubItemChevron.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonSubItemChevronPointerOverForeground}")], anims: &[
            ] },
            State { name: "OverflowPressed", line: 220, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundPressed}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPressed}"), ("OverflowTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPressed}"), ("KeyboardAcceleratorTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPressed}"), ("SubItemChevron.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonSubItemChevronPressedForeground}")], anims: &[
            ] },
            State { name: "OverflowSubMenuOpened", line: 229, setters: &[("AppBarButtonInnerBorder.Background", "{ThemeResource CommandBarFlyoutAppBarButtonBackgroundPointerOver}"), ("Content.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}"), ("OverflowTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonForegroundPointerOver}"), ("KeyboardAcceleratorTextLabel.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonKeyboardTextLabelForegroundPointerOver}"), ("SubItemChevron.Foreground", "{ThemeResource CommandBarFlyoutAppBarButtonSubItemChevronSubMenuOpenedForeground}")], anims: &[
            ] },
        ] },
        Group { name: "InputModeStates", states: &[
            State { name: "InputModeDefault", line: 240, setters: &[], anims: &[
            ] },
            State { name: "TouchInputMode", line: 241, setters: &[("OverflowTextLabel.Padding", "0,9,0,11")], anims: &[
            ] },
            State { name: "GameControllerInputMode", line: 246, setters: &[("OverflowTextLabel.Padding", "0,9,0,11")], anims: &[
            ] },
        ] },
        Group { name: "KeyboardAcceleratorTextVisibility", states: &[
            State { name: "KeyboardAcceleratorTextCollapsed", line: 253, setters: &[], anims: &[
            ] },
            State { name: "KeyboardAcceleratorTextVisible", line: 254, setters: &[("KeyboardAcceleratorTextLabel.Visibility", "Visible")], anims: &[
            ] },
        ] },
        Group { name: "FlyoutStates", states: &[
            State { name: "NoFlyout", line: 261, setters: &[], anims: &[
            ] },
            State { name: "HasFlyout", line: 262, setters: &[("SubItemChevron.Visibility", "{ThemeResource AppBarButtonHasFlyoutChevronVisibility}")], anims: &[
            ] },
        ] },
        Group { name: "PrimaryLabelStates", states: &[
            State { name: "NoPrimaryLabels", line: 269, setters: &[], anims: &[
            ] },
            State { name: "HasPrimaryLabels", line: 270, setters: &[("IconAndLabelPanel.Margin", "0,9,0,0"), ("IconAndLabelPanel.VerticalAlignment", "Top"), ("IconAndLabelPanel.Width", "60"), ("TextLabel.Visibility", "Visible")], anims: &[
            ] },
        ] },
    ],
};
/// Style `CommandBarFlyoutAppBarButtonStyle` — controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml:310
pub static STYLE_CBF_APPBARBUTTON: StyleDef = StyleDef {
    key: "CommandBarFlyoutAppBarButtonStyle", file: "controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml", line: 310, based_on: Some("CommandBarFlyoutAppBarButtonStyleBase"),
    setters: &[Setter { prop: "KeyboardAcceleratorPlacementMode", value: "Hidden", line: 311 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `CommandBarFlyoutCommandBarOverflowPresenterStyle` — controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml:528
pub static STYLE_CBF_OVERFLOW_PRESENTER: StyleDef = StyleDef {
    key: "CommandBarFlyoutCommandBarOverflowPresenterStyle", file: "controls/dev/CommandBarFlyout/CommandBarFlyout_themeresources.xaml", line: 528, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource CommandBarFlyoutButtonBackground}", line: 529 }, Setter { prop: "BorderThickness", value: "0", line: 530 }, Setter { prop: "MinWidth", value: "136", line: 531 }, Setter { prop: "MaxWidth", value: "440", line: 532 }, Setter { prop: "MaxHeight", value: "480", line: 533 }, Setter { prop: "ScrollViewer.HorizontalScrollMode", value: "Disabled", line: 534 }, Setter { prop: "ScrollViewer.HorizontalScrollBarVisibility", value: "Disabled", line: 535 }, Setter { prop: "ScrollViewer.VerticalScrollMode", value: "Auto", line: 536 }, Setter { prop: "ScrollViewer.VerticalScrollBarVisibility", value: "Auto", line: 537 }, Setter { prop: "ScrollViewer.ZoomMode", value: "Disabled", line: 538 }, Setter { prop: "AllowFocusOnInteraction", value: "False", line: 539 }, Setter { prop: "TabNavigation", value: "Once", line: 540 }, Setter { prop: "Template", value: "<element>", line: 541 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 544, attrs: &[("Background", "{TemplateBinding Background}"), ("Padding", "{TemplateBinding Padding}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Resources", "Visibility:x:Key=AppBarButtonHasFlyoutChevronVisibility")] },
        Named { name: "ItemsPresenter", tag: "ItemsPresenter", line: 557, attrs: &[("Margin", "3")] },
    ],
    groups: &[
        Group { name: "DisplayModeStates", states: &[
            State { name: "DisplayModeDefault", line: 547, setters: &[], anims: &[
            ] },
            State { name: "FullWidthOpenDown", line: 548, setters: &[], anims: &[
            ] },
            State { name: "FullWidthOpenUp", line: 549, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultCheckBoxStyle` — controls/dev/CommonStyles/CheckBox_themeresources.xaml:279
pub static STYLE_CHECKBOX_DEFAULT: StyleDef = StyleDef {
    key: "DefaultCheckBoxStyle", file: "controls/dev/CommonStyles/CheckBox_themeresources.xaml", line: 279, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource CheckBoxBackgroundUnchecked}", line: 280 }, Setter { prop: "Foreground", value: "{ThemeResource CheckBoxForegroundUnchecked}", line: 281 }, Setter { prop: "BorderBrush", value: "{ThemeResource CheckBoxBorderBrushUnchecked}", line: 282 }, Setter { prop: "Padding", value: "{StaticResource CheckBoxPadding}", line: 283 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 284 }, Setter { prop: "VerticalAlignment", value: "Center", line: 285 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 286 }, Setter { prop: "VerticalContentAlignment", value: "Top", line: 287 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 288 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 289 }, Setter { prop: "MinWidth", value: "{StaticResource CheckBoxMinWidth}", line: 290 }, Setter { prop: "MinHeight", value: "{StaticResource CheckBoxHeight}", line: 291 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 292 }, Setter { prop: "FocusVisualMargin", value: "{StaticResource CheckBoxFocusVisualMargin}", line: 293 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 294 }, Setter { prop: "Template", value: "<element>", line: 295 }],
    named: &[
        Named { name: "RootGrid", tag: "Grid", line: 298, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "NormalRectangle", tag: "Rectangle", line: 603, attrs: &[("Fill", "{ThemeResource CheckBoxCheckBackgroundFillUnchecked}"), ("Stroke", "{ThemeResource CheckBoxCheckBackgroundStrokeUnchecked}"), ("StrokeThickness", "{StaticResource CheckBoxBorderThickness}"), ("UseLayoutRounding", "False"), ("Height", "{StaticResource CheckBoxSize}"), ("Width", "{StaticResource CheckBoxSize}"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "CheckGlyph", tag: "controls:AnimatedIcon", line: 604, attrs: &[("Foreground", "{ThemeResource CheckBoxCheckGlyphForegroundUnchecked}"), ("controls:AnimatedIcon.State", "NormalOff"), ("Margin", "0,1,0,-1"), ("FallbackIconSource", "controls:FontIconSource:x:Name=DownLevelCheckGlyph;FontFamily={ThemeResource SymbolThemeFontFamily};Glyph={StaticResource CheckBoxCheckedGlyph};FontSize={StaticResource CheckBoxGlyphSize}")] },
        Named { name: "DownLevelCheckGlyph", tag: "controls:FontIconSource", line: 607, attrs: &[("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("Glyph", "{StaticResource CheckBoxCheckedGlyph}"), ("FontSize", "{StaticResource CheckBoxGlyphSize}")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 611, attrs: &[("Grid.Column", "1"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("Content", "{TemplateBinding Content}"), ("Foreground", "{TemplateBinding Foreground}"), ("Margin", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("TextWrapping", "Wrap")] },
    ],
    groups: &[
        Group { name: "CombinedStates", states: &[
            State { name: "UncheckedNormal", line: 301, setters: &[], anims: &[
            ] },
            State { name: "UncheckedPointerOver", line: 302, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PointerOverOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 304, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundUncheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 307, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundUncheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 310, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushUncheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 313, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeUncheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 316, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillUncheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 319, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundUncheckedPointerOver}", key_spline: "" }] },
            ] },
            State { name: "UncheckedPressed", line: 327, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PressedOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 329, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundUncheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 332, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundUncheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 335, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushUncheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 338, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeUncheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 341, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillUncheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 344, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundUncheckedPressed}", key_spline: "" }] },
            ] },
            State { name: "UncheckedDisabled", line: 352, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "NormalOff")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 354, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundUncheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 357, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundUncheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 360, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushUncheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 363, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeUncheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 366, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillUncheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 369, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundUncheckedDisabled}", key_spline: "" }] },
            ] },
            State { name: "CheckedNormal", line: 378, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 380, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 383, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 386, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 389, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 392, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 395, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundChecked}", key_spline: "" }] },
            ] },
            State { name: "CheckedPointerOver", line: 403, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PointerOverOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 405, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 408, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 411, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 414, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 417, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillCheckedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 420, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundCheckedPointerOver}", key_spline: "" }] },
            ] },
            State { name: "CheckedPressed", line: 428, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PressedOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 430, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 433, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 436, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 439, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 442, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillCheckedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 445, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundCheckedPressed}", key_spline: "" }] },
            ] },
            State { name: "CheckedDisabled", line: 453, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "NormalOn")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 455, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 458, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 461, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 464, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 467, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillCheckedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 470, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundCheckedDisabled}", key_spline: "" }] },
            ] },
            State { name: "IndeterminateNormal", line: 479, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "NormalIndeterminate"), ("CheckGlyph.Margin", "0")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 481, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 484, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 487, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 490, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 493, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillIndeterminate}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DownLevelCheckGlyph", prop: "Glyph", line: 496, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{StaticResource CheckBoxIndeterminateGlyph}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 499, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundIndeterminate}", key_spline: "" }] },
            ] },
            State { name: "IndeterminatePointerOver", line: 508, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PointerOverIndeterminate"), ("CheckGlyph.Margin", "0")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 510, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 513, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 516, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 519, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 522, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillIndeterminatePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DownLevelCheckGlyph", prop: "Glyph", line: 525, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{StaticResource CheckBoxIndeterminateGlyph}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 528, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundIndeterminatePointerOver}", key_spline: "" }] },
            ] },
            State { name: "IndeterminatePressed", line: 537, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "PressedIndeterminate"), ("CheckGlyph.Margin", "0")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 539, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 542, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 545, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 548, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 551, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillIndeterminatePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DownLevelCheckGlyph", prop: "Glyph", line: 554, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{StaticResource CheckBoxIndeterminateGlyph}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 557, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundIndeterminatePressed}", key_spline: "" }] },
            ] },
            State { name: "IndeterminateDisabled", line: 566, setters: &[("CheckGlyph.(controls:AnimatedIcon.State)", "NormalIndeterminate"), ("CheckGlyph.Margin", "0")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 568, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxForegroundIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 571, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBackgroundIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 574, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxBorderBrushIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Stroke", line: 577, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundStrokeIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "NormalRectangle", prop: "Fill", line: 580, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckBackgroundFillIndeterminateDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DownLevelCheckGlyph", prop: "Glyph", line: 583, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{StaticResource CheckBoxIndeterminateGlyph}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Foreground", line: 586, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource CheckBoxCheckGlyphForegroundIndeterminateDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultTextBoxStyle` — controls/dev/CommonStyles/TextBox_themeresources.xaml:179
pub static STYLE_TEXTBOX_DEFAULT: StyleDef = StyleDef {
    key: "DefaultTextBoxStyle", file: "controls/dev/CommonStyles/TextBox_themeresources.xaml", line: 179, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource TextControlForeground}", line: 180 }, Setter { prop: "Background", value: "{ThemeResource TextControlBackground}", line: 181 }, Setter { prop: "BorderBrush", value: "{ThemeResource TextControlBorderBrush}", line: 182 }, Setter { prop: "SelectionHighlightColor", value: "{ThemeResource TextControlSelectionHighlightColor}", line: 183 }, Setter { prop: "BorderThickness", value: "{ThemeResource TextControlBorderThemeThickness}", line: 184 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 185 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 186 }, Setter { prop: "ScrollViewer.HorizontalScrollMode", value: "Auto", line: 187 }, Setter { prop: "ScrollViewer.VerticalScrollMode", value: "Auto", line: 188 }, Setter { prop: "ScrollViewer.HorizontalScrollBarVisibility", value: "Hidden", line: 189 }, Setter { prop: "ScrollViewer.VerticalScrollBarVisibility", value: "Hidden", line: 190 }, Setter { prop: "ScrollViewer.IsDeferredScrollingEnabled", value: "False", line: 191 }, Setter { prop: "MinHeight", value: "{ThemeResource TextControlThemeMinHeight}", line: 192 }, Setter { prop: "MinWidth", value: "{ThemeResource TextControlThemeMinWidth}", line: 193 }, Setter { prop: "Padding", value: "{ThemeResource TextControlThemePadding}", line: 194 }, Setter { prop: "UseSystemFocusVisuals", value: "{ThemeResource IsApplicationFocusVisualKindReveal}", line: 195 }, Setter { prop: "ContextFlyout", value: "{StaticResource TextControlCommandBarContextFlyout}", line: 196 }, Setter { prop: "SelectionFlyout", value: "{StaticResource TextControlCommandBarSelectionFlyout}", line: 197 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 198 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 199 }, Setter { prop: "Template", value: "<element>", line: 200 }],
    named: &[
        Named { name: "DeleteButtonStyle", tag: "Style", line: 205, attrs: &[("TargetType", "Button")] },
        Named { name: "ButtonLayoutGrid", tag: "Grid", line: 209, attrs: &[("Margin", "{ThemeResource TextBoxInnerButtonMargin}"), ("BorderBrush", "{ThemeResource TextControlButtonBorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Background", "{ThemeResource TextControlButtonBackground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "GlyphElement", tag: "TextBlock", line: 246, attrs: &[("Foreground", "{ThemeResource TextControlButtonForeground}"), ("VerticalAlignment", "Center"), ("HorizontalAlignment", "Center"), ("FontStyle", "Normal"), ("FontSize", "{ThemeResource TextBoxIconFontSize}"), ("Text", "\u{e894}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("IsTextScaleFactorEnabled", "False"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 335, attrs: &[("Grid.Row", "0"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("FontWeight", "Normal"), ("Foreground", "{ThemeResource TextControlHeaderForeground}"), ("Margin", "{ThemeResource TextBoxTopHeaderMargin}"), ("TextWrapping", "Wrap"), ("VerticalAlignment", "Top"), ("Visibility", "Collapsed"), ("x:DeferLoadStrategy", "Lazy")] },
        Named { name: "BorderElement", tag: "Border", line: 336, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.RowSpan", "1"), ("Grid.ColumnSpan", "2"), ("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Control.IsTemplateFocusTarget", "True"), ("MinWidth", "{TemplateBinding MinWidth}"), ("MinHeight", "{TemplateBinding MinHeight}")] },
        Named { name: "ContentElement", tag: "ScrollViewer", line: 337, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("IsHorizontalRailEnabled", "{TemplateBinding ScrollViewer.IsHorizontalRailEnabled}"), ("IsVerticalRailEnabled", "{TemplateBinding ScrollViewer.IsVerticalRailEnabled}"), ("IsDeferredScrollingEnabled", "{TemplateBinding ScrollViewer.IsDeferredScrollingEnabled}"), ("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("Foreground", "{TemplateBinding Foreground}"), ("IsTabStop", "False"), ("AutomationProperties.AccessibilityView", "Raw"), ("ZoomMode", "Disabled")] },
        Named { name: "PlaceholderTextContentPresenter", tag: "TextBlock", line: 338, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForeground}}"), ("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("Text", "{TemplateBinding PlaceholderText}"), ("TextAlignment", "{TemplateBinding TextAlignment}"), ("TextWrapping", "{TemplateBinding TextWrapping}"), ("IsHitTestVisible", "False")] },
        Named { name: "DeleteButton", tag: "Button", line: 339, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Style", "{StaticResource DeleteButtonStyle}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{ThemeResource HelperButtonThemePadding}"), ("IsTabStop", "False"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw"), ("FontSize", "{TemplateBinding FontSize}"), ("Width", "30"), ("VerticalAlignment", "Stretch")] },
        Named { name: "DescriptionPresenter", tag: "ContentPresenter", line: 340, attrs: &[("Grid.Row", "2"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Description}"), ("Foreground", "{ThemeResource SystemControlDescriptionTextForegroundBrush}"), ("AutomationProperties.AccessibilityView", "Raw"), ("x:Load", "False")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 212, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 213, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 215, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 218, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 221, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 226, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 228, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 231, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 234, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 239, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ButtonLayoutGrid", prop: "Opacity", line: 241, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 255, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 256, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HeaderContentPresenter", prop: "Foreground", line: 258, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlHeaderForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 261, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 264, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 267, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 270, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundDisabled}}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 275, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 277, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 280, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 283, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundPointerOver}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 286, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Focused", line: 291, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 293, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundFocused}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 296, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 299, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderThickness", line: 302, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderThemeThicknessFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 305, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundFocused}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "ButtonStates", states: &[
            State { name: "ButtonVisible", line: 312, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DeleteButton", prop: "Visibility", line: 314, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
            State { name: "ButtonCollapsed", line: 323, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// Style `DeleteButtonStyle` — controls/dev/CommonStyles/TextBox_themeresources.xaml:205
pub static STYLE_TEXTBOX_DELETE_BUTTON: StyleDef = StyleDef {
    key: "DeleteButtonStyle", file: "controls/dev/CommonStyles/TextBox_themeresources.xaml", line: 205, based_on: None,
    setters: &[Setter { prop: "Template", value: "<element>", line: 206 }],
    named: &[
        Named { name: "ButtonLayoutGrid", tag: "Grid", line: 209, attrs: &[("Margin", "{ThemeResource TextBoxInnerButtonMargin}"), ("BorderBrush", "{ThemeResource TextControlButtonBorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Background", "{ThemeResource TextControlButtonBackground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "GlyphElement", tag: "TextBlock", line: 246, attrs: &[("Foreground", "{ThemeResource TextControlButtonForeground}"), ("VerticalAlignment", "Center"), ("HorizontalAlignment", "Center"), ("FontStyle", "Normal"), ("FontSize", "{ThemeResource TextBoxIconFontSize}"), ("Text", "\u{e894}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("IsTextScaleFactorEnabled", "False"), ("AutomationProperties.AccessibilityView", "Raw")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 212, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 213, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 215, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 218, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 221, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 226, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 228, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 231, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 234, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 239, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ButtonLayoutGrid", prop: "Opacity", line: 241, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `BaseTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:10
pub static STYLE_TEXT_BASE: StyleDef = StyleDef {
    key: "BaseTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 10, based_on: None,
    setters: &[Setter { prop: "FontFamily", value: "XamlAutoFontFamily", line: 11 }, Setter { prop: "FontSize", value: "{StaticResource BodyTextBlockFontSize}", line: 12 }, Setter { prop: "FontWeight", value: "SemiBold", line: 13 }, Setter { prop: "TextTrimming", value: "CharacterEllipsis", line: 14 }, Setter { prop: "TextWrapping", value: "Wrap", line: 15 }, Setter { prop: "LineStackingStrategy", value: "MaxHeight", line: 16 }, Setter { prop: "TextLineBounds", value: "Full", line: 17 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `BodyTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:23
pub static STYLE_TEXT_BODY: StyleDef = StyleDef {
    key: "BodyTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 23, based_on: Some("BaseTextBlockStyle"),
    setters: &[Setter { prop: "FontWeight", value: "Normal", line: 24 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `BodyStrongTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:26
pub static STYLE_TEXT_BODY_STRONG: StyleDef = StyleDef {
    key: "BodyStrongTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 26, based_on: Some("BaseTextBlockStyle"),
    setters: &[],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `CaptionTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:19
pub static STYLE_TEXT_CAPTION: StyleDef = StyleDef {
    key: "CaptionTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 19, based_on: Some("BaseTextBlockStyle"),
    setters: &[Setter { prop: "FontSize", value: "{StaticResource CaptionTextBlockFontSize}", line: 20 }, Setter { prop: "FontWeight", value: "Normal", line: 21 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `SubtitleTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:36
pub static STYLE_TEXT_SUBTITLE: StyleDef = StyleDef {
    key: "SubtitleTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 36, based_on: Some("BaseTextBlockStyle"),
    setters: &[Setter { prop: "FontSize", value: "{StaticResource SubtitleTextBlockFontSize}", line: 37 }, Setter { prop: "OpticalMarginAlignment", value: "TrimSideBearings", line: 38 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `TitleTextBlockStyle` — controls/dev/CommonStyles/TextBlock_themeresources.xaml:40
pub static STYLE_TEXT_TITLE: StyleDef = StyleDef {
    key: "TitleTextBlockStyle", file: "controls/dev/CommonStyles/TextBlock_themeresources.xaml", line: 40, based_on: Some("BaseTextBlockStyle"),
    setters: &[Setter { prop: "FontSize", value: "{StaticResource TitleTextBlockFontSize}", line: 41 }, Setter { prop: "OpticalMarginAlignment", value: "TrimSideBearings", line: 42 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `DefaultSliderStyle` — controls/dev/CommonStyles/Slider_themeresources.xaml:175
pub static STYLE_B_SLIDER: StyleDef = StyleDef {
    key: "DefaultSliderStyle", file: "controls/dev/CommonStyles/Slider_themeresources.xaml", line: 175, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource SliderTrackFill}", line: 176 }, Setter { prop: "BorderThickness", value: "{ThemeResource SliderBorderThemeThickness}", line: 177 }, Setter { prop: "BorderBrush", value: "{ThemeResource SliderThumbBorderBrush}", line: 178 }, Setter { prop: "Foreground", value: "{ThemeResource SliderTrackValueFill}", line: 179 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 180 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 181 }, Setter { prop: "ManipulationMode", value: "None", line: 182 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 183 }, Setter { prop: "FocusVisualMargin", value: "-7,0,-7,0", line: 184 }, Setter { prop: "IsFocusEngagementEnabled", value: "True", line: 185 }, Setter { prop: "CornerRadius", value: "{ThemeResource SliderTrackCornerRadius}", line: 186 }, Setter { prop: "Template", value: "<element>", line: 187 }],
    named: &[
        Named { name: "SliderInnerThumb", tag: "Ellipse", line: 199, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("Fill", "{TemplateBinding Background}"), ("Width", "{ThemeResource SliderInnerThumbWidth}"), ("Height", "{ThemeResource SliderInnerThumbHeight}")] },
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 396, attrs: &[("Grid.Row", "0"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("FontWeight", "{ThemeResource SliderHeaderThemeFontWeight}"), ("Foreground", "{ThemeResource SliderHeaderForeground}"), ("Margin", "{ThemeResource SliderTopHeaderMargin}"), ("TextWrapping", "Wrap"), ("Visibility", "Collapsed"), ("x:DeferLoadStrategy", "Lazy")] },
        Named { name: "FocusBorder", tag: "Border", line: 398, attrs: &[("Grid.Row", "1"), ("CornerRadius", "{ThemeResource ControlCornerRadius}"), ("Control.IsTemplateFocusTarget", "True")] },
        Named { name: "SliderContainer", tag: "Grid", line: 399, attrs: &[("Grid.Row", "1"), ("Background", "{ThemeResource SliderContainerBackground}")] },
        Named { name: "HorizontalTemplate", tag: "Grid", line: 400, attrs: &[("MinHeight", "{ThemeResource SliderHorizontalHeight}")] },
        Named { name: "HorizontalTrackRect", tag: "Rectangle", line: 411, attrs: &[("Fill", "{TemplateBinding Background}"), ("Height", "{ThemeResource SliderTrackThemeHeight}"), ("Grid.Row", "1"), ("Grid.ColumnSpan", "3"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "HorizontalDecreaseRect", tag: "Rectangle", line: 412, attrs: &[("Fill", "{TemplateBinding Foreground}"), ("Grid.Row", "1"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "TopTickBar", tag: "TickBar", line: 413, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderTickBarFill}"), ("Height", "{ThemeResource SliderOutsideTickBarThemeHeight}"), ("VerticalAlignment", "Bottom"), ("Margin", "0,0,0,4"), ("Grid.ColumnSpan", "3")] },
        Named { name: "HorizontalInlineTickBar", tag: "TickBar", line: 414, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderInlineTickBarFill}"), ("Height", "{ThemeResource SliderTrackThemeHeight}"), ("Grid.Row", "1"), ("Grid.ColumnSpan", "3")] },
        Named { name: "BottomTickBar", tag: "TickBar", line: 415, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderTickBarFill}"), ("Height", "{ThemeResource SliderOutsideTickBarThemeHeight}"), ("VerticalAlignment", "Top"), ("Margin", "0,4,0,0"), ("Grid.Row", "2"), ("Grid.ColumnSpan", "3")] },
        Named { name: "HorizontalThumb", tag: "Thumb", line: 416, attrs: &[("Style", "{StaticResource SliderThumbStyle}"), ("DataContext", "{TemplateBinding Value}"), ("Height", "{ThemeResource SliderHorizontalThumbHeight}"), ("Width", "{ThemeResource SliderHorizontalThumbWidth}"), ("CornerRadius", "{StaticResource ControlCornerRadius}"), ("Grid.Row", "0"), ("Grid.RowSpan", "3"), ("Grid.Column", "1"), ("FocusVisualMargin", "-14,-6,-14,-6"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "VerticalTemplate", tag: "Grid", line: 418, attrs: &[("MinWidth", "{ThemeResource SliderVerticalWidth}"), ("Visibility", "Collapsed")] },
        Named { name: "VerticalTrackRect", tag: "Rectangle", line: 429, attrs: &[("Fill", "{TemplateBinding Background}"), ("Width", "{ThemeResource SliderTrackThemeHeight}"), ("Grid.Column", "1"), ("Grid.RowSpan", "3"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "VerticalDecreaseRect", tag: "Rectangle", line: 430, attrs: &[("Fill", "{TemplateBinding Foreground}"), ("Grid.Column", "1"), ("Grid.Row", "2"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "LeftTickBar", tag: "TickBar", line: 431, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderTickBarFill}"), ("Width", "{ThemeResource SliderOutsideTickBarThemeHeight}"), ("HorizontalAlignment", "Right"), ("Margin", "0,0,4,0"), ("Grid.RowSpan", "3")] },
        Named { name: "VerticalInlineTickBar", tag: "TickBar", line: 432, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderInlineTickBarFill}"), ("Width", "{ThemeResource SliderTrackThemeHeight}"), ("Grid.Column", "1"), ("Grid.RowSpan", "3")] },
        Named { name: "RightTickBar", tag: "TickBar", line: 433, attrs: &[("Visibility", "Collapsed"), ("Fill", "{ThemeResource SliderTickBarFill}"), ("Width", "{ThemeResource SliderOutsideTickBarThemeHeight}"), ("HorizontalAlignment", "Left"), ("Margin", "4,0,0,0"), ("Grid.Column", "2"), ("Grid.RowSpan", "3")] },
        Named { name: "VerticalThumb", tag: "Thumb", line: 434, attrs: &[("Style", "{StaticResource SliderThumbStyle}"), ("DataContext", "{TemplateBinding Value}"), ("Width", "{ThemeResource SliderVerticalThumbWidth}"), ("Height", "{ThemeResource SliderVerticalThumbHeight}"), ("CornerRadius", "{StaticResource ControlCornerRadius}"), ("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "3"), ("FocusVisualMargin", "-6,-14,-6,-14"), ("AutomationProperties.AccessibilityView", "Raw")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 206, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 208, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "0.86", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 212, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "0.86", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "PointerOver", line: 218, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 220, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 224, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Pressed", line: 230, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 232, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "0.71", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 236, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "0.71", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Disabled", line: 242, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 244, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 248, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 264, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Background", line: 266, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Background", line: 269, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackground}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SliderContainer", prop: "Background", line: 272, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderContainerBackground}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 277, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalTrackRect", prop: "Fill", line: 279, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalTrackRect", prop: "Fill", line: 282, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Background", line: 285, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Background", line: 288, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SliderContainer", prop: "Background", line: 291, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderContainerBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalDecreaseRect", prop: "Fill", line: 294, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalDecreaseRect", prop: "Fill", line: 297, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 302, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalTrackRect", prop: "Fill", line: 304, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalTrackRect", prop: "Fill", line: 307, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Background", line: 310, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Background", line: 313, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SliderContainer", prop: "Background", line: 316, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderContainerBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalDecreaseRect", prop: "Fill", line: 319, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalDecreaseRect", prop: "Fill", line: 322, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 327, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HeaderContentPresenter", prop: "Foreground", line: 329, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderHeaderForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalDecreaseRect", prop: "Fill", line: 332, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalTrackRect", prop: "Fill", line: 335, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalDecreaseRect", prop: "Fill", line: 338, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackValueFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalTrackRect", prop: "Fill", line: 341, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTrackFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "Background", line: 344, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalThumb", prop: "Background", line: 347, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderThumbBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "TopTickBar", prop: "Fill", line: 350, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTickBarFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BottomTickBar", prop: "Fill", line: 353, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTickBarFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LeftTickBar", prop: "Fill", line: 356, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTickBarFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RightTickBar", prop: "Fill", line: 359, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderTickBarFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "SliderContainer", prop: "Background", line: 362, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource SliderContainerBackgroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "FocusEngagementStates", states: &[
            State { name: "FocusDisengaged", line: 369, setters: &[], anims: &[
            ] },
            State { name: "FocusEngagedHorizontal", line: 370, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "FocusBorder", prop: "(Control.IsTemplateFocusTarget)", line: 372, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "False", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HorizontalThumb", prop: "(Control.IsTemplateFocusTarget)", line: 375, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "True", key_spline: "" }] },
            ] },
            State { name: "FocusEngagedVertical", line: 380, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "FocusBorder", prop: "(Control.IsTemplateFocusTarget)", line: 382, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "False", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "VerticalThumb", prop: "(Control.IsTemplateFocusTarget)", line: 385, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "True", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `SliderThumbStyle` — controls/dev/CommonStyles/Slider_themeresources.xaml:192
pub static STYLE_B_SLIDER_THUMB: StyleDef = StyleDef {
    key: "SliderThumbStyle", file: "controls/dev/CommonStyles/Slider_themeresources.xaml", line: 192, based_on: None,
    setters: &[Setter { prop: "BorderThickness", value: "1", line: 193 }, Setter { prop: "Background", value: "{ThemeResource SliderThumbBackground}", line: 194 }, Setter { prop: "Template", value: "<element>", line: 195 }],
    named: &[
        Named { name: "SliderInnerThumb", tag: "Ellipse", line: 199, attrs: &[("RenderTransformOrigin", "0.5, 0.5"), ("Fill", "{TemplateBinding Background}"), ("Width", "{ThemeResource SliderInnerThumbWidth}"), ("Height", "{ThemeResource SliderInnerThumbHeight}")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 206, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 208, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "0.86", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 212, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "0.86", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "PointerOver", line: 218, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 220, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 224, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Pressed", line: 230, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 232, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "0.71", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 236, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "0.71", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Disabled", line: 242, setters: &[], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleX)", line: 244, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "SliderInnerThumb", prop: "(UIElement.RenderTransform).(CompositeTransform.ScaleY)", line: 248, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "1.167", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultToolTipStyle` — controls/dev/CommonStyles/ToolTip_themeresources.xaml:42
pub static STYLE_B_TOOLTIP: StyleDef = StyleDef {
    key: "DefaultToolTipStyle", file: "controls/dev/CommonStyles/ToolTip_themeresources.xaml", line: 42, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ToolTipForegroundBrush}", line: 43 }, Setter { prop: "Background", value: "{ThemeResource ToolTipBackgroundBrush}", line: 44 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 45 }, Setter { prop: "BorderBrush", value: "{ThemeResource ToolTipBorderBrush}", line: 46 }, Setter { prop: "BorderThickness", value: "{ThemeResource ToolTipBorderThemeThickness}", line: 47 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 48 }, Setter { prop: "FontSize", value: "{ThemeResource ToolTipContentThemeFontSize}", line: 49 }, Setter { prop: "Padding", value: "{StaticResource ToolTipBorderPadding}", line: 50 }, Setter { prop: "MaxWidth", value: "{StaticResource ToolTipMaxWidth}", line: 51 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 52 }, Setter { prop: "Template", value: "<element>", line: 53 }],
    named: &[
        Named { name: "LayoutRoot", tag: "ContentPresenter", line: 56, attrs: &[("BorderThickness", "{TemplateBinding BorderThickness}"), ("Background", "{TemplateBinding Background}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("MaxWidth", "{TemplateBinding MaxWidth}"), ("Content", "{TemplateBinding Content}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Padding", "{TemplateBinding Padding}"), ("TextWrapping", "Wrap"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
    ],
    groups: &[
        Group { name: "OpenStates", states: &[
            State { name: "Closed", line: 59, setters: &[], anims: &[
                Anim { kind: "FadeOutThemeAnimation", target: "", prop: "", line: 61, frames: &[Frame { kind: "?FadeOutThemeAnimation", key_time: "", value: "", key_spline: "" }] },
            ] },
            State { name: "Opened", line: 64, setters: &[], anims: &[
                Anim { kind: "FadeInThemeAnimation", target: "", prop: "", line: 66, frames: &[Frame { kind: "?FadeInThemeAnimation", key_time: "", value: "", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `DefaultRepeatButtonStyle` — controls/dev/CommonStyles/RepeatButton_themeresources.xaml:78
pub static STYLE_B_REPEATBUTTON: StyleDef = StyleDef {
    key: "DefaultRepeatButtonStyle", file: "controls/dev/CommonStyles/RepeatButton_themeresources.xaml", line: 78, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource RepeatButtonBackground}", line: 79 }, Setter { prop: "BackgroundSizing", value: "InnerBorderEdge", line: 80 }, Setter { prop: "Foreground", value: "{ThemeResource RepeatButtonForeground}", line: 81 }, Setter { prop: "BorderBrush", value: "{ThemeResource RepeatButtonBorderBrush}", line: 82 }, Setter { prop: "BorderThickness", value: "{ThemeResource ButtonBorderThemeThickness}", line: 83 }, Setter { prop: "Padding", value: "{StaticResource ButtonPadding}", line: 84 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 85 }, Setter { prop: "VerticalAlignment", value: "Center", line: 86 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 87 }, Setter { prop: "FontWeight", value: "Normal", line: 88 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 89 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 90 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 91 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 92 }, Setter { prop: "Template", value: "<element>", line: 93 }],
    named: &[
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 96, attrs: &[("Background", "{TemplateBinding Background}"), ("Foreground", "{TemplateBinding Foreground}"), ("BackgroundSizing", "{TemplateBinding BackgroundSizing}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Content", "{TemplateBinding Content}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("AutomationProperties.AccessibilityView", "Raw"), ("BackgroundTransition", "BrushTransition:Duration=0:0:0.083")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 102, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 103, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 105, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 108, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 111, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 116, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 118, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 121, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 124, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 129, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Background", line: 131, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "BorderBrush", line: 134, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 137, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RepeatButtonForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `@controls:ProgressBar` — controls/dev/ProgressBar/ProgressBar.xaml:3
pub static STYLE_B_PROGRESSBAR: StyleDef = StyleDef {
    key: "@controls:ProgressBar", file: "controls/dev/ProgressBar/ProgressBar.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ProgressBarForeground}", line: 4 }, Setter { prop: "Background", value: "{ThemeResource ProgressBarBackground}", line: 5 }, Setter { prop: "BorderThickness", value: "{ThemeResource ProgressBarBorderThemeThickness}", line: 6 }, Setter { prop: "BorderBrush", value: "{ThemeResource ProgressBarBorderBrush}", line: 7 }, Setter { prop: "MinHeight", value: "{StaticResource ProgressBarMinHeight}", line: 8 }, Setter { prop: "Maximum", value: "100", line: 9 }, Setter { prop: "IsTabStop", value: "False", line: 10 }, Setter { prop: "VerticalAlignment", value: "Center", line: 11 }, Setter { prop: "CornerRadius", value: "{StaticResource ProgressBarCornerRadius}", line: 12 }, Setter { prop: "Template", value: "<element>", line: 13 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 16, attrs: &[] },
        Named { name: "ProgressBarRoot", tag: "Border", line: 155, attrs: &[("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "ProgressBarTrack", tag: "Rectangle", line: 158, attrs: &[("Fill", "{TemplateBinding Background}"), ("Height", "{ThemeResource ProgressBarTrackHeight}"), ("Width", "{TemplateBinding Width}"), ("VerticalAlignment", "Center"), ("RadiusX", "{Binding Source={StaticResource ProgressBarTrackCornerRadius}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding Source={StaticResource ProgressBarTrackCornerRadius}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "DeterminateProgressBarIndicator", tag: "Rectangle", line: 163, attrs: &[("Fill", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "Left"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "IndeterminateProgressBarIndicator", tag: "Rectangle", line: 164, attrs: &[("Fill", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "Left"), ("Opacity", "0"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
        Named { name: "IndeterminateProgressBarIndicator2", tag: "Rectangle", line: 169, attrs: &[("Fill", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "Left"), ("Opacity", "0"), ("RadiusX", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource TopLeftCornerRadiusDoubleValueConverter}}"), ("RadiusY", "{Binding CornerRadius, RelativeSource={RelativeSource TemplatedParent}, Converter={StaticResource BottomRightCornerRadiusDoubleValueConverter}}")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 76, setters: &[], anims: &[
            ] },
            State { name: "Determinate", line: 77, setters: &[], anims: &[
            ] },
            State { name: "Updating", line: 78, setters: &[], anims: &[
            ] },
            State { name: "UpdatingError", line: 79, setters: &[("DeterminateProgressBarIndicator.(Shape.Fill).(SolidColorBrush.Color)", "{ThemeResource ProgressBarErrorForegroundColor}")], anims: &[
            ] },
            State { name: "Error", line: 84, setters: &[], anims: &[
                Anim { kind: "ColorAnimation", target: "DeterminateProgressBarIndicator", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 86, frames: &[Frame { kind: "To", key_time: "0:0:0.167", value: "{ThemeResource ProgressBarErrorForegroundColor}", key_spline: "" }] },
            ] },
            State { name: "Paused", line: 89, setters: &[], anims: &[
                Anim { kind: "ColorAnimation", target: "DeterminateProgressBarIndicator", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 91, frames: &[Frame { kind: "To", key_time: "0:0:0.167", value: "{ThemeResource ProgressBarPausedForegroundColor}", key_spline: "" }] },
            ] },
            State { name: "Indeterminate", line: 94, setters: &[("IndeterminateProgressBarIndicator.Opacity", "1"), ("IndeterminateProgressBarIndicator2.Opacity", "1"), ("ProgressBarTrack.Opacity", "0")], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "IndeterminateProgressBarIndicator", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 101, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationStartPosition}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:1.5", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationEndPosition}", key_spline: "0.4, 0.0, 0.6, 1.0" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:2", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationEndPosition}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "IndeterminateProgressBarIndicator2", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 106, frames: &[Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "" }, Frame { kind: "DiscreteDoubleKeyFrame", key_time: "0:0:0.75", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:2", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationEndPosition}", key_spline: "0.4, 0.0, 0.6, 1.0" }] },
            ] },
            State { name: "IndeterminateError", line: 113, setters: &[("IndeterminateProgressBarIndicator.Opacity", "0"), ("DeterminateProgressBarIndicator.Opacity", "0"), ("IndeterminateProgressBarIndicator2.Opacity", "1"), ("ProgressBarTrack.Opacity", "0")], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "IndeterminateProgressBarIndicator2", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 121, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationEndPosition}", key_spline: "1.0, 1.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "1.0, 1.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.75", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationMidPosition}", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
                Anim { kind: "ColorAnimation", target: "IndeterminateProgressBarIndicator2", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 126, frames: &[Frame { kind: "To", key_time: "0:0:0.167", value: "{ThemeResource ProgressBarErrorForegroundColor}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ProgressBarTrack", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 127, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "0.0, 0.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.75", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
            State { name: "IndeterminatePaused", line: 133, setters: &[("IndeterminateProgressBarIndicator.Opacity", "0"), ("DeterminateProgressBarIndicator.Opacity", "0"), ("IndeterminateProgressBarIndicator2.Opacity", "1"), ("ProgressBarTrack.Opacity", "0")], anims: &[
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "IndeterminateProgressBarIndicator2", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 141, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationEndPosition}", key_spline: "1.0, 1.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.167", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "1.0, 1.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.75", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.ContainerAnimationMidPosition}", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
                Anim { kind: "ColorAnimation", target: "IndeterminateProgressBarIndicator2", prop: "(Shape.Fill).(SolidColorBrush.Color)", line: 146, frames: &[Frame { kind: "To", key_time: "0:0:0.167", value: "{ThemeResource ProgressBarPausedForegroundColor}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "ProgressBarTrack", prop: "(UIElement.RenderTransform).(CompositeTransform.TranslateX)", line: 147, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0", value: "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.Container2AnimationStartPosition}", key_spline: "0.0, 0.0, 0.0, 1.0" }, Frame { kind: "SplineDoubleKeyFrame", key_time: "0:0:0.75", value: "0", key_spline: "0.0, 0.0, 0.0, 1.0" }] },
            ] },
        ] },
    ],
};
/// Style `@controls:RatingControl` — controls/dev/RatingControl/RatingControl.xaml:3
pub static STYLE_B_RATING: StyleDef = StyleDef {
    key: "@controls:RatingControl", file: "controls/dev/RatingControl/RatingControl.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "MinHeight", value: "32", line: 4 }, Setter { prop: "Foreground", value: "{ThemeResource RatingControlCaptionForeground}", line: 6 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 7 }, Setter { prop: "FontFamily", value: "{ThemeResource SymbolThemeFontFamily}", line: 8 }, Setter { prop: "ItemInfo", value: "{ThemeResource MUX_RatingControlDefaultFontInfo}", line: 9 }, Setter { prop: "FocusVisualMargin", value: "-8,-7,-8,0", line: 15 }, Setter { prop: "IsFocusEngagementEnabled", value: "True", line: 16 }, Setter { prop: "Template", value: "<element>", line: 17 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 20, attrs: &[("Background", "{TemplateBinding Background}")] },
        Named { name: "CaptionStackPanel", tag: "StackPanel", line: 55, attrs: &[("Orientation", "Horizontal"), ("Grid.Row", "0"), ("Margin", "-20,-20,-20,-20")] },
        Named { name: "RatingBackgroundStackPanel", tag: "StackPanel", line: 56, attrs: &[("Orientation", "Horizontal"), ("Background", "Transparent"), ("Margin", "20,20,0,20"), ("RenderTransform", "TranslateTransform:x:Name=RatingBackgroundStackPanelTranslateTransform")] },
        Named { name: "RatingBackgroundStackPanelTranslateTransform", tag: "TranslateTransform", line: 58, attrs: &[] },
        Named { name: "Caption", tag: "TextBlock", line: 61, attrs: &[("Margin", "4,0,20,0"), ("TextLineBounds", "Tight"), ("FontSize", "12"), ("Style", "{ThemeResource CaptionTextBlockStyle}"), ("Foreground", "{TemplateBinding Foreground}"), ("VerticalAlignment", "Center"), ("IsHitTestVisible", "False"), ("AutomationProperties.AccessibilityView", "Raw"), ("AutomationProperties.Name", "RatingCaption"), ("Text", "{TemplateBinding Caption}")] },
        Named { name: "ForegroundContentPresenter", tag: "ContentPresenter", line: 67, attrs: &[("IsHitTestVisible", "False"), ("Grid.Row", "0")] },
        Named { name: "RatingForegroundStackPanel", tag: "StackPanel", line: 70, attrs: &[("Orientation", "Horizontal"), ("IsHitTestVisible", "False"), ("Margin", "40,40,40,40"), ("RenderTransform", "TranslateTransform:x:Name=RatingForegroundStackPanelTranslateTransform")] },
        Named { name: "RatingForegroundStackPanelTranslateTransform", tag: "TranslateTransform", line: 72, attrs: &[] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Disabled", line: 23, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlDisabledSelectedForeground}")], anims: &[
            ] },
            State { name: "Placeholder", line: 28, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlPlaceholderForeground}")], anims: &[
            ] },
            State { name: "PointerOverPlaceholder", line: 33, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlPointerOverPlaceholderForeground}")], anims: &[
            ] },
            State { name: "PointerOverUnselected", line: 38, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlPointerOverUnselectedForeground}")], anims: &[
            ] },
            State { name: "Set", line: 43, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlSelectedForeground}")], anims: &[
            ] },
            State { name: "PointerOverSet", line: 48, setters: &[("ForegroundContentPresenter.Foreground", "{ThemeResource RatingControlSelectedForeground}")], anims: &[
            ] },
        ] },
    ],
};
/// 模板内局部资源（controls/dev/NumberBox/NumberBox.xaml 中元素的 <X.Resources> 主题字典别名），按 (元素, 主题字典, 键) 查找
pub static LOCALRES_B_NUMBERBOX: &[LocalRes] = &[
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 65 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 66 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 67 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 68 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 69 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 70 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 71 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 72 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 73 },
    LocalRes { owner: "Grid", theme: "Light", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 74 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 77 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 78 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 79 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 80 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 81 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 82 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 83 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 84 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 85 },
    LocalRes { owner: "Grid", theme: "Dark", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 86 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 89 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 90 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 91 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 92 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 93 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 94 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 95 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 96 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 97 },
    LocalRes { owner: "Grid", theme: "HighContrast", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 98 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 125 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 126 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 127 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 128 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 129 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 130 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 131 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 132 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 133 },
    LocalRes { owner: "PopupContentRoot", theme: "Light", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 134 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 137 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 138 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 139 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 140 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 141 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 142 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 143 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 144 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 145 },
    LocalRes { owner: "PopupContentRoot", theme: "Dark", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 146 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBackground", value: "{StaticResource TextControlButtonBackground}", line: 149 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBackgroundPointerOver", value: "{StaticResource TextControlButtonBackgroundPointerOver}", line: 150 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBackgroundPressed", value: "{StaticResource TextControlButtonBackgroundPressed}", line: 151 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonForeground", value: "{StaticResource TextControlButtonForeground}", line: 152 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonForegroundPointerOver", value: "{StaticResource TextControlButtonForegroundPointerOver}", line: 153 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonForegroundPressed", value: "{StaticResource TextControlButtonForegroundPressed}", line: 154 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBorderBrush", value: "{StaticResource TextControlButtonBorderBrush}", line: 155 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBorderBrushPointerOver", value: "{StaticResource TextControlButtonBorderBrushPointerOver}", line: 156 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBorderBrushPressed", value: "{StaticResource TextControlButtonBorderBrushPressed}", line: 157 },
    LocalRes { owner: "PopupContentRoot", theme: "HighContrast", key: "RepeatButtonBorderBrushDisabled", value: "{StaticResource TextControlButtonBorderBrush}", line: 158 },
];
/// Style `@controls:NumberBox` — controls/dev/NumberBox/NumberBox.xaml:3
pub static STYLE_B_NUMBERBOX: StyleDef = StyleDef {
    key: "@controls:NumberBox", file: "controls/dev/NumberBox/NumberBox.xaml", line: 3, based_on: None,
    setters: &[Setter { prop: "IsTabStop", value: "False", line: 4 }, Setter { prop: "SelectionHighlightColor", value: "{ThemeResource TextControlSelectionHighlightColor}", line: 5 }, Setter { prop: "SelectionFlyout", value: "{StaticResource TextControlCommandBarSelectionFlyout}", line: 6 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 7 }, Setter { prop: "Background", value: "{ThemeResource TextControlBackground}", line: 8 }, Setter { prop: "BorderThickness", value: "{ThemeResource TextControlBorderThemeThickness}", line: 9 }, Setter { prop: "BorderBrush", value: "{ThemeResource TextControlBorderBrush}", line: 10 }, Setter { prop: "Foreground", value: "{ThemeResource TextControlForeground}", line: 11 }, Setter { prop: "Padding", value: "{ThemeResource TextControlThemePadding}", line: 12 }, Setter { prop: "Template", value: "<element>", line: 13 }],
    named: &[
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 113, attrs: &[("Grid.ColumnSpan", "3"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("FontWeight", "Normal"), ("Foreground", "{ThemeResource TextControlHeaderForeground}"), ("Margin", "{ThemeResource TextBoxTopHeaderMargin}"), ("FontSize", "{TemplateBinding FontSize}"), ("FontFamily", "{TemplateBinding FontFamily}"), ("TextWrapping", "Wrap"), ("VerticalAlignment", "Top"), ("Visibility", "Collapsed"), ("x:DeferLoadStrategy", "Lazy")] },
        Named { name: "InputBox", tag: "TextBox", line: 114, attrs: &[("Grid.Row", "1"), ("Grid.ColumnSpan", "3"), ("Style", "{StaticResource NumberBoxTextBoxStyle}"), ("InputScope", "{TemplateBinding InputScope}"), ("PlaceholderText", "{TemplateBinding PlaceholderText}"), ("SelectionFlyout", "{TemplateBinding SelectionFlyout}"), ("SelectionHighlightColor", "{TemplateBinding SelectionHighlightColor}"), ("TextReadingOrder", "{TemplateBinding TextReadingOrder}"), ("PreventKeyboardDisplayOnProgrammaticFocus", "{TemplateBinding PreventKeyboardDisplayOnProgrammaticFocus}"), ("FontSize", "{TemplateBinding FontSize}"), ("FontWeight", "{TemplateBinding FontWeight}"), ("FontFamily", "{TemplateBinding FontFamily}"), ("Background", "{TemplateBinding Background}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("Padding", "{TemplateBinding Padding}"), ("Foreground", "{TemplateBinding Foreground}"), ("TextAlignment", "{TemplateBinding TextAlignment}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "UpDownPopup", tag: "Popup", line: 115, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("VerticalOffset", "{ThemeResource NumberBoxPopupVerticalOffset}"), ("HorizontalOffset", "{ThemeResource NumberBoxPopupHorizonalOffset}"), ("ShouldConstrainToRootBounds", "False"), ("HorizontalAlignment", "Left")] },
        Named { name: "PopupContentRoot", tag: "Grid", line: 116, attrs: &[("Padding", "6"), ("Background", "{ThemeResource NumberBoxPopupBackground}"), ("BorderBrush", "{ThemeResource NumberBoxPopupBorderBrush}"), ("BorderThickness", "{ThemeResource NumberBoxPopupBorderThickness}"), ("CornerRadius", "{ThemeResource OverlayCornerRadius}")] },
        Named { name: "PopupUpSpinButton", tag: "RepeatButton", line: 163, attrs: &[("Style", "{StaticResource NumberBoxPopupSpinButtonStyle}"), ("Margin", "0,0,0,4"), ("Content", "\u{e70e}")] },
        Named { name: "PopupDownSpinButton", tag: "RepeatButton", line: 164, attrs: &[("Style", "{StaticResource NumberBoxPopupSpinButtonStyle}"), ("Grid.Row", "1"), ("Content", "\u{e70d}")] },
        Named { name: "InputEater", tag: "Button", line: 167, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Grid.ColumnSpan", "2"), ("Visibility", "Collapsed"), ("HorizontalAlignment", "Stretch"), ("VerticalAlignment", "Stretch"), ("Margin", "4,0,0,0"), ("IsTabStop", "False"), ("AutomationProperties.AccessibilityView", "Raw"), ("Template", "ControlTemplate:TargetType=Button")] },
        Named { name: "UpSpinButton", tag: "RepeatButton", line: 174, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Visibility", "Collapsed"), ("FontSize", "{TemplateBinding FontSize}"), ("Content", "\u{e70e}"), ("Style", "{StaticResource NumberBoxSpinButtonStyle}"), ("Margin", "4"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "DownSpinButton", tag: "RepeatButton", line: 175, attrs: &[("Grid.Row", "1"), ("Grid.Column", "2"), ("Visibility", "Collapsed"), ("FontSize", "{TemplateBinding FontSize}"), ("Content", "\u{e70d}"), ("Style", "{StaticResource NumberBoxSpinButtonStyle}"), ("Margin", "0,4,4,4"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "DescriptionPresenter", tag: "ContentPresenter", line: 176, attrs: &[("Grid.Row", "2"), ("Grid.ColumnSpan", "3"), ("Content", "{TemplateBinding Description}"), ("Foreground", "{ThemeResource SystemControlDescriptionTextForegroundBrush}"), ("AutomationProperties.AccessibilityView", "Raw")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 19, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 20, setters: &[("HeaderContentPresenter.Foreground", "{ThemeResource TextControlHeaderForegroundDisabled}")], anims: &[
            ] },
        ] },
        Group { name: "SpinButtonStates", states: &[
            State { name: "SpinButtonsCollapsed", line: 27, setters: &[], anims: &[
            ] },
            State { name: "SpinButtonsVisible", line: 28, setters: &[("DownSpinButton.Visibility", "Visible"), ("UpSpinButton.Visibility", "Visible"), ("InputEater.Visibility", "Visible"), ("InputBox.MinWidth", "{ThemeResource NumberBoxMinWidth}")], anims: &[
            ] },
            State { name: "SpinButtonsPopup", line: 36, setters: &[("InputBox.Style", "{StaticResource NumberBoxTextBoxStyle}")], anims: &[
            ] },
        ] },
        Group { name: "UpSpinButtonEnabledStates", states: &[
            State { name: "UpSpinButtonEnabled", line: 43, setters: &[], anims: &[
            ] },
            State { name: "UpSpinButtonDisabled", line: 44, setters: &[("UpSpinButton.IsEnabled", "False"), ("PopupUpSpinButton.IsEnabled", "False")], anims: &[
            ] },
        ] },
        Group { name: "DownSpinButtonEnabledStates", states: &[
            State { name: "DownSpinButtonEnabled", line: 52, setters: &[], anims: &[
            ] },
            State { name: "DownSpinButtonDisabled", line: 53, setters: &[("DownSpinButton.IsEnabled", "False"), ("PopupDownSpinButton.IsEnabled", "False")], anims: &[
            ] },
        ] },
    ],
};
/// Style `NumberBoxSpinButtonStyle` — controls/dev/NumberBox/NumberBox.xaml:182
pub static STYLE_B_NUMBERBOX_SPIN: StyleDef = StyleDef {
    key: "NumberBoxSpinButtonStyle", file: "controls/dev/NumberBox/NumberBox.xaml", line: 182, based_on: Some("DefaultRepeatButtonStyle"),
    setters: &[Setter { prop: "IsTabStop", value: "False", line: 184 }, Setter { prop: "MinWidth", value: "32", line: 185 }, Setter { prop: "Padding", value: "0", line: 186 }, Setter { prop: "VerticalAlignment", value: "Stretch", line: 187 }, Setter { prop: "BorderThickness", value: "{ThemeResource NumberBoxSpinButtonBorderThickness}", line: 188 }, Setter { prop: "FontSize", value: "12", line: 189 }, Setter { prop: "FontFamily", value: "{ThemeResource SymbolThemeFontFamily}", line: 190 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `NumberBoxPopupSpinButtonStyle` — controls/dev/NumberBox/NumberBox.xaml:193
pub static STYLE_B_NUMBERBOX_POPUP_SPIN: StyleDef = StyleDef {
    key: "NumberBoxPopupSpinButtonStyle", file: "controls/dev/NumberBox/NumberBox.xaml", line: 193, based_on: None,
    setters: &[Setter { prop: "AutomationProperties.AccessibilityView", value: "Raw", line: 195 }, Setter { prop: "IsTabStop", value: "False", line: 196 }, Setter { prop: "Width", value: "36", line: 197 }, Setter { prop: "Height", value: "36", line: 198 }, Setter { prop: "Padding", value: "0", line: 199 }, Setter { prop: "BorderThickness", value: "{ThemeResource NumberBoxPopupSpinButtonBorderThickness}", line: 200 }, Setter { prop: "FontSize", value: "16", line: 201 }, Setter { prop: "FontFamily", value: "{ThemeResource SymbolThemeFontFamily}", line: 202 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 203 }],
    named: &[

    ],
    groups: &[
    ],
};
/// Style `NumberBoxTextBoxStyle` — controls/dev/NumberBox/NumberBox.xaml:206
pub static STYLE_B_NUMBERBOX_TEXTBOX: StyleDef = StyleDef {
    key: "NumberBoxTextBoxStyle", file: "controls/dev/NumberBox/NumberBox.xaml", line: 206, based_on: Some("DefaultTextBoxStyle"),
    setters: &[Setter { prop: "Template", value: "<element>", line: 207 }],
    named: &[
        Named { name: "DeleteButtonStyle", tag: "Style", line: 212, attrs: &[("TargetType", "Button")] },
        Named { name: "ButtonLayoutGrid", tag: "Grid", line: 216, attrs: &[("Margin", "{ThemeResource TextBoxInnerButtonMargin}"), ("BorderBrush", "{ThemeResource TextControlButtonBorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Background", "{ThemeResource TextControlButtonBackground}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "GlyphElement", tag: "TextBlock", line: 253, attrs: &[("Foreground", "{ThemeResource TextControlButtonForeground}"), ("VerticalAlignment", "Center"), ("HorizontalAlignment", "Center"), ("FontStyle", "Normal"), ("FontSize", "{ThemeResource TextBoxIconFontSize}"), ("Text", "\u{e894}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("IsTextScaleFactorEnabled", "False"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "SpinButtonsColumn", tag: "ColumnDefinition", line: 357, attrs: &[("Width", "Auto")] },
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 359, attrs: &[("Grid.Row", "0"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("FontWeight", "Normal"), ("Foreground", "{ThemeResource TextControlHeaderForeground}"), ("Margin", "{ThemeResource TextBoxTopHeaderMargin}"), ("TextWrapping", "Wrap"), ("VerticalAlignment", "Top"), ("Visibility", "Collapsed"), ("x:DeferLoadStrategy", "Lazy")] },
        Named { name: "BorderElement", tag: "Border", line: 360, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.RowSpan", "1"), ("Grid.ColumnSpan", "3"), ("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Control.IsTemplateFocusTarget", "True"), ("MinWidth", "{TemplateBinding MinWidth}"), ("MinHeight", "{TemplateBinding MinHeight}")] },
        Named { name: "ContentElement", tag: "ScrollViewer", line: 361, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("IsHorizontalRailEnabled", "{TemplateBinding ScrollViewer.IsHorizontalRailEnabled}"), ("IsVerticalRailEnabled", "{TemplateBinding ScrollViewer.IsVerticalRailEnabled}"), ("IsDeferredScrollingEnabled", "{TemplateBinding ScrollViewer.IsDeferredScrollingEnabled}"), ("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("Foreground", "{TemplateBinding Foreground}"), ("IsTabStop", "False"), ("AutomationProperties.AccessibilityView", "Raw"), ("ZoomMode", "Disabled")] },
        Named { name: "PlaceholderTextContentPresenter", tag: "TextBlock", line: 362, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForeground}}"), ("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("Text", "{TemplateBinding PlaceholderText}"), ("TextAlignment", "{TemplateBinding TextAlignment}"), ("TextWrapping", "{TemplateBinding TextWrapping}"), ("IsHitTestVisible", "False")] },
        Named { name: "DeleteButton", tag: "Button", line: 363, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Style", "{StaticResource DeleteButtonStyle}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Padding", "{ThemeResource HelperButtonThemePadding}"), ("IsTabStop", "False"), ("Visibility", "Collapsed"), ("AutomationProperties.AccessibilityView", "Raw"), ("FontSize", "{TemplateBinding FontSize}"), ("HorizontalAlignment", "Right"), ("MinWidth", "40"), ("VerticalAlignment", "Stretch")] },
        Named { name: "DescriptionPresenter", tag: "ContentPresenter", line: 364, attrs: &[("Grid.Row", "2"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Description}"), ("Foreground", "{ThemeResource SystemControlDescriptionTextForegroundBrush}"), ("AutomationProperties.AccessibilityView", "Raw"), ("x:Load", "False")] },
        Named { name: "PopupIndicator", tag: "TextBlock", line: 365, attrs: &[("Grid.Row", "1"), ("Grid.Column", "2"), ("Visibility", "Collapsed"), ("Margin", "{StaticResource NumberBoxPopupIndicatorMargin}"), ("Foreground", "{ThemeResource NumberBoxPopupIndicatorForeground}"), ("VerticalAlignment", "Center"), ("HorizontalAlignment", "Center"), ("FontSize", "12"), ("Text", "\u{ec8f}"), ("FontFamily", "{ThemeResource SymbolThemeFontFamily}"), ("AutomationProperties.AccessibilityView", "Raw")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 219, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 220, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 222, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 225, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 228, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 233, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "Background", line: 235, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ButtonLayoutGrid", prop: "BorderBrush", line: 238, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "GlyphElement", prop: "Foreground", line: 241, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlButtonForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 246, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "ButtonLayoutGrid", prop: "Opacity", line: 248, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
            ] },
        ] },
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 262, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 263, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HeaderContentPresenter", prop: "Foreground", line: 265, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlHeaderForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 268, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 271, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 274, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 277, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundDisabled}}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 282, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 284, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 287, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 290, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundPointerOver}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 293, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Focused", line: 298, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextContentPresenter", prop: "Foreground", line: 300, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundFocused}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "Background", line: 303, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBackgroundFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderBrush", line: 306, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderBrushFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "BorderElement", prop: "BorderThickness", line: 309, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlBorderThemeThicknessFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "Foreground", line: 312, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource TextControlForegroundFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentElement", prop: "RequestedTheme", line: 315, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "Light", key_spline: "" }] },
            ] },
        ] },
        Group { name: "ButtonStates", states: &[
            State { name: "ButtonVisible", line: 322, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DeleteButton", prop: "Visibility", line: 324, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
            State { name: "ButtonCollapsed", line: 333, setters: &[], anims: &[
            ] },
        ] },
        Group { name: "SpinButtonStates", states: &[
            State { name: "SpinButtonsCollapsed", line: 336, setters: &[], anims: &[
            ] },
            State { name: "SpinButtonsPopup", line: 337, setters: &[("PopupIndicator.Visibility", "Visible")], anims: &[
            ] },
            State { name: "SpinButtonsVisible", line: 342, setters: &[("SpinButtonsColumn.Width", "72")], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultRadioButtonStyle` — controls/dev/CommonStyles/RadioButton_themeresources.xaml:183
pub static STYLE_B_RADIOBUTTON: StyleDef = StyleDef {
    key: "DefaultRadioButtonStyle", file: "controls/dev/CommonStyles/RadioButton_themeresources.xaml", line: 183, based_on: None,
    setters: &[Setter { prop: "Background", value: "{ThemeResource RadioButtonBackground}", line: 184 }, Setter { prop: "Foreground", value: "{ThemeResource RadioButtonForeground}", line: 185 }, Setter { prop: "BorderBrush", value: "{ThemeResource RadioButtonBorderBrush}", line: 186 }, Setter { prop: "Padding", value: "8,6,0,0", line: 187 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 188 }, Setter { prop: "VerticalAlignment", value: "Center", line: 189 }, Setter { prop: "HorizontalContentAlignment", value: "Left", line: 190 }, Setter { prop: "VerticalContentAlignment", value: "Top", line: 191 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 192 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 193 }, Setter { prop: "MinWidth", value: "120", line: 194 }, Setter { prop: "UseSystemFocusVisuals", value: "{StaticResource UseSystemFocusVisuals}", line: 195 }, Setter { prop: "FocusVisualMargin", value: "-7,-3,-7,-3", line: 196 }, Setter { prop: "CornerRadius", value: "{StaticResource ControlCornerRadius}", line: 197 }, Setter { prop: "Template", value: "<element>", line: 198 }],
    named: &[
        Named { name: "RootGrid", tag: "Grid", line: 201, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "OuterEllipse", tag: "Ellipse", line: 371, attrs: &[("Width", "20"), ("Height", "20"), ("UseLayoutRounding", "False"), ("Stroke", "{ThemeResource RadioButtonOuterEllipseStroke}"), ("Fill", "{ThemeResource RadioButtonOuterEllipseFill}"), ("StrokeThickness", "{ThemeResource RadioButtonBorderThemeThickness}")] },
        Named { name: "CheckOuterEllipse", tag: "Ellipse", line: 373, attrs: &[("Width", "20"), ("Height", "20"), ("UseLayoutRounding", "False"), ("Stroke", "{ThemeResource RadioButtonOuterEllipseCheckedStroke}"), ("Fill", "{ThemeResource RadioButtonOuterEllipseCheckedFill}"), ("Opacity", "0"), ("StrokeThickness", "{ThemeResource RadioButtonBorderThemeThickness}")] },
        Named { name: "CheckGlyph", tag: "Ellipse", line: 374, attrs: &[("Width", "{ThemeResource RadioButtonCheckGlyphSize}"), ("Height", "{ThemeResource RadioButtonCheckGlyphSize}"), ("UseLayoutRounding", "False"), ("Opacity", "0"), ("Fill", "{ThemeResource RadioButtonCheckGlyphFill}"), ("Stroke", "{ThemeResource RadioButtonCheckGlyphStroke}")] },
        Named { name: "PressedCheckGlyph", tag: "Border", line: 376, attrs: &[("Width", "4"), ("Height", "4"), ("CornerRadius", "6"), ("UseLayoutRounding", "False"), ("Opacity", "0"), ("Background", "{ThemeResource RadioButtonCheckGlyphFill}"), ("BackgroundSizing", "OuterBorderEdge"), ("BorderBrush", "{ThemeResource RadioButtonCheckGlyphStroke}")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 378, attrs: &[("Content", "{TemplateBinding Content}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Foreground", "{TemplateBinding Foreground}"), ("Margin", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("Grid.Column", "1"), ("AutomationProperties.AccessibilityView", "Raw"), ("TextWrapping", "Wrap")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 204, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Stroke", line: 206, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseStroke}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Fill", line: 209, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseFill}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Stroke", line: 212, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedStroke}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Fill", line: 215, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedFill}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Fill", line: 218, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphFill}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Stroke", line: 221, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphStroke}", key_spline: "" }] },
            ] },
            State { name: "PointerOver", line: 226, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 228, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 231, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 234, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Stroke", line: 237, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseStrokePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Fill", line: 240, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Stroke", line: 243, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedStrokePointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Fill", line: 246, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Fill", line: 249, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphFillPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Stroke", line: 252, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphStrokePointerOver}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Width", line: 255, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Height", line: 258, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Pressed", line: 263, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 265, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 268, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 271, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Stroke", line: 274, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseStrokePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Fill", line: 277, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Stroke", line: 280, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedStrokePressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Fill", line: 283, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Fill", line: 286, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphFillPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Stroke", line: 289, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphStrokePressed}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Width", line: 292, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "10", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Height", line: 295, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlNormalAnimationDuration}", value: "10", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "PressedCheckGlyph", prop: "Opacity", line: 298, frames: &[Frame { kind: "LinearDoubleKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "PressedCheckGlyph", prop: "Width", line: 301, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "10", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "PressedCheckGlyph", prop: "Height", line: 304, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "10", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
            State { name: "Disabled", line: 309, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 311, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "Background", line: 314, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "RootGrid", prop: "BorderBrush", line: 317, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Stroke", line: 320, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseStrokeDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "OuterEllipse", prop: "Fill", line: 323, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Stroke", line: 326, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedStrokeDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckOuterEllipse", prop: "Fill", line: 329, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonOuterEllipseCheckedFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Fill", line: 332, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphFillDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Stroke", line: 335, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphStrokeDisabled}", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Width", line: 338, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Height", line: 341, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ControlFastAnimationDuration}", value: "14", key_spline: "{StaticResource ControlFastOutSlowInKeySpline}" }] },
            ] },
        ] },
        Group { name: "CheckStates", states: &[
            State { name: "Checked", line: 348, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "CheckGlyph", prop: "Opacity", line: 350, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "OuterEllipse", prop: "Opacity", line: 351, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "CheckOuterEllipse", prop: "Opacity", line: 352, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "PressedCheckGlyph", prop: "Opacity", line: 353, frames: &[Frame { kind: "To", key_time: "0", value: "0", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "CheckGlyph", prop: "Stroke", line: 354, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphStrokeChecked}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PressedCheckGlyph", prop: "Background", line: 357, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource RadioButtonCheckGlyphFillPressed}", key_spline: "" }] },
            ] },
            State { name: "Unchecked", line: 362, setters: &[], anims: &[
            ] },
            State { name: "Indeterminate", line: 363, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultComboBoxStyle` — controls/dev/ComboBox/ComboBox_themeresources.xaml:359
pub static STYLE_B_COMBOBOX: StyleDef = StyleDef {
    key: "DefaultComboBoxStyle", file: "controls/dev/ComboBox/ComboBox_themeresources.xaml", line: 359, based_on: None,
    setters: &[Setter { prop: "Padding", value: "{ThemeResource ComboBoxPadding}", line: 360 }, Setter { prop: "MaxDropDownHeight", value: "504", line: 361 }, Setter { prop: "Foreground", value: "{ThemeResource ComboBoxForeground}", line: 362 }, Setter { prop: "Background", value: "{ThemeResource ComboBoxBackground}", line: 363 }, Setter { prop: "BorderBrush", value: "{ThemeResource ComboBoxBorderBrush}", line: 364 }, Setter { prop: "BorderThickness", value: "{ThemeResource ComboBoxBorderThemeThickness}", line: 365 }, Setter { prop: "TabNavigation", value: "Once", line: 366 }, Setter { prop: "TextBoxStyle", value: "{StaticResource ComboBoxTextBoxStyle}", line: 367 }, Setter { prop: "ScrollViewer.HorizontalScrollBarVisibility", value: "Disabled", line: 368 }, Setter { prop: "ScrollViewer.VerticalScrollBarVisibility", value: "Auto", line: 369 }, Setter { prop: "ScrollViewer.HorizontalScrollMode", value: "Disabled", line: 370 }, Setter { prop: "ScrollViewer.VerticalScrollMode", value: "Auto", line: 371 }, Setter { prop: "ScrollViewer.IsVerticalRailEnabled", value: "True", line: 372 }, Setter { prop: "ScrollViewer.IsDeferredScrollingEnabled", value: "False", line: 373 }, Setter { prop: "ScrollViewer.BringIntoViewOnFocusChange", value: "True", line: 374 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 375 }, Setter { prop: "HorizontalAlignment", value: "Left", line: 376 }, Setter { prop: "VerticalAlignment", value: "Top", line: 377 }, Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 378 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 379 }, Setter { prop: "UseSystemFocusVisuals", value: "{ThemeResource IsApplicationFocusVisualKindReveal}", line: 380 }, Setter { prop: "primitives:ComboBoxHelper.KeepInteriorCornersSquare", value: "true", line: 381 }, Setter { prop: "CornerRadius", value: "{ThemeResource ControlCornerRadius}", line: 382 }, Setter { prop: "ItemsPanel", value: "<element>", line: 383 }, Setter { prop: "Template", value: "<element>", line: 390 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 393, attrs: &[] },
        Named { name: "HeaderContentPresenter", tag: "ContentPresenter", line: 569, attrs: &[("Grid.Row", "0"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Content", "{TemplateBinding Header}"), ("ContentTemplate", "{TemplateBinding HeaderTemplate}"), ("FlowDirection", "{TemplateBinding FlowDirection}"), ("Foreground", "{ThemeResource ComboBoxHeaderForeground}"), ("FontWeight", "{ThemeResource ComboBoxHeaderThemeFontWeight}"), ("LineHeight", "20"), ("Margin", "{ThemeResource ComboBoxTopHeaderMargin}"), ("TextWrapping", "Wrap"), ("VerticalAlignment", "Top"), ("Visibility", "Collapsed"), ("x:DeferLoadStrategy", "Lazy")] },
        Named { name: "HighlightBackground", tag: "Border", line: 570, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Margin", "-4"), ("Background", "{ThemeResource ComboBoxBackgroundFocused}"), ("BorderBrush", "{ThemeResource ComboBoxBackgroundBorderBrushFocused}"), ("BorderThickness", "{StaticResource ComboBoxBackgroundBorderThicknessFocused}"), ("CornerRadius", "{StaticResource ComboBoxHiglightBorderCornerRadius}"), ("Opacity", "0")] },
        Named { name: "Background", tag: "Border", line: 571, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Translation", "0,0,1"), ("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Control.IsTemplateFocusTarget", "True"), ("MinWidth", "{ThemeResource ComboBoxThemeMinWidth}")] },
        Named { name: "Pill", tag: "Rectangle", line: 572, attrs: &[("Style", "{StaticResource ComboBoxItemPill}"), ("Margin", "1,0,0,0"), ("Grid.Row", "1"), ("Grid.Column", "0"), ("Opacity", "0"), ("RenderTransform", "CompositeTransform:x:Name=PillTransform;ScaleY=1")] },
        Named { name: "PillTransform", tag: "CompositeTransform", line: 574, attrs: &[("ScaleY", "1")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 577, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Foreground", "{TemplateBinding Foreground}"), ("Margin", "{TemplateBinding Padding}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}")] },
        Named { name: "PlaceholderTextBlock", tag: "TextBlock", line: 578, attrs: &[("Text", "{TemplateBinding PlaceholderText}"), ("Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForeground}}")] },
        Named { name: "EditableText", tag: "TextBox", line: 580, attrs: &[("Grid.Row", "1"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Style", "{TemplateBinding TextBoxStyle}"), ("Margin", "0,0,0,0"), ("Padding", "{ThemeResource ComboBoxEditableTextPadding}"), ("BorderBrush", "Transparent"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("PlaceholderText", "{TemplateBinding PlaceholderText}"), ("Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForeground}}"), ("Text", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=Text, Mode=TwoWay, UpdateSourceTrigger=PropertyChanged}"), ("Visibility", "Collapsed"), ("Header", "{TemplateBinding Header}"), ("AutomationProperties.Name", "{TemplateBinding AutomationProperties.Name}"), ("x:Load", "False"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "DropDownOverlay", tag: "Border", line: 581, attrs: &[("Grid.Row", "1"), ("Grid.Column", "1"), ("Background", "Transparent"), ("Margin", "4,4,4,4"), ("Visibility", "Collapsed"), ("CornerRadius", "{StaticResource ComboBoxDropDownButtonBackgroundCornerRadius}"), ("Width", "30"), ("HorizontalAlignment", "Right"), ("x:Load", "False")] },
        Named { name: "DropDownGlyph", tag: "controls:AnimatedIcon", line: 582, attrs: &[("controls:AnimatedIcon.State", "Normal"), ("MinHeight", "{ThemeResource ComboBoxMinHeight}"), ("Grid.Row", "1"), ("Grid.Column", "1"), ("IsHitTestVisible", "False"), ("Margin", "0,0,14,0"), ("Foreground", "{ThemeResource ComboBoxDropDownGlyphForeground}"), ("HorizontalAlignment", "Right"), ("VerticalAlignment", "Center"), ("AutomationProperties.AccessibilityView", "Raw"), ("Width", "12"), ("Height", "12"), ("FallbackIconSource", "controls:FontIconSource:Foreground={ThemeResource ComboBoxDropDownGlyphForeground};FontFamily={ThemeResource SymbolThemeFontFamily};FontSize=12;Glyph=\u{e70d}")] },
        Named { name: "DescriptionPresenter", tag: "ContentPresenter", line: 588, attrs: &[("Grid.Row", "2"), ("Grid.Column", "0"), ("Grid.ColumnSpan", "2"), ("Foreground", "{ThemeResource SystemControlDescriptionTextForegroundBrush}"), ("Content", "{TemplateBinding Description}"), ("x:Load", "False")] },
        Named { name: "Popup", tag: "Popup", line: 589, attrs: &[] },
        Named { name: "PopupBorder", tag: "Border", line: 590, attrs: &[("Background", "{ThemeResource ComboBoxDropDownBackground}"), ("BackgroundSizing", "InnerBorderEdge"), ("BorderBrush", "{ThemeResource ComboBoxDropDownBorderBrush}"), ("BorderThickness", "{ThemeResource ComboBoxDropdownBorderThickness}"), ("Margin", "0,-0.5,0,-1"), ("Padding", "{ThemeResource ComboBoxDropdownBorderPadding}"), ("HorizontalAlignment", "Stretch"), ("CornerRadius", "{ThemeResource OverlayCornerRadius}")] },
        Named { name: "ScrollViewer", tag: "ScrollViewer", line: 591, attrs: &[("Foreground", "{ThemeResource ComboBoxDropDownForeground}"), ("MinWidth", "{Binding RelativeSource={RelativeSource TemplatedParent}, Path=TemplateSettings.DropDownContentMinWidth}"), ("VerticalSnapPointsType", "OptionalSingle"), ("VerticalSnapPointsAlignment", "Near"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("IsHorizontalRailEnabled", "{TemplateBinding ScrollViewer.IsHorizontalRailEnabled}"), ("IsVerticalRailEnabled", "{TemplateBinding ScrollViewer.IsVerticalRailEnabled}"), ("IsDeferredScrollingEnabled", "{TemplateBinding ScrollViewer.IsDeferredScrollingEnabled}"), ("BringIntoViewOnFocusChange", "{TemplateBinding ScrollViewer.BringIntoViewOnFocusChange}"), ("ZoomMode", "Disabled"), ("AutomationProperties.AccessibilityView", "Raw")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 410, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 411, setters: &[("DropDownGlyph.(controls:AnimatedIcon.State)", "PointerOver")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "Background", line: 413, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "BorderBrush", line: 416, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 419, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxForegroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextBlock", prop: "Foreground", line: 422, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForegroundPointerOver}}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 430, setters: &[("DropDownGlyph.(controls:AnimatedIcon.State)", "Pressed")], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "Background", line: 432, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "BorderBrush", line: 435, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 438, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxForegroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextBlock", prop: "Foreground", line: 441, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForegroundPressed}}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 449, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "Background", line: 451, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Background", prop: "BorderBrush", line: 454, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "HeaderContentPresenter", prop: "Foreground", line: 457, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxHeaderForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 460, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxForegroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextBlock", prop: "Foreground", line: 463, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForegroundDisabled}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DropDownGlyph", prop: "Foreground", line: 466, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxDropDownGlyphForegroundDisabled}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "FocusStates", states: &[
            State { name: "Focused", line: 473, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "HighlightBackground", prop: "Opacity", line: 475, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "Pill", prop: "Opacity", line: 476, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 477, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxForegroundFocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextBlock", prop: "Foreground", line: 480, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForegroundFocused}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DropDownGlyph", prop: "Foreground", line: 483, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxDropDownGlyphForegroundFocused}", key_spline: "" }] },
            ] },
            State { name: "FocusedPressed", line: 488, setters: &[], anims: &[
                Anim { kind: "DoubleAnimation", target: "HighlightBackground", prop: "Opacity", line: 490, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimation", target: "Pill", prop: "Opacity", line: 491, frames: &[Frame { kind: "To", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 492, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxForegroundFocusedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PlaceholderTextBlock", prop: "Foreground", line: 495, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource ComboBoxPlaceHolderForegroundFocusedPressed}}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "DropDownGlyph", prop: "Foreground", line: 498, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxDropDownGlyphForegroundFocusedPressed}", key_spline: "" }] },
            ] },
            State { name: "Unfocused", line: 503, setters: &[], anims: &[
            ] },
            State { name: "PointerFocused", line: 504, setters: &[], anims: &[
            ] },
            State { name: "FocusedDropDown", line: 505, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "PopupBorder", prop: "Visibility", line: 507, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "", key_spline: "" }] },
            ] },
        ] },
        Group { name: "DropDownStates", states: &[
            State { name: "Opened", line: 518, setters: &[], anims: &[
                Anim { kind: "SplitOpenThemeAnimation", target: "", prop: "", line: 520, frames: &[Frame { kind: "?SplitOpenThemeAnimation", key_time: "", value: "", key_spline: "" }] },
            ] },
            State { name: "Closed", line: 523, setters: &[], anims: &[
                Anim { kind: "SplitCloseThemeAnimation", target: "", prop: "", line: 525, frames: &[Frame { kind: "?SplitCloseThemeAnimation", key_time: "", value: "", key_spline: "" }] },
            ] },
        ] },
        Group { name: "EditableModeStates", states: &[
            State { name: "TextBoxFocused", line: 530, setters: &[("DropDownGlyph.Foreground", "{ThemeResource ComboBoxEditableDropDownGlyphForeground}")], anims: &[
            ] },
            State { name: "TextBoxFocusedOverlayPointerOver", line: 535, setters: &[("DropDownGlyph.Foreground", "{ThemeResource ComboBoxEditableDropDownGlyphForeground}"), ("DropDownOverlay.Background", "{ThemeResource ComboBoxDropDownBackgroundPointerOver}")], anims: &[
            ] },
            State { name: "TextBoxFocusedOverlayPressed", line: 541, setters: &[("DropDownGlyph.Foreground", "{ThemeResource ComboBoxEditableDropDownGlyphForeground}"), ("DropDownOverlay.Background", "{ThemeResource ComboBoxFocusedDropDownBackgroundPointerPressed}")], anims: &[
            ] },
            State { name: "TextBoxOverlayPointerOver", line: 547, setters: &[("DropDownOverlay.Background", "{ThemeResource ComboBoxDropDownBackgroundPointerOver}")], anims: &[
            ] },
            State { name: "TextBoxOverlayPressed", line: 552, setters: &[("DropDownOverlay.Background", "{ThemeResource ComboBoxDropDownBackgroundPointerPressed}")], anims: &[
            ] },
            State { name: "TextBoxUnfocused", line: 557, setters: &[], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultComboBoxItemStyle` — controls/dev/ComboBox/ComboBox_themeresources.xaml:602
pub static STYLE_B_COMBOBOXITEM: StyleDef = StyleDef {
    key: "DefaultComboBoxItemStyle", file: "controls/dev/ComboBox/ComboBox_themeresources.xaml", line: 602, based_on: None,
    setters: &[Setter { prop: "Foreground", value: "{ThemeResource ComboBoxItemForeground}", line: 603 }, Setter { prop: "Background", value: "{ThemeResource ComboBoxItemBackground}", line: 604 }, Setter { prop: "TabNavigation", value: "Local", line: 605 }, Setter { prop: "Padding", value: "{ThemeResource ComboBoxItemThemePadding}", line: 606 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 607 }, Setter { prop: "UseSystemFocusVisuals", value: "True", line: 608 }, Setter { prop: "FocusVisualMargin", value: "-3", line: 609 }, Setter { prop: "CornerRadius", value: "{StaticResource ComboBoxItemCornerRadius}", line: 610 }, Setter { prop: "Template", value: "<element>", line: 611 }],
    named: &[
        Named { name: "LayoutRoot", tag: "Grid", line: 614, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Margin", "5,2,5,2"), ("CornerRadius", "{TemplateBinding CornerRadius}"), ("Control.IsTemplateFocusTarget", "True")] },
        Named { name: "Pill", tag: "Rectangle", line: 759, attrs: &[("Style", "{StaticResource ComboBoxItemPill}"), ("Grid.Row", "1"), ("Grid.Column", "0"), ("Opacity", "0"), ("RenderTransform", "CompositeTransform:x:Name=PillTransform;ScaleY=1")] },
        Named { name: "PillTransform", tag: "CompositeTransform", line: 761, attrs: &[("ScaleY", "1")] },
        Named { name: "ContentPresenter", tag: "ContentPresenter", line: 764, attrs: &[("Content", "{TemplateBinding Content}"), ("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("ContentTemplate", "{TemplateBinding ContentTemplate}"), ("Foreground", "{TemplateBinding Foreground}"), ("HorizontalAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalAlignment", "{TemplateBinding VerticalContentAlignment}"), ("Margin", "{TemplateBinding Padding}")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 617, setters: &[], anims: &[
            ] },
            State { name: "PointerOver", line: 618, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 620, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 623, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 626, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundPointerOver}", key_spline: "" }] },
            ] },
            State { name: "Disabled", line: 631, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 633, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 636, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 639, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundDisabled}", key_spline: "" }] },
            ] },
            State { name: "Pressed", line: 644, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 646, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 649, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 652, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundPressed}", key_spline: "" }] },
            ] },
            State { name: "Selected", line: 657, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Pill", prop: "Opacity", line: 659, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 662, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundSelected}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 665, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushSelected}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 668, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundSelected}", key_spline: "" }] },
            ] },
            State { name: "SelectedUnfocused", line: 673, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Pill", prop: "Opacity", line: 675, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 678, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundSelectedUnfocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 681, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushSelectedUnfocused}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 684, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundSelectedUnfocused}", key_spline: "" }] },
            ] },
            State { name: "SelectedDisabled", line: 689, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Pill", prop: "Opacity", line: 691, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 694, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundSelectedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 697, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushSelectedDisabled}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 700, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundSelectedDisabled}", key_spline: "" }] },
            ] },
            State { name: "SelectedPointerOver", line: 705, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Pill", prop: "Opacity", line: 707, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 710, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundSelectedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 713, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushSelectedPointerOver}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 716, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundSelectedPointerOver}", key_spline: "" }] },
            ] },
            State { name: "SelectedPressed", line: 721, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "Pill", prop: "Opacity", line: 723, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "1", key_spline: "" }] },
                Anim { kind: "DoubleAnimationUsingKeyFrames", target: "PillTransform", prop: "ScaleY", line: 726, frames: &[Frame { kind: "SplineDoubleKeyFrame", key_time: "{StaticResource ComboBoxItemScaleAnimationDuration}", value: "{StaticResource ComboBoxItemPillMinScale}", key_spline: "0,0,0,1" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "Background", line: 729, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBackgroundSelectedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "LayoutRoot", prop: "BorderBrush", line: 732, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemBorderBrushSelectedPressed}", key_spline: "" }] },
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Foreground", line: 735, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemForegroundSelectedPressed}", key_spline: "" }] },
            ] },
        ] },
        Group { name: "InputModeStates", states: &[
            State { name: "InputModeDefault", line: 742, setters: &[], anims: &[
            ] },
            State { name: "TouchInputMode", line: 743, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Margin", line: 745, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemThemeTouchPadding}", key_spline: "" }] },
            ] },
            State { name: "GameControllerInputMode", line: 750, setters: &[], anims: &[
                Anim { kind: "ObjectAnimationUsingKeyFrames", target: "ContentPresenter", prop: "Margin", line: 752, frames: &[Frame { kind: "DiscreteObjectKeyFrame", key_time: "0", value: "{ThemeResource ComboBoxItemThemeGameControllerPadding}", key_spline: "" }] },
            ] },
        ] },
    ],
};
/// Style `ComboBoxTextBoxStyle` — controls/dev/ComboBox/ComboBox_themeresources.xaml:770
pub static STYLE_B_COMBOBOX_TEXTBOX: StyleDef = StyleDef {
    key: "ComboBoxTextBoxStyle", file: "controls/dev/ComboBox/ComboBox_themeresources.xaml", line: 770, based_on: None,
    setters: &[Setter { prop: "Template", value: "<element>", line: 771 }],
    named: &[
        Named { name: "BorderElement", tag: "Border", line: 806, attrs: &[("Background", "{TemplateBinding Background}"), ("BorderBrush", "{TemplateBinding BorderBrush}"), ("BorderThickness", "{TemplateBinding BorderThickness}"), ("Control.IsTemplateFocusTarget", "True"), ("CornerRadius", "{TemplateBinding CornerRadius}")] },
        Named { name: "ContentElement", tag: "ScrollViewer", line: 807, attrs: &[("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("HorizontalScrollMode", "{TemplateBinding ScrollViewer.HorizontalScrollMode}"), ("HorizontalScrollBarVisibility", "{TemplateBinding ScrollViewer.HorizontalScrollBarVisibility}"), ("VerticalScrollMode", "{TemplateBinding ScrollViewer.VerticalScrollMode}"), ("VerticalScrollBarVisibility", "{TemplateBinding ScrollViewer.VerticalScrollBarVisibility}"), ("IsHorizontalRailEnabled", "{TemplateBinding ScrollViewer.IsHorizontalRailEnabled}"), ("IsVerticalRailEnabled", "{TemplateBinding ScrollViewer.IsVerticalRailEnabled}"), ("IsDeferredScrollingEnabled", "{TemplateBinding ScrollViewer.IsDeferredScrollingEnabled}"), ("IsTabStop", "False"), ("ZoomMode", "Disabled"), ("AutomationProperties.AccessibilityView", "Raw")] },
        Named { name: "PlaceholderTextContentPresenter", tag: "TextBlock", line: 808, attrs: &[("Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForeground}}"), ("Margin", "{TemplateBinding BorderThickness}"), ("Padding", "{TemplateBinding Padding}"), ("Text", "{TemplateBinding PlaceholderText}"), ("TextAlignment", "{TemplateBinding TextAlignment}"), ("TextWrapping", "{TemplateBinding TextWrapping}"), ("IsHitTestVisible", "False")] },
    ],
    groups: &[
        Group { name: "CommonStates", states: &[
            State { name: "Normal", line: 777, setters: &[], anims: &[
            ] },
            State { name: "Disabled", line: 778, setters: &[("BorderElement.Background", "{ThemeResource TextControlBackgroundDisabled}"), ("BorderElement.BorderBrush", "{ThemeResource TextControlBorderBrushDisabled}"), ("ContentElement.Foreground", "{ThemeResource TextControlForegroundDisabled}"), ("PlaceholderTextContentPresenter.Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundDisabled}}")], anims: &[
            ] },
            State { name: "PointerOver", line: 786, setters: &[("BorderElement.Background", "{ThemeResource TextControlBackgroundPointerOver}"), ("BorderElement.BorderBrush", "{ThemeResource TextControlBorderBrushPointerOver}"), ("ContentElement.Foreground", "{ThemeResource TextControlForegroundPointerOver}"), ("PlaceholderTextContentPresenter.Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundPointerOver}}")], anims: &[
            ] },
            State { name: "Focused", line: 794, setters: &[("BorderElement.Background", "{ThemeResource TextControlBackgroundFocused}"), ("BorderElement.BorderBrush", "{ThemeResource TextControlBorderBrushFocused}"), ("BorderElement.BorderThickness", "{ThemeResource TextControlBorderThemeThicknessFocused}"), ("ContentElement.Foreground", "{ThemeResource TextControlForegroundFocused}"), ("ContentElement.RequestedTheme", "Light"), ("PlaceholderTextContentPresenter.Foreground", "{Binding PlaceholderForeground, RelativeSource={RelativeSource TemplatedParent}, TargetNullValue={ThemeResource TextControlPlaceholderForegroundFocused}}")], anims: &[
            ] },
        ] },
    ],
};
/// Style `DefaultListViewItemStyle` — controls/dev/CommonStyles/ListViewItem_themeresources.xaml:234
pub static STYLE_B_LISTVIEWITEM: StyleDef = StyleDef {
    key: "DefaultListViewItemStyle", file: "controls/dev/CommonStyles/ListViewItem_themeresources.xaml", line: 234, based_on: None,
    setters: &[Setter { prop: "FontFamily", value: "{ThemeResource ContentControlThemeFontFamily}", line: 235 }, Setter { prop: "FontSize", value: "{ThemeResource ControlContentThemeFontSize}", line: 236 }, Setter { prop: "Background", value: "{ThemeResource ListViewItemBackground}", line: 237 }, Setter { prop: "Foreground", value: "{ThemeResource ListViewItemForeground}", line: 238 }, Setter { prop: "TabNavigation", value: "Local", line: 239 }, Setter { prop: "IsHoldingEnabled", value: "True", line: 240 }, Setter { prop: "Padding", value: "16,0,12,0", line: 241 }, Setter { prop: "HorizontalContentAlignment", value: "Stretch", line: 242 }, Setter { prop: "VerticalContentAlignment", value: "Center", line: 243 }, Setter { prop: "MinWidth", value: "{ThemeResource ListViewItemMinWidth}", line: 244 }, Setter { prop: "MinHeight", value: "{ThemeResource ListViewItemMinHeight}", line: 245 }, Setter { prop: "AllowDrop", value: "False", line: 246 }, Setter { prop: "UseSystemFocusVisuals", value: "True", line: 247 }, Setter { prop: "FocusVisualMargin", value: "1", line: 248 }, Setter { prop: "FocusVisualPrimaryBrush", value: "{ThemeResource ListViewItemFocusVisualPrimaryBrush}", line: 249 }, Setter { prop: "FocusVisualPrimaryThickness", value: "2", line: 250 }, Setter { prop: "FocusVisualSecondaryBrush", value: "{ThemeResource ListViewItemFocusVisualSecondaryBrush}", line: 251 }, Setter { prop: "FocusVisualSecondaryThickness", value: "1", line: 252 }, Setter { prop: "Template", value: "<element>", line: 253 }],
    named: &[
        Named { name: "Root", tag: "ListViewItemPresenter", line: 256, attrs: &[("ContentTransitions", "{TemplateBinding ContentTransitions}"), ("Control.IsTemplateFocusTarget", "True"), ("FocusVisualMargin", "{TemplateBinding FocusVisualMargin}"), ("FocusVisualPrimaryBrush", "{TemplateBinding FocusVisualPrimaryBrush}"), ("FocusVisualPrimaryThickness", "{TemplateBinding FocusVisualPrimaryThickness}"), ("FocusVisualSecondaryBrush", "{TemplateBinding FocusVisualSecondaryBrush}"), ("FocusVisualSecondaryThickness", "{TemplateBinding FocusVisualSecondaryThickness}"), ("SelectionCheckMarkVisualEnabled", "{ThemeResource ListViewItemSelectionCheckMarkVisualEnabled}"), ("CheckBrush", "{ThemeResource ListViewItemCheckBrush}"), ("CheckBoxBrush", "{ThemeResource ListViewItemCheckBoxBrush}"), ("DragBackground", "{ThemeResource ListViewItemDragBackground}"), ("DragForeground", "{ThemeResource ListViewItemDragForeground}"), ("FocusBorderBrush", "{ThemeResource ListViewItemFocusBorderBrush}"), ("FocusSecondaryBorderBrush", "{ThemeResource ListViewItemFocusSecondaryBorderBrush}"), ("PlaceholderBackground", "{ThemeResource ListViewItemPlaceholderBackground}"), ("PointerOverBackground", "{ThemeResource ListViewItemBackgroundPointerOver}"), ("PointerOverForeground", "{ThemeResource ListViewItemForegroundPointerOver}"), ("SelectedBackground", "{ThemeResource ListViewItemBackgroundSelected}"), ("SelectedForeground", "{ThemeResource ListViewItemForegroundSelected}"), ("SelectedPointerOverBackground", "{ThemeResource ListViewItemBackgroundSelectedPointerOver}"), ("PressedBackground", "{ThemeResource ListViewItemBackgroundPressed}"), ("SelectedPressedBackground", "{ThemeResource ListViewItemBackgroundSelectedPressed}"), ("DisabledOpacity", "{ThemeResource ListViewItemDisabledThemeOpacity}"), ("DragOpacity", "{ThemeResource ListViewItemDragThemeOpacity}"), ("ReorderHintOffset", "{ThemeResource ListViewItemReorderHintThemeOffset}"), ("HorizontalContentAlignment", "{TemplateBinding HorizontalContentAlignment}"), ("VerticalContentAlignment", "{TemplateBinding VerticalContentAlignment}"), ("ContentMargin", "{TemplateBinding Padding}"), ("CheckMode", "{ThemeResource ListViewItemCheckMode}"), ("CornerRadius", "{ThemeResource ListViewItemCornerRadius}"), ("CheckPressedBrush", "{ThemeResource ListViewItemCheckPressedBrush}"), ("CheckDisabledBrush", "{ThemeResource ListViewItemCheckDisabledBrush}"), ("CheckBoxPointerOverBrush", "{ThemeResource ListViewItemCheckBoxPointerOverBrush}"), ("CheckBoxPressedBrush", "{ThemeResource ListViewItemCheckBoxPressedBrush}"), ("CheckBoxDisabledBrush", "{ThemeResource ListViewItemCheckBoxDisabledBrush}"), ("CheckBoxSelectedBrush", "{ThemeResource ListViewItemCheckBoxSelectedBrush}"), ("CheckBoxSelectedPointerOverBrush", "{ThemeResource ListViewItemCheckBoxSelectedPointerOverBrush}"), ("CheckBoxSelectedPressedBrush", "{ThemeResource ListViewItemCheckBoxSelectedPressedBrush}"), ("CheckBoxSelectedDisabledBrush", "{ThemeResource ListViewItemCheckBoxSelectedDisabledBrush}"), ("CheckBoxBorderBrush", "{ThemeResource ListViewItemCheckBoxBorderBrush}"), ("CheckBoxPointerOverBorderBrush", "{ThemeResource ListViewItemCheckBoxPointerOverBorderBrush}"), ("CheckBoxPressedBorderBrush", "{ThemeResource ListViewItemCheckBoxPressedBorderBrush}"), ("CheckBoxDisabledBorderBrush", "{ThemeResource ListViewItemCheckBoxDisabledBorderBrush}"), ("CheckBoxCornerRadius", "{ThemeResource ListViewItemCheckBoxCornerRadius}"), ("SelectionIndicatorCornerRadius", "{ThemeResource ListViewItemSelectionIndicatorCornerRadius}"), ("SelectionIndicatorVisualEnabled", "{ThemeResource ListViewItemSelectionIndicatorVisualEnabled}"), ("SelectionIndicatorBrush", "{ThemeResource ListViewItemSelectionIndicatorBrush}"), ("SelectionIndicatorPointerOverBrush", "{ThemeResource ListViewItemSelectionIndicatorPointerOverBrush}"), ("SelectionIndicatorPressedBrush", "{ThemeResource ListViewItemSelectionIndicatorPressedBrush}"), ("SelectionIndicatorDisabledBrush", "{ThemeResource ListViewItemSelectionIndicatorDisabledBrush}"), ("SelectedDisabledBackground", "{ThemeResource ListViewItemBackgroundSelectedDisabled}")] },
    ],
    groups: &[
    ],
};
/// 全部样式（gen::style_by_key 查找用）：主线 STYLES 在前，其后为各分支清单中的样式
pub static ALL_STYLES: &[&StyleDef] = &[&STYLE_BUTTON_DEFAULT, &STYLE_BUTTON_ACCENT, &STYLE_CONTENT_DIALOG, &STYLE_SETTINGS_CARD, &STYLE_EXPANDER, &STYLE_EXPANDER_HEADER_DOWN, &STYLE_TOGGLEBUTTON_DEFAULT, &STYLE_SETTINGS_EXPANDER, &STYLE_SETTINGS_EXPANDER_ITEM, &STYLE_SETTINGS_EXPANDER_ITEM_CLICKABLE, &STYLE_SETTINGS_EXPANDER_EXPANDER, &STYLE_SETTINGS_EXPANDER_HEADER_DOWN, &STYLE_NAVVIEW, &STYLE_NAVVIEW_ITEM, &STYLE_NAV_ITEM_PRESENTER_LEFT, &STYLE_NAV_PANE_TOGGLE, &STYLE_SPLITVIEW, &STYLE_NAV_BACK_BUTTON, &STYLE_NAV_HEADER, &STYLE_HYPERLINK_BUTTON, &STYLE_SCROLLBAR, &STYLE_SCROLLVIEWER, &STYLE_PROGRESS_RING, &STYLE_INFOBAR, &STYLE_INFOBAR_CLOSE_BUTTON, &STYLE_TOGGLESWITCH, &STYLE_CBF_APPBARBUTTON_BASE, &STYLE_CBF_APPBARBUTTON, &STYLE_CBF_OVERFLOW_PRESENTER, &STYLE_CHECKBOX_DEFAULT, &STYLE_TEXTBOX_DEFAULT, &STYLE_TEXTBOX_DELETE_BUTTON, &STYLE_TEXT_BASE, &STYLE_TEXT_BODY, &STYLE_TEXT_BODY_STRONG, &STYLE_TEXT_CAPTION, &STYLE_TEXT_SUBTITLE, &STYLE_TEXT_TITLE, &STYLE_B_SLIDER, &STYLE_B_SLIDER_THUMB, &STYLE_B_TOOLTIP, &STYLE_B_REPEATBUTTON, &STYLE_B_PROGRESSBAR, &STYLE_B_RATING, &STYLE_B_NUMBERBOX, &STYLE_B_NUMBERBOX_SPIN, &STYLE_B_NUMBERBOX_POPUP_SPIN, &STYLE_B_NUMBERBOX_TEXTBOX, &STYLE_B_RADIOBUTTON, &STYLE_B_COMBOBOX, &STYLE_B_COMBOBOXITEM, &STYLE_B_COMBOBOX_TEXTBOX, &STYLE_B_LISTVIEWITEM];
