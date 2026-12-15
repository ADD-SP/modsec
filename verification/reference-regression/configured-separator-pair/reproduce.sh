#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
# MODSEC_REPO permits unpacking this artifact outside the original /workspace.
repo="${MODSEC_REPO:-/workspace}"
sed -i "s|path = .*|path = \"$repo/crates/modsec\"}|" Cargo.toml
c++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native
cargo build --locked > rust-build.stdout 2> rust-build.stderr
for config in default colon; do
 ./native "$config.rules" > "native-$config.stdout" 2> "native-$config.stderr"
 ./target/debug/separator-pair "$config.rules" > "rust-$config.stdout" 2> "rust-$config.stderr"
done
