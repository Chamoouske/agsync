#!/usr/bin/env bash
set -euo pipefail

bin=${1:-target/debug/agsync}
out=${2:-docs/src/referencia/cli-help.md}

commands=(
  ""
  "init"
  "status"
  "diff"
  "apply"
  "rollback"
  "check"
  "hook"
  "hook install"
  "hook remove"
  "doctor"
  "schedule"
  "schedule install"
  "schedule remove"
  "schedule status"
  "migrate-legacy"
  "uninstall"
  "update"
  "secret"
  "secret set"
  "secret list"
  "validate"
  "mcp-run"
)

{
  echo "# Ajuda da CLI (gerada)"
  echo
  echo "Saída de \`agsync <comando> --help\`, gerada por \`docs/gen-cli-help.sh\`. Não edite à mão: rode o script depois de mudar a CLI. O CI falha se este arquivo estiver desatualizado."
  echo
  echo "O texto de ajuda da CLI é em inglês; a explicação de cada comando está em [Comandos](cli.md)."
  for cmd in "${commands[@]}"; do
    echo
    echo "## \`agsync${cmd:+ $cmd}\`"
    echo
    echo '```text'
    read -ra args <<< "$cmd"
    "$bin" "${args[@]}" --help | sed 's/agsync\.exe/agsync/g' | tr -d '\r'
    echo '```'
  done
} > "$out"
