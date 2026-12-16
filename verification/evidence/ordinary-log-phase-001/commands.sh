#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Fixtures already preserved; optional deterministic regeneration: python3 generate.py
sha256sum -c fixtures.sha256
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o native >build.stdout 2>build.stderr
./native fixtures/*.conf >raw.tsv 2>raw.stderr
python3 normalize.py
# Provenance (Appendix-A paths required): python3 provenance.py
