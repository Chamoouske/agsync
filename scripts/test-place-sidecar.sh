#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/place-sidecar.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

check() {
  local name=$1
  shift
  if "$@"; then
    echo "ok   $name"
  else
    echo "FAIL $name"
    failures=$((failures + 1))
  fi
}

printf 'cli build 1' > "$work/agsync-x86_64-unknown-linux-musl"
chmod 644 "$work/agsync-x86_64-unknown-linux-musl"

out=$(SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/agsync-x86_64-unknown-linux-musl")
check "linux prints the sidecar path" [ "$out" = "$work/bin/agsync-x86_64-unknown-linux-gnu" ]
check "linux copies the same bytes" cmp -s "$work/agsync-x86_64-unknown-linux-musl" "$work/bin/agsync-x86_64-unknown-linux-gnu"
if [ "$(uname -s)" = Linux ]; then
  check "linux sidecar is executable" [ -x "$work/bin/agsync-x86_64-unknown-linux-gnu" ]
fi

out=$(SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-pc-windows-msvc "$script" "$work/agsync-x86_64-unknown-linux-musl")
check "windows sidecar ends in .exe" [ "$out" = "$work/bin/agsync-x86_64-pc-windows-msvc.exe" ]
check "windows copies the same bytes" cmp -s "$work/agsync-x86_64-unknown-linux-musl" "$work/bin/agsync-x86_64-pc-windows-msvc.exe"

printf 'cli build 2' > "$work/newer"
SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/newer" > /dev/null
check "replaces an older sidecar" cmp -s "$work/newer" "$work/bin/agsync-x86_64-unknown-linux-gnu"

got=0
SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/missing" > /dev/null 2>&1 || got=$?
check "missing cli fails" [ "$got" = 1 ]

got=0
"$script" > /dev/null 2>&1 || got=$?
check "no arguments is a usage error" [ "$got" = 2 ]

printf 'a\0b\377' > "$work/binary"
SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/binary" > /dev/null
check "binary content is preserved" cmp -s "$work/binary" "$work/bin/agsync-x86_64-unknown-linux-gnu"

out=$(SIDECAR_DIR="$work/a/b/c" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/binary")
check "creates a missing nested sidecar dir" [ -f "$work/a/b/c/agsync-x86_64-unknown-linux-gnu" ]
check "nested dir prints the sidecar path" [ "$out" = "$work/a/b/c/agsync-x86_64-unknown-linux-gnu" ]

mkdir -p "$work/with space/bin dir"
cp "$work/binary" "$work/with space/cli bin"
out=$(SIDECAR_DIR="$work/with space/bin dir" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/with space/cli bin")
check "paths with spaces are copied" cmp -s "$work/binary" "$work/with space/bin dir/agsync-x86_64-unknown-linux-gnu"
check "paths with spaces are printed intact" [ "$out" = "$work/with space/bin dir/agsync-x86_64-unknown-linux-gnu" ]

out=$(SIDECAR_DIR="$work/bin" TARGET_TRIPLE=aarch64-pc-windows-msvc "$script" "$work/binary")
check "windows arm64 sidecar ends in .exe" [ "$out" = "$work/bin/agsync-aarch64-pc-windows-msvc.exe" ]

out=$(SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-apple-darwin "$script" "$work/binary")
check "non-windows sidecar has no extension" [ "$out" = "$work/bin/agsync-x86_64-apple-darwin" ]

if command -v rustc > /dev/null 2>&1; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  ext=""
  case $host in *windows*) ext=.exe ;; esac
  out=$(env -u TARGET_TRIPLE SIDECAR_DIR="$work/host" "$script" "$work/binary")
  check "unset TARGET_TRIPLE falls back to the rustc host" [ "$out" = "$work/host/agsync-$host$ext" ]
  check "host fallback copies the same bytes" cmp -s "$work/binary" "$work/host/agsync-$host$ext"
fi

out=$(env TARGET_TRIPLE=x86_64-unknown-linux-gnu SIDECAR_DIR="$work/over" "$script" "$work/binary")
check "TARGET_TRIPLE overrides the host" [ "$out" = "$work/over/agsync-x86_64-unknown-linux-gnu" ]

mkdir -p "$work/tree/scripts"
cp "$script" "$work/tree/scripts/place-sidecar.sh"
out=$(env -u SIDECAR_DIR TARGET_TRIPLE=x86_64-unknown-linux-gnu bash "$work/tree/scripts/place-sidecar.sh" "$work/binary")
check "default dir is crates/agsync-desktop/bin under the repo root" [ "$out" = "$work/tree/crates/agsync-desktop/bin/agsync-x86_64-unknown-linux-gnu" ]
check "default dir receives the copy" cmp -s "$work/binary" "$work/tree/crates/agsync-desktop/bin/agsync-x86_64-unknown-linux-gnu"

got=0
SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/binary" "$work/newer" > /dev/null 2>&1 || got=$?
check "extra arguments are a usage error" [ "$got" = 2 ]

got=0
SIDECAR_DIR="$work/bin" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work" > /dev/null 2>&1 || got=$?
check "a directory as cli fails" [ "$got" = 1 ]

got=0
SIDECAR_DIR="$work/none" TARGET_TRIPLE=x86_64-unknown-linux-gnu "$script" "$work/missing" > /dev/null 2>&1 || got=$?
check "missing cli creates no sidecar" [ ! -e "$work/none/agsync-x86_64-unknown-linux-gnu" ]

mkdir -p "$work/norustc"
got=0
env -u TARGET_TRIPLE PATH="$work/norustc:/usr/bin:/bin" SIDECAR_DIR="$work/norustc-bin" bash "$script" "$work/binary" > "$work/norustc.out" 2>&1 || got=$?
if command -v rustc > /dev/null 2>&1 && PATH="$work/norustc:/usr/bin:/bin" command -v rustc > /dev/null 2>&1; then
  echo "skip without rustc: rustc is in /usr/bin or /bin"
else
  check "without rustc asks for TARGET_TRIPLE" grep -q "set TARGET_TRIPLE" "$work/norustc.out"
  check "without rustc exits 1" [ "$got" = 1 ]
fi

exit "$failures"
