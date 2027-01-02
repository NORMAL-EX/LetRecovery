# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 全部测试场景。每个场景用自己的虚拟机和子盘，互不影响，可以单独跑。
#
# Tags：quick 很快能跑完，用来先确认脚本和环境正常；core 主要功能，默认跑这些；full 全部。
# Needs：缺了就跳过，并在报告里写明原因。
#   ghost  发布包里有 bin\ghost\ghost64.exe      setup  给了 -Setup（安装程序）      extra  给了 -ExtraIso
#
# 写场景的规矩：能用 Windows 自己的命令核对的，不要只信 LetRecovery 自己报告的结果；检查没过时先确认是不是脚本理解错了，
# 不要为了让它通过而删掉或放宽检查。

$script:LrtScenarios = New-Object Collections.ArrayList
function Add-LrtScenario([string]$Id, [string]$Title, [string[]]$Tags, [string[]]$Needs, [scriptblock]$Run, $Data) {
    [void]$script:LrtScenarios.Add([pscustomobject]@{ Id = $Id; Title = $Title; Tags = $Tags; Needs = @($Needs | Where-Object { $_ }); Run = $Run; Data = $Data })
}

# ───────────── 命令行与界面 ─────────────

Add-LrtScenario 'cli' '只读命令：结果和 Windows 自己的数据一致' @('quick', 'core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c+gap'
    $facts = Invoke-LrtGuest $t {
        param($Image)
        $c = Get-Partition -DriveLetter C
        [pscustomobject]@{
            Disk = [int]$c.DiskNumber; Offset = [long]$c.Offset; Size = [long]$c.Size
            Processors = [Environment]::ProcessorCount; Hash = (Get-FileHash -LiteralPath 'C:\Windows\System32\notepad.exe').Hash
            Images = @(Get-WindowsImage -ImagePath $Image).Count
        }
    } @($t.Image)

    $disks = Invoke-LrtApp $t @('inspect', 'disks')
    Confirm-LrtOk $t $disks '能列出分区' -Required
    $c = @($disks.Json.data.partitions | Where-Object { $_.partition -eq 'C:' })[0]
    Confirm-Lrt $t 'C 盘的位置和大小正确' ($c -and $c.disk_number -eq $facts.Disk -and [long]$c.offset_bytes -eq $facts.Offset -and [long]$c.length_bytes -eq $facts.Size) "$($c | ConvertTo-Json -Compress)"
    Confirm-Lrt $t 'C 盘标记为系统盘' ($c.system -eq $true -and $c.has_windows -eq $true)

    $image = Invoke-LrtApp $t @('inspect', 'image', '--path', $t.Image)
    Confirm-LrtOk $t $image '能读出镜像信息'
    $images = @(Get-LrtField $image.Json 'data.images')
    Confirm-Lrt $t '镜像的版本正确' ($images.Count -eq $facts.Images -and "$($images[0].build)" -eq "$($t.ImageInfo.build)") "$($images | ConvertTo-Json -Compress)"

    $cache = Invoke-LrtApp $t @('inspect', 'pe-cache')
    Confirm-LrtOk $t $cache '能检查安装环境'
    Confirm-Lrt $t '安装环境可用' (@(Get-LrtField $cache.Json 'data.entries' | Where-Object { $_ -and $_.status -eq 'ready' }).Count -ge 1) "$(Get-LrtField $cache.Json 'data.entries' | ConvertTo-Json -Compress)"

    $tools = Invoke-LrtApp $t @('tool', 'list')
    Confirm-LrtOk $t $tools '能列出工具'
    Confirm-Lrt $t '工具数量正常' (@(Get-LrtField $tools.Json 'data.tools').Count -ge 20) "$(@(Get-LrtField $tools.Json 'data.tools').Count) 个"

    $good = Invoke-LrtApp $t @('tool', 'file-hash', 'inspect', '--path', 'C:\Windows\System32\notepad.exe', '--expected', $facts.Hash)
    Confirm-Lrt $t '哈希校验：正确的能对上' ((Get-LrtField $good.Json 'data.matched') -eq $true)
    $wrong = Invoke-LrtApp $t @('tool', 'file-hash', 'inspect', '--path', 'C:\Windows\System32\notepad.exe', '--expected', ('0' * 64))
    Confirm-Lrt $t '哈希校验：错误的对不上' ((Get-LrtField $wrong.Json 'data.matched') -eq $false)

    $hardware = Invoke-LrtApp $t @('tool', 'hardware-inspect', 'inspect')
    Confirm-LrtOk $t $hardware '硬件检测'
    Confirm-Lrt $t '处理器线程数正确' ((Get-LrtField $hardware.Json 'data.cpu.logical_processors') -eq $facts.Processors) "$(Get-LrtField $hardware.Json 'data.cpu.logical_processors') / $($facts.Processors)"

    foreach ($line in @(
        'tool network-info inspect', 'tool software-list inspect', 'tool nvidia-driver inventory', 'tool partition-copy inventory',
        'tool batch-format inventory', 'tool storage-driver inventory', 'tool quick-partition inventory', 'tool driver-transfer inventory',
        'tool repair-boot inventory', 'tool bitlocker inventory', 'tool appx inventory --target current', 'tool reset-password inventory --target current'
    )) { Confirm-LrtOk $t (Invoke-LrtApp $t $line.Split(' ')) $line }

    $verify = Invoke-LrtApp $t @('tool', 'verify-image', 'inspect', '--path', $t.Image) -WaitSeconds 1800
    Confirm-Lrt $t '镜像校验：完好的镜像通过' ((Get-LrtField $verify.Json 'data.valid') -eq $true) "$(Get-LrtField $verify.Json 'data.message')"

    $expand = Invoke-LrtApp $t @('tool', 'expand-c', 'analyze')
    Confirm-Lrt $t '看得出 C 盘后面有空闲空间' ((Get-LrtField $expand.Json 'data.can_expand') -eq $true -and (Get-LrtField $expand.Json 'data.no_move_max_mb') -gt 70000) "$(Get-LrtField $expand.Json 'data' | ConvertTo-Json -Compress)"
}

Add-LrtScenario 'cli-errors' '写错的命令、缺少确认、没有权限时都会拒绝' @('quick', 'core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c+d'
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('inspect', 'nothing') -Name 'bad-command') '不认识的命令' 2
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('tool', 'batch-format', 'run', '--drives', $t.Letters.LRTDATA, '--file-system', 'NTFS') -Name 'no-yes') '没有加 --yes' 2
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('inspect', 'image', '--path', 'C:\nothing.wim') -Name 'no-image') '镜像不存在' 4
    $config = New-LrtInstallConfig $t @{ auto_reboot = $false; automation_shutdown_on_terminal = $false } @{}
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('install', 'run', '--config', $config) -Name 'install-no-yes') '安装没有加 --yes' 2 'confirmation_required'
    Confirm-LrtOk $t (Invoke-LrtApp $t @('install', 'run', '--config', $config, '--dry-run') -Name 'dry-run') '--dry-run 只显示计划'
    Send-LrtText $t 'C:\LRT\typo.json' '{"schema_version":1,"operation":{"type":"install","target_partition":"C:","image_path":"C:\\a.wim","fromat_partition":true}}'
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('config', 'validate', '--config', 'C:\LRT\typo.json') -Name 'typo') '配置里有写错的字段' 3
    Confirm-LrtRefused $t (Invoke-LrtApp $t @('tool', 'reset-network', 'run', '--yes') -Name 'limited' -Limited) '没有管理员权限' 2
    $alive = Invoke-LrtGuest $t { param($Drive) Test-Path "$Drive\" } @($t.Letters.LRTDATA)
    Confirm-Lrt $t '数据分区没有被动过' $alive
}

