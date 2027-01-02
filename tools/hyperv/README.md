<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# 虚拟机测试

在 Hyper-V 虚拟机里真实地安装、备份、恢复、扩容，再用 Windows 自己的命令核对结果。脚本自己建虚拟机、自己装 Windows，不需要人在旁边操作⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

它只碰名字以 `LRT-` 开头的虚拟机，和工作目录里的虚拟硬盘；挂载的盘会先确认是虚拟硬盘，这台电脑自己的硬盘和系统不会动。

> 脚本的逻辑用假的虚拟机检查过（`SelfTest.ps1`），但写的时候没有 Hyper-V 可用，**还没有在真的虚拟机上完整跑过**。第一次跑，先用 `-Tag quick` 把脚本本身的问题找出来。

## 要准备什么

- 能用 Hyper-V 的 Windows 10 / 11 专业版、企业版，或者 Windows Server（家庭版没有 Hyper-V）
- 空闲的内存 5 GB 以上，硬盘 120 GB 以上
- Windows 10 或 11 的 64 位安装 ISO，最好带专业版（测 BitLocker 要用）
- 完整的发布包 `LetRecovery.7z`，或者解压好的文件夹。只有 exe 不行，要用到里面的安装环境

## 怎么跑

用管理员身份打开终端，在仓库根目录：

```powershell
$test = '.\tools\hyperv\Test-LetRecovery.ps1'
powershell -ExecutionPolicy Bypass -File $test Check -Package D:\LetRecovery.7z -WindowsIso D:\Win11.iso
powershell -ExecutionPolicy Bypass -File $test Start -Package D:\LetRecovery.7z -WindowsIso D:\Win11.iso -Tag quick
powershell -ExecutionPolicy Bypass -File $test Wait
```

参数会记住，之后可以只写 `Start -Tag core`、`Start -OnlyFailed`。

| 动作 | 作用 |
| --- | --- |
| `Check` | 检查这台电脑能不能跑，缺什么、怎么补 |
| `List` | 列出全部场景 |
| `Start` | 在后台开始，马上返回 |
| `Status` | 现在到哪一步了 |
| `Wait` | 等到有新结果、全部跑完，或者超过 `-TimeoutSeconds`（默认 540 秒） |
| `Stop` | 停止，并关掉测试虚拟机 |
| `Run` | 在前台运行，跑完才返回（CI 用） |
| `Clean` | 删掉测试虚拟机和临时文件；加 `-All` 连缓存和报告一起删 |

退出代码：0 全部通过；1 有没通过的；2 还在运行；3 没能开始⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

常用参数：

- `-UseLocalBuild`：把发布包里的主程序和 PE 程序换成本机刚编译的。改了代码以后要加上它，否则测的还是发布包里的旧程序。这个选择也会记住，想改回去就写 `-UseLocalBuild:$false`。
- `-Tag quick | core | full`：先跑几个快的；主要功能（默认）；全部。
- `-Scenario install-*,expand`：只跑这些，可以用通配符。`-Skip` 相反。
- `-OnlyFailed`：只跑上次没通过、没跑到的。
- `-ExtraIso D:\Win7.iso,D:\Win10.iso`：另外再测这些系统的安装。
- `-Setup D:\LetRecovery-Setup-x64.exe`：测试安装程序。
- `-KeepFailed`：没通过的场景保留虚拟机，方便打开看。

第一次要制作基础系统，之后会直接用缓存。

## 让 AI 来跑

用管理员身份打开 AI 工具，把下面这段发给它，路径换成自己的：

```text
按照 tools/hyperv/README.md 做虚拟机测试。
发布包：D:\LetRecovery.7z    Windows 镜像：D:\Win11.iso
先编译，用 -UseLocalBuild 测本机的代码。先跑 quick，都通过后跑 core。
有没过的，查清原因并修好，再用 -OnlyFailed 重跑，直到全部通过，或者遇到要我决定的事。
最后告诉我哪些通过、哪些没过、哪些没跑到，没跑的不要说成通过。
```

