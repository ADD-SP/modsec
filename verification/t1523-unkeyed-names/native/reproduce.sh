#!/bin/sh
set -eu
cd "$(dirname "$0")"
c++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native >build.stdout 2>build.stderr
./native rules.conf cases.tsv >native.stdout 2>native.stderr
./native minimal.conf minimal.tsv >minimal.stdout 2>minimal.stderr
python3 check.py >check.stdout 2>check.stderr
