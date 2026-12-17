#!/bin/bash
set -euo pipefail
# Restore source-only evidence to /tmp/t2136-pair. Never regenerate physical fixtures for paired AFTER.
PRODUCT=${PRODUCT:?clean disposable source checkout}
EXPECTED=${EXPECTED:?exact measured revision}
LABEL=${LABEL:-before}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED"
cd /tmp/t2136-pair
sha256sum -c fixtures.sha256 > "$LABEL-hashes-pre.log"
cp rust.rs "$PRODUCT/crates/modsec/examples/t2136_pair.rs"
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2136-native > native-build.log 2>&1
/tmp/t2136-native manifest > native.raw 2>native.err
cd "$PRODUCT"
CARGO_TARGET_DIR=/tmp/t2136-target RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2136_pair -- /tmp/t2136-pair/manifest file > "/tmp/t2136-pair/$LABEL-file.raw" 2>"/tmp/t2136-pair/$LABEL-file-build.log"
CARGO_TARGET_DIR=/tmp/t2136-target RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2136_pair -- /tmp/t2136-pair/manifest > "/tmp/t2136-pair/$LABEL-text.raw" 2>"/tmp/t2136-pair/$LABEL-text-build.log"
cd /tmp/t2136-pair
sha256sum -c fixtures.sha256 > "$LABEL-hashes-post.log"
python3 check.py > summary.txt
