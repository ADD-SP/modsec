#!/bin/bash
set -euo pipefail
checkout=$1; label=$2; expected=$3
root=$(cd "$(dirname "$0")/.." && pwd)
actual=$(git -C "$checkout" rev-parse HEAD)
[[ "$actual" == "$expected" ]]
[[ -z $(git -C "$checkout" status --porcelain) ]]
printf '%s\n' "$actual" > "$root/results/$label-revision.txt"
target=/workspace/target
(cd "$checkout"; RUSTC_WRAPPER= RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$target" cargo build --locked -p modsec) > "$root/results/$label-build.log" 2>&1
rustc --edition=2024 -D warnings "$root/source/client.rs" -L "dependency=$target/debug/deps" --extern "modsec=$target/debug/libmodsec.rlib" $(find "$target/debug/build" -type d -name out -printf '-L native=%p -L dependency=%p ') -o "/tmp/T2165-client-$label" >> "$root/results/$label-build.log" 2>&1
python3 "$root/source/run.py" "/tmp/T2165-client-$label" "$label"
