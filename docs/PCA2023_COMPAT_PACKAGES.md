<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# PCA2023 离线兼容资源

LetRecovery 在 UEFI 安装 Windows 10、Windows 11 或 Server 2016 及更高版本时，可以为缺少 BootEx 的旧 WIM、ESD、SWM 镜像补齐 PCA2023 启动资源。该流程完全离线，不依赖服务端目录或安装时网络⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

PCA 选择不会显示在 XP/2003、Vista、Windows 7、Windows 8/8.1、GHO/GHS 或 Legacy/BIOS 安装中。Vista/7/8/8.1 的 WIM 安装在 Secure Boot 关闭或固件仍信任 PCA2011 时保持原路径；若 Secure Boot 已启用且 PCA2011 已撤销，则在格式化前明确停止，因为这些系统不能通过 BootEx 资源包安全升级到 PCA2023。XP/2003 继续使用既有 NT5 专用引导路径。LetRecovery 的安装链只支持 x86 和 x64，不支持 ARM64 镜像。

## 资源族

发布包的 `bin/pca2023` 必须包含：

```text
pca2023-legacy-amd64.wim
pca2023-windows10-x86.wim
pca2023-modern-amd64.wim
```

- x64 Build 低于 26100 使用第一份资源；覆盖 Windows 10、Windows 11 21H2/22H2/23H2 和 Server 2016/2019/2022。
- x86 Windows 10 使用第二份资源；x86 Build 22000 及更高版本会被拒绝。
- x64 Build 26100 及更高版本使用第三份资源；覆盖 Windows 11 24H2+ 和 Server 2025+。

资源族不是任意跨版本复制。每次更换资源源版本时，必须重新完成本文末尾的虚拟机支持矩阵验证；没有验证记录不能扩大代码中的版本范围。

当前正式资源的源文件、长度、SHA-256、BootEx 文件版本和最终 WIM 哈希记录在 [`PCA2023_RESOURCES.lock.json`](PCA2023_RESOURCES.lock.json)。发布 CI 会按该清单复核底包，避免同名旧文件或未经审查的资源进入 release。当前 Win10 x64/x86 资源来自微软更新目录 KB5087544，现代 x64 资源来自微软 Windows 11 25H2 简体中文 v2 官方 ISO⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## WIM 白名单布局

每份资源 WIM 的卷索引固定为 `1`，只允许包含安装后需要写入离线 Windows 的以下路径：

```text
\Windows\Boot\EFI_EX\bootmgfw_EX.efi
\Windows\Boot\FONTS_EX\*_EX.ttf
\Windows\Boot\EFI_EX\bootmgr_EX.efi   # 可选
\Windows\Boot\EFI\boot.stl           # 可选
```

客户端在格式化前检查包是普通文件、精确匹配内嵌锁定清单中的大小和 SHA-256、索引固定为 1、核心路径完整、内部 `bootmgfw_EX.efi` 精确匹配锁定 SHA-256、具有 PCA2023 签发者且 PE 架构与目标 WIM 一致。正常系统端传给 PE 的副本另以 SHA-256 绑定；缺失、计算失败或不匹配均失败关闭。微软官方媒体脚本将 `bootmgr_EX.efi` 和 `boot.stl` 视为可选资源，LetRecovery 同样只在存在时复制。

Windows 7 的系统信任库可能尚不认识 `Windows UEFI CA 2023`，此时有效文件会因无法建立到受信任根的链而被 `WinVerifyTrust` 报为不受信任。LetRecovery 仍优先接受宿主完整验证；只有 WinTrust 明确返回纯链信任错误时，才检查 provider 中主签名与时间戳没有摘要、吊销、过期、用途等其它错误，并要求证书链精确包含微软发布 SHA-256 为 `076F1FEA90AC29155EBF77C17682F75F1FDD1BE196DA302DC8461E350A9AE330` 的 `Windows UEFI CA 2023` 证书。该兼容路径不会向宿主证书库安装证书，也不会把普通未受信任文件泛化为有效签名。

程序不会从资源包释放 BCD、脚本、注册表、日志、机器 ESP 或其他文件。注入后会再次检查离线系统中的 PCA2023 BootEx 签名⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 制作资源包

使用已安装对应微软安全更新的官方 `boot.wim` 作为来源。不要使用某台机器 ESP 的备份，也不要使用 Insider Build 充当旧系统通用源。

```powershell
pwsh .github/scripts/build-pca2023-pack.ps1 `
  -SourceWim C:\Media\sources\boot.wim `
  -ImageIndex 1 `
  -Architecture amd64 `
  -OutputWim C:\Output\pca2023-legacy-amd64.wim
```

