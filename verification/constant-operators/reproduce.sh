#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
test "$(pkg-config --modversion modsecurity)" = 3.0.17
echo "f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50  /opt/modsecurity-v3.0.17.tar.gz" | sha256sum --check
for f in src/operators/unconditional_match.cc src/operators/unconditional_match.h src/operators/no_match.cc src/operators/no_match.h; do
    tar xOf /opt/modsecurity-v3.0.17.tar.gz "modsecurity-v3.0.17/$f" | cmp - "/opt/modsecurity-3.0.17/$f"
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
g++ -std=c++17 -Wall -Wextra -Werror -pedantic -isystem /opt/modsecurity-3.0.17 \
    verification/constant-operators/native.cpp $(pkg-config --cflags --libs modsecurity) -o "$work/native"
"$work/native" > "$work/native.raw"
cargo run -p modsec --locked --example constant_operators > "$work/rust.raw"
diff -u verification/constant-operators/native.raw "$work/native.raw"
diff -u "$work/native.raw" "$work/rust.raw"
