#!/bin/bash
set -euo pipefail
P=$(cd "$(dirname "$0")" && pwd)
CHECKOUT=$1
OUT=$2
mkdir -p "$OUT" "$CHECKOUT/crates/modsec/examples"
git -C "$CHECKOUT" rev-parse HEAD > "$OUT/endpoint.txt"
sha256sum "$P"/fixtures/* > "$OUT/inputs-before.sha256"
stat -c '%d:%i %n' "$P"/fixtures/* > "$OUT/physical-files.txt"
cp "$P/src/pair.rs" "$CHECKOUT/crates/modsec/examples/t2314_pair.rs"
(cd "$CHECKOUT"; cargo build --locked -p modsec --example t2314_pair) > "$OUT/rust-build.log" 2>&1
for C in "$P"/fixtures/*.conf; do
 N=$(basename "$C" .conf)
 "$CHECKOUT/target/debug/examples/t2314_pair" "$C" "$P/fixtures/inputs.tsv" > "$OUT/$N.rust.out" 2> "$OUT/$N.rust.err"
 if [ "${NATIVE:-yes}" = yes ];then "$P/native" "$C" "$P/fixtures/inputs.tsv" > "$OUT/$N.native.out" 2> "$OUT/$N.native.err";fi
done
sha256sum "$P"/fixtures/* > "$OUT/inputs-after.sha256"
cmp "$OUT/inputs-before.sha256" "$OUT/inputs-after.sha256"
