#!/bin/bash
set -eu
# Usage: bash reproduce.sh /path/to/authorized/source full_commit_sha label /tmp/build-dir
root=$(cd "$(dirname "$0")" && pwd)
source=$1; sha=$2; label=$3; build=$4
mkdir -p "$build"
git clone --shared --no-checkout "$source" "$build/source" >"$build/clone.log" 2>&1
git -C "$build/source" checkout --detach "$sha" >>"$build/clone.log" 2>&1
test "$(git -C "$build/source" rev-parse HEAD)" = "$sha"
cp "$root/rust.rs" "$build/source/crates/modsec/examples/t2258_evidence.rs"
CARGO_TARGET_DIR="$build/target" cargo build --locked -p modsec --example t2258_evidence --manifest-path "$build/source/Cargo.toml" >"$build/rust-build.log" 2>&1
g++ -std=c++17 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$build/native" >"$build/native-build.log" 2>&1
bash "$root/run.sh" "$build/target/debug/examples/t2258_evidence" "$build/native" "$label"
python3 "$root/compare.py" "$label"
python3 "$root/state_assertions.py" "$label"
