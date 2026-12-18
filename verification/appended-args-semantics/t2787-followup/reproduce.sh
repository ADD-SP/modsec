#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
r=verification/appended-args-semantics/t2787-followup
w=${WORK:-/tmp/t2794-followup}
mkdir -p "$w"
cargo build -p modsec --lib --locked
rustc --edition=2024 "$r/client.rs" --extern modsec=target/debug/libmodsec.rlib \
 -L dependency=target/debug/deps \
 $(find target/debug/build -type d -name out -printf '-L dependency=%p ') \
 $(find target/debug/build -type f -name '*.a' -printf '%h\n' | sort -u | sed 's/^/-L native=/') \
 -o "$w/rust"
c++ -std=c++17 "$r/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$w/native"
python3 "$r/replay.py" --native "$w/native" --rust "$w/rust" --out "${OUT:-/tmp/t2794-followup-results}"
