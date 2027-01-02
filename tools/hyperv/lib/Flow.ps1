# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 场景里反复用到的流程：开一台测试虚拟机、离线检查虚拟硬盘、安装并核对结果。

# ───────────── 硬盘布局 ─────────────
# 基础盘是 [引导] [C: 40 GB] [没有分配的 40 GB]，按场景改成：
#   c         C: 占满
#   c+d       C: + 数据分区占满剩下的
#   c+d12     C: + 12 GB 的数据分区 + 没有分配的
#   c+gap     不改
# 数据分区的卷标是 LRTDATA

function New-LrtSystemDisk([string]$Base, [string]$Path, [string]$Layout) {
    New-LrtChildDisk $Base $Path
    if ($Layout -eq 'c+gap') { return }
    Use-LrtDisk $Path {
        param($Disk)
        $system = Get-LrtVolume $Disk | Where-Object { $_.Label -eq 'LRTSYS' }
        switch ($Layout) {
            'c' {
                $most = (Get-PartitionSupportedSize -DiskNumber $Disk.Number -PartitionNumber $system.Number).SizeMax
                Resize-Partition -DiskNumber $Disk.Number -PartitionNumber $system.Number -Size $most
            }
            'c+d' { $data = New-Partition -DiskNumber $Disk.Number -UseMaximumSize -AssignDriveLetter }
            'c+d12' { $data = New-Partition -DiskNumber $Disk.Number -Size 12GB -AssignDriveLetter }
            default { throw "不认识的硬盘布局 $Layout" }
        }
        if ($Layout -ne 'c') { $data | Format-Volume -FileSystem NTFS -NewFileSystemLabel 'LRTDATA' -Confirm:$false | Out-Null }
    }
}

# 开一台测试虚拟机，等它进桌面，准备好 LetRecovery。填好这些：
#   $Test.App        LetRecovery 的文件夹
#   $Test.Image      系统镜像的完整路径       $Test.ImageInfo  镜像的版本信息
#   $Test.Letters    卷标 → 盘符，例如 $Test.Letters.LRTDATA
#   $Test.Jobs       命令的输出放在哪里
function Open-LrtTest {
    param(
        $Test, $Settings, [int]$Generation = 2, [string]$Layout = 'c+d', [string]$Format = 'wim',
        [bool]$Tpm = $false, [bool]$SecureBoot = $true, [int]$ExtraDiskGB = 0, [string]$Dvd,
        [hashtable]$Config = @{}, [string]$Windows
    )
    if (-not $Windows) { $Windows = Get-LrtWindowsImage $Settings.WindowsIso $Settings.Edition }
    $hostWindows = Get-LrtWindowsImage $Settings.WindowsIso $Settings.Edition
    $base = Get-LrtBase $Settings $hostWindows $Generation
    $payload = Get-LrtPayload $Settings $Windows $Format
    Step "准备虚拟机（第 $Generation 代，$Layout，$Format）"
    $Test.Vm = "LRT-$($Test.Id)"
    Remove-LrtVm $Test.Vm
    $directory = Join-Path $script:Lrt.Vms "disks-$($Test.Id)"
    if (Test-Path -LiteralPath $directory) { Remove-Item -LiteralPath $directory -Recurse -Force }
    New-Item -ItemType Directory -Path $directory | Out-Null
    $Test.SystemDisk = Join-Path $directory 'system.vhdx'
    $Test.PayloadDisk = Join-Path $directory 'payload.vhdx'
    New-LrtSystemDisk $base $Test.SystemDisk $Layout
    New-LrtChildDisk $payload.Path $Test.PayloadDisk
    if ($Config.Count) {
        Use-LrtDisk $Test.PayloadDisk {
            param($Disk)
            $root = (Get-LrtVolume $Disk | Where-Object { $_.Label -eq 'LRTPAYLOAD' }).Root
            Set-LrtAppConfig "${root}LetRecovery\config.json" $Config
        }
    }
    $disks = @($Test.SystemDisk, $Test.PayloadDisk)
    if ($ExtraDiskGB) {
        $extra = Join-Path $directory 'extra.vhdx'
        New-VHD -Path $extra -SizeBytes ($ExtraDiskGB * 1GB) -Dynamic | Out-Null
        $disks += $extra
    }
    $Test.Disks = $disks
    $Test.Generation = $Generation
    $Test.ImageInfo = $payload.Image
    $Test.Before = Get-LrtLayout $Test
    New-LrtVm -Name $Test.Vm -Generation $Generation -Disk $disks -Dvd $Dvd -Switch $Settings.SwitchName -MemoryGB $Settings.MemoryGB -Cpu $Settings.Cpu -Tpm $Tpm -SecureBoot $SecureBoot
    Start-VM -Name $Test.Vm
    $Test.Boot = (Wait-LrtGuest $Test).Boot
    $letters = Invoke-LrtGuest $Test {
        Get-Disk | Where-Object { $_.IsOffline } | Set-Disk -IsOffline $false
        Get-Disk | Where-Object { $_.IsReadOnly -and $_.BusType -ne 'File Backed Virtual' } | Set-Disk -IsReadOnly $false
        $found = @{}
        Get-Volume | Where-Object { $_.FileSystemLabel -like 'LRT*' -and $_.DriveLetter } | ForEach-Object { $found[$_.FileSystemLabel] = "$($_.DriveLetter):" }
        $found
    }
    $Test.Letters = $letters
    if (-not $letters['LRTPAYLOAD']) { throw '虚拟机里看不到随身盘' }
    $Test.App = "$($letters['LRTPAYLOAD'])\LetRecovery"
    $Test.Image = "$($letters['LRTPAYLOAD'])\images\$($payload.File)"
    $Test.Jobs = "$($letters['LRTPAYLOAD'])\jobs"
    # 旧系统的记号：重装以后不应该还在
    Send-LrtText $Test 'C:\LRT\old-system.txt' $Test.Id
}

