#!/bin/sh
set -eu
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH= cd -- "$HERE/../.." && pwd)
cd "$ROOT"
pkg-config --modversion modsecurity
c++ -std=c++17 -O0 -Wall -Wextra -Werror "$HERE/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$HERE/native-client"
for name in REQUEST_HEADERS-names-none REQUEST_HEADERS-names-lowercase RESPONSE_HEADERS-names-none RESPONSE_HEADERS-names-lowercase; do
  "$HERE/native-client" "$HERE/$name.conf" "$HERE/new.tsv" > "$HERE/outcomes/$name.native.txt" 2> "$HERE/outcomes/$name.native.stderr"
  cargo run --offline --locked --manifest-path "$HERE/Cargo.toml" -- "$HERE/$name.conf" "$HERE/new.tsv" > "$HERE/outcomes/$name.rust-current.txt" 2> "$HERE/outcomes/$name.rust-current.stderr"
done
