#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")"; pwd)
checkout=$1; expected=$2; output=$3
test "$(git -C "$checkout" rev-parse HEAD)" = "$expected"
mkdir -p "$output"
printf '%s\n' "$expected" > "$output/endpoint.txt"
cp "$root/client.rs" "$checkout/crates/modsec/examples/t2313_pair.rs"
g++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$output/native" >"$output/build-native.log" 2>&1
(cd "$checkout"; cargo build --locked -p modsec --example t2313_pair) > "$output/build-rust.log" 2>&1
bin=$(cd "$checkout"; cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"]+"/debug/examples/t2313_pair")')
for conf in "$root"/fixtures/*.conf; do
 name=$(basename "$conf" .conf)
 "$output/native" "$conf" "$root/fixtures/$name.tsv" > "$output/$name.native.tsv" 2>"$output/$name.native.stderr"
 "$bin" "$conf" "$root/fixtures/$name.tsv" > "$output/$name.rust.tsv" 2>"$output/$name.rust.stderr"
done
rm "$output/native"
