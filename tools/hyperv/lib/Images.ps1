# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 准备测试要用的东西：发布包、各种格式的系统镜像、装好 Windows 的基础盘。做好的都放在 cache 里，下次直接用。

# 算一个短编号；东西换了就会重新做。小文件看内容；镜像这种大文件看位置、大小和修改时间，不用每次都读一遍
function Get-LrtFingerprint([string[]]$Parts) {
    $text = foreach ($part in $Parts) {
        if ($part -and (Test-Path -LiteralPath $part)) {
            $item = Get-Item -LiteralPath $part
            if ($item.PSIsContainer) {
                $files = @(Get-ChildItem -LiteralPath $part -Recurse -File)
                '{0}|{1}|{2}|{3}' -f $item.FullName, $files.Count, ($files | Measure-Object Length -Sum).Sum, ($files | Measure-Object LastWriteTimeUtc -Maximum).Maximum.Ticks
            } elseif ($item.Length -lt 1MB) { (Get-FileHash -LiteralPath $part -Algorithm SHA256).Hash }
            else { '{0}|{1}|{2}' -f $item.FullName, $item.Length, $item.LastWriteTimeUtc.Ticks }
        } else { "$part" }
    }
    $sha = [Security.Cryptography.SHA256]::Create()
    $hash = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes(($text -join "`n")))
    return ([BitConverter]::ToString($hash) -replace '-', '').Substring(0, 10).ToLowerInvariant()
}

# 先做成临时名字，全部完成后再改名：中途断掉不会留下半成品被当成好的
function New-LrtCacheItem([string]$Path, [scriptblock]$UntilCondition) {
    if (Test-Path -LiteralPath $Path) { return $Path }
    $partial = Join-Path (Split-Path $Path) ('partial-' + (Split-Path $Path -Leaf))
    if (Test-Path -LiteralPath $partial) { Remove-Item -LiteralPath $partial -Recurse -Force }
    # 过程里漏出来的输出不能混进返回值
    & $UntilCondition $partial | Out-Null
    Invoke-LrtRetry { Move-Item -LiteralPath $partial -Destination $Path -ErrorAction Stop }
    return $Path
}

# ───────────── 发布包 ─────────────

# 解压或复制发布包，得到一个可以直接用的文件夹。-UseLocalBuild：换上本机刚编译的主程序和 PE 程序
function Get-LrtPackage($Settings) {
    $local = @{}
    if ($Settings.UseLocalBuild) {
        $local.Desktop = Join-Path $Settings.Repository 'target\x86_64-win7-windows-msvc\release\LetRecovery.exe'
        $local.Pe = @('target\release\LetRecoveryPE.exe', 'target\x86_64-pc-windows-msvc\release\LetRecoveryPE.exe', 'pe\target\release\LetRecoveryPE.exe') |
            ForEach-Object { Join-Path $Settings.Repository $_ } | Where-Object { Test-Path -LiteralPath $_ } |
            Sort-Object { (Get-Item -LiteralPath $_).LastWriteTimeUtc } -Descending | Select-Object -First 1
        foreach ($need in 'Desktop', 'Pe') {
            if (-not $local[$need] -or -not (Test-Path -LiteralPath $local[$need])) {
                throw "找不到本机编译的$(if ($need -eq 'Pe') { ' PE 程序，先运行 cargo build -p letrecovery-pe --release --locked' } else { '主程序，先运行 .github\scripts\build-win7-normal.ps1' })"
            }
        }
    }
    $key = Get-LrtFingerprint @($Settings.Package, $local.Desktop, $local.Pe)
    return New-LrtCacheItem (Join-Path $script:Lrt.Cache "package-$key") {
        param($Partial)
        Step '准备 LetRecovery 发布包'
        $source = $Settings.Package
        $unpacked = Join-Path $script:Lrt.Temp ('unpack-' + [guid]::NewGuid().ToString('N'))
        try {
            if (Test-Path -LiteralPath $source -PathType Leaf) {
                New-Item -ItemType Directory -Force -Path $unpacked | Out-Null
                Expand-LrtArchive $source $unpacked
                $source = $unpacked
            }
            $program = Get-ChildItem -LiteralPath $source -Recurse -File -Filter 'LetRecovery.exe' | Sort-Object { $_.FullName.Length } | Select-Object -First 1
            if (-not $program) { throw "$($Settings.Package) 里没有 LetRecovery.exe" }
            Copy-Item -LiteralPath $program.DirectoryName -Destination $Partial -Recurse
        } finally { if (Test-Path -LiteralPath $unpacked) { Remove-Item -LiteralPath $unpacked -Recurse -Force } }
        $wim = Join-Path $Partial 'bin\pe\LetRecovery_PE.wim'
        if (-not (Test-Path -LiteralPath $wim)) { throw '发布包里没有 bin\pe\LetRecovery_PE.wim。要用完整的发布包（LetRecovery.7z），只有 exe 不行' }
        if ($local.Count) { Update-LrtPackage $Partial $local $Settings.Repository }
        Set-LrtAppConfig (Join-Path $Partial 'config.json') @{}
    }
}

