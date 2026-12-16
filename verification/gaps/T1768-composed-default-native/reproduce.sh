#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 generate.py
g++ -std=c++17 -O0 -g client.cpp -o /tmp/native-fruit-client $(pkg-config --cflags --libs modsecurity)
python3 run.py > summary.txt
python3 verify.py > verification.txt
cat verification.txt
