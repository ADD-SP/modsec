#!/bin/sh
# Run in the directory containing the restored plain artifact files.
set -eu
pkg-config --modversion modsecurity
g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1369-native-client
/tmp/t1369-native-client original-common.conf > original-load.txt 2>&1
/tmp/t1369-native-client minimal-load.conf > minimal-load.raw.txt 2>&1
for c in selected unselected; do
  for b in valid incomplete above-cap empty; do
    /tmp/t1369-native-client "$c.conf" "$b.json" > "$c-$b.raw.txt" 2>&1
  done
done
python3 assertions.py