Add-LrtScenario 'gui' '界面能打开、不崩溃（截图留给人看）' @('quick', 'core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    foreach ($round in @(@('welcome', 0), @('home', 1000))) {
        $name = $round[0]
        Invoke-LrtGuest $t {
            param($App, $Terms)
            $path = "$App\config.json"
            $text = [IO.File]::ReadAllText($path) -replace '("accepted_terms_version"\s*:\s*)\d+', ('${1}' + $Terms)
            [IO.File]::WriteAllText($path, $text, (New-Object Text.UTF8Encoding($false)))
        } @($t.App, $round[1])
        $before = Get-LrtFrame $t.Vm 320 240
        Start-LrtJob $t "gui-$name" "$($t.App)\LetRecovery.exe" | Out-Null
        Start-Sleep -Seconds 40
        $running = Invoke-LrtGuest $t { @(Get-Process -Name LetRecovery -ErrorAction SilentlyContinue).Count }
        Confirm-Lrt $t "程序在运行（$name）" ($running -ge 1) "$running 个进程"
        # 从外面看不到桌面上的窗口，用画面有没有明显变化来判断窗口出来了没有
        $changed = Compare-LrtFrame $before (Get-LrtFrame $t.Vm 320 240)
        Confirm-Lrt $t "窗口显示出来了（$name）" ($changed -gt 7000) "画面变化了 $changed / 76800 个像素"
        if (Save-LrtScreen $t.Vm (Join-Path $t.Dir "gui-$name.png") 1280 960) { Add-LrtNote $t "截图 gui-$name.png，请看一眼界面是不是正常" }
        $crashes = Invoke-LrtGuest $t {
            Get-Process -Name LetRecovery -ErrorAction SilentlyContinue | Stop-Process -Force
            Start-Sleep -Seconds 3
            @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Id = 1000 } -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'LetRecovery' }).Count
        }
        Confirm-Lrt $t "没有崩溃记录（$name）" ($crashes -eq 0) "$crashes 条"
    }
}

Add-LrtScenario 'setup' '安装程序：静默安装、运行、卸载' @('quick', 'core') @('setup') {
    param($t, $s)
    Open-LrtTest $t $s
    Send-LrtFile $t $s.Setup 'C:\LRT\setup.exe'
    $install = Wait-LrtJob $t (Start-LrtJob $t 'setup' 'C:\LRT\setup.exe' @('--silent', '--dir', 'C:\Apps\LetRecovery')) 1200
    Confirm-Lrt $t '静默安装成功' ($install.ExitCode -eq 0) "退出代码 $($install.ExitCode)" -Required
    $installed = Invoke-LrtGuest $t {
        $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
        $entry = Get-ItemProperty -Path $keys -ErrorAction SilentlyContinue | Where-Object { $_.PSObject.Properties['QuietUninstallString'] -and $_.QuietUninstallString -like '*C:\Apps\LetRecovery*' } | Select-Object -First 1
        [pscustomobject]@{ Program = Test-Path 'C:\Apps\LetRecovery\LetRecovery.exe'; Pe = Test-Path 'C:\Apps\LetRecovery\bin\pe\LetRecovery_PE.wim'; Uninstall = "$(if ($entry) { $entry.QuietUninstallString })" }
    }
    Confirm-Lrt $t '文件齐全' ($installed.Program -and $installed.Pe)
    Confirm-Lrt $t '在“已安装的应用”里登记了' ([bool]$installed.Uninstall) $installed.Uninstall -Required
    $keep = $t.App
    $t.App = 'C:\Apps\LetRecovery'
    Confirm-LrtOk $t (Invoke-LrtApp $t @('inspect', 'disks') -Name 'installed-inspect') '装好的程序能运行'
    $t.App = $keep
    $parts = [regex]::Match($installed.Uninstall, '^"([^"]+)"\s*(.*)$')
    Wait-LrtJob $t (Start-LrtJob $t 'uninstall' $parts.Groups[1].Value $parts.Groups[2].Value.Split(' ')) 600 | Out-Null
    Start-Sleep -Seconds 15
    $left = Invoke-LrtGuest $t { @(Get-ChildItem 'C:\Apps\LetRecovery' -Recurse -File -ErrorAction SilentlyContinue).Count }
    Confirm-Lrt $t '卸载以后没有留下程序文件' (-not (Invoke-LrtGuest $t { Test-Path 'C:\Apps\LetRecovery\LetRecovery.exe' })) "还剩 $left 个文件"
}

# ───────────── 工具箱 ─────────────

# 在一个文件夹里放一批有代表性的文件：中文名、很深的文件夹、空文件夹、只读、隐藏、附加数据流
$script:LrtSeedFiles = {
    param($Root)
    New-Item -ItemType Directory -Force -Path $Root, "$Root\空文件夹", "$Root\深\层\目录" | Out-Null
    $random = New-Object Random 11
    foreach ($index in 1..40) {
        $bytes = New-Object byte[] (1024 * $random.Next(1, 700))
        $random.NextBytes($bytes)
        [IO.File]::WriteAllBytes("$Root\深\层\目录\文件 $index.bin", $bytes)
    }
    $deep = $Root
    foreach ($index in 1..7) { $deep = "$deep\很深的文件夹 $index-abcdef" }
    New-Item -ItemType Directory -Force -Path $deep | Out-Null
    [IO.File]::WriteAllText("$deep\尽头.txt", '到底了')
    [IO.File]::WriteAllText("$Root\只读.txt", '只读'); (Get-Item -LiteralPath "$Root\只读.txt").IsReadOnly = $true
    [IO.File]::WriteAllText("$Root\隐藏.txt", '隐藏'); (Get-Item -LiteralPath "$Root\隐藏.txt" -Force).Attributes = 'Hidden, Archive'
    Set-Content -LiteralPath "$Root\深\层\目录\文件 1.bin" -Stream 'lrt' -Value '附加数据'
}
# 文件夹里每个文件的相对路径、大小和哈希，排好序连成一段文字，两边一比就知道有没有差别
$script:LrtListFiles = {
    param($Root)
    $lines = foreach ($file in [IO.Directory]::GetFiles($Root, '*', 'AllDirectories')) {
        $stream = [IO.File]::OpenRead($file)
        try { $hash = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)) } finally { $stream.Dispose() }
        '{0}|{1}' -f $file.Substring($Root.Length), $hash
    }
    ($lines | Sort-Object) -join "`n"
}

