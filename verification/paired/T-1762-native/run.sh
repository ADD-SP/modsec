#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p raw
python3 generate.py
g++ -std=c++17 -Wall -Wextra native.cpp -o native $(pkg-config --cflags --libs modsecurity) > raw/build.txt 2>&1
for config in rules/*.conf; do
 ./native "$config" inputs.txt > "raw/$(basename "$config" .conf).txt" 2>&1
done
python3 summarize.py
python3 assert-outcomes.py > assertions.txt
bash capture-environment.sh
python3 check-source.py > source-tree-check.txt
