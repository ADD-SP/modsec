#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
SOURCE=${1:-/workspace}
CHECKOUT=${2:-/tmp/headerpairs2144-after-reproduction}
SHA=be216394c2ea57ff9b0c9f2d295951617a68106a
git clone --quiet --no-hardlinks "$SOURCE" "$CHECKOUT"
git -C "$CHECKOUT" checkout --quiet --detach "$SHA"
test "$(git -C "$CHECKOUT" rev-parse HEAD)" = "$SHA"
sha256sum --check fixture-hashes.txt
cp rust-after.rs "$CHECKOUT/crates/modsec/examples/headerpairs2144.rs"
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native > after-native-build.log 2>&1
(cd "$CHECKOUT" && cargo build --locked -p modsec --example headerpairs2144) > after-build.log 2>&1
python3 run.py after "$CHECKOUT" "$SHA"
python3 compare.py after
python3 assert-after.py
