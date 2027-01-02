<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# 新界面 LetRecovery (Next)

正常端的新界面，基于 FluentRS（WinUI 3 风格的 Rust 原生界面库，`third_party/FluentRS`，路径依赖）⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。
界面上的产品名为“LetRecovery (Next)”；日志、文件属性、命令行、安装器仍为 LetRecovery⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 结构

| 位置 | 内容 |
| --- | --- |
| `next-ui/` | 界面 crate（`letrecovery-next-ui`）。不依赖正常端其他模块：静态信息经 `Config` 传入，系统操作经 `Backend` 调用，因此能在 Linux 上无头出图 |
| `next-ui/src/festival.rs`、`lunar.rs`、`lunar_data.rs` | 节日问候：按系统位置（`GetUserGeoID`）选择国家或地区的节日；农历表由 `tools/gen_lunar.py` 生成（1901–2100） |
| `next-ui/src/clock.rs` | 网络时间测量：SNTP，失败时读明文 HTTP 的 Date 头 |
| `next-ui/src/app.rs` 的 `title_bar()` | 主窗口和安装程序的标题栏：高 48，由 FluentRS 自己画（`third_party/FluentRS/crates/fluent/src/app/title_bar.rs`）；按钮仍是系统标题栏的大小，贴右上角。Windows 7 / 8 和没有 DWM 的 PE 仍是系统标题栏。改高度只改这里 |
| `next-ui/src/splash.rs` | 启动界面（普通顶层窗口：DWM 原生边框、阴影与 Win11 圆角，没有标题栏和按钮；独立线程，按垂直同步只重画加载圈） |
| `next-ui/assets/emoji/` | Microsoft Fluent Emoji 彩色 SVG（svgz，MIT），运行时由 resvg 渲染。雪花、闹钟、沙漏、扫帚、笔记本、放大镜这几个是本项目自己画的 |
| `next-ui/src/modal.rs` | 窗口内的对话框：把标题、几段内容和按钮交给 FluentRS 的 ContentDialog（`ui.dialog_with`）显示 |
| `next-ui/src/insight.rs`、`app_home.rs` | 主页：左上角是问候语，本机情况、待办和新版本写成它下面的正文（`insight.rs` 只看传入的数据，可以测试）；中间是大号 emoji，下面是常用功能 |
| `next-ui/src/app_notice.rs`、`markdown.rs` | 公告：提示条与弹窗；Markdown 的解析与显示。接口与发布方法见 `docs/ANNOUNCEMENTS.md` |
| `letscript/`、`next-ui/src/notice_script.rs` | 能操作的公告（评分、投票、问卷）：`letscript` 是脚本语言，不依赖界面；`notice_script.rs` 把它接到控件上。提交和本机记忆在 `desktop/src/core/notice_form.rs`。写法见 `docs/LETSCRIPT.md` |
| `next-ui/src/app_tasks.rs`、`desktop/src/core/show_request.rs` | 右下角的任务列表：下载、安装排队进行，关掉主窗口后继续，都做完就退出。用 FluentRS 的 `WindowCfg::corner`。又打开一次软件时，新的那个用命名事件告诉原来的把窗口提到最前面，不用先过管理员权限 |
| `lr-core/src/running.rs`、`setup/src/running.rs` | 软件开着时安装、更新、卸载：任务进行期间拿着命名事件 `LetRecovery-busy`（`running::begin()` 的守卫，由任务自己登记，不靠界面算），安装程序据此知道能不能关掉它。新加会改动系统或占用程序文件的任务时也要拿一个 |
| `lr-core/src/auto_install/` | 不支持静默安装的软件：打开它的安装窗口，替用户点完。`judge.rs` 决定点什么（纯逻辑），`picture.rs`、`reading.rs` 看截图，`eyes.rs`、`hands.rs` 看窗口和点，`ocr.rs` 用 Windows 自带的文字识别，`run.rs` 是主循环。认不出下一步时交给用户，并在日志里记下窗口上有什么、截一张图 |
| `next-ui/src/app_download.rs`、`item_icon.rs` | 在线下载：选择夹 + 卡片，软件可以直接安装并选择位置。主按钮看本机的情况：没装是“安装”，目录里有新版是“升级”，已经是最新的是红色“卸载”（`main_button`）。图标来自目录的 `icon_url`（一般是软件官网上的地址，由 `desktop/src/core/item_icons.rs` 下载，支持 PNG、ICO、SVG）；没有时软件按分类显示通用图标。系统镜像显示对应版本的 Windows 标志，深色主题里纯白、浅色主题里用文字颜色：`next-ui/build.rs` 在构建时从公开的图标库 dashboard-icons 取来编进程序（核对 SHA-256，也可以自己放进 `next-ui/assets/os`），运行时不联网；构建时没取到就显示写着版本号的显示器 |
| `next-ui/src/app_partition.rs`、`disk_map.rs` | 一键分区：页面上只有磁盘选择、分区图和操作按钮；填写、确认、进度、结果都在同一个对话框里（`Step`），扩大 C 盘和整盘重新分区也是。分区图是一整条，涂蓝的宽度是已用空间 |
| `next-ui/src/app_clean.rs` | 清理 C 盘；清理项目与删除规则在 `desktop/src/core/disk_cleanup.rs`、`lr-core/src/safe_tree.rs` |
| `desktop/src/core/software_presence.rs`、`native_software_detection.rs` | 目录里的软件在本机装着没有、是不是旧了。名称按词比较，版本号、位数、括号里的说明不算；对不上的在 `cloudpe-api` 的 `software.json` 里写 `installed_names`、`uninstall_key`。**说不准就当作最新的**。目录没写版本号的靠自己的记录（`cache/installed-software.json`：装的是哪一份、装完登记成什么版本）。测试数据是 winget 仓库里真实的登记名称 |
| `next-ui/src/app_software.rs`、`software_card.rs`、`app_uninstall.rs` | 软件列表：每个软件一张卡片（整张卡片是一个控件），三个点和右键是同一个菜单。卸载时运行软件自己的卸载程序，关掉后找一遍残留；强制卸载直接列出要删的东西。卸载的全过程在 `app_uninstall.rs`，在线下载页共用。读注册表、找残留、删除在 `desktop/src/core/installed_apps.rs`，和界面的衔接在 `desktop/src/next_software.rs` |
| `next-ui/src/app_debug.rs`、`debug_backend.rs` | 界面调试（内部测试版的“关于”页里）：一个小窗口列出所有界面，点一下就在主窗口里打开。打开后换成模拟的后端，数据是示例，任务只走进度；可以选数据是正常、空的、出错还是一直在读。加了新界面要在 `GROUPS` 里补一项 |
| `lr-core/src/exe_icon.rs` | 取程序文件里的图标：直接读文件里的资源，不加载程序 |
| `next-ui/src/setup_view.rs`、`setup/` | 安装与卸载程序：画法在 next-ui（可无头出图，`PREVIEW_ONLY=setup`），解压、替换、回滚、注册在 `setup/`。版式照 Windows 的“应用安装程序”，尺寸按微软文档里的截图量的，改之前先对照。打包见 `installer/README.md` |
| `lr-core/src/file_index.rs` | 文件索引：直接读 NTFS 文件表，其他格式逐个文件夹读。工具箱的“查找文件”、找镜像、找恢复密钥都用它。整张文件表读过一遍以后只读变更日志（`file_index::changes`）。界面侧在 `next-ui/src/app_search.rs`，后端在 `desktop/src/next_search.rs` |
| `desktop/src/core/image_finder.rs`、`lr-core/src/udf.rs` | 找可以安装的镜像：不挂载 ISO，直接读目录和 WIM 元数据；是否可安装与安装页用同一条规则（`dism::is_installable_image`）。上次找到的先直接列出来，再在后台核对；每个盘各用一个线程 |
| `desktop/src/core/recovery_key_finder.rs` | 找 BitLocker 恢复密钥文件。密钥只用来解锁，不写日志 |
| `next-ui/src/snow.rs`、`snow_world.rs` | 雪季里的主页：雪季从小雪到立春，南半球相差半年。`snow_world.rs` 只算不画：不按键在雪里慢慢推、或者来回拨，就滚出一个球；路过的鼠标（走得快、斜着穿过、停在雪里）不算，规则在 `World::gather`。按住是拖动：团一个新的、提起雪球或整个雪人，松手前显示落点；点一下雪人会挥手、换帽子。测试里有一只“不太稳的手”在 30–144 帧下试玩并统计抖动，还有一只只是路过的手，改手感后先跑它们。官网的 `src/lib/snow/world.ts` 是同一套规则，要一起改；`snow.rs` 平涂画在合成层里，下雪时页面本身不重画。画法是逐像素的，调试构建也给这个包开了优化（根 `Cargo.toml`）。`SnowField` 要放在页面最前面，这样别的控件先响应鼠标 |
| `next-ui/tools/gen_icons.py` | 生成 `third_party/FluentRS/crates/fluent/src/gen/icons_ext.rs`：只有 Win11 自带 Segoe Fluent Icons，别的系统和 PE 用随包矢量，图形和它对应，各个系统上看起来一样。图形取自 LRICONS（文件名就是码位，不在本仓库里）。用到哪些码位由脚本自己在源码里找，新用了图标以后运行 `python next-ui/tools/gen_icons.py <LRICONS 文件夹>`，忘了会有测试报错 |
| `next-ui/src/toast.rs`、`toast_window.rs` | 新系统里右下角的小弹窗：只有一件事时是加载圈合拢成对勾；要装几个软件时是一张单子。`toast.rs` 与平台无关，可以无头出图（`PREVIEW_ONLY=first-logon`） |
| `next-ui/src/meadow.rs`、`meadow_view.rs` | 春、夏、秋的主页：草和花、水和小鸭子、落叶和刺猬。`meadow.rs` 只算不画。官网的 `src/lib/meadow` 是同一套规则，数值要一起改 |
| `lr-core/src/desktop_stage.rs` | 进入新系统桌面后的收尾：重新下载没下成功的软件、安装、放软件清单、清理残留。界面由两端的 `first_logon_toast.rs` 接到 `toast` |
| `lr-core/src/online_tasks.rs` | 新系统第一次启动时移除预装应用、关闭保留存储（原来的三个 PowerShell 脚本） |
| `lr-core/src/winhttp.rs` | 辅助程序用的下载和上报，用 Windows 自带的 WinHTTP |
| `desktop/src/core/package_integrity.rs` | 启动后检查程序文件；`LR_PACKAGE_HASHES` 由发布流程设置，见 `desktop/build.rs` |
| `desktop/src/core/program_package.rs` | 重装后保留 LetRecovery：在别的盘上就建快捷方式，否则打成安装包带过去 |
| `desktop/src/next_precheck.rs` | 开始重装之前的检查；只提醒，不阻止 |
| `desktop/src/core/usb_media.rs` | 制作启动 U 盘；界面在 `next-ui/src/app_usb.rs`，后端在 `desktop/src/next_usb.rs` |
| `desktop/src/core/log_bundle.rs` | 打包日志，写入前去掉个人信息 |
| `lr-core/src/crash.rs`、`desktop/src/core/crash_report.rs` | 意外退出的记录：panic 和系统异常都写进日志文件夹的 `crash-日期-时间.log`（原因、位置、调用栈写成“模块+偏移”），系统异常另有一份转储 `.dmp`，只留在本机。程序要关掉时另开一份自己来显示提示（`standalone::crash`）；下次打开时把没发送过的当作错误报告发出去，关了“匿名统计与错误报告”就不发。安装程序和 PE 端也装了 |
| `next-ui/src/standalone.rs` | 主窗口之外的小窗口：启动前的提示、使用密码、意外退出的提示。宽度固定，高度正好放下内容（`fluent::app::run_fit`） |
| `next-ui/src/solar_terms.rs`、`solar_terms_data.rs` | 二十四节气（2025–2100），数据由 `next-ui/tools/gen_solar_terms.py` 算出 |
| `lr-core/src/drive_choice.rs` | 自动选磁盘的规则：下载、装软件、安装 LetRecovery 自己都用它。`desktop/src/core/smart_location.rs` 把盘符变成具体的文件夹和说明 |
| `desktop/src/next_backend.rs` | 正常端实现 `Backend`：在线目录、下载、备份、工具、改系统时间、语言、主题 |
| `desktop/src/next_home.rs` | `Backend` 里主页概况、清理 C 盘、软件安装的实现 |
| `next-ui/src/pe_view.rs`、`pe/src/fluent_progress.rs` | PE 端进度界面：画法在 next-ui（可无头出图），工作流会话与关闭规则在 PE 程序 |
| `third_party/FluentRS/` | 界面库源码（MIT），另一个对话维护；当前为 slice1_v25 加本仓库的补丁（见下方“对 FluentRS 的改动”） |

