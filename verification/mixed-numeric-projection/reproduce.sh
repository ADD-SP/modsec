#!/usr/bin/env bash
# Offline public APIs, ordinary synthetic fixtures; no official suites.
set -euo pipefail
out=${1:-/tmp/t2531-observations}
mkdir -p "$out/cases" "$out/native" "$out/rust"
{
 git rev-parse HEAD
 rustc --version; cargo --version; c++ --version | head -1
 pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 printf 'RUSTFLAGS=%s\nCARGO_ENCODED_RUSTFLAGS=%s\n' "${RUSTFLAGS-}" "${CARGO_ENCODED_RUSTFLAGS-}"
} > "$out/environment.txt"
c++ verification/mixed-numeric-projection/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
ldd "$out/native-client" > "$out/ldd.txt"
python3 verification/mixed-numeric-projection/generate.py "$out/cases"
python3 verification/numeric-following-message/generate.py "$out/cases"
cp verification/numeric-following-message/*.conf "$out/cases/"
trap 'rm -f crates/modsec/examples/t2531_numeric.rs' EXIT
cp verification/mixed-numeric-projection/rust.rs crates/modsec/examples/t2531_numeric.rs
cargo build -p modsec --locked --example t2531_numeric
for input in "$out/cases/"*.conf; do
 name=$(basename "$input" .conf)
 "$out/native-client" "$input" > "$out/native/$name.raw"
 cargo run -q -p modsec --locked --example t2531_numeric -- "$input" > "$out/rust/$name.raw"
done
