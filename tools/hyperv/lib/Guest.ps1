# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 和虚拟机里的 Windows 打交道：PowerShell Direct（不需要网络），在登录的桌面上运行 LetRecovery。

# 测试用的账户。密码随机生成，只存在工作目录里
function Get-LrtPassword {
    $path = Join-Path $script:Lrt.Cache 'credential.json'
    if (-not (Test-Path -LiteralPath $path)) {
        $random = New-Object byte[] 12
        [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($random)
        Write-LrtJson $path @{ password = 'Lr1!' + ([BitConverter]::ToString($random) -replace '-', '') }
    }
    return (Read-LrtJson $path).password
}

function Get-LrtCredential([string]$User = 'Administrator') {
    $secure = New-Object Security.SecureString
    foreach ($character in (Get-LrtPassword).ToCharArray()) { $secure.AppendChar($character) }
    return New-Object Management.Automation.PSCredential($User, $secure)
}

# 在虚拟机里执行一段脚本。只用于可以重复执行的操作；不能重复的加 -Once。
# 脚本里调用 .exe 时要加 2>$null：远程执行时，它往错误输出写的任何一行都会被当成失败
function Invoke-LrtGuest {
    param($Test, [scriptblock]$GuestScript, [object[]]$GuestArguments = @(), [switch]$Once)
    $times = if ($Once) { 1 } else { 4 }
    for ($guestTry = 1; ; $guestTry++) {
        try {
            return Invoke-Command -VMName $Test.Vm -Credential (Get-LrtCredential) -ScriptBlock $GuestScript -ArgumentList $GuestArguments -ErrorAction Stop
        } catch {
            if ($guestTry -ge $times) { throw }
            Start-Sleep -Seconds 5
        }
    }
}

# 虚拟机里的 Windows 是不是已经进了桌面，没有就返回 $null。
# Boot 是这次开机的编号：记在一个关机就消失的注册表键里，所以同一次开机不变，重启以后一定不同。
# 不能用开机时间来判断有没有重启过，虚拟机和主机校准时钟时，它会跟着变几秒
function Test-LrtGuest($Test) {
    try {
        $state = Invoke-Command -VMName $Test.Vm -Credential (Get-LrtCredential) -ErrorAction Stop -ScriptBlock {
            $mark = [Microsoft.Win32.Registry]::LocalMachine.CreateSubKey('SOFTWARE\LRT-Boot', [Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree, [Microsoft.Win32.RegistryOptions]::Volatile)
            $boot = "$($mark.GetValue('Id', ''))"
            if (-not $boot) { $boot = [guid]::NewGuid().ToString('N'); $mark.SetValue('Id', $boot) }
            $mark.Dispose()
            [pscustomobject]@{
                Boot = $boot
                Desktop = [bool](Get-Process -Name explorer -ErrorAction SilentlyContinue)
                User = "$((Get-CimInstance Win32_ComputerSystem).UserName)"
            }
        }
        if ($state.Desktop -and $state.User) { return $state }
    } catch { Write-Verbose "$_" }
    return $null
}

# 等 Windows 进桌面。-After：上一次开机的编号，必须已经重新启动过
function Wait-LrtGuest {
    param($Test, [int]$WaitSeconds = 1500, [string]$After)
    $ready = Wait-LrtUntil {
        if ((Get-VM -Name $Test.Vm).State -eq 'Off') { throw '等 Windows 启动时，虚拟机关机了' }
        $state = Test-LrtGuest $Test
        if ($state -and (-not $After -or $state.Boot -ne $After)) { $state }
    } $WaitSeconds 10 "$($Test.Vm) 的 Windows 进入桌面"
    $Test.User = ($ready.User -split '\\')[-1]
    return $ready
}

function Send-LrtFile($Test, [string]$Source, [string]$Destination) {
    $session = New-PSSession -VMName $Test.Vm -Credential (Get-LrtCredential) -ErrorAction Stop
    try { Copy-Item -ToSession $session -Path $Source -Destination $Destination -Recurse -Force -ErrorAction Stop }
    finally { Remove-PSSession $session }
}

# 把一段文字写成虚拟机里的文件（UTF-8）
function Send-LrtText($Test, [string]$Path, [string]$Text) {
    Invoke-LrtGuest $Test {
        param($Path, $Text)
        New-Item -ItemType Directory -Force -Path (Split-Path $Path) | Out-Null
        [IO.File]::WriteAllText($Path, $Text, (New-Object Text.UTF8Encoding($false)))
    } @($Path, $Text)
}

# 命令行参数：有空格或引号的加引号
function Join-LrtArguments([string[]]$Values) {
    return (@($Values | ForEach-Object {
        if ($_ -eq '' -or $_ -match '[\s"]') { '"' + ($_ -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"' } else { $_ }
    }) -join ' ')
}

# 在登录的桌面上启动一个程序，不等它结束。-Limited：不用管理员权限
function Start-LrtJob {
    param(
        $Test, [string]$Name, [string]$File, [string[]]$Arguments = @(), [hashtable]$Environment = @{},
        [string]$StdIn = '', [switch]$Limited
    )
    $Test.JobNumber++
    $directory = '{0}\{1:00}-{2}' -f $Test.Jobs, $Test.JobNumber, $Name
    $spec = @{
        file = $File; arguments = (Join-LrtArguments $Arguments); directory = (Split-Path $File); stdin = $StdIn
        environment = @($Environment.Keys | ForEach-Object { @{ name = $_; value = "$($Environment[$_])" } })
    }
    Invoke-LrtGuest $Test {
        param($Directory, $Json, $User, $Limited)
        New-Item -ItemType Directory -Force -Path $Directory | Out-Null
        [IO.File]::WriteAllText("$Directory\job.json", $Json, (New-Object Text.UTF8Encoding($false)))
        $run = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File C:\LRT\run-job.ps1 -Job `"$Directory`""
        $level = if ($Limited) { 'Limited' } else { 'Highest' }
        $who = New-ScheduledTaskPrincipal -UserId $User -LogonType Interactive -RunLevel $level
        $rules = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)
        $task = 'LRT-' + (Split-Path $Directory -Leaf)
        Register-ScheduledTask -TaskName $task -Action $run -Principal $who -Settings $rules -Force | Out-Null
        Start-ScheduledTask -TaskName $task
    } @($directory, (ConvertTo-Json -InputObject $spec -Depth 5), $Test.User, [bool]$Limited)
    return $directory
}

function Read-LrtJob($Test, [string]$Directory) {
    return Invoke-LrtGuest $Test {
        param($Directory)
        $read = { param($Name) if (Test-Path -LiteralPath "$Directory\$Name") {
            $stream = New-Object IO.FileStream("$Directory\$Name", 'Open', 'Read', 'ReadWrite')
            try { (New-Object IO.StreamReader($stream, [Text.Encoding]::UTF8)).ReadToEnd() } finally { $stream.Dispose() }
        } }
        [pscustomobject]@{ Exit = "$(& $read 'exit.json')"; Out = "$(& $read 'stdout.txt')"; Err = "$(& $read 'stderr.txt')" }
    } @($Directory)
}

# 等程序结束，返回退出代码和 LetRecovery 输出的 JSON
function Wait-LrtJob($Test, [string]$Directory, [int]$WaitSeconds) {
    $raw = Wait-LrtUntil {
        $now = Read-LrtJob $Test $Directory
        if ($now.Exit) { $now }
    } $WaitSeconds 3 "$(Split-Path $Directory -Leaf) 运行结束"
    $exit = $raw.Exit | ConvertFrom-Json
    if ($exit.problem) { throw "$(Split-Path $Directory -Leaf) 没有启动成功：$($exit.problem)" }
    $json = $null
    try { if ($raw.Out.Trim()) { $json = $raw.Out | ConvertFrom-Json } } catch { Write-LrtLog "输出不是 JSON：$_" 'warn' }
    $copy = Join-Path $Test.Dir 'jobs'
    New-Item -ItemType Directory -Force -Path $copy | Out-Null
    $leaf = Split-Path $Directory -Leaf
    Write-LrtFile (Join-Path $copy "$leaf.out.txt") $raw.Out
    Write-LrtFile (Join-Path $copy "$leaf.err.txt") $raw.Err
    return [pscustomobject]@{ Name = $leaf; ExitCode = $exit.exit_code; Json = $json; Out = $raw.Out; Err = $raw.Err }
}

# 运行 LetRecovery 的命令并等它结束
function Invoke-LrtApp {
    param($Test, [string[]]$Arguments, [int]$WaitSeconds = 900, [hashtable]$Environment = @{}, [string]$StdIn = '', [switch]$Limited, [string]$Name)
    if (-not $Name) { $Name = (@($Arguments | Where-Object { $_ -notlike '-*' -and $_ -notmatch '[\\:]' } | Select-Object -First 3) -join '-') }
    $merged = @{}
    foreach ($source in @($Test.Environment, $Environment)) { foreach ($key in @($source.Keys)) { $merged[$key] = $source[$key] } }
    $job = Start-LrtJob $Test $Name "$($Test.App)\LetRecovery.exe" $Arguments $merged $StdIn -Limited:$Limited
    return Wait-LrtJob $Test $job $WaitSeconds
}

# 命令应当成功：退出代码 0，并且 ok 为 true
function Confirm-LrtOk {
    param($Test, $Result, [string]$Name, [switch]$Required)
    $error1 = Get-LrtField $Result.Json 'error'
    $detail = "退出代码 $($Result.ExitCode)" + $(if ($error1) { "，$($error1.code)：$($error1.message)" })
    Confirm-Lrt $Test $Name ($Result.ExitCode -eq 0 -and (Get-LrtField $Result.Json 'ok') -eq $true) $detail -Required:$Required
}

# 命令应当被拒绝：指定的退出代码，可以再要求错误代号
function Confirm-LrtRefused {
    param($Test, $Result, [string]$Name, [int]$ExitCode, [string]$Code)
    $actual = Get-LrtField $Result.Json 'error.code'
    Confirm-Lrt $Test $Name ($Result.ExitCode -eq $ExitCode -and (-not $Code -or $actual -eq $Code)) "退出代码 $($Result.ExitCode)，$actual"
}
