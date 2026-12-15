#!/bin/bash
set -eu
cd "$(dirname "$0")"
python3 generate.py
mkdir -p raw
g++ -std=c++17 -Wall -Wextra -Werror probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe > raw/build.stdout 2>raw/build.stderr
for input in fixtures/*.conf; do
  [[ "$input" == fixtures/ordered-* ]] && continue
  for mode in text labeled file; do
    ./probe "$mode" "$PWD/$input" > "raw/$(basename "$input" .conf)-$mode.stdout" 2> "raw/$(basename "$input" .conf)-$mode.stderr"
  done
done

./probe ordered "$PWD/fixtures/ordered-A.conf" "$PWD/fixtures/ordered-B.conf" >raw/ordered.stdout 2>raw/ordered.stderr
