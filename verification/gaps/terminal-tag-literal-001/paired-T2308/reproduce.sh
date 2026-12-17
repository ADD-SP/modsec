#!/usr/bin/env bash
set -euo pipefail
D=/tmp/probe2308
PRODUCT=${PRODUCT:?fresh disposable source checkout required}
EXPECTED=${EXPECTED:-fdd7b787376b4eedfcd914692c391cf620f6391f}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED"
sha256sum -c "$D/fixtures.sha256" > "$D/hash-check.log"
cp "$D/rust.rs" "$PRODUCT/crates/modsec/examples/probe2308.rs"
c++ -std=c++17 -O0 "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$D/native" > "$D/native-build.log" 2>&1
"$D/native" "$D" > "$D/native.raw" 2> "$D/native.stderr"
(cd "$PRODUCT"; cargo +1.100.1 run --locked -p modsec --example probe2308 -- "$D") > "$D/rust.raw" 2> "$D/rust-build.log"
python3 "$D/analyze.py" > "$D/analysis.log"
python3 "$D/validate_metadata.py" > "$D/metadata-validation.log"
sha256sum -c "$D/fixtures.sha256" >> "$D/hash-check.log"
git -C "$PRODUCT" rev-parse HEAD > "$D/endpoint.txt"
