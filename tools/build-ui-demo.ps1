# LetRecovery (c) 2026-present LetRecovery Team (Cloud-PE Dev.). License: Apache 2.0 with additional terms, see LICENSE.
<#
.SYNOPSIS
    Builds the UI demo: the real interface with sample data. It never touches disks, partitions or the registry.

.DESCRIPTION
    Output: ui-demo\LetRecovery-UI-Demo.zip with LetRecovery-Demo.exe (main program),
    LetRecovery-Setup-Demo.exe (installer) and the language files.
    Needs Rust 1.88 and the Visual Studio Build Tools, or the MinGW target with -Target.
    Keep this file ASCII: Windows PowerShell reads scripts without a BOM in the system code page.
#>
[CmdletBinding()]
param(
    [string]$Target = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$targetArguments = if ([string]::IsNullOrWhiteSpace($Target)) { @() } else { @('--target', $Target) }
$built = if ([string]::IsNullOrWhiteSpace($Target)) {
    Join-Path $root 'target\ui-demo'
} else {
    Join-Path $root "target\$Target\ui-demo"
}

Push-Location $root
try {
    # Files unpacked from an archive can look older than the last build; Cargo would then reuse stale crates.
    $null = & (Join-Path $PSScriptRoot 'refresh-sources.ps1')
    foreach ($package in @('LetRecovery', 'letrecovery-setup')) {
        & cargo build -p $package --features ui-demo --profile ui-demo --locked @targetArguments
        if ($LASTEXITCODE -ne 0) {
            throw "Building the UI demo of $package failed with exit code $LASTEXITCODE"
        }
    }

    $output = Join-Path $root 'ui-demo'
    $folder = Join-Path $output 'LetRecovery-UI-Demo'
    if (Test-Path -LiteralPath $output) {
        Remove-Item -LiteralPath $output -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path (Join-Path $folder 'bin\lang') | Out-Null
    Copy-Item -LiteralPath (Join-Path $built 'LetRecovery.exe') -Destination (Join-Path $folder 'LetRecovery-Demo.exe')
    Copy-Item -LiteralPath (Join-Path $built 'LetRecovery-Setup.exe') -Destination (Join-Path $folder 'LetRecovery-Setup-Demo.exe')
    Copy-Item -Path (Join-Path $root 'assets\release\lang\*.json') -Destination (Join-Path $folder 'bin\lang')
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination $folder

    $archive = Join-Path $output 'LetRecovery-UI-Demo.zip'
    Compress-Archive -Path $folder -DestinationPath $archive
    Write-Host "UI demo ready: $archive"
    Get-FileHash -LiteralPath $archive -Algorithm SHA256 | Select-Object -ExpandProperty Hash | Write-Host
} finally {
    Pop-Location
}
