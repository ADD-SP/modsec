#!/bin/bash
set -euo pipefail
: "${PRODUCT:?clean disposable checkout required}"
Q=/tmp/t2172-targeted-4635
P=/tmp/t2172-pairs
test "$(git -C "$PRODUCT" rev-parse HEAD)" = 4635c01931008a1272e85b8e5c68ae952d29833f
sha256sum -c "$P/fixtures-before.sha256" > "$Q/hash-before.log"
cp "$P/rust.rs" "$PRODUCT/crates/modsec/examples/t2172_pair.rs"
for mode in file text; do
 cargo run --locked --manifest-path "$PRODUCT/Cargo.toml" -p modsec --example t2172_pair -- "$Q/manifest" "$mode" > "$Q/rust-$mode.raw" 2> "$Q/rust-$mode-build.log"
done
python3 "$Q/check.py" > "$Q/check.log"
sha256sum -c "$P/fixtures-before.sha256" > "$Q/hash-after.log"
