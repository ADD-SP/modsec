#!/bin/bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -O2 -Wall -Wextra client.cc -o client $(pkg-config --cflags --libs modsecurity) -pthread 2>build.txt
for layout in combined separate; do
 for fraction in 0.10 0.80; do
  ./client "$PWD/$layout.conf" "$fraction" >"$layout-$fraction.txt" 2>&1
 done
done
for layout in combined-lower separate-lower combined-bound-lower separate-bound-lower combined-bound-upper separate-bound-upper; do
 for fraction in 0.10 0.80; do
  ./client "$PWD/$layout.conf" "$fraction" >"$layout-$fraction.txt" 2>&1
 done
done
python3 summarize.py > summary.txt
