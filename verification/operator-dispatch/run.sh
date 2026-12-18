#!/usr/bin/env bash
# Only fixed benign synthetic input and local temporary output.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
scratch=$(mktemp -d /tmp/modsec-operator-garden.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
out="$root/verification/operator-dispatch/evidence"
g++ -std=c++17 -Wall -Wextra -Werror "$root/verification/operator-dispatch/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native"
(cd "$scratch"; LD_LIBRARY_PATH=/usr/local/lib ./native > "$out/native.raw")
cp "$scratch/garden.debug" "$out/native.debug.raw"
(cd "$root"; cargo run -p modsec --locked --example operator_dispatch > "$out/rust.after.raw")
python3 "$root/verification/operator-dispatch/compare.py"
