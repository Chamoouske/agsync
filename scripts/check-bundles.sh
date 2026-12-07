#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "usage: $0 <cli-artifact> <app-sidecar> <bundle-dir> <out-dir>" >&2
  exit 2
fi

cli=$1
sidecar=$2
bundle=$3
out=$4
check="$(cd "$(dirname "$0")" && pwd)/check-sidecar.sh"
mkdir -p "$out"

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    7z x -y -o"$out/nsis" "$bundle"/nsis/*-setup.exe > /dev/null
    msi=$(cygpath -w "$(ls "$bundle"/msi/*.msi)")
    msiexec //a "$msi" //qn TARGETDIR="$(cygpath -w "$out/msi")"
    test -f "$out/nsis/agsync-desktop.exe"
    test -f "$out/msi/PFiles/agsync/agsync-desktop.exe"
    "$check" "$cli" "$sidecar" "$out/nsis/agsync.exe" "$out/msi/PFiles/agsync/agsync.exe"
    exit 0
    ;;
esac

deb=$(ls "$bundle"/deb/*.deb)
dpkg-deb -x "$deb" "$out/deb"
test -x "$out/deb/usr/bin/agsync-desktop"
test -x "$out/deb/usr/bin/agsync"
dpkg-deb -e "$deb" "$out/deb-control"
grep -q "agsync uninstall" "$out/deb-control/prerm"
appimage=$(realpath "$(ls "$bundle"/appimage/*.AppImage)")
mkdir -p "$out/appimage"
(cd "$out/appimage" && "$appimage" --appimage-extract > /dev/null)
test -x "$out/appimage/squashfs-root/usr/bin/agsync"
"$check" "$cli" "$sidecar" "$out/deb/usr/bin/agsync" "$out/appimage/squashfs-root/usr/bin/agsync"
