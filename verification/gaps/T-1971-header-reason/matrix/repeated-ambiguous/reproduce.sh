#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root="$(git rev-parse --show-toplevel)"
target="${TMPDIR:-/tmp}/t1971-repeated-ambiguous-target"
bundle="$PWD"
cd "$root"
sha256sum -c "$bundle/PRODUCT.sha256"
cd "$bundle"
sha256sum -c MANIFEST.sha256
pkg-config --modversion modsecurity
out="${1:-$target/run}"
mkdir -p "$out"
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o "$out/native" >"$out/native-build.out" 2>"$out/native-build.err"
RUSTFLAGS='-D warnings' CARGO_TARGET_DIR="$target/build" cargo build --locked --offline --manifest-path Cargo.toml >"$out/rust-build.out" 2>"$out/rust-build.err"
"$out/native" "$PWD/shared.conf" "$PWD/input.tsv" >"$out/native.out" 2>"$out/native.err"
"$target/build/debug/matrix1971" "$PWD/shared.conf" "$PWD/input.tsv" >"$out/rust.out" 2>"$out/rust.err"
printf 'Raw observations: %s\n' "$out"
