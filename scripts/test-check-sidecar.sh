#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-sidecar.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

printf 'cli build 1' > "$work/cli"
printf 'cli build 1' > "$work/same"
printf 'cli build 1' > "$work/same-too"
printf 'cli build 2' > "$work/other"
: > "$work/empty"

expect() {
  local name=$1 want=$2 got=0
  shift 2
  "$script" "$@" > /dev/null 2>&1 || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

expect "same bytes" 0 "$work/cli" "$work/same"
expect "every sidecar matches" 0 "$work/cli" "$work/same" "$work/same-too"
expect "different bytes" 1 "$work/cli" "$work/other"
expect "one of two differs" 1 "$work/cli" "$work/same" "$work/other"
expect "empty sidecar" 1 "$work/cli" "$work/empty"
expect "missing sidecar" 1 "$work/cli" "$work/missing"
expect "missing cli artifact" 1 "$work/missing" "$work/same"
expect "no sidecar given" 2 "$work/cli"
expect "no arguments" 2

message=$("$script" "$work/cli" "$work/other" 2>&1 || true)
if grep -q "$work/other" <<< "$message"; then
  echo "ok   mismatch names the sidecar"
else
  echo "FAIL mismatch names the sidecar: got '$message'"
  failures=$((failures + 1))
fi

printf 'a\0b\377' > "$work/bin1"
cp "$work/bin1" "$work/bin2"
mkdir -p "$work/with space"
cp "$work/bin1" "$work/with space/cli bin"
cp "$work/bin1" "$work/with space/side car"
printf 'a\0b\376' > "$work/bin3"
: > "$work/empty2"
mkdir -p "$work/dir"

expect "binary content with NUL bytes matches" 0 "$work/bin1" "$work/bin2"
expect "binary content differing in one byte" 1 "$work/bin1" "$work/bin3"
expect "paths with spaces match" 0 "$work/with space/cli bin" "$work/with space/side car"
expect "path with spaces mismatch" 1 "$work/with space/cli bin" "$work/bin3"
expect "same file against itself" 0 "$work/cli" "$work/cli"
expect "empty cli against empty sidecar" 0 "$work/empty" "$work/empty2"
expect "empty cli against non-empty sidecar" 1 "$work/empty" "$work/cli"
expect "directory as sidecar" 1 "$work/cli" "$work/dir"
expect "directory as cli artifact" 1 "$work/dir" "$work/cli"
expect "missing first sidecar still fails with a good second" 1 "$work/cli" "$work/missing" "$work/same"
expect "missing last sidecar after a good one" 1 "$work/cli" "$work/same" "$work/missing"
expect "mismatch first, match last still fails" 1 "$work/cli" "$work/other" "$work/same"

if command -v cygpath > /dev/null; then
  backslash_cli=$(cygpath -w "$work/cli")
else
  backslash_cli="$work/back\\slash"
  cp "$work/cli" "$backslash_cli"
fi
expect "cli path with a backslash matches" 0 "$backslash_cli" "$work/same"
expect "sidecar path with a backslash matches" 0 "$work/cli" "$backslash_cli"
expect "cli path with a backslash still catches a mismatch" 1 "$backslash_cli" "$work/other"

message=$("$script" "$work/cli" "$work/missing" "$work/same" 2>&1 || true)
if grep -q "$work/same" <<< "$message"; then
  echo "ok   keeps checking after a missing sidecar"
else
  echo "FAIL keeps checking after a missing sidecar: got '$message'"
  failures=$((failures + 1))
fi

message=$("$script" "$work/cli" "$work/same" 2>&1 || true)
want=$(sha256sum "$work/cli" | cut -d ' ' -f 1)
if [ "$(grep -c "^$want  " <<< "$message")" = 2 ] && ! grep -q '::error::' <<< "$message"; then
  echo "ok   success prints both hashes and no error"
else
  echo "FAIL success prints both hashes and no error: got '$message'"
  failures=$((failures + 1))
fi

message=$("$script" "$work/cli" "$work/missing" 2>&1 || true)
if grep -q "::error::.*$work/missing" <<< "$message"; then
  echo "ok   missing sidecar emits a github error annotation"
else
  echo "FAIL missing sidecar emits a github error annotation: got '$message'"
  failures=$((failures + 1))
fi

message=$("$script" "$work/missing" "$work/same" 2>&1 || true)
if grep -q "::error::.*$work/missing" <<< "$message"; then
  echo "ok   missing cli names the artifact"
else
  echo "FAIL missing cli names the artifact: got '$message'"
  failures=$((failures + 1))
fi

exit "$failures"
