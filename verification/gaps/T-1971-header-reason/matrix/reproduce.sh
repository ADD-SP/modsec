#!/bin/bash
# Restore source/evidence bundle to /tmp/matrix1971; exact clean product at /workspace.
set -euo pipefail
cd /tmp/matrix1971
test "$(git -C /workspace rev-parse HEAD)" = a7adcc604c373a35623e1d48f9540795d898af59
cmp /workspace/Cargo.lock product.Cargo.lock
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o native >native-build.out 2>native-build.err
RUSTFLAGS='-D warnings' cargo build --locked --offline --manifest-path client/Cargo.toml >rust-build.out 2>rust-build.err
for c in shared quiet transformed negated contains empty-operand invalid-phase; do
 ./native "$PWD/$c.conf" "$PWD/input.tsv" >"$c.native.out" 2>"$c.native.err"
 ./client/target/debug/matrix1971 "$PWD/$c.conf" "$PWD/input.tsv" >"$c.rust.out" 2>"$c.rust.err"
done
for item in upper:transformed upper-ordinary:shared; do
 c="${item%%:*}"; rules="${item#*:}"
 ./native "$PWD/$rules.conf" "$PWD/upper.tsv" >"$c.native.out" 2>"$c.native.err"
 ./client/target/debug/matrix1971 "$PWD/$rules.conf" "$PWD/upper.tsv" >"$c.rust.out" 2>"$c.rust.err"
done
python3 provenance.py >provenance.out 2>provenance.err
python3 normalize.py >normalization.out 2>normalization.err
git -C /workspace rev-parse HEAD >endpoint-after.txt
