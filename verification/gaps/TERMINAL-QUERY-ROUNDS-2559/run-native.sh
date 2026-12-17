#!/bin/sh
set -eu
p=verification/gaps/TERMINAL-QUERY-ROUNDS-2559
c++ -std=c++17 "$p/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/terminal2559-native
for name in public-case2 identity no-transform no-multimatch interior; do
  for mode in observer none; do
    /tmp/terminal2559-native "$p/$name.conf" "$mode" > "/tmp/$name.native-$mode.out" 2> /tmp/terminal2559-native.stderr
    cmp "$p/$name.native-$mode.out" "/tmp/$name.native-$mode.out"
  done
done