# 关掉虚拟机并删掉它的硬盘
function Close-LrtTest($Test, [bool]$Keep) {
    if (-not $Test.Vm) { return }
    if ($Keep) { Stop-LrtVm $Test.Vm; Write-LrtLog "保留了虚拟机 $($Test.Vm)，可以在 Hyper-V 管理器里打开查看"; return }
    Remove-LrtVm $Test.Vm
    $directory = Join-Path $script:Lrt.Vms "disks-$($Test.Id)"
    if (Test-Path -LiteralPath $directory) { Invoke-LrtRetry { Remove-Item -LiteralPath $directory -Recurse -Force -ErrorAction Stop } }
}

# ───────────── 离线检查 ─────────────

# 关机后打开系统盘（在一次性的子盘上）。脚本块收到：装着 Windows 的分区、全部分区
function Open-LrtOffline {
    param($Test, [scriptblock]$OfflineAction, [string]$DiskPath)
    if (-not $DiskPath) { $DiskPath = $Test.SystemDisk }
    Use-LrtDisk $DiskPath -Scratch {
        param($Disk)
        $volumes = @(Get-LrtVolume $Disk)
        $systems = @($volumes | Where-Object { $_.Root -and (Test-Path -LiteralPath "$($_.Root)Windows\System32\ntoskrnl.exe") })
        & $OfflineAction $systems $volumes
    }
}

# 分区表的样子，用来比较前后有没有变
function Get-LrtLayout($Test) {
    return @(Open-LrtOffline $Test { param($Systems, $Volumes) $Volumes | ForEach-Object { "$($_.Offset)+$($_.Size)" } })
}

function Get-LrtBuild([string]$Root) {
    return [int](Get-Item -LiteralPath "${Root}Windows\System32\ntoskrnl.exe").VersionInfo.ProductBuildPart
}

