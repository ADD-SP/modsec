#!/usr/bin/env bash
# Run from repository root. Only local fixtures and public APIs are used.
set -euo pipefail
python3 verification/ordinary-directive/extract.py
pkg-config --modversion modsecurity
c++ verification/ordinary-directive/native-load.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2474-native-load
/tmp/t2474-native-load verification/ordinary-directive/{record-rules,minimal,lowercase,reset,none,pass-log}.conf
c++ verification/ordinary-directive/native-fruit.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2474-native-fruit
/tmp/t2474-native-fruit verification/ordinary-directive/{lowercase,reset,none,pass-log}.conf
# Cargo discovers examples only beneath examples/. Remove both temporary copies.
trap 'rm -f crates/modsec/examples/t2474_{load,fruit}.rs' EXIT
cp verification/ordinary-directive/rust-load.rs crates/modsec/examples/t2474_load.rs
cp verification/ordinary-directive/rust-fruit.rs crates/modsec/examples/t2474_fruit.rs
cargo run -p modsec --locked --example t2474_load -- verification/ordinary-directive/{record-rules,minimal,lowercase,reset,none,pass-log}.conf
cargo run -p modsec --locked --example t2474_fruit -- verification/ordinary-directive/{lowercase,reset,none,pass-log}.conf