Add-LrtScenario 'tools-disk' '一键分区、批量格式化、分区对拷' @('quick', 'core') @() {
    param($t, $s)
    Open-LrtTest $t $s -ExtraDiskGB 30
    $blank = Invoke-LrtGuest $t { [int](Get-Disk | Where-Object { $_.PartitionStyle -eq 'RAW' } | Select-Object -First 1).Number }
    foreach ($style in 'GPT', 'MBR') {
        Send-LrtText $t 'C:\LRT\layout.txt' "12.0 | R | ALPHA | NTFS | DATA`r`n* | S | BETA | NTFS | DATA`r`n"
        $run = Invoke-LrtApp $t @('tool', 'quick-partition', 'run', '--disk-number', "$blank", '--style', $style, '--layout-file', 'C:\LRT\layout.txt', '--yes') -Name "partition-$style"
        Confirm-LrtOk $t $run "一键分区（$style）" -Required
        $made = Invoke-LrtGuest $t { param($Number) [pscustomobject]@{ Style = "$((Get-Disk -Number $Number).PartitionStyle)"; Labels = "$((Get-Volume -DriveLetter R).FileSystemLabel),$((Get-Volume -DriveLetter S).FileSystemLabel)"; Size = [double](Get-Partition -DriveLetter R).Size } } @($blank)
        Confirm-Lrt $t "分区表、卷标、大小正确（$style）" ($made.Style -eq $style -and $made.Labels -eq 'ALPHA,BETA' -and [Math]::Abs($made.Size - 12GB) -lt 32MB) "$($made.Style) $($made.Labels) $(Format-LrtSize $made.Size)"
    }
    $system = Invoke-LrtGuest $t { [int](Get-Partition -DriveLetter C).DiskNumber }
    $refused = Invoke-LrtApp $t @('tool', 'quick-partition', 'run', '--disk-number', "$system", '--style', 'GPT', '--layout-file', 'C:\LRT\layout.txt', '--yes') -Name 'partition-system'
    Confirm-Lrt $t '不允许给正在运行的系统盘重新分区' ($refused.ExitCode -ne 0) "退出代码 $($refused.ExitCode)"

    foreach ($kind in 'exFAT', 'NTFS') {
        Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'batch-format', 'run', '--drives', 'R:,S:', '--file-system', $kind, '--label', 'NEW', '--yes') -Name "format-$kind") "批量格式化（$kind）"
        $kinds = Invoke-LrtGuest $t { "$((Get-Volume -DriveLetter R).FileSystem),$((Get-Volume -DriveLetter S).FileSystem),$((Get-Volume -DriveLetter S).FileSystemLabel)" }
        Confirm-Lrt $t "文件系统和卷标正确（$kind）" ($kinds -eq "$kind,$kind,NEW") $kinds
    }

    Invoke-LrtGuest $t $script:LrtSeedFiles @('R:\资料') | Out-Null
    $before = Invoke-LrtGuest $t $script:LrtListFiles @('R:\资料')
    $copy = Invoke-LrtApp $t @('tool', 'partition-copy', 'run', '--source', 'R:', '--target', 'S:', '--yes') -WaitSeconds 1800
    Confirm-LrtOk $t $copy '分区对拷'
    Confirm-Lrt $t '没有复制失败的文件' ((Get-LrtField $copy.Json 'data.failed_count') -eq 0) "$(Get-LrtField $copy.Json 'data.message')"
    $after = Invoke-LrtGuest $t { param($List) if (Test-Path 'S:\资料') { & ([scriptblock]::Create($List)) 'S:\资料' } } @("$script:LrtListFiles")
    Confirm-Lrt $t '复制过去的文件完全一样' ($before -and $before -eq $after) "源 $(@($before -split "`n").Count) 个，目标 $(@($after -split "`n").Count) 个"
}

Add-LrtScenario 'tools-system' '驱动备份、移除预装应用、清空密码、重置网络、修复引导' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    # 虚拟机里没有第三方驱动，先装一个发布包里带签名的
    $driver = Invoke-LrtGuest $t {
        param($App)
        $inf = Get-ChildItem "$App\bin\drivers\storage_controller" -Recurse -Filter *.inf -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($inf) { & pnputil.exe /add-driver $inf.FullName 2>$null | Out-Null }
        @(Get-WindowsDriver -Online -ErrorAction SilentlyContinue).Count
    } @($t.App)
    if ($driver -gt 0) {
        Invoke-LrtGuest $t { New-Item -ItemType Directory -Force -Path 'C:\LRT\drivers' | Out-Null }
        $backup = Invoke-LrtApp $t @('tool', 'driver-transfer', 'run', '--mode', 'backup', '--target', 'current', '--directory', 'C:\LRT\drivers', '--yes') -WaitSeconds 1800
        Confirm-LrtOk $t $backup '备份驱动'
        $count = Invoke-LrtGuest $t { @(Get-ChildItem 'C:\LRT\drivers' -Recurse -Filter *.inf).Count }
        Confirm-Lrt $t '备份里有驱动文件' ($count -ge 1) "$count 个 INF，系统里有 $driver 个第三方驱动"
    } else { Add-LrtNote $t '没有第三方驱动可以备份，跳过驱动备份' }

    $packages = Invoke-LrtApp $t @('tool', 'appx', 'inventory', '--target', 'current') -Name 'appx-list'
    $chosen = @(Get-LrtField $packages.Json 'data.packages' | Where-Object { $_ -and $_.package_name -match 'BingWeather|BingNews|ZuneMusic|GetHelp|SolitaireCollection|WindowsFeedbackHub|MicrosoftStickyNotes' } | Select-Object -First 1)
    if ($chosen.Count) {
        $name = $chosen[0].package_name
        $family = ($name -split '_')[0]
        Send-LrtText $t 'C:\LRT\packages.txt' $name
        Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'appx', 'run', '--target', 'current', '--packages-file', 'C:\LRT\packages.txt', '--yes') -Name 'appx-remove') "移除预装应用 $family"
        $left = Invoke-LrtGuest $t { param($Name) @(Get-AppxPackage -AllUsers -Name $Name).Count + @(Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -eq $Name }).Count } @($family)
        Confirm-Lrt $t '系统里已经没有它' ($left -eq 0) "还剩 $left 处"
    } else { Add-LrtNote $t '没有找到适合用来测试移除的预装应用' }

    Invoke-LrtGuest $t { & net.exe user forgetful 'Old-Pass-1!' /add 2>$null | Out-Null }
    Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'reset-password', 'run', '--target', 'current', '--account', 'forgetful', '--yes')) '清空账户密码'
    # 旧密码是空的才改得动，以此确认真的清空了
    $cleared = Invoke-LrtGuest $t { try { ([ADSI]'WinNT://./forgetful,user').ChangePassword('', 'New-Pass-2!'); $true } catch { "$_" } }
    Confirm-Lrt $t '密码确实是空的' ($cleared -eq $true) "$cleared"

    $network = Invoke-LrtApp $t @('tool', 'reset-network', 'run', '--yes')
    Confirm-LrtOk $t $network '重置网络'
    Confirm-Lrt $t '每一步都成功' (@(Get-LrtField $network.Json 'data.failed').Count -eq 0 -or -not (Get-LrtField $network.Json 'data.failed')) "$(Get-LrtField $network.Json 'data.failed')"
    Confirm-LrtOk $t (Invoke-LrtApp $t @('update', 'restore')) '恢复 Windows 更新'

    # 删掉启动文件（启动配置本身被系统占用着，删不掉），这样已经启动不了了，再用工具修好
    $broken = Invoke-LrtGuest $t {
        & mountvol.exe Q: /S 2>$null | Out-Null
        try {
            foreach ($file in 'Q:\EFI\Microsoft\Boot\bootmgfw.efi', 'Q:\EFI\Microsoft\Boot\bootmgr.efi', 'Q:\EFI\Boot\bootx64.efi') {
                Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue
            }
            -not (Test-Path 'Q:\EFI\Microsoft\Boot\bootmgfw.efi') -and -not (Test-Path 'Q:\EFI\Boot\bootx64.efi')
        } finally { & mountvol.exe Q: /D 2>$null | Out-Null }
    }
    Confirm-Lrt $t '（准备）启动文件已经删掉' $broken -Required
    Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'repair-boot', 'run', '--target', 'C:', '--yes')) '修复系统引导'
    Test-LrtOldSystemAlive $t
}

