# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 运行一批场景：检查环境、后台启动、进度、报告、清理。

$script:LrtFolder = 'LetRecovery-VMTest'

# 已经用过的工作目录优先；没有就放在空闲最多的固定硬盘上
function Get-LrtDefaultWorkDir {
    $drives = @([IO.DriveInfo]::GetDrives() | Where-Object { $_.DriveType -eq 'Fixed' -and $_.IsReady } | Sort-Object AvailableFreeSpace -Descending)
    foreach ($drive in $drives) {
        $path = Join-Path $drive.RootDirectory.FullName $script:LrtFolder
        if (Test-Path -LiteralPath (Join-Path $path 'settings.json')) { return $path }
    }
    return Join-Path $drives[0].RootDirectory.FullName $script:LrtFolder
}

# 这次没写的参数沿用上次的，不用每次都写一遍
function Get-LrtSettings([hashtable]$Options, $Bound) {
    $file = Join-Path $script:Lrt.WorkDir 'settings.json'
    if (Test-Path -LiteralPath $file) {
        $saved = Read-LrtJson $file
        foreach ($name in 'Package', 'WindowsIso', 'Edition', 'ExtraIso', 'Setup', 'UseLocalBuild', 'SwitchName', 'MemoryGB', 'Cpu') {
            $value = Get-LrtField $saved $name
            if (-not $Bound.ContainsKey($name) -and $null -ne $value) { $Options[$name] = $value }
        }
    }
    foreach ($name in 'Package', 'WindowsIso', 'Setup') {
        if ($Options[$name] -and (Test-Path -LiteralPath $Options[$name])) { $Options[$name] = (Resolve-Path -LiteralPath $Options[$name]).ProviderPath }
    }
    $Options.ExtraIso = @($Options.ExtraIso | Where-Object { $_ } | ForEach-Object { if (Test-Path -LiteralPath $_) { (Resolve-Path -LiteralPath $_).ProviderPath } else { $_ } })
    $Options.Repository = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..')).ProviderPath
    if (-not $Options.Cpu) { $Options.Cpu = [Math]::Max(2, [Math]::Min(8, [int]([Environment]::ProcessorCount / 2))) }
    return $Options
}

# 工作目录所在的盘还剩多少
function Get-LrtFreeSpace { return (New-Object IO.DriveInfo ([IO.Path]::GetPathRoot($script:Lrt.WorkDir))).AvailableFreeSpace }

