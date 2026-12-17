#!/usr/bin/env bash
# Run from any directory. Outputs and executable stay outside the checkout.
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${1:-$(mktemp -d /tmp/ordinary-host-observation.XXXXXX)}"
mkdir -p "$out"
g++ -std=c++17 -Wall -Wextra -Werror verification/ordinary-host-observation/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o "$out/native"
LD_LIBRARY_PATH="/usr/local/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$out/native" > "$out/native.raw"
cargo run -p modsec --locked --example ordinary_host_observation > "$out/rust.raw" 2> "$out/rust-build.raw"
printf 'Observation outputs: %s\n' "$out"