## 迁移进度

| 界面 | 状态 |
| --- | --- |
| 启动界面、主页（节日问候、按本机情况给出的提示、愚人节彩蛋、冬天和纪念日的雪；可以在设置里关闭） | 新界面 |
| 公告（提示条、Markdown 弹窗，看过的不再显示） | 新界面 |
| 系统安装（镜像与映像、三种安装模式及最后确认、目标分区、选项（含启动签名：自动 / PCA2011 / PCA2023）、自定义应答文件、高级选项与预装软件、进度、重启；下载完成的系统镜像可直接转来安装） | 新界面 |
| 系统备份（直接备份、重启后备份、进度、重启） | 新界面 |
| 在线下载（系统镜像与软件都是卡片；搜索、下载、静默安装、安装位置） | 新界面 |
| 工具箱：文件哈希校验、查看 GHO 密码、校验系统镜像、软件列表、网络信息、详细硬件检测、重置网络、时间同步、运行 Ghost、磁盘空间分析、修复系统引导、驱动备份与恢复、导入存储驱动、卸载 NVIDIA 驱动、移除 APPX、重置系统密码、批量格式化、分区对拷、管理 BitLocker（解锁除外）、重启到维护环境 | 新界面 |
| 工具箱：清理 C 盘（扫描、勾选、大文件、Windows 自带的设置入口） | 新界面单独页面，只在正常系统里有 |
| 工具箱：一键分区（分区图、整盘重新分区的规划，并入无损扩大 C 盘） | 新界面单独页面 |
| BitLocker 解锁（密码 / 48 位恢复密钥） | 新界面；对话框里用 FluentRS 的密码框（圆点显示、可按住查看、不能复制） |
| 一键分区里对单个分区的新建、调整大小、删除、格式化（文件系统、卷标、分配单元大小、快速格式化）、更改 / 删除盘符、设为活动分区 | 新界面（右键或选中后点按钮；每次先确认，立即执行；只支持不移动其他分区的调整大小） |
| 工具箱：修复系统引导、卸载 NVIDIA 驱动、导入存储驱动、驱动备份与恢复、分区对拷、重置系统密码、网络信息、软件列表、详细硬件检测、文件哈希校验、查看 GHO 密码、校验系统镜像、重置网络、重启到维护环境 | 新界面，在窗口内的对话框里完成（`next-ui/src/modal.rs`，FluentRS 的 ContentDialog） |
| 硬件信息、设置（语言、主题、使用模式、下载位置、发送匿名统计、日志目录；高级模式另有下载线程、WIM 引擎、自动化开关）、关于 | 新界面（与经典界面相同：日志始终开启，不提供开关） |
| 程序更新（启动后检查、主页提示、“关于”页的自动检查开关、询问、下载与替换进度、结果、随包 PE 被改过时的选择） | 新界面（窗口内的对话框） |
| 小白模式（选系统和版本，一键下载并安装；可选保留个人文件；设置页可开关） | 新界面 |
| 首次运行欢迎页（使用模式、用户协议） | 新界面，主窗口里的对话框 |
| PE 端进度界面（安装、备份、扩容；步骤、进度、结果、高级选项 / 错误详情 / 恢复信息页） | 新界面（详情页用标题左边的返回按钮）；窗口建不起来时不显示界面照常执行 |
| 生成自动化（高级模式：系统安装、系统备份页按当前设置生成 CLI 配置和启动脚本；设置里的“显示‘生成自动化’按钮”） | 新界面 |
| PE 程序启动失败的提示 | 新界面的提示窗口；窗口建不起来时用系统消息框 |
| 首次运行的用户协议 | 新界面；按界面语言显示（简体 / 繁体中文、英语取 `USER_TERMS.md`，德、法、日、韩语取 `USER_TERMS.<语言>.md` 译文） |

