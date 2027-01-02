# v23 截图与测量

全部场景都在 headless 里按真实合成路径跑：`fluent-gallery --shots`，单个场景用 `FLUENT_SCENARIO=<名字>_light|_dark`。
- 每个场景都开着逐帧校验：每帧把局部重绘的结果和整帧合成逐像素比较，同时检查显卡缓存镜像。
- 下面所有场景的不一致数都是 0。
- 默认 100% 缩放，窗口 1180×760。

## 页眉面包屑动画（lr3_light / lr3_dark）

| 内容 | 文件 |
|---|---|
| 进入下一级，每 33 ms 一张，共 8 张 | crumb_in.png、crumb_in_dark.png |
| 返回上一级，同上 | crumb_out.png、crumb_out_dark.png |

## InfoBar 关闭淡出、超链接（infofade_light / infofade_dark）

| 内容 | 文件 |
|---|---|
| 淡出 40 / 90 / 140 ms，最后一张是收起后 | info_fade.png、info_fade_dark.png |
| 超链接悬停：50×23，文字左右各 4、上下各 2 | link_hover.png |

测量：
- 淡出期间排版 0 次，每帧页面重画 9553 像素。这是同页进度环自己的重画，信息栏不重画。
- 收起时排版 1 次。

## 带完成动画的按钮（menus_light / menus_dark）

| 内容 | 文件 |
|---|---|
| 点击后 70 / 200 / 600 / 1250 / 1500 ms | feedback_frames.png、feedback_frames_dark.png |

测量：动画期间单帧页面重画最多 1444 像素，即 30×30 按钮本身（含焦点框外扩）。

## 折叠卡片头部开关（exptoggle_light / exptoggle_dark）

| 内容 | 文件 |
|---|---|
| 初始（开）→ 点开关（关，不展开）→ 点标题（展开，开关不变） | exp_toggle.png、exp_toggle_dark.png |

两项 PASS：点开关只切换开关；点头部标题只展开。

## 导航切换（navswitch_light / navfilm_light）

- 往上（8→1、7→2）和往下（1→8）切换：每次 52 帧，root 平均 0.27–0.42 ms，合成最多 4.3–5.6 ms。两个方向没有差异。
- navfilm：用 `FLUENT_SLOW_FRAME` 模拟切页那一帧耗时 100 ms，指示条动画仍从第一帧播。
