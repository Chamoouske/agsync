#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <cli-binary>" >&2
  exit 2
fi

cli=$1
if [ ! -f "$cli" ]; then
  echo "::error::CLI binary $cli not found"
  exit 1
fi

triple=${TARGET_TRIPLE:-$( (rustc -vV 2> /dev/null || true) | sed -n 's/^host: //p')}
if [ -z "$triple" ]; then
  echo "::error::could not tell the target triple; set TARGET_TRIPLE"
  exit 1
fi
ext=""
case $triple in
  *windows*) ext=.exe ;;
esac

dir=${SIDECAR_DIR:-"$(cd "$(dirname "$0")/.." && pwd)/crates/agsync-desktop/bin"}
mkdir -p "$dir"
dest="$dir/agsync-$triple$ext"
cp "$cli" "$dest"
chmod 755 "$dest"
echo "$dest"
