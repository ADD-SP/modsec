#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
# Supply a local repository containing both exact commit objects. No network access.
repo=${1:?local source repository required}
for pair in before:2ffe881383ac63e88028a931505c3ae095dae9bf after:740c33acc01b4ed860ee20a0f6e7f40b474c674c; do
 name=${pair%%:*}; sha=${pair#*:}; source=/tmp/t1706-$name; target=/tmp/t1706-target-$name
 mkdir -p "$source" "$root/rust-raw/$name"
 git -C "$repo" archive "$sha" | tar -x -C "$source"
 mkdir -p "$source/crates/modsec/examples"
 cp "$root/rust_client.rs" "$source/crates/modsec/examples/t1706_operand.rs"
 (cd "$source"; CARGO_TARGET_DIR="$target" RUSTFLAGS='-D warnings' cargo build --offline --locked -p modsec --example t1706_operand) > "$root/rust-raw/$name/build.txt" 2>&1
 : > "$root/rust-raw/$name/run-status.txt"
 for f in "$root"/rules/*.conf; do
  case_name=$(basename "$f" .conf)
  if "$target/debug/examples/t1706_operand" "$f" "$root/inputs.txt" > "$root/rust-raw/$name/$case_name.txt" 2>&1; then status=0; else status=$?; fi
  printf '%s %s\n' "$case_name" "$status" >> "$root/rust-raw/$name/run-status.txt"
  if [[ "$case_name" == fresh_literal ]]; then [[ "$status" == 3 ]]; else [[ "$status" == 0 ]]; fi
 done
done
python3 "$root/compare-rust.py"
