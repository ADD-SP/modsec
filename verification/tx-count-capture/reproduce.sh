#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=verification/tx-count-capture
w=${WORK:-/tmp/t2851-probe}; out=${OUT:-$r/after}
mkdir -p "$w/src" "$out"
cp "$r/client.rs" "$w/src/main.rs"; cp "$r/client.Cargo.lock" "$w/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "${SOURCE_ROOT:-$PWD}" > "$w/Cargo.toml"
cargo build --manifest-path "$w/Cargo.toml" --offline --locked
g++ "$r/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$w/native"
for f in "$r"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 "$w/native" "$f" / /garden?petal=Rose / > "$out/$n.native.out" 2> "$out/$n.native.err"
 "$w/target/debug/combined-probe" "$f" / /garden?petal=Rose / > "$out/$n.rust.out"
done
