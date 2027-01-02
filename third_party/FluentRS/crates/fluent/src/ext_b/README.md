# ext_b —— 并行分支工作区

本目录只属于 ext_b 分支（另一个对话）。主线不会修改这里的任何文件；ext_b 分支也不修改本目录以外的文件。
这样两边各自提交，合并时不会在源码上冲突。唯一可能冲突的是生成文件，重新运行生成脚本即可解决。

## 1. 文件归属

| 路径 | 谁改 | 说明 |
|---|---|---|
| `crates/fluent/src/ext_b/**` | ext_b | 控件、演示页、出图函数、两个清单（tokens.manifest / icons.manifest）、可选的 upstream 副本 |
| `reports/ext_b/**` | ext_b | 交付说明、对比报告、状态图 |
| `crates/fluent/src/gen/tokens.rs`、`reports/tokens_provenance.md` | 脚本生成 | 改 `tokens.manifest` 后运行 `tools/extract_tokens.py` 重新生成；不许手改 |
| `crates/fluent/src/gen/icons.rs` | 脚本生成 | 改 `icons.manifest` 后运行 `tools/build_icons.py` 重新生成；不许手改 |
| 其余所有文件 | 主线 | ext_b 不改。需要主线改动时写进 `reports/ext_b/核心改动请求.md`，先在本目录内自行绕过 |

## 2. 主线调用本模块的三个函数（签名不变）

- `pages() -> Vec<PageDef>`：演示页列表，场景挂到导航菜单（主线页面之后、Settings 之前）。
- `default_style_for(key) -> Option<&'static StyleDef>`：隐式默认样式，一般不需要。
- `controls_matrix(out, fonts)`：`fluent-headless --controls <目录>` 和 `fluent-headless --ext-b <目录>` 调用，输出本分支控件的状态图。

## 3. 控件接口（crate::ext）

控件实现 `ext::Control`，经 `PageBuilder::add(id, sample, Box::new(控件))` 放进页面。
场景对它的处理与内置控件完全相同，包括排版、局部重绘、Tab 焦点、"Disable samples" 开关、页面滚动与裁剪。
参考实现见 `toggle.rs` 末尾的 `impl Control for ToggleSwitch`。

| 方法 | 用途 |
|---|---|
| `measure / rect / set_rect / paint` | 排版与绘制 |
| `vis` | 视觉指纹：所有影响外观的状态都要写进去，动画中写入当前时刻 |
| `animating` | 返回 true 时场景继续逐帧绘制 |
| `input` | 指针、键盘、文本输入；返回 true 表示激活或值改变 |
| `wheel` | 滚轮；返回 true 表示已处理，页面不滚动 |
| `focusable / set_focus / is_enabled / set_enabled` | 焦点与可用状态 |
| `popup / paint_popup` | 浮层（下拉、浮出框、ToolTip 等）。画在一切之上、不受视口裁剪；打开期间指针输入只交给本控件，点击浮层外由控件自己关闭 |
| `group / checked / set_checked` | 单选组互斥（同页同组） |
| `take_request` | 向场景提请求，目前有 `Request::FocusInGroup` |
| `caret_rect / wants_blink / ibeam` | 文本类控件的插入符、闪烁与 I 形光标 |

演示页逻辑（例如滑块的值显示在标签里）写在 `PageDef::on_change`。
在其中用 `scene::find_ext_mut::<T>(items, "b_xxx")` 和 `scene::find_mut(items, "b_xxx")` 找到控件。
页面里可以混用主线控件，用 `PageBuilder::add_w(id, sample, W::Label(..) / W::Button(..) / W::Check(..) …)` 添加。
排版常量用 `scene::{GAP, SEC, CARD_W, CARD_GAP}`。

## 4. 命名

- 场景项 id 以 `b_` 开头。
- 清单里的样式 RUST 名以 `B_` 开头，生成为 `tokens::STYLE_B_*`。
- 状态图命名为 `<控件小写>_<状态…>_<light|dark>_<100|125|150|200>.png`，不能与主线重名。
- 新文件放在本目录下，可以用子模块（`ext_b/slider.rs` 等），在 `mod.rs` 里声明。

## 5. 数值来源

- 样式数值只从生成表取：`cx.res.num/brush/get`，或 `res::{setter, attr, element_prop, state_anim, state_setter, template_style}` 读 `STYLE_B_*`。
- 每处用到的数值，在注释里写出处（`文件:行`）。
- 框架行为（布局、输入、动画语义）按 muxc C++ 源码移植，注释标出 `文件:行`。
- 唯一允许手写的数字是演示页排版常量。
- 文案取自 WinUI-Gallery@6da9e3ab 对应页面，注释标出 `文件:行`。
