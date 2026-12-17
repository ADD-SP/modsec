#!/bin/bash
# Run from a disposable checkout of the requested product SHA; same physical fixtures for both clients.
set -eu
D=/tmp/paired2171
cp "$D/probe2171.rs" crates/modsec/examples/probe2171.rs
git rev-parse HEAD
# Compile installed, unmodified v3.0.17 public C++ interfaces, no archive binary reuse.
g++ -std=c++17 "$D/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$D/native"
for mode in RelevantOnly On Off original-pear Matrix-RelevantOnly Matrix-On Matrix-Off; do
 input=inputs.tsv; case "$mode" in original-pear) input=pear-inputs.tsv;; Matrix-*) input=matrix.tsv;; esac
 truncate -s 0 "$D/sink.log"
 "$D/native" "$D" "$mode" "$input" > "$D/native-$mode.out" 2> "$D/native-$mode.err"
 cargo run --locked -p modsec --example probe2171 -- "$D" "$mode" "$input" > "$D/before-$mode.out" 2> "$D/build-before-$mode.log"
done
python3 "$D/normalize.py"
