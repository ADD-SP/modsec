#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
checkout=$1
label=$2
scratchbin=${3:-/tmp/t2259-pairs/bin}
mkdir -p "$scratchbin" "$here/raw/$label"
git -C "$checkout" rev-parse HEAD > "$here/raw/$label/endpoint.txt"
cp "$here/client.rs" "$checkout/crates/modsec/examples/t2259_pairs.rs"
(cd "$checkout"; RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t2259_pairs) >"$here/raw/$label/rust-build.txt" 2>&1
cp "$checkout/target/debug/examples/t2259_pairs" "$scratchbin/rust-$label"
g++ -std=c++17 -Wall -Wextra -Werror "$here/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratchbin/native-$label" > "$here/raw/$label/native-build.txt" 2>&1
for f in "$here"/fixtures/*.conf; do
 name=$(basename "$f" .conf)
 "$scratchbin/native-$label" "$f" "${f%.conf}.tsv" > "$here/raw/$label/$name.native.tsv" 2> "$here/raw/$label/$name.native.stderr"
 "$scratchbin/rust-$label" "$f" "${f%.conf}.tsv" > "$here/raw/$label/$name.rust.tsv" 2> "$here/raw/$label/$name.rust.stderr"
done
