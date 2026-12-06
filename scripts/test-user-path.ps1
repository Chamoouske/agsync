$ErrorActionPreference = 'Stop'

$script = Join-Path $PSScriptRoot '..\crates\agsync-desktop\windows\user-path.ps1'
$key = "Software\agsync-test-user-path-$PID\Environment"
$dir = 'C:\Users\someone\AppData\Local\Programs\agsync'
$scoop = 'C:\Users\someone\scoop\shims'
$failures = 0

function Set-TestPath($value, $kind = 'ExpandString') {
    $k = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($key)
    if ($null -eq $value) { $k.DeleteValue('Path', $false) } else { $k.SetValue('Path', $value, $kind) }
    $k.Close()
}

function Get-TestPath {
    $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($key)
    $value = $k.GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
    $kind = if ($null -eq $value) { $null } else { $k.GetValueKind('Path').ToString() }
    $k.Close()
    [pscustomobject]@{ Value = $value; Kind = $kind }
}

function Invoke-UserPath($action, $target = $dir) {
    & powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $script -Action $action -Dir $target -Key $key | Out-Host
    $LASTEXITCODE
}

function Expect($name, $start, $action, $wantValue, $wantKind = 'ExpandString', $startKind = 'ExpandString', $target = $dir) {
    Set-TestPath $start $startKind
    $code = Invoke-UserPath $action $target
    $got = Get-TestPath
    if ($code -eq 0 -and $got.Value -ceq $wantValue -and $got.Kind -eq $wantKind) {
        Write-Output "ok   $name"
    } else {
        Write-Output "FAIL $name`: exit $code, want [$wantValue] ($wantKind), got [$($got.Value)] ($($got.Kind))"
        $script:failures++
    }
}

