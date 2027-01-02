# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 公共部分：目录、日志、JSON、等待、检查项。所有函数都在主脚本的作用域里（点源加载）。
#
# 写这里的代码时注意：传给别的函数执行的脚本块，会按调用顺序往上找变量。为了不找错，接收脚本块的函数一律用
# 自己独有的参数名（UntilCondition、DiskAction、OfflineAction、ExtraCheck），不要改成 Body、Action 这种常见的名字，
# 也不要让一层里的参数和它要调用的那一层同名：里面的 & $名字 会找到离它最近的那个，变成自己调用自己。

# Windows PowerShell 5.1 的毛病：有时会把数组写成 {"value":[…],"Count":n}。去掉这个扩展定义就正常了
Remove-TypeData -TypeName System.Array -ErrorAction SilentlyContinue

$script:Lrt = @{}
$script:LrtUtf8 = New-Object System.Text.UTF8Encoding($false)

function Initialize-LrtWorkspace([string]$WorkDir) {
    $script:Lrt = @{
        WorkDir = $WorkDir
        Cache   = Join-Path $WorkDir 'cache'
        Vms     = Join-Path $WorkDir 'vms'
        Temp    = Join-Path $WorkDir 'temp'
        Runs    = Join-Path $WorkDir 'runs'
        LogFile = $null
        Status  = $null
        StatusFile = $null
        StopFile = $null
    }
    foreach ($name in 'Cache', 'Vms', 'Temp', 'Runs') {
        New-Item -ItemType Directory -Force -Path $script:Lrt[$name] | Out-Null
    }
}

# 先写临时文件再改名：别的进程不会读到写了一半的内容
function Write-LrtFile([string]$Path, [string]$Text) {
    $temporary = "$Path.$PID.tmp"
    [IO.File]::WriteAllText($temporary, $Text, $script:LrtUtf8)
    for ($i = 0; ; $i++) {
        try { Move-Item -LiteralPath $temporary -Destination $Path -Force -ErrorAction Stop; return }
        catch { if ($i -ge 20) { throw }; Start-Sleep -Milliseconds 100 }
    }
}

function Write-LrtJson([string]$Path, $Value) {
    Write-LrtFile $Path ((ConvertTo-Json -InputObject $Value -Depth 14) + "`n")
}

function Read-LrtJson([string]$Path) {
    for ($i = 0; ; $i++) {
        try { return ([IO.File]::ReadAllText($Path, $script:LrtUtf8) | ConvertFrom-Json) }
        catch { if ($i -ge 10) { throw }; Start-Sleep -Milliseconds 100 }
    }
}

# 按 'data.result.outcome' 这样的路径取值；中间缺了哪一层都返回 $null，不报错
function Get-LrtField($InputObject, [string]$Path) {
    $value = $InputObject
    foreach ($part in $Path.Split('.')) {
        if ($null -eq $value) { return $null }
        if ($value -is [Collections.IDictionary]) { $value = $value[$part]; continue }
        $property = $value.PSObject.Properties[$part]
        if ($null -eq $property) { return $null }
        $value = $property.Value
    }
    return $value
}

function Write-LrtLog([string]$Message, [ValidateSet('info', 'warn', 'error')][string]$Level = 'info') {
    $line = '[{0:HH:mm:ss}] {1}{2}' -f (Get-Date), $(if ($Level -eq 'info') { '' } else { "[$Level] " }), $Message
    $color = switch ($Level) { 'warn' { 'Yellow' } 'error' { 'Red' } default { 'Gray' } }
    Write-Host $line -ForegroundColor $color
    if ($script:Lrt.LogFile) {
        try { [IO.File]::AppendAllText($script:Lrt.LogFile, "$line`r`n", $script:LrtUtf8) } catch { Write-Verbose "$_" }
    }
}

function Save-LrtStatus {
    if (-not $script:Lrt.StatusFile) { return }
    $script:Lrt.Status.updated = (Get-Date).ToString('o')
    Write-LrtJson $script:Lrt.StatusFile $script:Lrt.Status
}

