#!/usr/bin/env bash
set -euo pipefail
# Run from extracted evidence, passing a disposable exact-revision source checkout.
root=$(cd "$(dirname "$0")" && pwd)
checkout=$1
out=$2
mkdir -p "$out"
git -C "$checkout" rev-parse HEAD > "$out/endpoint.txt"
cp "$root/client.rs" "$checkout/crates/modsec/examples/t2379_pair.rs"
g++ -std=c++17 "$root/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native" >"$out/native-build.log" 2>&1
"$out/native" "$root" > "$out/native.raw" 2> "$out/native.stderr"
(cd "$checkout" && cargo run --locked -p modsec --example t2379_pair -- "$root") > "$out/rust.raw" 2> "$out/rust-build.log"
