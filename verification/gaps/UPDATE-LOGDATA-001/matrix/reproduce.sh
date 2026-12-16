#!/bin/sh
set -eu
cd "$(dirname "$0")"
pkg-config --modversion modsecurity
c++ -std=c++17 probe.cpp $(pkg-config --cflags --libs modsecurity) -o probe
mkdir -p raw
: >run-status.txt
for path in fixtures/*.conf; do
 name=$(basename "$path" .conf)
 ./probe "$PWD/$path" >"raw/$name.stdout" 2>"raw/$name.stderr"
 echo "$name exit=$?" >>run-status.txt
done
python3 check.py >check.stdout 2>check.stderr
cat check.stdout
