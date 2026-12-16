#!/bin/bash
set -eu
repo=${1:?usage: run-rust.sh REPOSITORY_ROOT OUTPUT_DIR}
out=${2:?usage: run-rust.sh REPOSITORY_ROOT OUTPUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
example="$repo/crates/modsec/examples/t1585_probe.rs"
cp "$here/rust_probe.rs" "$example"
trap 'rm -f "$example"' EXIT
for rules in "$here"/*.conf "$here"/variants/*.conf; do
    name=$(basename "$rules" .conf)
    input="$here/inputs.tsv"
    case "$name" in seeded-*) input="$here/seed-inputs.tsv";; esac
    (cd "$repo" && cargo run --locked --quiet -p modsec --example t1585_probe -- "$rules" "$input") >"$out/$name.rust.raw"
done
