//! 扩展点：通用控件接口 + 演示页注册。
//!
//! 主线（scene.rs 及其控件）与并行分支（`ext_b/`，另一个对话负责）各自写控件和演示页，只在这里汇合：
//! - 控件实现 [`Control`]，放进场景时包成 `scene::W::Ext(Box<dyn Control>)`；
//! - 演示页用 [`PageDef`] 描述，由 `ext_b::pages()` 返回，场景按顺序挂到 NavigationView 菜单（主线页面之后、Settings 之前）；
//! - 浮层（Popup：下拉列表、日期/时间选择浮出框等）走 [`Control::popup`] / [`Control::paint_popup`]，场景负责绘制顺序、局部重绘与输入路由。
//!
//! 场景对 `W::Ext` 的处理与内置控件完全相同：排版、指纹 / 局部重绘（--verify-regions / --verify-incremental / --verify-resize）、
//! Tab 焦点顺序、\"Disable samples\" 开关、页面滚动与裁剪。ToggleSwitch（toggle.rs）就是经由本接口接入场景的，可作为参考实现。
use crate::canvas::Canvas;
use crate::geom::Rect;
use crate::ui::{Ctx, Host, Input};
use crate::vis::V;
use std::any::Any;

/// 让 `dyn Control` 可以向下转型为具体类型（演示页逻辑里读写某个控件的字段）。所有 `'static` 类型自动实现。
pub trait AsAny { fn as_any(&self) -> &dyn Any; fn as_any_mut(&mut self) -> &mut dyn Any; }
impl<T: Any> AsAny for T { fn as_any(&self) -> &dyn Any { self } fn as_any_mut(&mut self) -> &mut dyn Any { self } }

/// 控件向场景提出的请求（在 `input` 之后由场景取走并执行）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// 把键盘焦点移到同页、同组（[`Control::group`]）的下一个 / 上一个可获得焦点的控件，首尾循环
    ///（RadioButton 方向键：RadioButton_Partial.cpp OnKeyDown → FocusNextElementInGroup，只移焦点、不改选中）。
    FocusInGroup { forward: bool },
    /// 弹出 ContentDialog（只有内容与关闭按钮；如 Gallery ComboBox 示例 3 输入无效时，ComboBoxPage.xaml.cs Combo3_TextSubmitted）
    Dialog { content: &'static str, close: &'static str },
    /// 请求场景执行一次“激活”（页面 on_change 钩子），用于输入之外发生的值变化——如可编辑 ComboBox 失焦时提交（ComboBox_Partial.cpp:2378-2392）
    Activate,
}

