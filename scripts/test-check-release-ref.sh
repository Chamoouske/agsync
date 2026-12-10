#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-release-ref.sh"
failures=0

expect() {
  local name=$1 want=$2 ref=$3 got=0
  "$script" "$ref" > /dev/null 2>&1 || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

expect_output() {
  local name=$1 needle=$2 ref=$3 out
  out="$("$script" "$ref" 2>&1 || true)"
  if [[ "$out" == *"$needle"* ]]; then
    echo "ok   $name"
  else
    echo "FAIL $name: output lacks '$needle': $out"
    failures=$((failures + 1))
  fi
}

expect "master" 0 "refs/heads/master"
expect "stage" 1 "refs/heads/stage"
expect "feature branch" 1 "refs/heads/Chamoouske/per-113"
expect "branch ending in master" 1 "refs/heads/feature/master"
expect "branch starting with master" 1 "refs/heads/master-old"
expect "tag named master" 1 "refs/tags/master"
expect "release tag" 1 "refs/tags/v1.4.0"
expect "bare master" 1 "master"
expect "pull request ref" 1 "refs/pull/1/merge"
expect "master with a trailing newline" 1 "refs/heads/master
"
expect "master with a trailing space" 1 "refs/heads/master "
expect "empty ref" 1 ""

got=0
"$script" > /dev/null 2>&1 || got=$?
if [ "$got" != 0 ]; then
  echo "ok   no argument"
else
  echo "FAIL no argument: want a failure"
  failures=$((failures + 1))
fi

expect_output "refusal names the ref" "refs/heads/stage" "refs/heads/stage"
expect_output "refusal is a workflow error" "::error::" "refs/heads/stage"

exit "$failures"
