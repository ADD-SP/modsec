#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
p=verification/gaps/T2537-multipart-text
python3 "$p/generate.py"
c++ -std=c++17 -Wall -Wextra -Werror "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2537-native
/tmp/t2537-native "$p" > "$p/native.out" 2> "$p/native.stderr"
# Temporary Cargo example uses the workspace's inherited flags and lockfile.
example=crates/modsec/examples/t2537.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$p/rust.rs" "$example"
cargo run -p modsec --example t2537 --locked -- "$p" > "$p/rust.out" 2> "$p/rust.stderr"
rm "$example"
trap - EXIT
python3 "$p/check.py"
