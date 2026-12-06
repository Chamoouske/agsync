<#
.SYNOPSIS
Adds or removes the agsync install folder in the user's Path (HKCU\Environment).

.DESCRIPTION
Run by the NSIS installer hooks. Only the install folder entry is added or removed;
every other entry, its order, its %VARIABLES% and the value kind stay as they were.
The NSIS string limit (1024 characters) would truncate a long Path, so this runs in
PowerShell instead. Broadcasting WM_SETTINGCHANGE is left to the installer.

.PARAMETER Action
add or remove.

.PARAMETER Dir
The install folder.

.PARAMETER Key
The registry key under HKCU that holds Path; tests point it at a scratch key.
#>
param(
    [Parameter(Mandatory = $true)][ValidateSet('add', 'remove')][string]$Action,
    [Parameter(Mandatory = $true)][string]$Dir,
    [string]$Key = 'Environment'
)

$ErrorActionPreference = 'Stop'

function Test-SameFolder([string]$entry) {
    $expanded = [Environment]::ExpandEnvironmentVariables($entry).TrimEnd('\')
    $expanded -ieq $Dir.TrimEnd('\')
}

$regKey = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($Key)
try {
    $path = $regKey.GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
    $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
    if ($null -ne $path) { $kind = $regKey.GetValueKind('Path') }
    $entries = @()
    if ($path) { $entries = $path -split ';' }
    $present = @($entries | Where-Object { Test-SameFolder $_ }).Count -gt 0

    if ($Action -eq 'add') {
        if ($present) { exit 0 }
        $updated = "$path;$Dir"
        if (-not $path) { $updated = $Dir }
        elseif ($path.EndsWith(';')) { $updated = "$path$Dir;" }
        $regKey.SetValue('Path', $updated, $kind)
        exit 0
    }

    if (-not $present) { exit 0 }
    $kept = @($entries | Where-Object { -not (Test-SameFolder $_) })
    $rest = $kept -join ';'
    if ($rest) {
        $regKey.SetValue('Path', $rest, $kind)
    } else {
        $regKey.DeleteValue('Path', $false)
    }
} finally {
    $regKey.Close()
}
