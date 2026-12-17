#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
checkout=$1
endpoint=$2
out=$3
mkdir -p "$out"
test "$(git -C "$checkout" rev-parse HEAD)" = "$endpoint"
git -C "$checkout" rev-parse HEAD > "$out/endpoint.txt"
cp "$root/client.rs" "$checkout/crates/modsec/examples/t2305_pair.rs"
trap 'rm -f "$checkout/crates/modsec/examples/t2305_pair.rs"' EXIT
(cd "$checkout"; cargo build --locked -p modsec --example t2305_pair) > "$out/rust-build.log" 2>&1
g++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native" > "$out/native-build.log" 2>&1
for conf in "$root"/fixtures/*.conf; do
 name=$(basename "$conf" .conf)
 "$out/native" "$conf" "$root/fixtures/cases.tsv" > "$out/$name.native.tsv" 2> "$out/$name.native.stderr"
 "$checkout/target/debug/examples/t2305_pair" "$conf" "$root/fixtures/cases.tsv" > "$out/$name.rust.tsv" 2> "$out/$name.rust.stderr"
done
