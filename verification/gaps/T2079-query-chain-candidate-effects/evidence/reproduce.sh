#!/bin/bash
set -euo pipefail
repo=${1:?repository path required}
root=${2:?physical evidence fixture directory required}
base=751899b14aaaaf97ecc4ef466eca9664d0a6e392
scratch=$(mktemp -d /tmp/t2079-base-repro.XXXXXX)
git -C "$repo" archive "$base" | tar -x -C "$scratch"
cp "$root/rust.rs" "$scratch/crates/modsec/examples/t2079_before.rs"
g++ -std=c++17 -Wall -Wextra "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native-client" > "$root/native-build.log" 2>&1
CARGO_TARGET_DIR="$scratch/target" RUSTFLAGS='-D warnings' cargo build --manifest-path "$scratch/Cargo.toml" -p modsec --example t2079_before --locked > "$root/rust-build.log" 2>&1
for inputs in "$root" "$root/phase2"; do
 "$scratch/native-client" "$inputs" > "$inputs/native.raw" 2>"$inputs/native.stderr"
 "$scratch/target/debug/examples/t2079_before" "$inputs" > "$inputs/rust.raw" 2>"$inputs/rust.stderr"
done
python3 "$root/summarize.py" > "$root/summary.txt"
