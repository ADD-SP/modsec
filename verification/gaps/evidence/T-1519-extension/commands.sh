#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
python3 generate.py
g++ -std=c++17 -O2 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
for f in fixtures/*.conf; do
 for mode in memory file; do
  ./native "$mode" "$PWD/$f" >"raw/$(basename "$f").$mode.stdout" 2>"raw/$(basename "$f").$mode.stderr"
 done
done