function Expand-LrtArchive([string]$Archive, [string]$Directory) {
    $sevenZip = @("$env:ProgramFiles\7-Zip\7z.exe", "${env:ProgramFiles(x86)}\7-Zip\7z.exe") | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $sevenZip) { $sevenZip = (Get-Command 7z.exe -ErrorAction SilentlyContinue | Select-Object -First 1).Source }
    if ($sevenZip) { Invoke-LrtNative $sevenZip @('x', '-y', "-o$Directory", $Archive) | Out-Null; return }
    try { Invoke-LrtNative "$env:SystemRoot\System32\tar.exe" @('-xf', $Archive, '-C', $Directory) | Out-Null }
    catch { throw "解压 $Archive 需要 7-Zip。装好 7-Zip，或者先手动解压，把文件夹传给 -Package" }
}

# 和发布流程里的步骤相同：主程序直接替换；PE 程序、语言文件、能力声明放进 PE 镜像，再更新 config.json 里的校验值
function Update-LrtPackage([string]$Directory, [hashtable]$Local, [string]$Repository) {
    Step '换上本机编译的程序'
    Copy-Item -LiteralPath $Local.Desktop -Destination (Join-Path $Directory 'LetRecovery.exe') -Force
    $languages = Join-Path $Repository 'assets\release\lang\*.json'
    New-Item -ItemType Directory -Force -Path (Join-Path $Directory 'bin\lang') | Out-Null
    Copy-Item -Path $languages -Destination (Join-Path $Directory 'bin\lang') -Force
    $wim = Join-Path $Directory 'bin\pe\LetRecovery_PE.wim'
    (Get-Item -LiteralPath $wim).IsReadOnly = $false
    $mount = Join-Path $script:Lrt.Temp 'pe-mount'
    if (Test-Path -LiteralPath $mount) {
        # 上次中断留下的挂载
        try { Invoke-LrtNative dism.exe @('/English', '/Unmount-Image', "/MountDir:$mount", '/Discard') | Out-Null } catch { Write-Verbose "$_" }
        Remove-Item -LiteralPath $mount -Recurse -Force -ErrorAction SilentlyContinue
    }
    New-Item -ItemType Directory -Force -Path $mount | Out-Null
    Invoke-LrtNative dism.exe @('/English', '/Mount-Image', "/ImageFile:$wim", '/Index:1', "/MountDir:$mount") | Out-Null
    $save = $false
    try {
        $program = Join-Path $mount 'Program Files\LetRecoveryPE'
        Copy-Item -LiteralPath $Local.Pe -Destination (Join-Path $program 'LetRecoveryPE.exe') -Force
        New-Item -ItemType Directory -Force -Path (Join-Path $program 'lang') | Out-Null
        Copy-Item -Path $languages -Destination (Join-Path $program 'lang') -Force
        # 能力声明以发布流程里写的为准，不在这里抄第二份
        $workflow = [IO.File]::ReadAllText((Join-Path $Repository '.github\workflows\build-and-release.yml'))
        $match = [regex]::Match($workflow, '\$capabilityText = "([^"]+)"')
        if (-not $match.Success) { throw '在 build-and-release.yml 里没有找到 PE 能力声明（$capabilityText）' }
        $text = $match.Groups[1].Value.Replace('`r', "`r").Replace('`n', "`n")
        [IO.File]::WriteAllText((Join-Path $program 'handoff-capabilities.txt'), $text, [Text.Encoding]::ASCII)
        $save = $true
    } finally {
        Invoke-LrtNative dism.exe @('/English', '/Unmount-Image', "/MountDir:$mount", $(if ($save) { '/Commit' } else { '/Discard' })) | Out-Null
    }
    $configPath = Join-Path $Directory 'config.json'
    $config = Read-LrtJson $configPath
    foreach ($entry in @(Get-LrtField $config 'pe_cache.pe_list')) {
        if ($entry -and $entry.filename -eq 'LetRecovery_PE.wim') {
            foreach ($kind in 'md5', 'sha256') {
                $entry | Add-Member -Force -NotePropertyName $kind -NotePropertyValue (Get-FileHash -LiteralPath $wim -Algorithm $kind).Hash
            }
        }
    }
    Write-LrtJson $configPath $config
}

