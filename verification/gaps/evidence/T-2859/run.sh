#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
BIN=$(mktemp -d /tmp/t2859.XXXXXX)
trap 'rm -rf "$BIN"' EXIT
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$BIN/native"
cargo build --locked --manifest-path "$ROOT/client/Cargo.toml"
: > "$ROOT/raw/native.tsv"
: > "$ROOT/raw/native.stderr"
: > "$ROOT/raw/rust-after.tsv"
: > "$ROOT/raw/rust-after.stderr"
while read -r CASE; do
    "$BIN/native" "$ROOT" "$CASE" >> "$ROOT/raw/native.tsv" 2>> "$ROOT/raw/native.stderr"
    "$ROOT/client/target/debug/t2859-paired" "$ROOT" "$CASE" >> "$ROOT/raw/rust-after.tsv" 2>> "$ROOT/raw/rust-after.stderr"
done < <(tail -n +2 "$ROOT/inputs.tsv" | cut -f1 | uniq)
(cd "$ROOT"; sha256sum --check inputs.sha256)
python3 "$ROOT/check.py"
