#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
d=verification/gaps/BASE64-NUL-PREFIX-001
out=${1:-/tmp/base64-nul-prefix}
mkdir -p "$out"
{
git rev-parse HEAD
rustc -Vv
cargo -V
pkg-config --modversion modsecurity
pkg-config --modversion mbedtls 2>/dev/null || true
sha256sum /opt/modsecurity-v3.0.17.tar.gz
sha256sum Cargo.lock /opt/modsecurity-3.0.17/src/utils/base64.cc /opt/modsecurity-3.0.17/src/actions/transformations/base64_decode.cc
} > "$out/environment.txt"
c++ -std=c++17 -I/opt/modsecurity-3.0.17 -I/opt/modsecurity-3.0.17/headers "$d/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
"$out/native" < "$d/inputs.tsv" > "$out/native.tsv" 2> "$out/native.stderr"
cargo run -p modsec --example base64_nul_probe --locked < "$d/inputs.tsv" > "$out/rust.tsv" 2> "$out/rust.stderr"
python3 "$d/compare.py" "$out"
