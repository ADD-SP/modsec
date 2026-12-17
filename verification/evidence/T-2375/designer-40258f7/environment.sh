#!/bin/bash
set -eu
date -u +'%Y-%m-%dT%H:%M:%SZ'
rustc --version
cargo --version
c++ --version | head -1
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
/tmp/t2375-pairs/native --version
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
ldd /tmp/t2375-pairs/native | grep modsecurity
printf 'RUSTFLAGS=%s\nCARGO_ENCODED_RUSTFLAGS=%s\n' "${RUSTFLAGS-unset}" "${CARGO_ENCODED_RUSTFLAGS-unset}"
