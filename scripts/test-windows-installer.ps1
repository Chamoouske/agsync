<#
.SYNOPSIS
Installs and uninstalls the desktop NSIS and MSI installers and checks the Path and the data folder.

.DESCRIPTION
Changes the real user and machine Path and %LOCALAPPDATA%: run it only on a throwaway CI runner.

.PARAMETER Setup
The NSIS *-setup.exe.

.PARAMETER Msi
The MSI.

.PARAMETER RunCli
Also run agsync --version from the new Path, and the schedule and the shell hook with the
installed agsync (scripts/test-installed-cli.ps1), then the NSIS uninstall in that sandbox, which
must remove them. Needs the real CLI as the sidecar.

.PARAMETER Version
With RunCli, the version agsync --version must print: the app version of Setup and Msi.

.PARAMETER NewSetup
A newer NSIS *-setup.exe: install Setup, then run NewSetup in update mode (/UPDATE, as the app
updater does, but silent and without relaunching the app), which must replace the CLI and keep a
single Path entry. Then the same with NewSetup run with only /S, as winget upgrade runs the
nullsoft installer of packaging/winget. Then both updates with an MCP running under the installed
agsync mcp-run (scripts/live-mcp.ps1), which must keep running.

.PARAMETER NewMsi
A newer MSI: install Msi, then upgrade to NewMsi with msiexec /i (the app updater's major
upgrade, but silent), with the same checks, also with an MCP running.

.PARAMETER BrokenSetup
An NSIS *-setup.exe whose CLI does not run, as after a copy cut short: installing it over Setup must
keep the CLI that was there.

.PARAMETER Sidecar
The CLI bundled in NewSetup and NewMsi, which the upgraded install must carry.
#>
param(
    [Parameter(Mandatory = $true)][string]$Setup,
    [Parameter(Mandatory = $true)][string]$Msi,
    [switch]$RunCli,
    [string]$Version,
    [string]$NewSetup,
    [string]$NewMsi,
    [string]$Sidecar,
    [string]$BrokenSetup
)

$ErrorActionPreference = 'Stop'
$script:failures = 0
. (Join-Path $PSScriptRoot 'live-mcp.ps1')

if ($env:GITHUB_ACTIONS -ne 'true') {
    Write-Error 'test-windows-installer.ps1 changes the real Path and %LOCALAPPDATA%\agsync: it runs only on a GitHub Actions runner.'
    exit 2
}

if (($NewSetup -or $NewMsi) -and -not $Sidecar) {
    Write-Error 'NewSetup and NewMsi need Sidecar: the CLI bundled in them.'
    exit 2
}
foreach ($file in $Setup, $Msi, $NewSetup, $NewMsi, $Sidecar, $BrokenSetup) {
    if ($file -and -not (Test-Path -PathType Leaf $file)) {
        Write-Error "not a file: $file"
        exit 2
    }
}

$dataDir = Join-Path $env:LOCALAPPDATA 'agsync'
$userDir = Join-Path $env:LOCALAPPDATA 'Programs\agsync'
$machineDir = Join-Path $env:ProgramFiles 'agsync'
$machineKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'

function Check($name, [bool]$ok, $detail = '') {
    if ($ok) {
        Write-Output "ok   $name"
    } else {
        Write-Output "FAIL $name $detail"
        $script:failures++
    }
}

function Get-RawPath($hive, $key) {
    $k = $hive.OpenSubKey($key)
    $value = $k.GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
    $k.Close()
    $value
}

function Get-UserPath { Get-RawPath ([Microsoft.Win32.Registry]::CurrentUser) 'Environment' }
function Get-MachinePath { Get-RawPath ([Microsoft.Win32.Registry]::LocalMachine) $machineKey }

