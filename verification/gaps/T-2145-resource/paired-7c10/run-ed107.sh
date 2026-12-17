#!/bin/bash
set -eu
cd /tmp/t2145-pairs
for f in cases/*.conf; do
 n=$(basename "$f" .conf); input=inputs.txt
 if [ "$n" = public-unbound ]; then input=public-inputs.txt; fi
 /tmp/t2145-native "$PWD/$f" "$PWD/$input" > "raw/$n.native-ed107.txt" 2> "raw/$n.native-ed107.err"
 target/debug/t2145-pairs "$PWD/$f" "$PWD/$input" > "raw/$n.rust-ed107.txt" 2> "raw/$n.rust-ed107.err"
done
target/debug/host > host-ed107.txt
