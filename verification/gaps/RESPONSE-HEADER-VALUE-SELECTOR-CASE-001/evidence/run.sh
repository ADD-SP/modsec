#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
root="$PWD/evidence"
printf '%s\n' 'measured source 0b3daaa4e7d9b334394e2a3375b109b4a44a2de7' > "$root/versions.txt"
{ c++ --version | head -1; cargo --version; rustc --version; pkg-config --modversion modsecurity; pkg-config --cflags --libs modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } >> "$root/versions.txt"
c++ -std=c++17 "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/hpc-reference
cp "$root/client.rs" crates/modsec/examples/hpc_after.rs
/tmp/hpc-reference "$root" > "$root/cpp.raw" 2> "$root/cpp.stderr"
cargo run --locked -p modsec --example hpc_after -- "$root" > "$root/rust.raw" 2> "$root/rust.stderr"