Add-LrtScenario 'tools-bitlocker' 'BitLocker：读取密钥、挂起、解锁、解密' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c+d12'
    $drive = $t.Letters.LRTDATA
    $key = Invoke-LrtGuest $t {
        param($Drive)
        if (-not (Get-Command Enable-BitLocker -ErrorAction SilentlyContinue)) { return $null }
        $password = ConvertTo-SecureString 'Lock-Pass-1!' -AsPlainText -Force
        Enable-BitLocker -MountPoint $Drive -EncryptionMethod Aes128 -UsedSpaceOnly -PasswordProtector -Password $password -ErrorAction Stop | Out-Null
        Add-BitLockerKeyProtector -MountPoint $Drive -RecoveryPasswordProtector | Out-Null
        while ((Get-BitLockerVolume -MountPoint $Drive).VolumeStatus -ne 'FullyEncrypted') { Start-Sleep -Seconds 3 }
        (Get-BitLockerVolume -MountPoint $Drive).KeyProtector | Where-Object { $_.KeyProtectorType -eq 'RecoveryPassword' } | Select-Object -First 1 -ExpandProperty RecoveryPassword
    } @($drive) -Once
    if (-not $key) { Skip-Lrt '这个 Windows 版本没有 BitLocker（要专业版或企业版）' }
    $read = Invoke-LrtApp $t @('tool', 'bitlocker', 'read-key', '--volume', $drive, '--show-secret') -Name 'read-key'
    Confirm-Lrt $t '读出的恢复密钥正确' ("$(Get-LrtField $read.Json 'data.recovery_key')".Trim() -eq $key)
    $hidden = Invoke-LrtApp $t @('tool', 'bitlocker', 'read-key', '--volume', $drive) -Name 'read-key-hidden'
    Confirm-Lrt $t '默认不显示密钥' (-not (Get-LrtField $hidden.Json 'data.recovery_key') -and $hidden.Out -notmatch [regex]::Escape($key))
    $state = { param($Drive) $v = Get-BitLockerVolume -MountPoint $Drive; "$($v.LockStatus),$($v.ProtectionStatus),$($v.VolumeStatus)" }
    foreach ($step in @(@('suspend', 'Unlocked,Off,FullyEncrypted'), @('resume', 'Unlocked,On,FullyEncrypted'))) {
        Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'bitlocker', 'run', '--volume', $drive, '--operation', $step[0], '--yes') -Name $step[0]) "BitLocker $($step[0])"
        $now = Invoke-LrtGuest $t $state @($drive)
        Confirm-Lrt $t "状态正确（$($step[0])）" ($now -eq $step[1]) $now
    }
    foreach ($secret in @(@('unlock-password', 'Lock-Pass-1!'), @('unlock-recovery', $key))) {
        Invoke-LrtGuest $t { param($Drive) Lock-BitLocker -MountPoint $Drive -ForceDismount | Out-Null } @($drive)
        Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'bitlocker', 'run', '--volume', $drive, '--operation', $secret[0], '--secret-stdin', '--yes') -StdIn $secret[1] -Name $secret[0]) "BitLocker $($secret[0])"
        $now = Invoke-LrtGuest $t $state @($drive)
        Confirm-Lrt $t "已经解锁（$($secret[0])）" ($now -like 'Unlocked,*') $now
    }
    Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'bitlocker', 'run', '--volume', $drive, '--operation', 'decrypt', '--yes') -WaitSeconds 1800 -Name 'decrypt') 'BitLocker decrypt'
    $plain = Wait-LrtUntil { Invoke-LrtGuest $t { param($Drive) "$((Get-BitLockerVolume -MountPoint $Drive).VolumeStatus)" } @($drive) | Where-Object { $_ -eq 'FullyDecrypted' } } 1800 10 '解密完成'
    Confirm-Lrt $t '解密完成' ($plain -eq 'FullyDecrypted')
}

# ───────────── 备份与恢复 ─────────────

function Invoke-LrtBackup($t, [hashtable]$Operation, [string]$Name, [int]$WaitSeconds = 3600) {
    $spec = @{ type = 'backup'; name = 'LRT'; description = '测试备份' }
    foreach ($key in $Operation.Keys) { $spec[$key] = $Operation[$key] }
    $path = "$($t.Jobs)\backup-$Name.json"
    Send-LrtText $t $path (ConvertTo-Json -InputObject @{ schema_version = 1; operation = $spec } -Depth 5)
    return Invoke-LrtApp $t @('backup', 'run', '--config', $path, '--yes') -WaitSeconds $WaitSeconds -Name "backup-$Name"
}

# 把备份释放到空文件夹，和原来的逐个文件比较
$script:LrtRestoreAndList = {
    param($Image, $Index, $Place, $Inside, $List)
    if (Test-Path -LiteralPath $Place) { & cmd.exe /c rd /s /q $Place 2>$null | Out-Null }
    New-Item -ItemType Directory -Path $Place | Out-Null
    $more = @{}
    if ($Image -like '*.swm') { $more.SplitImageFilePattern = ($Image -replace '\.swm$', '*.swm') }
    Expand-WindowsImage -ImagePath $Image -Index $Index -ApplyPath $Place @more | Out-Null
    & ([scriptblock]::Create($List)) "$Place\$Inside"
}

Add-LrtScenario 'backup-data' '备份数据分区：WIM、ESD、SWM，追加和替换' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    $drive = $t.Letters.LRTDATA
    $store = "$($t.Letters.LRTPAYLOAD)\bak"
    Invoke-LrtGuest $t { param($Store) New-Item -ItemType Directory -Force -Path $Store | Out-Null } @($store)
    Invoke-LrtGuest $t $script:LrtSeedFiles @("$drive\资料") | Out-Null
    $before = Invoke-LrtGuest $t $script:LrtListFiles @("$drive\资料")
    foreach ($format in 'wim', 'esd', 'swm') {
        $file = "$store\data.$format"
        $extra = if ($format -eq 'swm') { @{ swm_split_size_mb = 512 } } else { @{} }
        $run = Invoke-LrtBackup $t (@{ source_partition = $drive; save_path = $file; format = $format; execution_mode = 'direct' } + $extra) $format
        Confirm-LrtOk $t $run "备份为 $format"
        if ($run.ExitCode -ne 0) { continue }
        $after = Invoke-LrtGuest $t $script:LrtRestoreAndList @($file, 1, "$store\out", '资料', "$script:LrtListFiles")
        Confirm-Lrt $t "$format 里的文件和原来完全一样" ($before -and $before -eq $after) "原来 $(@($before -split "`n").Count) 个，备份里 $(@($after -split "`n").Count) 个"
        $verify = Invoke-LrtApp $t @('tool', 'verify-image', 'inspect', '--path', $file) -Name "verify-$format"
        Confirm-Lrt $t "$format 通过镜像校验" ((Get-LrtField $verify.Json 'data.valid') -eq $true) "$(Get-LrtField $verify.Json 'data.message')"
    }
    $file = "$store\data.wim"
    $again = Invoke-LrtBackup $t @{ source_partition = $drive; save_path = $file; format = 'wim'; execution_mode = 'direct' } 'exists'
    Confirm-Lrt $t '文件已经存在时不会覆盖' ($again.ExitCode -ne 0) "退出代码 $($again.ExitCode)"
    Invoke-LrtGuest $t { param($Drive) [IO.File]::WriteAllText("$Drive\资料\第二次.txt", '第二次') } @($drive)
    Confirm-LrtOk $t (Invoke-LrtBackup $t @{ source_partition = $drive; save_path = $file; format = 'wim'; execution_mode = 'direct'; output_policy = 'append' } 'append') '追加备份'
    $count = Invoke-LrtGuest $t { param($File) @(Get-WindowsImage -ImagePath $File).Count } @($file)
    Confirm-Lrt $t '追加以后有两份' ($count -eq 2) "$count 份"
    $first = Invoke-LrtGuest $t $script:LrtRestoreAndList @($file, 1, "$store\out", '资料', "$script:LrtListFiles")
    Confirm-Lrt $t '第一份没有变' ($before -eq $first)
    Confirm-LrtOk $t (Invoke-LrtBackup $t @{ source_partition = $drive; save_path = $file; format = 'wim'; execution_mode = 'direct'; output_policy = 'replace' } 'replace') '替换备份'
    $count = Invoke-LrtGuest $t { param($File) @(Get-WindowsImage -ImagePath $File).Count } @($file)
    Confirm-Lrt $t '替换以后只有一份' ($count -eq 1) "$count 份"
}

