#!/bin/bash
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=${1:-/workspace}
sha=11519384784a898bd79ba2a4f6c78c37b934000b
src=$(mktemp -d /tmp/t1637-pr864.XXXXXX)
git -C "$repo" archive "$sha" | tar -x -C "$src"
mkdir -p "$src/crates/modsec/examples"
cp "$here/rust-initial.rs" "$src/crates/modsec/examples/t1637_pair.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$here/target-final-115193" \
    cargo build --manifest-path "$src/Cargo.toml" --locked --offline \
    -p modsec --example t1637_pair
mkdir -p "$here/bin" "$here/raw-final-334-115193"
g++ -std=c++17 -Wall -Wextra -Werror "$here/native.cpp" \
    $(pkg-config --cflags --libs modsecurity) -o "$here/bin/native"
cp "$here/target-final-115193/debug/examples/t1637_pair" "$here/bin/rust-final"
: > "$here/raw-final-334-115193/status.tsv"
for conf in "$here"/fixtures/*.conf "$here"/fixtures-expanded/*.conf; do
    name=$(basename "$conf" .conf)
    for client in native rust-final; do
        set +e
        "$here/bin/$client" "$conf" "$here/transactions.tsv" \
            > "$here/raw-final-334-115193/$name.$client.stdout" \
            2> "$here/raw-final-334-115193/$name.$client.stderr"
        status=$?
        set -e
        printf '%s\t%s\t%s\n' "$name" "$client" "$status" \
            >> "$here/raw-final-334-115193/status.tsv"
    done
done
