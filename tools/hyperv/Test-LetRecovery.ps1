# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
<#
.SYNOPSIS
    在 Hyper-V 虚拟机里真实测试 LetRecovery：安装、备份、恢复、扩容、工具箱。

.DESCRIPTION
    自己建虚拟机、自己装 Windows、自己核对结果，不需要人在旁边操作。只碰名字以 LRT- 开头的虚拟机和工作目录里的
    虚拟硬盘，不碰这台电脑自己的硬盘和系统。用法和怎样看结果见同一个文件夹的 README.md。

    要用管理员身份运行。动作：
      Check    检查这台电脑能不能跑测试，缺什么、怎么补
      List     列出全部场景
      Start    在后台开始测试，马上返回
      Status   现在到哪一步了
      Wait     等到有新结果、全部跑完，或者超过 -TimeoutSeconds
      Stop     停止测试
      Run      在前台运行，跑完才返回（CI 用）
      Clean    删掉测试虚拟机和临时文件；加 -All 连缓存和报告一起删

    退出代码：0 全部通过；1 有场景没通过；2 还在运行；3 没能开始（环境或参数有问题）。

.EXAMPLE
    .\Test-LetRecovery.ps1 Start -Package D:\LetRecovery.7z -WindowsIso D:\Win11.iso -Tag quick
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('Check', 'List', 'Start', 'Status', 'Wait', 'Stop', 'Run', 'Clean')]
    [string]$Action = 'Check',
    # 完整的发布包：LetRecovery.7z，或者解压好的文件夹
    [string]$Package,
    # Windows 10 / 11 的安装 ISO，64 位，最好带专业版
    [string]$WindowsIso,
    # 用哪个版本：EditionId（如 Professional）或者编号；不写就自动选专业版
    [string]$Edition,
    # 另外再测这些系统的安装，用逗号分开
    [string[]]$ExtraIso,
    # 安装程序 LetRecovery-Setup-x64.exe；给了才测安装和卸载
    [string]$Setup,
    # 把发布包里的主程序和 PE 程序换成本机刚编译的
    [switch]$UseLocalBuild,
    # 只跑这些场景，可以用通配符，用逗号分开
    [string[]]$Scenario,
    # quick：先跑几个快的；core：主要功能（默认）；full：全部
    [ValidateSet('quick', 'core', 'full', 'extra')][string]$Tag = 'core',
    [string[]]$Skip,
    # 只跑上一次没通过、没跑到的
    [switch]$OnlyFailed,
    # 工作目录，至少要有 120 GB 空闲；不写就放在空闲最多的盘
    [string]$WorkDir,
    # 虚拟机接到哪个虚拟交换机；不写就没有网络，避免测试机发统计、装更新
    [string]$SwitchName,
    [ValidateRange(2, 64)][int]$MemoryGB = 4,
    [ValidateRange(0, 64)][int]$Cpu = 0,
    [ValidateRange(1, 86400)][int]$TimeoutSeconds = 540,
    # 没通过的场景保留虚拟机，方便打开看
    [switch]$KeepFailed,
    [switch]$StopOnFailure,
    # Status、Wait、List、Check 输出 JSON
    [switch]$Json,
    [switch]$All,
    # 后台进程自己用的
    [string]$RunId
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch { Write-Verbose "$_" }

# 截图要用到只有 Windows PowerShell 才有的命令；从 PowerShell 7 启动时换过去
if ($PSVersionTable.PSEdition -eq 'Core' -and -not $env:LRT_SELFTEST) {
    $line = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $PSCommandPath)
    foreach ($key in $PSBoundParameters.Keys) {
        $value = $PSBoundParameters[$key]
        if ($value -is [switch]) { if ($value) { $line += "-$key" } }
        else { $line += "-$key"; $line += (@($value) -join ',') }
    }
    & "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" @line
    exit $LASTEXITCODE
}

foreach ($file in 'Common', 'HyperV', 'Guest', 'Images', 'Flow', 'Scenarios', 'Runner') { . (Join-Path $PSScriptRoot "lib\$file.ps1") }

# 用 -File 启动时，“a,b” 会作为一个字符串传进来
function Split-LrtList([string[]]$Values) { return @($Values | ForEach-Object { "$_" -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ }) }

if (-not $WorkDir) { $WorkDir = Get-LrtDefaultWorkDir }
Initialize-LrtWorkspace $WorkDir

$options = @{
    Package = $Package; WindowsIso = $WindowsIso; Edition = $Edition; ExtraIso = (Split-LrtList $ExtraIso); Setup = $Setup
    UseLocalBuild = [bool]$UseLocalBuild; SwitchName = $SwitchName; MemoryGB = $MemoryGB; Cpu = $Cpu
    KeepFailed = [bool]$KeepFailed; StopOnFailure = [bool]$StopOnFailure; Tag = $Tag
    Scenario = (Split-LrtList $Scenario); Skip = (Split-LrtList $Skip); OnlyFailed = [bool]$OnlyFailed
}

$code = 3
try {
    switch ($Action) {
        'Check' { $code = Show-LrtCheck (Get-LrtSettings $options $PSBoundParameters) -AsJson:$Json }
        'List' { $code = Show-LrtList (Get-LrtSettings $options $PSBoundParameters) -AsJson:$Json }
        'Start' { $code = Start-LrtRun (Get-LrtSettings $options $PSBoundParameters) $PSCommandPath }
        'Status' { $code = Show-LrtStatus -AsJson:$Json }
        'Wait' { $code = Wait-LrtRun $TimeoutSeconds -AsJson:$Json }
        'Stop' { $code = Stop-LrtRun }
        'Clean' { $code = Clear-LrtWorkspace ([bool]$All) }
        'Run' {
            if (-not $RunId) { $RunId = New-LrtRun (Get-LrtSettings $options $PSBoundParameters) }
            $code = Invoke-LrtRun $RunId
        }
    }
} catch {
    Write-LrtLog "$_" 'error'
    if ($_.ScriptStackTrace) { Write-Verbose $_.ScriptStackTrace }
    $code = 3
}
exit [int](@($code) | Select-Object -Last 1)
