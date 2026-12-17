#!/bin/bash
# Source-only reproduction. No archived executable or product modification.
set -euo pipefail
cd "$(dirname "$0")"
SOURCE=${1:-/workspace}
CHECKOUT=${2:-/tmp/headerpairs2144-before-reproduction}
SHA=763d7dc245c96f0c47c5d949d7848ad4d4161c1e
git clone --quiet --no-hardlinks "$SOURCE" "$CHECKOUT"
git -C "$CHECKOUT" checkout --quiet --detach "$SHA"
test "$(git -C "$CHECKOUT" rev-parse HEAD)" = "$SHA"
sha256sum --check fixture-hashes.txt
cp rust.rs "$CHECKOUT/crates/modsec/examples/headerpairs2144.rs"
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native > native-build.log 2>&1
(cd "$CHECKOUT" && cargo build --locked -p modsec --example headerpairs2144) > before-build.log 2>&1
python3 run.py before "$CHECKOUT" "$SHA"
python3 compare.py before
