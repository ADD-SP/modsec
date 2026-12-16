#!/bin/bash
set -u
cd /tmp/t1645-measure
mkdir -p raw
c++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o native > raw/build-native.log 2>&1
printf 'native_build_exit=%s\n' "$?"
for side in before after; do
 (cd "$side" && CARGO_TARGET_DIR="/tmp/t1645-target-$side" RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1645_measure) > raw/build-$side.log 2>&1
 printf '%s_build_exit=%s\n' "$side" "$?"
done
