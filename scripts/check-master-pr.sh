#!/usr/bin/env bash
set -euo pipefail

repo=$1
check_title="$(cd "$(dirname "$0")" && pwd)/check-conventional.sh"

checked=0
bad=0
while IFS= read -r line || [ -n "$line" ]; do
  [ -n "$line" ] || continue
  checked=$((checked + 1))
  head_repo=${line%%$'\t'*}
  line=${line#*$'\t'}
  head_ref=${line%%$'\t'*}
  line=${line#*$'\t'}
  number=${line%%$'\t'*}
  title=${line#*$'\t'}

  if [ "$head_repo" != "$repo" ]; then
    echo "::error::#$number: master only takes pull requests from branches of $repo, not ${head_repo:-a deleted fork}"
    bad=$((bad + 1))
  fi
  case "$head_ref" in
    stage | release/manifests-?*) ;;
    *)
      echo "::error::#$number: master only takes pull requests from stage or release/manifests-*, not $head_ref"
      bad=$((bad + 1))
      ;;
  esac
  if ! printf '%s\n' "$title" | "$check_title" > /dev/null; then
    echo "::error::#$number: the title is not a Conventional Commit, and a squash merge would use it: $title"
    bad=$((bad + 1))
  fi
done

if [ "$checked" -eq 0 ]; then
  echo "::error::no open pull request to master has this head commit"
  exit 1
fi
if [ "$bad" -gt 0 ]; then
  exit 1
fi