# 备份正在使用的系统，再用它重装，确认回到了备份时的样子
function Test-LrtSystemBackup($t, $s, [string]$Format) {
    Open-LrtTest $t $s
    $store = "$($t.Letters.LRTPAYLOAD)\bak"
    Invoke-LrtGuest $t { param($Store) New-Item -ItemType Directory -Force -Path $Store | Out-Null; [IO.File]::WriteAllText('C:\LRT\backup-time.txt', '备份之前') } @($store)
    $file = "$store\system.$Format"
    $run = Invoke-LrtBackup $t @{ source_partition = 'C:'; save_path = $file; format = $Format; execution_mode = 'auto'; auto_reboot = $true } 'system'
    Confirm-LrtOk $t $run '准备备份' -Required
    Step "重启后备份系统（$Format），完成后回到 Windows"
    $boot = $t.Boot
    $end = Watch-LrtVm $t 9000 -UntilCondition { $now = Test-LrtGuest $t; $now -and $now.Boot -ne $boot }
    Confirm-Lrt $t '备份完成并回到了 Windows' ($end -eq 'done') "$end，看 screens 里最后几张" -Required
    $t.Boot = (Wait-LrtGuest $t).Boot
    $made = Invoke-LrtGuest $t { param($Store) @(Get-ChildItem $Store -File | ForEach-Object { "$($_.Name)=$($_.Length)" }) -join '，' } @($store)
    Confirm-Lrt $t '生成了备份文件' ([bool]$made) $made -Required
    $verify = Invoke-LrtApp $t @('tool', 'verify-image', 'inspect', '--path', $file) -WaitSeconds 3600 -Name 'verify-backup'
    Confirm-Lrt $t '备份通过校验' ((Get-LrtField $verify.Json 'data.valid') -eq $true) "$(Get-LrtField $verify.Json 'data.message')"
    $entries = Invoke-LrtGuest $t { (& bcdedit.exe /enum all 2>$null) -join "`n" }
    Confirm-Lrt $t '启动项里没有留下安装环境' ($entries -notmatch 'LetRecovery')

    Step '用刚才的备份重装系统'
    Send-LrtText $t 'C:\LRT\backup-time.txt' '备份之后改过'
    $t.Image = $file
    $boot = $t.Boot
    # 备份里本来就有登录设置，不再改；装好后直接进原来的账户
    Start-LrtInstall $t @{ unattended = $false; automation_shutdown_on_terminal = $false } @{ builtin_administrator = $null } -UntilCondition {
        $now = Test-LrtGuest $t; $now -and $now.Boot -ne $boot
    } | Out-Null
    Wait-LrtGuest $t | Out-Null
    $text = Invoke-LrtGuest $t { "$(Get-Content 'C:\LRT\backup-time.txt' -Raw -Encoding UTF8)".Trim() }
    Confirm-Lrt $t '系统回到了备份时的样子' ($text -eq '备份之前') $text
}

Add-LrtScenario 'backup-system-wim' '备份正在使用的系统（WIM）并恢复' @('core') @() { param($t, $s) Test-LrtSystemBackup $t $s 'wim' }
Add-LrtScenario 'backup-system-swm' '备份正在使用的系统（SWM 分卷）并恢复' @('core') @() { param($t, $s) Test-LrtSystemBackup $t $s 'swm' }
Add-LrtScenario 'backup-system-gho' '备份正在使用的系统（Ghost）并恢复' @('core') @('ghost') { param($t, $s) Test-LrtSystemBackup $t $s 'gho' }
Add-LrtScenario 'backup-system-esd' '备份正在使用的系统（ESD）并恢复' @('full') @() { param($t, $s) Test-LrtSystemBackup $t $s 'esd' }

# ───────────── 安装 ─────────────

Add-LrtScenario 'install-wim' '重装系统：UEFI、安全启动、WIM' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    Invoke-LrtGuest $t $script:LrtSeedFiles @("$($t.Letters.LRTDATA)\资料") | Out-Null
    $before = Invoke-LrtGuest $t $script:LrtListFiles @("$($t.Letters.LRTDATA)\资料")
    Start-LrtInstall $t | Out-Null
    Test-LrtInstalled $t
    $after = Invoke-LrtGuest $t { param($List) $d = (Get-Volume -FileSystemLabel LRTDATA).DriveLetter; & ([scriptblock]::Create($List)) "${d}:\资料" } @("$script:LrtListFiles")
    Confirm-Lrt $t '数据分区的文件没有变化' ($before -and $before -eq $after)
}

Add-LrtScenario 'install-esd' '重装系统：ESD' @('core') @() { param($t, $s) Open-LrtTest $t $s -Format 'esd'; Start-LrtInstall $t | Out-Null; Test-LrtInstalled $t }
Add-LrtScenario 'install-swm' '重装系统：SWM 分卷' @('core') @() { param($t, $s) Open-LrtTest $t $s -Format 'swm'; Start-LrtInstall $t | Out-Null; Test-LrtInstalled $t }
Add-LrtScenario 'install-bios' '重装系统：传统 BIOS、MBR 分区' @('core') @() { param($t, $s) Open-LrtTest $t $s -Generation 1; Start-LrtInstall $t | Out-Null; Test-LrtInstalled $t }

Add-LrtScenario 'install-dvd' '重装系统：镜像在光驱里（挂载的 ISO）' @('full') @() {
    param($t, $s)
    Open-LrtTest $t $s -Dvd $s.WindowsIso
    $t.Image = Invoke-LrtGuest $t { Get-Volume | Where-Object { $_.DriveType -eq 'CD-ROM' -and $_.DriveLetter } | ForEach-Object { "$($_.DriveLetter):\sources\install.wim"; "$($_.DriveLetter):\sources\install.esd" } | Where-Object { Test-Path $_ } | Select-Object -First 1 }
    Start-LrtInstall $t @{ volume_index = [int]$t.ImageInfo.source_index } | Out-Null
    Test-LrtInstalled $t
}

Add-LrtScenario 'install-keep-files' '重装系统：保留个人文件' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    $names = Invoke-LrtGuest $t {
        $home1 = "C:\Users\$((Get-CimInstance Win32_ComputerSystem).UserName.Split('\')[-1])"
        foreach ($folder in 'Desktop', 'Documents', 'Downloads', 'Pictures', 'Music', 'Videos') {
            New-Item -ItemType Directory -Force -Path "$home1\$folder\子 文件夹" | Out-Null
            $name = "LRT-keep-$folder.txt"
            [IO.File]::WriteAllText("$home1\$folder\子 文件夹\$name", "keep $folder")
            $name
        }
    }
    Start-LrtInstall $t @{ format_partition = $false } @{ preserve_personal_files = $true } | Out-Null
    Test-LrtInstalled $t {
        param($Root, $Volumes)
        $found = @(Get-ChildItem -Path "${Root}Users" -Recurse -File -Force -Filter 'LRT-keep-*.txt' -ErrorAction SilentlyContinue)
        foreach ($name in $names) {
            $folder = $name -replace '^LRT-keep-|\.txt$', ''
            $match = @($found | Where-Object { $_.Name -eq $name })
            $good = $match.Count -ge 1 -and [IO.File]::ReadAllText($match[0].FullName) -eq "keep $folder"
            Confirm-Lrt $t "$folder 里的文件还在" $good $(if ($match.Count) { $match[0].FullName.Substring($Root.Length) } else { '没有找到' })
        }
        Confirm-Lrt $t '旧的程序文件清除了' (-not (Test-Path -LiteralPath "${Root}LRT\run-job.ps1"))
    }
}

