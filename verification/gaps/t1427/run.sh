#!/bin/bash
set -eu
cd /workspace
test "$(git rev-parse HEAD)" = 5cbed6d56cc6c6214e7654511ae556af2dfcb789
g++ -std=c++17 -Wall -Wextra -Werror /tmp/t1427/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1427/native > /tmp/t1427/cpp-build.log 2>&1
for fixture in original minimal; do
 /tmp/t1427/native /tmp/t1427/$fixture.conf /tmp/t1427 > /tmp/t1427/$fixture.native.out 2>/tmp/t1427/$fixture.native.err
 cargo run --locked -p modsec --example t1427_author -- /tmp/t1427/$fixture.conf /tmp/t1427 > /tmp/t1427/$fixture.rust.out 2>/tmp/t1427/$fixture.cargo.log
done
