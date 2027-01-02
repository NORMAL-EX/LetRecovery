<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# 增量升级：协议、发布与部署

本文说明正常系统端增量升级的完整链路。开发约束以 `AGENTS.md`“增量升级与待发布更新日志”为准⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 数据流

```text
Release（main）
  最终 pkg/ ──release_update_tool generate──► pkg/bin/release-manifest.json（随 7z / 安装器分发）
                                         └──► $RUNNER_TEMP/update-objects/<sha256>（每种内容一份）
  publish-update-objects.ps1  ──► R2: LetRecovery/update/objects/<sha256>（不可变，已存在则跳过）
  publish-update-manifest.ps1 ──► update.php（letrecovery_app，HMAC）──► letrecovery.cloud-pe.cn/update/index.json
  发布全部成功 ──► 从最新 main 精确删除已发布的 PENDING_CHANGELOG.json 条目（[skip ci]）

客户端（正常系统端，主窗口创建后后台执行；关于页“自动检查更新”关闭时不执行）
  GET https://letrecovery.cloud-pe.cn/update/index.json
  build_epoch > 本程序 BUILD_EPOCH ？──否──► 不提示
                                   └─是──► bin/pe 的 WIM 与已安装清单记录一致？
                                             ├─是──► 弹窗（更新日志）──用户同意──►
                                             └─否（用户修改过）──► 弹窗列出修改过的镜像：
                                                 ├─ 继续更新：下载完整官方 WIM 替换 ──►
                                                 ├─ 保留我的镜像（实验性，再确认一次）：只换里面的 LetRecovery ──►
                                                 ├─ 禁用更新功能：保留镜像与当前版本，关闭“自动检查更新”
                                                 └─ 以后再说：不做改动
  计算本地文件 SHA-256 → 只下载变化的对象 → 官方内置 PE 按逐文件索引重建并完整校验
  → update/journal.json 事务替换（主程序最后）→ 重启
```

## 清单格式（`schema_version` = 1）

```json
{
  "schema_version": 1,
  "product": "LetRecovery",
  "version": "v2026.11.13",
  "build_epoch": 1794567890,
  "changelog": [{ "zh-CN": "……", "en-US": "……" }],
  "files": [
    { "path": "LetRecovery.exe", "size": 15820288, "sha256": "…" },
    { "path": "bin/pe/LetRecovery_PE.wim", "size": 218710040, "sha256": "…",
      "wim_index": { "sha256": "…", "size": 412345 } }
  ]
}
```

- `files` 列出除 `config.json` 与清单自身以外的全部包内文件，路径用 `/` 分隔。每个文件的内容对象是 `<对象地址><sha256>`。
- `wim_index` 只出现在 `bin/pe/*.wim`，指向该镜像的逐文件索引对象：
  `{"schema_version":1,"image":1,"boot_index":1,"directories":[…],"files":[[path,size,sha1,sha256,attributes],…]}`。
  镜像内每个文件也是一个对象。典型版本只需下载 `LetRecoveryPE.exe`、`PECMD.INI` 等少数文件，而不是整个 WIM。
- `subtree_patch`（可选，只与 `wim_index` 一起出现）：程序目录的子树包
  `{"path":"Program Files/LetRecoveryPE","image":1,"object":{"sha256":"…","size":…}}`。
  对象是只含这个目录的小 WIM，由发布工具用 `lr_core::wim_merge::extract_subtree` 从官方 PE WIM 里取出：
  文件数据原样拷贝，压缩方式与块大小和 PE WIM 完全相同。发布前自检：把它合并回官方镜像，结果必须与逐文件索引完全一致。
- `force`（可选）：强制升级，见 `docs/NEXT_UI.md`。
- 只允许做加法扩展；客户端忽略未知字段。不兼容的变化必须换新地址，否则旧客户端将无法再升级。

## 客户端行为要点

