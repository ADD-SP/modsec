#!/bin/sh
# EVIDENCE_ROOT and clean disposable source checkout; never primary source.
set -eu
ROOT=$(realpath "$1")
SOURCE=$(realpath "$2")
test "$(git -C "$SOURCE" rev-parse HEAD)" = 7ae2dc3370978aef3d25a5dcff2f13ff674617d0
test -z "$(git -C "$SOURCE" status --porcelain)"
cp "$ROOT/pairs/client.rs" "$SOURCE/crates/modsec/examples/t2307_pair.rs"
c++ -std=c++17 "$ROOT/pairs/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" > "$ROOT/native-build.log" 2>&1
# Inherit the warmed Cargo target when configured; do not remove existing artifacts.
TARGET=${CARGO_TARGET_DIR:-$SOURCE/target}
CARGO_TARGET_DIR="$TARGET" cargo build --locked -p modsec --example t2307_pair --manifest-path "$SOURCE/Cargo.toml" > "$ROOT/rust-build.log" 2>&1
for v in nested flat altered; do
 "$ROOT/native" "$ROOT/pairs/$v" > "$ROOT/pairs/$v/native-production.raw" 2> "$ROOT/pairs/$v/native-production.stderr"
 "$TARGET/debug/examples/t2307_pair" "$ROOT/pairs/$v" > "$ROOT/pairs/$v/rust-production.raw" 2> "$ROOT/pairs/$v/rust-production.stderr"
done
python3 "$ROOT/compare.py"