Add-LrtScenario 'install-one-partition' '重装系统：电脑只有一个分区，临时缩小 C 盘' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c'
    Step '把程序和镜像搬到 C 盘，拔掉随身盘'
    Invoke-LrtGuest $t {
        param($App, $Image)
        New-Item -ItemType Directory -Force -Path 'C:\LRT\jobs', 'C:\LRT\images' | Out-Null
        Copy-Item -LiteralPath $App -Destination 'C:\LRT\LetRecovery' -Recurse
        Copy-Item -LiteralPath $Image -Destination 'C:\LRT\images'
    } @($t.App, $t.Image) | Out-Null
    Get-VMHardDiskDrive -VMName $t.Vm | Where-Object { $_.Path -eq $t.PayloadDisk } | Remove-VMHardDiskDrive
    $t.Disks = @($t.SystemDisk)
    $t.App = 'C:\LRT\LetRecovery'
    $t.Image = "C:\LRT\images\$(Split-Path $t.Image -Leaf)"
    $t.Jobs = 'C:\LRT\jobs'
    Start-LrtInstall $t | Out-Null
    $before = $t.Before
    Test-LrtInstalled $t {
        param($Root, $Volumes)
        $layout = @($Volumes | ForEach-Object { "$($_.Offset)+$($_.Size)" })
        $old = [long](($before | Select-Object -Last 1) -split '\+')[1]
        $new = ($Volumes | Where-Object { $_.Root -eq $Root }).Size
        Confirm-Lrt $t '临时分区已经删掉，C 盘恢复原来的大小' ($layout.Count -eq $before.Count -and [Math]::Abs($new - $old) -le 64MB) "分区数 $($before.Count) → $($layout.Count)，C 盘 $(Format-LrtSize $old) → $(Format-LrtSize $new)"
    }
}

Add-LrtScenario 'install-whole-disk' '全盘重装' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    $number = Invoke-LrtGuest $t { [int](Get-Partition -DriveLetter C).DiskNumber }
    Start-LrtInstall $t @{ install_mode = 'repartition_all_disks'; confirmed_disk_numbers = @($number) } | Out-Null
    Test-LrtInstalled $t {
        param($Root, $Volumes)
        Confirm-Lrt $t '原来的数据分区已经清空' (-not ($Volumes | Where-Object { $_.Label -eq 'LRTDATA' }))
    }
    $payload = Invoke-LrtGuest $t { $d = (Get-Volume -FileSystemLabel LRTPAYLOAD -ErrorAction SilentlyContinue).DriveLetter; $d -and (Test-Path "${d}:\payload-marker.txt") }
    Confirm-Lrt $t '没有选中的硬盘没有被动过' $payload
}

Add-LrtScenario 'install-dual-boot' '创建双系统' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c'
    Start-LrtInstall $t @{ install_mode = 'dual_boot'; dual_boot_size_gib = 35 } | Out-Null
    Test-LrtInstalled $t -OldSystemGone $false -SignIn $false {
        param($Root, $Volumes)
        $old = @($Volumes | Where-Object { $_.Root -and $_.Root -ne $Root -and (Test-Path -LiteralPath "$($_.Root)LRT\old-system.txt") })
        Confirm-Lrt $t '原来的系统还在' ($old.Count -eq 1)
        $new = ($Volumes | Where-Object { $_.Root -eq $Root }).Size
        Confirm-Lrt $t '新分区的大小正确' ([Math]::Abs($new - 35GB) -le 1GB) (Format-LrtSize $new)
        $boot = $Volumes | Where-Object { $_.Root -and (Test-Path -LiteralPath "$($_.Root)EFI\Microsoft\Boot\BCD") } | Select-Object -First 1
        $list = (Invoke-LrtNative "$env:SystemRoot\System32\bcdedit.exe" @('/store', "$($boot.Root)EFI\Microsoft\Boot\BCD", '/enum', 'osloader')) -join "`n"
        $loaders = [regex]::Matches($list, '(?m)winload\.efi\s*$').Count
        Confirm-Lrt $t '启动菜单里有两个系统' ($loaders -ge 2) "$loaders 个"
    }
}

Add-LrtScenario 'install-bitlocker' '重装系统：C 盘用 BitLocker 加密' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Tpm $true
    $ready = Invoke-LrtGuest $t {
        if (-not (Get-Command Enable-BitLocker -ErrorAction SilentlyContinue)) { return 'missing' }
        Enable-BitLocker -MountPoint 'C:' -EncryptionMethod XtsAes128 -UsedSpaceOnly -SkipHardwareTest -TpmProtector -ErrorAction Stop | Out-Null
        Add-BitLockerKeyProtector -MountPoint 'C:' -RecoveryPasswordProtector | Out-Null
        'started'
    } -Once
    if ($ready -eq 'missing') { Skip-Lrt '这个 Windows 版本没有 BitLocker（要专业版或企业版）' }
    Step '等 C 盘加密完成'
    Wait-LrtUntil { Invoke-LrtGuest $t { (Get-BitLockerVolume -MountPoint 'C:').VolumeStatus -eq 'FullyEncrypted' } } 5400 15 'C 盘加密完成' | Out-Null
    Start-LrtInstall $t @{} @{ disable_device_encryption = $true } | Out-Null
    Test-LrtInstalled $t
}

