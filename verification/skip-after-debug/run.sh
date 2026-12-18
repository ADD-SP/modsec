#!/usr/bin/env bash
# Freshly compile the public clients and run only benign, local garden inputs.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
scratch=$(mktemp -d /tmp/modsec-skip-garden.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
out="$root/verification/skip-after-debug/evidence"
c++ -std=c++17 -Wall -Wextra -Werror "$root/verification/skip-after-debug/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native"
mkdir "$scratch/native-run" "$scratch/rust-run"
(cd "$scratch/native-run"; LD_LIBRARY_PATH=/usr/local/lib "$scratch/native" "$root/verification/skip-after-debug/garden.conf" > "$out/native.raw" 2> "$out/native.stderr")
cp "$scratch/native-run/skip.debug" "$out/native.debug.raw"
(cd "$root"; cargo build -p modsec --example skip_after_debug --locked)
# Cargo's inherited target directory is retained; obtain its path without inspecting environment.
target=$(cd "$root"; cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
(cd "$scratch/rust-run"; "$target/debug/examples/skip_after_debug" > "$out/rust.after.raw")
python3 "$root/verification/skip-after-debug/compare.py"
