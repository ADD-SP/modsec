#!/bin/bash
set -eu
# CHECKOUT is disposable and pinned by caller; product code is never edited.
checkout=$(realpath "$1")
out=$(realpath -m "$2")
shared=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out" "$checkout/crates/modsec/examples"
git -C "$checkout" rev-parse HEAD > "$out/endpoint.txt"
cp "$shared/client.rs" "$checkout/crates/modsec/examples/t2398_pair.rs"
g++ -std=c++17 "$shared/client.cpp" -o "$out/native-client" $(pkg-config --cflags --libs modsecurity) > "$out/native-build.stdout" 2> "$out/native-build.stderr"
(cd "$checkout" && cargo build --locked -p modsec --example t2398_pair) > "$out/rust-build.stdout" 2> "$out/rust-build.stderr"
(cd "$shared" && sha256sum *.conf cases.tsv configs.txt) > "$out/inputs.before.sha256"
stat -c '%n %d %i %s' "$shared"/*.conf "$shared/cases.tsv" "$shared/configs.txt" > "$out/physical.before.txt"
"$out/native-client" "$shared" > "$out/native.raw" 2> "$out/native.stderr"
(cd "$checkout" && cargo run --locked -p modsec --example t2398_pair -- "$shared") > "$out/rust.raw" 2> "$out/rust.stderr"
(cd "$shared" && sha256sum *.conf cases.tsv configs.txt) > "$out/inputs.after.sha256"
stat -c '%n %d %i %s' "$shared"/*.conf "$shared/cases.tsv" "$shared/configs.txt" > "$out/physical.after.txt"
cmp "$out/inputs.before.sha256" "$out/inputs.after.sha256"
cmp "$out/physical.before.txt" "$out/physical.after.txt"
