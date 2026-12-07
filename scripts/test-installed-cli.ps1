<#
.SYNOPSIS
Proves that the scheduled agsync check and the shell hook run an agsync.exe without opening a window.

.DESCRIPTION
Everything runs in a temporary folder: config, data, profile, documents and a local git repo.
The only thing outside it is a Task Scheduler task named agsync-test-installer, which is removed
at the end. With -RealScheduler the task is also started by the Task Scheduler itself, which runs
it with the real %APPDATA% and %LOCALAPPDATA%: scripts/test-windows-installer.ps1 passes it only on
a throwaway CI runner.

.PARAMETER Exe
The agsync.exe to test, for example the one the desktop installer put on the Path.

.PARAMETER RealScheduler
Also start the task through the Task Scheduler (changes the real %APPDATA%\agsync\machine.toml).

.PARAMETER Uninstaller
The NSIS uninstall.exe of the install that holds Exe. Run silently inside the sandbox at the end,
it must remove the task and the hook, keep machine.toml and the backups, and leave no app running.

.PARAMETER OtherOwner
With Uninstaller: a copy of Exe outside the install folder registers the task first, so the
uninstall must keep the task and the hook and still remove the app.
#>
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [switch]$RealScheduler,
    [string]$Uninstaller,
    [switch]$OtherOwner
)

$ErrorActionPreference = 'Stop'
if ($RealScheduler -and $env:GITHUB_ACTIONS -ne 'true') {
    Write-Error '-RealScheduler changes the real %APPDATA%\agsync and %LOCALAPPDATA%\agsync: it runs only on a GitHub Actions runner.'
    exit 2
}
. (Join-Path $PSScriptRoot 'watch-windows.ps1')
$script:failures = 0
$Exe = (Resolve-Path $Exe).Path
$taskName = 'agsync-test-installer'
$root = Join-Path ([IO.Path]::GetTempPath()) "agsync-installed-cli-$([guid]::NewGuid().ToString('N'))"
$remote = Join-Path $root 'remote'
$config = Join-Path $root 'config'
$data = Join-Path $root 'data'
$sandboxHome = Join-Path $root 'home'
$documents = Join-Path $sandboxHome 'Documents'

function Check($name, [bool]$ok, $detail = '') {
    if ($ok) {
        Write-Output "ok   $name"
    } else {
        Write-Output "FAIL $name $detail"
        $script:failures++
    }
}

function Wait-File($path, $seconds) {
    $deadline = (Get-Date).AddSeconds($seconds)
    while (-not (Test-Path $path) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Test-Path $path
}

function Wait-CheckDone($seconds) {
    $deadline = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $deadline) {
        $running = @(Get-Process agsync -ErrorAction SilentlyContinue | Where-Object { $_.Path -ieq $Exe })
        if ($running.Count -eq 0) { return $true }
        Start-Sleep -Milliseconds 250
    }
    $false
}

function Invoke-Agsync {
    $ErrorActionPreference = 'Continue'
    $out = & $Exe @args 2>&1 | Out-String
    $script:cliExit = $LASTEXITCODE
    $out
}

function Check-NoWindow($name, $shown) {
    if (-not $script:probe) {
        if ($env:GITHUB_ACTIONS -eq 'true') {
            Check "$name (the probe must see windows on CI)" $false
            return
        }
        Write-Output "skip $name (this session shows no console window, so the probe proves nothing)"
        return
    }
    Check $name (@($shown).Count -eq 0) ($shown -join '; ')
}

