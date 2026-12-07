#!/usr/bin/env bash
set -euo pipefail

real=${REAL_PATCHELF:-}
if [ -z "$real" ]; then
  parent=$(readlink -f "/proc/$PPID/exe" || true)
  real="$(dirname "${parent:-/nonexistent/x}")/patchelf"
  if [ -z "$parent" ] || [ ! -x "$real" ]; then
    echo "patchelf-keep-sidecar: no patchelf next to the parent process ${parent:-?}; set REAL_PATCHELF" >&2
    exit 1
  fi
fi

target=${*: -1}
case " $* " in
  *" --set-rpath "*)
    case $target in
      */usr/bin/agsync | usr/bin/agsync)
        echo "patchelf-keep-sidecar: kept $target as built, no rpath" >&2
        exit 0
        ;;
    esac
    ;;
esac
exec "$real" "$@"
