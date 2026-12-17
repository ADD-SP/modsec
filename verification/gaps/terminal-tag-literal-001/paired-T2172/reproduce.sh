#!/bin/bash
set -euo pipefail
# Extract package to /tmp/t2172-pairs; provide clean disposable source checkout.
: "${PRODUCT:?set PRODUCT to disposable source checkout}"
: "${EXPECTED_SHA:?set EXPECTED_SHA to the full measured commit}"
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED_SHA"
P=/tmp/t2172-pairs
sha256sum -c "$P/fixtures-before.sha256" > "$P/hash-check.log"
cp "$P/rust.rs" "$PRODUCT/crates/modsec/examples/t2172_pair.rs"
g++ -std=c++17 "$P/native.cpp" $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$P/native" > "$P/native-build.log" 2>&1
cd "$PRODUCT"
for mode in file text; do
 "$P/native" "$P/manifest" "$mode" > "$P/native-$mode.raw" 2> "$P/native-$mode.err"
 cargo run --locked -p modsec --example t2172_pair -- "$P/manifest" "$mode" > "$P/rust-$mode.raw" 2> "$P/rust-$mode-build.log"
done
python3 "$P/compare.py" > "$P/comparison.log"
sha256sum -c "$P/fixtures-before.sha256" >> "$P/hash-check.log"
