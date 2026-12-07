#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-master-pr.sh"
repo="Chamoouske/agsync"
failures=0

expect() {
  local name=$1 want=$2 input=$3 got=0
  printf '%s\n' "$input" | "$script" "$repo" > /dev/null 2>&1 || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

tab=$'\t'
promote="$repo${tab}stage${tab}180${tab}release: promote stage to master (2026-12-07)"
manifests="$repo${tab}release/manifests-v1.4.0${tab}181${tab}chore(release): changelog and manifests for v1.4.0"

expect "promote from stage" 0 "$promote"
expect "feature branch" 1 "$repo${tab}Chamoouske/per-108${tab}177${tab}ci: guard master"
expect "release manifests" 0 "$manifests"
expect "manifests prefix only" 1 "$repo${tab}release/manifests${tab}182${tab}chore(release): manifests"
expect "branch named like stage" 1 "$repo${tab}feature/stage${tab}183${tab}fix: thing"
expect "stage from a fork" 1 "someone/agsync${tab}stage${tab}184${tab}fix: thing"
expect "deleted fork" 1 "${tab}stage${tab}185${tab}fix: thing"
expect "stage with a bad title" 1 "$repo${tab}stage${tab}186${tab}Chore version graphify out"
expect "same head, one bad title" 1 "$(printf '%s\n%s' "$promote" "$repo${tab}stage${tab}177${tab}Chore version graphify out")"
expect "promote and manifests" 0 "$(printf '%s\n%s' "$promote" "$manifests")"
expect "no pull request" 1 ""

exit "$failures"
