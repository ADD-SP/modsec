#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native > build.stdout 2> build.stderr
./native rules.conf inputs.tsv keys.txt > native.stdout 2> native.stderr
./native minimal.conf minimal-inputs.tsv minimal-keys.txt > minimal.stdout 2> minimal.stderr
./native repeated-minimal.conf minimal-inputs.tsv minimal-keys.txt > repeated-minimal.stdout 2> repeated-minimal.stderr
python3 summarize.py > summary-readable.txt
