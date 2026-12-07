#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
script="$root/crates/agsync-desktop/linux/prerm.sh"
config="$root/crates/agsync-desktop/tauri.conf.json"
failures=0

check() {
  if [ "$2" = 0 ]; then
    echo "ok   $1"
  else
    echo "FAIL $1${3:+: $3}"
    failures=$((failures + 1))
  fi
}

run() {
  out=$(sh "$script" "$@" 2>&1) && code=0 || code=$?
}

for action in remove; do
  run "$action"
  check "prerm $action exits 0" "$code" "exit $code"
  grep -q "agsync uninstall" <<< "$out" && found=0 || found=1
  check "prerm $action tells each user to run agsync uninstall" "$found" "[$out]"
done

run remove
out_err=$(sh "$script" remove 2>&1 >/dev/null) || true
[ -n "$out_err" ] && onerr=0 || onerr=1
check "prerm remove warns on stderr" "$onerr"
out_std=$(sh "$script" remove 2>/dev/null) || true
[ -z "$out_std" ] && nostd=0 || nostd=1
check "prerm remove leaves stdout empty" "$nostd" "[$out_std]"
grep -q "machine.toml" <<< "$out" && keeps=0 || keeps=1
check "prerm remove says machine.toml and the backups stay" "$keeps" "[$out]"
grep -q "backups" <<< "$out" && keepsb=0 || keepsb=1
check "prerm remove mentions the backups" "$keepsb" "[$out]"

run
check "prerm without arguments exits 0" "$code" "exit $code"
[ -z "$out" ] && quiet=0 || quiet=1
check "prerm without arguments says nothing" "$quiet" "[$out]"

for action in upgrade failed-upgrade deconfigure purge disappear; do
  run "$action" 1.0.0
  check "prerm $action exits 0" "$code" "exit $code"
  [ -z "$out" ] && quiet=0 || quiet=1
  check "prerm $action says nothing" "$quiet" "[$out]"
done

grep -q '"preRemoveScript": "linux/prerm.sh"' "$config" && wired=0 || wired=1
check "the deb bundle runs linux/prerm.sh before removing" "$wired"

exit "$failures"