function Test-LrtAdministrator {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    return (New-Object Security.Principal.WindowsPrincipal($identity)).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

# 直接写到标准输出。这些函数的返回值是退出代码，不能和 JSON 混在一起
function Write-LrtOutput([string]$Text) { [Console]::Out.WriteLine($Text) }

# ───────────── 检查环境 ─────────────

function Get-LrtProblem($Settings) {
    $items = New-Object Collections.ArrayList
    $add = { param($Name, $Ok, $Detail, $Fix, [bool]$Must = $true) [void]$items.Add([pscustomobject]@{ name = $Name; ok = [bool]$Ok; required = $Must; detail = "$Detail"; fix = $(if ($Ok) { '' } else { "$Fix" }) }) }
    $admin = Test-LrtAdministrator
    & $add '管理员权限' $admin '' '用“以管理员身份运行”打开终端（或者你的 AI 工具），再来一次'
    $commands = [bool](Get-Command New-VM -ErrorAction SilentlyContinue)
    $service = Get-Service vmms -ErrorAction SilentlyContinue
    & $add 'Hyper-V' ($commands -and $service -and $service.Status -eq 'Running') "$(if ($service) { $service.Status } else { '没有安装' })" '以管理员身份运行 Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All，然后重启。家庭版 Windows 没有 Hyper-V'
    & $add 'PowerShell Direct' ((Get-Command Invoke-Command).Parameters.ContainsKey('VMName')) '' '要 Windows 10、Windows Server 2016 或更新的系统'
    & $add 'DISM 命令' ([bool](Get-Command Expand-WindowsImage -ErrorAction SilentlyContinue)) '' '系统自带的 DISM 模块不可用，运行 sfc /scannow 修复'
    $system = Get-CimInstance Win32_OperatingSystem
    $free = $system.FreePhysicalMemory * 1KB
    & $add '空闲内存' ($free -ge ($Settings.MemoryGB + 1) * 1GB) "空闲 $(Format-LrtSize $free)，虚拟机要用 $($Settings.MemoryGB) GB" '关掉一些程序，或者用 -MemoryGB 3'
    $space = Get-LrtFreeSpace
    & $add '磁盘空间' ($space -ge 90GB) "$($script:Lrt.WorkDir)，空闲 $(Format-LrtSize $space)" '至少要 90 GB，最好 120 GB。用 -WorkDir 换一个盘'
    & $add 'Windows ISO' ($Settings.WindowsIso -and (Test-Path -LiteralPath $Settings.WindowsIso -PathType Leaf)) $Settings.WindowsIso '用 -WindowsIso 指定 Windows 10 或 11 的 64 位安装 ISO（微软官网可以下载）'
    foreach ($iso in $Settings.ExtraIso) { & $add "附加的 ISO" (Test-Path -LiteralPath $iso -PathType Leaf) $iso '文件不存在' }
    $hasPackage = $Settings.Package -and (Test-Path -LiteralPath $Settings.Package)
    & $add 'LetRecovery 发布包' $hasPackage $Settings.Package '用 -Package 指定完整的发布包 LetRecovery.7z，或者解压好的文件夹。只有 exe 不行，要用到里面的安装环境'
    if ($hasPackage -and (Test-Path -LiteralPath $Settings.Package -PathType Leaf)) {
        $unpacker = (Test-Path "$env:ProgramFiles\7-Zip\7z.exe") -or (Test-Path "${env:ProgramFiles(x86)}\7-Zip\7z.exe") -or (Get-Command 7z.exe -ErrorAction SilentlyContinue) -or [Environment]::OSVersion.Version.Build -ge 22631
        & $add '解压工具' $unpacker '' '装好 7-Zip，或者先手动解压，把文件夹传给 -Package'
    }
    if ($Settings.UseLocalBuild) {
        $desktop = Join-Path $Settings.Repository 'target\x86_64-win7-windows-msvc\release\LetRecovery.exe'
        $built = Test-Path -LiteralPath $desktop
        & $add '本机编译的主程序' $built $(if ($built) { "编译于 $((Get-Item -LiteralPath $desktop).LastWriteTime)" } else { $desktop }) '运行 powershell -ExecutionPolicy Bypass -File .github\scripts\build-win7-normal.ps1'
        $pe = @('target\release\LetRecoveryPE.exe', 'target\x86_64-pc-windows-msvc\release\LetRecoveryPE.exe', 'pe\target\release\LetRecoveryPE.exe') | ForEach-Object { Join-Path $Settings.Repository $_ } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        & $add '本机编译的 PE 程序' ([bool]$pe) $(if ($pe) { "编译于 $((Get-Item -LiteralPath $pe).LastWriteTime)" }) '运行 cargo build -p letrecovery-pe --release --locked'
    }
    if ($Settings.Setup) { & $add '安装程序' (Test-Path -LiteralPath $Settings.Setup -PathType Leaf) $Settings.Setup '文件不存在' $false }
    if ($Settings.SwitchName -and $commands) { & $add '虚拟交换机' ([bool](Get-VMSwitch -Name $Settings.SwitchName -ErrorAction SilentlyContinue)) $Settings.SwitchName '没有这个交换机，Get-VMSwitch 可以看到有哪些' }
    return $items
}

function Show-LrtCheck($Settings, [switch]$AsJson) {
    $items = @(Get-LrtProblem $Settings)
    $bad = @($items | Where-Object { -not $_.ok -and $_.required })
    if ($AsJson) { Write-LrtOutput (ConvertTo-Json -InputObject @{ ready = ($bad.Count -eq 0); work_dir = $script:Lrt.WorkDir; items = $items } -Depth 5) }
    else {
        foreach ($item in $items) {
            Write-Host ('{0}  {1}{2}' -f $(if ($item.ok) { '好  ' } else { '缺  ' }), $item.name, $(if ($item.detail) { "：$($item.detail)" })) -ForegroundColor $(if ($item.ok) { 'Green' } else { 'Yellow' })
            if (-not $item.ok) { Write-Host "      → $($item.fix)" }
        }
        Write-Host $(if ($bad.Count) { "`n还不能开始，先补上缺的 $($bad.Count) 项。" } else { "`n可以开始了。工作目录：$($script:Lrt.WorkDir)" })
    }
    return $(if ($bad.Count) { 3 } else { 0 })
}

# ───────────── 选场景 ─────────────

function Select-LrtScenario($Settings) {
    Add-LrtExtraScenarios $Settings
    $chosen = @($script:LrtScenarios)
    if (@($Settings.Scenario).Count) {
        $unknown = @($Settings.Scenario | Where-Object { $pattern = $_; -not ($script:LrtScenarios | Where-Object { $_.Id -like $pattern }) })
        if ($unknown.Count) { throw "没有这个场景：$($unknown -join '，')。用 List 看有哪些" }
        $chosen = @($chosen | Where-Object { $id = $_.Id; @($Settings.Scenario | Where-Object { $id -like $_ }).Count })
    } elseif ($Settings.Tag -ne 'full') { $chosen = @($chosen | Where-Object { $_.Tags -contains $Settings.Tag }) }
    if (@($Settings.Skip).Count) { $chosen = @($chosen | Where-Object { $id = $_.Id; -not @($Settings.Skip | Where-Object { $id -like $_ }).Count }) }
    if ($Settings.OnlyFailed) {
        $last = Get-LrtLastRun
        if (-not $last) { throw '还没有跑过测试，不能用 -OnlyFailed' }
        # 上次选中的场景里，没有通过的和没跑到的
        $request = Read-LrtJson (Join-Path $script:Lrt.Runs "$last\request.json")
        $status = Read-LrtJson (Join-Path $script:Lrt.Runs "$last\status.json")
        $good = @($status.results | Where-Object { $_ -and $_.status -eq 'passed' } | ForEach-Object { $_.id })
        $chosen = @($script:LrtScenarios | Where-Object { $request.ids -contains $_.Id -and $good -notcontains $_.Id })
        if (-not $chosen.Count) { throw '上次的场景都通过了，没有要重跑的' }
    }
    return $chosen
}

function Show-LrtList($Settings, [switch]$AsJson) {
    Add-LrtExtraScenarios $Settings
    $rows = @($script:LrtScenarios | ForEach-Object { [pscustomobject]@{ id = $_.Id; title = $_.Title; tags = ($_.Tags -join ','); needs = ($_.Needs -join ',') } })
    if ($AsJson) { Write-LrtOutput (ConvertTo-Json -InputObject $rows) } else { $rows | Format-Table -AutoSize | Out-String -Width 200 | Write-Host }
    return 0
}

# ───────────── 启动、进度、停止 ─────────────

function Get-LrtLastRun {
    return Get-ChildItem -LiteralPath $script:Lrt.Runs -Directory | Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'status.json') } | Sort-Object Name | Select-Object -Last 1 -ExpandProperty Name
}

