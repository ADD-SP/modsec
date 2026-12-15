#!/bin/bash
set -euxo pipefail
cd /tmp/severity-precedence-1300
for name in boundary correction; do
  g++ -std=c++17 -Wall -Wextra -pedantic "$name.cpp" $(pkg-config --cflags --libs modsecurity) -o "$name"
  ./"$name" > "$name-results.txt"
done
