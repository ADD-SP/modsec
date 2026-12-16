#!/bin/sh
# Source-only recipe; supplied /opt and /usr/local reference environment.
# Run from directory containing native.cpp and physical fixtures/.
set -eu
c++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
mkdir -p raw
# Exact archived fixtures are sufficient. generate.py reproduces them if desired:
# python3 generate.py
python3 integrity.py >integrity.status
python3 run.py >run.status
python3 summarize.py >summarize.status 2>summarize.stderr
python3 check.py >check.status 2>check.stderr
