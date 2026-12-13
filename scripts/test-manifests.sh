#!/usr/bin/env bash
set -euo pipefail

scripts="$(cd "$(dirname "$0")" && pwd)"
packaging="$scripts/../packaging"
work=$(mktemp -d)
root=$(cd "$work" && (pwd -W 2>/dev/null || pwd))
cli=agsync-x86_64-pc-windows-msvc.exe
msi=agsync-desktop-x86_64.msi
setup=agsync-desktop-x86_64-setup.exe
scoop="$work/packaging/scoop/agsync.json"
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

json() {
  node -e 'const fs = require("fs"); const m = JSON.parse(fs.readFileSync(process.argv[1], "utf8")); const v = eval(process.argv[2]); console.log(typeof v === "string" ? v : JSON.stringify(v));' "$scoop" "$1"
}

is() {
  [ "$(json "$1")" = "$2" ]
}

sha() {
  cut -c1-64 < <(sha256sum "$1")
}

sum_of() {
  awk -v a="$1" '$2 == a || $2 == "*" a { print $1 }' "$work/SHA256SUMS"
}

publish() {
  printf 'fake binary' > "$work/releases/v9.8.7/$cli"
  printf 'fake msi' > "$work/releases/v9.8.7/$msi"
  printf 'fake setup' > "$work/releases/v9.8.7/$setup"
}

mkdir -p "$work/releases/v9.8.7"
publish
(cd "$work/releases/v9.8.7" && sha256sum "$cli" "$msi" "$setup" > "$work/SHA256SUMS")
grep -E "[ *]$cli\$" "$work/SHA256SUMS" > "$work/CLI_ONLY"
grep -v "$msi" "$work/SHA256SUMS" > "$work/NO_MSI"

reset
expect "updated manifests are consistent" pass "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "hashes match the published assets" pass "$scripts/check-manifests.sh" --remote
expect "scoop manifest is valid JSON" pass json m
expect "scoop installs the app msi of this version" pass is 'm.architecture["64bit"].url' "file://$root/releases/v9.8.7/$msi"
expect "scoop hash is the msi's" pass is 'm.architecture["64bit"].hash' "$(sum_of "$msi")"
expect "scoop takes the app folder out of the msi" pass is 'm.extract_dir' 'PFiles\agsync'
expect "scoop puts the cli on the PATH" pass is 'm.bin' agsync.exe
expect "scoop adds the app to the start menu" pass is 'm.shortcuts' '[["agsync-desktop.exe","agsync"]]'
expect "scoop checks github for new versions" pass is 'm.checkver' github
expect "scoop autoupdate keeps \$version in the msi url" pass is 'm.autoupdate.architecture["64bit"].url' "https://github.com/Chamoouske/agsync/releases/download/v\$version/$msi"
expect "scoop autoupdate reads the hash from SHA256SUMS" pass is 'm.autoupdate.architecture["64bit"].hash.url' '$baseurl/SHA256SUMS'
expect "scoop tells to quit the app before updating" pass grep -q 'scoop update agsync' "$scoop"
expect "scoop uninstall removes the login entry" pass is 'm.pre_uninstall.some(l => l.includes("Remove-ItemProperty") && l.includes("StartupApproved"))' true
expect "scoop uninstall leaves a login entry of another install" pass is 'm.pre_uninstall.some(l => l.includes("$cmd -eq") && l.includes("Split-Path $dir"))' true
expect "scoop uninstall matches its folder literally, brackets included" pass is 'm.pre_uninstall.some(l => l.includes("IndexOf") && l.includes("OrdinalIgnoreCase") && !l.includes("-like"))' true
expect "winget installs the desktop setup" pass grep -qx "  InstallerUrl: file://$root/releases/v9.8.7/$setup" "$installer"
expect "winget hash is the setup hash in uppercase" pass grep -qx "  InstallerSha256: $(sum_of "$setup" | tr a-f A-F)" "$installer"
expect "winget installer is the NSIS setup" pass grep -qx "InstallerType: nullsoft" "$installer"
expect "winget installs for the user, as the setup does" pass grep -qx "Scope: user" "$installer"
expect "installer keeps a single installer entry" pass test "$(grep -c 'InstallerUrl:' "$installer")" = 1
expect "installer keeps the ProductCode" pass grep -qx "  ProductCode: agsync" "$installer"
expect "installer keeps the agsync command" pass grep -qx -- "- agsync" "$installer"

