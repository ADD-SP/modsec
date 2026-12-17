#!/bin/bash
set -eu
cd /tmp/t2145-pairs
for f in cases/*.conf; do
 n=$(basename "$f" .conf); input=inputs.txt
 if [ "$n" = public-unbound ]; then input=public-inputs.txt; fi
 /tmp/t2145-native "$PWD/$f" "$PWD/$input" > "raw/$n.native-fa120.txt" 2> "raw/$n.native-fa120.err"
 target/debug/t2145-pairs "$PWD/$f" "$PWD/$input" > "raw/$n.rust-fa120.txt" 2> "raw/$n.rust-fa120.err"
done
target/debug/host > host-fa120.txt
