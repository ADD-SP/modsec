#!/usr/bin/env bash
# Local inert fixtures and unmodified public native APIs only.
set -euo pipefail
out=${1:-/tmp/t2773-pairs}
root=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"/{inputs,native,rust}
cp "$root"/inputs/*.conf "$out/inputs/"
c++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native-client"
{
 git rev-parse HEAD
 rustc --version
 cargo --version
 c++ --version | head -1
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 ldd "$out/native-client" | grep libmodsecurity
 sha256sum "$out"/inputs/*.conf
} > "$out/reference.txt"
trap 'rm -f crates/modsec/examples/t2773.rs' EXIT
cp "$root/rust.rs" crates/modsec/examples/t2773.rs
cargo build -p modsec --example t2773 --offline --locked
for input in "$out"/inputs/*.conf; do
 name=$(basename "$input" .conf)
 "$out/native-client" "$input" > "$out/native/$name.stdout" 2> "$out/native/$name.stderr"
 cargo run -q -p modsec --example t2773 --offline --locked -- "$input" > "$out/rust/$name.stdout" 2> "$out/rust/$name.stderr"
done
python3 "$root/compare.py" "$out" | tee "$out/summary.txt"
