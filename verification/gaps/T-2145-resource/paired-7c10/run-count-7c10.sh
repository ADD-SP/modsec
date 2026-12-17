#!/bin/bash
set -eu
cd /tmp/t2145-pairs
for f in count-controls/*.conf; do
 n=count-$(basename "$f" .conf)
 /tmp/t2145-native "$PWD/$f" "$PWD/inputs.txt" > "raw/$n.native-7c10.txt" 2> "raw/$n.native-7c10.err"
 target/debug/t2145-pairs "$PWD/$f" "$PWD/inputs.txt" > "raw/$n.rust-7c10.txt" 2> "raw/$n.rust-7c10.err"
done
