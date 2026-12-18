#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
r=verification/appended-args-semantics
w=${WORK:-/tmp/t2794-probe}; out=${OUT:-$r/after}
mkdir -p "$w/src" "$out"
cp "$r/client.rs" "$w/src/main.rs"; cp "$r/client.Cargo.lock" "$w/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "${SOURCE_ROOT:-$PWD}" > "$w/Cargo.toml"
cargo build --manifest-path "$w/Cargo.toml" --offline --locked
g++ "$r/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$w/native"
mapfile -t uris < "$r/inputs/uris.txt"
for f in "$r"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 for mode in query form; do
  if [[ $mode == form ]]; then export FORM=1; else unset FORM; fi
  "$w/native" "$f" "${uris[@]}" > "$out/$n.$mode.native.out" 2> "$out/$n.$mode.native.err"
  "$w/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/$n.$mode.rust.out"
 done
done