## 给 AI 的说明

### 可以做的和不能做的

- 可以在这台电脑上运行这里的脚本，它的操作都在一次性的虚拟机里。
- 不要在这台电脑上直接运行 LetRecovery 的安装、分区、格式化、修复引导这些命令，也不要对不是 `LRT-` 开头的虚拟机做任何操作。
- 可以改脚本里的错误。不要为了让场景通过而删掉、放宽检查，或者加上“失败也算通过”的处理。改完先运行 `SelfTest.ps1`。

### 步骤

1. 编译（代码没有变化就不用重来）：

   ```powershell
   powershell -ExecutionPolicy Bypass -File .github\scripts\build-win7-normal.ps1
   cargo build -p letrecovery-pe --release --locked
   ```

2. `Check -Package … -WindowsIso … -UseLocalBuild`。缺的东西自己能补就补；要重启电脑、要下载 ISO 这类，告诉用户。
3. `Start … -UseLocalBuild -Tag quick`，然后反复运行 `Wait`。退出代码 2 表示还没跑完，继续 `Wait`，不要自己加循环或者长时间的 sleep。加 `-Json` 可以得到机器可读的进度。
4. quick 都通过后 `Start -Tag core`。
5. 有没过的，按下面的办法查。修好以后重新编译，`Start -OnlyFailed`。

### 没通过时怎么查

报告在工作目录的 `runs\<编号>\report.md`，每个场景有自己的文件夹：