function Read-LrtStatus {
    $id = Get-LrtLastRun
    if (-not $id) { return $null }
    $status = Read-LrtJson (Join-Path $script:Lrt.Runs "$id\status.json")
    if ($status.state -eq 'running' -and -not (Get-Process -Id $status.pid -ErrorAction SilentlyContinue)) { $status.state = 'crashed' }
    return $status
}

# 记下这次要跑什么，返回编号
function New-LrtRun($Settings) {
    $missing = @(Get-LrtProblem $Settings | Where-Object { -not $_.ok -and $_.required })
    if ($missing.Count) { throw "还不能开始：$(($missing | ForEach-Object { "$($_.name)（$($_.fix)）" }) -join '；')" }
    $running = Read-LrtStatus
    if ($running -and $running.state -eq 'running') { throw "已经有测试在运行（$($running.run_id)）。用 Status 查看，或者先 Stop" }
    $ids = @(Select-LrtScenario $Settings | ForEach-Object { $_.Id })
    if (-not $ids.Count) { throw '没有选中任何场景' }
    $id = Get-Date -Format 'yyyyMMdd-HHmmss'
    $directory = Join-Path $script:Lrt.Runs $id
    New-Item -ItemType Directory -Path $directory | Out-Null
    $saved = @{}
    foreach ($name in 'Package', 'WindowsIso', 'Edition', 'ExtraIso', 'Setup', 'UseLocalBuild', 'SwitchName', 'MemoryGB', 'Cpu') { $saved[$name] = $Settings[$name] }
    Write-LrtJson (Join-Path $script:Lrt.WorkDir 'settings.json') $saved
    Write-LrtJson (Join-Path $directory 'request.json') @{ settings = $Settings; ids = $ids }
    Write-LrtJson (Join-Path $directory 'status.json') @{
        run_id = $id; state = 'running'; pid = $PID; started = (Get-Date).ToString('o'); updated = (Get-Date).ToString('o')
        scenario = ''; title = ''; step = '准备开始'; index = 0; total = $ids.Count; results = @(); directory = $directory; report = ''
    }
    return $id
}

