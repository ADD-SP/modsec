#!/bin/sh
set -eu
# Usage: sh reproduce.sh ABSOLUTE_CLEAN_PRODUCT_CHECKOUT LABEL
src=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
checkout=$1
label=$2
cp "$src/rust.rs" "$checkout/crates/modsec/examples/t2283_paired.rs"
git -C "$checkout" rev-parse HEAD >"$src/$label-endpoint.txt"
cargo build --locked --manifest-path "$checkout/Cargo.toml" -p modsec --example t2283_paired >"$src/$label-build.log" 2>&1
c++ -std=c++17 "$src/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2283-native >"$src/native-build.log" 2>&1
python3 "$src/run.py" native /tmp/t2283-native
python3 "$src/run.py" "$label" "$checkout/target/debug/examples/t2283_paired"
python3 "$src/compare.py" "$label"
python3 "$src/assertions.py" "$label"
