#!/bin/bash
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -o client 2>build.stderr
./client keyed.conf uris.txt > keyed.raw 2>keyed.stderr
./client bare.conf uris.txt > bare.raw 2>bare.stderr