## 界面约定

- 子视图（工具箱里单独页面的工具、系统安装的“高级选项”）：页眉换成面包屑（`ui.page_breadcrumb`，FluentRS 页眉里，
  位置与页面标题相同，有进入 / 返回动画），如“工具箱 › 管理 BitLocker”；导航栏的返回按钮（`ui.page_back`）和点面包屑前一级都回到上一级，
  页面里不放“返回”链接。切到别的页面再回来时回到上一级（系统安装回到安装页，工具箱回到工具列表；工具运行中保留）。
- 对话框统一走 `next-ui/src/modal.rs`（FluentRS 的 ContentDialog），不要自己画浮层；多步骤流程用 `ModalButton::keep_open`。
- 主窗口最小 800×560（`SMALLEST_WINDOW`），每一页在这个大小、德语和日语下都要排得开：新页面在预览里加一张这么大的图（`small_shot`）。
- 布局要紧凑：表格用 `.fit_rows(行数, 最矮)`（`controls_ext::FitRows`），行少时收紧，行多时随窗口长高，不要写死高度；表单的名称列用 `Col::Auto`（控件紧跟名称，各语言都不溢出）；
  操作按钮尽量和相关控件放在一行。设置卡片右侧的开关用 `.compact()`（开关贴右，开 / 关文字在左）。可折叠的卡片用 `ui.expander`。
