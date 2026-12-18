#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
echo 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz' | sha256sum --check
test "$(pkg-config --modversion modsecurity)" = 3.0.17
for f in src/parser/seclang-scanner.ll src/parser/seclang-parser.yy src/operators/unconditional_match.cc src/operators/no_match.cc; do
    tar xOf /opt/modsecurity-v3.0.17.tar.gz "modsecurity-v3.0.17/$f" | cmp - "/opt/modsecurity-3.0.17/$f"
done
cmp /usr/local/lib/libmodsecurity.so.3 /opt/modsecurity-3.0.17/src/.libs/libmodsecurity.so.3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
g++ -std=c++17 -Wall -Wextra -Werror -pedantic verification/constant-tail/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$work/native"
for fixture in verification/constant-tail/*.conf; do
    name=$(basename "$fixture" .conf)
    "$work/native" "$fixture" > "$work/$name.native.raw" 2> "$work/$name.native.stderr"
    cargo run -p modsec --locked --example constant_tail -- "$fixture" > "$work/$name.rust.raw"
    diff -u "${fixture%.conf}.native.raw" "$work/$name.native.raw"
    diff -u "$work/$name.native.raw" "$work/$name.rust.raw"
done
