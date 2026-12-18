#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
out="$root/verification/operator-rendering/evidence"
scratch=$(mktemp -d /tmp/modsec-rendering.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
g++ -std=c++17 -Wall -Wextra -Werror "$root/verification/operator-rendering/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$scratch/native"
cp "$root/verification/operator-rendering/rules.conf" "$scratch/rules.conf"
for level in 0 3 4 5 9 13; do
    rm -f "$scratch/native.debug"
    (cd "$scratch"; ./native "$level" >"$out/native.level$level.stdout")
    cp "$scratch/native.debug" "$out/native.level$level"
done
(cd "$root"; cargo run -p modsec --locked --example operator_rendering >"$out/rust.after.raw")
python3 "$root/verification/operator-rendering/compare.py"