/// 通用控件接口。坐标一律为 DIP、页面局部坐标（v16 wip4 起；原为窗口坐标）：`rect` 由场景排版时经 `set_rect` 给出，与页面滚动、导航窗格模式、窗口大小无关。
/// 指针事件、浮层矩形、插入点矩形也都是这个坐标系，场景负责与窗口坐标换算（`Scene::to_win` / `Scene::loc`）。
/// 控件画在页面缓存里：只有视觉指纹（`vis`）变了才重画它所在的那一块，滚动只改合成偏移。
pub trait Control: AsAny {
    /// 期望尺寸（DIP，按 WinUI 规则 LayoutRound 取整：`ui::lr` / `ui::lr_ceil`）。每次排版调用。
    fn measure(&mut self, cx: &Ctx) -> (f32, f32);
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, r: Rect);
    /// 绘制控件本体（浮层另见 `paint_popup`）。画布可能只覆盖局部重绘区域，按控件自己的坐标绘制即可（画布偏移已由场景设好）（结果与整帧绘制逐位一致）。
    fn paint(&mut self, cv: &mut Canvas, cx: &Ctx);
    /// 视觉指纹：写入所有影响外观的状态（含 rect）；动画进行中用 `v.anim(true, now)` 写入当前时刻。
    /// 指纹不变 = 外观不变 = 不重绘，所以漏写状态会造成\"不刷新\"，--verify-incremental 能查出来。
    fn vis(&self, v: &mut V, cx: &Ctx);
    /// 有动画在进行（场景据此决定是否继续逐帧绘制）
    fn animating(&self, _now: f64) -> bool { false }
    /// 指针 / 键盘 / 文本输入。返回 true = 控件被\"激活\"或值改变（场景随后执行单选组互斥与页面的 `on_change`）。
    /// 指针按下命中本控件后，场景把后续 Move / Up 都交给它（捕获），直到抬起。
    fn input(&mut self, _e: &Input, _cx: &Ctx, _host: &Host) -> bool { false }
    /// 滚轮（x, y, 格数（向前为正）, 是否横向）：返回 true 表示已处理，场景不再滚动页面。
    /// 指针在控件上（或控件浮层打开）时调用。
    fn wheel(&mut self, _x: f32, _y: f32, _delta: f32, _horiz: bool, _cx: &Ctx) -> bool { false }
    /// 是否参与命中测试（纯展示控件返回 false）
    fn interactive(&self) -> bool { true }
    fn focusable(&self) -> bool { false }
    fn set_focus(&mut self, _focused: bool, _kbd: bool, _now: f64) {}
    fn is_enabled(&self) -> bool { true }
    fn set_enabled(&mut self, _e: bool) {}
    fn hit(&self, x: f32, y: f32) -> bool { self.rect().contains(x, y) }
    /// 绘制范围（局部重绘区域）：默认控件矩形外扩 4 DIP（系统焦点框在外 3 DIP，再留 1 DIP 抗锯齿）。
    fn bounds(&self) -> Rect { crate::vis::inflate(self.rect(), 4.0) }
    /// 浮层：打开时返回其占用的矩形（页面局部坐标，含阴影）。浮层画在一切之上（页面、滚动条、导航窗格），不受页面视口裁剪；
    /// 打开期间所有指针输入（含导航窗格上方）只交给本控件——点击浮层外即轻触关闭（light dismiss），由控件自己处理并返回。
    fn popup(&self) -> Option<Rect> { None }
    fn paint_popup(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
    /// 浮层是否模态（默认是）。模态：打开期间所有指针输入只交给本控件（下拉、浮出框——点击浮层外由控件轻触关闭）。
    /// 非模态：只拦截落在浮层矩形里的指针输入（及其后的拖动 / 抬起），其余照常路由（ToolTip、NumberBox 的 UpDownPopup 等
    /// 不轻触关闭的 Popup——点别处照常命中、移动焦点，控件在失去焦点时自己关闭浮层）。
    fn popup_modal(&self) -> bool { true }
    /// 单选组（RadioButton.GroupName）：返回 Some(组名)。控件 `input` 返回 true 且 `checked() == Some(true)` 时，
    /// 场景把同一页、同一组的其它控件 `set_checked(false)`（RadioButton_Partial.cpp:379-480 UpdateRadioButtonGroup）。
    fn group(&self) -> Option<&str> { None }
    fn checked(&self) -> Option<bool> { None }
    fn set_checked(&mut self, _checked: bool, _now: f64) {}
    /// 控件的请求（每次 `input` 后场景取一次）
    fn take_request(&mut self) -> Option<Request> { None }
    /// 文本类控件：键盘焦点下的插入点矩形（IME 候选窗定位、插入符闪烁）；`wants_blink` 为 true 时平台层按系统闪烁周期重画
    fn caret_rect(&self, _cx: &Ctx) -> Option<Rect> { None }
    fn wants_blink(&self) -> bool { false }
    /// 指针在 (x, y) 时是否显示 I 形光标
    fn ibeam(&self, _cx: &Ctx, _x: f32, _y: f32) -> bool { false }
    /// 窗口可见区域（页面局部坐标；场景每次排版时给当前页的控件）：浮层据此夹在窗口内（如 ComboBox ArrangePopup 的 GetVisibleBoundsInternal）
    fn set_viewport(&mut self, _vp: Rect) {}

    // ── 新框架（fluent::app）用的扩展：均有默认实现，旧控件与旧场景不受影响 ──
    /// 给定可用宽度时的期望尺寸（换行文字等按宽度折行）；默认同 measure
    fn measure_w(&mut self, cx: &Ctx, _avail_w: f32) -> (f32, f32) { self.measure(cx) }
    /// 高度随宽度变化（换行文字）：布局在宽度被约束后会按最终宽度再量一次
    fn wraps(&self) -> bool { false }
    /// 浮层（下拉列表等）：由合成器单独成层；动画只改裁剪 / 透明度 / 位移，不重画内容
    fn layer(&self, _cx: &Ctx) -> Option<crate::app::LayerSpec> { None }
    /// 把浮层内容按最终状态画进层画布（页面坐标；画布边界即层范围）
    fn paint_layer(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
    /// 浮层的“固定边”（可选，默认没有）：返回 (高度 DIP, 是否在底边)。开合动画期间这一条（含圆角）留在原处，层的其余部分按 dy 平移。
    /// MenuFlyout 打开时边框从一半高度长到全高、内容滑出（MenuPopupThemeTransition）用它；不影响 LayerSpec（v21 起的字段不变）
    fn layer_cap(&self, _cx: &Ctx) -> Option<(f32, bool)> { None }
    /// 第 k 个自带合成层（comp_layers）的不透明度（可选，默认 1）：淡入淡出只改合成，不重画层、不重画页面
    fn layer_opacity(&self, _k: usize, _now: f64) -> f32 { 1.0 }
    /// Tab 在控件内部换停靠点（可选；控件里还有别的停靠点时实现，例如折叠卡片头部的开关）。
    /// entering = true：焦点刚用 Tab / Shift+Tab 从别的控件移进来，按方向 fwd 选好起始停靠点（返回值不用）；
    /// entering = false：焦点在这个控件上又按了 Tab，返回 true 表示换到了内部的下一个停靠点、焦点留在这个控件，false 表示该离开了
    fn tab_inner(&mut self, _fwd: bool, _entering: bool) -> bool { false }
    /// 触屏：在 (x, y) 按下后的拖动由控件自己处理（滑块、列宽分隔线等），不当作滚动
    fn wants_drag(&self, _x: f32, _y: f32) -> bool { false }
    /// 触屏平移 / 滚轮：控件内部可滚动时消耗位移（DIP，正值 = 内容向上/向左移），返回实际消耗量
    fn pan(&mut self, _dx: f32, _dy: f32, _x: f32, _y: f32, _cx: &Ctx) -> (f32, f32) { (0.0, 0.0) }
    /// 鼠标形状：0 箭头、1 文本、2 手形、3 左右调整
    fn cursor(&self, cx: &Ctx, x: f32, y: f32) -> u8 { if self.ibeam(cx, x, y) { 1 } else { 0 } }
    /// 右键（抬起时）或键盘菜单键 / Shift+F10：控件有自己的右键菜单时打开它并返回 true。
    /// at：指针位置（控件所在页的坐标），None = 键盘打开。默认没有右键菜单
    fn context_open(&mut self, _at: Option<(f32, f32)>, _cx: &Ctx) -> bool { false }
    /// Esc：关闭浮层等；返回 true 表示已处理
    fn escape(&mut self, _now: f64) -> bool { false }
    /// 值被用户改动过（新框架据此通知应用）；读后清零
    fn take_changed(&mut self) -> bool { false }
    /// 触屏模式（加大点击区域 / 列表行高）
    fn set_touch(&mut self, _on: bool) {}
    /// 每帧开始时调用（推进内部滚动等）；返回 true 表示需要应用重新构建（例如表格要取新的可见行）
    fn pre_frame(&mut self, _now: f64) -> bool { false }
    /// 局部重绘：视觉指纹变了但范围没变时，场景先问控件“哪几块变了”（页面坐标）。
    /// 返回 Some(列表) 只重画这些块（列表可以为空）；None = 整个 bounds 重画（默认）。
    /// 控件要保证：列表之外的像素与上次 paint 画出的完全相同（--verify-incremental 会核对）。
    fn damage(&self, _cx: &Ctx) -> Option<Vec<Rect>> { None }
    /// 自带合成层（新框架）：每帧在页面重画之前调用，控件在这里更新自己的层（画布、贴图位置、脏块）。
    fn update_layers(&mut self, _cx: &Ctx) {}
    /// 自带的合成层：画在页面层之上、按页面视口裁剪；贴图位置每帧可变（滚动只改位置，不重画页面、不整块上传）
    fn comp_layers(&self) -> &[CompLayer] { &[] }
    fn comp_layers_mut(&mut self) -> &mut [CompLayer] { &mut [] }
    /// 容器节点的装饰内边距（加在 Cont.pad 之外：卡片边框、Expander 的头部与内容区边距等）；默认无
    fn inset(&self, _cx: &Ctx) -> [f32; 4] { [0.0; 4] }
    /// 容器节点的最小高度（含内边距；例如 Expander 内容区的 MinHeight）；默认无
    fn min_h(&self, _cx: &Ctx) -> f32 { 0.0 }
    /// 容器把子节点画进自带的第 0 个合成层（Expander 展开 / 折叠动画：内容整体平移 + 裁剪）：返回 Some(层覆盖的区域，页面坐标) 时，
    /// 页面重画跳过它的子节点，Root 把子树画进 comp_layers_mut()[0]（区域或子树指纹变了才重画），贴图位置与裁剪由控件在 update_layers 里给；
    /// 期间子节点不响应指针（它们不在布局位置上）
    fn child_layer(&self) -> Option<Rect> { None }
    /// 子树层的底（画在子节点之下，例如 Expander 内容区的背景与边框）
    fn paint_layer_bg(&mut self, _cv: &mut Canvas, _cx: &Ctx) {}
}

/// 控件自带的合成层（例如表格表体：内容在层里，滚动时由合成器移动贴图）。
pub struct CompLayer {
    pub cv: Canvas,
    /// 贴图：层里的像素矩形 → 相对锚点的物理像素偏移（可以分几段，例如环形缓冲跨尾时两段）
    pub parts: Vec<([i32; 4], (i32, i32))>,
    /// 锚点（页面坐标 DIP；合成时加上页面原点再取整到物理像素）
    pub anchor: (f32, f32),
    /// 裁剪（页面坐标 DIP），合成时再与页面视口求交
    pub clip: Rect,
    /// 改过的像素块（层坐标）；合成器取走后上传
    pub dirty: Vec<[i32; 4]>,
    /// 内容指纹（子树层用：指纹不变就不重画）
    pub key: u64,
}
impl CompLayer {
    pub fn new() -> CompLayer { CompLayer { cv: Canvas::new(1, 1, 1.0), parts: Vec::new(), anchor: (0.0, 0.0), clip: Rect::default(), dirty: Vec::new(), key: 0 } }
}
impl Default for CompLayer { fn default() -> Self { Self::new() } }

/// 演示页定义（由 `ext_b::pages()` 返回）。
pub struct PageDef {
    /// 页面标题（NavigationView 条目文字与页眉）
    pub title: &'static str,
    /// 导航条目图标：SymbolIcon 的 Symbol 枚举码位（如 Symbol.Calendar = 0xE163），绘制时经 `gen::icons::symbol_glyph` 换成字形码位；
    /// 回退图标（无 Segoe Fluent Icons 的系统）需要在图标清单里登记，见 ext_b/README.md。
    pub glyph: char,
    /// 构建页面：添加控件、排成行（见 `scene::PageBuilder`）
    pub build: fn(&mut crate::scene::PageBuilder),
    /// 本页任一控件 `input` 返回 true 后调用：(全部场景项, 被激活的项下标, 上下文)。用于演示逻辑（如把滑块的值显示在标签里）。
    /// 用 `scene::find_ext_mut::<T>(items, "id")` / `scene::find_mut(items, "id")` 找到控件。
    pub on_change: Option<fn(&mut [crate::scene::Item], usize, &Ctx)>,
}
