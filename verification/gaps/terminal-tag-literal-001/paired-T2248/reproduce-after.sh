#!/usr/bin/env bash
set -euo pipefail
: "${PRODUCT:?Set PRODUCT to a disposable checkout}"
EXPECTED=${EXPECTED:-c2c9a4555b7e613b63a05ce8980d62853ed533b2}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED"
sha256sum -c /tmp/fruit2248/fixtures.sha256 >/tmp/fruit2248/fixture-check-pre-after.log
cp /tmp/fruit2248/rust.rs "$PRODUCT/crates/modsec/examples/fruit2248.rs"
(cd "$PRODUCT"; cargo run --locked -p modsec --example fruit2248 -- /tmp/fruit2248 >/tmp/fruit2248/rust.raw 2>/tmp/fruit2248/rust-after-build.log)
python3 /tmp/fruit2248/compare.py >/tmp/fruit2248/comparison-after.log
python3 /tmp/fruit2248/validate.py >/tmp/fruit2248/validation-after.log
sha256sum -c /tmp/fruit2248/fixtures.sha256 >/tmp/fruit2248/fixture-check-post-after.log
