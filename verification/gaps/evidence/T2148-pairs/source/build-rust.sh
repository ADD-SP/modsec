#!/bin/bash
set -euo pipefail
checkout=$1; label=$2
root=$(cd "$(dirname "$0")/.." && pwd)
target=/tmp/T2148-build-$label
mkdir -p "$target"
git -C "$checkout" rev-parse HEAD > "$root/results/$label-revision.txt"
(cd "$checkout"; RUSTC_WRAPPER= RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$target" cargo build --locked -p modsec) > "$root/results/$label-build.log" 2>&1
rustc --edition=2024 -D warnings "$root/source/client.rs" -L "dependency=$target/debug/deps" --extern "modsec=$target/debug/libmodsec.rlib" $(find "$target/debug/build" -type d -name out -printf '-L native=%p -L dependency=%p ') -o "/tmp/T2148-client-$label" >> "$root/results/$label-build.log" 2>&1
python3 "$root/source/run.py" "/tmp/T2148-client-$label" "$label"
