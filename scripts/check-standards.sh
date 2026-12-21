#!/usr/bin/env bash
# Mechanical rules of TECHNICAL_STANDARDS.md, checked on the tracked files.
# usage: check-standards.sh [ROOT]   (default: the repository root)
#
# Rules (all lines are listed on failure):
#   unsafe-sem-safety   production Rust: `unsafe` needs a `// SAFETY:` comment in the 3 lines above
#   print-fora-da-cli   production Rust under crates/: no println!, eprintln!, print!, eprint!, dbg!
#   allow-sem-motivo    Rust: #[allow(..)] needs a `//` comment on the line or above, or `reason =`
#   todo-solto          TODO/FIXME in Rust, shell, JS, YAML or TOML: open an issue instead
#   console-na-ui       desktop UI (not mock.js): no console.* calls
#
# Production Rust = outside tests/, examples/, benches/, tests.rs and *_test(s).rs,
# and above the first `#[cfg(test)]` of the file.
#
# Old violations are kept in scripts/standards-allow.txt as "rule path max":
# more violations than max in that file fails; fewer asks to lower max.
set -euo pipefail

root=$(cd "${1:-$(dirname "$0")/..}" && pwd)
allow_file="$root/scripts/standards-allow.txt"

awk_rules='
function strip(s) { sub(/\/\/.*/, "", s); return s }
BEGIN { intest = 0 }
$0 ~ /^[[:space:]]*#\[cfg\(test\)\]/ { intest = 1 }
{
  line = $0
  code = strip(line)
  if (kind == "rs") {
    if (line ~ /SAFETY:|# Safety/) safety = NR
    if (prod && !intest && code ~ /(^|[^a-zA-Z0-9_])unsafe([^a-zA-Z0-9_]|$)/ && line !~ /^[[:space:]]*\/\//) {
      if (!(safety > 0 && NR - safety <= 3)) print "unsafe-sem-safety\t" F ":" NR ": " line
    }
    if (prod && !intest && crates && code ~ /(^|[^a-zA-Z0-9_])(println|eprintln|print|eprint|dbg)!/) {
      print "print-fora-da-cli\t" F ":" NR ": " line
    }
    if (code ~ /#!?\[allow\(/ && line !~ /\/\/|reason[[:space:]]*=/ && prev !~ /^[[:space:]]*\/\//) {
      print "allow-sem-motivo\t" F ":" NR ": " line
    }
  }
  if (todo && line ~ /(^|[^A-Za-z0-9_])(TODO|FIXME)([^A-Za-z0-9_]|$)/) print "todo-solto\t" F ":" NR ": " line
  if (ui && code ~ /console\.(log|debug|info|warn|error)\(/) print "console-na-ui\t" F ":" NR ": " line
  prev = line
}
'

violations=$(mktemp)
trap 'rm -f "$violations"' EXIT

while IFS= read -r file; do
  [ -f "$root/$file" ] || continue
  kind=other prod=0 crates=0 todo=0 ui=0
  case $file in
    scripts/check-standards.sh | scripts/test-check-standards.sh) continue ;;
    *.rs)
      kind=rs todo=1
      case $file in
        tests/* | */tests/* | examples/* | */examples/* | */benches/* | */tests.rs | tests.rs | *_test.rs | *_tests.rs) ;;
        *) prod=1 ;;
      esac
      case $file in crates/*) crates=1 ;; esac
      ;;
    *.sh | *.yml | *.yaml | *.toml) todo=1 ;;
    crates/agsync-desktop/ui/mock.js) ;;
    crates/agsync-desktop/ui/*.js) ui=1 todo=1 ;;
    *.js) todo=1 ;;
    *) continue ;;
  esac
  awk -v F="$file" -v kind="$kind" -v prod="$prod" -v crates="$crates" -v todo="$todo" -v ui="$ui" \
    "$awk_rules" "$root/$file" >> "$violations"
done < <(git -C "$root" ls-files --cached --others --exclude-standard)

failed=0
while IFS=$'\t' read -r group count; do
  rule=${group%% *}
  path=${group#* }
  max=0
  if [ -f "$allow_file" ]; then
    max=$(awk -v r="$rule" -v p="$path" '$1 == r && $2 == p { print $3 }' "$allow_file")
    max=${max:-0}
  fi
  if [ "$count" -gt "$max" ]; then
    echo "::error::$rule: $count in $path (allowed $max)"
    grep -F "$rule"$'\t'"$path:" "$violations" | cut -f2 || true
    failed=1
  elif [ "$count" -lt "$max" ]; then
    echo "::notice::$rule in $path: $count left, lower the number in scripts/standards-allow.txt from $max"
  fi
done < <(awk -F'\t' '{ split($2, a, ":"); n[$1 " " a[1]]++ } END { for (k in n) print k "\t" n[k] }' "$violations" | sort)

# An allowed entry whose file no longer has any violation must be removed.
if [ -f "$allow_file" ]; then
  while read -r rule path max _; do
    case ${rule:-} in '' | '#'*) continue ;; esac
    case ${max:-} in '' | *[!0-9]*) echo "::error::$allow_file: bad line for $rule $path"; failed=1; continue ;; esac
    if ! grep -qF "$rule"$'\t'"$path:" "$violations"; then
      echo "::notice::$rule $path has no violation left, remove it from scripts/standards-allow.txt"
    fi
  done < "$allow_file"
fi

if [ "$failed" -eq 0 ]; then
  echo "standards: ok"
fi
exit "$failed"
