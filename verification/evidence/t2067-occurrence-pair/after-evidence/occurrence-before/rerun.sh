#!/bin/bash
set -eu
F=$(cd "$(dirname "$0")" && pwd)
PRODUCT=${PRODUCT:-/tmp/occurrence-product}
EXPECTED_SHA=${EXPECTED_SHA:-a03736baf8572108138f6b3c9c77edfce0a4b2e5}
test "$(git -C "$PRODUCT" rev-parse HEAD)" = "$EXPECTED_SHA"
mkdir -p "$F/out"
git -C "$PRODUCT" rev-parse HEAD > "$F/out/product-sha.txt"
cp "$F/client.rs" "$PRODUCT/crates/modsec/examples/occurrence_pair.rs"
c++ -std=c++17 -Wall -Wextra "$F/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/occurrence-native >"$F/out/native-build.log" 2>&1
cargo build --locked --manifest-path "$PRODUCT/Cargo.toml" -p modsec --example occurrence_pair >"$F/out/rust-build.log" 2>&1
for kind in actions chain distinct anonymous invalid; do
 case $kind in actions|chain) files=("$F/$kind-a.conf" "$F/$kind-b.conf");; *) files=("$F/$kind.conf");; esac
 cargo run --locked --manifest-path "$PRODUCT/Cargo.toml" -p modsec --example occurrence_pair -- "${files[@]}" >"$F/out/rust-$kind.tsv" 2>"$F/out/rust-$kind.log"
 /tmp/occurrence-native "${files[@]}" >"$F/out/native-$kind.tsv" 2>"$F/out/native-$kind.log"
done
python3 "$F/compare.py"
