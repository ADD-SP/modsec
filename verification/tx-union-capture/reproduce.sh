#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../.."
c++ -std=c++17 verification/tx-union-capture/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-union-native
for file in verification/tx-union-capture/*.conf; do
    /tmp/tx-union-native labeled "$file" > "${file%.conf}.native.out"
done
cargo test -p modsec --test label_semantics --locked tx_union_capture:: -- --nocapture > verification/tx-union-capture/after.out 2>&1
python3 verification/tx-union-capture/compare.py
