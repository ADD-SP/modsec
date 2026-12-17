#!/usr/bin/env bash
set -euo pipefail
# Use a local repository containing the exact measured commit; no network.
ROOT=$(cd -- "$(dirname -- "$0")" && pwd)
REPO=${1:?local product repository required}
SHA=${2:-b23289e6502afcd9ecd9aa56220e2dfe5964bd8d}
LABEL=${3:-before}
WORK=$(mktemp -d /tmp/t2104-reproduction.XXXXXX)
git clone --shared --no-checkout "$REPO" "$WORK/source"
git -C "$WORK/source" checkout --detach "$SHA"
test "$(git -C "$WORK/source" rev-parse HEAD)" = "$SHA"
cp "$ROOT/client.rs" "$WORK/source/crates/modsec/examples/t2104_evidence.rs"
g++ -std=c++17 "$ROOT/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$WORK/native"
"$WORK/native" "$ROOT" >"$ROOT/native.raw.tsv" 2>"$ROOT/native.stderr.txt"
CARGO_TARGET_DIR="$WORK/target" cargo build --locked --manifest-path "$WORK/source/Cargo.toml" -p modsec --example t2104_evidence
"$WORK/target/debug/examples/t2104_evidence" "$ROOT" >"$ROOT/rust-$LABEL.raw.tsv" 2>"$ROOT/rust-$LABEL.stderr.txt"
# compare.py currently asserts BEFORE known answers. Do not run unchanged for AFTER.
if [[ "$LABEL" == before ]]; then python3 "$ROOT/compare.py"; fi
