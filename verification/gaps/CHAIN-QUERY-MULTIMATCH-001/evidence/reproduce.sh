#!/bin/bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd)
repo=$1
work=$2
mkdir -p "$work"
g++ -std=c++17 -Wall -Wextra "$p/evidence/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native"
for mode in before production; do
 if [ "$mode" = before ]; then sha=713dbad0855feb7da2ac977645851fe366d9b4f7; else sha=2fd83b883ecd6a90b9d0fe66d3c3461f61f41b3c; fi
 git clone --quiet --shared "$repo" "$work/$mode"
 git -C "$work/$mode" checkout --quiet --detach "$sha"
 test "$(git -C "$work/$mode" rev-parse HEAD)" = "$sha"
 test -z "$(git -C "$work/$mode" status --porcelain)"
 cp "$p/evidence/client.rs" "$work/$mode/crates/modsec/examples/probe2135.rs"
 CARGO_TARGET_DIR="$work/target-$mode" RUSTFLAGS='-D warnings' cargo build --locked --manifest-path "$work/$mode/Cargo.toml" -p modsec --example probe2135
 for f in "$p"/evidence/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 "$work/target-$mode/debug/examples/probe2135" "$f" "$p/evidence/inputs.txt" >"$p/evidence/raw/$mode-$n.tsv" 2>"$p/evidence/raw/$mode-$n.stderr"
 done
done
for f in "$p"/evidence/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 "$work/native" "$f" "$p/evidence/inputs.txt" >"$p/evidence/raw/native-$n.tsv" 2>"$p/evidence/raw/native-$n.stderr"
done
python3 "$p/analyze.py"
