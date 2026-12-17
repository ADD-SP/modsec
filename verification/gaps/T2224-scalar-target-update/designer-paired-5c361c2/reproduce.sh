#!/bin/sh
set -eu
# Run from extracted evidence directory; REPO is a clone containing both endpoints.
D=$(pwd)
: "${REPO:?set REPO to source repository}"
mkdir -p raw
for pair in before:42f2c8a8056f3a69dced3375b68fd8c13b395bfe after:5c361c2e76ebc9dcb44ab5af063b9a175c7b71b6; do
 label=${pair%%:*}; sha=${pair#*:}
 git -C "$REPO" worktree add --detach "$D/$label" "$sha"
 test "$(git -C "$D/$label" rev-parse HEAD)" = "$sha"
 test -z "$(git -C "$D/$label" status --porcelain)"
 mkdir -p "$D/client-$label/src"
 cp clients/scalar_target_measure.rs "$D/client-$label/src/main.rs"
 printf '[package]\nname="scalar-pair-client"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/%s/crates/modsec"}\n' "$D" "$label" > "$D/client-$label/Cargo.toml"
 cp "$D/$label/Cargo.lock" "$D/client-$label/Cargo.lock"
 (cd "$D/client-$label"; cargo run --offline -- "$D/inputs") >"raw/rust-$label.txt" 2>"raw/$label-cargo-client.txt"
done
g++ -std=c++17 clients/native_measure.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2224-native-replay
/tmp/t2224-native-replay "$D/inputs" >raw/native.txt 2>raw/native.stderr
python3 compare.py
