#!/bin/bash
set -euo pipefail
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
rustc --version
cargo --version
g++ --version | head -1
uname -srm
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so*
grep -E '^#define (HAVE_|WITH_|MODSECURITY)' /opt/modsecurity-3.0.17/src/config.h | head -60
