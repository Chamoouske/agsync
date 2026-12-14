#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "uso: $0 <versao> <SHA256SUMS>" >&2
  exit 2
fi

version=$1
sums=$2
scripts="$(cd "$(dirname "$0")" && pwd)"
dir=${AGSYNC_PACKAGING_DIR:-packaging}
base=${AGSYNC_RELEASE_BASE_URL:-https://github.com/Chamoouske/agsync/releases/download}
cli=agsync-x86_64-pc-windows-msvc.exe
msi=agsync-desktop-x86_64.msi
setup=agsync-desktop-x86_64-setup.exe

if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "versao precisa ser X.Y.Z: $version" >&2
  exit 2
fi

sha_of() {
  local hash
  hash=$(tr -d '\r' < "$sums" | awk -v a="$1" '$2 == a || $2 == "*" a { print tolower($1) }')
  if [[ ! $hash =~ ^[0-9a-f]{64}$ ]]; then
    echo "$sums nao tem um SHA256 para $1" >&2
    return 1
  fi
  echo "$hash"
}

sha_of "$cli" > /dev/null

if msi_hash=$(sha_of "$msi"); then
  "$scripts/scoop-manifest.sh" "$version" "$msi_hash" "$base/v$version/$msi" > "$dir/scoop/agsync.json"
  echo "Scoop em $dir aponta para v$version ($msi_hash)"
else
  echo "::warning::release v$version sem o MSI do app: o Scoop fica na versao anterior"
fi

if ! setup_hash=$(sha_of "$setup"); then
  echo "::warning::release v$version sem o instalador do app: o WinGet fica na versao anterior"
  exit 0
fi
setup_url="$base/v$version/$setup"
setup_upper=$(tr a-f A-F <<< "$setup_hash")

for f in "$dir"/winget/*.yaml; do
  sed -i -E "s|^PackageVersion: .*|PackageVersion: $version|" "$f"
done

sed -i -E \
  -e "s|^( *)InstallerUrl: .*|\1InstallerUrl: $setup_url|" \
  -e "s|^( *)InstallerSha256: .*|\1InstallerSha256: $setup_upper|" \
  "$dir/winget/Chamoouske.agsync.installer.yaml"

echo "WinGet em $dir aponta para v$version ($setup_hash)"
