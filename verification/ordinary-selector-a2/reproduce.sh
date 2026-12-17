#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
out=$(mktemp -d /tmp/ordinary-selector-a2.XXXXXX)
printf 'Source revision: '; git rev-parse HEAD
rustc --version
cargo --version
pkg-config --modversion modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz
c++ -std=c++17 verification/ordinary-selector-a2/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
"$out/native" "$PWD/verification/ordinary-selector-a2/rules.conf" > "$out/native.out" 2> "$out/native.stderr"
cargo test -p modsec --test chained_rules --locked safe_collection_order_composes_with_mixed_replay_and_later_tx_reads -- --nocapture > "$out/rust.out" 2> "$out/rust.stderr"
grep '^SEM ' "$out/native.out" > "$out/native.sem"
grep '^SEM ' "$out/rust.out" > "$out/rust.sem"
cmp "$out/native.sem" "$out/rust.sem"
printf 'Eight ordered semantic records agree; raw output: %s\n' "$out"
