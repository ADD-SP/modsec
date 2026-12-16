#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${PRODUCT:=$PWD/product}"
: "${CARGO_TARGET_DIR:=$PWD/target-after}"
export CARGO_TARGET_DIR
mkdir -p "$PRODUCT/crates/modsec/examples"
cp rust.rs "$PRODUCT/crates/modsec/examples/t1586_after.rs"
(cd "$PRODUCT"; RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1586_after) > after-build.log 2>&1
ldd "$CARGO_TARGET_DIR/debug/examples/t1586_after" > after-linkage.txt
! grep -i modsecurity after-linkage.txt
for c in single-none single-lowercase ab-none ab-lowercase ba-none ba-lowercase ab-match-none ab-match-lowercase ba-match-none ba-match-lowercase legacy-ab legacy-ba; do
 input=inputs.tsv; [[ $c != legacy* ]] || input=legacy.tsv
 "$CARGO_TARGET_DIR/debug/examples/t1586_after" "$PWD/$c.conf" "$PWD/$input" >"$c.after.raw" 2>"$c.after.stderr"
done
python3 compare-after.py > after-comparison.txt
