#!/usr/bin/env bash
# Offline ordinary synthetic fixtures through unmodified public APIs only.
set -euo pipefail
out=${1:-/tmp/t2514-observations}
mkdir -p "$out"
{
  git rev-parse HEAD
  rustc --version
  cargo --version
  cargo +nightly fmt --version
  c++ --version | head -1
  pkg-config --modversion modsecurity
  pkg-config --cflags --libs modsecurity
  printf 'RUSTFLAGS=%s\nCARGO_ENCODED_RUSTFLAGS=%s\n' "${RUSTFLAGS-}" "${CARGO_ENCODED_RUSTFLAGS-}"
  sha256sum /opt/modsecurity-v3.0.17.tar.gz
} > "$out/environment.txt"
for name in native numeric-prefix; do
  c++ "verification/implicit-metadata-log/$name.cpp" $(pkg-config --cflags --libs modsecurity) -o "$out/$name"
  "$out/$name" > "$out/$name.raw"
done
trap 'rm -f crates/modsec/examples/t2514_metadata.rs crates/modsec/examples/t2514_numeric_prefix.rs' EXIT
cp verification/implicit-metadata-log/rust.rs crates/modsec/examples/t2514_metadata.rs
cargo run -p modsec --locked --example t2514_metadata > "$out/rust-after.raw"
cp verification/implicit-metadata-log/numeric-prefix.rs crates/modsec/examples/t2514_numeric_prefix.rs
cargo run -p modsec --locked --example t2514_numeric_prefix > "$out/numeric-prefix-rust-after.raw"
# The original T2487-002 input remains included, unchanged, in this older matrix.
bash verification/metadata-defaults/reproduce.sh > "$out/original-matrix.raw"
