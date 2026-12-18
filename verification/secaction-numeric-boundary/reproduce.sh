#!/usr/bin/env bash
# Public APIs only; fixed ordinary offline fixtures, no suite or network inputs.
set -euo pipefail
out=${1:-/tmp/t2683}
mkdir -p "$out/native" "$out/rust"
c++ verification/secaction-numeric-boundary/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
{
 git rev-parse HEAD
 rustc --version
 cargo --version
 c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 ldd "$out/native-client" | grep libmodsecurity
} > "$out/reference.txt"
trap 'rm -f crates/modsec/examples/t2683.rs' EXIT
cp verification/secaction-numeric-boundary/rust.rs crates/modsec/examples/t2683.rs
cargo build -p modsec --locked --example t2683
for input in verification/secaction-numeric-boundary/evidence/cases/*.conf; do
 name=$(basename "$input" .conf)
 "$out/native-client" "$input" > "$out/native/$name.raw"
 # Cargo resolves the inherited target directory; no hardcoded target path.
 cargo run -q -p modsec --locked --example t2683 -- "$input" > "$out/rust/$name.raw"
done
