#!/bin/bash
set -euo pipefail
repo=${1:?repository path required}
root=${2:?physical fixture directory, e.g. /tmp/t2079-before}
head=f3167537aba2a7fc9caed3f4aa7bb59bb730467d
scratch=$(mktemp -d /tmp/t2079-after-repro.XXXXXX)
git -C "$repo" archive "$head" | tar -xf - -C "$scratch"
cp "$root/rust.rs" "$scratch/crates/modsec/examples/t2079_before.rs"
CARGO_TARGET_DIR="$scratch/target" RUSTFLAGS='-D warnings' cargo build --manifest-path "$scratch/Cargo.toml" -p modsec --example t2079_before --locked > "$root/after-build.log" 2>&1
for inputs in "$root" "$root/phase2"; do
 "$scratch/target/debug/examples/t2079_before" "$inputs" > "$inputs/rust-after.raw" 2>"$inputs/rust-after.stderr"
done
# Existing native.raw is unchanged BEFORE v3.0.17 observation, intentionally reused.
# Optional native reproduction (same inputs, public unchanged local v3.0.17):
# g++ -std=c++17 -Wall -Wextra "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native-client"
# for inputs in "$root" "$root/phase2"; do "$scratch/native-client" "$inputs" > "$inputs/native-reproduced.raw" 2>"$inputs/native-reproduced.stderr"; done
python3 "$root/compare-after.py"
