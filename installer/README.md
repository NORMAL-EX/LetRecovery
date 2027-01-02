<!-- LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。转载请注明出处：https://letrecovery.net -->
# LetRecovery 安装程序

`LetRecovery-Setup-x64.exe` 是一个离线安装程序：前面是安装程序本体（`setup/`，界面与主程序一样用 FluentRS），后面跟着一个 ZIP，装着完整的 `pkg/`。支持 64 位 Windows 7 SP1 到 Windows 11。

## 构建

先构建程序，再打包：

```powershell
powershell -ExecutionPolicy Bypass -File .github\scripts\build-win7-normal.ps1
powershell -ExecutionPolicy Bypass -File installer\build-installer.ps1
```

输出在 `installer\output\LetRecovery-Setup-x64.exe`。脚本最后会让安装程序自己核对一遍内容，不通过就报错。`-RequireSignature` 用于配置签名以后的正式发布⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

只看界面、不写任何文件：

```powershell
cargo run -p letrecovery-setup --features ui-demo --profile ui-demo
```

## 行为

- **安装位置自动选**：优先选重装系统后还在的盘，再看剩余空间和是不是固态硬盘。没有别的合适的盘时装到 `Program Files\LetRecovery`。装过的沿用原来的位置。规则在 `lr-core/src/drive_choice.rs`，和主程序选下载位置用的是同一份。
- 界面照 Windows 的“应用安装程序”（双击 MSIX 时出现的窗口）：一个窗口从头到尾，左上角标题、发布者和版本，左下角“准备就绪后启动”，右下角两个按钮。勾着的话，装好就打开 LetRecovery 并关掉自己。
- 第一次安装会放桌面图标；更新时照现在的样子，不把用户删掉的又放回来。
- 装到系统盘以外时，文件夹只允许管理员修改。程序以管理员身份运行，普通程序不能替换里面的文件。
- 先解压到 `.setup-new` 并逐个核对 SHA-256，再用改名的方式换上去。中途取消或出错，原来的程序不变。
- 更新时保留 `config.json`、下载的文件和日志，删除新版本不再需要的文件。
- 从 Inno Setup 版升级时，会撤掉它的卸载程序和条目。
- 卸载默认保留设置、下载的文件和日志，可以勾选一起删除。
- 日志在 `C:\Windows\Temp\LetRecovery-Setup-<进程号>.log`。

## 命令行

| 参数 | 作用 |
| --- | --- |
| `--silent`（`/S`、`/VERYSILENT`） | 不显示界面 |
| `--dir <文件夹>`（`/DIR=文件夹`） | 安装位置 |
| `--no-desktop-icon` | 不放桌面图标 |
| `--verify` | 只检查安装内容是否完整 |

卸载：`Uninstall.exe --silent`，加 `--remove-data` 同时删除设置、下载的文件和日志⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

退出代码：0 成功，1 失败，2 用户取消，3 LetRecovery 正在运行⁣​‌​​‌‌​​​‌​‌​​‌​​‌​‌​‌​​​‌​​​​​​​‌​​​​‌‌​‌​‌​​​​​‌​​​‌​​⁣。

## 旧的 Inno Setup 版

`LetRecovery.iss`、`languages/` 和 `build-inno-installer.ps1` 暂时保留。新安装程序出问题时，可以在“Build and Release”里把 `installer` 选成 `inno`。确认新的没有问题以后可以删掉。

`languages/ChineseSimplified.isl` 是 Inno Setup 官方的简体中文翻译，SHA-256 为 `6753BE2C5E2740D859900FD902824DB2EC568DA5C5B52486524C9762D778B0B0`。

---

© 2026-present LetRecovery Team (Cloud-PE Dev.)
