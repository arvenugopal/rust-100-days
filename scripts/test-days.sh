#!/usr/bin/env bash
# Compile and test every single-file lesson (days/day*/ and ai/ai*/), then run
# each program once. AI 12's output is also checked against Python if python3 exists.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
pass=0
for dir in days/day*/ ai/ai*/; do
  name="$(basename "$dir")"
  rustc --edition 2021 -D warnings --test "$dir/main.rs" -o "$out/${name}_test"
  "$out/${name}_test" -q > /dev/null
  rustc --edition 2021 -D warnings "$dir/main.rs" -o "$out/$name"
  "$out/$name" > "$out/$name.txt"
  pass=$((pass + 1))
done
if command -v python3 > /dev/null; then
  python3 ai/ai12/check.py < "$out/ai12.txt"
fi
echo "all $pass lessons compiled, tested and ran"