# 打开一个离线系统的注册表，做完一定卸载。脚本块收到注册表路径，形如 HKLM:\LRT-SOFTWARE
function Use-LrtHive([string]$Root, [string]$Hive, [scriptblock]$OfflineAction) {
    $name = "LRT-$Hive"
    Invoke-LrtNative reg.exe @('load', "HKLM\$name", "${Root}Windows\System32\config\$Hive") | Out-Null
    try { & $OfflineAction "HKLM:\$name" }
    finally {
        [GC]::Collect()
        [GC]::WaitForPendingFinalizers()
        Invoke-LrtRetry { Invoke-LrtNative reg.exe @('unload', "HKLM\$name") | Out-Null } 10 2
    }
}

function Test-LrtRegistryKey([string]$Key) { return Test-Path -LiteralPath $Key }
function Get-LrtRegistryValue([string]$Key, [string]$Name) {
    if (-not (Test-Path -LiteralPath $Key)) { return $null }
    return (Get-Item -LiteralPath $Key).GetValue($Name, $null)
}

# 把有用的日志收进场景目录
function Save-LrtEvidence($Test) {
    $target = Join-Path $Test.Dir 'logs'
    foreach ($path in @($Test.Disks)) {
        if (-not (Test-Path -LiteralPath $path)) { continue }
        try {
            Open-LrtOffline $Test -DiskPath $path {
                param($Systems, $Volumes)
                $lines = $Volumes | ForEach-Object { '{0,2}  起点 {1,8}  大小 {2,9}  {3,-6} {4,-12} {5}' -f $_.Number, (Format-LrtSize $_.Offset), (Format-LrtSize $_.Size), $_.FileSystem, $_.Label, $_.Type }
                New-Item -ItemType Directory -Force -Path $target | Out-Null
                Write-LrtFile (Join-Path $target "$([IO.Path]::GetFileNameWithoutExtension($path))-partitions.txt") (($lines -join "`r`n") + "`r`n")
                foreach ($volume in $Volumes) {
                    if (-not $volume.Root) { continue }
                    $place = Join-Path $target ('{0}-{1}{2}' -f [IO.Path]::GetFileNameWithoutExtension($path), $volume.Number, $(if ($volume.Label) { "-$($volume.Label)" } else { '' }))
                    foreach ($pattern in 'LetRecovery\Logs', 'LetRecovery\log', 'LetRecovery\logs', 'ProgramData\LetRecovery\Logs', 'Windows\Panther', 'Windows\Minidump', 'LetRecovery_Data*', 'LetRecovery_Scripts', 'jobs', 'LRT') {
                        foreach ($found in @(Get-Item -Path "$($volume.Root)$pattern" -Force -ErrorAction SilentlyContinue)) {
                            # 只要文字类的小文件；镜像、驱动这些不收
                            $files = @(Get-ChildItem -LiteralPath $found.FullName -Recurse -File -Force -ErrorAction SilentlyContinue |
                                Where-Object { $_.Length -lt 20MB -and $_.Extension -match '^\.(log|txt|json|ini|xml|cmd|bat|etl|dmp)$' })
                            foreach ($file in $files) {
                                $destination = Join-Path $place $file.FullName.Substring($volume.Root.Length)
                                New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
                                Copy-Item -LiteralPath $file.FullName -Destination $destination -Force -ErrorAction SilentlyContinue
                            }
                        }
                    }
                }
            }
        } catch { Write-LrtLog "收集 $(Split-Path $path -Leaf) 上的日志时出错：$_" 'warn' }
    }
}

# ───────────── 安装 ─────────────

# 写好安装配置。默认：重装 C:，自动完成首次设置，启用 Administrator（之后可以登录进去检查），装好后关机
function New-LrtInstallConfig($Test, [hashtable]$Options, [hashtable]$Advanced) {
    $operation = [ordered]@{
        type = 'install'; target_partition = 'C:'; image_path = $Test.Image; volume_index = 1
        format_partition = $true; repair_boot = $true; unattended = $true; auto_reboot = $true; automation_shutdown_on_terminal = $true
    }
    foreach ($key in $Options.Keys) { $operation[$key] = $Options[$key] }
    $more = @{ builtin_administrator = @{ enabled = $true; account_name = 'Administrator'; password = (Get-LrtPassword); auto_logon = $true } }
    foreach ($key in $Advanced.Keys) { if ($null -eq $Advanced[$key]) { $more.Remove($key) } else { $more[$key] = $Advanced[$key] } }
    $operation.advanced = $more
    $draft = "$($Test.Jobs)\install-draft.json"
    $final = "$($Test.Jobs)\install.json"
    Send-LrtText $Test $draft (ConvertTo-Json -InputObject @{ schema_version = 1; operation = $operation } -Depth 8)
    # 里面有密码：规范化时会同时把文件的权限收紧，否则程序会拒绝执行
    $normalized = Invoke-LrtApp $Test @('config', 'normalize', '--config', $draft, '--output', $final, '--force')
    Confirm-LrtOk $Test $normalized '安装配置有效' -Required
    return $final
}

