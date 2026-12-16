#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 native.cpp -o /tmp/t1532-pair-native $(pkg-config --cflags --libs modsecurity)
for config in ./*.conf; do
  /tmp/t1532-pair-native "$config" ./cases.tsv > "${config%.conf}.out" 2> "${config%.conf}.stderr"
done
