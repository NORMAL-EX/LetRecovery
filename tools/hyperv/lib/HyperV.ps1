# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 虚拟机和虚拟硬盘。只碰名字以 LRT- 开头的虚拟机，以及工作目录里的虚拟硬盘。

function Assert-LrtVmName([string]$Name) {
    if ($Name -cnotlike 'LRT-*') { throw "不是测试虚拟机，不能操作：$Name" }
}

# 本机的真实硬盘一律不能碰：必须是刚刚挂载的那个虚拟硬盘
function Assert-LrtVirtualDisk($Disk, [string]$Path) {
    $image = Get-VHD -Path $Path
    if ($null -eq $image.DiskNumber -or $image.DiskNumber -ne $Disk.Number) { throw "磁盘 $($Disk.Number) 不是 $Path" }
    if ("$($Disk.BusType)" -ne 'File Backed Virtual') { throw "磁盘 $($Disk.Number) 不是虚拟硬盘（$($Disk.BusType)）" }
    if ($Disk.IsBoot -or $Disk.IsSystem) { throw "磁盘 $($Disk.Number) 是本机的系统盘" }
}

function Get-LrtVm([string]$Name) {
    Assert-LrtVmName $Name
    return Get-VM -Name $Name -ErrorAction SilentlyContinue
}

function New-LrtVm {
    param(
        [string]$Name, [int]$Generation, [string[]]$Disk, [string]$Dvd, [string]$Switch,
        [int]$MemoryGB = 4, [int]$Cpu = 2, [bool]$Tpm = $false, [bool]$SecureBoot = $true
    )
    Remove-LrtVm $Name
    New-VM -Name $Name -Generation $Generation -MemoryStartupBytes ($MemoryGB * 1GB) -Path $script:Lrt.Vms -NoVHD | Out-Null
    $settings = @{
        Name = $Name; StaticMemory = $true; ProcessorCount = $Cpu; CheckpointType = 'Disabled'
        AutomaticStartAction = 'Nothing'; AutomaticStopAction = 'TurnOff'
    }
    if ((Get-Command Set-VM).Parameters.ContainsKey('AutomaticCheckpointsEnabled')) { $settings.AutomaticCheckpointsEnabled = $false }
    Set-VM @settings
    for ($i = 0; $i -lt $Disk.Count; $i++) {
        # 第一代虚拟机只能从 IDE 启动；其余的都放在 SCSI 上，开着机也能拔掉
        if ($Generation -eq 1 -and $i -eq 0) {
            Add-VMHardDiskDrive -VMName $Name -ControllerType IDE -ControllerNumber 0 -ControllerLocation 0 -Path $Disk[$i]
        } else {
            Add-VMHardDiskDrive -VMName $Name -ControllerType SCSI -Path $Disk[$i]
        }
    }
    if ($Dvd) { Add-VMDvdDrive -VMName $Name -Path $Dvd }
    if ($Generation -eq 2) {
        $boot = Get-VMHardDiskDrive -VMName $Name | Where-Object { $_.Path -eq $Disk[0] }
        $firmware = @{ VMName = $Name; FirstBootDevice = $boot; EnableSecureBoot = $(if ($SecureBoot) { 'On' } else { 'Off' }) }
        if ($SecureBoot) { $firmware.SecureBootTemplate = 'MicrosoftWindows' }
        Set-VMFirmware @firmware
        if ($Tpm) {
            Set-VMKeyProtector -VMName $Name -NewLocalKeyProtector
            Enable-VMTPM -VMName $Name
        }
    }
    if ($Switch) { Connect-VMNetworkAdapter -VMName $Name -SwitchName $Switch }
}

function Stop-LrtVm {
    param([string]$Name, [switch]$Graceful)
    $vm = Get-LrtVm $Name
    if (-not $vm -or $vm.State -eq 'Off') { return }
    if ($Graceful) {
        try {
            Stop-VM -Name $Name -Force -ErrorAction Stop
            Wait-LrtUntil { (Get-VM -Name $Name).State -eq 'Off' } 300 3 "$Name 关机" | Out-Null
            return
        } catch { Write-LrtLog "$Name 没有正常关机，直接断电：$_" 'warn' }
    }
    Stop-VM -Name $Name -TurnOff -Force
    Wait-LrtUntil { (Get-VM -Name $Name).State -eq 'Off' } 120 2 "$Name 断电" | Out-Null
}

function Remove-LrtVm([string]$Name) {
    $vm = Get-LrtVm $Name
    if ($vm) {
        Stop-LrtVm $Name
        Invoke-LrtRetry { Remove-VM -Name $Name -Force -ErrorAction Stop }
    }
    $directory = Join-Path $script:Lrt.Vms $Name
    if (Test-Path -LiteralPath $directory) {
        Invoke-LrtRetry { Remove-Item -LiteralPath $directory -Recurse -Force -ErrorAction Stop }
    }
}

