#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:-$(mktemp -d /tmp/ordinary-explicit-pass.XXXXXX)}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-explicit-pass/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example ordinary_explicit_pass > "$out/build.raw" 2>&1
# Cargo's inherited target location is used; no cache or flags are replaced.
target_dir=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
for input in verification/ordinary-explicit-pass/inputs/*.conf; do
  name=$(basename "$input" .conf)
  for mode in default structured; do
    "$out/native" "$input" "$mode" > "$out/$name-$mode.raw"
  done
  "$target_dir/debug/examples/ordinary_explicit_pass" "$input" > "$out/after-$name.raw"
  cp "verification/ordinary-explicit-pass/evidence/before-$name.raw" "$out/before-$name.raw"
done
python3 verification/ordinary-explicit-pass/compare.py "$out" > "$out/comparison.json"
printf 'Evidence: %s\n' "$out"
