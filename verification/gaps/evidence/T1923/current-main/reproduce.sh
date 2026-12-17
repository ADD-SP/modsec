#!/usr/bin/env bash
set -eu
# Rebuild the public-report-derived synthetic fixture clients on the exact revision.
ROOT=$(cd "$(dirname "$0")/.." && pwd)
REPOSITORY=${REPOSITORY:-/workspace}
SHA=${SHA:-cfe96a59bcfcaf11cff1d948f6c829990440a0d1}
WORK=$(mktemp -d /tmp/t1923-current-main.XXXXXX)
mkdir -p "$WORK/product" "$WORK/results" "$WORK/bundle"
tar -xzf "$ROOT/paired.tar.gz" -C "$WORK/bundle"
BUNDLE="$WORK/bundle/changed"
test "$(git -C "$REPOSITORY" rev-parse "$SHA^{commit}")" = "$SHA"
git -C "$REPOSITORY" archive "$SHA" | tar -x -C "$WORK/product"
mkdir -p "$WORK/product/crates/modsec/examples"
cp "$BUNDLE/client.rs" "$WORK/product/crates/modsec/examples/probe1923.rs"
c++ -std=c++17 "$BUNDLE/client.cpp" $(pkg-config --cflags --libs modsecurity) -o "$WORK/native" > "$WORK/results/native-build.stdout" 2> "$WORK/results/native-build.stderr"
(cd "$WORK/product"; cargo build --locked -p modsec --example probe1923 --target-dir "$WORK/target") > "$WORK/results/rust-build.stdout" 2> "$WORK/results/rust-build.stderr"
for config in labels counts counts-values; do
 "$WORK/native" "$BUNDLE/fixtures/$config.conf" "$BUNDLE/fixtures/cases.tsv" "$BUNDLE/fixtures/keys.txt" > "$WORK/results/native-$config.stdout" 2> "$WORK/results/native-$config.stderr"
 "$WORK/target/debug/examples/probe1923" "$BUNDLE/fixtures/$config.conf" "$BUNDLE/fixtures/cases.tsv" "$BUNDLE/fixtures/keys.txt" > "$WORK/results/rust-$config.stdout" 2> "$WORK/results/rust-$config.stderr"
done
printf 'New results: %s\nCompare MSG/TX records to retained raw files; phase returns are not equated.\n' "$WORK/results"
