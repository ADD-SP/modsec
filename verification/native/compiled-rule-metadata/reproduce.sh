#!/usr/bin/env bash
set -eu
# Extract this bundle under /tmp, preserving /tmp/fruit-measure paths.
cd /tmp/fruit-measure
g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o client >build.log 2>&1
for f in *.conf; do ./client "$PWD/$f" >"${f%.conf}.out" 2>&1; done
