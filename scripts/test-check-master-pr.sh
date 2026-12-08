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

expect_raw() {
  local name=$1 want=$2 got=0
  shift 2
  printf "$@" | "$script" "$repo" > /dev/null 2>&1 || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    failures=$((failures + 1))
  fi
}

expect_output() {
  local name=$1 needle=$2 input=$3 out
  out="$(printf '%s\n' "$input" | "$script" "$repo" 2>&1 || true)"
  if [[ "$out" == *"$needle"* ]]; then
    echo "ok   $name"
  else
    echo "FAIL $name: output lacks '$needle': $out"
    failures=$((failures + 1))
  fi
}

good="$repo${tab}stage${tab}177${tab}fix: thing"
bad="$repo${tab}stage${tab}178${tab}Chore version graphify out"

expect "bad pull request first, good second" 1 "$(printf '%s\n%s' "$bad" "$good")"
expect "good pull request first, bad second" 1 "$(printf '%s\n%s' "$good" "$bad")"
expect "good pull request alone is green" 0 "$good"
expect "three same-head pull requests, one feature branch" 1 "$(printf '%s\n%s\n%s' "$promote" "$manifests" "$repo${tab}Chamoouske/per-108${tab}190${tab}fix: thing")"
expect "feature branch with a good title" 1 "$repo${tab}feat/new-thing${tab}191${tab}feat: new thing"
expect "master as head" 1 "$repo${tab}master${tab}192${tab}fix: thing"
expect "stage with a trailing path" 1 "$repo${tab}stage/extra${tab}193${tab}fix: thing"
expect "manifests prefix with a trailing dash only" 1 "$repo${tab}release/manifests-${tab}194${tab}chore(release): manifests"
expect "other release branch" 1 "$repo${tab}release/v1.4.0${tab}196${tab}chore(release): v1.4.0"
expect "manifests from a fork" 1 "someone/agsync${tab}release/manifests-v1.4.0${tab}197${tab}chore(release): manifests"
expect "repo name differing by case" 1 "chamoouske/agsync${tab}stage${tab}198${tab}fix: thing"
expect "repo name with the same prefix" 1 "${repo}-fork${tab}stage${tab}199${tab}fix: thing"
expect "empty title" 1 "$repo${tab}stage${tab}200${tab}"
expect "title without a space after the colon" 1 "$repo${tab}stage${tab}201${tab}fix:thing"
expect "title with scope and breaking mark" 0 "$repo${tab}stage${tab}202${tab}feat(api)!: drop v1"
expect "title with a tab escaped by tsv" 1 "$repo${tab}stage${tab}203${tab}Bad\\ttitle"
expect "title with a colon in the description" 0 "$repo${tab}stage${tab}204${tab}fix: a: b"
expect "title with a leading space" 1 "$repo${tab}stage${tab}205${tab} fix: thing"
expect "line with too few fields" 1 "$repo${tab}stage"
expect "blank lines only" 1 "$(printf '\n\n')"
expect "blank lines between pull requests" 0 "$(printf '%s\n\n%s' "$promote" "$manifests")"
expect_raw "no trailing newline" 0 '%s' "$promote"
expect_raw "no trailing newline, bad branch" 1 '%s' "$repo${tab}feature/x${tab}1${tab}fix: thing"
expect_raw "no trailing newline on the second line" 1 '%s\n%s' "$promote" "$bad"
expect_raw "crlf line endings" 0 '%s\r\n%s\r\n' "$promote" "$manifests"
expect_raw "crlf with a feature branch" 1 '%s\r\n' "$repo${tab}feature/x${tab}1${tab}fix: thing"
expect_raw "empty stdin" 1 ''

expect_output "feature branch names the branch" "not Chamoouske/per-108" "$repo${tab}Chamoouske/per-108${tab}177${tab}ci: guard master"
expect_output "deleted fork is named" "a deleted fork" "${tab}stage${tab}185${tab}fix: thing"
expect_output "bad title is quoted" "Chore version graphify out" "$bad"
expect_output "errors carry the number" "#178:" "$bad"
expect_output "no pull request is explained" "no open pull request to master" ""

out="$(printf '%s\n%s\n' "$good" "$bad" | "$script" "$repo" 2>&1 || true)"
if [[ "$out" == *"#177:"* ]]; then
  echo "FAIL good pull request reported as an error: $out"
  failures=$((failures + 1))
else
  echo "ok   good pull request is not reported"
fi

exit "$failures"