function Write-Machine($dir) {
    New-Item -ItemType Directory -Force $dir | Out-Null
    $repo = $remote.Replace('\', '/')
    Set-Content -Path (Join-Path $dir 'machine.toml') -Value "repo = `"$repo`"`nref = `"main`"`n" -Encoding ascii
}

function New-Remote {
    New-Item -ItemType Directory -Force $remote | Out-Null
    Set-Content -Path (Join-Path $remote 'agsync.yaml') -Value 'version: 1' -Encoding ascii
    git -C $remote init -q -b main
    git -C $remote add -A
    git -C $remote -c user.name=agsync-test -c user.email=agsync-test@example.invalid commit -q -m init
}

function Set-EnvVar($name, $value) {
    if ($null -eq $value) {
        Remove-Item -Path "Env:$name" -ErrorAction SilentlyContinue
    } else {
        Set-Item -Path "Env:$name" -Value $value
    }
}

function Set-Sandbox {
    $script:savedEnv = @{}
    $vars = @{
        AGSYNC_CONFIG_DIR          = $config
        AGSYNC_DATA_DIR            = $data
        AGSYNC_DOCUMENTS_DIR       = $documents
        AGSYNC_RELEASES_URL        = (Join-Path $root 'no-releases')
        AGSYNC_TEST_SCHEDULE_NAME  = $taskName
        AGSYNC_OPENCODE_CONFIG_DIR = (Join-Path $root 'opencode')
        CLAUDE_CONFIG_DIR          = (Join-Path $root 'claude')
        CODEX_HOME                 = (Join-Path $root 'codex')
        HERMES_HOME                = (Join-Path $root 'hermes')
        HOME                       = $sandboxHome
        USERPROFILE                = $sandboxHome
        XDG_CONFIG_HOME            = (Join-Path $sandboxHome '.config')
        ZDOTDIR                    = $sandboxHome
        AGSYNC_TEST_SCHEDULE_FILE  = $null
    }
    foreach ($name in $vars.Keys) {
        $script:savedEnv[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
        Set-EnvVar $name $vars[$name]
    }
}

function Restore-Env {
    foreach ($name in $script:savedEnv.Keys) {
        Set-EnvVar $name $script:savedEnv[$name]
    }
}

function Test-Hook {
    $out = Invoke-Agsync hook install --yes
    Check 'hook install with the installed agsync exits 0' ($script:cliExit -eq 0) $out
    $profilePath = Join-Path $documents 'WindowsPowerShell\profile.ps1'
    $text = Get-Content -Raw $profilePath -ErrorAction SilentlyContinue
    Check 'hook install writes the installed agsync into the PowerShell profile' ("$text".Contains("& '$Exe' hook")) "[$text]"

    $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $lastCheck = Join-Path $data 'last-check'
    $script:hookExit = $null
    $shown = Watch-NewWindows {
        & $powershell -NoProfile -NonInteractive -Command ". '$($profilePath.Replace("'", "''"))'" | Out-Null
        $script:hookExit = $LASTEXITCODE
        Wait-File $lastCheck 90 | Out-Null
        Wait-CheckDone 120 | Out-Null
    }
    Check 'the profile runs the hook with exit 0' ($script:hookExit -eq 0) "exit $script:hookExit"
    Check 'the hook starts a check in the background that reaches the repo' (Test-Path $lastCheck) (Get-Content (Join-Path $data 'logs\check.log') -ErrorAction SilentlyContinue | Out-String)
    Check-NoWindow 'the hook and its background check open no window' $shown
}

function Test-Schedule {
    $out = Invoke-Agsync schedule install
    Check 'schedule install with the installed agsync exits 0' ($script:cliExit -eq 0) $out
    if ($script:cliExit -ne 0) { return }
    if (-not $RealScheduler) { schtasks.exe /change /tn $taskName /disable | Out-Null }
    [xml]$task = (schtasks.exe /query /tn $taskName /xml ONE) -join "`n"
    $exec = $task.Task.Actions.Exec
    $command = [Environment]::ExpandEnvironmentVariables($exec.Command)
    $conhost = Join-Path $env:SystemRoot 'System32\conhost.exe'
    Check 'the task runs conhost.exe' ($command -ieq $conhost) "[$($exec.Command)]"
    Check 'the task runs the installed agsync check headless' ($exec.Arguments -ceq "--headless `"$Exe`" check") "[$($exec.Arguments)]"
    & $Exe schedule status | Out-Null
    Check 'schedule status accepts the task' ($LASTEXITCODE -eq 0)

    $lastCheck = Join-Path $data 'last-check'
    Remove-Item -Force $lastCheck -ErrorAction SilentlyContinue
    $shown = Watch-NewWindows {
        Start-Process -FilePath $command -ArgumentList $exec.Arguments -Wait
    }
    Check 'the task action reaches the repo' (Test-Path $lastCheck) (Get-Content (Join-Path $data 'logs\check.log') -ErrorAction SilentlyContinue | Out-String)
    Check-NoWindow 'the task action opens no window' $shown
}

function Test-RealScheduler {
    $realConfig = Join-Path $env:APPDATA 'agsync'
    $realLastCheck = Join-Path $env:LOCALAPPDATA 'agsync\last-check'
    if (Test-Path (Join-Path $realConfig 'machine.toml')) {
        Check 'the real config has no machine.toml to overwrite' $false
        return
    }
    Write-Machine $realConfig
    Remove-Item -Force $realLastCheck -ErrorAction SilentlyContinue
    try {
        $shown = Watch-NewWindows {
            schtasks.exe /run /tn $taskName | Out-Null
            Wait-File $realLastCheck 120 | Out-Null
            Wait-CheckDone 120 | Out-Null
        }
        $info = schtasks.exe /query /tn $taskName /v /fo list | Out-String
        Check 'the Task Scheduler runs the installed agsync check, which reaches the repo' (Test-Path $realLastCheck) $info
        Check-NoWindow 'the task started by the Task Scheduler opens no window' $shown
    } finally {
        Remove-Item -Force (Join-Path $realConfig 'machine.toml') -ErrorAction SilentlyContinue
    }
}

function Test-Uninstall {
    $profilePath = Join-Path $documents 'WindowsPowerShell\profile.ps1'
    $backups = Join-Path $data 'backups'
    New-Item -ItemType Directory -Force $backups | Out-Null
    Set-Content -Path (Join-Path $backups 'marker') -Value 'marker'
    Check 'before the uninstall the task exists' ($null -ne (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue))
    Check 'before the uninstall the profile has the hook' ("$(Get-Content -Raw $profilePath -ErrorAction SilentlyContinue)".Contains("& '$Exe' hook"))

    $dir = Split-Path -Parent $Uninstaller
    if ($OtherOwner) {
        $script:other = Join-Path $root 'other\agsync.exe'
        New-Item -ItemType Directory -Force (Split-Path -Parent $script:other) | Out-Null
        Copy-Item $Exe $script:other
        & $script:other schedule install | Out-Null
        Check 'another agsync takes over the task' ($LASTEXITCODE -eq 0)
    }
    Start-Process -FilePath $Uninstaller -ArgumentList '/S', "_?=$dir" -Wait
    Check 'the uninstall removes the CLI' (-not (Test-Path $Exe))
    $running = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$dir\*" })
    Check 'the uninstall leaves no process from the install folder running' ($running.Count -eq 0) ($running.Path -join '; ')
    if ($OtherOwner) {
        Check 'the uninstall keeps the task another agsync owns' ($null -ne (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue))
        Check 'the uninstall keeps the hook when another agsync owns the task' ("$(Get-Content -Raw $profilePath -ErrorAction SilentlyContinue)".Contains("& '$Exe' hook"))
        return
    }
    Check 'the uninstall removes the task' ($null -eq (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue))
    $text = Get-Content -Raw $profilePath -ErrorAction SilentlyContinue
    Check 'the uninstall takes the hook out of the profile' (-not "$text".Contains(' hook')) "[$text]"
    $saved = @(Get-ChildItem -Path $backups -Filter 'shell-profile.ps1.*' -ErrorAction SilentlyContinue)
    Check 'the uninstall backs up the profile before editing it' ($saved.Count -gt 0)
    Check 'the uninstall keeps the backups' ((Get-Content (Join-Path $backups 'marker') -ErrorAction SilentlyContinue) -eq 'marker')
    Check 'the uninstall keeps machine.toml' (Test-Path (Join-Path $config 'machine.toml'))
}

try { schtasks.exe /delete /tn $taskName /f 2>$null | Out-Null } catch { }
New-Item -ItemType Directory -Force $root, $config, $data, $documents | Out-Null
$script:probe = Test-WindowProbe
New-Remote
Write-Machine $config
Set-Sandbox
try {
    Test-Hook
    Test-Schedule
    if ($RealScheduler) { Test-RealScheduler }
    if ($Uninstaller) { Test-Uninstall }
} finally {
    if (Test-Path $Exe) {
        try { & $Exe hook remove | Out-Null } catch { Write-Output "FAIL hook remove: $_" }
        try { & $Exe schedule remove | Out-Null } catch { Write-Output "FAIL schedule remove: $_" }
    } else {
        try { schtasks.exe /delete /tn $taskName /f 2>$null | Out-Null } catch { }
    }
    Restore-Env
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}

if ($script:failures -gt 0) {
    Write-Output "$($script:failures) failure(s)"
    exit 1
}
exit 0
