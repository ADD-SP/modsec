#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p raw fixtures
python3 generate.py
c++ -std=c++17 -Wall -Wextra probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/action-boundary-probe > raw/build.txt 2>&1
for f in fixtures/*.conf; do
 for mode in file text separate; do
  /tmp/action-boundary-probe "$mode" "$PWD/$f" > "raw/$(basename "$f").$mode.txt" 2> "raw/$(basename "$f").$mode.stderr"
 done
done
python3 analyze.py > raw/analysis.txt