function Start-LrtRun($Settings, [string]$ScriptPath) {
    $id = New-LrtRun $Settings
    $command = '"{0}\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "{1}" Run -RunId {2} -WorkDir "{3}"' -f $env:SystemRoot, $ScriptPath, $id, $script:Lrt.WorkDir
    # 交给系统启动，不挂在当前终端下面：AI 工具的命令超时、窗口关掉，都不会把测试带走
    $created = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $command }
    if ($created.ReturnValue -ne 0) { throw "后台启动失败，代码 $($created.ReturnValue)" }
    $statusPath = Join-Path $script:Lrt.Runs "$id\status.json"
    $status = Read-LrtJson $statusPath
    # 后台进程启动后会写上自己的编号；它已经写过就不要再动，免得盖掉它的进度
    if ($status.pid -eq $PID) { $status.pid = $created.ProcessId; Write-LrtJson $statusPath $status }
    Write-Host "已经在后台开始，共 $($status.total) 个场景。编号 $id，结果在 $($status.directory)"
    Write-Host '接下来反复运行 Wait，直到退出代码不是 2；随时可以用 Status 查看。'
    return 0
}

function Get-LrtExitCode($Status) {
    if ($null -eq $Status) { return 3 }
    if ($Status.state -eq 'running') { return 2 }
    if ($Status.state -ne 'finished') { return 3 }
    $results = @($Status.results | Where-Object { $_ })
    if (-not $results.Count) { return 3 }
    return $(if (@($results | Where-Object { $_.status -in 'failed', 'error', 'stopped' }).Count) { 1 } else { 0 })
}

function Write-LrtStatus($Status, [switch]$AsJson) {
    if ($null -eq $Status) { Write-Host '还没有跑过测试。'; return }
    if ($AsJson) { Write-LrtOutput (ConvertTo-Json -InputObject $Status -Depth 6); return }
    $names = @{ running = '正在运行'; finished = '已经跑完'; stopped = '已经停止'; crashed = '意外中断了，看 run.log 最后几行' }
    $results = @($Status.results | Where-Object { $_ })
    Write-Host "$($Status.run_id)  $($names[$Status.state])  完成 $($results.Count) / $($Status.total)"
    foreach ($result in $results) { Write-Host ('  {0}  {1}  {2}{3}' -f (Get-LrtStatusName $result.status), $result.id, $result.title, $(if ($result.reason) { "  —— $($result.reason)" })) }
    if ($Status.state -eq 'running') { Write-Host "  正在做  $($Status.scenario) $($Status.title)：$($Status.step)（$([DateTime]::Parse($Status.updated).ToString('HH:mm:ss'))）" }
    if ($Status.report) { Write-Host "报告：$($Status.report)" } else { Write-Host "日志：$(Join-Path $Status.directory 'run.log')" }
}

function Get-LrtStatusName([string]$Status) {
    switch ($Status) { 'passed' { '通过' } 'failed' { '没过' } 'error' { '出错' } 'skipped' { '跳过' } 'stopped' { '停止' } default { $Status } }
}