function Test-HasEntry($path, $dir) {
    $entries = @("$path" -split ';' | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') })
    $entries -contains $dir.TrimEnd('\')
}

function Write-Data {
    New-Item -ItemType Directory -Force (Join-Path $dataDir 'logs'), (Join-Path $dataDir 'backups') | Out-Null
    Set-Content -Path (Join-Path $dataDir 'backups\marker') -Value 'marker'
    Set-Content -Path (Join-Path $dataDir 'logs\check.log') -Value 'marker'
}

function Test-Data($when) {
    Check "data survives $when" ((Test-Path (Join-Path $dataDir 'backups\marker')) -and (Test-Path (Join-Path $dataDir 'logs\check.log')))
    Check "data content is intact after $when" (((Get-Content (Join-Path $dataDir 'backups\marker') -ErrorAction SilentlyContinue) -eq 'marker') -and ((Get-Content (Join-Path $dataDir 'logs\check.log') -ErrorAction SilentlyContinue) -eq 'marker'))
}

function Set-NewPath {
    $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
}

function Test-AgsyncOnPath($dir, $want) {
    Set-NewPath
    $found = Get-Command agsync -All -ErrorAction SilentlyContinue | Where-Object { $_.Source -like "$dir\*" }
    Check "agsync resolves from $dir on the new Path" ($null -ne $found)
    if ($RunCli -and $found) {
        $out = powershell.exe -NoProfile -NonInteractive -Command '(Get-Command agsync).Source; agsync --version; exit $LASTEXITCODE'
        $exit = $LASTEXITCODE
        Check "a new shell runs agsync --version from $dir by name" (($exit -eq 0) -and ("$($out[0])" -like "$dir\*") -and ("$($out[1])" -like 'agsync *')) "exit $exit [$($out -join ' | ')]"
        if ($want) {
            Check "agsync --version from $dir shows the app version $want" ("$($out[1])" -ceq "agsync $want") "[$($out[1])]"
        }
    }
}

function Test-InstalledCli([switch]$OtherOwner) {
    Remove-Item -Force (Join-Path $dataDir 'state.json') -ErrorAction SilentlyContinue
    Start-Process -FilePath $Setup -ArgumentList '/S' -Wait
    $exe = Join-Path $userDir 'agsync.exe'
    Check 'the installer put agsync.exe where the schedule and hook test expects it' (Test-Path $exe)
    if (-not (Test-Path $exe)) { return }
    Set-NewPath
    if ($OtherOwner) {
        & (Join-Path $PSScriptRoot 'test-installed-cli.ps1') -Exe $exe -Uninstaller (Join-Path $userDir 'uninstall.exe') -OtherOwner
        Check 'the uninstall keeps the task and the hook when another agsync owns the task' ($LASTEXITCODE -eq 0)
    } else {
        & (Join-Path $PSScriptRoot 'test-installed-cli.ps1') -Exe $exe -RealScheduler -Uninstaller (Join-Path $userDir 'uninstall.exe')
        Check 'the schedule and the hook run the installed agsync without a window, and the uninstall removes them' ($LASTEXITCODE -eq 0)
    }

    Set-NewPath
    $left = Get-Command agsync -All -ErrorAction SilentlyContinue | Where-Object { $_.Source -like "$userDir\*" }
    Check 'after the uninstall a new Path finds no agsync in the install folder' ($null -eq $left)
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
}

function Test-Nsis($installArgs, $label) {
    $before = Get-UserPath
    $machineBefore = Get-MachinePath
    Write-Data
    Start-Process -FilePath $Setup -ArgumentList $installArgs -Wait
    Check "$label installs the app in $userDir" (Test-Path (Join-Path $userDir 'agsync-desktop.exe'))
    Check "$label installs the CLI in $userDir" (Test-Path (Join-Path $userDir 'agsync.exe'))
    Check "$label leaves no binary in the data folder" (-not (Test-Path (Join-Path $dataDir 'agsync.exe')) -and -not (Test-Path (Join-Path $dataDir 'agsync-desktop.exe')))
    $after = Get-UserPath
    Check "$label adds the install folder to the user Path" (Test-HasEntry $after $userDir) "[$after]"
    Check "$label does not put the data folder on the user Path" (-not (Test-HasEntry $after $dataDir)) "[$after]"
    Check "$label adds the install folder only once" ((@("$after" -split ';' | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') } | Where-Object { $_ -ieq $userDir }).Count) -eq 1) "[$after]"
    Check "$label leaves the machine Path alone" ("$(Get-MachinePath)" -ceq "$machineBefore")
    Check "$label keeps the other user Path entries in front" ("$after".StartsWith("$before".TrimEnd(';'))) "[$before] -> [$after]"
    Test-AgsyncOnPath $userDir $Version

    Start-Process -FilePath (Join-Path $userDir 'uninstall.exe') -ArgumentList '/S', "_?=$userDir" -Wait
    Check "$label uninstall removes the CLI" (-not (Test-Path (Join-Path $userDir 'agsync.exe')))
    Check "$label uninstall removes the app" (-not (Test-Path (Join-Path $userDir 'agsync-desktop.exe')))
    Check "$label uninstall leaves the machine Path alone" ("$(Get-MachinePath)" -ceq "$machineBefore")
    $restored = Get-UserPath
    Check "$label uninstall restores the user Path" ("$restored" -ceq "$before") "[$before] -> [$restored]"
    Test-Data "the $label uninstall"
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
}

function Test-Msi {
    $before = Get-MachinePath
    $userBefore = Get-UserPath
    Write-Data
    Start-Process -FilePath msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart' -Wait
    Check 'msi installs the CLI' (Test-Path (Join-Path $machineDir 'agsync.exe'))
    $after = Get-MachinePath
    Check 'msi adds the install folder to the machine Path' (Test-HasEntry $after $machineDir) "[$after]"
    Check 'msi does not install into the data folder' (-not (Test-Path (Join-Path $dataDir 'agsync.exe')))
    Check 'msi does not put the data folder on the machine Path' (-not (Test-HasEntry $after $dataDir)) "[$after]"
    Check 'msi leaves the user Path alone' ("$(Get-UserPath)" -ceq "$userBefore")
    Test-AgsyncOnPath $machineDir $Version
    $entry = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'agsync' -and $_.WindowsInstaller -eq 1 }
    Check 'msi tells in Apps to run agsync uninstall before removing it' ("$($entry.Comments)".Contains('agsync uninstall')) "[$($entry.Comments)]"

    Start-Process -FilePath msiexec.exe -ArgumentList '/x', "`"$Msi`"", '/qn', '/norestart' -Wait
    Check 'msi uninstall removes the CLI' (-not (Test-Path (Join-Path $machineDir 'agsync.exe')))
    $restored = Get-MachinePath
    Check 'msi uninstall takes the folder out of the machine Path' (-not (Test-HasEntry $restored $machineDir)) "[$restored]"
    Check 'msi uninstall restores the machine Path' ("$restored" -ceq "$before") "[$before] -> [$restored]"
    Check 'msi uninstall leaves the user Path alone' ("$(Get-UserPath)" -ceq "$userBefore")
    Test-Data 'the msi uninstall'
}

function Measure-Entry($path, $dir) {
    @("$path" -split ';' | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') } | Where-Object { $_ -ieq $dir.TrimEnd('\') }).Count
}

function Test-CliReplaced($dir, $label) {
    $exe = Join-Path $dir 'agsync.exe'
    $replaced = (Test-Path $exe) -and ((Get-FileHash $exe).Hash -eq (Get-FileHash $Sidecar).Hash)
    Check "$label replaces the old CLI with the one in the new installer" $replaced
}

function Set-OldCli($dir, $label) {
    $exe = Join-Path $dir 'agsync.exe'
    Check "$label first installs the CLI the new installer must replace" (Test-Path $exe)
    Set-Content -Path $exe -Value 'old cli'
    Check "$label starts from a CLI that differs from the new one" ((Get-FileHash $exe).Hash -ne (Get-FileHash $Sidecar).Hash)
}

function Get-NsisVersion {
    (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\agsync' -ErrorAction SilentlyContinue).DisplayVersion
}

function Get-MsiEntries {
    @(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'agsync' -and $_.WindowsInstaller -eq 1 })
}

function Test-NsisUpdate($updateArgs, $label) {
    $before = Get-UserPath
    $machineBefore = Get-MachinePath
    Write-Data
    Start-Process -FilePath $Setup -ArgumentList '/S' -Wait
    $oldVersion = Get-NsisVersion
    Set-OldCli $userDir $label
    Start-Process -FilePath $NewSetup -ArgumentList $updateArgs -Wait
    $newVersion = Get-NsisVersion
    Check "$label installs a different app version" ($newVersion -and ($newVersion -ne $oldVersion)) "[$oldVersion] -> [$newVersion]"
    Check "$label keeps the app" (Test-Path (Join-Path $userDir 'agsync-desktop.exe'))
    Test-CliReplaced $userDir $label
    $after = Get-UserPath
    Check "$label keeps the install folder on the user Path once" ((Measure-Entry $after $userDir) -eq 1) "[$after]"
    Check "$label leaves the machine Path alone" ("$(Get-MachinePath)" -ceq "$machineBefore")
    Test-AgsyncOnPath $userDir
    Test-Data "the $label"

    Start-Process -FilePath (Join-Path $userDir 'uninstall.exe') -ArgumentList '/S', "_?=$userDir" -Wait
    Check "uninstall after the $label removes the CLI" (-not (Test-Path (Join-Path $userDir 'agsync.exe')))
    Check "uninstall after the $label removes the app" (-not (Test-Path (Join-Path $userDir 'agsync-desktop.exe')))
    $restored = Get-UserPath
    Check "uninstall after the $label restores the user Path" ("$restored" -ceq "$before") "[$before] -> [$restored]"
    Check "uninstall after the $label leaves the machine Path alone" ("$(Get-MachinePath)" -ceq "$machineBefore")
    Test-Data "the uninstall after the $label"
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
}

function Test-MsiUpgrade {
    $before = Get-MachinePath
    Write-Data
    $userBefore = Get-UserPath
    Start-Process -FilePath msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart' -Wait
    $oldVersion = (Get-MsiEntries).DisplayVersion -join ', '
    Set-OldCli $machineDir 'msi upgrade'
    Start-Process -FilePath msiexec.exe -ArgumentList '/i', "`"$NewMsi`"", '/qn', '/norestart' -Wait
    $entries = Get-MsiEntries
    Check 'msi upgrade leaves a single agsync in Apps' ($entries.Count -eq 1) "[$($entries.DisplayVersion -join ', ')]"
    Check 'msi upgrade installs a different app version' (($entries.Count -eq 1) -and ($entries[0].DisplayVersion -ne $oldVersion)) "[$oldVersion] -> [$($entries.DisplayVersion -join ', ')]"
    Test-CliReplaced $machineDir 'msi upgrade'
    $after = Get-MachinePath
    Check 'msi upgrade keeps the install folder on the machine Path once' ((Measure-Entry $after $machineDir) -eq 1) "[$after]"
    Check 'msi upgrade leaves the user Path alone' ("$(Get-UserPath)" -ceq "$userBefore")
    Test-AgsyncOnPath $machineDir
    Test-Data 'the msi upgrade'

    Start-Process -FilePath msiexec.exe -ArgumentList '/x', "`"$NewMsi`"", '/qn', '/norestart' -Wait
    Check 'uninstall after the msi upgrade removes the CLI' (-not (Test-Path (Join-Path $machineDir 'agsync.exe')))
    Check 'uninstall after the msi upgrade removes the app' (-not (Test-Path (Join-Path $machineDir 'agsync-desktop.exe')))
    $restored = Get-MachinePath
    Check 'uninstall after the msi upgrade restores the machine Path' ("$restored" -ceq "$before") "[$before] -> [$restored]"
    Check 'uninstall after the msi upgrade leaves the user Path alone' ("$(Get-UserPath)" -ceq "$userBefore")
    Test-Data 'the uninstall after the msi upgrade'
}

# A byte at the end keeps the CLI runnable and makes it differ from the one in the new installer.
function Start-OldLiveMcp($dir, $label) {
    $exe = Join-Path $dir 'agsync.exe'
    $stream = [IO.File]::Open($exe, 'Append')
    $stream.WriteByte(0)
    $stream.Close()
    Check "$label starts from a CLI that differs from the new one" ((Get-FileHash $exe).Hash -ne (Get-FileHash $Sidecar).Hash)
    Start-LiveMcp $exe
}

# A silent installer that hits a file it cannot replace must fail the test, not hang the job.
function Invoke-Installer($file, $arguments, $label) {
    $process = Start-Process -FilePath $file -ArgumentList $arguments -PassThru
    $null = $process.Handle
    $finished = $process.WaitForExit(300000)
    if (-not $finished) { $process.Kill() }
    Check "$label finishes with exit 0" ($finished -and ($process.ExitCode -eq 0)) "[finished $finished, exit $($process.ExitCode)]"
}

function Test-NsisUpdateLiveMcp($updateArgs, $label) {
    Start-Process -FilePath $Setup -ArgumentList '/S' -Wait
    $first = Start-OldLiveMcp $userDir $label
    Invoke-Installer $NewSetup $updateArgs $label
    Check "$label leaves the running MCP alone" (Test-LiveMcpRunning $first)
    Test-CliReplaced $userDir $label
    Test-AgsyncOnPath $userDir $newAppCliVersion

    # A second update while the MCP from before the first one still runs.
    $second = Start-OldLiveMcp $userDir "a second $label"
    Invoke-Installer $NewSetup $updateArgs "a second $label"
    Check "a second $label leaves both MCPs running" ((Test-LiveMcpRunning $first) -and (Test-LiveMcpRunning $second))
    Test-CliReplaced $userDir "a second $label"

    Stop-LiveMcp $first
    Stop-LiveMcp $second
    Start-Process -FilePath (Join-Path $userDir 'uninstall.exe') -ArgumentList '/S', "_?=$userDir" -Wait
    $left = @(Get-ChildItem $userDir -Filter 'agsync.exe*' -ErrorAction SilentlyContinue)
    Check "uninstall after the $label leaves no CLI, old copies included" ($left.Count -eq 0) "[$($left.Name -join ', ')]"
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
}

function Test-NoPendingCli($dir, $label) {
    $pending = (Get-ItemProperty "HKLM:\$(Split-Path $machineKey)" -Name PendingFileRenameOperations -ErrorAction SilentlyContinue).PendingFileRenameOperations
    $onCli = @($pending | Where-Object { $_ -like "*$dir\agsync.exe" })
    Check "$label leaves nothing to do to the CLI on the next boot" ($onCli.Count -eq 0) "[$($onCli -join ', ')]"
}

function Test-NsisBrokenCli {
    $label = 'nsis update with a CLI that does not run'
    Start-Process -FilePath $Setup -ArgumentList '/S' -Wait
    $exe = Join-Path $userDir 'agsync.exe'
    $before = (Get-FileHash $exe).Hash
    Invoke-Installer $BrokenSetup @('/S', '/UPDATE') $label
    Check "$label keeps the CLI that was there" ((Test-Path $exe) -and ((Get-FileHash $exe).Hash -eq $before))
    $left = @(Get-ChildItem $userDir -Filter 'agsync.exe.old-*')
    Check "$label leaves no old copy" ($left.Count -eq 0) "[$($left.Name -join ', ')]"
    Start-Process -FilePath (Join-Path $userDir 'uninstall.exe') -ArgumentList '/S', "_?=$userDir" -Wait
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
}

# $updateArgs are the msiexec switches: the app updater runs /passive /promptrestart, where a file in use
# may show a dialog or ask for a restart; /qn shows neither.
function Test-MsiUpgradeLiveMcp($updateArgs, $label) {
    Start-Process -FilePath msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart' -Wait
    $mcp = Start-OldLiveMcp $machineDir $label
    Invoke-Installer msiexec.exe (@('/i', "`"$NewMsi`"") + $updateArgs) $label
    Check "$label leaves the running MCP alone" (Test-LiveMcpRunning $mcp)
    Test-CliReplaced $machineDir $label
    Test-NoPendingCli $machineDir $label
    Test-AgsyncOnPath $machineDir $newAppCliVersion

    # Uninstalling with the MCP still running must not end it, nor leave the CLI path to be deleted on the
    # next boot: a reinstall before that boot would lose the new CLI.
    Invoke-Installer msiexec.exe @('/x', "`"$NewMsi`"", '/qn', '/norestart') "uninstall after the $label"
    Check "uninstall after the $label leaves the running MCP alone" (Test-LiveMcpRunning $mcp)
    Test-NoPendingCli $machineDir "uninstall after the $label"
    Stop-LiveMcp $mcp
    $left = @(Get-ChildItem $machineDir -Filter 'agsync.exe*' -ErrorAction SilentlyContinue)
    Check "uninstall after the $label leaves no CLI, old copies included" ($left.Count -eq 0) "[$($left.Name -join ', ')]"
}

function Test-NsisOverOldInstall {
    $oldDir = Join-Path $env:TEMP 'agsync-old-install'
    $before = Get-UserPath
    Write-Data
    foreach ($name in 'agsync.exe', 'agsync-desktop.exe', 'uninstall.exe') { Set-Content -Path (Join-Path $dataDir $name) -Value 'old' }
    $product = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Software\agsync\agsync')
    $product.SetValue('', $oldDir)
    $product.Close()
    $environment = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    $environment.SetValue('Path', "$("$before".TrimEnd(';'));$oldDir", 'ExpandString')
    $environment.Close()

    Start-Process -FilePath $Setup -ArgumentList '/S', "/D=$userDir" -Wait
    $after = Get-UserPath
    Check 'upgrade removes the old install folder from the user Path' (-not (Test-HasEntry $after $oldDir)) "[$after]"
    Check 'upgrade adds the new install folder to the user Path' (Test-HasEntry $after $userDir) "[$after]"
    Check 'upgrade deletes the old binaries from the data folder' (-not (Test-Path (Join-Path $dataDir 'agsync.exe')) -and -not (Test-Path (Join-Path $dataDir 'agsync-desktop.exe')) -and -not (Test-Path (Join-Path $dataDir 'uninstall.exe')))
    Test-Data 'the upgrade'

    Start-Process -FilePath (Join-Path $userDir 'uninstall.exe') -ArgumentList '/S', "_?=$userDir" -Wait
    $restored = Get-UserPath
    Check 'uninstall after the upgrade restores the user Path' ("$restored".TrimEnd(';') -ceq "$before".TrimEnd(';')) "[$before] -> [$restored]"
    Remove-Item -Recurse -Force $userDir -ErrorAction SilentlyContinue
    $environment = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    $environment.SetValue('Path', $before, 'ExpandString')
    $environment.Close()
}

if ($Sidecar) { $newAppCliVersion = (& $Sidecar --version) -replace '^agsync ', '' }
Test-Nsis @('/S') 'nsis'
Test-NsisOverOldInstall
Test-Nsis @('/S', "/D=$dataDir") 'nsis asked for the data folder'
Test-Nsis @('/S', "/D=$dataDir\bin") 'nsis asked for a folder inside the data folder'
$leftover = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Software\agsync\agsync')
$leftover.SetValue('', $userDir)
$leftover.Close()
Test-Msi
if ($RunCli) {
    Test-InstalledCli
    Test-InstalledCli -OtherOwner
}
if ($NewSetup) {
    Test-NsisUpdate @('/S', '/UPDATE') 'nsis update'
    Test-NsisUpdate @('/S') 'nsis upgrade as winget'
    Test-NsisUpdateLiveMcp @('/S', '/UPDATE') 'nsis update with a running MCP'
    Test-NsisUpdateLiveMcp @('/S') 'nsis upgrade as winget with a running MCP'
    # The app updater's switches, without /R: it would relaunch the app.
    Test-NsisUpdateLiveMcp @('/P', '/UPDATE') 'nsis passive update with a running MCP'
}
if ($NewMsi) {
    Test-MsiUpgrade
    Test-MsiUpgradeLiveMcp @('/qn', '/norestart') 'msi upgrade with a running MCP'
    Test-MsiUpgradeLiveMcp @('/passive', '/promptrestart') 'msi passive upgrade with a running MCP'
}
if ($BrokenSetup) { Test-NsisBrokenCli }

if ($script:failures -gt 0) {
    Write-Output "$($script:failures) failure(s)"
    exit 1
}
