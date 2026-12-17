#!/bin/bash
# First extract combined source-only bundle as /tmp/paired2171.
# Run in disposable source checkout of EXACT a71f7744fe29c9db7d46440d0957e5485141402f.
# Native BEFORE evidence is preserved; this does not rerun native.
set -eu
D=/tmp/paired2171
cp "$D/probe2171-after.rs" crates/modsec/examples/probe2171.rs
for mode in RelevantOnly On Off original-pear Matrix-RelevantOnly Matrix-On Matrix-Off; do
 input=inputs.tsv; case "$mode" in original-pear) input=pear-inputs.tsv;; Matrix-*) input=matrix.tsv;; esac
 cargo run --locked -p modsec --example probe2171 -- "$D" "$mode" "$input" > "$D/after-$mode.out" 2> "$D/build-after-$mode.log"
done
python3 "$D/compare-after.py"
