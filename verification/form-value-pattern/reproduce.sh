#!/usr/bin/env bash
set -euo pipefail
# Only local ordinary fruit rules and labelled in-memory transactions.
dir=verification/form-value-pattern
out=${1:-/tmp/form-value-pattern-replay}
mkdir -p "$out"
g++ -std=c++17 "$dir/native.cpp" -o "$out/native" $(pkg-config --cflags --libs modsecurity)
cargo build -p modsec --locked --example form_value_pattern
for case in capture name literal adjacent combined combined-control grouped capture-only; do
    "$out/native" "$dir/$case.conf" > "$out/$case.native"
    target/debug/examples/form_value_pattern "$dir/$case.conf" > "$out/$case.rust"
    diff -u "$out/$case.native" "$out/$case.rust"
done
printf 'Eight configurations agree for five ordinary transactions each.\n'