Add-LrtScenario 'install-options' '重装系统：高级选项全部打开' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    Send-LrtText $t 'C:\LRT\in\deploy.bat' "@echo deploy> %SystemDrive%\LRT-deploy.txt`r`n"
    Send-LrtText $t 'C:\LRT\in\login.bat' "@echo login> %SystemDrive%\LRT-login.txt`r`n"
    Send-LrtText $t 'C:\LRT\in\files\LRT-custom\hello.txt' 'hello'
    Invoke-LrtGuest $t { [IO.File]::WriteAllText('C:\LRT\in\import.reg', "Windows Registry Editor Version 5.00`r`n`r`n[HKEY_LOCAL_MACHINE\SOFTWARE\LRT]`r`n`"Imported`"=dword:0000002a`r`n", [Text.Encoding]::Unicode) }
    Start-LrtInstall $t @{} @{
        remove_shortcut_arrow = $true; restore_classic_context_menu = $true; bypass_nro = $true; disable_windows_update = $true
        disable_windows_defender = $true; disable_reserved_storage = $true; disable_uac = $true; disable_device_encryption = $true
        remove_uwp_apps = $true; volume_label = 'LRTNEW'; registry_file_path = 'C:\LRT\in\import.reg'; custom_files_path = 'C:\LRT\in\files'
        deploy_script_path = 'C:\LRT\in\deploy.bat'; first_login_script_path = 'C:\LRT\in\login.bat'
    } | Out-Null
    Test-LrtInstalled $t {
        param($Root, $Volumes)
        Confirm-Lrt $t '卷标' (($Volumes | Where-Object { $_.Root -eq $Root }).Label -eq 'LRTNEW')
        Confirm-Lrt $t '自定义文件' (Test-Path -LiteralPath "${Root}LRT-custom\hello.txt")
        Confirm-Lrt $t '部署脚本运行过' (Test-Path -LiteralPath "${Root}LRT-deploy.txt")
        Confirm-Lrt $t '首次登录脚本运行过' (Test-Path -LiteralPath "${Root}LRT-login.txt")
        Use-LrtHive $Root 'SOFTWARE' {
            param($Key)
            Confirm-Lrt $t '导入的注册表' ((Get-LrtRegistryValue "$Key\LRT" 'Imported') -eq 42)
            Confirm-Lrt $t '移除快捷方式箭头' ("$(Get-LrtRegistryValue "$Key\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons" '29')" -like '*imageres.dll,197')
            Confirm-Lrt $t '经典右键菜单' (Test-LrtRegistryKey "$Key\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32")
            Confirm-Lrt $t '关闭用户账户控制' ((Get-LrtRegistryValue "$Key\Microsoft\Windows\CurrentVersion\Policies\System" 'EnableLUA') -eq 0)
        }
        Use-LrtHive $Root 'SYSTEM' {
            param($Key)
            Confirm-Lrt $t '关闭自动设备加密' ((Get-LrtRegistryValue "$Key\ControlSet001\Control\BitLocker" 'PreventDeviceEncryption') -eq 1)
            foreach ($service in @(@('wuauserv', '禁用 Windows 更新'), @('WinDefend', '移除 Defender'))) {
                $start = Get-LrtRegistryValue "$Key\ControlSet001\Services\$($service[0])" 'Start'
                Confirm-Lrt $t $service[1] ($null -eq $start -or $start -eq 4) "$($service[0]) 的启动类型 $start"
            }
        }
    }
    $online = Invoke-LrtGuest $t {
        [pscustomobject]@{
            Reserved = "$(try { (Get-WindowsReservedStorageState -ErrorAction Stop).ReservedStorageState } catch { '读不到' })"
            Apps = @(Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -match 'BingWeather|BingNews|SolitaireCollection|ZuneMusic' }).Count
        }
    }
    Confirm-Lrt $t '预装应用已经移除' ($online.Apps -eq 0) "还剩 $($online.Apps) 个"
    Confirm-Lrt $t '保留存储已经关闭' ($online.Reserved -ne 'Enabled') $online.Reserved
}

Add-LrtScenario 'install-local-user' '重装系统：普通本地账户，中文用户名' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    Start-LrtInstall $t @{} @{ builtin_administrator = $null; username = '小明' } | Out-Null
    # 这个账户没有密码，不能从外面登录，只离线检查
    Test-LrtInstalled $t -SignIn $false {
        param($Root, $Volumes)
        $users = @(Get-ChildItem -LiteralPath "${Root}Users" -Directory -Force | Where-Object { $_.Name -notin 'All Users', 'Default', 'Default User', 'Public' } | ForEach-Object { $_.Name })
        Confirm-Lrt $t '用户文件夹正确' ($users -contains '小明') ($users -join '，')
    }
}

Add-LrtScenario 'install-other-partition' '不重启，直接装到另一个分区' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    $drive = $t.Letters.LRTDATA
    $config = New-LrtInstallConfig $t @{ target_partition = $drive; auto_reboot = $false; automation_shutdown_on_terminal = $false } @{}
    Step "直接装到 $drive"
    $run = Invoke-LrtApp $t @('install', 'run', '--config', $config, '--yes') -WaitSeconds 7200
    Confirm-LrtOk $t $run '安装完成' -Required
    Confirm-Lrt $t '没有经过重启' ((Get-LrtField $run.Json 'data.result.outcome') -eq 'direct_install_completed') "$(Get-LrtField $run.Json 'data.result.outcome')"
    $build = Invoke-LrtGuest $t { param($Drive) (Get-Item "$Drive\Windows\System32\ntoskrnl.exe").VersionInfo.ProductBuildPart } @($drive)
    Confirm-Lrt $t '版本和镜像一致' ($build -eq $t.ImageInfo.build) "$build"
    $entries = Invoke-LrtGuest $t { (& bcdedit.exe /enum osloader 2>$null) -join "`n" }
    Confirm-Lrt $t '添加了启动项' ([regex]::Matches($entries, '(?m)winload\.efi\s*$').Count -ge 2) "$([regex]::Matches($entries, '(?m)winload\.efi\s*$').Count) 个"
}

# ───────────── 硬盘信息不可信（解码软件） ─────────────

function Test-LrtOddDisk($t, $s, [hashtable]$Environment, [hashtable]$Config, [bool]$ExpectWarning) {
    Open-LrtTest $t $s -Config $Config
    $t.Environment = $Environment
    $result = Start-LrtInstall $t
    if ($ExpectWarning) {
        $warning = @(Get-LrtField $result 'Plan.warnings' | Where-Object { $_ -and $_.code -eq 'storage_size_conflict' })
        Confirm-Lrt $t '发现了硬盘信息互相矛盾' ($warning.Count -eq 1) "$(@(Get-LrtField $result 'Plan.warnings') | ConvertTo-Json -Compress)"
    }
    $before = $t.Before
    Test-LrtInstalled $t {
        param($Root, $Volumes)
        $after = @($Volumes | ForEach-Object { "$($_.Offset)+$($_.Size)" })
        Confirm-Lrt $t '没有改动分区表' (($after -join ' ') -eq ($before -join ' ')) "之前 $($before -join ' ')，之后 $($after -join ' ')"
    }
}
Add-LrtScenario 'install-fake-size' '重装系统：硬盘报告假的容量（模拟解码软件）' @('core') @() { param($t, $s) Test-LrtOddDisk $t $s @{ LETRECOVERY_SIMULATE_SPOOFED_STORAGE = '1' } @{} $true }
Add-LrtScenario 'install-hidden-disk' '重装系统：硬盘拒绝查询（模拟解码软件）' @('core') @() { param($t, $s) Test-LrtOddDisk $t $s @{ LETRECOVERY_SIMULATE_RESTRICTED_STORAGE = '1' } @{} $false }
Add-LrtScenario 'install-no-shrink' '重装系统：设置为不改动分区' @('full') @() { param($t, $s) Test-LrtOddDisk $t $s @{} @{ scattered_staging_enabled = $true } $false }

# ───────────── 应当失败，而且不能伤到原来的系统 ─────────────

function Test-LrtRefusedInstall($t, [hashtable]$Options, [string]$Name, [string]$Expect) {
    $config = New-LrtInstallConfig $t (@{ auto_reboot = $false; automation_shutdown_on_terminal = $false } + $Options) @{}
    $run = Invoke-LrtApp $t @('install', 'run', '--config', $config, '--yes') -WaitSeconds 3600 -Name $Name
    $message = "$(Get-LrtField $run.Json 'error.message')"
    Confirm-Lrt $t '在动手之前就停止了' ($run.ExitCode -ne 0) "退出代码 $($run.ExitCode)：$message"
    if ($Expect) { Confirm-Lrt $t '说明了原因' ($message -match $Expect) $message }
}

Add-LrtScenario 'refuse-bad-image' '镜像损坏：停止安装，原系统不受影响' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Format 'bad'
    $verify = Invoke-LrtApp $t @('tool', 'verify-image', 'inspect', '--path', $t.Image) -WaitSeconds 1800
    Confirm-Lrt $t '镜像校验能发现损坏' ((Get-LrtField $verify.Json 'data.valid') -ne $true) "$(Get-LrtField $verify.Json 'data.message')"
    Test-LrtRefusedInstall $t @{} 'install-bad'
    Test-LrtOldSystemAlive $t
}

