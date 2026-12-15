#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client
for config in fixtures/*.conf; do
  echo "=== $config ==="
  LD_LIBRARY_PATH=/usr/local/lib ./client "$config"
done
