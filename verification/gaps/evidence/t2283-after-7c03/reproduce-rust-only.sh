#!/bin/sh
set -eu
# Extract bundle at /tmp/t2283-evidence; use a disposable exact source checkout.
# No reference rebuild or rerun: compares preserved reference raw observations.
checkout=$1
label=$2
src=/tmp/t2283-evidence
cp "$src/rust.rs" "$checkout/crates/modsec/examples/t2283_paired.rs"
git -C "$checkout" rev-parse HEAD >"$src/$label-endpoint.txt"
cargo build --locked --manifest-path "$checkout/Cargo.toml" -p modsec --example t2283_paired >"$src/$label-build.log" 2>&1
python3 "$src/run.py" "$label" "$checkout/target/debug/examples/t2283_paired"
python3 "$src/compare.py" "$label"
python3 "$src/assertions.py" "$label"