# 正在做什么：写进日志，也写进状态文件（Status、Wait 会显示）
function Step([string]$Message) {
    if ($script:Lrt.StopFile -and (Test-Path -LiteralPath $script:Lrt.StopFile)) { throw 'LRT-STOPPED' }
    Write-LrtLog $Message
    if ($script:Lrt.Status) { $script:Lrt.Status.step = $Message; Save-LrtStatus }
}

function Wait-LrtUntil {
    param([scriptblock]$UntilCondition, [int]$WaitSeconds, [int]$PollSeconds = 5, [string]$WaitingFor)
    $waitDeadline = (Get-Date).AddSeconds($WaitSeconds)
    while ($true) {
        $untilResult = & $UntilCondition
        if ($untilResult) { return $untilResult }
        if ((Get-Date) -ge $waitDeadline) { throw "等了 $WaitSeconds 秒还没有：$WaitingFor" }
        Start-Sleep -Seconds $PollSeconds
    }
}

function Invoke-LrtRetry {
    param([scriptblock]$UntilCondition, [int]$Times = 10, [int]$PollSeconds = 3)
    for ($retryIndex = 1; ; $retryIndex++) {
        try { return (& $UntilCondition) }
        catch { if ($retryIndex -ge $Times) { throw }; Start-Sleep -Seconds $PollSeconds }
    }
}

# 运行本机的命令行程序；退出代码不对就报错，并带上最后几行输出
function Invoke-LrtNative {
    param([string]$FilePath, [string[]]$ArgumentList, [int[]]$OkCodes = @(0))
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { $output = & $FilePath @ArgumentList 2>&1 | ForEach-Object { "$_" } } finally { $ErrorActionPreference = $previous }
    $code = $LASTEXITCODE
    if ($OkCodes -notcontains $code) {
        $tail = @($output | Where-Object { $_.Trim() } | Select-Object -Last 12) -join "`n"
        throw "$([IO.Path]::GetFileName($FilePath)) 失败，退出代码 $code：$($ArgumentList -join ' ')`n$tail"
    }
    return $output
}

# ───────────── 检查项 ─────────────
# 每个检查都记进结果。没有通过时：默认接着往下查，这样一次能看到全部问题；加 -Required 时立刻结束这个场景

function New-LrtTest($Scenario, [string]$Directory) {
    New-Item -ItemType Directory -Force -Path $Directory | Out-Null
    return @{
        Id = $Scenario.Id; Title = $Scenario.Title; Dir = $Directory
        Checks = New-Object Collections.ArrayList; Notes = New-Object Collections.ArrayList
        Vm = $null; Disks = @(); SystemDisk = $null; PayloadDisk = $null; Payload = $null
        JobNumber = 0; FrameNumber = 0; User = 'lrtest'; Started = Get-Date
    }
}

function Confirm-Lrt {
    param($Test, [string]$Name, $Condition, [string]$Detail = '', [switch]$Required)
    $passed = [bool]$Condition
    [void]$Test.Checks.Add([ordered]@{ name = $Name; passed = $passed; detail = $Detail })
    if ($passed) { Write-LrtLog "  通过  $Name" }
    else {
        Write-LrtLog "  没过  $Name$(if ($Detail) { " —— $Detail" })" 'error'
        if ($Required) { throw 'LRT-CHECK-FAILED' }
    }
}

# 供查看的信息，不影响结果
function Add-LrtNote($Test, [string]$Text) {
    [void]$Test.Notes.Add($Text)
    Write-LrtLog "  说明  $Text"
}

# 这个场景在当前条件下不能测
function Skip-Lrt([string]$Reason) { throw "LRT-SKIP:$Reason" }

function Format-LrtSize([double]$Bytes) {
    if ($Bytes -ge 1GB) { return '{0:N1} GB' -f ($Bytes / 1GB) }
    return '{0:N0} MB' -f ($Bytes / 1MB)
}
