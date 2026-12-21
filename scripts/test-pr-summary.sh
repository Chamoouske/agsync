#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/pr-summary.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

# summary FILE_PATH CONTENT -> markdown of a PR that adds that one file to a base commit
summary() {
  local path=$1 content=$2 repo="$work/repo"
  rm -rf "$repo"
  mkdir -p "$repo"
  git -C "$repo" init -q -b main
  git -C "$repo" config user.email t@example.test
  git -C "$repo" config user.name t
  git -C "$repo" config core.autocrlf false
  echo base > "$repo/base.txt"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m base
  git -C "$repo" checkout -q -b pr
  mkdir -p "$(dirname "$repo/$path")"
  printf '%s\n' "$content" > "$repo/$path"
  git -C "$repo" add -A
  git -C "$repo" commit -q -m change
  (cd "$repo" && "$script" main pr)
}

# check NAME PATH CONTENT PATTERN...   every PATTERN must be a line of the summary
check() {
  local name=$1 path=$2 content=$3 out pattern ok=1
  shift 3
  out=$(summary "$path" "$content")
  for pattern in "$@"; do
    if ! grep -qE -- "$pattern" <<< "$out"; then
      echo "FAIL $name: missing /$pattern/"
      ok=0
    fi
  done
  if [ "$ok" = 1 ]; then echo "ok   $name"; else printf '%s\n' "$out"; failures=$((failures + 1)); fi
}

check "docs only: small, no audit" docs/a.md 'words' \
  'pequeno, 1 linhas mudadas \(\+1 -0\) em 1 arquivo' '\| core \| não' 'security-auditor:\*\* não é preciso'
check "core file" crates/agsync-core/src/x.rs 'fn a() {}' '\| core \| sim \| `crates/agsync-core/src/x.rs`' 'security-auditor:\*\* não é preciso'
check "secret module" crates/agsync-core/src/secret/key.rs 'fn a() {}' '\| segredo \| sim' 'security-auditor:\*\* sim.*segredo'
check "gitleaks config" .gitleaks.toml 'title = "x"' '\| segredo \| sim'
check "desktop IPC" crates/agsync-desktop/src/main.rs 'fn a() {}' '\| IPC do desktop \| sim' 'security-auditor:\*\* sim.*IPC'
check "agent config" crates/agsync-core/src/agent/claude.rs 'fn a() {}' '\| config dos agentes \| sim'
check "apply" src/apply.rs 'fn a() {}' '\| apply e rollback \| sim' 'security-auditor:\*\* sim'
check "dependencies" Cargo.lock 'x' '\| dependências \| sim' 'security-auditor:\*\* sim.*dependências'
check "CI" .github/workflows/ci.yml 'name: x' '\| CI e scripts \| sim' 'security-auditor:\*\* sim.*CI'
check "script" scripts/x.sh 'echo' '\| CI e scripts \| sim'
check "word secret in an added line" docs/a.md 'the token goes here' 'menção a segredo ou token \| sim \| 1 linha' 'security-auditor:\*\* sim.*menção'
check "no mention" docs/a.md 'plain words' 'menção a segredo ou token \| não'
check "big change" docs/big.md "$(seq 1 450)" 'grande, 450 linhas'
check "marker for the comment update" docs/a.md 'x' '^<!-- pr-summary -->$'

# no change at all
repo="$work/same"
mkdir -p "$repo"
git -C "$repo" init -q -b main
git -C "$repo" config user.email t@example.test
git -C "$repo" config user.name t
git -C "$repo" config core.autocrlf false
echo a > "$repo/a"
git -C "$repo" add -A
git -C "$repo" commit -q -m a
out=$(cd "$repo" && "$script" main main)
if grep -q 'Sem mudança de arquivos' <<< "$out"; then echo "ok   no change"; else echo "FAIL no change"; failures=$((failures + 1)); fi

exit "$failures"