| 文件 | 内容 |
| --- | --- |
| `result.json` | 每一项检查的结果 |
| `failure.png` | 失败时虚拟机的画面。**先看它**，蓝屏、错误提示一眼就能看出来 |
| `screens\` | 整个过程的截图，文件名里是开始后多久 |
| `jobs\` | 每条命令的输出；`.err.txt` 是进度 |
| `logs\` | 从虚拟硬盘里取出的日志和分区表。`LetRecovery\Logs\LetRecovery-install.log` 是安装日志，先看它的最后一段 |
| `error.txt` | 测试脚本自己出错的位置 |

先分清是谁的问题：

- **没过**（failed）：检查结果和预期不一样，多半是 LetRecovery 的问题。在日志里找到第一处出错的地方，再去看对应的代码。
- **出错**（error）：测试自己没能进行下去。看 `error.txt`，通常是环境或脚本的问题。
- “重启后的安装全部完成”没过，说明是 `stuck`：画面和处理器长时间不动。正式版的安装环境失败后会停在错误页面，看 `failure.png` 上写了什么。
- 同一个场景反复跑结果不一样，先怀疑脚本的等待时间或判断方法，不要直接重跑到通过为止。

### 汇报

写清楚：跑了哪些场景，通过、没过、跳过、没跑到的各有哪些；没过的原因是什么，改了什么；哪些改动还没有重新验证。`gui` 和 `pe-desktop` 会在报告里留下截图，要打开看过才能说界面正常⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 场景

`core` 包含 `quick`，`full` 是全部。

| 场景 | 内容 | 从哪一档开始 | 需要 |
| --- | --- | --- | --- |
| `cli` | 只读命令：结果和 Windows 自己的数据一致 | quick |  |
| `cli-errors` | 写错的命令、缺少确认、没有权限时都会拒绝 | quick |  |
| `gui` | 界面能打开、不崩溃（截图留给人看） | quick |  |
| `setup` | 安装程序：静默安装、运行、卸载 | quick | `-Setup` |
| `tools-disk` | 一键分区、批量格式化、分区对拷 | quick |  |
| `tools-system` | 驱动备份、移除预装应用、清空密码、重置网络、修复引导 | core |  |
| `tools-bitlocker` | BitLocker：读取密钥、挂起、解锁、解密 | core |  |
| `backup-data` | 备份数据分区：WIM、ESD、SWM，追加和替换 | core |  |
| `backup-system-wim` | 备份正在使用的系统（WIM）并恢复 | core |  |
| `backup-system-swm` | 备份正在使用的系统（SWM 分卷）并恢复 | core |  |
| `backup-system-gho` | 备份正在使用的系统（Ghost）并恢复 | core | 发布包里有 Ghost |
| `backup-system-esd` | 备份正在使用的系统（ESD）并恢复 | full |  |
| `install-wim` | 重装系统：UEFI、安全启动、WIM | core |  |
| `install-esd` | 重装系统：ESD | core |  |
| `install-swm` | 重装系统：SWM 分卷 | core |  |
| `install-bios` | 重装系统：传统 BIOS、MBR 分区 | core |  |
| `install-dvd` | 重装系统：镜像在光驱里（挂载的 ISO） | full |  |
| `install-keep-files` | 重装系统：保留个人文件 | core |  |
| `install-one-partition` | 重装系统：电脑只有一个分区，临时缩小 C 盘 | core |  |
| `install-whole-disk` | 全盘重装 | core |  |
| `install-dual-boot` | 创建双系统 | core |  |
| `install-bitlocker` | 重装系统：C 盘用 BitLocker 加密 | core |  |
| `install-options` | 重装系统：高级选项全部打开 | core |  |
| `install-local-user` | 重装系统：普通本地账户，中文用户名 | core |  |
| `install-other-partition` | 不重启，直接装到另一个分区 | core |  |
| `install-fake-size` | 重装系统：硬盘报告假的容量（模拟解码软件） | core |  |
| `install-hidden-disk` | 重装系统：硬盘拒绝查询（模拟解码软件） | core |  |
| `install-no-shrink` | 重装系统：设置为不改动分区 | full |  |
| `refuse-bad-image` | 镜像损坏：停止安装，原系统不受影响 | core |  |
| `refuse-small-partition` | 目标分区太小：不格式化，文件还在 | core |  |
| `refuse-no-space` | 哪里都放不下安装文件：停止安装，原系统不受影响 | core |  |
| `expand` | 扩大 C 盘：后面有空闲空间 | core |  |
| `expand-move` | 扩大 C 盘：移动后面的分区 | core |  |
| `pe-desktop` | 进入安装环境的桌面，再回到 Windows | core |  |
| `extra-1`… | 重装成 `-ExtraIso` 里的系统 | core | `-ExtraIso` |

没有覆盖的，要另外用真机验证：各种品牌电脑的固件和硬盘控制器、真的解码软件、Wi-Fi 迁移、在线下载、Windows XP / 2003、在安装环境的界面里手动操作。

## 改脚本、加场景

- `lib\Scenarios.ps1` 是全部场景，一个场景大约十几行，照着现有的写。
- `lib\Flow.ps1` 是反复用到的流程（开虚拟机、离线检查、安装），`HyperV.ps1`、`Guest.ps1`、`Images.ps1` 是下面几层，`Runner.ps1` 管进度和报告。
- 能用 Windows 自己的命令核对的，不要只信 LetRecovery 报告的结果。
- 脚本要能在 Windows PowerShell 5.1 里运行，文件保存成带 BOM 的 UTF-8。双引号字符串里不要用中文弯引号，PowerShell 会把它当成字符串的结束。
- 新场景在 `SelfTest.ps1` 里补一种会让它失败的毛病，确认真的查得出来。

`SelfTest.ps1` 不需要 Hyper-V，几秒钟跑完：

```powershell
powershell -ExecutionPolicy Bypass -File .\tools\hyperv\SelfTest.ps1
```

## 在 GitHub Actions 里跑

`.github/workflows/vm-test.yml` 要在自己的电脑上装一个 GitHub 自托管 runner（以管理员身份运行，标签 `hyperv`，并用 `Set-ExecutionPolicy RemoteSigned` 允许运行脚本）。装好后，在 Actions 页面手动运行 **VM test**，填上这台电脑上发布包和 ISO 的路径。改了这个文件夹里的脚本时，会自动运行 `SelfTest.ps1`。

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
