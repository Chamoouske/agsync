#!/usr/bin/env bash
# Reads `cargo clippy --message-format=short` output on stdin and compares the
# number of warnings with the number in the baseline file ($1). More warnings
# than the baseline fails; fewer asks to lower the baseline. Lints that are
# still `warn` cannot fail the build, so this stops the count from growing
# until they become `deny`.
set -euo pipefail

baseline_file=${1:?usage: check-clippy-baseline.sh BASELINE_FILE}
baseline=$(tr -d '[:space:]' < "$baseline_file")

count=0
while IFS= read -r line || [ -n "$line" ]; do
  if [[ "$line" =~ \.rs:[0-9]+:[0-9]+:\ warning ]]; then
    echo "$line"
    count=$((count + 1))
  fi
done

echo "clippy warnings: $count (baseline $baseline)"
if [ "$count" -gt "$baseline" ]; then
  echo "::error::$((count - baseline)) new clippy warning(s); fix them, do not raise the baseline"
  exit 1
fi
if [ "$count" -lt "$baseline" ]; then
  echo "::notice::fewer warnings than the baseline; set $baseline_file to $count"
fi
