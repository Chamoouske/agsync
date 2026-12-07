#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/updater-manifest.sh"
dist=$(mktemp -d)
trap 'rm -rf "$dist"' EXIT
base=https://github.com/Chamoouske/agsync/releases/download/v1.2.3
failures=0

check() {
  if [ "$2" = 0 ]; then
    echo "ok   $1"
  else
    echo "FAIL $1${3:+: $3}"
    failures=$((failures + 1))
  fi
}

field() {
  jq -r "$1" <<< "$out"
}

printf 'c2lnLW5zaXM=' > "$dist/agsync-desktop-x86_64-setup.exe.sig"
printf 'c2lnLW1zaQ==\n' > "$dist/agsync-desktop-x86_64.msi.sig"
printf 'c2lnLWFwcGltYWdl' > "$dist/agsync-desktop-x86_64.AppImage.sig"

out=$("$script" 1.2.3 "$base" "$dist") && code=0 || code=$?
check "writes the manifest when every signature is there" "$code" "exit $code"
jq -e . <<< "$out" > /dev/null && valid=0 || valid=1
check "the manifest is valid JSON" "$valid" "[$out]"

expect() {
  local name=$1 query=$2 want=$3 got
  got=$(field "$query")
  [ "$got" = "$want" ] && ok=0 || ok=1
  check "$name" "$ok" "want [$want] got [$got]"
}

expect "version without the v" .version 1.2.3
expect "NSIS points to the setup.exe of the release" '.platforms["windows-x86_64-nsis"].url' "$base/agsync-desktop-x86_64-setup.exe"
expect "NSIS carries the setup.exe signature" '.platforms["windows-x86_64-nsis"].signature' c2lnLW5zaXM=
expect "MSI points to the msi of the release" '.platforms["windows-x86_64-msi"].url' "$base/agsync-desktop-x86_64.msi"
expect "MSI signature without the trailing newline" '.platforms["windows-x86_64-msi"].signature' c2lnLW1zaQ==
expect "AppImage points to the AppImage of the release" '.platforms["linux-x86_64-appimage"].url' "$base/agsync-desktop-x86_64.AppImage"
expect "AppImage carries its signature" '.platforms["linux-x86_64-appimage"].signature' c2lnLWFwcGltYWdl
expect "plain windows falls back to NSIS" '.platforms["windows-x86_64"].url' "$base/agsync-desktop-x86_64-setup.exe"
expect "plain linux falls back to the AppImage" '.platforms["linux-x86_64"].url' "$base/agsync-desktop-x86_64.AppImage"
expect "no deb platform" '.platforms | keys | map(select(test("deb"))) | length' 0
date=$(field .pub_date)
[[ "$date" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] && rfc=0 || rfc=1
check "pub_date is RFC 3339 in UTC" "$rfc" "[$date]"

rm "$dist/agsync-desktop-x86_64.msi.sig"
out=$("$script" 1.2.3 "$base" "$dist" 2> "$dist/err") && code=0 || code=$?
[ "$code" != 0 ] && failed=0 || failed=1
check "refuses when a signature is missing" "$failed" "exit $code"
[ -z "$out" ] && empty=0 || empty=1
check "writes nothing when a signature is missing" "$empty" "[$out]"
grep -q "agsync-desktop-x86_64.msi.sig" "$dist/err" && named=0 || named=1
check "names the missing signature" "$named" "[$(cat "$dist/err")]"

: > "$dist/agsync-desktop-x86_64.msi.sig"
out=$("$script" 1.2.3 "$base" "$dist" 2> /dev/null) && code=0 || code=$?
[ "$code" != 0 ] && [ -z "$out" ] && failed=0 || failed=1
check "refuses an empty signature" "$failed" "exit $code [$out]"

out=$("$script" v1.2.3 "$base" "$dist" 2> /dev/null) && code=0 || code=$?
[ "$code" != 0 ] && failed=0 || failed=1
check "refuses a version with the v" "$failed" "exit $code"


printf 'c2lnLW1zaQ==' > "$dist/agsync-desktop-x86_64.msi.sig"

for asset in agsync-desktop-x86_64-setup.exe agsync-desktop-x86_64.AppImage; do
  mv "$dist/$asset.sig" "$dist/$asset.sig.bak"
  out=$("$script" 1.2.3 "$base" "$dist" 2> "$dist/err") && code=0 || code=$?
  [ "$code" != 0 ] && [ -z "$out" ] && grep -q "$asset.sig" "$dist/err" && failed=0 || failed=1
  check "refuses and names the missing $asset signature" "$failed" "exit $code [$out]"
  mv "$dist/$asset.sig.bak" "$dist/$asset.sig"
done

for bad in 1.2 1.2.3-rc1 1.2.3.4 latest ""; do
  out=$("$script" "$bad" "$base" "$dist" 2> /dev/null) && code=0 || code=$?
  [ "$code" != 0 ] && [ -z "$out" ] && failed=0 || failed=1
  check "refuses the version [$bad]" "$failed" "exit $code [$out]"
done

out=$("$script" 1.2.3 "$base" 2> /dev/null) && code=0 || code=$?
[ "$code" = 2 ] && failed=0 || failed=1
check "usage error without the dist dir" "$failed" "exit $code"

: > "$dist/agsync-desktop-x86_64-setup.exe.sig"
out=$("$script" 1.2.3 "$base" "$dist" 2> /dev/null) && code=0 || code=$?
[ "$code" != 0 ] && [ -z "$out" ] && failed=0 || failed=1
check "refuses an empty NSIS signature" "$failed" "exit $code [$out]"
printf 'c2lnLW5zaXM=' > "$dist/agsync-desktop-x86_64-setup.exe.sig"



exit "$failures"
