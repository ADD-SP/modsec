#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=${1:-/workspace}
sha=93b1208dcac485e0d1bf3c3e53b7e64516b9e5eb
src=$(mktemp -d /tmp/t1637-pr864.XXXXXX)
git -C "$repo" archive "$sha" | tar -x -C "$src"
mkdir -p "$src/crates/modsec/examples"
cp "$here/rust-initial.rs" "$src/crates/modsec/examples/t1637_pair.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$here/target-final-93b120" \
    cargo build --manifest-path "$src/Cargo.toml" --locked --offline \
    -p modsec --example t1637_pair
mkdir -p "$here/bin" "$here/raw-final-93b120"
g++ -std=c++17 -Wall -Wextra -Werror "$here/native.cpp" \
    $(pkg-config --cflags --libs modsecurity) -o "$here/bin/native"
cp "$here/target-final-93b120/debug/examples/t1637_pair" "$here/bin/rust-final"
: > "$here/raw-final-93b120/status.tsv"
for conf in "$here"/fixtures/*.conf; do
    name=$(basename "$conf" .conf)
    for client in native rust-final; do
        set +e
        "$here/bin/$client" "$conf" "$here/transactions.tsv" \
            > "$here/raw-final-93b120/$name.$client.stdout" \
            2> "$here/raw-final-93b120/$name.$client.stderr"
        status=$?
        set -e
        printf '%s\t%s\t%s\n' "$name" "$client" "$status" \
            >> "$here/raw-final-93b120/status.tsv"
    done
done
