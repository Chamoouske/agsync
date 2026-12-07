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

mkdir -p "$work/with space/AppDir/usr/bin"
check "the sidecar under a path with spaces keeps its bytes" 0 "" \
  --set-rpath '$ORIGIN/../lib' "$work/with space/AppDir/usr/bin/agsync"
check "the app under a path with spaces still gets its rpath" 0 "$(printf '%s\n' --set-rpath '$ORIGIN/../lib' "$work/with space/AppDir/usr/bin/agsync-desktop")" \
  --set-rpath '$ORIGIN/../lib' "$work/with space/AppDir/usr/bin/agsync-desktop"
check "a longer command line on the sidecar keeps its bytes" 0 "" \
  --force-rpath --set-rpath x "$work/AppDir/usr/bin/agsync"
check "a relative usr/bin/agsync keeps its bytes" 0 "" \
  --set-rpath x usr/bin/agsync
check "a sidecar rpath with no path goes to patchelf" 0 "$(printf '%s\n' --set-rpath x)" \
  --set-rpath x
check "a file inside an agsync directory in usr/bin still gets its rpath" 0 "$(printf '%s\n' --set-rpath x "$work/AppDir/usr/bin/agsync/helper")" \
  --set-rpath x "$work/AppDir/usr/bin/agsync/helper"

if [ "$(uname -s)" = Linux ] && [ -x /bin/bash ]; then
  unset REAL_PATCHELF
  mkdir -p "$work/parent" "$work/bare" "$work/pathbin"
  cp /bin/bash "$work/parent/bash"
  cp /bin/bash "$work/bare/bash"
  cp "$work/patchelf" "$work/parent/patchelf"
  cat > "$work/pathbin/patchelf" << 'PATCHELF'
#!/usr/bin/env bash
printf '%s\n' path "$@" > "$CALLS"
PATCHELF
  chmod +x "$work/pathbin/patchelf"

  via_parent() {
    local name=$1 parent=$2 want_exit=$3 want=$4 got="" got_exit=0
    shift 4
    rm -f "$CALLS"
    "$parent" -c '"$0" "$@"; exit $?' "$script" "$@" > /dev/null 2>&1 || got_exit=$?
    if [ -f "$CALLS" ]; then
      got=$(cat "$CALLS")
    fi
    if [ "$got_exit" = "$want_exit" ] && [ "$got" = "$want" ]; then
      echo "ok   $name"
    else
      echo "FAIL $name: want exit $want_exit [$want] got exit $got_exit [$got]"
      failures=$((failures + 1))
    fi
  }

  via_parent "without REAL_PATCHELF the patchelf next to the parent is used" "$work/parent/bash" 0 \
    "$(printf '%s\n' --set-rpath x "$work/AppDir/usr/lib/libfoo.so.1")" \
    --set-rpath x "$work/AppDir/usr/lib/libfoo.so.1"
  PATH="$work/pathbin:$PATH" via_parent "without REAL_PATCHELF or a sibling patchelf it fails instead of using another patchelf" "$work/bare/bash" 1 "" \
    --set-rpath x "$work/AppDir/usr/lib/libfoo.so.1"
  via_parent "without REAL_PATCHELF the sidecar still keeps its bytes" "$work/parent/bash" 0 "" \
    --set-rpath '$ORIGIN/../lib' "$work/AppDir/usr/bin/agsync"
fi

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