- 只在官方构建、非测试包、非 WinPE、用户没有关闭“自动检查更新”（`config.json` 的 `update_check_enabled`，默认开启）、程序目录存在合法 `bin/release-manifest.json` 时检查；有长任务时本次不提示。
- 下载：系统 TLS/代理优先，失败改直连 Rustls；60 秒无数据视为停滞并用 HTTP Range 续传；每个对象校验大小与 SHA-256。
- `bin/pe` 中的 WIM 被用户修改过（与已安装清单记录的身份不同）时，不同版本的程序与 PE 可能不兼容，因此绝不只升级程序而保留它。发现新版本后，检查线程先计算这些 WIM 的 SHA-256，提示框列出修改过的镜像，只提供“继续更新”（下载新版本完整的官方 WIM 替换，不在修改过的镜像上做逐文件补丁）、“禁用更新功能”（保留镜像和当前版本，关闭“自动检查更新”；系统安装、备份等功能照常使用，可在关于页重新勾选）和“以后再说”（默认按钮，Esc 同此）。提示之后镜像若又被修改，安装阶段会在改动任何文件前中止。
- 保留用户改过的镜像（实验性，`desktop/src/core/pe_custom.rs`）：检查更新时先看这个镜像怎么启动，从注册表的
  `SYSTEM\Setup\CmdLine` 开始跟进 PECMD 脚本、批处理、`winpeshl.ini` / `startnet.cmd`，直到找到运行
  `LetRecoveryPE.exe` 的命令（`lr-core/src/pe_launch.rs`，只分析文字，不运行）。脚本加密过、用 VBS / PowerShell 启动、
  启动的 LetRecovery 不在镜像里时，不提供这个选择，并在提示框里写明原因。
  用户选了并再次确认后，按官方逐文件索引只把那个目录换成新版本（目录可以不在官方位置），写出新镜像，再核对：
  除计划写入的文件外逐项与原镜像相同、启动索引不变、重新分析仍然启动同一个程序、wimlib 完整校验。
  任何一步不对就停止升级，不改动任何文件，也不会改成下载官方镜像。原镜像留成 `*.wim.bak`。
  发布清单里仍记官方镜像的身份，所以下次更新还会再问。
- PE 镜像的增量：先按逐文件索引算出差异。差异全在程序目录（`Program Files/LetRecoveryPE`，或缺它的上级目录）之内、
  且清单带 `subtree_patch` 时，只下载这一个小 WIM，用 `lr_core::wim_merge::merge_subtree` 直接并进本地 PE 镜像：
  数据块不解压、不重新压缩，只改写目标镜像的元数据（目录树、安全描述符、硬链接组号、引用计数、XML 统计），
  路径上的目录取官方新版的属性与时间。否则仍按逐文件下载重建。两种方式写出的新镜像都要通过同样的核对
  （与官方逐文件索引逐项一致、启动索引一致、wimlib 完整校验、SHA-256）才会替换；合并失败时改为下载完整镜像。
  原 PE 镜像带完整性表时，合并后重新算一份；目录结构有循环、元数据 SHA-1 不符、固实 / 分卷 / 可流式 WIM、
  压缩方式或块大小与增量包不同，都直接拒绝（随后改为下载完整镜像）。
  `wim_merge` 的端到端测试见 `tools/wim-merge-e2e`（CI 的 `wim-merge-e2e` 任务在 Ubuntu 上用真正的 wimlib 运行，
  含 wimlib 仓库自带的异常样本）。
- 替换：先写日志，再用同卷不覆盖的 `MoveFileExW(MOVEFILE_WRITE_THROUGH)` 先备份后替换，主程序最后替换；失败立即回滚。断电或崩溃后，下次启动在依赖检查之前前滚或回滚。
- 永不触碰：`config.json`、`log/`、`update/`、`downloads/`、`cli/`、`cache/`、`temp/`。

## 部署清单

1. **服务器**：`https://api.cloud-pe.cn/GetInfo/update.php` 由后端 cloudpe-api 处理（`letrecovery_app` 模式）。它把清单原子写入 `letrecovery.cloud-pe.cn` 网站目录的 `update/index.json`。
2. **Web**：确认 `https://letrecovery.cloud-pe.cn/update/index.json` 以静态 JSON 提供，最好 `Cache-Control: no-cache`，避免 CDN 长时间缓存旧清单。
3. **R2**：公开地址 `https://r2.letrecovery.top/LetRecovery/update/objects/<sha256>`（不通时换 `r2.cloud-pe.cn` 上的同一份） 需要和现有 `LetRecovery/*.7z` 一样可匿名下载，并支持 Range。对象带 `Cache-Control: public, max-age=31536000, immutable`。首次发布约上传 1.7 千个对象（约 0.8 GB），之后每次只上传新内容。
4. **GitHub Secrets**：沿用 `R2_ENDPOINT`、`R2_BUCKET`、`R2_ACCESS_KEY_ID`、`R2_SECRET_ACCESS_KEY`、`UPDATE_API_SECRET`，和服务器上的同名密钥用同一个值；`RELEASE_PAT` 需要能推送 `main`（清理已发布的更新日志）。

## 待发布更新日志

仓库根目录 `PENDING_CHANGELOG.json`：

```json
{
  "schema_version": 1,
  "entries": [
    { "en-US": "Fixed …", "zh-CN": "修复……" }
  ]
}
```

每条必须有 `zh-CN` 与 `en-US`，可选 `zh-TW`、`ja-JP`、`ko-KR`、`fr-FR`、`de-DE`。本地校验：

```text
cargo run --locked -p lr-core --example release_update_tool -- validate-changelog PENDING_CHANGELOG.json
```

## 存储增长

对象按内容寻址且从不删除，正在升级的客户端因此始终能下载到一致的数据。如需回收空间，只能删除最近若干个已发布清单（含其 `wim_index` 索引）都不再引用的对象，并保留当前清单引用的全部对象⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
