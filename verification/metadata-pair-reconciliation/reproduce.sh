#!/usr/bin/env bash
# Local public clients only. Run at repository root; uses the repository lockfile.
set -euo pipefail
out=${1:-/tmp/t2768}
base=verification/metadata-pair-reconciliation
mkdir -p "$out/native" "$out/rust"
{
 git rev-parse HEAD
 rustc --version; cargo --version; c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 printf 'RUSTFLAGS=%s\nCARGO_ENCODED_RUSTFLAGS=%s\n' "${RUSTFLAGS-}" "${CARGO_ENCODED_RUSTFLAGS-}"
} > "$out/environment.txt"
c++ -std=c++17 "$base/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
ldd "$out/native-client" > "$out/linkage.txt"
trap 'rm -f crates/modsec/examples/t2768_metadata.rs' EXIT
cp "$base/rust.rs" crates/modsec/examples/t2768_metadata.rs
cargo build --offline --locked -p modsec --example t2768_metadata
for input in "$base"/cases/*.conf; do
 name=$(basename "$input" .conf)
 "$out/native-client" "$input" > "$out/native/$name.txt"
 cargo run -q --offline --locked -p modsec --example t2768_metadata -- "$input" > "$out/rust/$name.txt"
done
