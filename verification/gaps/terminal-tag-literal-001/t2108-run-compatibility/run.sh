#!/bin/bash
set -eu
root=/tmp/t2108-evidence
product=$1
out=$2
mkdir -p "$out"
cd "$root"
sha256sum -c fixture-sha256.txt > "$out/hashes-before.log"
git -C "$product" rev-parse HEAD > "$out/product-sha.txt"
g++ -std=c++17 probe.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$out/native" > "$out/native-build.log" 2>&1
"$out/native" "$root/manifest" > "$out/native.raw" 2> "$out/native.err"
cd "$product"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$out/clean-target" cargo build --locked -p modsec --example t2108_measure > "$out/rust-build.log" 2>&1
"$out/clean-target/debug/examples/t2108_measure" "$root/manifest" > "$out/rust.raw" 2> "$out/rust.err"
"$out/clean-target/debug/examples/t2108_measure" "$root/manifest" file > "$out/rust-file.raw" 2> "$out/rust-file.err"
cd "$root"
sha256sum -c fixture-sha256.txt > "$out/hashes-after.log"
