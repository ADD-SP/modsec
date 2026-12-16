#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p bin raw
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o bin/native
RUSTFLAGS="-D warnings" CARGO_TARGET_DIR="$PWD/target-after-9460bee1" cargo build --manifest-path rust-source/Cargo.toml --locked --offline -p modsec --example t1637_pair
cp target-after-9460bee1/debug/examples/t1637_pair bin/rust-after
