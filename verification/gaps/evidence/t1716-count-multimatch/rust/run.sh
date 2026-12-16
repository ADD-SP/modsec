#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../../../../.." && pwd)
EVIDENCE="$ROOT/verification/gaps/evidence/t1716-count-multimatch"
NATIVE="$EVIDENCE/native"
RUST="$EVIDENCE/rust"
cd "$ROOT"
# Keep Cargo artifacts isolated from project or prior-reference targets.
export CARGO_TARGET_DIR=/tmp/modsec-t1716-corrected-rust-target
export RUSTFLAGS='-D warnings'
cargo build --locked -p modsec --example t1716_count_rounds > "$RUST/build.stdout" 2> "$RUST/build.stderr"
cargo run --locked -p modsec --example t1716_count_rounds -- "$NATIVE/rules.conf" "$NATIVE/inputs.tsv" "$NATIVE/keys.txt" > "$RUST/native-matrix.stdout" 2> "$RUST/native-matrix.stderr"
python3 "$RUST/check.py" > "$RUST/check.stdout" 2> "$RUST/check.stderr"
