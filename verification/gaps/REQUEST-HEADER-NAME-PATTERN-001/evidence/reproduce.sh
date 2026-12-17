#!/bin/sh
# Run on the supplied local development image. No external traffic.
# $1: evidence directory; $2: clean disposable product source checkout.
set -eu
ROOT=$(realpath "$1")
SOURCE=$(realpath "$2")
cp "$ROOT/client.rs" "$SOURCE/crates/modsec/examples/t2307_pair.rs"
c++ -std=c++17 "$ROOT/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native"
CARGO_TARGET_DIR="$SOURCE/target" cargo build --locked -p modsec --example t2307_pair --manifest-path "$SOURCE/Cargo.toml"
for v in nested flat altered; do
 "$ROOT/native" "$ROOT/$v" > "$ROOT/$v/native.rerun.raw" 2>"$ROOT/$v/native.rerun.stderr"
 "$SOURCE/target/debug/examples/t2307_pair" "$ROOT/$v" > "$ROOT/$v/rust.rerun.raw" 2>"$ROOT/$v/rust.rerun.stderr"
done
