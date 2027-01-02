# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
# 在测试虚拟机里运行一个程序：按 job.json 启动，标准输出、标准错误原样写进文件，结束后写 exit.json。
# 由计划任务启动，不依赖和主机之间的连接；连接断了、电脑要重启，结果都还在。
param([Parameter(Mandatory = $true)][string]$Job)
$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$started = Get-Date
$code = $null
$problem = $null
# LetRecovery 是窗口程序，会去借父进程的控制台；借到以后，输出可能写到控制台里，而不是下面的文件。先把控制台放掉
if ($env:OS -eq 'Windows_NT') {
    $console = Add-Type -PassThru -Namespace Lrt -Name Native -MemberDefinition '[DllImport("kernel32.dll")] public static extern bool FreeConsole();'
    [void]$console::FreeConsole()
}
try {
    $spec = [IO.File]::ReadAllText((Join-Path $Job 'job.json'), $utf8) | ConvertFrom-Json
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = $spec.file
    $info.Arguments = $spec.arguments
    $info.WorkingDirectory = $spec.directory
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.RedirectStandardInput = $true
    foreach ($item in @($spec.environment)) {
        if ($item) { $info.EnvironmentVariables[$item.name] = $item.value }
    }
    $process = [System.Diagnostics.Process]::Start($info)
    # 边运行边写，中途也能看到进度
    $out = New-Object System.IO.FileStream((Join-Path $Job 'stdout.txt'), 'Create', 'Write', 'ReadWrite', 1)
    $err = New-Object System.IO.FileStream((Join-Path $Job 'stderr.txt'), 'Create', 'Write', 'ReadWrite', 1)
    $copyOut = $process.StandardOutput.BaseStream.CopyToAsync($out, 4096)
    $copyErr = $process.StandardError.BaseStream.CopyToAsync($err, 4096)
    if ($spec.stdin) { $process.StandardInput.WriteLine($spec.stdin) }
    $process.StandardInput.Close()
    $process.WaitForExit()
    # 它启动的别的程序可能还占着输出，不无限等下去
    [void][System.Threading.Tasks.Task]::WaitAll(@($copyOut, $copyErr), 15000)
    $code = $process.ExitCode
    $out.Dispose()
    $err.Dispose()
} catch { $problem = "$_" }
$result = @{ exit_code = $code; problem = $problem; started = $started.ToString('o'); finished = (Get-Date).ToString('o') }
$temporary = Join-Path $Job 'exit.tmp'
[IO.File]::WriteAllText($temporary, (ConvertTo-Json -InputObject $result), $utf8)
Move-Item -LiteralPath $temporary -Destination (Join-Path $Job 'exit.json') -Force
