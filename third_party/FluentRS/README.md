# Fluent RS —— WinUI 3 (Fluent 2) 视觉与动画复刻（Rust）· 垂直切片：Button / CheckBox / TextBox

## 唯一依据
- 样式/动画：microsoft-ui-xaml @ `1ca29b7d1c7ccc527ede3d458315ee70afb5f294`（2026-11-28，MIT）。
  - `tools/extract_tokens.py` 解析 XAML → `crates/fluent/src/gen/tokens.rs`（444 个资源 × 浅/深色、10 个样式、全部视觉状态，每个值带"文件:行"解析链；
    完整出处表见 `reports/tokens_provenance.md`）。
  - `tools/extract_tokens.py` 另生成模板内局部资源表 `LOCALRES_*`（如 InfoBar 关闭按钮的 Button.Resources）。
  - `tools/lottie2rs.py` 把 `AnimatedAcceptVisualSource.cpp`（CheckBox 勾选绘制动画，LottieGen 生成）逐项转为 `gen/anim_accept.rs`。
  - 框架行为按源码逐行移植并在代码注释标出处：圆角边框几何（geometry.cpp:895）、布局取整（uielement.cpp:4886、TextBlock.cpp:1730、Border.cpp:392）、
    焦点框（FocusRectManager.cpp）、BrushTransition（SharedTransitionAnimations.cpp / WUCBrushManager.cpp）、AnimatedIcon 状态机（AnimatedIcon.cpp）、
    三态切换（ToggleButton_Partial.cpp）、CheckBox 状态名（CheckBox_Partial.cpp）、TextBox 删除按钮条件（TextBox.cpp）。

## 图标（Segoe Fluent Icons 不可随包分发的替代方案）
三级，按顺序取第一个可用：
1. **AnimatedVisual 图标**（勾选、展开箭头、汉堡、设置、返回）：用 microsoft-ui-xaml 源码中的矢量几何（MIT），任何系统都与原版一致。
2. **系统已装 Segoe Fluent Icons**（Win11 自带）：运行时按 `%WINDIR%\Fonts\SegoeIcons.ttf` 路径读取原字形——不随包分发，与原版一致。
3. **否则**（Win7 / 8.1 / 未装该字体的 Win10 / WinPE）：随包的矢量 `gen/icons_ext.rs`，取自 **LRICONS**，一个码位一份，图形和在字框里的位置
   与系统字体对应，由 LetRecovery 的 `next-ui/tools/gen_icons.py` 生成，只有实际用到的字形（LetRecovery 补丁 0009；以前是
   Fluent UI System Icons 按 12/16/20/24 各一份，和系统字体不是同一套图形）。
- **SymbolIcon 码位**：WinUI 的 SymbolIcon 先经 CSymbolIcon::ConvertSymbolValueToGlyph 把旧码位换成新码位再取字形（icon.cpp:461，如 Cancel 0xE10A → 0xE711）；
  `symbol_glyph()`（`gen/icons.rs`）由该源码生成，导航栏、右键菜单、InfoBar 关闭按钮都先转换（v10 起）。
- **InfoBar 状态图标**：系统字形是底圆 + 符号两层；回退时用实心圆 + 取自"圆 + 镂空符号"图标的镂空部分，同样两层叠放。

## 渲染与兼容
- 只重绘变化的区域（v11）：控件视觉指纹不变就不画；变了只重绘该控件所在区域，结果与整帧绘制逐位一致（fluent-headless --verify-regions）。空闲零开销。
- 光栅：只用 tiny-skia（CPU），headless 校验与实机是同一份像素。合成与呈现（v16 wip4）：有硬件显卡驱动 → Direct2D（ID2D1HwndRenderTarget）把底层 / 页面缓存 / 顶层三层位图按整像素合成并呈现（gpu.rs）；没有（第一个适配器是 Microsoft Basic Render Driver、或硬件渲染目标创建失败）或 `--renderer=cpu` → CPU 合成 + 32bpp DIB + StretchDIBits。GPU 合成在半透明边缘可能与 CPU 合成差 1 个色阶。
- 页面缓存（v16 wip4）：页面控件按页面局部坐标排版、整页光栅一次；滚动、改窗口大小、切换导航模式只改合成偏移（对齐物理像素），只有外观变了的控件重画它那一块。
- 系统 DLL：exe 只静态导入 kernel32；user32/gdi32/dwmapi/shcore/imm32/ntdll/d2d1/dxgi 全部运行期按 System32 全路径加载，缺失即降级。
- 字体：Segoe UI Variable（Win11）→ Segoe UI（Win7–10）→ 随包 Selawik（OFL，微软开源的 Segoe UI 替代）；CJK：YaHei UI → YaHei → SimSun。全部按文件路径读取，不读注册表；Windows 上以只读方式映射文件（CreateFileMapping / MapViewOfFile），与系统字体缓存共用页面，不占进程私有内存（v20）。
- DWM：Win11 圆角偏好、深色标题栏（Win10 1809+）、Mica（Win11 22H2+，可开关）；DWM 不可用 → 纯色背景，客户区布局不变。
- DPI：清单声明 PerMonitorV2/PerMonitor/System；WM_DPICHANGED 动态重排；布局取整按 WinUI 规则对齐物理像素。

