# 安装诊断与日志交接

## 遇到问题时先找哪份文件

| 阶段 | 优先查看 | 找不到时 |
| --- | --- | --- |
| 正常 Windows 或正常端直接安装 | 程序目录下的 `log\LetRecovery.YYYY-MM-DD.log`，按 UTC 日轮转 | 用关于页的“打开日志目录”查相邻日期。日志关闭、程序目录只读或极早退出时可能没有文件。 |
| ViaPE，镜像或 XP 文件树已经可用 | `<新系统盘>\LetRecovery\Logs\LetRecovery-install.log` | 先用错误窗口的“打开文件”；检查日志末尾是否仅有首次检查点，必要时重启前复制 PE 运行日志。 |
| ViaPE，目标写入已开始、镜像仍不可用 | `<数据卷>\LetRecovery_Data\LetRecovery\Logs\LetRecovery-install.log` | 数据卷可能隐藏或已不可用，程序不会为诊断分配盘符。优先使用错误窗口提供的路径。 |
| PE 写前失败或持久发布失败 | 实际可写日志目录下 `FailureReport\LetRecovery\Logs\LetRecovery-install.log`，再回退本次 `LetRecoveryPE.log` | PE 按程序目录、`X:\`、临时目录、当前目录尝试。RAM 盘文件重启即丢失。 |
| 首次登录、软件和个人文件恢复 | `%ProgramData%\LetRecovery\Logs\FirstLogon-finalize.log` | 首登任务独立于离线安装。PE 成功不代表首登任务已完成。 |

最终文件名没有会话后缀。同一文件先发布镜像可用检查点，再刷新一次终态；检查点只证明已到达该位置。合并段按正常端、WinPE 排列，缺失或不可验证的段写明 `[not available]` 或原因。各段是受限副本，不能替代原始文件，也不能作为任务授权或重放依据。

## 从事件判断发生了什么

保留原有桌面 tracing 和 PE 括号时间戳格式。新增记录以 `event=` 开头，事件名、枚举和字段名用英文。`schema_version=1` 标识这套运行记录，和交接 manifest、反馈 protocol 的版本独立。原生错误、第三方输出和旧日志可保留原语言，禁止通过翻译或匹配它们做写入决定。

| 责任边界 | 事件及关键字段 | 含义 |
| --- | --- | --- |
| 正常端 / PE 启动 | `runtime.start`、`device.snapshot`、`runtime.preloaded`、`runtime.finished` | 端点、构建、架构、启动来源和已有系统、固件、控制器、磁盘与分区观测。执行 CLI 在退出前尽力同步；帮助等轻量入口沿用早退，不启动硬件采集。 |
| 正常端窗口与执行器 | `install.snapshot`、`install.started`、`install.phase_started` / `install.phase_completed` | 本次镜像 index、目标和 PE 选择来自现有库存。快照可以先于执行器开始，预检失败可直接终止。后台只报进度，执行器独占阶段与终态。 |
| 正常端交接 | `handoff.committed`、`handoff.log_staged`、`handoff.log_stage_failed` | 进入配置阶段后不可取消。启动提交失败保留原错和配置恢复结果；成功后提交配置和暂存，再消费一次性回执。日志中继至多三次，间隔 100 ms，失败不会重放或回滚事务，仍允许按用户选择重启。 |
| 镜像引擎与 PE | `image.capacity_planned`、`image.modes_planned`、`image.attempt_started` / `attempt_failed` / `attempt_completed`、`image.apply_fallback`、`image.target_available` | 以字节记录容量，按尝试号记录模式和实际结果。引擎回退与格式化后重试不同；后者还受下文三项条件限制。 |
| 两端任务 | `install.completed` / `install.failed` / `install.cancelled`、`install.recovery_failed`、`install.restart_planned` | 每次执行只有一个业务终态。`phase`、`code` 指明主因，恢复结果另记。PE 兼容的 `[PE INSTALL] terminal_outcome=` 表示发布时点，`cleanup=` 只反映清理，失败时不替代主因。正常端交接成功只表示可重启。 |
| 诊断、反馈 | `diagnostics.incomplete`、`diagnostics.*`、`feedback.*` | 诊断写入、同步及网络错误不改变安装结果。已关闭窗口或已开始新任务的返回值不得更新当前提示。 |

容量和位置使用原始整数并以 `_bytes` 标明单位，不从显示用 MiB/GiB 或浮点数反推。`unavailable`、`not_requested` 和 `unknown` 分别表示没有可信读数、未请求和无法分类。旧库存把查询失败和真实零可用空间都写为 0 时，非锁定卷明确写 `zero_or_unavailable`。设备型号等标记为 `visibility=local` 的字段不进入自动反馈。诊断不能用作跨重启身份、额外门禁或容量授权。

## 写入、容量和恢复

- 正常端直接安装对已经解锁的目标直接继续，不要求恢复密码。只有目标本来就在解密时才观察其转换；可以取消等待，百分比不证明转换完成，不枚举其他卷去启动解密。ViaPE、备份与维护仍消费原有认证载荷和共享 FVE 解锁路径。工具箱的用户主动操作独立。
- 镜像适配先保留引擎、阶段和来源，再在 PE 策略处裁决。一次应用需要重做必须同时满足：本次获准格式化且首次格式化已成功、最后实际提取明确报目标空间不足、还有下一档。单档、原位保留、XP、GHO、目标盘拼回的分块源均没有自动再次格式化路径。重新格式化失败时保留原始提取错误和第二个恢复错误。不能把后续清理失败、前一次引擎失败或文本中的数字当成原因。
- 直接应用时，已取消或已请求取消不再启动另一引擎。请求到达时已经发生的独立失败保留原码，实际回调中止或明确返回取消码才报告引擎取消。后端不能自行发出执行器终态。PE 在工作线程退出前保持窗口和日志生命周期，重复或迟到的消息不改写终态。
- PE 仍在一次性目标写入前走原有授权与可逆补偿。镜像释放后先完成引导和最小配置，再复查待确认的启动存储覆盖。现有 PE 对仍无法确认的覆盖给出可操作警告，正式交互版带警告完成时等待用户处理。日志失败本身不触发该策略。未改变 VDS 参数、分区几何、配置认证或驱动导入规则。

### 接口核对

| 来源 | 本批使用的契约 |
| --- | --- |
| Windows ADK `SDKs\Wimgapi\Include\wimgapi.h` 与 [WIMApplyImage](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/wim/dd834965%28v%3Dmsdn.10%29?view=windows-11) | 动态加载可选 WIMGAPI；`WIMCreateFile` 打开已有镜像，`WIMSetTemporaryPath` 设临时目录，注册返回索引（`INVALID_CALLBACK_VALUE` 才失败）。`WIMLoadImage` 使用从 1 开始的 index。应用使用镜像句柄、UTF-16 目标路径、flags=0，返回 BOOL，失败立即保存线程最后错误。先关镜像、注销回调（BOOL）、再关文件；上下文活到文件关闭。 |
| [WIM message callback](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/wim/dd851920%28v%3Dmsdn.10%29?view=windows-11)、SDK `winerror.h` | `WM_APP + 0x1476` 是消息基数，`+2` 的 wParam 是百分比，`+3` 是 PROCESS。仅在 PROCESS 返回 `WIM_MSG_ABORT_IMAGE`；回调不跨 FFI 展开。Win32 1223 是取消。39、112 只在实际提取失败时作为容量证据。配置临时目录、打开、注册、关闭失败均不计。 |
| 随包 libwim 与上游 [wimlib 1.14.5 头文件](https://wimlib.net/downloads/wimlib-1.14.5.tar.gz) | `wimlib_extract_image` 返回独立的整数码，39=NOMEM、72=WRITE、76=ABORTED_BY_PROGRESS。紧凑 XPRESS4K/LZX flags 分别为 `0x01000000` / `0x08000000`，SWM 在首卷句柄上按给定顺序引用其余原生宽路径，flags=0，禁止 glob。同步操作结束后释放 WIM 再释放回调上下文。 |
| `tracing-appender 0.2.5`、`windows 0.58.0`、[FlushFileBuffers](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers) | 异步 writer 的 `flush` 不是落盘证据。向同一 FIFO 直接排入整行唯一标记，不受 INFO 过滤影响。以可读写、共享读写不共享删除、打开最终重解析点本身的句柄确认标记，`sync_all` 成功后仍用同一文件对象读到标记末尾。可用 Win7 的既有文件接口，不新增静态 DLL 引入。 |

### 证据和分享边界

正常端日志屏障每次最多轮询约 5 秒，每轮最多 8 个候选、每个最多 256 KiB 尾部；同步和存储调用本身受设备耗时影响。遇到首个坏候选继续，候选文件缩短或短读不能成功，确认后的追加不进入本报告。队列丢失和写入失败尽可能在恢复后写 `diagnostics.incomplete`，并不承诺丢失的行可还原。保留期只作用于自有日期格式的旧日志，不清理当前文件、上报索引或安装统计数据。PE 逐行 CRLF 并刷新，在发布时同步。

中继保持 schema 2 与 schema 1 读取兼容。每端最多取 32 MiB，超限保留按行截断标记。正常端受限正文使用内容寻址对象，最后发布会话和哈希绑定的 manifest；PE 在清理前复制已验证快照。原件保持不变；分享视图保留可解码行，非法 UTF-8 的行标记受限缺口、相对偏移和字节数。共同移除恢复密码、凭据、私钥块、用户目录、签名 URL 的敏感参数、邮箱和设备标识。自动报告进一步移除 URL，剔除本地型号、反馈和日志系统自身错误；不上传整个文件。

反馈 protocol 2 最多包含 12 条错误、10 条告警、40 条环境及 80 条且合计不超过 48 KiB 的前文，每条含省略号最多 1,500 个 UTF-8 字节。兼容旧中文和英文日志，合并文件只取前段当前任务的公开环境，后一段以最新业务失败为准。界面先显示本次本地化原因，后台确认文件后再启用打开按钮。自动上报按用户设置使用同一摘要，同一指纹 24 小时去重。结果通过本次提示独占通道返回，不跨线程传递 HWND。

## 验证边界

仓库内用模拟后端、消息回放、内存回调、临时文件和假的上传函数验证。以下组合需要另行在可丢弃 VM 或实机记录日志，不能由单元测试推断为通过：

- Win7 桌面及 Win10/11 桌面：中英文界面、WMI 不完整、只读程序目录、禁用日志、多次任务、慢网络下关窗与新任务；对比 CLI 输出和启动库存。
- WinPE：正常与只读启动介质、目标尚不可用与已可用、隐藏数据卷、断电与日志占满；分别确认合并文件位置、终态和重启选择。
- Direct / ViaPE：解锁目标、已有解密转换、已加密非目标、恢复密码透传；确认非目标没有转换，写入对象只由原授权决定。
- WIM、ESD、SWM、GHO、XP：区分真实目标满、临时目录满、一般写入失败、取消、补偿失败；记录引擎回退、实际格式化次数及检查点。使用非整 MiB 合法布局和 provider 可接受偏差，验证原有回读与回滚。
