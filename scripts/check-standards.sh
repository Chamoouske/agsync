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
#   action-sem-sha      .github workflows and actions: an action not owned by GitHub is pinned by
#                       its full commit SHA, with the version in a comment (`@<sha> # v1.2.3`)
#
# Production Rust = outside tests/, examples/, benches/, tests.rs and *_test(s).rs,
# and outside a `#[cfg(test)] mod name {` block (to the end of the file). A
# `#[cfg(test)]` on a single fn or impl does not switch the rules off.
#
# Old violations are kept in scripts/standards-allow.txt as "rule path max":
# more violations than max in that file fails; fewer asks to lower max.
set -euo pipefail

root=$(cd "${1:-$(dirname "$0")/..}" && pwd)
allow_file="$root/scripts/standards-allow.txt"

awk_rules='
function strip(s) { gsub(/:\/\//, ":##", s); sub(/\/\/.*/, "", s); return s }
BEGIN { intest = 0; pending = 0 }
# `#[cfg(test)]` switches the rules off only when it opens a test module; on a single
# item (a fn, an impl) the rules stay on.
pending && $0 !~ /^[[:space:]]*(#\[|\/\/|$)/ {
  if ($0 ~ /^[[:space:]]*(pub(\([a-z]+\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z0-9_]+[[:space:]]*\{/) intest = 1
  pending = 0
}
$0 ~ /^[[:space:]]*#\[cfg\(test\)\]/ { pending = 1 }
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
    if (code ~ /(#!?\[allow\(|cfg_attr\([^]]*allow\()/ && line !~ /\/\/|reason[[:space:]]*=/ && prev !~ /^[[:space:]]*\/\//) {
      print "allow-sem-motivo\t" F ":" NR ": " line
    }
  }
  if (todo && line ~ /(^|[^A-Za-z0-9_])(TODO|FIXME)([^A-Za-z0-9_]|$)/) print "todo-solto\t" F ":" NR ": " line
  if (ui && code ~ /console\.[a-z]+\(/) print "console-na-ui\t" F ":" NR ": " line
  if (wf && line !~ /^[[:space:]]*#/ && match(line, /(^|[[:space:]{,])["\047]?uses["\047]?[[:space:]]*:[[:space:]]*/)) {
    rest = substr(line, RSTART + RLENGTH)
    ref = rest
    sub(/^["\047]/, "", ref)
    sub(/[[:space:]"\047,}].*/, "", ref)
    split(ref, parts, "/")
    owner = tolower(parts[1])
    if (ref !~ /^\.\.?\// && owner != "actions" && owner != "github") {
      pinned = split(ref, at, "@") == 2 && length(at[2]) == 40 && at[2] !~ /[^0-9a-f]/
      if (!pinned || rest !~ /#[[:space:]]*v[0-9]/) print "action-sem-sha\t" F ":" NR ": " line
    }
  }
  prev = line
}
'

violations=$(mktemp)
list=$(mktemp)
trap 'rm -f "$violations" "$list"' EXIT

# -z keeps names with accents as they are. A git failure or an empty list must fail:
# a check that looked at nothing cannot say "ok".
if ! git -C "$root" ls-files -z --cached --others --exclude-standard > "$list"; then
  echo "::error::git ls-files failed in $root; no file was checked"
  exit 1
fi
if [ ! -s "$list" ]; then
  echo "::error::no file to check in $root"
  exit 1
fi

while IFS= read -r -d '' file; do
  [ -f "$root/$file" ] || continue
  kind=other prod=0 crates=0 todo=0 ui=0 wf=0
  case $file in
    .github/workflows/*.yml | .github/workflows/*.yaml | .github/actions/*.yml | .github/actions/*.yaml) wf=1 ;;
  esac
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
  awk -v F="$file" -v kind="$kind" -v prod="$prod" -v crates="$crates" -v todo="$todo" -v ui="$ui" -v wf="$wf" \
    "$awk_rules" "$root/$file" >> "$violations"
done < "$list"

failed=0
while IFS=$'\t' read -r group count; do
  rule=${group%% *}
  path=${group#* }
  max=0
  if [ -f "$allow_file" ]; then
    max=$(awk -v r="$rule" -v p="$path" '$1 == r && $2 == p { print $3 }' "$allow_file")
    max=${max:-0}
    max=${max%$'\r'}
  fi
  if [ "$count" -gt "$max" ]; then
    echo "::error::$rule: $count in $path (allowed $max)"
    grep -F "$rule"$'\t'"$path:" "$violations" | cut -f2 || true
    failed=1
  elif [ "$count" -lt "$max" ]; then
    echo "::notice::$rule in $path: $count left, lower the number in scripts/standards-allow.txt from $max"
  fi
done < <(awk -F'\t' '{ split($2, a, ":"); n[$1 " " a[1]]++ } END { for (k in n) print k "\t" n[k] }' "$violations" | sort)

# A repeated entry would silently switch the rule off for the file.
if [ -f "$allow_file" ]; then
  dup=$(awk '$1 !~ /^#/ && NF >= 2 { print $1 " " $2 }' "$allow_file" | sort | uniq -d)
  if [ -n "$dup" ]; then
    echo "::error::$allow_file: repeated entry: $dup"
    failed=1
  fi
fi

# An allowed entry whose file no longer has any violation must be removed.
if [ -f "$allow_file" ]; then
  while read -r rule path max _; do
    max=${max%$'\r'}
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
