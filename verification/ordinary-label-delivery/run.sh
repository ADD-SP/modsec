#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:?output directory required}
mkdir -p "$out"
{
 git rev-parse HEAD
 git status --short
 rustc -Vv
 cargo -V
 cargo +nightly fmt --version
 pkg-config --modversion modsecurity
 pkg-config --cflags --libs modsecurity
 sha256sum /opt/modsecurity-v3.0.17.tar.gz
 printenv RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_TARGET_DIR || true
} > "$out/environment.raw" 2>&1
c++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-label-delivery/native.cpp \
 $(pkg-config --cflags --libs modsecurity) -o "$out/native"
cargo build -p modsec --locked --example ordinary_label_delivery > "$out/client-build.raw" 2>&1
target_dir=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')
for source in verification/ordinary-label-delivery/inputs/*.conf; do
 name=$(basename "$source" .conf)
 "$out/native" "$source" structured > "$out/$name-structured.raw"
 "$out/native" "$source" default > "$out/$name-text.raw"
 "$target_dir/debug/examples/ordinary_label_delivery" "$source" > "$out/$name-rust.raw"
done
python3 verification/ordinary-label-delivery/compare.py "$out" > "$out/comparison.json"
