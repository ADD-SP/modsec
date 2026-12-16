#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
cd "$ROOT"
g++ -std=c++17 -Wall -Wextra -Werror clients/native.cpp $(pkg-config --cflags --libs modsecurity) -o native
for mode in pre post; do
 sha=f24ff26208b1861fdd9dc94274d4beec6be1b164
 [ "$mode" = post ] && sha=591d5909618a96cf384e333e04d53cc9b1314410
 git -C "$mode" init -q
 git -C "$mode" fetch -q /workspace "$sha"
 git -C "$mode" reset -q --hard FETCH_HEAD
 git -C "$mode" rev-parse HEAD > "raw/$mode-head.txt"
 cp clients/rust.rs "$mode/crates/modsec/examples/t1668_pair.rs"
 cp "$mode/Cargo.lock" "locks/$mode.lock"
 (cd "$mode"; CARGO_TARGET_DIR="$ROOT/target-$mode" RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t1668_pair -- "$ROOT/fixtures/build-control.conf" "$ROOT/transactions.txt") > "raw/build-$mode.out" 2>"raw/build-$mode.err"
done
