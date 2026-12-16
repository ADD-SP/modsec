#!/bin/sh
set -eu
cd "$(dirname "$0")"
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native >build.stdout 2>build.stderr
./native shared.conf >native.tsv 2>native.stderr
python3 check.py >check.stdout 2>check.stderr
