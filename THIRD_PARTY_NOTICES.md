# 第三方组件 / Third-Party Components

LetRecovery 自身的许可证见 [LICENSE](LICENSE)。下列组件随新界面（`next-ui`）编入正常端程序，
各自保留原有许可证。随发布包分发的第三方二进制文件见 [docs/THIRD_PARTY_BINARIES.md](docs/THIRD_PARTY_BINARIES.md)。

LetRecovery's own license is in [LICENSE](LICENSE). The components below are compiled into the
normal-endpoint program for the new interface (`next-ui`) and keep their own licenses. Bundled
third-party binaries are listed in [docs/THIRD_PARTY_BINARIES.md](docs/THIRD_PARTY_BINARIES.md).

| 组件 / Component | 用途 / Purpose | 许可证 / License |
| --- | --- | --- |
| FluentRS（`third_party/FluentRS`） | 界面库 / UI library | MIT — Copyright (c) 2026 FluentRS contributors；所含字体、图标与 WinUI 数据见 [third_party/FluentRS/THIRD_PARTY_NOTICES.md](third_party/FluentRS/THIRD_PARTY_NOTICES.md) |
| Microsoft Fluent Emoji（`next-ui/assets/emoji`） | 主页 emoji / Home-page emoji | MIT — Copyright (c) Microsoft Corporation，见 [next-ui/assets/emoji/LICENSE](next-ui/assets/emoji/LICENSE) |
| dashboard-icons（构建时下载，见 `next-ui/build.rs`） | 系统镜像的 Windows 标志，用来说明镜像是哪个版本 / Windows logos that identify system images | Apache-2.0 — homarr-labs；Windows 与 Windows 标志是 Microsoft 的商标 / Windows and the Windows logo are trademarks of Microsoft |
| resvg, usvg, svgtypes, simplecss, kurbo | SVG 渲染 / SVG rendering | Apache-2.0 OR MIT |
| tiny-skia, tiny-skia-path | 光栅化 / Rasterization | BSD-3-Clause |
| rustybuzz | 文字排版 / Text shaping | MIT |
| ttf-parser, roxmltree, polycool, data-url, flate2, unicode-script | 字体、XML 与数据解析 / Font, XML and data parsing | MIT OR Apache-2.0 |
| unicode-bidi-mirroring, unicode-ccc | Unicode 数据 / Unicode data | MIT OR Apache-2.0 |
| unicode-properties | Unicode 数据 / Unicode data | (MIT OR Apache-2.0) AND Unicode-3.0 |
| imagesize, strict-num, core_maths, libm | 辅助库 / Utilities | MIT |
