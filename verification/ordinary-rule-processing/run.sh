#!/usr/bin/env bash
# No external inputs, traffic, native edits, or data-directed paths.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
scratch=$(mktemp -d /tmp/modsec-garden.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
out="$root/verification/ordinary-rule-processing/evidence"
g++ -std=c++17 -Wall -Wextra -Werror "$root/verification/ordinary-rule-processing/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native"
(cd "$scratch"; LD_LIBRARY_PATH=/usr/local/lib ./native > "$out/native.raw")
cp "$scratch/garden.debug" "$out/native.debug.raw"
(cd "$root"; cargo run -p modsec --locked --example ordinary_rule_processing > "$out/rust.raw")
{ pkg-config --modversion modsecurity; rustc --version; cargo --version; sha256sum /opt/modsecurity-v3.0.17.tar.gz; } > "$out/versions.txt"