## 强调色
默认：Windows 11 25H2 默认强调色 Blue **#0078D4**（依据：你提供的 https://gist.github.com/colettesnow/8ae372989f3ddbbf62f07784db8186d4 ）。
该表只给基色；Light1–3/Dark1–3 沿用上游源码 SystemThemingInterop.cpp:226-237。用 refcap 导出本机 accent.txt 可得到真实 7 色。

## 运行参数（fluent-demo.exe）
`--theme=dark` · `--accent=#基色,#L1,#L2,#L3,#D1,#D2,#D3` · `--no-mica` · `--force-no-dwm` · `--simulate-missing=dwmapi.dll,imm32.dll,shcore.dll` · `--no-animations` · `--renderer=cpu`（不用 GPU 合成）

## 自动对比
`fluent-headless --controls <目录>`（本库 264 张）＋ `tools/refcap`（WinUI 3 参考，未验证）＋ `tools/compare.py`（差异报告）。
另有 `--verify-regions` / `--verify-incremental` / `--verify-resize`（局部重绘与整帧逐像素一致）、`--verify-ink`（控件墨迹不得超出其绘制范围，否则会重叠且局部重绘时被截断）、`--perf-scroll`（滚动每帧耗时：CPU 路径 / GPU 路径在 CPU 上的部分 / 旧方式）、`--nav-scroll-shot <目录>`（导航菜单滚动截图）。

## 构建
- Linux 交叉：`tools/build-win.sh`（nightly + rust-src + xwin）。Windows 原生：VS Build Tools 后 `cargo +nightly build --release -Zbuild-std=std,panic_abort --target x86_64-win7-windows-msvc`。
- 离屏渲染（任何平台）：`cargo +nightly run --release --bin fluent-headless -- out/`（`FLUENT_FONT_DIR` 指定字体目录）。


## 扩展点（v16 起，供并行分支合并）
- 通用控件接口 `crates/fluent/src/ext.rs`（`Control` / `PageDef`）+ 场景 `W::Ext`；浮层（Popup）、单选组、滚轮、焦点请求均由场景统一处理。ToggleSwitch 已改为经此接口接入（控件图、局部重绘三套校验不变）。
- 并行分支目录 `crates/fluent/src/ext_b/`（约定见其中 README.md）；资源 / 图标清单 `ext_b/tokens.manifest`、`ext_b/icons.manifest` 由 `tools/extract_tokens.py`、`tools/build_icons.py` 读取，合并后生成文件冲突时重跑脚本即可。
- 迭代构建：`cargo build --profile fast --bin fluent-headless`（不做 fat LTO，出图与 release 逐像素一致，交付前以 release 复核）。

## 第三方来源
- microsoft-ui-xaml（MIT）：控件样式与动画数值来源。
- Windows Community Toolkit（MIT，© .NET Foundation and Contributors）：SettingsCard 样式与行为，副本见 upstream/ctk/。
- LRICONS（无版权，可随意使用）：无 Segoe Fluent Icons 时的图标回退。
- Selawik（SIL OFL 1.1）：无 Segoe UI 时的字体回退。

## 许可证
FluentRS 以 MIT 许可证发布（见 LICENSE）。第三方设计数据来源、随包资源与静态链接 crate 的许可证见 THIRD_PARTY_NOTICES.md
（由 tools/gen_notices.py 生成；上游许可证副本在 upstream/licenses/）。