# ───────────── 虚拟硬盘 ─────────────

function New-LrtChildDisk([string]$Parent, [string]$Path) {
    if (Test-Path -LiteralPath $Path) { Remove-Item -LiteralPath $Path -Force }
    New-VHD -Path $Path -ParentPath $Parent -Differencing | Out-Null
}

# 挂载一个虚拟硬盘，做完一定卸载。-Scratch：在一次性的子盘上打开，原来的盘保持原样，检查结果时用
function Use-LrtDisk {
    param([string]$Path, [scriptblock]$DiskAction, [switch]$Scratch)
    $diskPath = $Path
    if ($Scratch) {
        $diskPath = Join-Path $script:Lrt.Temp ('inspect-' + [guid]::NewGuid().ToString('N') + '.vhdx')
        Invoke-LrtRetry { New-VHD -Path $diskPath -ParentPath $Path -Differencing -ErrorAction Stop | Out-Null }
    }
    try {
        # 虚拟机刚关机时文件可能还被占用
        Invoke-LrtRetry { Mount-VHD -Path $diskPath -ErrorAction Stop }
        $number = Invoke-LrtRetry {
            $found = (Get-VHD -Path $diskPath).DiskNumber
            if ($null -eq $found) { throw "没有等到 $diskPath 出现在磁盘列表里" }
            $found
        }
        $mounted = Get-Disk -Number $number
        Assert-LrtVirtualDisk $mounted $diskPath
        if ($mounted.IsOffline) { Set-Disk -Number $number -IsOffline $false }
        if ($mounted.IsReadOnly) { Set-Disk -Number $number -IsReadOnly $false }
        & $DiskAction (Get-Disk -Number $number)
    } finally {
        try { Invoke-LrtRetry { if ((Get-VHD -Path $diskPath).Attached) { Dismount-VHD -Path $diskPath -ErrorAction Stop } } }
        catch { Write-LrtLog "卸载 $diskPath 失败：$_" 'warn' }
        if ($Scratch) { Remove-Item -LiteralPath $diskPath -Force -ErrorAction SilentlyContinue }
    }
}

$script:LrtEfiType = '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}'
$script:LrtRecoveryType = '{de94bba4-06d1-4d40-a16a-bfd50179d6ac}'