# 开始安装，一直等到新系统装好、自己关机。返回计划和执行的结果
function Start-LrtInstall {
    param($Test, [hashtable]$Options = @{}, [hashtable]$Advanced = @{}, [int]$WaitSeconds = 7200, [scriptblock]$UntilCondition)
    $config = New-LrtInstallConfig $Test $Options $Advanced
    Step '检查安装计划'
    $plan = Invoke-LrtApp $Test @('install', 'plan', '--config', $config)
    Confirm-LrtOk $Test $plan '安装计划通过检查' -Required
    Step '开始安装'
    $run = Invoke-LrtApp $Test @('install', 'run', '--config', $config, '--yes') -WaitSeconds 5400
    Confirm-LrtOk $Test $run '准备工作完成' -Required
    Confirm-Lrt $Test '安排了重启' ((Get-LrtField $run.Json 'data.result.restart_scheduled') -eq $true) "$(Get-LrtField $run.Json 'data.result.outcome')" -Required
    Step '重启后在安装环境里安装，直到新系统进入桌面'
    $end = Watch-LrtVm $Test $WaitSeconds -UntilCondition $UntilCondition
    $expected = if ($UntilCondition) { 'done' } else { 'off' }
    Confirm-Lrt $Test '重启后的安装全部完成' ($end -eq $expected) $(switch ($end) {
        'stuck' { '画面停住不动，看 failure.png 和 screens 里最后几张' }
        'timeout' { "超过 $WaitSeconds 秒还没有完成" }
        'off' { '虚拟机关机了' }
        default { $end }
    }) -Required
    return [pscustomobject]@{ Plan = $plan.Json.data; Run = $run.Json.data }
}

