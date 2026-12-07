#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "usage: $0 <cli-artifact> <sidecar>..." >&2
  exit 2
fi

cli=$1
shift

if [ ! -f "$cli" ]; then
  echo "::error::CLI artifact $cli not found"
  exit 1
fi
want=$(sha256sum < "$cli" | cut -d ' ' -f 1)
echo "$want  $cli"

status=0
for sidecar in "$@"; do
  if [ ! -f "$sidecar" ]; then
    echo "::error::sidecar $sidecar not found"
    status=1
    continue
  fi
  got=$(sha256sum < "$sidecar" | cut -d ' ' -f 1)
  echo "$got  $sidecar"
  if [ "$got" != "$want" ]; then
    echo "::error::sidecar $sidecar is not the CLI artifact $cli"
    status=1
  fi
done
exit "$status"
