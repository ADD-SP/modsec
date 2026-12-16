#!/bin/bash
set -u
ROOT=$(cd "$(dirname "$0")" && pwd)
{ date -u; uname -a; rustc -Vv; cargo -V; g++ --version | head -1; pkg-config --modversion modsecurity; pkg-config --variable=prefix modsecurity; pkg-config --cflags --libs modsecurity; env | sort | grep -E '^(CARGO|RUST|CC=|CXX=|LD_|PKG_CONFIG|PATH=|LANG=|LC_)'; git -C /tmp/t1664-pre rev-parse HEAD; git -C /tmp/t1664-post rev-parse HEAD; git -C /tmp/t1664-pre status --short; git -C /tmp/t1664-post status --short; sha256sum /tmp/t1664-pre/Cargo.lock /tmp/t1664-post/Cargo.lock /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3; ldd "$ROOT/native"; } > "$ROOT/raw/environment.txt" 2>&1
