#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -o client >build.stdout 2>build.stderr
./client . >native.stdout 2>native.stderr
