# LetRecovery (c) 2026-present LetRecovery Team (Cloud-PE Dev.). License: Apache 2.0 with additional terms, see LICENSE.
<#
.SYNOPSIS
    Builds LetRecovery-Setup-x64.exe: the Fluent installer (setup/) with the complete pkg/ tree behind it.

.DESCRIPTION
    The installer is one file: the setup program followed by a ZIP. The ZIP holds setup.json (paths,
    sizes and SHA-256 of every file) and the files below app/. setup/src/payload.rs reads it back and
    checks every file against setup.json before anything on the user's disk is replaced.

    Build the setup program first with .github/scripts/build-win7-normal.ps1.

    Works in Windows PowerShell 5.1 and PowerShell 7. Keep this file ASCII: Windows PowerShell reads
    scripts without a BOM in the system code page.

.PARAMETER SetupProgram
    The setup program without a payload. Defaults to the output of build-win7-normal.ps1.
#>
[CmdletBinding()]
param(
    [string]$SourceDirectory,
    [string]$OutputDirectory,
    [string]$SetupProgram,
    [switch]$RequireSignature
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Must match COMMENT in setup/src/payload.rs.
$PayloadComment = 'LetRecovery setup payload v1'

if ([string]::IsNullOrWhiteSpace($SourceDirectory)) {
    $SourceDirectory = Join-Path $PSScriptRoot '..\pkg'
}
if ([string]::IsNullOrWhiteSpace($OutputDirectory)) {
    $OutputDirectory = Join-Path $PSScriptRoot 'output'
}
if ([string]::IsNullOrWhiteSpace($SetupProgram)) {
    $SetupProgram = Join-Path $PSScriptRoot '..\target\x86_64-win7-windows-msvc\release\LetRecovery-Setup.exe'
}

function Resolve-ExistingFile {
    param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)][string]$Description)

    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "$Description not found: $Path"
    }
    return (Resolve-Path -LiteralPath $Path).Path
}

