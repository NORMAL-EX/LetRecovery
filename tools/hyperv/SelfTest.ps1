# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
<#
.SYNOPSIS
    测试脚本自己的检查：不需要 Hyper-V，也不碰任何虚拟机和硬盘，几秒钟跑完。改过这里的脚本以后先运行它。

.DESCRIPTION
    用假的虚拟机代替真的，把每个场景从头到尾走一遍：
      1. 假的 LetRecovery 一切正常时，每个场景都应该通过；
      2. 故意让它出一种毛病时，对应的场景必须查得出来。只会说“通过”的测试没有用。
    它验证的是脚本的逻辑（变量名、字段名、判断对不对），不能代替在真的 Hyper-V 上运行。
#>
[CmdletBinding()]
param([string[]]$Only)

$ErrorActionPreference = 'Stop'
$env:LRT_SELFTEST = '1'
foreach ($file in 'Common', 'HyperV', 'Guest', 'Images', 'Flow', 'Scenarios', 'Runner') { . (Join-Path $PSScriptRoot "lib\$file.ps1") }

$script:Work = Join-Path ([IO.Path]::GetTempPath()) "lrt-selftest-$PID"
Initialize-LrtWorkspace $script:Work
$script:World = @{}      # 假世界的状态：盘上有什么、虚拟机开没开
$script:Fault = ''       # 故意出的毛病
$script:Failures = 0

# ───────────── 假的 Hyper-V 和虚拟硬盘 ─────────────

function Get-VM { param($Name) if ("$Name" -like '*`**') { return } [pscustomobject]@{ Name = $Name; State = $script:World.Power; CPUUsage = $script:World.Cpu } }
function Start-VM { param($Name) $script:World.Power = 'Running'; $script:World.InPe = $false; $script:World.Boots++ }
function Stop-VM { param($Name, [switch]$Force, [switch]$TurnOff) $script:World.Power = 'Off' }
function New-VM { param($Name, $Generation, $MemoryStartupBytes, $Path, [switch]$NoVHD) $script:World.Power = 'Off' }
function Set-VM { param($Name, [switch]$StaticMemory, $ProcessorCount, $CheckpointType, $AutomaticStartAction, $AutomaticStopAction, $AutomaticCheckpointsEnabled) }
function Remove-VM { param($Name, [switch]$Force) }
function Add-VMHardDiskDrive { param($VMName, $ControllerType, $ControllerNumber, $ControllerLocation, $Path) $script:World.Attached += $Path }
function Get-VMHardDiskDrive { param($VMName) $script:World.Attached | ForEach-Object { [pscustomobject]@{ Path = $_ } } }
function Remove-VMHardDiskDrive { param([Parameter(ValueFromPipeline = $true)]$Drive) process { $script:World.Attached = @($script:World.Attached | Where-Object { $_ -ne $Drive.Path }) } }
function Add-VMDvdDrive { param($VMName, $Path) $script:World.Dvd = $Path }
function Set-VMFirmware { param($VMName, $FirstBootDevice, $EnableSecureBoot, $SecureBootTemplate) if (-not $FirstBootDevice) { throw '没有指定启动盘' } }
function Set-VMKeyProtector { param($VMName, [switch]$NewLocalKeyProtector) }
function Enable-VMTPM { param($VMName) }
function Connect-VMNetworkAdapter { param($VMName, $SwitchName) }
function New-VHD { param($Path, $ParentPath, [switch]$Differencing, $SizeBytes, [switch]$Dynamic) [IO.File]::WriteAllText($Path, 'vhd') }

# 假的盘直接给出事先摆好的分区；真的那几个函数要操作磁盘，不在这里测
function Use-LrtDisk {
    param([string]$Path, [scriptblock]$DiskAction, [switch]$Scratch)
    if ($Scratch -and -not (Test-Path -LiteralPath $Path)) { throw "没有这块盘：$Path" }
    & $DiskAction ([pscustomobject]@{ Number = 9; Path = $Path })
}
function Get-LrtVolume($Disk) { if ($Disk.Path -like '*payload*') { return $script:World.PayloadVolumes } return $script:World.Volumes }
function New-LrtSystemDisk([string]$Base, [string]$Path, [string]$Layout) { New-LrtChildDisk $Base $Path; Set-FakeLayout $Layout }
function Get-LrtBuild([string]$Root) { return $script:World.Builds[$Root] }
function Use-LrtHive([string]$Root, [string]$Hive, [scriptblock]$OfflineAction) { & $OfflineAction "hive:$Hive" }
function Get-LrtRegistryValue([string]$Key, [string]$Name) { return $script:World.Registry["$Key\$Name"] }
function Test-LrtRegistryKey([string]$Key) { return $script:World.Registry.ContainsKey($Key) }
function Set-LrtAppConfig([string]$Path, [hashtable]$Values) { $script:World.AppConfig = $Values }
function Invoke-LrtNative { param([string]$FilePath, [string[]]$ArgumentList, [int[]]$OkCodes) if ($FilePath -like '*bcdedit*') { return $script:World.Bcd } }
function Save-LrtScreen([string]$Name, [string]$Path) { [IO.File]::WriteAllText($Path, 'png'); return $true }
function Get-LrtFrame([string]$Name, [int]$Width, [int]$Height) {
    $frame = New-Object byte[] ($Width * $Height * 2)
    if ($script:World.Moving) { (New-Object Random ([Environment]::TickCount)).NextBytes($frame) } else { for ($i = 0; $i -lt $frame.Length; $i++) { $frame[$i] = [byte]($script:World.Picture) } }
    return , $frame
}
function Start-Sleep { param($Seconds, $Milliseconds) }
function Get-LrtFreeSpace { return 500GB }

