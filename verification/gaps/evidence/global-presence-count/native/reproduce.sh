#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o client >build.log 2>&1
./client rules.conf uris.txt >native.txt 2>native-server-log.txt
./client negative.conf uris.txt >negative.txt 2>negative-server-log.txt
