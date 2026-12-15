#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 generate.py
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
{ for f in *.conf; do echo "=== $f ==="; ./client "$f"; done; } > raw.txt 2>raw-stderr.txt
python3 summarize.py > summary.txt
