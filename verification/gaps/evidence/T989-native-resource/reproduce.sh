#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
c++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
mkdir -p outcomes
for f in fixtures/*.conf; do
  ./client "$PWD/$f" > "outcomes/$(basename "$f").stdout" 2>"outcomes/$(basename "$f").stderr"
done
