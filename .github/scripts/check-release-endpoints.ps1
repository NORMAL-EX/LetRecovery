# LetRecovery (c) 2026-present LetRecovery Team (Cloud-PE Dev.). License: Apache 2.0 with additional terms, see LICENSE.
#Requires -Version 7.2
<#
.SYNOPSIS
    Checks that this machine can reach the servers a release depends on, before anything is built
    or uploaded.

.DESCRIPTION
    A release first replaces the PE image on R2 and only then tells the server its new checksum.
    When the second half fails, every user downloads an image that no longer matches the published
    checksum. The usual reason is the region filter of the 1Panel WAF in front of api.cloud-pe.cn:
    it rejects requests from abroad, and that is where GitHub's machines are.

    Sends nothing secret and changes nothing.

.PARAMETER UpdateApi
    The release callback. A GET request must be answered by the program itself (JSON with `code`),
    not by a page of the firewall.

.PARAMETER PublicBaseUrl
    The public address of the R2 bucket, for example https://r2.letrecovery.top. Leave it out when
    the release does not use it.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $UpdateApi,

    [string] $PublicBaseUrl = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Get-Answer {
    param([Parameter(Mandatory)][string] $Uri)

    $problem = ''
    for ($attempt = 1; $attempt -le 3; $attempt++) {
        try {
            return Invoke-WebRequest -Uri $Uri -TimeoutSec 30 -MaximumRedirection 5 -SkipHttpErrorCheck
        } catch {
            $problem = $_.Exception.Message
        }
        if ($attempt -lt 3) {
            Start-Sleep -Seconds 5
        }
    }
    throw "$Uri is not reachable: $problem"
}

$problems = [System.Collections.Generic.List[string]]::new()

try {
    $answer = Get-Answer -Uri $UpdateApi
    $code = $null
    try {
        $code = ($answer.Content | ConvertFrom-Json).code
    } catch {
        $code = $null
    }
    if ($null -eq $code) {
        $problems.Add("$UpdateApi answered HTTP $($answer.StatusCode) with a page that is not ours. " +
            "1Panel 的 WAF 多半按地区拦截了 GitHub 的机器：把 /GetInfo/update.php 加进 URL 白名单；还不行就对 api.cloud-pe.cn 关掉地区限制。")
    } else {
        Write-Host "OK  $UpdateApi (HTTP $($answer.StatusCode), code $code)"
    }
} catch {
    $problems.Add($_.Exception.Message)
}

$publicBase = $PublicBaseUrl.Trim().TrimEnd('/')
if (-not [string]::IsNullOrEmpty($publicBase)) {
    $url = "$publicBase/LetRecovery/announcements/index.json"
    try {
        $answer = Get-Answer -Uri $url
        if ($answer.StatusCode -eq 200) {
            Write-Host "OK  $url"
        } else {
            $problems.Add("$url answered HTTP $($answer.StatusCode), expected 200. " +
                "还没有绑定这个域名的话，按 cloudpe-api 的 部署说明.md 第 7 步做；绑好了的话，公告可能还没有发布过，先运行一次 Publish Announcements。")
        }
    } catch {
        $problems.Add($_.Exception.Message)
    }
}

if ($problems.Count -gt 0) {
    foreach ($problem in $problems) {
        Write-Host "::error::$problem"
    }
    throw 'The release servers are not ready. Nothing was built or uploaded.'
}
