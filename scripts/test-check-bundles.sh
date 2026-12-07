#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-bundles.sh"
if ! command -v dpkg-deb > /dev/null; then
  echo "skip: dpkg-deb not found, the Linux bundle check runs only on Debian-like hosts"
  exit 0
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

printf 'cli build 1' > "$work/cli"
printf 'cli build 2' > "$work/other"
cp "$work/cli" "$work/sidecar"

make_bundles() {
  local dir=$1 deb_cli=$2 image_cli=$3 prerm=$4
  local root="$work/debroot-$RANDOM"
  mkdir -p "$root/DEBIAN" "$root/usr/bin" "$dir/deb" "$dir/appimage"
  printf 'Package: agsync\nVersion: 0.0.0\nArchitecture: all\nMaintainer: test <test@example.invalid>\nDescription: test\n' > "$root/DEBIAN/control"
  printf '#!/bin/sh\n%s\n' "$prerm" > "$root/DEBIAN/prerm"
  chmod 755 "$root/DEBIAN/prerm"
  cp "$deb_cli" "$root/usr/bin/agsync"
  printf '#!/bin/sh\n' > "$root/usr/bin/agsync-desktop"
  chmod 755 "$root/usr/bin/agsync" "$root/usr/bin/agsync-desktop"
  dpkg-deb --root-owner-group -b "$root" "$dir/deb/agsync_0.0.0_amd64.deb" > /dev/null
  cat > "$dir/appimage/agsync_0.0.0_amd64.AppImage" << EOF
#!/bin/sh
[ "\$1" = --appimage-extract ] || exit 9
mkdir -p squashfs-root/usr/bin
cp '$image_cli' squashfs-root/usr/bin/agsync
chmod 755 squashfs-root/usr/bin/agsync
EOF
  chmod 755 "$dir/appimage/agsync_0.0.0_amd64.AppImage"
}

expect() {
  local name=$1 want=$2 got=0
  shift 2
  "$script" "$@" > /dev/null 2>&1 || got=$?
  if [ "$want" = fail ] && [ "$got" != 0 ]; then
    got=fail
  fi
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

make_bundles "$work/good" "$work/cli" "$work/cli" "echo run agsync uninstall"
expect "deb and AppImage carry the CLI artifact" 0 "$work/cli" "$work/sidecar" "$work/good" "$work/out1/bundles"
expect "output folder whose parents do not exist yet" 0 "$work/cli" "$work/sidecar" "$work/good" "$work/out2/a/b/c"

make_bundles "$work/bad-deb" "$work/other" "$work/cli" "echo run agsync uninstall"
expect "deb with another CLI" fail "$work/cli" "$work/sidecar" "$work/bad-deb" "$work/out3"

make_bundles "$work/bad-image" "$work/cli" "$work/other" "echo run agsync uninstall"
expect "AppImage with another CLI" fail "$work/cli" "$work/sidecar" "$work/bad-image" "$work/out4"

make_bundles "$work/no-prerm" "$work/cli" "$work/cli" "true"
expect "deb whose prerm does not ask for agsync uninstall" fail "$work/cli" "$work/sidecar" "$work/no-prerm" "$work/out5"

expect "app sidecar is not the CLI artifact" fail "$work/cli" "$work/other" "$work/good" "$work/out6"

make_bundles "$work/no-image" "$work/cli" "$work/cli" "echo run agsync uninstall"
rm "$work/no-image/appimage/"*.AppImage
expect "missing AppImage" fail "$work/cli" "$work/sidecar" "$work/no-image" "$work/out7"

expect "wrong argument count" 2 "$work/cli" "$work/sidecar" "$work/good"
expect "too many arguments" 2 "$work/cli" "$work/sidecar" "$work/good" "$work/out8" "$work/extra"
expect "no arguments" 2

mkdir -p "$work/out9"
expect "output folder that already exists and is empty" 0 "$work/cli" "$work/sidecar" "$work/good" "$work/out9"
expect "same output folder reused by a second run" 0 "$work/cli" "$work/sidecar" "$work/good" "$work/out9"

mkdir -p "$work/out10/deb/usr/bin"
printf stale > "$work/out10/deb/usr/bin/leftover"
expect "output folder with leftovers from an earlier run" 0 "$work/cli" "$work/sidecar" "$work/good" "$work/out10"

expect "missing CLI artifact" fail "$work/missing" "$work/sidecar" "$work/good" "$work/out11"
expect "missing app sidecar" fail "$work/cli" "$work/missing" "$work/good" "$work/out12"

make_bundles "$work/no-deb" "$work/cli" "$work/cli" "echo run agsync uninstall"
rm "$work/no-deb/deb/"*.deb
expect "missing deb" fail "$work/cli" "$work/sidecar" "$work/no-deb" "$work/out13"

expect "bundle folder that does not exist" fail "$work/cli" "$work/sidecar" "$work/nowhere" "$work/out14"

mkdir -p "$work/relative"
make_bundles "$work/relative/bundles" "$work/cli" "$work/cli" "echo run agsync uninstall"
(cd "$work/relative" && "$script" "$work/cli" "$work/sidecar" bundles out) > /dev/null 2>&1 && echo "ok   relative bundle and output folders" || { echo "FAIL relative bundle and output folders"; failures=$((failures + 1)); }

exit "$failures"
