#!/bin/bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
: > outcomes.txt
for config in fixtures/original.conf fixtures/unbound-colon.conf fixtures/unbound-dot.conf fixtures/bound-colon.conf fixtures/bound-dot.conf fixtures/unbound-appended.conf fixtures/bound-appended.conf; do
 ./client "$config" >> outcomes.txt 2>&1
done
