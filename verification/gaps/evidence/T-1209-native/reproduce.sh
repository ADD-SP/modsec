#!/bin/bash
set -eu
cd "$(dirname "$0")"
python3 generate.py
g++ -std=c++17 -O2 -Wall -Wextra client.cc -o client $(pkg-config --cflags --libs modsecurity) -pthread
./client "$PWD/fruit.conf"
