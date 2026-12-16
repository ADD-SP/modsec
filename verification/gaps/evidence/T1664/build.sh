#!/bin/bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")" && pwd)
PRE=${PRE:-/tmp/t1664-pre}
POST=${POST:-/tmp/t1664-post}
g++ -std=c++17 "$ROOT/clients/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native"
for mode in pre post; do
 checkout=$PRE; [ "$mode" = post ] && checkout=$POST
 mkdir -p "$ROOT/client-$mode/src"
 cp "$ROOT/clients/rust.rs" "$ROOT/client-$mode/src/main.rs"
 printf '[package]\nname="t1664-client-%s"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$mode" "$checkout" > "$ROOT/client-$mode/Cargo.toml"
 cp "$ROOT/locks/client-$mode.lock" "$ROOT/client-$mode/Cargo.lock"
 CARGO_TARGET_DIR="$ROOT/target-$mode" RUSTFLAGS='-D warnings' cargo build --manifest-path "$ROOT/client-$mode/Cargo.toml" --locked --offline
 done
