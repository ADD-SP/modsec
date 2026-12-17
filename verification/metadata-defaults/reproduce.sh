#!/usr/bin/env bash
# From repository root; local synthetic fixtures, public APIs, no traffic.
set -euo pipefail
pkg-config --modversion modsecurity
c++ verification/metadata-defaults/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2487-native
/tmp/t2487-native
trap 'rm -f crates/modsec/examples/t2487_metadata.rs' EXIT
cp verification/metadata-defaults/rust.rs crates/modsec/examples/t2487_metadata.rs
cargo run -p modsec --locked --example t2487_metadata
