#!/usr/bin/env bash
# Markdown summary of a pull request for the reviewer: size, the sensitive areas
# it touches and whether it needs a security audit.
# usage: pr-summary.sh BASE HEAD     (any two revisions; diffs BASE...HEAD)
set -euo pipefail

base=${1:?usage: pr-summary.sh BASE HEAD}
head=${2:?usage: pr-summary.sh BASE HEAD}
range="$base...$head"

files=$(git diff --name-only "$range")
if [ -z "$files" ]; then
  echo "<!-- pr-summary -->"
  echo "### Resumo do PR"
  echo
  echo "Sem mudança de arquivos."
  exit 0
fi

# Added and removed lines; binary files show "-" and count as 0.
read -r added removed < <(git diff --numstat "$range" | awk '{ a += ($1 ~ /^[0-9]+$/ ? $1 : 0); r += ($2 ~ /^[0-9]+$/ ? $2 : 0) } END { print a + 0, r + 0 }')
total=$((added + removed))
nfiles=$(printf '%s\n' "$files" | wc -l | tr -d ' ')
if [ "$total" -lt 100 ]; then size=pequeno; elif [ "$total" -lt 400 ]; then size=médio; else size=grande; fi

# Added lines that talk about secrets, in any file.
mentions=$(git diff -U0 "$range" | grep -E '^\+' | grep -vE '^\+\+\+' | grep -ciE 'secret|token|password|credential|api[_-]?key' || true)

# area | path pattern (ERE)
areas=(
  "core|^crates/agsync-core/"
  "segredo|(^|/)(secret|redact|vault)(/|\\.rs$)|(^|/)acl\\.rs$|^\\.gitleaks\\.toml$"
  "IPC do desktop|^crates/agsync-desktop/(src/|ui/ipc\\.js|tauri\\.conf\\.json|capabilities)"
  "config dos agentes|^(crates|src|tests)/.*(/agent/|config|state\\.rs|atomic\\.rs)"
  "apply e rollback|(^|/)(apply|rollback|deliver)(\\.rs|/)"
  "dependências|(^|/)(Cargo\\.(toml|lock)|package(-lock)?\\.json|deny\\.toml)$"
  "CI e scripts|^\\.github/|^scripts/.*\\.sh$|^install\\.(sh|ps1)$"
)
# These areas call for the security-auditor.
audit_areas="segredo|IPC do desktop|config dos agentes|apply e rollback|dependências|CI e scripts"

echo "<!-- pr-summary -->"
echo "### Resumo do PR"
echo
echo "- **Tamanho:** $size, $total linhas mudadas (+$added -$removed) em $nfiles arquivo(s)."
echo
echo "| Área | Toca? | Arquivos |"
echo "|---|---|---|"
audit=""
for entry in "${areas[@]}"; do
  name=${entry%%|*}
  pattern=${entry#*|}
  hits=$(printf '%s\n' "$files" | grep -E "$pattern" || true)
  if [ -n "$hits" ]; then
    list=$(printf '%s\n' "$hits" | head -5 | sed 's/.*/`&`/' | paste -sd, - | sed 's/,/, /g')
    more=$(printf '%s\n' "$hits" | wc -l | tr -d ' ')
    [ "$more" -gt 5 ] && list="$list e mais $((more - 5))"
    echo "| $name | sim | $list |"
    case "|$audit_areas|" in *"|$name|"*) audit="$audit${audit:+, }$name" ;; esac
  else
    echo "| $name | não | |"
  fi
done
if [ "$mentions" -gt 0 ]; then
  echo "| menção a segredo ou token | sim | $mentions linha(s) adicionada(s) citam secret, token, password, credential ou api key |"
  audit="$audit${audit:+, }menção a segredo"
else
  echo "| menção a segredo ou token | não | |"
fi
echo
if [ -n "$audit" ]; then
  echo "- **security-auditor:** sim, por causa de: $audit."
else
  echo "- **security-auditor:** não é preciso, nenhuma área sensível foi tocada."
fi
