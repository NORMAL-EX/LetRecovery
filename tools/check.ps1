# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
<#
.SYNOPSIS
    一键检查：自动格式化代码，编译和测试各个部分，把结果打成一个包。

.DESCRIPTION
    双击仓库根目录的 check.cmd 就能运行。结果在 check-results 文件夹里，是一个 zip：

      log.txt      先是结论和全部错误，后面是每一步的完整输出
      formatted\   这次自动格式化改过的文件

    只检查和测试，不发布，不碰磁盘分区。测试用的是不需要管理员权限的版本。

.PARAMETER Quick
    只检查能不能编译，不运行测试。
#>
[CmdletBinding()]
param([switch]$Quick)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch { }
$env:CARGO_TERM_COLOR = 'never'
$env:CARGO_TERM_PROGRESS_WHEN = 'never'

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path.TrimEnd('\')
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$results = Join-Path $root 'check-results'
$work = Join-Path $results "LetRecovery-check-$stamp"
$utf8 = New-Object Text.UTF8Encoding($false)
New-Item -ItemType Directory -Force -Path $work | Out-Null

$features = 'LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests'
$plan = @(
    @{ Title = '自动格式化'; Build = $false; Command = 'cargo fmt -p lr-core -p letrecovery-next-ui -p LetRecovery -p letrecovery-pe -p letrecovery-setup' }
    @{ Title = '检查界面演示版'; Build = $true; Command = 'cargo check -p LetRecovery -p letrecovery-setup --features LetRecovery/ui-demo,letrecovery-setup/ui-demo --locked --keep-going' }
    @{ Title = '检查正式版'; Build = $true; Command = 'cargo check --workspace --all-targets --locked --keep-going' }
    @{ Title = '代码规范（clippy）'; Build = $true; Command = "cargo clippy --workspace --all-targets --locked --keep-going --features `"$features`" -- -A clippy::uninlined_format_args" }
    @{ Title = '检查更新日志'; Build = $false; Command = 'cargo run --locked -p lr-core --example release_update_tool -- validate-changelog PENDING_CHANGELOG.json' }
)
if (-not $Quick) {
    $plan += @(
        @{ Title = '测试 lr-core'; Build = $false; Command = 'cargo test -p lr-core --locked --no-fail-fast' }
        @{ Title = '测试界面'; Build = $false; Command = 'cargo test -p letrecovery-next-ui --locked --no-fail-fast' }
        @{ Title = '测试安装程序'; Build = $false; Command = 'cargo test -p letrecovery-setup --locked --no-fail-fast' }
        @{ Title = '测试 PE 端'; Build = $false; Command = 'cargo test -p letrecovery-pe --locked --no-fail-fast --features non-elevated-tests' }
        @{ Title = '测试主程序'; Build = $false; Command = 'cargo test -p LetRecovery --locked --no-fail-fast --features non-elevated-tests' }
    )
}

# 正在写的文件也能读最后一行，用来显示进度
function Get-LastLine([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    $stream = [IO.File]::Open($Path, 'Open', 'Read', 'ReadWrite')
    try {
        $null = $stream.Seek([Math]::Max(0, $stream.Length - 600), 'Begin')
        $text = (New-Object IO.StreamReader($stream, $utf8)).ReadToEnd()
    } finally { $stream.Dispose() }
    $last = $text.Split([char[]]"`r`n", [StringSplitOptions]::RemoveEmptyEntries) | Select-Object -Last 1
    if ($null -eq $last) { return '' }
    $last = $last.Trim()
    if ($last.Length -gt 60) { $last = $last.Substring(0, 60) }
    return $last
}

function Invoke-Step([int]$Index, [int]$Total, [hashtable]$Step) {
    $output = Join-Path $work ('step-{0:00}.txt' -f $Index)
    $label = "[$Index/$Total] $($Step.Title)"
    $watch = [Diagnostics.Stopwatch]::StartNew()
    # 由 cmd 重定向：Windows PowerShell 会把 cargo 写到标准错误的正常输出当成错误
    $arguments = "/d /s /c `"$($Step.Command) > `"$output`" 2>&1`""
    $process = Start-Process -FilePath $env:ComSpec -ArgumentList $arguments -WorkingDirectory $root -NoNewWindow -PassThru
    # 不先取一次句柄，Windows PowerShell 5.1 读不到退出代码
    $null = $process.Handle
    while (-not $process.WaitForExit(500)) {
        Write-Host ("`r{0}  {1,4:0} 秒  {2,-60}" -f $label, $watch.Elapsed.TotalSeconds, (Get-LastLine $output)) -NoNewline
    }
    $process.WaitForExit()
    $lines = @()
    if (Test-Path -LiteralPath $output) { $lines = @([IO.File]::ReadAllLines($output, $utf8)) }
    $errors = @($lines | Where-Object { $_ -match '^error(\[E\d+\])?:' -and $_ -notmatch 'could not compile|aborting due to|test failed, to rerun|target\(s\) failed' })
    $warnings = @($lines | Where-Object { $_ -match '^warning: ' -and $_ -notmatch 'generated \d+ warning|build failed' })
    $passed = $process.ExitCode -eq 0
    $state = if ($passed) { '通过' } else { '没有通过' }
    $note = @()
    if ($errors.Count -gt 0) { $note += "$($errors.Count) 个错误" }
    if ($warnings.Count -gt 0) { $note += "$($warnings.Count) 个警告" }
    $summary = "$label  $state  $([Math]::Round($watch.Elapsed.TotalSeconds)) 秒  $($note -join '，')"
    Write-Host ("`r{0,-110}" -f $summary) -ForegroundColor $(if ($passed) { 'Green' } else { 'Red' })
    return @{ Title = $Step.Title; Command = $Step.Command; Passed = $passed; Summary = $summary; Lines = $lines }
}

# 一条错误从 error 开始，到空行为止
function Get-ErrorBlocks([string[]]$Lines) {
    $blocks = New-Object Collections.Generic.List[string]
    $current = $null
    foreach ($line in $Lines) {
        if ($line -match '^error(\[E\d+\])?:' -and $line -notmatch 'could not compile|aborting due to|target\(s\) failed') {
            $current = New-Object Text.StringBuilder
        }
        if ($null -ne $current) {
            if ($line.Trim() -eq '') {
                $blocks.Add($current.ToString())
                $current = $null
            } else {
                $null = $current.AppendLine($line)
            }
        }
    }
    if ($null -ne $current) { $blocks.Add($current.ToString()) }
    return $blocks
}

Push-Location $root
try {
    Write-Host '正在检查 LetRecovery。第一次运行要编译全部依赖，会比较久；窗口不要关。'
    $before = & (Join-Path $PSScriptRoot 'refresh-sources.ps1')

    $done = New-Object Collections.ArrayList
    $broken = $false
    for ($index = 0; $index -lt $plan.Count; $index++) {
        $step = $plan[$index]
        # 编译都不过时，测试只会把同样的错误再报一遍
        if ($broken -and -not $step.Build -and $index -gt 0) {
            $line = "[$($index + 1)/$($plan.Count)] $($step.Title)  跳过：还有编译错误"
            Write-Host $line -ForegroundColor DarkGray
            $null = $done.Add(@{ Title = $step.Title; Command = $step.Command; Passed = $false; Summary = $line; Lines = @() })
            continue
        }
        $result = Invoke-Step ($index + 1) $plan.Count $step
        if ($step.Build -and -not $result.Passed) { $broken = $true }
        $null = $done.Add($result)
        if ($index -eq 0) {
            # 格式化改过的文件单独收起来，发回去以后两边的代码就一致了
            $after = & (Join-Path $PSScriptRoot 'refresh-sources.ps1') -RecordOnly
            $formatted = @($after.Keys | Where-Object { $before[$_] -ne $after[$_] } | Sort-Object)
            foreach ($name in $formatted) {
                $target = Join-Path (Join-Path $work 'formatted') $name
                New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
                Copy-Item -LiteralPath (Join-Path $root $name) -Destination $target
            }
            if ($formatted.Count -gt 0) { Write-Host "      整理了 $($formatted.Count) 个文件的格式" }
        }
    }

    $failed = @($done | Where-Object { -not $_.Passed })
    $log = New-Object Text.StringBuilder
    $null = $log.AppendLine("LetRecovery 检查结果 $stamp")
    $null = $log.AppendLine($(if ($failed.Count -eq 0) { '全部通过' } else { "$($failed.Count) 项没有通过" }))
    $null = $log.AppendLine('')
    foreach ($result in $done) { $null = $log.AppendLine($result.Summary) }
    $null = $log.AppendLine('')
    $null = $log.AppendLine('== 环境 ==')
    $null = $log.AppendLine("Windows $([Environment]::OSVersion.Version)，PowerShell $($PSVersionTable.PSVersion)")
    foreach ($command in @('rustc -Vv', 'cargo -V', 'cargo clippy -V', 'cargo fmt --version')) {
        $null = $log.AppendLine((& $env:ComSpec /d /c "$command 2>&1") -join "`r`n")
    }
    $null = $log.AppendLine('')
    $null = $log.AppendLine('== 全部错误（重复的只列一次） ==')
    $seen = New-Object Collections.Generic.HashSet[string]
    foreach ($result in $done) {
        foreach ($block in (Get-ErrorBlocks $result.Lines)) {
            if ($seen.Add($block)) { $null = $log.AppendLine($block) }
        }
    }
    if ($seen.Count -eq 0) { $null = $log.AppendLine('没有编译错误') }
    foreach ($result in $done) {
        $null = $log.AppendLine('')
        $null = $log.AppendLine("== $($result.Summary)")
        $null = $log.AppendLine("> $($result.Command)")
        foreach ($line in $result.Lines) {
            # 编译进度和通过的测试没有信息量
            if ($line -match '^\s*(Compiling|Checking|Fresh|Finished|Running|Blocking|Downloading|Downloaded|Updating|Locking|Adding)\b|^test .* \.\.\. ok$') { continue }
            $null = $log.AppendLine($line)
        }
    }
    [IO.File]::WriteAllText((Join-Path $work 'log.txt'), $log.ToString(), (New-Object Text.UTF8Encoding($true)))
    Get-ChildItem -LiteralPath $work -Filter 'step-*.txt' | Remove-Item -Force

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = "$work.zip"
    [IO.Compression.ZipFile]::CreateFromDirectory($work, $archive)

    Write-Host ''
    if ($failed.Count -eq 0) {
        Write-Host '全部通过。' -ForegroundColor Green
    } else {
        Write-Host "$($failed.Count) 项没有通过。" -ForegroundColor Red
    }
    Write-Host "结果在这里：$archive"
    try {
        Set-Clipboard -LiteralPath $archive
        Write-Host '文件已经复制，可以直接粘贴到聊天里发送。'
    } catch {
        # 新版 PowerShell 不支持复制文件，自己拖过去就行
        Write-Verbose $_
    }
    Start-Process explorer.exe "/select,`"$archive`""
    exit $(if ($failed.Count -eq 0) { 0 } else { 1 })
} finally {
    Pop-Location
}
