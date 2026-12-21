#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-standards.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

# expect NAME WANT_EXIT FILE_PATH FILE_CONTENT [ALLOW_FILE_CONTENT]
expect() {
  local name=$1 want=$2 path=$3 content=$4 allow=${5:-} got=0
  local repo="$work/repo"
  rm -rf "$repo"
  mkdir -p "$repo/scripts" "$(dirname "$repo/$path")"
  git -C "$repo" init -q
  printf '%s\n' "$content" > "$repo/$path"
  [ -n "$allow" ] && printf '%s\n' "$allow" > "$repo/scripts/standards-allow.txt"
  "$script" "$repo" > "$work/out" 2>&1 || got=$?
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: want exit $want got $got"
    cat "$work/out"
    failures=$((failures + 1))
  fi
}

core=crates/agsync-core/src/a.rs

expect "clean file" 0 $core 'fn main() {}'

expect "unsafe without SAFETY" 1 $core $'fn a() {\n    unsafe { f() };\n}'
expect "unsafe with SAFETY above" 0 $core $'fn a() {\n    // SAFETY: f has no preconditions.\n    unsafe { f() };\n}'
expect "unsafe in a test module" 0 $core $'#[cfg(test)]\nmod t {\n    fn a() { unsafe { f() }; }\n}'
expect "unsafe in tests/" 0 tests/a.rs 'fn a() { unsafe { f() }; }'
expect "unsafe only in a comment" 0 $core '// an unsafe idea'
expect "unsafe within the allowed number" 0 $core $'fn a() {\n    unsafe { f() };\n}' "unsafe-sem-safety $core 1"
expect "unsafe above the allowed number" 1 $core $'fn a() {\n    unsafe { f() };\n    unsafe { g() };\n}' "unsafe-sem-safety $core 1"

expect "println in core" 1 $core 'fn a() { println!("x"); }'
expect "eprintln in core" 1 $core 'fn a() { eprintln!("x"); }'
expect "dbg in core" 1 $core 'fn a() { dbg!(1); }'
expect "println in the CLI" 0 src/main.rs 'fn a() { println!("x"); }'
expect "println in a core test module" 0 $core $'#[cfg(test)]\nmod t {\n    fn a() { println!("x"); }\n}'
expect "println in an integration test" 0 tests/a.rs 'fn a() { println!("x"); }'

expect "allow without a reason" 1 $core '#[allow(dead_code)]'
expect "allow with a trailing comment" 0 $core '#[allow(dead_code)] // used by the tests'
expect "allow with a comment above" 0 $core $'// used by the tests\n#[allow(dead_code)]'
expect "allow with reason" 0 $core '#[allow(dead_code, reason = "used by the tests")]'
expect "inner allow without a reason" 1 tests/a.rs '#![allow(dead_code)]'

expect "TODO in Rust" 1 $core '// TODO: later'
expect "FIXME in a script" 1 scripts/x.sh '# FIXME'
expect "TODO inside a word" 0 $core 'let todo_list = 1;'

expect "console.log in the UI" 1 crates/agsync-desktop/ui/app.js 'console.log(x);'
expect "console.info in the mock" 0 crates/agsync-desktop/ui/mock.js 'console.info(x);'

expect "allowed entry without a number" 1 $core 'fn a() {}' 'unsafe-sem-safety x.rs'

exit "$failures"
