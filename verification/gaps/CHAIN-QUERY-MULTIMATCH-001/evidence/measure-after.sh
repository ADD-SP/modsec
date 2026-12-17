#!/bin/bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd); repo=$1; work=$2
sha=2fd83b883ecd6a90b9d0fe66d3c3461f61f41b3c
mkdir -p "$work"
git clone --quiet --shared --no-checkout "$repo" "$work/source"
git -C "$work/source" checkout --quiet --detach "$sha"
test "$(git -C "$work/source" rev-parse HEAD)" = "$sha"
test -z "$(git -C "$work/source" status --porcelain)"
{ git -C "$work/source" rev-parse HEAD; rustc --version; cargo --version; g++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; } > "$p/current-versions.txt"
cp "$p/evidence/client.rs" "$work/source/crates/modsec/examples/probe2135.rs"
CARGO_TARGET_DIR="$work/target" RUSTFLAGS='-D warnings' cargo build --locked --manifest-path "$work/source/Cargo.toml" -p modsec --example probe2135 > "$p/current-rust-build.log" 2>&1
g++ -std=c++17 -Wall -Wextra "$p/evidence/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native" > "$p/current-native-build.log" 2>&1
for f in "$p"/evidence/fixtures/*.conf; do
 n=$(basename "$f" .conf)
 "$work/target/debug/examples/probe2135" "$f" "$p/evidence/inputs.txt" > "$p/evidence/raw/production-$n.tsv" 2> "$p/evidence/raw/production-$n.stderr"
 "$work/native" "$f" "$p/evidence/inputs.txt" > "$p/evidence/raw/native-$n.tsv" 2> "$p/evidence/raw/native-$n.stderr"
done
sha256sum "$p"/evidence/fixtures/*.conf "$p/evidence/inputs.txt" > "$p/current-input-hashes.txt"
python3 "$p/analyze.py" > "$p/current-summary.txt"
