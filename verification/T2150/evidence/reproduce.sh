#!/bin/bash
set -euo pipefail
source_tree=$1
expected=$2
label=$3
root=$(cd "$(dirname "$0")" && pwd)
actual=$(git -C "$source_tree" rev-parse HEAD)
test "$actual" = "$expected"
printf '%s\n' "$actual" > "$root/$label.revision"
cp "$root/client.rs" "$source_tree/crates/modsec/examples/t2150_pairs.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$source_tree/target-pairs" cargo build --manifest-path "$source_tree/Cargo.toml" --locked -p modsec --example t2150_pairs >"$root/$label.build.log" 2>&1
"$source_tree/target-pairs/debug/examples/t2150_pairs" "$root" >"$root/$label.rust.raw" 2>"$root/$label.rust.stderr"
g++ -std=c++17 -Wall -Wextra "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$source_tree/native-pairs" >"$root/$label.native-build.log" 2>&1
"$source_tree/native-pairs" "$root" >"$root/$label.native.raw" 2>"$root/$label.native.stderr"
