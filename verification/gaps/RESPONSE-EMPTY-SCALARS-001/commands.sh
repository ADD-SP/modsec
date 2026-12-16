#!/bin/bash
set -eu
cd /tmp/T-1404-native-pre-response
python3 generate.py
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native > build.out 2>&1
./native rules.conf > raw.out 2> raw.stderr
python3 assert_results.py > assertions.out
./native minimal.conf > minimal.out 2> minimal.stderr
