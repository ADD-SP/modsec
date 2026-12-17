#!/bin/bash
set -euo pipefail
cd /tmp/t2395-author-pair.Jq0wJH
ROOT=$PWD
c++ -std=c++17 clients/native.cpp $(pkg-config --cflags --libs modsecurity) -o native >before/native-build.txt 2>&1
./native "$ROOT" >before/native-public.txt 2>before/native-stderr.txt
mv native-*.log before/
for endpoint in before after; do
  mkdir -p "clients/$endpoint/src"
  cp clients/rust/src/main.rs "clients/$endpoint/src/main.rs"
  printf '[package]\nname = "fruit-audit-author-pair"\nversion = "0.0.0"\nedition = "2024"\n[dependencies]\nmodsec = { path = "%s/%s-source/crates/modsec" }\n' "$ROOT" "$endpoint" >"clients/$endpoint/Cargo.toml"
  cp "$endpoint-source/Cargo.lock" "clients/$endpoint/Cargo.lock"
  cargo build --manifest-path "clients/$endpoint/Cargo.toml" --offline >"$endpoint/rust-build-root-lock.txt" 2>&1
  cargo build --manifest-path "clients/$endpoint/Cargo.toml" --offline --locked >"$endpoint/rust-build-locked.txt" 2>&1
  "clients/$endpoint/target/debug/fruit-audit-author-pair" "$ROOT" "$ROOT/$endpoint" >"$endpoint/rust-public.txt" 2>"$endpoint/rust-stderr.txt"
  python3 compare.py "$ROOT" "$ROOT/$endpoint"
done
python3 assert_before.py "$ROOT" >before/assertions.txt
