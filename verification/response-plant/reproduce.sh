#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$root"
out=${1:-/tmp/response-plant}
mkdir -p "$out"
test "$(pkg-config --modversion modsecurity)" = 3.0.17
sha256sum /opt/modsecurity-v3.0.17.tar.gz
c++ -std=c++17 -Wall -Wextra -Werror verification/response-plant/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example response_plant
"$out/native" verification/response-plant/rules.conf verification/response-plant/inputs.tsv > "$out/actual.native"
target/debug/examples/response_plant verification/response-plant/rules.conf verification/response-plant/inputs.tsv > "$out/actual.rust"
cmp "$out/actual.native" "$out/actual.rust"
