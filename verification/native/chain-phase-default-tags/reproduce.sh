#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
printf 'pkg-config modsecurity: '; pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/chain-tags-native
/tmp/chain-tags-native "$PWD/chain-min.conf" > native.raw 2> native.stderr
cat native.raw
