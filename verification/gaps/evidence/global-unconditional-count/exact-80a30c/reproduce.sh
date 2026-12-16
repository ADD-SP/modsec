#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-t1601 >build.log 2>&1
/tmp/native-t1601 original.conf original-inputs.txt >original.raw 2>original.stderr
/tmp/native-t1601 presence.conf inputs.txt host >presence.raw 2>presence.stderr
