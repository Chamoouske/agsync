#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-clippy-baseline.sh"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
echo 2 > "$dir/baseline"
failures=0

warning='src/a.rs:1:1: warning: used `unwrap()` on a `Result` value'
summary='warning: `agsync` (lib) generated 9 warnings'

expect() {
  local name=$1 want=$2 input=$3 got=0
  printf '%s\n' "$input" | "$script" "$dir/baseline" > /dev/null || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

expect "at the baseline" 0 "$(printf '%s\n%s' "$warning" "$warning")"
expect "below the baseline" 0 "$warning"
expect "one over the baseline" 1 "$(printf '%s\n%s\n%s' "$warning" "$warning" "$warning")"
expect "summary lines are not counted" 0 "$(printf '%s\n%s\n%s' "$warning" "$warning" "$summary")"
expect "clean output" 0 ""
expect "a build error fails" 1 "$(printf '%s\n' "$warning" 'error[E0425]: cannot find value `x` in this scope')"
expect "a located build error fails" 1 'src/a.rs:3:5: error[E0425]: cannot find value `x` in this scope'
expect "a build error alone fails" 1 'error: could not compile `agsync` (lib)'

for bad in "" "abc" "1.5" "-1"; do
  printf '%s\n' "$bad" > "$dir/bad"
  got=0
  printf '%s\n' "$warning" | "$script" "$dir/bad" > /dev/null || got=$?
  if [ "$got" = 1 ]; then
    echo "ok   baseline '$bad' fails"
  else
    echo "FAIL baseline '$bad': want exit 1 got $got"
    failures=$((failures + 1))
  fi
done

exit "$failures"
