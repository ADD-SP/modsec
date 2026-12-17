#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
g++ -std=c++17 verification/gaps/T2524-SINGULAR-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2526-native
/tmp/t2526-native verification/gaps/T2524-SINGULAR-001/*.conf > verification/gaps/T2524-SINGULAR-001/native.out
cargo test -p modsec --test message_logging --locked singular_continuation_identity -- --nocapture > verification/gaps/T2524-SINGULAR-001/rust-after.out 2>&1
python3 verification/gaps/T2524-SINGULAR-001/compare.py
