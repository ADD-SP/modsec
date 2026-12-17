#!/usr/bin/env bash
set -eu
# Usage: bash reproduce.sh /path/to/git-checkout
repo=$(cd "${1:?repository path required}" && pwd)
bundle=$(cd "$(dirname "$0")" && pwd)
sha=e2ffdc5000108ad951f5d5de7d3b9c5760877522
work=$(mktemp -d /tmp/labels1922-replay.XXXXXX)
mkdir -p "$work/product" "$work/outputs"
git -C "$repo" archive "$sha" | tar -x -C "$work/product"
cmp "$bundle/Cargo.lock" "$work/product/Cargo.lock"
cp "$bundle/client.rs" "$work/product/crates/modsec/examples/probe1922.rs"
c++ -std=c++17 "$bundle/client.cpp" $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o "$work/native" > "$work/outputs/native-build.log" 2>&1
RUSTFLAGS='-D warnings' cargo build --locked --manifest-path "$work/product/Cargo.toml" -p modsec --example probe1922 --target-dir "$work/target" > "$work/outputs/rust-build.log" 2>&1
for file in "$bundle"/fixtures/*.conf; do
 name=$(basename "$file" .conf)
 "$work/native" "$file" > "$work/outputs/$name.native.raw" 2> "$work/outputs/$name.native.stderr"
 "$work/target/debug/examples/probe1922" "$file" > "$work/outputs/$name.rust.raw" 2> "$work/outputs/$name.rust.stderr"
done
cp "$bundle/check.py" "$work/check.py"
ln -s "$bundle/fixtures" "$work/fixtures"
python3 "$work/check.py" > "$work/outputs/check.log" 2>&1
cat "$work/outputs/check.log"
printf 'Replayed output directory: %s\n' "$work"
