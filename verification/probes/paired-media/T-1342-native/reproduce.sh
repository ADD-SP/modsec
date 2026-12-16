#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
for config in Reject ProcessPartial; do
 for mode in each defer-p4 defer-p5; do
  ./native "$PWD/$config.conf" "$PWD/inputs.tsv" "$mode" >"$config.$mode.stdout" 2>"$config.$mode.stderr"
 done
 ./native "$PWD/$config.conf" "$PWD/isolation.tsv" each >"$config.isolation.stdout" 2>"$config.isolation.stderr"
done
for mode in each defer-p4 defer-p5; do
 ./native "$PWD/minimized-Reject.conf" "$PWD/minimized.tsv" "$mode" >"minimized-Reject.$mode.stdout" 2>"minimized-Reject.$mode.stderr"
done
