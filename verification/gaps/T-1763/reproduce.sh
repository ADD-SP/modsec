#!/bin/bash
set -eu
cd /tmp/T-1763-native
mkdir -p raw-replay
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
for f in fixtures/*.conf; do
 n=$(basename "$f" .conf)
 ./native "/tmp/T-1763-native/$f" /tmp/T-1763-native/inputs.tsv >"raw-replay/$n.stdout" 2>"raw-replay/$n.stderr"
 echo 0 >"raw-replay/$n.status"
done
