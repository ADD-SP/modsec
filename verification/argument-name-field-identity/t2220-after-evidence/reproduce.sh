#!/bin/bash
set -euo pipefail
SOURCE=$1
E=$(cd "$(dirname "$0")" && pwd)
test "$(git -C "$SOURCE" rev-parse HEAD)" = 6e8fc63919ad1c33c86d38ae59fe970e7e8cb2ea
cp "$E/client.rs" "$SOURCE/crates/modsec/examples/t2220pairs.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2220-after-target cargo build --manifest-path "$SOURCE/Cargo.toml" --locked -p modsec --example t2220pairs >"$E/build.log" 2>&1
c++ -std=c++17 "$E/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2220-after-native >"$E/native-build.log" 2>&1
/tmp/t2220-after-target/debug/examples/t2220pairs "$E/matrix.conf" "$E/targeted.tsv" >"$E/rust.raw" 2>"$E/rust.stderr"
/tmp/t2220-after-native "$E/matrix.conf" "$E/targeted.tsv" >"$E/native.raw" 2>"$E/native.stderr"
python3 "$E/compare.py"
