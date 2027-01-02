<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# wim-merge-e2e

`lr-core/src/wim_merge.rs`（PE 镜像程序目录的子树合并）的端到端测试。直接引用同一份源文件编译，
用真正的 `wimlib-imagex` 生成各种 WIM，再比对合并结果⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 运行

```sh
sudo apt-get install -y wimtools ntfs-3g     # wimlib-imagex、libwim.so.15、mkntfs
cargo run --release --manifest-path tools/wim-merge-e2e/Cargo.toml
```

可选环境变量：`WIM_FIXTURES`（wimlib 仓库 `tests/wims` 里的异常样本所在目录；设置后额外跑一遍，见下）、`WIMLIB_PATH`（压缩器所在的 wimlib 动态库，默认 `libwim.so.15`）、`WIM_E2E_WORK`（工作目录，默认系统临时目录下的
`lr-wim-merge-e2e`）。

## 覆盖的情形

“官方新版”由 wimlib 自己的 `update` 在旧版上替换程序目录得到，作为对照。每种情形都：
用 `extract_subtree` 从官方新版取出程序目录 → `merge_subtree` 合并进旧版 → 检查

- `wimlib-imagex verify` 通过，`check_wim` 自检通过；
- `wimlib-imagex dir --detailed` 的清单与官方新版逐项相同（属性、安全描述符、时间、流的摘要 / 大小 / 引用计数、链接数；
  只去掉数据在文件里的位置、硬链接组号、访问时间）；
- 释放出来的文件逐字节相同（含符号链接、空文件、空目录），硬链接仍是硬链接，新旧两组不串号；
- 其他镜像不变，XML 统计、名称、启动索引、压缩方式、块大小正确；
- 文件大小与 wimlib 整理（optimize）后的官方新版相近（旧版独有的数据块没有留下）；
- 再合并一次结果不变。

情形：LZX、XPRESS、LZMS（非固实）、不压缩、64K 块、多镜像且启动索引为 2、原来没有程序目录、连上级目录都没有、
几千个文件（元数据跨多个压缩块）、带完整性表（--check）、8.3 短文件名（模仿 DISM 捕获的镜像，用 `rewrite_image` 加上）、
目录项末尾的标签项（--unix-data）、NTFS 卷（ntfs-3g，带 Windows 安全描述符与命名数据流）；以及应当拒绝的情形：压缩方式不同、
块大小不同、固实 WIM、路径不存在、镜像号越界、元数据损坏⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

异常样本（`WIM_FIXTURES`，CI 会从 wimlib 仓库下载）：循环目录、重名、`..` 路径、超长路径、空 DACL、旧格式扩展属性、
数据损坏的 WIM。要求解析与合并都不崩溃、不卡死（每个限时 20 秒）；循环目录必须被拒绝；能处理的样本“取出 + 合并回自己”后
wimlib 校验结果与原文件相同、目录清单不变⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
