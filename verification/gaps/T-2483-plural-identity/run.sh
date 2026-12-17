#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
g++ -std=c++17 verification/gaps/T-2483-plural-identity/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2483-native
/tmp/t2483-native verification/gaps/T-2483-plural-identity/*.conf > verification/gaps/T-2483-plural-identity/native.out
cargo test -p modsec --test message_logging --locked plural_selector_identity -- --nocapture > verification/gaps/T-2483-plural-identity/rust-after.out 2>&1
python3 verification/gaps/T-2483-plural-identity/compare.py