sed -i 's/^PackageVersion: .*/PackageVersion: 9.8.6/' "$work/packaging/winget/Chamoouske.agsync.locale.en-US.yaml"
expect "stale winget version" fail "$scripts/check-manifests.sh"

reset
sed -i 's|/v9.8.7/|/v9.8.6/|' "$installer"
expect "winget url of another version" fail "$scripts/check-manifests.sh"

reset
sed -i "s|/$setup|/$cli|" "$installer"
expect "winget url of the CLI instead of the setup" fail "$scripts/check-manifests.sh"

reset
sed -i "s|/v9.8.7/$msi|/v9.8.6/$msi|" "$scoop"
expect "scoop url of another version" fail "$scripts/check-manifests.sh"

reset
sed -i "s|/$msi|/$setup|" "$scoop"
expect "scoop url of another asset" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(printf 'A%.0s' {1..64})"'/' "$installer"
expect "winget hash diverges from SHA256SUMS" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1not-a-hash/' "$installer"
expect "winget hash is not a SHA256" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(sum_of "$setup")"'/' "$installer"
expect "lowercase winget hash is rejected, uppercase is the convention" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *InstallerSha256: ).*/\1'"$(sum_of "$cli" | tr a-f A-F)"'/' "$installer"
expect "winget hash of the CLI instead of the setup" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E 's/^( *"hash": ")[0-9a-f]{64}/\1'"$(sum_of "$setup")"'/' "$scoop"
expect "scoop hash of the setup instead of the msi" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
printf '%064d  %s\n' 0 "$cli" 0 "$msi" 0 "$setup" > "$work/OTHER"
expect "hashes diverge from SHA256SUMS" fail "$scripts/check-manifests.sh" "$work/OTHER"

reset
printf 'tampered' > "$work/releases/v9.8.7/$msi"
expect "msi hash diverges from the published asset" fail "$scripts/check-manifests.sh" --remote
publish
printf 'tampered' > "$work/releases/v9.8.7/$setup"
expect "winget hash diverges from the published setup" fail "$scripts/check-manifests.sh" --remote
publish
expect "restored files pass the remote check" pass "$scripts/check-manifests.sh" --remote
rm "$work/releases/v9.8.7/$msi"
expect "published msi is missing" fail "$scripts/check-manifests.sh" --remote
publish
rm "$work/releases/v9.8.7/$setup"
expect "published setup is missing" fail "$scripts/check-manifests.sh" --remote
publish

reset
"$scripts/update-manifests.sh" 9.8.8 "$work/NO_MSI" > "$work/out" 2> "$work/err"
expect "release without the msi keeps scoop on the last app" pass is m.version 9.8.7
expect "release without the msi still moves winget" pass grep -qx 'PackageVersion: 9.8.8' "$installer"
expect "release without the msi warns" pass grep -q 'sem o MSI do app' "$work/out" "$work/err"
expect "scoop on the old version and winget on the new one are accepted" pass "$scripts/check-manifests.sh" "$work/NO_MSI"

reset
before=$(sha "$scoop")
mkdir -p "$work/releases/v9.8.8"
printf 'fake binary 9.8.8' > "$work/releases/v9.8.8/$cli"
(cd "$work/releases/v9.8.8" && sha256sum "$cli" > "$work/CLI_ONLY_NEXT")
expect "release without the app is not an error" pass "$scripts/update-manifests.sh" 9.8.8 "$work/CLI_ONLY_NEXT"
expect "release without the app leaves the scoop file untouched" pass test "$(sha "$scoop")" = "$before"
expect "winget stays on the last release with the app" pass grep -qx "PackageVersion: 9.8.7" "$installer"
expect "manifests left behind pass against the sums of the new release" pass "$scripts/check-manifests.sh" "$work/CLI_ONLY_NEXT"
expect "manifests left behind pass against the published files" pass "$scripts/check-manifests.sh" --remote
sed -i 's/^PackageVersion: .*/PackageVersion: 9.8.8/' "$work/packaging/winget/Chamoouske.agsync.yaml"
expect "winget files of different versions" fail "$scripts/check-manifests.sh"

reset
sed -i 's/"version": "9.8.7"/"version": "9.8.6"/; s|/v9.8.7/|/v9.8.6/|' "$scoop"
expect "scoop behind winget although SHA256SUMS has both installers" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"

