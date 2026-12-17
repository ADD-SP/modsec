#!/usr/bin/env bash
set -eu
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
rustc -Vv
cargo -V
cargo +nightly fmt --version
g++ --version | head -1
printf 'RUSTFLAGS=%s\n' "${RUSTFLAGS-}"
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
# Compare released transformation sources with the unchanged release archive.
for file in src/actions/transformations/html_entity_decode.cc src/actions/transformations/html_entity_decode.h; do
    tar -xOf /opt/modsecurity-v3.0.17.tar.gz "modsecurity-v3.0.17/$file" | sha256sum
    sha256sum "/opt/modsecurity-3.0.17/$file"
done
