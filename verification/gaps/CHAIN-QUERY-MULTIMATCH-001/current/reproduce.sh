#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
out=${1:?provide an empty output directory}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
for name in starter interior terminal identity return; do
    for mode in none observer; do
        "$out/native" "$name.conf" "$mode" >"$out/$name-$mode.out" 2>"$out/$name-$mode.stderr"
        diff -u "$name-$mode.out" "$out/$name-$mode.out"
    done
done
