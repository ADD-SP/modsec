#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p bin raw
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o bin/native
RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$PWD/target-final-8d5f" cargo build --manifest-path rust-source/Cargo.toml --locked --offline -p modsec --example t1637_pair
cp target-final-8d5f/debug/examples/t1637_pair bin/rust-after
