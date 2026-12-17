#!/usr/bin/env bash
set -euo pipefail
# Run from repository root; all inputs are local synthetic garden fixtures.
dir=verification/rule-metadata-expansion
out=${1:-/tmp/t2590-replay}
mkdir -p "$out"
g++ -std=c++17 "$dir/native.cpp" -o "$out/native" $(pkg-config --cflags --libs modsecurity)
cargo build -p modsec --locked --example rule_metadata_garden
for case in explicit absent inherited zero debug numeric-seven literal; do
    "$out/native" "$dir/$case.conf" > "$out/$case.native.out"
    target/debug/examples/rule_metadata_garden "$dir/$case.conf" > "$out/$case.rust.out"
    tail -n +2 "$out/$case.native.out" > "$out/$case.native.normalized"
    diff -u "$out/$case.native.normalized" "$out/$case.rust.out"
done
if "$out/native" "$dir/invalid.conf" > "$out/invalid.native.out"; then
    echo 'invalid metadata unexpectedly accepted' >&2
    exit 1
fi
echo 'Seven accepted configurations agree over GET/POST/GET; native rejects invalid severity.'
