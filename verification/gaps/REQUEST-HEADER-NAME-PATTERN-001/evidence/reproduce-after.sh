#!/bin/sh
# $1 evidence root; $2 clean disposable source at the requested exact checkpoint.
set -eu
ROOT=$(realpath "$1")
SOURCE=$(realpath "$2")
test "$(git -C "$SOURCE" rev-parse HEAD)" = 661ff79eadb50c431a0f528d0658332af70f39b3
cp "$ROOT/client.rs" "$SOURCE/crates/modsec/examples/t2307_pair.rs"
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native"
CARGO_TARGET_DIR="$SOURCE/target" cargo build --locked -p modsec --example t2307_pair --manifest-path "$SOURCE/Cargo.toml"
for v in nested flat altered; do
 "$ROOT/native" "$ROOT/$v" >"$ROOT/$v/native-after.raw" 2>"$ROOT/$v/native-after.stderr"
 "$SOURCE/target/debug/examples/t2307_pair" "$ROOT/$v" >"$ROOT/$v/rust-after.raw" 2>"$ROOT/$v/rust-after.stderr"
done
python3 "$ROOT/compare.py"
