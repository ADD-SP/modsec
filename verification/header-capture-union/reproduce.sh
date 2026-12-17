#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/header-capture-union}
mkdir -p "$out"
c++ -std=c++17 -Wall -Wextra -Werror verification/header-capture-union/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
"$out/native" --version > "$out/version.txt"
pkg-config --modversion modsecurity >> "$out/version.txt"
sha256sum /opt/modsecurity-v3.0.17.tar.gz >> "$out/version.txt"
rustc --version >> "$out/version.txt"
cargo --version >> "$out/version.txt"
"$out/native" verification/header-capture-union/combined.conf verification/header-capture-union/inputs.tsv > "$out/actual.native"
cmp verification/header-capture-union/expected.native "$out/actual.native"
"$out/native" verification/header-capture-union/combined.conf verification/header-capture-union/single-form-inputs.tsv > "$out/single-form.native"
cmp verification/header-capture-union/single-form.native "$out/single-form.native"
cargo test -p modsec --test request_fields --locked latest_main_union_single_form_with_repeated_header_captures -- --nocapture > "$out/rust.log" 2>&1
