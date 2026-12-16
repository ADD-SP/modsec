#!/bin/bash
set -euo pipefail
ROOT=/tmp/t1666-response-study
cd "$ROOT/evidence"
g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o "$ROOT/native" > cpp-build.log 2>&1
for role in before after; do
 cargo build --manifest-path "$ROOT/$role/Cargo.toml" -p modsec --locked --offline --target-dir "$ROOT/$role/target" > "$role-build.log" 2>&1
 dirs=(); while IFS= read -r d; do dirs+=(-L "dependency=$d"); done < <(find "$ROOT/$role/target/debug" -type d \( -name out -o -name deps \))
 rustc --edition=2024 rust.rs --extern modsec="$ROOT/$role/target/debug/libmodsec.rlib" "${dirs[@]}" -o "$ROOT/$role-client" > "$role-client-build.log" 2>&1
done
