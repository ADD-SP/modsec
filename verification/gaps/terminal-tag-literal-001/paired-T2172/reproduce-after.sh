#!/bin/bash
set -euo pipefail
: "${PRODUCT:?set PRODUCT to clean disposable checkout}"
EXPECTED_SHA=6d3c2eb01b9f1b34061301dab24c71156a869648
P=/tmp/t2172-pairs
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED_SHA"
git -C "$PRODUCT" diff --exit-code
mkdir -p "$P/after"
git -C "$PRODUCT" rev-parse HEAD > "$P/after/endpoint.txt"
sha256sum -c "$P/fixtures-before.sha256" > "$P/after/hash-check.log"
cp "$P/rust.rs" "$PRODUCT/crates/modsec/examples/t2172_pair.rs"
cd "$PRODUCT"
for mode in file text; do
 cargo run --locked -p modsec --example t2172_pair -- "$P/manifest" "$mode" > "$P/after/rust-$mode.raw" 2> "$P/after/rust-$mode-build.log"
 cp "$P/after/rust-$mode.raw" "$P/rust-$mode.raw"
done
python3 "$P/compare.py" > "$P/comparison.log"
for f in comparison.json comparison.log witnesses.txt rust-file.normalized.json rust-text.normalized.json; do cp "$P/$f" "$P/after/$f"; done
sha256sum -c "$P/fixtures-before.sha256" >> "$P/after/hash-check.log"