# 测试时的设置：不发送统计和错误报告，不检查更新，不弹首次运行的欢迎页
function Set-LrtAppConfig([string]$Path, [hashtable]$Values) {
    $config = if (Test-Path -LiteralPath $Path) { Read-LrtJson $Path } else { [pscustomobject]@{} }
    $all = @{ accepted_terms_version = 1000; automatic_feedback_mode = 'disabled'; update_check_enabled = $false; pe_maintenance_entry_enabled = $true; log_enabled = $true }
    foreach ($key in $Values.Keys) { $all[$key] = $Values[$key] }
    foreach ($key in $all.Keys) { $config | Add-Member -Force -NotePropertyName $key -NotePropertyValue $all[$key] }
    Write-LrtJson $Path $config
}

# ───────────── Windows 镜像 ─────────────

function Use-LrtIso([string]$Iso, [scriptblock]$DiskAction) {
    Mount-DiskImage -ImagePath $Iso -StorageType ISO -Access ReadOnly | Out-Null
    try {
        $letter = Invoke-LrtRetry {
            $found = "$((Get-DiskImage -ImagePath $Iso | Get-Volume).DriveLetter)".Trim([char]0, ' ')
            if (-not $found) { throw "$Iso 没有分到盘符" }
            $found
        }
        $file = @('install.wim', 'install.esd') | ForEach-Object { "${letter}:\sources\$_" } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        if (-not $file) { throw "$Iso 里没有 sources\install.wim 或 install.esd，不是 Windows 安装镜像" }
        & $DiskAction $file
    } finally { Dismount-DiskImage -ImagePath $Iso | Out-Null }
}

# 选哪个版本：指定了就用指定的（EditionId 或编号），否则优先专业版（要用到 BitLocker）
function Select-LrtEdition($Images, [string]$Edition) {
    if ($Edition) {
        $chosen = $Images | Where-Object { $_.EditionId -eq $Edition -or "$($_.ImageIndex)" -eq $Edition } | Select-Object -First 1
        if (-not $chosen) { throw "镜像里没有 $Edition。有这些：$(($Images | ForEach-Object { "$($_.ImageIndex)=$($_.EditionId)" }) -join '，')" }
        return $chosen
    }
    foreach ($name in 'Professional', 'Enterprise', 'Education', 'ProfessionalWorkstation', 'ServerStandard', 'ServerDatacenter', 'Ultimate', 'Core') {
        $chosen = $Images | Where-Object { $_.EditionId -eq $name -and $_.InstallationType -ne 'Server Core' } | Select-Object -First 1
        if ($chosen) { return $chosen }
    }
    return $Images[0]
}

# 从 ISO 里导出一个版本，做成 install.wim；同一个文件夹里的 image.json 记着版本信息
function Get-LrtWindowsImage([string]$Iso, [string]$Edition) {
    $key = Get-LrtFingerprint @($Iso, "edition=$Edition")
    $directory = New-LrtCacheItem (Join-Path $script:Lrt.Cache "windows-$key") {
        param($Partial)
        Step "从 $(Split-Path $Iso -Leaf) 导出系统镜像"
        New-Item -ItemType Directory -Path $Partial | Out-Null
        Use-LrtIso $Iso {
            param($File)
            $images = @(Get-WindowsImage -ImagePath $File | ForEach-Object { Get-WindowsImage -ImagePath $File -Index $_.ImageIndex })
            $chosen = Select-LrtEdition $images $Edition
            if (@('9', 'x64', 'amd64') -notcontains "$($chosen.Architecture)") { throw "只支持 64 位的 Windows 镜像：$Iso（$($chosen.Architecture)）" }
            Invoke-LrtNative dism.exe @('/English', '/Export-Image', "/SourceImageFile:$File", "/SourceIndex:$($chosen.ImageIndex)", "/DestinationImageFile:$Partial\install.wim", '/Compress:max', '/CheckIntegrity') | Out-Null
            $language = "$(@(Get-LrtField $chosen 'Languages') | Select-Object -First 1)"
            if (-not $language) { $language = 'en-US' }
            Write-LrtJson "$Partial\image.json" @{
                name = $chosen.ImageName; edition = $chosen.EditionId; version = "$($chosen.Version)"; build = ([version]"$($chosen.Version)").Build
                language = ($language -replace '\s.*$', ''); source_index = $chosen.ImageIndex; expanded_bytes = [long](Get-LrtField $chosen 'ImageSize'); iso = $Iso
            }
        }
    }
    return $directory
}

