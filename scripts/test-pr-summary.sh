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
  'pequeno, 1 linhas mudadas \(\+1 -0\) em 1 arquivo' '\| core \| não' 'security-auditor:\*\* nenhum padrão sensível conhecido'
check "core file" crates/agsync-core/src/x.rs 'fn a() {}' '\| core \| sim \| `crates/agsync-core/src/x.rs`' 'security-auditor:\*\* nenhum padrão sensível conhecido'
check "secret module" crates/agsync-core/src/secret/key.rs 'fn a() {}' '\| segredo \| sim' 'security-auditor:\*\* sim.*segredo'
check "gitleaks config" .gitleaks.toml 'title = "x"' '\| segredo \| sim'
check "desktop IPC" crates/agsync-desktop/src/main.rs 'fn a() {}' '\| IPC do desktop \| sim' 'security-auditor:\*\* sim.*IPC'
check "agent config" crates/agsync-core/src/agent/claude.rs 'fn a() {}' '\| config dos agentes \| sim'
check "apply" src/apply.rs 'fn a() {}' '\| apply e rollback \| sim' 'security-auditor:\*\* sim'
check "dependencies" Cargo.lock 'x' '\| dependências \| sim' 'security-auditor:\*\* sim.*dependências'
check "CI" .github/workflows/ci.yml 'name: x' '\| CI e scripts \| sim' 'security-auditor:\*\* sim.*CI'
check "script" scripts/x.sh 'echo' '\| CI e scripts \| sim'
check "word secret in an added line" docs/a.md 'the token goes here' 'menção a segredo ou token \| sim \| 1 linha' 'security-auditor:\*\* sim.*menção'
check "git.rs asks for the audit" crates/agsync-core/src/git.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "mcp_run asks for the audit" crates/agsync-core/src/mcp_run/env.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "self_update asks for the audit" crates/agsync-core/src/self_update.rs 'fn a() {}' 'security-auditor:\*\* sim.*processos, git e rede'
check "build.rs asks for the audit" build.rs 'fn main() {}' 'security-auditor:\*\* sim'
check "mcp.rs asks for the audit" crates/agsync-core/src/mcp.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "background.rs asks for the audit" crates/agsync-core/src/background.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "host/wsl.rs asks for the audit" crates/agsync-core/src/host/wsl.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "which.rs asks for the audit" crates/agsync-core/src/which.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "compose.rs asks for the audit" crates/agsync-core/src/compose.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "validate.rs asks for the audit" crates/agsync-core/src/validate.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "desktop build.rs asks for the audit" crates/agsync-desktop/build.rs 'fn main() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "legacy/windows.rs asks for the audit" crates/agsync-core/src/legacy/windows.rs 'fn a() {}' '\| processos, git e rede \| sim' 'security-auditor:\*\* sim'
check "other host file stays unmarked" crates/agsync-core/src/host/other.rs 'fn a() {}' 'security-auditor:\*\* nenhum padrão sensível conhecido'
# Windows file systems refuse "|" in a name (Git Bash reports MINGW), so that case runs elsewhere.
case $(uname -s) in
  MINGW* | MSYS* | CYGWIN*) echo "skip a pipe in a file name (Windows)" ;;
  *) check "a pipe in a file name does not break the table" 'crates/agsync-core/src/a|b.rs' 'x' 'src/a\\\|b\.rs' ;;
esac
check "accented path keeps the ^ patterns" crates/agsync-core/src/secret/ação.rs 'x' '\| segredo \| sim'
check "no mention" docs/a.md 'plain words' 'menção a segredo ou token \| não'
check "big change" docs/big.md "$(seq 1 450)" 'grande, 450 linhas'
check "marker for the comment update" docs/a.md 'x' '^<!-- pr-summary -->$'

# A file moved out of secret/ still lights up "segredo".
repo="$work/moved"
mkdir -p "$repo/crates/agsync-core/src/secret"
git -C "$repo" init -q -b main
git -C "$repo" config user.email t@example.test
git -C "$repo" config user.name t
git -C "$repo" config core.autocrlf false
seq 1 30 > "$repo/crates/agsync-core/src/secret/key.rs"
git -C "$repo" add -A
git -C "$repo" commit -q -m base
git -C "$repo" checkout -q -b pr
mkdir -p "$repo/crates/agsync-core/src/elsewhere"
git -C "$repo" mv crates/agsync-core/src/secret/key.rs crates/agsync-core/src/elsewhere/key.rs
git -C "$repo" commit -q -m move
out=$(cd "$repo" && "$script" main pr)
if grep -qE '\| segredo \| sim' <<< "$out"; then echo "ok   a moved file still lights up segredo"; else echo "FAIL moved file"; failures=$((failures + 1)); fi

# A huge PR: head closing the pipe early used to end the script with 141.
repo="$work/huge"
mkdir -p "$repo/crates/agsync-core/src/gen"
git -C "$repo" init -q -b main
git -C "$repo" config user.email t@example.test
git -C "$repo" config user.name t
git -C "$repo" config core.autocrlf false
echo base > "$repo/base.txt"
git -C "$repo" add -A
git -C "$repo" commit -q -m base
git -C "$repo" checkout -q -b pr
for i in $(seq 1 3000); do : > "$repo/crates/agsync-core/src/gen/file-with-a-long-name-$i.rs"; done
git -C "$repo" add -A
git -C "$repo" commit -q -m many
got=0
(cd "$repo" && "$script" main pr > "$work/huge.out") || got=$?
if [ "$got" = 0 ] && grep -q 'e mais 2995' "$work/huge.out"; then echo "ok   3000 files"; else echo "FAIL 3000 files: exit $got"; failures=$((failures + 1)); fi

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
