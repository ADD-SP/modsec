#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
python3 generate.py
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
for f in fixtures/*.conf; do
    ./client "$f" > "$(basename "$f" .conf).raw" 2> "$(basename "$f" .conf).stderr"
done
python3 check.py