# 需要的格式：wim、esd、swm，或者 bad（中间被改坏的 wim）。返回装着镜像文件的文件夹
function Get-LrtImageFormat([string]$WindowsDirectory, [string]$Format) {
    if ($Format -eq 'wim') { return $WindowsDirectory }
    $wim = Join-Path $WindowsDirectory 'install.wim'
    return New-LrtCacheItem "$WindowsDirectory-$Format" {
        param($Partial)
        Step "制作 $Format 格式的镜像"
        New-Item -ItemType Directory -Path $Partial | Out-Null
        Copy-Item -LiteralPath (Join-Path $WindowsDirectory 'image.json') -Destination $Partial
        switch ($Format) {
            'esd' { Invoke-LrtNative dism.exe @('/English', '/Export-Image', "/SourceImageFile:$wim", '/SourceIndex:1', "/DestinationImageFile:$Partial\install.esd", '/Compress:recovery', '/CheckIntegrity') | Out-Null }
            'swm' { Invoke-LrtNative dism.exe @('/English', '/Split-Image', "/ImageFile:$wim", "/SWMFile:$Partial\install.swm", '/FileSize:1500') | Out-Null }
            'bad' {
                Copy-Item -LiteralPath $wim -Destination "$Partial\install.wim"
                $stream = New-Object IO.FileStream("$Partial\install.wim", 'Open', 'ReadWrite')
                try {
                    # 头和尾的索引保持完好，只改坏中间的数据：能读出版本信息，但校验不过
                    $junk = New-Object byte[] 65536
                    (New-Object Random 7).NextBytes($junk)
                    foreach ($part in 0.3, 0.5, 0.7) { $stream.Position = [long]($stream.Length * $part); $stream.Write($junk, 0, $junk.Length) }
                } finally { $stream.Dispose() }
            }
            default { throw "不认识的镜像格式 $Format" }
        }
    }
}

# ───────────── 随身盘：发布包和镜像 ─────────────

# 每种镜像格式一块，接在虚拟机上就是一块普通的数据盘。测试时用它的子盘，原来的不会变
function Get-LrtPayload($Settings, [string]$WindowsDirectory, [string]$Format) {
    $package = Get-LrtPackage $Settings
    $image = Get-LrtImageFormat $WindowsDirectory $Format
    $key = Get-LrtFingerprint @((Split-Path $package -Leaf), (Split-Path $image -Leaf))
    $path = New-LrtCacheItem (Join-Path $script:Lrt.Cache "payload-$key.vhdx") {
        param($Partial)
        Step "制作随身盘（发布包 + $Format 镜像）"
        New-VHD -Path $Partial -SizeBytes 100GB -Dynamic | Out-Null
        Use-LrtDisk $Partial {
            param($Disk)
            Initialize-Disk -Number $Disk.Number -PartitionStyle GPT
            $partition = New-Partition -DiskNumber $Disk.Number -UseMaximumSize -AssignDriveLetter
            $partition | Format-Volume -FileSystem NTFS -NewFileSystemLabel 'LRTPAYLOAD' -Confirm:$false | Out-Null
            $root = "$($partition.DriveLetter):\"
            Copy-Item -LiteralPath $package -Destination "${root}LetRecovery" -Recurse
            New-Item -ItemType Directory -Path "${root}images", "${root}jobs" | Out-Null
            Copy-Item -Path "$image\*" -Destination "${root}images" -Recurse
            [IO.File]::WriteAllText("${root}payload-marker.txt", 'LRT')
        }
        (Get-Item -LiteralPath $Partial).IsReadOnly = $true
    }
    return [pscustomobject]@{ Path = $path; Image = (Read-LrtJson (Join-Path $image 'image.json')); File = (Get-LrtMainImage $image) }
}

