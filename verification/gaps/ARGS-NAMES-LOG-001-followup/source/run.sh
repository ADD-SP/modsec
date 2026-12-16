#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p raw
python3 generate.py
# Binary outside source-only bundle.
g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o ../native $(pkg-config --cflags --libs modsecurity) >raw/build.stdout 2>raw/build.stderr
for family in get post; do
 for variant in on off unchanged partial miss minimal; do
  ../native "fixtures/$family-$variant.conf" "fixtures/$family.tsv" >"raw/$family-$variant.stdout" 2>"raw/$family-$variant.stderr"
 done
done
