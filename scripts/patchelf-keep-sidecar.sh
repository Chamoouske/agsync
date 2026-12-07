#!/usr/bin/env bash
set -euo pipefail

real=${REAL_PATCHELF:-}
if [ -z "$real" ]; then
  real="$(dirname "$(readlink -f "/proc/$PPID/exe")")/patchelf"
  if [ ! -x "$real" ]; then
    real=patchelf
  fi
fi

if [ "$#" -eq 3 ] && [ "$1" = --set-rpath ]; then
  case $3 in
    */usr/bin/agsync) exit 0 ;;
  esac
fi
exec "$real" "$@"
