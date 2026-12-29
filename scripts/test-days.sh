#!/usr/bin/env bash
# Compile and test every days/dayNNN/main.rs, then run each program once.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
pass=0
for dir in days/day*/; do
  day="$(basename "$dir")"
  rustc --edition 2021 -D warnings --test "$dir/main.rs" -o "$out/${day}_test"
  "$out/${day}_test" -q > /dev/null
  rustc --edition 2021 -D warnings "$dir/main.rs" -o "$out/$day"
  "$out/$day" > /dev/null
  pass=$((pass + 1))
done
echo "all $pass days compiled, tested and ran"
