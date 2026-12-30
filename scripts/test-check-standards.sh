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

# #[cfg(test)] on one item does not switch the rules off; on a test module it does.
expect "cfg(test) on a fn keeps the rules on" 1 $core $'#[cfg(test)]\nfn helper() {}\nfn a() {\n    unsafe { f() };\n}'
expect "cfg(test) on a pub fn keeps the rules on" 1 $core $'#[cfg(test)]\npub fn helper() {}\nfn a() { println!("x"); }'
expect "cfg(test) on a mod with another attribute" 0 $core $'#[cfg(test)]\n#[allow(clippy::unwrap_used)] // tests\nmod t {\n    fn a() { unsafe { f() }; }\n}'
expect "cfg(test) on a pub(crate) mod" 0 $core $'#[cfg(test)]\npub(crate) mod t {\n    fn a() { unsafe { f() }; }\n}'

expect "cfg_attr allow without a reason" 1 $core '#[cfg_attr(test, allow(dead_code))]'
expect "any console method in the UI" 1 crates/agsync-desktop/ui/app.js 'console.table(x);'
expect "// inside a string does not hide the code" 1 $core 'let u = "https://x"; unsafe { f() };'
expect "accented file name is checked" 1 crates/agsync-core/src/ação.rs 'fn a() { println!("x"); }'
expect "repeated allow entry" 1 $core 'fn a() {}' $'unsafe-sem-safety x.rs 1\nunsafe-sem-safety x.rs 5'

expect "allowed entry without a number" 1 $core 'fn a() {}' 'unsafe-sem-safety x.rs'

wf=.github/workflows/a.yml
sha=d1527c8f67ef9af357290475d4af4b0fab8f12e0

expect "third-party action by tag" 1 $wf '      - uses: Swatinem/rust-cache@v2.9.3'
expect "third-party action by branch" 1 $wf '        uses: taiki-e/install-action@main'
expect "third-party action by short sha" 1 $wf '      - uses: Swatinem/rust-cache@d1527c8 # v2.9.3'
expect "third-party action without a ref" 1 $wf '      - uses: Swatinem/rust-cache'
expect "third-party action by sha and version" 0 $wf "      - uses: Swatinem/rust-cache@$sha # v2.9.3"
expect "third-party action by sha without version" 1 $wf "      - uses: Swatinem/rust-cache@$sha"
expect "quoted action by tag" 1 $wf '      - uses: "softprops/action-gh-release@v3"'
expect "quoted action by sha" 0 $wf "      - uses: 'o/a@$sha' # v1.0.0"
expect "action by tag in a flow mapping" 1 $wf '      - { name: x, uses: o/a@v1 }'
expect "action by tag with CRLF" 1 $wf $'      - uses: o/a@v1\r'
expect "action by sha with CRLF" 0 $wf "      - uses: o/a@$sha # v1.0.0"$'\r'
expect "reusable workflow of another repo by tag" 1 $wf '    uses: o/r/.github/workflows/x.yml@v1'
expect "composite action by tag" 1 .github/actions/x/action.yml '    - uses: o/a@v1'
expect "GitHub actions may use a tag" 0 $wf $'      - uses: actions/checkout@v7.0.1\n      - uses: github/codeql-action/init@v3'
expect "local workflow has no ref" 0 $wf '    uses: ./.github/workflows/ci.yml'
expect "commented-out action" 0 $wf '      # - uses: o/a@v1'
expect "uses outside .github is not a workflow" 0 docs/a.yml 'uses: o/a@v1'

# A git failure or no file at all must not read as "ok".
plain="$work/not-a-repo"
mkdir -p "$plain"
got=0
"$script" "$plain" > /dev/null 2>&1 || got=$?
if [ "$got" = 1 ]; then echo "ok   outside a git repo"; else echo "FAIL outside a git repo: want exit 1 got $got"; failures=$((failures + 1)); fi

empty="$work/empty-repo"
mkdir -p "$empty"
git -C "$empty" init -q
got=0
"$script" "$empty" > /dev/null 2>&1 || got=$?
if [ "$got" = 1 ]; then echo "ok   empty repo"; else echo "FAIL empty repo: want exit 1 got $got"; failures=$((failures + 1)); fi

exit "$failures"
