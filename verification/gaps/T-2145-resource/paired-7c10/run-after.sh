#!/bin/bash
set -eu
cd /tmp/t2145-pairs
for f in cases/*.conf; do
 n=$(basename "$f" .conf); input=inputs.txt
 if [ "$n" = public-unbound ]; then input=public-inputs.txt; fi
 /tmp/t2145-native "$PWD/$f" "$PWD/$input" > "raw/$n.native-after.txt" 2> "raw/$n.native-after.err"
 target/debug/t2145-pairs "$PWD/$f" "$PWD/$input" > "raw/$n.rust-after.txt" 2> "raw/$n.rust-after.err"
done
target/debug/host > host-after.txt
