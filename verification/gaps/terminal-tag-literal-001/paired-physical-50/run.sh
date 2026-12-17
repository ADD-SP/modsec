#!/bin/bash
set -eu
cd /tmp/t2089-before
python3 materialize.py
sha256sum -c fixture-sha256.txt > hashes-before.log
g++ -std=c++17 probe.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native > native-build.log 2>&1
./native manifest > native.raw 2> native.err
cd product
git rev-parse HEAD > ../product-sha.txt
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2089-before/clean-target cargo run --locked -p modsec --example t2089_before -- /tmp/t2089-before/manifest > ../rust.raw 2> ../rust-build-run.log
cd ..
sha256sum -c fixture-sha256.txt > hashes-after.log
