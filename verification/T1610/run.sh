#!/bin/bash
set -eu
cd /tmp/plum1610
python3 fixtures.py
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native >raw/build.stdout 2>raw/build.stderr
for ending in lf crlf; do
 for mode in memory file; do
  for suffix in '' '-root'; do
   name="$ending-$mode${suffix}"
   ./native "$mode" "fixtures/$ending${suffix}.conf" >"raw/$name.stdout" 2>"raw/$name.stderr"
   echo "$name exit=$?"
  done
 done
done
