#!/bin/bash
set -euo pipefail
# Run from a local checkout containing both recorded commits. No network.
E=/tmp/t1869-evidence
B=/tmp/t1869-build
mkdir -p "$B"/{before,after} "$E/raw"
git archive 68004842b952cd1e899bf5acdd670fe30ef3293b | tar -x -C "$B/before"
git archive ebd2a4944cf974ecca9f1bed0858bc47e5c92e96 | tar -x -C "$B/after"
python3 "$E/src/generate.py"
c++ -std=c++17 "$E/src/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$B/native" > "$E/raw/native-build.stdout" 2> "$E/raw/native-build.stderr"
for rev in before after; do
 mkdir -p "$B/$rev/crates/modsec/examples"
 cp "$E/src/rust.rs" "$B/$rev/crates/modsec/examples/ancestry_evidence.rs"
 cargo build --manifest-path "$B/$rev/Cargo.toml" -p modsec --example ancestry_evidence --locked --offline > "$E/raw/rust-$rev-build.stdout" 2> "$E/raw/rust-$rev-build.stderr"
done
python3 "$E/src/run.py" > "$E/raw/run-summary.stdout" 2> "$E/raw/run-summary.stderr"
python3 "$E/src/validate.py"
