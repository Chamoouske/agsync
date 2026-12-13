#!/usr/bin/env bash
set -euo pipefail

scripts="$(cd "$(dirname "$0")" && pwd)"
packaging="$scripts/../packaging"
work=$(mktemp -d)
root=$(cd "$work" && (pwd -W 2>/dev/null || pwd))
asset=agsync-x86_64-pc-windows-msvc.exe
setup=agsync-desktop-x86_64-setup.exe
installer="$work/packaging/winget/Chamoouske.agsync.installer.yaml"

export AGSYNC_PACKAGING_DIR="$work/packaging"
export AGSYNC_RELEASE_BASE_URL="file://$root/releases"

failures=0

reset() {
  rm -rf "$work/packaging"
  cp -r "$packaging" "$work/packaging"
  "$scripts/update-manifests.sh" 9.8.7 "$work/SHA256SUMS" > /dev/null
}

expect() {
  local name=$1 want=$2
  shift 2
  if "$@" > /dev/null 2>&1; then got=pass; else got=fail; fi
  if [ "$got" = "$want" ]; then
    echo "ok   $name: $got"
  else
    echo "FAIL $name: want $want got $got"
    failures=$((failures + 1))
  fi
}

sum_of() {
  awk -v a="$1" '$2 == a || $2 == "*" a { print $1 }' "$work/SHA256SUMS"
}

mkdir -p "$work/releases/v9.8.7"
printf 'fake binary' > "$work/releases/v9.8.7/$asset"
printf 'fake setup' > "$work/releases/v9.8.7/$setup"
(cd "$work/releases/v9.8.7" && sha256sum "$asset" "$setup" > "$work/SHA256SUMS")

reset
expect "updated manifests are consistent" pass "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "hash matches the published asset" pass "$scripts/check-manifests.sh" --remote
expect "autoupdate url keeps \$version" pass grep -q 'download/v\$version/' "$work/packaging/scoop/agsync.json"
expect "scoop installs the CLI" pass grep -q "\"hash\": \"$(sum_of "$asset")\"" "$work/packaging/scoop/agsync.json"
expect "winget installs the desktop setup" pass grep -qx "  InstallerUrl: file://$root/releases/v9.8.7/$setup" "$installer"
expect "winget hash is the setup hash in uppercase" pass grep -qx "  InstallerSha256: $(sum_of "$setup" | tr a-f A-F)" "$installer"
expect "winget installer is the NSIS setup" pass grep -qx "InstallerType: nullsoft" "$installer"
expect "winget installs for the user, as the setup does" pass grep -qx "Scope: user" "$installer"

sed -i 's/^PackageVersion: .*/PackageVersion: 9.8.6/' "$work/packaging/winget/Chamoouske.agsync.locale.en-US.yaml"
expect "stale winget version" fail "$scripts/check-manifests.sh"

reset
sed -i 's|/v9.8.7/|/v9.8.6/|' "$installer"
expect "winget url of another version" fail "$scripts/check-manifests.sh"

reset
sed -i "s|/$setup|/$asset|" "$installer"
expect "winget url of the CLI instead of the setup" fail "$scripts/check-manifests.sh"

reset
sed -i 's|#/agsync.exe|#/other.exe|' "$work/packaging/scoop/agsync.json"
expect "scoop url with wrong rename" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(printf 'A%.0s' {1..64})"'/' "$installer"
expect "winget hash diverges from SHA256SUMS" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1not-a-hash/' "$installer"
expect "winget hash is not a SHA256" fail "$scripts/check-manifests.sh"

reset
printf '%064d  %s\n' 0 "$asset" > "$work/OTHER"
grep -E "[ *]$setup\$" "$work/SHA256SUMS" >> "$work/OTHER"
expect "scoop hash diverges from SHA256SUMS" fail "$scripts/check-manifests.sh" "$work/OTHER"

printf 'tampered' > "$work/releases/v9.8.7/$setup"
expect "winget hash diverges from the published setup" fail "$scripts/check-manifests.sh" --remote

printf 'fake setup' > "$work/releases/v9.8.7/$setup"
(cd "$work/releases/v9.8.7" && sha256sum "$asset" "$setup" > "$work/SHA256SUMS")
reset
printf 'tampered' > "$work/releases/v9.8.7/$asset"
expect "scoop hash diverges from the published CLI" fail "$scripts/check-manifests.sh" --remote

