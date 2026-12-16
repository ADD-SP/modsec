#!/usr/bin/env bash
set -eu
E=$(cd "$(dirname "$0")" && pwd)
REPO=${1:-/workspace}
EXPECTED=d51ba29276193bb79e4a5955993bed7b2937893d
test "$(git -C "$REPO" rev-parse HEAD)" = "$EXPECTED"
{
date -u; git -C "$REPO" rev-parse HEAD
git -C "$REPO" merge-base --is-ancestor 6c277fb9a71819e3cc820b8a91dbf206b28a1928 HEAD
echo ancestry_from_task_base=ok
rustc -Vv; cargo -V; uname -a
env | LC_ALL=C sort | grep -E '^(CARGO|RUST|CC=|CXX=|PKG_CONFIG|LD_LIBRARY_PATH|LANG=|LC_|TZ=)' || true
sha256sum "$E/inputs.tsv" "$E/shared.conf" "$E/probe.rs" "$REPO/Cargo.lock"
} > "$E/fixed-environment.txt"
cp "$E/probe.rs" "$REPO/crates/modsec/examples/t1674_pair.rs"
(cd "$REPO"; CARGO_TARGET_DIR=/tmp/t1674-target-fixed RUSTFLAGS="-D warnings" cargo run --locked -p modsec --example t1674_pair -- "$E/shared.conf" "$E/inputs.tsv") > "$E/fixed.out" 2> "$E/fixed-build.log"
git -C "$REPO" diff 6c277fb9a71819e3cc820b8a91dbf206b28a1928 HEAD -- crates/modsec/src/lib.rs > "$E/fixed-product.diff"
git -C "$REPO" status --short > "$E/fixed-checkout-status.txt"
