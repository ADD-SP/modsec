#!/usr/bin/env bash
set -eu
repo=$1 sha=$2 out=$3
root=$(cd "$(dirname "$0")" && pwd)
checkout=$(mktemp -d /tmp/t2215-coexist-source.XXXXXX)
git clone --quiet --no-hardlinks "$repo" "$checkout"
git -C "$checkout" checkout --quiet --detach "$sha"
test "$(git -C "$checkout" rev-parse HEAD)" = "$sha"
mkdir -p "$root/$out"
git -C "$checkout" rev-parse HEAD > "$root/$out/endpoint.txt"
(cd "$root"; sha256sum --check SHARED.sha256) > "$root/$out/input-verification.txt"
cp "$root/rust.rs" "$checkout/crates/modsec/examples/t2215_paired.rs"
(cd "$checkout"; RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2215_paired -- "$root") > "$root/$out/rust.raw" 2> "$root/$out/rust-build.log"
bin=$(mktemp /tmp/t2215-coexist-native.XXXXXX)
g++ -std=c++17 -O0 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$bin" > "$root/$out/native-build.log" 2>&1
"$bin" "$root" > "$root/$out/native.raw" 2> "$root/$out/native.stderr"
python3 "$root/compare.py" "$out" > "$root/$out/summary.txt"
