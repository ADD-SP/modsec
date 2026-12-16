#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p raw
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native > raw/build.txt 2>&1
: > raw/run-status.txt
for f in rules/*.conf; do
 name=$(basename "$f" .conf)
 if ./native "$f" inputs.txt > "raw/$name.txt" 2>&1; then result=0; else result=$?; fi
 printf '%s %s\n' "$name" "$result" >> raw/run-status.txt
 if [[ "$name" == fresh_literal ]]; then [[ "$result" == 3 ]]; else [[ "$result" == 0 ]]; fi
done
python3 summarize.py > raw/summary-check.txt 2>&1
