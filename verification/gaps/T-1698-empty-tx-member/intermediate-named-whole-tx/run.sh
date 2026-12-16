#!/bin/sh
set -eu
cd "$(dirname "$0")"
pkg-config --modversion modsecurity > raw/pkg-version.txt
pkg-config --cflags --libs modsecurity > raw/pkg-flags.txt
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native 2>raw/build.stderr
for f in fixtures/*.conf; do
 n=$(basename "$f" .conf)
 ./native "$f" fixtures/transactions.txt > "raw/$n.stdout" 2> "raw/$n.stderr"
done
