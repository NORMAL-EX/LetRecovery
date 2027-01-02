# LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
<#
.SYNOPSIS
    让 Cargo 看到所有改过的文件。

.DESCRIPTION
    Cargo 靠文件的修改时间判断要不要重新编译。从压缩包解压出来的文件，时间可能比上次编译还早，Cargo 就会继续用旧的
    编译结果，报出“找不到函数”这类莫名其妙的错误。这里按内容判断：和上次记录的不一样，就把修改时间改成现在。

    返回每个文件的 SHA-256（相对路径 -> 哈希），供 check.ps1 比较格式化前后的变化。
#>
[CmdletBinding()]
param(
    # 只重新记录，不改时间（格式化之后用）
    [switch]$RecordOnly
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path.TrimEnd('\')
$stateFile = Join-Path $root 'target\source-state.txt'
$skipped = '\\(target|\.git|node_modules|ui-demo|check-results|pkg|output)\\'

$known = @{}
if (Test-Path -LiteralPath $stateFile) {
    foreach ($line in [IO.File]::ReadAllLines($stateFile)) {
        $parts = $line.Split("`t", 2)
        if ($parts.Count -eq 2) { $known[$parts[1]] = $parts[0] }
    }
}

$current = @{}
$touched = 0
$now = [DateTime]::UtcNow
$sha = [Security.Cryptography.SHA256]::Create()
try {
    foreach ($file in [IO.Directory]::EnumerateFiles($root, '*', [IO.SearchOption]::AllDirectories)) {
        $relative = $file.Substring($root.Length + 1)
        if ("\$relative" -match $skipped) { continue }
        $stream = [IO.File]::Open($file, 'Open', 'Read', 'ReadWrite')
        try { $hash = [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '') } finally { $stream.Dispose() }
        $current[$relative] = $hash
        if (-not $RecordOnly -and $known[$relative] -ne $hash) {
            [IO.File]::SetLastWriteTimeUtc($file, $now)
            $touched++
        }
    }
} finally {
    $sha.Dispose()
}

New-Item -ItemType Directory -Force -Path (Split-Path -Parent $stateFile) | Out-Null
$lines = foreach ($name in ($current.Keys | Sort-Object)) { "$($current[$name])`t$name" }
[IO.File]::WriteAllLines($stateFile, [string[]]$lines)
if ($touched -gt 0) {
    Write-Host "有 $touched 个文件和上次编译时不同，会重新编译用到它们的部分。"
}
$current
