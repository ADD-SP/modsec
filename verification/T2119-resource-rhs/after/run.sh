#!/bin/bash
set -eu
# Usage: bash run.sh before /path/to/disposable/source EXPECTED_FULL_SHA
cd "$(dirname "$0")"
stage=$1; source=$2; expected=$3
test "$(git -C "$source" rev-parse HEAD)" = "$expected"
test -z "$(git -C "$source" status --porcelain)"
test "$(pkg-config --modversion modsecurity)" = 3.0.17
sed -i "s|modsec = .*|modsec = { path = \"$source/crates/modsec\" }|" Cargo.toml
RUSTFLAGS='-D warnings' cargo build --locked --offline >"raw/rust-build-$stage-locked.txt" 2>&1
if [ "$stage" = before ]; then
 g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2119-native >raw/native-build.txt 2>&1
fi
for f in cases/*.conf; do
 name=$(basename "$f" .conf)
 if [ "$stage" = before ]; then /tmp/t2119-native "$f" inputs.txt >"raw/$name.native.txt" 2>&1; fi
 target/debug/t2119-evidence "$f" inputs.txt >"raw/$name.rust-$stage.txt" 2>&1
done
python3 summarize.py >summary.txt
sha256sum cases/*.conf inputs.txt >fixture-sha256.txt