$setup = Resolve-ExistingFile -Path $SetupProgram -Description 'Setup program (run .github/scripts/build-win7-normal.ps1 first)'
$source = (Resolve-Path -LiteralPath $SourceDirectory).Path.TrimEnd('\')
foreach ($relativePath in @('LetRecovery.exe', 'config.json', 'README.txt', 'bin\pe\LetRecovery_PE.wim')) {
    Resolve-ExistingFile -Path (Join-Path $source $relativePath) -Description 'Required package file' | Out-Null
}
& (Join-Path $PSScriptRoot '..\.github\scripts\assert-release-tree-clean.ps1') -Root $source

$numericVersion = [System.Diagnostics.FileVersionInfo]::GetVersionInfo((Join-Path $source 'LetRecovery.exe')).FileVersion
if ([string]::IsNullOrWhiteSpace($numericVersion) -or $numericVersion -notmatch '^\d+\.\d+\.\d+\.\d+$') {
    throw "LetRecovery.exe has an invalid four-part file version: '$numericVersion'"
}

Add-Type -AssemblyName System.IO.Compression

New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$output = (Resolve-Path -LiteralPath $OutputDirectory).Path
$installer = Join-Path $output 'LetRecovery-Setup-x64.exe'
$payload = Join-Path ([IO.Path]::GetTempPath()) ('LetRecovery-payload-{0}.zip' -f [guid]::NewGuid().ToString('N'))

$files = @(Get-ChildItem -LiteralPath $source -File -Recurse -Force | Sort-Object FullName)
$list = New-Object System.Collections.Generic.List[object]
foreach ($file in $files) {
    $list.Add([ordered]@{
        path   = $file.FullName.Substring($source.Length + 1).Replace('\', '/')
        size   = $file.Length
        sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    })
}
$manifest = [ordered]@{
    schema  = 1
    version = "v$numericVersion"
    files   = $list.ToArray()
} | ConvertTo-Json -Depth 4 -Compress

Write-Host 'Building LetRecovery installer'
Write-Host "  Setup  : $setup"
Write-Host "  Source : $source ($($files.Count) files)"
Write-Host "  Version: v$numericVersion"

# Every build of the same tree gives the same bytes.
$entryTime = [DateTimeOffset]::new(2025, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
try {
    $zipStream = [IO.File]::Open($payload, [IO.FileMode]::CreateNew, [IO.FileAccess]::ReadWrite)
    try {
        $archive = New-Object System.IO.Compression.ZipArchive($zipStream, [IO.Compression.ZipArchiveMode]::Create, $true, [Text.Encoding]::UTF8)
        try {
            $entry = $archive.CreateEntry('setup.json', [IO.Compression.CompressionLevel]::Optimal)
            $entry.LastWriteTime = $entryTime
            $target = $entry.Open()
            try {
                $bytes = [Text.UTF8Encoding]::new($false).GetBytes($manifest)
                $target.Write($bytes, 0, $bytes.Length)
            } finally {
                $target.Dispose()
            }
            for ($index = 0; $index -lt $files.Count; $index++) {
                # WIM images are already compressed; deflating them again only costs time.
                $level = if ($files[$index].Extension -ieq '.wim') {
                    [IO.Compression.CompressionLevel]::NoCompression
                } else {
                    [IO.Compression.CompressionLevel]::Optimal
                }
                $entry = $archive.CreateEntry('app/' + $list[$index].path, $level)
                $entry.LastWriteTime = $entryTime
                $target = $entry.Open()
                try {
                    $reader = [IO.File]::OpenRead($files[$index].FullName)
                    try { $reader.CopyTo($target) } finally { $reader.Dispose() }
                } finally {
                    $target.Dispose()
                }
            }
        } finally {
            $archive.Dispose()
        }
        # ZipArchive.Comment needs .NET 7. The archive ends with the two-byte length of an empty
        # comment, so write the real one over it.
        $comment = [Text.Encoding]::ASCII.GetBytes($PayloadComment)
        $zipStream.Position = $zipStream.Length - 2
        $zipStream.WriteByte([byte]$comment.Length)
        $zipStream.WriteByte([byte]0)
        $zipStream.Write($comment, 0, $comment.Length)
        if ($zipStream.Length -ge 4GB) {
            throw 'The payload is 4 GB or larger, which the setup program does not support.'
        }
    } finally {
        $zipStream.Dispose()
    }

    $result = [IO.File]::Open($installer, [IO.FileMode]::Create, [IO.FileAccess]::Write)
    try {
        foreach ($part in @($setup, $payload)) {
            $reader = [IO.File]::OpenRead($part)
            try { $reader.CopyTo($result) } finally { $reader.Dispose() }
        }
    } finally {
        $result.Dispose()
    }
} finally {
    Remove-Item -LiteralPath $payload -Force -ErrorAction SilentlyContinue
}

# The installer unpacks its own payload in memory and compares every SHA-256.
$check = Start-Process -FilePath $installer -ArgumentList '--verify' -Wait -PassThru
if ($check.ExitCode -ne 0) {
    throw "The installer rejected its own payload (exit code $($check.ExitCode)). See LetRecovery-Setup-*.log in $env:SystemRoot\Temp."
}

$signature = Get-AuthenticodeSignature -LiteralPath $installer
if ($RequireSignature -and $signature.Status -ne [System.Management.Automation.SignatureStatus]::Valid) {
    throw "Installer signature is required but status is $($signature.Status)."
}
$item = Get-Item -LiteralPath $installer
$hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
Write-Host "Installer ready: $installer"
Write-Host "Size: $($item.Length) bytes"
Write-Host "SHA-256: $hash"
Write-Host "Signature: $($signature.Status)"

[pscustomobject]@{
    Path      = $installer
    Version   = "v$numericVersion"
    Size      = $item.Length
    Sha256    = $hash
    Signature = $signature.Status.ToString()
}
