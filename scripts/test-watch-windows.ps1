<#
.SYNOPSIS
Tests scripts/watch-windows.ps1: it sees a console window that opens and sees none for conhost --headless.

.DESCRIPTION
Installs nothing and changes no setting: it only starts cmd.exe and ping.exe. When this session
shows no windows at all (a non-interactive desktop), the probe cannot be proven and the test skips.
#>
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'watch-windows.ps1')
$script:failures = 0

function Check($name, [bool]$ok, $detail = '') {
    if ($ok) {
        Write-Output "ok   $name"
    } else {
        Write-Output "FAIL $name $detail"
        $script:failures++
    }
}

$ping = Join-Path $env:SystemRoot 'System32\PING.EXE'
$conhost = Join-Path $env:SystemRoot 'System32\conhost.exe'

if (-not (Test-WindowProbe)) {
    if ($env:GITHUB_ACTIONS -eq 'true') {
        Write-Output 'FAIL this runner shows no console window, so the probe cannot prove anything'
        exit 1
    }
    Write-Output 'skip this session shows no console window, so the probe cannot be proven here'
    exit 0
}

$headless = Watch-NewWindows {
    Start-Process -FilePath $conhost -ArgumentList '--headless', "`"$ping`"", '-n', '3', '127.0.0.1' -Wait
}
Check 'conhost --headless opens no window' (@($headless).Count -eq 0) ($headless | Out-String)

$visible = Watch-NewWindows {
    Start-Process -FilePath $conhost -ArgumentList "`"$ping`"", '-n', '3', '127.0.0.1' -Wait
}
Check 'conhost without --headless opens a window the probe sees' (@($visible).Count -gt 0)

$short = Watch-NewWindows {
    Start-Process -FilePath $conhost -ArgumentList "`"$ping`"", '-n', '1', '127.0.0.1' -Wait
}
Check 'a console that lives about a second is still seen' (@($short).Count -gt 0)

$inline = Watch-NewWindows { & $ping -n 2 127.0.0.1 | Out-Null }
Check 'a console program run in this console opens no window' (@($inline).Count -eq 0) ($inline | Out-String)

if ($script:failures -gt 0) {
    Write-Output "$($script:failures) failure(s)"
    exit 1
}
