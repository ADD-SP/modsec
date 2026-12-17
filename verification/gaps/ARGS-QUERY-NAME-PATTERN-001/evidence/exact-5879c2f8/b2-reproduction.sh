#!/bin/sh
set -eu
E=/tmp/t2122-evidence
for label in before after; do git clone --quiet --shared --no-checkout /workspace /tmp/t2122-$label; done
git -C /tmp/t2122-before checkout --quiet --detach 2fc5c691b0d437336dee5658642154927083d941
git -C /tmp/t2122-after checkout --quiet --detach b2d7f4a5e1b907d11f60a385660146e8e33de231
for label in before after; do
 cp "$E/client.rs" /tmp/t2122-$label/crates/modsec/examples/t2122_pair.rs
 cargo build --locked -p modsec --example t2122_pair --manifest-path /tmp/t2122-$label/Cargo.toml > "$E/b2-$label-build.log" 2>&1
done
c++ -std=c++17 "$E/native.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2122-native > "$E/b2-native-build.log" 2>&1
python3 "$E/run.py" restored-before /tmp/t2122-before/target/debug/examples/t2122_pair /tmp/t2122-native > "$E/b2-before-summary.txt"
python3 "$E/run.py" after /tmp/t2122-after/target/debug/examples/t2122_pair /tmp/t2122-native > "$E/b2-after-summary.txt"
python3 "$E/verify_pair.py" > "$E/b2-paired-verification.txt"
