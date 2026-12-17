#!/bin/sh
set -eu
test "$(git rev-parse HEAD)" = 9f544a48f171c707d85ba5658f81781559f422d5
cp /tmp/probe923/rust.rs crates/modsec/examples/probe923.rs
c++ -std=c++17 -Wall -Wextra /tmp/probe923/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe923/native > /tmp/probe923/native-build.stdout 2> /tmp/probe923/native-build.stderr
cargo build --locked -p modsec --example probe923 > /tmp/probe923/rust-build.stdout 2> /tmp/probe923/rust-build.stderr
/tmp/probe923/native /tmp/probe923/counts.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/native-counts.out 2> /tmp/probe923/native-counts.stderr
target/debug/examples/probe923 /tmp/probe923/counts.conf /tmp/probe923/cases.tsv /tmp/probe923/keys.txt > /tmp/probe923/rust-counts.out 2> /tmp/probe923/rust-counts.stderr
python3 /tmp/probe923/compare-counts.py
python3 /tmp/probe923/validate-counts.py