function Get-LrtMainImage([string]$Directory) {
    return @('install.wim', 'install.esd', 'install.swm') | Where-Object { Test-Path -LiteralPath (Join-Path $Directory $_) } | Select-Object -First 1
}

# ───────────── 基础盘：装好 Windows、能直接登录 ─────────────

function Get-LrtAnswerFile($Image) {
    $password = [Security.SecurityElement]::Escape((Get-LrtPassword))
    $common = 'processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS"'
    return @"
<?xml version="1.0" encoding="utf-8"?>
<unattend xmlns="urn:schemas-microsoft-com:unattend" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">
  <settings pass="specialize">
    <component name="Microsoft-Windows-Shell-Setup" $common>
      <ComputerName>LRT-TEST</ComputerName>
    </component>
    <component name="Microsoft-Windows-Deployment" $common>
      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add">
          <Order>1</Order>
          <Path>reg.exe add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE /v BypassNRO /t REG_DWORD /d 1 /f</Path>
        </RunSynchronousCommand>
      </RunSynchronous>
    </component>
  </settings>
  <settings pass="oobeSystem">
    <component name="Microsoft-Windows-International-Core" $common>
      <InputLocale>$($Image.language)</InputLocale>
      <SystemLocale>$($Image.language)</SystemLocale>
      <UILanguage>$($Image.language)</UILanguage>
      <UserLocale>$($Image.language)</UserLocale>
    </component>
    <component name="Microsoft-Windows-Shell-Setup" $common>
      <OOBE>
        <HideEULAPage>true</HideEULAPage>
        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>
        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>
        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>
        <ProtectYourPC>3</ProtectYourPC>
      </OOBE>
      <UserAccounts>
        <LocalAccounts>
          <LocalAccount wcm:action="add">
            <Name>lrtest</Name>
            <Group>Administrators</Group>
            <Password><Value>$password</Value><PlainText>true</PlainText></Password>
          </LocalAccount>
        </LocalAccounts>
      </UserAccounts>
      <AutoLogon>
        <Enabled>true</Enabled>
        <Username>lrtest</Username>
        <LogonCount>999</LogonCount>
        <Password><Value>$password</Value><PlainText>true</PlainText></Password>
      </AutoLogon>
      <FirstLogonCommands>
        <SynchronousCommand wcm:action="add">
          <Order>1</Order>
          <CommandLine>net user Administrator $password /active:yes</CommandLine>
        </SynchronousCommand>
      </FirstLogonCommands>
    </component>
  </settings>
</unattend>
"@
}

# 分区：第二代是 ESP + MSR + C:，第一代是活动分区 + C:。C: 40 GB，后面留 40 GB 没有分配，各个场景按需要再分
$script:LrtSystemGB = 40
function New-LrtSystemPartitions($Disk, [int]$Generation) {
    if ($Generation -eq 2) {
        Initialize-Disk -Number $Disk.Number -PartitionStyle GPT
        # 先当普通分区格式化，装好引导以后再改成 ESP
        $boot = New-Partition -DiskNumber $Disk.Number -Size 300MB -GptType '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -AssignDriveLetter
        $boot | Format-Volume -FileSystem FAT32 -NewFileSystemLabel 'LRTBOOT' -Confirm:$false | Out-Null
        # 有的 Windows 初始化时已经建好了保留分区
        $reserved = '{e3c9e316-0b5c-4db8-817d-f92df00215ae}'
        if (-not (Get-Partition -DiskNumber $Disk.Number | Where-Object { $_.GptType -eq $reserved })) {
            New-Partition -DiskNumber $Disk.Number -Size 16MB -GptType $reserved | Out-Null
        }
    } else {
        Initialize-Disk -Number $Disk.Number -PartitionStyle MBR
        $boot = New-Partition -DiskNumber $Disk.Number -Size 500MB -IsActive -AssignDriveLetter
        $boot | Format-Volume -FileSystem NTFS -NewFileSystemLabel 'LRTBOOT' -Confirm:$false | Out-Null
    }
    $system = New-Partition -DiskNumber $Disk.Number -Size ($script:LrtSystemGB * 1GB) -AssignDriveLetter
    $system | Format-Volume -FileSystem NTFS -NewFileSystemLabel 'LRTSYS' -Confirm:$false | Out-Null
    return @{ Boot = "$($boot.DriveLetter):"; System = "$($system.DriveLetter):"; BootNumber = $boot.PartitionNumber }
}