- 复制、同步、启动这类“做完就结束”的按钮用 `controls_ext::feedback_button`：完成后短暂显示对号与“已复制 / 已同步 / 已启动”。
- 加载失败、列表为空用 `controls_ext::empty_state`（图标 + 标题 + 可选的一句说明），操作按钮放在下面；
  表格里没有数据用 `.empty(图标, 标题, 说明)`，说明写清楚为什么是空的，不要只写“未找到”。
- 加载中用 `controls_ext::loading_state`（加载圈 + 标题，与空状态同样的组成），不要放“加载圈 + 一行小字”。
- 不放“刷新”按钮，改成定时静默重读（`controls_ext::due`）：硬件信息 15 秒；安装 / 备份分区、批量格式化 10 秒；BitLocker 状态 5 秒。
  读到的内容没变就不动，变了按盘符保留原来的选择。一键分区例外（重读会丢掉还没执行的分区方案），保留“刷新”。
- 列表默认选中一项：安装分区默认当前系统所在的分区，备份默认系统分区，工具的目标默认第一个（分区对拷的目标默认第二个）；
  一个可选的都没有时显示空状态，并定时自动再找。
- 卡片左侧放图标（`controls_ext::icon`，设置、关于、工具箱、硬件信息的折叠卡片），同一组按钮一样宽。
- 并排的卡片用 `ui.tiles(最窄, 最多几张, ..)`，一行放几张随窗口变，同一行一样高；里面有一排按钮的用 `ui.card_bottom`，只有一行内容的用 `ui.card_middle`。不要再用两列的网格加空文字凑数。
- 选文件、选文件夹、移到回收站都在后台线程里做，结果放进 `Slot`，下一次构建时收下（`downloads::pick_folder`、`install::ask`）。它们自己转消息，在界面线程上打开的话，窗口过程会在界面画到一半时又被叫起来。选文件的对话框用 `lr_core::dialog_owner` 归属于主窗口，不然会被盖到后面找不着。
- 会删掉东西的主要按钮（卸载）用红色的 `ui.danger`；它旁边不要再放强调色按钮。
- 封装界面库控件的公用函数都要加 `#[track_caller]`：控件靠调用位置认身份，漏了的话同一个函数画出来的几个会被当成同一个（公告弹窗正文是空的就是这样来的）。
- 用户点“重试”后，加载状态至少显示 `jobs::RETRY_MIN`（0.8 秒）。
- 使用模式（设置里选）：小白模式只显示主页、系统安装、设置与关于（`ui.set_hidden_pages`），安装页是一键安装，可勾选保留个人文件。
- 要用户选位置的地方先替他选好（`drive_choice`）：看剩余空间、固态还是机械、内置还是外接、是不是系统盘，并把原因写在旁边；
  用户改过以后就用用户的，旁边留一个“自动选择”。读磁盘可能要几秒（休眠的硬盘），只能在后台线程做。
