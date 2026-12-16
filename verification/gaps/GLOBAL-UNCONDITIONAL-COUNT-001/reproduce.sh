#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o client >build.log 2>&1
./client original.conf original-inputs.txt >original.raw 2>original.stderr
./client minimal.conf minimal-inputs.txt >minimal.raw 2>minimal.stderr
for state in absent populated empty rebind; do
 ./client "$state.conf" minimal-inputs.txt >"$state.raw" 2>"$state.stderr"
done
for state in populated empty rebind; do
 ./client "setup-order-control/$state.conf" minimal-inputs.txt >"setup-order-control/$state.raw" 2>"setup-order-control/$state.stderr"
done
for state in absent populated empty; do
 ./client "text-$state.conf" minimal-inputs.txt >"text-$state.raw" 2>"text-$state.stderr"
done
if [ -f rules.conf ]; then ./client rules.conf inputs.txt >native.raw 2>native.stderr; fi