Add-LrtScenario 'refuse-small-partition' '目标分区太小：不格式化，文件还在' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s -Layout 'c+d12'
    $drive = $t.Letters.LRTDATA
    Send-LrtText $t "$drive\重要文件.txt" '不能丢'
    Test-LrtRefusedInstall $t @{ target_partition = $drive } 'install-small' 'target_too_small|GB'
    $text = Invoke-LrtGuest $t { param($Drive) "$(Get-Content "$Drive\重要文件.txt" -Raw -Encoding UTF8 -ErrorAction SilentlyContinue)".Trim() } @($drive)
    Confirm-Lrt $t '分区里的文件还在' ($text -eq '不能丢') $text
}

Add-LrtScenario 'refuse-no-space' '哪里都放不下安装文件：停止安装，原系统不受影响' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    Invoke-LrtGuest $t {
        param($Drives)
        foreach ($drive in $Drives) {
            $free = (Get-Volume -DriveLetter $drive.Substring(0, 1)).SizeRemaining
            & fsutil.exe file createnew "$drive\fill.bin" ([long]($free - 1GB)) 2>$null | Out-Null
        }
    } @(, @('C:', $t.Letters.LRTDATA, $t.Letters.LRTPAYLOAD)) | Out-Null
    Test-LrtRefusedInstall $t @{} 'install-full'
    Test-LrtOldSystemAlive $t
}

# ───────────── 扩大 C 盘与安装环境 ─────────────

function Test-LrtExpand($t, $s, [string]$Layout, [bool]$Move) {
    Open-LrtTest $t $s -Layout $Layout
    Invoke-LrtGuest $t $script:LrtSeedFiles @('C:\资料') | Out-Null
    $before = Invoke-LrtGuest $t $script:LrtListFiles @('C:\资料')
    if ($Move) {
        Invoke-LrtGuest $t $script:LrtSeedFiles @("$($t.Letters.LRTDATA)\资料") | Out-Null
    }
    $analysis = (Invoke-LrtApp $t @('tool', 'expand-c', 'analyze')).Json.data
    $target = if ($Move) { [long][Math]::Min($analysis.max_size_mb, $analysis.no_move_max_mb + 8192) } else { [long][Math]::Min($analysis.no_move_max_mb, $analysis.current_size_mb + 10240) }
    $line = @('--target-size-mb', "$target")
    if ($Move) {
        Confirm-LrtRefused $t (Invoke-LrtApp $t (@('tool', 'expand-c', 'plan') + $line) -Name 'expand-without-move') '没有加 --allow-move 时不会移动分区' 4
        $line += '--allow-move'
    }
    $run = Invoke-LrtApp $t (@('tool', 'expand-c', 'run') + $line + '--yes') -WaitSeconds 3600 -Name 'expand-run'
    Confirm-LrtOk $t $run '准备扩容' -Required
    Step '重启后扩容，完成后回到 Windows'
    $boot = $t.Boot
    $end = Watch-LrtVm $t 7200 -UntilCondition { $now = Test-LrtGuest $t; $now -and $now.Boot -ne $boot }
    Confirm-Lrt $t '扩容完成并回到了 Windows' ($end -eq 'done') "$end，看 screens 里最后几张" -Required
    Wait-LrtGuest $t | Out-Null
    $size = Invoke-LrtGuest $t { [long](Get-Partition -DriveLetter C).Size / 1MB }
    Confirm-Lrt $t 'C 盘变成了指定的大小' ([Math]::Abs($size - $target) -le 8) "目标 $target MB，现在 $([long]$size) MB"
    $after = Invoke-LrtGuest $t $script:LrtListFiles @('C:\资料')
    Confirm-Lrt $t 'C 盘的文件没有变化' ($before -and $before -eq $after)
    if ($Move) {
        $moved = Invoke-LrtGuest $t { param($List) $d = (Get-Volume -FileSystemLabel LRTDATA -ErrorAction SilentlyContinue).DriveLetter; if ($d) { & ([scriptblock]::Create($List)) "${d}:\资料" } } @("$script:LrtListFiles")
        Confirm-Lrt $t '移动过的分区里，文件没有变化' ($before -eq $moved)
    }
    $check = Invoke-LrtGuest $t { foreach ($v in Get-Volume | Where-Object { $_.DriveLetter -and $_.FileSystem -eq 'NTFS' -and $_.FileSystemLabel -in 'LRTSYS', 'LRTDATA' }) { "$($v.DriveLetter)=$(Repair-Volume -DriveLetter $v.DriveLetter -Scan)" } }
    Confirm-Lrt $t '文件系统检查没有问题' (@($check | Where-Object { $_ -notlike '*=NoErrorsFound' }).Count -eq 0) ($check -join '，')
}
Add-LrtScenario 'expand' '扩大 C 盘：后面有空闲空间' @('core') @() { param($t, $s) Test-LrtExpand $t $s 'c+gap' $false }
Add-LrtScenario 'expand-move' '扩大 C 盘：移动后面的分区' @('core') @() { param($t, $s) Test-LrtExpand $t $s 'c+d12' $true }

Add-LrtScenario 'pe-desktop' '进入安装环境的桌面，再回到 Windows' @('core') @() {
    param($t, $s)
    Open-LrtTest $t $s
    Confirm-LrtOk $t (Invoke-LrtApp $t @('tool', 'pe-maintenance', 'run', '--yes') -WaitSeconds 1800) '准备进入安装环境' -Required
    Step '等安装环境启动'
    $end = Watch-LrtVm $t 1500 -IdleSeconds 180
    Confirm-Lrt $t '安装环境一直在运行' ($end -in 'stuck', 'timeout') $end
    $frame = Get-LrtFrame $t.Vm 160 120
    Confirm-Lrt $t '屏幕上有画面' ((Measure-LrtFrame $frame) -gt 0.05) ('{0:P0} 不是黑色' -f (Measure-LrtFrame $frame))
    Confirm-Lrt $t '现在不是原来的 Windows' ($null -eq (Test-LrtGuest $t))
    if (Save-LrtScreen $t.Vm (Join-Path $t.Dir 'pe-desktop.png') 1280 960) { Add-LrtNote $t '截图 pe-desktop.png，请看一眼安装环境的桌面是不是正常' }
    Stop-LrtVm $t.Vm
    Test-LrtOldSystemAlive $t
}

# ───────────── 其他系统（-ExtraIso） ─────────────

function Add-LrtExtraScenarios($Settings) {
    $index = 0
    foreach ($iso in @($Settings.ExtraIso | Where-Object { $_ })) {
        $index++
        Add-LrtScenario "extra-$index" "重装系统：$(Split-Path $iso -Leaf)" @('core', 'extra') @() {
            param($t, $s, $Iso)
            $windows = Get-LrtWindowsImage $Iso ''
            $info = Read-LrtJson (Join-Path $windows 'image.json')
            Add-LrtNote $t "镜像：$($info.name)（$($info.version)）"
            # Windows 7 只能在第一代虚拟机里启动；太旧的系统也不能从外面登录，只离线检查
            Open-LrtTest $t $s -Windows $windows -Generation $(if ($info.build -lt 9200) { 1 } else { 2 })
            Start-LrtInstall $t | Out-Null
            Test-LrtInstalled $t -SignIn ($info.build -ge 10240)
        } $iso
    }
}
