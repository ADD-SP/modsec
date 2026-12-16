#!/bin/sh
# Run in a copied evidence directory to preserve the recorded raw observations.
set -eu
cd "$(dirname "$0")"
python3 generate.py
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1579-native-client >build.stdout 2>build.stderr
for mode in get post response; do
    conf=args-$mode
    test "$mode" != response || conf=response
    /tmp/t1579-native-client "$conf.conf" transactions.tsv "$mode" >"native-$mode.txt" 2>"native-$mode.stderr"
    /tmp/t1579-native-client "decimal-$mode.conf" transactions.tsv "$mode" >"decimal-$mode.txt" 2>"decimal-$mode.stderr"
done
/tmp/t1579-native-client minimal.conf transactions.tsv get >minimal.txt 2>minimal.stderr
python3 check.py >check.stdout 2>check.stderr
