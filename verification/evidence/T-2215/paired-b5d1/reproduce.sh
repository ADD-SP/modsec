#!/usr/bin/env bash
set -eu
# Run in the documented image. REPO is a local source repository containing SHA.
# OUT is normally before, after, or a new relative measurement directory.
repo=$1 sha=$2 out=$3
root=$(cd "$(dirname "$0")" && pwd)
checkout=$(mktemp -d /tmp/t2215-source.XXXXXX)
git clone --quiet --no-hardlinks "$repo" "$checkout"
git -C "$checkout" checkout --quiet --detach "$sha"
test "$(git -C "$checkout" rev-parse HEAD)" = "$sha"
mkdir -p "$root/$out"
git -C "$checkout" rev-parse HEAD > "$root/$out/endpoint.txt"
(cd "$root"; sha256sum --check SHARED.sha256) > "$root/$out/input-verification.txt"
cp "$root/rust.rs" "$checkout/crates/modsec/examples/t2215_paired.rs"
(cd "$checkout"; RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2215_paired -- "$root") > "$root/$out/rust.raw" 2> "$root/$out/rust-build.log"
# Native observations in before/native.raw are the original fixed reference.
# The optional argument rebuilds/reruns the reference from current source client.
if [ "${4:-}" = native ]; then
  bin=$(mktemp /tmp/t2215-native.XXXXXX)
  g++ -std=c++17 -O0 "$root/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$bin" > "$root/$out/native-build.log" 2>&1
  "$bin" "$root" > "$root/$out/native.raw" 2> "$root/$out/native.stderr"
fi
python3 "$root/compare.py" "$out" > "$root/$out/summary.txt"
