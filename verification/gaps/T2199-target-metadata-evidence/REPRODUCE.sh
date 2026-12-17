#!/bin/bash
set -eu
# Run from an extracted source-only evidence directory. First arg: local modsec Git repo.
# Optional second arg: exact production AFTER SHA.
repo=$1
endpoint=${2:-7f4af0d951bcc483472c7a8b067d15ef70ee73d9}
root=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d /tmp/T2199-reproduce.XXXXXX)
git clone --quiet --shared --no-checkout "$repo" "$scratch/source"
git -C "$scratch/source" checkout --quiet --detach "$endpoint"
test "$(git -C "$scratch/source" rev-parse HEAD)" = "$endpoint"
mkdir -p "$scratch/client/src" "$scratch/results"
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
cargo build --locked --offline --manifest-path "$scratch/client/Cargo.toml" > "$scratch/results/rust-build.log" 2>&1
g++ -std=c++17 -O2 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native" > "$scratch/results/native-build.log" 2>&1
for f in "$root"/fixtures/*.conf; do
 key=$(basename "$f" .conf); family=${key%%-*}
 "$scratch/native" "$f" "$root/fixtures/$family.tsv" > "$scratch/results/native-$key.raw" 2> "$scratch/results/native-$key.stderr"
 "$scratch/client/target/debug/fruit-pair" "$f" "$root/fixtures/$family.tsv" > "$scratch/results/rust-$key.raw" 2> "$scratch/results/rust-$key.stderr"
done
printf 'Exact endpoint: %s\nResults directory: %s\n' "$endpoint" "$scratch/results"
