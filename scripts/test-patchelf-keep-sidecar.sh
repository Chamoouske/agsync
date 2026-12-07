#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/patchelf-keep-sidecar.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

cat > "$work/patchelf" << 'EOF'
#!/usr/bin/env bash
printf '%s\n' "$@" > "$CALLS"
exit "${FAKE_EXIT:-0}"
EOF
chmod +x "$work/patchelf"
export REAL_PATCHELF="$work/patchelf" CALLS="$work/calls"
mkdir -p "$work/AppDir/usr/bin" "$work/AppDir/usr/lib" "$work/other"

check() {
  local name=$1 want_exit=$2 want_calls=$3 got=0
  shift 3
  rm -f "$CALLS"
  "$script" "$@" > /dev/null 2>&1 || got=$?
  local calls=""
  if [ -f "$CALLS" ]; then
    calls=$(cat "$CALLS")
  fi
  if [ "$got" = "$want_exit" ] && [ "$calls" = "$want_calls" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want_exit calls [$want_calls] got exit $got calls [$calls]"
    failures=$((failures + 1))
  fi
}

check "the sidecar keeps its bytes: no rpath is set on usr/bin/agsync" 0 "" \
  --set-rpath '$ORIGIN/../lib' "$work/AppDir/usr/bin/agsync"
check "the app still gets its rpath" 0 "$(printf '%s\n' --set-rpath '$ORIGIN/../lib' "$work/AppDir/usr/bin/agsync-desktop")" \
  --set-rpath '$ORIGIN/../lib' "$work/AppDir/usr/bin/agsync-desktop"
check "libraries still get their rpath" 0 "$(printf '%s\n' --set-rpath '$ORIGIN' "$work/AppDir/usr/lib/libfoo.so.1")" \
  --set-rpath '$ORIGIN' "$work/AppDir/usr/lib/libfoo.so.1"
check "an agsync outside usr/bin still gets its rpath" 0 "$(printf '%s\n' --set-rpath '$ORIGIN' "$work/other/agsync")" \
  --set-rpath '$ORIGIN' "$work/other/agsync"
check "reading the sidecar rpath goes to patchelf" 0 "$(printf '%s\n' --print-rpath "$work/AppDir/usr/bin/agsync")" \
  --print-rpath "$work/AppDir/usr/bin/agsync"
FAKE_EXIT=3 check "a patchelf failure is the wrapper failure" 3 "$(printf '%s\n' --set-rpath x "$work/AppDir/usr/lib/libfoo.so.1")" \
  --set-rpath x "$work/AppDir/usr/lib/libfoo.so.1"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
