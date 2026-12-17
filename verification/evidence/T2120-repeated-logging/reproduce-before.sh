#!/usr/bin/env bash
set -euo pipefail
# Extract evidence at /tmp/logging2120 in the reference image, with repo in /workspace.
p=/tmp/logging2120
base=2fc5c691b0d437336dee5658642154927083d941
if [ ! -d "$p/before-src/.git" ]; then
 git clone --shared --no-checkout /workspace "$p/before-src"
 git -C "$p/before-src" checkout --detach "$base"
fi
test "$(git -C "$p/before-src" rev-parse HEAD)" = "$base"
# Existing fixtures are used as-is by BOTH clients; do not regenerate them.
c++ -std=c++17 -Wall -Wextra -Werror "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$p/native" >"$p/cpp-build.log" 2>&1
cp "$p/rust.rs" "$p/before-src/crates/modsec/examples/logging2120.rs"
CARGO_TARGET_DIR=/workspace/target cargo build --locked -p modsec --example logging2120 --manifest-path "$p/before-src/Cargo.toml" >"$p/rust-build.log" 2>&1
python3 "$p/run-before.py"
python3 "$p/compare.py"