# 缓存里的东西不用真的做
function Get-LrtPackage($Settings) { return $script:World.Package }
function Get-LrtWindowsImage([string]$Iso, [string]$Edition) { return $script:World.Windows }
function Get-LrtBase($Settings, [string]$WindowsDirectory, [int]$Generation) { return Join-Path $script:Work 'base.vhdx' }
function Get-LrtPayload($Settings, [string]$WindowsDirectory, [string]$Format) {
    return [pscustomobject]@{ Path = (Join-Path $script:Work 'payload-base.vhdx'); Image = (Read-LrtJson (Join-Path $script:World.Windows 'image.json')); File = "install.$(if ($Format -eq 'bad') { 'wim' } else { $Format })" }
}

# ───────────── 假的盘上内容 ─────────────

# 脚本里用反斜杠拼路径。Test-Path 这类命令在 Linux 上会换成斜杠，.NET 的方法不会，所以两种名字都放一份
function Set-FakeFile([string]$Root, [string]$Relative, [string]$Text) {
    $real = Join-Path $Root $Relative
    New-Item -ItemType Directory -Force -Path (Split-Path $real) | Out-Null
    [IO.File]::WriteAllText($real.Replace('\', [IO.Path]::DirectorySeparatorChar), $Text)
    if ([IO.Path]::DirectorySeparatorChar -eq '/') { [IO.File]::WriteAllText("$Root$Relative", $Text) }
}
function New-FakeRoot([string]$Name) {
    $root = (Join-Path $script:Work "disk-$Name") + [IO.Path]::DirectorySeparatorChar
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
    New-Item -ItemType Directory -Path $root | Out-Null
    return $root
}
function New-FakeVolume([int]$Number, [long]$Offset, [long]$Size, [string]$Label, [string]$Root, [string]$FileSystem = 'NTFS') {
    return [pscustomobject]@{ Number = $Number; Offset = $Offset; Size = $Size; Type = ''; Label = $Label; FileSystem = $FileSystem; Root = $Root }
}
function Set-FakeLayout([string]$Layout) {
    $boot = New-FakeRoot 'boot'
    Set-FakeFile $boot 'EFI\Microsoft\Boot\BCD' 'bcd'
    $old = New-FakeRoot 'c'
    Set-FakeFile $old 'Windows\System32\ntoskrnl.exe' 'old'
    Set-FakeFile $old 'LRT\old-system.txt' 'x'
    Set-FakeFile $old 'LRT\run-job.ps1' 'x'
    $script:World.Builds[$old] = 22631
    $size = if ($Layout -eq 'c') { 79GB } else { 40GB }
    $script:World.Volumes = @((New-FakeVolume 1 1MB 300MB 'LRTBOOT' $boot 'FAT32'), (New-FakeVolume 3 317MB $size 'LRTSYS' $old))
    if ($Layout -like 'c+d*') { $script:World.Volumes += New-FakeVolume 4 (41GB) $(if ($Layout -eq 'c+d12') { 12GB } else { 38GB }) 'LRTDATA' (New-FakeRoot 'd') }
}

# 假的 LetRecovery 装好一个系统以后，盘上是什么样子
function Complete-FakeInstall {
    $config = $script:World.InstallConfig
    $operation = $config.operation
    $advanced = $operation.advanced
    $new = New-FakeRoot 'new'
    if ($script:Fault -ne 'half-installed') { Set-FakeFile $new 'LetRecovery\Logs\LetRecovery-install.log' "[PE INSTALL] terminal_outcome=$(if ($script:Fault -eq 'leftovers') { 'completed cleanup=incomplete' } else { 'completed cleanup=verified' })`r`n" }
    Set-FakeFile $new 'Windows\System32\ntoskrnl.exe' 'new'
    Set-FakeFile $new 'ProgramData\LetRecovery\Logs\FirstLogon-finalize.log' $(if ($script:Fault -eq 'finalize-failed') { 'First-logon finalization: failed: boom' } else { 'First-logon finalization: completed' })
    if ($script:Fault -eq 'old-files-left') { Set-FakeFile $new 'LRT\old-system.txt' 'x' }
    if ($script:Fault -eq 'crashed') { Set-FakeFile $new 'Windows\Minidump\1.dmp' 'x' }
    $script:World.Builds[$new] = $(if ($script:Fault -eq 'wrong-build') { 1 } else { 26100 })
    $label = 'Windows'
    if ($advanced.PSObject.Properties['volume_label']) {
        $label = $advanced.volume_label
        Set-FakeFile $new 'LRT-custom\hello.txt' 'hello'
        Set-FakeFile $new 'LRT-deploy.txt' 'deploy'
        if ($script:Fault -ne 'script-skipped') { Set-FakeFile $new 'LRT-login.txt' 'login' }
        $script:World.Registry = @{
            'hive:SOFTWARE\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32' = ''
            'hive:SOFTWARE\LRT\Imported' = 42; 'hive:SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons\29' = '%systemroot%\system32\imageres.dll,197'
            'hive:SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\EnableLUA' = 0; 'hive:SYSTEM\ControlSet001\Control\BitLocker\PreventDeviceEncryption' = 1
        }
        if ($script:Fault -eq 'option-ignored') { $script:World.Registry['hive:SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\EnableLUA'] = 1 }
    }
    if ($advanced.PSObject.Properties['preserve_personal_files']) {
        foreach ($folder in 'Desktop', 'Documents', 'Downloads', 'Pictures', 'Music', 'Videos') {
            if ($script:Fault -eq 'files-lost' -and $folder -eq 'Music') { continue }
            Set-FakeFile $new "Users\Administrator\$folder\LRT-keep-$folder.txt" "keep $folder"
        }
    }
    New-Item -ItemType Directory -Force -Path (Join-Path $new 'Users') | Out-Null
    if ($advanced.PSObject.Properties['username']) { New-Item -ItemType Directory -Force -Path (Join-Path $new "Users/$($advanced.username)") | Out-Null }
    $boot = $script:World.Volumes[0]
    $system = $script:World.Volumes[1]
    switch ("$($operation.install_mode)") {
        'dual_boot' {
            $shrunk = $system | Select-Object *
            $shrunk.Size = 44GB
            $script:World.Volumes = @($boot, $shrunk, (New-FakeVolume 4 45GB 35GB $label $new))
            $script:World.Bcd = "winload.efi`nwinload.efi`n" -split "`n" | ForEach-Object { "path  \Windows\system32\$_" }
        }
        'repartition_all_disks' { $script:World.Volumes = @($boot, (New-FakeVolume 3 400MB 79GB $label $new)) }
        default {
            $fresh = New-FakeVolume 3 $system.Offset $(if ($script:Fault -eq 'space-lost') { $system.Size - 9GB } else { $system.Size }) $label $new
            $script:World.Volumes = @($boot, $fresh) + @($script:World.Volumes | Select-Object -Skip 2)
        }
    }
    if ($script:Fault -eq 'entry-left') { $script:World.Bcd = @('description  LetRecovery PE') }
}

# ───────────── 假的 Windows ─────────────

function Test-LrtGuest($Test) {
    if ($script:World.Power -eq 'Off' -or $script:World.InPe) { return $null }
    return [pscustomobject]@{ Boot = ('2026-01-01T00:{0:00}:00' -f $script:World.Boots); Desktop = $true; User = 'LRT-TEST\lrtest' }
}
function Send-LrtFile($Test, [string]$Source, [string]$Destination) { }
function Send-LrtText($Test, [string]$Path, [string]$Text) { $script:World.Files[$Path] = $Text }

# 按脚本内容判断它在问什么，给出正常 Windows 会给的回答
function Invoke-LrtGuest {
    param($Test, [scriptblock]$GuestScript, [object[]]$GuestArguments = @(), [switch]$Once)
    $text = "$GuestScript"
    $w = $script:World
    if ($text -match 'FileSystemLabel -like ''LRT\*''') { return @{ LRTPAYLOAD = 'E:'; LRTDATA = 'D:'; LRTSYS = 'C:' } }
    if ($text -match 'shutdown\.exe /r') { $w.Boots++; return }
    if ($text -match 'old-system\.txt' -and $text -match 'Get-Content') { return $(if ($script:Fault -eq 'old-system-broken') { '' } else { $Test.Id }) }
    if ($text -match 'Processors = ') { return [pscustomobject]@{ Disk = 0; Offset = 317MB; Size = 40GB; Processors = 4; Hash = 'AB' * 32; Images = 1 } }
    if ($text -match 'WER-SystemErrorReporting') { return [pscustomobject]@{ Build = 26100; Crashes = 0; Devices = @(); Scripts = $false } }
    if ($text -match 'ComputeHash' -or $text -match 'scriptblock\]::Create\(\$List\)') {
        if ($text -match 'Expand-WindowsImage' -and $script:Fault -eq 'backup-damaged') { return '少了东西' }
        if ($text -match 'S:\\资料' -and $script:Fault -eq 'copy-damaged') { return '少了东西' }
        if ($text -match 'LRTDATA' -and $script:Fault -eq 'data-damaged') { return '少了东西' }
        return "\a|1`n\b|2"
    }
    if ($text -match 'PartitionStyle -eq ''RAW''') { return 2 }
    if ($text -match 'Style = ') { return [pscustomobject]@{ Style = $w.Style; Labels = 'ALPHA,BETA'; Size = [double]12GB } }
    if ($text -match 'DriveLetter C\)\.DiskNumber') { return 0 }
    if ($text -match 'DriveLetter R\)\.FileSystem\),') { return "$($w.Format),$($w.Format),NEW" }
    if ($text -match 'QuietUninstallString') { return [pscustomobject]@{ Program = $true; Pe = $true; Uninstall = '"C:\Apps\LetRecovery\Uninstall.exe" --silent' } }
    if ($text -match "Test-Path 'C:\\Apps\\LetRecovery\\LetRecovery\.exe'") { return $false }
    if ($text -match 'Id = 1000') { return $(if ($script:Fault -eq 'gui-crash') { 1 } else { 0 }) }
    if ($text -match 'Get-Process -Name LetRecovery') { return $(if ($script:Fault -eq 'gui-crash') { 0 } else { 1 }) }
    if ($text -match 'pnputil') { return 1 }
    if ($text -match 'drivers'' -Recurse -Filter') { return 1 }
    if ($text -match 'Get-AppxProvisionedPackage' -and $text -match 'Reserved') { return [pscustomobject]@{ Reserved = 'Disabled'; Apps = 0 } }
    if ($text -match 'Get-AppxPackage') { return 0 }
    if ($text -match 'ChangePassword') { return $(if ($script:Fault -eq 'password-kept') { '密码不对' } else { $true }) }
    if ($text -match 'mountvol') { return $true }
    if ($text -match 'RecoveryPassword') { if ($text -match '''started''') { return 'started' } return '111111-222222' }
    if ($text -match 'LockStatus') { return $w.BitLocker }
    if ($text -match 'FullyEncrypted') { return $true }
    if ($text -match 'VolumeStatus\)"') { return 'FullyDecrypted' }
    if ($text -match 'Get-WindowsImage -ImagePath \$File') { return $w.ImageCount }
    if ($text -match 'Get-ChildItem \$Store') { return $(if ($script:Fault -eq 'no-backup') { '' } else { 'system.wim=123' }) }
    if ($text -match 'backup-time\.txt') { return $(if ($script:Fault -eq 'restore-wrong') { '备份之后改过' } else { '备份之前' }) }
    if ($text -match 'bcdedit\.exe /enum all') { return $(if ($script:Fault -eq 'entry-left') { 'LetRecovery PE' } else { 'Windows Boot Manager' }) }
    if ($text -match 'bcdedit\.exe /enum osloader') { return "path \winload.efi`npath \winload.efi" }
    if ($text -match 'LRT-keep-') { return @('Desktop', 'Documents', 'Downloads', 'Pictures', 'Music', 'Videos' | ForEach-Object { "LRT-keep-$_.txt" }) }
    if ($text -match 'payload-marker') { return $script:Fault -ne 'wrong-disk' }
    if ($text -match 'CD-ROM') { return 'F:\sources\install.wim' }
    if ($text -match 'ProductBuildPart') { return 26100 }
    if ($text -match '重要文件') { return $(if ($script:Fault -eq 'formatted-first') { '' } else { '不能丢' }) }
    if ($text -match 'Size / 1MB') { return [double]$w.CSize }
    if ($text -match 'Repair-Volume') { return @('C=NoErrorsFound') }
    if ($text -match 'Test-Path "\$Drive\\"') { return $true }
}

function Read-LrtJob($Test, [string]$Directory) { throw '自检里不会用到' }
function Wait-LrtJob($Test, [string]$Directory, [int]$WaitSeconds) { return [pscustomobject]@{ Name = 'job'; ExitCode = 0; Json = $null; Out = ''; Err = '' } }
function Start-LrtJob { param($Test, [string]$Name, [string]$File, [string[]]$Arguments, $Environment, $StdIn, [switch]$Limited) if ($Name -like 'gui*') { $script:World.Picture = $script:World.Picture + 90 }; return $Name }

# 假的 LetRecovery。返回的字段和真的一样（见 desktop/src/core/cli*.rs）
function Invoke-LrtApp {
    param($Test, [string[]]$Arguments, [int]$WaitSeconds, [hashtable]$Environment, [string]$StdIn, [switch]$Limited, [string]$Name)
    $line = $Arguments -join ' '
    $w = $script:World
    $ok = { param($Data) [pscustomobject]@{ Name = 'x'; ExitCode = 0; Out = ''; Err = ''; Json = (ConvertFrom-Json (ConvertTo-Json -Depth 12 -InputObject @{ ok = $true; data = $Data })) } }
    $no = { param([int]$Code, [string]$Kind, [string]$Message) [pscustomobject]@{ Name = 'x'; ExitCode = $Code; Out = ''; Err = ''; Json = (ConvertFrom-Json (ConvertTo-Json -InputObject @{ ok = $false; error = @{ code = $Kind; message = $Message } })) } }
    if ($script:Fault -eq 'accepts-anything') { return & $ok @{ matched = $true; valid = $true; can_expand = $true } }
    if ($Limited) { return & $no 2 'administrator_required' '' }
    if ($line -match '^(tool .* run|tool .* remove|install run|backup run)' -and $Arguments -notcontains '--yes' -and $Arguments -notcontains '--dry-run') { return & $no 2 'confirmation_required' '' }
    switch -Regex ($line) {
        '^inspect nothing' { return & $no 2 'usage' '' }
        '^inspect disks' { return & $ok @{ partitions = @(@{ partition = 'C:'; disk_number = 0; offset_bytes = 317MB; length_bytes = $(if ($script:Fault -eq 'wrong-size') { 3GB } else { 40GB }); system = $true; has_windows = $true }) } }
        '^inspect image .*nothing' { return & $no 4 'image_path_rejected' '' }
        '^inspect image' { return & $ok @{ images = @(@{ index = 1; build = 26100 }) } }
        '^inspect pe-cache' { return & $ok @{ entries = @(@{ status = 'ready' }) } }
        '^tool list' { return & $ok @{ tools = @(1..21 | ForEach-Object { @{ name = "t$_" } }) } }
        '^tool file-hash' { return & $ok @{ matched = ($Arguments[-1] -eq ('AB' * 32)) } }
        '^tool hardware' { return & $ok @{ cpu = @{ logical_processors = 4 } } }
        '^tool verify-image' { return & $ok @{ valid = ($Test.Id -ne 'refuse-bad-image'); message = 'm' } }
        '^tool expand-c analyze' { $w.CSize = 40960; return & $ok @{ can_expand = $true; current_size_mb = 40960; no_move_max_mb = $(if ($Test.Id -eq 'expand-move') { 40960 } else { 80000 }); max_size_mb = 80000 } }
        '^tool expand-c plan' { return & $no 4 'tool_failed' '' }
        '^tool expand-c run' { $w.CSize = [int]$Arguments[$Arguments.IndexOf('--target-size-mb') + 1]; if ($script:Fault -eq 'expand-short') { $w.CSize -= 500 }; $w.Next = 'windows'; return & $ok @{ restart_scheduled = $true } }
        '^tool pe-maintenance' { $w.Next = 'pe'; return & $ok @{ prepared = $true } }
        '^tool quick-partition run --disk-number 0' { return & $no 5 'tool_failed' '' }
        '^tool quick-partition run' { $w.Style = $Arguments[$Arguments.IndexOf('--style') + 1]; return & $ok @{ completed = $true } }
        '^tool batch-format run' { $w.Format = $Arguments[$Arguments.IndexOf('--file-system') + 1]; return & $ok @{ success_count = 2 } }
        '^tool partition-copy run' { return & $ok @{ success = $true; failed_count = 0; message = '' } }
        '^tool appx inventory' { return & $ok @{ packages = @(@{ package_name = 'Microsoft.BingWeather_4.0_x64__8wekyb3d8bbwe' }) } }
        '^tool reset-network' { return & $ok @{ succeeded = 5; failed = 0 } }
        '^tool bitlocker read-key .*--show-secret' { return & $ok @{ recovery_key = '111111-222222' } }
        '^tool bitlocker read-key' { return & $ok @{ recovery_key = $null } }
        '^tool bitlocker run' { $w.BitLocker = @{ 'suspend' = 'Unlocked,Off,FullyEncrypted'; 'resume' = 'Unlocked,On,FullyEncrypted' }[$Arguments[$Arguments.IndexOf('--operation') + 1]]; if (-not $w.BitLocker) { $w.BitLocker = 'Unlocked,On,FullyEncrypted' }; return & $ok @{ success = $true } }
        '^config validate' { return & $no 3 'invalid_config' '' }
        '^config normalize' { $w.InstallConfig = ConvertFrom-Json $w.Files[$Arguments[$Arguments.IndexOf('--config') + 1]]; return & $ok @{} }
        '^install plan|--dry-run' { return & $ok @{ warnings = $(if ($Test.Environment.Count -and $Test.Environment['LETRECOVERY_SIMULATE_SPOOFED_STORAGE'] -and $script:Fault -ne 'warning-missing') { @(@{ code = 'storage_size_conflict' }) } else { @() }) } }
        '^install run' {
            if ($Test.Id -like 'refuse-*') { return & $no 5 'install_execution_failed' '此镜像展开后需要约 20 GB' }
            $operation = $w.InstallConfig.operation
            if ($operation.target_partition -ne 'C:') { return & $ok @{ plan = @{}; result = @{ outcome = 'direct_install_completed' } } }
            $w.Next = $(if ($script:Fault -eq 'pe-stuck') { 'stuck' } elseif ($operation.automation_shutdown_on_terminal) { 'installed' } else { 'windows' })
            return & $ok @{ plan = @{ warnings = @() }; result = @{ outcome = 'ready_to_reboot_into_pe'; restart_scheduled = $true } }
        }
        '^backup run' {
            $spec = ConvertFrom-Json $w.Files[$Arguments[$Arguments.IndexOf('--config') + 1]]
            if ($spec.operation.execution_mode -eq 'auto') { $w.Next = 'windows'; return & $ok @{ result = @{} } }
            $policy = if ($spec.operation.PSObject.Properties['output_policy']) { $spec.operation.output_policy } else { 'create' }
            if ($policy -eq 'create' -and $w.Backups -contains $spec.operation.save_path) { return & $no 4 'backup_preflight_failed' '' }
            $w.Backups += $spec.operation.save_path
            $w.ImageCount = $(if ($policy -eq 'append') { 2 } else { 1 })
            return & $ok @{ result = @{} }
        }
        default { return & $ok @{} }
    }
}

# 重启以后会发生什么，直接给出结局（真的 Watch-LrtVm 另外测）
$script:RealWatch = ${function:Watch-LrtVm}
function Watch-LrtVm {
    param($Test, [int]$WaitSeconds, [int]$IdleSeconds, [scriptblock]$UntilCondition)
    $w = $script:World
    $w.Boots++
    switch ($w.Next) {
        'installed' { Complete-FakeInstall; $w.Power = 'Off'; return 'off' }
        'windows' { if (-not (& $UntilCondition)) { throw '回到 Windows 以后，UntilCondition 应该成立' }; return 'done' }
        'pe' { $w.InPe = $true; $w.Picture = 200; return 'stuck' }
        'stuck' { return 'stuck' }
        default { throw '没有安排重启就开始等了' }
    }
}

# ───────────── 开始 ─────────────

function Reset-World {
    $script:World = @{
        Power = 'Off'; Cpu = 0; Boots = 0; Attached = @(); Dvd = ''; Volumes = @(); Builds = @{}; Registry = @{}; Bcd = @('Windows Boot Manager'); Files = @{}
        PayloadVolumes = @((New-FakeVolume 1 1MB 99GB 'LRTPAYLOAD' (New-FakeRoot 'payload'))); Picture = 0; Moving = $false; InPe = $false; Next = ''
        InstallConfig = $null; ImageCount = 0; Backups = @(); CSize = 0; Style = ''; Format = ''; BitLocker = ''
        Package = (Join-Path $script:Work 'package'); Windows = (Join-Path $script:Work 'windows')
    }
}
function Say([bool]$Good, [string]$Text) {
    if (-not $Good) { $script:Failures++ }
    [Console]::Out.WriteLine("$(if ($Good) { '好  ' } else { '不对' })  $Text")
}
function Invoke-Quiet($Scenario) {
    Reset-World
    # 场景的过程不显示，只看结果
    return Invoke-LrtScenario $Scenario $script:Settings (Join-Path $script:Work 'run') 6>$null
}

try {
    New-Item -ItemType Directory -Force -Path (Join-Path $script:Work 'package/bin/ghost'), (Join-Path $script:Work 'windows') | Out-Null
    [IO.File]::WriteAllText((Join-Path $script:Work 'package/bin/ghost/ghost64.exe'), 'x')
    foreach ($name in 'base.vhdx', 'payload-base.vhdx', 'setup.exe') { [IO.File]::WriteAllText((Join-Path $script:Work $name), 'x') }
    Write-LrtJson (Join-Path $script:Work 'windows/image.json') @{ name = 'Windows 11 专业版'; edition = 'Professional'; version = '10.0.26100.1'; build = 26100; language = 'zh-CN'; source_index = 4; expanded_bytes = 20GB; iso = 'x.iso' }
} catch { throw "准备自检用的文件时出错：$_" }

Reset-World
$script:Settings = @{ WindowsIso = 'x.iso'; Edition = ''; ExtraIso = @('y.iso'); Setup = (Join-Path $script:Work 'setup.exe'); MemoryGB = 4; Cpu = 2; SwitchName = ''; KeepFailed = $false }
Add-LrtExtraScenarios $script:Settings
$chosen = @($script:LrtScenarios | Where-Object { -not $Only -or $_.Id -in $Only })

[Console]::Out.WriteLine("一、软件正常时，$($chosen.Count) 个场景都应该通过")
$script:Fault = ''
foreach ($scenario in $chosen) {
    $result = Invoke-Quiet $scenario
    Say ($result.status -eq 'passed' -and @($result.checks).Count -ge 1) "$($scenario.Id)：$(Get-LrtStatusName $result.status)，$(@($result.checks).Count) 项检查 $($result.reason)"
    if ($result.status -eq 'error') { [Console]::Out.WriteLine((Get-Content -LiteralPath (Join-Path $result.directory 'error.txt') -Raw)) }
}

if (-not $Only) {
    [Console]::Out.WriteLine('')
    [Console]::Out.WriteLine('二、软件有毛病时，必须查得出来')
    foreach ($case in @(
        @('wrong-size', 'cli', 'C 盘的位置和大小正确'), @('accepts-anything', 'cli-errors', '没有加 --yes'), @('gui-crash', 'gui', '没有崩溃记录（home）'),
        @('copy-damaged', 'tools-disk', '复制过去的文件完全一样'), @('password-kept', 'tools-system', '密码确实是空的'), @('old-system-broken', 'tools-system', '重启后还是原来的系统'),
        @('backup-damaged', 'backup-data', 'wim 里的文件和原来完全一样'), @('no-backup', 'backup-system-wim', '生成了备份文件'), @('restore-wrong', 'backup-system-gho', '系统回到了备份时的样子'),
        @('entry-left', 'backup-system-swm', '启动项里没有留下安装环境'), @('entry-left', 'install-wim', '启动项里没有留下安装环境'), @('pe-stuck', 'install-wim', '重启后的安装全部完成'),
        @('half-installed', 'install-esd', '新系统的文件齐全'), @('wrong-build', 'install-swm', '版本和镜像一致'), @('leftovers', 'install-bios', '临时文件清理干净'),
        @('finalize-failed', 'install-wim', '首次登录的收尾工作完成'), @('old-files-left', 'install-wim', '旧系统已经清除'), @('crashed', 'install-wim', '没有蓝屏记录'), @('data-damaged', 'install-wim', '数据分区的文件没有变化'),
        @('files-lost', 'install-keep-files', 'Music 里的文件还在'), @('space-lost', 'install-one-partition', '临时分区已经删掉，C 盘恢复原来的大小'), @('wrong-disk', 'install-whole-disk', '没有选中的硬盘没有被动过'),
        @('option-ignored', 'install-options', '关闭用户账户控制'), @('script-skipped', 'install-options', '首次登录脚本运行过'), @('space-lost', 'install-hidden-disk', '没有改动分区表'), @('warning-missing', 'install-fake-size', '发现了硬盘信息互相矛盾'),
        @('old-system-broken', 'refuse-bad-image', '重启后还是原来的系统'), @('formatted-first', 'refuse-small-partition', '分区里的文件还在'),
        @('expand-short', 'expand', 'C 盘变成了指定的大小'), @('data-damaged', 'expand-move', '移动过的分区里，文件没有变化')
    )) {
        $script:Fault = $case[0]
        $result = Invoke-Quiet ($script:LrtScenarios | Where-Object { $_.Id -eq $case[1] })
        $caught = @($result.checks | Where-Object { -not $_.passed -and $_.name -eq $case[2] }).Count
        Say ($result.status -eq 'failed' -and $caught -ge 1) "$($case[0]) → $($case[1])：$(if ($caught) { "查出 [$($case[2])]" } else { "没查出来（$(Get-LrtStatusName $result.status)：$($result.reason)）" })"
    }
    $script:Fault = ''

    [Console]::Out.WriteLine('')
    [Console]::Out.WriteLine('三、其他部分')
    # 真的 Watch-LrtVm：关机、完成、停住不动、超时四种结局。时间用假的，每看一次表前进 10 秒
    $script:Clock = [DateTime]'2026-01-01'
    function Get-Date { param($Format) $script:Clock = $script:Clock.AddSeconds(3); if ($Format) { $script:Clock.ToString($Format) } else { $script:Clock } }
    $watch = { param($Power, $Moving, $Until, $Limit) Reset-World; $script:World.Power = $Power; $script:World.Moving = $Moving; $script:World.Cpu = $(if ($Moving) { 50 } else { 0 })
        & $script:RealWatch @{ Vm = 'LRT-x'; Dir = (Join-Path $script:Work 'watch'); FrameNumber = 0 } $Limit -UntilCondition $Until 6>$null }
    Say ((& $watch 'Off' $true $null 9999) -eq 'off') '虚拟机关机：off'
    Say ((& $watch 'Running' $true { $true } 9999) -eq 'done') '条件成立：done'
    Say ((& $watch 'Running' $false $null 9999) -eq 'stuck') '画面不动、处理器闲着：stuck'
    Say ((& $watch 'Running' $true $null 300) -eq 'timeout') '一直在动但太久：timeout'
    Remove-Item function:\Get-Date

    Say ((Join-LrtArguments @('a', 'b c', 'd"e', 'C:\x y\')) -eq 'a "b c" "d\"e" "C:\x y\\"') '命令行参数加引号'
    Say ($null -eq (Get-LrtField ([pscustomobject]@{ a = 1 }) 'b.c.d') -and (Get-LrtField (ConvertFrom-Json '{"a":{"b":[1,2]}}') 'a.b').Count -eq 2) '按路径取字段'
    $edition = { param($Id, $Type = 'Client') [pscustomobject]@{ EditionId = $Id; ImageIndex = 1; InstallationType = $Type } }
    Say ((Select-LrtEdition @((& $edition 'Core'), (& $edition 'Professional')) '').EditionId -eq 'Professional') '自动选专业版'
    Say ((Select-LrtEdition @((& $edition 'ServerStandard' 'Server Core'), (& $edition 'ServerStandard' 'Server')) '').InstallationType -eq 'Server') '服务器版选带桌面的'
    Say (([xml](Get-LrtAnswerFile ([pscustomobject]@{ language = 'zh-CN' }))).unattend.settings.Count -eq 2) '应答文件是正确的 XML'
    $refused = 0
    foreach ($name in 'MyVM', 'lrt-x', '') { try { Assert-LrtVmName $name } catch { $refused++ } }
    Say ($refused -eq 3) '不是测试虚拟机的一律拒绝操作'
    function Get-VHD { param($Path) [pscustomobject]@{ DiskNumber = 5; Attached = $true } }
    $refused = 0
    foreach ($disk in @(@{ Number = 0; BusType = 'NVMe'; IsBoot = $true; IsSystem = $true }, @{ Number = 5; BusType = 'SATA'; IsBoot = $false; IsSystem = $false }, @{ Number = 5; BusType = 'File Backed Virtual'; IsBoot = $true; IsSystem = $false })) {
        try { Assert-LrtVirtualDisk ([pscustomobject]$disk) 'x' } catch { $refused++ }
    }
    Assert-LrtVirtualDisk ([pscustomobject]@{ Number = 5; BusType = 'File Backed Virtual'; IsBoot = $false; IsSystem = $false }) 'x'
    Say ($refused -eq 3) '本机的真实硬盘一律拒绝操作'

    # 整个流程：两个场景，一个通过一个不通过，再看报告和退出代码
    foreach ($name in 'package') { Set-FakeFile ((Join-Path $script:Work $name) + [IO.Path]::DirectorySeparatorChar) 'LetRecovery.exe' 'x' }
    function Remove-LrtLeftover { }
    $id = 'selftest-run'
    $place = Join-Path $script:Lrt.Runs $id
    New-Item -ItemType Directory -Force -Path $place | Out-Null
    Write-LrtJson (Join-Path $place 'request.json') @{ settings = $script:Settings; ids = @('cli', 'install-wim') }
    Write-LrtJson (Join-Path $place 'status.json') @{ run_id = $id; state = 'running'; pid = 0; started = 'x'; updated = '2026-01-01T00:00:00'; scenario = ''; title = ''; step = ''; index = 0; total = 2; results = @(); directory = $place; report = '' }
    Reset-World
    $script:Fault = 'old-files-left'
    $code = Invoke-LrtRun $id 6>$null
    $report = [IO.File]::ReadAllText((Join-Path $place 'report.md'))
    $status = Read-LrtJson (Join-Path $place 'status.json')
    Say ($code -eq 1 -and $status.state -eq 'finished' -and @($status.results).Count -eq 2) "有场景没过时退出代码是 1（$code，$($status.state)）"
    Say ($report -match '通过 1，没过 1' -and $report -match '旧系统已经清除') '报告写明了哪一项没过'
    Say (([xml][IO.File]::ReadAllText((Join-Path $place 'junit.xml'))).testsuites.testsuite.Count -eq 2) 'junit.xml 格式正确'
    $script:Fault = ''
    $again = $script:Settings.Clone(); $again.OnlyFailed = $true; $again.Scenario = @(); $again.Skip = @(); $again.Tag = 'core'
    $script:LrtScenarios = New-Object Collections.ArrayList(, @($script:LrtScenarios | Where-Object { $_.Id -notlike 'extra-*' }))
    Say ((@(Select-LrtScenario $again) | ForEach-Object { $_.Id }) -join ',' -eq 'install-wim') '-OnlyFailed 只选没通过的'
}

Remove-Item -LiteralPath $script:Work -Recurse -Force -ErrorAction SilentlyContinue
[Console]::Out.WriteLine('')
if ($script:Failures) { [Console]::Out.WriteLine("有 $($script:Failures) 处不对。"); exit 1 }
[Console]::Out.WriteLine('全部正确。')
exit 0
