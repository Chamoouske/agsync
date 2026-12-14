#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 3 ]; then
  echo "uso: $0 <versao> <sha256 do msi> <url do msi>" >&2
  exit 2
fi

version=$1
hash=$2
url=$3
msi=agsync-desktop-x86_64.msi

cat << EOF
{
    "version": "$version",
    "description": "Sync MCP servers and skills from a git config repo into coding agents: the agsync desktop app (tray) with the agsync CLI",
    "homepage": "https://github.com/Chamoouske/agsync",
    "license": "MIT",
    "notes": [
        "Open agsync from the Start menu; the agsync CLI is on the PATH.",
        "Scoop updates the app and the CLI together, but not while the app runs: quit it with Sair in the tray, run 'scoop update agsync', then open it again from the Start menu."
    ],
    "architecture": {
        "64bit": {
            "url": "$url",
            "hash": "$hash"
        }
    },
    "extract_dir": "PFiles\\\\agsync",
    "bin": "agsync.exe",
    "shortcuts": [
        [
            "agsync-desktop.exe",
            "agsync"
        ]
    ],
    "pre_uninstall": [
        "\$key = 'HKCU:\\\\Software\\\\Microsoft\\\\Windows\\\\CurrentVersion'",
        "\$entry = (Get-ItemProperty -Path \"\$key\\\\Run\" -Name 'agsync' -ErrorAction SilentlyContinue).agsync",
        "if (\$cmd -eq 'uninstall' -and \"\$entry\".IndexOf(\"\$(Split-Path \$dir)\\\\\", [StringComparison]::OrdinalIgnoreCase) -ge 0) {",
        "    Remove-ItemProperty -Path \"\$key\\\\Run\", \"\$key\\\\Explorer\\\\StartupApproved\\\\Run\" -Name 'agsync' -ErrorAction SilentlyContinue",
        "}"
    ],
    "checkver": "github",
    "autoupdate": {
        "architecture": {
            "64bit": {
                "url": "https://github.com/Chamoouske/agsync/releases/download/v\$version/$msi",
                "hash": {
                    "url": "\$baseurl/SHA256SUMS"
                }
            }
        }
    }
}
EOF
