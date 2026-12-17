#!/usr/bin/env bash
set -euo pipefail
# Restore evidence to /tmp/fruit2248. PRODUCT must be a disposable source checkout.
: "${PRODUCT:?Set PRODUCT to a disposable checkout}"
EXPECTED=${EXPECTED:-e1df8329bdc94e1d4db58aa77d39b56193d37c60}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED"
sha256sum -c /tmp/fruit2248/fixtures.sha256 >/tmp/fruit2248/fixture-reproduction-check.log
cp /tmp/fruit2248/rust.rs "$PRODUCT/crates/modsec/examples/fruit2248.rs"
c++ -std=c++17 -O0 /tmp/fruit2248/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/fruit2248/native
/tmp/fruit2248/native /tmp/fruit2248 >/tmp/fruit2248/native.raw 2>/tmp/fruit2248/native.stderr
(cd "$PRODUCT"; cargo run --locked -p modsec --example fruit2248 -- /tmp/fruit2248 >/tmp/fruit2248/rust.raw 2>/tmp/fruit2248/rust-build.log)
python3 /tmp/fruit2248/compare.py >/tmp/fruit2248/comparison.log
python3 /tmp/fruit2248/validate.py >/tmp/fruit2248/validation.log
sha256sum -c /tmp/fruit2248/fixtures.sha256 >/tmp/fruit2248/fixture-reproduction-final.log
