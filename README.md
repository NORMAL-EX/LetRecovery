<div align="center">

# LetRecovery

**一款免费用于非商业场景、源代码公开的 Windows 系统重装工具**

[English](README_en.md) | 简体中文

[![License](https://img.shields.io/badge/License-PolyForm%20NC-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-lightgrey.svg)](https://www.microsoft.com/windows)

<img width="803" height="561" alt="image" src="https://github.com/user-attachments/assets/72720b82-416d-4fdc-9fbe-b2a63f906e73" />

</div>

---

<!-- LR-NOTICE:BEGIN (managed by update-readme.ps1; re-running replaces this whole block) -->

> [!CAUTION]
> ### 🚨 安全警告：仿冒仓库分发木马事件（仿冒仓库已下架）
>
> **最新进展（2026-12-25）：** 此前仿冒本项目的 GitHub 组织 `letrecovery` 及其仓库 `github.com/letrecovery/LetRecovery` 经我们于 **12 月 12 日**向 GitHub 举报后，**已于 12 月 13 日被下架**。但仿冒者仍可能更换名称卷土重来，且此前已下载或运行过相关文件仍存在风险。
>
> 该仿冒仓库与本项目没有任何关系，其 Releases 中提供的 `LetRecovery_x64.exe` 经静态分析确认是**木马下载器**：会削弱 Windows Defender 防护、在防火墙中放行端口、下载并运行其他程序，还会专门检测 Ledger 加密货币钱包。**如果此前已下载，请直接删除；切勿运行。**
>
> LetRecovery 的官方渠道只有本仓库 **[github.com/NORMAL-EX/LetRecovery](https://github.com/NORMAL-EX/LetRecovery)**（下载请到 [Releases](https://github.com/NORMAL-EX/LetRecovery/releases)）和官网 **[letrecovery.net](https://letrecovery.net)**。
>
> 如果你此前已经运行过仿冒程序，请展开下方说明，尽快按步骤处理。

<details>
<summary><b>事件详情 · 如何辨别真假 · 已经运行过怎么办（点击展开）</b></summary>

#### 发生了什么

2026 年 12 月，我们发现有人注册了 GitHub 组织 `letrecovery`，建立了与本项目同名的仓库，并在其 Releases 中发布植入恶意代码的程序。我们已于 12 月 12 日向 GitHub 举报，该仿冒组织及仓库已于 12 月 13 日被 GitHub 下架。以下结论来自对样本的静态分析和反混淆（样本未被实际运行）：

- 压缩包里只有一个 `LetRecovery_x64.exe`（约 89 MB），文件属性中的产品名称为 **Helios Framework**、原始文件名为 **HeliosFramework.exe**，与本项目源码无关；
- 程序会还原经过混淆的 PowerShell 脚本，以隐藏窗口运行，并请求管理员权限；
- 脚本会把 `C:\Users`、`C:\Windows`、临时目录等加入 Defender 排除项，并关闭云保护、行为监控等多项防护；
- 在防火墙中放行 TCP 入站端口 **57001、57002、56001**；
- 带有反沙箱检测，会从 Pastebin、snippet.host、hkdk.events 获取远程配置，再下载、解压并运行第二阶段程序；
- 会检查 `%APPDATA%\Ledger Live` 是否存在，并据此选择不同的载荷。

第二阶段程序尚未取得样本，实际危害可能更大。运行过的电脑请按“已被入侵”处理。

#### 如何辨别真假

- **认准来源**：正版只在本仓库 Releases 和官网发布。仿冒仓库被删除后可能换个名字卷土重来，下载前请确认地址是 `github.com/NORMAL-EX/LetRecovery`。
- **核对文件**：正版 Releases 提供的是 `LetRecovery.7z` 和 `LetRecovery-Setup-x64.exe`，主程序为 `LetRecovery.exe`，右键 → 属性 → 详细信息中的产品名称是 **LetRecovery**。显示 Helios Framework 或 HeliosFramework.exe 的一定是假的。
- **弹出管理员权限提示说明不了真假**：重装工具本来就需要管理员权限。正版只有在你于高级选项中主动勾选「移除 Defender 与 Windows 安全中心」时，才会处理**被安装的目标系统**；不会给当前系统添加 Defender 排除项、放行入站端口，也不会从 Pastebin 这类服务获取配置。

#### 已经运行过怎么办

1. **立即断网**，处理完之前不要在这台电脑上登录任何账号。
2. **恢复 Defender**：打开「Windows 安全中心 → 病毒和威胁防护 → 管理设置」，重新打开实时保护、云提供的保护和篡改防护；在「排除项」中删除所有不是你自己添加的条目（尤其是 `C:\Users`、`C:\Windows`、临时目录）。也可以在管理员 PowerShell 中运行 `Get-MpPreference | Select-Object Exclusion*` 查看。
3. **删除防火墙规则**：在管理员 PowerShell 中运行下面的命令，列出放行这三个端口的规则；确认无误后，在命令末尾加上 `| Remove-NetFirewallRule` 再运行一次即可删除。
   ```powershell
   Get-NetFirewallPortFilter | Where-Object { $_.LocalPort -match '^(57001|57002|56001)$' } | Get-NetFirewallRule
   ```
4. **全盘查杀**：恢复防护后运行一次「Microsoft Defender 脱机版扫描」，或用其他可信的杀毒软件全盘扫描。由于第二阶段程序未知，**最稳妥的做法是备份数据后格式化重装系统**。
5. **修改密码**：在另一台干净的设备上修改重要账号（邮箱、QQ / 微信、支付、游戏、GitHub 等）的密码，并开启两步验证。
6. **加密货币钱包**：Ledger 官方永远不会让你在电脑或手机上输入 24 个助记词。如果你曾在这台电脑上输入过助记词，或钱包软件出现过异常提示，请视为助记词已泄露，立即创建新钱包（新助记词）并转移资产。

发现其他仿冒仓库或网站，欢迎在 [Issues](https://github.com/NORMAL-EX/LetRecovery/issues) 告诉我们，也可以直接向 GitHub 举报（[举报方法](https://docs.github.com/en/communities/maintaining-your-safety-on-github/reporting-abuse-or-spam)）。

</details>

> [!NOTE]
> ### 📢 关于后续更新
>
> 接下来本仓库可能会**很长一段时间没有更新**。项目没有停更，我们正在准备一次大版本更新 **LetRecovery (Next)**：
>
> - **全新 Fluent 界面**：基于我们自研的 Rust 界面库重写，与 WinUI 3（Fluent 2）几乎 1:1 一致；
> - **兼容性不打折**：依然支持 Windows 7 – 11，并可在 WinPE 中运行；
> - **许可证变更**：Next 将改用 **Apache License 2.0 及附加条款**（以新版本附带的 LICENSE 为准）。已发布的版本仍按原有许可证（PolyForm Noncommercial 1.0.0 及[用户协议](USER_TERMS.md)）授权。
>
> Next 正式发布后会在本仓库公布。在此之前，在其他地方看到以「LetRecovery Next / 新版 / 内测版」为名提供的下载，请不要轻信。

<details open>
<summary><b>🖼️ 抢先看：LetRecovery (Next) 界面预览（内部测试版截图，正式版可能会有调整）</b></summary>
<br>
<p align="center">
  <img src="docs/images/next/home.png" width="49%" alt="LetRecovery (Next) 主页">
  <img src="docs/images/next/install.png" width="49%" alt="LetRecovery (Next) 系统安装">
</p>
<p align="center">
  <img src="docs/images/next/toolbox.png" width="49%" alt="LetRecovery (Next) 工具箱">
  <img src="docs/images/next/about.png" width="49%" alt="LetRecovery (Next) 关于">
</p>

</details>

<!-- LR-NOTICE:END -->

> 💡 **LetRecovery 在 PolyForm Noncommercial 1.0.0 许可范围内免费使用并公开源代码。** 该许可证不是 OSI 认可的传统开源许可证，禁止商业用途。请仅从本页下方的官方渠道获取。

> ⚠️ **严禁将本项目用于任何违反[用户协议](USER_TERMS.md)的行为。** 对侵权、违规分发、未经授权的商业定制及其他违约使用，作者保留依法追究责任的权利；作者同时保留在适用法律及既有许可约束允许的范围内，随时调整后续版本授权方式或停止公开后续版本源代码的权利。

> 📢 **维护交接：** 原作者现已进入高中阶段，后续日常维护将由 [**hwyyds-skidder-team**](https://github.com/hwyyds-skidder-team) 接替。项目原有作者署名、许可证和使用条款不因此改变。

## ✨ 功能特性

### 🖥️ 系统安装
- **多格式镜像** - WIM / ESD / SWM / GHO / ISO（含 Windows XP / 2003 i386 文本模式安装），自动挂载解析、多分卷选择
- **桌面 & WinPE 双端** - 桌面端一键部署；重装当前系统盘时自动写引导、重启进 WinPE 完成
- **BitLocker 加密盘重装** - 自动解锁/解密 BitLocker 加密的系统盘后再部署
- **无人值守** - 内置生成或自定义 unattend.xml，并自动检测源镜像/安装介质内嵌的应答文件，按检测结果默认勾选
- **引导模式** - UEFI / Legacy 自动识别，可手动指定

### 💾 系统备份
- **完整 / 增量备份** - 备份系统分区为 WIM / ESD / SWM / GHO
- **自定义命名与描述**

### 🌐 在线下载
- **系统镜像 / 常用软件** - 在线获取，Aria2 多线程加速
- **PE 完整性与定制兼容** - 联网下载优先校验 SHA-256，并兼容现有 MD5 配置；随包 `bin/pe` 保持用户可定制，不会因修改 WIM 被远端哈希阻断

### 🔧 高级选项
- 格式化分区、引导修复（UEFI / Legacy）
- 驱动导出（DISM API）/ 导入、磁盘控制器驱动注入
- 注册表注入、移除预装 UWP、OOBE 绕过联网、禁用更新 / Defender 等系统优化
- WiFi 配置迁移

### 🛠️ 工具箱
- **BitLocker 管理** - 解锁 / 解密 / 挂起·恢复保护 / 查看恢复密钥
- **密码重置** - 在线（当前系统）或离线（其他系统）清除账户密码
- **镜像校验 / 文件哈希校验** - 部署前校验镜像完整性
- **一键分区 / 分区对拷 / 批量格式化**
- **无损扩大 C 盘** - 无损扩大当前系统 C 盘：若本机缺少 WinPE 会自动下载，安装 PE 引导后重启进 WinPE 完成扩容
- **驱动备份还原、导入存储驱动**
- **移除 APPX 应用、英伟达驱动卸载、系统时间校准、查看 GHO 密码、SpaceSniffer 磁盘分析、一键修复引导**

---

## 🚀 快速开始

### 系统要求

- 正常系统端：Windows 7–11（64 位，单一通用版本）
- WinPE 端：与项目发布包配套的 64 位 WinPE
- 管理员权限
- 至少 4GB 可用内存
- 支持 UEFI 或 Legacy BIOS 启动

可部署的目标镜像范围比运行环境更广，包含功能列表中列出的 Windows XP/2003 及较新 Windows 版本；旧系统能否正常启动仍取决于硬件、固件模式和驱动支持。

### 使用方法

1. **下载软件** - 从 [Releases](https://github.com/NORMAL-EX/LetRecovery/releases) 页面下载最新版本
2. **以管理员身份运行** - 右键点击程序，选择"以管理员身份运行"
3. **选择镜像** - 在"系统安装"页面选择本地或在线镜像
4. **选择目标分区** - 选择要安装系统的目标分区
5. **开始安装** - 点击"开始安装"按钮

> ⚠️ **警告**: 安装系统会格式化目标分区，请提前备份重要数据！

---

## 📁 项目结构

```
LetRecovery/
├── lr-core/             # 两端共享的纯逻辑与 Windows 适配层
├── 正常系统端/          # Windows 桌面环境版本
├── PE端/                # WinPE 环境版本
├── assets/              # 发布时使用的语言和资源文件
├── docs/                # 设计与第三方二进制溯源文档
├── Cargo.toml           # Rust workspace
├── Cargo.lock           # 已锁定的应用依赖图
└── LICENSE              # PolyForm Noncommercial 1.0.0
```

---

## 🛠️ 技术栈

| 技术 | 用途 |
|------|------|
| **Rust** | 主要编程语言 |
| **原生 Win32 / windows-rs** | 正常系统端与 PE 端界面、Windows API 边界 |
| **tokio** | 异步运行时 |
| **aria2** | 高速下载引擎 |
| **wimlib / WIMGAPI / DISM** | 系统镜像部署、捕获与驱动维护 |
| **Ghost** | GHO 镜像恢复 |

---

## 🏗️ 从源码构建

### 前置条件

- Rust 1.88.0 与该工具链的 `rust-src` 组件（正常端 Win7 构建与 CI 固定使用该版本）
- Visual Studio Build Tools 2022，并安装“使用 C++ 的桌面开发”和 Windows 10/11 SDK
- 完整发布打包还需要 7-Zip 与 Windows DISM/ADK 环境

### 构建步骤

```bash
# 克隆仓库
git clone https://github.com/NORMAL-EX/LetRecovery.git
cd LetRecovery

# 正常系统端必须使用 Win7 目标重编译标准库，并在构建后检查导入表
rustup toolchain install 1.88.0 --component rust-src
powershell -ExecutionPolicy Bypass -File .github/scripts/build-win7-normal.ps1

# PE 端仅运行在现代 WinPE，继续使用普通 Windows MSVC 目标单独构建
cargo +1.88.0 build -p letrecovery-pe --release --locked --target x86_64-pc-windows-msvc

```

> 不要用 `cargo build --workspace --release` 生成要在 Windows 7 上运行的正常端程序。该命令会使用宿主机的 `x86_64-pc-windows-msvc` 标准库，可能静态导入 Windows 8+ API。本地与 Release 必须统一通过 `build-win7-normal.ps1` 生成并验证 `target/x86_64-win7-windows-msvc/release/LetRecovery.exe`。

提交前应运行：

```bash
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests" -- -D warnings -A clippy::uninlined_format_args
cargo test --workspace --no-run --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests"
cargo test -p lr-core --locked
cargo test -p letrecovery-pe --locked --features non-elevated-tests
cargo test -p LetRecovery --locked --features non-elevated-tests
```

CI 会在 Pull Request 和 `main` push 上编译全部测试目标并运行确定性单元测试。官网由独立私有仓库维护；本仓库创建 Release 成功后会同步更新其 `version.json`。CI 不会执行真实格式化、分区、BCD、DISM 写盘或重启；这些流程必须在隔离虚拟机和专用测试盘上另行验证。内置 `libwim-15.dll` 的版本、许可证和哈希见 [第三方二进制清单](docs/THIRD_PARTY_BINARIES.md)。

---

## 📄 许可证

本项目采用 [PolyForm Noncommercial License 1.0.0](LICENSE) 许可证。

这是一个 source-available（源代码公开）许可证，不是 OSI 批准的开源许可证，也不应笼统描述为传统意义上的“开源软件”。

- ✅ 允许个人学习、研究和非商业使用
- ✅ 允许修改和分发（需保留版权声明）
- ❌ 禁止商业用途

安全问题请按 [SECURITY.md](SECURITY.md) 中的方式私下报告。参与开发前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

---

## 🙏 致谢

- PE 下载服务由 **Cloud-PE 云盘** 提供
- 感谢 **[电脑病毒爱好者](https://github.com/HelloWin10-19045)** 提供 WinPE

---

## 👥 作者与维护团队

- **原作者：** [NORMAL-EX](https://github.com/NORMAL-EX)（又称 dddffgg）
- **当前维护团队：** [hwyyds-skidder-team](https://github.com/hwyyds-skidder-team)

感谢所有参与测试、反馈与代码贡献的社区成员。

---

## 🔗 相关链接

- 🌐 **官网**: [letrecovery.net](https://letrecovery.net)
- 📦 **发布页**: [GitHub Releases](https://github.com/NORMAL-EX/LetRecovery/releases)
- 🐛 **问题反馈**: [GitHub Issues](https://github.com/NORMAL-EX/LetRecovery/issues)

---

<div align="center">

**如果觉得这个项目有帮助，欢迎给个 ⭐ Star！**

</div>
