#!/bin/bash
set -eu
r=${1:-/tmp/t1585-native}
g++ -std=c++17 "$r/native.cpp" -o "$r/native" $(pkg-config --cflags --libs modsecurity) >"$r/build.log" 2>&1
for c in "$r"/*.conf "$r"/variants/*.conf; do
 name=$(basename "$c" .conf); input="$r/inputs.tsv"
 case "$name" in seeded-*) input="$r/seed-inputs.tsv";; esac
 "$r/native" "$c" "$input" >"$r/$name.native.raw" 2>"$r/$name.native.stderr"
done