- 主页关掉后（`home_page_enabled`）启动直接进入系统安装，新版本、公告和时间不对的提示改在那一页显示。
- Windows 11 上窗口背景是云母（透明），控件的底色要用半透明的画刷（`ControlFillColor*`、`CardBackgroundFillColor*`、`SubtleFillColor*`），不用 `SolidBackgroundFillColor*`，否则会盖出一块灰；对话框和启动界面除外。
- 界面文字用书面语：写“无法”“未找到”“安装完成后”“剩余”，不写“没能”“没有找到”“装好以后”“还剩”，不开玩笑、不用反问。愚人节彩蛋除外。
- 主页提示写在 `insight.rs`：先说要处理的，再说值得知道的，都没有时给一条使用建议；一种情况只有一种说法。测试 `every_message_is_complete_and_formal` 会挡住口语。
- 每年 1 月 1 日（2026 年写下第一行代码）和 1 月 25 日（2026 年第一次提交），主页标题会变，并带上雪花（`festival::milestone`）；窗口标题一直只有软件名。
- 弹窗公告用 `ui.dialog_open()` 判断有没有别的对话框，有就先等着，不能把它顶掉。
- 操作结果用 `ui.toast`：它是页面标题下面的一条信息栏，占着位置、不遮内容。不要再做从角落弹出来的通知。
- 装软件先试静默安装，不行再开它的窗口替用户点；要用户自己接着点时一定要说出来（任务列表和首次登录的单子里都有）。
- 目录里有 `sha256` 的安装包，下载完都要核对（`lr_core::software_install::verify_installer`），包括装机时预装和首次登录补下载的。
- 应答文件在“高级选项 › 无人值守”里选，与预装软件放在一起。
- 系统优化（高级选项 › 系统优化，45 项，`desktop/src/core/optimization_tweaks.rs`）：每项是几行 .reg，安装时与用户自己的
  注册表文件合成一个，经现有的“导入注册表文件”离线导入新系统（HKCU 进默认用户配置）；不新增交接字段。合成失败只记警告。
  小白模式的一键安装列出其中几项和“移除快捷方式箭头”“跳过联网要求”，与高级选项是同一套设置。
