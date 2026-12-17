#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
LABEL=${1:-before}
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" >"$ROOT/raw/native-build-$LABEL.out" 2>&1
cargo build --locked --manifest-path "$ROOT/client/Cargo.toml" >"$ROOT/raw/rust-build-$LABEL.out" 2>&1
: >"$ROOT/raw/rust-$LABEL.tsv"; : >"$ROOT/raw/rust-$LABEL.stderr"
if [[ "$LABEL" == before ]]; then : >"$ROOT/raw/native-before.tsv"; : >"$ROOT/raw/native-before.stderr"; fi
for CASE in $(tail -n +2 "$ROOT/inputs.tsv" | cut -f1 | uniq); do
 if [[ "$LABEL" == before ]]; then "$ROOT/native" "$ROOT" "$CASE" >>"$ROOT/raw/native-before.tsv" 2>>"$ROOT/raw/native-before.stderr"; fi
 "$ROOT/client/target/debug/t2274-paired" "$ROOT" "$CASE" >>"$ROOT/raw/rust-$LABEL.tsv" 2>>"$ROOT/raw/rust-$LABEL.stderr"
done
(cd "$ROOT"; sha256sum --check inputs.sha256) >"$ROOT/raw/hashes-$LABEL.out"
python3 "$ROOT/compare.py" "$LABEL"
