#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p raw
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native1751-client >raw/build.stdout 2>raw/build.stderr
for f in fixtures/*.conf; do
 for mode in file text; do
  /tmp/native1751-client "$mode" "$PWD/$f" "$PWD/inputs.tsv" >"raw/$(basename "$f").$mode.stdout" 2>"raw/$(basename "$f").$mode.stderr"
 done
done
python3 analyze.py >raw/analysis.stdout 2>raw/analysis.stderr
