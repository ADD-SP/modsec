#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p raw
g++ -std=c++17 -Wall -Wextra -Werror client.cc -o client $(pkg-config --cflags --libs modsecurity)
for fixture in fixtures/*.conf; do
  ./client "$fixture" > "raw/$(basename "$fixture" .conf).out" 2> "raw/$(basename "$fixture" .conf).err"
done
