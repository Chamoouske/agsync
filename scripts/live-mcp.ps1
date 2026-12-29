# A live `agsync mcp-run` for scripts/test-windows-installer.ps1, the way an open agent keeps one.
# The user profile is temporary and PATH loses every agent CLI, so apply reaches no agent.
# Dot-source this file.

# Applies a sandbox agsync.yaml with $Exe and starts its MCP (a long ping) under mcp-run.
# Returns Wrapper (the agsync.exe process), Server (the ping) and Root.
function Start-LiveMcp($Exe) {
    $root = Join-Path ([IO.Path]::GetTempPath()) "agsync-live-mcp-$([guid]::NewGuid().ToString('N'))"
    $remote = Join-Path $root 'remote'
    $config = Join-Path $root 'config'
    New-Item -ItemType Directory -Force $remote, $config | Out-Null
    Set-Content -Path (Join-Path $remote 'agsync.yaml') -Value "version: 1`nmcps:`n  live:`n    command: ping" -Encoding ascii
    git -C $remote init -q -b main
    git -C $remote add -A
    git -C $remote -c user.name=agsync-test -c user.email=agsync-test@example.invalid commit -q -m init
    Set-Content -Path (Join-Path $config 'machine.toml') -Value "repo = `"$($remote.Replace('\', '/'))`"`nref = `"main`"" -Encoding ascii

    $userProfile = Join-Path $root 'home'
    $path = $env:Path -split ';' | Where-Object {
        $dir = $_
        $dir -and -not ('claude', 'codex', 'opencode', 'agy', 'hermes' | Where-Object { Test-Path (Join-Path $dir "$_.*") })
    }
    $vars = @{
        PATH                       = $path -join ';'
        USERPROFILE                = $userProfile
        HOME                       = $userProfile
        APPDATA                    = Join-Path $userProfile 'AppData\Roaming'
        LOCALAPPDATA               = Join-Path $userProfile 'AppData\Local'
        AGSYNC_CONFIG_DIR          = $config
        AGSYNC_DATA_DIR            = Join-Path $root 'data'
        AGSYNC_DOCUMENTS_DIR       = Join-Path $root 'documents'
        AGSYNC_OPENCODE_CONFIG_DIR = Join-Path $root 'opencode'
        CLAUDE_CONFIG_DIR          = Join-Path $root 'claude'
        CODEX_HOME                 = Join-Path $root 'codex'
        HERMES_HOME                = Join-Path $root 'hermes'
    }
    $saved = @{}
    foreach ($name in $vars.Keys) {
        $saved[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
        [Environment]::SetEnvironmentVariable($name, $vars[$name], 'Process')
    }
    try {
        & $Exe apply --yes | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "live MCP: apply exited $LASTEXITCODE" }
        $wrapper = Start-Process -FilePath $Exe -ArgumentList 'mcp-run', 'live', '--', 'ping', '-n', '900', '127.0.0.1' -WindowStyle Hidden -PassThru
    } finally {
        foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name], 'Process') }
    }

    $deadline = (Get-Date).AddSeconds(30)
    do {
        Start-Sleep -Milliseconds 250
        $child = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($wrapper.Id) AND Name = 'PING.EXE'"
    } while (-not $child -and -not $wrapper.HasExited -and (Get-Date) -lt $deadline)
    if (-not $child) { throw 'live MCP: mcp-run did not start its server' }
    [pscustomobject]@{ Wrapper = $wrapper; Server = Get-Process -Id $child.ProcessId; Root = $root }
}

function Test-LiveMcpRunning($mcp) {
    $mcp.Wrapper.Refresh()
    $mcp.Server.Refresh()
    -not $mcp.Wrapper.HasExited -and -not $mcp.Server.HasExited
}

# Kills only the processes Start-LiveMcp started; mcp-run's job takes the server with it.
function Stop-LiveMcp($mcp) {
    if (-not $mcp.Wrapper.HasExited) { $mcp.Wrapper.Kill(); $mcp.Wrapper.WaitForExit(30000) | Out-Null }
    $mcp.Server.WaitForExit(30000) | Out-Null
    Remove-Item -Recurse -Force $mcp.Root -ErrorAction SilentlyContinue
}
