#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
ldd ./native > linked-libraries.txt
for fixture in fixtures/*.conf; do
  for mode in text file labeled; do
    echo "=== $fixture $mode ==="
    ./native "$mode" "$fixture"
  done
done > outcomes.raw 2> outcomes.stderr
sha256sum native.cpp run.sh fixtures/*.conf > inputs.sha256
