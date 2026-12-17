#!/bin/bash
set -eu
# Usage: run.sh STAGE CHECKOUT EXPECTED_SHA
P=/tmp/t2125-evidence
stage=$1; checkout=$2; expected=$3
actual=$(git -C "$checkout" rev-parse HEAD)
test "$actual" = "$expected"
printf '%s\n' "$actual"
mkdir -p "$P/build"
g++ -std=c++17 -Wall -Wextra -Werror "$P/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$P/build/native" > "$P/build/native.log" 2>&1
cp "$P/rust.rs" "$checkout/crates/modsec/examples/format_probe.rs"
cargo build --locked --manifest-path "$checkout/Cargo.toml" -p modsec --example format_probe > "$P/build/rust-$stage.log" 2>&1
python3 "$P/run.py" "$stage" "$checkout"
python3 "$P/normalize.py" "$stage" > "$P/$stage/comparison.txt"
