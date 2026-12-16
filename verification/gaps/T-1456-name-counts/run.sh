#!/bin/bash
set -eu
cd /tmp/namecounts
test "$(git -C /workspace rev-parse HEAD)" = adc08a89e4e5594998403d8fb882e4a18d959da8
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native > native-build.log 2>&1
CARGO_TARGET_DIR=/workspace/target cargo build --manifest-path rust/Cargo.toml --offline --locked > rust-build.log 2>&1
mkdir -p results
for config in configs/*.conf minimal.conf; do
 name=$(basename "$config" .conf)
 ./native "$config" inputs.tsv > "results/$name.native.txt" 2>&1
 /workspace/target/debug/namecounts-baseline "$config" inputs.tsv > "results/$name.rust.txt" 2>&1
done
python3 summarize.py > summary-print.txt
