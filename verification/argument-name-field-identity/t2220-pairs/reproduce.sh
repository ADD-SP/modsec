#!/usr/bin/env bash
set -euo pipefail
# Usage: bash reproduce.sh CLEAN_SOURCE_DIR FULL_SHA before|after
p=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$1" && pwd)
sha=$2
label=$3
test "$(git -C "$root" rev-parse HEAD)" = "$sha"
test -z "$(git -C "$root" status --porcelain)"
printf '%s\n' "$sha" > "$p/$label.endpoint.txt"
# Add only this source client to disposable checkout. No product edits.
cp "$p/client.rs" "$root/crates/modsec/examples/t2220pairs.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2220-target cargo build --manifest-path "$root/Cargo.toml" --locked -p modsec --example t2220pairs > "$p/$label-build.log" 2>&1
c++ -std=c++17 "$p/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2220-native > "$p/native-build.log" 2>&1
for x in original1061 reduced1063 matrix; do
 /tmp/t2220-target/debug/examples/t2220pairs "$p/$x.conf" "$p/$x.tsv" > "$p/$x.$label.raw" 2> "$p/$x.$label.stderr"
 # Native BEFORE file is immutable for comparison; rerun only when absent.
 if ! test -f "$p/$x.native.raw"; then
 /tmp/t2220-native "$p/$x.conf" "$p/$x.tsv" > "$p/$x.native.raw" 2> "$p/$x.native.stderr"
 fi
done
python3 "$p/compare.py"
