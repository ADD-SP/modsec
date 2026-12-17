#!/bin/bash
set -eu
cd "$(dirname "$0")"
test "$(git -C /workspace rev-parse HEAD)" = b6fd5e198b105d75fc18d0b9f2e39df6ba31be9c
test "$(pkg-config --modversion modsecurity)" = 3.0.17
mkdir -p raw
python3 generate.py
g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2060-native
RUSTFLAGS='-D warnings' cargo build --locked --offline --manifest-path Cargo.toml >raw/rust-build.txt 2>&1
: > raw/exits.txt
for f in cases/*.conf; do
 name=$(basename "$f" .conf)
 /tmp/t2060-native "$f" >"raw/$name.native.txt" 2>&1
 echo "$name native exit=$?" >> raw/exits.txt
 target/debug/t2060-before "$f" >"raw/$name.rust.txt" 2>&1
 echo "$name rust exit=$?" >> raw/exits.txt
done
python3 summarize.py > summary.txt
