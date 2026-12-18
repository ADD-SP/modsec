#!/usr/bin/env bash
# Fixed inert local inputs; no generated traffic or native instrumentation.
set -euo pipefail
out=${1:-/tmp/t2720}
mkdir -p "$out/native" "$out/rust"
c++ verification/numeric-open-framing/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
{
 git rev-parse HEAD
 rustc --version
 cargo --version
 c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 ldd "$out/native-client" | grep libmodsecurity
 sha256sum verification/numeric-open-framing/cases/*.conf
} > "$out/reference.txt"
trap 'rm -f crates/modsec/examples/t2720.rs' EXIT
cp verification/numeric-open-framing/rust.rs crates/modsec/examples/t2720.rs
cargo build -p modsec --offline --locked --example t2720
for input in verification/numeric-open-framing/cases/*.conf; do
 name=$(basename "$input" .conf)
 "$out/native-client" "$input" > "$out/native/$name.raw"
 cargo run -q -p modsec --offline --locked --example t2720 -- "$input" > "$out/rust/$name.raw"
done
