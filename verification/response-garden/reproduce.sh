#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/response-garden}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/response-garden/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example response_garden
for conf in verification/response-garden/*.conf; do
 name=$(basename "$conf" .conf)
 "$out/native" "$conf" verification/response-garden/inputs.tsv > "$out/$name.native"
 target/debug/examples/response_garden "$conf" verification/response-garden/inputs.tsv > "$out/$name.rust"
done
for native in "$out"/*.native; do
 cmp "$native" "${native%.native}.rust" || exit 1
done
