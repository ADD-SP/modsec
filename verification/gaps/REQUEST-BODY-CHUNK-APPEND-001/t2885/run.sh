#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root=$(git rev-parse --show-toplevel)
source_dir="$root/verification/gaps/native-request-body-matrix"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Compile the unchanged earlier public-API harness and use its intact configurations.
g++ -std=c++17 -Wall -Wextra -Werror -O0 -g "$source_dir/matrix.cpp" -o "$work/native" $(pkg-config --cflags --libs modsecurity)
for mode in reject partial; do
  config="$source_dir/base.conf"
  if [[ $mode == partial ]]; then config="$source_dir/partial.conf"; fi
  "$work/native" "$config" "$work/fixtures.txt" > "$mode.native.raw.txt" 2>&1
  CARGO_NET_OFFLINE=true cargo run --quiet --manifest-path "$root/Cargo.toml" -p modsec --locked --example request_body_append_probe -- "$config" > "$mode.rust.raw.txt" 2> "$mode.rust.build.txt"
done
{ git rev-parse HEAD; rustc -Vv; cargo -V; cargo +nightly fmt --version; g++ --version | head -1; pkg-config --modversion modsecurity; sha256sum /opt/modsecurity-v3.0.17.tar.gz "$source_dir/matrix.cpp" "$source_dir/base.conf" "$source_dir/partial.conf"; } > environment.txt
python3 compare.py . | tee check-results.txt
python3 -m unittest -v test_compare.py > checker-tests.txt 2>&1
