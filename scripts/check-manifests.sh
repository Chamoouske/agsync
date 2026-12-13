#!/usr/bin/env bash
set -euo pipefail

remote=0
if [ "${1:-}" = "--remote" ]; then
  remote=1
  shift
fi
sums=${1:-}
dir=${AGSYNC_PACKAGING_DIR:-packaging}
base=${AGSYNC_RELEASE_BASE_URL:-https://github.com/Chamoouske/agsync/releases/download}
cli=agsync-x86_64-pc-windows-msvc.exe
setup=agsync-desktop-x86_64-setup.exe
scoop="$dir/scoop/agsync.json"
installer="$dir/winget/Chamoouske.agsync.installer.yaml"
failures=0

fail() {
  echo "FAIL $1" >&2
  failures=$((failures + 1))
}

field() {
  tr -d '\r' < "$2" | sed -n -E "$1" | head -n 1
}

sum_of() {
  tr -d '\r' < "$sums" | awk -v a="$1" '$2 == a || $2 == "*" a { print tolower($1) }'
}

check_published() {
  local url=$1 hash=$2 published
  if published=$(curl -fsSL "$url" | sha256sum | cut -d ' ' -f 1); then
    [ "$hash" = "$published" ] || fail "hash $hash diverge do artefato publicado em $url ($published)"
  else
    fail "nao consegui baixar $url"
  fi
}

version=$(field 's/^    "version": "([^"]*)",?$/\1/p' "$scoop")
scoop_url=$(field 's/^ *"url": "([^"$]*)",?$/\1/p' "$scoop")
scoop_hash=$(field 's/^ *"hash": "([^"]*)",?$/\1/p' "$scoop")
winget_version=$(field 's/^PackageVersion: (.*)$/\1/p' "$installer")
winget_url=$(field 's/^ *InstallerUrl: (.*)$/\1/p' "$installer")
winget_upper=$(field 's/^ *InstallerSha256: (.*)$/\1/p' "$installer")
winget_hash=$(tr A-F a-f <<< "$winget_upper")
cli_url="$base/v$version/$cli"
setup_url="$base/v$winget_version/$setup"

if ! grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' <<< "$version"; then
  fail "versao do Scoop invalida: '$version'"
fi
if ! grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' <<< "$winget_version"; then
  fail "versao do WinGet invalida: '$winget_version'"
fi

for f in "$dir"/winget/*.yaml; do
  got=$(field 's/^PackageVersion: (.*)$/\1/p' "$f")
  id=$(field 's/^PackageIdentifier: (.*)$/\1/p' "$f")
  [ "$got" = "$winget_version" ] || fail "$f tem PackageVersion $got, o instalador do WinGet tem $winget_version"
  [ "$id" = "Chamoouske.agsync" ] || fail "$f tem PackageIdentifier $id"
done

if [ "$winget_version" != "$version" ]; then
  echo "aviso: o WinGet esta em v$winget_version e o Scoop em v$version (release sem o instalador do app)" >&2
fi

[ "$scoop_url" = "$cli_url#/agsync.exe" ] || fail "URL do Scoop $scoop_url nao e $cli_url#/agsync.exe"
[ "$winget_url" = "$setup_url" ] || fail "InstallerUrl do WinGet $winget_url nao e $setup_url"

if ! grep -Eq '^[0-9a-f]{64}$' <<< "$scoop_hash"; then
  fail "hash do Scoop invalido: '$scoop_hash'"
fi
if ! grep -Eq '^[0-9A-F]{64}$' <<< "$winget_upper"; then
  fail "InstallerSha256 do WinGet invalido: '$winget_upper'"
fi

if [ -n "$sums" ]; then
  [ "$scoop_hash" = "$(sum_of "$cli")" ] || fail "hash do Scoop $scoop_hash diverge do $sums ($(sum_of "$cli"))"
  [ "$winget_version" != "$version" ] || [ "$winget_hash" = "$(sum_of "$setup")" ] || fail "InstallerSha256 $winget_upper diverge do $sums ($(sum_of "$setup"))"
fi

if [ "$remote" = 1 ]; then
  check_published "$cli_url" "$scoop_hash"
  check_published "$setup_url" "$winget_hash"
fi

if [ "$failures" -eq 0 ]; then
  echo "ok   manifests de v$version consistentes"
fi
exit "$failures"
