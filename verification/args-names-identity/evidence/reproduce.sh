#!/usr/bin/env bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$1" && pwd); sha=$2; label=$3
test "$(git -C "$root" rev-parse HEAD)" = "$sha"
test -z "$(git -C "$root" status --porcelain)"
printf '%s\n' "$sha" > "$p/$label.endpoint.txt"
sha256sum "$root/Cargo.lock" > "$p/$label.lock.sha256"
cp "$p/client.rs" "$root/crates/modsec/examples/t2250pairs.rs"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2250-target-5325 cargo build --manifest-path "$root/Cargo.toml" --locked -p modsec --example t2250pairs > "$p/$label-build.log" 2>&1
c++ -std=c++17 "$p/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2250-native-5325 > "$p/native-build.log" 2>&1
for x in public matrix altered; do
 /tmp/t2250-target-5325/debug/examples/t2250pairs "$p/$x.conf" "$p/$x.tsv" > "$p/$x.$label.raw" 2> "$p/$x.$label.stderr"
 if ! test -f "$p/$x.native.raw"; then
 /tmp/t2250-native-5325 "$p/$x.conf" "$p/$x.tsv" > "$p/$x.native.raw" 2> "$p/$x.native.stderr"
 fi
done
