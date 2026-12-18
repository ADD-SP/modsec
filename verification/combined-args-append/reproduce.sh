#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
root=verification/combined-args-append
work=${WORK:-/tmp/combined-probe}
out=${OUT:-$root/after}
mkdir -p "$work/src" "$out"
cp "$root/client.rs" "$work/src/main.rs"
cp "$root/client.Cargo.lock" "$work/Cargo.lock"
printf '[package]\nname="combined-probe"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$PWD" > "$work/Cargo.toml"
# Reuses the inherited Cargo settings; no Cargo target/cache overrides.
cargo build --manifest-path "$work/Cargo.toml" --locked --offline
g++ "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$work/native"
mapfile -t uris < "$root/inputs/uris.txt"
for f in "$root"/inputs/*.conf; do
 n=$(basename "$f" .conf)
 "$work/native" "$f" "${uris[@]}" > "$out/$n.native.out" 2> "$out/$n.native.err"
 "$work/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/$n.rust.out"
done
for f in "$root"/inputs/*-2-*.conf; do
 n=$(basename "$f" .conf)
 FORM=1 "$work/native" "$f" "${uris[@]}" > "$out/$n.form.native.out" 2> "$out/$n.form.native.err"
 FORM=1 "$work/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/$n.form.rust.out"
done
mapfile -t uris < "$root/variants/ARGS-none.uris"
for f in "$root"/variants/*.conf; do
 n=$(basename "$f" .conf)
 "$work/native" "$f" "${uris[@]}" > "$out/$n.variant.native.out" 2> "$out/$n.variant.native.err"
 "$work/target/debug/combined-probe" "$f" "${uris[@]}" > "$out/$n.variant.rust.out"
done