printf 'fake binary' > "$work/releases/v9.8.7/$asset"
expect "restored CLI passes the remote check" pass "$scripts/check-manifests.sh" --remote
rm "$work/releases/v9.8.7/$setup"
expect "published setup is missing" fail "$scripts/check-manifests.sh" --remote
printf 'fake setup' > "$work/releases/v9.8.7/$setup"

grep -E "[ *]$asset\$" "$work/SHA256SUMS" > "$work/CLI_ONLY"
grep -E "[ *]$setup\$" "$work/SHA256SUMS" > "$work/SETUP_ONLY"
expect "SHA256SUMS without the CLI" fail "$scripts/update-manifests.sh" 1.0.0 "$work/SETUP_ONLY"

reset
mkdir -p "$work/releases/v9.8.8"
printf 'fake binary 9.8.8' > "$work/releases/v9.8.8/$asset"
(cd "$work/releases/v9.8.8" && sha256sum "$asset" > "$work/CLI_ONLY_NEXT")
expect "SHA256SUMS without the setup still updates Scoop" pass "$scripts/update-manifests.sh" 9.8.8 "$work/CLI_ONLY_NEXT"
expect "scoop moves to the release without the app" pass grep -q '"version": "9.8.8"' "$work/packaging/scoop/agsync.json"
expect "winget stays on the last release with the app" pass grep -qx "PackageVersion: 9.8.7" "$installer"
expect "winget left behind passes against the sums of its release" pass "$scripts/check-manifests.sh" "$work/CLI_ONLY_NEXT"
expect "winget left behind passes against the published files" pass "$scripts/check-manifests.sh" --remote
sed -i 's/^PackageVersion: .*/PackageVersion: 9.8.8/' "$work/packaging/winget/Chamoouske.agsync.yaml"
expect "winget files of different versions" fail "$scripts/check-manifests.sh"

printf 'fake binary' > "$work/releases/v9.8.7/$asset"
printf 'fake setup' > "$work/releases/v9.8.7/$setup"
(cd "$work/releases/v9.8.7" && sha256sum "$asset" "$setup" > "$work/SHA256SUMS")
awk '{ sub(/^\*/, "", $2); printf "%s *%s\r\n", toupper($1), $2 }' "$work/SHA256SUMS" > "$work/WINDOWS_SUMS"
"$scripts/update-manifests.sh" 9.8.7 "$work/WINDOWS_SUMS" > /dev/null
expect "CRLF, uppercase and binary marker sums are accepted" pass "$scripts/check-manifests.sh" "$work/WINDOWS_SUMS"
expect "same manifests match the plain sums" pass "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "same manifests match the published files" pass "$scripts/check-manifests.sh" --remote
expect "winget hash comes from the setup line" pass grep -qx "  InstallerSha256: $(sum_of "$setup" | tr a-f A-F)" "$installer"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(sum_of "$setup")"'/' "$installer"
expect "lowercase winget hash is rejected, uppercase is the convention" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(sum_of "$asset" | tr a-f A-F)"'/' "$installer"
expect "winget hash of the CLI instead of the setup" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *"hash": ")[^"]*/\1'"$(sum_of "$setup")"'/' "$work/packaging/scoop/agsync.json"
expect "scoop hash of the setup instead of the CLI" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
expect "installer keeps a single installer entry" pass test "$(grep -c 'InstallerUrl:' "$installer")" = 1
expect "installer keeps the ProductCode" pass grep -qx "  ProductCode: agsync" "$installer"
expect "installer keeps the agsync command" pass grep -qx -- "- agsync" "$installer"

reset
expect "version that is not X.Y.Z is refused" fail "$scripts/update-manifests.sh" '1.0;e' "$work/SHA256SUMS"
expect "refused version leaves Scoop untouched" pass grep -q '"version": "9.8.7"' "$work/packaging/scoop/agsync.json"
cat "$work/SHA256SUMS" "$work/SHA256SUMS" > "$work/DOUBLE"
expect "SHA256SUMS with the setup twice is refused" fail "$scripts/update-manifests.sh" 9.8.8 "$work/DOUBLE"

rm -rf "$work"
exit "$failures"