# 列出一块（虚拟）硬盘上的分区，能打开的都给盘符。Root 形如 'W:\'，打不开时是 $null
function Get-LrtVolume($Disk) {
    foreach ($partition in @(Get-Partition -DiskNumber $Disk.Number -ErrorAction SilentlyContinue | Sort-Object Offset)) {
        $letter = "$($partition.DriveLetter)".Trim([char]0, ' ')
        $volume = $partition | Get-Volume -ErrorAction SilentlyContinue
        if (-not $letter -and $volume -and $volume.FileSystem) {
            try {
                $partition | Add-PartitionAccessPath -AssignDriveLetter -ErrorAction Stop
                $letter = "$((Get-Partition -DiskNumber $Disk.Number -PartitionNumber $partition.PartitionNumber).DriveLetter)".Trim([char]0, ' ')
            } catch { Write-LrtLog "分区 $($partition.PartitionNumber) 没有分到盘符：$_" 'warn' }
        }
        [pscustomobject]@{
            Number = [int]$partition.PartitionNumber; Offset = [long]$partition.Offset; Size = [long]$partition.Size
            Type = "$($partition.GptType)$($partition.MbrType)"; Label = "$(if ($volume) { $volume.FileSystemLabel })"
            FileSystem = "$(if ($volume) { $volume.FileSystem })"; Root = $(if ($letter) { "${letter}:\" } else { $null })
        }
    }
}

# ───────────── 屏幕 ─────────────

# 虚拟机现在的画面（RGB565，每像素两个字节）；拿不到时返回 $null
function Get-LrtFrame([string]$Name, [int]$Width, [int]$Height) {
    try {
        $computer = Get-WmiObject -Namespace 'root\virtualization\v2' -Class Msvm_ComputerSystem -Filter "ElementName='$Name'"
        if (-not $computer) { return $null }
        $settings = $computer.GetRelated('Msvm_VirtualSystemSettingData') |
            Where-Object { $_.VirtualSystemType -eq 'Microsoft:Hyper-V:System:Realized' } | Select-Object -First 1
        $service = Get-WmiObject -Namespace 'root\virtualization\v2' -Class Msvm_VirtualSystemManagementService
        # 不同版本的 Windows 接受的写法不一样，逐个试
        foreach ($target in @($settings, $settings.__PATH, $computer, $computer.__PATH)) {
            try {
                $result = $service.GetVirtualSystemThumbnailImage($target, $Width, $Height)
                if ($result.ReturnValue -eq 0 -and $result.ImageData -and $result.ImageData.Count -ge ($Width * $Height * 2)) {
                    return , [byte[]]$result.ImageData
                }
            } catch { Write-Verbose "$_" }
        }
    } catch { Write-Verbose "$_" }
    return $null
}

function Save-LrtScreen([string]$Name, [string]$Path, [int]$Width = 1024, [int]$Height = 768) {
    $bytes = Get-LrtFrame $Name $Width $Height
    if ($null -eq $bytes) { return $false }
    Add-Type -AssemblyName System.Drawing
    $bitmap = New-Object System.Drawing.Bitmap($Width, $Height, [System.Drawing.Imaging.PixelFormat]::Format16bppRgb565)
    try {
        $area = New-Object System.Drawing.Rectangle(0, 0, $Width, $Height)
        $data = $bitmap.LockBits($area, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $bitmap.PixelFormat)
        for ($row = 0; $row -lt $Height; $row++) {
            [Runtime.InteropServices.Marshal]::Copy($bytes, $row * $Width * 2, [IntPtr]($data.Scan0.ToInt64() + $row * $data.Stride), $Width * 2)
        }
        $bitmap.UnlockBits($data)
        $bitmap.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
        return $true
    } finally { $bitmap.Dispose() }
}

# 两帧之间有多少像素不一样
function Compare-LrtFrame([byte[]]$Before, [byte[]]$After) {
    if ($null -eq $Before -or $null -eq $After -or $Before.Length -ne $After.Length) { return [int]::MaxValue }
    if ([Linq.Enumerable]::SequenceEqual($Before, $After)) { return 0 }
    $changed = 0
    for ($i = 0; $i -lt $Before.Length; $i += 2) {
        if ($Before[$i] -ne $After[$i] -or $Before[$i + 1] -ne $After[$i + 1]) { $changed++ }
    }
    return $changed
}

# 一帧里不是黑色的像素占多少（0 到 1）
function Measure-LrtFrame([byte[]]$Frame) {
    if ($null -eq $Frame -or $Frame.Length -eq 0) { return 0 }
    $lit = 0
    for ($i = 0; $i -lt $Frame.Length; $i += 2) { if ($Frame[$i] -ne 0 -or $Frame[$i + 1] -ne 0) { $lit++ } }
    return $lit * 2 / $Frame.Length
}

# 盯着虚拟机，直到出现下面的一种情况：
#   off      关机了（装好进了桌面，或者测试构建的安装环境失败后）
#   done     UntilCondition 成立（例如备份完回到了 Windows）
#   stuck    画面不动、处理器也闲着超过 IdleSeconds 秒。正式版的安装环境失败后会停在错误页面等人看，就是这种情况
#   timeout  超过 WaitSeconds 秒
# 期间画面有变化就存一张，放在场景目录的 screens 里，可以看到整个过程
function Watch-LrtVm {
    param($Test, [int]$WaitSeconds, [int]$IdleSeconds = 720, [scriptblock]$UntilCondition)
    $screens = Join-Path $Test.Dir 'screens'
    New-Item -ItemType Directory -Force -Path $screens | Out-Null
    $began = Get-Date
    $lastActive = $began
    $lastSaved = $began.AddDays(-1)
    $lastAsked = $began
    $previous = $null
    while ($true) {
        $elapsed = [int]((Get-Date) - $began).TotalSeconds
        if ($script:Lrt.StopFile -and (Test-Path -LiteralPath $script:Lrt.StopFile)) { throw 'LRT-STOPPED' }
        $vm = Get-VM -Name $Test.Vm
        if ($vm.State -eq 'Off') { return 'off' }
        $frame = Get-LrtFrame $Test.Vm 160 120
        $changed = Compare-LrtFrame $previous $frame
        # 拿不到画面时不能说它没动
        if ($null -eq $frame -or $changed -gt 10 -or $vm.CPUUsage -gt 3) { $lastActive = Get-Date }
        if ($null -ne $frame -and $changed -gt 60 -and ((Get-Date) - $lastSaved).TotalSeconds -ge 30 -and $Test.FrameNumber -lt 150) {
            $Test.FrameNumber++
            $file = '{0:000}-{1:00}m{2:00}s.png' -f $Test.FrameNumber, [Math]::Floor($elapsed / 60), ($elapsed % 60)
            if (Save-LrtScreen $Test.Vm (Join-Path $screens $file)) { $lastSaved = Get-Date }
        }
        $previous = $frame
        if ($UntilCondition -and ((Get-Date) - $lastAsked).TotalSeconds -ge 20) {
            $lastAsked = Get-Date
            if (& $UntilCondition) { return 'done' }
        }
        if (((Get-Date) - $lastActive).TotalSeconds -ge $IdleSeconds) { return 'stuck' }
        if ($elapsed -ge $WaitSeconds) { return 'timeout' }
        if ($script:Lrt.Status -and $elapsed % 60 -lt 10) { Save-LrtStatus }
        Start-Sleep -Seconds 10
    }
}
