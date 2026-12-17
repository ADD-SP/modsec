#!/bin/bash
set -eu
cd /tmp/t2089-before
sha256sum -c fixture-sha256.txt > /tmp/t2089-exact/hashes-before.log
g++ -std=c++17 probe.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t2089-exact/native > /tmp/t2089-exact/native-build.log 2>&1
/tmp/t2089-exact/native manifest > /tmp/t2089-exact/native.raw 2> /tmp/t2089-exact/native.err
cd /tmp/t2089-exact/product
git rev-parse HEAD > ../product-sha.txt
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2089-exact/clean-target cargo run --locked -p modsec --example t2089_after -- /tmp/t2089-before/manifest > ../rust.raw 2> ../rust-build-run.log
cd /tmp/t2089-before
sha256sum -c fixture-sha256.txt > /tmp/t2089-exact/hashes-after.log
