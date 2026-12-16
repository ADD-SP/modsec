#!/bin/bash
set -eu
cd /tmp/t1586-before
pkg-config --modversion --cflags --libs modsecurity > native-pkg-config.txt
g++ -std=c++17 native.cpp -o native $(pkg-config --cflags --libs modsecurity) >native-build.log 2>&1
(cd product; cargo build --locked -p modsec --example t1586_before --target-dir /tmp/t1586-before/target) >rust-build.log 2>&1
for c in single-none single-lowercase ab-none ab-lowercase ba-none ba-lowercase ab-match-none ab-match-lowercase ba-match-none ba-match-lowercase legacy-ab legacy-ba; do
 input=inputs.tsv; [[ $c != legacy* ]] || input=legacy.tsv
 ./native "$PWD/$c.conf" "$PWD/$input" >"$c.native.raw" 2>"$c.native.stderr"
 ./target/debug/examples/t1586_before "$PWD/$c.conf" "$PWD/$input" >"$c.rust.raw" 2>"$c.rust.stderr"
done