脚本只挂载源 WIM 为只读，从固定白名单复制资源，验证微软签名和架构，再捕获最小 WIM。它不格式化、分区或修改真实磁盘。正式构建从 `letrecovery-package` 底包取得三份 WIM；缺少任一文件时 release 会停止，并将同一套资源同时放入桌面端和 PE WIM。

如果已经从微软介质或动态更新包得到仅含白名单资源的普通目录，可以使用项目内置 wimlib 打包，不需要挂载 WIM 或调用 DISM：

```powershell
cargo run -p lr-core --example build_pca2023_resource_pack --locked -- `
  C:\Payload\pca2023-legacy-amd64 `
  C:\Output\pca2023-legacy-amd64.wim `
  amd64
```

该工具要求完整的 16 个有效 SFNT BootEx 字体，拒绝符号链接和白名单外文件，验证 `bootmgfw_EX.efi` 的 PCA2023 签名、`bootmgr_EX.efi` 的微软签名及两者的 PE 架构。`boot.stl` 使用不同于 EFI PE 的签名提供程序，制作阶段必须另以 `Get-AuthenticodeSignature` 验证并把 SHA-256 写入资源锁；打包器只接受不超过 64 KiB 的普通文件。生成后工具会重新打开 WIM 并走客户端相同的包校验逻辑；已有输出默认不会覆盖，只有显式传入 `--force` 才会替换。

## BCDBoot 部署

目标离线 Windows 获得完整 `EFI_EX`、`FONTS_EX` 和 `boot.stl` 后，LetRecovery 优先执行 `bcdboot /bootex`。若当前 BCDBoot 不支持该参数，程序先用普通 BCDBoot 创建 BCD 和标准目录，再执行受控回退：

- `bootmgfw_EX.efi` 验证为 PCA2023 后替换 ESP 主入口；
- `bootmgr_EX.efi` 验证微软签名后写入配套位置；
- `*_EX.ttf` 去掉 `_EX` 后写入 ESP 字体目录；
- ESP 缺少 `boot.stl` 时补齐；
- 根据 PE 机器类型写入 `bootia32.efi` 或 `bootx64.efi` fallback，并再次验签。

`bootmgr_EX.efi` 本身不一定由 Windows UEFI CA 2023 签发，因此这里只要求有效微软签名；固件直接验证的 `bootmgfw.efi` 和 fallback 入口必须匹配最终选择的 PCA 代际。

## 发布验证

普通 CI 只做纯逻辑、签名读取和命令建模，不写 ESP。真实验证必须使用可丢弃虚拟机和 VHDX，至少覆盖：

- Win10 1607/1809/21H2/22H2 x64；
- Win10 1607/1809 x86；
- Win11 21H2/22H2/23H2、24H2/25H2 x64；
- Server 2016/2019/2022/2025 x64；
- 固件仅信任 PCA2011、同时信任两代、已撤销 PCA2011 三种状态；
- 镜像原生包含 BootEx、使用离线资源、缺包、错架构、损坏包、错误 SHA-256；
- 支持 `/bootex` 和不支持 `/bootex` 的 BCDBoot。

发布前记录三份 WIM 的来源 KB、源系统版本、文件版本、SHA-256 和虚拟机结果。资源有问题时回滚整个应用 release 或恢复上一版底包，不能静默换成其他架构或未经验证的 Build。

参考：

- [Microsoft: BCDBoot command-line options](https://learn.microsoft.com/windows-hardware/manufacture/desktop/bcdboot-command-line-options-techref-di)
- [Microsoft: Updating Windows bootable media to use the PCA2023 signed boot manager](https://support.microsoft.com/topic/d4064779-0e4e-43ac-b2ce-24f434fcfa0f)
- [Microsoft: WinVerifyTrust](https://learn.microsoft.com/windows/win32/api/wintrust/nf-wintrust-winverifytrust)
- [Microsoft: WTHelperProvDataFromStateData](https://learn.microsoft.com/windows/win32/api/wintrust/nf-wintrust-wthelperprovdatafromstatedata)
- [Microsoft: SHA-2 code signing support for Windows 7](https://support.microsoft.com/topic/84a8aad5-d8d9-2d5c-6d78-34f9aa5f8339)
- [Microsoft secureboot_objects: Make2023BootableMedia.ps1](https://github.com/microsoft/secureboot_objects/blob/main/scripts/windows/Make2023BootableMedia.ps1)

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
