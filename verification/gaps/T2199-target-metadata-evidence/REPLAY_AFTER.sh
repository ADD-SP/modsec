#!/bin/bash
set -eu
repo=$1
endpoint=3b4eea96a265944281ee137bdb1d561dabaddc46
root=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d /tmp/T2199-after-replay.XXXXXX)
git clone --quiet --shared --no-checkout "$repo" "$scratch/source"
git -C "$scratch/source" checkout --quiet --detach "$endpoint"
test "$(git -C "$scratch/source" rev-parse HEAD)" = "$endpoint"
mkdir -p "$scratch/client/src"
cp "$root/client/src/main.rs" "$scratch/client/src/main.rs"
cp "$root/client/Cargo.lock" "$scratch/client/Cargo.lock"
cat > "$scratch/client/Cargo.toml" <<MANIFEST
[package]
name = "fruit-pair"
version = "0.0.0"
edition = "2024"
[workspace]
[dependencies]
modsec = { path = "$scratch/source/crates/modsec" }
MANIFEST
cargo build --locked --offline --manifest-path "$scratch/client/Cargo.toml" > "$root/results/after-rust-build.log" 2>&1
for f in "$root"/fixtures/*.conf; do
 key=$(basename "$f" .conf); family=${key%%-*}
 "$scratch/client/target/debug/fruit-pair" "$f" "$root/fixtures/$family.tsv" > "$root/results/after-$key.raw" 2> "$root/results/after-$key.stderr"
done
python3 "$root/compare.py" after
printf 'Exact endpoint: %s\n' "$endpoint"