- “安装 VMware Tools”只在正常系统里、并且检测到是 VMware 虚拟机时出现。
- 启动后在后台预读系统安装、系统备份的分区和硬件信息；加载中出现前等 0.3 秒，很快读完时不闪一下。
- 硬件信息里同一类的多个设备（显卡 1、显卡 2，内存模块 1、2）并进同一张折叠卡片，一段一个设备。
- 系统安装、系统备份的进度上面有步骤条（`JobEvent::Steps`）：直接安装“准备、释放镜像、配置系统、完成”，经 PE 安装
  “准备、复制文件、准备重启、重启后安装”；直接备份“准备、备份分区、完成”，重启后备份“准备、复制文件、准备重启、重启后备份”。
- 定时重读的列表读到同一批分区（只是空间、状态变了）时只换数据，不重建表格（不改 `TableState.version`），免得页面跳一下；
  分区增减时才重建，并按盘符保留选择。
- 高级选项的每一行、无人值守分组的两行左边都有图标（`adv_item_icon`）。
- 同一页里切换分类（高级选项的分组、在线下载的软件分类）用一排会换行的按钮（`controls_ext::choices`）：选中的是强调色，其余是普通按钮。对话框里分类多、地方窄，仍用左边的侧向导航。
- 防止页面上下跳：加载中在等待的 0.3 秒里不占位置；页面中间的局部加载用同样高度的占位（例如镜像卷读取中放一个不可用的下拉框），
  不用大的“加载中”；定时重读只换数据不重建表格。
- 信息栏（ActionInfoBar）关闭时淡出 0.167 秒，播完才报告关闭。
- 小白模式：一键安装的各个选项收在“高级选项”折叠卡片里；进入小白模式时窗口缩成 900×640，离开时恢复 1100×740。
- 换语言后，后端给的文字（分区状态、硬件信息）到对应页面时马上重新读；任务步骤条的名称按原文传、显示时再翻译。
- 翻译覆盖测试（`next-ui/src/i18n.rs` 的 `every_new_ui_text_is_translated`）：新界面与后端里 `t!` / `tr!` / `tr_args` 的原文、
  系统优化项与分组名、工具卡片的标题 / 说明 / 按钮文字，五个语言文件都必须有，缺一条测试就失败；CI 会运行新界面的单元测试。
- 新加的界面文字要同时加进五个语言文件；`t!` 的键必须是语言文件里有的原文（`tr!`、`tr_args` 同样）。

旧的 Win32 经典界面已全部删除（主程序 `desktop/src/native_ui`、PE 程序 `pe/src/native_ui`）。新界面仍要用的非界面逻辑
（表格行、文字、状态机、格式化）移到 `desktop/src/ui_support` 与 `pe/src/progress_model.rs`。启动前的提示与使用密码用
`next_ui::standalone` 的小窗口；PE 进度窗口建不起来时不显示界面照常执行，失败时提示。`LETRECOVERY_CLASSIC_UI` 不再有效。

## 安全规则（新界面）

- **写入任务锁**：系统安装、系统备份和所有修改类工具共用一把锁，同一时间只允许一个任务（与经典界面的写入任务门相同）。
  只读工具、下载、时间同步、启动外部工具不占锁。
- **任务进行中不能关闭窗口**：关闭按钮、Alt+F4、系统菜单“关闭”被拦下并提示。
  主窗口和 PE 进度窗口都用 FluentRS 的 `ui.set_closable`（关闭按钮与系统菜单“关闭”置灰，Alt+F4 无效）。
  （PE 进度窗口以前装了 `close_guard` 的窗口子类，但从没设成“不允许”，实际拦不住，已改掉。）
- **系统安装**沿用经典界面的全部校验：`NativeInstallState::start_intent`、全盘重装与双系统的最后确认、
  执行前重新读取分区并复核目标物理身份、BitLocker 锁定检查（需解锁时交给经典界面）、启动签名（PCA）检查、
  重启后安装所需 PE 的下载与校验、完成后的重启规则（Win7 UEFI 仍开着安全启动时不自动重启）。
  存储驱动默认值按“刚选好镜像和目标”时的规则计算；新界面没有高级选项页，其余高级选项沿用已保存的设置。

