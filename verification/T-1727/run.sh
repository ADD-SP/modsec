#!/bin/bash
set -eu
cd "$(dirname "$0")"
ulimit -c 0
python3 generate.py
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native >build.stdout 2>build.stderr
./native shared.conf inputs.tsv >native.stdout 2>native.stderr
python3 summarize.py >summary.stdout 2>summary.stderr
bash provenance.sh >provenance.stdout 2>provenance.stderr
sha256sum shared.conf inputs.tsv native.cpp generate.py summarize.py > shared-files.sha256
