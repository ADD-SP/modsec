#!/bin/bash
set -euo pipefail
PRODUCT=${PRODUCT:?clean disposable checkout of production AFTER}
EXPECTED=5d5dc177afb50ff54e58a169339b28bdd38bed84
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED"
cd /tmp/t2136-pair
sha256sum -c fixtures.sha256 > after-hashes-pre.log
cp rust.rs "$PRODUCT/crates/modsec/examples/t2136_pair.rs"
cd "$PRODUCT"
CARGO_TARGET_DIR=/tmp/t2136-after-target RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2136_pair -- /tmp/t2136-pair/manifest file > /tmp/t2136-pair/after-file.raw 2>/tmp/t2136-pair/after-file-build.log
CARGO_TARGET_DIR=/tmp/t2136-after-target RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2136_pair -- /tmp/t2136-pair/manifest > /tmp/t2136-pair/after-text.raw 2>/tmp/t2136-pair/after-text-build.log
cd /tmp/t2136-pair
sha256sum -c fixtures.sha256 > after-hashes-post.log
python3 check.py > summary.txt
