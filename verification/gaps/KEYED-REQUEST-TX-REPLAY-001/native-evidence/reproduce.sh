#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native >build.log 2>&1
for mode in none lowercase; do
 ./native "$mode.conf" inputs.tsv >"$mode.out" 2>"$mode.err"
done
./native minimal.conf minimal-inputs.tsv >minimal.out 2>minimal.err
python3 check.py >checks.log