function Get-LrtBase($Settings, [string]$WindowsDirectory, [int]$Generation) {
    $key = Get-LrtFingerprint @((Split-Path $WindowsDirectory -Leaf), "gen=$Generation", (Join-Path $PSScriptRoot '..\guest\run-job.ps1'), 'layout=3')
    $image = Read-LrtJson (Join-Path $WindowsDirectory 'image.json')
    return New-LrtCacheItem (Join-Path $script:Lrt.Cache "base-gen$Generation-$key.vhdx") {
        param($Partial)
        Step "制作第 $Generation 代虚拟机的基础系统（$($image.name)）"
        New-VHD -Path $Partial -SizeBytes 80GB -Dynamic | Out-Null
        Use-LrtDisk $Partial {
            param($Disk)
            $letters = New-LrtSystemPartitions $Disk $Generation
            Expand-WindowsImage -ImagePath (Join-Path $WindowsDirectory 'install.wim') -Index 1 -ApplyPath "$($letters.System)\" | Out-Null
            Invoke-LrtNative "$env:SystemRoot\System32\bcdboot.exe" @("$($letters.System)\Windows", '/s', $letters.Boot, '/f', $(if ($Generation -eq 2) { 'UEFI' } else { 'BIOS' })) | Out-Null
            if ($Generation -eq 2) {
                Set-Partition -DiskNumber $Disk.Number -PartitionNumber $letters.BootNumber -GptType $script:LrtEfiType
            }
            New-Item -ItemType Directory -Force -Path "$($letters.System)\Windows\Panther", "$($letters.System)\LRT" | Out-Null
            [IO.File]::WriteAllText("$($letters.System)\Windows\Panther\unattend.xml", (Get-LrtAnswerFile $image), $script:LrtUtf8)
            Copy-Item -LiteralPath (Join-Path $PSScriptRoot '..\guest\run-job.ps1') -Destination "$($letters.System)\LRT\run-job.ps1"
        }
        $test = @{ Vm = "LRT-base-gen$Generation"; User = 'lrtest'; Dir = $script:Lrt.Temp; FrameNumber = 0 }
        try {
            New-LrtVm -Name $test.Vm -Generation $Generation -Disk @($Partial) -MemoryGB $Settings.MemoryGB -Cpu $Settings.Cpu
            Start-VM -Name $test.Vm
            Step "第一次启动基础系统（第 $Generation 代）"
            Wait-LrtGuest $test 3600 | Out-Null
            Invoke-LrtGuest $test {
                # 测试期间不要自己睡眠、更新、重启
                foreach ($setting in 'standby-timeout-ac', 'monitor-timeout-ac', 'hibernate-timeout-ac') { & powercfg.exe /change $setting 0 2>$null | Out-Null }
                $update = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU'
                New-Item -Path $update -Force | Out-Null
                Set-ItemProperty -Path $update -Name NoAutoUpdate -Value 1 -Type DWord
                # 接在 SCSI 上的数据盘，服务器版默认是脱机的
                Set-StorageSetting -NewDiskPolicy OnlineAll
                Get-ScheduledTask -TaskName 'ServerManager' -ErrorAction SilentlyContinue | Disable-ScheduledTask | Out-Null
            } | Out-Null
            # 让首次登录的后台工作做完，之后每个场景都从这个状态开始
            Start-Sleep -Seconds 60
            Stop-LrtVm $test.Vm -Graceful
        } catch {
            $shot = Join-Path $script:Lrt.Temp "base-gen$Generation-failed.png"
            if (Save-LrtScreen $test.Vm $shot) { Write-LrtLog "基础系统没有准备好，当时的画面：$shot" 'error' }
            throw
        } finally { Remove-LrtVm $test.Vm }
        (Get-Item -LiteralPath $Partial).IsReadOnly = $true
    }
}