try {
    Expect 'add creates Path when there is none' $null add $dir
    Expect 'add to an empty Path' '' add $dir
    Expect 'add appends after the other entries' "%USERPROFILE%\bin;$scoop" add "%USERPROFILE%\bin;$scoop;$dir"
    Expect 'add after a trailing separator keeps it at the end' "$scoop;" add "$scoop;$dir;"
    Expect 'remove undoes an add after a trailing separator' "$scoop;$dir;" remove "$scoop;"
    Expect 'add keeps a plain string Path plain' $scoop add "$scoop;$dir" 'String' 'String'
    Expect 'add twice keeps one entry' "$scoop;$dir" add "$scoop;$dir"
    Expect 'add sees the entry with another case and a trailing backslash' "$scoop;$($dir.ToUpper())\" add "$scoop;$($dir.ToUpper())\"
    Expect 'add sees the entry written with a variable' "$scoop;%LOCALAPPDATA%\Programs\agsync" add "$scoop;%LOCALAPPDATA%\Programs\agsync" -target "$env:LOCALAPPDATA\Programs\agsync"
    Expect 'remove takes out only the install folder' "%USERPROFILE%\bin;$dir;$scoop" remove "%USERPROFILE%\bin;$scoop"
    Expect 'remove undoes add byte for byte' "$scoop;;C:\x;$dir" remove "$scoop;;C:\x"
    Expect 'remove matches case and trailing backslash' "$scoop;$($dir.ToUpper())\" remove $scoop
    Expect 'remove leaves a Path without the folder as it was' "$scoop;C:\agsync" remove "$scoop;C:\agsync"
    Expect 'remove deletes Path that held only the folder' $dir remove $null $null
    Expect 'remove with no Path is a no-op' $null remove $null $null

    $data = 'C:\Users\someone\AppData\Local\agsync'
    $scoopApp = 'C:\Users\someone\scoop\apps\agsync\current'
    $winget = 'C:\Users\someone\AppData\Local\Microsoft\WinGet\Links'
    $spaced = 'C:\Users\some one\Programs\agsync'
    $long = (1..60 | ForEach-Object { "C:\some\long\folder\number$_" }) -join ';'
    Expect 'add leaves the data folder entry alone and still adds the install folder' "$data;$scoop" add "$data;$scoop;$dir"
    Expect 'remove leaves the data folder entry alone' "$data;$dir" remove $data
    Expect 'add does not mistake a Scoop agsync app folder for the install folder' "$scoopApp;$scoop" add "$scoopApp;$scoop;$dir"
    Expect 'remove keeps Scoop and WinGet entries in order' "$scoopApp;$dir;$winget;$scoop" remove "$scoopApp;$winget;$scoop"
    Expect 'add keeps Scoop and WinGet entries untouched' "$winget;$scoopApp" add "$winget;$scoopApp;$dir"
    Expect 'add does not treat a sibling folder with the same prefix as present' "$dir-old" add "$dir-old;$dir"
    Expect 'add does not treat a subfolder as present' "$dir\bin" add "$dir\bin;$dir"
    Expect 'remove keeps a sibling folder with the same prefix' "$dir-old;$dir" remove "$dir-old"
    Expect 'remove keeps a subfolder of the install folder' "$dir\bin;$dir" remove "$dir\bin"
    Expect 'remove drops every duplicate of the install folder' "$dir;$scoop;$dir\" remove $scoop
    Expect 'add accepts an install folder given with a trailing backslash' $scoop add "$scoop;$dir\" 'ExpandString' 'ExpandString' "$dir\"
    Expect 'remove accepts an install folder given with a trailing backslash' "$scoop;$dir" remove $scoop 'ExpandString' 'ExpandString' "$dir\"
    Expect 'add handles an install folder with spaces' $scoop add "$scoop;$spaced" 'ExpandString' 'ExpandString' $spaced
    Expect 'remove handles an install folder with spaces' "$scoop;$spaced" remove $scoop 'ExpandString' 'ExpandString' $spaced
    Expect 'remove keeps a plain string Path plain' "$scoop;$dir" remove $scoop 'String' 'String'
    Expect 'add past the NSIS 1024 character limit keeps the whole Path' $long add "$long;$dir"
    Expect 'remove past the NSIS 1024 character limit keeps the whole Path' "$long;$dir" remove $long

    Set-TestPath "$scoop;$dir"
    Invoke-UserPath remove | Out-Null
    $code = Invoke-UserPath remove
    $got = Get-TestPath
    if ($code -eq 0 -and $got.Value -ceq $scoop) {
        Write-Output 'ok   remove twice is harmless'
    } else {
        Write-Output "FAIL remove twice: exit $code, Path [$($got.Value)]"
        $failures++
    }

    Set-TestPath $scoop
    Invoke-UserPath add | Out-Null
    Invoke-UserPath remove | Out-Null
    $got = Get-TestPath
    if ($got.Value -ceq $scoop -and $got.Kind -eq 'ExpandString') {
        Write-Output 'ok   add then remove restores the Path exactly'
    } else {
        Write-Output "FAIL add then remove: Path [$($got.Value)] ($($got.Kind))"
        $failures++
    }

    Set-TestPath $scoop
    $code = Invoke-UserPath add '""'
    if ($code -ne 0 -and (Get-TestPath).Value -ceq $scoop) {
        Write-Output 'ok   empty install folder fails and changes nothing'
    } else {
        Write-Output "FAIL empty install folder: exit $code, Path [$((Get-TestPath).Value)]"
        $failures++
    }

    Set-TestPath $scoop
    $code = Invoke-UserPath ADD
    if ($code -eq 0 -and (Get-TestPath).Value -ceq "$scoop;$dir") {
        Write-Output 'ok   action name is case insensitive'
    } else {
        Write-Output "FAIL action case: exit $code, Path [$((Get-TestPath).Value)]"
        $failures++
    }

    Set-TestPath $scoop
    $code = Invoke-UserPath bogus
    if ($code -ne 0 -and (Get-TestPath).Value -ceq $scoop) {
        Write-Output 'ok   unknown action fails and changes nothing'
    } else {
        Write-Output "FAIL unknown action: exit $code, Path [$((Get-TestPath).Value)]"
        $failures++
    }
} finally {
    [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree("Software\agsync-test-user-path-$PID", $false)
}

if ($failures -gt 0) {
    Write-Output "$failures failure(s)"
    exit 1
}