- **清理 C 盘**：只删 `disk_cleanup.rs` 里写明的目录。根目录按句柄打开并核对真实路径，之后每一级都相对上一级的句柄打开、不跟随联接，
  普通用户换目录也骗不到系统文件（`safe_tree.rs`）。会丢东西或改设置的项目不能设成默认勾选，并要写明后果（有测试）。
- **强制卸载**：删什么都先列出来，只删用户勾选的。系统目录、用户目录、装着别的软件的文件夹一律不删，规则只在
  `installed_apps.rs` 的 `Guard` 里（有测试）。文件移到回收站，注册表项先用 `reg export` 备份到 `cache\removed-apps`。
- **一键分区**：哪些分区不能删除、格式化只在 `desktop/src/core/partition_map.rs` 的 `guard` 里定义，界面和执行前的检查共用：
  正在运行的 Windows；系统所在磁盘上的启动分区和恢复分区；放着虚拟内存文件或本程序的分区。其余数据分区都可以操作，包括与 Windows 在同一块磁盘上的。

- **安装程序**：先全部解压到目标目录里的 `.setup-new` 并核对 SHA-256，再用改名的方式换上去，出错就换回来。装到 `Program Files` 以外时
  目录只允许管理员修改（`lr_core::program_directory`），因为程序以管理员身份运行。卸载前确认目录里真的有 LetRecovery。

## 内部测试版

- `desktop/Cargo.toml` 的默认功能含 `internal-preview`：窗口标题、启动界面与关于页显示“内部测试版”，
  构建后 30 天到期（`build.rs` 写入 `BUILD_EXPIRES`）。到期判断：启动时按本机时间，联网后再按网络时间。
  只拦截图形界面启动，命令行、新系统首次登录收尾等内部路由不受影响。
- 正式发布时从 `default` 里删掉 `internal-preview`，标注与到期限制随之消失。

## 版本号

仓库根目录的 `VERSION`（四段数字，如 `1.0.0.1`）决定界面版本（`v1.0.0.1`）和两端 exe 的文件版本；
发布流水线默认以它作为标签。增量升级仍按构建时间（`BUILD_EPOCH`）判断新旧。每出一个测试版把第四段加一⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 测试用开关（测试构建与内部测试版）

| 环境变量 | 作用 |
| --- | --- |
| `LETRECOVERY_TODAY=2027-04-01T10` | 把“今天”当作该日期与时刻（问候语、愚人节） |
| `LETRECOVERY_REGION=DE` | 指定系统位置（节日按该国家或地区） |
| `LETRECOVERY_APRIL_FOOLS=1` | 当天视为 4 月 1 日 |
| `LETRECOVERY_CLOCK_SKEW_SECONDS=-7200` | 不联网测时间，直接当作本机时间偏差（正数为慢） |
| `LETRECOVERY_CRASH=main` | 看意外退出的提示和记录：`main` 一启动主线程就出错；`thread`、`access`、`stack` 打开 6 秒后分别是后台线程出错、访问违例、栈溢出。只在 `non-elevated-tests` 构建里有 |

## 无头预览

```text
FLUENT_FONT_DIR=<含 msyh.ttc 的字体目录> cargo run -p letrecovery-next-ui --example preview -- <输出目录>
```

用模拟后端把各页面画成 PNG（浅色 / 深色、多语言、节日、时间提示、愚人节躲闪、启动界面）。`PREVIEW_ONLY=<分组>` 只出一部分。

`PREVIEW_ONLY=monkey` 不出图，而是随机乱点找闪退：每个种子开一个窗口，乱点、拖、打字、改窗口大小、换页、换数据，出错时印出位置和之前的几步，
用同样的种子能重现（`PREVIEW_SEEDS=1-40`、`PREVIEW_STEPS=400`、`PREVIEW_STACK=512` 是用多大的栈跑）。改了界面库或加了新页面以后跑一遍。

## PE 端

- 窗口创建失败（工作线程尚未启动）时，交接凭据原样交还，不显示界面照常执行，失败时提示。
- 工作线程结束且处于终态前，关闭按钮、标题栏关闭、Alt+F4 均无效（`ui.set_closable`）。
- 预览：测试构建的 `LetRecoveryPE.exe --ui-progress-preview` 显示新界面（不启动真实工作线程）。

## 对 FluentRS 的改动

当前副本 = FluentRS slice1_v25 依次加上 `third_party/FluentRS/reports/ext_lr/patches/` 里的补丁 0005 到 0009，还没有进入 FluentRS。逐条说明见 `third_party/FluentRS/reports/ext_lr/核心改动请求.md`：

