# v25 截图与测量

场景 `lr4`（浅色 / 深色）与 `exptoggle`，headless 合成路径，逐帧校验 0 不一致、显卡镜像 0 不一致。

| 内容 | 文件 | 测量 |
|---|---|---|
| 17 锁住导航（设置页“锁住导航”打开） | nav_locked.png、nav_locked_dark.png | 其余导航项和返回按钮不可用；点“下拉选择”不切页；解锁后恢复 |
| 18 步骤条淡出（开始后约 33 / 83 / 133 ms，最后一张是淡完） | steps_fade.png、steps_fade_dark.png | 步骤条只在开始那一帧从页面画布擦掉；之后每帧只改合成透明度，排版 0 次 |
| 19 对话框内容变高后平滑居中（移动中 / 移完） | dialog_moving.png、dialog_moved.png（及 _dark） | 上边 77 → 63，逐帧单调，移完居中；移动中外壳、浮层重画 0 像素 |
| 16 设置样式折叠卡片展开：内容区与头部同色 | settings_expander_open.png、settings_expander_open_dark.png | — |
| 头部开关的键盘焦点（Tab 到开关） | exp_toggle_kbd_focus.png、exp_toggle_kbd_focus_dark.png | 头部 → 开关 → 离开；空格切换开关不展开；Shift+Tab 反向 |

第 15 项（指针离开窗口后面包屑悬停清掉）没有截图，`lr4` 里检查：悬停 Some(0) → 离开后 None。
