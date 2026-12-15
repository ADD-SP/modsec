#!/bin/bash
set -eu
cd "$(dirname "$0")"
export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig
export LD_LIBRARY_PATH=/usr/local/lib
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -pthread -o client
python3 generate.py
sed 's/expirevar:ip.apple=2/expirevar/' seconds.conf > noargument.conf
mkdir -p rerun
for c in *.conf; do ./client "$c" > "rerun/${c%.conf}.raw" 2>&1 & done
wait