function Show-LrtStatus([switch]$AsJson) {
    $status = Read-LrtStatus
    Write-LrtStatus $status -AsJson:$AsJson
    return $(if ($status) { 0 } else { 3 })
}

# 有新结果、跑完了，或者到时间了就返回，不会一直占着终端
function Wait-LrtRun([int]$WaitSeconds, [switch]$AsJson) {
    $deadline = (Get-Date).AddSeconds($WaitSeconds)
    $status = Read-LrtStatus
    $done = if ($status) { @($status.results | Where-Object { $_ }).Count } else { 0 }
    while ($status -and $status.state -eq 'running' -and (Get-Date) -lt $deadline -and @($status.results | Where-Object { $_ }).Count -eq $done) {
        Start-Sleep -Seconds 5
        $status = Read-LrtStatus
    }
    Write-LrtStatus $status -AsJson:$AsJson
    return Get-LrtExitCode $status
}

function Stop-LrtRun {
    $status = Read-LrtStatus
    if ($status -and $status.state -eq 'running') {
        Write-LrtFile (Join-Path $status.directory 'stop') 'stop'
        Write-Host '正在停止，最多等 2 分钟……'
        for ($i = 0; $i -lt 24 -and (Get-Process -Id $status.pid -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Seconds 5 }
        if (Get-Process -Id $status.pid -ErrorAction SilentlyContinue) { Stop-Process -Id $status.pid -Force }
        $status = Read-LrtJson (Join-Path $status.directory 'status.json')
        if ($status.state -eq 'running') { $status.state = 'stopped'; Write-LrtJson (Join-Path $status.directory 'status.json') $status }
    }
    Remove-LrtLeftover
    Write-Host '已经停止，测试虚拟机也关掉了。'
    return 0
}

# 清理上次中断留下的东西：测试虚拟机、还挂着的虚拟硬盘、没有卸载的注册表
function Remove-LrtLeftover {
    foreach ($vm in @(Get-VM -Name 'LRT-*' -ErrorAction SilentlyContinue)) { Remove-LrtVm $vm.Name }
    foreach ($hive in @(Get-ChildItem -Path 'HKLM:\' -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -like 'LRT-*' })) {
        $name = $hive.PSChildName
        $hive.Dispose()
        [GC]::Collect()
        try { Invoke-LrtNative reg.exe @('unload', "HKLM\$name") | Out-Null } catch { Write-LrtLog "$_" 'warn' }
    }
    foreach ($file in @(Get-ChildItem -LiteralPath $script:Lrt.WorkDir -Recurse -File -Filter '*.vhdx' -ErrorAction SilentlyContinue)) {
        try { if ((Get-VHD -Path $file.FullName).Attached) { Dismount-VHD -Path $file.FullName } } catch { Write-Verbose "$_" }
    }
    foreach ($place in $script:Lrt.Vms, $script:Lrt.Temp) {
        Get-ChildItem -LiteralPath $place -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
    Get-ChildItem -LiteralPath $script:Lrt.Cache -Filter 'partial-*' -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}

function Clear-LrtWorkspace([bool]$Everything) {
    $status = Read-LrtStatus
    if ($status -and $status.state -eq 'running') { throw '还在运行，先用 Stop 停下来' }
    Remove-LrtLeftover
    if ($Everything) {
        foreach ($file in @(Get-ChildItem -LiteralPath $script:Lrt.Cache -Recurse -File -Force -ErrorAction SilentlyContinue)) { $file.IsReadOnly = $false }
        Remove-Item -LiteralPath $script:Lrt.WorkDir -Recurse -Force
        Write-Host "已经全部删除：$($script:Lrt.WorkDir)"
    } else { Write-Host '测试虚拟机和临时文件已经删除，缓存和报告还在（加 -All 一起删）。' }
    return 0
}

# ───────────── 运行 ─────────────

function Invoke-LrtScenario($Scenario, $Settings, [string]$RunDirectory) {
    $test = New-LrtTest $Scenario (Join-Path $RunDirectory $Scenario.Id)
    $status = 'passed'
    $reason = ''
    try {
        $need = $Scenario.Needs | Where-Object { -not (Test-LrtNeed $_ $Settings) } | Select-Object -First 1
        if ($need) { Skip-Lrt (Get-LrtNeedText $need) }
        $free = Get-LrtFreeSpace
        if ($free -lt 40GB) { throw "磁盘只剩 $(Format-LrtSize $free)，不够跑一个场景" }
        & $Scenario.Run $test $Settings $Scenario.Data | Out-Null
    } catch {
        $message = "$($_.Exception.Message)"
        if ($message -eq 'LRT-CHECK-FAILED') { $status = 'failed' }
        elseif ($message -eq 'LRT-STOPPED') { $status = 'stopped' }
        elseif ($message -like 'LRT-SKIP:*') { $status = 'skipped'; $reason = $message.Substring(9) }
        else {
            $status = 'error'
            $reason = $message
            Write-LrtLog "出错：$message" 'error'
            Write-LrtFile (Join-Path $test.Dir 'error.txt') "$message`r`n`r`n$($_.ScriptStackTrace)`r`n"
        }
    }
    $missed = @($test.Checks | Where-Object { -not $_.passed })
    if ($missed.Count -and $status -in 'passed', 'failed') { $status = 'failed'; $reason = ($missed | ForEach-Object { $_.name }) -join '；' }
    try {
        if ($status -in 'failed', 'error' -and $test.Vm) {
            Step '收集现场'
            if (Save-LrtScreen $test.Vm (Join-Path $test.Dir 'failure.png') 1280 960) { Write-LrtLog '  保存了当时的画面 failure.png' }
            Stop-LrtVm $test.Vm
            Save-LrtEvidence $test
        }
    } catch { Write-LrtLog "收集现场时出错：$_" 'warn' }
    try { Close-LrtTest $test ($Settings.KeepFailed -and $status -in 'failed', 'error') } catch { Write-LrtLog "清理时出错：$_" 'warn' }
    $result = [ordered]@{
        id = $Scenario.Id; title = $Scenario.Title; status = $status; reason = $reason
        minutes = [Math]::Round(((Get-Date) - $test.Started).TotalMinutes, 1); directory = $test.Dir
        checks = @($test.Checks); notes = @($test.Notes)
    }
    Write-LrtJson (Join-Path $test.Dir 'result.json') $result
    return $result
}

function Test-LrtNeed([string]$Need, $Settings) {
    switch ($Need) {
        'ghost' { return Test-Path -LiteralPath (Join-Path (Get-LrtPackage $Settings) 'bin\ghost\ghost64.exe') }
        'setup' { return [bool]($Settings.Setup -and (Test-Path -LiteralPath $Settings.Setup)) }
        default { throw "不认识的条件 $Need" }
    }
}
function Get-LrtNeedText([string]$Need) {
    switch ($Need) { 'ghost' { '发布包里没有 bin\ghost\ghost64.exe' } 'setup' { '没有用 -Setup 指定安装程序' } }
}

function Invoke-LrtRun([string]$Id) {
    $directory = Join-Path $script:Lrt.Runs $Id
    $request = Read-LrtJson (Join-Path $directory 'request.json')
    $settings = @{}
    foreach ($property in $request.settings.PSObject.Properties) { $settings[$property.Name] = $property.Value }
    $script:Lrt.LogFile = Join-Path $directory 'run.log'
    $script:Lrt.StopFile = Join-Path $directory 'stop'
    $script:Lrt.StatusFile = Join-Path $directory 'status.json'
    $saved = Read-LrtJson $script:Lrt.StatusFile
    $script:Lrt.Status = @{}
    foreach ($property in $saved.PSObject.Properties) { $script:Lrt.Status[$property.Name] = $property.Value }
    $script:Lrt.Status.pid = $PID
    $script:Lrt.Status.results = @()
    Save-LrtStatus
    $results = New-Object Collections.ArrayList
    $state = 'finished'
    $fatal = ''
    try {
        Step '清理上次留下的东西'
        Remove-LrtLeftover
        Add-LrtExtraScenarios $settings
        # 先把大家都要用的准备好；这里失败的话，后面一个也跑不了
        Get-LrtPackage $settings | Out-Null
        Get-LrtWindowsImage $settings.WindowsIso $settings.Edition | Out-Null
        $index = 0
        foreach ($wanted in @($request.ids)) {
            $scenario = $script:LrtScenarios | Where-Object { $_.Id -eq $wanted } | Select-Object -First 1
            $index++
            $script:Lrt.Status.scenario = $scenario.Id
            $script:Lrt.Status.title = $scenario.Title
            $script:Lrt.Status.index = $index
            Step "══ $index/$(@($request.ids).Count)  $($scenario.Id)  $($scenario.Title)"
            $result = Invoke-LrtScenario $scenario $settings $directory
            [void]$results.Add($result)
            $script:Lrt.Status.results = @($results | ForEach-Object { @{ id = $_.id; title = $_.title; status = $_.status; reason = $_.reason; minutes = $_.minutes; directory = $_.directory } })
            Write-LrtLog "── $($scenario.Id) $(Get-LrtStatusName $result.status)，用了 $($result.minutes) 分钟"
            Save-LrtStatus
            if ($result.status -eq 'stopped') { $state = 'stopped'; break }
            if ($settings.StopOnFailure -and $result.status -in 'failed', 'error') { Write-LrtLog '遇到没通过的场景，按要求停下来'; break }
        }
    } catch {
        if ("$($_.Exception.Message)" -eq 'LRT-STOPPED') { $state = 'stopped' }
        else {
            $fatal = "$($_.Exception.Message)"
            Write-LrtLog "准备阶段失败，没有场景可以运行：$fatal" 'error'
            Write-LrtFile (Join-Path $directory 'error.txt') "$fatal`r`n`r`n$($_.ScriptStackTrace)`r`n"
            $state = 'crashed'
        }
    }
    $script:Lrt.Status.state = $state
    $script:Lrt.Status.scenario = ''
    $script:Lrt.Status.title = ''
    $script:Lrt.Status.step = $(if ($fatal) { $fatal } else { '结束' })
    $script:Lrt.Status.report = Write-LrtReport $directory $settings $script:Lrt.Status @($results) $fatal
    $script:Lrt.StopFile = $null
    Save-LrtStatus
    Write-LrtLog "报告：$($script:Lrt.Status.report)"
    return Get-LrtExitCode ([pscustomobject]$script:Lrt.Status)
}

# ───────────── 报告 ─────────────

function Write-LrtReport([string]$Directory, $Settings, $Status, [object[]]$Results, [string]$Fatal) {
    $count = @{}
    foreach ($name in 'passed', 'failed', 'error', 'skipped', 'stopped') { $count[$name] = @($Results | Where-Object { $_.status -eq $name }).Count }
    $package = ''
    try {
        $exe = Get-Item -LiteralPath (Join-Path (Get-LrtPackage $Settings) 'LetRecovery.exe')
        $package = "$($exe.VersionInfo.ProductVersion)，$(if ($Settings.UseLocalBuild) { '本机编译' } else { '发布包' })，$($exe.LastWriteTime)"
    } catch { Write-Verbose "$_" }
    $lines = New-Object Collections.ArrayList
    $say = { param($Text) [void]$lines.Add($Text) }
    & $say '# LetRecovery 虚拟机测试报告'
    & $say ''
    & $say "**通过 $($count.passed)，没过 $($count.failed)，出错 $($count.error)，跳过 $($count.skipped)**$(if ($Status.total -gt $Results.Count) { "，还有 $($Status.total - $Results.Count) 个没有跑" })"
    & $say ''
    & $say "- 编号：$($Status.run_id)"
    & $say "- LetRecovery：$package"
    & $say "- Windows：$(Split-Path "$($Settings.WindowsIso)" -Leaf)"
    & $say "- 测试电脑：$([Environment]::OSVersion.VersionString)"
    if ($Fatal) { & $say ''; & $say "准备阶段就失败了，没有场景可以运行：$Fatal" }
    & $say ''
    & $say '“没过”是检查结果和预期不一样，多半是 LetRecovery 的问题；“出错”是测试自己没能进行下去，先看环境和脚本。'
    & $say ''
    & $say '| 场景 | 内容 | 结果 | 用时 |'
    & $say '| --- | --- | --- | --- |'
    foreach ($result in $Results) { & $say "| ``$($result.id)`` | $($result.title) | $(Get-LrtStatusName $result.status)$(if ($result.status -eq 'skipped') { "：$($result.reason)" }) | $($result.minutes) 分钟 |" }
    foreach ($result in @($Results | Where-Object { $_.status -in 'failed', 'error' })) {
        & $say ''
        & $say "## $($result.id)：$($result.title)"
        & $say ''
        if ($result.status -eq 'error') { & $say "出错：$($result.reason)"; & $say '' }
        foreach ($check in $result.checks) { if (-not $check.passed) { & $say "- **没过** $($check.name)$(if ($check.detail) { "：$($check.detail)" })" } }
        $passed = @($result.checks | Where-Object { $_.passed })
        if ($passed.Count) { & $say "- 通过的 $($passed.Count) 项：$(($passed | ForEach-Object { $_.name }) -join '；')" }
        & $say "- 现场：``$($result.directory)``（failure.png 当时的画面，screens 整个过程，jobs 命令输出，logs 虚拟硬盘里的日志）"
    }
    $notes = @($Results | ForEach-Object { $id = $_.id; $_.notes | Where-Object { $_ } | ForEach-Object { "- ``$id``：$_" } })
    if ($notes.Count) { & $say ''; & $say '## 需要看一眼'; & $say ''; foreach ($note in $notes) { & $say $note } }
    $path = Join-Path $Directory 'report.md'
    Write-LrtFile $path (($lines -join "`r`n") + "`r`n")
    Write-LrtJson (Join-Path $Directory 'report.json') @{ run_id = $Status.run_id; state = $Status.state; counts = $count; fatal = $Fatal; package = $package; results = $Results }
    Write-LrtJUnit (Join-Path $Directory 'junit.xml') $Results
    if ($env:GITHUB_STEP_SUMMARY) { [IO.File]::AppendAllText($env:GITHUB_STEP_SUMMARY, (($lines -join "`n") + "`n"), $script:LrtUtf8) }
    return $path
}

# CI 系统能直接显示的格式
function Write-LrtJUnit([string]$Path, [object[]]$Results) {
    $settings = New-Object Xml.XmlWriterSettings
    $settings.Indent = $true
    $settings.Encoding = $script:LrtUtf8
    $writer = [Xml.XmlWriter]::Create($Path, $settings)
    try {
        $writer.WriteStartElement('testsuites')
        foreach ($result in $Results) {
            $writer.WriteStartElement('testsuite')
            $writer.WriteAttributeString('name', $result.id)
            $checks = @($result.checks)
            if (-not $checks.Count) { $checks = @(@{ name = $result.title; passed = ($result.status -eq 'passed'); detail = $result.reason }) }
            $writer.WriteAttributeString('tests', "$($checks.Count)")
            $writer.WriteAttributeString('failures', "$(@($checks | Where-Object { -not $_.passed }).Count)")
            foreach ($check in $checks) {
                $writer.WriteStartElement('testcase')
                $writer.WriteAttributeString('classname', $result.id)
                $writer.WriteAttributeString('name', $check.name)
                if ($result.status -eq 'skipped') { $writer.WriteStartElement('skipped'); $writer.WriteAttributeString('message', "$($result.reason)"); $writer.WriteEndElement() }
                elseif (-not $check.passed) { $writer.WriteStartElement('failure'); $writer.WriteAttributeString('message', ("$($check.detail)" -replace '[\x00-\x08\x0B\x0C\x0E-\x1F]', '')); $writer.WriteEndElement() }
                $writer.WriteEndElement()
            }
            if ($result.status -eq 'error') {
                $writer.WriteStartElement('testcase')
                $writer.WriteAttributeString('classname', $result.id)
                $writer.WriteAttributeString('name', '场景运行完成')
                $writer.WriteStartElement('error')
                $writer.WriteAttributeString('message', ("$($result.reason)" -replace '[\x00-\x08\x0B\x0C\x0E-\x1F]', ''))
                $writer.WriteEndElement()
                $writer.WriteEndElement()
            }
            $writer.WriteEndElement()
        }
        $writer.WriteEndElement()
    } finally { $writer.Dispose() }
}
