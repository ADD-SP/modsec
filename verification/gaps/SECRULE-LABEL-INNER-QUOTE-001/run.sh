#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
here=verification/gaps/SECRULE-LABEL-INNER-QUOTE-001
out=${1:-/tmp/t2533-replay}
mkdir -p "$out" crates/modsec/examples
example=crates/modsec/examples/t2533_compare.rs
test ! -e "$example"
trap 'rm -f "$example"' EXIT
cp "$here/rust.rs" "$example"
g++ -std=c++17 "$here/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/native"
for case in msg tag combined nested-comma; do
    "$out/native" text "$here/$case.conf" > "$out/$case.native.stdout" 2> "$out/$case.native.stderr"
    cargo run -p modsec --example t2533_compare --locked -- "$here/$case.conf" > "$out/$case.rust.stdout" 2> "$out/$case.rust.stderr"
done