reset
sed -i -E "s/^( *\"hash\": \")[0-9a-f]{64}/\1$(printf 'b%.0s' {1..64})/" "$scoop"
expect "only the scoop hash is stale" fail "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "a stale scoop hash passes without SHA256SUMS" pass "$scripts/check-manifests.sh"

reset
sed -i -E "s/^(    \"version\": \")[^\"]*/\19.8/" "$scoop"
expect "scoop version that is not x.y.z" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^(    "version": ")[^"]*/\1v9.8.7/' "$scoop"
expect "scoop version with a v prefix" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^(PackageVersion: ).*/\1latest/' "$work"/packaging/winget/*.yaml
expect "winget version that is not x.y.z" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^PackageIdentifier: .*/PackageIdentifier: Other.agsync/' "$work/packaging/winget/Chamoouske.agsync.yaml"
expect "winget package identifier of another package" fail "$scripts/check-manifests.sh"

reset
sed -i -E 's/^( *"hash": ")[0-9a-f]{64}/\1abc/' "$scoop"
expect "scoop hash too short" fail "$scripts/check-manifests.sh"

reset
awk '{ sub(/^\*/, "", $2); printf "%s *%s\r\n", toupper($1), $2 }' "$work/SHA256SUMS" > "$work/WINDOWS_SUMS"
"$scripts/update-manifests.sh" 9.8.9 "$work/WINDOWS_SUMS" > /dev/null
expect "CRLF, uppercase and binary marker sums move scoop" pass is m.version 9.8.9
expect "CRLF, uppercase and binary marker sums keep a clean scoop hash" pass is 'm.architecture["64bit"].hash' "$(sum_of "$msi")"
expect "CRLF, uppercase and binary marker sums are accepted" pass "$scripts/check-manifests.sh" "$work/WINDOWS_SUMS"
expect "same manifests match the plain sums" pass "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "winget hash comes from the setup line" pass grep -qx "  InstallerSha256: $(sum_of "$setup" | tr a-f A-F)" "$installer"

reset
grep -v "$msi" "$work/SHA256SUMS" > "$work/SHORT_MSI"
printf 'abc  %s\n' "$msi" >> "$work/SHORT_MSI"
"$scripts/update-manifests.sh" 9.8.9 "$work/SHORT_MSI" > /dev/null 2>&1
expect "msi hash too short keeps scoop on the last app" pass is m.version 9.8.7
expect "msi hash too short still moves winget" pass grep -qx 'PackageVersion: 9.8.9' "$installer"

reset
grep -v "$cli" "$work/SHA256SUMS" > "$work/NO_CLI"
expect "SHA256SUMS without the CLI" fail "$scripts/update-manifests.sh" 9.8.9 "$work/NO_CLI"
expect "SHA256SUMS that does not exist" fail "$scripts/update-manifests.sh" 9.8.9 "$work/missing"
expect "update-manifests without arguments" fail "$scripts/update-manifests.sh"
expect "update-manifests with one argument" fail "$scripts/update-manifests.sh" 9.8.9
expect "update-manifests with an extra argument" fail "$scripts/update-manifests.sh" 9.8.9 "$work/SHA256SUMS" extra
expect "update-manifests with a version that is not x.y.z" fail "$scripts/update-manifests.sh" latest "$work/SHA256SUMS"
expect "update-manifests with a v prefix" fail "$scripts/update-manifests.sh" v9.8.7 "$work/SHA256SUMS"
expect "version with shell characters is refused" fail "$scripts/update-manifests.sh" '1.0;e' "$work/SHA256SUMS"
expect "refused versions leave Scoop untouched" pass is m.version 9.8.7
cat "$work/SHA256SUMS" "$work/SHA256SUMS" > "$work/DOUBLE"
expect "SHA256SUMS with every line twice is refused" fail "$scripts/update-manifests.sh" 9.8.8 "$work/DOUBLE"

reset
"$scripts/update-manifests.sh" 9.8.7 "$work/SHA256SUMS" > /dev/null
expect "a second run for the same version is idempotent" pass "$scripts/check-manifests.sh" "$work/SHA256SUMS"
expect "scoop-manifest without arguments" fail "$scripts/scoop-manifest.sh"
expect "scoop-manifest with two arguments" fail "$scripts/scoop-manifest.sh" 1.0.0 abc

rm -rf "$work"
exit "$failures"
