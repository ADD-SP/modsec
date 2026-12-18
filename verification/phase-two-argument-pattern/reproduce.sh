#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
root=verification/phase-two-argument-pattern
work=${WORK:-/tmp/phase-two-argument-pattern}
out=${OUT:-$root/after}
mkdir -p "$work/src" "$out"
cp "$root/client.rs" "$work/src/main.rs"
cp "$root/client.Cargo.lock" "$work/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$PWD" > "$work/Cargo.toml"
cargo build --manifest-path "$work/Cargo.toml" --locked --offline
g++ "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native"
mapfile -t uris < "$root/inputs/uris.txt"
for f in "$root"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 for mode in query form; do
  if [[ "$mode" == form ]]; then export FORM=1; else unset FORM; fi
  "$work/native" "$f" "${uris[@]}" > "$out/$n.$mode.native.out" 2> "$out/$n.$mode.native.err"
  "$work/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/$n.$mode.rust.out"
 done
done
for f in "$root"/controls/*.conf; do
 n=$(basename "$f" .conf)
 unset FORM
 "$work/native" "$f" /f > "$out/$n.control.native.out" 2> "$out/$n.control.native.err"
 "$work/target/debug/combined-probe" "$f" /f > "$out/$n.control.rust.out"
done