- `ui.tab_view(&mut 选中, &[TabItem], |ui, 序号| ..)`：选择夹，尺寸、颜色、各状态逐项照 WinUI 3 的 TabView，数量用 InfoBadge（`app/tab_view.rs`）。
- `ui.combo(&mut 文字, &下拉项, &次要文字)`：带下拉列表的输入框，平时就是普通输入框，点一下弹出列表并默认选中一项；有焦点时右侧是展开按钮（˅），不是清除按钮（`app/combo.rs`）。
- 页眉面包屑的结构照 WinUI 3 的 BreadcrumbBar，颜色和分隔符的大小、间距照 Windows 11 设置（“系统 › 屏幕”），放不下时从前面收成省略号。
- 自绘标题栏（`app/title_bar.rs`）和补充的图标矢量（`gen/icons_ext.rs`）。
- `flyout::ContextMenu` 与 `Control::context_open`：自定义控件可以有自己的右键菜单（分区图用它）。
- `ui.dialog_open()`：有没有对话框正在显示。
- `Fonts::draw_oblique`：合成斜体（公告的 Markdown 用它）。
- `Headless::right_click`：无头预览里模拟右键。
- `WindowCfg::corner / tool / padding / fit_height`：右下角的小窗口；`ui.set_close_hides`、`ui.window_visible`：关掉主窗口后接着运行。
- `ui.toast` 改成标题下面的信息栏；`DialogButton::plain`；`ui.text_area`、`max_length`；`ui.combo(..).footer`；表格的右键菜单和 Ctrl+C。
- 界面代码出错时截住，不闪退；界面函数运行期间不再被重入（`app/guard.rs`）；`run_fit` 小窗口、`App::min_size`、`Proxy::raise_window`；`Resp::stretch`、`ui.tiles`、`ui.card_bottom`、`ui.card_middle`、`ui.danger`；图标矢量换成和系统字体同一套图形。

LetRecovery 提出、已由 FluentRS 合入的接口与行为：

- `ui.toggle(..).compact()`：设置卡片里的开关（开关贴右，开 / 关文字在左）。
- `ui.set_hidden_pages(&[..])`：隐藏导航页（小白模式）。
- `ui.page_breadcrumb(&[..])`：页眉面包屑（子页面），带进入 / 返回动画。
- `ui.set_nav_locked(bool)`：执行操作时锁住导航；`Resp<StepsW>::fade_out`：步骤条淡出；对话框内容高度变化后平滑居中。
- 语言包换了以后第一帧也换导航栏文字；卡片圆角改为 4（与折叠卡片相同）。
- PE 里的安全默认值：安装分区只在找到“当前系统”或只有一个已装 Windows 的分区时预选；备份分区按经典界面的规则（PE 里只有一个
  Windows 分区时才预选）；设置里不显示使用模式。主窗口初始大小与 `ui.set_window_size` 不超过显示器工作区（PE 常见 800×600、1024×768）。
- PE 端出错对话框可以一键复制日志路径（`controls_ext::copy_button`，直接写剪贴板，不经后端）。
- 开合窗格只排版一次（收起：内容跟着窗格左移；展开：内容直接在最终位置）；换语言后整窗重画；对话框内容变化时上边缘不动；
  右键菜单文字跟语言包；超链接悬停底色只比文字大一圈；`ui.set_window_size`（小白模式自动缩小窗口）。
- 纯文字对话框内容放不下时滚动；对话框内容区触屏拖动滚动。

更新 FluentRS 时整体替换 `third_party/FluentRS`，再确认：补丁已被库方合入（没有就重新打上，`git apply --check` 先试），
`custom.rs` 仍在，保留 `third_party/FluentRS/rustfmt.toml` 与 `reports/ext_lr/`。`cargo fmt --all` 会连同路径依赖一起格式化，
`rustfmt.toml` 让它跳过库源码，否则库会被改成本仓库的代码风格，既与库方的修改冲突，也会让 CI 的格式检查失败。

## 强制升级

- 发布清单 `update-manifest.json` 的可选字段 `force`（默认 false，为 false 时不写出；旧客户端按兼容约定忽略）。
  发布工具：`release_update_tool generate <package-root> <PENDING_CHANGELOG.json> <version> <build-epoch> <objects-dir> --force`。
- 客户端每次启动都检查新版本（“自动检查更新”关掉时只是不提示普通更新）。清单标了 `force`：不询问，直接下载并替换，
  进行中不能取消，完成后自动重启；随包 PE 镜像被改过时先说明，只能“继续更新”或“退出程序”；失败可以重试，关掉后照常使用，
  下次打开软件再装。没有网络时检查失败，照常使用。

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