# 装好以后的通用检查：离线看一遍，再开机登录看一遍
function Test-LrtInstalled {
    param($Test, [scriptblock]$ExtraCheck, [bool]$OldSystemGone = $true, [bool]$SignIn = $true)
    Step '检查装好的系统'
    Open-LrtOffline $Test {
        param($Systems, $Volumes)
        $fresh = @($Systems | Where-Object { Test-Path -LiteralPath "$($_.Root)LetRecovery\Logs\LetRecovery-install.log" })
        Confirm-Lrt $Test '新系统的文件齐全' ($fresh.Count -eq 1) "找到 $($Systems.Count) 个 Windows，其中 $($fresh.Count) 个有安装日志" -Required
        $root = $fresh[0].Root
        $build = Get-LrtBuild $root
        Confirm-Lrt $Test '版本和镜像一致' ($build -eq $Test.ImageInfo.build) "镜像 $($Test.ImageInfo.build)，装好的 $build"
        if ($OldSystemGone) { Confirm-Lrt $Test '旧系统已经清除' (-not (Test-Path -LiteralPath "${root}LRT\old-system.txt")) }
        $log = [IO.File]::ReadAllText("${root}LetRecovery\Logs\LetRecovery-install.log")
        $outcome = [regex]::Matches($log, 'terminal_outcome=(.+)') | Select-Object -Last 1
        Confirm-Lrt $Test '安装日志记录为完成' ($outcome -and $outcome.Groups[1].Value -like 'completed*') "$(if ($outcome) { $outcome.Groups[1].Value.Trim() } else { '没有记录结果' })"
        Confirm-Lrt $Test '临时文件清理干净' ($outcome -and $outcome.Groups[1].Value -like '*cleanup=verified*')
        $finalPath = "${root}ProgramData\LetRecovery\Logs\FirstLogon-finalize.log"
        $final = if (Test-Path -LiteralPath $finalPath) { [IO.File]::ReadAllText($finalPath) } else { '' }
        Confirm-Lrt $Test '首次登录的收尾工作完成' ($final -match 'First-logon finalization: completed' -and $final -notmatch 'finalization: failed') "$(@($final -split "`n" | Where-Object { $_ -match 'failed|warning' } | Select-Object -Last 2) -join '；')"
        Test-LrtBootEntries $Test $Volumes
        $dumps = @(Get-ChildItem -Path "${root}Windows\Minidump\*.dmp" -ErrorAction SilentlyContinue)
        Confirm-Lrt $Test '没有蓝屏记录' ($dumps.Count -eq 0) "$($dumps.Count) 个转储文件"
        if ($ExtraCheck) { & $ExtraCheck $root $Volumes }
    }
    if ($SignIn) {
        Step '再开一次机，登录新系统'
        Start-VM -Name $Test.Vm
        $state = Wait-LrtGuest $Test 1500
        Confirm-Lrt $Test '新系统能再次启动并登录' ($null -ne $state) "用户 $($state.User)"
        $health = Invoke-LrtGuest $Test {
            [pscustomobject]@{
                Build = [Environment]::OSVersion.Version.Build
                Crashes = @(Get-WinEvent -FilterHashtable @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-WER-SystemErrorReporting' } -MaxEvents 3 -ErrorAction SilentlyContinue).Count
                Devices = @(Get-CimInstance Win32_PnPEntity -Filter 'ConfigManagerErrorCode<>0' | ForEach-Object { "$($_.Name)（$($_.ConfigManagerErrorCode)）" })
                Scripts = Test-Path 'C:\LetRecovery_Scripts'
            }
        }
        Confirm-Lrt $Test '正在运行的是新系统' ($health.Build -eq $Test.ImageInfo.build -and $health.Crashes -eq 0) "版本号 $($health.Build)，崩溃 $($health.Crashes) 次"
        Confirm-Lrt $Test '安装用的脚本文件夹已经删除' (-not $health.Scripts)
        if ($health.Devices.Count) { Add-LrtNote $Test "有设备没有正常工作：$($health.Devices -join '、')" }
    }
}

# 启动项里不应该留下安装环境
function Test-LrtBootEntries($Test, $Volumes) {
    foreach ($volume in $Volumes) {
        if (-not $volume.Root) { continue }
        foreach ($store in 'EFI\Microsoft\Boot\BCD', 'Boot\BCD') {
            $path = "$($volume.Root)$store"
            if (-not (Test-Path -LiteralPath $path)) { continue }
            try {
                $text = (Invoke-LrtNative "$env:SystemRoot\System32\bcdedit.exe" @('/store', $path, '/enum', 'all')) -join "`n"
                Confirm-Lrt $Test '启动项里没有留下安装环境' ($text -notmatch 'LetRecovery') $path
            } catch { Add-LrtNote $Test "读不出启动项 ${path}：$_" }
            return
        }
    }
    Confirm-Lrt $Test '找到了启动项' $false '没有 BCD 文件'
}

# 失败场景用：原来的系统必须还能用
function Test-LrtOldSystemAlive($Test) {
    Step '确认原来的系统还能用'
    if ((Get-VM -Name $Test.Vm).State -eq 'Off') { Start-VM -Name $Test.Vm }
    else { Invoke-LrtGuest $Test { & shutdown.exe /r /t 3 2>$null | Out-Null } -Once | Out-Null }
    $state = Wait-LrtGuest $Test 1500 $Test.Boot
    $old = Invoke-LrtGuest $Test { if (Test-Path 'C:\LRT\old-system.txt') { (Get-Content 'C:\LRT\old-system.txt' -Raw).Trim() } }
    Confirm-Lrt $Test '重启后还是原来的系统' ($old -eq $Test.Id) "用户 $($state.User)"
}
