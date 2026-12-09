#!/usr/bin/env bash
set -euo pipefail

ref=${1-}

if [ "$ref" != "refs/heads/master" ]; then
  echo "::error::releases are only published from refs/heads/master, not ${ref:-an empty ref}; run the release workflow from master"
  exit 1
fi
