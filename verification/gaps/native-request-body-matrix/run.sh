#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror -O0 -g matrix.cpp -o matrix $(pkg-config --cflags --libs modsecurity)
./matrix base.conf fixtures.txt > reject.raw.txt 2>&1
./matrix partial.conf fixtures.txt > partial.raw.txt 2>&1
./matrix base.conf fixtures.txt > reject.repeat.raw.txt 2>&1
./matrix partial.conf fixtures.txt > partial.repeat.raw.txt 2>&1
python3 check.py | tee check-results.txt
