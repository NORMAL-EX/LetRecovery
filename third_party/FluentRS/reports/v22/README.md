# v22 验证记录

全部场景都在 headless 里按真实合成路径跑：`fluent-gallery --shots`，单个场景用 `FLUENT_SCENARIO=<名字>_light|_dark`。
每个场景都开着逐帧校验：每帧把局部重绘的结果和整帧合成逐像素比较，同时检查显卡缓存镜像。下面所有场景的不一致数都是 0。
场景默认 100% 缩放，窗口 1180×760。

## 新控件：按钮一族与面包屑（menus_light / menus_dark）

| 检查项 | 结果 | 截图 |
|---|---|---|
| ToggleButton 点击切换 | “倾斜”变为选中，说明文字同步 | menus_page.png |
| DropDownButton 打开菜单 | 边框从一半高度长到全高，内容贴着下边滑出 | menu_open_frames.png（60 / 120 / 250 ms） |
| 菜单键盘操作 | ↓ 两次跳过分隔线，Enter 选中“修复引导” | menu_keyboard.png、menu_keyboard_dark.png |
| SplitButton | 点主按钮触发 clicked；点箭头打开菜单，↑ + Enter 选中最后一项 | split_open.png |
| 点菜单外面 | 菜单关闭，这次点击不传给下面的控件（PASS） | — |
| 面包屑放不下 | 开头变成“…”，下拉里按倒序列出被收起的段；↓ + Enter 选中“本地磁盘 (C:)” | breadcrumb_ellipsis.png |
| 点面包屑中间一段 | 路径截到那一段 | — |

### 开销

| 操作 | 页面重画 | 菜单层重画 |
|---|---|---|
| 打开菜单（含 250 ms 动画） | 共 13 帧有重画，单帧最多 3 200 像素，也就是按钮自身那块（80×40）。按下 / 松开的 83 ms 底色过渡重画整个按钮，之后箭头动画只重画 16×16 | 只在打开时画一次（176×201 = 35 376 像素）；动画期间每帧只改裁剪和位移 |
| 菜单里悬停换一项 | 19 472 像素：按钮的离开过渡加箭头动画 | 每换一项重画一次整个菜单层（35 376 像素） |
| 面包屑悬停连换两段 | 7 548 像素，只重画涉及的两段；整条重画要 13 328 像素 | — |

更正：上一条计划里我写的是“菜单悬停只重画那一项”，实际做法是重画整个菜单小层（100% 时约 3.5 万像素）。菜单层很小，而且只在悬停项变化时才重画一次。

## LetRecovery 补丁 0003（lr3_light / lr3_dark）

| 内容 | 结果 | 截图 |
|---|---|---|
| 紧凑开关 `toggle(..).compact()` | 宽 66（不再占 154 的 MinWidth），高 36（CTK 的 Height 36），开关贴右，开 / 关文字在左 | compact_toggle.png |
| 隐藏页面 `set_hidden_pages` | 打开后导航栏隐藏第 2、3、4 页（PASS）；切到隐藏页被拒绝（PASS）；关闭后全部恢复（PASS） | hidden_pages.png |
| 纯文字对话框滚动 | 可滚动 326；滚轮 3 格滚到 144（PASS） | long_dialog_scrolled.png |
| 页眉面包屑 `page_breadcrumb` | 进入两级后显示三级；点第一级回到第一级（PASS） | page_crumbs.png、page_crumbs_dark.png、page_crumbs_back.png |

## 按官方重做的三处

| 内容 | 依据 | 截图 |
|---|---|---|
| 页眉面包屑 | BreadcrumbBar.xaml / BreadcrumbBar_themeresources.xaml，页眉用法的资源覆盖照微软 Dev Home 的 src/Styles/BreadcrumbBar.xaml | page_crumbs*.png |
| 页面里的面包屑 | 分隔符颜色固定为 BreadcrumbBarNormalForegroundBrush；最后一项固定为 CurrentNormal；下拉里按 → 回到“…”右边那一级 | breadcrumb_ellipsis.png |
| 超链接 | 直接用 DefaultHyperlinkButtonStyle 的模板画：ButtonPadding 11,5,11,6 加 1 像素透明边框，高 32，和按钮一样 | hyperlink.png（上浅色、下深色） |
| 表格外框 | 与 `ui.card` 共用同一个绘制函数：ControlCornerRadius 圆角、CardStrokeColorDefaultBrush 1 像素描边 | table_frame.png |

## 其余检查

- 全部 26 个场景（浅色，部分加深色）：逐帧校验 0 不一致，所有 PASS 项都通过。
- 全套截图（11 项判定）：全部通过。和 v21 比：
  - 所有卡片的圆角变成 4；
  - 导航栏多了“按钮与菜单”一项；
  - 表格外框、超链接、对话框页的新按钮、设置页的新卡片有变化。
  - 没有其他差异。
- 旧场景校验：`--verify-regions` 5840 块 0 不一致；`--verify-incremental` 5068 步 0；`--verify-resize` 318 步 0；`--verify-ink` 192 次 0。
- Windows 版（x86_64-win7-windows-msvc，静态 CRT）编译通过；导入检查没有高于 Win7 的必需或静态导入。新用到的 IsZoomed 在可选表里，Win2000 起就有。
- `cargo +1.88.0 check`：x86_64-pc-windows-msvc（--bins --lib）和 Linux（--all-targets）都通过，没有警告。
