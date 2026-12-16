#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
pkg-config --modversion modsecurity
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o client >build.stdout 2>build.stderr
./client >outcomes.txt 2>run.stderr
python3 check.py >check.stdout 2>check.stderr
cat check.stdout
